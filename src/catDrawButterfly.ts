// Butterfly for the 2D cat's idle scene: drawing, colour choice and wing-flap curve. Pure, no state.
// Erasable TypeScript only, so `node --test` can run it directly.

export const BUTTERFLY_COLORS = ['#ff9f1c', '#4cc9f0', '#ffd23f', '#f15bb5'] as const;

const TAU = Math.PI * 2;
const FLIGHT_HZ = 6;
const PERCH_HZ = 0.6;
const PERCH_AMP = 0.15; // keeps the perched change under 0.01 per 16 ms
const BODY = '#2b2118';

/** `#rgb` or `#rrggbb` to [r, g, b]; null when it is neither. */
function parseHex(hex: string): [number, number, number] | null {
  const m = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(hex.trim());
  if (!m) return null;
  const h = m[1].length === 3 ? m[1].replace(/./g, '$&$&') : m[1];
  const n = parseInt(h, 16);
  return [n >> 16, (n >> 8) & 255, n & 255];
}

/** The butterfly colour farthest in RGB from the cat's fur; an unreadable fur counts as black. */
export function pickButterflyColor(furHex: string): string {
  const [fr, fg, fb] = parseHex(furHex) ?? [0, 0, 0];
  let best: string = BUTTERFLY_COLORS[0];
  let bestD = -1;
  for (const c of BUTTERFLY_COLORS) {
    const [r, g, b] = parseHex(c)!;
    const d = (r - fr) ** 2 + (g - fg) ** 2 + (b - fb) ** 2;
    if (d > bestD) { bestD = d; best = c; }
  }
  return best;
}

/** How far the wings are open, 0 closed to 1 open. About 6 Hz in flight; a gentle 0.6 Hz when perched. `phase` in radians. */
export function wingOpen(nowMs: number, perched: boolean, phase: number): number {
  const t = nowMs / 1000;
  return perched
    ? 0.6 + PERCH_AMP * Math.cos(TAU * PERCH_HZ * t + phase)
    : 0.5 + 0.5 * Math.cos(TAU * FLIGHT_HZ * t + phase);
}

/** Wing edge colour: `color` mixed 40 % toward black. */
function edgeColor(color: string): string {
  const rgb = parseHex(color);
  return rgb ? `rgb(${rgb.map(v => Math.round(v * 0.6)).join(',')})` : BODY;
}

/**
 * A butterfly seen from the front and above, centred on (x, y).
 * `open` 0..1 narrows the wings (never fully flat), `tilt` rotates the whole butterfly in radians,
 * `span` is the full wingspan in px when open.
 */
export function drawButterfly2D(
  ctx: CanvasRenderingContext2D, x: number, y: number,
  o: { open: number; tilt: number; color: string; span: number },
): void {
  const s = o.span / 2;
  const w = 0.15 + 0.85 * Math.min(1, Math.max(0, o.open));
  ctx.save();
  ctx.translate(x, y);
  ctx.rotate(o.tilt);
  ctx.lineJoin = 'round';
  ctx.lineWidth = Math.max(1, o.span * 0.05);
  ctx.strokeStyle = edgeColor(o.color);

  const ellipse = (cx: number, cy: number, rx: number, ry: number, fill: string, stroke: boolean) => {
    ctx.beginPath();
    ctx.ellipse(cx, cy, rx, ry, 0, 0, TAU);
    ctx.fillStyle = fill;
    ctx.fill();
    if (stroke) ctx.stroke();
  };
  for (let side = -1; side <= 1; side += 2) {
    ellipse(side * 0.36 * s * w, 0.3 * s, 0.3 * s * w, 0.3 * s, o.color, true); // lower wing
    ellipse(side * 0.52 * s * w, -0.22 * s, 0.48 * s * w, 0.42 * s, o.color, true); // upper wing
    ellipse(side * 0.62 * s * w, -0.28 * s, 0.1 * s * w, 0.1 * s, 'rgba(255,255,255,0.85)', false); // pale spot
  }

  ellipse(0, 0.05 * s, Math.max(1, 0.08 * s), 0.38 * s, BODY, false);
  ctx.strokeStyle = BODY;
  ctx.lineWidth = 1;
  ctx.beginPath();
  for (let side = -1; side <= 1; side += 2) {
    ctx.moveTo(0, -0.3 * s);
    ctx.lineTo(side * 0.22 * s, -0.7 * s);
  }
  ctx.stroke();
  ctx.restore();
}
