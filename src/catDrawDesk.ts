import type { KuroCatEngine } from './catEngine';
import { getKeyboardLayout, type KeySpec } from './keyboardLayout';
import { macbookFinishes } from './macbookFinish';
import { paintMacBookLegend } from './macbookLegend';
import { drawClickMark, PAD_DEPTH_RATIO } from './trackpad';
import { t } from './i18n';
import { GAMEPAD_BTN } from './gamepadTypes';

export function getTablet2DMetrics(this: KuroCatEngine): {
  cx: number;
  cy: number;
  w: number;
  h: number;
  tilt: number;
  padLeft: number;
  padTop: number;
  padW: number;
  padH: number;
  nibX: number;
  nibY: number;
} {
  const cx = this.keyboardLayout === '108' ? 48 : this.keyboardLayout === '98' ? 46 : 48;
  const cy = this.mouseBaseY + this.deskHopY * 1.35 + 4;
  const w = 68;
  const h = 50;
  const tilt = -0.055;
  const padLeft = -16;
  const padTop = -19;
  const padW = 46;
  const padH = 38;
  const localNibX = padLeft + padW * 0.5 + this.tabletPenX * (padW * 0.39);
  const localNibY = padTop + padH * 0.5 + this.tabletPenY * (padH * 0.37);
  const c = Math.cos(tilt);
  const s = Math.sin(tilt);
  return {
    cx,
    cy,
    w,
    h,
    tilt,
    padLeft,
    padTop,
    padW,
    padH,
    nibX: cx + localNibX * c - localNibY * s,
    nibY: cy + localNibX * s + localNibY * c,
  };
}

export function drawDrawingTablet(this: KuroCatEngine, ctx: CanvasRenderingContext2D): void {
  const tm = this.getTablet2DMetrics();
  const colors = this.getMouseButtonColors();
  const now = performance.now();
  const lPress = this.mouseLeftPress;
  const rPress = this.mouseRightPress;

  ctx.save();
  ctx.translate(tm.cx, tm.cy);
  ctx.rotate(tm.tilt);

  // Grounded 3D base rim / soft shadow
  ctx.fillStyle = 'rgba(0, 0, 0, 0.28)';
  this.roundRect(ctx, -tm.w * 0.5 + 1.5, -tm.h * 0.5 + 3.2, tm.w, tm.h, 7);
  ctx.fill();

  // Matte-charcoal tablet chassis
  const bodyGrad = ctx.createLinearGradient(0, -tm.h * 0.5, 0, tm.h * 0.5);
  bodyGrad.addColorStop(0.0, '#2c303b');
  bodyGrad.addColorStop(1.0, '#1e212a');
  ctx.fillStyle = bodyGrad;
  this.roundRect(ctx, -tm.w * 0.5, -tm.h * 0.5, tm.w, tm.h, 6.5);
  ctx.fill();

  // Left bezel: tiny LED status indicator + 4 express keys (matching classic Wacom/Huion layout!)
  const ledOn = Math.max(lPress, rPress * 0.6) > 0.1;
  ctx.fillStyle = ledOn ? colors.left : '#535b6e';
  this.roundRect(ctx, -tm.w * 0.5 + 4.5, -tm.h * 0.5 + 5.0, 8.5, 2.6, 1.3);
  ctx.fill();

  for (let i = 0; i < 4; i++) {
    const ky = -13.5 + i * 8.6;
    ctx.fillStyle = '#484f60';
    this.roundRect(ctx, -tm.w * 0.5 + 4.5, ky, 8.5, 6.2, 1.8);
    ctx.fill();
    ctx.strokeStyle = 'rgba(18, 20, 26, 0.72)';
    ctx.lineWidth = 0.85;
    ctx.stroke();
  }

  // Active satin-slate drawing surface
  ctx.fillStyle = '#363c4b';
  this.roundRect(ctx, tm.padLeft, tm.padTop, tm.padW, tm.padH, 3.6);
  ctx.fill();

  // Subtle corner crop marks inside active drawing area
  ctx.save();
  this.roundRect(ctx, tm.padLeft, tm.padTop, tm.padW, tm.padH, 3.6);
  ctx.clip();

  ctx.strokeStyle = 'rgba(218, 226, 245, 0.36)';
  ctx.lineWidth = 1.1;
  ctx.lineCap = 'round';
  const inset = 3.2;
  const tick = 4.2;
  const x0 = tm.padLeft + inset;
  const y0 = tm.padTop + inset;
  const x1 = tm.padLeft + tm.padW - inset;
  const y1 = tm.padTop + tm.padH - inset;
  for (const [cx, cy, sx, sy] of [
    [x0, y0, 1, 1],
    [x1, y0, -1, 1],
    [x0, y1, 1, -1],
    [x1, y1, -1, -1],
  ] as const) {
    ctx.beginPath();
    ctx.moveTo(cx + sx * tick, cy);
    ctx.lineTo(cx, cy);
    ctx.lineTo(cx, cy + sy * tick);
    ctx.stroke();
  }

  // Live fading glowing strokes drawn while pen nib presses down
  if (this.tabletStrokes.length > 1) {
    ctx.lineCap = 'round';
    ctx.lineJoin = 'round';
    for (let i = 1; i < this.tabletStrokes.length; i++) {
      const p0 = this.tabletStrokes[i - 1];
      const p1 = this.tabletStrokes[i];
      if (p1.breakLine) continue;
      const alpha = Math.max(0, 1 - (now - p1.at) / 1350);
      if (alpha <= 0.01) continue;
      const sx0 = tm.padLeft + p0.u * tm.padW;
      const sy0 = tm.padTop + p0.v * tm.padH;
      const sx1 = tm.padLeft + p1.u * tm.padW;
      const sy1 = tm.padTop + p1.v * tm.padH;
      ctx.globalAlpha = alpha * 0.38;
      ctx.strokeStyle = colors.left;
      ctx.lineWidth = 3.8;
      ctx.beginPath();
      ctx.moveTo(sx0, sy0);
      ctx.lineTo(sx1, sy1);
      ctx.stroke();

      ctx.globalAlpha = alpha * 0.96;
      ctx.strokeStyle = colors.left;
      ctx.lineWidth = 1.85;
      ctx.beginPath();
      ctx.moveTo(sx0, sy0);
      ctx.lineTo(sx1, sy1);
      ctx.stroke();
    }
    ctx.globalAlpha = 1;
  }
  ctx.restore();

  // Crisp outer rim stroke
  ctx.strokeStyle = '#15171d';
  ctx.lineWidth = 1.55;
  this.roundRect(ctx, -tm.w * 0.5, -tm.h * 0.5, tm.w, tm.h, 6.5);
  ctx.stroke();

  ctx.restore();
}

export function getGamepad2DAnchor(this: KuroCatEngine): { cx: number; cy: number; scaleX: number; scaleY: number } {
  const baseScale = 1.12;
  const sq = this.gpBounce * 0.048;
  return {
    cx: this.catCenterX,
    cy: this.kbCenterY - 8 + this.deskHopY * 0.45 + sq * 4.5,
    scaleX: baseScale * (1 + sq * 0.32),
    scaleY: baseScale * (1 - sq * 0.65),
  };
}

