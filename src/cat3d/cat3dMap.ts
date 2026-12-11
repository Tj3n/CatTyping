// Pure helpers that map the app's data onto the 3D model's vocabulary (key codes, coats, stage units).
import { DEFAULT_BUILTIN_CATS, resolveCustomSkin } from '../cat/catSkins.ts';
import type { CatSkinConfig } from '../cat/catSkins.ts';
import type { Cat3dCustomCoat, Cat3dOptions } from './catModel3d.js';
import type { Coat3dColors } from './modelCoats.ts';

export type Rect = { left: number; top: number; width: number; height: number };

// K38 edge peek, shared by Cat3dEngine and the native renderer's overlays. PEEK_HEAD is the model's head at rest
// projected onto the pet box (CAMERA_EYE, CAMERA_TARGET, CAMERA_FOV_TALL at 420 x 440): the stage turns about it.
export const PEEK_HEAD = { x: 0.5, y: 0.356 };
// The 2D gripping paw (`drawScreenEdgePeekPaws`), only the part inside the edge; x = 0 is the edge.
export const PEEK_PAW_SVG =
  '<svg viewBox="0 -13 19 26"><path d="M-18 -11.5H5.5C14.5 -11.5 17.5 -5.5 17.5 0C17.5 5.5 14.5 11.5 5.5 11.5H-18Z"/>' +
  '<path class="toes" d="M15.6 -4.2L10.6 -3.5M15.6 4.2L10.6 3.5"/></svg>';
export const PEEK_PAW_Y = [0.41, 0.66]; // paw centres, fractions of the pet box height

// K36 idle scenes: the first one after SCENE_FIRST_MS idle, each SCENE_MIN_MS..SCENE_MAX_MS long, then a gap of
// SCENE_GAP_MIN_MS..SCENE_GAP_MAX_MS. A scene ends at least SCENE_YAWN_MARGIN_MS before the yawn.
export const SCENE_FIRST_MS = 10_000;
export const SCENE_MIN_MS = 15_000;
export const SCENE_MAX_MS = 30_000;
export const SCENE_GAP_MIN_MS = 20_000;
export const SCENE_GAP_MAX_MS = 40_000;
export const SCENE_YAWN_MARGIN_MS = 5_000;
// Idle rhythm: two small acts before each big scene and before the yawn, at most BIG_SCENES_MAX big scenes per idle
// stretch. The first two small acts are this long after the last input.
export const SMALL_ACTS_FIRST_MS = [3_000, 6_500] as const;
export const BIG_SCENES_MAX = 2;

// 3D frame pacing (catModel3d.js). Pointer travel alone counts after this long without a key, click, wheel or wake
// (ACTION_RENDER_AFTER_MS in the removed 2D engine); the sleeping cat curls up for SLEEP_SETTLE_MS before the slowest rate.
export const POINTER_ONLY_AFTER_MS = 2_200;
export const SLEEP_SETTLE_MS = 3_000;

/**
 * Ms between two 3D frames. `activeMs` is the user's cap (16 or 33). A scene and pointer travel alone (which arrives
 * at ~30 Hz from input_hook) get 30 fps at most; a quiet cat 15 fps; a sleeping one 8 fps while it curls up, then 4.
 */
export function frameGap3dMs(o: {
  activeMs: number; scene: boolean; quiet: boolean; asleepForMs: number | null; pointerOnly: boolean;
}): number {
  if (o.scene) return Math.max(o.activeMs, 33);
  if (o.quiet) return o.asleepForMs === null ? 66 : o.asleepForMs < SLEEP_SETTLE_MS ? 125 : 250;
  return o.pointerOnly ? Math.max(o.activeMs, 33) : o.activeMs;
}

/** The two small acts between `fromMs` and `toMs`, at a third and two thirds of the way. */
export function smallActTimes(fromMs: number, toMs: number): [number, number] {
  return [Math.round(fromMs + (toMs - fromMs) / 3), Math.round(fromMs + (2 * (toMs - fromMs)) / 3)];
}

