// Scrolling the window behind the cat: both front paws press the glass and slide in the scroll direction,
// half a cycle apart so one paw is always on the glass. Shared by the 3D model and the 2D engine.

export type GlassDir = -1 | 0 | 1;
export const GLASS_HOLD_MS = 600;
export const GLASS_PERIOD_MS = 700;
export const GLASS_PRESS = 0.6;

export interface GlassPawState { u: number; dir: -1 | 1 } // start: { u: -1, dir: -1 }

/** Moves one paw to `t` ms into the glass run. Pressed: sliding along the glass, s 0..1. Lifted: returning, s 0..1. A paw takes `dir` only when a new press starts. */
export function stepGlassPaw(st: GlassPawState, t: number, side: 'L' | 'R', dir: -1 | 1, reducedMotion: boolean): { pressed: boolean; s: number } {
  const u = reducedMotion ? 0.3 : (t / GLASS_PERIOD_MS + (side === 'R' ? 0.5 : 0)) % 1;
  // u falling back means the cycle wrapped: a new press, so a mid-stroke direction flip waits for it.
  if (st.u < 0 || u < st.u) st.dir = dir;
  st.u = u;
  return u < GLASS_PRESS
    ? { pressed: true, s: u / GLASS_PRESS }
    : { pressed: false, s: (u - GLASS_PRESS) / (1 - GLASS_PRESS) };
}
