import assert from 'node:assert/strict';
import test from 'node:test';
import {
  computeBodySpotTransform,
  computeDesktop2DViewportTransform,
  glassPawTarget2D,
} from '../src/cat2d/cat2dMath.ts';
import { CatNameTag2D } from '../src/cat2d/catNameTag2d.ts';

test('#177: horizontal/vertical AI bubble expansion never shrinks 2D pet or keyboard', () => {
  const logicalWidth = 420;
  const logicalHeight = 440;
  const renderScale = 0.6;
  const stageCssW = Math.round(logicalWidth * renderScale); // 252
  const stageCssH = Math.round(logicalHeight * renderScale); // 264

  for (const rawDpr of [1.0, 1.25, 1.5, 2.0, 2.5]) {
    const dpr = Math.min(2, rawDpr);
    const cw = Math.round(stageCssW * dpr);
    const ch = Math.round(stageCssH * dpr);

    // Before bubble (window.innerWidth === 252 === stageCssW)
    const before = computeDesktop2DViewportTransform({
      canvasWidth: cw,
      canvasHeight: ch,
      stageCssWidth: stageCssW,
      logicalWidth,
      logicalHeight,
      renderScale,
    });

    // After bubble expands native window width 252 -> 280 and height 264 -> 310,
    // `#pet-stage` remains 252x264 so stageCssW is still 252!
    const after = computeDesktop2DViewportTransform({
      canvasWidth: cw,
      canvasHeight: ch,
      stageCssWidth: stageCssW,
      logicalWidth,
      logicalHeight,
      renderScale,
    });

    assert.equal(after.uniformScale, before.uniformScale);
    assert.equal(after.offsetX, before.offsetX);
    assert.equal(after.offsetY, before.offsetY);
    assert.ok(Math.abs(before.uniformScale - renderScale * dpr) < 1e-6);
  }
});

test('#177: minimum-clamped 20% scale (100px stage inside 280px bubble window) stays unshrunk', () => {
  const dpr = 1.5;
  const stageCssW = 100;
  const stageCssH = 100;
  const xf = computeDesktop2DViewportTransform({
    canvasWidth: Math.round(stageCssW * dpr),
    canvasHeight: Math.round(stageCssH * dpr),
    stageCssWidth: stageCssW,
    logicalWidth: 420,
    logicalHeight: 440,
    renderScale: 0.2,
  });
  assert.ok(Math.abs(xf.uniformScale - 0.2 * dpr) < 1e-6);
  assert.ok(xf.offsetX > 0);
  assert.ok(xf.offsetY > 0);
});

test('#177: live scale slider preview anchors cleanly to bottom-right', () => {
  const dpr = 2;
  const xf = computeDesktop2DViewportTransform({
    canvasWidth: 420 * dpr,
    canvasHeight: 440 * dpr,
    stageCssWidth: 420,
    logicalWidth: 420,
    logicalHeight: 440,
    renderScale: 0.4,
  });
  assert.ok(Math.abs(xf.uniformScale - 0.4 * dpr) < 1e-6);
  assert.ok(Math.abs(xf.offsetX - (420 * dpr - 420 * xf.uniformScale)) < 1e-6);
  assert.ok(Math.abs(xf.offsetY - (440 * dpr - 440 * xf.uniformScale)) < 1e-6);
});

function makeTestSpine(opts = {}) {
  const {
    catCenterX = 210,
    catTopY = 58,
    catHeight = 226,
    leanXMax = 0,
    hunchYMax = 0,
  } = opts;
  return (t) => {
    const u = Math.max(0, Math.min(1, 1 - t));
    const shearCurve = u * u * (3 - 2 * u);
    return {
      x: catCenterX + leanXMax * shearCurve,
      y: catTopY + t * catHeight + hunchYMax * shearCurve,
    };
  };
}

test('#144: rest pose preserves exact legacy spot coordinates and identity matrix', () => {
  const catHeight = 226;
  const sampleSpine = makeTestSpine({ catCenterX: 210, catTopY: 58, catHeight });
  const midTorso = sampleSpine(0.7);

  for (const [spotX, spotY] of [
    [0, 0],
    [0, -0.82],
    [-0.6, -0.5],
    [0.7, 0.85],
  ]) {
    const xf = computeBodySpotTransform({
      spotX,
      spotY,
      spotRy: 22,
      catHeight,
      purrShift: 1.5,
      bellySwell: 1.0,
      sampleSpine,
    });
    assert.ok(Math.abs(xf.cx - (210 + 1.5 + spotX * 65)) < 1e-6);
    assert.ok(Math.abs(xf.cy - (midTorso.y + spotY * 65)) < 1e-6);
    assert.ok(Math.abs(xf.scaleX - 1) < 1e-12);
    assert.ok(Math.abs(xf.shearX) < 1e-12);
    assert.ok(Math.abs(xf.scaleY - 1) < 1e-12);
  }
});

