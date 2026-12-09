export interface Desktop2DViewportParams {
  canvasWidth: number;
  canvasHeight: number;
  stageCssWidth: number;
  logicalWidth: number;
  logicalHeight: number;
  renderScale: number;
}

export interface Desktop2DViewportTransform {
  offsetX: number;
  offsetY: number;
  uniformScale: number;
}

/**
 * Pure desktop 2D viewport transform helper (#177).
 *
 * Uses the stage container's CSS width (`#pet-stage` / `canvas.parentElement.clientWidth`)
 * rather than `window.innerWidth` so horizontal AI bubble aprons widening the native window
 * beyond `#pet-stage` never distort `dpr = cw / cssW` or shrink the pet and keyboard.
 */
export function computeDesktop2DViewportTransform(
  params: Desktop2DViewportParams,
): Desktop2DViewportTransform {
  const cw = params.canvasWidth;
  const ch = params.canvasHeight;
  const cssW = Math.max(1, params.stageCssWidth);
  const dpr = cw / cssW;
  const fitScale = Math.min(cw / params.logicalWidth, ch / params.logicalHeight);
  const uniformScale = Math.min(fitScale, params.renderScale * dpr);
  const drawW = params.logicalWidth * uniformScale;
  const drawH = params.logicalHeight * uniformScale;
  return {
    offsetX: cw - drawW,
    offsetY: ch - drawH,
    uniformScale,
  };
}

export interface BodySpotTransformParams {
  spotX: number;
  spotY: number;
  spotRy: number;
  catHeight: number;
  purrShift: number;
  bellySwell: number;
  sampleSpine: (t: number) => { x: number; y: number };
}

export interface BodySpotTransform {
  cx: number;
  cy: number;
  scaleX: number;
  shearX: number;
  scaleY: number;
}

/**
 * Maps a custom 2D body spot `(spot.x, spot.y)` onto the live torso spine (#144).
 *
 * Torso outline slices in `drawCustomCatBody` deform by horizontal shear along
 * `spinePoint(t, breath)` with dynamic width `bellySwell`, NOT rigid rotation around
 * `midTorso (t = 0.70)`. Evaluating the spine at the spot's own vertical parameter `spotT`
 * plus the local spine Jacobian keeps spots bit-for-bit identical at rest while eliminating
 * horizontal lag, vertical hunch/sleep creep, and off-center vertical skew during lean/sway.
 */
export function computeBodySpotTransform(params: BodySpotTransformParams): BodySpotTransform {
  const { spotX, spotY, spotRy, catHeight, purrShift, bellySwell, sampleSpine } = params;
  const safeHeight = Math.max(1, catHeight);
  const rawT = 0.7 + (spotY * 65) / safeHeight;
  const spotT = Math.max(0.38, Math.min(1.0, rawT));
  const overflowY = (rawT - spotT) * safeHeight;

  const sp = sampleSpine(spotT);
  const swellWeight = Math.max(0, Math.min(1, (spotT - 0.38) / (0.47 - 0.38)));
  const scaleX = 1 + (bellySwell - 1) * swellWeight;

  const spanDt = Math.max(0.04, Math.min(0.12, Math.max(2, spotRy) / safeHeight));
  const tUp = Math.max(0.32, spotT - spanDt);
  const tDn = Math.min(1.0, spotT + spanDt);
  const spUp = sampleSpine(tUp);
  const spDn = sampleSpine(tDn);
  const restSpanY = Math.max(1, (tDn - tUp) * safeHeight);
  const liveSpanY = Math.max(1, spDn.y - spUp.y);

  const shearX = (spDn.x - spUp.x) / restSpanY;
  const scaleY = Math.max(0.55, Math.min(1.35, liveSpanY / restSpanY));

  return {
    cx: sp.x + purrShift + spotX * 65 * scaleX,
    cy: sp.y + overflowY * scaleY,
    scaleX,
    shearX,
    scaleY,
  };
}

// Glass paws in 2D, in px from the head centre (spinePoint(0.24)): a straight stroke a little out to the
// paw's side of the face, from eye level to the upper chest.
const GLASS2D_X = 54;
const GLASS2D_Y_HIGH = -8;
const GLASS2D_Y_LOW = 44;
const GLASS2D_LOW_SCALE = 0.85;
const GLASS2D_LIFT_SHRINK = 0.08;

/** Glass paw target for one step of `stepGlassPaw`: pressed it slides from start to end, lifted it returns, a little smaller (2D has no depth). */
export function glassPawTarget2D(
  head: { x: number; y: number },
  sideSign: -1 | 1,
  pressed: boolean,
  s: number,
  dir: -1 | 1,
): { x: number; y: number; scale: number } {
  const startY = dir < 0 ? GLASS2D_Y_HIGH : GLASS2D_Y_LOW;
  const endY = dir < 0 ? GLASS2D_Y_LOW : GLASS2D_Y_HIGH;
  const ease = s * s * (3 - 2 * s);
  const y = pressed ? startY + (endY - startY) * ease : endY + (startY - endY) * ease;
  const high = (GLASS2D_Y_LOW - y) / (GLASS2D_Y_LOW - GLASS2D_Y_HIGH);
  const scale = (GLASS2D_LOW_SCALE + (1 - GLASS2D_LOW_SCALE) * high) * (pressed ? 1 : 1 - GLASS2D_LIFT_SHRINK * Math.sin(Math.PI * s));
  return { x: head.x + sideSign * GLASS2D_X, y: head.y + y, scale };
}