/**
 * Plan A 2D 3-limb coordination solver (1:1 parity with 3D `gamepadLimbTargets`):
 * - Screen-RIGHT paw (`right`, cat's LEFT hand): Left Stick cap / D-Pad arms / LB·LT
 * - Screen-LEFT paw (`left`, cat's RIGHT hand): exact ABXY button(s) / Right Stick cap / RB·RT
 * - Signature 2D Cat Tail (`tail`, 3rd hand!): whips onto LT/LB, RT/RB, D-Pad (when Left Stick busy),
 *   Right Stick (when ABXY busy), or START/BACK!
 */
export function computeGamepad2DLimbs(this: KuroCatEngine): {
  left: { x: number; y: number };
  right: { x: number; y: number };
  tail: { x: number; y: number } | null;
  tailKey: string;
} {
  const a = this.getGamepad2DAnchor();
  const toScreen = (px: number, py: number) => ({
    x: a.cx - px * a.scaleX,
    y: a.cy - py * a.scaleY,
  });

  const btns = this.gpTarget.buttons;
  const lsActive = Math.hypot(this.gpSmLx, this.gpSmLy) > 0.05;
  const rsActive = Math.hypot(this.gpSmRx, this.gpSmRy) > 0.05;
  const dpadBits = btns & (GAMEPAD_BTN.UP | GAMEPAD_BTN.DOWN | GAMEPAD_BTN.LEFT | GAMEPAD_BTN.RIGHT);
  const dpadActive = dpadBits !== 0;
  const abxyBits = btns & (GAMEPAD_BTN.A | GAMEPAD_BTN.B | GAMEPAD_BTN.X | GAMEPAD_BTN.Y);
  const abxyActive = abxyBits !== 0;
  const lbActive = (btns & GAMEPAD_BTN.LB) !== 0;
  const rbActive = (btns & GAMEPAD_BTN.RB) !== 0;
  const ltActive = this.gpSmLt > 0.08;
  const rtActive = this.gpSmRt > 0.08;
  const menuBits = btns & (GAMEPAD_BTN.START | GAMEPAD_BTN.BACK);

  const dpadPt = () => {
    let dx = 0;
    let dy = 0;
    let n = 0;
    if (btns & GAMEPAD_BTN.UP) { dy -= 7.2; n++; }
    if (btns & GAMEPAD_BTN.DOWN) { dy += 7.2; n++; }
    if (btns & GAMEPAD_BTN.LEFT) { dx -= 7.2; n++; }
    if (btns & GAMEPAD_BTN.RIGHT) { dx += 7.2; n++; }
    if (n > 0) { dx /= n; dy /= n; }
    return toScreen(-19 + dx, 13 + dy);
  };

  const abxyPt = () => {
    let dx = 0;
    let dy = 0;
    let n = 0;
    if (btns & GAMEPAD_BTN.A) { dy += 10.5; n++; }
    if (btns & GAMEPAD_BTN.B) { dx += 10.5; n++; }
    if (btns & GAMEPAD_BTN.X) { dx -= 10.5; n++; }
    if (btns & GAMEPAD_BTN.Y) { dy -= 10.5; n++; }
    if (n > 0) { dx /= n; dy /= n; }
    return toScreen(37 + dx, -5 + dy);
  };

  const lsPt = () => toScreen(-37 + this.gpSmLx * 6.8, -5 - this.gpSmLy * 6.8);
  const rsPt = () => toScreen(19 + this.gpSmRx * 6.8, 13 - this.gpSmRy * 6.8);

  // 1) Screen-RIGHT paw (cat's LEFT hand): Left Stick -> D-Pad -> LB/LT -> ready poise
  let right: { x: number; y: number };
  let rightBusyOnFace = false;
  if (lsActive) {
    right = lsPt();
    rightBusyOnFace = true;
  } else if (dpadActive) {
    const p = dpadPt();
    right = { x: p.x, y: p.y - Math.sin(this.gpTapR * Math.PI) * 7.5 };
    rightBusyOnFace = true;
  } else if (lbActive || ltActive) {
    const aimLt = ltActive && !lbActive;
    const p = toScreen(-38, aimLt ? -40.5 : -34.5);
    right = { x: p.x, y: p.y - Math.sin(this.gpTapR * Math.PI) * 5.5 };
  } else {
    right = toScreen(-44, 14);
  }

  // 2) Screen-LEFT paw (cat's RIGHT hand): ABXY -> Right Stick -> stacked RB/RT -> ready poise
  let left: { x: number; y: number };
  let leftBusyOnFace = false;
  if (abxyActive) {
    const p = abxyPt();
    left = { x: p.x, y: p.y - Math.sin(this.gpTapL * Math.PI) * 8.5 };
    leftBusyOnFace = true;
  } else if (rsActive) {
    left = rsPt();
    leftBusyOnFace = true;
  } else if (rbActive || rtActive) {
    const aimRt = rtActive && !rbActive;
    const p = toScreen(38, aimRt ? -40.5 : -34.5);
    left = { x: p.x, y: p.y - Math.sin(this.gpTapL * Math.PI) * 5.5 };
  } else {
    left = toScreen(44, 14);
  }

  // 3) Signature KuroCat 2D Tail (3rd hand!): whips onto any 3rd+ simultaneous control!
  let tail: { x: number; y: number } | null = null;
  let tailKey = '';
  if ((ltActive || lbActive) && (rightBusyOnFace || leftBusyOnFace)) {
    tail = toScreen(-38, ltActive ? -40.5 : -34.5);
    tailKey = ltActive ? 'LT' : 'LB';
  } else if ((rtActive || rbActive) && leftBusyOnFace) {
    tail = toScreen(38, rtActive ? -40.5 : -34.5);
    tailKey = rtActive ? 'RT' : 'RB';
  } else if (dpadActive && lsActive) {
    tail = dpadPt();
    tailKey = `DPAD_${dpadBits}`;
  } else if (rsActive && abxyActive) {
    tail = rsPt();
    tailKey = 'RS';
  } else if (menuBits !== 0) {
    const isStart = (menuBits & GAMEPAD_BTN.START) !== 0;
    tail = toScreen(isStart ? 14 : -14, -11);
    tailKey = isStart ? 'START' : 'BACK';
  }

  return { left, right, tail, tailKey };
}

