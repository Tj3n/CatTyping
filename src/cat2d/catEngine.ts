import {
  KEYBOARD_LAYOUTS,
  getKeyboardLayout,
  normalizeKeyboardLayout,
  type KeySpec,
  type KeyboardLayoutId,
  formatBubbleForVk,
  resolveKeyByVk,
} from '../devices/keyboardLayout';
import {
  PAD_DEPTH_RATIO,
  PAD_USABLE,
  padCenterDepth,
  padPosition,
  Trackpad,
  type PadPoint,
} from '../devices/trackpad';
import { catAudio, sampleTailYowlMouth } from '../audio';
import { t } from '../i18n';
import { DEFAULT_BUILTIN_CATS, resolveCustomSkin, type CatSkinConfig, type ResolvedSkin } from '../cat/catSkins';
import { GAMEPAD_BTN, type GamepadInputState } from '../devices/gamepadTypes';
import type { PetTapZone } from '../cat/petInteraction';
import { Annoyance } from '../cat/annoyance';
import {
  PAW_BUSY_MS,
  tailTakesKey,
  type KeyboardOrientation,
  type TailKeyMode,
} from '../cat/tailKeyTypes';
import type { CatNameTagConfig } from '../cat/catNameTag';
import { CatNameTag2D } from './catNameTag2d';
import { computeDesktop2DViewportTransform } from './cat2dMath';
import {
  BIG_SCENES_MAX, SCENE_FIRST_MS, SCENE_MIN_MS, SCENE_YAWN_MARGIN_MS, sleepDelayMs, SMALL_ACTS_FIRST_MS, smallActTimes,
  yawnDelayMs,
} from '../cat3d/cat3dMap.ts';
import { planScene, pushBeats, type PushStroke } from './cat2dScenes.ts';
import { ShakeDetector } from '../cat/shakeDetector.ts';
import { drawButterfly2D, pickButterflyColor, wingOpen } from './catDrawButterfly.ts';
import { createFlight, dodgeFlight, landFlight, leaveFlight, stepFlight, type Flight } from '../cat3d/butterfly3d.js';
import type { CuriousLook, PawState, Vec2 } from './catEngineShared';
import { CAT_OUTLINE_COLOR, CAT_OUTLINE_WIDTH, CURIOUS_LOOKS, pickCuriousLook } from './catEngineShared';
import * as drawCat from './catDrawCat';
import * as drawDesk from './catDrawDesk';
import * as drawPaws from './catDrawPaws';
import * as drawCustom from './catDrawCustom';

export const LOGICAL_W = 420;
export const LOGICAL_H = 440;
export type CatBreed = 'black' | 'ragdoll';
export {
  type KeyboardOrientation,
  type TailKeyMode,
};

export type CatHitZone = 'nose' | 'chin' | 'tail' | 'head' | 'body' | null;
export type PeekEdge = 'none' | 'left' | 'right';

interface KeyBubble {
  id: number;
  label: string;
  isSpace: boolean;
  x: number;
  targetX: number;
  y: number;
  targetY: number;
  rot: number;
  createdAt: number;
  lifetime: number;
}

interface KeyAnim {
  pressed: boolean;
  pressAmount: number;
  lastHitAt: number;
}

/**
 * 240Hz sub-stepped second-order damped harmonic spring.
 * Damping < 1 creates subtle organic weight & follow-through overshoot at any frame rate.
 */
class Spring {
  public x: number;
  public v = 0;
  public hz: number;
  public damping: number;

  constructor(initial = 0, hz = 2.4, damping = 0.72) {
    this.x = initial;
    this.hz = hz;
    this.damping = damping;
  }

  public step(target: number, dt: number): number {
    const w = 2 * Math.PI * this.hz;
    const n = Math.max(1, Math.ceil(dt * 240));
    const h = dt / n;
    for (let i = 0; i < n; i++) {
      this.v += (w * w * (target - this.x) - 2 * this.damping * w * this.v) * h;
      this.x += this.v * h;
    }
    return this.x;
  }

  public kick(dv: number): void {
    this.v += dv;
  }

  public set(val: number): void {
    this.x = val;
    this.v = 0;
  }
}

interface CatFxParticle {
  kind: 'bang' | 'dust' | 'z' | 'heart' | 'sparkle' | 'sneeze';
  x: number;
  y: number;
  vx: number;
  vy: number;
  size: number;
  createdAt: number;
  lifetime: number;
}

interface IdleFidget {
  kind: 'tilt' | 'ear' | 'slowBlink' | 'look' | 'tail' | 'doze' | 'yawn' | 'stretch' | 'groom' | 'knead' | 'butterfly' | 'pushKeyboard';
  t0: number;
  dur: number;
  side: -1 | 1;
}

// The desktop's small idle acts in turn, so each one gets seen (never yawn or doze: those keep their own time).
const SMALL_ACTS: readonly IdleFidget['kind'][] = ['tilt', 'ear', 'groom', 'look', 'stretch', 'tail', 'slowBlink', 'knead'];

type RenderPacingTier = 'action' | 'ambient' | 'idle' | 'sleep';

const ACTION_RENDER_AFTER_MS = 2200;
const AMBIENT_RENDER_AFTER_MS = 1800;
const AMBIENT_FRAME_MS = 44;      // ~22.7 FPS (matches 33-45ms global cursor/mouse cadence)
const IDLE_FRAME_MS = 66;         // ~15.2 FPS (calm awake breathing & gentle tail sway)
const DEEP_SLEEP_FRAME_MS = 100;  // ~10.0 FPS (deep sleep loaf & slow floating Zzz)
// A calm cat (idle or asleep, no Zzz on screen) draws one still frame, then waits for the next
// scheduled change (blink, fidget, yawn, doze, falling asleep, Zzz puff). Safety cap on the wait.
const STILL_MAX_WAIT_MS = 10_000;
// One Zzz (2.4 s lifetime) at a time, so a sleeping cat is still between puffs.
const ZZZ_PUFF_EVERY_MS = 6000;
const KEYBOARD_HIT_HALF_WIDTH_RATIO = 0.54;
const KEYBOARD_HIT_HALF_HEIGHT_RATIO = 0.56;
// A tail pat is a one-shot gesture (lift 24px, then slap down). Replaying it for every keystroke of a typing
// burst makes the tip buzz at the keystroke rate (~18 reversals/s), so only the first key of a burst lifts off.
const TAIL_PAT_WINDUP_GAP_MS = 260;
// drawTail() blends between a near swan-neck arch and a far hip sweep over ~173px of tip travel; blending it
// per keystroke flips the whole tail silhouette, so the blend factor is smoothed instead.
const TAIL_CROSS_BLEND_RATE = 9;

// K36 keyboard push in logical px, same beats as sceneSteppers.keyboard in cat3d/catModel3d.js: nudges to the right
// (away from the mouse) with stares at the viewer between them, then a harder push slides it off the desk edge.
const KB2_LOOK_MS = 1500;      // look down at the keyboard
const KB2_STARE_MS = 1500;     // then at the viewer, before the first nudge
const KB2_LAND_MS = 350;       // the paw hovers over the keys and lands, before each nudge
const KB2_SLIDE_MS = 1000;     // one nudge
const KB2_LIFT_MS = 400;       // the paw lifts off after a nudge
const KB2_PUSH_MS = 700;       // the last, harder push
const KB2_NUDGE = 16;          // travel per nudge
const KB2_PUSH = 24;           // travel during the last push, which leaves it sliding at 2 * KB2_PUSH / KB2_PUSH_MS
const KB2_FRICTION = 30;       // slide deceleration after the push, px/s²
const KB2_CREEP = 40;          // friction stops slowing it here, so it always reaches the edge, px/s
const KB2_TIP_IN = 10;         // desk edge at logicalW - KB2_TIP_IN: it tips once its middle passes the edge
const KB2_TIP_ACCEL = 6;       // rad/s² while it rolls over the edge
const KB2_TIP_FREE = 0.5;      // tilt (rad) at which it leaves the edge and falls
const KB2_GRAVITY = 900;       // px/s²
const KB2_GONE_MARGIN = 12;    // its shadow and desk tilt reach this far past the rectangle it falls as
const KB2_PEER_MS = 2000;      // look down where it fell
const KB2_PEER_CROUCH = 0.3;
const KB2_BACK_MS = 1200;      // stare back at the viewer with one blink, then nothing until the scene ends
const KB2_REACH = 120;         // the paw follows the keyboard no further than this right of the cat's middle
const KB2_LAND_DX = 0.2;       // the paw lands this fraction of the keyboard's width right of its middle
const KB2_HOVER = 14;          // paw height over the keys while landing and lifting
const KB2_PAW_RATE = 30;       // paw follow rate while sliding; 16 while landing, 10 while lifting (as in 3D)
// K36 2D butterfly (times as the 3D BF_* ones)
const BF2_UNIT = 80;           // logical px per flight unit of butterfly3d.js
const BF2_OUT = 20;            // it enters and leaves this far past the frame edge
const BF2_BOX_X = 150;         // wander box half width around the head (and BF2_EDGE_IN inside the frame)
const BF2_EDGE_IN = 25;
const BF2_BOX_UP = 110;        // wander box top above the head centre
const BF2_BOX_DOWN = 60;       // wander box bottom below the head centre
const BF2_SWAT_MIN_MS = 2500;  // gap before the next swat
const BF2_SWAT_MAX_MS = 4500;
const BF2_CROUCH_MS = 400;     // crouch before each swat
const BF2_CROUCH = 0.55;
const BF2_SWAT_MS = 350;       // the paw goes for it
const BF2_SWAT_RATE = 26;      // paw follow rate during a swat
const BF2_IN_REACH = 24;       // a swat starts only with the butterfly this close to the paw's reach (3D 0.3 units)
const BF2_DODGE_NEAR = 28;     // the paw this close makes it dodge, so every swat misses
const BF2_REACH_X = 110;       // the paw's reach: x this far either side of the cat's middle,
const BF2_REACH_UP = 70;       // y from this far above the head centre
const BF2_REACH_DOWN = 90;     // to this far below it
const BF2_LAND_FROM = 0.4;     // it lands once, starting between these fractions of the scene
const BF2_LAND_TO = 0.6;
const BF2_PERCH_MIN_MS = 2000; // perched this long, timed from touchdown
const BF2_PERCH_MAX_MS = 3000;
const BF2_LEAVE_MS = 3000;     // it leaves this long before the scene ends
const BF2_EXIT_LOOK_MS = 1000; // the cat keeps looking where it left
const BF2_SPAN = 30;           // wingspan, px

export class KuroCatEngine {
  canvas: HTMLCanvasElement;
  private ctx: CanvasRenderingContext2D;
  private rafId: number | null = null;
  private idleFrameTimer: number | null = null;
  private pacingTier: RenderPacingTier = 'action';
  private directRafPrevMs = 0;
  private lastRenderMs = 0;
  private lastRenderPerfMs = 0;
  private vsyncMs = 16.67;
  private vsyncSamples = 0;
  private highRefreshHits = 0;
  private gameActive = false;
  kbCacheCanvas: HTMLCanvasElement | null = null;
  kbCacheKey = '';
  private lastActionAt = 0;
  /** Set by computePacingTier: the action tier is due only to pointer travel. */
  private actionFromPointerOnly = false;
  private lastAmbientAt = 0;
  private lastTime = 0;
  elapsed = 0;

  public showKeyBubbles = true;
  public privacyMode = false;
  public catBreed: CatBreed = 'black';
  public customSkin: ResolvedSkin | null = null;
  /** Skin opted into the reference-clip motion (motionStyle 'lively'). */
  get liveMotion(): boolean {
    return this.customSkin?.motionStyle === 'lively';
  }
  whiteKeyboard = false;
  readonly pad = new Trackpad();
  readonly padWidth = 80;
  get padDepth(): number {
    const layout = getKeyboardLayout(this.keyboardLayout);
    const unitWidth = this.kbWidth / layout.totalUnits;
    const unitDepth = this.kbHeight / layout.totalRows;
    return (this.padWidth * PAD_DEPTH_RATIO * unitDepth) / unitWidth;
  }
  deskWidthScale(y: number): number {
    return 0.995 + (0.08 * y) / this.kbHeight;
  }
  private get padCenterX(): number {
    return -(this.kbWidth + this.padWidth) / 2 - 7;
  }
  get padCenterY(): number {
    return padCenterDepth(this.kbHeight, this.padDepth);
  }
  get padShear(): number {
    return (this.padCenterX * 0.08) / this.kbHeight;
  }
  get padTravel(): number {
    return this.pad.pressed || this.mouseLeftDown || this.mouseRightDown ? 0.8 : 0;
  }
  public setTrackpad(enabled: boolean): void {
    if (this.pad.enabled === enabled) return;
    this.pad.setEnabled(enabled);
    this.syncLayoutPositions();
    this.wakeAction();
  }
  public onTrackpad(points: readonly PadPoint[]): void {
    if (!this.pad.enabled) return;
    const now = performance.now();
    this.pad.setContacts(points, now);
    if (points.length) {
      this.wakeCat(now, 'abrupt', false);
      this.lastMouseMoveAt = now;
      this.leftPaw.mode = 'mouse';
      this.leftPaw.lastActiveAt = now;
    }
    this.wakeAction();
  }
  padOffset(point = this.pad.target) {
    const p = padPosition(
      point,
      this.keyboardOrientation === 'cat',
      this.padWidth * PAD_USABLE,
      this.padDepth * PAD_USABLE,
    );
    return {
      x: p.x * this.deskWidthScale(this.padCenterY + p.y) + this.padShear * p.y,
      y: p.y + this.padTravel,
    };
  }
  padWorldPoint(point = this.pad.target) {
    const p = this.padOffset(point);
    const c = Math.cos(this.kbTiltRad);
    const s = Math.sin(this.kbTiltRad);
    return {
      x: this.mouseBaseX + p.x * c - p.y * s,
      y: this.mouseBaseY + this.deskHopY + p.x * s + p.y * c,
    };
  }
  public keyboardLayout: KeyboardLayoutId = '65';
  public keyboardOrientation: KeyboardOrientation = 'cat';
  public tailKeyMode: TailKeyMode = 'smart';
  private renderScale = 1.0;
  chromaKeyBg: string | null = null;
  private embedded = false;
  private readonly nameTag2d = new CatNameTag2D();
  catTail = {
    heldVks: new Set<number>(),
    targetX: 320,
    targetY: 345,
    tipX: 320,
    tipY: 250,
    reach: 0,
    hover: 0,
    tapAt: -10000,
    patAt: -10000,
    releaseAt: -10000,
    impactSquash: 0,
    active: false,
  };
  tailCrossLeft = 0;
  privacyClose = 0;
  privacyTypingAt = -10000;
  private lastMouseNX = 0.5;
  private hasGlobalScreenCursor = false;
  private eyeGazeMode: 'screen' | 'window' = 'screen';
  private lastDt = 1 / 60;

  public syncPrivacyLabel(): void {
    if (this.privacyMode || this.privacyClose > 0.01) {
      this.wakeAction();
    }
  }

  public setPrivacyMode(active: boolean): void {
    this.wakeAction();
    this.privacyMode = active;
    if (active) {
      // K36: no scene in privacy, and a keyboard pushed away comes back (privacy typing never calls wakeCat)
      this.endScene(true);
      this.dizzyUntil = -10000;
      this.dizzyAmount = 0;
      this.tailYowlStartAt = -10000;
      this.tailYowlAmount = 0;
      this.tailYowlWidth = 1;
      this.scruffShake.reset();
      this.heldKeys.clear();
      this.catTail.heldVks.clear();
      this.catTailHeldAt.clear();
      this.catTail.active = false;
      this.bubbles.length = 0;
      for (const anim of this.keyAnims.values()) {
        anim.pressed = false;
        anim.pressAmount = 0;
      }
    }
  }

  public onPrivacyTyping(): void {
    this.privacyTypingAt = performance.now();
    this.wakeAction(this.privacyTypingAt);
    const peekCalm = 1 - Math.max(0, Math.min(1, this.peekAmount));
    if (peekCalm > 0.2) {
      this.squashSpring.kick(0.65 * peekCalm);
    }
  }

  public setRenderScale(scale: number): void {
    this.renderScale = Math.max(0.2, Math.min(1.5, scale));
    this.wakeAction();
  }

  public setChromaKeyBg(hex: string | null): void {
    const next = typeof hex === 'string' && hex.trim() ? hex.trim() : null;
    if (this.chromaKeyBg === next) return;
    this.chromaKeyBg = next;
    this.kbCacheKey = '';
    this.wakeAction();
  }

  public getLogicalSize(): { w: number; h: number } {
    return { w: this.logicalW, h: this.logicalH };
  }

  public setTailKeyConfig(mode: TailKeyMode): void {
    this.tailKeyMode = mode === 'off' ? 'off' : 'smart';
    if (this.tailKeyMode === 'off') {
      this.catTail.active = false;
      this.catTail.heldVks.clear();
      this.catTailHeldAt.clear();
    }
    this.wakeAction();
  }

  private getTailTargetPoint(spec: KeySpec): Vec2 {
    if (spec.id === 'space') {
      const isCatFacing = this.keyboardOrientation === 'cat';
      const spaceU = isCatFacing
        ? spec.uStart + spec.uWidth * 0.24
        : spec.uStart + spec.uWidth * 0.76;
      const rY = spec.rowY ?? spec.row;
      return this.clampToKeyboardSurface(this.projectKeyboardPoint(spaceU, rY + 0.50));
    }
    return this.clampToKeyboardSurface(this.getKeyWorldCenter(spec));
  }

  getViewportTransform(): { offsetX: number; offsetY: number; uniformScale: number } {
    const cw = this.canvas.width;
    const ch = this.canvas.height;
    if (this.embedded) {
      const baseFit = Math.min((cw * 0.86) / this.logicalW, (ch * 0.86) / this.logicalH);
      const effectiveMul =
        this.renderScale <= 1.0 ? this.renderScale : 1.0 + (this.renderScale - 1.0) * 0.30;
      const uniformScale = baseFit * effectiveMul;
      const drawW = this.logicalW * uniformScale;
      const drawH = this.logicalH * uniformScale;
      return {
        offsetX: (cw - drawW) * 0.5,
        offsetY: (ch - drawH) * 0.52,
        uniformScale,
      };
    }
    const parent = this.canvas.parentElement;
    const stageCssW = Math.max(
      1,
      parent?.clientWidth || this.canvas.clientWidth || window.innerWidth,
    );
    return computeDesktop2DViewportTransform({
      canvasWidth: cw,
      canvasHeight: ch,
      stageCssWidth: stageCssW,
      logicalWidth: this.logicalW,
      logicalHeight: this.logicalH,
      renderScale: this.renderScale,
    });
  }

  public hitTestKeyAtClientPoint(clientX: number, clientY: number): KeySpec | null {
    if (this.privacyMode || this.gamepadActive || this.peekAmount > 0.35 || this.isDragging) {
      return null;
    }
    const rect = this.canvas.getBoundingClientRect();
    if (rect.width < 2 || rect.height < 2) return null;
    const scaleX = this.canvas.width / rect.width;
    const scaleY = this.canvas.height / rect.height;
    const canvasX = (clientX - rect.left) * scaleX;
    const canvasY = (clientY - rect.top) * scaleY;
    const { offsetX, offsetY, uniformScale } = this.getViewportTransform();
    if (uniformScale <= 0.001) return null;

    const lx = (canvasX - offsetX) / uniformScale;
    const ly = (canvasY - offsetY) / uniformScale;

    const dx = lx - this.kbCenterX;
    const dy = ly - (this.kbCenterY + this.kbBounce * 1.1 + this.deskHopY);
    const cos = Math.cos(-this.kbTiltRad);
    const sin = Math.sin(-this.kbTiltRad);
    const kx = dx * cos - dy * sin;
    const ky = dx * sin + dy * cos;

    const padX = 7;
    const padY = 6;
    const innerW = this.kbWidth - padX * 2;
    const innerH = this.kbHeight - padY * 2;
    if (
      Math.abs(kx) > this.kbWidth * KEYBOARD_HIT_HALF_WIDTH_RATIO ||
      Math.abs(ky) > this.kbHeight * KEYBOARD_HIT_HALF_HEIGHT_RATIO
    ) {
      return null;
    }

    const layout = getKeyboardLayout(this.keyboardLayout);
    const isCatFacing = this.keyboardOrientation === 'cat';
    const isCompactWide = this.keyboardLayout === '108' || this.keyboardLayout === '98';
    const rowH = innerH / layout.totalRows;
    const unitW = innerW / layout.totalUnits;
    const gap = isCompactWide ? 0.85 : 0.9;
    const hitPad = 0.75;

    for (const key of layout.keys) {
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
      const y = -innerH / 2 + screenRowTop * rowH + gap * 0.5;
      const h = rSpan * rowH - gap - 0.8;

      if (
        kx >= x - hitPad &&
        kx <= x + w + hitPad &&
        ky >= y - hitPad &&
        ky <= y + h + hitPad
      ) {
        return key;
      }
    }
    return null;
  }

  public clientToLogical(clientX: number, clientY: number): Vec2 | null {
    const rect = this.canvas.getBoundingClientRect();
    if (rect.width < 2 || rect.height < 2) return null;
    const scaleX = this.canvas.width / rect.width;
    const scaleY = this.canvas.height / rect.height;
    const canvasX = (clientX - rect.left) * scaleX;
    const canvasY = (clientY - rect.top) * scaleY;
    const { offsetX, offsetY, uniformScale } = this.getViewportTransform();
    if (uniformScale <= 0.001) return null;
    const rawX = (canvasX - offsetX) / uniformScale;
    const rawY = (canvasY - offsetY) / uniformScale;
    if (this.peekAmount > 0.01) {
      // Inverse of peek render transform: translate(pivot+tx, pivot+ty) * rotate(rot) * translate(-pivot)
      const { tx, ty, rot, pivotX, pivotY } = this.peekTransform;
      const dx = rawX - (pivotX + tx);
      const dy = rawY - (pivotY + ty);
      const cos = Math.cos(-rot);
      const sin = Math.sin(-rot);
      return {
        x: pivotX + dx * cos - dy * sin,
        y: pivotY + dx * sin + dy * cos,
      };
    }
    return { x: rawX, y: rawY };
  }

  public setPeekEdge(edge: PeekEdge): void {
    const next: PeekEdge = edge === 'left' || edge === 'right' ? edge : 'none';
    const hadPreview = this.peekPreviewEdge !== 'none';
    this.peekPreviewEdge = 'none';
    if (next !== this.peekEdge) {
      this.peekEdge = next;
      if (next !== 'none') {
        this.peekVisualEdge = next;
        this.isCross = false;
        this.annoy = 0;
        this.idleAct = null;
        this.asleep = false;
        this.peekSpring.kick(1.4);
      } else {
        this.squashSpring.kick(2.6);
        catAudio.playSoftLand();
      }
      this.wakeAction();
    } else if (hadPreview) {
      this.wakeAction();
    }
  }

  /** Live drag preview: cat preemptively tucks desk & peeks its head while still dragged at a screen edge (Option 2, no neon bar!). */
  public setPeekPreview(edge: PeekEdge): void {
    const next: PeekEdge = edge === 'left' || edge === 'right' ? edge : 'none';
    if (next !== this.peekPreviewEdge) {
      this.peekPreviewEdge = next;
      if (next !== 'none') {
        this.peekVisualEdge = next;
        this.earPerkSpring.kick(1.6);
      }
      this.wakeAction();
    }
  }

  public getPeekEdge(): PeekEdge {
    return this.peekEdge;
  }

  private computePeekTransform2D(): { tx: number; ty: number; rot: number; pivotX: number; pivotY: number } {
    const p = Math.max(0, Math.min(1, this.peekAmount));
    const headY = this.catTopY + 0.24 * this.catHeight;
    const pivotX = this.catCenterX;
    const pivotY = headY;
    if (p <= 0.001) {
      return { tx: 0, ty: 0, rot: 0, pivotX, pivotY };
    }
    const { offsetX, offsetY, uniformScale } = this.getViewportTransform();
    const s = Math.max(0.001, uniformScale);
    const leftEdge = -offsetX / s;
    const rightEdge = (this.canvas.width - offsetX) / s;
    const topEdge = -offsetY / s;
    const bottomEdge = (this.canvas.height - offsetY) / s;
    const midY = (topEdge + bottomEdge) * 0.5;
    const extraPop = this.peekHover * 14;
    const edgeInset = 44;
    const tiltRad = 1.28;

    let goalTx = 0;
    let goalTy = 0;
    let goalRot = 0;
    if (this.peekVisualEdge === 'left') {
      // Sideways wall-peek from the left edge: torso tucks cleanly off-edge, ONLY head, BOTH ears/hood & gripping paws/hands show!
      goalTx = leftEdge + edgeInset + extraPop - pivotX;
      goalTy = midY - pivotY;
      goalRot = tiltRad;
    } else {
      // Mirrored sideways wall-peek from the right edge!
      goalTx = rightEdge - edgeInset - extraPop - pivotX;
      goalTy = midY - pivotY;
      goalRot = -tiltRad;
    }
    return {
      tx: goalTx * p,
      ty: goalTy * p,
      rot: goalRot * p,
      pivotX,
      pivotY,
    };
  }

  /** Transform a cat-local logical point into visible viewport CSS pixels (accounts for peek edge transform). */
  public logicalToCssPoint(lx: number, ly: number): { x: number; y: number } | null {
    const rect = this.canvas.getBoundingClientRect();
    if (rect.width < 2 || rect.height < 2) return null;
    let vx = lx;
    let vy = ly;
    if (this.peekAmount > 0.01) {
      const { tx, ty, rot, pivotX, pivotY } = this.peekTransform;
      const dx = lx - pivotX;
      const dy = ly - pivotY;
      const cos = Math.cos(rot);
      const sin = Math.sin(rot);
      vx = pivotX + tx + dx * cos - dy * sin;
      vy = pivotY + ty + dx * sin + dy * cos;
    }
    const { offsetX, offsetY, uniformScale } = this.getViewportTransform();
    const cx = offsetX + vx * uniformScale;
    const cy = offsetY + vy * uniformScale;
    return {
      x: (cx / Math.max(1, this.canvas.width)) * rect.width,
      y: (cy / Math.max(1, this.canvas.height)) * rect.height,
    };
  }

