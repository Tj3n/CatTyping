import assert from 'node:assert/strict';
import test from 'node:test';
import { stepGlassPaw } from '../src/cat/glassPaws.ts';

const fresh = () => ({ u: -1, dir: -1 });
const near = (a, b) => Math.abs(a - b) < 1e-9;

test('left presses first, right half a cycle later', () => {
  const l = fresh();
  const r = fresh();
  const l0 = stepGlassPaw(l, 0, 'L', -1, false);
  assert.equal(l0.pressed, true);
  assert.ok(near(l0.s, 0), `${l0.s}`);
  const r0 = stepGlassPaw(r, 0, 'R', -1, false);
  assert.equal(r0.pressed, true);
  assert.ok(near(r0.s, 5 / 6), `${r0.s}`);
  const l420 = stepGlassPaw(l, 420, 'L', -1, false);
  assert.equal(l420.pressed, false);
  assert.ok(near(l420.s, 0), `${l420.s}`);
});

test('latches only on a new press', () => {
  const st = fresh();
  stepGlassPaw(st, 0, 'L', -1, false);
  stepGlassPaw(st, 200, 'L', 1, false);
  assert.equal(st.dir, -1);
  stepGlassPaw(st, 710, 'L', 1, false);
  assert.equal(st.dir, 1);
});

test('reduced motion holds a press', () => {
  const st = fresh();
  for (const t of [0, 123, 420, 699, 5000]) {
    for (const side of ['L', 'R']) {
      const { pressed, s } = stepGlassPaw(st, t, side, -1, true);
      assert.equal(pressed, true);
      assert.ok(near(s, 0.5), `${s}`);
    }
  }
});
