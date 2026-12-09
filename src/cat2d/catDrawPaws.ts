import type { KuroCatEngine } from './catEngine';
import type { PawState } from './catEngineShared';
import { drawGlassPaw } from '../cat/glassPaws';

// Glass paw in 2D: full size in px at the top of the stroke, and its outward tilt.
const GLASS_PAW_SIZE_2D = 46;
const GLASS_PAW_TILT_2D = 0.15;

/**
 * True-scale plush velvety cat arm & chubby rounded paw ball (1:1 match to reference photo & 8.3s / 13.2s / 31.0s!)
 */
export function drawPlumpCatArm(
  this: KuroCatEngine,
  ctx: CanvasRenderingContext2D,
  side: 'left' | 'right',
  sx: number,
  sy: number,
  px: number,
  py: number,
  squash: number,
  withCrease: boolean,
  isSmear = false,
): void {
  const dx = px - sx;
  const dy = py - sy;
  const len = Math.max(1, Math.hypot(dx, dy));
  const ux = dx / len;
  const uy = dy / len;
  const nx = -uy;
  const ny = ux;

  const wristDist = Math.max(6, len - 8);
  const wx = sx + ux * wristDist;
  const wy = sy + uy * wristDist;

  // Cute chubby plush proportions!
  const rShoulder = 15.0;
  const rWrist = 10.6;
  const pawRx = 14.8 * (1 + squash * 0.14);
  const pawRy = 12.0 * (1 - squash * 0.12);

  if (this.customSkin) {
    this.drawCustomPlumpArm(ctx, this.customSkin, side, sx, sy, px, py, squash, withCrease, isSmear);
    return;
  }

  const isRagdoll = this.catBreed === 'ragdoll';
  ctx.save();

  // Subtle organic plush kitten-arm bow (avoids stiff straight broomstick look!)
  const bowSide = side === 'left' ? -1 : 1;
  const bowAmp = Math.min(7.5, len * 0.052);
  const midX = (sx + wx) * 0.5 + bowSide * bowAmp * Math.abs(uy);
  const midY = (sy + wy) * 0.5 + bowAmp * 0.45 * Math.abs(ux);

  if (isRagdoll) {
    // Seamless pure creamy snow-white Ragdoll mitten arm melting smoothly out of the white chest!
    const armGrad = ctx.createLinearGradient(sx, sy, px, py);
    if (isSmear) {
      armGrad.addColorStop(0.0, 'rgba(249, 246, 239, 0.0)');
      armGrad.addColorStop(0.45, 'rgba(249, 246, 239, 0.0)');
      armGrad.addColorStop(0.75, 'rgba(249, 246, 239, 0.58)');
      armGrad.addColorStop(1.0, 'rgba(252, 250, 244, 0.85)');
    } else {
      armGrad.addColorStop(0.0, 'rgba(226, 219, 208, 0.0)');
      armGrad.addColorStop(0.11, 'rgba(232, 226, 216, 1.0)');
      armGrad.addColorStop(0.32, '#f5f1e8');
      armGrad.addColorStop(0.62, '#f9f6ef');
      armGrad.addColorStop(1.0, '#fcfaf4');
    }

    ctx.fillStyle = armGrad;

    // Tapered snow-white arm silhouette (NO dark shadow smudge over the white chest!)
    const traceArmPath = () => {
      ctx.beginPath();
      ctx.moveTo(sx + nx * rShoulder, sy + ny * rShoulder);
      ctx.quadraticCurveTo(
        midX + nx * (rShoulder * 0.86),
        midY + ny * (rShoulder * 0.86),
        wx + nx * rWrist,
        wy + ny * rWrist,
      );
      ctx.lineTo(wx - nx * rWrist, wy - ny * rWrist);
      ctx.quadraticCurveTo(
        midX - nx * (rShoulder * 0.86),
        midY - ny * (rShoulder * 0.86),
        sx - nx * rShoulder,
        sy - ny * rShoulder,
      );
      ctx.closePath();
    };
    traceArmPath();
    ctx.fill();

    // Signature unique marking from user's real Ragdoll photo: adorable warm taupe-brown oval patch on viewer's RIGHT front forearm!
    if (!isSmear && side === 'right' && len > 26) {
      ctx.save();
      traceArmPath();
      ctx.clip();
      const spotX = sx + ux * (len * 0.64) + nx * 2.0;
      const spotY = sy + uy * (len * 0.64) + ny * 2.0;
      const armAngle = Math.atan2(dy, dx);
      ctx.fillStyle = 'rgba(134, 118, 102, 0.84)';
      ctx.shadowColor = 'rgba(134, 118, 102, 0.45)';
      ctx.shadowBlur = 0; /* perf: no per-frame blur */
      ctx.beginPath();
      ctx.ellipse(spotX, spotY, Math.min(13.5, len * 0.16), 8.2, armAngle, 0, Math.PI * 2);
      ctx.fill();
      ctx.restore();
    }

    // Soft subtle contact shadow ONLY under the plump round white mitten paw ball
    ctx.save();
    if (!isSmear && !this.chromaKeyBg) {
      ctx.shadowColor = 'rgba(46, 38, 30, 0.22)';
      ctx.shadowBlur = 0; /* perf: no per-frame blur */
      ctx.shadowOffsetY = 1.5;
    }
    ctx.fillStyle = '#fcfaf4';
    ctx.beginPath();
    ctx.ellipse(px, py, pawRx, pawRy, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();

    if (!isSmear) {
      // Refined warm-taupe arm side strokes that fade gently in ONLY near lower torso/forearm (exact de Casteljau curve!)
      ctx.lineWidth = 1.65;
      ctx.lineCap = 'round';
      const startFrac = withCrease ? 0.22 : 0.18;
      for (const sgn of [-1, 1]) {
        const p0x = sx + nx * sgn * rShoulder;
        const p0y = sy + ny * sgn * rShoulder;
        const p1x = midX + nx * sgn * (rShoulder * 0.86);
        const p1y = midY + ny * sgn * (rShoulder * 0.86);
        const p2x = wx + nx * sgn * rWrist;
        const p2y = wy + ny * sgn * rWrist;

        const q0x = p0x + (p1x - p0x) * startFrac;
        const q0y = p0y + (p1y - p0y) * startFrac;
        const q1x = p1x + (p2x - p1x) * startFrac;
        const q1y = p1y + (p2y - p1y) * startFrac;
        const esx = q0x + (q1x - q0x) * startFrac;
        const esy = q0y + (q1y - q0y) * startFrac;

        const edgeGrad = ctx.createLinearGradient(esx, esy, p2x, p2y);
        edgeGrad.addColorStop(0.0, 'rgba(93, 81, 72, 0.0)');
        edgeGrad.addColorStop(0.28, 'rgba(93, 81, 72, 0.74)');
        edgeGrad.addColorStop(1.0, 'rgba(93, 81, 72, 0.90)');

        ctx.strokeStyle = edgeGrad;
        ctx.beginPath();
        ctx.moveTo(esx, esy);
        ctx.quadraticCurveTo(q1x, q1y, p2x, p2y);
        ctx.stroke();
      }

      // Crisp rounded mitten paw outline arc so the white paw reads clearly against white keyboard keys!
      const pawAng = Math.atan2(dy, dx);
      ctx.strokeStyle = 'rgba(93, 81, 72, 0.92)';
      ctx.beginPath();
      ctx.ellipse(px, py, pawRx, pawRy, 0, pawAng - Math.PI * 0.62, pawAng + Math.PI * 0.62);
      ctx.stroke();
    }

    ctx.restore();
    return;
  }

  if (isSmear) {
    const smearGrad = ctx.createLinearGradient(sx, sy, px, py);
    smearGrad.addColorStop(0.0, 'rgba(20, 19, 20, 0.0)');
    smearGrad.addColorStop(0.40, 'rgba(20, 19, 20, 0.0)');
    smearGrad.addColorStop(0.72, 'rgba(20, 19, 20, 0.65)');
    smearGrad.addColorStop(1.0, 'rgba(20, 19, 20, 1.0)');
    ctx.fillStyle = smearGrad;
  } else {
    ctx.fillStyle = '#141314';
  }

  // Arm silhouette tapering gently from shoulder to wrist
  ctx.beginPath();
  ctx.moveTo(sx + nx * rShoulder, sy + ny * rShoulder);
  ctx.quadraticCurveTo(
    midX + nx * (rShoulder * 0.86),
    midY + ny * (rShoulder * 0.86),
    wx + nx * rWrist,
    wy + ny * rWrist,
  );
  ctx.lineTo(wx - nx * rWrist, wy - ny * rWrist);
  ctx.quadraticCurveTo(
    midX - nx * (rShoulder * 0.86),
    midY - ny * (rShoulder * 0.86),
    sx - nx * rShoulder,
    sy - ny * rShoulder,
  );
  ctx.closePath();
  ctx.fill();

  // Seamless shoulder merge (not needed on smears)
  if (!isSmear) {
    ctx.beginPath();
    ctx.arc(sx, sy, rShoulder, 0, Math.PI * 2);
    ctx.fill();
  }

  // Plump, soft rounded black velvet paw ball pressing firmly onto the key!
  ctx.fillStyle = '#141314';
  ctx.beginPath();
  ctx.ellipse(px, py, pawRx, pawRy, 0, 0, Math.PI * 2);
  ctx.fill();

  ctx.shadowBlur =0; /* perf: no per-frame blur */

  // Clean crisp subtle light-grey side separation lines ONLY where the arm crosses the black body (exact 2.2s / 8.3s / 13.2s!)
  if (!isSmear && withCrease && len > 28) {
    const startFrac = 0.18;
    const endFrac = 0.72;
    for (const sgn of [-1, 1]) {
      const csx = sx + ux * (len * startFrac) + nx * sgn * (rShoulder * 0.86);
      const csy = sy + uy * (len * startFrac) + ny * sgn * (rShoulder * 0.86);
      const cex = sx + ux * (len * endFrac) + nx * sgn * (rWrist * 1.02);
      const cey = sy + uy * (len * endFrac) + ny * sgn * (rWrist * 1.02);

      const creaseGrad = ctx.createLinearGradient(csx, csy, cex, cey);
      creaseGrad.addColorStop(0.0, 'rgba(216, 218, 222, 0.0)');
      creaseGrad.addColorStop(0.22, 'rgba(216, 218, 222, 0.65)');
      creaseGrad.addColorStop(0.84, 'rgba(216, 218, 222, 0.56)');
      creaseGrad.addColorStop(1.0, 'rgba(216, 218, 222, 0.0)');

      ctx.strokeStyle = creaseGrad;
      ctx.lineWidth = 1.3;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(csx, csy);
      ctx.lineTo(cex, cey);
      ctx.stroke();
    }
  }

  ctx.restore();
}

/**
 * Real 2-segment articulated bent kitten arm (shoulder -> elbow -> curled plump paw on chest!)
 * Matches original video 8.3s (left paw), 10.6s (both paws), 23.2s, 26.2s!
 */
export function drawBentCurledArm(this: KuroCatEngine, ctx: CanvasRenderingContext2D, paw: PawState, breath: number, alpha: number): void {
  const sh = this.getLiveShoulder(paw, breath);
  const cp = this.getLiveCurledPawPos(paw, breath);
  const sign = paw.side === 'left' ? -1 : 1;
  // Natural elbow bends slightly outward & down below shoulder before forearm curves inward-up!
  const elbowX = sh.x + sign * 8;
  const elbowY = cp.y + 8;

  if (this.customSkin) {
    this.drawCustomBentArm(ctx, this.customSkin, paw, breath, alpha);
    return;
  }

  const isRagdoll = this.catBreed === 'ragdoll';
  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';

  // Continuous bent velvety arm + plump curled paw
  ctx.strokeStyle = isRagdoll ? '#f6f2ea' : '#141314';
  ctx.lineWidth = 20;
  ctx.beginPath();
  ctx.moveTo(sh.x, sh.y);
  ctx.quadraticCurveTo(elbowX, elbowY, cp.x, cp.y);
  ctx.stroke();

  // Signature warm taupe-brown patch on viewer's RIGHT curled forearm too!
  if (isRagdoll && paw.side === 'right') {
    ctx.save();
    ctx.fillStyle = 'rgba(134, 118, 102, 0.78)';
    ctx.beginPath();
    ctx.ellipse((elbowX + cp.x) * 0.5 + 2, (elbowY + cp.y) * 0.5 + 1, 7.5, 5.2, -0.35, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }

  ctx.fillStyle = isRagdoll ? '#fcfaf4' : '#141314';
  ctx.beginPath();
  ctx.ellipse(cp.x, cp.y, 12.5, 11.0, sign * 0.2, 0, Math.PI * 2);
  ctx.fill();

  // Clear crisp contour along the bent curled forearm & kitten paw
  const grad = ctx.createLinearGradient(elbowX, elbowY - 12, cp.x, cp.y + 12);
  if (isRagdoll) {
    grad.addColorStop(0.0, 'rgba(93, 81, 72, 0.0)');
    grad.addColorStop(0.28, 'rgba(93, 81, 72, 0.68)');
    grad.addColorStop(0.86, 'rgba(93, 81, 72, 0.78)');
    grad.addColorStop(1.0, 'rgba(93, 81, 72, 0.35)');
  } else {
    grad.addColorStop(0.0, 'rgba(214, 216, 220, 0.0)');
    grad.addColorStop(0.30, 'rgba(214, 216, 220, 0.65)');
    grad.addColorStop(0.85, 'rgba(220, 222, 226, 0.72)');
    grad.addColorStop(1.0, 'rgba(220, 222, 226, 0.25)');
  }

  ctx.strokeStyle = grad;
  ctx.lineWidth = isRagdoll ? 1.65 : 1.4;
  ctx.beginPath();
  ctx.moveTo(elbowX + sign * 8, elbowY - 16);
  ctx.quadraticCurveTo(elbowX + sign * 4, elbowY + 12, cp.x + sign * 2, cp.y + 10);
  ctx.quadraticCurveTo(cp.x - sign * 11, cp.y + 8, cp.x - sign * 12, cp.y - 4);
  ctx.stroke();

  ctx.restore();
}

export function drawPaw(this: KuroCatEngine, ctx: CanvasRenderingContext2D, paw: PawState, breath: number): void {
  // 1) Seated idle vertical front legs (EXACT 4 clean lines of ORIG 0.3s!) OR planted diagonal supporting leg (ORIG 2.2s!)
  if (paw.idleWeight > 0.05) {
    ctx.save();
    ctx.globalAlpha = paw.idleWeight;

    if (paw.side === 'right' && this.leftPaw.mode === 'mouse') {
      const sh = this.getLiveShoulder(paw, breath);
      const baseSp = this.spinePoint(1.0, breath);
      this.drawPlumpCatArm(ctx, 'right', sh.x, sh.y + 4, baseSp.x + 30, baseSp.y - 2, 0, true);
    } else {
      // Exact 4-line seated leg silhouette from ORIG 0.3s (outer curved leg line + crisp inner center-gap line!)
      const topSp = this.spinePoint(0.66, breath);
      const midSp = this.spinePoint(0.84, breath);
      const botSp = this.spinePoint(1.0, breath);
      const sign = paw.side === 'left' ? -1 : 1;

      const outerTopX = topSp.x + sign * 41;
      const outerBotX = botSp.x + sign * 35;
      const innerTopX = topSp.x + sign * 6.5;
      const innerBotX = botSp.x + sign * 9.5;

      if (this.customSkin) {
        this.drawCustomIdleLegDetails(ctx, this.customSkin, paw, topSp, midSp, botSp, sign, outerTopX, outerBotX, innerTopX, innerBotX);
      } else {
        // Signature warm taupe-brown oval leg patch on viewer's RIGHT seated front leg (1:1 match to user's real Ragdoll!)
        const isRagdoll = this.catBreed === 'ragdoll';
        if (isRagdoll && paw.side === 'right') {
          ctx.save();
          ctx.fillStyle = 'rgba(134, 118, 102, 0.80)';
          ctx.shadowColor = 'rgba(134, 118, 102, 0.40)';
          ctx.shadowBlur = 0; /* perf: no per-frame blur */
          ctx.beginPath();
          ctx.ellipse(midSp.x + 21, midSp.y + 12, 9.5, 13.5, 0.22, 0, Math.PI * 2);
          ctx.fill();
          ctx.restore();
        }

        // Crisp subtle outer leg curve & inner leg-gap line (4 total lines across both legs — exact ORIG 0.3s!)
        const lineGrad = ctx.createLinearGradient(topSp.x, topSp.y, botSp.x, botSp.y);
        if (isRagdoll) {
          lineGrad.addColorStop(0.0, 'rgba(93, 81, 72, 0.0)');
          lineGrad.addColorStop(0.18, 'rgba(93, 81, 72, 0.62)');
          lineGrad.addColorStop(0.92, 'rgba(93, 81, 72, 0.68)');
          lineGrad.addColorStop(1.0, 'rgba(93, 81, 72, 0.28)');
        } else {
          lineGrad.addColorStop(0.0, 'rgba(210, 212, 216, 0.0)');
          lineGrad.addColorStop(0.18, 'rgba(210, 212, 216, 0.64)');
          lineGrad.addColorStop(0.92, 'rgba(210, 212, 216, 0.62)');
          lineGrad.addColorStop(1.0, 'rgba(210, 212, 216, 0.25)');
        }

        ctx.strokeStyle = lineGrad;
        ctx.lineWidth = isRagdoll ? 1.55 : 1.4;
        ctx.lineCap = 'round';

        // Outer front-leg separation line (gently curves inward toward paw!)
        ctx.beginPath();
        ctx.moveTo(outerTopX, topSp.y);
        ctx.quadraticCurveTo(midSp.x + sign * 41, midSp.y, outerBotX, botSp.y - 1);
        ctx.stroke();

        // Inner front-leg gap line (tapers slightly outward toward paws, exact inverted narrow V from ORIG 0.3s!)
        ctx.beginPath();
        ctx.moveTo(innerTopX, topSp.y + 10);
        ctx.lineTo(innerBotX, botSp.y - 1);
        ctx.stroke();
      }
    }
    ctx.restore();
  }

  // 2) Continuous bent articulated curled chest arm (8.3s / 10.6s / 23.2s / 26.2s!)
  if (paw.curlWeight > 0.05) {
    this.drawBentCurledArm(ctx, paw, breath, paw.curlWeight);
  }

  // 3) Plump velvety poking / mouse-holding cat arm!
  const activeArmWeight = Math.max(0, 1 - paw.idleWeight - paw.curlWeight);
  if (activeArmWeight > 0.05) {
    const sh = this.getLiveShoulder(paw, breath);
    const px = paw.pos.x;
    const mouseClickDrop =
      paw.mode === 'mouse'
        ? Math.max(this.mouseLeftPress, this.mouseRightPress, this.mouseMiddlePress) * 1.8
        : 0;
    const py = paw.pos.y + mouseClickDrop;

    ctx.save();
    ctx.globalAlpha = Math.min(1, activeArmWeight * 1.2);

    if (paw.mode !== 'idle' && paw.mode !== 'curled') {
      for (const sm of paw.smears) {
        ctx.save();
        const smearMult = this.customSkin || this.catBreed === 'ragdoll' ? 0.58 : 1.0;
        ctx.globalAlpha = Math.max(0, sm.alpha * activeArmWeight * smearMult);
        this.drawPlumpCatArm(ctx, paw.side, sm.sx, sm.sy, sm.px, sm.py, 0, false, true);
        ctx.restore();
      }
    }

    // Edge-peek paws are drawn flush in screen-border space by drawScreenEdgePeekPaws() (never overlapping eyes/whiskers!)
    if (paw.mode !== 'peek') {
      // Keep mouse-reaching arm pure velvet black in open air (ORIG 2.2s); show subtle separation lines when poking across black torso!
      this.drawPlumpCatArm(
        ctx,
        paw.side,
        sh.x,
        sh.y,
        px,
        py,
        paw.mode === 'privacy' ? 0.24 : paw.impactSquash,
        paw.mode !== 'mouse',
        false,
      );
      if (paw.mode === 'privacy') {
        this.drawPrivacyPawCap(ctx, paw, px, py);
      } else if (paw.mode === 'glass') {
        const { fill, outline } = pawCapColors.call(this);
        ctx.save();
        ctx.translate(px, py);
        ctx.rotate((paw.side === 'left' ? -1 : 1) * GLASS_PAW_TILT_2D);
        drawGlassPaw(ctx, 0, 0, GLASS_PAW_SIZE_2D * paw.glassScale, fill, outline);
        ctx.restore();
      }
    }
    ctx.restore();
  }
}

/** Crisp plush paw dome + cute curved toe-clefts when covering eyes in Privacy Mode (high contrast on both Black & Light coats!). */
/** Paw fill and contour for the paws shown sole-on (privacy cap, glass paw), custom skins and ragdoll included. */
function pawCapColors(this: KuroCatEngine): { fill: string; outline: string; isDarkPaw: boolean } {
  const isRagdoll = this.catBreed === 'ragdoll';
  const fill = this.customSkin ? this.customSkin.pawColor : isRagdoll ? '#fcfaf4' : '#141314';
  const isDarkPaw =
    !isRagdoll &&
    (!this.customSkin ||
      (fill.startsWith('#') &&
        fill.length === 7 &&
        parseInt(fill.slice(1, 3), 16) * 0.299 +
          parseInt(fill.slice(3, 5), 16) * 0.587 +
          parseInt(fill.slice(5, 7), 16) * 0.114 <
          115));
  const contourCol = isDarkPaw
    ? this.customSkin?.armCreaseColor || 'rgba(218, 222, 232, 0.58)'
    : this.customSkin
      ? this.customSkin.pawOutlineColor || this.customSkin.outlineColor || 'rgba(80, 68, 60, 0.72)'
      : 'rgba(93, 81, 72, 0.78)';
  return { fill: isDarkPaw && !this.customSkin ? '#1c1c21' : fill, outline: contourCol, isDarkPaw };
}

export function drawPrivacyPawCap(this: KuroCatEngine, ctx: CanvasRenderingContext2D, paw: PawState, px: number, py: number): void {
  const sign = paw.side === 'left' ? -1 : 1;
  const { fill, outline: contourCol, isDarkPaw } = pawCapColors.call(this);

  ctx.save();
  ctx.translate(px, py);
  // Tilt paws slightly inward toward the bridge of the nose like a shy kitten cupping its eyes!
  ctx.rotate(-sign * 0.18);

  const rx = 18.2;
  const ry = 15.2;
  ctx.fillStyle = fill;
  ctx.beginPath();
  ctx.ellipse(0, 0, rx, ry, 0, 0, Math.PI * 2);
  ctx.fill();

  // Soft crisp top/side paw silhouette arc so the paws clearly stand out even over dark fur
  ctx.strokeStyle = contourCol;
  ctx.lineWidth = isDarkPaw ? 1.65 : 1.65;
  ctx.lineCap = 'round';
  ctx.beginPath();
  ctx.ellipse(0, 0, rx, ry, 0, -Math.PI * 1.02, Math.PI * 0.02);
  ctx.stroke();

  // Two adorable curved toe-cleft lines near the top edge of the cupping paw
  ctx.lineWidth = 1.5;
  ctx.beginPath();
  ctx.moveTo(-5.2, -ry + 1.2);
  ctx.lineTo(-4.2, -ry + 6.4);
  ctx.moveTo(5.2, -ry + 1.2);
  ctx.lineTo(4.2, -ry + 6.4);
  ctx.stroke();
  ctx.restore();
}

/** Renders two chubby 2D paws wrapped flush around the vertical screen border above & below the peeking cat head! */
export function drawScreenEdgePeekPaws(this: KuroCatEngine, ctx: CanvasRenderingContext2D, peekP: number): void {
  const { offsetX, offsetY, uniformScale } = this.getViewportTransform();
  const s = Math.max(0.001, uniformScale);
  const leftEdge = -offsetX / s;
  const rightEdge = (this.canvas.width - offsetX) / s;
  const topEdge = -offsetY / s;
  const bottomEdge = (this.canvas.height - offsetY) / s;
  const midY = (topEdge + bottomEdge) * 0.5;

  const isLeft = this.peekVisualEdge === 'left';
  const dir = isLeft ? 1 : -1;
  const edgeX = isLeft ? leftEdge : rightEdge;
  const alpha = Math.max(0, Math.min(1, (peekP - 0.22) / 0.38));
  const slide = (1 - Math.min(1, peekP)) * 22;

  const isRagdoll = this.catBreed === 'ragdoll';
  const fill = this.customSkin ? this.customSkin.pawColor : isRagdoll ? '#f9f6ef' : '#08080a';
  const isDarkPaw =
    !isRagdoll &&
    (!this.customSkin ||
      (fill.startsWith('#') &&
        fill.length === 7 &&
        parseInt(fill.slice(1, 3), 16) * 0.299 +
          parseInt(fill.slice(3, 5), 16) * 0.587 +
          parseInt(fill.slice(5, 7), 16) * 0.114 <
          115));
  const stroke = isDarkPaw
    ? this.customSkin?.armCreaseColor || 'rgba(215, 218, 226, 0.36)'
    : this.customSkin
      ? this.customSkin.pawOutlineColor || this.customSkin.outlineColor || 'rgba(72, 62, 56, 0.55)'
      : 'rgba(93, 81, 72, 0.65)';
  const toeInk = isDarkPaw
    ? this.customSkin?.armCreaseColor || 'rgba(220, 224, 232, 0.38)'
    : this.customSkin
      ? this.customSkin.pawOutlineColor || this.customSkin.outlineColor || 'rgba(92, 80, 70, 0.50)'
      : 'rgba(110, 96, 86, 0.50)';

  ctx.save();
  ctx.globalAlpha = alpha;
  for (const side of [-1, 1] as const) {
    const bob = Math.sin(this.elapsed * 2.4 + (side < 0 ? 0 : Math.PI)) * 1.1;
    const py = midY + (side < 0 ? -53 : 63) + bob;
    const anchorX = edgeX - dir * slide;

    ctx.save();
    ctx.translate(anchorX, py);
    ctx.scale(dir, 1);

    // Rounded paw wrapping flush around the vertical edge (x = -18 behind edge -> x = +17.5 gripping inward!)
    ctx.fillStyle = fill;
    ctx.strokeStyle = stroke;
    ctx.lineWidth = 1.65;
    ctx.beginPath();
    ctx.moveTo(-18, -11.5);
    ctx.lineTo(5.5, -11.5);
    ctx.bezierCurveTo(14.5, -11.5, 17.5, -5.5, 17.5, 0);
    ctx.bezierCurveTo(17.5, 5.5, 14.5, 11.5, 5.5, 11.5);
    ctx.lineTo(-18, 11.5);
    ctx.closePath();
    ctx.fill();
    ctx.stroke();

    // Two cute inward-facing toe cleft lines gripping the edge
    ctx.strokeStyle = toeInk;
    ctx.lineWidth = 1.3;
    ctx.lineCap = 'round';
    ctx.beginPath();
    ctx.moveTo(15.6, -4.2);
    ctx.lineTo(10.6, -3.5);
    ctx.moveTo(15.6, 4.2);
    ctx.lineTo(10.6, 3.5);
    ctx.stroke();
    ctx.restore();
  }
  ctx.restore();
}

export function drawKeyBubbles(this: KuroCatEngine, ctx: CanvasRenderingContext2D): void {
  const now = performance.now();

  for (const b of this.bubbles) {
    const age = now - b.createdAt;
    const t = Math.min(1, age / b.lifetime);

    let scale = 1;
    if (t < 0.11) {
      const p = t / 0.11;
      scale = 0.62 + Math.sin(p * Math.PI * 0.65) * 0.44;
    } else if (t > 0.76) {
      scale = 1 - ((t - 0.76) / 0.24) * 0.1;
    }
    const live = this.liveMotion;
    const alpha = live
      ? (t < 0.3 ? 1 : Math.max(0, 1 - (t - 0.3) / 0.7))
      : t < 0.72 ? 1 : Math.max(0, 1 - (t - 0.72) / 0.28);

    ctx.save();
    ctx.globalAlpha = alpha;
    ctx.translate(b.x, b.y);
    ctx.rotate(b.rot);
    ctx.scale(scale, scale);

    ctx.font = '700 12px "Segoe UI", system-ui, sans-serif';
    const textW = ctx.measureText(b.label).width;
    const boxW = b.isSpace ? 40 : Math.max(live ? 21 : 24, textW + (live ? 10 : 13));
    const boxH = live ? 21 : 24;
    const bx = -boxW / 2;
    const by = -boxH / 2;

    if (live) {
      // Lively: flat cream key cap, no depth slab
      ctx.fillStyle = '#FFFCF3';
      ctx.strokeStyle = 'rgba(30, 26, 23, 0.45)';
      ctx.lineWidth = 1;
      this.roundRect(ctx, bx, by, boxW, boxH, 5);
      ctx.fill();
      ctx.stroke();
    } else {
    if (!this.chromaKeyBg) {
      ctx.shadowColor = 'rgba(0, 0, 0, 0.22)';
      ctx.shadowBlur = 0; /* perf: no per-frame blur */
      ctx.shadowOffsetY = 2;
    }

    ctx.fillStyle = '#c8cac6';
    this.roundRect(ctx, bx, by + 2.2, boxW, boxH, 5.5);
    ctx.fill();

    ctx.shadowBlur =0; /* perf: no per-frame blur */
    ctx.fillStyle = '#ffffff';
    ctx.strokeStyle = 'rgba(38, 40, 46, 0.42)';
    ctx.lineWidth = 1.05;
    this.roundRect(ctx, bx, by, boxW, boxH - 1.3, 5.5);
    ctx.fill();
    ctx.stroke();
    }

    if (b.isSpace) {
      ctx.strokeStyle = live ? '#25211E' : '#222429';
      ctx.lineWidth = 1.55;
      ctx.lineCap = 'round';
      ctx.lineJoin = 'round';
      ctx.beginPath();
      ctx.moveTo(-9, -1);
      ctx.lineTo(-9, 2.0);
      ctx.lineTo(9, 2.0);
      ctx.lineTo(9, -1);
      ctx.stroke();
    } else {
      ctx.fillStyle = live ? '#25211E' : '#1e2025';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText(b.label, 0, -0.5);
    }

    ctx.restore();
  }
}

export function drawMouseBadges(this: KuroCatEngine, ctx: CanvasRenderingContext2D): void {
  const now = performance.now();
  for (let i = 0; i < this.mouseBadges.length; i++) {
    const b = this.mouseBadges[i];
    const t = Math.min(1, (now - b.createdAt) / b.lifetime);
    let scale = 1;
    if (t < 0.14) {
      scale = 0.65 + Math.sin((t / 0.14) * Math.PI * 0.65) * 0.42;
    } else if (t > 0.72) {
      scale = 1 - ((t - 0.72) / 0.28) * 0.12;
    }
    const alpha = t < 0.68 ? 1 : Math.max(0, 1 - (t - 0.68) / 0.32);
    const liftY = t * 14 + (this.mouseBadges.length - 1 - i) * 18;

    ctx.save();
    ctx.globalAlpha = alpha;
    ctx.translate(b.x, b.y - liftY);
    ctx.scale(scale, scale);

    const boxW = 34;
    const boxH = 19;
    const bx = -boxW / 2;
    const by = -boxH / 2;

    if (!this.chromaKeyBg) {
      ctx.shadowColor = 'rgba(0, 0, 0, 0.24)';
      ctx.shadowBlur = 0; /* perf: no per-frame blur */
      ctx.shadowOffsetY = 1.5;
    }

    ctx.fillStyle = '#22242a';
    this.roundRect(ctx, bx, by + 1.6, boxW, boxH, 5);
    ctx.fill();

    ctx.shadowBlur =0; /* perf: no per-frame blur */
    ctx.fillStyle = b.color;
    ctx.strokeStyle = 'rgba(20, 22, 28, 0.45)';
    ctx.lineWidth = 1.0;
    this.roundRect(ctx, bx, by, boxW, boxH - 1.0, 5);
    ctx.fill();
    ctx.stroke();

    ctx.font = '800 9.5px "Segoe UI", system-ui, sans-serif';
    ctx.fillStyle = b.label === 'RMB' && b.color === '#ff7b3b' ? '#ffffff' : '#14161a';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(b.label, 0, -0.3);

    ctx.restore();
  }
}
