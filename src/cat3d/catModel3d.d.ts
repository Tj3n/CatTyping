import type { GlassDir } from '../cat/glassPaws.ts';
export type Cat3dAct = 'lookL' | 'lookR' | 'tilt' | 'ear' | 'lick' | 'stare' | 'stretch' | 'yawn' | 'pounce' | 'tail';
export type Cat3dMood = 'cross' | 'boop' | 'dizzy' | 'chin';
export type Cat3dScene = 'butterfly' | 'keyboard';
export interface Cat3dCustomCoat {
  fur?: string; pattern?: 'solid' | 'bicolor' | 'tabby' | 'calico'; white?: string; stripe?: string;
  spotA?: string; spotB?: string; ear?: string; tail?: string; inner?: string;
  eyeLeft?: string; eyeRight?: string; pupilLeft?: string; pupilRight?: string;
  bib?: boolean; mask?: string; leg?: string; eyeLeftBottom?: string; eyeRightBottom?: string; shut?: string;
  /** Front paws and hind feet; defaults to `white`. */
  paw?: string;
  /** Width of the bib's white face blaze, 0 (belly only) to 1 (the model's full blaze, the default). */
  blaze?: number;
  /** K42: tail rings at the 2D tail's places: thin lines, or four wide bands with ringWide. */
  ring?: string;
  ringWide?: boolean;
}
// Fractions 0..1 of the pad from the user's top left.
export interface Cat3dPadFrame {
  x: number; y: number; pressed: boolean;
  contacts: readonly { x: number; y: number }[];
  click: { x: number; y: number; scale: number; opacity: number } | null;
}
export interface Cat3dOptions {
  coat?: string; customCoat?: Cat3dCustomCoat; eyeColor?: string;
  showKeyboard?: boolean; showMouse?: boolean; showTail?: boolean; followKeys?: boolean; holdKeys?: boolean;
  keyLabels?: boolean; capLetters?: boolean; keyColor?: string; boardColor?: string;
  mouseColor?: string; mouseBodyColor?: string; mouseRange?: number; leftMouse?: boolean;
  everywhere?: boolean; outline?: boolean;
  sleepMs?: number; fpsCap?: 0 | 30 | 60;            // added in the port
  /** The model's own random small idle acts; false when the caller plays them with playAct. Default true. */
  autoActs?: boolean;
  // K35 colours over the coat; '' gives the part back to the coat (the accent to the model's orange).
  armColor?: string; pawColor?: string; eyeColorRight?: string; earColor?: string; innerEarColor?: string; accentColor?: string;
  /**
   * K32: draws the collar, bell and name tag each frame into a 2D context scaled to a 160 x 90 box (neck centre at
   * 80, 14); returns true when it drew, so the texture is uploaded only then. null hides the collar.
   */
  collarPaint?: ((ctx: CanvasRenderingContext2D, dt: number, sway: number) => boolean) | null;
  /** K32: strap colours painted round the neck; null takes it off. */
  collarBand?: { color: string; edge: string } | null;
}
export interface Cat3dHandle {
  readonly coats: string[];
  /** Frames rendered so far (added in the port: the FPS readout). */
  frames(): number;
  /** `tail` holds the codes in `keys` the tail presses instead of a paw. */
  setInput(keys: ReadonlySet<string>, buttons: ReadonlySet<'left' | 'right' | 'middle'>, tail?: ReadonlySet<string>): void;
  tap(code: string): void;
  setOptions(o: Cat3dOptions): void;
  lookAt(x: number, y: number): void;
  pointerMoved(x: number, y: number): void;
  mouseMoved(): void;
  wheel(delta: number, glass?: GlassDir, still?: boolean): void;
  overHead(x: number, y: number): boolean;           // x, y in canvas NDC, -1..1
  overBody(x: number, y: number): boolean;           // the torso (not head, legs, paws, tail), same NDC
  keyAt(x: number, y: number): string | null;        // the code of the key under the point, same NDC
  overPet(x: number, y: number): boolean;
  releasePet(): void;
  setSecure(on: boolean): void;
  pause(on: boolean): void;
  clear(): void;
  stare(): void;
  fastForwardToSleep(): void;
  state(): 'sleeping' | 'petting' | 'typing' | 'mouse' | 'idle';
  destroy(): void;
  pet(ms: number, side?: -1 | 1): void;               // added in the port
  wake(): void;                                      // added in the port
  playAct(name: Cat3dAct, ms?: number): void;        // added in the port
  mouseChip(button: 'left' | 'right' | 'middle', bg: string, fg: string): void;
  setPadSource(source: (() => Cat3dPadFrame | null) | null): void;
  /** A mood (body and face); null clears it. Without `ms` it lasts until cleared. */
  setMood(mood: Cat3dMood | null, ms?: number): void;
  /** An idle scene for `ms`; null ends it at once. */
  idleScene(scene: Cat3dScene | null, ms?: number): void; // added in the port
  /** K32: a drawn part of the collar or name tag is under the point (NDC, like overHead). */
  overCollar(x: number, y: number): boolean;
  /** The paw and outline colours as #rrggbb, for the edge-peek paws. */
  peekColors(): { paw: string; line: string };
}
export function createCat3d(stage: HTMLElement, options?: Cat3dOptions): Cat3dHandle | null;
