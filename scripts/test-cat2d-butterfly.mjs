// 2D butterfly (src/cat2d/catDrawButterfly.ts): colour pick, flap curve and drawing on a stub canvas context.
import assert from 'node:assert/strict';
import test from 'node:test';
import { BUTTERFLY_COLORS, drawButterfly2D, pickButterflyColor, wingOpen } from '../src/cat2d/catDrawButterfly.ts';
import { createFlight } from '../src/cat3d/butterfly3d.js';

test('the 3D flight module still loads', () => {
  assert.equal(typeof createFlight, 'function');
});

test('pickButterflyColor takes the colour farthest from the fur', () => {
  assert.equal(pickButterflyColor('#111111'), '#ffd23f');
  assert.equal(pickButterflyColor('#ffd23f'), '#4cc9f0');
  assert.ok(BUTTERFLY_COLORS.includes(pickButterflyColor('#fff')));
  assert.equal(pickButterflyColor('#111'), pickButterflyColor('#111111'));
  assert.ok(BUTTERFLY_COLORS.includes(pickButterflyColor('not a colour')));
});

test('wingOpen stays in [0, 1]; perched it moves gently', () => {
  for (const perched of [false, true]) {
    for (const phase of [0, 2.1]) {
      let maxStep = 0;
      for (let ms = 0; ms <= 2000; ms++) {
        const v = wingOpen(ms, perched, phase);
        assert.ok(v >= 0 && v <= 1, `${perched} ${ms} -> ${v}`);
        maxStep = Math.max(maxStep, Math.abs(wingOpen(ms + 16, perched, phase) - v));
      }
      if (perched) assert.ok(maxStep < 0.01, `perched step ${maxStep}`);
      else assert.ok(maxStep > 0.1, `flight step ${maxStep}`);
    }
  }
});

function stubContext() {
  const calls = [];
  const bad = [];
  const target = {};
  const ctx = new Proxy(target, {
    get(t, key) {
      if (key in t) return t[key];
      return (...args) => {
        calls.push(key);
        for (const a of args) if (typeof a === 'number' && !Number.isFinite(a)) bad.push(`${String(key)}(${args})`);
      };
    },
  });
  return { ctx, calls, bad };
}

test('drawButterfly2D draws, balances save/restore and stays finite', () => {
  for (const open of [0, 0.5, 1, -1, 2]) {
    const { ctx, calls, bad } = stubContext();
    drawButterfly2D(ctx, 100, 50, { open, tilt: 0.3, color: '#4cc9f0', span: 30 });
    assert.equal(calls.filter(c => c === 'save').length, calls.filter(c => c === 'restore').length);
    assert.equal(calls[0], 'save');
    assert.equal(calls.at(-1), 'restore');
    assert.ok(calls.includes('fill') && calls.includes('stroke'));
    assert.deepEqual(bad, []);
  }
});
