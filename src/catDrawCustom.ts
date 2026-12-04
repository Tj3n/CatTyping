import type { KuroCatEngine } from './catEngine';
import { computeBodySpotTransform } from './cat2dMath';
import type { ResolvedSkin } from './catSkins';
import { BODY_SLICES, blendHex, colorWithAlpha, strokeWhisker } from './catEngineShared';
import type { PawState, Vec2 } from './catEngineShared';

export function drawCustomCatBody(
  this: KuroCatEngine,
  ctx: CanvasRenderingContext2D,
  s: ResolvedSkin,
  breath: number,
  purrShift: number,
): void {
  const leftPts: Vec2[] = [];
  const rightPts: Vec2[] = [];
  const scruffSlim = Math.min(1, this.scruffAmount) * 0.14;
  const bellySwell = 1 + this.typingHunch * 0.04 + this.sleepAmount * 0.085 - scruffSlim;
  const headCenter = this.spinePoint(0.24, breath);
  const hcx = headCenter.x + purrShift;
  const hcy = headCenter.y;

  const contour = s.contour;
  const hwScale = contour.headWidth;
  const jawSq = contour.jawSquareness;
  const chubby = contour.bodyChubbiness;
  const isFox = contour.faceShape === 'fox';
  const isOval = contour.faceShape === 'oval';

  for (const slice of BODY_SLICES) {
    const sp = this.spinePoint(slice.t, breath);
    let mult = 1.0;
    if (slice.t <= 0.14) {
      // Forehead / temples (keep slightly narrower than cheeks so square face has soft rounded top corners, not horns)
      mult = hwScale * (1 + jawSq * 0.08) * (isOval ? 0.94 : 1.0);
    } else if (slice.t <= 0.24) {
      // Eye line
      mult = hwScale * (1 + jawSq * 0.10) * (isOval ? 0.96 : 1.0);
    } else if (slice.t <= 0.33) {
      // Cheeks / jaw (widest & flattest on square Tibetan fox face)
      mult = hwScale * (1 + jawSq * 0.11) * (isFox ? 0.88 : 1.0);
    } else if (slice.t <= 0.40) {
      // Neck transition
      mult = (hwScale * 0.48 + chubby * 0.52) * (1 + jawSq * 0.08) * (isFox ? 0.90 : 1.0);
    } else {
      mult = chubby * (slice.t > 0.45 ? bellySwell : 1);
    }
    const hw = slice.hw * mult;

    if (slice.t <= 0.38) {
      const tiltW = slice.t <= 0.30 ? 1.0 : (0.42 - slice.t) / 0.12;
      const ang = this.headTilt * tiltW;
      const cosA = Math.cos(ang);
      const sinA = Math.sin(ang);
      const relY = sp.y - hcy;
      const lx0 = sp.x + purrShift - hw - hcx;
      const rx0 = sp.x + purrShift + hw - hcx;
      leftPts.push({ x: hcx + lx0 * cosA - relY * sinA, y: hcy + lx0 * sinA + relY * cosA });
      rightPts.push({ x: hcx + rx0 * cosA - relY * sinA, y: hcy + rx0 * sinA + relY * cosA });
    } else {
      leftPts.push({ x: sp.x + purrShift - hw, y: sp.y });
      rightPts.push({ x: sp.x + purrShift + hw, y: sp.y });
    }
  }

  const crownRelY =
    this.spinePoint(0.11, breath).y - hcy - jawSq * 1.5 - (isOval ? 6.0 : 0);
  const crownPt = {
    x: hcx - crownRelY * Math.sin(this.headTilt),
    y: hcy + crownRelY * Math.cos(this.headTilt),
  };
  const basePt = this.spinePoint(1.0, breath);

  ctx.save();
  if (!this.chromaKeyBg) {
    ctx.shadowColor = s.isDarkBase ? 'rgba(18, 17, 18, 0.42)' : 'rgba(30, 32, 42, 0.22)';
    ctx.shadowBlur = 0; /* perf: no per-frame blur */
    if (!s.isDarkBase) ctx.shadowOffsetY = 2;
  }

  // 1) Grounded hind paws always rendered in seated posture (dangle gently when scruffed!)
  ctx.fillStyle = s.pawColor;
  ctx.strokeStyle = s.pawOutlineColor || s.outlineColor || 'transparent';
  ctx.lineWidth = 1.85;
  const scruffFootDrop = Math.min(1, this.scruffAmount) * 12.0;
  const scruffFootSway = Math.min(1, this.scruffAmount) * this.scruffSwing * 14;
  const scruffFootRot = Math.min(1, this.scruffAmount) * this.scruffSwing * 0.24;
  const scruffFootScaleX = 1 - Math.min(1, this.scruffAmount) * 0.14;
  const scruffFootScaleY = 1 + Math.min(1, this.scruffAmount) * 0.24;
  for (const [fx, fy, rx, ry] of [
    [basePt.x - 42 + scruffFootSway, basePt.y - 3 + scruffFootDrop, 14.5 * scruffFootScaleX, 11.5 * scruffFootScaleY],
    [basePt.x + 32 + scruffFootSway, basePt.y - 1 + scruffFootDrop, 15.0 * scruffFootScaleX, 11.5 * scruffFootScaleY],
  ]) {
    ctx.beginPath();
    ctx.ellipse(fx, fy, rx, ry, scruffFootRot, 0, Math.PI * 2);
    ctx.fill();
    if (s.pawOutlineColor || s.outlineColor) {
      ctx.save();
      ctx.shadowBlur =0; /* perf: no per-frame blur */
      ctx.shadowOffsetY = 0;
      ctx.stroke();
      ctx.restore();
    }
  }

  // 2) Unified flexible body path (supports round, square Tibetan fox, wide tiger, fox & oval silhouettes)
  const traceBodyPath = () => {
    ctx.beginPath();
    const crownCos = Math.cos(this.headTilt);
    const crownSin = Math.sin(this.headTilt);
    const shoulderInset = 14 * (1 - jawSq * 0.35);
    const shoulderLift = 6 * (1 - jawSq * 0.30) + (isOval ? 3 : 0);
    const crownArch = -2 + jawSq * 1.4 - (isOval ? 4 : 0);
    ctx.moveTo(
      leftPts[0].x + shoulderInset * crownCos + shoulderLift * crownSin,
      leftPts[0].y + shoulderInset * crownSin - shoulderLift * crownCos,
    );
    ctx.quadraticCurveTo(
      crownPt.x,
      crownPt.y + crownArch,
      rightPts[0].x - shoulderInset * crownCos + shoulderLift * crownSin,
      rightPts[0].y - shoulderInset * crownSin - shoulderLift * crownCos,
    );
    ctx.lineTo(rightPts[0].x, rightPts[0].y);
    for (let i = 0; i < rightPts.length - 1; i++) {
      const p0 = rightPts[i];
      const p1 = rightPts[i + 1];
      if (jawSq > 0.35 && i <= 2) {
        // Crisp straighter box-cheek side for square face (e.g. Tibetan fox)
        const k = 0.5 + jawSq * 0.36;
        ctx.quadraticCurveTo(p0.x, p0.y, p0.x + (p1.x - p0.x) * k, p0.y + (p1.y - p0.y) * k);
      } else {
        ctx.quadraticCurveTo(p0.x, p0.y, (p0.x + p1.x) * 0.5, (p0.y + p1.y) * 0.5);
      }
    }
    ctx.lineTo(rightPts[rightPts.length - 1].x, rightPts[rightPts.length - 1].y);
    ctx.quadraticCurveTo(basePt.x + purrShift, basePt.y + 6, leftPts[leftPts.length - 1].x, leftPts[leftPts.length - 1].y);
    for (let i = leftPts.length - 1; i > 0; i--) {
      const p0 = leftPts[i];
      const p1 = leftPts[i - 1];
      if (jawSq > 0.35 && i <= 3) {
        const k = 0.5 + jawSq * 0.36;
        ctx.quadraticCurveTo(p0.x, p0.y, p0.x + (p1.x - p0.x) * k, p0.y + (p1.y - p0.y) * k);
      } else {
        ctx.quadraticCurveTo(p0.x, p0.y, (p0.x + p1.x) * 0.5, (p0.y + p1.y) * 0.5);
      }
    }
    ctx.lineTo(leftPts[0].x, leftPts[0].y);
    ctx.closePath();
  };

  traceBodyPath();
  const furGrad = ctx.createRadialGradient(hcx, hcy + 65, 18, basePt.x, basePt.y - 60, 150);
  furGrad.addColorStop(0.0, s.furColor);
  furGrad.addColorStop(1.0, s.furSecondaryColor);
  ctx.fillStyle = furGrad;
  ctx.fill();

  // 3) Clipped coat pattern markings & custom spots
  ctx.save();
  ctx.shadowBlur =0; /* perf: no per-frame blur */
  ctx.shadowOffsetY = 0;
  ctx.clip();

  // Compute live torso spine angle so chest/belly bibs, flanks, stripes, and spots tilt seamlessly
  // with the leaning body instead of staying rigidly vertical (#121).
  const upperTorso = this.spinePoint(0.50, breath);
  const lowerTorso = this.spinePoint(0.92, breath);
  const torsoTilt = Math.atan2(upperTorso.x - lowerTorso.x, Math.max(1, lowerTorso.y - upperTorso.y));
  const midTorso = this.spinePoint(0.70, breath);
  const bibSp = this.spinePoint(0.74, breath);

  if (s.flankColor) {
    for (const sgn of [-1, 1]) {
      ctx.save();
      ctx.globalAlpha = 0.62;
      ctx.fillStyle = s.flankColor;
      ctx.shadowColor = s.flankColor;
      ctx.shadowBlur = 0; /* perf: no per-frame blur */
      ctx.beginPath();
      ctx.ellipse(midTorso.x + purrShift + sgn * 62, midTorso.y + 6, 48, 82, sgn * -0.14 + torsoTilt, 0, Math.PI * 2);
      ctx.fill();
      ctx.restore();
    }
  }

  if (s.bellyBibColor) {
    ctx.fillStyle = s.bellyBibColor;
    ctx.beginPath();
    ctx.ellipse(bibSp.x + purrShift, bibSp.y, 36, 62, torsoTilt, 0, Math.PI * 2);
    ctx.fill();
  }

  if (s.pattern === 'tabby' && s.stripeColor) {
    ctx.save();
    ctx.translate(midTorso.x + purrShift, midTorso.y);
    ctx.rotate(torsoTilt);
    ctx.strokeStyle = s.stripeColor;
    ctx.lineCap = 'round';
    ctx.lineWidth = 4.6;
    ctx.globalAlpha = 0.65;
    for (const sgn of [-1, 1]) {
      for (let i = 0; i < 4; i++) {
        const ty = -26 + i * 20;
        ctx.beginPath();
        ctx.moveTo(sgn * 74, ty);
        ctx.quadraticCurveTo(sgn * 56, ty + 3, sgn * 42, ty + 7);
        ctx.stroke();
      }
    }
    ctx.restore();
  }

  if (s.pattern === 'calico') {
    const orangePatch = s.maskColor || '#ea9446';
    const darkPatch = s.calicoPatchColor || '#3c3634';
    ctx.save();
    ctx.shadowBlur = 0; /* perf: no per-frame blur */
    ctx.shadowColor = orangePatch;
    ctx.fillStyle = orangePatch;
    ctx.beginPath();
    ctx.ellipse(midTorso.x + purrShift - 54, midTorso.y + 10, 38, 52, -0.2 + torsoTilt, 0, Math.PI * 2);
    ctx.fill();

    ctx.shadowColor = darkPatch;
    ctx.fillStyle = darkPatch;
    ctx.beginPath();
    ctx.ellipse(midTorso.x + purrShift + 56, midTorso.y - 4, 36, 56, 0.18 + torsoTilt, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }

  // Body custom spots (follow live spinePoint(t, breath), horizontal shear & bellySwell cleanly, #144)
  for (const spot of s.spots) {
    if (spot.part !== 'body') continue;
    const rx = Math.max(2, spot.rx);
    const ry = Math.max(2, spot.ry);
    const xf = computeBodySpotTransform({
      spotX: spot.x,
      spotY: spot.y,
      spotRy: ry,
      catHeight: this.catHeight,
      purrShift,
      bellySwell,
      sampleSpine: (t) => this.spinePoint(t, breath),
    });
    ctx.save();
    ctx.translate(xf.cx, xf.cy);
    ctx.transform(xf.scaleX, 0, xf.shearX, xf.scaleY, 0, 0);
    ctx.globalAlpha = spot.opacity ?? 0.85;
    ctx.fillStyle = spot.color;
    ctx.beginPath();
    ctx.ellipse(0, 0, rx, ry, spot.rotation || 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }

  // Head-space patterns (rotate seamlessly with headTilt!)
  ctx.save();
  ctx.translate(hcx, hcy);
  ctx.rotate(this.headTilt);
  const maskShift = this.faceTurnX * 0.72;

  if (s.pattern === 'bicolor' && s.maskColor) {
    ctx.save();
    ctx.fillStyle = s.maskColor;
    ctx.shadowColor = s.maskColor;
    ctx.shadowBlur = 0; /* perf: no per-frame blur */
    ctx.beginPath();
    ctx.moveTo(-74, -44);
    ctx.lineTo(74, -44);
    ctx.lineTo(70, 20);
    ctx.quadraticCurveTo(maskShift + 42, 18, maskShift + 26, 9);
    ctx.quadraticCurveTo(maskShift + 17, 0, maskShift + 13.5, -13);
    ctx.quadraticCurveTo(maskShift + 7, -21.5, maskShift, -22.5);
    ctx.quadraticCurveTo(maskShift - 7, -21.5, maskShift - 13.5, -13);
    ctx.quadraticCurveTo(maskShift - 17, 0, maskShift - 26, 9);
    ctx.quadraticCurveTo(maskShift - 42, 18, -70, 20);
    ctx.closePath();
    ctx.fill();
    if (s.foreheadBridgeColor) {
      ctx.fillStyle = s.foreheadBridgeColor;
      ctx.shadowBlur = 0; /* perf: no per-frame blur */
      ctx.beginPath();
      ctx.ellipse(maskShift, -32, 18, 9, 0, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.restore();
  } else if (s.pattern === 'tuxedo' && s.bellyBibColor) {
    ctx.fillStyle = s.bellyBibColor;
    ctx.beginPath();
    ctx.ellipse(maskShift, 22, 26, 15, 0, 0, Math.PI * 2);
    ctx.fill();
  } else if (s.pattern === 'siamese' && s.maskColor) {
    ctx.save();
    ctx.fillStyle = s.maskColor;
    ctx.shadowColor = s.maskColor;
    ctx.shadowBlur = 0; /* perf: no per-frame blur */
    ctx.beginPath();
    ctx.ellipse(maskShift, 3, 42, 27, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  } else if (s.pattern === 'raccoon' && s.maskColor && s.bellyBibColor) {
    // Same eye centres as drawCustomEyes (same head space, wShift === maskShift).
    const fy = -1 + contour.eyeOffsetY * 11.0;
    const eyeDx = 23.0 * contour.eyeSpacing;
    const m = maskShift;
    ctx.save();
    ctx.shadowBlur = 0; /* perf: no per-frame blur */
    // White face band: brows across both eyes, narrowing down to the muzzle.
    ctx.fillStyle = s.bellyBibColor;
    ctx.beginPath();
    ctx.moveTo(m - 60, fy + 4);
    ctx.bezierCurveTo(m - 60, fy - 12, m - 32, fy - 21, m, fy - 21);
    ctx.bezierCurveTo(m + 32, fy - 21, m + 60, fy - 12, m + 60, fy + 4);
    ctx.bezierCurveTo(m + 56, fy + 20, m + 34, fy + 24, m + 26, fy + 38);
    ctx.quadraticCurveTo(m, fy + 46, m - 26, fy + 38);
    ctx.bezierCurveTo(m - 34, fy + 24, m - 56, fy + 20, m - 60, fy + 4);
    ctx.closePath();
    ctx.fill();
    // Bandit mask: one patch per eye, outer ends dropping towards the cheeks.
    ctx.fillStyle = s.maskColor;
    for (const side of [-1, 1]) {
      ctx.beginPath();
      ctx.ellipse(
        m + side * (eyeDx + 4),
        fy + 2,
        28 * contour.eyeScale,
        17 * contour.eyeScale,
        side * 0.36,
        0,
        Math.PI * 2,
      );
      ctx.fill();
    }
    if (s.foreheadBridgeColor) {
      ctx.fillStyle = s.foreheadBridgeColor;
      ctx.beginPath();
      ctx.moveTo(m - 5, fy - 58);
      ctx.lineTo(m + 5, fy - 58);
      ctx.quadraticCurveTo(m + 4, fy - 30, m, fy - 18);
      ctx.quadraticCurveTo(m - 4, fy - 30, m - 5, fy - 58);
      ctx.closePath();
      ctx.fill();
    }
    ctx.restore();
  } else if (s.pattern === 'calico') {
    const orangePatch = s.maskColor || '#ea9446';
    const darkPatch = s.calicoPatchColor || '#3c3634';
    ctx.save();
    ctx.shadowBlur = 0; /* perf: no per-frame blur */
    ctx.fillStyle = orangePatch;
    ctx.shadowColor = orangePatch;
    ctx.beginPath();
    ctx.ellipse(-34 + maskShift * 0.4, -18, 34, 28, -0.25, 0, Math.PI * 2);
    ctx.fill();
    ctx.fillStyle = darkPatch;
    ctx.shadowColor = darkPatch;
    ctx.beginPath();
    ctx.ellipse(36 + maskShift * 0.4, -16, 32, 26, 0.25, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  } else if (s.pattern === 'tabby' && s.stripeColor) {
    // Iconic tabby forehead "M" & cheek stripes!
    ctx.strokeStyle = s.stripeColor;
    ctx.lineWidth = 3.2;
    ctx.lineCap = 'round';
    ctx.lineJoin = 'round';
    ctx.globalAlpha = 0.78;
    // Center M stripes on forehead
    ctx.beginPath();
    ctx.moveTo(maskShift - 11, -30);
    ctx.lineTo(maskShift - 8, -19);
    ctx.moveTo(maskShift, -32);
    ctx.lineTo(maskShift, -18);
    ctx.moveTo(maskShift + 11, -30);
    ctx.lineTo(maskShift + 8, -19);
    ctx.stroke();
    // Cheek tiger stripes
    ctx.lineWidth = 2.8;
    for (const sgn of [-1, 1]) {
      ctx.beginPath();
      ctx.moveTo(sgn * 58, 6);
      ctx.lineTo(sgn * 42, 9);
      ctx.moveTo(sgn * 56, 14);
      ctx.lineTo(sgn * 41, 16);
      ctx.stroke();
    }
    ctx.globalAlpha = 1;
  }

  // Head custom spots
  for (const spot of s.spots) {
    if (spot.part !== 'head') continue;
    ctx.save();
    ctx.globalAlpha = spot.opacity ?? 0.85;
    ctx.fillStyle = spot.color;
    ctx.beginPath();
    ctx.ellipse(
      maskShift + spot.x * 52,
      spot.y * 36,
      Math.max(2, spot.rx),
      Math.max(2, spot.ry),
      spot.rotation || 0,
      0,
      Math.PI * 2,
    );
    ctx.fill();
    ctx.restore();
  }

  ctx.restore(); // end head-space patterns
  ctx.restore(); // end body clip

  if (s.outlineColor) {
    ctx.save();
    ctx.shadowBlur =0; /* perf: no per-frame blur */
    ctx.shadowOffsetY = 0;
    traceBodyPath();
    ctx.strokeStyle = s.outlineColor;
    ctx.lineWidth = 1.8;
    ctx.lineJoin = 'round';
    ctx.stroke();
    ctx.restore();
  }

  // 4) Ears, face features & eyes in head-space
  ctx.save();
  ctx.translate(hcx, hcy);
  ctx.rotate(this.headTilt);

  const nowEar = performance.now();
  const earAct = this.idleAct;
  const earActU = earAct && earAct.kind === 'ear' ? Math.max(0, Math.min(1, (nowEar - earAct.t0) / earAct.dur)) : 0;
  const lFlick = earAct && earAct.kind === 'ear' && earAct.side === -1 ? Math.sin(earActU * Math.PI * 3) * 0.24 * (1 - earActU) : 0;
  const rFlick = earAct && earAct.kind === 'ear' && earAct.side === 1 ? Math.sin(earActU * Math.PI * 3) * 0.24 * (1 - earActU) : 0;
  const lTwitch = Math.sin(this.earTwitchLeft * Math.PI) * 0.12 + lFlick + this.groomEarPressLeft * 0.44;
  const rTwitch = Math.sin(this.earTwitchRight * Math.PI) * 0.12 + rFlick + this.groomEarPressRight * 0.44;
  const earPerk = this.earPerkSpring.x;
  const airplaneDrop = Math.max(0, -earPerk) * 11;
  const airplaneSpread = Math.max(0, -earPerk) * 6;

  const earShape = contour.earShape;
  const earScale = contour.earScale;
  const earMountX =
    (33 * (0.45 + 0.55 * hwScale) +
      jawSq * 5.0 +
      (earShape === 'floppy' ? 6.5 : earShape === 'folded' ? 3.5 : 0)) *
    contour.earSpacing;
  const earMountY =
    -28 -
    jawSq * 2.5 -
    (isOval ? 3.5 : 0) +
    (earShape === 'floppy' ? 11.5 : earShape === 'folded' ? 5.5 : 0);

  const drawCustomEar = (sideSign: -1 | 1, twitch: number) => {
    ctx.save();
    ctx.translate(sideSign * (earMountX + airplaneSpread) + this.faceTurnX * 0.18, earMountY + airplaneDrop);
    const baseEarRot =
      earShape === 'wide' ? 0.28 : earShape === 'folded' ? 0.34 : earShape === 'floppy' ? 0.14 : 0.08;
    ctx.rotate(sideSign * (baseEarRot + contour.earTilt - earPerk + twitch));
    ctx.scale(earScale, earScale);

    const earPath = (strokeOnly = false) => {
      ctx.beginPath();
      if (earShape === 'round') {
        // Tiger / bear / panda rounded semicircular ear
        const r = 17.5;
        ctx.arc(sideSign * 1, -2, r, Math.PI * 0.92, Math.PI * 2.08);
        if (!strokeOnly) ctx.closePath();
      } else if (earShape === 'tall') {
        // Fox / bunny / corgi tall alert pointed ear
        ctx.moveTo(sideSign * 16, 18);
        ctx.bezierCurveTo(sideSign * 18, -12, sideSign * 11, -38, sideSign * 2, -37);
        ctx.bezierCurveTo(sideSign * -8, -34, sideSign * -15, -14, sideSign * -17, 10);
        if (!strokeOnly) ctx.closePath();
      } else if (earShape === 'small') {
        // Compact low-profile ear (Tibetan fox / sea otter)
        ctx.moveTo(sideSign * 14, 12);
        ctx.bezierCurveTo(sideSign * 14, -4, sideSign * 9, -15, sideSign * 2, -14);
        ctx.bezierCurveTo(sideSign * -6, -13, sideSign * -12, -3, sideSign * -14, 8);
        if (!strokeOnly) ctx.closePath();
      } else if (earShape === 'wide') {
        // Flared wide fennec / caracal ear
        ctx.moveTo(sideSign * 24, 20);
        ctx.bezierCurveTo(sideSign * 28, -8, sideSign * 20, -28, sideSign * 7, -27);
        ctx.bezierCurveTo(sideSign * -8, -23, sideSign * -18, -8, sideSign * -22, 10);
        if (!strokeOnly) ctx.closePath();
      } else if (earShape === 'folded') {
        // Scottish Fold cute downward-bent rounded ear cap
        ctx.moveTo(sideSign * -15, 7);
        ctx.bezierCurveTo(sideSign * -12, -8, sideSign * 2, -15, sideSign * 14, -6);
        ctx.bezierCurveTo(sideSign * 23, 1, sideSign * 24, 15, sideSign * 13, 19);
        ctx.bezierCurveTo(sideSign * 4, 21, sideSign * -7, 15, sideSign * -15, 7);
        if (!strokeOnly) ctx.closePath();
      } else if (earShape === 'floppy') {
        // Puppy / lop-bunny soft plush drooping side ear
        ctx.moveTo(sideSign * -10, -4);
        ctx.bezierCurveTo(sideSign * 2, -12, sideSign * 16, -6, sideSign * 20, 10);
        ctx.bezierCurveTo(sideSign * 25, 29, sideSign * 18, 46, sideSign * 7, 45);
        ctx.bezierCurveTo(sideSign * -5, 44, sideSign * -12, 26, sideSign * -11, 8);
        if (!strokeOnly) ctx.closePath();
      } else {
        ctx.moveTo(sideSign * 19, strokeOnly ? 17 : 20);
        ctx.bezierCurveTo(sideSign * 19, -8, sideSign * 12, -23, sideSign * 3, -21);
        ctx.bezierCurveTo(sideSign * -8, -18, sideSign * -16, -6, sideSign * (strokeOnly ? -19 : -21), strokeOnly ? 5 : 8);
        if (!strokeOnly) ctx.closePath();
      }
    };

    const baseEarCol =
      s.pattern === 'calico' && sideSign === -1
        ? s.maskColor || s.earOuterColor
        : s.earOuterColor;
    const earGrad = ctx.createLinearGradient(
      0,
      earShape === 'tall' ? -37 : earShape === 'floppy' ? -10 : -23,
      0,
      earShape === 'floppy' ? 46 : 18,
    );
    earGrad.addColorStop(0.0, s.earTipColor || baseEarCol);
    earGrad.addColorStop(1.0, baseEarCol);
    ctx.fillStyle = earGrad;
    earPath(false);
    ctx.fill();

    ctx.shadowBlur =0; /* perf: no per-frame blur */
    ctx.shadowOffsetY = 0;

    if (s.outlineColor) {
      ctx.strokeStyle = s.outlineColor;
      ctx.lineWidth = 1.85 / Math.max(0.7, earScale);
      ctx.lineCap = 'round';
      earPath(true);
      ctx.stroke();
    }

    if (earShape === 'folded') {
      // Subtle fold crease shadow so folded ear reads unmistakably as bent forward
      ctx.strokeStyle = s.outlineColor || 'rgba(0, 0, 0, 0.24)';
      ctx.lineWidth = 1.4 / Math.max(0.7, earScale);
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(sideSign * -8, 1);
      ctx.quadraticCurveTo(sideSign * 4, -3, sideSign * 14, 5);
      ctx.stroke();
    } else if (s.earInnerColor) {
      ctx.fillStyle = s.earInnerColor;
      ctx.beginPath();
      if (earShape === 'round') {
        ctx.arc(sideSign * 1, -1, 10.2, Math.PI * 0.95, Math.PI * 2.05);
      } else if (earShape === 'tall') {
        ctx.moveTo(sideSign * 9, 9);
        ctx.bezierCurveTo(sideSign * 10, -8, sideSign * 6, -24, sideSign * 1.5, -23);
        ctx.bezierCurveTo(sideSign * -4, -20, sideSign * -8, -6, sideSign * -9, 7);
      } else if (earShape === 'small') {
        ctx.moveTo(sideSign * 8, 6);
        ctx.bezierCurveTo(sideSign * 8, -2, sideSign * 5, -9, sideSign * 1, -8);
        ctx.bezierCurveTo(sideSign * -3, -7, sideSign * -7, -1, sideSign * -7, 5);
      } else if (earShape === 'floppy') {
        ctx.ellipse(sideSign * 4, 22, 6.2, 13.5, sideSign * -0.1, 0, Math.PI * 2);
      } else {
        ctx.moveTo(sideSign * 11, 10);
        ctx.bezierCurveTo(sideSign * 11, -3, sideSign * 7, -13, sideSign * 2, -11);
        ctx.bezierCurveTo(sideSign * -4, -9, sideSign * -9, -1, sideSign * -10, 8);
      }
      ctx.closePath();
      ctx.fill();
    }

    if (s.earTuftColor && earShape !== 'folded' && earShape !== 'floppy') {
      ctx.strokeStyle = s.earTuftColor;
      ctx.lineWidth = 1.5;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(sideSign * -6, 6);
      ctx.quadraticCurveTo(sideSign * -1, 3, sideSign * 5, 6);
      ctx.moveTo(sideSign * -3, 10);
      ctx.quadraticCurveTo(sideSign * 2, 7.5, sideSign * 7, 10);
      ctx.stroke();
    }
    ctx.restore();
  };

  this.drawHeadphonesBack(ctx);
  drawCustomEar(-1, lTwitch);
  drawCustomEar(1, rTwitch);

  ctx.shadowBlur =0; /* perf: no per-frame blur */
  ctx.shadowOffsetY = 0;
  const wShift = this.faceTurnX * 0.72;

  // Blush on petting / chin scratch / kneading (or permanent soft blush when blushAlways is true)
  const blushFloor = contour.blushAlways ? 0.62 : 0;
  const customBlushAmt = Math.max(
    blushFloor,
    this.squintAmount,
    this.chinAmount * 1.15,
    this.kneadAmount * 0.85,
  );
  const blushX = 30 * (0.55 + 0.45 * contour.eyeSpacing);
  const blushY = 13 + contour.eyeOffsetY * 6.0;
  const bScale = contour.blushScale;
  if (s.blushColor && customBlushAmt > 0.12) {
    ctx.save();
    ctx.globalAlpha = 0.42 * Math.min(1.25, customBlushAmt);
    ctx.fillStyle = s.blushColor;
    ctx.beginPath();
    ctx.ellipse(wShift - blushX, blushY, 8.5 * bScale, 4.6 * bScale, -0.08, 0, Math.PI * 2);
    ctx.ellipse(wShift + blushX, blushY, 8.5 * bScale, 4.6 * bScale, 0.08, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  } else if (this.chinAmount > 0.2 || contour.blushAlways) {
    ctx.save();
    ctx.globalAlpha = Math.max(contour.blushAlways ? 0.28 : 0, 0.24 * this.chinAmount);
    ctx.fillStyle = '#ffa8ba';
    ctx.beginPath();
    ctx.ellipse(wShift - blushX, blushY + 1, 7.5 * bScale, 4.0 * bScale, -0.08, 0, Math.PI * 2);
    ctx.ellipse(wShift + blushX, blushY + 1, 7.5 * bScale, 4.0 * bScale, 0.08, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }

  // Nose (supports cat / round / wide / small / none + noseScale + noseOffsetY)
  const customMouthOpen = Math.max(this.yawnAmount, this.tailYowlAmount);
  const customNoseWiggleY = -1.4 * this.boopCrossEye - 1.3 * Math.max(this.yawnAmount, this.tailYowlAmount * 0.85);
  const noseBaseY = 11.4 + contour.noseOffsetY * 7.0 + customNoseWiggleY;
  const nScale = contour.noseScale;
  if (s.noseColor && contour.noseShape !== 'none') {
    ctx.save();
    ctx.translate(wShift, noseBaseY);
    ctx.scale(nScale, nScale);
    ctx.fillStyle = s.noseColor;
    ctx.beginPath();
    if (contour.noseShape === 'round') {
      ctx.ellipse(0, 0, 4.3, 3.3, 0, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = 'rgba(255,255,255,0.32)';
      ctx.beginPath();
      ctx.ellipse(-1.2, -1.0, 1.3, 0.8, -0.2, 0, Math.PI * 2);
      ctx.fill();
    } else if (contour.noseShape === 'wide') {
      ctx.moveTo(-6.2, -1.8);
      ctx.quadraticCurveTo(0, -3.2, 6.2, -1.8);
      ctx.quadraticCurveTo(5.2, 2.8, 0, 3.4);
      ctx.quadraticCurveTo(-5.2, 2.8, -6.2, -1.8);
      ctx.closePath();
      ctx.fill();
    } else if (contour.noseShape === 'small') {
      ctx.ellipse(0, 0, 2.6, 2.0, 0, 0, Math.PI * 2);
      ctx.fill();
    } else {
      ctx.moveTo(-4.1, -1.8);
      ctx.quadraticCurveTo(0, -2.9, 4.1, -1.8);
      ctx.quadraticCurveTo(3.2, 2.4, 0, 2.9);
      ctx.quadraticCurveTo(-3.2, 2.4, -4.1, -1.8);
      ctx.closePath();
      ctx.fill();
    }
    ctx.restore();
  }

  // Mouth (supports w / smile / flat / open / blep / none + mouthScale + mouthOffsetY)
  const mouthBaseY = 16.6 + contour.mouthOffsetY * 7.0;
  const mScale = contour.mouthScale;
  if (s.mouthColor && contour.mouthShape !== 'none' && customMouthOpen < 0.12) {
    ctx.save();
    ctx.globalAlpha = 1 - customMouthOpen / 0.12;
    ctx.translate(wShift, mouthBaseY);
    ctx.scale(mScale, mScale);
    ctx.strokeStyle = s.mouthColor;
    ctx.lineWidth = 1.35 / Math.max(0.75, Math.sqrt(mScale));
    ctx.lineCap = 'round';
    if (contour.mouthShape === 'smile') {
      ctx.beginPath();
      ctx.moveTo(-6.2, -0.5);
      ctx.quadraticCurveTo(0, 4.6, 6.2, -0.5);
      ctx.stroke();
    } else if (contour.mouthShape === 'flat') {
      ctx.beginPath();
      ctx.moveTo(-5.8, 0.6);
      ctx.quadraticCurveTo(0, 0.2, 5.8, 0.6);
      ctx.stroke();
    } else if (contour.mouthShape === 'open') {
      ctx.fillStyle = '#c85b6f';
      ctx.beginPath();
      ctx.ellipse(0, 1.5, 3.2, 3.8, 0, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();
    } else {
      // Classic 'w' or 'blep' (blep adds adorable tiny pink sticking-out tongue below center!)
      if (contour.mouthShape === 'blep') {
        ctx.fillStyle = '#f489a0';
        ctx.beginPath();
        ctx.moveTo(-2.7, 0.6);
        ctx.bezierCurveTo(-3.0, 5.6, 3.0, 5.6, 2.7, 0.6);
        ctx.closePath();
        ctx.fill();
        ctx.strokeStyle = '#d4667e';
        ctx.lineWidth = 0.9;
        ctx.stroke();
        ctx.strokeStyle = s.mouthColor;
        ctx.lineWidth = 1.35 / Math.max(0.75, Math.sqrt(mScale));
      }
      ctx.beginPath();
      ctx.moveTo(-5.8, 0.0);
      ctx.quadraticCurveTo(-2.9, 3.0, 0, -0.2);
      ctx.quadraticCurveTo(2.9, 3.0, 5.8, 0.0);
      ctx.stroke();
    }
    ctx.restore();
  }
  this.drawYawnOrLickMouth(ctx, wShift, s.mouthColor || s.outlineColor || '#3a232b');

  // Whiskers (whiskerLength = 0 cleanly hides whiskers for non-cat animals!)
  if (contour.whiskerLength > 0.01) {
    const whiskerAnchorX = 34 * (0.55 + 0.45 * hwScale);
    ctx.strokeStyle = s.whiskerColor;
    ctx.lineWidth = 1.1;
    ctx.lineCap = 'round';
    const leftLen = Math.max(11, 16 - this.faceTurnX * 0.7) * contour.whiskerLength;
    const rightLen = Math.max(11, 16 + this.faceTurnX * 0.7) * contour.whiskerLength;
    for (let i = 0; i < 3; i++) {
      const wy = 16 + i * 5.0;
      strokeWhisker(ctx, -whiskerAnchorX + wShift, wy, -1, leftLen, i);
      strokeWhisker(ctx, whiskerAnchorX + wShift, wy, 1, rightLen, i);
    }
  }

  this.drawCustomEyes(ctx, s, wShift, -1 + contour.eyeOffsetY * 11.0);
  this.drawHeadphonesFront(ctx);

  ctx.restore();
  ctx.restore();
}

export function drawCustomEyes(this: KuroCatEngine, ctx: CanvasRenderingContext2D, s: ResolvedSkin, cx: number, eyeY: number): void {
  const nowEye = performance.now();
  const slowBlinkVal =
    this.idleAct && this.idleAct.kind === 'slowBlink'
      ? 0.92 * Math.sin(Math.max(0, Math.min(1, (nowEye - this.idleAct.t0) / this.idleAct.dur)) * Math.PI)
      : 0;
  const blinkVal = Math.max(this.isBlinking ? 1 - Math.abs(this.blinkProgress - 1) : 0, slowBlinkVal);
  const yawnClose = Math.min(1, this.yawnAmount * 1.45);
  const stretchClose = Math.min(1, this.stretchAmount * 1.25);
  const groomClose = Math.min(0.85, this.groomAmount * 0.95);
  const curiousEye = this.curiousEye;
  const closedness = Math.max(
    blinkVal,
    curiousEye.lid,
    this.squintAmount * 0.85,
    this.privacyClose,
    this.sleepAmount,
    this.dozeLidClose,
    yawnClose,
    stretchClose,
    groomClose,
    this.focusCloseAmount,
  );
  const live = this.liveMotion;
  const curious = Math.min(1, this.curiousAmount);
  const scruff = Math.min(1, this.scruffAmount);
  const cross = this.crossAmount;
  const contour = s.contour;
  const eScale = contour.eyeScale;
  const eAspect = contour.eyeAspect;
  const eyeXs = [cx - 23.0 * contour.eyeSpacing, cx + 23.0 * contour.eyeSpacing];
  const rx = (14.8 * eScale + this.typingHunch * 1.0) * (1 + curious * 0.06 + scruff * 0.09);
  const ry = (13.4 * eScale * eAspect - this.typingHunch * 0.5) * (1 + curious * 0.09 + scruff * 0.13);

  for (let idx = 0; idx < 2; idx++) {
    const side: -1 | 1 = idx === 0 ? -1 : 1;
    ctx.save();
    ctx.translate(eyeXs[idx], eyeY);

    if (this.privacyClose > 0.45 || this.sleepAmount > 0.52) {
      ctx.strokeStyle = s.squintColor;
      ctx.lineWidth = 2.9;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(-13.5 * eScale, -0.5);
      ctx.quadraticCurveTo(0, 5.2 * eScale, 13.5 * eScale, -0.5);
      ctx.stroke();
      ctx.restore();
      continue;
    }

    const forceOpen = this.boopCrossEye > 0.05 || this.dizzyAmount > 0.05;
    if (!forceOpen && (yawnClose > 0.48 || stretchClose > 0.52 || (this.chinAmount > 0.36 && blinkVal < 0.3))) {
      ctx.strokeStyle = s.squintColor;
      ctx.lineWidth = 2.9;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(-12.5 * eScale, 2.2);
      ctx.quadraticCurveTo(0, -4.8 * eScale, 12.5 * eScale, 2.2);
      ctx.stroke();
      ctx.restore();
      continue;
    }

    if (!forceOpen && (this.squintAmount > 0.38 || groomClose > 0.48) && blinkVal < 0.3) {
      if (s.squintGlowColor) {
        ctx.strokeStyle = s.squintGlowColor;
        ctx.lineWidth = 4.4;
        ctx.lineCap = 'round';
        ctx.beginPath();
        ctx.moveTo(-12.5 * eScale, 0.2);
        ctx.quadraticCurveTo(0, 2.2 * eScale, 12.5 * eScale, 1.8);
        ctx.stroke();
      }
      ctx.strokeStyle = s.squintColor;
      ctx.lineWidth = 2.8;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(-13.5 * eScale, -0.5);
      ctx.quadraticCurveTo(0, 1.4 * eScale, 13.5 * eScale, 1.2);
      ctx.stroke();
      ctx.restore();
      continue;
    }

    if (!forceOpen && live && this.focusCloseAmount > 0.6) {
      // Lively: relaxed shut eyes while typing steadily
      ctx.strokeStyle = s.squintColor;
      ctx.lineWidth = 2.5;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(-13 * eScale, 0.5);
      ctx.quadraticCurveTo(0, -2.5 * eScale, 13 * eScale, 1.5);
      ctx.stroke();
      ctx.restore();
      continue;
    }

    const closednessEff = this.dizzyAmount > 0.05 ? 0 : closedness;
    const openRy = Math.max(1.2, ry * (1 - closednessEff));
    // Lively: eyes stay upright while typing (only curiosity tilts them)
    const tiltBase = live ? curious : 0.25 + this.typingHunch * 0.75;
    const curiousTilt = (idx === 0 ? -0.1 : 0.1) * tiltBase * (1 - scruff * 0.8);
    ctx.rotate(curiousTilt - side * contour.eyeTilt);

    const restSquint = this.dizzyAmount > 0.2 ? 0 : contour.eyeSquint;
    const tailLid = live && this.typingHunch > 0.3 ? 0 : this.tailGlanceAmount * 0.45;
    const lidEff = this.dizzyAmount > 0.2 ? 0 : Math.max(cross, tailLid);
    const hasLid = lidEff > 0.04 || restSquint > 0.02;
    const restDrop = -openRy + openRy * 1.12 * restSquint;
    const innerDrop = Math.max(restDrop, -openRy + openRy * 0.90 * lidEff);
    const outerDrop = Math.max(restDrop, -openRy + openRy * 0.56 * lidEff);
    const leftDrop = idx === 0 ? outerDrop : innerDrop;
    const rightDrop = idx === 0 ? innerDrop : outerDrop;

    // Clip the eye cleanly below the upper eyelid (grumpy anger or Tibetan-fox half-lidded restSquint)
    ctx.save();
    if (hasLid) {
      ctx.beginPath();
      ctx.moveTo(-rx - 4, leftDrop);
      ctx.lineTo(rx + 4, rightDrop);
      ctx.lineTo(rx + 4, openRy + 4);
      ctx.lineTo(-rx - 4, openRy + 4);
      ctx.closePath();
      ctx.clip();
    }

    const eyeTopCol = idx === 1 ? s.rightEyeColorTop : s.eyeColorTop;
    const eyeBotCol = idx === 1 ? s.rightEyeColorBottom : s.eyeColorBottom;
    const irisGrad = ctx.createLinearGradient(0, -openRy, 0, openRy);
    irisGrad.addColorStop(0.0, eyeTopCol);
    irisGrad.addColorStop(1.0, eyeBotCol);
    ctx.fillStyle = irisGrad;
    ctx.beginPath();
    if (live && closednessEff > 0.35 && closednessEff < 0.9) {
      // Lively: blink passes through a flat almond (lens) shape
      ctx.moveTo(-rx, 0);
      ctx.quadraticCurveTo(0, -openRy * 2, rx, 0);
      ctx.quadraticCurveTo(0, openRy * 2, -rx, 0);
      ctx.closePath();
    } else {
      ctx.ellipse(0, 0, rx, openRy, 0, 0, Math.PI * 2);
    }
    ctx.fill();

    ctx.save();
    ctx.clip();
    if (openRy > 3.2) {
      const normalAlpha = 1 - this.dizzyAmount;
      if (normalAlpha > 0.02) {
        ctx.save();
        if (normalAlpha < 0.99) ctx.globalAlpha *= normalAlpha;
        const boopShrink = 1 - this.boopCrossEye * 0.26;
        const pMul = contour.pupilScale * eScale;
        const pShape = contour.pupilShape;
        let pupilRx: number;
        let pupilRy: number;
        if (pShape === 'round') {
          const rP = (7.4 + curiousEye.dilate * 3.4 + scruff * 2.8 + this.typingEnergy * 0.6) * pMul * (1 - cross * 0.24) * boopShrink;
          pupilRx = Math.min(rx - 2.2, rP);
          pupilRy = Math.min(openRy - 1.4, rP);
        } else if (pShape === 'slit') {
          pupilRx = Math.min(
            rx - 2.4,
            (2.8 + Math.max(0, curiousEye.dilate) * 4.6 + scruff * 3.8 + this.typingEnergy * 0.4) * pMul * (1 - cross * 0.35) * boopShrink,
          );
          pupilRy = Math.min(
            openRy - 1.0,
            (9.8 + curiousEye.dilate * 1.4 + scruff * 1.6) * pMul * eAspect * boopShrink,
          );
        } else if (pShape === 'dot') {
          const rDot = (4.0 + curiousEye.dilate * 1.8 + scruff * 1.6) * pMul * boopShrink;
          pupilRx = Math.min(rx - 2.4, rDot);
          pupilRy = Math.min(openRy - 1.4, rDot);
        } else {
          pupilRx = Math.min(
            rx - 2.4,
            (6.2 + curiousEye.dilate * 4.2 + scruff * 3.4 + this.typingEnergy * 0.8) * pMul * (1 - cross * 0.34) * boopShrink,
          );
          pupilRy = Math.min(
            openRy - 1.4,
            (8.8 + curiousEye.dilate * 1.9 + scruff * 2.2) * pMul * eAspect * (1 - cross * 0.08) * boopShrink,
          );
        }
        const maxTravelX = Math.max(2.0, rx - pupilRx - 1.0);
        const maxTravelY = Math.max(1.8, openRy - pupilRy - 0.6);
        const crossEyeDir = idx === 0 ? 1 : -1;
        const gazeXEff =
          this.eyeLookX * (1 - this.boopCrossEye) + crossEyeDir * 1.0 * this.boopCrossEye;
        const gazeYEff =
          this.eyeLookY * (1 - this.boopCrossEye) + 0.48 * this.boopCrossEye;
        const px = Math.max(-maxTravelX, Math.min(maxTravelX, gazeXEff * maxTravelX));
        const py = Math.max(-maxTravelY, Math.min(maxTravelY, gazeYEff * maxTravelY));
        ctx.fillStyle = s.pupilColor;
        ctx.beginPath();
        if (pShape === 'slit') {
          ctx.moveTo(px, py - pupilRy);
          ctx.quadraticCurveTo(px + pupilRx * 1.35, py, px, py + pupilRy);
          ctx.quadraticCurveTo(px - pupilRx * 1.35, py, px, py - pupilRy);
          ctx.closePath();
        } else {
          ctx.ellipse(px, py, pupilRx, pupilRy, 0, 0, Math.PI * 2);
        }
        ctx.fill();

        if (pShape === 'star') {
          const sr = Math.max(2.6, Math.min(pupilRx, pupilRy) * 0.82);
          ctx.fillStyle = 'rgba(255, 255, 255, 0.92)';
          ctx.beginPath();
          for (let k = 0; k < 8; k++) {
            const ang = (k / 8) * Math.PI * 2 - Math.PI / 2;
            const rad = k % 2 === 0 ? sr : sr * 0.32;
            const sx = px + Math.cos(ang) * rad;
            const sy = py + Math.sin(ang) * rad;
            if (k === 0) ctx.moveTo(sx, sy);
            else ctx.lineTo(sx, sy);
          }
          ctx.closePath();
          ctx.fill();
        }

        const sparkleBoost = Math.max(curiousEye.sparkle, scruff * 0.75, this.boopCrossEye * 0.65);
        if (s.eyeCatchlight || sparkleBoost > 0.25) {
          const ca = s.eyeCatchlight ? 0.94 : Math.min(0.92, sparkleBoost * 0.95);
          ctx.fillStyle = `rgba(255, 255, 255, ${ca.toFixed(2)})`;
          ctx.beginPath();
          ctx.arc(
            px - (3.6 + sparkleBoost * 0.8) * eScale,
            py - (4.0 + sparkleBoost * 0.5) * eScale,
            (2.5 + sparkleBoost * 0.7) * Math.max(0.7, eScale),
            0,
            Math.PI * 2,
          );
          ctx.fill();
          ctx.fillStyle = `rgba(255, 255, 255, ${(ca * 0.76).toFixed(2)})`;
          ctx.beginPath();
          ctx.arc(px + 3.2 * eScale, py + 3.2 * eScale, (1.2 + sparkleBoost * 0.4) * Math.max(0.7, eScale), 0, Math.PI * 2);
          ctx.fill();
        }
        ctx.restore();
      }
      if (this.dizzyAmount > 0.02) {
        this.drawDizzySpiralEye(ctx, rx, openRy, side, s.pupilColor, this.dizzyAmount);
      }
    }
    ctx.restore();

    if (s.eyeRimColor && openRy > 2.2) {
      ctx.strokeStyle = s.eyeRimColor;
      ctx.lineWidth = 1.25;
      ctx.beginPath();
      ctx.ellipse(0, 0, rx, openRy, 0, 0, Math.PI * 2);
      ctx.stroke();
    }

    ctx.restore(); // end grumpy eyelid clip

    if (hasLid && openRy > 2.2) {
      ctx.save();
      ctx.beginPath();
      ctx.ellipse(0, 0, rx + 0.9, openRy + 0.9, 0, 0, Math.PI * 2);
      ctx.clip();
      ctx.strokeStyle = s.eyeRimColor || s.outlineColor || '#262426';
      ctx.lineWidth = 1.9;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(-rx - 2, leftDrop);
      ctx.lineTo(rx + 2, rightDrop);
      ctx.stroke();
      ctx.restore();
    }

    ctx.restore();

    // Optional sculpted eyebrows (soft / thick Shiba dots / angry / worried)
    if (contour.eyebrowStyle !== 'none') {
      ctx.save();
      const browY = eyeY - ry - 5.5;
      ctx.translate(eyeXs[idx], browY);
      ctx.fillStyle = s.eyebrowColor;
      ctx.strokeStyle = s.eyebrowColor;
      ctx.lineCap = 'round';
      if (contour.eyebrowStyle === 'thick') {
        ctx.beginPath();
        ctx.ellipse(side * -1.5, 0, 5.4 * eScale, 3.3 * eScale, side * -0.18, 0, Math.PI * 2);
        ctx.fill();
      } else if (contour.eyebrowStyle === 'angry') {
        ctx.lineWidth = 2.6;
        ctx.beginPath();
        ctx.moveTo(side * -9.5 * eScale, 2.8);
        ctx.lineTo(side * 9.5 * eScale, -3.0);
        ctx.stroke();
      } else if (contour.eyebrowStyle === 'worried') {
        ctx.lineWidth = 2.3;
        ctx.beginPath();
        ctx.moveTo(side * -9.0 * eScale, -2.6);
        ctx.quadraticCurveTo(0, -1.0, side * 9.5 * eScale, 2.8);
        ctx.stroke();
      } else {
        ctx.lineWidth = 2.0;
        ctx.beginPath();
        ctx.moveTo(side * -9.5 * eScale, 1.2);
        ctx.quadraticCurveTo(0, -3.4, side * 9.5 * eScale, 1.4);
        ctx.stroke();
      }
      ctx.restore();
    }
  }
}

export function drawCustomPlumpArm(
  this: KuroCatEngine,
  ctx: CanvasRenderingContext2D,
  s: ResolvedSkin,
  side: 'left' | 'right',
  sx: number,
  sy: number,
  px: number,
  py: number,
  squash: number,
  withCrease: boolean,
  isSmear = false,
): void {
  // Keep dark-coat tuxedo shoulders cleanly outside the white chest bib
  if (s.isDarkBase && s.bellyBibColor) {
    sx += side === 'left' ? -5 : 5;
  }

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
  const rShoulder = s.isDarkBase && s.bellyBibColor ? 13.8 : 15.2;
  const rWrist = 10.8;
  const pawRx = 14.8 * (1 + squash * 0.14);
  const pawRy = 12.0 * (1 - squash * 0.12);

  // Subtle organic plush kitten-arm bow (eliminates stiff straight-stick look!)
  const bowSide = side === 'left' ? -1 : 1;
  const bowAmp = Math.min(7.5, len * 0.052);
  const midX = (sx + wx) * 0.5 + bowSide * bowAmp * Math.abs(uy);
  const midY = (sy + wy) * 0.5 + bowAmp * 0.45 * Math.abs(ux);

  ctx.save();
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

  // Match the true rendered flank coat tone (toasted beige on Siamese; orange/charcoal flank patches on Calico!)
  const calicoPatchTone =
    s.pattern === 'calico'
      ? side === 'left'
        ? (s.maskColor || '#ea9446')
        : (s.calicoPatchColor || '#3c3634')
      : null;
  const flankTone = calicoPatchTone
    ? calicoPatchTone
    : s.flankColor
      ? blendHex(s.furSecondaryColor, s.flankColor, 0.45)
      : s.furColor;
  const contrastingArm = s.armColor.toLowerCase() !== s.furColor.toLowerCase();
  const armGrad = ctx.createLinearGradient(sx, sy, px, py);
  if (isSmear) {
    // Soft motion trail ONLY behind moving lower forearm & paw — never a ghost stick on the chest!
    armGrad.addColorStop(0.0, colorWithAlpha(s.armColor, 0.0));
    armGrad.addColorStop(0.45, colorWithAlpha(s.armColor, 0.0));
    armGrad.addColorStop(0.75, colorWithAlpha(s.armColor, 0.56));
    armGrad.addColorStop(1.0, colorWithAlpha(s.pawColor, 0.84));
  } else if (calicoPatchTone) {
    // Calico: upper shoulder flows seamlessly out of the side patch (orange left / charcoal right) into cute white kitten mittens!
    armGrad.addColorStop(0.0, colorWithAlpha(calicoPatchTone, 0.0));
    armGrad.addColorStop(0.09, colorWithAlpha(calicoPatchTone, 1.0));
    armGrad.addColorStop(0.28, colorWithAlpha(calicoPatchTone, 1.0));
    armGrad.addColorStop(0.46, colorWithAlpha(s.armColor, 1.0));
    armGrad.addColorStop(1.0, colorWithAlpha(s.armColor, 1.0));
  } else if (contrastingArm) {
    // Authentic colourpoint transition (e.g. Siamese): melts invisibly out of toasted flank into smooth espresso stockings & chocolate paws!
    const midMocha = blendHex(flankTone, s.armColor, 0.55);
    armGrad.addColorStop(0.0, colorWithAlpha(flankTone, 0.0));
    armGrad.addColorStop(0.11, colorWithAlpha(flankTone, 1.0));
    armGrad.addColorStop(0.24, colorWithAlpha(flankTone, 1.0));
    armGrad.addColorStop(0.56, colorWithAlpha(midMocha, 1.0));
    armGrad.addColorStop(0.84, colorWithAlpha(s.armColor, 1.0));
    armGrad.addColorStop(1.0, colorWithAlpha(s.pawColor, 1.0));
  } else if (s.isDarkBase) {
    // Dark-coat skins (e.g. Tuxedo): crisp clean shoulder on black flank without soft grey feathering onto white bib!
    armGrad.addColorStop(0.0, colorWithAlpha(s.armColor, 0.0));
    armGrad.addColorStop(0.04, colorWithAlpha(s.armColor, 1.0));
    armGrad.addColorStop(1.0, colorWithAlpha(s.armColor, 1.0));
  } else {
    // Same-coat light skins (Orange Tabby, solid): brisk seamless shoulder merge with ZERO body-outline bleed!
    armGrad.addColorStop(0.0, colorWithAlpha(s.armColor, 0.0));
    armGrad.addColorStop(0.10, colorWithAlpha(s.armColor, 1.0));
    armGrad.addColorStop(1.0, colorWithAlpha(s.armColor, 1.0));
  }

  ctx.fillStyle = armGrad;
  traceArmPath();
  ctx.fill();

  // Custom arm spots
  const armPart = side === 'left' ? 'leftArm' : 'rightArm';
  const armSpots = isSmear ? [] : s.spots.filter((sp) => sp.part === armPart);
  if (armSpots.length > 0 && len > 24) {
    const armAng = Math.atan2(dy, dx);
    ctx.save();
    traceArmPath();
    ctx.clip();
    for (const sp of armSpots) {
      const frac = Math.max(0.1, Math.min(0.9, sp.x));
      ctx.fillStyle = colorWithAlpha(sp.color, sp.opacity ?? 0.85);
      ctx.beginPath();
      ctx.ellipse(
        sx + ux * (len * frac) + nx * sp.y,
        sy + uy * (len * frac) + ny * sp.y,
        Math.max(2, sp.rx),
        Math.max(2, sp.ry),
        armAng + (sp.rotation || 0),
        0,
        Math.PI * 2,
      );
      ctx.fill();
    }
    ctx.restore();
  }

  // Mitten paw ball
  ctx.save();
  if (!isSmear && !s.isDarkBase && !this.chromaKeyBg) {
    ctx.shadowColor = 'rgba(36, 32, 30, 0.22)';
    ctx.shadowBlur = 0; /* perf: no per-frame blur */
    ctx.shadowOffsetY = 1.5;
  }
  ctx.fillStyle = s.pawColor;
  ctx.beginPath();
  ctx.ellipse(px, py, pawRx, pawRy, 0, 0, Math.PI * 2);
  ctx.fill();
  ctx.restore();

  const edgeColor = s.pawOutlineColor || s.outlineColor;
  if (!isSmear && edgeColor) {
    ctx.lineWidth = 1.65;
    ctx.lineCap = 'round';
    const startFrac = withCrease ? 0.22 : 0.16;
    for (const sgn of [-1, 1]) {
      // Exact de Casteljau subdivision of bowed quadratic arm contour from startFrac..1.0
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
      edgeGrad.addColorStop(0.0, colorWithAlpha(edgeColor, 0.0));
      edgeGrad.addColorStop(0.28, colorWithAlpha(edgeColor, 0.74));
      edgeGrad.addColorStop(1.0, colorWithAlpha(edgeColor, 0.90));

      ctx.strokeStyle = edgeGrad;
      ctx.beginPath();
      ctx.moveTo(esx, esy);
      ctx.quadraticCurveTo(q1x, q1y, p2x, p2y);
      ctx.stroke();
    }
    const pawAng = Math.atan2(dy, dx);
    ctx.strokeStyle = colorWithAlpha(edgeColor, 0.92);
    ctx.beginPath();
    ctx.ellipse(px, py, pawRx, pawRy, 0, pawAng - Math.PI * 0.62, pawAng + Math.PI * 0.62);
    ctx.stroke();
  } else if (!isSmear && s.armCreaseColor && withCrease && len > 28) {
    for (const sgn of [-1, 1]) {
      const csx = sx + ux * (len * 0.20) + nx * sgn * (rShoulder * 0.86);
      const csy = sy + uy * (len * 0.20) + ny * sgn * (rShoulder * 0.86);
      const cex = sx + ux * (len * 0.78) + nx * sgn * (rWrist * 1.02);
      const cey = sy + uy * (len * 0.78) + ny * sgn * (rWrist * 1.02);
      const creaseGrad = ctx.createLinearGradient(csx, csy, cex, cey);
      creaseGrad.addColorStop(0.0, colorWithAlpha(s.armCreaseColor, 0.0));
      creaseGrad.addColorStop(0.26, colorWithAlpha(s.armCreaseColor, 0.85));
      creaseGrad.addColorStop(0.84, colorWithAlpha(s.armCreaseColor, 0.72));
      creaseGrad.addColorStop(1.0, colorWithAlpha(s.armCreaseColor, 0.0));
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

export function drawCustomBentArm(
  this: KuroCatEngine,
  ctx: CanvasRenderingContext2D,
  s: ResolvedSkin,
  paw: PawState,
  breath: number,
  alpha: number,
): void {
  const sh = this.getLiveShoulder(paw, breath);
  const cp = this.getLiveCurledPawPos(paw, breath);
  const sign = paw.side === 'left' ? -1 : 1;
  const elbowX = sh.x + sign * 8;
  const elbowY = cp.y + 8;

  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';

  const calicoPatchTone =
    s.pattern === 'calico'
      ? paw.side === 'left'
        ? (s.maskColor || '#ea9446')
        : (s.calicoPatchColor || '#3c3634')
      : null;
  const flankTone = calicoPatchTone
    ? calicoPatchTone
    : s.flankColor
      ? blendHex(s.furSecondaryColor, s.flankColor, 0.45)
      : s.furColor;
  const contrastingArm = s.armColor.toLowerCase() !== s.furColor.toLowerCase();
  const bentGrad = ctx.createLinearGradient(sh.x, sh.y, cp.x, cp.y);
  if (calicoPatchTone) {
    bentGrad.addColorStop(0.0, colorWithAlpha(calicoPatchTone, 0.0));
    bentGrad.addColorStop(0.16, colorWithAlpha(calicoPatchTone, 1.0));
    bentGrad.addColorStop(0.45, colorWithAlpha(s.armColor, 1.0));
    bentGrad.addColorStop(1.0, colorWithAlpha(s.armColor, 1.0));
  } else if (contrastingArm) {
    const midMocha = blendHex(flankTone, s.armColor, 0.55);
    bentGrad.addColorStop(0.0, colorWithAlpha(flankTone, 0.0));
    bentGrad.addColorStop(0.18, colorWithAlpha(flankTone, 1.0));
    bentGrad.addColorStop(0.56, colorWithAlpha(midMocha, 1.0));
    bentGrad.addColorStop(0.86, colorWithAlpha(s.armColor, 1.0));
    bentGrad.addColorStop(1.0, colorWithAlpha(s.pawColor, 1.0));
  } else {
    bentGrad.addColorStop(0.0, colorWithAlpha(s.armColor, 0.0));
    bentGrad.addColorStop(0.16, colorWithAlpha(s.armColor, 1.0));
    bentGrad.addColorStop(1.0, colorWithAlpha(s.armColor, 1.0));
  }

  ctx.strokeStyle = bentGrad;
  ctx.lineWidth = 21;
  ctx.beginPath();
  ctx.moveTo(sh.x, sh.y);
  ctx.quadraticCurveTo(elbowX, elbowY, cp.x, cp.y);
  ctx.stroke();

  const armPart = paw.side === 'left' ? 'leftArm' : 'rightArm';
  for (const sp of s.spots) {
    if (sp.part !== armPart) continue;
    ctx.save();
    ctx.fillStyle = colorWithAlpha(sp.color, sp.opacity ?? 0.82);
    ctx.beginPath();
    ctx.ellipse((elbowX + cp.x) * 0.5, (elbowY + cp.y) * 0.5, Math.min(8, sp.rx), Math.min(6, sp.ry), -0.3 * sign, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }

  ctx.fillStyle = s.pawColor;
  ctx.beginPath();
  // Lively: flat bean-shaped mitten
  if (this.liveMotion) ctx.ellipse(cp.x, cp.y, 13, 8.5, sign * 0.1, 0, Math.PI * 2);
  else ctx.ellipse(cp.x, cp.y, 12.8, 11.2, sign * 0.2, 0, Math.PI * 2);
  ctx.fill();

  const outlineCol = s.pawOutlineColor || s.legLineColor;
  const outlineGrad = ctx.createLinearGradient(elbowX, elbowY - 12, cp.x, cp.y + 12);
  outlineGrad.addColorStop(0.0, colorWithAlpha(outlineCol, 0.0));
  outlineGrad.addColorStop(0.28, colorWithAlpha(outlineCol, 0.68));
  outlineGrad.addColorStop(0.86, colorWithAlpha(outlineCol, 0.78));
  outlineGrad.addColorStop(1.0, colorWithAlpha(outlineCol, 0.35));

  ctx.strokeStyle = outlineGrad;
  ctx.lineWidth = 1.6;
  ctx.beginPath();
  ctx.moveTo(elbowX + sign * 8, elbowY - 16);
  ctx.quadraticCurveTo(elbowX + sign * 4, elbowY + 12, cp.x + sign * 2, cp.y + 10);
  ctx.quadraticCurveTo(cp.x - sign * 11, cp.y + 8, cp.x - sign * 12, cp.y - 4);
  ctx.stroke();
  ctx.restore();
}

export function drawCustomIdleLegDetails(
  this: KuroCatEngine,
  ctx: CanvasRenderingContext2D,
  s: ResolvedSkin,
  paw: PawState,
  topSp: Vec2,
  midSp: Vec2,
  botSp: Vec2,
  sign: -1 | 1,
  outerTopX: number,
  outerBotX: number,
  innerTopX: number,
  innerBotX: number,
): void {
  const armPart = paw.side === 'left' ? 'leftArm' : 'rightArm';
  for (const sp of s.spots) {
    if (sp.part !== armPart) continue;
    ctx.save();
    ctx.globalAlpha = sp.opacity ?? 0.82;
    ctx.fillStyle = sp.color;
    ctx.beginPath();
    ctx.ellipse(midSp.x + sign * 21, midSp.y + (sp.x - 0.5) * 28, Math.max(3, sp.rx * 0.8), Math.max(3, sp.ry * 1.1), 0.2 * sign, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }

  // Optional cute white mittens at the bottom of idle seated legs when pawColor differs from furColor!
  if (s.pawColor !== s.furColor) {
    ctx.save();
    ctx.fillStyle = s.pawColor;
    ctx.beginPath();
    ctx.ellipse(botSp.x + sign * 22, botSp.y - 4, 13.5, 9.5, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }

  ctx.strokeStyle = s.legLineColor;
  ctx.lineWidth = 1.5;
  ctx.lineCap = 'round';
  ctx.beginPath();
  ctx.moveTo(outerTopX, topSp.y);
  ctx.quadraticCurveTo(midSp.x + sign * 41, midSp.y, outerBotX, botSp.y - 1);
  ctx.stroke();

  ctx.beginPath();
  ctx.moveTo(innerTopX, topSp.y + 10);
  ctx.lineTo(innerBotX, botSp.y - 1);
  ctx.stroke();
}

export function roundRect(
  this: KuroCatEngine,
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number,
): void {
  const rad = Math.min(r, w / 2, h / 2);
  ctx.beginPath();
  ctx.moveTo(x + rad, y);
  ctx.arcTo(x + w, y, x + w, y + h, rad);
  ctx.arcTo(x + w, y + h, x, y + h, rad);
  ctx.arcTo(x, y + h, x, y, rad);
  ctx.arcTo(x, y, x + w, y, rad);
  ctx.closePath();
}

export function trapezoidPath(
  this: KuroCatEngine,
  ctx: CanvasRenderingContext2D,
  topHalfW: number,
  botHalfW: number,
  topY: number,
  botY: number,
  r: number,
): void {
  ctx.beginPath();
  ctx.moveTo(-topHalfW + r, topY);
  ctx.lineTo(topHalfW - r, topY);
  ctx.quadraticCurveTo(topHalfW, topY, topHalfW + 1, topY + r);
  ctx.lineTo(botHalfW, botY - r);
  ctx.quadraticCurveTo(botHalfW, botY, botHalfW - r, botY);
  ctx.lineTo(-botHalfW + r, botY);
  ctx.quadraticCurveTo(-botHalfW, botY, -botHalfW, botY - r);
  ctx.lineTo(-topHalfW - 1, topY + r);
  ctx.quadraticCurveTo(-topHalfW, topY, -topHalfW + r, topY);
  ctx.closePath();
}
