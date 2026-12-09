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

export const GLASS_PAD_COLOR = '#f2b3c4';
const GLASS_INK = '#1d1a1a';

// Silhouette parts in units of `size`: the sole and four toe bumps whose overlaps leave small notches on top.
const SOLE = { x: 0, y: 0.08, rx: 0.47, ry: 0.36 };
const TOE_BUMPS: ReadonlyArray<readonly [number, number, number]> = [[-0.34, -0.08, 0.17], [-0.13, -0.24, 0.18], [0.13, -0.24, 0.18], [0.34, -0.08, 0.17]];
// Toe beans: x, y, rx, ry, tilt
const BEANS: ReadonlyArray<readonly [number, number, number, number, number]> = [
  [-0.32, 0, 0.065, 0.085, -0.5], [-0.12, -0.17, 0.07, 0.1, -0.2], [0.12, -0.17, 0.07, 0.1, 0.2], [0.32, 0, 0.065, 0.085, 0.5],
];

const isDarkHex = (c: string): boolean =>
  /^#[0-9a-f]{6}$/i.test(c) &&
  parseInt(c.slice(1, 3), 16) * 0.299 + parseInt(c.slice(3, 5), 16) * 0.587 + parseInt(c.slice(5, 7), 16) * 0.114 < 90;

/** A paw seen from its sole, toes up, about `size` wide and centred on (cx, cy): a round sole with notched toes, four
 *  toe beans and a bell-shaped palm pad, all inked. A dark paw is outlined in `line` so it stays visible on dark fur.
 *  Both renderers draw the pressed paw with it. */
export function drawGlassPaw(ctx: CanvasRenderingContext2D, cx: number, cy: number, size: number, fill: string, line: string, pad = GLASS_PAD_COLOR): void {
  const X = (u: number): number => cx + u * size;
  const Y = (v: number): number => cy + v * size;
  const parts = (): void => {
    ctx.beginPath();
    ctx.ellipse(X(SOLE.x), Y(SOLE.y), SOLE.rx * size, SOLE.ry * size, 0, 0, Math.PI * 2);
    for (const [x, y, r] of TOE_BUMPS) {
      ctx.moveTo(X(x + r), Y(y));
      ctx.arc(X(x), Y(y), r * size, 0, Math.PI * 2);
    }
  };
  ctx.save();
  // Stroke the parts, then fill them over it: only the outer half of the stroke stays, tracing the union.
  ctx.strokeStyle = isDarkHex(fill) ? line : GLASS_INK;
  ctx.lineJoin = 'round';
  ctx.lineWidth = size * 0.05;
  parts();
  ctx.stroke();
  ctx.fillStyle = fill;
  parts();
  ctx.fill('nonzero');
  ctx.fillStyle = pad;
  ctx.lineWidth = size * 0.022;
  for (const [x, y, rx, ry, tilt] of BEANS) {
    ctx.beginPath();
    ctx.ellipse(X(x), Y(y), rx * size, ry * size, tilt, 0, Math.PI * 2);
    ctx.fill();
    ctx.stroke();
  }
  // Palm pad: a domed top, two soft lobes and a shallow notch underneath
  ctx.beginPath();
  ctx.moveTo(X(-0.22), Y(0.24));
  ctx.bezierCurveTo(X(-0.24), Y(0.1), X(-0.1), Y(0.02), X(0), Y(0.02));
  ctx.bezierCurveTo(X(0.1), Y(0.02), X(0.24), Y(0.1), X(0.22), Y(0.24));
  ctx.bezierCurveTo(X(0.21), Y(0.31), X(0.14), Y(0.32), X(0.08), Y(0.29));
  ctx.bezierCurveTo(X(0.04), Y(0.27), X(-0.04), Y(0.27), X(-0.08), Y(0.29));
  ctx.bezierCurveTo(X(-0.14), Y(0.32), X(-0.21), Y(0.31), X(-0.22), Y(0.24));
  ctx.closePath();
  ctx.fill();
  ctx.stroke();
  ctx.restore();
}
