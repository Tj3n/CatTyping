import { remoteMachineName, type RemoteAgentHost } from './agents/remoteAgents';
import './pet.css';
import { getVersion } from '@tauri-apps/api/app';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { currentMonitor, getCurrentWindow } from '@tauri-apps/api/window';
import { normalizeMouseHand, screenHalfIsLeft, wantsLeftMouse, type MouseHand } from './devices/mouseHand';
import { type TailKeyMode } from './cat/tailKeyTypes';
import { NativeCat3d, type PeekEdge } from './cat3d/nativeCat3d';
import type { Coat3dColors } from './cat3d/modelCoats';
import { initSceneButton, tapSceneButton } from './cat3d/sceneButton';
import { catAudio } from './audio';
import {
  AgentCompanionController,
  type AgentCompanionEvent,
} from './agents/agentCompanion';
import { applyPetInteraction, type PetInteractionEvent } from './cat/petInteraction';
import { ReminderBubble } from './reminders/reminderBubble';
import { bubbleStyle, type Reminder, type ReminderBubbleStyle } from './reminders/reminders';
import { DEFAULT_BUILTIN_CATS, type CatSkinConfig } from './cat/catSkins';
import { resolveLook } from './cat3d/cat3dMap';
import {
  NAME_TAG_KEY,
  buildNameTagConfigForCat,
  isNameTagMaterial,
  migrateNameTags,
  normalizeCollarColor,
  normalizeNeckwear,
  resolveCatNameTagEntry,
  sanitizeTagName,
  type CatNameTagEntry,
  type CatNameTagMap,
  type CollarColor,
  type Neckwear,
} from './cat/catNameTag';
import {
  getKeyboardLayout,
  isKeyboardLayoutSetting,
  normalizeKeyboardLayout,
  resolveKeyByVk,
  type KeyboardLayoutSetting,
  type KeySpec,
} from './devices/keyboardLayout';
import {
  isMacPlatform,
  isWindowsPlatform,
  normalizeLanguageSetting,
  onLocaleLoaded,
  setActiveLocaleAsync,
  t,
} from './i18n';
import { currentToastKind, formatAdminGameToastText, formatLockedToastText, hideUpdateToast, isAdminHintDismissed, saveAdminHintDismissed, showUpdateToast } from './updateToast';
import { appliedBubbleHeadroomLog, appliedBubbleLeftLog, appliedBubbleRightLog, bubbleHeadroomInFlight, resetBubbleHeadroomCss, scheduleAgentBubbleLayout } from './agents/agentBubbleLayout';
import { closeContextMenu, menuEl, nameTagClearBtnEl, nameTagInputEl, nameTagSwitch, normalizeOpacity, normalizeVolume, opacitySliderEl, opacityValueEl, openContextMenu, scaleSliderEl, scaleValueEl, syncMenuUI, updateOpacitySliderVisual, updateScaleSliderVisual, updateVolumeSliderVisual, volumeSliderEl, volumeValueEl } from './menu/inlineMenu';
import { copyAndTell } from './menu/side/controls';
import { isNewerVersion, latestRelease } from './menu/updateCheck';

export interface AppSettings {
  x: number | null;
  y: number | null;
  scale: number;
  opacity?: number;
  alwaysOnTop: boolean;
  yieldOnFullscreen?: boolean;
  clickThroughLocked: boolean;
  showKeyBubbles: boolean;
  soundEnabled: boolean;
  typingSoundEnabled?: boolean;
  soundVolume?: number;
  soundMuted?: boolean;
  expressionHotkeys?: boolean;
  pauseHotkey?: string;
  autostart: boolean;
  autostartAdmin?: boolean;
  catBreed: string;
  mcpEnabled: boolean;
  mcpPort: number;
  keyboardLayout: KeyboardLayoutSetting;
  trackpadEnabled?: boolean;
  pointerAuto?: boolean;
  catUsesMouse?: boolean;
  hideInCalls?: boolean;
  /** K133: after this many minutes of work the cat plays an idle scene over the input. */
  slackOff?: boolean;
  slackOffMinutes?: number;
  remoteAgents?: RemoteAgentHost[];
  whiteKeyboard?: boolean;
  keyboardColorAuto?: boolean;
  privacyPasswordGuard: boolean;
  accessibilityAccess?: boolean;
  tailKeyMode: TailKeyMode;
  mouseHand?: MouseHand;
  /** K61: the 3D cat's hat id, or 'none'. */
  hat?: string;
  randomHatDaily?: boolean;
  /** K99: the neckwear takes each new hat's colour (Rust does it). */
  neckwearFollowHat?: boolean;
  /** K111: the ribbon with a bow on the tail. */
  tailRibbon?: boolean;
  reactToMusic?: boolean;
  musicBoxType?: string;
  /** The local date the daily hat last changed (Rust sets it). */
  randomHatDay?: string;
  collarColor?: CollarColor;
  /** K62; missing means the collar. */
  neckwear?: Neckwear;
  /** K116: the cape's pattern; missing means plain. */
  capePattern?: string;
  capeHem?: string;
  catNameTags?: CatNameTagMap;
  eyeGazeMode?: 'screen' | 'window';
  coat3d?: string;
  /** K35 colour tweaks per model coat id. Never edited here, but every save sends it back. */
  coat3dColors?: Record<string, Coat3dColors>;
  fpsCap?: number;
  showFps?: boolean;
  language?: string;
  /** K57; missing means the two ready-made reminders, switched off. */
  reminders?: Reminder[];
  reminderBubbleStyle?: ReminderBubbleStyle;
  /** K59; missing means on. */
  reminderMeow?: boolean;
  agentDoneMeow?: boolean;
  agentDetails?: boolean;
  reminderGraceMinutes?: number;
}

type InputEvent =
  | { kind: 'keyDown'; vk: number; scan: number; repeat: boolean }
  | { kind: 'keyUp'; vk: number; scan: number }
  | { kind: 'mouseDown'; button: string }
  | { kind: 'mouseUp'; button: string }
  | { kind: 'mouseWheel'; delta: number; glass: -1 | 0 | 1; still: boolean }
  | { kind: 'mouseMove'; x: number; y: number; nx: number; ny: number }
  | { kind: 'privacyTyping' };

interface WindowCursorInfo {
  relX: number;
  relY: number;
  insideWindow: boolean;
  overCat: boolean;
  altOverride?: boolean;
  /** K53 native 3D: the key under the pointer, from Rust's own 3D scene. */
  keyVk?: number;
}

export const ADMIN_HINT_DISMISSED_KEY = 'kurocat_admin_game_hint_dismissed';
let adminHintShownThisSession = false;
export let sliderDragging = false;
export let opacitySliderDragging = false;
export let volumeSliderDragging = false;
let altOverride = false;
let lastKnownLockState: boolean | null = null;
export let resolvedBackendLocale: string | null = null;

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
  collarColor: 'red',
  hat: 'none',
  neckwear: 'none',
  catNameTags: {},
  eyeGazeMode: 'screen',
  coat3d: 'tuxedo',
  fpsCap: 60,
  showFps: false,
  language: 'en-US',
};

export let catList: CatSkinConfig[] = [...DEFAULT_BUILTIN_CATS];

export const canvas = document.getElementById('pet-canvas') as HTMLCanvasElement;
let settingsPatchSeq = 0;
export const updateToastEl = document.getElementById('update-toast') as HTMLDivElement;
export const updateToastTextEl = document.getElementById('update-toast-text') as HTMLSpanElement;
export const btnToastUnlockEl = document.getElementById('btn-toast-unlock') as HTMLButtonElement;
export const btnToastAdminEl = document.getElementById('btn-toast-admin') as HTMLButtonElement | null;
const btnToastCloseEl = document.getElementById('btn-toast-close') as HTMLButtonElement;
export let bindInlineMenuSliderListeners: (() => void) | null = null;
export let bindInlineMenuActionListeners: (() => void) | null = null;

export let nameTagComposing = false;
let nameTagDebounceTimer: number | null = null;
export const petStageEl = document.getElementById('pet-stage') as HTMLDivElement | null;
export const agentBubbleEl = document.getElementById('agent-bubble') as HTMLDivElement | null;
export const reminderBubbleEl = document.getElementById('reminder-bubble') as HTMLDivElement | null;
/** K54: the native renderer draws the 3D cat under the webview; false when it could not start (the pet shows an error). */
let native3d = false;
let lastNativeKeyVk: number | null = null;
// The native 3D cat's proxy (Rust draws it and reads the hook's input and the cursor); the canvas is the pointer target.
export let cat3d: NativeCat3d | null = null;
export let currentPeekEdge: PeekEdge = 'none';
let currentPeekPreviewEdge: PeekEdge = 'none';
export const isTauriRuntime = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

