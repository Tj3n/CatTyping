import assert from 'node:assert/strict';
import test from 'node:test';
import { Annoyance } from '../src/cat/annoyance.ts';
import { tailTakesKey } from '../src/cat/tailKeyTypes.ts';

const BASE = {
  isSpace: false, onTailHalf: true, pawKeysHeld: 0,
  tailPawBusy: false, mousing: false, keysLastSecond: 0,
};
const ctx = (over) => ({ ...BASE, ...over });

test('tailTakesKey follows the K30 rule', () => {
  assert.equal(tailTakesKey('off', ctx({ isSpace: true, keysLastSecond: 10, pawKeysHeld: 2 })), false);

  // Fast typing: the tail presses Space.
  assert.equal(tailTakesKey('smart', ctx({ isSpace: true, onTailHalf: false, keysLastSecond: 6 })), true);
  assert.equal(tailTakesKey('smart', ctx({ isSpace: true, onTailHalf: false, keysLastSecond: 5 })), false);

  // Third hand: both paws hold a key.
  assert.equal(tailTakesKey('smart', ctx({ pawKeysHeld: 2 })), true);
  assert.equal(tailTakesKey('smart', ctx({ pawKeysHeld: 2, onTailHalf: false })), false);
  assert.equal(tailTakesKey('smart', ctx({ pawKeysHeld: 2, isSpace: true, onTailHalf: false })), true);
  assert.equal(tailTakesKey('smart', ctx({ pawKeysHeld: 1 })), false);

  // Third hand: one paw on the mouse, the other just typed.
  assert.equal(tailTakesKey('smart', ctx({ mousing: true, tailPawBusy: true })), true);
  assert.equal(tailTakesKey('smart', ctx({ mousing: true, tailPawBusy: false })), false);
  assert.equal(tailTakesKey('smart', ctx({ mousing: false, tailPawBusy: true })), false);

  // A slow, single key stays with the paws.
  assert.equal(tailTakesKey('smart', ctx({})), false);
});

// K31: the annoyance rules both cats share, stepped at 16 ms frames like the 2D engine.
const FRAME = 16;
const DT = FRAME / 1000;

test('mash turns cross', () => {
  const a = new Annoyance();
  const keys = [];
  for (let i = 0; i < 10; i++) {
    keys.push(1000 + i * 20);
    a.onKeyDown(keys.at(-1), keys);
  }
  assert.ok(Math.abs(a.level - 0.96) < 1e-9, `level ${a.level}`);
  assert.equal(a.step(1180 + FRAME, DT, keys, FRAME, false), 'cross');
  assert.equal(a.cross, true);
});

test('14 keys a second turns cross after a few seconds', () => {
  const a = new Annoyance();
  const keys = [];
  let nextKey = 0;
  let crossAt = null;
  for (let now = 0; now < 12_000 && crossAt === null; now += FRAME) {
    if (now >= nextKey) {
      keys.push(now);
      a.onKeyDown(now, keys);
      nextKey += 1000 / 14;
    }
    if (a.step(now, DT, keys, now - keys.at(-1), false) === 'cross') crossAt = now;
  }
  assert.ok(crossAt !== null && crossAt >= 4000 && crossAt <= 8000, `cross at ${crossAt} ms`);
});

test('cross calms on schedule', () => {
  const a = new Annoyance();
  a.force(0);
  let calmAt = null;
  for (let now = FRAME; now < 12_000 && calmAt === null; now += FRAME) {
    if (a.step(now, DT, [], Infinity, false) === 'calm') calmAt = now;
  }
  // 2.2 s before cooling starts, then 0.74 / 0.15 s down to 0.26.
  assert.ok(calmAt !== null && calmAt >= 7000 && calmAt <= 7300, `calm at ${calmAt} ms`);
});

test('steady typing keeps cross', () => {
  const a = new Annoyance();
  a.force(0);
  const keys = [];
  let nextKey = 200;
  for (let now = FRAME; now < 10_000; now += FRAME) {
    if (now >= nextKey) {
      keys.push(now);
      a.onKeyDown(now, keys);
      nextKey += 200;
    }
    const msSinceKey = keys.length ? now - keys.at(-1) : Infinity;
    assert.equal(a.step(now, DT, keys, msSinceKey, false), null, `flip at ${now} ms`);
  }
  assert.equal(a.cross, true);
});

test('annoyance suppressed while paused', () => {
  const a = new Annoyance();
  a.force(0);
  assert.equal(a.step(FRAME, DT, [], Infinity, true), 'calm');
  assert.equal(a.cross, false);
  assert.ok(Math.abs(a.level - (1 - 0.35 * DT)) < 1e-9);
  // Still above the cross mark, but suppressed: no flip, and it keeps falling 0.35 a second.
  assert.equal(a.step(FRAME + 1000, 1, [], Infinity, true), null);
  assert.ok(Math.abs(a.level - (1 - 0.35 * DT - 0.35)) < 1e-9);
  a.reset();
  assert.equal(a.level, 0);
  assert.equal(a.cross, false);
});
