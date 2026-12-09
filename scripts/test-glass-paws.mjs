import assert from 'node:assert/strict';
import test from 'node:test';
import { stepGlassPaw } from '../src/cat/glassPaws.ts';

const fresh = () => ({ u: -1, dir: -1 });
const near = (a, b) => Math.abs(a - b) < 1e-9;

test('presses at the start, lifts after 600 ms', () => {
  const st = fresh();
  const p0 = stepGlassPaw(st, 0, -1, false);
  assert.equal(p0.pressed, true);
  assert.ok(near(p0.s, 0), `${p0.s}`);
  const p300 = stepGlassPaw(st, 300, -1, false);
  assert.equal(p300.pressed, true);
  assert.ok(near(p300.s, 0.5), `${p300.s}`);
  const p600 = stepGlassPaw(st, 600, -1, false);
  assert.equal(p600.pressed, false);
  assert.ok(near(p600.s, 0), `${p600.s}`);
});

test('latches only on a new press', () => {
  const st = fresh();
  stepGlassPaw(st, 0, -1, false);
  stepGlassPaw(st, 200, 1, false);
  assert.equal(st.dir, -1);
  stepGlassPaw(st, 1010, 1, false);
  assert.equal(st.dir, 1);
});

test('reduced motion holds a press', () => {
  const st = fresh();
  for (const t of [0, 123, 600, 999, 5000]) {
    const { pressed, s } = stepGlassPaw(st, t, -1, true);
    assert.equal(pressed, true);
    assert.ok(near(s, 0.5), `${s}`);
  }
});
