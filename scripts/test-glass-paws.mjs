import assert from 'node:assert/strict';
import test from 'node:test';
import { stepGlassPaw } from '../src/cat/glassPaws.ts';

const fresh = () => ({ u: -1, dir: -1 });
const near = (a, b) => Math.abs(a - b) < 1e-9;

test('presses at the start, lifts after 420 ms', () => {
  const st = fresh();
  const p0 = stepGlassPaw(st, 0, -1, false);
  assert.equal(p0.pressed, true);
  assert.ok(near(p0.s, 0), `${p0.s}`);
  const p210 = stepGlassPaw(st, 210, -1, false);
  assert.equal(p210.pressed, true);
  assert.ok(near(p210.s, 0.5), `${p210.s}`);
  const p420 = stepGlassPaw(st, 420, -1, false);
  assert.equal(p420.pressed, false);
  assert.ok(near(p420.s, 0), `${p420.s}`);
});

test('latches only on a new press', () => {
  const st = fresh();
  stepGlassPaw(st, 0, -1, false);
  stepGlassPaw(st, 200, 1, false);
  assert.equal(st.dir, -1);
  stepGlassPaw(st, 710, 1, false);
  assert.equal(st.dir, 1);
});

test('reduced motion holds a press', () => {
  const st = fresh();
  for (const t of [0, 123, 420, 699, 5000]) {
    const { pressed, s } = stepGlassPaw(st, t, -1, true);
    assert.equal(pressed, true);
    assert.ok(near(s, 0.5), `${s}`);
  }
});