function setAllPeekEdge(edge: PeekEdge): void {
  // The 3D adapter has no audio.
  if (cat3d && edge === 'none' && currentPeekEdge !== 'none') catAudio.playSoftLand();
  currentPeekEdge = edge;
  cat3d?.setPeekEdge(edge);
}

function setAllPeekPreview(edge: PeekEdge): void {
  currentPeekPreviewEdge = edge;
  cat3d?.setPeekPreview(edge);
}


export let padUnavailable = false;
/** K15 Auto: whether the window centre sits on the left half of its monitor; null until measured. */
let windowOnLeftHalf: boolean | null = null;

function syncMouseHand(): void {
  cat3d?.setLeftMouse(wantsLeftMouse(normalizeMouseHand(settings.mouseHand), windowOnLeftHalf));
}

async function measureScreenHalf(): Promise<void> {
  const win = getCurrentWindow();
  const [pos, size, mon] = await Promise.all([win.outerPosition(), win.outerSize(), currentMonitor()]);
  // Off every monitor (a peek can push the centre past the edge): keep the last side.
  if (!mon) return;
  windowOnLeftHalf = screenHalfIsLeft(pos.x, size.width, mon.position.x, mon.size.width);
  syncMouseHand();
}
/** Auto pointer mode's latest verdict from the backend (`kuro-pointer-device`): true = trackpad. */
let autoPadDetected = false;

/** Whether the pet shows the trackpad: Auto follows the detected device (macOS only). */
export function effectiveTrackpad(): boolean {
  return isMacPlatform() && settings.pointerAuto !== false ? autoPadDetected : settings.trackpadEnabled === true;
}
let privacyActive = false;
let gameActive = false;
let gpuEcoActive = false;

export const MIN_BUBBLE_STAGE_W_LOG = 280;

export type BubbleHeadroomInsets = {
  top: number;
  left: number;
  right: number;
  epoch?: number;
  stale?: boolean;
};
export type BubbleHeadroomRequest = { top: number; horiz: number };


export function clearTransientStageLocks(): void {
  document.documentElement.style.removeProperty('--pet-stage-h');
  document.documentElement.style.removeProperty('--bubble-stage-w');
}

export const agentCompanion = new AgentCompanionController({
  bubbleEl: agentBubbleEl,
  getTarget: () => cat3d,
  allowSound: () =>
    settings.soundEnabled !== false &&
    !settings.soundMuted &&
    normalizeVolume(settings.soundVolume) > 0.001,
  meowWhenDone: () => Boolean(settings.agentDoneMeow) && !gameActive,
  musicPlaying: () => invoke<boolean>('music_playing').catch(() => false),
  showDetails: () => Boolean(settings.agentDetails),
  onLayoutChange: () => scheduleAgentBubbleLayout(),
  remoteName: (source) => remoteMachineName(source, settings.remoteAgents ?? []),
});

export const reminderBubble = new ReminderBubble({
  el: reminderBubbleEl,
  onClick: () => cat3d?.triggerHappyDemo(2800),
  onLayoutChange: () => scheduleAgentBubbleLayout(),
  // K59: one meow as the name shows; never in a game or while privacy hides the bubble.
  onDue: () => {
    if (settings.reminderMeow !== false && !gameActive && reminderBubble.isVisible()) cat3d?.triggerMeow();
  },
  isTauri: isTauriRuntime,
});

window.addEventListener('resize', () => {
  // Self-heal if native window shrank underneath stale bubble insets or transient px locks.
  if (
    !bubbleHeadroomInFlight &&
    ((appliedBubbleHeadroomLog > 0 && window.innerHeight <= appliedBubbleHeadroomLog + 32) ||
      (appliedBubbleLeftLog + appliedBubbleRightLog > 0 &&
        window.innerWidth <= appliedBubbleLeftLog + appliedBubbleRightLog + 32))
  ) {
    resetBubbleHeadroomCss();
  }
  scheduleAgentBubbleLayout();
});

/** The cat's one name tag entry (before the startup migration: what the active cat showed). */
function activeNameTagEntry(): CatNameTagEntry {
  const activeCat = catList.find((c) => c.id === settings.catBreed) ?? catList[0];
  return resolveCatNameTagEntry(NAME_TAG_KEY, migrateNameTags(settings.catNameTags, settings.catBreed || 'black', activeCat));
}

/** The neckwear colour under the menu's colour wheel (K75), until the next saved settings. */
let previewCollar: string | null = null;

/** The cat's collar and name tag. */
function activeNameTagConfig() {
  return buildNameTagConfigForCat({
    catId: NAME_TAG_KEY,
    collarColor: previewCollar ?? settings.collarColor,
    neckwear: settings.neckwear,
    capePattern: settings.capePattern,
    capeHem: settings.capeHem,
    catNameTags: { [NAME_TAG_KEY]: activeNameTagEntry() },
  });
}

function normalizeTailKeyMode(): TailKeyMode {
  return settings.tailKeyMode === 'off' ? 'off' : 'smart';
}


/** The Customize tab's unsaved skin (K71), until the next saved look. */
let previewSkin: CatSkinConfig | null = null;

function syncCat3dState(): void {
  const activeCat = catList.find((c) => c.id === settings.catBreed) ?? catList[0];
  const look = resolveLook(settings.coat3d ?? '', activeCat ?? null, previewSkin);
  // The accent the model paints the accent keys with (looks.rs: unset means orange).
  const accent = look.colors3d.accentColor || (look.coat3d ? '' : look.skin?.accentColor) || '#f2b25c';
  reminderBubble.setStyle(bubbleStyle(settings.reminderBubbleStyle), accent);
  if (!cat3d) return;
  const gaze: 'screen' | 'window' = settings.eyeGazeMode === 'window' ? 'window' : 'screen';
  const fpsCap = settings.fpsCap === 30 ? 30 : settings.fpsCap === 60 ? 60 : 0;
  cat3d.applySettings({
    breedId: look.skin?.id ?? settings.catBreed,
    skin: look.skin,
    coat3d: look.coat3d,
    keyLabels: settings.showKeyBubbles,
    whiteKeyboard: settings.whiteKeyboard === true,
    keyboardLayout: settings.keyboardLayout,
    keyboardColor: settings.keyboardColorAuto !== false ? 'auto' : settings.whiteKeyboard === true ? 'white' : 'black',
    gaze,
    fpsCap,
    tailKeyMode: normalizeTailKeyMode(),
    useMouse: settings.catUsesMouse !== false,
    colors3d: look.colors3d,
    style3d: look.style3d,
    hat: settings.hat ?? 'none',
    tailRibbon: settings.tailRibbon === true,
    slackOff: settings.slackOff === true,
    slackOffMinutes: settings.slackOffMinutes ?? 3,
    musicBox: settings.reactToMusic !== false,
    musicBoxType: settings.musicBoxType ?? 'random',
  });
  cat3d.setNameTag(activeNameTagConfig());
  syncMouseHand();
  cat3d.setTrackpad(effectiveTrackpad());
  cat3d.setPrivacyMode(privacyActive);
  cat3d.setPaused(gameActive || gpuEcoActive);
  cat3d.setPeekEdge(currentPeekEdge);
  cat3d.setPeekPreview(currentPeekPreviewEdge);
}

/** A small error box in the pet stage when the 3D cat cannot run (styled like the FPS badge). */
function showRendererError(): void {
  if (document.getElementById('renderer-error')) return;
  const el = document.createElement('div');
  el.id = 'renderer-error';
  // data-i18n: applyDomTranslations keeps the text in the active language.
  el.dataset.i18n = 'toast.renderer_unavailable';
  el.textContent = t('toast.renderer_unavailable');
  el.style.cssText = 'position:absolute;left:50%;bottom:8px;transform:translateX(-50%);z-index:9999;pointer-events:none;'
    + 'padding:2px 6px;border-radius:4px;background:rgba(0,0,0,0.6);color:#fff;font:600 11px/1.4 system-ui,sans-serif;'
    + 'white-space:nowrap';
  (petStageEl ?? document.body).appendChild(el);
}