  public getCatHitZonesLogical(): {
    nose: { x: number; y: number; rx: number; ry: number };
    chin: { x: number; y: number; rx: number; ry: number };
    head: { x: number; y: number; rx: number; ry: number };
    body: { x: number; y: number; rx: number; ry: number };
    tailPts: Vec2[];
  } {
    const breath = Math.sin(this.breathPhase) * (1.0 + this.sleepAmount * 0.65);
    const headPt = this.spinePoint(0.24, breath);
    const wShift = this.faceTurnX * 0.72;
    const cos = Math.cos(this.headTilt);
    const sin = Math.sin(this.headTilt);
    const rotHead = (lx: number, ly: number): Vec2 => ({
      x: headPt.x + lx * cos - ly * sin,
      y: headPt.y + lx * sin + ly * cos,
    });
    const noseC = rotHead(wShift, 11);
    const chinC = rotHead(wShift * 0.75, 41);
    const headC = rotHead(0, -14);
    const torsoC = this.spinePoint(0.72, breath);
    return {
      nose: { x: noseC.x, y: noseC.y, rx: 34, ry: 28 },
      chin: { x: chinC.x, y: chinC.y, rx: 35, ry: 19 },
      head: { x: headC.x, y: headC.y, rx: 58, ry: 38 },
      body: { x: torsoC.x, y: torsoC.y, rx: 68, ry: 56 },
      tailPts: this.liveTailCurvePts,
    };
  }

  public hitTestCatZoneLogical(lx: number, ly: number): CatHitZone {
    const z = this.getCatHitZonesLogical();
    const inEllipse = (c: { x: number; y: number; rx: number; ry: number }) => {
      const dx = (lx - c.x) / c.rx;
      const dy = (ly - c.y) / c.ry;
      return dx * dx + dy * dy <= 1.0;
    };
    if (inEllipse(z.nose)) return 'nose';
    if (this.peekAmount < 0.55 && z.tailPts.length > 0) {
      const hitPts = (pts: readonly Vec2[], rad: number) => {
        for (let i = 0; i < pts.length; i++) {
          const pt = pts[i];
          if (Math.hypot(lx - pt.x, ly - pt.y) <= rad) return true;
          if (i > 0) {
            const prev = pts[i - 1];
            const dx = pt.x - prev.x;
            const dy = pt.y - prev.y;
            const lenSq = dx * dx + dy * dy;
            const proj = lenSq > 1e-4 ? Math.max(0, Math.min(1, ((lx - prev.x) * dx + (ly - prev.y) * dy) / lenSq)) : 0;
            if (Math.hypot(lx - (prev.x + dx * proj), ly - (prev.y + dy * proj)) <= rad) return true;
          }
        }
        return false;
      };
      if (
        hitPts(z.tailPts, 36) ||
        (this.tailLastPokePts.length > 0 && performance.now() - this.tailLastPokeAt < 3000 && hitPts(this.tailLastPokePts, 42))
      ) {
        return 'tail';
      }
    }
    if (inEllipse(z.chin)) return 'chin';
    if (inEllipse(z.head)) return 'head';
    if (inEllipse(z.body)) return 'body';
    return null;
  }

  public hitTestCatZoneAtClientPoint(clientX: number, clientY: number): CatHitZone {
    const pt = this.clientToLogical(clientX, clientY);
    if (!pt) return null;
    return this.hitTestCatZoneLogical(pt.x, pt.y);
  }

  public setNameTag(config: Partial<CatNameTagConfig>): void {
    this.nameTag2d.setConfig(config);
    this.wakeAction();
  }

  public getNameTagConfig(): Readonly<CatNameTagConfig> {
    return this.nameTag2d.getConfig();
  }

  public hitTestNameTagAtClientPoint(clientX: number, clientY: number): boolean {
    const pt = this.clientToLogical(clientX, clientY);
    if (!pt) return false;
    return this.nameTag2d.hitTestLogical(pt.x, pt.y);
  }

  public callCatByName(): void {
    if (this.privacyMode) return;
    const now = performance.now();
    this.wakeCat(now, 'gentle');
    this.squashSpring.kick(2.0);
    this.earTwitchLeft = 1;
    this.earTwitchRight = 0.85;
    this.curiousUntil = now + 2800;
    this.nameTag2d.triggerGlint();
    this.nameTag2d.kick(1.15);
    const head = this.spinePoint(0.20, 0);
    for (const s of [-1, 1] as const) {
      this.fxParticles.push({
        kind: 'heart',
        x: head.x + s * 42,
        y: head.y - 34,
        vx: s * 14,
        vy: -42,
        size: 13,
        createdAt: now,
        lifetime: 1050,
      });
      this.fxParticles.push({
        kind: 'sparkle',
        x: head.x - s * 54,
        y: head.y - 16,
        vx: -s * 8,
        vy: -24,
        size: 11,
        createdAt: now,
        lifetime: 780,
      });
    }
    this.wakeAction();
  }

  public onCatTapAtClientPoint(clientX: number, clientY: number): CatHitZone {
    const zone = this.hitTestCatZoneAtClientPoint(clientX, clientY);
    if (!zone || this.privacyMode) return zone;
    this.applyRemoteTap(zone);
    return zone;
  }

  public applyRemoteTap(zone: PetTapZone): void {
    if (!zone || this.privacyMode) return;
    if (zone === 'tail') {
      this.triggerTailPokeDemo();
    } else if (zone === 'nose' || zone === 'head' || zone === 'chin') {
      // Hover-rub handles petting/chin-scratch; direct click on face/head immediately triggers cross-eyed boop!
      this.triggerBoopDemo();
    } else if (zone === 'body') {
      this.wakeCat(performance.now(), 'gentle');
      this.squashSpring.kick(1.8);
      if (Math.random() < 0.5) this.earTwitchLeft = 1;
      else this.earTwitchRight = 1;
      this.wakeAction();
    }
  }

  public applyRemotePet(zone: 'head' | 'chin', _petX = 0): void {
    if (this.privacyMode) return;
    const now = performance.now();
    if (zone === 'chin') {
      this.chinScratchEnergy = Math.min(1.4, Math.max(this.chinScratchEnergy + 0.42, 0.92));
      this.nextHeartAt = Math.min(this.nextHeartAt, now + 140);
    } else {
      this.petEnergy = Math.min(1, Math.max(this.petEnergy + 0.34, 0.72));
      if (this.petEnergy > 0.55) {
        this.hadHeartyPet = true;
      }
    }
    this.wakeCat(now, 'gentle');
    this.wakeAt = -10000;
    this.isCross = false;
    this.annoy = 0;
    this.wakeAction(now);
  }

  public setDragging(dragging: boolean, velX = 0): void {
    const now = performance.now();
    const wasActive = this.isDragging || now < this.scruffDemoUntil;
    this.isDragging = Boolean(dragging);
    if (dragging) {
      this.scruffDemoUntil = -10000;
      this.wakeCat(now, 'gentle');
      this.wakeAt = -10000;
      this.isCross = false;
      this.annoy = 0;
      this.idleAct = null;
      this.curiousUntil = -10000;
      this.tailYowlStartAt = -10000;
      this.tailYowlAmount = 0;
      this.tailYowlWidth = 1;
      this.scruffDragVelX = Math.max(-2.8, Math.min(2.8, velX));
      if (!wasActive) {
        this.scruffShake.reset();
        this.scruffSpring.kick(2.6);
        this.scruffSwingSpring.kick((Math.random() < 0.5 ? -1 : 1) * 1.9);
      }
      this.wakeAction(now);
    } else {
      this.scruffDemoUntil = -10000;
      this.scruffDragVelX = 0;
      this.scruffShake.reset();
      if (wasActive && this.scruffAmount > 0.22) {
        this.onScruffLand(now);
      }
      this.wakeAction(now);
    }
  }

  public updateDragVelocity(velX: number, velY = 0): void {
    if (!this.isDragging) return;
    const clampedX = Math.max(-2.8, Math.min(2.8, velX));
    const clampedY = Math.max(-2.8, Math.min(2.8, velY));
    this.scruffDragVelX = this.scruffDragVelX * 0.40 + clampedX * 0.60;
    this.scruffSwingSpring.kick(-clampedX * 2.1);
    if (!this.privacyMode && this.scruffShake.record(clampedX, clampedY, performance.now())) {
      this.triggerDizzyDemo(3800);
    }
    this.wakeAction();
  }

  private onScruffLand(now: number): void {
    this.wakeAction(now);
    if (now < this.dizzyUntil) {
      this.dizzyUntil = Math.max(this.dizzyUntil, now + 2800);
    }
    this.squashSpring.kick(4.6);
    this.deskHopSpring.kick(-16);
    catAudio.playSoftLand();
    const basePt = this.spinePoint(1.0, 0);
    for (const s of [-1, 1] as const) {
      this.fxParticles.push({
        kind: 'dust',
        x: basePt.x + s * 44,
        y: basePt.y - 2,
        vx: s * 42,
        vy: -16 - Math.random() * 10,
        size: 6.2,
        createdAt: now,
        lifetime: 440,
      });
    }
  }

  public getStateSummary(): { mood: string; activeIdle: string | null; peekEdge: PeekEdge } {
    const now = performance.now();
    const previewActive = this.peekPreviewEdge !== 'none';
    const scruffActive = !previewActive && (this.isDragging || now < this.scruffDemoUntil || this.scruffAmount > 0.35);
    let mood = '平静待机 🐾';
    if (this.privacyMode) mood = '隐私防偷窥 🙈';
    else if (previewActive) {
      mood = this.peekVisualEdge === 'left' ? '松手贴左边偷看 👀' : '松手贴右边偷看 👀';
    } else if (this.dizzyAmount > 0.15) mood = '被晃晕啦 😵‍💫';
    else if (scruffActive) mood = '被拎起后颈皮 🫳';
    else if (this.peekAmount > 0.45) {
      mood = this.peekVisualEdge === 'left' ? '左侧贴边偷看 👀' : '右侧贴边偷看 👀';
    } else if (this.boopAmount > 0.15) mood = '戳鼻头斗鸡眼 🤧';
    else if (this.isCross) mood = '生气飞机耳 💢';
    else if (this.tailGlanceAmount > 0.25) mood = '被戳尾巴警惕 ⚡';
    else if (this.chinAmount > 0.25) mood = '挠下巴超享受 💛';
    else if (this.sleepAmount > 0.5) mood = '打瞌睡 Zzz';
    else if (this.idleAct?.kind === 'doze') mood = '点头钓鱼犯困 😵‍💫';
    else if (this.idleAct?.kind === 'yawn') mood = '打哈欠 🥱';
    else if (this.idleAct?.kind === 'stretch') mood = '伸大懒腰 🐱';
    else if (this.idleAct?.kind === 'groom') mood = '舔爪洗脸 🐾';
    else if (this.idleAct?.kind === 'knead') mood = '键盘踩奶 🍞';
    else if (this.idleAct?.kind === 'butterfly') mood = '扑蝴蝶 🦋';
    else if (this.idleAct?.kind === 'pushKeyboard') mood = '推键盘 ⌨️';
    else if (now < this.curiousUntil) mood = '好奇大圆瞳 ✨';
    else if (this.squintAmount > 0.35) mood = '摸头呼噜中 💛';
    return { mood, activeIdle: this.idleAct?.kind ?? null, peekEdge: this.peekEdge };
  }

  private shouldUseTailForKey(
    spec: KeySpec,
    onTailHalf: boolean,
    activelyMousing: boolean,
    now: number,
  ): boolean {
    let rightPawHolds = false;
    for (const h of this.heldKeys.values()) {
      if (h.side === 'right') rightPawHolds = true;
    }
    let keysLastSecond = 0;
    for (const at of this.recentKeyTimes) {
      if (now - at <= 1000) keysLastSecond += 1;
    }
    return tailTakesKey(this.tailKeyMode, {
      isSpace: spec.id === 'space',
      onTailHalf,
      pawKeysHeld: this.heldKeys.size, // tail presses never enter heldKeys
      tailPawBusy:
        rightPawHolds ||
        (this.rightPaw.mode === 'poke' && now - this.rightPaw.lastActiveAt < PAW_BUSY_MS),
      mousing: activelyMousing,
      keysLastSecond,
    });
  }

  private syncLayoutPositions(): void {
    if (this.keyboardLayout === '108') {
      this.logicalW = 540;
      this.logicalH = 456;
      this.catCenterX = 278;
      this.catTopY = 66;
      this.catBaseY = 292;
      this.kbCenterX = 290;
      this.kbCenterY = 356;
      this.kbWidth = 398;
      this.kbHeight = 96;
      this.kbTiltRad = (2.4 * Math.PI) / 180;
      this.mouseBaseX = 46;
      this.mouseBaseY = 342;
    } else if (this.keyboardLayout === '98') {
      this.logicalW = 480;
      this.logicalH = 450;
      this.catCenterX = 238;
      this.catTopY = 74;
      this.catBaseY = 300;
      this.kbCenterX = 254;
      this.kbCenterY = 355;
      this.kbWidth = 342;
      this.kbHeight = 96;
      this.kbTiltRad = (2.8 * Math.PI) / 180;
      this.mouseBaseX = 50;
      this.mouseBaseY = 338;
    } else {
      this.logicalW = 420;
      this.logicalH = 440;
      this.catCenterX = 196;
      this.catTopY = 82;
      this.catBaseY = 308;
      this.kbCenterX = 214;
      this.kbCenterY = 353;
      this.kbWidth = 266;
      this.kbHeight = this.keyboardLayout === 'macbook' ? 88 : 74;
      this.kbTiltRad = (3.4 * Math.PI) / 180;
      this.mouseBaseX = 54;
      this.mouseBaseY = 334;
    }
    if (!this.mouseVisible && !this.tabletActive) {
      this.kbCenterX = this.logicalW * 0.5;
      this.catCenterX = this.logicalW * 0.5 - 6;
    } else if (this.pad.enabled && !this.tabletActive) {
      this.kbCenterX += 24;
      const x = this.padCenterX * this.deskWidthScale(this.padCenterY);
      const y = this.padCenterY;
      const c = Math.cos(this.kbTiltRad);
      const s = Math.sin(this.kbTiltRad);
      this.mouseBaseX = this.kbCenterX + c * x - s * y;
      this.mouseBaseY = this.kbCenterY + s * x + c * y;
    }
    this.peekTransform = this.computePeekTransform2D();
  }

  private resolveAppearance(
    breedId: string,
    skin?: CatSkinConfig | null,
  ): { breed: CatBreed; customSkin: ResolvedSkin | null; species: 'cat' | 'other' } {
    if ((breedId === 'black' || breedId === 'ragdoll') && (!skin || skin.builtin)) {
      return { breed: breedId, customSkin: null, species: 'cat' };
    }
    if (skin) {
      const resolved = resolveCustomSkin(skin);
      return { breed: 'black', customSkin: resolved, species: 'cat' };
    }
    return { breed: 'black', customSkin: null, species: 'cat' };
  }

  public setCatAppearance(breedId: string, skin?: CatSkinConfig | null): void {
    const resolved = this.resolveAppearance(breedId, skin);
    this.catBreed = resolved.breed;
    this.customSkin = resolved.customSkin;
    this.syncLayoutPositions();
    this.wakeAction();
  }

  public setHeadphones(active: boolean): void {
    const next = Boolean(active);
    if (next !== this.headphonesOn) {
      this.headphonesOn = next;
      if (next) {
        this.headsetSpring.v += 2.2;
      }
      this.wakeAction();
    }
  }

  public setTabletActive(active: boolean): void {
    const next = Boolean(active);
    if (next !== this.tabletActive) {
      this.tabletActive = next;
      if (!next) {
        this.tabletStrokes.length = 0;
        this.tabletWasDrawing = false;
      }
      this.wakeAction();
    }
  }

  public setMouseVisible(visible: boolean): void {
    const next = Boolean(visible);
    if (this.mouseVisible === next) return;
    this.mouseVisible = next;
    if (!next) {
      this.mouseLeftDown = false;
      this.mouseRightDown = false;
      this.mouseMiddleDown = false;
      this.mouseLeftPress = 0;
      this.mouseRightPress = 0;
      this.mouseMiddlePress = 0;
      this.mouseScrollFlash = 0;
      this.lastMouseMoveAt = -10000;
      this.lastMouseClickAt = -10000;
      this.mouseBadges.length = 0;
      if (this.leftPaw.mode === 'mouse') {
        this.leftPaw.mode = 'idle';
      }
    }
    this.syncLayoutPositions();
    this.wakeAction();
  }

  public setGamepadActive(active: boolean): void {
    const next = Boolean(active);
    if (next !== this.gamepadActive) {
      this.gamepadActive = next;
      if (!next) {
        this.gpTarget = { lx: 0, ly: 0, rx: 0, ry: 0, lt: 0, rt: 0, buttons: 0 };
        this.gpInputLive = false;
        this.gpLastButtons = 0;
        this.gpLastLtActive = false;
        this.gpLastRtActive = false;
        this.gpBounce = 0;
        this.gpTapL = 0;
        this.gpTapR = 0;
        this.gpTailWasActive = false;
        if (this.catTail.heldVks.size === 0) {
          this.catTail.active = false;
        }
      } else {
        this.squashSpring.kick(1.2);
      }
      this.wakeAction();
    }
  }

  public onGamepadState(state: GamepadInputState): void {
    const lx = Math.max(-1, Math.min(1, Number(state.lx) || 0));
    const ly = Math.max(-1, Math.min(1, Number(state.ly) || 0));
    const rx = Math.max(-1, Math.min(1, Number(state.rx) || 0));
    const ry = Math.max(-1, Math.min(1, Number(state.ry) || 0));
    const lt = Math.max(0, Math.min(1, Number(state.lt) || 0));
    const rt = Math.max(0, Math.min(1, Number(state.rt) || 0));
    const buttons = (Number(state.buttons) || 0) & 0xffff;
    this.gpTarget = { active: state.active, lx, ly, rx, ry, lt, rt, buttons };

    const hasInput =
      buttons !== 0 ||
      Math.abs(lx) >= 0.04 ||
      Math.abs(ly) >= 0.04 ||
      Math.abs(rx) >= 0.04 ||
      Math.abs(ry) >= 0.04 ||
      lt >= 0.04 ||
      rt >= 0.04;
    this.gpInputLive = hasInput;
    const newlyPressed = buttons & ~this.gpLastButtons;
    const ltNow = lt > 0.18;
    const rtNow = rt > 0.18;
    const ltNew = ltNow && !this.gpLastLtActive;
    const rtNew = rtNow && !this.gpLastRtActive;
    this.gpLastButtons = buttons;
    this.gpLastLtActive = ltNow;
    this.gpLastRtActive = rtNow;
    if ((newlyPressed & (GAMEPAD_BTN.A | GAMEPAD_BTN.B | GAMEPAD_BTN.X | GAMEPAD_BTN.Y | GAMEPAD_BTN.RB)) !== 0 || rtNew) {
      this.gpTapL = 1;
      this.gpBounce = Math.min(1, this.gpBounce + 0.55);
      this.leftPaw.impactSquash = Math.max(this.leftPaw.impactSquash, 0.72);
    }
    if ((newlyPressed & (GAMEPAD_BTN.UP | GAMEPAD_BTN.DOWN | GAMEPAD_BTN.LEFT | GAMEPAD_BTN.RIGHT | GAMEPAD_BTN.LB)) !== 0 || ltNew) {
      this.gpTapR = 1;
      this.gpBounce = Math.min(1, this.gpBounce + 0.55);
      this.rightPaw.impactSquash = Math.max(this.rightPaw.impactSquash, 0.72);
    }
    if (hasInput) {
      const now = performance.now();
      this.gpLastInputAt = now;
      this.wakeCat(now, 'gentle');
      if (newlyPressed !== 0 || ltNew || rtNew) {
        this.squashSpring.kick(0.75);
      }
      this.wakeAction(now);
    }
  }

  public setKeyboardConfig(layout: KeyboardLayoutId, orientation: KeyboardOrientation, white = false): void {
    this.whiteKeyboard = white && layout === 'macbook';
    const nextLayout: KeyboardLayoutId = normalizeKeyboardLayout(layout);
    const nextOrientation: KeyboardOrientation = orientation === 'viewer' ? 'viewer' : 'cat';
    const layoutChanged = this.keyboardLayout !== nextLayout;
    this.keyboardLayout = nextLayout;
    this.keyboardOrientation = nextOrientation;

    this.syncLayoutPositions();

    if (layoutChanged) {
      for (const anim of this.keyAnims.values()) {
        anim.pressed = false;
        anim.pressAmount = 0;
      }
      this.heldKeys.clear();
      this.catTail.heldVks.clear();
      this.catTailHeldAt.clear();
      this.leftPaw.pos = { x: this.catCenterX - 18, y: this.catBaseY };
      this.leftPaw.target = { x: this.catCenterX - 18, y: this.catBaseY };
      this.rightPaw.pos = { x: this.catCenterX + 18, y: this.catBaseY };
      this.rightPaw.target = { x: this.catCenterX + 18, y: this.catBaseY };
    }
    this.wakeAction();
  }

  // Dynamic logical proportions (65% compact = 420x440; 108-key full-size = 540x456)
  logicalW = 420;
  private logicalH = 440;
  catCenterX = 196;
  private catTopY = 82;
  private catBaseY = 308;
  readonly catHeight = 226;

  // Mechanical keyboard deck below the sitting cat
  kbCenterX = 214;
  kbCenterY = 353;
  kbWidth = 266;
  kbHeight = 74;
  kbTiltRad = (3.4 * Math.PI) / 180;
  // K36 push: offset and tilt (about its bottom-right corner) from home; kbAway once it fell out of the frame
  kbSceneX = 0;
  kbSceneY = 0;
  kbSceneTilt = 0;
  kbAway = false;

  // True-scale white oval mouse / optional drawing tablet to the left of keyboard + optional 2D Pro Gamepad
  private mouseVisible = true;
  private tabletActive = false;
  gamepadActive = false;
  gpTarget: GamepadInputState = { lx: 0, ly: 0, rx: 0, ry: 0, lt: 0, rt: 0, buttons: 0 };
  gpSmLx = 0;
  gpSmLy = 0;
  gpSmRx = 0;
  gpSmRy = 0;
  gpSmLt = 0;
  gpSmRt = 0;
  gpBtnAnim = new Float32Array(12);
  private gpLastButtons = 0;
  private gpLastLtActive = false;
  private gpLastRtActive = false;
  private gpLastInputAt = -10000;
  private gpInputLive = false;
  gpBounce = 0;
  gpTapL = 0;
  gpTapR = 0;
  private gpTailWasActive = false;
  private gpTailLastTargetKey = '';
  gpClock = 0;
  tabletPenX = 0;
  tabletPenY = 0;
  private tabletTargetPenX = 0;
  private tabletTargetPenY = 0;
  tabletStrokes: Array<{ u: number; v: number; at: number; breakLine: boolean }> = [];
  private tabletWasDrawing = false;
  mouseBaseX = 54;
  mouseBaseY = 334;
  mouseOffsetX = 0;
  mouseOffsetY = 0;
  private mouseTargetOffsetX = 0;
  private mouseTargetOffsetY = 0;
  mouseLeftDown = false;
  mouseRightDown = false;
  private mouseMiddleDown = false;
  private mouseDownAt: Record<'left' | 'right' | 'middle', number> = {
    left: 0,
    right: 0,
    middle: 0,
  };
  mouseLeftPress = 0;
  mouseRightPress = 0;
  mouseMiddlePress = 0;
  private lastMouseClickAt = -10000;
  mouseScrollFlash = 0;
  private lastMouseMoveAt = -10000;
  private lastMouseNY = 0.5;
  private lastCursorEyeAt = -10000;
  mouseBadges: Array<{
    id: number;
    label: string;
    color: string;
    x: number;
    y: number;
    createdAt: number;
    lifetime: number;
  }> = [];

  // Cursor & 100% live eye tracking + 2.5D head turn
  private cursorRelX = 0.5;
  private cursorRelY = 0.5;
  private hasPointerPosition = false;
  private cursorOverCat = false;
  eyeLookX = 0;
  eyeLookY = 0;
  faceTurnX = 0;

  // Staggered 240Hz spring hierarchy: eyes fastest (9.5Hz near-critically damped -> liquid silky!) -> ears (5.2Hz) -> head (2.6Hz) -> spine (1.9Hz)
  private eyeXSpring = new Spring(0, 9.5, 0.96);
  private eyeYSpring = new Spring(0, 9.5, 0.96);
  earPerkSpring = new Spring(0, 5.2, 0.36);
  private headTiltSpring = new Spring(0, 2.6, 0.62);
  private faceTurnSpring = new Spring(0, 2.9, 0.74);
  private spineLeanSpring = new Spring(0, 1.9, 0.72);
  private hunchSpring = new Spring(0, 2.0, 0.68);
  private squashSpring = new Spring(0, 2.6, 0.54);
  private curiousSpring = new Spring(0, 3.8, 0.72);
  private crossSpring = new Spring(0, 1.9, 0.86);
  private deskHopSpring = new Spring(0, 9.2, 0.34);
  headsetSpring = new Spring(0, 5.4, 0.70);
  private scruffSpring = new Spring(0, 5.0, 0.72);
  private scruffSwingSpring = new Spring(0, 2.9, 0.24);
  private tailRecoilSpring = new Spring(0, 7.6, 0.42);
  private peekSpring = new Spring(0, 4.4, 0.72);
  private peekHoverSpring = new Spring(0, 5.8, 0.74);
  private headphonesOn = false;

