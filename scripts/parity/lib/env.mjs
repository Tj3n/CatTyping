// The world the 3D adapter runs in for parity traces (docs/wgpu-port.md §8): a virtual clock, timers fired in
// (due, seq) order, the seeded xorshift of cat_core::time::Rng, a recording fake Cat3dHandle that also keeps the
// model's sleep / pet / typing clock (catModel3d.js; cat_core::behaviour::sleep::ModelClock has the same rules), and
// a fake hit geometry (cat-core's tests/parity_behaviour.rs has the same shapes).

const M = (1n << 64n) - 1n;

/** cat_core::time::Rng: xorshift64 seeded with the golden ratio. */
export class Rng {
  constructor(seed) {
    this.s = (BigInt(seed) ^ 0x9e3779b97f4a7c15n) & M;
  }
  range(lo, hi) {
    let s = this.s;
    s ^= (s << 13n) & M;
    s ^= s >> 7n;
    s ^= (s << 17n) & M;
    this.s = s;
    return lo + (Number(s >> 11n) / 2 ** 53) * (hi - lo);
  }
}

/** Fake hit shapes in the model's NDC (y down). */
export const probe = {
  overHead: (x, y) => (x / 0.32) ** 2 + ((y + 0.3) / 0.28) ** 2 <= 1,
  overBody: (x, y) => Math.abs(x) <= 0.3 && y >= 0 && y <= 0.45,
  overCollar: (x, y) => Math.abs(x) <= 0.12 && y >= -0.05 && y <= 0.03,
};
probe.overPet = (x, y) => probe.overHead(x, y) || probe.overBody(x, y);

const FAR = -1000000000;
const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));

/** The model's clock: what state() answers, from the calls the adapter made. Frame-granular steps (sleep entry, the
 *  end of a pet) happen at their exact time. */
export class ModelClock {
  constructor(now) {
    this.lastInput = now;
    this.sleepAt = 0;
    this.lastKey = FAR;
    this.lastMouse = FAR;
    this.pet = false;
    this.petUntil = 0;
    this.happyUntil = 0;
    this.sleepAfterMs = 150000; // INITIAL_OPTIONS.sleepMs: sleepDelayMs(12)
    this.mouseVisible = true;
    this.secure = false;
    this.prevKeys = new Set();
    this.prevButtons = 0;
  }
  advance(now) {
    if (this.pet && now > this.petUntil) {
      this.pet = false;
      this.happyUntil = this.petUntil + 900;
    }
    if (!this.sleepAt && now - this.lastInput > this.sleepAfterMs) this.sleepAt = this.lastInput + this.sleepAfterMs;
  }
  mark(now) {
    this.sleepAt = 0;
    this.lastInput = now;
  }
  apply(now, call, a) {
    this.advance(now);
    switch (call) {
      case 'setInput': {
        for (const k of a[0]) {
          if (!this.prevKeys.has(k)) {
            this.mark(now);
            this.lastKey = now;
          }
        }
        this.prevKeys = new Set(a[0]);
        if (a[1].length !== this.prevButtons) {
          this.mark(now);
          this.lastMouse = now;
          this.prevButtons = a[1].length;
        }
        break;
      }
      case 'wheel':
        this.mark(now);
        this.lastMouse = a[1] !== 0 && a[2] ? FAR : now;
        break;
      case 'mouseMoved':
        this.mark(now);
        this.lastMouse = now;
        break;
      case 'pet':
        this.mark(now);
        this.pet = true;
        this.happyUntil = 1e15;
        this.petUntil = now + a[0];
        break;
      case 'releasePet':
        if (this.pet) {
          this.pet = false;
          this.happyUntil = now + 900;
        }
        break;
      case 'wake':
        this.mark(now);
        break;
      case 'fastForwardToSleep':
        this.sleepAt = now;
        this.lastKey = this.lastMouse = FAR;
        break;
      case 'setMood':
        if (a[0] === 'boop' || a[0] === 'dizzy') {
          this.pet = false;
          this.happyUntil = 0;
        }
        break;
      case 'setSecure':
        if (a[0] && !this.secure) {
          this.prevKeys = new Set();
          this.mark(now);
        }
        this.secure = a[0];
        break;
      case 'setOptions':
        if ('sleepMs' in a[0]) this.sleepAfterMs = clamp(+a[0].sleepMs || 300000, 5000, 7200000);
        if ('showMouse' in a[0]) this.mouseVisible = !!a[0].showMouse;
        break;
    }
  }
  state(now) {
    this.advance(now);
    if (this.sleepAt && now > this.sleepAt) return 'sleeping';
    if (this.pet || now < this.happyUntil) return 'petting';
    if (now - this.lastKey < 3000) return 'typing';
    if (this.mouseVisible && now - this.lastMouse < 2200) return 'mouse';
    return 'idle';
  }
}