export function traceGamepad2DPath(this: KuroCatEngine, ctx: CanvasRenderingContext2D, sx: number, sy: number): void {
  ctx.beginPath();
  ctx.moveTo(0, -34 * sy);
  ctx.bezierCurveTo(18 * sx, -34 * sy, 31 * sx, -38 * sy, 46 * sx, -35 * sy);
  ctx.bezierCurveTo(60 * sx, -31 * sy, 68 * sx, -16 * sy, 71 * sx, 5 * sy);
  ctx.bezierCurveTo(75 * sx, 25 * sy, 73 * sx, 46 * sy, 59 * sx, 50 * sy);
  ctx.bezierCurveTo(47 * sx, 54 * sy, 39 * sx, 44 * sy, 33 * sx, 29 * sy);
  ctx.bezierCurveTo(27 * sx, 19 * sy, 16 * sx, 18 * sy, 0, 18 * sy);
  ctx.bezierCurveTo(-16 * sx, 18 * sy, -27 * sx, 19 * sy, -33 * sx, 29 * sy);
  ctx.bezierCurveTo(-39 * sx, 44 * sy, -47 * sx, 54 * sy, -59 * sx, 50 * sy);
  ctx.bezierCurveTo(-73 * sx, 46 * sy, -75 * sx, 25 * sy, -71 * sx, 5 * sy);
  ctx.bezierCurveTo(-68 * sx, -16 * sy, -60 * sx, -31 * sy, -46 * sx, -35 * sy);
  ctx.bezierCurveTo(-31 * sx, -38 * sy, -18 * sx, -34 * sy, 0, -34 * sy);
  ctx.closePath();
}

