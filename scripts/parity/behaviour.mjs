// Parity traces for cat-core::behaviour (docs/wgpu-port.md P2.1): runs the real Cat3dEngine (src/cat3d/cat3dEngine.ts,
// bundled with esbuild) in node against a recording fake model, a virtual clock and seeded randomness
// (lib/env.mjs), over scripted timelines, and writes crates/cat-core/tests/fixtures/behaviour/<name>.json:
// the inputs and every model call the adapter made. crates/cat-core/tests/parity_behaviour.rs replays the inputs
// through CatCore and compares. Run: node scripts/parity/behaviour.mjs
import { build } from 'esbuild';
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { makeWorld, Rng } from './lib/env.mjs';

const repo = join(dirname(fileURLToPath(import.meta.url)), '../..');
const outDir = join(repo, 'crates/cat-core/tests/fixtures/behaviour');
const bundle = join(repo, 'target/parity/behaviour-bundle.mjs');

await build({
  stdin: {
    contents: [
      "export { Cat3dEngine } from './src/cat3d/cat3dEngine.ts';",
      "export { mouseChipColors } from './src/cat3d/cat3dMap.ts';",
      "export { applyPetInteraction } from './src/cat/petInteraction.ts';",
      "export { DEFAULT_CAT_NAME_TAG } from './src/cat/catNameTag.ts';",
    ].join('\n'),
    resolveDir: repo,
    sourcefile: 'parity-entry.ts',
    loader: 'ts',
  },
  bundle: true, format: 'esm', platform: 'node', outfile: bundle, logLevel: 'error',
  // The model (three.js) is never loaded: the engine gets the fake handle.
  external: ['*/catModel3d.js'],
});
const { Cat3dEngine, mouseChipColors, applyPetInteraction, DEFAULT_CAT_NAME_TAG } = await import(pathToFileURL(bundle).href);

const STAGE = { w: 420, h: 440 };
const SCREEN = { w: 1920, h: 1080 };
const VK = { A: 0x41, S: 0x53, D: 0x44, F: 0x46, G: 0x47, J: 0x4a, K: 0x4b, L: 0x4c, Q: 0x51, P: 0x50, Space: 0x20, Enter: 0x0d };
const LETTERS = [0x41, 0x53, 0x44, 0x46, 0x4a, 0x4b, 0x4c, 0x45, 0x52, 0x55, 0x49, 0x4f];

/** Settings as main.ts passes them (black cat, no skin, no model coat). */
function settings(o = {}) {
  return { keyLabels: true, whiteKeyboard: false, gaze: 'screen', fpsCap: 0, tailKeyMode: 'smart', ...o };
}

/** Applies one timeline event to the engine, as main.ts would. */
function apply(engine, w, e) {
  switch (e.ev) {
    case 'keyDown': return engine.onKeyDown(e.vk, e.repeat);
    case 'keyUp': return engine.onKeyUp(e.vk);
    case 'mouseMove': return engine.onGlobalMouseMove(e.x / SCREEN.w, e.y / SCREEN.h, e.x, e.y);
    case 'mouseDown': return engine.onMouseDown(e.button);
    case 'mouseUp': return engine.onMouseUp(e.button);
    case 'wheel': return engine.onMouseWheel(e.delta, e.glass, e.still);
    case 'cursor': return engine.onWindowCursor(e.relX, e.relY, e.overCat);
    case 'catTap': return engine.onCatTapAtClientPoint(e.relX * STAGE.w, e.relY * STAGE.h);
    case 'interaction': return applyPetInteraction(engine, e.event);
    case 'tailPat': return engine.triggerTailPatDemo();
    case 'privacyTyping': return engine.onPrivacyTyping();
    case 'privacy': return engine.setPrivacyMode(e.on);
    case 'pause': return engine.setPaused(e.on);
    case 'drag': return engine.setDragging(e.on);
    case 'dragVelocity': return engine.updateDragVelocity(e.vx, e.vy);
    case 'peekEdge': return engine.setPeekEdge(e.edge);
    case 'peekPreview': return engine.setPeekPreview(e.edge);
    case 'leftMouse': return engine.setLeftMouse(e.on);
    case 'collar': return engine.setNameTag({ ...DEFAULT_CAT_NAME_TAG, enabled: e.on });
    case 'hour': w.hour = e.hour; return;
    case 'settings':
      return engine.applySettings({
        breedId: 'black', skin: null, coat3d: '', colors3d: {},
        keyLabels: e.keyLabels, whiteKeyboard: e.whiteKeyboard, gaze: e.gaze, fpsCap: e.fpsCap, tailKeyMode: e.tailKeyMode,
      });
    default: throw new Error(`unknown event ${e.ev}`);
  }
}

