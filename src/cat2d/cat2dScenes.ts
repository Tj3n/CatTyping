// K36 idle scenes for the 2D cat: which scene plays next and for how long, and the keyboard push's beats.
import { SCENE_GAP_MAX_MS, SCENE_GAP_MIN_MS, SCENE_MAX_MS, SCENE_MIN_MS } from '../cat3d/cat3dMap.ts';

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

/** Push scenes this long first push the keyboard partly out and pull it back, then push it out until it falls. */
export const PUSH_PULL_MIN_MS = 25_000;
/** What a long scene leaves for the slide, tip and fall after the hard push. Simulated at 60 fps from where the long
 *  plan's push ends: 3D 1.3–2.3 s; 2D 3.8–4.2 s in the default layouts, up to 5.8 s in the 98 and 108 key ones, which
 *  then cut the peer and look-back short (the keyboard is gone by then, so it never snaps home). */
export const PUSH_FALL_MS = 4500;

/** One paw stroke of a long scene's partial push and pull back: it lands 350 ms before `at`, slides the keyboard from
 *  `from` to `to` (fractions of the partial push's distance) in `ms`, and lifts off in the next 400 ms. */
export interface PushStroke {
  at: number;
  ms: number;
  from: number;
  to: number;
}

/** Beats of a push scene `lenMs` long, as in the 3D stepper: `nudges` (the last one is the hard push) with a stare of
 *  `pauseMs` between them, the first one starting `firstAt` ms in, after the long scenes' `strokes` (else none). */
export function pushBeats(lenMs: number): { nudges: number; pauseMs: number; firstAt: number; strokes: PushStroke[] } {
  if (lenMs < PUSH_PULL_MIN_MS) {
    const nudges = lenMs < 20_000 ? 3 : 4;
    const pauseMs = Math.min(3000, Math.max(1000, (lenMs - 7200 - 1400 * nudges - 1000) / (nudges - 1)));
    return { nudges, pauseMs, firstAt: 3000, strokes: [] };
  }
  // Look at the keyboard and the viewer 3 s; two nudges (slide 1 s, lift 0.4 s) push it partly out; a 1.8 s "will I?"
  // stare; two slow 1.4 s pulls 0.5 s apart drag it back near home; a 1.2 s stare; then the nudges and the 0.7 s hard
  // push, the fall, the 2 s peer and the 1.2 s look back. What is left goes to the stares between nudges.
  const free = lenMs - 3000 - 2 * 1400 - 1800 - 2 * 1800 - 500 - 1200 - 700 - PUSH_FALL_MS - 3200;
  const nudges = free >= 2 * 1400 + 3 * 1000 ? 3 : 2;
  const pauseMs = Math.min(3000, (free - 1400 * (nudges - 1)) / nudges);
  const out2 = 3000 + 1400 + pauseMs;
  const pull1 = out2 + 1400 + 1800;
  const pull2 = pull1 + 1800 + 500;
  const strokes = [
    { at: 3000, ms: 1000, from: 0, to: 0.5 },
    { at: out2, ms: 1000, from: 0.5, to: 1 },
    { at: pull1, ms: 1400, from: 1, to: 0.55 },
    { at: pull2, ms: 1400, from: 0.55, to: 0.1 },
  ];
  return { nudges, pauseMs, firstAt: pull2 + 1800 + 1200, strokes };
}
