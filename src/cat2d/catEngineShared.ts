import type { GlassPawState } from '../cat/glassPaws';

export interface Vec2 {
  x: number;
  y: number;
}

// Exact measured pixel silhouette half-width profile from original video 0.3s (compact chubby sitting cat!)
// t = 0.0 (ear tips) -> t = 1.0 (bottom base flush on keyboard)
export const BODY_SLICES: Array<{ t: number; hw: number }> = [
  { t: 0.12, hw: 49 }, // forehead / ear base
  { t: 0.21, hw: 56 }, // eye line
  { t: 0.30, hw: 60 }, // chubby cheeks widest
  { t: 0.38, hw: 52 }, // gentle neck indent
  { t: 0.47, hw: 54 }, // upper chest
  { t: 0.57, hw: 62 }, // mid chest
  { t: 0.68, hw: 70 }, // plump belly
  { t: 0.79, hw: 73 }, // widest soft thighs!
  { t: 0.90, hw: 69 }, // lower thigh curve
  { t: 0.97, hw: 58 }, // tapers softly inward at base!
  { t: 1.00, hw: 46 }, // cozy bottom rest
];

// Whiskers fitted on the reference clip (top to bottom): chord droop 7 / 21 / 30 degrees, and each
// one bows up by WHISKER_BOW * length / 2 (flat at the root, drooping toward the tip).
// Used by both the built-in and the custom-skin renderers.
const WHISKER_TILT = [7, 21, 30].map((deg) => Math.tan((deg * Math.PI) / 180));
const WHISKER_BOW = [0.1, 0.18, 0.11];

/** Strokes whisker `i` (0 = top) from its root at (x, y) outward; dir -1 = left, +1 = right. */
export function strokeWhisker(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  dir: -1 | 1,
  len: number,
  i: number,
): void {
  const tilt = WHISKER_TILT[i];
  ctx.beginPath();
  ctx.moveTo(x, y);
  ctx.quadraticCurveTo(x + dir * len * 0.5, y + len * (tilt * 0.5 - WHISKER_BOW[i]), x + dir * len, y + len * tilt);
  ctx.stroke();
}

export interface SmearFrame {
  sx: number;
  sy: number;
  px: number;
  py: number;
  alpha: number;
}

export type PawMode = 'idle' | 'curled' | 'poke' | 'mouse' | 'gamepad' | 'privacy' | 'groom' | 'stretch' | 'knead' | 'scruff' | 'peek' | 'swat' | 'push' | 'glass';

export interface PawState {
  side: 'left' | 'right';
  shoulderNormY: number; // vertical fraction along spine (0=ear tips, 1=base)
  shoulderHalfX: number;
  pos: Vec2;
  vel: Vec2;
  target: Vec2;
  mode: PawMode;
  idleWeight: number;
  curlWeight: number;
  pokeTime: number;
  impactSquash: number;
  lastActiveAt: number;
  smears: SmearFrame[];
  glass: GlassPawState;
  /** Size of the glass paw, set with its target (smaller low on the glass and while lifted). */
  glassScale: number;
}

function parseHexRgb(color: string): [number, number, number] | null {
  const c = color.trim();
  const hex = c.match(/^#([0-9a-f]{3}|[0-9a-f]{6})$/i);
  if (hex) {
    let h = hex[1];
    if (h.length === 3) h = h[0] + h[0] + h[1] + h[1] + h[2] + h[2];
    return [
      parseInt(h.slice(0, 2), 16),
      parseInt(h.slice(2, 4), 16),
      parseInt(h.slice(4, 6), 16),
    ];
  }
  const rgb = c.match(/^rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)/i);
  if (rgb) {
    return [parseFloat(rgb[1]), parseFloat(rgb[2]), parseFloat(rgb[3])];
  }
  return null;
}

export function blendHex(colorA: string, colorB: string, t: number): string {
  const a = parseHexRgb(colorA);
  const b = parseHexRgb(colorB);
  if (!a || !b) return colorA;
  const u = Math.max(0, Math.min(1, t));
  const r = Math.round(a[0] + (b[0] - a[0]) * u);
  const g = Math.round(a[1] + (b[1] - a[1]) * u);
  const bl = Math.round(a[2] + (b[2] - a[2]) * u);
  return `rgb(${r}, ${g}, ${bl})`;
}

export function colorWithAlpha(color: string, alpha: number): string {
  const a = Math.max(0, Math.min(1, alpha));
  const c = color.trim();
  const hex = c.match(/^#([0-9a-f]{3}|[0-9a-f]{6})$/i);
  if (hex) {
    let h = hex[1];
    if (h.length === 3) h = h[0] + h[0] + h[1] + h[1] + h[2] + h[2];
    const r = parseInt(h.slice(0, 2), 16);
    const g = parseInt(h.slice(2, 4), 16);
    const b = parseInt(h.slice(4, 6), 16);
    return `rgba(${r}, ${g}, ${b}, ${a.toFixed(3)})`;
  }
  const rgb = c.match(/^rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)(?:\s*,\s*([\d.]+))?\s*\)$/i);
  if (rgb) {
    const baseA = rgb[4] !== undefined ? parseFloat(rgb[4]) : 1;
    return `rgba(${rgb[1]}, ${rgb[2]}, ${rgb[3]}, ${(baseA * a).toFixed(3)})`;
  }
  return c;
}

/** Eye variants while the cat watches a moving pointer; a different one is picked each episode. */
export const CURIOUS_LOOKS = {
  sparkle: { dilate: 1, sparkle: 1, lid: 0 }, // big shiny pupils
  hunt: { dilate: 1.35, sparkle: 0, lid: 0.22 }, // huge dark pupils, focused stare
  slit: { dilate: -0.55, sparkle: 0, lid: 0.08 }, // sharp narrow pupils
  squint: { dilate: 0.1, sparkle: 0, lid: 0.46 }, // half-lidded, suspicious
} as const;
export type CuriousLook = keyof typeof CURIOUS_LOOKS;

export function pickCuriousLook(prev: CuriousLook, rnd = Math.random()): CuriousLook {
  const others = (Object.keys(CURIOUS_LOOKS) as CuriousLook[]).filter((k) => k !== prev);
  return others[Math.min(others.length - 1, Math.floor(rnd * others.length))];
}

/** Dark grey outline round the builtin black cat (logical px), so it stands out on dark desktops. */
export const CAT_OUTLINE_COLOR = '#2c2c2c';
export const CAT_OUTLINE_WIDTH = 0.5; // never under 1 device px (see compositeCatOutline)
