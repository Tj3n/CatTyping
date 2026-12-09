// The model parity timelines: the handle calls the adapter makes (cat3dEngine.ts), at ms from the model's creation.
// setInput args are arrays (sets in the model).
import { Rng } from './env.mjs';

export const STAGE = { w: 420, h: 440 };
/** cat3dEngine.ts INITIAL_OPTIONS. */
export const INITIAL_OPTIONS = {
  showKeyboard: true, showMouse: true, followKeys: true, holdKeys: true, keyLabels: true, everywhere: true,
  outline: true, sleepMs: 150000, autoActs: false,
};

function timeline(name, o, fill) {
  const calls = [];
  const held = { keys: [], buttons: [], tail: [] };
  const at = (t, call, ...args) => calls.push({ t: Math.round(t), call, args });
  const input = (t) => at(t, 'setInput', [...held.keys], [...held.buttons], [...held.tail]);
  const api = {
    at,
    down(t, code, tail = false) {
      held.keys.push(code);
      if (tail) held.tail.push(code);
      input(t);
    },
    up(t, code) {
      held.keys = held.keys.filter((k) => k !== code);
      held.tail = held.tail.filter((k) => k !== code);
      input(t);
    },
    tap(t, code, ms = 80, tail = false) {
      api.down(t, code, tail);
      api.up(t + ms, code);
    },
    press(t, button) {
      held.buttons.push(button);
      input(t);
    },
    release(t, button) {
      held.buttons = held.buttons.filter((b) => b !== button);
      input(t);
    },
    move(t, x, y) {
      at(t, 'pointerMoved', x, y);
      at(t, 'mouseMoved');
    },
  };
  fill(api, new Rng(o.seed + 2000));
  calls.sort((a, b) => a.t - b.t);
  return { name, seed: o.seed, reducedMotion: o.reducedMotion ?? false, stage: STAGE, options: o.options ?? {}, end: o.end, calls };
}

const LEFT = ['KeyA', 'KeyS', 'KeyD', 'KeyF', 'KeyE', 'KeyR', 'KeyW', 'KeyG'];
const RIGHT = ['KeyJ', 'KeyK', 'KeyL', 'KeyI', 'KeyO', 'KeyU', 'KeyP', 'Semicolon'];

export const TIMELINES = [
  // Awake: typing on both halves, held keys, the pointer (screen moves and the window gaze), buttons and the wheel.
  // It ends before the cursor near the head sets off a pounce (14.2 s; the acts timeline has it).
  timeline('awake', { seed: 21, end: 14000 }, (a, r) => {
    for (let i = 0; i < 40; i++) a.tap(400 + i * 150 + r.range(0, 40), i % 2 ? LEFT[i % 8] : RIGHT[i % 8], 50 + r.range(0, 50));
    a.down(6600, 'KeyJ');
    a.down(6650, 'KeyK');
    a.tap(6800, 'KeyF', 120);
    a.up(7300, 'KeyJ');
    a.up(7320, 'KeyK');
    a.tap(7600, 'Space', 90);
    for (let i = 0; i < 60; i++) {
      const g = i / 9;
      a.move(8000 + i * 33, 960 + 260 * Math.cos(g), 540 + 200 * Math.sin(g));
      a.at(8000 + i * 33, 'lookAt', 0.6 * Math.cos(g), -0.4 + 0.5 * Math.sin(g));
    }
    a.press(8500, 'left');
    a.release(8700, 'left');
    a.press(9000, 'right');
    a.release(9150, 'right');
    a.press(9400, 'middle');
    a.release(9500, 'middle');
    for (let i = 0; i < 6; i++) a.at(10200 + i * 120, 'wheel', i % 3 ? 120 : -120, 0, false);
    a.tap(11000, 'Space', 70);
    a.tap(11200, 'KeyQ', 70);
    for (let i = 0; i < 20; i++) a.at(12000 + i * 40, 'lookAt', -0.8 + i * 0.08, 0.2);
  }),
];
