// Adapter between the app's input, emotions, agent actions and settings and the 3D cat model's API.
// main.ts drives this the way it drives the 2D engine; it only loads in 3D mode (dynamic import).
import type { AgentCompanionTarget } from '../agents/agentCompanion.ts';
import type { PeekEdge } from '../cat2d/catEngine.ts';
import { Annoyance } from '../cat/annoyance.ts';
import { NAME_TAG_STRAPS, type CatNameTagConfig } from '../cat/catNameTag.ts';
import { CatNameTag2D } from '../cat2d/catNameTag2d.ts';
import type { GlassDir } from '../cat/glassPaws.ts';
import { ShakeDetector } from '../cat/shakeDetector.ts';
import type { CatSkinConfig } from '../cat/catSkins.ts';
import type { PetInteractionTarget, PetTapZone } from '../cat/petInteraction.ts';
import { PAW_BUSY_MS, tailTakesKey } from '../cat/tailKeyTypes.ts';
import type { TailKeyMode } from '../cat/tailKeyTypes.ts';
import { Trackpad } from '../devices/trackpad.ts';
import type { PadPoint } from '../devices/trackpad.ts';
import {
  BIG_SCENES_MAX, mouseChipColors, RIGHT_PAW_CODES, SCENE_FIRST_MS, SCENE_GAP_MAX_MS, SCENE_GAP_MIN_MS, SCENE_MAX_MS,
  SCENE_MIN_MS, SCENE_YAWN_MARGIN_MS, skinToCoat, sleepDelayMs, SMALL_ACTS_FIRST_MS, smallActTimes, vkToCode, codeToVk,
  yawnDelayMs,
} from './cat3dMap.ts';
import type { Rect } from './cat3dMap.ts';
import type { Cat3dAct, Cat3dHandle, Cat3dOptions, Cat3dPadFrame, Cat3dScene } from './catModel3d.js';
import { isModelCoat } from './modelCoats.ts';
import type { Coat3dColors } from './modelCoats.ts';

export type Cat3dSettings = {
  breedId: string;
  skin: CatSkinConfig | null;
  /** The model's own preset coat (coat3d); '' or an unknown id means the skin decides. */
  coat3d: string;
  keyLabels: boolean;
  whiteKeyboard: boolean;
  gaze: 'screen' | 'window';
  fpsCap: 0 | 30 | 60;
  tailKeyMode: TailKeyMode;
  /** The active model coat's colour tweaks (K35), {} otherwise; ignored in "Same as 2D". */
  colors3d: Coat3dColors;
};

/** Everything the adapter reads from the outside world, so tests can inject it. */
export type Cat3dEnv = {
  now(): number;
  hour(): number;
  stageRect(): Rect;
  screenWidth(): number;
  screenHeight(): number;
  random(): number;
  reducedMotion(): boolean;
  /** The 2D cat's boop and dizzy sounds; main.ts passes catAudio. */
  sound(name: 'boop' | 'dizzy'): void;
};

export type Cat3dFactory = (stage: HTMLElement, o: Cat3dOptions) => Cat3dHandle | null;

type Button = 'left' | 'right' | 'middle';

const INITIAL_OPTIONS: Cat3dOptions = {
  showKeyboard: true,
  showMouse: true,
  followKeys: true,
  holdKeys: true,
  keyLabels: true,
  everywhere: true,
  outline: true,
  sleepMs: sleepDelayMs(12),
  // The adapter plays the small idle acts in its rhythm (two before each scene and before the yawn).
  autoActs: false,
};
// The small idle acts in turn, so each one gets seen.
const SMALL_ACTS: readonly Cat3dAct[] = ['tilt', 'ear', 'lick', 'lookL', 'stretch', 'tail', 'lookR'];

