// K36 idle scenes for the 2D cat: which scene plays next and for how long, and the keyboard push's beats.
import { SCENE_GAP_MAX_MS, SCENE_GAP_MIN_MS, SCENE_MAX_MS, SCENE_MIN_MS } from './cat3d/cat3dMap.ts';

export type Scene2dKind = 'butterfly' | 'pushKeyboard';

/** The next scene, given `roomMs` until it must end (null: no room for one). Same maths as the 3D adapter's startScene. */
export function planScene(
  roomMs: number,
  keyboardOk: boolean,
  rKind: number,
  rLen: number,
  rGap: number,
): { kind: Scene2dKind; len: number; gap: number } | null {
  if (roomMs < SCENE_MIN_MS) return null;
  return {
    kind: rKind < 0.5 || !keyboardOk ? 'butterfly' : 'pushKeyboard',
    len: Math.round(SCENE_MIN_MS + rLen * (Math.min(SCENE_MAX_MS, roomMs) - SCENE_MIN_MS)),
    gap: Math.round(SCENE_GAP_MIN_MS + rGap * (SCENE_GAP_MAX_MS - SCENE_GAP_MIN_MS)),
  };
}

/** Nudges in a push scene `lenMs` long (the last one is the hard push) and the stare between them, as in the 3D stepper. */
export function pushBeats(lenMs: number): { nudges: number; pauseMs: number } {
  const nudges = lenMs < 20_000 ? 3 : lenMs < 25_000 ? 4 : 5;
  const pauseMs = Math.min(3000, Math.max(1000, (lenMs - 7200 - 1400 * nudges - 1000) / (nudges - 1)));
  return { nudges, pauseMs };
}
