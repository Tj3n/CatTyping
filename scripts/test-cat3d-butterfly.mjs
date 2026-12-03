// Flight logic of the idle-scene butterfly (src/cat3d/butterfly3d.js). The mesh needs THREE, so only its export is checked.
import assert from 'node:assert/strict';
import test from 'node:test';
import { createButterflyMesh, createFlight, dodgeFlight, landFlight, leaveFlight, stepFlight } from '../src/cat3d/butterfly3d.js';

const BOX = { x0: -1.2, x1: 1.2, y0: 1.6, y1: 3.0, z0: 0.6, z1: 1.5 };
const OUTSIDE_X = 2.6;
const DT = 1 / 30;

function seeded(seed = 7) {
  let s = seed;
  return () => (s = s * 16807 % 2147483647) / 2147483647;
}

function run(f, seconds, rand, each) {
  for (let i = 0; i < Math.round(seconds / DT); i++) {
    stepFlight(f, DT, rand);
    if (each) each(f);
  }
}

function wandering(rand) {
  const f = createFlight(rand, BOX, 1, OUTSIDE_X);
  run(f, 5, rand);
  assert.equal(f.mode, 'wander');
  return f;
}

test('starts outside on its side', () => {
  const rand = seeded();
  const right = createFlight(rand, BOX, 1, OUTSIDE_X);
  const left = createFlight(rand, BOX, -1, OUTSIDE_X);
  assert.ok(right.pos.x >= OUTSIDE_X);
  assert.ok(left.pos.x <= -OUTSIDE_X);
  assert.equal(right.mode, 'enter');
  assert.equal(right.done, false);
  assert.ok(right.pos.y >= BOX.y0 && right.pos.y <= BOX.y1);
});

test('enters, then wanders inside the box', () => {
  for (const [side, seed] of [[1, 7], [-1, 7], [1, 11], [-1, 23], [1, 99], [-1, 12345]]) {
    const rand = seeded(seed);
    const f = createFlight(rand, BOX, side, OUTSIDE_X);
    run(f, 5, rand);
    assert.equal(f.mode, 'wander');
    const m = 0.25;
    run(f, 30, rand, g => {
      assert.ok(g.pos.x >= BOX.x0 - m && g.pos.x <= BOX.x1 + m, `x ${g.pos.x}`);
      assert.ok(g.pos.y >= BOX.y0 - m && g.pos.y <= BOX.y1 + m, `y ${g.pos.y}`);
      assert.ok(g.pos.z >= BOX.z0 - m && g.pos.z <= BOX.z1 + m, `z ${g.pos.z}`);
    });
  }
});

test('dodge goes up and away', () => {
  const rand = seeded();
  const f = wandering(rand);
  const { x, y } = f.pos;
  dodgeFlight(f, x - 0.3, rand);
  assert.equal(f.mode, 'wander');
  run(f, 0.3, rand);
  assert.ok(f.pos.y > y, `y ${y} -> ${f.pos.y}`);
  assert.ok(f.pos.x > x, `x ${x} -> ${f.pos.x}`);
});

test('lands and stays perched', () => {
  const rand = seeded();
  const f = wandering(rand);
  const point = { x: 0, y: 2.2, z: 1.0 };
  landFlight(f, point);
  assert.equal(f.mode, 'land');
  run(f, 4, rand);
  assert.equal(f.mode, 'perch');
  assert.ok(Math.hypot(f.pos.x - point.x, f.pos.y - point.y, f.pos.z - point.z) < 0.03);
  run(f, 1, rand, g => {
    assert.equal(g.pos.x, g.target.x);
    assert.equal(g.pos.y, g.target.y);
    assert.equal(g.pos.z, g.target.z);
  });
});

test('perch follows a moving target, dodge leaves the perch', () => {
  const rand = seeded();
  const f = wandering(rand);
  landFlight(f, { x: 0, y: 2.2, z: 1.0 });
  run(f, 4, rand);
  f.target.x = 0.4;
  stepFlight(f, DT, rand);
  assert.equal(f.pos.x, 0.4);
  dodgeFlight(f, 0.1, rand);
  assert.equal(f.mode, 'wander');
});

test('leaves the frame', () => {
  for (const side of [1, -1]) {
    const rand = seeded();
    const f = createFlight(rand, BOX, side, OUTSIDE_X);
    run(f, 5, rand);
    leaveFlight(f);
    assert.equal(f.mode, 'exit');
    run(f, 6, rand);
    assert.equal(f.done, true);
    assert.ok(Math.abs(f.pos.x) > OUTSIDE_X);
  }
});

test('mesh builder is exported with (THREE, color)', () => {
  assert.equal(typeof createButterflyMesh, 'function');
  assert.equal(createButterflyMesh.length, 2);
});