const BOARD_WHITE = '#e9e6dc';
const EMOTION_MS = 2800;
// K33: the 2D boop and dizzy lengths.
const BOOP_MS = 1650;
const DIZZY_MS = 3800;
const PET_MS = 1200;
const REMOTE_PET_MS = 1500;
const ANNOY_STEP_MS = 100;
const HOVER_MIN_PX = 6;
const HOVER_WINDOW_MS = 400;
// Petting the face this long brings the hearts (the chin mood), again each time they end while it goes on.
const PET_HEARTS_AFTER_MS = 2000;
const MOUSING_MS = 320;
// K38 edge peek, as in 2D: the stage turns PEEK_TILT about the head and moves it to PEEK_HEAD_X from the edge, half
// way down, so only the head looks in past the screen edge (Rust parks the window flush on it). PEEK_HEAD is the
// model's head at rest projected onto the pet box (CAMERA_EYE, CAMERA_TARGET, CAMERA_FOV_TALL at 420 x 440).
const PEEK_HEAD = { x: 0.5, y: 0.356 };
const PEEK_HEAD_X = 0.16; // the centre of the Rust peek hit-test ellipse
const PEEK_TILT = 1.28; // radians, the 2D tilt
const PEEK_POP = 0.033; // the 2D hover pop-out, 14 of 420 px
const PEEK_PREVIEW = 0.9; // still dragged at the edge: 90 % of the way, as in 2D
// The 2D gripping paw (`drawScreenEdgePeekPaws`), only the part inside the edge; x = 0 is the edge.
const PEEK_PAW_SVG =
  '<svg viewBox="0 -13 19 26"><path d="M-18 -11.5H5.5C14.5 -11.5 17.5 -5.5 17.5 0C17.5 5.5 14.5 11.5 5.5 11.5H-18Z"/>' +
  '<path class="toes" d="M15.6 -4.2L10.6 -3.5M15.6 4.2L10.6 3.5"/></svg>';
const PEEK_PAW_Y = [0.41, 0.66]; // paw centres, fractions of the pet box height

function defaultEnv(host: HTMLElement): Cat3dEnv {
  return {
    now: () => performance.now(),
    hour: () => new Date().getHours(),
    // The parent: #pet-3d fills it, and its own box is turned while peeking.
    stageRect: () => (host.parentElement ?? host).getBoundingClientRect(),
    screenWidth: () => screen.width,
    screenHeight: () => screen.height,
    random: () => Math.random(),
    reducedMotion: () => typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches,
    sound: () => {},
  };
}

/** The model's pet side: cursor right of the head is -1. */
function petSide(stageX: number): -1 | 1 {
  return stageX > 0 ? -1 : 1;
}

export class Cat3dEngine implements PetInteractionTarget, AgentCompanionTarget {
  private readonly handle: Cat3dHandle;
  private readonly env: Cat3dEnv;
  private readonly host: HTMLElement;
  private readonly keys = new Set<string>();
  private readonly buttons = new Set<Button>();
  // K30: held keys the tail presses (a subset of keys), and what the tail rule looks at.
  private tailMode: TailKeyMode = 'smart';
  private readonly tailKeys = new Set<string>();
  private keyTimes: number[] = []; // press times of the last 1000 ms
  private rightTapAt = -Infinity;
  private lastMouseAt = -Infinity;
  private leftMouse = false;
  private gaze: 'screen' | 'window' = 'screen';
  // Mirrors the model's `everywhere` option so window-gaze mode only toggles it on a change.
  private everywhereOn = true;
  private hoverAnchor: { x: number; y: number; t: number } | null = null;
  private petUntil = 0;
  // The petting the hearts count: a stroke off the head for a moment does not restart it.
  private petStartAt = 0;
  private petLastAt = -Infinity;
  private heartsUntil = 0;
  private boopUntil = 0;
  private idleTimer: ReturnType<typeof setTimeout> | undefined;
  // K36 idle scenes. `sceneAt` is the idle time at which sceneTimer fires, summed from the timer delays (env.now() is
  // not used, so mocked timers work).
  private sceneTimer: ReturnType<typeof setTimeout> | undefined;
  private sceneAt = 0;
  // Idle time of the yawn, big scenes since the last input, the small-act timers and the next act in SMALL_ACTS.
  private yawnAt = 0;
  private bigScenes = 0;
  private smallTimers: ReturnType<typeof setTimeout>[] = [];
  private smallActN = 0;
  // A scene started since the last input, so the model needs an idleScene(null) (also frees a keyboard left away).
  private sceneSinceTouch = false;
  private keyboardAway = false;
  // What the model was last told (the day value is in INITIAL_OPTIONS).
  private sleepMs = sleepDelayMs(12);
  // K31: the 2D cat's annoyance rules. No frame loop here, so key presses and a timer step them.
  private readonly annoyance = new Annoyance();
  // K32: the collar and name tag, the 2D drawing on a plane at the model's neck.
  private readonly nameTag = new CatNameTag2D();
  private collarDirty = false;
  private readonly paintCollar = (ctx: CanvasRenderingContext2D, dt: number, sway: number): boolean => {
    this.nameTag.step(dt, sway, 0, 0);
    const moving = this.nameTag.isAnimating();
    // One more drawing after it stops, at rest.
    if (!moving && !this.collarDirty) return false;
    this.collarDirty = moving;
    ctx.clearRect(0, 0, 160, 90);
    this.nameTag.drawCollarTag(ctx, 80, 14, 58, 0, false);
    return true;
  };
  // The 2D cat's shake rule: shaking the window by a drag makes the cat dizzy.
  private readonly shake = new ShakeDetector();
  private dizzySoundAt = -Infinity;
  private dragging = false;
  private annoyTimer: ReturnType<typeof setTimeout> | undefined;
  private annoyStepAt = -Infinity;
  private privacy = false;
  private readonly pad = new Trackpad();
  private keyLabels = true;
  private chipColors = mouseChipColors('black', null);
  // Last overCat from onWindowCursor.
  private overCat = false;
  private disposed = false;
  // While paused the model is frozen, so new key caps and mouse chips would only pile up.
  private paused = false;
  // K38: the docked edge and the live preview while still dragged; the paws are made on the first peek.
  private peekEdge: PeekEdge = 'none';
  private peekPreview: PeekEdge = 'none';
  private peekPaws: HTMLElement[] = [];

