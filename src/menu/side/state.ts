// The side menu's shared state. Every part reads it through these live imports and changes it through the setters.
import { DEFAULT_BUILTIN_CATS, type CatSkinConfig } from '../../cat/catSkins';
import type { AppSettings } from './types';

export let settings: AppSettings = {
  x: null,
  y: null,
  scale: 1,
  opacity: 1,
  alwaysOnTop: true,
  yieldOnFullscreen: false,
  clickThroughLocked: false,
  showKeyBubbles: true,
  soundEnabled: true,
  reverseGlassSwipe: false,
  typingSoundEnabled: false,
  soundVolume: 1,
  soundMuted: false,
  expressionHotkeys: true,
  pauseHotkey: 'Alt+Shift+P',
  autostart: false,
  autostartAdmin: false,
  catBreed: 'black',
  mcpEnabled: false,
  mcpPort: 27420,
  keyboardLayout: '65',
  trackpadEnabled: false,
  pointerAuto: true,
  whiteKeyboard: false,
  keyboardColorAuto: true,
  privacyPasswordGuard: true,
  tailKeyMode: 'smart',
  mouseHand: 'right',
  collarColor: 'none',
  hat: 'none',
  neckwear: 'collar',
  catNameTags: {},
  eyeGazeMode: 'screen',
  coat3d: '',
  fpsCap: 60,
  showFps: false,
  language: 'en-US',
};

export function setSettings(next: AppSettings): void {
  settings = next;
}

/** The built-in cats and the custom skins, in file order. */
export let catList: CatSkinConfig[] = [...DEFAULT_BUILTIN_CATS];

/** An empty answer keeps the list there is. */
export function setCatList(next: CatSkinConfig[]): void {
  if (Array.isArray(next) && next.length > 0) catList = next;
}

/** The language the Rust side picked for "follow the system". */
export let resolvedBackendLocale: string | null = null;

export function setResolvedLocale(next: string): void {
  if (next) resolvedBackendLocale = next;
}

export let padUnavailable = false;

export function setPadUnavailable(next: boolean): void {
  padUnavailable = next;
}

/** Resolves when the first load is done: a click that comes earlier waits for it. */
export let markReady!: () => void;
export const ready = new Promise<void>((resolve) => {
  markReady = resolve;
});

/** Draws the whole menu from the state. `menuMain.ts` sets it, so the parts need not import each other for it. */
export let syncUI: () => void = () => {};

export function setSyncUI(draw: () => void): void {
  syncUI = draw;
}