export function drawGamepad2D(this: KuroCatEngine, ctx: CanvasRenderingContext2D, peekP: number): void {
  const anchor = this.getGamepad2DAnchor();
  const colors = this.getMouseButtonColors();
  const accent = colors.left;
  const triggerCol = colors.right;

  ctx.save();
  if (peekP > 0.01) {
    ctx.globalAlpha = Math.max(0, 1 - peekP * 1.35);
    ctx.translate(0, peekP * 54);
  }

  // Soft grounded desk shadow under flat-on-desk oversized controller
  if (!this.chromaKeyBg) {
    ctx.fillStyle = 'rgba(0, 0, 0, 0.24)';
    ctx.beginPath();
    ctx.ellipse(anchor.cx, anchor.cy + 44 * anchor.scaleY, 82 * anchor.scaleX, 13 * anchor.scaleY, 0, 0, Math.PI * 2);
    ctx.fill();
  }

  ctx.translate(anchor.cx, anchor.cy);
  ctx.scale(anchor.scaleX, anchor.scaleY);
  // Rotate 180° so handles face UP toward the cat's sitting tummy and LB/RB/LT/RT face outward toward the viewer!
  ctx.rotate(Math.PI);

  // 1) Authentic Xbox Stacked Shoulders: Lower Curved Triggers (LT/RT, Orange) directly beneath
  //    Upper Curved Bumpers (LB/RB, Cyan) — clean authentic hardware at rest, glowing callouts on press!
  const bumperActiveCol = '#22d3ee';
  const triggerActiveCol = '#ff6b2b';
  const drawTrigger = (side: -1 | 1, amt: number) => {
    const active = amt > 0.08;
    ctx.save();
    ctx.translate(side * 38, -41.5 + amt * 4.0);
    ctx.rotate(side * 0.14);
    ctx.fillStyle = active ? triggerActiveCol : '#202634';
    this.roundRect(ctx, -11.5, -6.0, 23, 12.0, 5.2);
    ctx.fill();
    ctx.strokeStyle = active ? '#ffedd5' : '#13161e';
    ctx.lineWidth = 1.4;
    ctx.stroke();
    ctx.restore();
  };
  drawTrigger(-1, this.gpSmLt);
  drawTrigger(1, this.gpSmRt);

  // 2) Upper Curved Shoulder Bumpers (LB / RB) hugging the white faceplate shoulder curve
  const drawBumper = (side: -1 | 1, amt: number) => {
    const active = amt > 0.08;
    ctx.save();
    ctx.translate(side * 38, -35.2 + amt * 3.0);
    ctx.rotate(side * 0.14);
    ctx.fillStyle = active ? bumperActiveCol : '#343c4e';
    this.roundRect(ctx, -16.5, -5.2, 33, 10.4, 4.8);
    ctx.fill();
    ctx.strokeStyle = active ? '#e0f2fe' : '#141720';
    ctx.lineWidth = 1.4;
    ctx.stroke();
    ctx.restore();
  };
  drawBumper(-1, this.gpBtnAnim[4]);
  drawBumper(1, this.gpBtnAnim[5]);

  // Centered USB-C charging port notch
  ctx.fillStyle = '#141822';
  this.roundRect(ctx, -6, -37.2, 12, 3.6, 1.5);
  ctx.fill();

  // Suppress unused variable warning for triggerCol
  void triggerCol;

  // 3) Lower Charcoal Chassis Depth Rim (offset -4.5 in rotated space -> drops DOWNWARD on screen!)
  ctx.save();
  ctx.translate(0, -4.5);
  this.traceGamepad2DPath(ctx, 1.0, 1.0);
  ctx.fillStyle = '#232834';
  ctx.fill();
  ctx.strokeStyle = '#13161e';
  ctx.lineWidth = 2.0;
  ctx.stroke();
  ctx.restore();

  // 4) Upper Warm Studio Ivory Faceplate (top-to-bottom lighting gradient matching upright screen space!)
  this.traceGamepad2DPath(ctx, 0.965, 0.955);
  const faceGrad = ctx.createLinearGradient(0, 48, 0, -36);
  faceGrad.addColorStop(0, '#faf9f4');
  faceGrad.addColorStop(0.55, '#f2f0e8');
  faceGrad.addColorStop(1, '#dedbd0');
  ctx.fillStyle = faceGrad;
  ctx.fill();
  ctx.strokeStyle = '#181c26';
  ctx.lineWidth = 1.85;
  ctx.stroke();

  // 5) Charcoal Side Grip Inlays on Outer Handles
  for (const s of [-1, 1] as const) {
    ctx.save();
    ctx.translate(s * 57, 23);
    ctx.rotate(s * -0.22);
    ctx.fillStyle = '#2d3240';
    this.roundRect(ctx, -6.5, -15, 13, 30, 6);
    ctx.fill();
    ctx.restore();
  }

  // 6) Center Glowing KuroCat Home LED + BACK / START Mini Pills
  const anyBtn = Math.max(...this.gpBtnAnim);
  ctx.fillStyle = '#252a36';
  ctx.beginPath();
  ctx.arc(0, -11, 6.2, 0, Math.PI * 2);
  ctx.fill();
  const ledGlow = 0.72 + 0.16 * Math.sin(this.gpClock * 3.4) + anyBtn * 0.25;
  ctx.save();
  ctx.globalAlpha = Math.min(1, ledGlow);
  ctx.fillStyle = accent;
  ctx.beginPath();
  ctx.arc(0, -11, 4.2, 0, Math.PI * 2);
  ctx.fill();
  ctx.restore();

  const drawMiniBtn = (x: number, amt: number) => {
    ctx.fillStyle = amt > 0.08 ? accent : '#343a4b';
    this.roundRect(ctx, x - 4.5, -13 + amt * 1.2, 9, 4.2, 2.0);
    ctx.fill();
  };
  drawMiniBtn(-14, this.gpBtnAnim[11]);
  drawMiniBtn(14, this.gpBtnAnim[10]);

  // 7) Left & Right Concave Analog Thumbsticks
  const drawStick = (cx: number, cy: number, sx: number, sy: number) => {
    const mag = Math.min(1, Math.hypot(sx, sy));
    // Recessed well + silver bezel ring
    ctx.fillStyle = '#1c202a';
    ctx.beginPath();
    ctx.arc(cx, cy, 13.5, 0, Math.PI * 2);
    ctx.fill();
    ctx.strokeStyle = '#9aa4b8';
    ctx.lineWidth = 1.4;
    ctx.stroke();

    // Sliding thumb cap
    const kx = cx + sx * 6.8;
    const ky = cy - sy * 6.8;
    ctx.fillStyle = 'rgba(0,0,0,0.34)';
    ctx.beginPath();
    ctx.arc(kx + 1.0, ky + 2.0, 10.2, 0, Math.PI * 2);
    ctx.fill();

    ctx.fillStyle = '#2c3240';
    ctx.beginPath();
    ctx.arc(kx, ky, 10.0, 0, Math.PI * 2);
    ctx.fill();
    ctx.strokeStyle = mag > 0.12 ? accent : '#5a647a';
    ctx.lineWidth = mag > 0.12 ? 2.1 : 1.5;
    ctx.stroke();

    ctx.fillStyle = '#202531';
    ctx.beginPath();
    ctx.arc(kx, ky, 6.2, 0, Math.PI * 2);
    ctx.fill();
  };
  drawStick(-37, -5, this.gpSmLx, this.gpSmLy);
  drawStick(19, 13, this.gpSmRx, this.gpSmRy);

  // 8) 4-Way Cross D-Pad (Lower Left)
  const dpx = -19;
  const dpy = 13;
  ctx.fillStyle = '#d8d5cb';
  ctx.beginPath();
  ctx.arc(dpx, dpy, 12.8, 0, Math.PI * 2);
  ctx.fill();
  ctx.fillStyle = '#262b38';
  this.roundRect(ctx, dpx - 4.2, dpy - 11.2, 8.4, 22.4, 2.4);
  ctx.fill();
  this.roundRect(ctx, dpx - 11.2, dpy - 4.2, 22.4, 8.4, 2.4);
  ctx.fill();
  // Active D-pad directional highlights
  const drawDpadGlow = (x: number, y: number, w: number, h: number, amt: number) => {
    if (amt <= 0.05) return;
    ctx.save();
    ctx.globalAlpha = Math.min(1, amt * 0.95);
    ctx.fillStyle = accent;
    this.roundRect(ctx, x, y, w, h, 2.0);
    ctx.fill();
    ctx.restore();
  };
  drawDpadGlow(dpx - 3.6, dpy - 10.6, 7.2, 7.2, this.gpBtnAnim[6]); // UP
  drawDpadGlow(dpx - 3.6, dpy + 3.4, 7.2, 7.2, this.gpBtnAnim[7]); // DOWN
  drawDpadGlow(dpx - 10.6, dpy - 3.6, 7.2, 7.2, this.gpBtnAnim[8]); // LEFT
  drawDpadGlow(dpx + 3.4, dpy - 3.6, 7.2, 7.2, this.gpBtnAnim[9]); // RIGHT

  // 9) Diamond Colorful ABXY Face Buttons (Upper Right)
  const abx = 37;
  const aby = -5;
  const abxy: Array<{ idx: number; ch: string; dx: number; dy: number; bg: string; fg: string }> = [
    { idx: 0, ch: 'A', dx: 0, dy: 10.5, bg: '#22c55e', fg: '#ffffff' },
    { idx: 1, ch: 'B', dx: 10.5, dy: 0, bg: '#ef4444', fg: '#ffffff' },
    { idx: 2, ch: 'X', dx: -10.5, dy: 0, bg: '#3b82f6', fg: '#ffffff' },
    { idx: 3, ch: 'Y', dx: 0, dy: -10.5, bg: '#facc15', fg: '#1e222d' },
  ];
  for (const b of abxy) {
    const amt = this.gpBtnAnim[b.idx];
    const bx = abx + b.dx;
    const by = aby + b.dy + amt * 1.4;
    if (amt > 0.08) {
      ctx.save();
      ctx.globalAlpha = amt * 0.55;
      ctx.fillStyle = b.bg;
      ctx.beginPath();
      ctx.arc(bx, by, 7.8, 0, Math.PI * 2);
      ctx.fill();
      ctx.restore();
    }
    ctx.fillStyle = '#242936';
    ctx.beginPath();
    ctx.arc(bx, by + 0.8, 5.4, 0, Math.PI * 2);
    ctx.fill();
    ctx.fillStyle = b.bg;
    ctx.beginPath();
    ctx.arc(bx, by, 4.9, 0, Math.PI * 2);
    ctx.fill();
    ctx.font = '900 6.8px "Segoe UI", system-ui, sans-serif';
    ctx.fillStyle = b.fg;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(b.ch, bx, by + 0.4);
  }

  // 10) Crisp Glowing Active Shoulder Callout Pills (drawn along front apron, never hidden by paws!)
  const drawShoulderCallout = (
    x: number,
    y: number,
    label: 'LB' | 'RB' | 'LT' | 'RT',
    isTrigger: boolean,
    amt: number,
  ) => {
    if (amt <= 0.08) return;
    const pop = Math.min(1, (amt - 0.08) / 0.25);
    ctx.save();
    ctx.translate(x, y - pop * 3.5);
    ctx.rotate(Math.PI); // Viewer-upright!
    const sc = 0.85 + 0.18 * pop;
    ctx.scale(sc, sc);
    ctx.globalAlpha = pop;
    const pw = isTrigger ? 26 : 24;
    const ph = isTrigger ? 14 : 12.5;
    ctx.fillStyle = isTrigger ? '#7c2d12' : '#0c4a6e';
    this.roundRect(ctx, -pw / 2 - 1.4, -ph / 2 - 1.4, pw + 2.8, ph + 2.8, 6.2);
    ctx.fill();
    ctx.fillStyle = isTrigger ? '#ff6b2b' : '#22d3ee';
    this.roundRect(ctx, -pw / 2, -ph / 2, pw, ph, 5.2);
    ctx.fill();
    ctx.strokeStyle = isTrigger ? '#ffedd5' : '#e0f2fe';
    ctx.lineWidth = 1.0;
    ctx.stroke();
    ctx.font = '900 7.8px "Segoe UI", system-ui, sans-serif';
    ctx.fillStyle = isTrigger ? '#ffffff' : '#082f49';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(label, 0, isTrigger ? -1.4 : 0.4);
    if (isTrigger) {
      const bw = pw - 6;
      ctx.fillStyle = 'rgba(67, 20, 7, 0.72)';
      this.roundRect(ctx, -bw / 2, 3.2, bw, 2.2, 1.1);
      ctx.fill();
      ctx.fillStyle = '#fef08a';
      this.roundRect(ctx, -bw / 2, 3.2, Math.max(2.2, bw * Math.min(1, amt)), 2.2, 1.1);
      ctx.fill();
    }
    ctx.restore();
  };
  const leftBoth = this.gpBtnAnim[4] > 0.08 && this.gpSmLt > 0.08;
  const rightBoth = this.gpBtnAnim[5] > 0.08 && this.gpSmRt > 0.08;
  drawShoulderCallout(-38, leftBoth ? -45 : -53, 'LB', false, this.gpBtnAnim[4]);
  drawShoulderCallout(-38, leftBoth ? -60.5 : -55, 'LT', true, this.gpSmLt);
  drawShoulderCallout(38, rightBoth ? -45 : -53, 'RB', false, this.gpBtnAnim[5]);
  drawShoulderCallout(38, rightBoth ? -60.5 : -55, 'RT', true, this.gpSmRt);

  ctx.restore();
}