  constructor(handle: Cat3dHandle, host: HTMLElement, env: Partial<Cat3dEnv> = {}) {
    this.handle = handle;
    this.host = host;
    this.env = { ...defaultEnv(host), ...env };
    this.touch();
  }

  /** Resolves null when the model cannot start (no WebGL), so the caller stays on 2D. */
  static async create(
    host: HTMLElement,
    factory?: Cat3dFactory,
    env?: Partial<Cat3dEnv>,
  ): Promise<Cat3dEngine | null> {
    // Dynamic import keeps three and the model out of the 2D bundle.
    const make = factory ?? (await import('./catModel3d.js')).createCat3d;
    const handle = make(host, { ...INITIAL_OPTIONS });
    return handle ? new Cat3dEngine(handle, host, env) : null;
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    clearTimeout(this.idleTimer);
    clearTimeout(this.sceneTimer);
    this.clearSmallActs();
    clearTimeout(this.annoyTimer);
    if (this.peeking) this.host.style.transform = '';
    for (const paw of this.peekPaws) paw.remove();
    this.handle.destroy();
  }

  applySettings(s: Cat3dSettings): void {
    const preset = isModelCoat(s.coat3d);
    const c: Coat3dColors = preset ? s.colors3d : {};
    this.handle.setOptions({
      // Every tweak is sent, '' when unset, so none is left over from the last coat.
      eyeColor: c.eyeColor ?? '', eyeColorRight: c.rightEyeColor ?? '', earColor: c.earColor ?? '',
      innerEarColor: c.innerEarColor ?? '',
      armColor: c.armColor ?? '', pawColor: c.pawColor ?? '', accentColor: c.accentColor ?? '',
      ...(preset ? { coat: s.coat3d } : skinToCoat(s.breedId, s.skin)),
      keyLabels: s.keyLabels && !this.peeking,
      boardColor: s.whiteKeyboard ? BOARD_WHITE : '',
      fpsCap: s.fpsCap,
    });
    this.keyLabels = s.keyLabels;
    this.chipColors = mouseChipColors(s.breedId, s.skin, c.accentColor);
    this.gaze = s.gaze;
    this.tailMode = s.tailKeyMode;
    if (s.gaze === 'screen') {
      this.handle.setOptions({ everywhere: true });
      this.everywhereOn = true;
    }
    // The coat may have changed the paw colours.
    if (this.peeking) this.placePeek();
  }

  /** The per-cat collar and name tag (same config as 2D); both off hides the collar. */
  setNameTag(config: CatNameTagConfig): void {
    this.nameTag.setConfig(config);
    this.collarDirty = true;
    const on = this.nameTag.isCollarActive();
    const strap = NAME_TAG_STRAPS[config.strap] ?? NAME_TAG_STRAPS.red;
    this.handle.setOptions({
      collarPaint: on ? this.paintCollar : null,
      collarBand: on ? { color: strap.color, edge: strap.edgeColor } : null,
    });
  }

  setPrivacyMode(on: boolean): void {
    // main.ts syncs this on every settings change; only a real change may touch the model or our sets.
    if (on === this.privacy) return;
    this.privacy = on;
    // The model drops its held keys itself in setSecure; keep our sets in step.
    this.keys.clear();
    this.tailKeys.clear();
    this.buttons.clear();
    if (on) this.stopScenes();
    this.handle.setSecure(on);
    if (!on) this.touch();
  }

