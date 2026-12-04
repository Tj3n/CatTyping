import type { KuroCatEngine } from './catEngine';
import { BODY_SLICES, strokeWhisker } from './catEngineShared';
import type { Vec2 } from './catEngineShared';

export function drawCatAliveFx(this: KuroCatEngine, ctx: CanvasRenderingContext2D, now: number, breath: number): void {
  // 1) Pulsing comic anger vein (💢) beside upper head when grumpy/cross
  if (this.crossAmount > 0.12 && !this.privacyMode) {
    const headPt = this.spinePoint(0.18, breath);
    const slamPulse = 1 + 0.24 * Math.max(0, 1 - (now - this.lastSlamAt) / 250);
    const sc = this.crossAmount * slamPulse;
    ctx.save();
    ctx.translate(headPt.x - 57 + this.faceTurnX * 0.4, headPt.y - 34);
    ctx.rotate(-0.14);
    ctx.scale(sc, sc);
    ctx.globalAlpha = Math.min(1, this.crossAmount * 1.1);
    ctx.lineCap = 'round';
    const drawVein = (color: string, width: number) => {
      ctx.strokeStyle = color;
      ctx.lineWidth = width;
      const r = 5.2;
      const off = 6.0;
      ctx.beginPath();
      ctx.arc(-off, -off, r, 0.05 * Math.PI, 0.45 * Math.PI);
      ctx.stroke();
      ctx.beginPath();
      ctx.arc(off, -off, r, 0.55 * Math.PI, 0.95 * Math.PI);
      ctx.stroke();
      ctx.beginPath();
      ctx.arc(off, off, r, 1.05 * Math.PI, 1.45 * Math.PI);
      ctx.stroke();
      ctx.beginPath();
      ctx.arc(-off, off, r, 1.55 * Math.PI, 1.95 * Math.PI);
      ctx.stroke();
    };
    drawVein('#fbfaf3', 5.2);
    drawVein('#e2483d', 2.6);
    ctx.restore();
  }

  // 1b) Orbiting golden dizzy stars halo above the head when shaken dizzy!
  if (this.dizzyAmount > 0.08 && !this.privacyMode) {
    const headPt = this.spinePoint(0.14, breath);
    const cx = headPt.x + this.faceTurnX * 0.35;
    const cy = headPt.y - 30;
    const fade = Math.min(1, this.dizzyAmount * 1.15);
    ctx.save();
    ctx.globalAlpha = fade * 0.42;
    ctx.strokeStyle = '#ffe566';
    ctx.lineWidth = 1.4;
    ctx.setLineDash([4, 5]);
    ctx.beginPath();
    ctx.ellipse(cx, cy, 42, 11.5, this.headTilt * 0.45, 0, Math.PI * 2);
    ctx.stroke();
    ctx.setLineDash([]);

    for (let i = 0; i < 3; i++) {
      const ang = this.dizzyStarPhase + (i * Math.PI * 2) / 3;
      const depth = 0.5 + 0.5 * Math.sin(ang);
      const sx = cx + Math.cos(ang) * 42;
      const sy = cy + Math.sin(ang) * 11.5;
      const rOuter = (6.4 + depth * 2.6) * (0.65 + 0.35 * fade);
      const rInner = rOuter * 0.44;
      ctx.save();
      ctx.translate(sx, sy);
      ctx.rotate(this.dizzyStarPhase * 1.3 + i);
      ctx.globalAlpha = fade * (0.58 + 0.42 * depth);
      ctx.beginPath();
      for (let k = 0; k < 10; k++) {
        const a = (k / 10) * Math.PI * 2 - Math.PI / 2;
        const rad = k % 2 === 0 ? rOuter : rInner;
        const px = Math.cos(a) * rad;
        const py = Math.sin(a) * rad;
        if (k === 0) ctx.moveTo(px, py);
        else ctx.lineTo(px, py);
      }
      ctx.closePath();
      ctx.fillStyle = '#ffe14d';
      ctx.strokeStyle = '#251d14';
      ctx.lineWidth = 1.6;
      ctx.lineJoin = 'round';
      ctx.fill();
      ctx.stroke();
      ctx.restore();
    }
    ctx.restore();
  }

  // 2) Impact starburst ('bang'), dust puffs ('dust'), sleepy 'Z' ('z'), chin hearts ('heart'), groom sparkles ('sparkle'), sneeze puffs ('sneeze')
  for (const fx of this.fxParticles) {
    const age = now - fx.createdAt;
    const u = Math.max(0, Math.min(1, age / fx.lifetime));
    ctx.save();
    if (fx.kind === 'bang') {
      const s = fx.size * (0.55 + 0.65 * Math.min(1, u / 0.35));
      const alpha = u < 0.45 ? 1 : Math.max(0, 1 - (u - 0.45) / 0.55);
      ctx.globalAlpha = alpha;
      ctx.translate(fx.x, fx.y);
      ctx.beginPath();
      for (let i = 0; i < 16; i++) {
        const a = (i / 16) * Math.PI * 2;
        const rad = i % 2 === 0 ? s : s * 0.46;
        if (i === 0) ctx.moveTo(Math.cos(a) * rad, Math.sin(a) * rad);
        else ctx.lineTo(Math.cos(a) * rad, Math.sin(a) * rad);
      }
      ctx.closePath();
      ctx.fillStyle = '#fbfaf3';
      ctx.strokeStyle = '#1d1d1b';
      ctx.lineWidth = 2.0;
      ctx.fill();
      ctx.stroke();
    } else if (fx.kind === 'dust') {
      const r = fx.size * (0.65 + 0.85 * u);
      ctx.globalAlpha = 0.85 * (1 - u);
      ctx.fillStyle = '#f4f1e6';
      ctx.strokeStyle = '#b9b4a4';
      ctx.lineWidth = 1.4;
      ctx.beginPath();
      ctx.arc(fx.x, fx.y, r, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();
    } else if (fx.kind === 'z') {
      const swayX = Math.sin(age * 0.0028) * 6.5;
      const sc = 0.72 + u * 0.55;
      const alpha = Math.min(1, u / 0.16) * Math.max(0, Math.min(1, (1 - u) / 0.25));
      ctx.globalAlpha = alpha;
      ctx.translate(fx.x + swayX, fx.y);
      ctx.scale(sc, sc);
      ctx.font = '800 18px "Comic Sans MS", "Segoe UI", system-ui, sans-serif';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.lineJoin = 'round';
      ctx.lineWidth = 4.2;
      ctx.strokeStyle = '#1d1d1b';
      ctx.strokeText('Z', 0, 0);
      ctx.fillStyle = '#fbfaf3';
      ctx.fillText('Z', 0, 0);
    } else if (fx.kind === 'heart') {
      const swayX = Math.sin(age * 0.0055) * 5.0;
      const pop = Math.min(1, u / 0.18);
      const sc = (0.65 + 0.45 * pop) * (1 - u * 0.15);
      const alpha = pop * Math.max(0, Math.min(1, (1 - u) / 0.30));
      ctx.globalAlpha = alpha;
      ctx.translate(fx.x + swayX, fx.y);
      ctx.scale(sc, sc);
      const r = fx.size * 0.55;
      ctx.beginPath();
      ctx.moveTo(0, r * 0.9);
      ctx.bezierCurveTo(-r * 1.45, -r * 0.1, -r * 1.1, -r * 1.35, 0, -r * 0.45);
      ctx.bezierCurveTo(r * 1.1, -r * 1.35, r * 1.45, -r * 0.1, 0, r * 0.9);
      ctx.closePath();
      if (this.liveMotion) {
        // Lively: soft gold heart with a faint glow heart behind, no outline
        ctx.fillStyle = '#F6CD63';
        ctx.save();
        ctx.globalAlpha = alpha * 0.25;
        ctx.scale(1.35, 1.35);
        ctx.fill();
        ctx.restore();
        ctx.globalAlpha = alpha * 0.9;
        ctx.fill();
      } else {
        ctx.fillStyle = '#ffcb52';
        ctx.strokeStyle = '#241f1c';
        ctx.lineWidth = 1.9;
        ctx.lineJoin = 'round';
        ctx.fill();
        ctx.stroke();
      }
    } else if (fx.kind === 'sparkle') {
      const pop = Math.sin(u * Math.PI);
      const s = fx.size * (0.4 + 0.75 * pop);
      ctx.globalAlpha = Math.max(0, pop);
      ctx.translate(fx.x, fx.y);
      ctx.rotate(u * 0.75);
      ctx.beginPath();
      for (let i = 0; i < 8; i++) {
        const a = (i / 8) * Math.PI * 2;
        const rad = i % 2 === 0 ? s : s * 0.28;
        if (i === 0) ctx.moveTo(Math.cos(a) * rad, Math.sin(a) * rad);
        else ctx.lineTo(Math.cos(a) * rad, Math.sin(a) * rad);
      }
      ctx.closePath();
      if (this.liveMotion) {
        ctx.fillStyle = '#F8DC8A';
        ctx.fill();
      } else {
        ctx.fillStyle = '#fff5b8';
        ctx.strokeStyle = '#332e22';
        ctx.lineWidth = 1.35;
        ctx.fill();
        ctx.stroke();
      }
    } else if (fx.kind === 'sneeze') {
      const sc = 0.55 + u * 0.8;
      ctx.globalAlpha = Math.max(0, (1 - u) * 0.92);
      ctx.translate(fx.x, fx.y);
      ctx.scale(sc, sc);
      ctx.strokeStyle = '#fbfaf3';
      ctx.lineWidth = 3.2;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.arc(0, 0, fx.size * 0.55, 0, Math.PI * 2);
      ctx.stroke();
      ctx.fillStyle = '#e7f5ff';
      ctx.fill();
    }
    ctx.restore();
  }
}

export function drawTail(this: KuroCatEngine, ctx: CanvasRenderingContext2D): void {
  // Exact ORIG 0.3s resting tail S-hook, smoothly morphing into:
  //  1) playful arched swan-neck pat onto near-tail keys (catTail.reach),
  //  2) grumpy 3-beat rhythmic desk-thump (crossAmount),
  //  3) cozy tucked sleeping curl (sleepAmount), and
  //  4) subtle curious tip twitch / idle fidget flick!
  const now = performance.now();
  const act = this.idleAct;
  const actU = act ? Math.max(0, Math.min(1, (now - act.t0) / act.dur)) : 0;
  const tailFlick = act && act.kind === 'tail' ? Math.sin(actU * Math.PI * 2) * 7.5 : 0;
  const curiousTwitch =
    this.curiousAmount > 0.05
      ? Math.sin(this.elapsed * 14.5) * 4.2 * Math.min(1, this.curiousAmount)
      : 0;
  const swayAmp = (1.4 + this.typingEnergy * 2.2 + 2.5 * this.sceneExcite) * (1 - this.sleepAmount * 0.85);
  const gentleDrift = Math.sin(this.tailDriftPhase) * swayAmp;
  const hipRight = this.spinePoint(0.84, 0);

  const startX = hipRight.x + 56;
  const startY = hipRight.y - 2 + this.sleepAmount * 14;
  let restCp1X = startX + 34;
  let restCp1Y = startY + 4 + gentleDrift * 0.25;
  let restCp2X = startX + 38;
  // Lively: tail rests a little higher
  let restCp2Y = startY - (this.liveMotion ? 40 : 34) + gentleDrift * 0.45;
  let restEndX = startX + 70 + gentleDrift * 0.35 + tailFlick * 0.4;
  let restEndY = startY - (this.liveMotion ? 45 : 35) + gentleDrift + tailFlick + curiousTwitch;

  // Sleepy cozy curl: tucks low and forward beside the cat's hip
  if (this.sleepAmount > 0.01) {
    const sl = this.sleepAmount;
    const slCp1X = startX + 42;
    const slCp1Y = startY + 14;
    const slCp2X = startX + 54;
    const slCp2Y = startY + 28;
    const slEndX = startX + 26;
    const slEndY = startY + 26;
    restCp1X += (slCp1X - restCp1X) * sl;
    restCp1Y += (slCp1Y - restCp1Y) * sl;
    restCp2X += (slCp2X - restCp2X) * sl;
    restCp2Y += (slCp2Y - restCp2Y) * sl;
    restEndX += (slEndX - restEndX) * sl;
    restEndY += (slEndY - restEndY) * sl;
  }

  // Happy high question-mark tail during big stretch!
  if (this.stretchAmount > 0.01) {
    const st = this.stretchAmount;
    const quiver = Math.sin(this.elapsed * 20) * 3.2 * st;
    restCp1X += (startX + 24 - restCp1X) * st;
    restCp1Y += (startY - 26 - restCp1Y) * st;
    restCp2X += (startX + 44 - restCp2X) * st;
    restCp2Y += (startY - 76 - restCp2Y) * st;
    restEndX += (startX + 26 + quiver - restEndX) * st;
    restEndY += (startY - 82 - restEndY) * st;
  }

  // Scruffed dangle: limp lower tail swaying with drag inertia!
  if (this.scruffAmount > 0.01) {
    const sc = Math.min(1, this.scruffAmount);
    const sw = this.scruffSwing * 36;
    restCp1X += (startX + 22 + sw * 0.4 - restCp1X) * sc;
    restCp1Y += (startY + 20 - restCp1Y) * sc;
    restCp2X += (startX + 28 + sw * 0.8 - restCp2X) * sc;
    restCp2Y += (startY + 42 - restCp2Y) * sc;
    restEndX += (startX + 18 + sw - restEndX) * sc;
    restEndY += (startY + 52 - restEndY) * sc;
  }

  // Tail poke recoil: snaps tightly curled inward toward the hip!
  if (this.tailRecoil > 0.01) {
    const tr = Math.min(1, this.tailRecoil);
    restCp1X += (startX + 14 - restCp1X) * tr;
    restCp1Y += (startY + 12 - restCp1Y) * tr;
    restCp2X += (startX + 18 - restCp2X) * tr;
    restCp2Y += (startY + 22 - restCp2Y) * tr;
    restEndX += (startX - 4 - restEndX) * tr;
    restEndY += (startY + 18 - restEndY) * tr;
  }

  // Grumpy 3-beat desk-thump pose when cross (lifts up smoothly, slams down onto desk!)
  const r = Math.max(0, Math.min(1, this.catTail.reach));
  const smoothR = r * r * (3 - 2 * r);
  const thumpBlend = this.crossAmount * (1 - smoothR);
  if (thumpBlend > 0.01) {
    const lift = this.thumpLift;
    const lash = this.thumpLash;
    const maxEdge = this.logicalW - 18;
    const thCp1X = Math.min(maxEdge, startX + 36);
    const thCp1Y = startY + 14 - lift * 16;
    const thCp2X = Math.min(maxEdge, startX + 64 - lift * 10);
    const thCp2Y = startY + 24 - lift * 52;
    const thEndX = Math.min(maxEdge, startX + 78 - lift * 16 + lash * 6);
    const thEndY = startY + 30 - lift * 76;
    restCp1X += (thCp1X - restCp1X) * thumpBlend;
    restCp1Y += (thCp1Y - restCp1Y) * thumpBlend;
    restCp2X += (thCp2X - restCp2X) * thumpBlend;
    restCp2Y += (thCp2Y - restCp2Y) * thumpBlend;
    restEndX += (thEndX - restEndX) * thumpBlend;
    restEndY += (thEndY - restEndY) * thumpBlend;
  }

  const patEndX = this.catTail.tipX;
  const patEndY = this.catTail.tipY - this.catTail.hover - 2;
  const maxEdgeX = this.logicalW - 14;
  // Near-right keys keep the iconic high swan-neck arch; far-left keys sweep smoothly around the
  // right hip and glide across the front keyboard deck below the cat's belly (zero body clipping!).
  const crossLeft = this.tailCrossLeft;
  const isGpFrontTrigger = this.gamepadActive && patEndY > this.kbCenterY + 18;
  const isGpFaceDpad = this.gamepadActive && !isGpFrontTrigger;
  const nearCp1X = Math.min(maxEdgeX, Math.max(startX + (isGpFaceDpad ? 56 : 44), patEndX + 32));
  const nearCp1Y = isGpFaceDpad ? startY + 26 : startY - 12 - this.catTail.hover * 0.35;
  const nearCp2X = Math.min(maxEdgeX, Math.max(startX + (isGpFaceDpad ? 62 : 54), patEndX + 44));
  const nearCp2Y = isGpFaceDpad
    ? patEndY + 26
    : Math.min(startY + 24, (startY + patEndY) * 0.5 - 30 - this.catTail.hover * 0.55);

  const farCp1X = Math.min(maxEdgeX, startX + 56);
  const farCp1Y = startY + 36 - this.catTail.hover * 0.25;
  const farCp2X = (startX + patEndX) * 0.5 + 24;
  const farCp2Y = isGpFrontTrigger
    ? Math.max(patEndY + 16, this.kbCenterY + 42)
    : Math.max(this.kbCenterY - this.kbHeight * 0.34, patEndY - 22 - this.catTail.hover * 0.45);

  const patCp1X = nearCp1X + (farCp1X - nearCp1X) * crossLeft;
  const patCp1Y = nearCp1Y + (farCp1Y - nearCp1Y) * crossLeft;
  const patCp2X = nearCp2X + (farCp2X - nearCp2X) * crossLeft;
  const patCp2Y = nearCp2Y + (farCp2Y - nearCp2Y) * crossLeft;

  const cp1X = restCp1X + (patCp1X - restCp1X) * smoothR;
  const cp1Y = restCp1Y + (patCp1Y - restCp1Y) * smoothR;
  const cp2X = restCp2X + (patCp2X - restCp2X) * smoothR;
  const cp2Y = restCp2Y + (patCp2Y - restCp2Y) * smoothR;
  const endX = restEndX + (patEndX - restEndX) * smoothR;
  const endY = restEndY + (patEndY - restEndY) * smoothR;
  const tipAngle = Math.atan2(endY - cp2Y, endX - cp2X);
  const tipSquash = this.catTail.impactSquash * smoothR;

  // Cache live sampled points along the visible tail for pixel-exact tail-poke hit testing!
  this.liveTailCurvePts = [];
  for (const u of [0.22, 0.36, 0.50, 0.64, 0.78, 0.90, 1.0]) {
    const m = 1 - u;
    this.liveTailCurvePts.push({
      x: m * m * m * startX + 3 * m * m * u * cp1X + 3 * m * u * u * cp2X + u * u * u * endX,
      y: m * m * m * startY + 3 * m * m * u * cp1Y + 3 * m * u * u * cp2Y + u * u * u * endY,
    });
  }

  ctx.save();
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';

  // Subtle tactile contact shadow directly on the keycap when the tail pats down!
  if (smoothR > 0.35) {
    const prox = Math.max(0, 1 - this.catTail.hover / 28);
    const shadowA = smoothR * prox * 0.34;
    if (shadowA > 0.02) {
      ctx.fillStyle = `rgba(18, 22, 32, ${shadowA.toFixed(3)})`;
      ctx.beginPath();
      ctx.ellipse(
        this.catTail.tipX,
        this.catTail.tipY + 3.5,
        12.5 + tipSquash * 3.5,
        6.2 + tipSquash * 1.4,
        0,
        0,
        Math.PI * 2,
      );
      ctx.fill();
    }
  }

  if (this.customSkin) {
    const s = this.customSkin;
    const tailW = s.tailFluffy ? 20.0 : this.liveMotion ? 12.0 : 16.0;
    if (s.outlineColor) {
      if (!this.chromaKeyBg) {
        ctx.shadowColor = 'rgba(30, 32, 40, 0.22)';
        ctx.shadowBlur = 0; /* perf: no per-frame blur */
        ctx.shadowOffsetY = 1.5;
      }
      ctx.strokeStyle = s.outlineColor;
      ctx.lineWidth = tailW + 3.4;
      ctx.beginPath();
      ctx.moveTo(startX, startY);
      ctx.bezierCurveTo(cp1X, cp1Y, cp2X, cp2Y, endX, endY);
      ctx.stroke();
      ctx.shadowBlur =0; /* perf: no per-frame blur */
      ctx.shadowOffsetY = 0;
    } else if (!this.chromaKeyBg) {
      ctx.shadowColor = 'rgba(18, 17, 18, 0.42)';
      ctx.shadowBlur = 0; /* perf: no per-frame blur */
    }

    const raccoon = s.pattern === 'raccoon';
    if (raccoon) {
      ctx.strokeStyle = s.tailColor;
    } else {
      const tailGrad = ctx.createLinearGradient(startX, startY, endX, endY);
      tailGrad.addColorStop(0.0, s.tailColor);
      tailGrad.addColorStop(1.0, s.tailTipColor);
      ctx.strokeStyle = tailGrad;
    }
    ctx.lineWidth = tailW;
    ctx.beginPath();
    ctx.moveTo(startX, startY);
    ctx.bezierCurveTo(cp1X, cp1Y, cp2X, cp2Y, endX, endY);
    ctx.stroke();

    // Raccoon bands: pieces of the same curve at full tail width, butt caps so they end square.
    if (raccoon && s.stripeColor) {
      ctx.strokeStyle = s.stripeColor;
      ctx.lineCap = 'butt';
      for (const t0 of [0.18, 0.40, 0.62, 0.84]) {
        ctx.beginPath();
        for (let i = 0; i <= 8; i++) {
          const t = t0 + 0.1 * (i / 8);
          const mt = 1 - t;
          const x = mt * mt * mt * startX + 3 * mt * mt * t * cp1X + 3 * mt * t * t * cp2X + t * t * t * endX;
          const y = mt * mt * mt * startY + 3 * mt * mt * t * cp1Y + 3 * mt * t * t * cp2Y + t * t * t * endY;
          if (i === 0) ctx.moveTo(x, y);
          else ctx.lineTo(x, y);
        }
        ctx.stroke();
      }
      ctx.lineCap = 'round';
    }

    if (s.tailFluffy) {
      ctx.fillStyle = s.tailTipColor;
      ctx.beginPath();
      ctx.ellipse(
        endX + Math.cos(tipAngle) * 1.2,
        endY + Math.sin(tipAngle) * 1.2,
        11.8 * (1 + tipSquash * 0.14),
        10.2 * (1 - tipSquash * 0.10),
        tipAngle,
        0,
        Math.PI * 2,
      );
      ctx.fill();
    } else if (tipSquash > 0.05) {
      ctx.fillStyle = s.tailTipColor;
      ctx.beginPath();
      ctx.ellipse(
        endX,
        endY,
        tailW * 0.54 * (1 + tipSquash * 0.16),
        tailW * 0.50 * (1 - tipSquash * 0.12),
        tipAngle,
        0,
        Math.PI * 2,
      );
      ctx.fill();
    }

    // Cute tabby tail rings when tailStripes is enabled!
    if (s.tailStripes && !raccoon && (s.stripeColor || s.tailTipColor)) {
      const ringColor = s.stripeColor || s.tailTipColor;
      ctx.strokeStyle = ringColor;
      ctx.lineWidth = 3.2;
      ctx.shadowBlur =0; /* perf: no per-frame blur */
      for (const t of [0.24, 0.44, 0.64, 0.82]) {
        const mt = 1 - t;
        const bx =
          mt * mt * mt * startX +
          3 * mt * mt * t * cp1X +
          3 * mt * t * t * cp2X +
          t * t * t * endX;
        const by =
          mt * mt * mt * startY +
          3 * mt * mt * t * cp1Y +
          3 * mt * t * t * cp2Y +
          t * t * t * endY;
        const tx =
          3 * mt * mt * (cp1X - startX) +
          6 * mt * t * (cp2X - cp1X) +
          3 * t * t * (endX - cp2X);
        const ty =
          3 * mt * mt * (cp1Y - startY) +
          6 * mt * t * (cp2Y - cp1Y) +
          3 * t * t * (endY - cp2Y);
        const tLen = Math.max(1, Math.hypot(tx, ty));
        const nx = (-ty / tLen) * (tailW * 0.42);
        const ny = (tx / tLen) * (tailW * 0.42);
        ctx.beginPath();
        ctx.moveTo(bx - nx, by - ny);
        ctx.lineTo(bx + nx, by + ny);
        ctx.stroke();
      }
    }

    ctx.restore();
    return;
  }

  if (this.catBreed === 'ragdoll') {
    // Plush bushy warm cocoa-taupe Ragdoll plume tail matching the real cat photo!
    if (!this.chromaKeyBg) {
      ctx.shadowColor = 'rgba(48, 38, 30, 0.22)';
      ctx.shadowBlur = 0; /* perf: no per-frame blur */
      ctx.shadowOffsetY = 1.5;
    }
    ctx.strokeStyle = '#4e4239';
    ctx.lineWidth = 23.5;
    ctx.beginPath();
    ctx.moveTo(startX, startY);
    ctx.bezierCurveTo(cp1X, cp1Y, cp2X, cp2Y, endX, endY);
    ctx.stroke();

    ctx.shadowBlur =0; /* perf: no per-frame blur */
    ctx.shadowOffsetY = 0;
    const tailGrad = ctx.createLinearGradient(startX, startY, endX, endY);
    tailGrad.addColorStop(0.0, '#8d7e6f');
    tailGrad.addColorStop(0.5, '#726356');
    tailGrad.addColorStop(1.0, '#584b40');
    ctx.strokeStyle = tailGrad;
    ctx.lineWidth = 20.2;
    ctx.beginPath();
    ctx.moveTo(startX, startY);
    ctx.bezierCurveTo(cp1X, cp1Y, cp2X, cp2Y, endX, endY);
    ctx.stroke();

    // Bushy warm cocoa-taupe plume tip puff
    ctx.fillStyle = '#584b40';
    ctx.beginPath();
    ctx.ellipse(
      endX + Math.cos(tipAngle) * 1.2,
      endY + Math.sin(tipAngle) * 1.2,
      12.2 * (1 + tipSquash * 0.14),
      10.6 * (1 - tipSquash * 0.10),
      tipAngle,
      0,
      Math.PI * 2,
    );
    ctx.fill();

    // Soft warm creamy sheen along upper fluff curve
    ctx.strokeStyle = 'rgba(246, 240, 232, 0.26)';
    ctx.lineWidth = 5.0;
    ctx.beginPath();
    ctx.moveTo(startX + 4, startY - 4);
    ctx.bezierCurveTo(cp1X - 2, cp1Y - 4, cp2X - 3, cp2Y - 4, endX - 3, endY - 4);
    ctx.stroke();
  } else {
    ctx.strokeStyle = '#141314';
    ctx.lineWidth = 16.0;
    ctx.beginPath();
    ctx.moveTo(startX, startY);
    ctx.bezierCurveTo(cp1X, cp1Y, cp2X, cp2Y, endX, endY);
    ctx.stroke();

    if (tipSquash > 0.05) {
      ctx.fillStyle = '#141314';
      ctx.beginPath();
      ctx.ellipse(
        endX,
        endY,
        8.8 * (1 + tipSquash * 0.16),
        8.0 * (1 - tipSquash * 0.12),
        tipAngle,
        0,
        Math.PI * 2,
      );
      ctx.fill();
    }
  }

  ctx.restore();
}

export function drawCatBody(this: KuroCatEngine, ctx: CanvasRenderingContext2D, breath: number, purrShift: number): void {
  if (this.customSkin) {
    this.drawCustomCatBody(ctx, this.customSkin, breath, purrShift);
    return;
  }
  const isRagdoll = this.catBreed === 'ragdoll';
  const catBlack = '#141314';
  const inkOutline = '#5d5148';

  // Evaluate measured left & right silhouette points deformed by flexible cat spine + unified head tilt!
  const leftPts: Vec2[] = [];
  const rightPts: Vec2[] = [];
  const scruffSlim = Math.min(1, this.scruffAmount) * 0.14;
  const bellySwell = 1 + this.typingHunch * 0.04 + this.sleepAmount * 0.085 - scruffSlim;
  const headCenter = this.spinePoint(0.24, breath);
  const hcx = headCenter.x + purrShift;
  const hcy = headCenter.y;

  for (const slice of BODY_SLICES) {
    const sp = this.spinePoint(slice.t, breath);
    const widen = slice.t > 0.45 ? bellySwell : 1;
    const hw = slice.hw * widen;

    if (slice.t <= 0.38) {
      const tiltW = slice.t <= 0.30 ? 1.0 : (0.42 - slice.t) / 0.12;
      const ang = this.headTilt * tiltW;
      const cosA = Math.cos(ang);
      const sinA = Math.sin(ang);
      const relY = sp.y - hcy;
      const lx0 = sp.x + purrShift - hw - hcx;
      const rx0 = sp.x + purrShift + hw - hcx;
      leftPts.push({
        x: hcx + lx0 * cosA - relY * sinA,
        y: hcy + lx0 * sinA + relY * cosA,
      });
      rightPts.push({
        x: hcx + rx0 * cosA - relY * sinA,
        y: hcy + rx0 * sinA + relY * cosA,
      });
    } else {
      leftPts.push({ x: sp.x + purrShift - hw, y: sp.y });
      rightPts.push({ x: sp.x + purrShift + hw, y: sp.y });
    }
  }

  const crownRelY = this.spinePoint(0.11, breath).y - hcy;
  const crownPt = {
    x: hcx - crownRelY * Math.sin(this.headTilt),
    y: hcy + crownRelY * Math.cos(this.headTilt),
  };
  const basePt = this.spinePoint(1.0, breath);

  ctx.save();
  if (isRagdoll && !this.chromaKeyBg) {
    ctx.shadowColor = 'rgba(26, 30, 40, 0.24)';
    ctx.shadowBlur = 0; /* perf: no per-frame blur */
    ctx.shadowOffsetY = 2;
  }

  // 1) Cute rounded grounded hind paws always rendered in seated posture (dangle softly when scruffed!)
  ctx.fillStyle = isRagdoll ? '#f7f5f0' : catBlack;
  ctx.strokeStyle = inkOutline;
  ctx.lineWidth = 1.9;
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
    if (isRagdoll) {
      ctx.save();
      ctx.shadowBlur =0; /* perf: no per-frame blur */
      ctx.shadowOffsetY = 0;
      ctx.stroke();
      ctx.restore();
    }
  }

  // 2) Build exact smooth spline through measured silhouette slices (left top -> right top -> right down -> bottom -> left up)!
  const traceBodyPath = () => {
    ctx.beginPath();
    const crownCos = Math.cos(this.headTilt);
    const crownSin = Math.sin(this.headTilt);
    ctx.moveTo(leftPts[0].x + 14 * crownCos + 6 * crownSin, leftPts[0].y + 14 * crownSin - 6 * crownCos);
    ctx.quadraticCurveTo(crownPt.x, crownPt.y - 2, rightPts[0].x - 14 * crownCos + 6 * crownSin, rightPts[0].y - 14 * crownSin - 6 * crownCos);

    ctx.lineTo(rightPts[0].x, rightPts[0].y);
    for (let i = 0; i < rightPts.length - 1; i++) {
      const p0 = rightPts[i];
      const p1 = rightPts[i + 1];
      const mx = (p0.x + p1.x) * 0.5;
      const my = (p0.y + p1.y) * 0.5;
      ctx.quadraticCurveTo(p0.x, p0.y, mx, my);
    }
    const lastR = rightPts[rightPts.length - 1];
    ctx.lineTo(lastR.x, lastR.y);

    const lastL = leftPts[leftPts.length - 1];
    ctx.quadraticCurveTo(basePt.x + purrShift, basePt.y + 6, lastL.x, lastL.y);

    for (let i = leftPts.length - 1; i > 0; i--) {
      const p0 = leftPts[i];
      const p1 = leftPts[i - 1];
      const mx = (p0.x + p1.x) * 0.5;
      const my = (p0.y + p1.y) * 0.5;
      ctx.quadraticCurveTo(p0.x, p0.y, mx, my);
    }
    ctx.lineTo(leftPts[0].x, leftPts[0].y);
    ctx.closePath();
  };

  traceBodyPath();
  if (isRagdoll) {
    // Warm creamy ivory base coat matching the real fluffy Ragdoll photo!
    const furGrad = ctx.createRadialGradient(hcx, hcy + 68, 18, basePt.x, basePt.y - 60, 148);
    furGrad.addColorStop(0.0, '#fbf9f3');
    furGrad.addColorStop(0.68, '#f4f0e6');
    furGrad.addColorStop(1.0, '#e8e2d6');
    ctx.fillStyle = furGrad;
    ctx.fill();

    // Paint custom warm milk-tea taupe Ragdoll markings clipped cleanly inside the body silhouette!
    ctx.save();
    ctx.shadowBlur =0; /* perf: no per-frame blur */
    ctx.shadowOffsetY = 0;
    ctx.clip();

    // 2a) Plush warm taupe-brown lower flanks / hips wrapping around both outer thighs (matches photo!)
    const ragUpper = this.spinePoint(0.50, breath);
    const ragLower = this.spinePoint(0.92, breath);
    const ragTorsoTilt = Math.atan2(ragUpper.x - ragLower.x, Math.max(1, ragLower.y - ragUpper.y));
    const midTorso = this.spinePoint(0.72, breath);
    for (const sgn of [-1, 1]) {
      const flankGrad = ctx.createRadialGradient(
        midTorso.x + purrShift + sgn * 70,
        midTorso.y + 8,
        14,
        midTorso.x + purrShift + sgn * 50,
        midTorso.y + 10,
        72,
      );
      flankGrad.addColorStop(0.0, 'rgba(130, 115, 100, 0.78)');
      flankGrad.addColorStop(0.50, 'rgba(156, 141, 126, 0.45)');
      flankGrad.addColorStop(0.82, 'rgba(178, 165, 150, 0.14)');
      flankGrad.addColorStop(1.0, 'rgba(190, 178, 164, 0.0)');
      ctx.fillStyle = flankGrad;
      ctx.beginPath();
      ctx.ellipse(midTorso.x + purrShift + sgn * 60, midTorso.y + 8, 52, 84, sgn * -0.14 + ragTorsoTilt, 0, Math.PI * 2);
      ctx.fill();
    }

    // 2b) Subtle fluffy creamy-white chest lion-mane fur tufts under chin
    const neckSp = this.spinePoint(0.47, breath);
    ctx.strokeStyle = 'rgba(182, 170, 156, 0.36)';
    ctx.lineWidth = 1.8;
    ctx.lineCap = 'round';
    ctx.beginPath();
    ctx.arc(neckSp.x + purrShift, neckSp.y - 2, 34, 0.22 * Math.PI, 0.78 * Math.PI);
    ctx.stroke();
    ctx.beginPath();
    ctx.arc(neckSp.x + purrShift - 16, neckSp.y + 18, 14, 0.18 * Math.PI, 0.72 * Math.PI);
    ctx.arc(neckSp.x + purrShift + 16, neckSp.y + 18, 14, 0.28 * Math.PI, 0.82 * Math.PI);
    ctx.stroke();

    // 2c) Custom warm milk-tea taupe crown cap & wide fluffy creamy-white blaze (1:1 match to user's real Ragdoll photos!)
    ctx.save();
    ctx.translate(hcx, hcy);
    ctx.rotate(this.headTilt);

    const maskShift = this.faceTurnX * 0.72;
    // Rich warm latte-taupe head mask covering crown, ears base, temples & outer cheeks
    const capGrad = ctx.createLinearGradient(0, -40, 0, 22);
    capGrad.addColorStop(0.0, '#8d7d6e');
    capGrad.addColorStop(0.42, '#9e8e7f');
    capGrad.addColorStop(0.84, '#b3a495');
    capGrad.addColorStop(1.0, 'rgba(186, 173, 158, 0.14)');

    ctx.fillStyle = capGrad;
    ctx.shadowColor = 'rgba(138, 122, 108, 0.45)';
    ctx.shadowBlur = 0; /* perf: no per-frame blur */

    // Full warm milk-tea head mask curving around outer eyes & cheeks, opening into a wide soft fluffy white blaze!
    ctx.beginPath();
    ctx.moveTo(-74, -44);
    ctx.lineTo(74, -44);
    ctx.lineTo(70, 20);
    ctx.quadraticCurveTo(maskShift + 42, 18, maskShift + 26, 9);
    ctx.quadraticCurveTo(maskShift + 17, 0, maskShift + 13.5, -13);
    // Soft wide fluffy dome peak of the creamy-white blaze between the brows (warm latte bridge stays connected across forehead!)
    ctx.quadraticCurveTo(maskShift + 7, -21.5, maskShift, -22.5);
    ctx.quadraticCurveTo(maskShift - 7, -21.5, maskShift - 13.5, -13);
    ctx.quadraticCurveTo(maskShift - 17, 0, maskShift - 26, 9);
    ctx.quadraticCurveTo(maskShift - 42, 18, -70, 20);
    ctx.closePath();
    ctx.fill();

    // Lighter warm champagne-beige soft forehead bridge highlight right between the ears (exact match to close-up photo!)
    ctx.shadowBlur = 0; /* perf: no per-frame blur */
    ctx.fillStyle = 'rgba(208, 194, 176, 0.58)';
    ctx.beginPath();
    ctx.ellipse(maskShift, -32, 18, 9, 0, 0, Math.PI * 2);
    ctx.fill();

    // Deeper warm taupe-brown shading along outer temples below both ears
    ctx.fillStyle = 'rgba(116, 100, 86, 0.40)';
    ctx.beginPath();
    ctx.ellipse(-44 + maskShift * 0.4, -10, 21, 22, -0.18, 0, Math.PI * 2);
    ctx.ellipse(44 + maskShift * 0.4, -10, 21, 22, 0.18, 0, Math.PI * 2);
    ctx.fill();

    ctx.restore(); // end mask head-space
    ctx.restore(); // end body clip

    // Clean refined soft warm-brown body outline so creamy fur pops crisply on BOTH light & dark wallpapers!
    ctx.save();
    ctx.shadowBlur =0; /* perf: no per-frame blur */
    ctx.shadowOffsetY = 0;
    traceBodyPath();
    ctx.strokeStyle = inkOutline;
    ctx.lineWidth = 1.8;
    ctx.lineJoin = 'round';
    ctx.stroke();
    ctx.restore();
  } else {
    ctx.fillStyle = catBlack;
    ctx.fill();
  }

  // 3) Compact plush rounded cat ears matching ORIG 0.3s exact height (shorter & cuter, no tall rabbit ears!)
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
  const earPerk = this.earPerkSpring.x; // +0.16 curious/perky, -0.58 airplane ears!
  const airplaneDrop = Math.max(0, -earPerk) * 11;
  const airplaneSpread = Math.max(0, -earPerk) * 6;

  const drawOneEar = (sideSign: -1 | 1, twitch: number) => {
    ctx.save();
    ctx.translate(sideSign * (33 + airplaneSpread) + this.faceTurnX * 0.18, -28 + airplaneDrop);
    ctx.rotate(sideSign * (0.08 - earPerk + twitch));

    const earPath = () => {
      ctx.beginPath();
      ctx.moveTo(sideSign * 19, 20);
      ctx.bezierCurveTo(sideSign * 19, -8, sideSign * 12, -23, sideSign * 3, -21);
      ctx.bezierCurveTo(sideSign * -8, -18, sideSign * -16, -6, sideSign * -21, 8);
      ctx.closePath();
    };

    if (isRagdoll) {
      // Rich dark espresso-taupe ear rims fading to soft warm latte base (1:1 match to user's real cat!)
      const earGrad = ctx.createLinearGradient(0, -23, 0, 18);
      earGrad.addColorStop(0.0, '#463b33');
      earGrad.addColorStop(0.42, '#625449');
      earGrad.addColorStop(0.82, '#8b7c6e');
      earGrad.addColorStop(1.0, '#9c8d7e');
      ctx.fillStyle = earGrad;
      earPath();
      ctx.fill();

      // Stroke outer ear rim cleanly (open at bottom skull merge so there is zero seam line!)
      ctx.save();
      ctx.shadowBlur =0; /* perf: no per-frame blur */
      ctx.shadowOffsetY = 0;
      ctx.strokeStyle = '#473c34';
      ctx.lineWidth = 1.9;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(sideSign * 19, 17);
      ctx.bezierCurveTo(sideSign * 19, -8, sideSign * 12, -23, sideSign * 3, -21);
      ctx.bezierCurveTo(sideSign * -8, -18, sideSign * -16, -6, sideSign * -19, 5);
      ctx.stroke();

      // Soft warm dusty-blush cream inner ear
      ctx.fillStyle = '#dec4be';
      ctx.beginPath();
      ctx.moveTo(sideSign * 11, 10);
      ctx.bezierCurveTo(sideSign * 11, -3, sideSign * 7, -13, sideSign * 2, -11);
      ctx.bezierCurveTo(sideSign * -4, -9, sideSign * -9, -1, sideSign * -10, 8);
      ctx.closePath();
      ctx.fill();

      // Fluffy creamy-white Ragdoll ear furnishings
      ctx.strokeStyle = 'rgba(252, 249, 242, 0.90)';
      ctx.lineWidth = 1.6;
      ctx.beginPath();
      ctx.moveTo(sideSign * -7, 6);
      ctx.quadraticCurveTo(sideSign * -1, 3, sideSign * 5, 6);
      ctx.moveTo(sideSign * -4, 10);
      ctx.quadraticCurveTo(sideSign * 2, 7.5, sideSign * 8, 10);
      ctx.stroke();
      ctx.restore();
    } else {
      ctx.fillStyle = catBlack;
      earPath();
      ctx.fill();
    }
    ctx.restore();
  };

  this.drawHeadphonesBack(ctx);
  drawOneEar(-1, lTwitch);
  drawOneEar(1, rTwitch);

  ctx.shadowBlur =0; /* perf: no per-frame blur */
  ctx.shadowOffsetY = 0;

  const wShift = this.faceTurnX * 0.72;

  // 4) Ragdoll rosy petting/chin blush + adorable tiny pink nose & gentle kitten smile (morphs smoothly for yawn & groom lick!)
  const blushBoost = Math.max(this.squintAmount, this.chinAmount * 1.15, this.kneadAmount * 0.85);
  if (isRagdoll) {
    if (blushBoost > 0.12) {
      ctx.fillStyle = `rgba(244, 146, 166, ${(0.44 * Math.min(1.25, blushBoost)).toFixed(3)})`;
      ctx.beginPath();
      ctx.ellipse(wShift - 30, 13, 8.5, 4.6, -0.08, 0, Math.PI * 2);
      ctx.ellipse(wShift + 30, 13, 8.5, 4.6, 0.08, 0, Math.PI * 2);
      ctx.fill();
    }

    // Cute rosy-pink Ragdoll nose centered neatly inside the snow-white inverted-V blaze (scrunches up gently on Boop, Yawn & Yowl!)
    const mouthOpen = Math.max(this.yawnAmount, this.tailYowlAmount);
    const noseWiggleY = -1.4 * this.boopCrossEye - 1.3 * Math.max(this.yawnAmount, this.tailYowlAmount * 0.85);
    ctx.fillStyle = '#ee8e9e';
    ctx.beginPath();
    ctx.moveTo(wShift - 4.1, 9.6 + noseWiggleY);
    ctx.quadraticCurveTo(wShift, 8.5 + noseWiggleY, wShift + 4.1, 9.6 + noseWiggleY);
    ctx.quadraticCurveTo(wShift + 3.2, 13.8 + noseWiggleY, wShift, 14.3 + noseWiggleY);
    ctx.quadraticCurveTo(wShift - 3.2, 13.8 + noseWiggleY, wShift - 4.1, 9.6 + noseWiggleY);
    ctx.closePath();
    ctx.fill();

    // Delicate cute kitten "w" mouth (hides smoothly while big yawn / "老吴~" yowl mouth is open)
    if (mouthOpen < 0.12) {
      ctx.save();
      ctx.globalAlpha = 1 - mouthOpen / 0.12;
      ctx.strokeStyle = 'rgba(72, 77, 92, 0.80)';
      ctx.lineWidth = 1.35;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(wShift - 5.8, 16.6);
      ctx.quadraticCurveTo(wShift - 2.9, 19.6, wShift, 16.4);
      ctx.quadraticCurveTo(wShift + 2.9, 19.6, wShift + 5.8, 16.6);
      ctx.stroke();
      ctx.restore();
    }
  } else if (this.chinAmount > 0.2 || this.privacyClose > 0.22) {
    // Subtle cozy/shy warm cheek glow on Black Cat during chin scratch or privacy paw-cover!
    const blushAmt = Math.max(this.chinAmount, this.privacyClose * 0.95);
    const blushY = this.privacyClose > 0.22 ? 17.5 : 14;
    ctx.fillStyle = `rgba(255, 168, 186, ${(0.34 * blushAmt).toFixed(3)})`;
    ctx.beginPath();
    ctx.ellipse(wShift - 30, blushY, 7.8, 4.2, -0.08, 0, Math.PI * 2);
    ctx.ellipse(wShift + 30, blushY, 7.8, 4.2, 0.08, 0, Math.PI * 2);
    ctx.fill();
  }
  this.drawYawnOrLickMouth(ctx, wShift, isRagdoll ? '#473c34' : '#582937');

  // 5) Delicate wispy cheek whiskers adapting to 2.5D head turn
  ctx.strokeStyle = isRagdoll ? 'rgba(98, 86, 76, 0.52)' : 'rgba(205, 208, 214, 0.54)';
  ctx.lineWidth = isRagdoll ? 1.15 : 1.05;
  ctx.lineCap = 'round';
  const leftLen = Math.max(11, 16 - this.faceTurnX * 0.7);
  const rightLen = Math.max(11, 16 + this.faceTurnX * 0.7);
  for (let i = 0; i < 3; i++) {
    const wy = 16 + i * 5.0;
    strokeWhisker(ctx, -34 + wShift, wy, -1, leftLen, i);
    strokeWhisker(ctx, 34 + wShift, wy, 1, rightLen, i);
  }

  // 6) Expressive eyes (lemon-chartreuse for Black Cat / luminous sapphire-blue for Ragdoll!)
  this.drawEyes(ctx, wShift, -1);
  this.drawHeadphonesFront(ctx);

  ctx.restore(); // end head

  ctx.restore();
}