  // Alive cat emotional state machine: curious (laser-pointer eyes), sleepy loaf (Zzz), idle fidgets, cross (airplane ears + tail desk-thump!)
  private lastInputAt = performance.now();
  private asleep = false;
  sleepAmount = 0;
  private breathPhase = 0;
  tailDriftPhase = 0;
  private wakeAt = -10000;
  private nextZAt = 0;
  private pointerSamples: Array<{ t: number; dist: number }> = [];
  private lastPointerSampleX: number | null = null;
  private lastPointerSampleY: number | null = null;
  private lastPointerSampleAt = -10000;
  private curiousUntil = -10000;
  curiousAmount = 0;
  private curiousLook: CuriousLook = 'sparkle';
  /** Eye tweaks of the current curious episode, scaled by curiousAmount. */
  get curiousEye(): { dilate: number; sparkle: number; lid: number } {
    const c = Math.min(1, this.curiousAmount);
    const m = CURIOUS_LOOKS[this.curiousLook];
    return { dilate: c * m.dilate + this.sceneDilate, sparkle: c * m.sparkle, lid: c * m.lid };
  }
  // K31: the annoyance rules are shared with the 3D cat; these accessors keep the old field names.
  private readonly annoyance = new Annoyance();
  private get annoy(): number { return this.annoyance.level; }
  private set annoy(v: number) { this.annoyance.level = v; }
  private get lastPokeAt(): number { return this.annoyance.lastPokeAt; }
  private set lastPokeAt(v: number) { this.annoyance.lastPokeAt = v; }
  private get isCross(): boolean { return this.annoyance.cross; }
  private set isCross(v: boolean) { this.annoyance.cross = v; }
  private get crossSince(): number { return this.annoyance.crossSince; }
  private set crossSince(v: number) { this.annoyance.crossSince = v; }
  crossAmount = 0;
  private crossHuffDir: -1 | 1 = -1;
  private thumpPhase = 0;
  thumpLift = 0;
  thumpLash = 0;
  lastSlamAt = -10000;
  deskHopY = 0;
  idleAct: IdleFidget | null = null;
  private nextIdleActAt = performance.now() + 4500;
  // K36 idle scenes (desktop only): a running scene is idleAct 'butterfly' | 'pushKeyboard' plus its stepper's sceneState
  private sceneState: Record<string, any> | null = null;
  private sceneNextAt = performance.now() + SCENE_FIRST_MS; // Infinity: no more scenes until the next input
  // Idle rhythm (desktop): the next small acts' times (ascending), big scenes since the last input, next SMALL_ACTS index
  private smallActAt: number[] = SMALL_ACTS_FIRST_MS.map((ms) => this.lastInputAt + ms);
  private bigScenes = 0;
  private smallActN = 0;
  private readonly reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');
  // Scene outputs, back to rest every frame before the stepper runs
  sceneLook: { x: number; y: number } | null = null; // logical px; head and eyes turn to it
  sceneCrouch = 0; // 0..1, added to the hunch target
  scenePaw: { side: 'left' | 'right'; mode: 'swat' | 'push'; x: number; y: number; rate: number } | null = null;
  sceneCrossEye = 0;
  sceneDilate = 0;
  sceneExcite = 0;
  fxParticles: CatFxParticle[] = [];

  // New rich idle vignettes (doze nod-off, yawn, stretch, groom face-wash, biscuit knead)
  dozeLidClose = 0;
  private dozeNod = 0;
  private dozeJoltFired = false;
  yawnAmount = 0;
  stretchAmount = 0;
  groomAmount = 0;
  groomLickAmount = 0;
  groomEarPressLeft = 0;
  groomEarPressRight = 0;
  private groomSparkleSpawned = false;
  kneadAmount = 0;
  private kneadPhase = 0;
  private hadHeartyPet = false;
  private petEndedAt = -10000;
  private yawnDoneThisIdle = false;
  private dozeDoneThisIdle = false;

  // New interactive states: scruffed drag + body-zone boop / chin scratch / tail poke
  private isDragging = false;
  private scruffDemoUntil = -10000;
  scruffAmount = 0;
  scruffSwing = 0;
  private scruffDragVelX = 0;
  private dizzyUntil = -10000;
  dizzyAmount = 0;
  dizzyPhase = 0;
  private dizzyWobblePhase = 0;
  dizzyStarPhase = 0;
  private lastDizzySfxAt = -10000;
  private readonly scruffShake = new ShakeDetector();
  private boopStartAt = -10000;
  private boopUntil = -10000;
  private boopAmount = 0;
  boopCrossEye = 0;
  private boopSneezeFired = false;
  private boopShake = 0;
  private chinScratchEnergy = 0;
  chinAmount = 0;
  private nextHeartAt = 0;
  tailRecoil = 0;
  private tailGlanceUntil = -10000;
  tailGlanceAmount = 0;
  private tailPokeTimes: number[] = [];
  private tailLastPokePts: Vec2[] = [];
  private tailLastPokeAt = -10000;
  private tailYowlStartAt = -10000;
  tailYowlAmount = 0;
  tailYowlWidth = 1;
  liveTailCurvePts: Vec2[] = [];

  // Screen-edge peek mode (cat hides keyboard & torso off-edge, peeking ONLY its head & gripping paws!)
  private peekEdge: PeekEdge = 'none';
  private peekPreviewEdge: PeekEdge = 'none';
  peekVisualEdge: 'left' | 'right' = 'left';
  private peekAmount = 0;
  private peekHover = 0;
  private peekTransform = { tx: 0, ty: 0, rot: 0, pivotX: 196, pivotY: 136 };

  // Spine-shear deformation state (exact measured flexible cat spine + playful typing body/head sway!)
  private spineLean = 0;    // -1 (mouse lean: head shifts -46px left while hips stay anchored!) .. +1
  headTilt = 0;
  typingHunch = 0;  // 0..1 lowers head & rounds posture slightly when typing
  private typingSway = 0;   // -1..+1 lively left-right torso & head sway while typing!
  private typingSwayVel = 0;
  private typingGroovePhase = 0;
  private lastKeyBias = 0;
  private strikeRock = 0;
  private strikeRockVel = 0;
  private bodyBob = 0;
  kbBounce = 0;

  // Blinking, petting, ear micro-twitch, typing rhythm
  private nextBlinkAt = 2.8;
  blinkProgress = 0;
  isBlinking = false;
  // Lively skins: eyes shut for a moment during steady typing (0..1)
  focusCloseAmount = 0;
  private steadyTypingSince = 0;
  private focusCloseStart = 0;
  private focusCloseLastAt = -1e9;
  private focusCloseRolled = false;

  private lastPetCursorX: number | null = null;
  private lastPetCursorY: number | null = null;
  private petAnchorX: number | null = null;
  private petAnchorY: number | null = null;
  private petStrokeDirX = 0;
  private petStrokeDirY = 0;
  private petStrokeTravel = 0;
  private petReverseTravel = 0;
  private petStrokeCount = 0;
  private lastPetMoveAt = -10000;
  private petEnergy = 0;
  squintAmount = 0;
  earTwitchLeft = 0;
  earTwitchRight = 0;
  private recentKeyTimes: number[] = [];
  typingEnergy = 0;
  private lastAnyKeyAt = -10000;

  // Paws & continuous held-key tracking (Fixes #3)
  leftPaw: PawState;
  private rightPaw: PawState;
  private lastSpacePaw: 'left' | 'right' = 'left';
  private heldKeys = new Map<
    number,
    { side: 'left' | 'right'; specId: string; x: number; y: number; at: number }
  >();
  private catTailHeldAt = new Map<number, number>();

  // Keys & bubbles
  keyAnims = new Map<string, KeyAnim>();
  bubbles: KeyBubble[] = [];
  private nextBubbleId = 1;
  private fpsCap = 0;
  private sleepTrimSent = false;
  public onDeepSleep: (() => void) | null = null;

  public setFpsCap(cap: number): void {
    this.fpsCap = cap === 30 ? 30 : cap === 60 ? 60 : 0;
  }

  public setEyeGazeMode(mode: 'screen' | 'window'): void {
    this.eyeGazeMode = mode === 'window' ? 'window' : 'screen';
  }

  constructor(canvas: HTMLCanvasElement, options?: { embedded?: boolean }) {
    this.canvas = canvas;
    this.embedded = Boolean(options?.embedded);
    if (this.embedded) this.sceneNextAt = Infinity;
    const ctx = canvas.getContext('2d');
    if (!ctx) throw new Error('Could not initialize 2D canvas context');
    this.ctx = ctx;

    for (const layout of Object.values(KEYBOARD_LAYOUTS)) {
      for (const k of layout.keys) {
        if (!this.keyAnims.has(k.id)) {
          this.keyAnims.set(k.id, { pressed: false, pressAmount: 0, lastHitAt: -10000 });
        }
      }
    }

    this.leftPaw = {
      side: 'left',
      shoulderNormY: 0.65,
      shoulderHalfX: -43,
      pos: { x: this.catCenterX - 18, y: this.catBaseY },
      vel: { x: 0, y: 0 },
      target: { x: this.catCenterX - 18, y: this.catBaseY },
      mode: 'idle',
      idleWeight: 1,
      curlWeight: 0,
      pokeTime: 1,
      impactSquash: 0,
      lastActiveAt: -10000,
      smears: [],
    };

    this.rightPaw = {
      side: 'right',
      shoulderNormY: 0.65,
      shoulderHalfX: 43,
      pos: { x: this.catCenterX + 18, y: this.catBaseY },
      vel: { x: 0, y: 0 },
      target: { x: this.catCenterX + 18, y: this.catBaseY },
      mode: 'idle',
      idleWeight: 1,
      curlWeight: 0,
      pokeTime: 1,
      impactSquash: 0,
      lastActiveAt: -10000,
      smears: [],
    };

    this.resize();
    window.addEventListener('resize', this.onWindowResize);
  }

  private readonly onWindowResize = (): void => this.resize();

  /** For good: 3D took over, and a later switch back to 2D builds a new engine. */
  public destroy(): void {
    this.stop();
    // Only this engine's frame loop drives the purr; without it a playing purr would loop forever.
    catAudio.setPurrIntensity(0);
    window.removeEventListener('resize', this.onWindowResize);
    this.releaseCachedResources();
  }

  public resize(): void {
    const dpr = Math.min(2, Math.max(window.devicePixelRatio || 1, 1));
    const parent = this.canvas.parentElement;
    const cssW = Math.max(
      1,
      this.embedded
        ? (this.canvas.clientWidth || 420)
        : (parent?.clientWidth || this.canvas.clientWidth || window.innerWidth),
    );
    const cssH = Math.max(
      1,
      this.embedded
        ? (this.canvas.clientHeight || 440)
        : (parent?.clientHeight || this.canvas.clientHeight || window.innerHeight),
    );
    const nextW = Math.round(cssW * dpr);
    const nextH = Math.round(cssH * dpr);
    if (this.canvas.width !== nextW || this.canvas.height !== nextH) {
      this.canvas.width = nextW;
      this.canvas.height = nextH;
    }
    this.wakeAction();
  }

  public start(): void {
    if (this.rafId !== null || this.idleFrameTimer !== null) return;
    const now = performance.now();
    this.lastTime = now;
    this.lastActionAt = now;
    this.lastAmbientAt = now;
    this.lastRenderMs = 0;
    this.lastRenderPerfMs = 0;
    this.directRafPrevMs = 0;
    this.pacingTier = 'action';
    this.rafId = requestAnimationFrame(this.renderFrame);
  }

  public stop(): void {
    if (this.rafId !== null) cancelAnimationFrame(this.rafId);
    if (this.idleFrameTimer !== null) window.clearTimeout(this.idleFrameTimer);
    this.rafId = null;
    this.idleFrameTimer = null;
    this.pacingTier = 'action';
    this.directRafPrevMs = 0;
    this.lastRenderMs = 0;
    this.lastRenderPerfMs = 0;
  }

  public releaseCachedResources(): void {
    if (this.kbCacheCanvas) {
      this.kbCacheCanvas.width = 0;
      this.kbCacheCanvas.height = 0;
      this.kbCacheCanvas = null;
      this.kbCacheKey = '';
    }
    this.canvas.width = 0;
    this.canvas.height = 0;
  }

  public setGameActive(active: boolean): void {
    const next = Boolean(active);
    if (this.gameActive === next) return;
    this.gameActive = next;
    if (!next && this.idleFrameTimer !== null && this.pacingTier === 'action') {
      window.clearTimeout(this.idleFrameTimer);
      this.idleFrameTimer = null;
      this.rafId = requestAnimationFrame(this.renderFrame);
    }
  }

  private computePacingTier(now: number): RenderPacingTier {
    const wakeElapsed = now - this.wakeAt;
    const peekTransitioning =
      this.peekPreviewEdge !== 'none'
        ? Math.abs(this.peekAmount - 0.90) > 0.02 || Math.abs(this.peekSpring.v) > 0.02
        : (this.peekAmount > 0.01 && this.peekAmount < 0.99) || Math.abs(this.peekSpring.v) > 0.02;
    // Keep 60 FPS through paw retraction and idle/curl blend so mouse->idle never freezes mid-fade (#126)
    const pawAnimating =
      (this.leftPaw.idleWeight > 0.01 && this.leftPaw.idleWeight < 0.99) ||
      (this.rightPaw.idleWeight > 0.01 && this.rightPaw.idleWeight < 0.99) ||
      (this.leftPaw.curlWeight > 0.01 && this.leftPaw.curlWeight < 0.99) ||
      (this.rightPaw.curlWeight > 0.01 && this.rightPaw.curlWeight < 0.99) ||
      this.leftPaw.smears.length > 0 ||
      this.rightPaw.smears.length > 0 ||
      Math.hypot(this.leftPaw.pos.x - this.leftPaw.target.x, this.leftPaw.pos.y - this.leftPaw.target.y) > 1.5 ||
      Math.hypot(this.rightPaw.pos.x - this.rightPaw.target.x, this.rightPaw.pos.y - this.rightPaw.target.y) > 1.5;
    // The paw chasing the pointer and laser-pointer Curious come from pointer travel alone, which
    // arrives at ~30 Hz (input_hook coalescing), so those frames are capped at 30 FPS.
    // A running K36 scene joins them: 30 FPS keeps it within the CPU budget of 2D typing (docs/perf.md).
    const pointerAction =
      pawAnimating || now < this.curiousUntil || this.curiousAmount > 0.02 || this.sceneState !== null;
    const otherAction =
      now - this.lastActionAt < ACTION_RENDER_AFTER_MS ||
      this.heldKeys.size > 0 ||
      this.catTail.heldVks.size > 0 ||
      this.catTail.reach > 0.02 ||
      this.mouseLeftDown ||
      this.mouseRightDown ||
      this.mouseMiddleDown ||
      this.tabletStrokes.length > 0 ||
      (this.gamepadActive && (this.gpInputLive || now - this.gpLastInputAt < 1200)) ||
      this.bubbles.length > 0 ||
      this.mouseBadges.length > 0 ||
      this.petEnergy > 0.12 ||
      this.isCross ||
      this.crossAmount > 0.03 ||
      this.isDragging ||
      now < this.scruffDemoUntil ||
      this.scruffAmount > 0.02 ||
      this.dizzyAmount > 0.02 ||
      this.boopAmount > 0.02 ||
      this.chinAmount > 0.02 ||
      this.tailRecoil > 0.02 ||
      this.tailGlanceAmount > 0.02 ||
      this.tailYowlAmount > 0.02 ||
      peekTransitioning ||
      (this.sleepAmount > 0.02 && this.sleepAmount < 0.98) ||
      (this.privacyClose > 0.01 && this.privacyClose < 0.99) ||
      (this.privacyMode && now - this.privacyTypingAt < 450) ||
      (wakeElapsed >= 0 && wakeElapsed < 650) ||
      Math.abs(this.deskHopY) > 0.15 ||
      Math.abs(this.headsetSpring.v) > 0.02 ||
      Math.abs(this.headsetSpring.x - (this.headphonesOn ? 1 : 0)) > 0.01 ||
      this.fxParticles.some((fx) => fx.kind !== 'z');
    this.actionFromPointerOnly = !otherAction;
    if (otherAction || pointerAction) return 'action';

    if (this.sleepAmount > 0.95) return 'sleep';

    const hasAmbientMotion =
      now - this.lastAmbientAt < AMBIENT_RENDER_AFTER_MS ||
      this.idleAct !== null ||
      this.yawnAmount > 0.02 ||
      this.stretchAmount > 0.02 ||
      this.groomAmount > 0.02 ||
      this.kneadAmount > 0.02 ||
      Math.abs(this.dozeNod) > 0.02 ||
      (this.peekHover > 0.01 && this.peekHover < 0.99) ||
      Math.abs(this.peekHoverSpring.v) > 0.02 ||
      this.isBlinking ||
      Math.abs(this.eyeXSpring.v) > 0.02 ||
      Math.abs(this.eyeYSpring.v) > 0.02 ||
      Math.abs(this.faceTurnSpring.v) > 0.05;
    if (hasAmbientMotion) return 'ambient';

    return 'idle';
  }

  private getTargetIntervalMs(tier: RenderPacingTier, eco30: boolean): number {
    switch (tier) {
      case 'action':
        return eco30 ? 33.33 : 16.67;
      case 'ambient':
        return AMBIENT_FRAME_MS;
      case 'idle':
        return IDLE_FRAME_MS;
      case 'sleep':
        return DEEP_SLEEP_FRAME_MS;
    }
  }

  /** How long after the last input the cat yawns, dozes and falls asleep. */
  private idleMilestonesMs(): { yawnStartMs: number; dozeStartMs: number; sleepAfterMs: number } {
    if (this.embedded) return { yawnStartMs: 10_000, dozeStartMs: 13_500, sleepAfterMs: 20_000 };
    const hour = new Date().getHours();
    const sleepAfterMs = sleepDelayMs(hour);
    return { yawnStartMs: yawnDelayMs(hour), dozeStartMs: sleepAfterMs - 10_000, sleepAfterMs };
  }

  /** While still: time until update() next has something to start. Overdue deadlines that are
   *  blocked (privacy mode, petting, a recent input) are skipped, so the wait never spins. */
  private msUntilScheduledChange(now: number): number {
    const due: number[] = [];
    if (this.asleep) {
      due.push(this.nextZAt);
    } else {
      const { yawnStartMs, dozeStartMs, sleepAfterMs } = this.idleMilestonesMs();
      due.push(now + (this.nextBlinkAt - this.elapsed) * 1000);
      // update() starts a fidget only once the user has been idle for 2.6 s; the desktop only at its next small-act slot.
      if (this.embedded) due.push(Math.max(this.nextIdleActAt, this.lastInputAt + 2601));
      else if (this.smallActAt.length > 0) due.push(this.smallActAt[0] + 1);
      for (const afterMs of [yawnStartMs, dozeStartMs, sleepAfterMs]) {
        due.push(this.lastInputAt + afterMs + 1);
      }
      if (Number.isFinite(this.sceneNextAt)) due.push(this.sceneNextAt + 1);
    }
    const next = Math.min(...due.filter((at) => at > now + 1), now + STILL_MAX_WAIT_MS);
    return Math.max(16, Math.round(next - now));
  }

  private scheduleNextFrame(tier: RenderPacingTier, sleepMs: number): void {
    this.rafId = null;
    this.pacingTier = tier;
    if (this.idleFrameTimer !== null) {
      window.clearTimeout(this.idleFrameTimer);
    }
    this.idleFrameTimer = window.setTimeout(() => {
      this.idleFrameTimer = null;
      this.rafId = requestAnimationFrame(this.renderFrame);
    }, sleepMs);
  }

  private readonly renderFrame = (now: number): void => {
    const frameId = this.rafId;
    const workStart = performance.now();

    // Continuously adapt to VRR / ProMotion (24-120Hz) and display switches:
    // if direct rAF ever observes >=2 short intervals (<13.5ms), lock vsyncMs down immediately
    // so 120-240Hz displays never run uncapped even if startup happened at 60Hz (#59).
    if (this.directRafPrevMs > 0) {
      const gap = now - this.directRafPrevMs;
      if (gap >= 3.2 && gap <= 25) {
        if (gap < 13.5) {
          this.highRefreshHits = Math.min(4, this.highRefreshHits + 1);
          if (this.highRefreshHits >= 2) {
            this.vsyncMs = Math.min(this.vsyncMs, gap);
          }
        } else {
          this.highRefreshHits = Math.max(0, this.highRefreshHits - 1);
          if (this.highRefreshHits === 0) {
            this.vsyncMs = this.vsyncSamples === 0 ? gap : this.vsyncMs * 0.75 + gap * 0.25;
          }
        }
        if (this.vsyncSamples < 8) {
          this.vsyncSamples += 1;
        }
      }
    }

    const gameEcoActive = this.gameActive && this.fpsCap !== 60;
    const preTier = this.computePacingTier(now);
    const eco30 =
      gameEcoActive || this.fpsCap === 30 || (preTier === 'action' && this.actionFromPointerOnly);
    const minIntervalMs =
      preTier === 'action'
        ? eco30
          ? Math.max(20, 33.33 - this.vsyncMs * 0.45)
          : this.vsyncMs < 13.5
            ? Math.max(10, 16.67 - this.vsyncMs * 0.45)
            : 0
        : preTier === 'ambient'
          ? 36
          : preTier === 'idle'
            ? 56
            : 85;

    if (this.lastRenderMs > 0 && minIntervalMs > 0) {
      const sinceLast = now - this.lastRenderMs;
      if (sinceLast >= 0 && sinceLast < minIntervalMs) {
        if (preTier === 'action' && !gameEcoActive) {
          // Stay VSync-locked on rAF during active typing/animation (eliminates Windows 15.6ms setTimeout 33/50ms stutter!)
          this.pacingTier = 'action';
          this.directRafPrevMs = now;
          this.rafId = requestAnimationFrame(this.renderFrame);
        } else {
          const preTargetMs =
            preTier === 'action' && gameEcoActive ? 42 : this.getTargetIntervalMs(preTier, eco30);
          const remainingMs = preTargetMs - sinceLast;
          this.directRafPrevMs = 0;
          this.scheduleNextFrame(
            preTier,
            Math.max(4, Math.round(remainingMs - this.vsyncMs * 0.35)),
          );
        }
        return;
      }
    }

    const gapS = (now - this.lastTime) / 1000;
    const dt = Math.min(0.05, Math.max(0.001, gapS));
    // dt is capped for the physics; keep the blink clock on real time across still stretches.
    this.elapsed += Math.max(0, gapS - dt);
    this.lastTime = now;
    this.lastRenderMs = now;
    this.lastRenderPerfMs = workStart;
    this.update(dt, now);
    this.render();

    if (this.rafId !== frameId) return;

    if (this.sleepAmount > 0.96) {
      if (!this.sleepTrimSent) {
        this.sleepTrimSent = true;
        this.onDeepSleep?.();
      }
    } else if (this.sleepAmount < 0.2) {
      this.sleepTrimSent = false;
    }

    // 4-tier adaptive frame pacing:
    // - Full action (typing, clicking, scrolling, petting, scruff/boop/chin/tail/peek slides, agent/mood bursts): 60 FPS (30 FPS eco)
    //   * 60Hz normal: native direct rAF (0 timer jitter)
    //   * 120-240Hz / ProMotion VRR normal: 60 FPS paced cap
    // - Ambient cursor-gaze / mouse follow / idle vignettes / peek hover pop-out: ~23 FPS (44ms, matches 33-45ms IPC cadence)
    // - Idle awake (including calmly settled edge-peek): ~15 FPS (66ms); Deep sleep: ~10 FPS (100ms)
    const tier = this.computePacingTier(now);
    if (tier === 'action' && !gameEcoActive) {
      // Pure VSync-locked rAF pacing while active: 30 FPS eco and high-Hz 60 FPS cap skip frames
      // cleanly at top of renderFrame without Windows unfocused setTimeout 15.6ms quantization jitter.
      this.pacingTier = 'action';
      this.directRafPrevMs = now;
      this.rafId = requestAnimationFrame(this.renderFrame);
      return;
    }

    this.directRafPrevMs = 0;
    const workMs = performance.now() - workStart;
    const targetMs =
      tier === 'action' && gameEcoActive
        ? 42
        : this.getTargetIntervalMs(tier, eco30);
    const sleepMs = Math.max(
      tier === 'action' && gameEcoActive ? 8 : 4,
      Math.round(targetMs - workMs - this.vsyncMs * 0.35),
    );

    // Pause after drawing so even a slow frame leaves CPU headroom on older hardware (Fixes #9)
    // and releases VSync rAF between frames during heavy GPU / CAD / game foreground apps (#152).
    // A calm cat stays still until something is scheduled to change (K2).
    const still = (tier === 'idle' || tier === 'sleep') && this.fxParticles.length === 0;
    this.scheduleNextFrame(tier, still ? this.msUntilScheduledChange(now) : sleepMs);
  };

  private wakeAction(now = performance.now()): void {
    this.lastActionAt = Math.max(this.lastActionAt, now);
    this.lastAmbientAt = Math.max(this.lastAmbientAt, now);
    // Interrupt slower ambient/idle/sleep timers immediately on real action,
    // without defeating active 60/30 FPS action pacing timers.
    if (this.idleFrameTimer === null || this.pacingTier === 'action') return;
    window.clearTimeout(this.idleFrameTimer);
    this.idleFrameTimer = null;
    this.pacingTier = 'action';
    this.rafId = requestAnimationFrame(this.renderFrame);
  }

  private wakeAmbient(now = performance.now()): void {
    this.lastAmbientAt = Math.max(this.lastAmbientAt, now);
    // Never defeat active action or ambient pacing timers on high-Hz cursor storms;
    // only promote out of slow idle/sleep timers once an ambient frame interval has elapsed.
    if (
      this.idleFrameTimer === null ||
      this.pacingTier === 'action' ||
      this.pacingTier === 'ambient'
    ) {
      return;
    }
    if (now - this.lastRenderPerfMs < AMBIENT_FRAME_MS - 6) return;
    window.clearTimeout(this.idleFrameTimer);
    this.idleFrameTimer = null;
    this.pacingTier = 'ambient';
    this.rafId = requestAnimationFrame(this.renderFrame);
  }

  private wakeCat(
    now = performance.now(),
    mode: 'gentle' | 'abrupt' = 'gentle',
    highActivity = true,
  ): void {
    const wasAsleep = this.asleep;
    const recentlyWoken = wasAsleep || this.sleepAmount >= 0.45 || now - this.wakeAt < 1200;
    if (highActivity || recentlyWoken) {
      this.wakeAction(now);
    } else {
      this.wakeAmbient(now);
    }
    if (wasAsleep) {
      this.wakeAt = now;
    }
    this.asleep = false;
    this.lastInputAt = now;
    this.endScene(true);
    this.sceneNextAt = this.embedded ? Infinity : now + SCENE_FIRST_MS;
    this.smallActAt = SMALL_ACTS_FIRST_MS.map((ms) => now + ms);
    this.bigScenes = 0;
    this.idleAct = null;
    this.scruffDemoUntil = -10000;
    this.yawnDoneThisIdle = false;
    this.dozeDoneThisIdle = false;
    this.nextIdleActAt = now + 4200 + Math.random() * 4200;

    if (mode === 'abrupt' && recentlyWoken && !this.privacyMode && this.petEnergy < 0.15 && !this.isCross) {
      // Grumpy wake-up ("起床气"): ~3.2s airplane ears + 3-beat tail desk-thump when rudely jolted from sleep!
      this.isCross = true;
      this.crossSince = now;
      this.crossHuffDir = this.cursorRelX >= 0.5 ? -1 : 1;
      this.thumpPhase = 0;
      this.curiousUntil = -10000;
      this.annoy = Math.max(this.annoy, 0.44);
      this.lastPokeAt = now - 1200;
      this.wakeAt = -10000;
    }
  }