  setPaused(on: boolean): void {
    // main.ts also calls this at startup and on every game/GPU-eco update; only a real change restarts the idle wait.
    const changed = on !== this.paused;
    this.paused = on;
    this.handle.pause(on);
    if (!changed) return;
    if (on) this.stopScenes();
    else this.touch();
  }

  // Keyboard and mouse

  onKeyDown(vk: number, repeat = false): void {
    this.touch();
    if (repeat || this.paused) return;
    const code = vkToCode(vk) ?? `Vk${vk.toString(16)}`;
    if (this.keys.has(code)) return;
    const now = this.env.now();
    this.keyTimes = this.keyTimes.filter((t) => now - t < 1000);
    this.keyTimes.push(now);
    const pawKeys = [...this.keys].filter((k) => !this.tailKeys.has(k));
    const onTailHalf = RIGHT_PAW_CODES.has(code);
    const takes = tailTakesKey(this.tailMode, {
      isSpace: code === 'Space',
      onTailHalf,
      pawKeysHeld: pawKeys.length,
      tailPawBusy: pawKeys.some((k) => RIGHT_PAW_CODES.has(k)) || now - this.rightTapAt < PAW_BUSY_MS,
      mousing: this.buttons.size > 0 || now - this.lastMouseAt < MOUSING_MS,
      keysLastSecond: this.keyTimes.length,
    });
    if (takes) this.tailKeys.add(code);
    else if (onTailHalf) this.rightTapAt = now;
    this.nameTag.onTypingImpulse(onTailHalf ? 1 : -1);
    this.press(this.keys, code);
    if (!this.privacy) this.annoyance.onKeyDown(now, this.keyTimes);
    this.stepAnnoy(now);
  }

  onKeyUp(vk: number): void {
    this.touch();
    const code = vkToCode(vk) ?? `Vk${vk.toString(16)}`;
    this.tailKeys.delete(code);
    this.release(this.keys, code);
  }

  /** K15: the toy mouse on the cat's left paw (the screen's right); the model moves the keyboard and swaps paws. */
  setLeftMouse(left: boolean): void {
    if (left === this.leftMouse) return;
    this.leftMouse = left;
    this.handle.setOptions({ leftMouse: left });
  }

  setTrackpad(on: boolean): void {
    if (on === this.pad.enabled) return;
    this.pad.setEnabled(on);
    this.handle.setPadSource(on ? () => this.padFrame() : null);
  }

  onTrackpad(points: readonly PadPoint[]): void {
    if (!this.pad.enabled) return;
    this.pad.setContacts(points);
    if (points.length === 0) return;
    this.touch();
    // Same rule as the mouse: over the pet it only counts as activity.
    if (this.overCat) this.handle.wake();
    else this.handle.mouseMoved();
  }

  onGlobalMouseMove(nx: number, ny: number, x?: number, y?: number): void {
    this.touch();
    this.lastMouseAt = this.env.now();
    this.pad.onPointerMove(nx, ny);
    // Mouse mode would pull the head off the cursor, so hovering the pet only counts as activity.
    if (this.overCat) {
      this.handle.wake();
      return;
    }
    // Screen pixels: the model derives the puck's velocity from them.
    this.handle.pointerMoved(x ?? nx * this.env.screenWidth(), y ?? ny * this.env.screenHeight());
    this.handle.mouseMoved();
  }

  onMouseDown(button: string, point?: PadPoint): void {
    this.touch();
    if (!isButton(button) || !this.press(this.buttons, button)) return;
    if (this.pad.enabled) {
      this.pad.press(point);
      return;
    }
    if (!this.keyLabels || this.paused || this.peeking) return;
    const bg = this.chipColors[button];
    this.handle.mouseChip(button, bg, button === 'right' && bg === '#ff7b3b' ? '#ffffff' : '#14161a');
  }

  onMouseUp(button: string): void {
    this.touch();
    if (isButton(button)) this.release(this.buttons, button);
  }

  onMouseWheel(delta = 0, glass: GlassDir = 0, still = false): void {
    this.touch();
    this.pad.onScroll(delta);
    this.handle.wheel(delta, this.paused || this.peeking ? 0 : glass, still);
  }

  onPrivacyTyping(): void {
    this.wake();
  }

  // Cursor over the window: gaze and head petting. Not counted as activity, because the poll never stops.