export function activateRenderEngine(): void {
  if (!native3d) {
    showRendererError();
    return;
  }
  // Rust draws the cat and what goes over it; the empty canvas stays as the pointer target.
  if (!cat3d) {
    cat3d = new NativeCat3d(canvas, (x, y) => reminderBubble.pointAt(x, y), () => scheduleAgentBubbleLayout());
  }
  syncCat3dState();
}

export function applyPetOpacity(opacityVal: number | undefined): void {
  const clamped = normalizeOpacity(opacityVal);
  const cssOpacity = clamped.toFixed(3);
  canvas.style.opacity = cssOpacity;
}

export let adminStatus: { supported: boolean; elevated: boolean } = { supported: false, elevated: false };

export function syncWindowInteractiveState(): void {
  const open = Boolean(menuEl && !menuEl.classList.contains('hidden'));
  void invoke('set_menu_open', { open });
}

// The FPS readout (settings.showFps): frames the cat in use drew in the last second.
let fpsBadge: { el: HTMLDivElement; timer: number } | null = null;
export function syncFpsBadge(): void {
  if (!settings.showFps) {
    if (fpsBadge) {
      clearInterval(fpsBadge.timer);
      fpsBadge.el.remove();
      fpsBadge = null;
    }
    return;
  }
  if (fpsBadge) return;
  const el = document.createElement('div');
  el.style.cssText = 'position:fixed;top:4px;left:4px;z-index:9999;pointer-events:none;padding:1px 5px;border-radius:4px;'
    + 'background:rgba(0,0,0,0.6);color:#fff;font:600 11px/1.4 ui-monospace,Menlo,monospace';
  document.body.appendChild(el);
  let last: number | null = null;
  let lastAt = 0;
  const timer = window.setInterval(async () => {
    const frames = cat3d ? await cat3d.frames() : 0;
    const now = performance.now();
    // A new cat restarts the count: show nothing for that second. Per second of the time between reads: WebView2
    // can run this timer late (a window it takes for hidden), and two seconds of frames read as twice the rate.
    el.textContent = last !== null && frames >= last ? `${Math.round(((frames - last) * 1000) / (now - lastAt))} fps` : '';
    last = frames;
    lastAt = now;
  }, 1000);
  fpsBadge = { el, timer };
}

let dailyHatTimer: number | undefined;

/**
 * K67: Random Hat Daily, at launch, on a settings change and every hour while it is on. Timers stop while the
 * computer sleeps, so the hat changes within an hour of it waking on a new day.
 */
function checkDailyHat(): void {
  window.clearTimeout(dailyHatTimer);
  if (!settings.randomHatDaily) return;
  dailyHatTimer = window.setTimeout(checkDailyHat, 3_600_000);
  const now = new Date();
  const day = `${now.getFullYear()}-${now.getMonth() + 1}-${now.getDate()}`;
  if (day !== settings.randomHatDay) void invoke('wear_daily_hat', { day }).catch(() => {});
}

/** K96: at launch and every hour, though GitHub is asked once a day at most: the tray icon's dot while a newer release is out. */
async function checkForNewVersion(): Promise<void> {
  window.setTimeout(() => void checkForNewVersion().catch(() => {}), 3_600_000);
  const [current, latest] = await Promise.all([getVersion(), latestRelease()]);
  await invoke('set_update_badge', { on: isNewerVersion(latest, current) });
}

async function applySettingsPatch(patch: Partial<AppSettings>): Promise<void> {
  const seq = ++settingsPatchSeq;
  settings = { ...settings, ...patch };
  syncMenuUI();
  const updated = await invoke<AppSettings>('update_settings', { patch: settings });
  if (seq !== settingsPatchSeq) return;
  settings = updated;
  syncMenuUI();
}

function copyMcpConfig(): Promise<void> {
  return copyAndTell(document.getElementById('mcp-copy-hint'), 'menu.mcp_hint', () => invoke('get_mcp_config'));
}

function copyAgentHooksConfig(): Promise<void> {
  return copyAndTell(document.getElementById('hooks-copy-hint'), 'menu.hooks_hint', () => invoke('get_agent_hooks_config'));
}

async function createDesktopShortcut(): Promise<void> {
  const hint = document.getElementById('shortcut-hint');
  try {
    await invoke<string>('create_desktop_shortcut');
    if (hint) {
      hint.textContent = t('menu.created_hint');
      hint.classList.add('copied');
      setTimeout(() => {
        hint.textContent = 'CatTyping';
        hint.classList.remove('copied');
      }, 1800);
    }
  } catch (err) {
    console.error('Failed to create desktop shortcut:', err);
  }
}