function run(tl) {
  const w = makeWorld(tl);
  w.install();
  try {
    const engine = new Cat3dEngine(w.handle, w.host, w.env);
    let pose = 'null';
    const after = () => {
      const p = JSON.stringify(engine.peekPose() ?? null);
      if (p !== pose) {
        pose = p;
        w.calls.push({ t: w.now, call: 'peekPose', args: [JSON.parse(p)] });
      }
    };
    for (const e of tl.events) {
      w.runUntil(e.t, after);
      apply(engine, w, e);
      after();
    }
    w.runUntil(tl.end, after);
    return w.calls;
  } finally {
    w.uninstall();
  }
}

// Timelines. Each builds its events with `at`; times are ms from the engine's creation at 0.
function timeline(name, o, fill) {
  const events = [];
  const at = (t, ev, f = {}) => events.push({ t: Math.round(t), ev, ...f });
  fill(at, new Rng(o.seed + 1000));
  events.sort((a, b) => a.t - b.t);
  return { name, seed: o.seed, hour: o.hour ?? 12, reducedMotion: o.reducedMotion ?? false, stage: STAGE, screen: SCREEN, end: o.end, events };
}

const tap = (at, t, vk, hold = 80) => {
  at(t, 'keyDown', { vk, repeat: false });
  at(t + hold, 'keyUp', { vk });
};