test('#144: upper-chest, off-center, and lower-hip spots track spinePoint without drift or vertical skew', () => {
  const catHeight = 226;
  const sampleSpine = makeTestSpine({
    catCenterX: 210,
    catTopY: 58,
    catHeight,
    leanXMax: -76, // 108-key full lean left
    hunchYMax: 19, // typingHunch + leanDrop
  });

  // Upper-chest spot (y = -0.82 -> t = 0.4642) stays locked onto spinePoint(t)
  const expectedT = 0.7 + (-0.82 * 65) / catHeight;
  const spUpper = sampleSpine(expectedT);
  const xfUpper = computeBodySpotTransform({
    spotX: 0,
    spotY: -0.82,
    spotRy: 18,
    catHeight,
    purrShift: 0,
    bellySwell: 1.04,
    sampleSpine,
  });
  assert.ok(Math.abs(xfUpper.cx - spUpper.x) < 1e-6);
  assert.ok(Math.abs(xfUpper.cy - spUpper.y) < 1e-6);

  // Top & bottom poles through local Jacobian stay within < 1px of live spine curve
  const topPoleX = xfUpper.cx + xfUpper.shearX * -18;
  const topPoleY = xfUpper.cy + xfUpper.scaleY * -18;
  const spTop = sampleSpine(expectedT - 18 / catHeight);
  assert.ok(Math.abs(topPoleX - spTop.x) < 1.0, `topPoleX drift=${Math.abs(topPoleX - spTop.x)}`);
  assert.ok(Math.abs(topPoleY - spTop.y) < 1.0, `topPoleY drift=${Math.abs(topPoleY - spTop.y)}`);

  // Symmetric off-center spots keep identical Y (horizontal torso slice, zero vertical skew!)
  // and scale horizontally with bellySwell
  const leftSpot = computeBodySpotTransform({
    spotX: -0.6,
    spotY: -0.82,
    spotRy: 16,
    catHeight,
    purrShift: 0,
    bellySwell: 1.085,
    sampleSpine,
  });
  const rightSpot = computeBodySpotTransform({
    spotX: 0.6,
    spotY: -0.82,
    spotRy: 16,
    catHeight,
    purrShift: 0,
    bellySwell: 1.085,
    sampleSpine,
  });
  assert.equal(leftSpot.cy, rightSpot.cy);
  assert.equal(leftSpot.cy, spUpper.y);
  assert.ok(Math.abs((rightSpot.cx - spUpper.x) - 0.6 * 65 * rightSpot.scaleX) < 1e-6);
  assert.ok(rightSpot.scaleX > 1.05);

  // Lower-hip spot (y = +0.85) moves gently LEFT with lean left (never swings backwards right!)
  const hipSpot = computeBodySpotTransform({
    spotX: 0,
    spotY: 0.85,
    spotRy: 16,
    catHeight,
    purrShift: 0,
    bellySwell: 1.0,
    sampleSpine,
  });
  assert.ok(hipSpot.cx <= 210, `lower-hip spot must not swing opposite lean: cx=${hipSpot.cx}`);

  // Out-of-range spotY remains finite and smooth via overflowY
  const extremeSpot = computeBodySpotTransform({
    spotX: 0.2,
    spotY: -1.4,
    spotRy: 12,
    catHeight,
    purrShift: 0,
    bellySwell: 1.0,
    sampleSpine,
  });
  assert.ok(Number.isFinite(extremeSpot.cx) && Number.isFinite(extremeSpot.cy));
  assert.ok(extremeSpot.cy < sampleSpine(0.38).y);
});

test('curious eye look never repeats the previous one', async () => {
  const { CURIOUS_LOOKS, pickCuriousLook } = await import('../src/cat2d/catEngineShared.ts');
  for (const prev of Object.keys(CURIOUS_LOOKS)) {
    for (const rnd of [0, 0.34, 0.67, 0.999999, 1]) {
      const next = pickCuriousLook(prev, rnd);
      assert.ok(next in CURIOUS_LOOKS);
      assert.notEqual(next, prev);
    }
  }
});

test('K32: the name tag reports motion only while it swings or glints', () => {
  const tag = new CatNameTag2D();
  tag.setConfig({ enabled: true, collarEnabled: true });
  assert.equal(tag.isAnimating(), true); // enabling glints and kicks
  for (let i = 0; i < 300; i++) tag.step(1 / 60, 0, 0, 0);
  assert.equal(tag.isAnimating(), false);
  tag.onTypingImpulse(1);
  assert.equal(tag.isAnimating(), true);
});

test('glass paw 2D: scroll down presses at eye level beside the face and slides to the chest', () => {
  const head = { x: 100, y: 50 };
  assert.deepEqual(glassPawTarget2D(head, 1, true, 0, -1), { x: 154, y: 42, scale: 1 });
  const end = glassPawTarget2D(head, 1, true, 1, -1);
  assert.equal(end.y, 94);
  assert.ok(Math.abs(end.scale - 0.85) < 1e-9);
  assert.equal(glassPawTarget2D(head, -1, true, 0, -1).x, 46);
});

test('glass paw 2D: scroll up starts at the chest; a lifted paw is a little smaller', () => {
  const head = { x: 100, y: 50 };
  assert.equal(glassPawTarget2D(head, 1, true, 0, 1).y, 94);
  const pressed = glassPawTarget2D(head, 1, true, 0.5, -1);
  const lifted = glassPawTarget2D(head, 1, false, 0.5, -1);
  assert.equal(lifted.y, pressed.y);
  assert.ok(lifted.scale < pressed.scale);
});