  private recordPointerSpeed(nx: number, ny: number, now: number): void {
    if (this.privacyMode) return;
    const gapMs = now - this.lastPointerSampleAt;
    if (
      this.lastPointerSampleX !== null &&
      this.lastPointerSampleY !== null &&
      gapMs > 0 &&
      gapMs <= 140
    ) {
      const dist = Math.hypot(nx - this.lastPointerSampleX, ny - this.lastPointerSampleY);
      if (dist > 0.0015 && dist < 0.45) {
        this.pointerSamples.push({ t: now, dist });
      }
    }
    this.lastPointerSampleX = nx;
    this.lastPointerSampleY = ny;
    this.lastPointerSampleAt = now;
  }

  /** Dedicated pointer-speed feed (e.g., full-window CSS-pixel/1440 space on web preview) for laser-pointer Curious mode. */
  public onPointerSpeedSample(sx: number, sy: number): void {
    const now = performance.now();
    this.recordPointerSpeed(sx, sy, now);
  }

  /** Interactive demo trigger: immediately shows laser-pointer curious big round pupils & perked ears! */
  public triggerCuriousDemo(durationMs = 3500): void {
    const now = performance.now();
    this.wakeCat(now, 'gentle');
    this.wakeAt = -10000;
    this.isCross = false;
    this.annoy = 0;
    this.curiousUntil = now + durationMs;
    this.curiousSpring.kick(2.4);
    this.earPerkSpring.kick(2.2);
  }

  /** Interactive demo trigger: immediately shows airplane ears + 3-beat grumpy tail desk-thump! */
  public triggerCrossDemo(): void {
    const now = performance.now();
    this.wakeCat(now, 'gentle');
    this.wakeAt = -10000;
    this.curiousUntil = -10000;
    this.idleAct = null;
    this.boopUntil = -10000;
    this.boopAmount = 0;
    this.boopCrossEye = 0;
    this.dizzyUntil = -10000;
    this.dizzyAmount = 0;
    this.petEnergy = 0;
    this.squintAmount = 0;
    this.chinScratchEnergy = 0;
    this.chinAmount = 0;
    this.resetPetStrokes();
    this.annoy = 1.0;
    this.lastPokeAt = now;
    this.isCross = true;
    this.crossSince = now;
    this.crossHuffDir = this.cursorRelX >= 0.5 ? -1 : 1;
    this.thumpPhase = 0;
    this.crossSpring.kick(2.6);
    this.earPerkSpring.kick(-1.8);
    this.wakeAction(now);
  }

  /** Interactive demo trigger: immediately curls into sleepy loaf with floating Zzz! */
  public triggerSleepDemo(): void {
    const now = performance.now();
    this.wakeAction(now);
    this.isCross = false;
    this.annoy = 0;
    this.curiousUntil = -10000;
    this.idleAct = null;
    this.asleep = true;
    this.lastInputAt = now - 90_000;
    this.nextZAt = now + 400;
  }

  /** AI Companion trigger: cozy happy squint + soft blush celebration (without requiring cursor hover). */
  public triggerHappyDemo(durationMs = 2600): void {
    const now = performance.now();
    this.wakeCat(now, 'gentle');
    this.wakeAt = -10000;
    this.isCross = false;
    this.annoy = 0;
    this.curiousUntil = -10000;
    this.petEnergy = Math.max(this.petEnergy, Math.min(3.5, 0.8 + durationMs / 1000));
  }

  /** AI Companion trigger: gently wakes up the cat from sleep and clears transient expressions. */
  public triggerWakeDemo(): void {
    const now = performance.now();
    this.wakeCat(now, 'gentle');
    this.wakeAt = -10000;
    this.isCross = false;
    this.annoy = 0;
    this.curiousUntil = -10000;
    this.idleAct = null;
    this.boopUntil = -10000;
    this.boopAmount = 0;
    this.boopCrossEye = 0;
    this.dizzyUntil = -10000;
    this.dizzyAmount = 0;
    this.petEnergy = 0;
    this.squintAmount = 0;
    this.chinScratchEnergy = 0;
    this.chinAmount = 0;
    this.tailYowlStartAt = -10000;
    this.tailYowlAmount = 0;
    this.tailYowlWidth = 1;
    this.wakeAction(now);
  }

  /** AI Companion trigger: playful single tail pat on Enter/Space. */
  public triggerTailPatDemo(): void {
    const vk = 0x0d;
    this.onKeyDown(vk, false);
    window.setTimeout(() => this.onKeyUp(vk), 170);
  }

  private startIdleVignette(kind: IdleFidget['kind'], dur: number, side: -1 | 1 = Math.random() < 0.5 ? -1 : 1): void {
    const now = performance.now();
    this.wakeCat(now, 'gentle');
    this.wakeAt = -10000;
    this.isCross = false;
    this.annoy = 0;
    this.curiousUntil = -10000;
    this.boopUntil = -10000;
    this.chinScratchEnergy = 0;
    this.dozeJoltFired = false;
    this.groomSparkleSpawned = false;
    this.kneadPhase = 0;
    this.idleAct = { kind, t0: now, dur, side };
    this.nextIdleActAt = now + dur + 3600 + Math.random() * 4000;
    this.wakeAction(now);
  }

  /** Interactive demo trigger: pre-sleep nodding off ("点头钓鱼") with sudden wake-up jolt! */
  public triggerDozeDemo(): void {
    this.startIdleVignette('doze', 3500);
  }

  /** Interactive demo trigger: big cozy feline yawn ("打哈欠") with round pink mouth & tongue! */
  public triggerYawnDemo(): void {
    this.startIdleVignette('yawn', 2500);
  }

  /** Interactive demo trigger: big satisfying keyboard stretch ("伸懒腰")! */
  public triggerStretchDemo(): void {
    this.startIdleVignette('stretch', 2700);
  }

  /** Interactive demo trigger: lick paw + wipe face & press ear ("舔爪洗脸")! */
  public triggerGroomDemo(): void {
    this.startIdleVignette('groom', 3400);
  }

  /** Interactive demo trigger: rhythmic alternating paw kneading ("键盘踩奶")! */
  public triggerKneadDemo(): void {
    this.startIdleVignette('knead', 4000);
  }

  /** Interactive demo trigger: lifted by the scruff with dangling swinging paws + bouncy landing! */
  public triggerScruffDemo(durationMs = 2600): void {
    const now = performance.now();
    this.wakeCat(now, 'gentle');
    this.wakeAt = -10000;
    this.isCross = false;
    this.annoy = 0;
    this.idleAct = null;
    this.curiousUntil = -10000;
    this.scruffDemoUntil = now + durationMs;
    this.scruffSpring.kick(2.8);
    this.scruffSwingSpring.kick(4.2);
    this.wakeAction(now);
  }

  /** Interactive dizzy trigger: spinning spiral eyes + orbiting golden stars + wobbly head! */
  public triggerDizzyDemo(durationMs = 3800): void {
    if (this.privacyMode) return;
    const now = performance.now();
    this.wakeCat(now, 'gentle');
    this.wakeAt = -10000;
    this.isCross = false;
    this.annoy = 0;
    this.idleAct = null;
    this.curiousUntil = -10000;
    this.boopUntil = -10000;
    this.boopAmount = 0;
    this.boopCrossEye = 0;
    this.petEnergy = 0;
    this.squintAmount = 0;
    this.chinScratchEnergy = 0;
    this.chinAmount = 0;
    this.yawnAmount = 0;
    this.tailYowlStartAt = -10000;
    this.tailYowlAmount = 0;
    this.tailYowlWidth = 1;
    this.stretchAmount = 0;
    this.groomAmount = 0;
    this.kneadAmount = 0;
    this.resetPetStrokes();
    this.dizzyUntil = Math.max(this.dizzyUntil, now + durationMs);
    this.headTiltSpring.kick((Math.random() < 0.5 ? -1 : 1) * 1.45);
    this.earTwitchLeft = 1;
    this.earTwitchRight = 1;
    if (now - this.lastDizzySfxAt > 2400) {
      this.lastDizzySfxAt = now;
      catAudio.playDizzy();
    }
    this.wakeAction(now);
  }

  /** Interactive demo trigger: nose boop -> adorable cross-eyed stare + tiny kitten sneeze! */
  public triggerBoopDemo(): void {
    if (this.privacyMode) return;
    const now = performance.now();
    this.wakeCat(now, 'gentle');
    this.wakeAt = -10000;
    this.isCross = false;
    this.annoy = 0;
    this.idleAct = null;
    this.curiousUntil = -10000;
    // Immediately clear petting / chin-scratch / squint / dizzy so cross-eyes are always wide open & crisp!
    this.petEnergy = 0;
    this.squintAmount = 0;
    this.chinScratchEnergy = 0;
    this.chinAmount = 0;
    this.dizzyUntil = -10000;
    this.dizzyAmount = 0;
    this.yawnAmount = 0;
    this.tailYowlStartAt = -10000;
    this.tailYowlAmount = 0;
    this.tailYowlWidth = 1;
    this.stretchAmount = 0;
    this.groomAmount = 0;
    this.kneadAmount = 0;
    this.resetPetStrokes();
    this.boopStartAt = now;
    this.boopUntil = now + 1650;
    this.boopSneezeFired = false;
    this.squashSpring.kick(-1.5);
    this.headTiltSpring.kick((Math.random() < 0.5 ? -1 : 1) * 1.15);
    this.earTwitchLeft = 1;
    this.earTwitchRight = 1;
    catAudio.playBoopSneeze();
    this.wakeAction(now);
  }

  /** Interactive demo trigger: blissful chin scratch with lifted chin, hearts & warm deeper purr! */
  public triggerChinScratchDemo(durationMs = 2800): void {
    if (this.privacyMode) return;
    const now = performance.now();
    this.wakeCat(now, 'gentle');
    this.wakeAt = -10000;
    this.isCross = false;
    this.annoy = 0;
    this.idleAct = null;
    this.curiousUntil = -10000;
    this.chinScratchEnergy = Math.max(this.chinScratchEnergy, Math.min(3.5, 0.9 + durationMs / 1100));
    this.nextHeartAt = Math.min(this.nextHeartAt, now + 80);
    this.wakeAction(now);
  }

  /** Interactive demo trigger: poke tail -> instant recoil tuck + suspicious side-eye (3x within 6s = grumpy!) */
  public triggerTailPokeDemo(): void {
    if (this.privacyMode) return;
    const now = performance.now();
    this.wakeCat(now, 'gentle');
    this.wakeAt = -10000;
    this.idleAct = null;
    this.curiousUntil = -10000;
    this.tailPokeTimes = this.tailPokeTimes.filter((t) => now - t < 6000);
    if (this.tailPokeTimes.length === 0 || this.tailRecoilSpring.x < 0.25) {
      this.tailLastPokePts = this.liveTailCurvePts.map((p) => ({ x: p.x, y: p.y }));
    }
    this.tailLastPokeAt = now;
    this.tailPokeTimes.push(now);
    this.tailRecoilSpring.kick(5.2);
    this.tailGlanceUntil = now + 1550;
    this.earTwitchRight = 1;
    this.squashSpring.kick(-0.9);
    const tip = this.liveTailCurvePts[this.liveTailCurvePts.length - 1] ?? {
      x: this.catCenterX + 110,
      y: this.catBaseY - 40,
    };
    this.fxParticles.push({
      kind: 'sparkle',
      x: tip.x,
      y: tip.y - 8,
      vx: 14,
      vy: -26,
      size: 10,
      createdAt: now,
      lifetime: 420,
    });
    if (this.tailPokeTimes.length >= 3) {
      this.tailPokeTimes = [];
      this.tailYowlStartAt = now;
      catAudio.playTailFlick(true, () => {
        const ts = performance.now();
        this.tailYowlStartAt = ts;
        this.wakeAction(ts);
      });
      this.triggerCrossDemo();
    } else {
      catAudio.playTailFlick(false);
    }
    this.wakeAction(now);
  }

  // ---- Flexible spine coordinate system (exact match to measured 0.3s -> 2.2s shear!) ----

  spinePoint(t: number, breath: number): Vec2 {
    // t in [0..1]: 0 = ear tips, 1 = seated base on desk
    const u = Math.max(0, Math.min(1, 1 - t)); // 0 at hips, 1 at head
    const shearCurve = u * u * (3 - 2 * u); // smoothstep from hips up to head!
    // Measured mouse-lean shift (-46px at head) + lively typing left-right body/head sway (+-25px)!
    const live = this.liveMotion;
    // Lively: the reference clip leans ~1.65x further toward the mouse
    const leanAmp =
      (this.keyboardLayout === '108' ? 76 : this.keyboardLayout === '98' ? 62 : 46) * (live ? 1.65 : 1);
    const scruffSwingX = this.scruffAmount * this.scruffSwing * 30 * Math.pow(Math.max(0, t - 0.14), 1.3);
    const peekCalm = 1 - Math.max(0, Math.min(1, this.peekAmount));
    const leanX =
      (this.spineLean * leanAmp + this.typingSway * 25 + this.strikeRock * 10) * shearCurve * peekCalm +
      scruffSwingX;
    const swayDipY = Math.abs(this.typingSway) * 4.0 * shearCurve;
    const sleepSinkY = this.sleepAmount * 16.5 * shearCurve;
    const squashDipY = this.squashSpring.x * 6.5 * shearCurve;
    const dozeDropY = this.dozeNod * 15.5 * shearCurve;
    const yawnLiftY = -(this.yawnAmount * 6.5 + this.tailYowlAmount * 3.8) * shearCurve;
    const chinLiftY = -this.chinAmount * 7.5 * shearCurve;
    // Stretch: head lifts slightly while lower chest bows gently forward; Scruff: lifts gently inside top headroom & stretches lower body!
    const stretchCurveY =
      this.stretchAmount * (-9.5 * shearCurve + 8.5 * Math.sin(t * Math.PI));
    const scruffLiftY = Math.min(1, this.scruffAmount) * (-14 + (t - 0.18) * 16);
    // Lively: deeper, linear typing crouch (head -22, chest about -10)
    const hunchY =
      ((live ? 0 : this.typingHunch * 13) + this.bodyBob * 3.2 + breath) * shearCurve +
      (live ? this.typingHunch * 22 * u : 0) +
      swayDipY +
      sleepSinkY +
      squashDipY +
      dozeDropY +
      yawnLiftY +
      chinLiftY +
      stretchCurveY +
      scruffLiftY;
    // Slight forward drop when leaning deeply to the mouse
    const leanDropY = Math.abs(this.spineLean) * (live ? 10 : 6) * shearCurve;
    return {
      x: this.catCenterX + leanX,
      y: this.catTopY + t * this.catHeight + hunchY + leanDropY,
    };
  }

  getLiveShoulder(paw: PawState, breath: number): Vec2 {
    const sp = this.spinePoint(paw.shoulderNormY, breath);
    return {
      x: sp.x + paw.shoulderHalfX,
      y: sp.y,
    };
  }

  getLiveCurledPawPos(paw: PawState, breath: number): Vec2 {
    // Bent forearm elbow -> cute curled paw sitting near lower belly (matches 8.3s / 10.6s!)
    // Lively: waiting paws held higher, wider and almost still
    const live = this.liveMotion;
    const sp = this.spinePoint(live ? 0.78 : 0.84, breath);
    const bobAmp = live ? 0.6 + this.typingEnergy * 0.8 : 1.5 + this.typingEnergy * 2.0;
    const bob = Math.sin(this.elapsed * 12 + (paw.side === 'left' ? 0 : Math.PI)) * bobAmp;
    const xOff = (paw.side === 'left' ? -1 : 1) * (live ? 36 : 24);
    return {
      x: sp.x + xOff,
      y: sp.y + bob,
    };
  }

  // ---- Input event handlers ----

  public onKeyDown(vk: number, repeat: boolean, fromDirectClick = false): void {
    if (this.privacyMode) {
      if (!repeat) this.onPrivacyTyping();
      return;
    }
    const now = performance.now();
    const spec = resolveKeyByVk(vk, this.keyboardLayout);
    if (!spec) return;
    if (fromDirectClick && !repeat) {
      // User clicked a key directly on CatTyping's desktop keyboard: free the left paw from the mouse
      // so both paws and tail animate naturally just like real typing.
      this.lastMouseMoveAt = -10000;
      this.mouseLeftDown = false;
    }
    this.wakeCat(now, repeat ? 'gentle' : 'abrupt');

    const anim = this.keyAnims.get(spec.id);
    if (anim) {
      anim.pressed = true;
      anim.pressAmount = 1;
      anim.lastHitAt = now;
    }

    if (repeat) {
      this.lastAnyKeyAt = now;
      const held = this.heldKeys.get(vk);
      if (held) held.at = now;
      if (this.catTail.heldVks.has(vk)) {
        this.catTailHeldAt.set(vk, now);
      }
      return;
    }

    const prevAnyKeyAt = this.lastAnyKeyAt;
    this.lastAnyKeyAt = now;
    if (now - prevAnyKeyAt > 900) this.steadyTypingSince = now;
    if (this.liveMotion && now - prevAnyKeyAt > 2000 && !this.isBlinking) {
      this.isBlinking = true;
      this.blinkProgress = 0;
    }
    this.recentKeyTimes.push(now);
    if (this.recentKeyTimes.length > 26) this.recentKeyTimes.shift();

    // Key mashing irritates the cat slightly!
    if (!this.privacyMode) this.annoyance.onKeyDown(now, this.recentKeyTimes);

    this.bodyBob = Math.min(1.15, this.bodyBob + 0.65);
    this.kbBounce = Math.min(1, this.kbBounce + 0.45);
    this.squashSpring.kick(1.85);

    const activelyMousing =
      this.mouseLeftDown || this.mouseRightDown || now - this.lastMouseMoveAt < 320;
    const rawKeyPt = this.getKeyWorldCenter(spec);
    this.nameTag2d.onTypingImpulse(rawKeyPt.x < this.kbCenterX ? -1 : 1);
    const layout = getKeyboardLayout(this.keyboardLayout);
    const isCatFacing = this.keyboardOrientation === 'cat';
    const keyColCenter = spec.uStart + spec.uWidth * 0.5;
    const screenKeyCol = isCatFacing ? layout.totalUnits - keyColCenter : keyColCenter;
    const splitCol =
      this.keyboardLayout === '108'
        ? isCatFacing
          ? 12.2
          : 8.4
        : this.keyboardLayout === '98'
          ? isCatFacing
            ? 10.6
            : 8.0
          : 7.5;
    const useTail = this.shouldUseTailForKey(spec, screenKeyCol >= splitCol, activelyMousing, now);

    if (Math.random() < 0.16) {
      if (Math.random() < 0.5) this.earTwitchLeft = 1;
      else this.earTwitchRight = 1;
    }

    const midCol = layout.totalUnits * 0.5;
    const keyBias = Math.max(-1, Math.min(1, (screenKeyCol - midCol) / (layout.totalUnits * 0.34)));
    this.lastKeyBias = keyBias;
    this.typingGroovePhase += 1.22;

    let targetPoint = rawKeyPt;
    let chosen: PawState;

    if (useTail) {
      const clampedTailPt = this.getTailTargetPoint(spec);
      if (!this.catTail.active && this.catTail.reach < 0.08) {
        const hipRight = this.spinePoint(0.84, 0);
        this.catTail.tipX = hipRight.x + 126;
        this.catTail.tipY = hipRight.y - 37;
      }
      this.catTail.active = true;
      this.catTail.heldVks.add(vk);
      this.catTailHeldAt.set(vk, now);
      this.catTail.targetX = clampedTailPt.x;
      this.catTail.targetY = clampedTailPt.y;
      // Continuous typing keeps the tip planted on the keycaps: only a key that arrives after a real pause
      // gets the lift-and-slap windup, otherwise the tip would buzz at the keystroke rate.
      const sinceLastPat = now - this.catTail.patAt;
      this.catTail.patAt = now;
      if (sinceLastPat >= TAIL_PAT_WINDUP_GAP_MS) this.catTail.tapAt = now;
      this.catTail.impactSquash = 1.0;

      // Subtle playful hip shift & rock as the tail pats the chosen key!
      const tailSideSign = clampedTailPt.x >= this.catCenterX ? 1 : -1;
      this.strikeRockVel += tailSideSign * (0.95 + this.typingEnergy * 0.65);
      this.squashSpring.kick(0.95);
      this.headTiltSpring.kick(tailSideSign * 0.32);
      if (!activelyMousing) {
        this.typingSwayVel +=
          (keyBias * 1.15 + Math.cos(this.typingGroovePhase) * 0.75) *
          (0.85 + this.typingEnergy * 0.35);
      }

      if (this.showKeyBubbles) {
        const label = formatBubbleForVk(vk, spec);
        if (label) {
          this.spawnBubble(label, spec.id === 'space', clampedTailPt.x, now, clampedTailPt.y);
        }
      }
      return;
    }

    if (spec.id === 'space') {
      if (activelyMousing) {
        chosen = this.rightPaw;
      } else {
        this.lastSpacePaw = this.lastSpacePaw === 'left' ? 'right' : 'left';
        chosen = this.lastSpacePaw === 'left' ? this.leftPaw : this.rightPaw;
      }
      const spaceU = isCatFacing
        ? chosen.side === 'left'
          ? spec.uStart + spec.uWidth * 0.68
          : spec.uStart + spec.uWidth * 0.32
        : chosen.side === 'left'
          ? spec.uStart + spec.uWidth * 0.32
          : spec.uStart + spec.uWidth * 0.68;
      const rY = spec.rowY ?? spec.row;
      targetPoint = this.projectKeyboardPoint(spaceU, rY + 0.50);
    } else if (activelyMousing) {
      chosen = this.rightPaw;
    } else if (screenKeyCol < splitCol) {
      chosen = this.leftPaw;
    } else {
      chosen = this.rightPaw;
    }

    const sideSign = chosen.side === 'left' ? -1 : 1;
    this.strikeRockVel += sideSign * (1.75 + this.typingEnergy * 1.25);
    this.headTiltSpring.kick(sideSign * 0.42);
    if (!activelyMousing) {
      // Lively groove impulse: rocks head & upper body back and forth as the cat types!
      this.typingSwayVel += (keyBias * 2.1 + Math.cos(this.typingGroovePhase) * 1.65) * (0.9 + this.typingEnergy * 0.45);
    }

    const prevShoulder = this.getLiveShoulder(chosen, 0);
    if (!this.liveMotion && chosen.mode === 'poke' && Math.hypot(targetPoint.x - chosen.pos.x, targetPoint.y - chosen.pos.y) > 22) {
      chosen.smears.push({
        sx: prevShoulder.x,
        sy: prevShoulder.y,
        px: chosen.pos.x,
        py: chosen.pos.y,
        alpha: 0.28,
      });
      if (chosen.smears.length > 3) chosen.smears.shift();
    }

    if (chosen.mode === 'curled' || chosen.mode === 'idle') {
      const startPt = this.getLiveCurledPawPos(chosen, 0);
      chosen.pos = { x: startPt.x, y: startPt.y };
      chosen.vel = { x: 0, y: 0 };
    }
    const clampedTarget = this.clampToKeyboardSurface(targetPoint);
    chosen.mode = 'poke';
    chosen.target = clampedTarget;
    chosen.pokeTime = 0;
    chosen.impactSquash = 0.85;
    chosen.lastActiveAt = now;
    this.heldKeys.set(vk, {
      side: chosen.side,
      specId: spec.id,
      x: clampedTarget.x,
      y: clampedTarget.y,
      at: now,
    });

    const other = chosen.side === 'left' ? this.rightPaw : this.leftPaw;
    if (other.mode === 'idle' && !activelyMousing) {
      other.mode = 'curled';
      other.lastActiveAt = now;
    }

    if (this.showKeyBubbles) {
      const label = formatBubbleForVk(vk, spec);
      if (label) {
        this.spawnBubble(label, spec.id === 'space', targetPoint.x, now, targetPoint.y);
      }
    }
  }

  public onKeyUp(vk: number): void {
    this.heldKeys.delete(vk);
    if (this.catTail.heldVks.has(vk)) {
      this.catTail.heldVks.delete(vk);
      this.catTailHeldAt.delete(vk);
      if (this.catTail.heldVks.size === 0) {
        this.catTail.releaseAt = performance.now();
      }
    }
    if (this.privacyMode) return;
    const spec = resolveKeyByVk(vk, this.keyboardLayout);
    if (!spec) return;
    this.wakeAction();
    let stillHeldSameSpec = false;
    for (const h of this.heldKeys.values()) {
      if (h.specId === spec.id) {
        stillHeldSameSpec = true;
        break;
      }
    }
    if (!stillHeldSameSpec) {
      const anim = this.keyAnims.get(spec.id);
      if (anim) anim.pressed = false;
    }
  }

  public onGlobalMouseMove(nx: number, ny: number): void {
    const now = performance.now();
    const moveDelta = Math.hypot(nx - this.lastMouseNX, ny - this.lastMouseNY);

    // Always capture full-screen cursor position for screen-center eye tracking even when desktop mouse is hidden
    if (!this.embedded) {
      this.hasGlobalScreenCursor = true;
    }

    // Ignore 0px synthetic repeats & tiny optical-sensor micro-jitter (~3-4px; ~7-8px when napping)
    // so the sleep countdown is never silently reset and a desk bump never wakes a sleeping cat!
    const jitterThreshold = this.asleep || this.sleepAmount > 0.35 ? 0.006 : 0.0028;
    if (moveDelta < jitterThreshold) {
      return;
    }

    this.lastMouseNX = nx;
    this.lastMouseNY = ny;
    this.lastCursorEyeAt = now;

    if (!this.mouseVisible && !this.tabletActive) {
      if (!(this.asleep && this.sleepAmount > 0.92)) {
        this.wakeAmbient(now);
      }
      return;
    }

    // Ignore micro-jitter while actively typing so a tiny desk bump never hijacks the typing paw
    const typingNow = now - this.lastAnyKeyAt < 500 || this.heldKeys.size > 0;
    if (typingNow && moveDelta < 0.015) {
      return;
    }

    // Casual mouse travel uses ambient (~23 FPS) pacing unless it wakes a sleeping cat
    // or triggers laser-pointer Curious mode in update().
    this.wakeCat(now, 'abrupt', false);
    // On desktop, onGlobalMouseMove carries true full-screen 0..1 coords; on embedded web, window pointermove feeds onPointerSpeedSample directly
    if (!this.embedded) {
      this.recordPointerSpeed(nx, ny, now);
    }
    if (this.pad.enabled && !this.tabletActive) {
      this.pad.onPointerMove(nx, ny, now);
    }
    this.mouseTargetOffsetX = (nx - 0.5) * 20;
    this.mouseTargetOffsetY = (ny - 0.5) * 18;
    this.tabletTargetPenX = (Math.max(0, Math.min(1, nx)) - 0.5) * 2;
    this.tabletTargetPenY = (Math.max(0, Math.min(1, ny)) - 0.5) * 2;
    this.lastMouseMoveAt = now;

    this.leftPaw.mode = 'mouse';
    this.leftPaw.lastActiveAt = now;
  }

