// K54: the webview side of the native 3D cat. Rust draws it and reads the hook's input and the cursor itself; this
// forwards what only the webview knows (menu and agent actions, virtual keys, taps, settings, peek, drag) as JSON
// events, reports the stage rect and hands the head's and hat's anchors to the bubbles.
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { CatNameTagConfig } from '../cat/catNameTag.ts';
import type { CatSkinConfig } from '../cat/catSkins.ts';
import type { PetInteractionEvent, PetTapZone } from '../cat/petInteraction.ts';
import type { TailKeyMode } from '../cat/tailKeyTypes.ts';
import type { Coat3dColors, Coat3dStyle } from './modelCoats.ts';

export type PeekEdge = 'none' | 'left' | 'right';

type Cat3dSettings = {
  breedId: string;
  skin: CatSkinConfig | null;
  /** The model's own preset coat (coat3d); '' or an unknown id means the skin decides. */
  coat3d: string;
  keyLabels: boolean;
  whiteKeyboard: boolean;
  /** '65', 'tkl' or '108'. */
  keyboardLayout?: string;
  /** 'auto' takes the coat's fur colour. */
  keyboardColor?: 'black' | 'white' | 'auto';
  gaze: 'screen' | 'window';
  fpsCap: 0 | 30 | 60;
  tailKeyMode: TailKeyMode;
  useMouse: boolean;
  /** The custom skin's colours and layers (K35, K71), {} otherwise. */
  colors3d: Coat3dColors;
  style3d: Coat3dStyle;
  /** K61: a hat id (cat-scene3d HAT_IDS) or 'none'. */
  hat: string;
  /** K111: the ribbon on the tail. */
  tailRibbon: boolean;
  /** K133: an idle scene over the input after some minutes of work. */
  slackOff: boolean;
  slackOffMinutes: number;
  musicBox: boolean;
  musicBoxType: string;
};

type NativeEvent = { ev: string } & Record<string, unknown>;

/** `kuro-cat-anchors`, sent when it changed: stage fractions, y down. */
type NativeAnchors = {
  /** K58: the head, only while a reminder bubble shows. */
  head: [number, number] | null;
  /** K61: how far the worn hat rises above the ears, a fraction of the stage height (0 without one). */
  hatLift: number;
};

/** What main.ts, the agent companion and pet interactions call on the 3D cat. */
export class NativeCat3d {
  /** K61: how far the worn hat rises above the ears, a fraction of the stage height; the bubbles over the head clear it. */
  hatLift = 0;
  private queue: NativeEvent[] = [];
  private disposed = false;
  private readonly unlisten: Promise<UnlistenFn>[];

  /**
   * `canvas` is #pet-canvas (the stage and pointer target); `onHead` gets the head in window CSS pixels while a
   * reminder bubble shows; `onHatLift` runs when `hatLift` changes.
   */
  constructor(
    private readonly canvas: HTMLElement,
    onHead: (x: number, y: number) => void,
    onHatLift: () => void,
  ) {
    this.unlisten = [
      listen<NativeAnchors>('kuro-cat-anchors', (e) => {
        const lift = e.payload.hatLift ?? 0;
        if (lift !== this.hatLift) {
          this.hatLift = lift;
          onHatLift();
        }
        const head = e.payload.head;
        if (!head) return;
        const r = canvas.getBoundingClientRect();
        onHead(r.left + head[0] * r.width, r.top + head[1] * r.height);
      }),
    ];
  }

  /** Frames drawn so far: the FPS readout. */
  frames(): Promise<number> {
    return invoke<number>('native3d_frames').catch(() => 0);
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    for (const p of this.unlisten) void p.then((off) => off());
  }

  /** Whether the cat's torso is under this client point (Rust's scene): a double-click there peeks. */
  bodyAt(clientX: number, clientY: number): Promise<boolean> {
    return invoke<boolean>('native3d_body_at', this.rel(clientX, clientY));
  }

  applySettings(s: Cat3dSettings): void {
    const reducedMotion = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
    this.send({ ev: 'settings', ...s, reducedMotion });
  }

  setNameTag(config: CatNameTagConfig): void {
    this.send({ ev: 'nameTag', config });
  }