export function drawTabletStylus(this: KuroCatEngine, ctx: CanvasRenderingContext2D, peekP: number): void {
  const tm = this.getTablet2DMetrics();
  const colors = this.getMouseButtonColors();
  const holding = this.leftPaw.mode === 'mouse';
  const press = this.mouseLeftPress;
  const hoverLift = holding ? (1 - press) * 3.0 : 0;

  ctx.save();
  if (peekP > 0.01) {
    ctx.globalAlpha = Math.max(0, 1 - peekP * 1.35);
    ctx.translate(0, peekP * 54);
  }
  if (holding) {
    ctx.translate(tm.nibX, tm.nibY - hoverLift);
    ctx.rotate(-0.44 - press * 0.08);
  } else {
    // Resting neatly diagonally across the tablet when paw is tucked on belly
    ctx.translate(tm.cx + 4, tm.cy + 8);
    ctx.rotate(-1.26);
  }

  // Soft pen shadow on pad when pressed close
  ctx.fillStyle = `rgba(0, 0, 0, ${(0.18 + press * 0.16).toFixed(2)})`;
  ctx.beginPath();
  ctx.ellipse(2, 1.5 + hoverLift * 0.5, 4.2, 1.8, 0, 0, Math.PI * 2);
  ctx.fill();

  // Tapered stylus nib touching (0, 0)
  ctx.fillStyle = '#f2f4f8';
  ctx.beginPath();
  ctx.moveTo(0, 0);
  ctx.lineTo(-1.3, -3.5);
  ctx.lineTo(1.3, -3.5);
  ctx.closePath();
  ctx.fill();

  ctx.fillStyle = '#171920';
  ctx.beginPath();
  ctx.moveTo(-1.3, -3.5);
  ctx.lineTo(-3.1, -10.5);
  ctx.lineTo(3.1, -10.5);
  ctx.lineTo(1.3, -3.5);
  ctx.closePath();
  ctx.fill();

  // Accent collar ring
  ctx.fillStyle = colors.left;
  ctx.fillRect(-3.2, -12.8, 6.4, 2.4);

  // Matte ergonomic pen barrel (cool graphite + specular edge so it pops clearly on black cat & dark wallpapers!)
  ctx.fillStyle = '#565e73';
  this.roundRect(ctx, -3.3, -41.5, 6.6, 29.0, 3.1);
  ctx.fill();
  ctx.fillStyle = 'rgba(216, 226, 245, 0.34)';
  this.roundRect(ctx, -2.0, -39.5, 1.5, 25.0, 0.75);
  ctx.fill();

  // Soft dark rubber grip band + tiny side button
  ctx.fillStyle = '#252a36';
  ctx.fillRect(-3.3, -23.0, 6.6, 10.2);
  ctx.fillStyle = '#9aa4bc';
  this.roundRect(ctx, 1.4, -21.5, 1.7, 5.4, 0.85);
  ctx.fill();

  // Crisp pen outline so it reads super cleanly over dark & light backgrounds
  ctx.strokeStyle = '#13151b';
  ctx.lineWidth = 1.15;
  ctx.beginPath();
  ctx.moveTo(0, 0);
  ctx.lineTo(-3.3, -10.5);
  ctx.lineTo(-3.3, -38.5);
  ctx.arc(0, -38.5, 3.3, Math.PI, 0);
  ctx.lineTo(3.3, -10.5);
  ctx.closePath();
  ctx.stroke();

  ctx.restore();
}

export function drawPadClick(this: KuroCatEngine, ctx: CanvasRenderingContext2D): void {
  const mark = this.pad.clickMark();
  if (!mark || this.privacyMode) return;
  const p = this.padWorldPoint(mark.point);
  ctx.save();
  ctx.translate(p.x, p.y);
  ctx.rotate(this.kbTiltRad);
  const flatten = this.padDepth / (this.padWidth * PAD_DEPTH_RATIO);
  ctx.transform(1, 0, this.padShear * flatten, flatten, 0, 0);
  ctx.globalAlpha *= mark.opacity;
  drawClickMark(ctx, 6.8 * mark.scale);
  ctx.restore();
}

