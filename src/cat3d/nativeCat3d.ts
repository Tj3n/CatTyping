// K54: the webview side of the native 3D cat. Rust draws it and reads the hook's input and the cursor itself; this
// forwards what only the webview knows (menu and agent actions, virtual keys, taps, settings, peek, drag) as JSON
// events, reports the stage rect, plays the cat's sounds and draws its DOM overlays.
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { PeekEdge } from '../cat2d/catEngine.ts';
import type { CatNameTagConfig } from '../cat/catNameTag.ts';
import type { PetInteractionEvent, PetTapZone } from '../cat/petInteraction.ts';
import type { Cat3dSettings } from './cat3dEngine.ts';
import { NativeOverlays, type NativeAnchors } from './nativeOverlays.ts';

/** What main.ts, the agent companion and pet interactions call on the 3D cat, JS (Cat3dEngine) or native. */
export interface Cat3dLike {
  applySettings(s: Cat3dSettings): void;
  setNameTag(config: CatNameTagConfig): void;
  setPrivacyMode(on: boolean): void;
  setPaused(on: boolean): void;
  setLeftMouse(left: boolean): void;
  setTrackpad(on: boolean): void;
  setPeekEdge(edge: PeekEdge): void;
  setPeekPreview(edge: PeekEdge): void;
  setDragging(dragging: boolean, velX?: number): void;
  updateDragVelocity(velX: number, velY?: number): void;
  onKeyDown(vk: number, repeat?: boolean): void;
  onKeyUp(vk: number): void;
  onMouseUp(button: string): void;
  onCatTapAtClientPoint(clientX: number, clientY: number): void;
  triggerHappyDemo(duration?: number): void;
  triggerCrossDemo(): void;
  triggerBoopDemo(): void;
  triggerChinScratchDemo(duration?: number): void;
  triggerDizzyDemo(duration?: number): void;
  triggerSleepDemo(): void;
  triggerCuriousDemo(duration?: number): void;
  triggerWakeDemo(): void;
  triggerTailPatDemo(): void;
  applyRemotePet(zone: 'head' | 'chin', petX?: number): void;
  applyRemoteTap(zone: PetTapZone): void;
  callCatByName(): void;
  /** The stage moved or changed size (bubble insets): the native cat re-reads its rect. */
  resize(): void;
  /** Frames drawn so far: the FPS readout. */
  frames(): Promise<number>;
  dispose(): void;
}

type NativeEvent = { ev: string } & Record<string, unknown>;

export class NativeCat3d implements Cat3dLike {
  private queue: NativeEvent[] = [];
  private disposed = false;
  private readonly overlays: NativeOverlays;
  private readonly unlisten: Promise<UnlistenFn>[];
  private readonly stageObserver: ResizeObserver;
  private readonly sendStage = () => {
    const r = this.canvas.getBoundingClientRect();
    void invoke('native3d_stage', {
      x: r.left, y: r.top, width: r.width, height: r.height, viewWidth: innerWidth, viewHeight: innerHeight,
    }).catch(() => {});
  };

  /** `canvas` is #pet-canvas (the stage and pointer target), `host` is #pet-3d (the overlays). */
  constructor(
    private readonly canvas: HTMLElement,
    host: HTMLElement,
    sound: (name: 'boop' | 'dizzy') => void,
  ) {
    this.overlays = new NativeOverlays(host);
    this.unlisten = [
      listen<'boop' | 'dizzy'>('kuro-cat-sound', (e) => sound(e.payload)),
      listen<NativeAnchors>('kuro-cat-anchors', (e) => this.overlays.apply(e.payload)),
    ];
    this.stageObserver = new ResizeObserver(this.sendStage);
    this.stageObserver.observe(canvas);
    addEventListener('resize', this.sendStage);
    this.sendStage();
  }

  resize(): void {
    this.sendStage();
  }

  frames(): Promise<number> {
    return invoke<number>('native3d_frames').catch(() => 0);
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    for (const p of this.unlisten) void p.then((off) => off());
    this.stageObserver.disconnect();
    removeEventListener('resize', this.sendStage);
    this.overlays.dispose();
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

  onKeyDown(vk: number, repeat = false): void {
    this.send({ ev: 'keyDown', vk, repeat });
  }

  onKeyUp(vk: number): void {
    this.send({ ev: 'keyUp', vk });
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

  triggerSleepDemo(): void {
    this.emotion('sleep');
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
    // Always sent: Rust's default is 0, the JS one 0.5.
    this.interaction({ kind: 'pet', zone, petX });
  }

  applyRemoteTap(zone: PetTapZone): void {
    this.interaction({ kind: 'tap', zone });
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
