import assert from 'node:assert/strict';
import test from 'node:test';
import { PUSH_FALL_MS, pushBeats } from '../src/cat3d/catScenes.ts';

test('pushBeats: under 25 s, nudges and the stare between them follow the scene length, with no pull back', () => {
  assert.deepEqual(pushBeats(15_000), { nudges: 3, pauseMs: 1_300, firstAt: 3_000, strokes: [] });
  assert.equal(pushBeats(22_000).nudges, 4);
  assert.deepEqual(pushBeats(24_999), { nudges: 4, pauseMs: 3_000, firstAt: 3_000, strokes: [] });
});

test('pushBeats: from 25 s it goes partly out and back first, and the fall, peer and look back still fit', () => {
  for (const [len, nudges] of [[25_000, 2], [27_000, 2], [27_100, 3], [30_000, 3]]) {
    const b = pushBeats(len);
    assert.equal(b.nudges, nudges, `${len}`);
    assert.deepEqual(b.strokes.map((s) => [s.from, s.to]), [[0, 0.5], [0.5, 1], [1, 0.55], [0.55, 0.1]]);
    assert.ok(b.pauseMs >= 1000 && b.pauseMs <= 3000, `${len}: pause ${b.pauseMs}`);
    // Each stroke lands (350 ms) after the 1.5 s look at the keyboard or the previous stroke's lift (400 ms).
    let free = 1500;
    for (const s of b.strokes) {
      assert.ok(s.at - 350 >= free, `${len}: stroke at ${s.at}`);
      free = s.at + s.ms + 400;
    }
    assert.ok(b.firstAt - 350 >= free, `${len}: first nudge at ${b.firstAt}`);
    const willMs = b.strokes[2].at - (b.strokes[1].at + b.strokes[1].ms + 400);
    assert.ok(willMs >= 1500 && willMs <= 2000, `${len}: "will I?" stare ${willMs}`);
    // The hard push ends, then the fall (at most PUSH_FALL_MS), the 2 s peer and the 1.2 s look back end in time.
    const pushEnd = b.firstAt + (b.nudges - 1) * (1000 + 400 + b.pauseMs) + 700;
    assert.ok(pushEnd + PUSH_FALL_MS + 2000 + 1200 <= len + 1e-6, `${len}: push ends at ${pushEnd}`);
  }
});
