import { remoteMachineName, type RemoteAgentHost } from './remoteAgents';
import './pet.css';
import type { PadPoint } from './trackpad';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import {
  DEFAULT_TAIL_KEY_IDS,
  type KeyboardOrientation,
  type TailKeyMode,
} from './tailKeyTypes';
import type { KuroCatEngine, PeekEdge } from './catEngine';
import type { Cat3dEngine } from './cat3d/cat3dEngine';
import { catAudio } from './audio';
import {
  AgentCompanionController,
  type AgentCompanionEvent,
} from './agentCompanion';
import { applyPetInteraction, type PetInteractionEvent } from './petInteraction';
import { DEFAULT_BUILTIN_CATS, type CatSkinConfig } from './catSkins';
import {
  buildNameTagConfigForCat,
  isNameTagMaterial,
  resolveCatNameTagEntry,
  sanitizeTagName,
  type CatNameTagMap,
} from './catNameTag';
import {
  getKeyboardLayout,
  isKeyboardLayoutId,
  normalizeKeyboardLayout,
  resolveKeyByVk,
  type KeyboardLayoutId,
  type KeySpec,
} from './keyboardLayout';
import {
  isMacPlatform,
  isWindowsPlatform,
  normalizeLanguageSetting,
  onLocaleLoaded,
  setActiveLocaleAsync,
  t,
} from './i18n';
import { currentToastKind, formatAdminGameToastText, formatLockedToastText, hideUpdateToast, isAdminHintDismissed, saveAdminHintDismissed, showUpdateToast } from './updateToast';
import { appliedBubbleHeadroomLog, appliedBubbleLeftLog, appliedBubbleRightLog, bubbleHeadroomInFlight, resetBubbleHeadroomCss, scheduleAgentBubbleLayout } from './agentBubbleLayout';
import { applyTailPreset, closeTailPicker, confirmTailPicker, openTailPicker, syncTailPickerBounds, syncTailPickerSelection, tailPickerOpen, tailPickerSaving, tailPickerSelection, toggleTailKeyId } from './tailPicker';
import { closeContextMenu, menuEl, nameTagClearBtnEl, nameTagInputEl, nameTagSwitch, normalizeOpacity, normalizeVolume, opacitySliderEl, opacityValueEl, openContextMenu, scaleSliderEl, scaleValueEl, syncMenuUI, updateOpacitySliderVisual, updateScaleSliderVisual, updateVolumeSliderVisual, volumeSliderEl, volumeValueEl } from './inlineMenu';

export type HeadphoneMode = 'auto' | 'on' | 'off';
export type CollarColorId = 'none' | 'red' | 'blue' | 'pink' | 'green';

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
  idlePurrEnabled?: boolean;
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
  keyboardLayout: KeyboardLayoutId;
  trackpadEnabled?: boolean;
  pointerAuto?: boolean;
  remoteAgents?: RemoteAgentHost[];
  whiteKeyboard?: boolean;
  keyboardOrientation: KeyboardOrientation;
  privacyPasswordGuard: boolean;
  accessibilityAccess?: boolean;
  tailKeyMode: TailKeyMode;
  tailKeyIds: string[];
  collarColor?: CollarColorId;
  catNameTags?: CatNameTagMap;
  headphoneMode?: HeadphoneMode;
  tabletMode?: 'auto' | 'mouse' | 'tablet';
  gamepadMode?: 'auto' | 'off' | 'on';
  eyeGazeMode?: 'screen' | 'window';
  trialRenderer?: '2d' | '3d';
  trialCoat3d?: string;
  fpsCap?: number;
  language?: string;
}

type InputEvent =
  | { kind: 'keyDown'; vk: number; scan: number; repeat: boolean }
  | { kind: 'keyUp'; vk: number; scan: number }
  | { kind: 'trackpad'; points: PadPoint[] }
  | { kind: 'mouseDown'; button: string; point?: PadPoint }
  | { kind: 'mouseUp'; button: string }
  | { kind: 'mouseWheel'; delta: number }
  | { kind: 'mouseMove'; x: number; y: number; nx: number; ny: number }
  | { kind: 'privacyTyping' };

interface WindowCursorInfo {
  relX: number;
  relY: number;
  insideWindow: boolean;
  overCat: boolean;
  altOverride?: boolean;
}

export const ADMIN_HINT_DISMISSED_KEY = 'kurocat_admin_game_hint_dismissed';
let adminHintShownThisSession = false;
export let sliderDragging = false;
export let opacitySliderDragging = false;
export let volumeSliderDragging = false;
let altOverride = false;
let lastKnownLockState: boolean | null = null;
export let resolvedBackendLocale: string | null = null;
export const ARROW_KEY_IDS = new Set(['up', 'down', 'left', 'right']);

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
  idlePurrEnabled: false,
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
  keyboardLayout: isMacPlatform() ? 'macbook' : '65',
  trackpadEnabled: false,
  pointerAuto: true,
  whiteKeyboard: false,
  keyboardOrientation: 'cat',
  privacyPasswordGuard: true,
  tailKeyMode: 'smart',
  tailKeyIds: [...DEFAULT_TAIL_KEY_IDS],
  collarColor: 'none',
  catNameTags: {},
  headphoneMode: 'off',
  tabletMode: 'auto',
  gamepadMode: 'auto',
  eyeGazeMode: 'screen',
  trialCoat3d: '',
  fpsCap: 0,
  language: 'auto',
};
export function setSettings(next: AppSettings): void {
  settings = next;
}