async function bootstrap(): Promise<void> {
  try {
    const [loadedSettings, loadedCats, resolvedLoc, loadedAdmin, loadedNative3d] = await Promise.all([
      invoke<AppSettings>('get_settings'),
      invoke<CatSkinConfig[]>('get_cats'),
      invoke<string>('get_resolved_locale').catch(() => ''),
      invoke<{ supported: boolean; elevated: boolean }>('get_admin_status').catch(() => ({
        supported: false,
        elevated: false,
      })),
      invoke<boolean>('native3d_available').catch(() => false),
    ]);
    settings = loadedSettings;
    native3d = loadedNative3d === true;
    adminStatus = loadedAdmin;
    lastKnownLockState = settings.clickThroughLocked;
    if (Array.isArray(loadedCats) && loadedCats.length > 0) {
      catList = loadedCats;
    }
    if (!settings.catNameTags?.[NAME_TAG_KEY]) {
      // One tag for the whole cat: keep what the active cat showed under NAME_TAG_KEY, drop the per-cat keys.
      void applySettingsPatch({ catNameTags: { [NAME_TAG_KEY]: activeNameTagEntry() } });
    }
    if (resolvedLoc) {
      resolvedBackendLocale = resolvedLoc;
    }
    await setActiveLocaleAsync(settings.language, resolvedBackendLocale);
    onLocaleLoaded(() => {
      syncMenuUI();
    });
    syncMenuUI();
  } catch (err) {
    console.error('Failed to load settings or cats:', err);
    await setActiveLocaleAsync(settings.language, resolvedBackendLocale);
    onLocaleLoaded(() => {
      syncMenuUI();
    });
    syncMenuUI();
  }

  btnToastUnlockEl.addEventListener('click', (e) => {
    e.stopPropagation();
    hideUpdateToast();
    void applySettingsPatch({ clickThroughLocked: false });
  });

  btnToastAdminEl?.addEventListener('click', (e) => {
    e.stopPropagation();
    hideUpdateToast();
    void invoke('restart_as_admin');
  });

  btnToastCloseEl.addEventListener('click', (e) => {
    e.stopPropagation();
    if (currentToastKind === 'admin') {
      saveAdminHintDismissed();
    }
    hideUpdateToast();
  });

  if (isMacPlatform()) {
    await listen<boolean>('kuro-trackpad-unavailable', (ev) => {
      padUnavailable = ev.payload;
      syncMenuUI();
    });
    padUnavailable = await invoke<boolean>('trackpad_unavailable').catch(() => false);
    syncMenuUI();
    await listen<boolean>('kuro-pointer-device', (ev) => {
      autoPadDetected = ev.payload;
      cat3d?.setTrackpad(effectiveTrackpad());
    });
  }

  bindInlineMenuSliderListeners = () => {
  if (scaleSliderEl) {
    const slider = scaleSliderEl;
    slider.addEventListener('pointerdown', () => {
      sliderDragging = true;
    });
    slider.addEventListener('input', () => {
      sliderDragging = true;
      const nextScale = Math.max(0.2, Math.min(1.5, Number(slider.value) / 100));
      updateScaleSliderVisual(nextScale);
    });
    const commitSliderScale = () => {
      sliderDragging = false;
      const nextScale = Math.max(0.2, Math.min(1.5, Number(slider.value) / 100));
      void applySettingsPatch({ scale: nextScale });
    };
    slider.addEventListener('change', commitSliderScale);
    slider.addEventListener('pointerup', () => {
      sliderDragging = false;
    });
  }

  if (scaleValueEl) {
    scaleValueEl.addEventListener('click', (e) => {
      e.stopPropagation();
      sliderDragging = false;
      updateScaleSliderVisual(1.0);
      void applySettingsPatch({ scale: 1.0 });
    });
  }

  if (opacitySliderEl) {
    const slider = opacitySliderEl;
    slider.addEventListener('pointerdown', () => {
      opacitySliderDragging = true;
    });
    slider.addEventListener('input', () => {
      opacitySliderDragging = true;
      const nextOpacity = Math.max(0.2, Math.min(1.0, Number(slider.value) / 100));
      updateOpacitySliderVisual(nextOpacity);
      applyPetOpacity(nextOpacity);
      void invoke('preview_opacity', { opacity: nextOpacity }).catch(() => {});
    });
    const commitSliderOpacity = () => {
      opacitySliderDragging = false;
      const nextOpacity = Math.max(0.2, Math.min(1.0, Number(slider.value) / 100));
      void applySettingsPatch({ opacity: nextOpacity });
    };
    slider.addEventListener('change', commitSliderOpacity);
    slider.addEventListener('pointerup', () => {
      opacitySliderDragging = false;
    });
  }

  if (opacityValueEl) {
    opacityValueEl.addEventListener('click', (e) => {
      e.stopPropagation();
      opacitySliderDragging = false;
      updateOpacitySliderVisual(1.0);
      applyPetOpacity(1.0);
      void invoke('preview_opacity', { opacity: 1.0 }).catch(() => {});
      void applySettingsPatch({ opacity: 1.0 });
    });
  }

  if (volumeSliderEl) {
    const slider = volumeSliderEl;
    slider.addEventListener('pointerdown', () => {
      volumeSliderDragging = true;
    });
    slider.addEventListener('input', () => {
      volumeSliderDragging = true;
      const nextVol = Math.max(0, Math.min(1, Number(slider.value) / 100));
      const nextMuted = nextVol <= 0.001;
      updateVolumeSliderVisual(nextVol, nextMuted);
      catAudio.setMasterVolume(nextVol);
      catAudio.setMuted(nextMuted);
    });
    const commitSliderVolume = () => {
      volumeSliderDragging = false;
      const nextVol = Math.max(0, Math.min(1, Number(slider.value) / 100));
      const nextMuted = nextVol <= 0.001;
      void applySettingsPatch({ soundVolume: nextVol, soundMuted: nextMuted });
    };
    slider.addEventListener('change', commitSliderVolume);
    slider.addEventListener('pointerup', () => {
      volumeSliderDragging = false;
    });
  }

  if (volumeValueEl) {
    volumeValueEl.addEventListener('click', (e) => {
      e.stopPropagation();
      volumeSliderDragging = false;
      const curVol = normalizeVolume(settings.soundVolume);
      const currentlyMuted = Boolean(settings.soundMuted) || curVol <= 0.001;
      const nextVol = currentlyMuted ? (curVol <= 0.001 ? 1.0 : curVol) : 1.0;
      updateVolumeSliderVisual(nextVol, false);
      catAudio.setMasterVolume(nextVol);
      catAudio.setMuted(false);
      void applySettingsPatch({ soundVolume: nextVol, soundMuted: false });
    });
  }
  };

  // Auto mouse hand: measure once moves stop, not on every step of a drag.
  let movedTimer: number | undefined;
  void getCurrentWindow().onMoved(() => {
    window.clearTimeout(movedTimer);
    movedTimer = window.setTimeout(() => void measureScreenHalf().catch(() => {}), 250);
  });
  void measureScreenHalf().catch(() => {});

  await listen<AppSettings>('kuro-settings', (ev) => {
    const prevLock = lastKnownLockState;
    settings = ev.payload;
    previewSkin = null;
    previewCollar = null;
    checkDailyHat();
    lastKnownLockState = settings.clickThroughLocked;
    reminderBubble.setReminders(settings.reminders, settings.reminderGraceMinutes);
    if (settings.reactToMusic === false) agentCompanion.endGroove();
    syncMenuUI();
    if (prevLock !== null && prevLock !== settings.clickThroughLocked) {
      if (settings.clickThroughLocked) {
        showUpdateToast(formatLockedToastText(false), {
          showUnlock: true,
          autoHideMs: 4200,
          kind: 'transient',
        });
      } else {
        showUpdateToast(
          window.innerWidth < 260 ? '🔓' : `🔓 ${t('toast.unlocked')}`,
          { autoHideMs: 2200, kind: 'transient' },
        );
      }
    }
  });

  // At launch, once the listener above is there to show the new hat.
  checkDailyHat();
  void checkForNewVersion().catch(() => {});

  await listen<CatSkinConfig[]>('kuro-cats', (ev) => {
    if (Array.isArray(ev.payload) && ev.payload.length > 0) {
      catList = ev.payload;
      // On a built-in coat the cats change nothing on screen: the first edit's preview stays until its settings come.
      if (settings.coat3d === 'skin') previewSkin = null;
      syncMenuUI();
    }
  });

  await listen<CatSkinConfig>('kuro-cat-preview', (ev) => {
    previewSkin = ev.payload;
    syncCat3dState();
  });

  await listen<string>('kuro-collar-preview', (ev) => {
    previewCollar = ev.payload;
    cat3d?.setNameTag(activeNameTagConfig());
  });

  await listen<number>('kuro-opacity-preview', (ev) => {
    if (typeof ev.payload === 'number' && Number.isFinite(ev.payload)) {
      applyPetOpacity(ev.payload);
    }
  });

  await listen<{ volume?: number; muted?: boolean }>('kuro-volume-preview', (ev) => {
    if (!ev.payload) return;
    if (typeof ev.payload.volume === 'number' && Number.isFinite(ev.payload.volume)) {
      catAudio.setMasterVolume(normalizeVolume(ev.payload.volume));
    }
    if (typeof ev.payload.muted === 'boolean') {
      catAudio.setMuted(ev.payload.muted);
    }
  });

  let lastDragGlobalX: number | null = null;
  let lastDragGlobalY: number | null = null;
  let dragInFlight = false;
  let nativeDragActive = false;
  let cancelPendingTapVsDrag: (() => void) | null = null;
  let completePendingTapOnGlobalMouseUp: (() => void) | null = null;
  let lastCatTapAt = 0;
  let lastAgentMouseInputAt = Number.NEGATIVE_INFINITY;
  let lastPointerClientX = -1;
  let lastPointerClientY = -1;
  let lastKbKeyHover = false;
  let activeVirtualKeyVk: number | null = null;
  let virtualKeyAutoReleaseTimer: number | null = null;
  let lastVirtualKeyDownAt = 0;
  let suppressGlobalLeftMouseUp = false;

  const syncKeyboardHoverCursor = (overKey: boolean) => {
    if (overKey === lastKbKeyHover) return;
    lastKbKeyHover = overKey;
    canvas.classList.toggle('kb-key-hover', overKey);
  };

  const hitTestClickableKey = (
    clientX: number,
    clientY: number,
    altKey = false,
  ): KeySpec | null => {
    if (
      privacyActive ||
      nativeDragActive ||
      dragInFlight
    ) {
      return null;
    }
    if (settings.clickThroughLocked && !altOverride && !altKey) return null;
    if (!Number.isFinite(clientX) || !Number.isFinite(clientY) || clientX < 0 || clientY < 0) {
      return null;
    }
    const vk = lastNativeKeyVk;
    if (vk === null) return null;
    // Only vkCodes[0] is used; a 3D key the layout table lacks still gets pressed.
    return (
      resolveKeyByVk(vk, normalizeKeyboardLayout(settings.keyboardLayout)) ??
      { id: String(vk), label: '', bubble: '', row: 0, uStart: 0, uWidth: 1, vkCodes: [vk] }
    );
  };

  const computeKeySoundPan = (vk: number): number => {
    const kbLayout = normalizeKeyboardLayout(settings.keyboardLayout);
    const spec = resolveKeyByVk(vk, kbLayout);
    if (!spec) return 0;
    const layout = getKeyboardLayout(kbLayout);
    const centerU = spec.uStart + spec.uWidth * 0.5;
    const normX = Math.max(0, Math.min(1, centerU / layout.totalUnits));
    return (normX * 2 - 1) * 0.35;
  };

  const releaseVirtualKey = (silent = false) => {
    if (virtualKeyAutoReleaseTimer !== null) {
      window.clearTimeout(virtualKeyAutoReleaseTimer);
      virtualKeyAutoReleaseTimer = null;
    }
    const vk = activeVirtualKeyVk;
    if (vk === null) return;
    activeVirtualKeyVk = null;
    if (!silent && settings.typingSoundEnabled) {
      catAudio.playKeyUp(vk, computeKeySoundPan(vk));
    }
    cat3d?.onKeyUp(vk);
  };

  const pressVirtualKey = (spec: KeySpec, autoReleaseMs?: number) => {
    const vk = spec.vkCodes[0];
    if (typeof vk !== 'number') return;
    releaseVirtualKey(true);
    activeVirtualKeyVk = vk;
    lastVirtualKeyDownAt = performance.now();
    agentCompanion.notifyRealUserInput(true);
    if (settings.typingSoundEnabled) {
      catAudio.playKeyDown(vk, computeKeySoundPan(vk));
    }
    cat3d?.onKeyDown(vk);
    if (typeof autoReleaseMs === 'number' && autoReleaseMs > 0) {
      virtualKeyAutoReleaseTimer = window.setTimeout(() => {
        virtualKeyAutoReleaseTimer = null;
        releaseVirtualKey(false);
      }, autoReleaseMs);
    }
  };

  const fireCatTap = (clientX: number, clientY: number) => {
    const now = performance.now();
    if (now - lastCatTapAt < 140) return;
    lastCatTapAt = now;
    cat3d?.onCatTapAtClientPoint(clientX, clientY);
  };

  await listen<InputEvent>('kuro-input', (ev) => {
    const p = ev.payload;
    switch (p.kind) {
      case 'keyDown':
        agentCompanion.notifyRealUserInput(true);
        if (!p.repeat && settings.typingSoundEnabled) {
          catAudio.playKeyDown(p.vk, computeKeySoundPan(p.vk));
        }
        break;
      case 'keyUp':
        if (settings.typingSoundEnabled) {
          catAudio.playKeyUp(p.vk, computeKeySoundPan(p.vk));
        }
        break;
      case 'mouseMove': {
        const moveNow = performance.now();
        if (moveNow - lastAgentMouseInputAt >= 180) {
          lastAgentMouseInputAt = moveNow;
          agentCompanion.notifyRealUserInput();
        }
        if (canvas.classList.contains('pet-dragging')) {
          const hasPx = Number.isFinite(p.x) && Number.isFinite(p.y);
          const curX = hasPx ? p.x : p.nx;
          const curY = hasPx ? p.y : p.ny;
          const prevX = lastDragGlobalX;
          const prevY = lastDragGlobalY;
          lastDragGlobalX = curX;
          lastDragGlobalY = curY;
          if (prevX !== null && prevY !== null) {
            const vx = hasPx ? (curX - prevX) / 28 : (curX - prevX) * 68;
            const vy = hasPx ? (curY - prevY) / 28 : (curY - prevY) * 40;
            cat3d?.updateDragVelocity(vx, vy);
          }
        }
        break;
      }
      case 'mouseDown':
        agentCompanion.notifyRealUserInput();
        if (
          p.button === 'left' &&
          hitTestClickableKey(lastPointerClientX, lastPointerClientY, altOverride) !== null
        ) {
          // Clicking CatTyping's own desktop keyboard triggers pure visual/audio key animation
          // without hijacking the cat's left paw onto the desk mouse or double-playing mouse click SFX.
          suppressGlobalLeftMouseUp = true;
          break;
        }
        if (settings.typingSoundEnabled) {
          catAudio.playMouseDown(p.button);
        }
        break;
      case 'mouseUp':
        if (p.button === 'left') {
          // IMPORTANT: Do NOT cancel pending tap here! The global OS hook delivers `mouseUp`
          // BEFORE WebView2/WKWebView dispatches DOM `mouseup`, so cancelling killed every tap.
          // Instead, disarm the drag hold timer and complete the tap if DOM `mouseup` is dropped.
          completePendingTapOnGlobalMouseUp?.();
          if (activeVirtualKeyVk !== null && virtualKeyAutoReleaseTimer === null) {
            releaseVirtualKey(false);
          }
          if (suppressGlobalLeftMouseUp) {
            suppressGlobalLeftMouseUp = false;
            break;
          }
        }
        if (settings.typingSoundEnabled) {
          catAudio.playMouseUp(p.button);
        }
        break;
      case 'mouseWheel':
        agentCompanion.notifyRealUserInput();
        break;
    }
  });

  await listen<{ stageId: number }>('kuro-handover-stage-cancelled', () => {
    document.documentElement.style.removeProperty('--pet-stage-w');
  });

  await listen<number | null>('kuro-bubble-headroom-reset', (ev) => {
    const nextEpoch = typeof ev.payload === 'number' && Number.isFinite(ev.payload) ? ev.payload : undefined;
    resetBubbleHeadroomCss(nextEpoch);
    scheduleAgentBubbleLayout();
  });

  await listen<boolean>('kuro-privacy', (ev) => {
    privacyActive = Boolean(ev.payload);
    if (privacyActive) {
      releaseVirtualKey(true);
      syncKeyboardHoverCursor(false);
    }
    cat3d?.setPrivacyMode(privacyActive);
    agentCompanion.setPrivacyMode(privacyActive);
    reminderBubble.setPrivacyMode(privacyActive);
  });

  const cleanupTransientPetOverlays = () => {
    releaseVirtualKey(true);
    syncKeyboardHoverCursor(false);
    if (menuEl && !menuEl.classList.contains('hidden')) {
      closeContextMenu();
    }
  };

  await listen<boolean>('kuro-pet-visibility', (ev) => {
    if (!Boolean(ev.payload)) {
      cleanupTransientPetOverlays();
    }
  });

  await listen<boolean>('kuro-system-sleep', (ev) => reminderBubble.setAsleep(Boolean(ev.payload)));

  await listen<boolean>('kuro-pause-guard', (ev) => {
    if (Boolean(ev.payload)) {
      cleanupTransientPetOverlays();
    }
  });

  // K100: a call started; the cat says why it went to the edge and keeps quiet.
  await listen<boolean>('kuro-call-active', (ev) => {
    if (ev.payload) reminderBubble.note(t('reminder.mic_active'), 5000);
  });

  // K131: the pointer moved lately, so the cat follows it. Long enough for a click on play and the music check.
  await listen('kuro-music-started', () => {
    if (settings.reactToMusic !== false) agentCompanion.musicStarted(performance.now() - lastAgentMouseInputAt < 8000);
  });

  await listen<boolean>('kuro-cat-slacking', (ev) => agentCompanion.setSlacking(Boolean(ev.payload)));

  await listen<AgentCompanionEvent>('kuro-agent-event', (ev) => {
    agentCompanion.handleEvent(ev.payload);
  });

  await listen<PetInteractionEvent>('kuro-pet-interaction', (ev) => {
    if (!ev.payload || privacyActive) return;
    if (cat3d) {
      applyPetInteraction(cat3d, ev.payload);
    }
  });

  await listen<string>('kuro-peek-edge', (ev) => {
    const raw = ev.payload;
    const edge: PeekEdge = raw === 'left' || raw === 'right' ? raw : 'none';
    setAllPeekEdge(edge);
    scheduleAgentBubbleLayout();
  });

  await listen<string>('kuro-peek-preview', (ev) => {
    const raw = ev.payload;
    const edge: PeekEdge = raw === 'left' || raw === 'right' ? raw : 'none';
    setAllPeekPreview(edge);
  });

  await listen<{ clientX?: number; clientY?: number }>('kuro-native-tap', (ev) => {
    if (nativeDragActive || dragInFlight) return;
    if (settings.clickThroughLocked && !altOverride) return;
    const cx = Number(ev.payload?.clientX);
    const cy = Number(ev.payload?.clientY);
    if (!Number.isFinite(cx) || !Number.isFinite(cy)) return;
    // Wait briefly so any normal DOM mousedown/mouseup runs first; deduplicated cleanly.
    window.setTimeout(() => {
      if (nativeDragActive || dragInFlight) return;
      if (settings.clickThroughLocked && !altOverride) return;
      if (performance.now() - lastVirtualKeyDownAt < 380) return;
      if (reminderBubble.hitTest(cx, cy) || tapSceneButton(cx, cy)) return;
      const keyHit = hitTestClickableKey(cx, cy, altOverride);
      if (keyHit) {
        pressVirtualKey(keyHit, 110);
        return;
      }
      fireCatTap(cx, cy);
    }, 32);
  });

  await listen<boolean>('kuro-native-drag', (ev) => {
    const active = Boolean(ev.payload);
    nativeDragActive = active;
    if (active) {
      // The Windows unfocused first-click fallback claimed this drag directly in Rust:
      // cancel any armed JS tap detector and enter scruff-lift + velocity sway seamlessly!
      cancelPendingTapVsDrag?.();
      lastDragGlobalX = null;
      lastDragGlobalY = null;
      canvas.classList.add('pet-dragging');
      setAllPeekPreview('none');
      if (currentPeekEdge !== 'none') {
        setAllPeekEdge('none');
        scheduleAgentBubbleLayout();
      }
      cat3d?.setDragging(true);
    } else if (!dragInFlight) {
      lastDragGlobalX = null;
      lastDragGlobalY = null;
      canvas.classList.remove('pet-dragging');
      cat3d?.setDragging(false);
      // The native cat too: the hook may miss the release that ends a window drag (a second up is a no-op).
      cat3d?.onMouseUp('left');
      scheduleAgentBubbleLayout();
    }
  });

  try {
    const [activeGame, activeGpuEco] = await Promise.all([
      invoke<boolean>('get_game_active'),
      invoke<boolean>('get_gpu_eco_active').catch(() => false),
    ]);
    gameActive = Boolean(activeGame);
    gpuEcoActive = Boolean(activeGpuEco) || gameActive;
    cat3d?.setPaused(gameActive || gpuEcoActive);
    scheduleAgentBubbleLayout();
  } catch {
    // non-Tauri or older backend
  }

  await listen<{ active?: boolean; gameName?: string | null; needsAdmin?: boolean; gpuEco?: boolean }>('kuro-game-active', (ev) => {
    gameActive = Boolean(ev.payload?.active);
    gpuEcoActive = Boolean(ev.payload?.gpuEco) || gameActive;
    cat3d?.setPaused(gameActive || gpuEcoActive);
    scheduleAgentBubbleLayout();

    if (
      isWindowsPlatform() &&
      gameActive &&
      ev.payload?.needsAdmin &&
      !adminHintShownThisSession &&
      !isAdminHintDismissed()
    ) {
      adminHintShownThisSession = true;
      showUpdateToast(formatAdminGameToastText(), {
        showAdmin: true,
        autoHideMs: 14000,
        kind: 'admin',
      });
    }
  });

  let lastPetHover = false;
  let prevInsideWindow = false;
  await listen<WindowCursorInfo>('kuro-cursor', (ev) => {
    const c = ev.payload;
    lastNativeKeyVk = c.keyVk ?? null;
    altOverride = Boolean(c.altOverride);

    let handledInside = false;
    if (c.insideWindow) {
      const target = canvas;
      const rect = target.getBoundingClientRect();
      if (rect.width >= 4 && rect.height >= 4) {
        handledInside = true;
        const cx = rect.left + c.relX * rect.width;
        const cy = rect.top + c.relY * rect.height;
        lastPointerClientX = cx;
        lastPointerClientY = cy;
        syncKeyboardHoverCursor(hitTestClickableKey(cx, cy, altOverride) !== null);
      }
    }
    if (!handledInside && (prevInsideWindow || lastPointerClientX !== -1 || lastPointerClientY !== -1)) {
      lastPointerClientX = -1;
      lastPointerClientY = -1;
      syncKeyboardHoverCursor(false);
    }

    prevInsideWindow = handledInside;

    const interactive = !settings.clickThroughLocked || altOverride;
    const petHover = c.overCat && interactive;
    if (petHover !== lastPetHover) {
      lastPetHover = petHover;
      canvas.classList.toggle('pet-hover', petHover);
    }
  });


  const handleCanvasMouseMove = (e: MouseEvent) => {
    lastPointerClientX = e.clientX;
    lastPointerClientY = e.clientY;
    syncKeyboardHoverCursor(hitTestClickableKey(e.clientX, e.clientY, e.altKey) !== null);
  };

  const handleCanvasMouseLeave = () => {
    lastPointerClientX = -1;
    lastPointerClientY = -1;
    syncKeyboardHoverCursor(false);
  };

  canvas.addEventListener('mousemove', handleCanvasMouseMove);
  canvas.addEventListener('mouseleave', handleCanvasMouseLeave);

  // Left-click: quick tap (< 4px / < 220ms) pokes nose/tail/chin/head; drag >= 4px enters scruffed drag mode!

  // `anchor`: screen point of the mouse-down, so the native drag keeps the cat under the pointer
  // instead of starting from where the cursor is once the 6 px tap-vs-drag wait is over.
  const runPetWindowDrag = async (anchor?: { x: number; y: number }) => {
    if (dragInFlight) return;
    releaseVirtualKey(true);
    syncKeyboardHoverCursor(false);
    dragInFlight = true;
    lastDragGlobalX = null;
    lastDragGlobalY = null;
    canvas.classList.add('pet-dragging');
    // Pulling from edge immediately pops out of peek mode into scruffed drag!
    // Let backend `start_pet_drag` atomically read & clear
    // `state.peek_edge` so `pulled_from_edge` suppression has zero IPC race conditions.
    const wasPeeking = currentPeekEdge !== 'none';
    setAllPeekPreview('none');
    if (wasPeeking) {
      setAllPeekEdge('none');
      scheduleAgentBubbleLayout();
    }
    cat3d?.setDragging(true);
    let usedFallbackDrag = false;
    try {
      // Both Windows and macOS use native `start_pet_drag`, which coordinates `state.dragging`
      // internally (via atomic `MACOS_NATIVE_DRAG_ACTIVE` on macOS). Do NOT pre-call `set_dragging(true)`
      // beforehand; only call `set_dragging` when falling back to `getCurrentWindow().startDragging()`.
      const nativeHandled = await invoke<boolean>('start_pet_drag', {
        anchorX: anchor?.x ?? null,
        anchorY: anchor?.y ?? null,
      }).catch(() => false);
      if (!nativeHandled) {
        usedFallbackDrag = true;
        if (wasPeeking) {
          void invoke('set_peek_edge', { edge: 'none' }).catch(() => {});
        }
        void invoke('set_dragging', { dragging: true });
        await getCurrentWindow().startDragging();
      }
    } finally {
      dragInFlight = false;
      lastDragGlobalX = null;
      lastDragGlobalY = null;
      canvas.classList.remove('pet-dragging');
      cat3d?.setDragging(false);
      // The native cat too: the hook may miss the release that ends a window drag (a second up is a no-op).
      cat3d?.onMouseUp('left');
      if (usedFallbackDrag) {
        void invoke('set_dragging', { dragging: false });
      }
      void invoke<string>('sync_peek_edge_after_drag')
        .then((raw) => {
          const edge: PeekEdge = raw === 'left' || raw === 'right' ? raw : 'none';
          setAllPeekEdge(edge);
          scheduleAgentBubbleLayout();
          return invoke('save_window_pos');
        })
        .catch(() => {
          scheduleAgentBubbleLayout();
          void invoke('save_window_pos').catch(() => {});
        });
    }
  };

  const handleCanvasMouseDown = async (e: MouseEvent) => {
    if (e.button !== 0) return;
    closeContextMenu();
    if (settings.clickThroughLocked && !altOverride && !e.altKey) return;
    if (nativeDragActive || dragInFlight) return;

    const downX = e.clientX;
    const downY = e.clientY;
    const downScreen = { x: e.screenX, y: e.screenY };
    const downAt = performance.now();

    // Direct desktop keyboard click: animates keycap depression, paw/tail strike, bubble & typing SFX
    // without injecting any real OS keystroke! Moving >= 6px seamlessly transitions into pet drag.
    const clickedKey = hitTestClickableKey(downX, downY, e.altKey);
    if (clickedKey) {
      e.preventDefault();
      pressVirtualKey(clickedKey);
      const DRAG_THRESHOLD_PX = 6;
      let settled = false;
      const cleanupKeyClick = () => {
        window.removeEventListener('mousemove', onKeyMove);
        window.removeEventListener('mouseup', onKeyUp);
        if (cancelPendingTapVsDrag === onKeyCancel) cancelPendingTapVsDrag = null;
        if (completePendingTapOnGlobalMouseUp === onKeyGlobalUp) {
          completePendingTapOnGlobalMouseUp = null;
        }
      };
      const onKeyMove = (ev: MouseEvent) => {
        if (settled) return;
        if (Math.hypot(ev.clientX - downX, ev.clientY - downY) >= DRAG_THRESHOLD_PX) {
          settled = true;
          cleanupKeyClick();
          releaseVirtualKey(true);
          if (!nativeDragActive) void runPetWindowDrag(downScreen);
        }
      };
      const onKeyUp = () => {
        if (settled) return;
        settled = true;
        cleanupKeyClick();
        releaseVirtualKey(false);
      };
      const onKeyGlobalUp = () => {
        if (settled) return;
        settled = true;
        cleanupKeyClick();
        releaseVirtualKey(false);
      };
      const onKeyCancel = () => {
        if (settled) return;
        settled = true;
        cleanupKeyClick();
        releaseVirtualKey(true);
      };
      cancelPendingTapVsDrag?.();
      cancelPendingTapVsDrag = onKeyCancel;
      completePendingTapOnGlobalMouseUp = onKeyGlobalUp;
      window.addEventListener('mousemove', onKeyMove);
      window.addEventListener('mouseup', onKeyUp);
      return;
    }

    // On Windows & macOS (native 120Hz start_pet_drag), wait up to 6px movement or 320ms hold
    // to cleanly separate Tap (boop nose/head or poke tail) vs Scruff Drag!
    const DRAG_THRESHOLD_PX = 6;
    const TAP_MAX_MS = 320;
    let settled = false;
    let holdTimer: number | null = null;
    let globalUpFallbackTimer: number | null = null;

    const cleanup = () => {
      window.removeEventListener('mousemove', onMove);
      window.removeEventListener('mouseup', onUp);
      if (holdTimer !== null) {
        window.clearTimeout(holdTimer);
        holdTimer = null;
      }
      if (globalUpFallbackTimer !== null) {
        window.clearTimeout(globalUpFallbackTimer);
        globalUpFallbackTimer = null;
      }
      if (cancelPendingTapVsDrag === onCancel) {
        cancelPendingTapVsDrag = null;
      }
      if (completePendingTapOnGlobalMouseUp === onGlobalUp) {
        completePendingTapOnGlobalMouseUp = null;
      }
    };

    const beginDrag = () => {
      if (settled) return;
      settled = true;
      cleanup();
      if (nativeDragActive) return;
      void runPetWindowDrag(downScreen);
    };

    const onMove = (ev: MouseEvent) => {
      if (Math.hypot(ev.clientX - downX, ev.clientY - downY) >= DRAG_THRESHOLD_PX) {
        beginDrag();
      }
    };

    const onUp = (ev: MouseEvent) => {
      if (settled) return;
      settled = true;
      cleanup();
      if (nativeDragActive) return;
      const dt = performance.now() - downAt;
      const dist = Math.hypot(ev.clientX - downX, ev.clientY - downY);
      if (dist < DRAG_THRESHOLD_PX && dt <= TAP_MAX_MS) {
        fireCatTap(downX, downY);
      }
    };

    const onGlobalUp = () => {
      if (settled) return;
      // Left button is already released at OS level: disarm drag hold immediately!
      if (holdTimer !== null) {
        window.clearTimeout(holdTimer);
        holdTimer = null;
      }
      if (globalUpFallbackTimer !== null) return;
      const dt = performance.now() - downAt;
      globalUpFallbackTimer = window.setTimeout(() => {
        globalUpFallbackTimer = null;
        if (settled) return;
        settled = true;
        cleanup();
        if (!nativeDragActive && !dragInFlight && dt <= TAP_MAX_MS) {
          fireCatTap(downX, downY);
        }
      }, 28);
    };

    const onCancel = () => {
      if (settled) return;
      settled = true;
      cleanup();
    };

    cancelPendingTapVsDrag?.();
    cancelPendingTapVsDrag = onCancel;
    completePendingTapOnGlobalMouseUp = onGlobalUp;
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
    holdTimer = window.setTimeout(beginDrag, TAP_MAX_MS);
  };
  canvas.addEventListener('mousedown', handleCanvasMouseDown);

  // Right-click opens sleek dark glass settings menu
  const handleCanvasContextMenu = (e: MouseEvent) => {
    e.preventDefault();
    if (settings.clickThroughLocked && !altOverride && !e.altKey) return;
    openContextMenu(e.clientX, e.clientY);
  };
  canvas.addEventListener('contextmenu', handleCanvasContextMenu);
  const handleCanvasDblClick = (e: MouseEvent) => {
    if (currentPeekEdge !== 'none') {
      setAllPeekEdge('none');
      scheduleAgentBubbleLayout();
      void invoke('set_peek_edge', { edge: 'none' }).catch(() => {});
    } else if (cat3d) {
      // Only the torso: fast clicks on the keys (and the paws on them) or the face must not send the cat to the edge.
      void cat3d
        .bodyAt(e.clientX, e.clientY)
        .then((body) => (body ? invoke('peek_nearest_edge') : undefined))
        .catch(() => {});
    }
  };
  canvas.addEventListener('dblclick', handleCanvasDblClick);

  // Browser accelerator blocker (macOS WKWebView lacks Windows SetAreBrowserAcceleratorKeysEnabled)
  window.addEventListener(
    'keydown',
    (e) => {
      const k = e.key.toLowerCase();
      const mod = e.ctrlKey || e.metaKey;
      const isReload = e.key === 'F5' || (mod && k === 'r');
      const isBrowserChrome = mod && (k === 'p' || k === 'f' || k === 'g' || k === '+' || k === '-' || k === '=' || k === '0');
      const isHistoryNav = e.altKey && !mod && (e.key === 'ArrowLeft' || e.key === 'ArrowRight');
      if (isReload || isBrowserChrome || isHistoryNav) {
        e.preventDefault();
      }
    },
    true,
  );

  // Side menu window auto-closes on its own focus loss; do NOT close on main blur (clicking the menu blurs main!)
  window.addEventListener('keydown', (e) => {
    if (
      e.key === 'Escape' &&
      !e.isComposing &&
      !nameTagComposing &&
      document.activeElement !== nameTagInputEl
    ) {
      closeContextMenu();
    }
  });

  const commitFallbackNameTagInput = (immediate: boolean) => {
    if (!nameTagInputEl) return;
    if (nameTagClearBtnEl) {
      nameTagClearBtnEl.classList.toggle('hidden', nameTagInputEl.value.trim().length === 0);
    }
    if (nameTagDebounceTimer !== null) {
      window.clearTimeout(nameTagDebounceTimer);
      nameTagDebounceTimer = null;
    }
    const flush = () => {
      nameTagDebounceTimer = null;
      if (!nameTagInputEl) return;
      const curEntry = activeNameTagEntry();
      const clean = sanitizeTagName(nameTagInputEl.value);
      if (clean === curEntry.name) {
        return;
      }
      const patch: Partial<AppSettings> = {
        catNameTags: {
          ...(settings.catNameTags ?? {}),
          [NAME_TAG_KEY]: { ...curEntry, name: clean },
        },
      };
      if (clean.length > 0 && normalizeNeckwear(settings.neckwear) === 'none') {
        patch.neckwear = 'collar';
      }
      void applySettingsPatch(patch);
    };
    if (immediate) {
      flush();
    } else {
      nameTagDebounceTimer = window.setTimeout(flush, 90);
    }
  };

  bindInlineMenuActionListeners = () => {
  nameTagSwitch?.addEventListener('change', () => {
    void applySettingsPatch({
      catNameTags: { ...settings.catNameTags, [NAME_TAG_KEY]: { ...activeNameTagEntry(), hidden: !nameTagSwitch?.checked } },
    });
  });

  if (nameTagInputEl) {
    const input = nameTagInputEl;
    input.addEventListener('compositionstart', () => {
      nameTagComposing = true;
    });
    input.addEventListener('compositionend', () => {
      nameTagComposing = false;
      commitFallbackNameTagInput(true);
    });
    input.addEventListener('input', () => {
      if (nameTagComposing) {
        if (nameTagClearBtnEl) {
          nameTagClearBtnEl.classList.toggle('hidden', input.value.trim().length === 0);
        }
        return;
      }
      commitFallbackNameTagInput(false);
    });
    input.addEventListener('blur', () => {
      if (nameTagComposing) return;
      const clean = sanitizeTagName(input.value);
      input.value = clean;
      commitFallbackNameTagInput(true);
    });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && !e.isComposing && !nameTagComposing) {
        e.preventDefault();
        const clean = sanitizeTagName(input.value);
        input.value = clean;
        commitFallbackNameTagInput(true);
        input.blur();
      } else if (e.key === 'Escape') {
        e.stopPropagation();
        if (!e.isComposing && !nameTagComposing) {
          input.blur();
        }
      }
    });
  }

  if (nameTagClearBtnEl) {
    nameTagClearBtnEl.addEventListener('click', (e) => {
      e.stopPropagation();
      if (nameTagDebounceTimer !== null) {
        window.clearTimeout(nameTagDebounceTimer);
        nameTagDebounceTimer = null;
      }
      nameTagComposing = false;
      if (nameTagInputEl) {
        nameTagInputEl.value = '';
      }
      const curEntry = activeNameTagEntry();
      void applySettingsPatch({
        catNameTags: {
          ...(settings.catNameTags ?? {}),
          [NAME_TAG_KEY]: { ...curEntry, name: '' },
        },
      });
    });
  }

  menuEl?.addEventListener('click', (e) => {
    const target = (e.target as HTMLElement).closest<HTMLElement>(
      '[data-action], [data-scale], [data-coat3d], [data-skin], [data-collar], [data-neckwear], [data-tagmat], [data-eyegazemode], [data-kblayout], [data-pointer], [data-finish], [data-tailmode], [data-fpscap], [data-lang]',
    );
    if (!target) return;

    const fpsAttr = target.dataset.fpscap;
    if (fpsAttr === '0' || fpsAttr === '30' || fpsAttr === '60') {
      void applySettingsPatch({ fpsCap: Number(fpsAttr) });
      return;
    }

    const langAttr = target.dataset.lang;
    if (langAttr) {
      void applySettingsPatch({ language: normalizeLanguageSetting(langAttr) });
      return;
    }

    const eyeGazeAttr = target.dataset.eyegazemode;
    if (eyeGazeAttr === 'screen' || eyeGazeAttr === 'window') {
      void applySettingsPatch({ eyeGazeMode: eyeGazeAttr });
      return;
    }

    const collarAttr = target.dataset.collar;
    if (normalizeCollarColor(collarAttr) !== 'none') {
      void applySettingsPatch({ collarColor: normalizeCollarColor(collarAttr) });
      return;
    }

    const neckwearAttr = target.dataset.neckwear;
    if (neckwearAttr === 'none' || neckwearAttr === 'collar' || neckwearAttr === 'scarf' || neckwearAttr === 'cape') {
      void applySettingsPatch({ neckwear: neckwearAttr });
      return;
    }

    const tagMatAttr = target.dataset.tagmat;
    if (isNameTagMaterial(tagMatAttr)) {
      const curEntry = activeNameTagEntry();
      void applySettingsPatch({
        catNameTags: {
          ...(settings.catNameTags ?? {}),
          [NAME_TAG_KEY]: { ...curEntry, material: tagMatAttr },
        },
      });
      return;
    }

    const pointer = target.dataset.pointer;
    if (pointer === 'auto') {
      void applySettingsPatch({ pointerAuto: true });
      return;
    }
    if (pointer === 'mouse' || pointer === 'trackpad') {
      void applySettingsPatch({ pointerAuto: false, trackpadEnabled: pointer === 'trackpad' });
      return;
    }

    const finish = target.dataset.finish;
    if (finish === 'auto') {
      void applySettingsPatch({ keyboardColorAuto: true });
      return;
    }
    if (finish === 'black' || finish === 'white') {
      void applySettingsPatch({ keyboardColorAuto: false, whiteKeyboard: finish === 'white' });
      return;
    }

    const kbLayoutAttr = target.dataset.kblayout;
    if (isKeyboardLayoutSetting(kbLayoutAttr)) {
      void applySettingsPatch({ keyboardLayout: kbLayoutAttr });
      closeContextMenu();
      return;
    }

    const tailModeAttr = target.dataset.tailmode;
    if (tailModeAttr === 'smart' || tailModeAttr === 'off') {
      void applySettingsPatch({ tailKeyMode: tailModeAttr });
      return;
    }

    const coatAttr = target.dataset.coat3d;
    if (coatAttr !== undefined) {
      void applySettingsPatch({ coat3d: coatAttr });
      closeContextMenu();
      return;
    }

    const skinAttr = target.dataset.skin;
    if (skinAttr) {
      void applySettingsPatch({ catBreed: skinAttr, coat3d: 'skin' });
      closeContextMenu();
      return;
    }

    const scaleAttr = target.dataset.scale;
    if (scaleAttr) {
      void applySettingsPatch({ scale: Number(scaleAttr) });
      closeContextMenu();
      return;
    }

    switch (target.dataset.action) {
      case 'toggle-privacy':
        void applySettingsPatch({ privacyPasswordGuard: !(settings.privacyPasswordGuard !== false) });
        break;
      case 'toggle-privacy-plus':
        void applySettingsPatch({ accessibilityAccess: !settings.accessibilityAccess });
        break;
      case 'info-privacy-plus': {
        const panel = document.getElementById(target.getAttribute('aria-controls') || '');
        if (panel) {
          panel.hidden = !panel.hidden;
          target.setAttribute('aria-expanded', panel.hidden ? 'false' : 'true');
        }
        break;
      }
      case 'toggle-bubbles':
        void applySettingsPatch({ showKeyBubbles: !settings.showKeyBubbles });
        break;
      case 'toggle-lock':
        void applySettingsPatch({ clickThroughLocked: !settings.clickThroughLocked });
        closeContextMenu();
        break;
      case 'toggle-sound':
        void applySettingsPatch({ soundEnabled: !settings.soundEnabled });
        break;
      case 'toggle-typing-sound':
        void applySettingsPatch({ typingSoundEnabled: !settings.typingSoundEnabled });
        break;
      case 'toggle-mute': {
        const curVol = normalizeVolume(settings.soundVolume);
        const currentlyMuted = Boolean(settings.soundMuted) || curVol <= 0.001;
        if (currentlyMuted) {
          const nextVol = curVol <= 0.001 ? 0.5 : curVol;
          void applySettingsPatch({ soundMuted: false, soundVolume: nextVol });
        } else {
          void applySettingsPatch({ soundMuted: true });
        }
        break;
      }
      case 'toggle-top':
        void applySettingsPatch({ alwaysOnTop: !settings.alwaysOnTop });
        break;
      case 'toggle-yield-fullscreen':
        void applySettingsPatch({ yieldOnFullscreen: !settings.yieldOnFullscreen });
        break;
      case 'toggle-autostart':
        void invoke<AppSettings>('set_autostart_mode', {
          autostart: !settings.autostart,
          autostartAdmin: false,
        })
          .then((saved) => {
            settings = { ...settings, ...saved };
            syncMenuUI();
          })
          .catch(() => {
            syncMenuUI();
          });
        break;
      case 'toggle-autostart-admin':
        if (adminStatus.supported) {
          void invoke<AppSettings>('set_autostart_mode', {
            autostart: true,
            autostartAdmin: !(settings.autostart && settings.autostartAdmin),
          })
            .then((saved) => {
              settings = { ...settings, ...saved };
              syncMenuUI();
            })
            .catch(() => {
              syncMenuUI();
            });
        }
        break;
      case 'toggle-mcp':
        void applySettingsPatch({ mcpEnabled: !settings.mcpEnabled });
        break;
      case 'copy-mcp':
        void copyMcpConfig();
        break;
      case 'copy-hooks':
        void copyAgentHooksConfig();
        break;
      case 'restart-admin':
        if (adminStatus.supported && !adminStatus.elevated) {
          closeContextMenu();
          void invoke('restart_as_admin').catch(() => {});
        }
        break;
      case 'desktop-shortcut':
        void createDesktopShortcut();
        break;
      case 'reset-pos':
        void invoke('reset_position');
        closeContextMenu();
        break;
      case 'quit':
        void invoke('quit_app');
        break;
    }
  });
  };

  // Issue #41 safety reminder: when click-through lock was persisted across restarts,
  // briefly show a one-click [Unlock] toast so users can never feel trapped (even at 20%-36% scale).
  if (settings.clickThroughLocked) {
    showUpdateToast(formatLockedToastText(true), {
      showUnlock: true,
      autoHideMs: 5200,
      kind: 'transient',
    });
  }

  // Last: a reminder missed just before the app started shows at once, so the cat and the language must be there.
  reminderBubble.setReminders(settings.reminders, settings.reminderGraceMinutes);
  if (isTauriRuntime) {
    void initSceneButton(petStageEl, (scene) => {
      // A game or Blender in front freezes the cat; its next change does again.
      cat3d?.setPaused(false);
      cat3d?.playScene(scene);
    });
  }
}

void bootstrap();