  onWindowCursor(winX: number, winY: number, overCat: boolean): void {
    // winX / winY are fractions of the pet box, which is the 3D stage; model units are -1..1, y down.
    const st = this.env.stageRect();
    const [relX, relY] = this.unpeek(winX, winY);
    const x = relX * 2 - 1;
    const y = relY * 2 - 1;
    // 2D: the docked head pops out a little further while the cursor is on it.
    const pop = this.peeking && overCat !== this.overCat;
    this.overCat = overCat;
    if (pop) this.placePeek();
    this.followCursor(winX, winY, x, y);
    this.stroke(relX * st.width, relY * st.height, x, y, overCat);
  }

  onCatTapAtClientPoint(clientX: number, clientY: number): void {
    const [x, y] = this.modelPoint(clientX, clientY);
    // The name tag first, as in 2D: it calls the cat.
    if (this.nameTag.isCollarActive() && this.handle.overCollar(x, y)) {
      this.wake();
      this.handle.playAct('ear');
      this.nameTag.triggerGlint();
      this.nameTag.kick(1.15);
      return;
    }
    // A click on the face boops it, as in 2D; hovering pets.
    if (this.handle.overHead(x, y)) return this.triggerBoopDemo();
    this.wake();
    if (this.handle.overPet(x, y)) this.handle.playAct('ear');
  }

  /** The cat's torso (not its head, legs, paws or tail, which sit on the keys) is under this client point: a double-click there peeks. */
  isBodyAt(clientX: number, clientY: number): boolean {
    const [x, y] = this.modelPoint(clientX, clientY);
    return this.handle.overBody(x, y);
  }

  /** The vk of the 3D key under this client point (a click there makes the cat press it), or null. */
  keyAt(clientX: number, clientY: number): number | null {
    const [x, y] = this.modelPoint(clientX, clientY);
    const code = this.handle.keyAt(x, y);
    return code ? codeToVk(code) : null;
  }

  /** A client point in the model's -1..1 stage coordinates, undoing the peek turn. */
  private modelPoint(clientX: number, clientY: number): [number, number] {
    const r = this.env.stageRect();
    const [relX, relY] = this.unpeek((clientX - r.left) / r.width, (clientY - r.top) / r.height);
    return [relX * 2 - 1, relY * 2 - 1];
  }

  // PetInteractionTarget and AgentCompanionTarget

  triggerHappyDemo(duration = EMOTION_MS): void {
    this.wake();
    this.calm();
    this.handle.pet(duration);
  }

  triggerChinScratchDemo(duration = EMOTION_MS): void {
    if (this.privacy) return;
    this.wake();
    this.calm();
    this.handle.pet(duration);
    this.handle.setMood('chin', duration);
  }

  triggerCrossDemo(): void {
    this.wake();
    const now = this.env.now();
    this.annoyance.force(now);
    this.handle.setMood('cross');
    // It cools down from here like typed annoyance.
    this.annoyStepAt = now;
    this.armAnnoy();
  }

  triggerBoopDemo(): void {
    if (this.privacy) return;
    this.wake();
    this.calm();
    this.handle.setMood('boop', BOOP_MS);
    this.env.sound('boop');
    // As in 2D, hovering does not pet during the boop (that would shut its eyes), and the hearts count starts over.
    this.boopUntil = this.env.now() + BOOP_MS;
    this.petUntil = 0;
    this.petLastAt = -Infinity;
    this.hoverAnchor = null;
  }

  triggerDizzyDemo(duration = DIZZY_MS): void {
    if (this.privacy) return;
    this.wake();
    this.calm();
    this.handle.setMood('dizzy', duration);
    // 2D plays the dizzy sound at most every 2.4 s.
    const now = this.env.now();
    if (now - this.dizzySoundAt > 2400) {
      this.dizzySoundAt = now;
      this.env.sound('dizzy');
    }
  }

  triggerSleepDemo(): void {
    // No yawn or scene timer: a sleeping cat must not yawn or play later.
    clearTimeout(this.idleTimer);
    this.stopScenes();
    this.calm();
    this.handle.fastForwardToSleep();
  }

  triggerWakeDemo(): void {
    this.wake();
    this.calm();
  }

  triggerCuriousDemo(): void {
    this.wake();
    this.calm();
    this.handle.stare();
  }

  callCatByName(): void {
    this.wake();
    this.handle.stare();
    this.nameTag.triggerGlint();
    this.nameTag.kick(1.15);
  }

  triggerTailPatDemo(): void {
    this.wake();
    this.handle.playAct('tail');
  }

  applyRemotePet(_zone: 'head' | 'chin', petX = 0.5): void {
    this.touch();
    this.calm();
    this.handle.pet(REMOTE_PET_MS, petX < 0.5 ? -1 : 1);
  }