  setPrivacyMode(on: boolean): void {
    this.send({ ev: 'privacy', on });
  }

  setPaused(on: boolean): void {
    this.send({ ev: 'pause', on });
  }

  setLeftMouse(on: boolean): void {
    this.send({ ev: 'leftMouse', on });
  }

  setTrackpad(on: boolean): void {
    this.send({ ev: 'trackpad', on });
  }

  setPeekEdge(edge: PeekEdge): void {
    this.send({ ev: 'peekEdge', edge });
  }

  setPeekPreview(edge: PeekEdge): void {
    this.send({ ev: 'peekPreview', edge });
  }

  setDragging(on: boolean): void {
    this.send({ ev: 'drag', on });
  }

  updateDragVelocity(vx: number, vy = 0): void {
    this.send({ ev: 'dragVelocity', vx, vy });
  }

  onKeyDown(vk: number, repeat = false, agent = false): void {
    this.send({ ev: 'keyDown', vk, repeat, agent });
  }

  onKeyUp(vk: number): void {
    this.send({ ev: 'keyUp', vk });
  }

  groove(ms: number): void {
    this.send({ ev: 'groove', ms });
  }

  onMouseUp(button: string): void {
    this.send({ ev: 'mouseUp', button });
  }

  onCatTapAtClientPoint(clientX: number, clientY: number): void {
    this.send({ ev: 'catTap', ...this.rel(clientX, clientY) });
  }

  // The demos as the same interaction events cat-core's PetCommand::from_interaction reads.

  triggerHappyDemo(durationMs?: number): void {
    this.emotion('happy', durationMs);
  }

  triggerCrossDemo(): void {
    this.emotion('cross');
  }

  triggerBoopDemo(): void {
    this.emotion('boop');
  }

  triggerChinScratchDemo(durationMs?: number): void {
    this.emotion('chin', durationMs);
  }

  triggerDizzyDemo(durationMs?: number): void {
    this.emotion('dizzy', durationMs);
  }

  /** K114: an agent finished a job; the core picks the mood. */
  triggerDoneDemo(): void {
    this.emotion('done');
  }

  /** K114: sparkle, stars, idea or drowsy; the core sets how long. */
  triggerEyesDemo(mood: string): void {
    this.emotion(mood);
  }

  triggerSleepDemo(): void {
    this.emotion('sleep');
  }

  /** K59: a reminder is due; the core opens the mouth and plays a random meow. */
  triggerMeow(): void {
    this.emotion('meow');
  }

  triggerCuriousDemo(): void {
    this.emotion('curious');
  }

  triggerWakeDemo(): void {
    this.emotion('wake');
  }

  triggerTailPatDemo(): void {
    this.send({ ev: 'tailPat' });
  }

  applyRemotePet(zone: 'head' | 'chin', petX = 0.5): void {
    // Always sent: Rust's default is 0, this one 0.5.
    this.interaction({ kind: 'pet', zone, petX });
  }

  applyRemoteTap(zone: PetTapZone): void {
    this.interaction({ kind: 'tap', zone });
  }

  /** A test build's button. */
  playScene(scene: string): void {
    this.send({ ev: 'playScene', scene });
  }

  callCatByName(): void {
    this.interaction({ kind: 'callName' });
  }

  private emotion(emotion: string, durationMs?: number): void {
    this.interaction({ kind: 'emotion', emotion, durationMs });
  }

  private interaction(event: PetInteractionEvent): void {
    this.send({ ev: 'interaction', event });
  }

  /** A client point as fractions of the #pet-canvas box, y down. */
  private rel(clientX: number, clientY: number): { relX: number; relY: number } {
    const r = this.canvas.getBoundingClientRect();
    return { relX: (clientX - r.left) / r.width, relY: (clientY - r.top) / r.height };
  }

  /** Queues an event; one invoke per microtask carries them all, in order. */
  private send(e: NativeEvent): void {
    if (this.disposed) return;
    this.queue.push(e);
    if (this.queue.length > 1) return;
    queueMicrotask(() => {
      const events = this.queue;
      this.queue = [];
      void invoke('native3d_events', { events }).catch(() => {});
    });
  }
}