export function getHeadphoneLedColors(this: KuroCatEngine): { ring: string; glow: string; mic: string } {
  const rgbMix = 0.5 + 0.5 * Math.sin(this.elapsed * 2.3 + this.typingEnergy * 2.0);
  const pulse = 0.88 + 0.12 * Math.sin(this.elapsed * 5.2) + this.typingEnergy * 0.14;
  const t = rgbMix * 0.58;
  const r = Math.min(255, Math.round((212 * (1 - t) + 61 * t) * pulse));
  const g = Math.min(255, Math.round((245 * (1 - t) + 242 * t) * pulse));
  const b = Math.min(255, Math.round((61 * (1 - t) + 232 * t) * pulse));
  return {
    ring: `rgb(${r}, ${g}, ${b})`,
    glow: `rgba(${r}, ${g}, ${b}, 0.58)`,
    mic: `rgba(82, 247, 212, ${(0.82 + 0.18 * Math.sin(this.elapsed * 3.8)).toFixed(2)})`,
  };
}

/** Pass 1 (behind ears): sleek arched padded gaming headband + titanium sliders! */
export function drawHeadphonesBack(this: KuroCatEngine, ctx: CanvasRenderingContext2D): void {
  const hs = Math.max(0, Math.min(1.18, this.headsetSpring.x));
  if (hs <= 0.015) return;

  const settled = Math.min(1, hs);
  const dropY = -(1 - settled) * 38;
  const sc = 0.86 + 0.14 * settled + Math.max(0, hs - 1) * 0.12;

  ctx.save();
  ctx.globalAlpha = Math.min(1, settled * 1.45);
  ctx.translate(0, dropY);
  ctx.scale(sc, sc);
  ctx.shadowBlur =0; /* perf: no per-frame blur */
  ctx.shadowOffsetY = 0;
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';

  const traceArch = (inset = 0) => {
    ctx.beginPath();
    ctx.moveTo(-64 + inset * 0.7, 4);
    ctx.bezierCurveTo(-66 + inset * 0.7, -34 + inset, -34, -56 + inset, 0, -56 + inset);
    ctx.bezierCurveTo(34, -56 + inset, 66 - inset * 0.7, -34 + inset, 64 - inset * 0.7, 4);
  };

  // Subtle light specular outline so headband reads crisply even on pure Black Cat!
  traceArch(0);
  ctx.strokeStyle = '#6f7e99';
  ctx.lineWidth = 12.2;
  ctx.stroke();

  // Matte-charcoal outer headband shell
  traceArch(0);
  ctx.strokeStyle = '#242a36';
  ctx.lineWidth = 10.0;
  ctx.stroke();

  // Soft top satin highlight along crown
  ctx.beginPath();
  ctx.moveTo(-26, -54.2);
  ctx.quadraticCurveTo(0, -58.5, 26, -54.2);
  ctx.strokeStyle = 'rgba(216, 228, 248, 0.36)';
  ctx.lineWidth = 2.0;
  ctx.stroke();

  // Plush under-crown inner foam pad
  ctx.beginPath();
  ctx.moveTo(-28, -48.5);
  ctx.quadraticCurveTo(0, -52.5, 28, -48.5);
  ctx.strokeStyle = '#3b4454';
  ctx.lineWidth = 5.4;
  ctx.stroke();

  // Brushed-titanium lower side slider brackets
  for (const s of [-1, 1] as const) {
    ctx.beginPath();
    ctx.moveTo(s * 62.5, -14);
    ctx.lineTo(s * 64.0, 2);
    ctx.strokeStyle = '#a2afc4';
    ctx.lineWidth = 6.2;
    ctx.stroke();
  }

  ctx.restore();
}