export let catList: CatSkinConfig[] = [...DEFAULT_BUILTIN_CATS];

export const canvas = document.getElementById('pet-canvas') as HTMLCanvasElement;
const pet3dEl = document.getElementById('pet-3d') as HTMLDivElement;
let settingsPatchSeq = 0;
export const updateToastEl = document.getElementById('update-toast') as HTMLDivElement;
export const updateToastTextEl = document.getElementById('update-toast-text') as HTMLSpanElement;
export const btnToastUnlockEl = document.getElementById('btn-toast-unlock') as HTMLButtonElement;
export const btnToastAdminEl = document.getElementById('btn-toast-admin') as HTMLButtonElement | null;
const btnToastCloseEl = document.getElementById('btn-toast-close') as HTMLButtonElement;
export const tailPickerBarEl = document.getElementById('tail-picker-bar') as HTMLDivElement;
export const tailPickerTitleEl = document.getElementById('tail-picker-title') as HTMLSpanElement;
export const tailPresetButtons = tailPickerBarEl.querySelectorAll<HTMLButtonElement>('.tail-picker-presets [data-tailpreset]');
export const btnTailDoneEl = document.getElementById('btn-tail-done') as HTMLButtonElement;
export const btnTailCancelEl = document.getElementById('btn-tail-cancel') as HTMLButtonElement;
export let bindInlineMenuSliderListeners: (() => void) | null = null;
export let bindInlineMenuActionListeners: (() => void) | null = null;

export let nameTagComposing = false;
let nameTagDebounceTimer: number | null = null;
export const petStageEl = document.getElementById('pet-stage') as HTMLDivElement | null;
export const agentBubbleEl = document.getElementById('agent-bubble') as HTMLDivElement | null;
// Lazy-loaded 2D Canvas engine
export let engine: KuroCatEngine | null = null;
let loading2dPromise: Promise<KuroCatEngine | null> | null = null;
// Opt-in 3D renderer (trial). While it runs, `engine` is null; the 2D canvas stays as the pointer target.
export let cat3d: Cat3dEngine | null = null;
let loading3dPromise: Promise<void> | null = null;
// Set when 3D failed to start, so settings syncs do not retry (and warn) until the setting changes.
let cat3dUnavailable = false;
export let currentPeekEdge: PeekEdge = 'none';
let currentPeekPreviewEdge: PeekEdge = 'none';
export const isTauriRuntime = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

function setAllPeekEdge(edge: PeekEdge): void {
  currentPeekEdge = edge;
  engine?.setPeekEdge(edge);
}

function setAllPeekPreview(edge: PeekEdge): void {
  currentPeekPreviewEdge = edge;
  engine?.setPeekPreview(edge);
}


export let lastPadPoints: readonly PadPoint[] = [];
export function setLastPadPoints(next: readonly PadPoint[]): void {
  lastPadPoints = next;
}
export let padUnavailable = false;
/** Auto pointer mode's latest verdict from the backend (`kuro-pointer-device`): true = trackpad. */
let autoPadDetected = false;

/** Whether the pet shows the trackpad: Auto follows the detected device (macOS only). */
export function effectiveTrackpad(): boolean {
  return isMacPlatform() && settings.pointerAuto !== false ? autoPadDetected : settings.trackpadEnabled === true;
}
let privacyActive = false;
let gameActive = false;
let gpuEcoActive = false;
let tabletActive = false;
let gamepadActive = false;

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
  getTarget: () => cat3d ?? engine,
  allowSound: () =>
    settings.soundEnabled !== false &&
    !settings.soundMuted &&
    normalizeVolume(settings.soundVolume) > 0.001,
  onLayoutChange: () => scheduleAgentBubbleLayout(),
  remoteName: (source) => remoteMachineName(source, settings.remoteAgents ?? []),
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
  engine?.resize();
  scheduleAgentBubbleLayout();
});
if (petStageEl && typeof ResizeObserver !== 'undefined') {
  const stageResizeObserver = new ResizeObserver(() => {
    engine?.resize();
  });
  stageResizeObserver.observe(petStageEl);
}

export function shouldWearHeadphonesNow(): boolean {
  const hm: HeadphoneMode =
    settings.headphoneMode === 'auto' || settings.headphoneMode === 'on'
      ? settings.headphoneMode
      : 'off';
  if (hm === 'on') return true;
  if (hm === 'off') return false;
  return gameActive || gamepadActive;
}

export function shouldUseTabletNow(): boolean {
  const tm =
    settings.tabletMode === 'mouse' || settings.tabletMode === 'tablet'
      ? settings.tabletMode
      : 'auto';
  if (tm === 'tablet') return true;
  if (tm === 'mouse') return false;
  return tabletActive;
}

export function shouldUseGamepadNow(): boolean {
  const gm =
    settings.gamepadMode === 'off' || settings.gamepadMode === 'on'
      ? settings.gamepadMode
      : 'auto';
  if (gm === 'on') return true;
  if (gm === 'off') return false;
  return gamepadActive;
}