const TIMELINES = [
  timeline('typing', { seed: 1, end: 70000 }, (at, r) => {
    // Steady typing, both halves, with Space every eighth key (the tail takes it once typing is fast).
    for (let i = 0; i < 80; i++) tap(at, 500 + i * 140 + r.range(0, 30), i % 8 === 7 ? VK.Space : LETTERS[i % LETTERS.length], 60 + r.range(0, 40));
    // Held keys: two paw keys down, then a key on the tail half.
    at(13000, 'keyDown', { vk: VK.J, repeat: false });
    at(13050, 'keyDown', { vk: VK.K, repeat: false });
    tap(at, 13200, VK.F, 100);
    at(13400, 'keyDown', { vk: VK.J, repeat: true });
    at(13500, 'keyUp', { vk: VK.J });
    at(13520, 'keyUp', { vk: VK.K });
    // Mousing: the pointer moved, the tail-half paw busy.
    at(15000, 'mouseMove', { x: 900, y: 500 });
    at(15050, 'keyDown', { vk: VK.D, repeat: false });
    at(15100, 'keyDown', { vk: VK.S, repeat: false });
    at(15200, 'keyUp', { vk: VK.D });
    at(15210, 'keyUp', { vk: VK.S });
    at(15300, 'keyDown', { vk: 0xe9, repeat: false });
    at(15400, 'keyUp', { vk: 0xe9 });
    // Mashing: bursts of ten keys in 150 ms until the cat is cross, then quiet until it calms.
    for (let b = 0; b < 4; b++) for (let k = 0; k < 10; k++) tap(at, 20000 + b * 400 + k * 15, LETTERS[k], 40);
    // Fast steady typing keeps it cross (more than 12 keys a second).
    for (let i = 0; i < 40; i++) tap(at, 22000 + i * 70, LETTERS[(i * 5) % LETTERS.length], 30);
    at(40000, 'settings', settings({ tailKeyMode: 'off' }));
    for (let i = 0; i < 16; i++) tap(at, 40500 + i * 120, i % 4 === 3 ? VK.Space : LETTERS[i % 5], 50);
  }),
  timeline('idle-day', { seed: 2, end: 520000 }, (at) => {
    tap(at, 1000, VK.A);
    // Asleep long before this; a move wakes the cat and a second idle stretch starts.
    at(300000, 'mouseMove', { x: 400, y: 300 });
  }),
  timeline('idle-night', { seed: 3, hour: 23, end: 420000 }, (at) => {
    tap(at, 2000, VK.F);
    at(60000, 'hour', { hour: 9 });
    at(200000, 'wheel', { delta: 120, glass: 0, still: false });
  }),
  timeline('idle-reduced', { seed: 4, reducedMotion: true, end: 260000 }, (at) => {
    tap(at, 500, VK.J);
  }),
  timeline('idle-seeds', { seed: 5, end: 900000 }, (at) => {
    // Several idle stretches, so the scene kinds and lengths come from many draws.
    for (let k = 0; k < 6; k++) at(1000 + k * 140000, 'mouseMove', { x: 100 + k * 50, y: 200 });
  }),
  timeline('pointer', { seed: 9, end: 90000 }, (at, r) => {
    for (let i = 0; i < 150; i++) {
      const a = i / 15;
      at(1000 + i * 33, 'mouseMove', { x: Math.round(960 + 200 * Math.cos(a)), y: Math.round(540 + 200 * Math.sin(a)) });
    }
    for (const [i, b] of ['left', 'right', 'middle', 'left'].entries()) {
      at(7000 + i * 400, 'mouseDown', { button: b });
      at(7150 + i * 400, 'mouseUp', { button: b });
    }
    at(7000, 'mouseDown', { button: 'back' });
    at(9000, 'settings', settings({ keyLabels: false }));
    at(9200, 'mouseDown', { button: 'left' });
    at(9300, 'mouseUp', { button: 'left' });
    at(9500, 'settings', settings());
    for (let i = 0; i < 12; i++) at(10000 + i * 120, 'wheel', { delta: i % 3 === 0 ? -120 : 120, glass: i < 4 ? 0 : i < 8 ? 1 : -1, still: i >= 10 });
    // Gaze in window mode: in and out of the window.
    at(13000, 'settings', settings({ gaze: 'window' }));
    for (let i = 0; i < 20; i++) at(13100 + i * 40, 'cursor', { relX: -0.3 + i * 0.08, relY: 0.4, overCat: false });
    at(14000, 'settings', settings());
    // Stroking the head for 3 s: pets, then the hearts after 2 s; leaving releases.
    for (let i = 0; i < 100; i++) at(15000 + i * 33, 'cursor', { relX: 0.42 + 0.06 * Math.sin(i / 3), relY: 0.36 + r.range(-0.01, 0.01), overCat: true });
    for (let i = 0; i < 5; i++) at(18400 + i * 33, 'cursor', { relX: 0.9, relY: 0.9, overCat: false });
    // A boop on the face: hovering does not pet for its length.
    at(20000, 'catTap', { relX: 0.5, relY: 0.36 });
    for (let i = 0; i < 80; i++) at(20050 + i * 33, 'cursor', { relX: 0.45 + 0.05 * Math.sin(i / 2), relY: 0.35, overCat: true });
    // The left button held: no petting.
    at(24000, 'mouseDown', { button: 'left' });
    for (let i = 0; i < 20; i++) at(24050 + i * 33, 'cursor', { relX: 0.45 + 0.05 * Math.sin(i / 2), relY: 0.35, overCat: true });
    at(24800, 'mouseUp', { button: 'left' });
    // Over the pet, moves only count as activity.
    for (let i = 0; i < 10; i++) at(25000 + i * 33, 'mouseMove', { x: 700 + i * 3, y: 600 });
    at(25400, 'cursor', { relX: 0.95, relY: 0.95, overCat: false });
    at(26000, 'catTap', { relX: 0.5, relY: 0.7 });
    at(26500, 'catTap', { relX: 0.05, relY: 0.05 });
  }),
  timeline('pet-commands', { seed: 10, end: 120000 }, (at) => {
    const events = [
      { kind: 'emotion', emotion: 'happy' }, { kind: 'emotion', emotion: 'angry' }, { kind: 'emotion', emotion: 'happy', durationMs: 1500 },
      { kind: 'emotion', emotion: 'cross' }, { kind: 'emotion', emotion: 'boop' }, { kind: 'emotion', emotion: 'chin' },
      { kind: 'emotion', emotion: 'dizzy' }, { kind: 'emotion', emotion: 'dizzy' }, { kind: 'emotion', emotion: 'sleep' },
      { kind: 'emotion', emotion: 'wake' }, { kind: 'emotion', emotion: 'curious' }, { kind: 'emotion', emotion: 'sneeze' },
      { kind: 'emotion', emotion: 'hearts', durationMs: 4000 }, { kind: 'emotion', emotion: 'nap' }, { kind: 'emotion', emotion: 'unknown' },
      { kind: 'pet', zone: 'head', petX: 0.3 }, { kind: 'pet', zone: 'chin', petX: 0.8 }, { kind: 'pet', zone: 'head' },
      { kind: 'tap', zone: 'nose' }, { kind: 'tap', zone: 'tail' }, { kind: 'tap', zone: 'head' }, { kind: 'tap', zone: 'chin' },
      { kind: 'tap', zone: 'body' }, { kind: 'tap', zone: 'paw' }, { kind: 'callName' },
      { kind: 'drag', active: true }, { kind: 'drag', vx: 2, vy: 0 }, { kind: 'drag', vx: -2, vy: 0 }, { kind: 'drag', active: false },
    ];
    events.forEach((event, i) => at(1000 + i * 1500, 'interaction', { event }));
    // Two dizzies 1 s apart: one sound.
    at(46000, 'interaction', { event: { kind: 'emotion', emotion: 'dizzy' } });
    at(47000, 'interaction', { event: { kind: 'emotion', emotion: 'dizzy' } });
    at(50000, 'tailPat');
    // Asleep by command, then a key wakes it.
    at(52000, 'interaction', { event: { kind: 'emotion', emotion: 'sleep' } });
    tap(at, 60000, VK.Q);
    // Privacy: no boop, chin or dizzy.
    at(62000, 'privacy', { on: true });
    for (const emotion of ['boop', 'chin', 'dizzy', 'happy', 'cross']) at(62500 + ['boop', 'chin', 'dizzy', 'happy', 'cross'].indexOf(emotion) * 500, 'interaction', { event: { kind: 'emotion', emotion } });
    at(66000, 'privacy', { on: false });
  }),
  timeline('window', { seed: 11, end: 160000 }, (at) => {
    tap(at, 500, VK.A);
    // A scene is playing at 12 s: privacy ends it.
    at(14000, 'privacy', { on: true });
    tap(at, 14500, VK.S);
    at(15000, 'privacyTyping');
    at(16000, 'privacy', { on: false });
    at(16000, 'privacy', { on: false });
    // Paused (game mode) for a while, typing ignored.
    at(30000, 'pause', { on: true });
    tap(at, 30500, VK.D);
    at(31000, 'pause', { on: true });
    at(45000, 'pause', { on: false });
    // A drag that shakes: dizzy; a slow one does not.
    at(50000, 'drag', { on: true });
    for (let i = 0; i < 24; i++) at(50050 + i * 60, 'dragVelocity', { vx: i % 2 ? 2.5 : -2.5, vy: i % 5 === 0 ? 0.5 : 0 });
    for (let i = 0; i < 10; i++) at(52000 + i * 60, 'dragVelocity', { vx: 0.05, vy: 0.02 });
    at(53000, 'drag', { on: false });
    at(53100, 'dragVelocity', { vx: 2.5, vy: 0 });
    // Peeking from the left edge: the cursor and taps are turned back into the stage.
    at(56000, 'peekPreview', { edge: 'left' });
    at(57000, 'peekEdge', { edge: 'left' });
    for (let i = 0; i < 20; i++) at(57200 + i * 40, 'cursor', { relX: 0.1 + i * 0.01, relY: 0.45, overCat: i >= 5 && i < 15 });
    at(58500, 'catTap', { relX: 0.16, relY: 0.5 });
    tap(at, 59000, VK.J);
    at(60000, 'peekPreview', { edge: 'right' });
    at(60500, 'peekPreview', { edge: 'none' });
    at(61000, 'peekEdge', { edge: 'right' });
    at(70000, 'peekEdge', { edge: 'none' });
    at(71000, 'leftMouse', { on: true });
    at(71500, 'leftMouse', { on: true });
    at(72000, 'leftMouse', { on: false });
    // The collar on: a tap on it calls the cat.
    at(73000, 'collar', { on: true });
    at(73500, 'catTap', { relX: 0.5, relY: 0.5 });
    at(74000, 'collar', { on: false });
    at(74500, 'catTap', { relX: 0.5, relY: 0.5 });
    at(75000, 'settings', settings({ whiteKeyboard: true, fpsCap: 30, gaze: 'window' }));
    at(76000, 'cursor', { relX: 1.4, relY: 0.5, overCat: false });
    at(77000, 'settings', settings({ fpsCap: 60 }));
    at(78000, 'hour', { hour: 23 });
    tap(at, 79000, VK.K);
  }),
];

mkdirSync(outDir, { recursive: true });
const line = (v) => JSON.stringify(v);
for (const tl of TIMELINES) {
  const calls = run(tl);
  const chips = mouseChipColors('black', null);
  const { events, end, ...head } = tl;
  const text = [
    '{',
    `  "name": ${line(head.name)}, "seed": ${head.seed}, "hour": ${head.hour}, "reducedMotion": ${head.reducedMotion}, "end": ${end},`,
    `  "stage": ${line(head.stage)}, "screen": ${line(head.screen)}, "chipColors": ${line(chips)},`,
    '  "events": [',
    events.map((e) => `    ${line(e)}`).join(',\n'),
    '  ],',
    '  "calls": [',
    calls.map((c) => `    ${line(c)}`).join(',\n'),
    '  ]',
    '}',
    '',
  ].join('\n');
  writeFileSync(join(outDir, `${tl.name}.json`), text);
  const kinds = {};
  for (const c of calls) kinds[c.call] = (kinds[c.call] ?? 0) + 1;
  console.log(`${tl.name}: ${events.length} events, ${calls.length} calls ${line(kinds)}`);
}