  getMouseButtonColors(): { left: string; right: string; middle: string } {
    const primary = this.customSkin
      ? this.customSkin.accentColor
      : this.catBreed === 'ragdoll'
          ? '#7ac7ff'
          : '#d4f044';
    const scroll = this.customSkin
      ? this.customSkin.accentSideColor
      : this.catBreed === 'ragdoll'
          ? '#4690d8'
          : '#92ba12';

    // Pick a high-contrast complementary color for RMB so Left vs Right click are unmistakable on every skin
    const isWarmAccent = /^#(f[a-f0-9][89a-c]|ff[789a-c]|e[89a-f][789a])/i.test(primary);
    const rightColor = isWarmAccent ? '#58c7ff' : '#ff7b3b';
    return { left: primary, right: rightColor, middle: scroll };
  }

  private spawnMouseBadge(button: 'left' | 'right' | 'middle', now: number): void {
    if (this.pad.enabled && !this.tabletActive) return;
    if (!this.showKeyBubbles) return;
    const colors = this.getMouseButtonColors();
    const label = button === 'left' ? 'LMB' : button === 'right' ? 'RMB' : 'MMB';
    const color = button === 'left' ? colors.left : button === 'right' ? colors.right : colors.middle;
    const mx = this.mouseBaseX + this.mouseOffsetX;
    const my = this.mouseBaseY + this.mouseOffsetY;
    // Mouse stays cat-facing in both keyboard orientations (#92): LMB = inner/+X, RMB = outer/-X
    const sideShift = button === 'left' ? 10 : button === 'right' ? -10 : 0;

    if (this.mouseBadges.length >= 2) {
      this.mouseBadges.shift();
    }
    this.mouseBadges.push({
      id: this.nextBubbleId++,
      label,
      color,
      x: Math.max(24, mx + sideShift),
      y: my - 30,
      createdAt: now,
      lifetime: 560,
    });
  }

  public onMouseDown(button: string, point?: PadPoint): void {
    if (!this.mouseVisible && !this.tabletActive) return;
    if (this.pad.enabled && !this.tabletActive) this.pad.press(point);
    const now = performance.now();
    this.wakeCat(now, 'abrupt');
    this.squashSpring.kick(1.2);
    if (button === 'left') {
      this.mouseLeftDown = true;
      this.mouseDownAt.left = now;
      this.mouseLeftPress = 1;
      this.spawnMouseBadge('left', now);
    } else if (button === 'right') {
      this.mouseRightDown = true;
      this.mouseDownAt.right = now;
      this.mouseRightPress = 1;
      this.spawnMouseBadge('right', now);
    } else if (button === 'middle') {
      this.mouseMiddleDown = true;
      this.mouseDownAt.middle = now;
      this.mouseMiddlePress = 1;
      this.spawnMouseBadge('middle', now);
    }

    this.lastMouseMoveAt = now;
    this.lastMouseClickAt = now;
    this.leftPaw.mode = 'mouse';
    this.leftPaw.impactSquash = 0.72;
    this.leftPaw.lastActiveAt = now;
  }

  public onMouseUp(button: string): void {
    if (!this.mouseVisible && !this.tabletActive) return;
    this.wakeAction();
    if (button === 'left') {
      this.mouseLeftDown = false;
      this.mouseDownAt.left = 0;
    } else if (button === 'right') {
      this.mouseRightDown = false;
      this.mouseDownAt.right = 0;
    } else if (button === 'middle') {
      this.mouseMiddleDown = false;
      this.mouseDownAt.middle = 0;
    }
  }

  public onMouseWheel(delta = 0): void {
    if (!this.mouseVisible && !this.tabletActive) return;
    const now = performance.now();
    if (this.pad.enabled && !this.tabletActive && delta !== 0) {
      this.pad.onScroll(delta, now);
    }
    this.wakeCat(now, 'abrupt');
    this.mouseScrollFlash = 1;
    this.lastMouseMoveAt = now;
    this.lastMouseClickAt = now;
    this.leftPaw.mode = 'mouse';
    this.leftPaw.lastActiveAt = now;
  }

  private resetPetStrokes(): void {
    this.lastPetCursorX = null;
    this.lastPetCursorY = null;
    this.petAnchorX = null;
    this.petAnchorY = null;
    this.petStrokeDirX = 0;
    this.petStrokeDirY = 0;
    this.petStrokeTravel = 0;
    this.petReverseTravel = 0;
    this.petStrokeCount = 0;
  }

  public onWindowCursor(relX: number, relY: number, overCat: boolean, input: 'pointer' | 'touch' = 'pointer'): void {
    const now = performance.now();
    const cursorDelta = Math.hypot(relX - this.cursorRelX, relY - this.cursorRelY);
    const hasPointerPosition = input === 'pointer';
    const effectiveOverCat = overCat;
    if (
      relX !== this.cursorRelX ||
      relY !== this.cursorRelY ||
      effectiveOverCat !== this.cursorOverCat ||
      hasPointerPosition !== this.hasPointerPosition
    ) {
      // Ambient cursor gaze runs at ~23 FPS instead of forcing 60-120 FPS redraws;
      // while deeply asleep with eyes closed and cursor outside the cat, skip waking entirely.
      if (!(this.asleep && this.sleepAmount > 0.92 && !effectiveOverCat)) {
        this.wakeAmbient(now);
      }
      if (cursorDelta > 0.0015) {
        this.lastCursorEyeAt = now;
      }
    }
    this.hasPointerPosition = hasPointerPosition;
    this.cursorRelX = relX;
    this.cursorRelY = relY;
    this.cursorOverCat = effectiveOverCat;

    if (effectiveOverCat && !this.mouseLeftDown && !this.mouseRightDown && now >= this.boopUntil) {
      const now = performance.now();
      const px = relX * this.logicalW;
      const py = relY * this.logicalH;
      if (this.lastPetCursorX !== null && this.lastPetCursorY !== null) {
        const dx = px - this.lastPetCursorX;
        const dy = py - this.lastPetCursorY;
        const dist = Math.hypot(dx, dy);
        if (dist > 1.5 && dist < 80) {
          this.lastPetMoveAt = now;
          const MIN_STROKE_PX = 14;
          const REQUIRED_STROKES = 2;

          if (this.petAnchorX === null || this.petAnchorY === null) {
            this.petAnchorX = this.lastPetCursorX;
            this.petAnchorY = this.lastPetCursorY;
          }

          if (this.petStrokeDirX === 0 && this.petStrokeDirY === 0) {
            const vx = px - this.petAnchorX;
            const vy = py - this.petAnchorY;
            const segLen = Math.hypot(vx, vy);
            if (segLen >= MIN_STROKE_PX) {
              this.petStrokeDirX = vx / segLen;
              this.petStrokeDirY = vy / segLen;
              this.petStrokeTravel = segLen;
              this.petReverseTravel = 0;
            }
          } else {
            const ux = dx / dist;
            const uy = dy / dist;
            const dot = ux * this.petStrokeDirX + uy * this.petStrokeDirY;
            if (dot >= 0.35) {
              // Continuing along the same straight pass across the cat
              this.petStrokeTravel += dist;
              this.petReverseTravel = Math.max(0, this.petReverseTravel - dist * 0.5);
            } else {
              // Reversing or curving (back-and-forth petting / circular rub)
              this.petReverseTravel += dist;
              if (this.petStrokeTravel >= MIN_STROKE_PX && this.petReverseTravel >= MIN_STROKE_PX) {
                this.petStrokeCount += 1;
                this.petStrokeDirX = ux;
                this.petStrokeDirY = uy;
                this.petStrokeTravel = this.petReverseTravel;
                this.petReverseTravel = 0;
                this.petAnchorX = this.lastPetCursorX;
                this.petAnchorY = this.lastPetCursorY;
              }
            }
          }

          // Only unlock petting energy & purring after intentional back-and-forth / circular strokes (Fixes #13)
          if (this.petStrokeCount >= REQUIRED_STROKES) {
            const zone = this.hitTestCatZoneLogical(px, py);
            if (zone === 'chin') {
              this.chinScratchEnergy = Math.min(1.4, this.chinScratchEnergy + dist * 0.018);
              this.nextHeartAt = Math.min(this.nextHeartAt, now + 180);
            } else {
              this.petEnergy = Math.min(1, this.petEnergy + dist * 0.015);
              if (this.petEnergy > 0.55) {
                this.hadHeartyPet = true;
              }
            }
            this.wakeCat(now, 'gentle');
            this.wakeAt = -10000;
            this.isCross = false;
            this.annoy = 0;
          }
        }
      } else {
        this.petAnchorX = px;
        this.petAnchorY = py;
      }
      this.lastPetCursorX = px;
      this.lastPetCursorY = py;
    } else {
      this.resetPetStrokes();
    }
  }

  // ---- Keyboard projection ----

  private projectKeyboardPoint(uCol: number, rowPos: number): Vec2 {
    const layout = getKeyboardLayout(this.keyboardLayout);
    const isCatFacing = this.keyboardOrientation === 'cat';
    const screenU = isCatFacing ? layout.totalUnits - uCol : uCol;
    const screenRow = isCatFacing ? layout.totalRows - rowPos : rowPos;

    const padX = 7;
    const padY = 6;
    const innerW = this.kbWidth - padX * 2;
    const innerH = this.kbHeight - padY * 2;
    const localX = -innerW / 2 + (screenU / layout.totalUnits) * innerW;
    const localY = -innerH / 2 + (screenRow / layout.totalRows) * innerH;

    const depthFactor = 0.94 + (screenRow / layout.totalRows) * 0.09;
    const px = localX * depthFactor;
    const py = localY;

    const cos = Math.cos(this.kbTiltRad);
    const sin = Math.sin(this.kbTiltRad);
    return {
      x: this.kbCenterX + px * cos - py * sin,
      y: this.kbCenterY + px * sin + py * cos,
    };
  }

  private getKeyWorldCenter(spec: KeySpec): Vec2 {
    const layout = getKeyboardLayout(this.keyboardLayout);
    const isCatFacing = this.keyboardOrientation === 'cat';
    const uClamped = Math.max(0.65, Math.min(layout.totalUnits - 0.65, spec.uStart + spec.uWidth * 0.5));
    const rY = spec.rowY ?? spec.row;
    const rSpan = spec.rowSpan ?? 1;
    let rowPos = rY + rSpan * 0.5;
    if (isCatFacing && rY <= 0.1) {
      rowPos = rY + 0.68;
    } else if (!isCatFacing && rY + rSpan >= layout.totalRows - 0.1) {
      rowPos = rY + rSpan - (rSpan < 1 ? rSpan / 2 : 0.68);
    }
    return this.projectKeyboardPoint(uClamped, rowPos);
  }

  private clampToKeyboardSurface(pt: Vec2): Vec2 {
    // Transform into keyboard-local space and clamp so the plump paw pad NEVER extends past the keyboard bezel!
    const dx = pt.x - this.kbCenterX;
    const dy = pt.y - this.kbCenterY;
    const cos = Math.cos(-this.kbTiltRad);
    const sin = Math.sin(-this.kbTiltRad);
    const lx = dx * cos - dy * sin;
    const ly = dx * sin + dy * cos;

    const maxX = this.kbWidth * 0.5 - 15;
    const minY = -this.kbHeight * 0.5 + 8;
    const maxY = this.kbHeight * 0.5 - 14;
    const cx = Math.max(-maxX, Math.min(maxX, lx));
    const cy = Math.max(minY, Math.min(maxY, ly));

    const rcos = Math.cos(this.kbTiltRad);
    const rsin = Math.sin(this.kbTiltRad);
    return {
      x: this.kbCenterX + cx * rcos - cy * rsin,
      y: this.kbCenterY + cx * rsin + cy * rcos,
    };
  }

  private spawnBubble(label: string, isSpace: boolean, keyX: number, now: number, keyY: number): void {
    if (this.liveMotion) {
      // Lively: a few short-lived bubbles popping straight up from the struck key
      if (this.bubbles.length >= 3) this.bubbles.shift();
      const x = Math.max(16, Math.min(this.logicalW - 16, keyX));
      const y = keyY - 34;
      this.bubbles.push({
        id: this.nextBubbleId++,
        label,
        isSpace,
        x,
        targetX: x,
        y: y + 5,
        targetY: y,
        rot: ((Math.random() - 0.5) * 3 * Math.PI) / 180,
        createdAt: now,
        lifetime: 700,
      });
      this.layoutBubbles();
      return;
    }
    if (this.bubbles.length >= 6) {
      this.bubbles.shift();
    }
    const minX = this.keyboardLayout === '108' ? 145 : this.keyboardLayout === '98' ? 136 : 125;
    const maxX = this.logicalW - 105;
    const baseX = Math.max(minX, Math.min(maxX, keyX * 0.45 + this.kbCenterX * 0.55));
    const staggerY = 258 + ((this.nextBubbleId % 3) - 1) * 10 + (Math.random() - 0.5) * 6;
    this.bubbles.push({
      id: this.nextBubbleId++,
      label,
      isSpace,
      x: baseX,
      targetX: baseX,
      y: 292,
      targetY: staggerY,
      rot: ((Math.random() - 0.5) * 4.5 * Math.PI) / 180,
      createdAt: now,
      lifetime: 940,
    });
    this.layoutBubbles();
  }

  private layoutBubbles(): void {
    const count = this.bubbles.length;
    if (count === 0) return;

    const widths = this.bubbles.map((b) => (b.isSpace ? 40 : Math.max(25, b.label.length * 7.5 + 14)));
    if (this.liveMotion) {
      // Only nudge a bubble sideways off the ones spawned before it
      for (let i = 1; i < count; i++) {
        const bi = this.bubbles[i];
        for (let j = 0; j < i; j++) {
          const bj = this.bubbles[j];
          const minGap = (widths[i] + widths[j]) * 0.5 + 2;
          const dx = bi.targetX - bj.targetX;
          if (Math.abs(dx) < minGap && Math.abs(bi.targetY - bj.targetY) < 24) {
            bi.targetX = bj.targetX + (dx < 0 ? -minGap : minGap);
          }
        }
        bi.targetX = Math.max(16, Math.min(this.logicalW - 16, bi.targetX));
      }
      return;
    }
    const gap = 3.5;
    const totalW = widths.reduce((a, b) => a + b, 0) + gap * (count - 1);
    const anchor = this.kbCenterX + 12;
    const leftBound = this.keyboardLayout === '108' ? 140 : this.keyboardLayout === '98' ? 133 : 126;
    const rightBound = this.logicalW - 82;
    let cursor = Math.max(leftBound, Math.min(rightBound - totalW, anchor - totalW * 0.5));

    for (let i = 0; i < count; i++) {
      const w = widths[i];
      this.bubbles[i].targetX = cursor + w * 0.5;
      cursor += w + gap;
    }
  }

  // ---- Simulation update ----