// setOptions keys owned by later work (the coats, round 8 task 4): left out of the call log.
const LATER_OPTIONS = new Set(['coat', 'customCoat', 'eyeColor', 'eyeColorRight', 'earColor', 'innerEarColor',
  'armColor', 'pawColor', 'accentColor']);

/** A world at time `now = 0`: install() swaps the global timers; run the engine; uninstall() puts them back. */
export function makeWorld({ seed, hour, stage, screen, reducedMotion }) {
  const w = { now: 0, hour, calls: [], queue: [], seq: 0, rng: new Rng(seed) };
  const clock = new ModelClock(0);
  const record = (call, args) => {
    // The clock sees what the model gets (sleepMs Infinity, not the JSON null): the model clamps it to 2 h.
    clock.apply(w.now, call, args);
    // collarPaint is the engine's painter function: logged as whether one is set.
    const a = JSON.parse(JSON.stringify(args, (k, v) => (k === 'collarPaint' ? typeof v === 'function' : v)));
    if (call === 'setOptions') {
      for (const k of Object.keys(a[0])) if (LATER_OPTIONS.has(k)) delete a[0][k];
      if (Object.keys(a[0]).length === 0) return;
    }
    w.calls.push({ t: w.now, call, args: a });
  };
  const rec = (call) => (...args) => record(call, args);
  w.handle = {
    coats: [],
    setInput: (keys, buttons, tail) => record('setInput', [[...keys], [...buttons], [...(tail ?? [])]]),
    tap: rec('tap'), setOptions: rec('setOptions'), lookAt: rec('lookAt'), pointerMoved: rec('pointerMoved'),
    mouseMoved: rec('mouseMoved'), wheel: rec('wheel'), releasePet: rec('releasePet'), setSecure: rec('setSecure'),
    pause: rec('pause'), clear: rec('clear'), stare: rec('stare'), fastForwardToSleep: rec('fastForwardToSleep'),
    destroy: () => {}, pet: rec('pet'), wake: rec('wake'), playAct: rec('playAct'), mouseChip: rec('mouseChip'),
    setPadSource: (s) => record('setPadSource', [s !== null]), setMood: rec('setMood'), idleScene: rec('idleScene'),
    overHead: probe.overHead, overBody: probe.overBody, overPet: probe.overPet, overCollar: probe.overCollar,
    keyAt: () => null, state: () => clock.state(w.now), peekColors: () => ({ paw: '#ffffff', line: '#000000' }),
  };
  w.env = {
    now: () => w.now,
    hour: () => w.hour,
    stageRect: () => ({ left: 0, top: 0, width: stage.w, height: stage.h }),
    screenWidth: () => screen.w,
    screenHeight: () => screen.h,
    random: () => w.rng.range(0, 1),
    reducedMotion: () => reducedMotion,
    sound: (name) => w.calls.push({ t: w.now, call: 'sound', args: [name] }),
  };
  const el = () => ({ style: { setProperty() {} }, dataset: {}, classList: { toggle() {} }, remove() {}, appendChild() {}, offsetWidth: 0 });
  w.host = el();
  w.host.parentElement = el();
  const saved = {};
  w.install = () => {
    saved.setTimeout = globalThis.setTimeout;
    saved.clearTimeout = globalThis.clearTimeout;
    saved.document = globalThis.document;
    globalThis.setTimeout = (fn, ms = 0) => {
      const id = ++w.seq;
      w.queue.push({ due: w.now + Math.max(0, +ms || 0), seq: id, fn });
      return id;
    };
    globalThis.clearTimeout = (id) => {
      w.queue = w.queue.filter((q) => q.seq !== id);
    };
    globalThis.document = { createElement: el };
  };
  w.uninstall = () => Object.assign(globalThis, saved);
  /** Fires every timer due by `t` in (due, seq) order, each at its own time; `after` runs after each one. */
  w.runUntil = (t, after) => {
    for (;;) {
      let best = null;
      for (const q of w.queue) if (q.due <= t && (!best || q.due < best.due || (q.due === best.due && q.seq < best.seq))) best = q;
      if (!best) break;
      w.queue = w.queue.filter((q) => q !== best);
      w.now = best.due;
      best.fn();
      after();
    }
    w.now = t;
  };
  return w;
}