  applyRemoteTap(zone: PetTapZone): void {
    this.wake();
    // 2D boops on these zones, which ends a cross mood.
    if (zone === 'head' || zone === 'nose' || zone === 'chin') this.calm();
    if (zone === 'head') this.handle.pet(PET_MS);
    else this.handle.playAct('ear');
  }

  // The 3D cat keeps its pose while the window is dragged or resized; only a shake (dizzy) shows.
  setDragging(dragging: boolean, _velX?: number): void {
    if (dragging !== this.dragging) this.shake.reset();
    this.dragging = dragging;
  }

  updateDragVelocity(velX: number, velY = 0): void {
    if (!this.dragging || this.privacy) return;
    const clamp = (v: number) => Math.max(-2.8, Math.min(2.8, v));
    if (this.shake.record(clamp(velX), clamp(velY), this.env.now())) this.triggerDizzyDemo();
  }
  resize(): void {}

  /** Rust's docked edge (after a drag, or 'none' when pulled off it); ends the preview, as in 2D. */
  setPeekEdge(edge: PeekEdge): void {
    const hadPreview = this.peekPreview !== 'none';
    this.peekPreview = 'none';
    if (edge === this.peekEdge && !hadPreview) return;
    if (edge !== this.peekEdge && edge !== 'none') this.calm();
    this.peekEdge = edge;
    this.updatePeek();
  }

  /** The live preview while the cat is still dragged at an edge. */
  setPeekPreview(edge: PeekEdge): void {
    if (edge === this.peekPreview) return;
    this.peekPreview = edge;
    if (edge !== 'none') this.handle.playAct('ear');
    this.updatePeek();
  }

  // Internals

  /**
   * Input: ends a scene and restarts the idle clocks (two small acts, first scene, yawn); the model's own sleep delay
   * follows the hour.
   */
  private touch(): void {
    if (this.disposed) return;
    this.endScene();
    clearTimeout(this.idleTimer);
    clearTimeout(this.sceneTimer);
    this.clearSmallActs();
    const hour = this.env.hour();
    this.yawnAt = yawnDelayMs(hour);
    // As in 2D, a peeking cat does not yawn, sleep or play (the model clamps Infinity to its 2 h maximum).
    if (!this.peeking) this.idleTimer = setTimeout(() => this.handle.playAct('yawn'), this.yawnAt);
    const sleepMs = this.peeking ? Infinity : sleepDelayMs(hour);
    if (sleepMs !== this.sleepMs) {
      this.sleepMs = sleepMs;
      this.handle.setOptions({ sleepMs });
    }
    if (this.paused || this.privacy || this.peeking) return;
    this.bigScenes = 0;
    this.sceneAt = SCENE_FIRST_MS;
    this.sceneTimer = setTimeout(() => this.startScene(), SCENE_FIRST_MS);
    this.armSmallActs(SMALL_ACTS_FIRST_MS, 0);
  }

  private endScene(): void {
    if (this.sceneSinceTouch) this.handle.idleScene(null);
    this.sceneSinceTouch = false;
    this.keyboardAway = false;
  }

  private stopScenes(): void {
    this.endScene();
    clearTimeout(this.sceneTimer);
    this.clearSmallActs();
  }

  /**
   * Plays one scene, then two small acts in the gap and the next scene. After BIG_SCENES_MAX scenes, or when the next
   * would not end 5 s before the yawn, the last two small acts come before the yawn and the scenes stop for good.
   */
  private startScene(): void {
    if (this.paused || this.privacy || this.env.reducedMotion() || this.handle.state() === 'sleeping') return;
    // Always three draws, in this order, so a scripted random sequence stays in step.
    const rKind = this.env.random();
    const rLen = this.env.random();
    const rGap = this.env.random();
    const start = this.sceneAt;
    const room = this.yawnAt - SCENE_YAWN_MARGIN_MS - start;
    if (room < SCENE_MIN_MS) {
      this.armSmallActs(smallActTimes(start, this.yawnAt), start);
      return;
    }
    const kind: Cat3dScene = rKind < 0.5 || this.keyboardAway ? 'butterfly' : 'keyboard';
    const len = Math.round(SCENE_MIN_MS + rLen * (Math.min(SCENE_MAX_MS, room) - SCENE_MIN_MS));
    const gap = Math.round(SCENE_GAP_MIN_MS + rGap * (SCENE_GAP_MAX_MS - SCENE_GAP_MIN_MS));
    this.handle.idleScene(kind, len);
    this.sceneSinceTouch = true;
    if (kind === 'keyboard') this.keyboardAway = true;
    const end = start + len;
    if (++this.bigScenes >= BIG_SCENES_MAX) {
      this.armSmallActs(smallActTimes(end, this.yawnAt), start);
      return;
    }
    this.armSmallActs(smallActTimes(end, end + gap), start);
    this.sceneAt = end + gap;
    this.sceneTimer = setTimeout(() => this.startScene(), len + gap);
  }