  private update(dt: number, now: number): void {
    this.elapsed += dt;

    // Cross-platform lost-MouseUp safety fallback (Fixes #4 on macOS/web; Windows also reconciles via GetAsyncKeyState)
    const MOUSE_STUCK_FALLBACK_MS = 10_000;
    const lastMouseActivity = Math.max(this.lastMouseMoveAt, this.lastMouseClickAt);
    if (
      this.mouseLeftDown &&
      now - Math.max(lastMouseActivity, this.mouseDownAt.left) > MOUSE_STUCK_FALLBACK_MS
    ) {
      this.mouseLeftDown = false;
      this.mouseDownAt.left = 0;
    }
    if (
      this.mouseRightDown &&
      now - Math.max(lastMouseActivity, this.mouseDownAt.right) > MOUSE_STUCK_FALLBACK_MS
    ) {
      this.mouseRightDown = false;
      this.mouseDownAt.right = 0;
    }
    if (
      this.mouseMiddleDown &&
      now - Math.max(lastMouseActivity, this.mouseDownAt.middle) > MOUSE_STUCK_FALLBACK_MS
    ) {
      this.mouseMiddleDown = false;
      this.mouseDownAt.middle = 0;
    }

    // Cross-platform lost-KeyUp safety fallback (Fixes #3)
    const KEY_HOLD_STALE_MS = 15_000;
    for (const [vk, held] of this.heldKeys) {
      if (now - held.at > KEY_HOLD_STALE_MS) {
        this.heldKeys.delete(vk);
        const anim = this.keyAnims.get(held.specId);
        if (anim) anim.pressed = false;
      }
    }
    for (const [vk, heldAt] of this.catTailHeldAt) {
      if (now - heldAt > KEY_HOLD_STALE_MS) {
        this.catTailHeldAt.delete(vk);
        this.catTail.heldVks.delete(vk);
        if (this.catTail.heldVks.size === 0) {
          this.catTail.releaseAt = now;
        }
      }
    }

    if (this.petStrokeCount > 0 && now - this.lastPetMoveAt > 2200) {
      this.resetPetStrokes();
    }

    const mLerp = 1 - Math.exp(-28 * dt);
    this.mouseOffsetX += (this.mouseTargetOffsetX - this.mouseOffsetX) * mLerp;
    this.mouseOffsetY += (this.mouseTargetOffsetY - this.mouseOffsetY) * mLerp;
    if (!this.mouseLeftDown && this.mouseLeftPress > 0) {
      this.mouseLeftPress = Math.max(0, this.mouseLeftPress - dt * 5.8);
    }
    if (!this.mouseRightDown && this.mouseRightPress > 0) {
      this.mouseRightPress = Math.max(0, this.mouseRightPress - dt * 5.8);
    }
    if (!this.mouseMiddleDown && this.mouseMiddlePress > 0) {
      this.mouseMiddlePress = Math.max(0, this.mouseMiddlePress - dt * 5.8);
    }
    this.mouseScrollFlash = Math.max(0, this.mouseScrollFlash - dt * 4.5);
    this.mouseBadges = this.mouseBadges.filter((b) => now - b.createdAt < b.lifetime);

    while (this.recentKeyTimes.length > 0 && now - this.recentKeyTimes[0] > 950) {
      this.recentKeyTimes.shift();
    }
    const targetTypingEnergy = Math.min(1, this.recentKeyTimes.length / 7);
    this.typingEnergy += (targetTypingEnergy - this.typingEnergy) * (1 - Math.exp(-9 * dt));

    const isTypingRecently =
      now - this.lastAnyKeyAt < 650 ||
      this.heldKeys.size > 0 ||
      this.catTail.heldVks.size > 0;

    // 1) Alive cat emotional states: sleep (loaf + Zzz), curious (laser-pointer eyes), annoy -> cross (airplane ears + tail desk-thump),
    //    rich idle vignettes (doze, yawn, stretch, groom, knead), scruffed drag, boop, chin scratch & tail poke!
    // Keep Edge-Peek docked during password privacy mode so the cat simply closes its eyes in place instead of jumping out to cover them.
    const previewWanted = this.peekPreviewEdge !== 'none';
    const scruffWanted = !this.privacyMode && !previewWanted && (this.isDragging || now < this.scruffDemoUntil);
    const peekWanted = previewWanted || (this.peekEdge !== 'none' && !scruffWanted);
    const peekGoal = previewWanted ? 0.90 : peekWanted ? 1.0 : 0.0;
    this.peekAmount = Math.max(0, Math.min(1.06, this.peekSpring.step(peekGoal, dt)));
    const peekClamped = Math.min(1, this.peekAmount);
    const peekHoverWanted = (peekWanted && !this.privacyMode && this.cursorOverCat) || previewWanted ? 1 : 0;
    this.peekHover = Math.max(0, Math.min(1, this.peekHoverSpring.step(peekHoverWanted, dt)));
    this.peekTransform = this.computePeekTransform2D();
    const wasScruffDemo = !this.isDragging && this.scruffDemoUntil > 0 && now >= this.scruffDemoUntil;
    if (wasScruffDemo) {
      this.scruffDemoUntil = -10000;
      if (this.scruffAmount > 0.25) {
        this.onScruffLand(now);
      }
    }
    this.scruffAmount = Math.max(0, Math.min(1.12, this.scruffSpring.step(scruffWanted ? 1 : 0, dt)));
    const scruffClamped = Math.min(1, this.scruffAmount);
    const scruffTargetSwing = scruffWanted
      ? Math.max(-2.0, Math.min(2.0, -this.scruffDragVelX * 1.05 + Math.sin(this.elapsed * 3.9) * (now < this.scruffDemoUntil ? 1.05 : 0.44)))
      : 0;
    this.scruffSwing = Math.max(-2.2, Math.min(2.2, this.scruffSwingSpring.step(scruffTargetSwing, dt)));
    this.scruffDragVelX *= Math.exp(-5.5 * dt);

    // Scruff-shake dizzy state (spinning spiral eyes + drunken sway + orbiting stars + recovery head-shake!)
    const dizzyActive = !this.privacyMode && now < this.dizzyUntil;
    this.dizzyAmount += ((dizzyActive ? 1 : 0) - this.dizzyAmount) * (1 - Math.exp(-(dizzyActive ? 14 : 5.5) * dt));
    if (this.dizzyAmount < 0.004 && !dizzyActive) this.dizzyAmount = 0;
    if (this.dizzyAmount > 0.004) {
      this.dizzyPhase = (this.dizzyPhase + dt * (7.2 + this.dizzyAmount * 3.6 + Math.abs(this.scruffSwing) * 2.1)) % (Math.PI * 2);
      this.dizzyWobblePhase = (this.dizzyWobblePhase + dt * 4.4) % (Math.PI * 2);
      this.dizzyStarPhase = (this.dizzyStarPhase + dt * 3.4) % (Math.PI * 2);
    }

    // Nose Boop cross-eyed recoil + tiny kitten sneeze puff
    const boopActive = !this.privacyMode && !scruffWanted && now < this.boopUntil;
    const boopElapsed = boopActive ? (now - this.boopStartAt) / 1000 : -1;
    const targetBoop = boopActive ? 1 : 0;
    this.boopAmount += (targetBoop - this.boopAmount) * (1 - Math.exp(-(boopActive ? 18 : 8) * dt));
    if (this.boopAmount < 0.004 && !boopActive) this.boopAmount = 0;
    this.boopCrossEye =
      boopActive && boopElapsed >= 0 && boopElapsed < 1.62
        ? Math.sin(Math.min(1, boopElapsed / 0.08) * (Math.PI * 0.5)) * (1 - Math.max(0, (boopElapsed - 1.18) / 0.44))
        : 0;
    // K36 butterfly on the nose; last frame's value, as the scene steps later in update()
    this.boopCrossEye = Math.max(this.boopCrossEye, this.sceneCrossEye);
    if (boopActive && boopElapsed >= 0.42 && !this.boopSneezeFired) {
      this.boopSneezeFired = true;
      this.squashSpring.kick(2.6);
      const headPt = this.spinePoint(0.24, 0);
      for (const s of [-1, 0, 1] as const) {
        this.fxParticles.push({
          kind: 'sneeze',
          x: headPt.x + this.faceTurnX * 0.7 + s * 7,
          y: headPt.y + 14,
          vx: s * 46 + (Math.random() - 0.5) * 14,
          vy: 12 + Math.random() * 14,
          size: 7.5 - Math.abs(s) * 1.4,
          createdAt: now,
          lifetime: 380,
        });
      }
    }
    this.boopShake =
      boopActive && boopElapsed >= 0.42 && boopElapsed < 0.84
        ? Math.sin((boopElapsed - 0.42) * 44) * 0.20 * (1 - (boopElapsed - 0.42) / 0.42)
        : 0;

    // Chin scratch energy + warm floating hearts
    this.chinScratchEnergy = Math.max(
      0,
      this.chinScratchEnergy - dt * (this.cursorOverCat ? 0.20 : 0.95),
    );
    const chinActive = !this.privacyMode && !this.isCross && !scruffWanted && this.chinScratchEnergy > 0.22;
    this.chinAmount += ((chinActive ? 1 : 0) - this.chinAmount) * (1 - Math.exp(-10 * dt));
    if (this.chinAmount < 0.004 && !chinActive) this.chinAmount = 0;
    if (chinActive && this.chinAmount > 0.42 && now >= this.nextHeartAt) {
      this.nextHeartAt = now + 440 + Math.random() * 240;
      const headPt = this.spinePoint(0.24, 0);
      const side = Math.random() < 0.5 ? -1 : 1;
      this.fxParticles.push({
        kind: 'heart',
        x: headPt.x + side * (36 + Math.random() * 14),
        y: headPt.y + 4 + Math.random() * 10,
        vx: side * 8,
        vy: -32 - Math.random() * 12,
        size: 12 + Math.random() * 3,
        createdAt: now,
        lifetime: 1450,
      });
    }

    // Tail poke recoil + suspicious side glance + synced "老吴~" angry yowl mouth envelope
    this.tailRecoil = Math.max(0, Math.min(1.2, this.tailRecoilSpring.step(0, dt)));
    const tailGlanceNow = !this.privacyMode && !this.isCross && !scruffWanted && now < this.tailGlanceUntil;
    this.tailGlanceAmount += ((tailGlanceNow ? 1 : 0) - this.tailGlanceAmount) * (1 - Math.exp(-12 * dt));
    if (this.tailGlanceAmount < 0.004 && !tailGlanceNow) this.tailGlanceAmount = 0;
    const tailYowlSample =
      !this.privacyMode && !scruffWanted && !boopActive && !dizzyActive
        ? sampleTailYowlMouth((now - this.tailYowlStartAt) / 1000)
        : { open: 0, width: 1 };
    this.tailYowlAmount += (tailYowlSample.open - this.tailYowlAmount) * (1 - Math.exp(-38 * dt));
    if (this.tailYowlAmount < 0.004 && tailYowlSample.open <= 0) this.tailYowlAmount = 0;
    this.tailYowlWidth += (tailYowlSample.width - this.tailYowlWidth) * (1 - Math.exp(-28 * dt));

    const { yawnStartMs, dozeStartMs, sleepAfterMs } = this.idleMilestonesMs();
    const idleMs = now - this.lastInputAt;
    const blockingSleep =
      scruffWanted ||
      dizzyActive ||
      peekWanted ||
      boopActive ||
      chinActive ||
      this.petEnergy >= 0.15 ||
      (this.pad.enabled && this.pad.points.length > 0) ||
      (this.idleAct !== null && ['doze', 'yawn', 'stretch', 'groom', 'knead', 'butterfly', 'pushKeyboard'].includes(this.idleAct.kind));
    if (!this.privacyMode && !this.asleep && !blockingSleep && idleMs > sleepAfterMs) {
      this.asleep = true;
      this.isCross = false;
      this.idleAct = null;
      this.nextZAt = now + 900;
    }
    const wantSleep = this.asleep && !this.privacyMode && !scruffWanted ? 1 : 0;
    this.sleepAmount += (wantSleep - this.sleepAmount) * (1 - Math.exp(-(wantSleep ? 1.5 : 6.5) * dt));
    if (this.sleepAmount < 0.002 && !wantSleep) this.sleepAmount = 0;

    // Phase-integrated breath & tail drift oscillators: varying frequency smoothly NEVER chirps or jitters after long uptime!
    const breathFreq = 2.1 - this.sleepAmount * 0.95;
    this.breathPhase = (this.breathPhase + dt * breathFreq) % (Math.PI * 2);
    const tailDriftFreq = 0.9 + this.typingEnergy * 1.4 + 1.6 * this.sceneExcite;
    this.tailDriftPhase = (this.tailDriftPhase + dt * tailDriftFreq) % (Math.PI * 2);

    // Fast pointer speed over last 220ms triggers Curious (laser-pointer big round eyes!)
    // Never false-trigger Curious while grumpy (isCross), scruffed, booped or actively typing!
    while (this.pointerSamples.length > 0 && now - this.pointerSamples[0].t > 220) {
      this.pointerSamples.shift();
    }
    const pointerSpeed =
      this.pointerSamples.reduce((acc, s) => acc + s.dist, 0) / 0.22;
    const canTriggerCurious =
      !this.asleep &&
      !this.privacyMode &&
      !this.isCross &&
      !scruffWanted &&
      !boopActive &&
      !chinActive &&
      now - this.lastAnyKeyAt > 900;
    if (canTriggerCurious && this.pointerSamples.length >= 4 && pointerSpeed > 0.92) {
      // New episode (not one still fading out): switch to another eye look
      if (now >= this.curiousUntil && this.curiousAmount < 0.1) this.curiousLook = pickCuriousLook(this.curiousLook);
      this.curiousUntil = Math.max(this.curiousUntil, now + 2200);
    }
    const curiousNow =
      !this.asleep &&
      !this.privacyMode &&
      !this.isCross &&
      !scruffWanted &&
      !boopActive &&
      now < this.curiousUntil;
    this.curiousAmount = Math.max(0, Math.min(1.2, this.curiousSpring.step(curiousNow ? 1 : 0, dt)));
    const curiousClamped = Math.min(1, this.curiousAmount);

    // Annoyance accumulates from sustained furious typing (> ANNOY_TYPING_CPS) or key mashing (in onKeyDown), cools down after 2.2s quiet
    const annoyFlip = this.annoyance.step(now, dt, this.recentKeyTimes, now - this.lastAnyKeyAt, this.privacyMode || this.asleep || scruffWanted);
    if (annoyFlip === 'cross') {
      this.crossHuffDir = this.cursorRelX >= 0.5 ? -1 : 1;
      this.thumpPhase = 0;
      this.curiousUntil = -10000;
      this.idleAct = null;
    }
    // Moving the mouse never cancels grumpy mode; only cooling down naturally (or demo button) clears it
    const crossTarget = this.isCross ? 1 : 0;
    this.crossAmount = Math.max(0, Math.min(1, this.crossSpring.step(crossTarget, dt)));

    // Track hearty petting end -> naturally rewards user with cozy biscuit kneading!
    if (this.hadHeartyPet && this.petEnergy < 0.14 && this.petEndedAt < now - 8000) {
      this.petEndedAt = now;
    }

    // K36 idle scenes: a mood, petting, pointer play, privacy or sleep ends one at once (keyboard back home);
    // the next starts at sceneNextAt if nothing blocks it and it can end SCENE_YAWN_MARGIN_MS before the yawn.
    if (this.sceneState || (!this.idleAct && now >= this.sceneNextAt)) {
      const sceneBlocked =
        this.privacyMode ||
        this.asleep ||
        this.isCross ||
        boopActive ||
        chinActive ||
        dizzyActive ||
        scruffWanted ||
        this.petEnergy >= 0.15 ||
        peekWanted ||
        curiousNow ||
        this.isDragging ||
        this.reducedMotion.matches;
      if (this.sceneState) {
        const sceneAct = this.idleAct?.kind === 'butterfly' || this.idleAct?.kind === 'pushKeyboard';
        if (sceneBlocked || !sceneAct) this.endScene(true);
      } else if (!sceneBlocked) {
        const keyboardOk = !this.kbAway && !this.gamepadActive && this.peekAmount < 0.78;
        const plan = planScene(yawnStartMs - SCENE_YAWN_MARGIN_MS - idleMs, keyboardOk, Math.random(), Math.random(), Math.random());
        // Two small acts in the gap; after the last scene (or with no room for one) the last two come before the yawn.
        const yawnAt = this.lastInputAt + yawnStartMs;
        if (!plan) {
          this.sceneNextAt = Infinity;
          this.smallActAt = smallActTimes(now, yawnAt);
        } else {
          this.idleAct = { kind: plan.kind, t0: now, dur: plan.len, side: 1 };
          this.sceneState = {};
          const end = now + plan.len;
          const last = ++this.bigScenes >= BIG_SCENES_MAX;
          this.sceneNextAt = last ? Infinity : end + plan.gap;
          this.smallActAt = smallActTimes(end, last ? yawnAt : end + plan.gap);
        }
      }
    }
    this.stepScene(now, dt);

    // Idle fidgets & feline life vignettes (tilt, ear, slowBlink, look, tail + doze, yawn, stretch, groom, knead!)
    if (this.idleAct && now > this.idleAct.t0 + this.idleAct.dur) {
      // A scene's natural end leaves a keyboard that fell away until the next input
      if (this.sceneState) this.endScene(false);
      else this.idleAct = null;
    }
    if (
      !this.idleAct &&
      !this.asleep &&
      !this.privacyMode &&
      !scruffWanted &&
      !peekWanted &&
      !boopActive &&
      !chinActive &&
      this.petEnergy < 0.15 &&
      !this.isCross &&
      !curiousNow
    ) {
      if (this.hadHeartyPet && now - this.petEndedAt > 1200 && now - this.petEndedAt < 6000) {
        this.hadHeartyPet = false;
        this.idleAct = { kind: 'knead', t0: now, dur: 3800, side: 1 };
        this.kneadPhase = 0;
        this.nextIdleActAt = now + 5600;
        this.wakeAmbient(now);
      } else if (!this.dozeDoneThisIdle && idleMs > dozeStartMs && idleMs < sleepAfterMs - 1500) {
        this.dozeDoneThisIdle = true;
        this.dozeJoltFired = false;
        this.idleAct = { kind: 'doze', t0: now, dur: 3500, side: Math.random() < 0.5 ? -1 : 1 };
        this.nextIdleActAt = now + 4800;
        this.wakeAmbient(now);
      } else if (!this.yawnDoneThisIdle && idleMs > yawnStartMs && idleMs < dozeStartMs) {
        this.yawnDoneThisIdle = true;
        this.idleAct = { kind: 'yawn', t0: now, dur: 2500, side: Math.random() < 0.5 ? -1 : 1 };
        this.nextIdleActAt = now + 4200;
        this.wakeAmbient(now);
      } else if (
        this.embedded
          ? now >= this.nextIdleActAt && idleMs > 2600
          : this.smallActAt.length > 0 && now >= this.smallActAt[0]
      ) {
        let kind: IdleFidget['kind'];
        if (this.embedded) {
          const pool: IdleFidget['kind'][] =
            idleMs > 7500
              ? ['tilt', 'ear', 'slowBlink', 'look', 'tail', 'groom', 'groom', 'stretch', 'knead', 'yawn']
              : ['tilt', 'tilt', 'ear', 'slowBlink', 'look', 'tail'];
          kind = pool[Math.floor(Math.random() * pool.length)];
        } else {
          // The desktop's idle rhythm: the next slot, the next act in turn
          this.smallActAt.shift();
          kind = SMALL_ACTS[this.smallActN++ % SMALL_ACTS.length];
        }
        const durMap: Record<IdleFidget['kind'], number> = {
          tilt: 1900,
          ear: 460,
          slowBlink: 1450,
          look: 2100,
          tail: 1100,
          doze: 3500,
          yawn: 2500,
          stretch: 2700,
          groom: 3400,
          knead: 3800,
          // never in the pool: update() plans scenes with planScene
          butterfly: SCENE_MIN_MS,
          pushKeyboard: SCENE_MIN_MS,
        };
        this.dozeJoltFired = false;
        this.groomSparkleSpawned = false;
        this.kneadPhase = 0;
        this.idleAct = {
          kind,
          t0: now,
          dur: durMap[kind],
          side: Math.random() < 0.5 ? -1 : 1,
        };
        this.nextIdleActAt = now + durMap[kind] + 3200 + Math.random() * 4400;
        this.wakeAmbient(now);
      }
    }
    const act = this.idleAct;
    const actU = act ? Math.max(0, Math.min(1, (now - act.t0) / act.dur)) : 0;
    const smoothstep = (a: number, b: number, x: number) => {
      const t = Math.max(0, Math.min(1, (x - a) / (b - a)));
      return t * t * (3 - 2 * t);
    };
    const actEnv = act ? smoothstep(0, 0.25, actU) * (1 - smoothstep(0.7, 1, actU)) : 0;

    // Drive rich idle vignette continuous envelopes
    let targetDozeLid = 0;
    let targetDozeNod = 0;
    let targetYawn = 0;
    let targetStretch = 0;
    let targetGroom = 0;
    let targetGroomLick = 0;
    let targetEarPressL = 0;
    let targetEarPressR = 0;
    let targetKnead = 0;
    let groomHeadBob = 0;
    let groomHeadTilt = 0;
    let dozeTilt = 0;

    if (act && act.kind === 'doze') {
      if (actU < 0.54) {
        const p = actU / 0.54;
        // Two sleepy head-dips getting heavier before snapping awake!
        const dipWave = p < 0.42 ? Math.sin((p / 0.42) * Math.PI) * 0.45 : smoothstep(0.38, 1.0, p);
        targetDozeLid = Math.min(0.86, 0.25 + dipWave * 0.65);
        targetDozeNod = dipWave;
        dozeTilt = act.side * 0.14 * dipWave;
      } else {
        if (!this.dozeJoltFired) {
          this.dozeJoltFired = true;
          this.squashSpring.kick(-2.2);
          this.headTiltSpring.kick(-act.side * 1.6);
          this.earPerkSpring.kick(2.6);
          this.earTwitchLeft = 1;
          this.earTwitchRight = 1;
        }
        const post = (actU - 0.54) / 0.46;
        // Wide awake startled glance left/right, then soft sleepy blink at end
        targetDozeLid = post > 0.72 ? Math.sin(((post - 0.72) / 0.28) * Math.PI) * 0.75 : 0;
        targetDozeNod = -0.18 * (1 - smoothstep(0, 0.35, post));
        dozeTilt = -act.side * 0.12 * Math.sin(Math.min(1, post / 0.55) * Math.PI);
      }
    } else if (act && act.kind === 'yawn') {
      targetYawn = smoothstep(0.06, 0.34, actU) * (1 - smoothstep(0.68, 0.94, actU));
      if (actU > 0.82 && actU < 0.96) {
        // Cute tiny post-yawn satisfaction shiver
        dozeTilt = Math.sin((actU - 0.82) * 58) * 0.08 * (1 - (actU - 0.82) / 0.14);
      }
    } else if (act && act.kind === 'stretch') {
      targetStretch = smoothstep(0.06, 0.28, actU) * (1 - smoothstep(0.74, 0.96, actU));
    } else if (act && act.kind === 'groom') {
      targetGroom = smoothstep(0.0, 0.14, actU) * (1 - smoothstep(0.86, 1.0, actU));
      if (actU >= 0.12 && actU < 0.44) {
        // 2 rhythmic paw licks
        const lp = ((actU - 0.12) / 0.32) * 2;
        const beat = Math.sin((lp % 1) * Math.PI);
        targetGroomLick = beat;
        groomHeadBob = beat * 0.45;
        groomHeadTilt = act.side * 0.13;
      } else if (actU >= 0.44 && actU < 0.84) {
        // 2 sweeping face-wash wipes pressing the same-side ear softly down!
        const wp = ((actU - 0.44) / 0.40) * 2;
        const frac = wp % 1;
        const earContact = Math.sin(smoothstep(0.18, 0.78, frac) * Math.PI);
        if (act.side < 0) targetEarPressL = earContact;
        else targetEarPressR = earContact;
        groomHeadTilt = act.side * (-0.10 + Math.sin(frac * Math.PI) * 0.18);
      } else if (actU >= 0.84 && !this.groomSparkleSpawned) {
        this.groomSparkleSpawned = true;
        const headPt = this.spinePoint(0.24, 0);
        for (const k of [0, 1]) {
          this.fxParticles.push({
            kind: 'sparkle',
            x: headPt.x + act.side * (34 + k * 14),
            y: headPt.y - 10 + k * 16,
            vx: act.side * (10 + k * 6),
            vy: -18 - k * 8,
            size: 10 - k * 2,
            createdAt: now,
            lifetime: 640,
          });
        }
      }
    } else if (act && act.kind === 'knead') {
      targetKnead = smoothstep(0.0, 0.14, actU) * (1 - smoothstep(0.84, 1.0, actU));
      this.kneadPhase += dt * 4.4;
    }

    const vigLerp = 1 - Math.exp(-12 * dt);
    this.dozeLidClose += (targetDozeLid - this.dozeLidClose) * vigLerp;
    this.dozeNod += (targetDozeNod - this.dozeNod) * (1 - Math.exp(-9 * dt));
    this.yawnAmount += (targetYawn - this.yawnAmount) * vigLerp;
    this.stretchAmount += (targetStretch - this.stretchAmount) * (1 - Math.exp(-8 * dt));
    this.groomAmount += (targetGroom - this.groomAmount) * vigLerp;
    this.groomLickAmount += (targetGroomLick - this.groomLickAmount) * (1 - Math.exp(-18 * dt));
    this.groomEarPressLeft += (targetEarPressL - this.groomEarPressLeft) * (1 - Math.exp(-16 * dt));
    this.groomEarPressRight += (targetEarPressR - this.groomEarPressRight) * (1 - Math.exp(-16 * dt));
    this.kneadAmount += (targetKnead - this.kneadAmount) * (1 - Math.exp(-9 * dt));

    // 2) Staggered 240Hz spring posture (body & hunch follow a beat behind head & eyes!)
    const peekCalm = 1 - peekClamped;
    const targetHunch = scruffClamped > 0.1 || peekWanted
      ? 0
      : isTypingRecently
        ? this.liveMotion
          ? 0.85 + this.typingEnergy * 0.15
          : 0.45 + this.typingEnergy * 0.55
        : curiousClamped * 0.28 + groomHeadBob * 0.52 + this.kneadAmount * 0.24 + this.sceneCrouch;
    // Lively: crouch on the first key and settle quickly
    this.hunchSpring.hz = this.liveMotion ? 3.2 : 2.0;
    this.hunchSpring.damping = this.liveMotion ? 0.8 : 0.68;
    this.typingHunch = Math.max(0, Math.min(1.2, this.hunchSpring.step(targetHunch * peekCalm, dt)));
    this.squashSpring.step(
      (this.sleepAmount * 0.35 -
        curiousClamped * 0.25 -
        this.yawnAmount * 0.30 -
        this.stretchAmount * 0.38 -
        scruffClamped * 0.28) *
        peekCalm,
      dt,
    );

    const rockAcc = -this.strikeRock * 140 - this.strikeRockVel * 14;
    this.strikeRockVel += rockAcc * dt;
    this.strikeRock = Math.max(-1, Math.min(1, this.strikeRock + this.strikeRockVel * dt));

    this.bodyBob = Math.max(0, this.bodyBob - dt * 11.5);
    this.kbBounce = Math.max(0, this.kbBounce - dt * 15);

    // Playful left-right body & head groove sway during pure typing (damped cleanly while peeking so head stays centered between paws!)
    const pureTypingActive = !peekWanted && isTypingRecently && this.leftPaw.mode !== 'mouse';
    if (pureTypingActive) {
      this.typingGroovePhase += dt * (4.8 + this.typingEnergy * 5.2);
    }
    const grooveWave = Math.sin(this.typingGroovePhase) * (0.58 + this.typingEnergy * 0.44);
    const kneadSway = this.kneadAmount > 0.05 ? Math.sin(this.kneadPhase) * 0.22 * this.kneadAmount : 0;
    const targetTypingSway = peekWanted
      ? 0
      : pureTypingActive
        ? Math.max(-1.1, Math.min(1.1, grooveWave * 0.72 + this.lastKeyBias * 0.55))
        : this.leftPaw.mode === 'mouse' && isTypingRecently
          ? Math.sin(this.typingGroovePhase) * 0.16
          : kneadSway;
    const swayAcc = (targetTypingSway * peekCalm - this.typingSway) * 118 - this.typingSwayVel * 12.5;
    this.typingSwayVel += swayAcc * dt;
    this.typingSway = Math.max(-1.2, Math.min(1.2, this.typingSway + this.typingSwayVel * dt));

    // Measured spine-shear lean via 240Hz spring (1.9 Hz -> organic weighty follow-through!)
    let targetLean = 0;
    if (!peekWanted && this.leftPaw.mode === 'mouse') {
      const mouseSweepBias = (this.mouseOffsetX / 18) * 0.22;
      targetLean = this.rightPaw.mode === 'poke'
        ? -0.52 + mouseSweepBias
        : -0.96 + mouseSweepBias;
    } else if (!peekWanted && this.catTail.reach > 0.05) {
      const tailDir = Math.max(-1, Math.min(1, (this.catTail.tipX - this.catCenterX) / (this.kbWidth * 0.5)));
      targetLean = tailDir * 0.14 * this.catTail.reach;
    }
    this.spineLean = this.spineLeanSpring.step(targetLean * peekCalm, dt);

    // Screen-center gaze basis on desktop (prevents cats parked in a screen corner from
    // permanently rolling their eyes toward the opposite corner!), smoothly blending into local
    // window eye contact whenever the cursor approaches or hovers over the pet itself.
    const eyeRefRelX = this.catCenterX / this.logicalW;
    const eyeRefRelY = (this.catTopY + 0.24 * this.catHeight) / this.logicalH;
    const localDx = this.cursorRelX - eyeRefRelX;
    const localDy = this.cursorRelY - eyeRefRelY;
    const localGx = Math.tanh(localDx * 2.15);
    const localGy = Math.tanh(localDy * 2.05);
    let gx = localGx;
    let gy = localGy;
    if (this.eyeGazeMode === 'screen' && this.hasGlobalScreenCursor && !this.embedded) {
      const screenDx = Math.max(-1, Math.min(1, (this.lastMouseNX - 0.5) * 2));
      const screenDy = Math.max(-1, Math.min(1, (this.lastMouseNY - 0.5) * 2));
      const screenGx = Math.tanh(screenDx * 1.15);
      const screenGy = Math.tanh(screenDy * (screenDy < 0 ? 0.85 : 1.05));
      const localDist = Math.hypot(localDx, localDy);
      const localBlend = this.cursorOverCat ? 1 : 1 - smoothstep(0.38, 0.82, localDist);
      gx = screenGx * (1 - localBlend) + localGx * localBlend;
      gy = screenGy * (1 - localBlend) + localGy * localBlend;
    }

    const wakeElapsed = (now - this.wakeAt) / 1000;
    const wakeShake =
      wakeElapsed >= 0 && wakeElapsed < 0.55
        ? Math.sin(wakeElapsed * 36) * 0.18 * (1 - wakeElapsed / 0.55)
        : 0;
    const fidgetTilt = act && act.kind === 'tilt' ? act.side * 0.19 * actEnv : 0;
    // Continuous smooth head cock when curious (never snaps left/right across dx=0!)
    const curiousCock = curiousClamped * 0.16 * gx;
    const sleepTilt = this.sleepAmount * 0.08;
    const chinSway = this.chinAmount > 0.05 ? Math.sin(this.elapsed * 3.4) * 0.10 * this.chinAmount : 0;
    const scruffTilt = -scruffClamped * this.scruffSwing * 0.16;
    const dizzyPost = this.dizzyAmount * (1 - scruffClamped * 0.55);
    const dizzySway = dizzyPost > 0.01 ? Math.sin(this.dizzyWobblePhase) * 0.21 * dizzyPost : 0;
    const dizzyRemMs = this.dizzyUntil - now;
    const dizzyRecoveryShake =
      !scruffWanted && this.dizzyAmount > 0.12 && dizzyRemMs > 0 && dizzyRemMs < 420
        ? Math.sin((1 - dizzyRemMs / 420) * Math.PI * 6) * 0.24 * (dizzyRemMs / 420)
        : 0;
    const desiredHeadTilt =
      this.typingSway * 0.18 +
      this.typingHunch * (this.strikeRock * 0.065 - 0.02) +
      this.spineLean * 0.085 +
      fidgetTilt +
      curiousCock +
      sleepTilt +
      dozeTilt +
      groomHeadTilt +
      chinSway +
      scruffTilt +
      dizzySway;
    this.headTilt = this.headTiltSpring.step(desiredHeadTilt, dt) + wakeShake + this.boopShake + dizzyRecoveryShake;

    this.petEnergy = Math.max(0, this.petEnergy - dt * (this.cursorOverCat ? 0.22 : 1.15));
    this.lastDt = dt;
    const wantSquint =
      (this.petEnergy > 0.3 || this.chinAmount > 0.25 || this.kneadAmount > 0.3) &&
      !this.isCross &&
      !scruffWanted &&
      !boopActive &&
      !dizzyActive
        ? 1
        : 0;
    this.squintAmount += (wantSquint - this.squintAmount) * (1 - Math.exp(-12 * dt));
    const wantPrivacy = this.privacyMode ? 1 : 0;
    this.privacyClose += (wantPrivacy - this.privacyClose) * (1 - Math.exp(-14 * dt));
    if (!this.privacyMode && !scruffWanted && !dizzyActive) {
      if (this.chinAmount > 0.25) {
        catAudio.setPurrIntensity(this.chinAmount, 'chin');
      } else if (this.petEnergy > 0.3 && this.squintAmount > 0.25) {
        catAudio.setPurrIntensity(this.squintAmount, 'normal');
      } else if (this.kneadAmount > 0.25) {
        catAudio.setPurrIntensity(this.kneadAmount * 0.72, 'knead');
      } else {
        catAudio.setPurrIntensity(0);
      }
    } else {
      catAudio.setPurrIntensity(0);
    }

    // Dynamic ear spring (5.2Hz, damping 0.36): perks up when curious/excited, flattens into airplane ears when cross, droops gently when scruffed, dizzy or yawning!
    const earTarget =
      0.12 * this.typingEnergy * (1 - this.crossAmount) +
      0.16 * curiousClamped +
      0.14 * peekClamped * (0.4 + 0.6 * this.peekHover) * (1 - this.privacyClose) +
      0.18 * this.squintAmount -
      0.58 * this.crossAmount -
      0.22 * scruffClamped -
      0.28 * this.dizzyAmount -
      0.26 * this.yawnAmount -
      0.22 * this.stretchAmount -
      0.12 * this.sleepAmount;
    this.earPerkSpring.step(earTarget, dt);

    // Plan A Gamepad 3-limb coordination: route signature 2D cat tail onto 3rd+ simultaneous control!
    if (this.gamepadActive && !this.privacyMode && !this.asleep && this.peekAmount < 0.22) {
      const limbs = this.computeGamepad2DLimbs();
      if (limbs.tail) {
        if (!this.catTail.active && this.catTail.reach < 0.08) {
          const hipRight = this.spinePoint(0.84, 0);
          this.catTail.tipX = hipRight.x + 126;
          this.catTail.tipY = hipRight.y - 37;
        }
        const switched = !this.gpTailWasActive || limbs.tailKey !== this.gpTailLastTargetKey;
        this.catTail.active = true;
        this.catTail.targetX = limbs.tail.x;
        this.catTail.targetY = limbs.tail.y;
        this.catTail.patAt = now;
        this.catTail.releaseAt = now + 80;
        if (switched) {
          this.catTail.tapAt = now;
          this.catTail.impactSquash = 1.0;
        }
        this.gpTailWasActive = true;
        this.gpTailLastTargetKey = limbs.tailKey;
      } else if (this.gpTailWasActive) {
        this.gpTailWasActive = false;
        this.gpTailLastTargetKey = '';
        if (this.catTail.heldVks.size === 0) {
          this.catTail.releaseAt = now;
        }
      }
    } else if (this.gpTailWasActive) {
      this.gpTailWasActive = false;
      this.gpTailLastTargetKey = '';
    }

    // Update plush cat tail key-patting physics for keys near the tail (and Plan A gamepad 3rd-hand!)
    if (this.privacyMode || this.asleep) {
      this.catTail.active = false;
      this.catTail.heldVks.clear();
    }
    const tailAge = Math.max(0, now - this.catTail.tapAt);
    const sinceLastPat = now - this.catTail.patAt;
    const tailPressing =
      this.catTail.active && (this.catTail.heldVks.size > 0 || this.gpTailWasActive || sinceLastPat < 155);
    const sinceTailRelease =
      this.catTail.heldVks.size > 0 || this.gpTailWasActive
        ? 0
        : Math.max(0, now - Math.max(this.catTail.patAt + (this.gamepadActive ? 60 : 155), this.catTail.releaseAt));
    const releaseHoldMs = this.gamepadActive ? 130 : 460;
    if (this.catTail.active && !tailPressing && sinceTailRelease > releaseHoldMs) {
      this.catTail.active = false;
    }

    const targetReach = this.catTail.active ? 1 : 0;
    const reachRate = this.catTail.active ? 28 : 9.5;
    this.catTail.reach += (targetReach - this.catTail.reach) * (1 - Math.exp(-reachRate * dt));
    if (this.catTail.reach < 0.002 && !this.catTail.active) this.catTail.reach = 0;

    let targetHover = 0;
    if (this.catTail.active) {
      if (tailAge < 75) {
        targetHover = Math.sin((tailAge / 75) * Math.PI) * 24;
      } else if (tailPressing) {
        targetHover = 0;
      } else {
        targetHover = 13 + Math.sin(now * 0.012) * 2.2;
      }
    }
    const hoverRate = tailAge < 75 ? 45 : tailPressing ? 52 : 16;
    this.catTail.hover += (targetHover - this.catTail.hover) * (1 - Math.exp(-hoverRate * dt));

    const tipFollow = 1 - Math.exp(-34 * dt);
    this.catTail.tipX += (this.catTail.targetX - this.catTail.tipX) * tipFollow;
    this.catTail.tipY += (this.catTail.targetY - this.catTail.tipY) * tipFollow;
    this.catTail.impactSquash = Math.max(0, this.catTail.impactSquash - dt * 6.5);

    // Smooth the near/far bezier blend used by drawTail() so hand-alternating typing sweeps the tail
    // silhouette around the hip instead of flickering between two shapes on every keystroke.
    const tailStartX = this.spinePoint(0.84, 0).x + 56;
    const tipRel = tailStartX - 10 - this.catTail.tipX;
    const targetCrossLeft = Math.max(0, Math.min(1, tipRel / (this.kbWidth * 0.65)));
    this.tailCrossLeft +=
      (targetCrossLeft - this.tailCrossLeft) * (1 - Math.exp(-TAIL_CROSS_BLEND_RATE * dt));

    // Rhythmic 3-beat grumpy tail desk-thump when cross (lift slowly -> slam hard -> bounce keyboard & dust puffs!)
    let targetThumpLift = 0;
    let targetThumpLash = 0;
    if (this.crossAmount > 0.08 && this.catTail.reach < 0.25) {
      const prevPhase = this.thumpPhase;
      this.thumpPhase += dt * 2.55;
      const beat = Math.floor(this.thumpPhase);
      const u = this.thumpPhase - beat;
      const restingBeat = beat % 4 === 3;
      if (!restingBeat) {
        targetThumpLift =
          u < 0.58
            ? smoothstep(0, 0.58, u)
            : u < 0.72
              ? 1 - ((u - 0.58) / 0.14) ** 2
              : 0;
      }
      targetThumpLash = Math.sin(this.thumpPhase * Math.PI * 0.5);
      const slamAt = beat + 0.72;
      if (!restingBeat && this.isCross && prevPhase < slamAt && this.thumpPhase >= slamAt) {
        this.onTailDeskSlam(now);
      }
    }
    this.thumpLift += (targetThumpLift - this.thumpLift) * (1 - Math.exp(-38 * dt));
    this.thumpLash += (targetThumpLash - this.thumpLash) * (1 - Math.exp(-18 * dt));

    this.deskHopY = this.deskHopSpring.step(0, dt);
    this.headsetSpring.step(this.headphonesOn ? 1 : 0, dt);

    if (this.tabletActive) {
      const penFollow = 1 - Math.exp(-18 * dt);
      this.tabletPenX += (this.tabletTargetPenX - this.tabletPenX) * penFollow;
      this.tabletPenY += (this.tabletTargetPenY - this.tabletPenY) * penFollow;
      const drawingNow = this.mouseLeftDown && this.leftPaw.mode === 'mouse' && !this.privacyMode;
      if (drawingNow) {
        const u = Math.max(0.05, Math.min(0.95, 0.5 + this.tabletPenX * 0.39));
        const v = Math.max(0.05, Math.min(0.95, 0.5 + this.tabletPenY * 0.37));
        const prev = this.tabletStrokes.length > 0 ? this.tabletStrokes[this.tabletStrokes.length - 1] : null;
        if (!prev || !this.tabletWasDrawing || Math.hypot(u - prev.u, v - prev.v) >= 0.014) {
          this.tabletStrokes.push({ u, v, at: now, breakLine: !this.tabletWasDrawing });
          if (this.tabletStrokes.length > 72) {
            this.tabletStrokes.shift();
          }
        }
      }
      this.tabletWasDrawing = drawingNow;
      while (this.tabletStrokes.length > 0 && now - this.tabletStrokes[0].at > 1380) {
        this.tabletStrokes.shift();
      }
    }

    if (this.gamepadActive) {
      this.gpClock += dt;
      const stickFollow = 1 - Math.exp(-30 * dt);
      this.gpSmLx += (this.gpTarget.lx - this.gpSmLx) * stickFollow;
      this.gpSmLy += (this.gpTarget.ly - this.gpSmLy) * stickFollow;
      this.gpSmRx += (this.gpTarget.rx - this.gpSmRx) * stickFollow;
      this.gpSmRy += (this.gpTarget.ry - this.gpSmRy) * stickFollow;
      this.gpSmLt += (this.gpTarget.lt - this.gpSmLt) * stickFollow;
      this.gpSmRt += (this.gpTarget.rt - this.gpSmRt) * stickFollow;

      const btnDown = 1 - Math.exp(-48 * dt);
      const btnUp = 1 - Math.exp(-20 * dt);
      let anyBtn = 0;
      for (let i = 0; i < 12; i++) {
        const down = (this.gpTarget.buttons & (1 << i)) !== 0 ? 1 : 0;
        const cur = this.gpBtnAnim[i];
        const next = cur + (down - cur) * (down ? btnDown : btnUp);
        this.gpBtnAnim[i] = !down && next < 0.002 ? 0 : next;
        if (this.gpBtnAnim[i] > anyBtn) anyBtn = this.gpBtnAnim[i];
      }
      this.gpBounce = Math.max(0, this.gpBounce - dt * 5.4);
      this.gpTapL = Math.max(0, this.gpTapL - dt * 9.0);
      this.gpTapR = Math.max(0, this.gpTapR - dt * 9.0);
    }

    // Floating sleepy comic "Z" particles when asleep
    if (this.sleepAmount > 0.68 && now >= this.nextZAt) {
      this.nextZAt = now + ZZZ_PUFF_EVERY_MS;
      const headPt = this.spinePoint(0.18, 0);
      this.fxParticles.push({
        kind: 'z',
        x: headPt.x + 42,
        y: headPt.y - 18,
        vx: 9,
        vy: -24,
        size: 13,
        createdAt: now,
        lifetime: 2400,
      });
    }

    // Update FX particles (impact starburst, dust puffs, sleep Zzz)
    for (let i = this.fxParticles.length - 1; i >= 0; i--) {
      const fx = this.fxParticles[i];
      if (now - fx.createdAt >= fx.lifetime) {
        this.fxParticles.splice(i, 1);
        continue;
      }
      fx.x += fx.vx * dt;
      fx.y += fx.vy * dt;
      if (fx.kind === 'dust') {
        fx.vx *= Math.exp(-2.2 * dt);
        fx.vy *= Math.exp(-1.5 * dt);
      }
    }

    // Note: active emotional/physics transitions (curious, cross, scruff, boop, chin, tail poke,
    // edge-peek slide, sleep transition, wake shake, desk hop, non-Z FX) and ambient gaze/fidgets
    // are evaluated directly by computePacingTier() so they never tack an extra 2.2s of 60 FPS
    // tail-off onto finished transitions, settled edge-peek, or sleep entry.

    this.earTwitchLeft = Math.max(0, this.earTwitchLeft - dt * 8);
    this.earTwitchRight = Math.max(0, this.earTwitchRight - dt * 8);

    // Pause blinking while staring curiously at fast cursor!
    if (curiousNow && this.elapsed >= this.nextBlinkAt - 0.2) {
      this.nextBlinkAt = this.elapsed + 0.6;
    }
    if (!this.isBlinking && this.elapsed >= this.nextBlinkAt) {
      this.isBlinking = true;
      this.blinkProgress = 0;
    }
    // Lively: after 4 s of steady typing, sometimes shut the eyes for ~1.8 s (35% per run, once per 20 s)
    let focusTarget = 0;
    if (this.liveMotion) {
      const steady =
        now - this.lastAnyKeyAt < 900 && now - this.lastMouseMoveAt > 900 && this.leftPaw.mode !== 'mouse';
      if (!steady) {
        this.focusCloseStart = 0;
        this.focusCloseRolled = false;
      } else if (this.focusCloseStart === 0 && !this.focusCloseRolled && now - this.steadyTypingSince > 4000) {
        this.focusCloseRolled = true;
        if (now - this.focusCloseLastAt > 20000 && Math.random() < 0.35) {
          this.focusCloseStart = now;
          this.focusCloseLastAt = now;
        }
      }
      if (this.focusCloseStart > 0 && now - this.focusCloseStart < 2050) focusTarget = 1;
    }
    this.focusCloseAmount =
      focusTarget > this.focusCloseAmount
        ? Math.min(1, this.focusCloseAmount + dt / 0.25)
        : Math.max(0, this.focusCloseAmount - dt / 0.2);

    if (this.isBlinking) {
      this.blinkProgress += dt * 12;
      if (this.blinkProgress >= 2) {
        this.isBlinking = false;
        this.blinkProgress = 0;
        this.nextBlinkAt = this.elapsed + 2.8 + Math.random() * 3.6;
      }
    }

    // 3) Silky normalized eye tracking (9.5Hz critically-damped -> liquid follow!) & 2.5D face turn (2.9Hz -> follows a beat behind!)
    const cursorRecentlyMoved =
      now - this.lastCursorEyeAt < 2400 || now - this.lastMouseMoveAt < 2400;
    const pureTypingGlance = cursorRecentlyMoved || curiousNow ? 0 : this.typingHunch;
    let targetGazeX =
      gx * (1 - pureTypingGlance * 0.45) +
      pureTypingGlance * Math.max(-1, Math.min(1, this.typingSway * 0.55 + this.lastKeyBias * (this.liveMotion ? 0.6 : 0.32)));
    let targetGazeY =
      gy * (1 - pureTypingGlance * 0.45) + pureTypingGlance * 0.72;

    if (act && act.kind === 'look') {
      targetGazeX = targetGazeX * (1 - actEnv) + act.side * 0.85 * actEnv;
      targetGazeY = targetGazeY * (1 - actEnv) - 0.22 * actEnv;
    }
    if (act && act.kind === 'doze' && actU >= 0.54) {
      const post = (actU - 0.54) / 0.46;
      const glance = Math.sin(Math.min(1, post / 0.65) * Math.PI * 2) * 0.72;
      targetGazeX = glance;
      targetGazeY = -0.14;
    }
    if (this.tailGlanceAmount > 0.05) {
      targetGazeX = targetGazeX * (1 - this.tailGlanceAmount * 0.85) + 0.92 * this.tailGlanceAmount * 0.85;
      targetGazeY = targetGazeY * (1 - this.tailGlanceAmount * 0.6) + 0.35 * this.tailGlanceAmount * 0.6;
    }
    if (this.crossAmount > 0.05) {
      // Stable huffy side-glance (locked direction -> zero sudden left/right snap when cursor crosses center!)
      const huffX = this.crossHuffDir * 0.72 * this.crossAmount;
      targetGazeX = targetGazeX * (1 - this.crossAmount * 0.62) + huffX * 0.62;
    }
    if (this.sceneLook) {
      targetGazeX = Math.max(-1, Math.min(1, (this.sceneLook.x - this.catCenterX) / 70));
      targetGazeY = Math.max(-1, Math.min(1, (this.sceneLook.y - (this.catTopY + 0.24 * this.catHeight)) / 60));
    }
    this.eyeLookX = Math.max(-1.05, Math.min(1.05, this.eyeXSpring.step(targetGazeX, dt)));
    this.eyeLookY = Math.max(-1.05, Math.min(1.05, this.eyeYSpring.step(targetGazeY, dt)));

    const huffFace = this.crossAmount * this.crossHuffDir * 7.5;
    const lookFace = act && act.kind === 'look' ? act.side * 5.5 * actEnv : 0;
    const tailGlanceFace = this.tailGlanceAmount * 7.0;
    const targetFaceTurn = this.privacyMode
      ? 0
      : this.sceneLook
        ? targetGazeX * 5.5
        : gx * (5.2 + curiousClamped * 3.8) * (1 - this.crossAmount * 0.75) * (1 - this.tailGlanceAmount * 0.7) +
          huffFace +
          lookFace +
          tailGlanceFace +
          this.spineLean * 8.0 +
          this.typingSway * 8.5 +
          pureTypingGlance * 1.5;
    this.faceTurnX = this.faceTurnSpring.step(targetFaceTurn, dt);

    for (const anim of this.keyAnims.values()) {
      if (!anim.pressed && anim.pressAmount > 0) {
        anim.pressAmount = Math.max(0, anim.pressAmount - dt * 5.0);
      }
    }

    this.updatePaw(this.leftPaw, dt, now);
    this.updatePaw(this.rightPaw, dt, now);

    const beforeLen = this.bubbles.length;
    this.bubbles = this.bubbles.filter((b) => now - b.createdAt < b.lifetime);
    if (this.bubbles.length !== beforeLen) {
      this.layoutBubbles();
    }
    for (const b of this.bubbles) {
      const age = (now - b.createdAt) / b.lifetime;
      b.x += (b.targetX - b.x) * (1 - Math.exp(-18 * dt));
      const desiredY = b.targetY - age * 10;
      b.y += (desiredY - b.y) * (1 - Math.exp(-16 * dt));
    }
  }

