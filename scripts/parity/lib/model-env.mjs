// The world catModel3d.js runs in for model parity traces (docs/wgpu-port.md P2.2): a virtual clock, setTimeout,
// setInterval and requestAnimationFrame in one queue ordered by (due, seq), rAF at the next 16 ms tick, the seeded
// xorshift of cat_core::time::Rng as Math.random, recording canvas 2D contexts (lib/canvas-recorder.mjs, one per
// canvas, measuring text with MEASURE) and inert DOM elements.
import { recordContext } from './canvas-recorder.mjs';
import { Rng } from './env.mjs';

/** The fake text width (parity_model.rs has the same): the font's px size times 0.55 per code point. */
export const MEASURE = (font, text) => parseFloat(/([\d.]+)px/.exec(font)?.[1] ?? '10') * 0.55 * [...text].length;

export const FRAME_MS = 16;

function element(tag, stage) {
  const noop = () => {};
  const el = {
    tagName: tag, style: { setProperty: noop, removeProperty: noop }, dataset: {}, children: [],
    classList: { add: noop, remove: noop, toggle: noop, contains: () => false },
    appendChild: (c) => c, append: noop, prepend: noop, insertBefore: noop, remove: noop, setAttribute: noop,
    removeChild: noop, addEventListener: noop, removeEventListener: noop, querySelector: () => null,
    getContext: () => (el.ctx ??= recordContext(null, MEASURE)), width: 300, height: 150, innerHTML: '', textContent: '',
    getBoundingClientRect: () => ({ left: 0, top: 0, width: stage.w, height: stage.h, right: stage.w, bottom: stage.h }),
  };
  Object.defineProperty(el, 'clientWidth', { get: () => stage.w });
  Object.defineProperty(el, 'clientHeight', { get: () => stage.h });
  Object.defineProperty(el, 'offsetWidth', { get: () => stage.w });
  return el;
}

/** Installs the world on globalThis; returns it. `run(t)` fires everything due by t; `frames` lists frame times. */
export function makeModelWorld({ seed, stage, reducedMotion }) {
  const w = { now: 0, queue: [], seq: 0, rng: new Rng(seed), stage, attempts: [] };
  const saved = {};
  const keys = ['performance', 'matchMedia', 'devicePixelRatio', 'requestAnimationFrame', 'cancelAnimationFrame',
    'setTimeout', 'clearTimeout', 'setInterval', 'clearInterval', 'document', 'ResizeObserver'];
  const add = (due, fn, every = 0) => {
    const id = ++w.seq;
    w.queue.push({ due, seq: id, fn, every });
    return id;
  };
  const cancel = (id) => {
    w.queue = w.queue.filter((q) => q.seq !== id);
  };
  w.install = () => {
    for (const k of keys) saved[k] = Object.getOwnPropertyDescriptor(globalThis, k);
    saved.random = Math.random;
    const set = (k, v) => Object.defineProperty(globalThis, k, { value: v, configurable: true, writable: true });
    set('performance', { now: () => w.now });
    set('matchMedia', () => ({ matches: reducedMotion, addEventListener() {}, removeEventListener() {} }));
    set('devicePixelRatio', 2);
    // The next 16 ms tick strictly after now.
    // Every frame callback is an attempt; the model may skip drawing it (frame pacing).
    set('requestAnimationFrame', (fn) => add((Math.floor(w.now / FRAME_MS) + 1) * FRAME_MS, (t) => {
      w.attempts.push(t);
      fn(t);
      globalThis.__afterFrame?.(t);
    }));
    set('cancelAnimationFrame', cancel);
    set('setTimeout', (fn, ms) => add(w.now + Math.max(0, +ms || 0), fn));
    set('clearTimeout', cancel);
    set('setInterval', (fn, ms) => add(w.now + Math.max(1, +ms || 0), fn, Math.max(1, +ms || 0)));
    set('clearInterval', cancel);
    set('document', { createElement: (tag) => element(tag, stage) });
    set('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} });
    Math.random = () => w.rng.range(0, 1);
  };
  w.uninstall = () => {
    for (const k of keys) {
      if (saved[k]) Object.defineProperty(globalThis, k, saved[k]);
      else delete globalThis[k];
    }
    Math.random = saved.random;
  };
  w.element = () => element('div', stage);
  /** Fires every timer and frame due by `t`, in (due, seq) order, each at its own time. */
  w.run = (t) => {
    for (;;) {
      let best = null;
      for (const q of w.queue) if (q.due <= t && (!best || q.due < best.due || (q.due === best.due && q.seq < best.seq))) best = q;
      if (!best) break;
      w.queue = w.queue.filter((q) => q !== best);
      w.now = best.due;
      if (best.every) {
        // An interval keeps its id, as the browser's does.
        w.queue.push({ ...best, due: best.due + best.every });
      }
      best.fn(w.now);
    }
    w.now = t;
  };
  return w;
}