  /** Arms a small act at each idle time in `at`; `nowAt` is the idle time now. */
  private armSmallActs(at: readonly number[], nowAt: number): void {
    this.smallTimers = at.map((t) => setTimeout(() => this.playSmallAct(), t - nowAt));
  }

  private clearSmallActs(): void {
    for (const id of this.smallTimers) clearTimeout(id);
    this.smallTimers = [];
  }

  /** The next act in SMALL_ACTS, unless a scene could not start now either. */
  private playSmallAct(): void {
    if (this.paused || this.privacy || this.env.reducedMotion() || this.handle.state() === 'sleeping') return;
    this.handle.playAct(SMALL_ACTS[this.smallActN++ % SMALL_ACTS.length]);
  }

  private wake(): void {
    this.touch();
    this.handle.wake();
  }

  private get peeking(): boolean {
    return this.peekEdge !== 'none' || this.peekPreview !== 'none';
  }

  /** Enters, moves or leaves the peek pose; any change wakes the cat, as in 2D. */
  private updatePeek(): void {
    const on = this.peeking;
    if (on) this.stopScenes();
    // The desk, mouse, tail and key chips go while peeking (2D fades them out); the paws still press the hidden keys.
    this.handle.setOptions({ showKeyboard: !on, showMouse: !on, showTail: !on, keyLabels: this.keyLabels && !on });
    this.wake();
    this.placePeek();
  }

  /** The turn of the stage, as fractions of it and radians (2D's `computePeekTransform2D`); null when not peeking. */
  private peekPose(): { edge: 'left' | 'right'; dx: number; dy: number; rot: number } | null {
    const preview = this.peekPreview !== 'none';
    const edge = preview ? this.peekPreview : this.peekEdge;
    if (edge === 'none') return null;
    const k = preview ? PEEK_PREVIEW : 1;
    const pop = preview || (this.overCat && !this.privacy) ? PEEK_POP : 0;
    const headX = edge === 'left' ? PEEK_HEAD_X + pop : 1 - PEEK_HEAD_X - pop;
    const rot = (edge === 'left' ? PEEK_TILT : -PEEK_TILT) * k;
    return { edge, dx: (headX - PEEK_HEAD.x) * k, dy: (0.5 - PEEK_HEAD.y) * k, rot };
  }

  /** Turns the stage (pet.css eases it) and shows the gripping paws on the edge. */
  private placePeek(): void {
    const pose = this.peekPose();
    const style = this.host.style;
    style.transformOrigin = `${PEEK_HEAD.x * 100}% ${PEEK_HEAD.y * 100}%`;
    style.transform = pose ? `translate(${pose.dx * 100}%, ${pose.dy * 100}%) rotate(${pose.rot}rad)` : '';
    const parent = this.host.parentElement;
    if (!parent) return;
    const fresh = pose !== null && this.peekPaws.length === 0;
    if (fresh) {
      this.peekPaws = PEEK_PAW_Y.map((y) => {
        const paw = document.createElement('div');
        paw.className = 'cat3d-peek-paw';
        paw.innerHTML = PEEK_PAW_SVG;
        paw.style.top = `${y * 100}%`;
        parent.appendChild(paw);
        return paw;
      });
    }
    if (pose) {
      const { paw, line } = this.handle.peekColors();
      for (const el of this.peekPaws) {
        el.dataset.edge = pose.edge;
        el.style.setProperty('--paw', paw);
        el.style.setProperty('--paw-line', line);
      }
    }
    // A layout pass first, so new paws slide in from their hidden spot.
    if (fresh) void parent.offsetWidth;
    for (const el of this.peekPaws) el.classList.toggle('shown', pose !== null);
  }

  /** A point on the pet box (fractions) to the same point of the turned stage; unchanged when not peeking. */
  private unpeek(relX: number, relY: number): [number, number] {
    const pose = this.peekPose();
    if (!pose) return [relX, relY];
    const { width: w, height: h } = this.env.stageRect();
    const px = (relX - PEEK_HEAD.x - pose.dx) * w;
    const py = (relY - PEEK_HEAD.y - pose.dy) * h;
    const c = Math.cos(pose.rot);
    const s = Math.sin(pose.rot);
    return [PEEK_HEAD.x + (px * c + py * s) / w, PEEK_HEAD.y + (py * c - px * s) / h];
  }