// Copy of CODE_TO_VK from upstream KuroCat's website/src/webKeyMap.ts. 0x10d is VK_NUMPAD_ENTER.
const CODE_TO_VK: Record<string, number> = {
  Escape: 0x1b, Backquote: 0xc0, Digit1: 0x31, Digit2: 0x32, Digit3: 0x33, Digit4: 0x34, Digit5: 0x35,
  Digit6: 0x36, Digit7: 0x37, Digit8: 0x38, Digit9: 0x39, Digit0: 0x30, Minus: 0xbd, Equal: 0xbb,
  Backspace: 0x08, Tab: 0x09, KeyQ: 0x51, KeyW: 0x57, KeyE: 0x45, KeyR: 0x52, KeyT: 0x54, KeyY: 0x59,
  KeyU: 0x55, KeyI: 0x49, KeyO: 0x4f, KeyP: 0x50, BracketLeft: 0xdb, BracketRight: 0xdd, Backslash: 0xdc,
  CapsLock: 0x14, KeyA: 0x41, KeyS: 0x53, KeyD: 0x44, KeyF: 0x46, KeyG: 0x47, KeyH: 0x48, KeyJ: 0x4a,
  KeyK: 0x4b, KeyL: 0x4c, Semicolon: 0xba, Quote: 0xde, Enter: 0x0d, ShiftLeft: 0xa0, KeyZ: 0x5a,
  KeyX: 0x58, KeyC: 0x43, KeyV: 0x56, KeyB: 0x42, KeyN: 0x4e, KeyM: 0x4d, Comma: 0xbc, Period: 0xbe,
  Slash: 0xbf, ShiftRight: 0xa1, ControlLeft: 0xa2, MetaLeft: 0x5b, AltLeft: 0xa4, Space: 0x20,
  AltRight: 0xa5, MetaRight: 0x5c, ContextMenu: 0x5d, ControlRight: 0xa3, ArrowLeft: 0x25,
  ArrowDown: 0x28, ArrowUp: 0x26, ArrowRight: 0x27, F1: 0x70, F2: 0x71, F3: 0x72, F4: 0x73, F5: 0x74,
  F6: 0x75, F7: 0x76, F8: 0x77, F9: 0x78, F10: 0x79, F11: 0x7a, F12: 0x7b, PrintScreen: 0x2c,
  ScrollLock: 0x91, Pause: 0x13, Insert: 0x2d, Home: 0x24, PageUp: 0x21, Delete: 0x2e, End: 0x23,
  PageDown: 0x22, NumLock: 0x90, NumpadDivide: 0x6f, NumpadMultiply: 0x6a, NumpadSubtract: 0x6d,
  Numpad7: 0x67, Numpad8: 0x68, Numpad9: 0x69, NumpadAdd: 0x6b, Numpad4: 0x64, Numpad5: 0x65,
  Numpad6: 0x66, Numpad1: 0x61, Numpad2: 0x62, Numpad3: 0x63, Numpad0: 0x60, NumpadDecimal: 0x6e,
  NumpadEnter: 0x10d,
};

const VK_TO_CODE = new Map<number, string>(Object.entries(CODE_TO_VK).map(([code, vk]) => [vk, code]));
// Generic (unsided) modifiers, as some hooks report them.
VK_TO_CODE.set(0x10, 'ShiftLeft');
VK_TO_CODE.set(0x11, 'ControlLeft');
VK_TO_CODE.set(0x12, 'AltLeft');

export function vkToCode(vk: number): string | null {
  return VK_TO_CODE.get(vk) ?? null;
}

export function codeToVk(code: string): number | null {
  return CODE_TO_VK[code] ?? null;
}