function syncEngine2DState(): void {
  if (!engine) return;
  const activeCat = catList.find((c) => c.id === settings.catBreed) ?? catList[0];
  const nextCatId = activeCat?.id || 'black';
  const kbLayout: KeyboardLayoutId = normalizeKeyboardLayout(settings.keyboardLayout);
  const kbOrient: KeyboardOrientation = settings.keyboardOrientation === 'viewer' ? 'viewer' : 'cat';
  const tailMode: TailKeyMode =
    settings.tailKeyMode === 'custom' ||
    settings.tailKeyMode === 'edge' ||
    settings.tailKeyMode === 'off'
      ? settings.tailKeyMode
      : 'smart';
  const tailIds = Array.isArray(settings.tailKeyIds) ? settings.tailKeyIds : [...DEFAULT_TAIL_KEY_IDS];
  const collarColor: CollarColorId =
    settings.collarColor === 'red' ||
    settings.collarColor === 'blue' ||
    settings.collarColor === 'pink' ||
    settings.collarColor === 'green'
      ? settings.collarColor
      : 'none';
  const eyeGazeMode: 'screen' | 'window' = settings.eyeGazeMode === 'window' ? 'window' : 'screen';
  const fpsCapNum = settings.fpsCap === 30 ? 30 : settings.fpsCap === 60 ? 60 : 0;

  engine.syncPrivacyLabel();
  engine.showKeyBubbles = settings.showKeyBubbles;
  engine.setCatAppearance(nextCatId, activeCat);
  engine.setHeadphones(shouldWearHeadphonesNow());
  engine.setNameTag(
    buildNameTagConfigForCat({
      catId: activeCat?.id ?? settings.catBreed,
      customCatName: activeCat?.name,
      builtin: activeCat?.builtin !== false,
      collarColor,
      catNameTags: settings.catNameTags,
    }),
  );
  engine.setTabletActive(shouldUseTabletNow());
  engine.setGamepadActive(shouldUseGamepadNow());
  engine.setGameActive(gameActive || gpuEcoActive);
  if (!effectiveTrackpad()) lastPadPoints = [];
  engine.setTrackpad(effectiveTrackpad());
  engine.onTrackpad(lastPadPoints);
  engine.setKeyboardConfig(kbLayout, kbOrient, settings.whiteKeyboard === true);
  engine.setTailKeyConfig(tailMode, tailIds);
  engine.setPrivacyMode(privacyActive);
  engine.setEyeGazeMode(eyeGazeMode);
  engine.setFpsCap(fpsCapNum);
  engine.setPeekEdge(currentPeekEdge);
  engine.setPeekPreview(currentPeekPreviewEdge);
  if (!sliderDragging) {
    engine.setRenderScale(settings.scale);
  }
  if (tailPickerOpen) {
    engine.setTailPickerActive(true, tailPickerSelection);
  }
  engine.resize();
}

export function ensureEngine2D(): Promise<KuroCatEngine | null> {
  if (engine) return Promise.resolve(engine);
  if (loading2dPromise) return loading2dPromise;
  loading2dPromise = import('./catEngine')
    .then(({ KuroCatEngine }) => {
      if (engine) return engine;
      // 3D took over while the chunk loaded: a 2D engine now would be invisible but still clickable.
      if (cat3d) return null;
      const created = new KuroCatEngine(canvas);
      created.onDeepSleep = () => {
        void invoke('trim_idle_memory').catch(() => {});
      };
      engine = created;
      syncEngine2DState();
      return created;
    })
    .catch((err) => {
      console.error('Failed to lazy-load 2D engine:', err);
      return null;
    })
    .finally(() => {
      loading2dPromise = null;
    });
  return loading2dPromise;
}

function syncCat3dState(): void {
  if (!cat3d) return;
  const activeCat = catList.find((c) => c.id === settings.catBreed) ?? catList[0];
  const gaze: 'screen' | 'window' = settings.eyeGazeMode === 'window' ? 'window' : 'screen';
  const fpsCap = settings.fpsCap === 30 ? 30 : settings.fpsCap === 60 ? 60 : 0;
  cat3d.applySettings({
    breedId: activeCat?.id ?? settings.catBreed,
    skin: activeCat ?? null,
    coat3d: settings.trialCoat3d ?? '',
    keyLabels: settings.showKeyBubbles,
    whiteKeyboard: settings.whiteKeyboard === true,
    gaze,
    fpsCap,
  });
  if (!effectiveTrackpad()) lastPadPoints = [];
  cat3d.setTrackpad(effectiveTrackpad());
  cat3d.onTrackpad(lastPadPoints);
  cat3d.setPrivacyMode(privacyActive);
  cat3d.setPaused(gameActive || gpuEcoActive);
}

function deactivate3D(): void {
  cat3d?.dispose();
  cat3d = null;
  pet3dEl.hidden = true;
}

function activate3D(): Promise<void> {
  if (cat3d) {
    syncCat3dState();
    return Promise.resolve();
  }
  if (loading3dPromise) return loading3dPromise;
  loading3dPromise = (async () => {
    let created: Cat3dEngine | null = null;
    let failure: unknown;
    try {
      const { Cat3dEngine } = await import('./cat3d/cat3dEngine');
      created = await Cat3dEngine.create(pet3dEl);
    } catch (err) {
      failure = err;
    }
    if (settings.trialRenderer !== '3d') {
      // Switched back to 2D during the load: that path already started 2D.
      created?.dispose();
      return;
    }
    if (!created) {
      console.warn('3D renderer unavailable, staying in 2D', failure);
      cat3dUnavailable = true;
      activate2D();
      return;
    }
    engine?.destroy();
    engine = null;
    pet3dEl.hidden = false;
    cat3d = created;
    syncCat3dState();
    // The tail picker needs the 2D keyboard.
    if (tailPickerOpen) closeTailPicker();
    scheduleAgentBubbleLayout();
  })().finally(() => {
    loading3dPromise = null;
  });
  return loading3dPromise;
}

