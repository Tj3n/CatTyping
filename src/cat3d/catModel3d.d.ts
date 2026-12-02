export type Cat3dAct = 'lookL' | 'lookR' | 'tilt' | 'ear' | 'lick' | 'stare' | 'stretch' | 'yawn' | 'pounce' | 'tail';
export interface Cat3dCustomCoat {
  fur?: string; pattern?: 'solid' | 'bicolor' | 'tabby' | 'calico'; white?: string; stripe?: string;
  spotA?: string; spotB?: string; ear?: string; tail?: string; inner?: string;
  eyeLeft?: string; eyeRight?: string; pupilLeft?: string; pupilRight?: string;
}
export interface Cat3dOptions {
  coat?: string; customCoat?: Cat3dCustomCoat; eyeColor?: string;
  showKeyboard?: boolean; showMouse?: boolean; followKeys?: boolean; holdKeys?: boolean;
  keyLabels?: boolean; capLetters?: boolean; keyColor?: string; boardColor?: string;
  mouseColor?: string; mouseBodyColor?: string; mouseRange?: number; leftMouse?: boolean;
  everywhere?: boolean; outline?: boolean;
  sleepMs?: number; fpsCap?: 0 | 30 | 60;            // added in the port
}
export interface Cat3dHandle {
  readonly coats: string[];
  setInput(keys: ReadonlySet<string>, buttons: ReadonlySet<'left' | 'right' | 'middle'>): void;
  tap(code: string): void;
  setOptions(o: Cat3dOptions): void;
  lookAt(x: number, y: number): void;
  pointerMoved(x: number, y: number): void;
  mouseMoved(): void;
  wheel(delta: number): void;
  overHead(x: number, y: number): boolean;           // x, y in canvas NDC, -1..1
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
  spin(): void;                                      // added in the port
}
export function createCat3d(stage: HTMLElement, options?: Cat3dOptions): Cat3dHandle | null;
