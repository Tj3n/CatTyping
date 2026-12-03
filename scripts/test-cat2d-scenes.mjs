import assert from 'node:assert/strict';
import test from 'node:test';
import { planScene, pushBeats } from '../src/cat2dScenes.ts';

test('planScene: kind from one draw, length and gap from the other two', () => {
  assert.deepEqual(planScene(30_000, true, 0.2, 0, 0), { kind: 'butterfly', len: 15_000, gap: 20_000 });
  assert.deepEqual(planScene(30_000, true, 0.7, 1, 1), { kind: 'pushKeyboard', len: 30_000, gap: 40_000 });
});

test('planScene: no scene without 15 s of room; the room caps the length', () => {
  assert.equal(planScene(14_999, true, 0, 0, 0), null);
  assert.equal(planScene(20_000, true, 0.5, 1, 0).len, 20_000);
});

test('planScene: the butterfly replaces the push when the keyboard is not there', () => {
  assert.equal(planScene(30_000, false, 0.9, 0.5, 0.5).kind, 'butterfly');
});

test('pushBeats: nudges and the stare between them follow the scene length', () => {
  assert.deepEqual(pushBeats(15_000), { nudges: 3, pauseMs: 1_300 });
  assert.equal(pushBeats(22_000).nudges, 4);
  assert.deepEqual(pushBeats(30_000), { nudges: 5, pauseMs: 3_000 });
});