export function drawMiniMouse(this: KuroCatEngine, ctx: CanvasRenderingContext2D): void {
  if (this.pad.enabled) {
    const down = this.pad.pressed || this.mouseLeftDown || this.mouseRightDown;
    ctx.save();
    ctx.translate(this.mouseBaseX, this.mouseBaseY + this.deskHopY);
    ctx.rotate(this.kbTiltRad);
    const w = this.padWidth;
    const d = this.padDepth;
    const glassY = -d / 2 + 0.4 + this.padTravel;
    ctx.save();
    ctx.transform(1, 0, this.padShear, 1, 0, 0);
    const outline = (inset: number, drop: number, radius: number) => {
      const half = w / 2 - inset;
      const y0 = -d / 2 + inset;
      const y1 = d / 2 - inset;
      this.trapezoidPath(
        ctx,
        half * this.deskWidthScale(this.padCenterY + y0),
        half * this.deskWidthScale(this.padCenterY + y1),
        y0 + drop,
        y1 + drop,
        radius,
      );
    };
    ctx.fillStyle = 'rgba(37,43,51,.18)';
    outline(0, 2.8, 6.3);
    ctx.fill();
    const metal = ctx.createLinearGradient(-w / 2, 0, w / 2, d / 2);
    metal.addColorStop(0, '#c6cbd0');
    metal.addColorStop(0.55, '#b2b7bc');
    metal.addColorStop(1, '#939aa1');
    ctx.fillStyle = metal;
    outline(0, 0, 6.3);
    ctx.fill();
    const glass = ctx.createLinearGradient(0, glassY, w * 0.22, d / 2);
    glass.addColorStop(0, '#fdfdfc');
    glass.addColorStop(1, down ? '#dfe3e5' : '#e9ecee');
    ctx.fillStyle = glass;
    outline(0.8, this.padTravel - 0.4, 5.7);
    ctx.fill();
    ctx.restore();
    ctx.fillStyle = '#167486';
    for (const touch of this.pad.points) {
      const p = this.padOffset(touch);
      ctx.beginPath();
      ctx.ellipse(p.x, p.y, 2.85, (2.85 * d) / (w * PAD_DEPTH_RATIO), 0, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.restore();
    return;
  }
  const mx = this.mouseBaseX + this.mouseOffsetX;
  const my = this.mouseBaseY + this.mouseOffsetY + this.deskHopY * 1.35;
  if (this.liveMotion) {
    drawPuckMouse.call(this, ctx, mx, my);
    return;
  }
  const rx = 18.5;
  const ry = 23.0;
  const lPress = this.mouseLeftPress;
  const rPress = this.mouseRightPress;
  const mPress = Math.max(this.mouseMiddlePress, this.mouseScrollFlash);
  const colors = this.getMouseButtonColors();

  ctx.save();
  ctx.translate(mx, my);
  ctx.rotate(-0.06);

  // Soft 3D base rim / drop shadow
  ctx.save();
  if (!this.chromaKeyBg) {
    ctx.shadowColor = 'rgba(0, 0, 0, 0.28)';
    ctx.shadowBlur = 0; /* perf: no per-frame blur */
    ctx.shadowOffsetY = 3.5;
  }
  ctx.fillStyle = '#c8cac4';
  ctx.beginPath();
  ctx.ellipse(0, 1.8, rx, ry, 0, 0, Math.PI * 2);
  ctx.fill();
  ctx.restore();

  // Main mouse palm shell (rear/palm at TOP closest to cat; split L/R buttons at BOTTOM pointing away from cat)
  const palmGrad = ctx.createLinearGradient(0, -ry, 0, 2);
  palmGrad.addColorStop(0.0, '#ecece7');
  palmGrad.addColorStop(1.0, '#f4f4f0');
  ctx.fillStyle = palmGrad;
  ctx.beginPath();
  ctx.ellipse(0, 0, rx, ry, 0, 0, Math.PI * 2);
  ctx.fill();

  // Clip inside mouse silhouette to render strictly separated Left / Right front button plates!
  // Mouse always stays cat-facing (#92): palm at TOP, buttons at BOTTOM, L = +X (inner), R = -X (outer)
  ctx.save();
  ctx.beginPath();
  ctx.ellipse(0, 0, rx - 0.5, ry - 0.5, 0, 0, Math.PI * 2);
  ctx.clip();

  const traceSeam = () => {
    ctx.moveTo(-rx - 2, -0.8);
    ctx.quadraticCurveTo(0, 1.8, rx + 2, -0.8);
  };

  // 1) Left Mouse Button plate (+X half -> inner-bottom in cat-facing orientation)
  ctx.beginPath();
  ctx.moveTo(0, 0.5);
  ctx.quadraticCurveTo(rx * 0.52, 0.4, rx + 2, -0.8);
  ctx.lineTo(rx + 2, ry + 2);
  ctx.lineTo(0, ry + 2);
  ctx.closePath();
  ctx.fillStyle = lPress > 0.08 ? colors.left : '#fafaf7';
  ctx.fill();
  if (lPress > 0.08) {
    ctx.fillStyle = `rgba(18, 22, 28, ${(0.18 * lPress).toFixed(3)})`;
    ctx.fillRect(0, -1, rx + 2, 3.8);
    ctx.fillRect(0, -1, 2.2, ry + 2);
  }

  // 2) Right Mouse Button plate (-X half -> outer-bottom in cat-facing orientation)
  ctx.beginPath();
  ctx.moveTo(-rx - 2, -0.8);
  ctx.quadraticCurveTo(-rx * 0.52, 0.4, 0, 0.5);
  ctx.lineTo(0, ry + 2);
  ctx.lineTo(-rx - 2, ry + 2);
  ctx.closePath();
  ctx.fillStyle = rPress > 0.08 ? colors.right : '#fafaf7';
  ctx.fill();
  if (rPress > 0.08) {
    ctx.fillStyle = `rgba(18, 22, 28, ${(0.18 * rPress).toFixed(3)})`;
    ctx.fillRect(-rx - 2, -1, rx + 2, 3.8);
    ctx.fillRect(-2.2, -1, 2.2, ry + 2);
  }

  // Crisp horizontal palm-to-button seam & vertical center L/R split line
  ctx.strokeStyle = 'rgba(42, 45, 52, 0.56)';
  ctx.lineWidth = 1.25;
  ctx.beginPath();
  traceSeam();
  ctx.stroke();

  ctx.strokeStyle = 'rgba(42, 45, 52, 0.66)';
  ctx.lineWidth = 1.3;
  ctx.beginPath();
  ctx.moveTo(0, 0.6);
  ctx.lineTo(0, ry + 1);
  ctx.stroke();

  // Recessed scroll wheel housing + interactive wheel (middle click & scroll glow)
  ctx.fillStyle = '#2d2f36';
  this.roundRect(ctx, -2.5, 4.2, 5.0, 9.4, 2.5);
  ctx.fill();

  ctx.fillStyle = mPress > 0.12 ? colors.middle : '#6b6f78';
  this.roundRect(ctx, -1.7, 5.0 + this.mouseMiddlePress * 0.8, 3.4, 7.6, 1.7);
  ctx.fill();

  ctx.strokeStyle = 'rgba(255, 255, 255, 0.45)';
  ctx.lineWidth = 0.8;
  ctx.beginPath();
  ctx.moveTo(-1.0, 8.8 + this.mouseMiddlePress * 0.8);
  ctx.lineTo(1.0, 8.8 + this.mouseMiddlePress * 0.8);
  ctx.stroke();

  // Always draw upright crisp L / R button legends in unobstructed front tips!
  ctx.font = '800 7.6px "Segoe UI", system-ui, sans-serif';
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  ctx.fillStyle = lPress > 0.12 ? '#14161a' : 'rgba(72, 76, 86, 0.56)';
  ctx.fillText('L', 7.4, 14.0 + lPress * 0.9);
  ctx.fillStyle = rPress > 0.12 ? '#ffffff' : 'rgba(72, 76, 86, 0.56)';
  ctx.fillText('R', -7.4, 14.0 + rPress * 0.9);

  ctx.restore(); // end mouse clip

  // Crisp outer silhouette stroke
  ctx.strokeStyle = '#2b2d34';
  ctx.lineWidth = 1.5;
  ctx.beginPath();
  ctx.ellipse(0, 0, rx, ry, 0, 0, Math.PI * 2);
  ctx.stroke();

  ctx.restore();
}

export function drawKeyboard(this: KuroCatEngine, ctx: CanvasRenderingContext2D): void {
  const layout = getKeyboardLayout(this.keyboardLayout);
  const isCatFacing = this.keyboardOrientation === 'cat';
  const mac = layout.id === 'macbook';
  const finish = macbookFinishes[this.whiteKeyboard ? 'white' : 'black'];
  const isDenseLayout = this.keyboardLayout === '108' || this.keyboardLayout === '98';
  const padX = 7;
  const padY = 6;
  const innerW = this.kbWidth - padX * 2;
  const innerH = this.kbHeight - padY * 2;

  ctx.save();
  ctx.translate(this.kbCenterX, this.kbCenterY + this.kbBounce * 1.1 + this.deskHopY);
  ctx.rotate(this.kbTiltRad);

  // True 3D desk trapezoid perspective: far edge (top) is narrower, near edge (bottom) is wider,
  // cleanly re-projected for BOTH cat-facing (Spacebar at narrow top) and viewer-facing (Esc/F-row at narrow top)!
  const topHalfW = (this.kbWidth * this.deskWidthScale(-this.kbHeight / 2)) / 2;
  const botHalfW = (this.kbWidth * this.deskWidthScale(this.kbHeight / 2)) / 2;
  const halfH = this.kbHeight / 2;
  const rowH = innerH / layout.totalRows;
  const unitW = innerW / layout.totalUnits;
  const gap = isDenseLayout ? 0.85 : 0.9;

  const drawSingleKey = (
    targetCtx: CanvasRenderingContext2D,
    key: KeySpec,
    press: number,
    isTailSelected: boolean,
    isTailHovered: boolean,
    pickerAccentTop: string,
    pickerAccentSide: string,
  ) => {
    const rY = key.rowY ?? key.row;
    const rSpan = key.rowSpan ?? 1;
    const screenRowTop = isCatFacing ? layout.totalRows - (rY + rSpan) : rY;
    const screenUStart = isCatFacing
      ? layout.totalUnits - (key.uStart + key.uWidth)
      : key.uStart;

    const rowCenterFrac = (screenRowTop + rSpan * 0.5) / layout.totalRows;
    const depthScale = 0.94 + rowCenterFrac * 0.09;

    const rawX = -innerW / 2 + screenUStart * unitW + gap * 0.5;
    const rawW = key.uWidth * unitW - gap;
    const x = rawX * depthScale;
    const w = rawW * depthScale;
    const y = -innerH / 2 + screenRowTop * rowH + gap * 0.5 + press * 2.0;
    const h = rSpan * rowH - gap - 0.8;

    let topColor = mac ? finish.top : '#f8f8f5';
    let sideColor = mac ? finish.side : '#d0d2cc';
    if (press > 0.14) {
      topColor = this.customSkin
        ? this.customSkin.accentColor
        : this.catBreed === 'ragdoll'
            ? '#7ac7ff'
            : '#d2f244';
      sideColor = this.customSkin
        ? this.customSkin.accentSideColor
        : this.catBreed === 'ragdoll'
            ? '#4690d8'
            : '#8cb014';
    } else if (isTailSelected) {
      topColor = pickerAccentTop;
      sideColor = pickerAccentSide;
    } else if (key.accent === 'orange') {
      topColor = '#f4a524';
      sideColor = '#c27a10';
    } else if (key.accent === 'mod') {
      topColor = '#efefeb';
      sideColor = '#c7c9c3';
    }

    // When overdrawing an animated key onto the cached base, paint the inner keybed strip behind it
    if (press > 0.01) {
      targetCtx.fillStyle = mac ? finish.plate : '#d4d6d1';
      targetCtx.fillRect(x - 0.4, -innerH / 2 + screenRowTop * rowH + gap * 0.5 - 0.4, w + 0.8, h + 3.8);
    }

    targetCtx.fillStyle = sideColor;
    this.roundRect(targetCtx, x, y + 1.4, w, h, 1.8);
    targetCtx.fill();

    targetCtx.fillStyle = topColor;
    this.roundRect(targetCtx, x, y, w, h - 0.9, 1.8);
    targetCtx.fill();

    if (isTailHovered) {
      targetCtx.save();
      targetCtx.strokeStyle = isTailSelected ? '#111214' : pickerAccentTop;
      targetCtx.lineWidth = 1.65;
      this.roundRect(targetCtx, x - 0.3, y - 0.3, w + 0.6, h - 0.3, 2.0);
      targetCtx.stroke();
      targetCtx.restore();
    } else if (isTailSelected) {
      targetCtx.save();
      targetCtx.strokeStyle = 'rgba(17, 18, 20, 0.55)';
      targetCtx.lineWidth = 0.85;
      this.roundRect(targetCtx, x + 0.25, y + 0.25, w - 0.5, h - 1.4, 1.6);
      targetCtx.stroke();
      targetCtx.restore();
    }

    if (mac) {
      targetCtx.save();
      targetCtx.translate(x + w / 2, y + (h - 0.9) / 2);
      paintMacBookLegend(
        targetCtx,
        key,
        w,
        h - 0.9,
        isCatFacing,
        press > 0.14 || isTailSelected ? '#111214' : finish.ink,
      );
      targetCtx.restore();
      return;
    }

    const legend = key.id === 'space' ? (isTailSelected ? '␣' : '') : key.id === 'esc' ? 'Esc' : key.label;
    if (legend) {
      const isWideWord = legend.length >= 3;
      const fontSize = isDenseLayout
        ? isWideWord
          ? 5.0
          : legend.length === 2
            ? 5.8
            : 7.2
        : isWideWord
          ? 5.6
          : legend.length === 2
            ? 6.4
            : 7.8;
      targetCtx.save();
      targetCtx.translate(x + w * 0.5, y + (h - 0.9) * 0.50);
      if (isCatFacing) {
        targetCtx.rotate(Math.PI);
      }
      targetCtx.font = `700 ${fontSize}px "Segoe UI", system-ui, sans-serif`;
      targetCtx.fillStyle = press > 0.14 || isTailSelected
        ? '#111214'
        : key.accent === 'orange'
          ? '#ffffff'
          : '#2c2f36';
      targetCtx.textAlign = 'center';
      targetCtx.textBaseline = 'middle';
      targetCtx.fillText(legend, 0, 0);
      targetCtx.restore();
    }
  };

  const pickerAccentTop =
    this.catBreed === 'ragdoll' ? '#7ac7ff' : '#c8f538';
  const pickerAccentSide =
    this.catBreed === 'ragdoll' ? '#4690d8' : '#8cb014';

  if (!this.tailPickerActive) {
    // Cache the entire static keyboard (chassis + Gaussian shadowBlur + all 65/108 unpressed keycaps & legends)
    // on an offscreen canvas so each active frame is just 1 drawImage() + 0-3 pressed keys!
    const { uniformScale } = this.getViewportTransform();
    const cacheScale = Math.min(2.5, Math.max(1.5, Math.ceil(uniformScale * 2) / 2));
    const padMargin = 20;
    const cacheLogW = Math.ceil(botHalfW * 2 + padMargin * 2);
    const cacheLogH = Math.ceil(this.kbHeight + padMargin * 2);
    const nextKey = `${this.keyboardLayout}|${this.whiteKeyboard}|${this.keyboardOrientation}|${this.kbWidth}|${this.kbHeight}|${cacheScale}|${this.chromaKeyBg ? 1 : 0}`;

    if (!this.kbCacheCanvas || this.kbCacheKey !== nextKey) {
      if (!this.kbCacheCanvas) this.kbCacheCanvas = document.createElement('canvas');
      this.kbCacheCanvas.width = Math.round(cacheLogW * cacheScale);
      this.kbCacheCanvas.height = Math.round(cacheLogH * cacheScale);
      const cg = this.kbCacheCanvas.getContext('2d');
      if (cg) {
        cg.clearRect(0, 0, this.kbCacheCanvas.width, this.kbCacheCanvas.height);
        cg.save();
        cg.scale(cacheScale, cacheScale);
        cg.translate(cacheLogW * 0.5, cacheLogH * 0.5);

        cg.save();
        if (!this.chromaKeyBg) {
          cg.shadowColor = 'rgba(0, 0, 0, 0.34)';
          cg.shadowBlur = 11;
          cg.shadowOffsetY = 5;
        }
        cg.fillStyle = '#191a1e';
        this.trapezoidPath(cg, topHalfW, botHalfW, -halfH + 3.5, halfH + 5.5, 6.5);
        cg.fill();
        cg.restore();

        cg.fillStyle = mac ? finish.shell : '#24262c';
        cg.strokeStyle = '#363840';
        cg.lineWidth = 1.1;
        this.trapezoidPath(cg, topHalfW, botHalfW, -halfH, halfH, 6.5);
        cg.fill();
        cg.stroke();

        cg.fillStyle = mac ? finish.plate : '#d4d6d1';
        this.trapezoidPath(cg, topHalfW - 5, botHalfW - 5, -halfH + 4, halfH - 4, 3.5);
        cg.fill();

        for (const key of layout.keys) {
          drawSingleKey(cg, key, 0, false, false, pickerAccentTop, pickerAccentSide);
        }
        cg.restore();
        this.kbCacheKey = nextKey;
      }
    }

    if (this.kbCacheCanvas) {
      ctx.drawImage(this.kbCacheCanvas, -cacheLogW * 0.5, -cacheLogH * 0.5, cacheLogW, cacheLogH);
      for (const key of layout.keys) {
        const anim = this.keyAnims.get(key.id);
        const press = anim ? anim.pressAmount : 0;
        if (press > 0.01) {
          drawSingleKey(ctx, key, press, false, false, pickerAccentTop, pickerAccentSide);
        }
      }
    }
  } else {
    // Interactive tail-picker mode: draw live highlights & hover outlines
    ctx.save();
    if (!this.chromaKeyBg) {
      ctx.shadowColor = 'rgba(0, 0, 0, 0.34)';
      ctx.shadowBlur = 0; /* perf: no per-frame blur */
      ctx.shadowOffsetY = 5;
    }
    ctx.fillStyle = '#191a1e';
    this.trapezoidPath(ctx, topHalfW, botHalfW, -halfH + 3.5, halfH + 5.5, 6.5);
    ctx.fill();
    ctx.restore();

    ctx.fillStyle = mac ? finish.shell : '#24262c';
    ctx.strokeStyle = pickerAccentTop;
    ctx.lineWidth = 2.0;
    this.trapezoidPath(ctx, topHalfW, botHalfW, -halfH, halfH, 6.5);
    ctx.fill();
    ctx.stroke();

    ctx.fillStyle = mac ? finish.plate : '#d4d6d1';
    this.trapezoidPath(ctx, topHalfW - 5, botHalfW - 5, -halfH + 4, halfH - 4, 3.5);
    ctx.fill();

    const selectedTailKeys = this.tailPickerSelection ?? this.tailKeyIdSet;
    for (const key of layout.keys) {
      const anim = this.keyAnims.get(key.id);
      const press = anim ? anim.pressAmount : 0;
      const isTailSelected = selectedTailKeys.has(key.id);
      const isTailHovered = this.tailPickerHoverId === key.id;
      drawSingleKey(ctx, key, press, isTailSelected, isTailHovered, pickerAccentTop, pickerAccentSide);
    }
  }

  if (this.privacyClose > 0.08) {
    ctx.save();
    ctx.globalAlpha = this.privacyClose;
    ctx.fillStyle = 'rgba(15, 20, 32, 0.74)';
    this.trapezoidPath(ctx, topHalfW - 2, botHalfW - 2, -halfH + 1.5, halfH - 1.5, 5.5);
    ctx.fill();
    ctx.strokeStyle = 'rgba(244, 114, 182, 0.45)';
    ctx.lineWidth = 1.4;
    ctx.stroke();
    ctx.font = '700 11.5px "Segoe UI", "PingFang SC", "Microsoft YaHei", "Yu Gothic UI", "Malgun Gothic", "Noto Sans", sans-serif';
    ctx.fillStyle = '#fbcfe8';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    const dots = performance.now() - this.privacyTypingAt < 350 ? ' • • •' : '';
    const label = t(
      'privacy.keys_hidden',
    );
    ctx.fillText(label + dots, 0, 0, Math.max(80, topHalfW * 1.88));
    ctx.restore();
  }

  ctx.restore();
}

// Lively skins: flat oval puck mouse as in the reference clip: cream disc, thick ink outline,
// small accent wheel tab on a black stem tilted ~20 degrees. Sizes measured from the clip.
function drawPuckMouse(this: KuroCatEngine, ctx: CanvasRenderingContext2D, mx: number, my: number): void {
  // Fitted on the clip: inner fill 17.5 x 14.5 logical px semi-axes, major axis at -38 deg;
  // the 2 px outline is centred one pixel further out
  const rx = 18.5;
  const ry = 15.5;
  const rot = -0.663;
  const lPress = this.mouseLeftPress;
  const rPress = this.mouseRightPress;
  const mPress = Math.max(this.mouseMiddlePress, this.mouseScrollFlash);
  const colors = this.getMouseButtonColors();
  const ink = '#1a1816';

  ctx.save();
  ctx.translate(mx, my);

  ctx.fillStyle = '#FAF8EF';
  ctx.beginPath();
  ctx.ellipse(0, 0, rx, ry, rot, 0, Math.PI * 2);
  ctx.fill();

  // Button feedback: tint the pressed half (cat-facing: L = +X, R = -X)
  if (lPress > 0.08 || rPress > 0.08) {
    ctx.save();
    ctx.clip();
    if (lPress > 0.08) {
      ctx.globalAlpha = Math.min(1, lPress) * 0.5;
      ctx.fillStyle = colors.left;
      ctx.fillRect(0, -ry, rx, ry * 2);
    }
    if (rPress > 0.08) {
      ctx.globalAlpha = Math.min(1, rPress) * 0.5;
      ctx.fillStyle = colors.right;
      ctx.fillRect(-rx, -ry, rx, ry * 2);
    }
    ctx.restore();
  }

  ctx.strokeStyle = ink;
  ctx.lineWidth = 2.0;
  ctx.beginPath();
  ctx.ellipse(0, 0, rx, ry, rot, 0, Math.PI * 2);
  ctx.stroke();

  // Scroll wheel: accent tab over a short black stem
  ctx.save();
  // Wheel tab centre sits 2.5 left / 3 up of the disc centre in the clip
  ctx.translate(-3.25, -0.95 + this.mouseMiddlePress * 0.6);
  ctx.rotate(0.35);
  ctx.fillStyle = ink;
  this.roundRect(ctx, -0.7, -0.5, 1.4, 6, 0.7);
  ctx.fill();
  ctx.fillStyle = mPress > 0.12 ? colors.middle : this.customSkin?.accentColor ?? '#F2C14E';
  this.roundRect(ctx, -1.3, -4, 2.6, 3.6, 0.6);
  ctx.fill();
  ctx.restore();

  ctx.restore();
}