function activate2D(): void {
  canvas.classList.remove('hidden');
  if (engine) {
    syncEngine2DState();
    engine.start();
    scheduleAgentBubbleLayout();
    if (tailPickerOpen) {
      syncTailPickerSelection();
    }
    return;
  }
  void ensureEngine2D().then((loaded) => {
    if (!loaded || cat3d) return;
    canvas.classList.remove('hidden');
    syncEngine2DState();
    loaded.start();
    scheduleAgentBubbleLayout();
    if (tailPickerOpen) {
      syncTailPickerSelection();
    }
  });
}

export function activateRenderEngine(): void {
  if (settings.trialRenderer === '3d' && !cat3dUnavailable) {
    void activate3D();
    return;
  }
  if (settings.trialRenderer !== '3d') cat3dUnavailable = false;
  deactivate3D();
  activate2D();
}

export function applyPetOpacity(opacityVal: number | undefined): void {
  const clamped = normalizeOpacity(opacityVal);
  const cssOpacity = clamped.toFixed(3);
  canvas.style.opacity = cssOpacity;
  pet3dEl.style.opacity = cssOpacity;
}

export let adminStatus: { supported: boolean; elevated: boolean } = { supported: false, elevated: false };

export function syncWindowInteractiveState(): void {
  const open = Boolean(menuEl && !menuEl.classList.contains('hidden'));
  void invoke('set_menu_open', { open });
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

async function copyMcpConfig(): Promise<void> {
  const hint = document.getElementById('mcp-copy-hint');
  try {
    const jsonText = await invoke<string>('get_mcp_config');
    if (navigator.clipboard && navigator.clipboard.writeText) {
      await navigator.clipboard.writeText(jsonText);
    } else {
      const ta = document.createElement('textarea');
      ta.value = jsonText;
      ta.style.position = 'fixed';
      ta.style.opacity = '0';
      document.body.appendChild(ta);
      ta.select();
      document.execCommand('copy');
      document.body.removeChild(ta);
    }
    if (hint) {
      hint.textContent = t('menu.copied_hint');
      hint.classList.add('copied');
      setTimeout(() => {
        hint.textContent = t('menu.mcp_hint');
        hint.classList.remove('copied');
      }, 1800);
    }
  } catch (err) {
    console.error('Failed to copy MCP config:', err);
  }
}

async function copyAgentHooksConfig(): Promise<void> {
  const hint = document.getElementById('hooks-copy-hint');
  try {
    const jsonText = await invoke<string>('get_agent_hooks_config');
    if (navigator.clipboard && navigator.clipboard.writeText) {
      await navigator.clipboard.writeText(jsonText);
    } else {
      const ta = document.createElement('textarea');
      ta.value = jsonText;
      ta.style.position = 'fixed';
      ta.style.opacity = '0';
      document.body.appendChild(ta);
      ta.select();
      document.execCommand('copy');
      document.body.removeChild(ta);
    }
    if (hint) {
      hint.textContent = t('menu.copied_hint');
      hint.classList.add('copied');
      setTimeout(() => {
        hint.textContent = t('menu.hooks_hint');
        hint.classList.remove('copied');
      }, 1800);
    }
  } catch (err) {
    console.error('Failed to copy Agent hooks config:', err);
  }
}

async function createDesktopShortcut(): Promise<void> {
  const hint = document.getElementById('shortcut-hint');
  try {
    await invoke<string>('create_desktop_shortcut');
    if (hint) {
      hint.textContent = t('menu.created_hint');
      hint.classList.add('copied');
      setTimeout(() => {
        hint.textContent = 'KuroCat';
        hint.classList.remove('copied');
      }, 1800);
    }
  } catch (err) {
    console.error('Failed to create desktop shortcut:', err);
  }
}

async function bootstrap(): Promise<void> {
  try {
    const [loadedSettings, loadedCats, resolvedLoc, loadedAdmin] = await Promise.all([
      invoke<AppSettings>('get_settings'),
      invoke<CatSkinConfig[]>('get_cats'),
      invoke<string>('get_resolved_locale').catch(() => ''),
      invoke<{ supported: boolean; elevated: boolean }>('get_admin_status').catch(() => ({
        supported: false,
        elevated: false,
      })),
    ]);
    settings = loadedSettings;
    adminStatus = loadedAdmin;
    lastKnownLockState = settings.clickThroughLocked;
    if (Array.isArray(loadedCats) && loadedCats.length > 0) {
      catList = loadedCats;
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
      if (!effectiveTrackpad()) lastPadPoints = [];
      engine?.setTrackpad(effectiveTrackpad());
      engine?.onTrackpad(lastPadPoints);
      cat3d?.setTrackpad(effectiveTrackpad());
      cat3d?.onTrackpad(lastPadPoints);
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
      engine?.setRenderScale(nextScale);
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

  await listen<AppSettings>('kuro-settings', (ev) => {
    const prevLock = lastKnownLockState;
    settings = ev.payload;
    lastKnownLockState = settings.clickThroughLocked;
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

  await listen<CatSkinConfig[]>('kuro-cats', (ev) => {
    if (Array.isArray(ev.payload) && ev.payload.length > 0) {
      catList = ev.payload;
      syncMenuUI();
    }
  });

  await listen('kuro-open-tail-picker', () => {
    void openTailPicker();
  });

  await listen<number>('kuro-scale-preview', (ev) => {
    if (typeof ev.payload === 'number' && Number.isFinite(ev.payload)) {
      engine?.setRenderScale(Math.max(0.2, Math.min(1.5, ev.payload)));
    }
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

  btnTailDoneEl.addEventListener('click', (e) => {
    e.stopPropagation();
    void confirmTailPicker();
  });

  btnTailCancelEl.addEventListener('click', (e) => {
    e.stopPropagation();
    closeTailPicker();
  });

  window.addEventListener('resize', () => {
    if (tailPickerOpen) syncTailPickerBounds();
  });
  tailPickerBarEl.addEventListener('animationend', () => {
    if (!tailPickerOpen) return;
    syncTailPickerBounds();
  });

  tailPickerBarEl.addEventListener('click', (e) => {
    const btn = (e.target as HTMLElement).closest<HTMLElement>('[data-tailpreset]');
    if (!btn) return;
    e.stopPropagation();
    const preset = btn.dataset.tailpreset;
    if (preset) applyTailPreset(preset);
  });

  let lastDragGlobalX: number | null = null;
  let lastDragGlobalY: number | null = null;
  let dragInFlight = false;
  let nativeDragActive = false;
  let cancelPendingTapVsDrag: (() => void) | null = null;
  let completePendingTapOnGlobalMouseUp: (() => void) | null = null;
  let lastCatTapAt = 0;
  let lastAgentMouseInputAt = 0;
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
      tailPickerOpen ||
      nativeDragActive ||
      dragInFlight ||
      shouldUseGamepadNow()
    ) {
      return null;
    }
    if (settings.clickThroughLocked && !altOverride && !altKey) return null;
    if (!Number.isFinite(clientX) || !Number.isFinite(clientY) || clientX < 0 || clientY < 0) {
      return null;
    }
    const hit =
      engine?.hitTestKeyAtClientPoint(clientX, clientY) ?? null;
    return hit && hit.vkCodes.length > 0 ? hit : null;
  };

  const computeKeySoundPan = (vk: number): number => {
    const kbLayout: KeyboardLayoutId = normalizeKeyboardLayout(settings.keyboardLayout);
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
    engine?.onKeyUp(vk);
  };

  const pressVirtualKey = (spec: KeySpec, autoReleaseMs?: number) => {
    const vk = spec.vkCodes[0];
    if (typeof vk !== 'number') return;
    releaseVirtualKey(true);
    activeVirtualKeyVk = vk;
    lastVirtualKeyDownAt = performance.now();
    agentCompanion.notifyRealUserInput();
    if (settings.typingSoundEnabled) {
      catAudio.playKeyDown(vk, computeKeySoundPan(vk));
    }
    engine?.onKeyDown(vk, false, true);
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
    if (cat3d) {
      cat3d.onCatTapAtClientPoint(clientX, clientY);
      return;
    }
    const hitTag =
      engine?.hitTestNameTagAtClientPoint(clientX, clientY) ?? false;
    if (hitTag) {
      engine?.callCatByName();
      return;
    }
    engine?.onCatTapAtClientPoint(clientX, clientY);
  };

  await listen<InputEvent>('kuro-input', (ev) => {
    const p = ev.payload;
    switch (p.kind) {
      case 'keyDown':
        agentCompanion.notifyRealUserInput();
        if (tailPickerOpen) {
          if (!p.repeat) {
            const spec = resolveKeyByVk(p.vk, settings.keyboardLayout);
            if (spec) {
              toggleTailKeyId(spec.id);
            }
          }
          break;
        }
        if (!p.repeat && settings.typingSoundEnabled) {
          catAudio.playKeyDown(p.vk, computeKeySoundPan(p.vk));
        }
        engine?.onKeyDown(p.vk, p.repeat);
        cat3d?.onKeyDown(p.vk, p.repeat);
        break;
      case 'keyUp':
        if (!tailPickerOpen && settings.typingSoundEnabled) {
          catAudio.playKeyUp(p.vk, computeKeySoundPan(p.vk));
        }
        engine?.onKeyUp(p.vk);
        cat3d?.onKeyUp(p.vk);
        break;
      case 'trackpad':
        lastPadPoints = p.points;
        engine?.onTrackpad(p.points);
        cat3d?.onTrackpad(p.points);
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
            engine?.updateDragVelocity(vx, vy);
          }
        }
        engine?.onGlobalMouseMove(p.nx, p.ny);
        cat3d?.onGlobalMouseMove(p.nx, p.ny, p.x, p.y);
        break;
      }
      case 'mouseDown':
        agentCompanion.notifyRealUserInput();
        if (
          p.button === 'left' &&
          hitTestClickableKey(lastPointerClientX, lastPointerClientY, altOverride) !== null
        ) {
          // Clicking KuroCat's own desktop keyboard triggers pure visual/audio key animation
          // without hijacking the cat's left paw onto the desk mouse or double-playing mouse click SFX.
          suppressGlobalLeftMouseUp = true;
          break;
        }
        if (settings.typingSoundEnabled) {
          catAudio.playMouseDown(p.button);
        }
        engine?.onMouseDown(p.button, p.point);
        cat3d?.onMouseDown(p.button, p.point);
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
        engine?.onMouseUp(p.button);
        cat3d?.onMouseUp(p.button);
        break;
      case 'mouseWheel':
        agentCompanion.notifyRealUserInput();
        engine?.onMouseWheel(p.delta);
        cat3d?.onMouseWheel(p.delta);
        break;
      case 'privacyTyping':
        engine?.onPrivacyTyping();
        cat3d?.onPrivacyTyping();
        break;
    }
  });

  await listen<{ stageId: number }>('kuro-handover-stage-cancelled', (ev) => {
    document.documentElement.style.removeProperty('--pet-stage-w');
  });

  await listen<number | null>('kuro-bubble-headroom-reset', (ev) => {
    const nextEpoch = typeof ev.payload === 'number' && Number.isFinite(ev.payload) ? ev.payload : undefined;
    resetBubbleHeadroomCss(nextEpoch);
    engine?.resize();
    scheduleAgentBubbleLayout();
  });

  await listen<boolean>('kuro-privacy', (ev) => {
    privacyActive = Boolean(ev.payload);
    if (privacyActive) {
      releaseVirtualKey(true);
      syncKeyboardHoverCursor(false);
    }
    engine?.setPrivacyMode(privacyActive);
    cat3d?.setPrivacyMode(privacyActive);
    agentCompanion.setPrivacyMode(privacyActive);
  });

  const cleanupTransientPetOverlays = () => {
    releaseVirtualKey(true);
    syncKeyboardHoverCursor(false);
    if (tailPickerOpen) {
      closeTailPicker();
    }
    if (menuEl && !menuEl.classList.contains('hidden')) {
      closeContextMenu();
    }
  };

  await listen<boolean>('kuro-pet-visibility', (ev) => {
    if (!Boolean(ev.payload)) {
      cleanupTransientPetOverlays();
    }
  });

  await listen<boolean>('kuro-pause-guard', (ev) => {
    if (Boolean(ev.payload)) {
      cleanupTransientPetOverlays();
    }
  });

  await listen<AgentCompanionEvent>('kuro-agent-event', (ev) => {
    agentCompanion.handleEvent(ev.payload);
  });

  await listen<PetInteractionEvent>('kuro-pet-interaction', (ev) => {
    if (!ev.payload || privacyActive) return;
    const target = cat3d ?? engine;
    if (target) {
      applyPetInteraction(target, ev.payload);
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
    if (tailPickerOpen || nativeDragActive || dragInFlight) return;
    if (settings.clickThroughLocked && !altOverride) return;
    const cx = Number(ev.payload?.clientX);
    const cy = Number(ev.payload?.clientY);
    if (!Number.isFinite(cx) || !Number.isFinite(cy)) return;
    // Wait briefly so any normal DOM mousedown/mouseup runs first; deduplicated cleanly.
    window.setTimeout(() => {
      if (tailPickerOpen || nativeDragActive || dragInFlight) return;
      if (settings.clickThroughLocked && !altOverride) return;
      if (performance.now() - lastVirtualKeyDownAt < 380) return;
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
      if (currentPeekEdge !== 'none' || (engine?.getPeekEdge() ?? 'none') !== 'none') {
        setAllPeekEdge('none');
        scheduleAgentBubbleLayout();
      }
      engine?.setDragging(true);
    } else if (!dragInFlight) {
      lastDragGlobalX = null;
      lastDragGlobalY = null;
      canvas.classList.remove('pet-dragging');
      engine?.setDragging(false);
      engine?.onMouseUp('left');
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
    const wearNow = shouldWearHeadphonesNow();
    engine?.setGameActive(gameActive || gpuEcoActive);
    cat3d?.setPaused(gameActive || gpuEcoActive);
    engine?.setHeadphones(wearNow);
    scheduleAgentBubbleLayout();
  } catch {
    // non-Tauri or older backend
  }

  try {
    tabletActive = await invoke<boolean>('get_tablet_active');
    const useTablet = shouldUseTabletNow();
    engine?.setTabletActive(useTablet);
  } catch {
    // non-Tauri or older backend
  }

  await listen<{ active?: boolean; source?: string | null }>('kuro-tablet-active', (ev) => {
    tabletActive = Boolean(ev.payload?.active);
    const useTablet = shouldUseTabletNow();
    engine?.setTabletActive(useTablet);
  });

  try {
    gamepadActive = await invoke<boolean>('get_gamepad_active');
    const useGp = shouldUseGamepadNow();
    engine?.setGamepadActive(useGp);
    const wearNow = shouldWearHeadphonesNow();
    engine?.setHeadphones(wearNow);
    scheduleAgentBubbleLayout();
  } catch {
    // non-Tauri or older backend
  }

  await listen<{
    active?: boolean;
    lx: number;
    ly: number;
    rx: number;
    ry: number;
    lt: number;
    rt: number;
    buttons: number;
  }>('kuro-gamepad', (ev) => {
    const p = ev.payload;
    if (!p) return;
    const prevActive = gamepadActive;
    gamepadActive = Boolean(p.active);
    if (gamepadActive !== prevActive) {
      const useGp = shouldUseGamepadNow();
      engine?.setGamepadActive(useGp);
      const wearNow = shouldWearHeadphonesNow();
      engine?.setHeadphones(wearNow);
    }
    if (shouldUseGamepadNow()) {
      agentCompanion.notifyRealUserInput();
      engine?.onGamepadState(p);
    }
  });

  await listen<{ active?: boolean; gameName?: string | null; needsAdmin?: boolean; gpuEco?: boolean }>('kuro-game-active', (ev) => {
    gameActive = Boolean(ev.payload?.active);
    gpuEcoActive = Boolean(ev.payload?.gpuEco) || gameActive;
    const wearNow = shouldWearHeadphonesNow();
    engine?.setGameActive(gameActive || gpuEcoActive);
    cat3d?.setPaused(gameActive || gpuEcoActive);
    engine?.setHeadphones(wearNow);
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
  let lastBackendCursorAt = 0;
  let prevInsideWindow = false;
  let prevOverCat = false;
  let prevAltOverride = false;
  let prevNearLocalGaze = false;
  await listen<WindowCursorInfo>('kuro-cursor', (ev) => {
    lastBackendCursorAt = performance.now();
    const c = ev.payload;
    const nextAltOverride = Boolean(c.altOverride);
    const altChanged = nextAltOverride !== prevAltOverride;
    altOverride = nextAltOverride;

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

    // In default 'screen' eye-gaze mode, `kuro-input` mouseMove already drives global eye gaze
    // once the cursor is outside the pet's local-gaze blend halo (dist > 0.82). Skip redundant
    // `onWindowCursor` calls & wakeRendering() while drafting/working far away from the pet (#152).
    const nearLocalGaze = Math.hypot(c.relX - 0.5, c.relY - 0.42) <= 0.9;
    const needsWindowCursor =
      settings.eyeGazeMode === 'window' ||
      c.insideWindow ||
      prevInsideWindow ||
      c.overCat ||
      prevOverCat ||
      nextAltOverride ||
      altChanged ||
      nearLocalGaze ||
      prevNearLocalGaze;
    if (cat3d) {
      // The 3D cat needs every update: head petting depends on the exact path.
      cat3d.onWindowCursor(c.relX, c.relY, Boolean(c.overCat));
    } else if (needsWindowCursor) {
      engine?.onWindowCursor(c.relX, c.relY, c.overCat);
    }

    prevInsideWindow = handledInside;
    prevOverCat = Boolean(c.overCat);
    prevAltOverride = nextAltOverride;
    prevNearLocalGaze = nearLocalGaze;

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
    if (tailPickerOpen) {
      const hit = engine?.hitTestKeyAtClientPoint(e.clientX, e.clientY) ?? null;
      engine?.setTailPickerHover(hit ? hit.id : null);
      canvas.classList.toggle('tail-key-hover', Boolean(hit));
      syncKeyboardHoverCursor(false);
      return;
    }
    syncKeyboardHoverCursor(hitTestClickableKey(e.clientX, e.clientY, e.altKey) !== null);
  };

  const handleCanvasMouseLeave = () => {
    lastPointerClientX = -1;
    lastPointerClientY = -1;
    syncKeyboardHoverCursor(false);
    if (tailPickerOpen) {
      engine?.setTailPickerHover(null);
      canvas.classList.remove('tail-key-hover');
    }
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
    const wasPeeking =
      currentPeekEdge !== 'none' || (engine?.getPeekEdge() ?? 'none') !== 'none';
    setAllPeekPreview('none');
    if (wasPeeking) {
      setAllPeekEdge('none');
      scheduleAgentBubbleLayout();
    }
    engine?.setDragging(true);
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
      engine?.setDragging(false);
      engine?.onMouseUp('left');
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
    if (tailPickerOpen) {
      const hit = engine?.hitTestKeyAtClientPoint(e.clientX, e.clientY) ?? null;
      if (hit) {
        e.preventDefault();
        e.stopPropagation();
        toggleTailKeyId(hit.id);
        return;
      }
    }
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
    if (tailPickerSaving) return;
    if (tailPickerOpen) {
      closeTailPicker();
    }
    if (settings.clickThroughLocked && !altOverride && !e.altKey) return;
    openContextMenu(e.clientX, e.clientY);
  };
  canvas.addEventListener('contextmenu', handleCanvasContextMenu);
  const handleCanvasDblClick = () => {
    if (currentPeekEdge !== 'none' || (engine?.getPeekEdge() ?? 'none') !== 'none') {
      setAllPeekEdge('none');
      scheduleAgentBubbleLayout();
      void invoke('set_peek_edge', { edge: 'none' }).catch(() => {});
    }
  };
  canvas.addEventListener('dblclick', handleCanvasDblClick);

  // Browser accelerator blocker (macOS WKWebView lacks Windows SetAreBrowserAcceleratorKeysEnabled)
  window.addEventListener(
    'keydown',
    (e) => {
      if (tailPickerOpen) return;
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
    if (tailPickerOpen) {
      // Enter and Space can be selected without activating the focused toolbar button.
      e.preventDefault();
    } else if (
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
      const curId = (settings.catBreed || 'black').trim();
      const activeCat = catList.find((c) => c.id === curId) ?? catList[0];
      const curEntry = resolveCatNameTagEntry(
        curId,
        settings.catNameTags,
        activeCat?.name,
        activeCat?.builtin !== false,
      );
      const clean = sanitizeTagName(nameTagInputEl.value);
      if (clean === curEntry.name) {
        return;
      }
      const curCollar =
        settings.collarColor === 'red' ||
        settings.collarColor === 'blue' ||
        settings.collarColor === 'pink' ||
        settings.collarColor === 'green'
          ? settings.collarColor
          : 'none';
      const patch: Partial<AppSettings> = {
        catNameTags: {
          ...(settings.catNameTags ?? {}),
          [curId]: { ...curEntry, name: clean },
        },
      };
      if (clean.length > 0 && curCollar === 'none') {
        patch.collarColor = 'red';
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
    const id = settings.catBreed || 'black';
    const cat = catList.find((c) => c.id === id);
    const entry = resolveCatNameTagEntry(id, settings.catNameTags, cat?.name, cat?.builtin !== false);
    void applySettingsPatch({
      catNameTags: { ...settings.catNameTags, [id]: { ...entry, hidden: !nameTagSwitch?.checked } },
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
      const curId = (settings.catBreed || 'black').trim();
      const activeCat = catList.find((c) => c.id === curId) ?? catList[0];
      const curEntry = resolveCatNameTagEntry(
        curId,
        settings.catNameTags,
        activeCat?.name,
        activeCat?.builtin !== false,
      );
      void applySettingsPatch({
        catNameTags: {
          ...(settings.catNameTags ?? {}),
          [curId]: { ...curEntry, name: '' },
        },
      });
    });
  }

  menuEl?.addEventListener('click', (e) => {
    const target = (e.target as HTMLElement).closest<HTMLElement>(
      '[data-action], [data-scale], [data-breed], [data-coat3d], [data-rendermode], [data-collar], [data-tagmat], [data-headphonemode], [data-tabletmode], [data-gamepadmode], [data-eyegazemode], [data-renderer], [data-kblayout], [data-kborient], [data-pointer], [data-finish], [data-tailmode], [data-fpscap], [data-lang]',
    );
    if (!target) return;

    const fpsAttr = target.dataset.fpscap;
    if (fpsAttr === '0' || fpsAttr === '30') {
      void applySettingsPatch({ fpsCap: fpsAttr === '30' ? 30 : 0 });
      return;
    }

    const langAttr = target.dataset.lang;
    if (langAttr) {
      void applySettingsPatch({ language: normalizeLanguageSetting(langAttr) });
      return;
    }

    const headphoneAttr = target.dataset.headphonemode;
    if (headphoneAttr === 'auto' || headphoneAttr === 'on' || headphoneAttr === 'off') {
      void applySettingsPatch({ headphoneMode: headphoneAttr });
      return;
    }

    const tabletAttr = target.dataset.tabletmode;
    if (tabletAttr === 'auto' || tabletAttr === 'mouse' || tabletAttr === 'tablet') {
      void applySettingsPatch({ tabletMode: tabletAttr });
      return;
    }

    const gamepadAttr = target.dataset.gamepadmode;
    if (gamepadAttr === 'auto' || gamepadAttr === 'off' || gamepadAttr === 'on') {
      void applySettingsPatch({ gamepadMode: gamepadAttr });
      return;
    }

    const eyeGazeAttr = target.dataset.eyegazemode;
    if (eyeGazeAttr === 'screen' || eyeGazeAttr === 'window') {
      void applySettingsPatch({ eyeGazeMode: eyeGazeAttr });
      return;
    }

    const rendererAttr = target.dataset.renderer;
    if (rendererAttr === '2d' || rendererAttr === '3d') {
      void applySettingsPatch({ trialRenderer: rendererAttr });
      return;
    }

    const collarAttr = target.dataset.collar;
    if (
      collarAttr === 'none' ||
      collarAttr === 'red' ||
      collarAttr === 'blue' ||
      collarAttr === 'pink' ||
      collarAttr === 'green'
    ) {
      void applySettingsPatch({ collarColor: collarAttr });
      return;
    }

    const tagMatAttr = target.dataset.tagmat;
    if (isNameTagMaterial(tagMatAttr)) {
      const curId = (settings.catBreed || 'black').trim();
      const activeCat = catList.find((c) => c.id === curId) ?? catList[0];
      const curEntry = resolveCatNameTagEntry(
        curId,
        settings.catNameTags,
        activeCat?.name,
        activeCat?.builtin !== false,
      );
      void applySettingsPatch({
        catNameTags: {
          ...(settings.catNameTags ?? {}),
          [curId]: { ...curEntry, material: tagMatAttr },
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
    if (finish === 'black' || finish === 'white') {
      void applySettingsPatch({ whiteKeyboard: finish === 'white' });
      return;
    }

    const kbLayoutAttr = target.dataset.kblayout;
    if (isKeyboardLayoutId(kbLayoutAttr)) {
      void applySettingsPatch({ keyboardLayout: kbLayoutAttr });
      closeContextMenu();
      return;
    }

    const kbOrientAttr = target.dataset.kborient;
    if (kbOrientAttr === 'cat' || kbOrientAttr === 'viewer') {
      void applySettingsPatch({ keyboardOrientation: kbOrientAttr });
      closeContextMenu();
      return;
    }

    const tailModeAttr = target.dataset.tailmode;
    if (
      tailModeAttr === 'smart' ||
      tailModeAttr === 'custom' ||
      tailModeAttr === 'edge' ||
      tailModeAttr === 'off'
    ) {
      void applySettingsPatch({ tailKeyMode: tailModeAttr });
      return;
    }

    const coatAttr = target.dataset.coat3d;
    if (coatAttr) {
      void applySettingsPatch({ trialCoat3d: coatAttr });
      closeContextMenu();
      return;
    }

    const breedAttr = target.dataset.breed;
    if (breedAttr) {
      if (nameTagDebounceTimer !== null) {
        window.clearTimeout(nameTagDebounceTimer);
        nameTagDebounceTimer = null;
      }
      nameTagComposing = false;
      void applySettingsPatch({ catBreed: breedAttr, trialCoat3d: '' });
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
      case 'toggle-idle-purr':
        void applySettingsPatch({ idlePurrEnabled: !settings.idlePurrEnabled });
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
      case 'open-tail-picker':
        void openTailPicker();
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
  // briefly show a one-click [解锁] toast so users can never feel trapped (even at 20%-36% scale).
  if (settings.clickThroughLocked) {
    showUpdateToast(formatLockedToastText(true), {
      showUnlock: true,
      autoHideMs: 5200,
      kind: 'transient',
    });
  }
}

void bootstrap();