/** Keys the 3D cat's screen-right paw types; also the half of the board the tail may press (K30). */
export const RIGHT_PAW_CODES: ReadonlySet<string> = new Set(["Escape", "F1", "F2", "F3", "F4", "F5", "Backquote", "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Tab", "KeyQ", "KeyW", "KeyE", "KeyR", "KeyT", "CapsLock", "KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "ShiftLeft", "KeyZ", "KeyX", "KeyC", "KeyV", "KeyB", "ControlLeft", "AltLeft", "MetaLeft"]);

/** `#rgb` / `#rrggbb` in any case becomes lower-case `#rrggbb`; anything else (rgba(), '', null) is undefined. */
function hex6(c: string | null | undefined): string | undefined {
  const m = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec((c ?? '').trim());
  if (!m) return undefined;
  const h = m[1].toLowerCase();
  return '#' + (h.length === 3 ? h[0] + h[0] + h[1] + h[1] + h[2] + h[2] : h);
}

function builtinCat(id: string): CatSkinConfig {
  return DEFAULT_BUILTIN_CATS.find((c) => c.id === id) ?? DEFAULT_BUILTIN_CATS[0];
}

/**
 * The built-in ragdoll breed as a full skin. DEFAULT_BUILTIN_CATS holds only its eyes,
 * so this copies the Rust built-in `ragdoll` entry in cats.rs.
 */
export const RAGDOLL_SKIN: CatSkinConfig = {
  id: 'ragdoll', name: 'Ragdoll', builtin: true,
  pattern: 'bicolor',
  furColor: '#fbf9f3', maskColor: '#9e8e7f', earOuterColor: '#8b7c6e', earInnerColor: '#dec4be', tailColor: '#726356',
  eyeColorTop: '#2c5594', eyeColorBottom: '#a3d2f2', squintColor: '#212533', pupilColor: '#101624',
  armColor: '#f9f6ef', pawColor: '#fcfaf4', bellyBibColor: '#fbf9f3',
  accentColor: '#7ac7ff', accentSideColor: '#4690d8',
};

/** Same rule as the removed 2D engine's resolveAppearance: black/ragdoll with no skin or a built-in one are breeds. */
function isBreed(breedId: string, skin: CatSkinConfig | null): boolean {
  return !skin || ((breedId === 'black' || breedId === 'ragdoll') && Boolean(skin.builtin));
}

/** 3D-only eye colours (top, bottom) for built-in skins; 2D keeps the skin's own. The orange tabby's match the model's orange coat. */
const EYES_3D: Record<string, readonly [string, string]> = { 'orange-tabby': ['#5c8a3a', '#c9e87c'] };

export function skinToCoat(breedId: string, skin: CatSkinConfig | null): Cat3dOptions {
  const raw = skin && !isBreed(breedId, skin) ? skin : breedId === 'ragdoll' ? RAGDOLL_SKIN : builtinCat('black');
  const r = resolveCustomSkin(raw);
  const pointed = r.pattern === 'siamese' || r.pattern === 'bicolor';
  const belly = hex6(r.bellyBibColor);
  const bib = r.pattern === 'tuxedo' || r.pattern === 'bicolor' || (r.pattern !== 'siamese' && !!belly && belly !== hex6(r.furColor));
  const coat: Cat3dCustomCoat = {
    fur: hex6(r.furColor),
    pattern: r.pattern === 'tabby' || r.pattern === 'calico' ? r.pattern : 'solid',
    white: hex6(bib ? (r.bellyBibColor ?? r.pawColor) : r.pawColor),
    stripe: hex6(r.stripeColor),
    spotA: hex6(r.maskColor),
    spotB: hex6(r.calicoPatchColor),
    ear: hex6(r.earOuterColor),
    tail: hex6(r.tailColor),
    inner: hex6(r.earInnerColor),
    leg: hex6(r.armColor),
    paw: hex6(r.pawColor),
    eyeLeft: hex6(r.eyeColorTop),
    eyeLeftBottom: hex6(r.eyeColorBottom),
    eyeRight: hex6(r.rightEyeColorTop),
    eyeRightBottom: hex6(r.rightEyeColorBottom),
    pupilLeft: hex6(r.pupilColor),
    pupilRight: hex6(r.pupilColor),
    shut: hex6(r.squintColor),
  };
  const eyes3d = raw.builtin ? EYES_3D[raw.id] : undefined;
  if (eyes3d) [coat.eyeLeft, coat.eyeLeftBottom, coat.eyeRight, coat.eyeRightBottom] = [...eyes3d, ...eyes3d];
  if (bib) coat.bib = true;
  // 2D paints a white face only for tuxedo (wide) and bicolor (a narrow blaze inside the mask); other bibs stay on the belly.
  if (bib && r.pattern !== 'tuxedo') coat.blaze = r.pattern === 'bicolor' ? 0.4 : 0;
  if (pointed) coat.mask = hex6(r.maskColor);
  // The 2D tail's bands or thin rings, in the 2D ring colour.
  if (r.tailBands || r.tailStripes) coat.ring = hex6(r.stripeColor || r.tailTipColor);
  if (r.tailBands) coat.ringWide = true;
  // An absent colour must be absent, not undefined, so the model keeps its own default.
  for (const k of Object.keys(coat) as (keyof Cat3dCustomCoat)[]) if (coat[k] === undefined) delete coat[k];
  // The model only applies customCoat at once when the current coat is 'custom', and keeps an old eyeColor.
  // The accent follows the skin, as the 2D pressed keys do.
  return { coat: 'custom', customCoat: coat, eyeColor: '', accentColor: hex6(r.accentColor) ?? '' };
}

/**
 * What the 3D cat draws. `coat3d: 'skin'` means the custom skin `cat` (settings.catBreed): its base coat with its
 * tweaks, or the drawn skin (coat3d '' takes the skinToCoat path). A missing or built-in cat there falls back to tuxedo.
 */
export function resolveLook(
  coat3d: string,
  cat: CatSkinConfig | null,
): { coat3d: string; colors3d: Coat3dColors; skin: CatSkinConfig | null } {
  if (coat3d !== 'skin') return { coat3d: coat3d || 'tuxedo', colors3d: {}, skin: cat };
  if (!cat || cat.builtin !== false) return { coat3d: 'tuxedo', colors3d: {}, skin: cat };
  if (cat.coat3d) return { coat3d: cat.coat3d, colors3d: cat.coat3dColors ?? {}, skin: cat };
  return { coat3d: '', colors3d: {}, skin: cat };
}

/**
 * The mouse buttons' colours (a copy of the removed 2D engine's getMouseButtonColors).
 * `accent` (a model coat's accent tweak) replaces the skin's left and middle colours.
 */
export function mouseChipColors(
  breedId: string,
  skin: CatSkinConfig | null,
  accent?: string,
): { left: string; right: string; middle: string } {
  const custom = skin && !isBreed(breedId, skin) ? resolveCustomSkin(skin) : null;
  const ragdoll = !custom && breedId === 'ragdoll';
  const primary = accent || (custom ? custom.accentColor : ragdoll ? '#7ac7ff' : '#d4f044');
  const scroll = accent || (custom ? custom.accentSideColor : ragdoll ? '#4690d8' : '#92ba12');
  // Pick a high-contrast complementary color for RMB so Left vs Right click are unmistakable on every skin
  const isWarmAccent = /^#(f[a-f0-9][89a-c]|ff[789a-c]|e[89a-f][789a])/i.test(primary);
  return { left: primary, right: isWarmAccent ? '#58c7ff' : '#ff7b3b', middle: scroll };
}

const isNight = (hour: number): boolean => hour >= 23 || hour < 5;

/** Idle time before the yawn: two minutes, 95 s late at night. */
export function yawnDelayMs(hour: number): number {
  return isNight(hour) ? 95_000 : 120_000;
}

/** Idle time before the cat falls asleep: 2.5 minutes, two minutes late at night. */
export function sleepDelayMs(hour: number): number {
  return isNight(hour) ? 120_000 : 150_000;
}