  private latestHeldKeyFor(
    side: 'left' | 'right',
  ): { side: 'left' | 'right'; specId: string; x: number; y: number; at: number } | null {
    let best: { side: 'left' | 'right'; specId: string; x: number; y: number; at: number } | null =
      null;
    for (const entry of this.heldKeys.values()) {
      if (entry.side === side && (!best || entry.at >= best.at)) {
        best = entry;
      }
    }
    return best;
  }

  /** Ends the running K36 scene. The keyboard goes home, unless it already fell away and returnKeyboard is false. */
  private endScene(returnKeyboard: boolean): void {
    if (this.idleAct?.kind === 'butterfly' || this.idleAct?.kind === 'pushKeyboard') this.idleAct = null;
    this.sceneState = null;
    if (returnKeyboard || !this.kbAway) {
      this.kbSceneX = this.kbSceneY = this.kbSceneTilt = 0;
      this.kbAway = false;
    }
  }

  /** Every frame: scene outputs back to rest, then the running scene (if any) sets them. */
  private stepScene(now: number, dt: number): void {
    this.sceneLook = null;
    this.sceneCrouch = 0;
    this.scenePaw = null;
    this.sceneCrossEye = 0;
    this.sceneDilate = 0;
    this.sceneExcite = 0;
    if (!this.sceneState) return;
    if (this.idleAct?.kind === 'pushKeyboard') this.stepPushKeyboard(now, dt);
    else if (this.idleAct?.kind === 'butterfly') this.stepButterfly(now, dt);
  }