/** Pass 2 (in front of cheeks): plush over-ear cups, glowing LED rings & curved boom mic! */
export function drawHeadphonesFront(this: KuroCatEngine, ctx: CanvasRenderingContext2D): void {
  const hs = Math.max(0, Math.min(1.18, this.headsetSpring.x));
  if (hs <= 0.015) return;

  const settled = Math.min(1, hs);
  const dropY = -(1 - settled) * 38;
  const sc = 0.86 + 0.14 * settled + Math.max(0, hs - 1) * 0.12;
  const led = this.getHeadphoneLedColors();
  const turnShift = this.faceTurnX * 0.25;

  ctx.save();
  ctx.globalAlpha = Math.min(1, settled * 1.45);
  ctx.translate(0, dropY);
  ctx.scale(sc, sc);
  ctx.shadowBlur =0; /* perf: no per-frame blur */
  ctx.shadowOffsetY = 0;

  for (const s of [-1, 1] as const) {
    ctx.save();
    ctx.translate(s * 60 + turnShift * 0.5, 5);
    ctx.rotate(s * 0.09);

    // Inner plush memory-foam cheek cushion
    ctx.fillStyle = '#384050';
    ctx.strokeStyle = '#1b1f29';
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.ellipse(-s * 3.5, 0, 10.5, 19.5, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.stroke();

    // Domed matte-charcoal outer earcup shell
    const cupGrad = ctx.createLinearGradient(-10, -18, 10, 18);
    cupGrad.addColorStop(0.0, '#363e4f');
    cupGrad.addColorStop(0.55, '#242934');
    cupGrad.addColorStop(1.0, '#191d26');
    ctx.fillStyle = cupGrad;
    ctx.strokeStyle = '#8fa0bd';
    ctx.lineWidth = 1.6;
    ctx.beginPath();
    ctx.ellipse(s * 4.2, 0, 10.2, 18.2, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.stroke();

    // Reactive CatTyping-lime / electric-cyan gaming LED ring!
    ctx.save();
    ctx.shadowColor = led.glow;
    ctx.shadowBlur = 0; /* perf: no per-frame blur */
    ctx.strokeStyle = led.ring;
    ctx.lineWidth = 2.4;
    ctx.beginPath();
    ctx.ellipse(s * 6.0, 0, 5.4, 11.4, 0, 0, Math.PI * 2);
    ctx.stroke();

    ctx.fillStyle = led.ring;
    ctx.beginPath();
    ctx.ellipse(s * 6.4, 0, 1.9, 2.8, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();

    ctx.restore();
  }

  // Sleek curved flexible boom microphone from left earcup (-X) curving beside lower cheek
  const mx0 = -60 + turnShift * 0.5;
  const mxTip = -22 + this.faceTurnX * 0.55;
  ctx.save();
  ctx.lineCap = 'round';
  ctx.strokeStyle = '#5c6980';
  ctx.lineWidth = 4.6;
  ctx.beginPath();
  ctx.moveTo(mx0, 14);
  ctx.quadraticCurveTo(mx0 + 6, 29, mxTip, 23);
  ctx.stroke();

  ctx.strokeStyle = '#1f242f';
  ctx.lineWidth = 2.8;
  ctx.beginPath();
  ctx.moveTo(mx0, 14);
  ctx.quadraticCurveTo(mx0 + 6, 29, mxTip, 23);
  ctx.stroke();

  // Metallic swivel joint on earcup
  ctx.fillStyle = '#a2afc4';
  ctx.beginPath();
  ctx.arc(mx0, 14, 3.0, 0, Math.PI * 2);
  ctx.fill();

  // Plush charcoal foam windscreen capsule + glowing mic-live indicator dot
  ctx.fillStyle = '#333b4a';
  ctx.strokeStyle = '#73829c';
  ctx.lineWidth = 1.2;
  ctx.beginPath();
  ctx.ellipse(mxTip + 2.5, 22.4, 5.6, 3.8, -0.22, 0, Math.PI * 2);
  ctx.fill();
  ctx.stroke();

  ctx.fillStyle = led.mic;
  ctx.shadowColor = led.mic;
  ctx.shadowBlur = 0; /* perf: no per-frame blur */
  ctx.beginPath();
  ctx.arc(mxTip + 6.2, 21.5, 1.7, 0, Math.PI * 2);
  ctx.fill();
  ctx.restore();

  ctx.restore();
}

/** Expressive kitten yawn or angry "老吴~" feline "ω"-lipped yowl mouth (both with soft pink tongue & proper cat muzzle!). */
export function drawYawnOrLickMouth(this: KuroCatEngine, ctx: CanvasRenderingContext2D, cx: number, rimColor: string): void {
  const mouthOpen = Math.max(this.yawnAmount, this.tailYowlAmount);
  if (mouthOpen > 0.04) {
    const y = Math.min(1, mouthOpen);
    const isYowl = this.tailYowlAmount > this.yawnAmount;
    ctx.save();
    if (isYowl) {
      // Expressive feline "ω" upper lip + tapered rounded lower jaw: wide open for "老", pursing into cute "O" for "吴~"
      const topY = 16.8;
      const w = (4.4 + y * 5.0) * this.tailYowlWidth;
      const h = 2.0 + y * 10.6;
      ctx.beginPath();
      ctx.moveTo(cx, topY + 1.3);
      ctx.quadraticCurveTo(cx + w * 0.52, topY - 0.9, cx + w, topY + 1.8);
      ctx.bezierCurveTo(cx + w * 1.06, topY + h * 0.56, cx + w * 0.68, topY + h, cx, topY + h);
      ctx.bezierCurveTo(cx - w * 0.68, topY + h, cx - w * 1.06, topY + h * 0.56, cx - w, topY + 1.8);
      ctx.quadraticCurveTo(cx - w * 0.52, topY - 0.9, cx, topY + 1.3);
      ctx.closePath();
      ctx.fillStyle = '#632234';
      ctx.fill();

      // Soft curved pink tongue nestled inside lower jaw
      ctx.save();
      ctx.clip();
      ctx.fillStyle = '#ff8fa8';
      ctx.beginPath();
      ctx.ellipse(cx, topY + h * 0.86, w * 0.72, h * 0.42, 0, 0, Math.PI * 2);
      ctx.fill();
      ctx.strokeStyle = 'rgba(165, 52, 82, 0.34)';
      ctx.lineWidth = 0.85;
      ctx.beginPath();
      ctx.moveTo(cx, topY + h * 0.58);
      ctx.lineTo(cx, topY + h * 0.95);
      ctx.stroke();
      ctx.restore();

      ctx.strokeStyle = rimColor;
      ctx.lineWidth = 1.25;
      ctx.lineJoin = 'round';
      ctx.stroke();
      ctx.restore();
      return;
    }

    const topY = 17.2; // Strictly below nose bottom (y <= 14.3), drops downward as jaw opens!
    const w = 4.2 + y * 5.2;
    const h = 2.0 + y * 11.4;
    ctx.beginPath();
    ctx.moveTo(cx, topY + 1.4);
    ctx.quadraticCurveTo(cx + w * 0.52, topY - 1.1, cx + w, topY + 2.0);
    ctx.bezierCurveTo(cx + w * 1.12, topY + h * 0.58, cx + w * 0.72, topY + h, cx, topY + h);
    ctx.bezierCurveTo(cx - w * 0.72, topY + h, cx - w * 1.12, topY + h * 0.58, cx - w, topY + 2.0);
    ctx.quadraticCurveTo(cx - w * 0.52, topY - 1.1, cx, topY + 1.4);
    ctx.closePath();
    ctx.fillStyle = '#6d2c3e';
    ctx.fill();

    // Cute curved pastel-pink tongue nestled snugly inside lower jaw (yawn only)
    ctx.save();
    ctx.clip();
    ctx.fillStyle = '#ff9bb3';
    ctx.beginPath();
    ctx.ellipse(cx, topY + h * 0.88, w * 0.78, h * 0.44, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.strokeStyle = 'rgba(180, 62, 92, 0.35)';
    ctx.lineWidth = 0.9;
    ctx.beginPath();
    ctx.moveTo(cx, topY + h * 0.58);
    ctx.lineTo(cx, topY + h * 0.96);
    ctx.stroke();
    ctx.restore();

    ctx.strokeStyle = rimColor;
    ctx.lineWidth = 1.3;
    ctx.lineJoin = 'round';
    ctx.stroke();
    ctx.restore();
    return;
  }

  if (this.groomLickAmount > 0.08) {
    const l = Math.min(1, this.groomLickAmount);
    ctx.save();
    ctx.fillStyle = '#ff9bb3';
    ctx.strokeStyle = '#6c2a3a';
    ctx.lineWidth = 1.05;
    ctx.beginPath();
    ctx.ellipse(cx, 19.4 + l * 2.6, 3.6 * l + 1.1, 4.2 * l + 1.0, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.stroke();
    ctx.restore();
  }
}

/** Draws a crisp spinning Archimedean spiral inside the clipped 2D eye ellipse (蚊香眼 🌀). */
export function drawDizzySpiralEye(
  this: KuroCatEngine,
  ctx: CanvasRenderingContext2D,
  rx: number,
  openRy: number,
  side: -1 | 1,
  strokeColor: string,
  dizzyAmt: number,
): void {
  const turns = 2.25;
  const maxTheta = turns * Math.PI * 2;
  const steps = 44;
  const maxR = 0.86;
  ctx.save();
  ctx.globalAlpha = Math.max(0, Math.min(1, dizzyAmt));
  ctx.strokeStyle = strokeColor;
  ctx.lineWidth = Math.max(1.85, Math.min(rx, openRy) * 0.165);
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  ctx.beginPath();
  for (let i = 0; i <= steps; i++) {
    const u = i / steps;
    const theta = u * maxTheta;
    const angle = side * theta - side * this.dizzyPhase;
    const rad = u * maxR;
    const x = Math.cos(angle) * rad * rx;
    const y = Math.sin(angle) * rad * openRy;
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  }
  ctx.stroke();
  // Subtle orbiting glossy glint
  const gx = Math.cos(this.dizzyPhase * 0.45 * side) * rx * 0.34;
  const gy = Math.sin(this.dizzyPhase * 0.45 * side) * openRy * 0.34;
  ctx.fillStyle = 'rgba(255, 255, 255, 0.56)';
  ctx.beginPath();
  ctx.arc(gx, gy, Math.max(1.5, Math.min(rx, openRy) * 0.14), 0, Math.PI * 2);
  ctx.fill();
  ctx.restore();
}

export function drawEyes(this: KuroCatEngine, ctx: CanvasRenderingContext2D, cx: number, eyeY: number): void {
  const isRagdoll = this.catBreed === 'ragdoll';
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
  );
  const curious = Math.min(1, this.curiousAmount);
  const scruff = Math.min(1, this.scruffAmount);
  const cross = this.crossAmount;

  // Exact measured eye spacing & size from original 0.3s & 10.6s!
  const eyeXs = [cx - 23.0, cx + 23.0];
  const rx = (14.8 + this.typingHunch * 1.0) * (1 + curious * 0.06 + scruff * 0.09);
  const ry = (13.4 - this.typingHunch * 0.5) * (1 + curious * 0.09 + scruff * 0.13);

  for (let idx = 0; idx < 2; idx++) {
    const ex = eyeXs[idx];
    ctx.save();
    ctx.translate(ex, eyeY);

    if (this.privacyClose > 0.45 || this.sleepAmount > 0.52) {
      ctx.strokeStyle = isRagdoll ? '#212533' : '#d4f044';
      ctx.lineWidth = 2.9;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(-13.5, -0.5);
      ctx.quadraticCurveTo(0, 5.2, 13.5, -0.5);
      ctx.stroke();
      ctx.restore();
      continue;
    }

    // Cozy squeezed-shut happy arcs during big yawn or satisfying stretch!
    const forceOpen = this.boopCrossEye > 0.05 || this.dizzyAmount > 0.05;
    if (!forceOpen && (yawnClose > 0.48 || stretchClose > 0.52)) {
      ctx.strokeStyle = isRagdoll ? '#212533' : '#d4f044';
      ctx.lineWidth = 3.0;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(-12.5, 2.0);
      ctx.quadraticCurveTo(0, -5.2, 12.5, 2.0);
      ctx.stroke();
      ctx.restore();
      continue;
    }

    // Extra blissful upturned happy smile arcs when getting chin scratches!
    if (!forceOpen && this.chinAmount > 0.36 && blinkVal < 0.3) {
      ctx.strokeStyle = isRagdoll ? '#212533' : '#d4f044';
      ctx.lineWidth = 2.9;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(-13.0, 2.6);
      ctx.quadraticCurveTo(0, -4.4, 13.0, 2.6);
      ctx.stroke();
      ctx.restore();
      continue;
    }

    if (!forceOpen && (this.squintAmount > 0.38 || groomClose > 0.48) && blinkVal < 0.3) {
      if (isRagdoll) {
        // Sleek lazy drooping slits with a subtle crystal-blue underside shimmer!
        ctx.strokeStyle = 'rgba(174, 224, 255, 0.72)';
        ctx.lineWidth = 4.4;
        ctx.lineCap = 'round';
        ctx.beginPath();
        ctx.moveTo(-12.5, 0.2);
        ctx.quadraticCurveTo(0, 2.2, 12.5, 1.8);
        ctx.stroke();

        ctx.strokeStyle = '#212533';
        ctx.lineWidth = 2.7;
        ctx.beginPath();
        ctx.moveTo(-13.5, -0.5);
        ctx.quadraticCurveTo(0, 1.4, 13.5, 1.2);
        ctx.stroke();
      } else {
        // Exact sleek thin horizontal lazy-slanted lemon-chartreuse slits from user's reference photo (NO grey lid blob!)
        ctx.strokeStyle = '#d4f044';
        ctx.lineWidth = 2.9;
        ctx.lineCap = 'round';
        ctx.beginPath();
        ctx.moveTo(-13.5, -0.5);
        ctx.quadraticCurveTo(0, 1.4, 13.5, 1.2);
        ctx.stroke();
      }
      ctx.restore();
      continue;
    }

    const closednessEff = this.dizzyAmount > 0.05 ? 0 : closedness;
    const openRy = Math.max(1.2, ry * (1 - closednessEff));
    const curiousTilt = (idx === 0 ? -0.1 : 0.1) * (0.25 + this.typingHunch * 0.75) * (1 - scruff * 0.8);
    ctx.rotate(curiousTilt);

    const suspLid = this.tailGlanceAmount * 0.45;
    const hasGrumpyLid = this.dizzyAmount < 0.2 && (cross > 0.04 || suspLid > 0.04);
    const lidEff = Math.max(cross, suspLid);
    const innerDrop = -openRy + openRy * 0.90 * lidEff;
    const outerDrop = -openRy + openRy * 0.56 * lidEff;
    const leftDrop = idx === 0 ? outerDrop : innerDrop;
    const rightDrop = idx === 0 ? innerDrop : outerDrop;

    // Clip the eye cleanly below the slanted grumpy eyelid so underlying fur / bicolor masks show through seamlessly!
    ctx.save();
    if (hasGrumpyLid) {
      ctx.beginPath();
      ctx.moveTo(-rx - 4, leftDrop);
      ctx.lineTo(rx + 4, rightDrop);
      ctx.lineTo(rx + 4, openRy + 4);
      ctx.lineTo(-rx - 4, openRy + 4);
      ctx.closePath();
      ctx.clip();
    }

    if (isRagdoll) {
      // Gentle soulful sky-cerulean Ragdoll eyes (warm & lifelike, matching user's Ragdoll!)
      const irisGrad = ctx.createLinearGradient(0, -openRy, 0, openRy);
      irisGrad.addColorStop(0.0, '#2c5594');
      irisGrad.addColorStop(0.50, '#5a94d6');
      irisGrad.addColorStop(1.0, '#a3d2f2');
      ctx.fillStyle = irisGrad;
    } else {
      ctx.fillStyle = '#d4f044';
    }

    ctx.beginPath();
    ctx.ellipse(0, 0, rx, openRy, 0, 0, Math.PI * 2);
    ctx.fill();

    ctx.save();
    ctx.clip();

    if (openRy > 3.2) {
      const normalAlpha = 1 - this.dizzyAmount;
      if (normalAlpha > 0.02) {
        ctx.save();
        if (normalAlpha < 0.99) ctx.globalAlpha *= normalAlpha;
        // Dilated huge round pupils when Curious/Scruffed, slightly tightened on Boop surprise, narrow slits when Cross!
        const boopShrink = 1 - this.boopCrossEye * 0.26;
        const pupilRx = Math.min(
          rx - 2.4,
          (6.2 + curiousEye.dilate * 4.2 + scruff * 3.4 + this.typingEnergy * 0.8) * (1 - cross * 0.34) * boopShrink,
        );
        const pupilRy = Math.min(
          openRy - 1.4,
          (8.8 + curiousEye.dilate * 1.9 + scruff * 2.2) * (1 - cross * 0.08) * boopShrink,
        );
        // Scale normalized gaze (-1..+1) smoothly into available travel room (never sticks on a clamp wall!)
        const maxTravelX = Math.max(2.6, rx - pupilRx - 1.0);
        const maxTravelY = Math.max(2.2, openRy - pupilRy - 0.6);
        const crossEyeDir = idx === 0 ? 1 : -1;
        const gazeXEff =
          this.eyeLookX * (1 - this.boopCrossEye) + crossEyeDir * 1.0 * this.boopCrossEye;
        const gazeYEff =
          this.eyeLookY * (1 - this.boopCrossEye) + 0.48 * this.boopCrossEye;
        const px = Math.max(-maxTravelX, Math.min(maxTravelX, gazeXEff * maxTravelX));
        const py = Math.max(-maxTravelY, Math.min(maxTravelY, gazeYEff * maxTravelY));

        ctx.fillStyle = isRagdoll ? '#101624' : '#0e0e10';
        ctx.beginPath();
        ctx.ellipse(px, py, pupilRx, pupilRy, 0, 0, Math.PI * 2);
        ctx.fill();

        const sparkleBoost = Math.max(curiousEye.sparkle, scruff * 0.75, this.boopCrossEye * 0.65);
        if (isRagdoll || sparkleBoost > 0.25) {
          // Crisp glossy starlight catchlights (always on Ragdoll, plus sparkles on Black Cat when curious/scruffed/booped!)
          const ca = isRagdoll ? 0.94 : Math.min(0.92, sparkleBoost * 0.95);
          ctx.fillStyle = `rgba(255, 255, 255, ${ca.toFixed(2)})`;
          ctx.beginPath();
          ctx.arc(px - 3.6 - sparkleBoost * 0.8, py - 4.0 - sparkleBoost * 0.5, 2.5 + sparkleBoost * 0.7, 0, Math.PI * 2);
          ctx.fill();

          ctx.fillStyle = `rgba(255, 255, 255, ${(ca * 0.76).toFixed(2)})`;
          ctx.beginPath();
          ctx.arc(px + 3.2, py + 3.2, 1.2 + sparkleBoost * 0.4, 0, Math.PI * 2);
          ctx.fill();
        }
        ctx.restore();
      }
      if (this.dizzyAmount > 0.02) {
        this.drawDizzySpiralEye(ctx, rx, openRy, idx === 0 ? -1 : 1, isRagdoll ? '#101624' : '#0e0e10', this.dizzyAmount);
      }
    }

    ctx.restore();

    if (isRagdoll && openRy > 2.2) {
      // Delicate velvety eye rim so sapphire iris frames cleanly inside the blue-grey mask
      ctx.strokeStyle = 'rgba(34, 39, 54, 0.85)';
      ctx.lineWidth = 1.25;
      ctx.beginPath();
      ctx.ellipse(0, 0, rx, openRy, 0, 0, Math.PI * 2);
      ctx.stroke();
    }

    ctx.restore(); // end grumpy eyelid clip

    if (hasGrumpyLid && isRagdoll && openRy > 2.2) {
      ctx.save();
      ctx.beginPath();
      ctx.ellipse(0, 0, rx + 0.9, openRy + 0.9, 0, 0, Math.PI * 2);
      ctx.clip();
      ctx.strokeStyle = 'rgba(34, 39, 54, 0.88)';
      ctx.lineWidth = 1.9;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(-rx - 2, leftDrop);
      ctx.lineTo(rx + 2, rightDrop);
      ctx.stroke();
      ctx.restore();
    }

    ctx.restore();
  }
}
