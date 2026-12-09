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

export const GLASS_PAD_COLOR = '#f2a0b0';

const PAW_TOES: ReadonlyArray<readonly [number, number]> = [[-0.3, -0.22], [-0.11, -0.36], [0.11, -0.36], [0.3, -0.22]];

/** A paw seen from its sole, toes up, filling about a `size` square centred on (cx, cy): scalloped toes, four toe
 *  beans and a lobed palm pad. Both renderers draw the pressed paw with it. */
export function drawGlassPaw(ctx: CanvasRenderingContext2D, cx: number, cy: number, size: number, fill: string, line: string, pad = GLASS_PAD_COLOR): void {
  const circle = (x: number, y: number, r: number): void => {
    ctx.beginPath();
    ctx.arc(cx + x * size, cy + y * size, r * size, 0, Math.PI * 2);
  };
  const shapes: Array<[number, number, number]> = [[0, 0.12, 0.36], ...PAW_TOES.map(([x, y]): [number, number, number] => [x, y, 0.15])];
  ctx.save();
  // Stroke every part first, then fill them all: the outline traces the union, toes scalloped.
  ctx.strokeStyle = line;
  ctx.lineWidth = size * 0.09;
  for (const [x, y, r] of shapes) {
    circle(x, y, r);
    ctx.stroke();
  }
  ctx.fillStyle = fill;
  for (const [x, y, r] of shapes) {
    circle(x, y, r);
    ctx.fill();
  }
  // Clefts between the toes
  ctx.lineWidth = size * 0.03;
  ctx.lineCap = 'round';
  for (let i = 0; i < PAW_TOES.length - 1; i++) {
    const x = (PAW_TOES[i][0] + PAW_TOES[i + 1][0]) / 2;
    const y = Math.max(PAW_TOES[i][1], PAW_TOES[i + 1][1]) + 0.08;
    ctx.beginPath();
    ctx.moveTo(cx + x * size, cy + y * size);
    ctx.lineTo(cx + x * 0.9 * size, cy + (y + 0.07) * size);
    ctx.stroke();
  }
  ctx.fillStyle = pad;
  for (const [x, y] of PAW_TOES) {
    ctx.beginPath();
    ctx.ellipse(cx + x * size, cy + (y + 0.02) * size, 0.085 * size, 0.075 * size, 0, 0, Math.PI * 2);
    ctx.fill();
  }
  // Palm pad: a round top over three lobes
  ctx.beginPath();
  ctx.ellipse(cx, cy + 0.14 * size, 0.2 * size, 0.15 * size, 0, 0, Math.PI * 2);
  ctx.fill();
  for (const [x, y] of [[-0.11, 0.22], [0, 0.25], [0.11, 0.22]]) {
    circle(x, y, 0.085);
    ctx.fill();
  }
  ctx.fillStyle = 'rgba(255, 255, 255, 0.45)';
  circle(-0.07, 0.09, 0.045);
  ctx.fill();
  ctx.restore();
}