  /** Advances the annoyance to `now` and reports a mood flip; keeps stepping while there is anything to cool. */
  private stepAnnoy(now: number): void {
    const dt = Math.min(0.25, (now - this.annoyStepAt) / 1000);
    this.annoyStepAt = now;
    const msSinceKey = now - (this.keyTimes[this.keyTimes.length - 1] ?? -Infinity);
    const suppressed = this.paused || this.privacy || this.handle.state() === 'sleeping';
    const flip = this.annoyance.step(now, dt, this.keyTimes, msSinceKey, suppressed);
    if (flip) this.handle.setMood(flip === 'cross' ? 'cross' : null);
    const a = this.annoyance;
    if (a.level > 0 || a.cross || msSinceKey < 1000) this.armAnnoy();
    else clearTimeout(this.annoyTimer);
  }

  private armAnnoy(): void {
    if (this.disposed) return;
    clearTimeout(this.annoyTimer);
    this.annoyTimer = setTimeout(() => this.stepAnnoy(this.env.now()), ANNOY_STEP_MS);
  }

  /** The happy and other demos end a cross mood at once, as in 2D. */
  private calm(): void {
    const wasCross = this.annoyance.cross;
    this.annoyance.reset();
    if (wasCross) this.handle.setMood(null);
  }

  /** True when `v` was not held yet. */
  private press<T>(set: Set<T>, v: T): boolean {
    const before = set.size;
    set.add(v);
    if (set.size === before) return false;
    this.pushInput();
    return true;
  }

  private release<T>(set: Set<T>, v: T): void {
    if (set.delete(v)) this.pushInput();
  }

  private padFrame(): Cat3dPadFrame | null {
    const target = this.pad.getTarget();
    if (!target) return null;
    const mark = this.pad.clickMark();
    return {
      x: target.x,
      y: target.y,
      pressed: this.pad.pressed,
      contacts: this.pad.points.map(({ x, y }) => ({ x, y })),
      click: mark ? { x: mark.point.x, y: mark.point.y, scale: mark.scale, opacity: mark.opacity } : null,
    };
  }

  private pushInput(): void {
    // Copies: the model may keep what it is given.
    this.handle.setInput(new Set(this.keys), new Set(this.buttons), new Set(this.tailKeys));
  }

  private followCursor(relX: number, relY: number, x: number, y: number): void {
    if (this.gaze === 'window') {
      const inside = relX >= 0 && relX <= 1 && relY >= 0 && relY <= 1;
      if (inside !== this.everywhereOn) {
        this.handle.setOptions({ everywhere: inside });
        this.everywhereOn = inside;
      }
      if (!inside) return;
    }
    this.handle.lookAt(x, y);
  }

  /** Moving at least HOVER_MIN_PX over the head within HOVER_WINDOW_MS pets; leaving the head releases. */
  private stroke(px: number, py: number, x: number, y: number, overCat: boolean): void {
    const now = this.env.now();
    // As in 2D: no petting while booped or while the left button is held.
    if (overCat && now >= this.boopUntil && !this.buttons.has('left') && this.handle.overHead(x, y)) {
      const a = this.hoverAnchor;
      if (a && now - a.t <= HOVER_WINDOW_MS) {
        if (Math.hypot(px - a.x, py - a.y) < HOVER_MIN_PX) return;
        this.touch();
        this.handle.pet(PET_MS, petSide(x));
        if (now - this.petLastAt > PET_MS) this.petStartAt = now;
        this.petLastAt = now;
        this.petUntil = now + PET_MS;
        if (!this.privacy && now - this.petStartAt >= PET_HEARTS_AFTER_MS && now >= this.heartsUntil) {
          this.calm();
          this.handle.setMood('chin', EMOTION_MS);
          this.heartsUntil = now + EMOTION_MS;
        }
      }
      this.hoverAnchor = { x: px, y: py, t: now };
      return;
    }
    this.hoverAnchor = null;
    // Only while the model is still petting; it auto-releases after PET_MS.
    if (now < this.petUntil) {
      this.petUntil = 0;
      this.handle.releasePet();
    }
  }
}

function isButton(b: string): b is Button {
  return b === 'left' || b === 'right' || b === 'middle';
}