  /** K36 butterfly: flies in from a side and around the head, dodges the swats (every one misses), perches once on
   *  the nose or an ear tip until an ear flick sends it off, and flies out of the frame before the scene ends.
   *  The flight (butterfly3d.js) runs centred on the frame in units of BF2_UNIT px, y up, z always 0. */
  private stepButterfly(now: number, dt: number): void {
    const act = this.idleAct!;
    const d = this.sceneState!;
    const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));
    const rand = (lo: number, hi: number) => lo + (hi - lo) * Math.random();
    const toFx = (x: number) => (x - this.logicalW / 2) / BF2_UNIT;
    const toFy = (y: number) => -y / BF2_UNIT;
    const headY = this.catTopY + 0.24 * this.catHeight;
    const until = act.t0 + act.dur;
    if (!d.f) {
      const box = {
        x0: toFx(Math.max(BF2_EDGE_IN, this.catCenterX - BF2_BOX_X)),
        x1: toFx(Math.min(this.logicalW - BF2_EDGE_IN, this.catCenterX + BF2_BOX_X)),
        y0: toFy(headY + BF2_BOX_DOWN),
        y1: toFy(headY - BF2_BOX_UP),
        z0: 0,
        z1: 0,
      };
      const fur = this.customSkin?.furColor ?? DEFAULT_BUILTIN_CATS.find((c) => c.id === this.catBreed)?.furColor ?? '#111111';
      d.color = pickButterflyColor(fur);
      d.f = createFlight(Math.random, box, Math.random() < 0.5 ? -1 : 1, (this.logicalW / 2 + BF2_OUT) / BF2_UNIT);
      d.nextSwat = now + rand(BF2_SWAT_MIN_MS, BF2_SWAT_MAX_MS);
      d.landAt = act.t0 + act.dur * rand(BF2_LAND_FROM, BF2_LAND_TO);
      d.spot = Math.floor(Math.random() * 3); // 0 left ear tip, 1 right ear tip, 2 nose
      d.perchMs = rand(BF2_PERCH_MIN_MS, BF2_PERCH_MAX_MS);
    }
    const f = d.f as Flight;
    // The perch point on the live head, turned with headTilt (default-skin geometry, used for custom skins too)
    const perchPoint = () => {
      const head = this.spinePoint(0.24, Math.sin(this.breathPhase) * (1.0 + this.sleepAmount * 0.65));
      const lx = d.spot === 2 ? this.faceTurnX * 0.72 : d.spot === 0 ? -36 : 36;
      const ly = d.spot === 2 ? 11 : -49;
      const cos = Math.cos(this.headTilt);
      const sin = Math.sin(this.headTilt);
      return { x: toFx(head.x + lx * cos - ly * sin), y: toFy(head.y + lx * sin + ly * cos), z: 0 };
    };
    if (!d.left && now >= until - BF2_LEAVE_MS) {
      d.left = true;
      leaveFlight(f);
    } else if (!d.landed && !d.swatAt && f.mode === 'wander' && now >= d.landAt) {
      d.landed = true;
      landFlight(f, perchPoint());
    }
    if (f.mode === 'land' || f.mode === 'perch') Object.assign(f.target!, perchPoint());
    stepFlight(f, dt, Math.random);
    if (f.mode === 'perch') {
      d.perchedAt = d.perchedAt || now;
      if (d.spot === 2) this.sceneCrossEye = 1;
      if (now - d.perchedAt >= d.perchMs) {
        if (d.spot !== 1) this.earTwitchLeft = 1;
        if (d.spot !== 0) this.earTwitchRight = 1;
        dodgeFlight(f, toFx(this.catCenterX), Math.random);
        // No swat the moment it takes off: the overdue timer would fire at once
        d.nextSwat = now + rand(BF2_SWAT_MIN_MS, BF2_SWAT_MAX_MS);
      }
    }
    d.x = f.pos.x * BF2_UNIT + this.logicalW / 2;
    d.y = -f.pos.y * BF2_UNIT;
    const reachX = clamp(d.x, this.catCenterX - BF2_REACH_X, this.catCenterX + BF2_REACH_X);
    const reachY = clamp(d.y, headY - BF2_REACH_UP, headY + BF2_REACH_DOWN);
    if (d.swatAt) {
      const sinceSwat = now - d.swatAt;
      if (sinceSwat < BF2_CROUCH_MS) {
        this.sceneCrouch = BF2_CROUCH;
      } else if (sinceSwat < BF2_CROUCH_MS + BF2_SWAT_MS) {
        // The paw follows it until it dodges, then swipes through the spot it left
        if (!d.dodged) {
          d.pawX = reachX;
          d.pawY = reachY;
          const paw = d.side === 'left' ? this.leftPaw : this.rightPaw;
          if (f.mode === 'wander' && Math.hypot(paw.pos.x - d.x, paw.pos.y - d.y) < BF2_DODGE_NEAR) {
            d.dodged = true;
            dodgeFlight(f, toFx(paw.pos.x), Math.random);
          }
        }
        this.scenePaw = { side: d.side, mode: 'swat', x: d.pawX, y: d.pawY, rate: BF2_SWAT_RATE };
      } else {
        d.swatAt = 0;
        d.nextSwat = now + rand(BF2_SWAT_MIN_MS, BF2_SWAT_MAX_MS);
      }
    } else if (
      f.mode === 'wander' &&
      now >= d.nextSwat &&
      now < until - BF2_LEAVE_MS - BF2_CROUCH_MS - BF2_SWAT_MS && // over before it leaves: an exiting butterfly never dodges
      Math.hypot(reachX - d.x, reachY - d.y) < BF2_IN_REACH
    ) {
      d.swatAt = now;
      d.dodged = false;
      const side = d.x > this.catCenterX ? 'right' : 'left';
      d.side = (side === 'left' ? this.leftPaw : this.rightPaw).mode === 'mouse' ? (side === 'left' ? 'right' : 'left') : side;
    }
    if (f.done) d.doneAt = d.doneAt || now;
    if (!f.done || now - d.doneAt < BF2_EXIT_LOOK_MS) {
      this.sceneLook = { x: d.x, y: d.y };
      this.sceneDilate = 1;
      this.sceneExcite = 1;
    }
  }

  /** K36 keyboard push: nudges with stares at the viewer between them, then a push slides it over the desk edge
   *  and out of the bottom of the frame. It stays away until the next input. Scenes of 25 s or more first push it
   *  partly out and pull it back (pushBeats). */
  private stepPushKeyboard(now: number, dt: number): void {
    if (this.gamepadActive) {
      this.endScene(true);
      return;
    }
    const act = this.idleAct!;
    const d = this.sceneState!;
    if (!d.n) {
      const beats = pushBeats(act.dur);
      d.n = beats.nudges;
      d.pause = beats.pauseMs;
      d.firstAt = beats.firstAt;
      d.strokes = beats.strokes;
      d.out = this.logicalW - KB2_TIP_IN - this.kbCenterX - this.kbWidth / 6; // long scenes' partial push: a third past the desk edge
      d.base = d.strokes.length ? d.out * d.strokes[d.strokes.length - 1].to : 0; // where the pull back leaves it
    }
    const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));
    const stare = { x: this.catCenterX, y: this.catTopY + 0.24 * this.catHeight }; // gaze (0, 0): at the viewer
    const landY = this.kbCenterY - this.kbHeight * 0.36; // the near rows, as knead
    const hw = this.kbWidth / 2;
    const hh = this.kbHeight / 2;
    const sinceStart = now - act.t0;
    const cycle = KB2_SLIDE_MS + KB2_LIFT_MS + d.pause;
    const firstAt: number = d.firstAt;
    const lastAt = firstAt + (d.n - 1) * cycle;
    const strokes: PushStroke[] = d.strokes;
    const lastStroke = strokes[strokes.length - 1];
    const inStrokes = lastStroke !== undefined && sinceStart < lastStroke.at + lastStroke.ms + KB2_LIFT_MS;
    if (inStrokes || sinceStart < lastAt + KB2_PUSH_MS) {
      let at: number, slideMs: number, travel: number;
      if (inStrokes) {
        // Long scene stroke k (partial push or pull back), landed, slid and lifted like a nudge. The paw lands where
        // the whole stroke stays in reach and moves with the keyboard.
        let k = 0;
        while (k < strokes.length - 1 && sinceStart >= strokes[k + 1].at - KB2_LAND_MS) k++;
        const s = strokes[k];
        at = sinceStart - s.at;
        slideMs = s.ms;
        const u = clamp(at / slideMs, 0, 1);
        const from = d.out * s.from;
        travel = from + d.out * (s.to - s.from) * u * u * (3 - 2 * u);
        const reach = this.catCenterX + KB2_REACH - Math.max(0, d.out * (s.to - s.from));
        d.pawX = Math.min(reach, this.kbCenterX + from + this.kbWidth * KB2_LAND_DX) + travel - from;
      } else {
        // Nudge i: hover and land in the KB2_LAND_MS before its start, slide (or push, the last one), lift, pause.
        const i = clamp(Math.floor((sinceStart - firstAt + KB2_LAND_MS) / cycle), 0, d.n - 1);
        at = sinceStart - firstAt - i * cycle;
        const isLast = i === d.n - 1;
        slideMs = isLast ? KB2_PUSH_MS : KB2_SLIDE_MS;
        const u = clamp(at / slideMs, 0, 1);
        travel = d.base + KB2_NUDGE * i + (isLast ? KB2_PUSH * u * u : KB2_NUDGE * u * u * (3 - 2 * u));
        d.pawX = Math.min(this.catCenterX + KB2_REACH, this.kbCenterX + travel + this.kbWidth * KB2_LAND_DX);
      }
      this.kbSceneX = travel;
      const hover = at < -KB2_LAND_MS / 2 || at >= slideMs;
      const paw = { side: 'right' as const, mode: 'push' as const, x: d.pawX, y: landY - (hover ? KB2_HOVER : 0), rate: KB2_PAW_RATE };
      if (at < -KB2_LAND_MS) {
        this.sceneLook = sinceStart < KB2_LOOK_MS ? { x: this.kbCenterX + travel, y: this.kbCenterY } : stare;
      } else if (at < slideMs) {
        if (at < 0) paw.rate = 16;
        this.scenePaw = paw;
        this.sceneLook = { x: paw.x, y: paw.y };
      } else {
        if (at < slideMs + KB2_LIFT_MS) {
          paw.rate = 10;
          this.scenePaw = paw;
        }
        this.sceneLook = stare;
      }
      return;
    }
    if (!d.phase) {
      d.phase = 'slide';
      d.travel = d.base + KB2_NUDGE * (d.n - 1) + KB2_PUSH;
      d.v = (2 * KB2_PUSH) / (KB2_PUSH_MS / 1000);
    }
    if (sinceStart < lastAt + KB2_PUSH_MS + KB2_LIFT_MS) {
      this.scenePaw = { side: 'right', mode: 'push', x: d.pawX, y: landY - KB2_HOVER, rate: 10 };
    }
    // The keyboard's middle from kbScene (drawKeyboard turns it by kbSceneTilt about its bottom-right corner).
    const middle = () => {
      const cos = Math.cos(this.kbSceneTilt);
      const sin = Math.sin(this.kbSceneTilt);
      return {
        x: this.kbCenterX + this.kbSceneX + hw - (hw * cos - hh * sin),
        y: this.kbCenterY + this.kbSceneY + hh - (hw * sin + hh * cos),
      };
    };
    if (d.phase === 'slide') {
      d.v = Math.max(KB2_CREEP, d.v - KB2_FRICTION * dt);
      d.travel += d.v * dt;
      this.kbSceneX = d.travel;
      if (this.kbCenterX + d.travel >= this.logicalW - KB2_TIP_IN) {
        d.phase = 'tip';
        d.edgeX = this.logicalW - KB2_TIP_IN;
        d.angle = d.spin = 0;
      }
    } else if (d.phase === 'tip') {
      // Rolls clockwise over the desk edge (edgeX, on its bottom side) while it keeps sliding across it.
      const from = middle();
      d.travel += d.v * dt;
      d.spin += KB2_TIP_ACCEL * dt;
      d.angle += d.spin * dt;
      const pastEdge = this.kbCenterX + hw + d.travel - d.edgeX; // the bottom-right corner's distance past the edge
      this.kbSceneTilt = d.angle;
      this.kbSceneX = d.edgeX - this.kbCenterX - hw + pastEdge * Math.cos(d.angle);
      this.kbSceneY = pastEdge * Math.sin(d.angle);
      if (d.angle >= KB2_TIP_FREE) {
        const to = middle();
        d.phase = 'fall';
        d.cx = to.x;
        d.cy = to.y;
        d.vx = (to.x - from.x) / Math.max(dt, 0.001);
        d.vy = (to.y - from.y) / Math.max(dt, 0.001);
      }
    } else if (d.phase === 'fall') {
      d.vy += KB2_GRAVITY * dt;
      d.cx += d.vx * dt;
      d.cy += d.vy * dt;
      d.angle += d.spin * dt;
      const cos = Math.cos(d.angle);
      const sin = Math.sin(d.angle);
      this.kbSceneTilt = d.angle;
      this.kbSceneX = d.cx - this.kbCenterX - hw + (hw * cos - hh * sin);
      this.kbSceneY = d.cy - this.kbCenterY - hh + (hw * sin + hh * cos);
      // Gone once its highest corner is below the frame
      if (d.cy - hw * Math.abs(sin) - hh * Math.abs(cos) > this.logicalH + KB2_GONE_MARGIN) {
        this.kbAway = true;
        d.phase = 'gone';
        d.goneAt = now;
      }
    }
    if (d.phase !== 'gone') {
      this.sceneLook = middle();
    } else if (now - d.goneAt < KB2_PEER_MS) {
      this.sceneLook = { x: d.edgeX, y: this.logicalH };
      this.sceneCrouch = KB2_PEER_CROUCH;
    } else if (now - d.goneAt < KB2_PEER_MS + KB2_BACK_MS) {
      if (!d.blinked) {
        d.blinked = true;
        this.nextBlinkAt = this.elapsed; // the normal blink, this frame
      }
      this.sceneLook = stare;
    }
  }

  private updatePaw(paw: PawState, dt: number, now: number): void {
    const liveMouseX = this.mouseBaseX + this.mouseOffsetX;
    const liveMouseY = this.mouseBaseY + this.mouseOffsetY;
    const heldKey = this.latestHeldKeyFor(paw.side);
    const sideSign = paw.side === 'left' ? -1 : 1;
    const act = this.idleAct;
    const actU = act ? Math.max(0, Math.min(1, (now - act.t0) / act.dur)) : 0;

    // Special posture overrides: privacy paw-over-eyes > scruffed dangle > edge-peek grip > groom face-wash > gamepad > stretch > knead
    if (this.privacyClose > 0.05 && this.peekAmount < 0.25) {
      paw.mode = 'privacy';
      const breathNow = Math.sin(this.breathPhase);
      const headPt = this.spinePoint(0.24, breathNow);
      const wShift = this.faceTurnX * 0.72;
      const cos = Math.cos(this.headTilt);
      const sin = Math.sin(this.headTilt);
      const spacing = this.customSkin ? this.customSkin.contour.eyeSpacing : 1.0;
      const eyeOffY = this.customSkin ? this.customSkin.contour.eyeOffsetY * 11.0 : 0;
      const shyPulse = Math.max(0, 1 - (now - this.privacyTypingAt) / 260);
      const shyBob = Math.sin(shyPulse * Math.PI) * 3.2;
      const lx = wShift + sideSign * (22.5 * spacing - shyBob * 0.35);
      const ly = -1 + eyeOffY + 1.5 - shyBob;
      paw.target = {
        x: headPt.x + lx * cos - ly * sin,
        y: headPt.y + lx * sin + ly * cos,
      };
    } else if (this.scruffAmount > 0.14 && !this.privacyMode) {
      paw.mode = 'scruff';
      const chestSp = this.spinePoint(0.72, 0);
      const clampedSwing = Math.max(-1.6, Math.min(1.6, this.scruffSwing));
      const dangleSway = clampedSwing * 7.5 + Math.sin(this.elapsed * 5.2 + sideSign * 0.7) * 2.5;
      paw.target = {
        x: chestSp.x + sideSign * 22 + dangleSway,
        y: chestSp.y + 8 + Math.abs(clampedSwing) * 2.0,
      };
    } else if (this.peekAmount > 0.22) {
      // Keep internal paw anchor parked cleanly at seated idle base so exiting side-peek never flashes a floating arm!
      paw.mode = 'peek';
      const baseSp = this.spinePoint(1.0, 0);
      paw.target = { x: baseSp.x + sideSign * 19, y: baseSp.y };
      paw.idleWeight = 1;
    } else if (this.scenePaw && this.scenePaw.side === paw.side) {
      // K36 scene: swat at the butterfly or push the keyboard
      paw.mode = this.scenePaw.mode;
      paw.target = { x: this.scenePaw.x, y: this.scenePaw.y };
    } else if (
      act &&
      act.kind === 'groom' &&
      ((act.side < 0 && paw.side === 'left') || (act.side > 0 && paw.side === 'right')) &&
      this.groomAmount > 0.08 &&
      !heldKey
    ) {
      paw.mode = 'groom';
      const headPt = this.spinePoint(0.24, 0);
      const mouthX = headPt.x + this.faceTurnX * 0.55 + sideSign * 14;
      const mouthY = headPt.y + 20;
      if (actU < 0.44) {
        // Phase 1: raise paw to mouth & bob gently while licking
        const lickBeat = actU > 0.12 ? Math.sin((((actU - 0.12) / 0.32) * 2 % 1) * Math.PI) : 0;
        paw.target = {
          x: mouthX,
          y: mouthY - lickBeat * 5.5,
        };
      } else {
        // Phase 2: lift high over ear & wipe smoothly down across cheek twice!
        const wp = Math.min(1.999, ((actU - 0.44) / 0.40) * 2);
        const frac = wp % 1;
        if (frac < 0.35) {
          const u = frac / 0.35;
          paw.target = {
            x: mouthX + sideSign * 26 * u,
            y: mouthY - 52 * u,
          };
        } else {
          const u = (frac - 0.35) / 0.65;
          paw.target = {
            x: headPt.x + sideSign * (42 - u * 16),
            y: headPt.y - 34 + u * 50,
          };
        }
      }
    } else if (this.gamepadActive && !this.privacyMode && !this.asleep) {
      paw.mode = 'gamepad';
      const limbs = this.computeGamepad2DLimbs();
      paw.target = paw.side === 'left' ? limbs.left : limbs.right;
    } else if (this.stretchAmount > 0.10 && !heldKey && paw.mode !== 'mouse') {
      paw.mode = 'stretch';
      const kbTopY = this.kbCenterY - this.kbHeight * 0.28;
      const reach = this.stretchAmount;
      paw.target = {
        x: this.catCenterX + sideSign * (24 + reach * 34),
        y: this.catBaseY + reach * (kbTopY - this.catBaseY + 12),
      };
    } else if (this.kneadAmount > 0.10 && !heldKey && paw.mode !== 'mouse') {
      paw.mode = 'knead';
      const phase = this.kneadPhase + (paw.side === 'left' ? 0 : Math.PI);
      const lift = Math.max(0, Math.sin(phase));
      const press = Math.max(0, -Math.sin(phase));
      const rimY = this.kbCenterY - this.kbHeight * 0.36;
      paw.target = {
        x: this.catCenterX + sideSign * 28,
        y: rimY - lift * 13 + press * 3.5,
      };
      if (press > 0.72) {
        paw.impactSquash = Math.max(paw.impactSquash, press * 0.55);
      }
    } else if (
      paw.mode === 'privacy' ||
      paw.mode === 'scruff' ||
      paw.mode === 'peek' ||
      paw.mode === 'groom' ||
      paw.mode === 'gamepad' ||
      paw.mode === 'stretch' ||
      paw.mode === 'knead' ||
      paw.mode === 'swat' ||
      paw.mode === 'push'
    ) {
      paw.mode = heldKey ? 'poke' : 'idle';
    }

    if (paw.mode === 'mouse') {
      if (this.tabletActive) {
        const tm = this.getTablet2DMetrics();
        paw.target = {
          x: tm.nibX + 8.5,
          y: tm.nibY - 12.5 + this.mouseLeftPress * 3.2,
        };
      } else {
        const lrBias = this.mouseLeftPress - this.mouseRightPress;
        const anyClickPress = Math.max(this.mouseLeftPress, this.mouseRightPress, this.mouseMiddlePress);
        // Mouse always stays cat-facing (#92): palm heel at TOP, LMB = inner/+X, RMB = outer/-X
        paw.target = this.pad.enabled
          ? this.padWorldPoint()
          : {
              x: liveMouseX + 1.2 + lrBias * 6.4,
              y: liveMouseY - 11.5 + anyClickPress * 3.6,
            };
      }
      const stillHolding =
        this.mouseLeftDown ||
        this.mouseRightDown ||
        this.mouseMiddleDown ||
        (this.pad.enabled && this.pad.points.length > 0) ||
        now - this.lastMouseMoveAt < 2200;
      if (!stillHolding) {
        paw.mode = heldKey ? 'poke' : 'idle';
      }
    } else if (
      paw.mode !== 'privacy' &&
      paw.mode !== 'scruff' &&
      paw.mode !== 'peek' &&
      paw.mode !== 'groom' &&
      paw.mode !== 'gamepad' &&
      paw.mode !== 'stretch' &&
      paw.mode !== 'knead' &&
      paw.mode !== 'swat' &&
      paw.mode !== 'push'
    ) {
      if (heldKey) {
        // Keep paw pressed down onto the held keycap until keyUp (Fixes #3)
        paw.mode = 'poke';
        paw.target = { x: heldKey.x, y: heldKey.y };
        paw.pokeTime = Math.min(paw.pokeTime + dt, 0.10);
        paw.lastActiveAt = now;
      } else if (paw.mode === 'poke') {
        paw.pokeTime += dt;
        if (paw.pokeTime > 0.13) {
          if (paw.side === 'left' && (this.mouseLeftDown || this.mouseRightDown || now - this.lastMouseMoveAt < 450)) {
            paw.mode = 'mouse';
          } else if (now - this.lastAnyKeyAt < 650 || this.heldKeys.size > 0) {
            paw.mode = 'curled';
          } else {
            paw.mode = 'idle';
          }
        }
      } else if (paw.mode === 'curled') {
        if (now - this.lastAnyKeyAt > 680 && this.heldKeys.size === 0) {
          paw.mode = 'idle';
        }
      }

      if (paw.mode === 'curled') {
        paw.target = this.getLiveCurledPawPos(paw, 0);
      } else if (paw.mode === 'idle') {
        const baseSp = this.spinePoint(1.0, 0);
        paw.target = { x: baseSp.x + (paw.side === 'left' ? -19 : 19), y: baseSp.y };
      }
    }

    // Unconditionally stable, framerate-independent tracking (ZERO Euler spring overshoot at any FPS!)
    const followRate =
      (paw.mode === 'swat' || paw.mode === 'push') && this.scenePaw
        ? this.scenePaw.rate
        : paw.mode === 'poke'
        ? 42
        : paw.mode === 'gamepad'
          ? 38
          : paw.mode === 'mouse'
            ? 32
            : paw.mode === 'curled'
              ? 30
              : paw.mode === 'privacy'
                ? 28
                : paw.mode === 'groom' || paw.mode === 'knead' || paw.mode === 'scruff'
                  ? 24
                  : 26;
    const follow = 1 - Math.exp(-followRate * dt);
    paw.pos.x += (paw.target.x - paw.pos.x) * follow;
    paw.pos.y += (paw.target.y - paw.pos.y) * follow;
    paw.vel.x = 0;
    paw.vel.y = 0;

    // Retract-then-seat / retract-then-curl + instant opaque extend (#126):
    // 1) When extending into an active arm (poke/mouse/etc.), drop idle/curl immediately so the
    //    extending arm is 100% solid opaque instead of double-exposing with the chest/idle leg.
    // 2) When returning to idle/curled, wait until the arm is actually back near the torso/chest
    //    before blending in seated leg lines or curled paw — zero floating translucent afterimages.
    const distToTarget = Math.hypot(paw.target.x - paw.pos.x, paw.target.y - paw.pos.y);
    const wantIdle = paw.mode === 'idle' && (paw.idleWeight > 0.25 || distToTarget < 14) ? 1 : 0;
    const wantCurl = paw.mode === 'curled' && (paw.curlWeight > 0.25 || distToTarget < 18) ? 1 : 0;
    const settleRate = 1 - Math.exp(-32 * dt);
    if (paw.mode !== 'idle') {
      paw.idleWeight = 0;
    } else {
      paw.idleWeight += (wantIdle - paw.idleWeight) * settleRate;
    }
    if (paw.mode !== 'curled') {
      paw.curlWeight = 0;
    } else {
      paw.curlWeight += (wantCurl - paw.curlWeight) * settleRate;
    }
    if (paw.idleWeight > 0.992) paw.idleWeight = 1;
    else if (paw.idleWeight < 0.008) paw.idleWeight = 0;
    if (paw.curlWeight > 0.992) paw.curlWeight = 1;
    else if (paw.curlWeight < 0.008) paw.curlWeight = 0;

    // Hard guarantee: while poking a key, paw tip stays strictly on top of the keyboard surface
    if (paw.mode === 'poke') {
      const clamped = this.clampToKeyboardSurface(paw.pos);
      if (clamped.y < paw.pos.y || Math.abs(clamped.x - paw.pos.x) > 0.01) {
        paw.pos.x = clamped.x;
        paw.pos.y = Math.min(paw.pos.y, clamped.y);
      }
    }

    paw.impactSquash = Math.max(0, paw.impactSquash - dt * 7.5);

    const smearDecay = paw.mode === 'idle' || paw.mode === 'curled' ? 14.0 : 3.8;
    for (const s of paw.smears) {
      s.alpha -= dt * smearDecay;
    }
    paw.smears = paw.smears.filter((s) => s.alpha > 0.02);
  }

  // ---- High-fidelity true-scale rendering ----

  private outlineLayer: HTMLCanvasElement | null = null;
  private outlineMask: HTMLCanvasElement | null = null;

  /** Offscreen context for the cat when the builtin black cat gets its outline; otherwise `ctx` itself. */
  private outlineCatLayer(ctx: CanvasRenderingContext2D): CanvasRenderingContext2D {
    if (this.customSkin || this.catBreed !== 'black') return ctx;
    const { width, height } = this.canvas;
    this.outlineLayer ??= document.createElement('canvas');
    this.outlineMask ??= document.createElement('canvas');
    for (const c of [this.outlineLayer, this.outlineMask]) {
      if (c.width !== width || c.height !== height) {
        c.width = width;
        c.height = height;
      }
    }
    const lctx = this.outlineLayer.getContext('2d')!;
    lctx.setTransform(1, 0, 0, 1, 0, 0);
    lctx.clearRect(0, 0, width, height);
    lctx.setTransform(ctx.getTransform());
    return lctx;
  }

  /** Stamps the cat layer around itself in dark grey, then the cat on top: a crisp outline round the whole silhouette, whiskers included. */
  private compositeCatOutline(ctx: CanvasRenderingContext2D, uniformScale: number): void {
    const layer = this.outlineLayer!;
    const mask = this.outlineMask!;
    const mctx = mask.getContext('2d')!;
    const r = Math.max(1, CAT_OUTLINE_WIDTH * uniformScale);
    mctx.setTransform(1, 0, 0, 1, 0, 0);
    mctx.globalCompositeOperation = 'source-over';
    mctx.clearRect(0, 0, mask.width, mask.height);
    for (let i = 0; i < 8; i++) {
      const a = (i * Math.PI) / 4;
      mctx.drawImage(layer, Math.cos(a) * r, Math.sin(a) * r);
    }
    mctx.globalCompositeOperation = 'source-in';
    mctx.fillStyle = CAT_OUTLINE_COLOR;
    mctx.fillRect(0, 0, mask.width, mask.height);
    ctx.save();
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.drawImage(mask, 0, 0);
    ctx.drawImage(layer, 0, 0);
    ctx.restore();
  }

  private render(): void {
    const ctx = this.ctx;
    const cw = this.canvas.width;
    const ch = this.canvas.height;
    if (this.chromaKeyBg) {
      ctx.fillStyle = this.chromaKeyBg;
      ctx.fillRect(0, 0, cw, ch);
    } else {
      ctx.clearRect(0, 0, cw, ch);
    }

    ctx.save();
    const { offsetX, offsetY, uniformScale } = this.getViewportTransform();
    ctx.translate(offsetX, offsetY);
    ctx.scale(uniformScale, uniformScale);

    const breath = Math.sin(this.breathPhase) * (1.0 + this.sleepAmount * 0.65);
    const purrShift = this.squintAmount > 0.4 ? Math.sin(this.elapsed * 22) * 0.45 * this.squintAmount : 0;


    // Layer 1: Desk peripherals (Plan A flat-on-desk 2D Gamepad OR Mini mouse / drawing tablet & mechanical keyboard!)
    // Drawn in Layer 1 BEFORE drawTail (Layer 2) & drawPaw (Layer 4) so BOTH paws and the 3rd-hand tail render cleanly ON TOP!
    const peekP = Math.max(0, Math.min(1, this.peekAmount));
    if (peekP < 0.78) {
      if (this.gamepadActive) {
        this.drawGamepad2D(ctx, peekP);
      } else {
        ctx.save();
        if (peekP > 0.01) {
          ctx.globalAlpha = Math.max(0, 1 - peekP * 1.35);
          ctx.translate(0, peekP * 54);
        }
        if (this.tabletActive) {
          this.drawDrawingTablet(ctx);
        } else if (this.mouseVisible) {
          this.drawMiniMouse(ctx);
        }
        this.drawKeyboard(ctx);
        if (!this.tabletActive && this.mouseVisible) this.drawPadClick(ctx);
        ctx.restore();
      }
    }

    // Apply Edge-Peek transform to cat + paws + FX so ONLY the cat head & gripping paws peek cleanly from the screen border!
    const applyPeek = (c: CanvasRenderingContext2D) => {
      if (peekP > 0.004) {
        const { tx, ty, rot, pivotX, pivotY } = this.peekTransform;
        c.translate(pivotX + tx, pivotY + ty);
        c.rotate(rot);
        c.translate(-pivotX, -pivotY);
      }
    };
    // Builtin black cat: tail, body and paws go to an offscreen layer so they share one outline
    const catCtx = this.outlineCatLayer(ctx);
    catCtx.save();
    applyPeek(catCtx);

    // Layer 2: Plush cat tail (tucks away cleanly when peeking from edge!)
    if (peekP < 0.55) {
      catCtx.save();
      if (peekP > 0.02) catCtx.globalAlpha = Math.max(0, 1 - peekP * 1.9);
      this.drawTail(catCtx);
      catCtx.restore();
    }

    // Layer 3: Exact measured spine-deformable cat silhouette (ears, cheeks, neck, pear belly, grounded hind feet, eyes & tiny whiskers)
    this.drawCatBody(catCtx, breath, purrShift);

    // Helper for 2D Cat Collar Name Tag:
    // Normally drawn AFTER front arms so mouse-reaching/typing shoulder caps never bite into the fish tag;
    // when paws cover the eyes (privacy mode), keep collar behind paws.
    const drawCollarNameTag = () => {
      if (!this.nameTag2d.isCollarActive()) return;
      const neckPt = this.spinePoint(0.38, breath);
      this.nameTag2d.step(this.lastDt, neckPt.x + purrShift, this.scruffSwing, this.scruffAmount);
      const chub = this.customSkin?.contour.bodyChubbiness ?? 1.0;
      this.nameTag2d.drawCollarTag(catCtx, neckPt.x + purrShift, neckPt.y, 52 * chub, this.headTilt);
    };
    const pawsCoverCollar =
      (this.privacyMode && peekP < 0.25) ||
      this.leftPaw.mode === 'privacy' ||
      this.rightPaw.mode === 'privacy' ||
      this.leftPaw.mode === 'groom' ||
      this.rightPaw.mode === 'groom';

    if (pawsCoverCollar) {
      drawCollarNameTag();
    }

    // Layer 4: True-scale velvety cat paws (tapered idle legs / Plan A gamepad paws / edge-gripping peek paws / poking / grooming!)
    if (!this.gamepadActive && this.tabletActive && peekP < 0.78) {
      this.drawTabletStylus(catCtx, peekP);
    }
    this.drawPaw(catCtx, this.leftPaw, breath);
    this.drawPaw(catCtx, this.rightPaw, breath);

    if (!pawsCoverCollar) {
      drawCollarNameTag();
    }

    catCtx.restore();
    if (catCtx !== ctx) this.compositeCatOutline(ctx, uniformScale);

    ctx.save();
    applyPeek(ctx);
    // Layer 4.5: Alive cat comic FX (anger 💢 mark, tail-slam starburst & dust puffs, sleepy Zzz, chin hearts, groom sparkles)
    this.drawCatAliveFx(ctx, performance.now(), breath);
    ctx.restore();

    // K36 butterfly scene: over the cat, outside its outline layer
    const bf = this.idleAct?.kind === 'butterfly' ? this.sceneState : null;
    if (bf?.f && !bf.f.done) {
      drawButterfly2D(ctx, bf.x, bf.y, {
        open: wingOpen(performance.now(), bf.f.mode === 'perch', bf.f.phase),
        tilt: Math.max(-0.5, Math.min(0.5, bf.f.vel.x * BF2_UNIT * 0.004)),
        color: bf.color,
        span: BF2_SPAN,
      });
    }

    // Layer 4.8: Screen-edge-aligned 2D gripping paws hugging flush around the vertical left/right screen border!
    if (peekP > 0.22) {
      this.drawScreenEdgePeekPaws(ctx, peekP);
    }

    // Layer 5: Organic bouncing 3D keycap bubbles & crisp mouse click badges (hidden while peeking or holding gamepad)
    if (this.showKeyBubbles && !this.privacyMode && !this.gamepadActive && peekP < 0.4) {
      this.drawKeyBubbles(ctx);
      this.drawMouseBadges(ctx);
    }

    ctx.restore();
  }

  private onTailDeskSlam(now: number): void {
    this.lastSlamAt = now;
    const hipRight = this.spinePoint(0.84, 0);
    const slamX = Math.min(this.logicalW - 22, hipRight.x + 132);
    const slamY = hipRight.y + 30;

    // Comic white starburst impact + 3 playful dust puffs!
    this.fxParticles.push({
      kind: 'bang',
      x: slamX,
      y: slamY - 4,
      vx: 0,
      vy: -8,
      size: 16,
      createdAt: now,
      lifetime: 240,
    });
    for (const s of [-1, 0, 1]) {
      this.fxParticles.push({
        kind: 'dust',
        x: slamX + s * 6,
        y: slamY,
        vx: s * 36 + (Math.random() - 0.5) * 14,
        vy: -24 - Math.random() * 18,
        size: 6.5 + Math.random() * 2.5,
        createdAt: now,
        lifetime: 460,
      });
    }
    this.deskHopSpring.kick(-38);
    this.squashSpring.kick(2.4);
  }

  declare drawCatAliveFx: typeof drawCat.drawCatAliveFx;
  declare drawTail: typeof drawCat.drawTail;
  declare drawCatBody: typeof drawCat.drawCatBody;
  declare getHeadphoneLedColors: typeof drawCat.getHeadphoneLedColors;
  declare drawHeadphonesBack: typeof drawCat.drawHeadphonesBack;
  declare drawHeadphonesFront: typeof drawCat.drawHeadphonesFront;
  declare drawYawnOrLickMouth: typeof drawCat.drawYawnOrLickMouth;
  declare drawDizzySpiralEye: typeof drawCat.drawDizzySpiralEye;
  declare drawEyes: typeof drawCat.drawEyes;

  declare getTablet2DMetrics: typeof drawDesk.getTablet2DMetrics;
  declare drawDrawingTablet: typeof drawDesk.drawDrawingTablet;
  declare getGamepad2DAnchor: typeof drawDesk.getGamepad2DAnchor;
  declare computeGamepad2DLimbs: typeof drawDesk.computeGamepad2DLimbs;
  declare traceGamepad2DPath: typeof drawDesk.traceGamepad2DPath;
  declare drawGamepad2D: typeof drawDesk.drawGamepad2D;
  declare drawTabletStylus: typeof drawDesk.drawTabletStylus;
  declare drawPadClick: typeof drawDesk.drawPadClick;
  declare drawMiniMouse: typeof drawDesk.drawMiniMouse;
  declare drawKeyboard: typeof drawDesk.drawKeyboard;

  declare drawPlumpCatArm: typeof drawPaws.drawPlumpCatArm;
  declare drawBentCurledArm: typeof drawPaws.drawBentCurledArm;
  declare drawPaw: typeof drawPaws.drawPaw;
  declare drawPrivacyPawCap: typeof drawPaws.drawPrivacyPawCap;
  declare drawScreenEdgePeekPaws: typeof drawPaws.drawScreenEdgePeekPaws;
  declare drawKeyBubbles: typeof drawPaws.drawKeyBubbles;
  declare drawMouseBadges: typeof drawPaws.drawMouseBadges;

  declare drawCustomCatBody: typeof drawCustom.drawCustomCatBody;
  declare drawCustomEyes: typeof drawCustom.drawCustomEyes;
  declare drawCustomPlumpArm: typeof drawCustom.drawCustomPlumpArm;
  declare drawCustomBentArm: typeof drawCustom.drawCustomBentArm;
  declare drawCustomIdleLegDetails: typeof drawCustom.drawCustomIdleLegDetails;
  declare roundRect: typeof drawCustom.roundRect;
  declare trapezoidPath: typeof drawCustom.trapezoidPath;
}
Object.assign(KuroCatEngine.prototype, drawCustom);
Object.assign(KuroCatEngine.prototype, drawPaws);
Object.assign(KuroCatEngine.prototype, drawDesk);
Object.assign(KuroCatEngine.prototype, drawCat);
