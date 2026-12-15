import './style.css';
import { MODEL_COATS, coat3dLabelKey, type Coat3dColors } from '../cat3d/modelCoats';
import { onDark, skinAccent, skinFur, textOn } from '../cat3d/skinColors';
import { initCustomize } from './customize';
import { syncDeskOptions } from './deskOptions';
import { isNewerVersion, latestRelease } from './updateCheck';
import { normalizeMouseHand, type MouseHand } from '../devices/mouseHand';
import { machineLabel, type RemoteAgentHost } from '../agents/remoteAgents';
import {
  MAX_REMINDERS,
  REPEAT_UNITS,
  anchorFor,
  clampName,
  defaultReminders,
  formatClock,
  isRepeatUnit,
  newReminderId,
  normalizeEvery,
  reminderLabel,
  toHhmm,
  bubbleStyle,
  type Reminder,
  type ReminderBubbleStyle,
} from '../reminders/reminders';
import { getVersion } from '@tauri-apps/api/app';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { TailKeyMode } from '../cat/tailKeyTypes';
import { DEFAULT_BUILTIN_CATS, type CatSkinConfig } from '../cat/catSkins';
import {
  NAME_TAG_KEY,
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
} from '../cat/catNameTag';
import type { KeyboardLayoutSetting } from '../devices/keyboardLayout';
import {
  applyDomTranslations,
  isMacPlatform,
  isWindowsPlatform,
  normalizeLanguageSetting,
  onLocaleLoaded,
  setActiveLocale,
  setActiveLocaleAsync,
  t,
} from '../i18n';

interface AppSettings {
  x: number | null;
  y: number | null;
  displayId?: string | null;
  windowsDisplayId?: string | null;
  scale: number;
  opacity?: number;
  alwaysOnTop: boolean;
  yieldOnFullscreen?: boolean;
  clickThroughLocked: boolean;
  showKeyBubbles: boolean;
  soundEnabled: boolean;
  reverseGlassSwipe?: boolean;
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
  remoteAgents?: RemoteAgentHost[];
  reminders?: Reminder[];
  reminderBubbleStyle?: ReminderBubbleStyle;
  reminderMeow?: boolean;
  whiteKeyboard?: boolean;
  keyboardColorAuto?: boolean;
  privacyPasswordGuard: boolean;
  accessibilityAccess?: boolean;
  tailKeyMode: TailKeyMode;
  mouseHand?: MouseHand;
  hat?: string;
  randomHatDaily?: boolean;
  collarColor?: CollarColor;
  /** K62; missing means the collar. */
  neckwear?: Neckwear;
  catNameTags?: CatNameTagMap;
  eyeGazeMode?: 'screen' | 'window';
  coat3d?: string;
  /** K35 colour tweaks per model coat id. Never edited here, but every save sends it back. */
  coat3dColors?: Record<string, Coat3dColors>;
  fpsCap?: number;
  showFps?: boolean;
  language?: string;
}

interface AdminStatus {
  supported: boolean;
  elevated: boolean;
  macInputDiag?: boolean;
}

interface PetRuntimeStatus {
  visible: boolean;
  pausedGuard: boolean;
}

interface DisplayOption {
  id: string;
  name: string;
  index: number;
  primary: boolean;
}

interface DisplaySelectorState {
  supported: boolean;
  selectedId: string | null;
  displays: DisplayOption[];
}

const MENU_TABS = ['appearance', 'customize', 'interact', 'system', 'reminders'] as const;
type MenuTabId = (typeof MENU_TABS)[number];
type InteractSectionId = 'keyboard' | 'peripherals' | 'emotions' | 'companion';

const BREED_COLLAPSED_STORAGE_KEY = 'kurocat_breed_collapsed';
const INTERACT_COLLAPSED_STORAGE_KEY = 'kurocat_interact_collapsed_v2';

const DEFAULT_INTERACT_COLLAPSED: Record<InteractSectionId, boolean> = {
  keyboard: true,
  peripherals: true,
  emotions: true,
  companion: false,
};

function loadBreedCollapsed(): boolean {
  try {
    return window.localStorage.getItem(BREED_COLLAPSED_STORAGE_KEY) === '1';
  } catch {
    return false;
  }
}

function saveBreedCollapsed(collapsed: boolean): void {
  try {
    window.localStorage.setItem(BREED_COLLAPSED_STORAGE_KEY, collapsed ? '1' : '0');
  } catch {
    // ignore storage errors
  }
}

function loadInteractCollapsed(): Record<InteractSectionId, boolean> {
  const out: Record<InteractSectionId, boolean> = { ...DEFAULT_INTERACT_COLLAPSED };
  try {
    const raw = window.localStorage.getItem(INTERACT_COLLAPSED_STORAGE_KEY);
    if (!raw) return out;
    const parsed = JSON.parse(raw) as Partial<Record<InteractSectionId, unknown>>;
    (Object.keys(out) as InteractSectionId[]).forEach((k) => {
      if (typeof parsed[k] === 'boolean') {
        out[k] = parsed[k] as boolean;
      }
    });
  } catch {
    // ignore storage errors
  }
  return out;
}

function saveInteractCollapsed(state: Record<InteractSectionId, boolean>): void {
  try {
    window.localStorage.setItem(INTERACT_COLLAPSED_STORAGE_KEY, JSON.stringify(state));
  } catch {
    // ignore storage errors
  }
}

let settings: AppSettings = {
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

let catList: CatSkinConfig[] = [...DEFAULT_BUILTIN_CATS];
let resolvedBackendLocale: string | null = null;
let sliderDragging = false;
let opacitySliderDragging = false;
let volumeSliderDragging = false;
let activeTab: MenuTabId = 'appearance';
let breedCollapsed = loadBreedCollapsed();
let interactCollapsed: Record<InteractSectionId, boolean> = loadInteractCollapsed();
let shouldScrollActiveBreed = true;
let settingsPatchSeq = 0;
let padUnavailable = false;
let adminStatus: AdminStatus = { supported: false, elevated: false, macInputDiag: false };
let petRuntimeStatus: PetRuntimeStatus = { visible: true, pausedGuard: false };
let displaySelectorState: DisplaySelectorState = {
  supported: false,
  selectedId: null,
  displays: [],
};
let pauseHotkeyStatus: 'active' | 'conflict' | 'disabled' = 'active';
let recordingPauseHotkey = false;
let nameTagComposing = false;
let nameTagDebounceTimer: number | null = null;

const menuEl = document.getElementById('context-menu') as HTMLDivElement;
const tabBodyEl = document.getElementById('menu-tab-body') as HTMLDivElement | null;
const breedCardEl = document.getElementById('breed-card') as HTMLElement | null;
const btnBreedCollapseEl = document.getElementById('btn-breed-collapse') as HTMLButtonElement | null;
const breedActivePreviewEl = document.getElementById('breed-active-preview') as HTMLSpanElement | null;
const breedPillsEl = document.getElementById('breed-pills') as HTMLDivElement;
const breedCountEl = document.getElementById('breed-count') as HTMLSpanElement | null;
const scaleSliderEl = document.getElementById('scale-slider') as HTMLInputElement;
const scaleValueEl = document.getElementById('scale-value') as HTMLButtonElement;
const opacitySliderEl = document.getElementById('opacity-slider') as HTMLInputElement | null;
const opacityValueEl = document.getElementById('opacity-value') as HTMLButtonElement | null;
const volumeSliderEl = document.getElementById('volume-slider') as HTMLInputElement | null;
const volumeValueEl = document.getElementById('volume-value') as HTMLButtonElement | null;
const btnVolumeMuteEl = document.getElementById('btn-volume-mute') as HTMLButtonElement | null;
const btnHeaderMuteEl = document.getElementById('btn-header-mute') as HTMLButtonElement | null;
const tailModeBadgeEl = document.getElementById('tail-mode-badge') as HTMLSpanElement;
const kbSummaryPillEl = document.getElementById('kb-summary-pill') as HTMLSpanElement | null;
const peripheralsSummaryPillEl = document.getElementById('peripherals-summary-pill') as HTMLSpanElement | null;
const emotionsSummaryPillEl = document.getElementById('emotions-summary-pill') as HTMLSpanElement | null;
const langSelectEl = document.getElementById('lang-select') as HTMLSelectElement | null;
const hatSelectEl = document.getElementById('hat-select') as HTMLSelectElement | null;
const petStatusBannerEl = document.getElementById('pet-status-banner') as HTMLDivElement | null;
const petStatusTextEl = document.getElementById('pet-status-text') as HTMLSpanElement | null;
const btnPetStatusRestoreEl = document.getElementById('btn-pet-status-restore') as HTMLButtonElement | null;
const displaySelectRowEl = document.getElementById('display-select-row') as HTMLDivElement | null;
const displaySelectEl = document.getElementById('display-select') as HTMLSelectElement | null;
const btnHeaderAdminEl = document.getElementById('btn-header-admin') as HTMLButtonElement | null;
const btnRestartAdminEl = document.getElementById('btn-restart-admin') as HTMLButtonElement | null;
const adminRestartLabelEl = document.getElementById('admin-restart-label') as HTMLSpanElement | null;
const swAutostartEl = document.getElementById('sw-autostart') as HTMLButtonElement | null;
const autostartAdminWrapEl = document.getElementById('autostart-admin-wrap') as HTMLDivElement | null;
const swAutostartAdminEl = document.getElementById('sw-autostart-admin') as HTMLButtonElement | null;
const btnMacInputDiagEl = document.getElementById('btn-mac-input-diag') as HTMLButtonElement | null;
const macInputDiagLabelEl = document.getElementById('mac-input-diag-label') as HTMLSpanElement | null;
const btnHeaderLockEl = document.getElementById('btn-header-lock') as HTMLButtonElement | null;
const mcpCardBodyEl = document.getElementById('mcp-card-body') as HTMLDivElement | null;
const lockKbdEl = document.getElementById('lock-kbd') as HTMLElement | null;
const emotionHotkeysKbdEl = document.getElementById('emotion-hotkeys-kbd') as HTMLElement | null;
const btnPauseHotkeyEl = document.getElementById('btn-pause-hotkey') as HTMLButtonElement | null;
const btnPauseHotkeyClearEl = document.getElementById('btn-pause-hotkey-clear') as HTMLButtonElement | null;
const pauseHotkeyHintEl = document.getElementById('pause-hotkey-hint') as HTMLDivElement | null;
const nameTagSwitch = document.querySelector<HTMLInputElement>('#nametag-enabled');
const nameTagRowEl = document.getElementById('nametag-row') as HTMLDivElement | null;
const nameTagInputEl = document.getElementById('nametag-input') as HTMLInputElement | null;
const nameTagClearBtnEl = document.getElementById('nametag-clear-btn') as HTMLButtonElement | null;
const nameTagMatRowEl = document.getElementById('nametag-mat-row') as HTMLDivElement | null;

const STANDALONE_HOTKEY_CODES = new Set([
  'F1', 'F2', 'F3', 'F4', 'F5', 'F6', 'F7', 'F8', 'F9', 'F10', 'F11', 'F12', 'Pause', 'ScrollLock',
]);

function normalizeKeyboardEventToPauseHotkey(e: KeyboardEvent): string | null {
  const code = e.code || '';
  if (
    !code ||
    code.startsWith('Control') ||
    code.startsWith('Alt') ||
    code.startsWith('Shift') ||
    code.startsWith('Meta') ||
    code === 'OSLeft' ||
    code === 'OSRight'
  ) {
    return null;
  }

  let keyPart: string | null = null;
  if (/^Key[A-Z]$/.test(code)) {
    keyPart = code.slice(3);
  } else if (/^Digit[0-9]$/.test(code)) {
    keyPart = code.slice(5);
  } else if (/^F([1-9]|1[0-2])$/.test(code)) {
    keyPart = code;
  } else if (
    code === 'Pause' ||
    code === 'ScrollLock' ||
    code === 'Insert' ||
    code === 'Delete' ||
    code === 'Home' ||
    code === 'End' ||
    code === 'PageUp' ||
    code === 'PageDown' ||
    code === 'Space' ||
    code === 'Backquote' ||
    code === 'Minus' ||
    code === 'Equal' ||
    code === 'BracketLeft' ||
    code === 'BracketRight' ||
    code === 'Semicolon' ||
    code === 'Quote' ||
    code === 'Comma' ||
    code === 'Period' ||
    code === 'Slash' ||
    code === 'Backslash'
  ) {
    keyPart = code;
  }
  if (!keyPart) return null;

  const hasCtrl = e.ctrlKey || e.metaKey;
  const hasAlt = e.altKey;
  const hasShift = e.shiftKey;
  if (!STANDALONE_HOTKEY_CODES.has(keyPart) && !hasCtrl && !hasAlt && !hasShift) {
    return null;
  }

  const parts: string[] = [];
  if (hasCtrl) parts.push('Ctrl');
  if (hasAlt) parts.push('Alt');
  if (hasShift) parts.push('Shift');
  parts.push(keyPart);
  return parts.join('+');
}

function renderPauseHotkeyUI(): void {
  const spec = (settings.pauseHotkey ?? '').trim();
  if (btnPauseHotkeyEl) {
    btnPauseHotkeyEl.classList.toggle('is-recording', recordingPauseHotkey);
    btnPauseHotkeyEl.classList.toggle('is-unset', !recordingPauseHotkey && !spec);
    btnPauseHotkeyEl.classList.toggle(
      'is-conflict',
      !recordingPauseHotkey && Boolean(spec) && pauseHotkeyStatus === 'conflict',
    );
    if (recordingPauseHotkey) {
      btnPauseHotkeyEl.textContent = t('menu.pause_hotkey_recording');
    } else if (spec) {
      btnPauseHotkeyEl.textContent = isMacPlatform()
        ? spec.replace(/Ctrl/g, '⌃').replace(/Alt/g, '⌥').replace(/Shift/g, '⇧')
        : spec;
    } else {
      btnPauseHotkeyEl.textContent = t('menu.pause_hotkey_unset');
    }
  }
  if (btnPauseHotkeyClearEl) {
    btnPauseHotkeyClearEl.classList.toggle('hidden', !spec && !recordingPauseHotkey);
    btnPauseHotkeyClearEl.setAttribute('aria-label', t('menu.pause_hotkey_clear'));
  }
  if (pauseHotkeyHintEl) {
    const showConflict = !recordingPauseHotkey && Boolean(spec) && pauseHotkeyStatus === 'conflict';
    pauseHotkeyHintEl.classList.toggle('hidden', !showConflict);
    pauseHotkeyHintEl.textContent = showConflict ? t('menu.pause_hotkey_conflict') : '';
  }
}

function switchTab(nextTab: MenuTabId): void {
  activeTab = nextTab;
  document.querySelectorAll<HTMLButtonElement>('[data-tab]').forEach((btn) => {
    const isActive = btn.dataset.tab === activeTab;
    btn.classList.toggle('active', isActive);
    btn.setAttribute('aria-selected', isActive ? 'true' : 'false');
  });
  document.querySelectorAll<HTMLElement>('[data-tab-panel]').forEach((panel) => {
    panel.classList.toggle('hidden', panel.dataset.tabPanel !== activeTab);
  });
  if (tabBodyEl) {
    tabBodyEl.scrollTop = 0;
  }
  if (nextTab === 'customize') void customize.refresh();
}

// Size the menu window to the open tab: no scrolling, and no empty space under a short tab.
let reportedMenuHeight = 0;
function reportMenuHeight(): void {
  const panel = document.querySelector<HTMLElement>('[data-tab-panel]:not(.hidden)');
  if (!tabBodyEl || !panel) return;
  const bodyStyle = getComputedStyle(tabBodyEl);
  const bodyPad = parseFloat(bodyStyle.paddingTop) + parseFloat(bodyStyle.paddingBottom);
  const height = Math.ceil(menuEl.offsetHeight - tabBodyEl.clientHeight + bodyPad + panel.offsetHeight);
  if (height === reportedMenuHeight) return;
  reportedMenuHeight = height;
  void invoke('set_context_menu_height', { height }).catch(() => {});
}
// Panels resize when a tab is shown or a card opens; the tab body when the status banner comes and goes.
const menuHeightObserver = new ResizeObserver(() => requestAnimationFrame(reportMenuHeight));
document.querySelectorAll<HTMLElement>('[data-tab-panel]').forEach((panel) => menuHeightObserver.observe(panel));
if (tabBodyEl) menuHeightObserver.observe(tabBodyEl);

function closeMenu(): void {
  customize.flush();
  void invoke('close_context_menu');
}

function updateScaleSliderVisual(scaleVal: number): void {
  const pctNum = Math.round(Math.max(20, Math.min(150, scaleVal * 100)));
  if (scaleSliderEl) {
    scaleSliderEl.value = String(pctNum);
    const fillPct = ((pctNum - 20) / (150 - 20)) * 100;
    scaleSliderEl.style.setProperty('--pct', `${fillPct.toFixed(1)}%`);
  }
  if (scaleValueEl) {
    scaleValueEl.textContent = `${pctNum}%`;
  }
}

function normalizeOpacity(opacityVal: number | undefined): number {
  if (typeof opacityVal !== 'number' || !Number.isFinite(opacityVal)) return 1;
  const normalized = opacityVal >= 10 && opacityVal <= 100 ? opacityVal / 100 : opacityVal;
  return Math.max(0.2, Math.min(1, normalized));
}

function updateOpacitySliderVisual(opacityVal: number | undefined): void {
  const pctNum = Math.round(normalizeOpacity(opacityVal) * 100);
  if (opacitySliderEl) {
    opacitySliderEl.value = String(pctNum);
    const fillPct = ((pctNum - 20) / (100 - 20)) * 100;
    opacitySliderEl.style.setProperty('--pct', `${fillPct.toFixed(1)}%`);
  }
  if (opacityValueEl) {
    opacityValueEl.textContent = `${pctNum}%`;
  }
}

function normalizeVolume(volumeVal: number | undefined): number {
  if (typeof volumeVal !== 'number' || !Number.isFinite(volumeVal)) return 1;
  const normalized = volumeVal >= 10 && volumeVal <= 100 ? volumeVal / 100 : volumeVal;
  return Math.max(0, Math.min(1, normalized));
}

function updateVolumeSliderVisual(volumeVal: number | undefined, mutedFlag: boolean | undefined): void {
  const norm = normalizeVolume(volumeVal);
  const pctNum = Math.round(norm * 100);
  const effectivelyMuted = Boolean(mutedFlag) || pctNum === 0;
  if (volumeSliderEl) {
    volumeSliderEl.value = String(pctNum);
    volumeSliderEl.style.setProperty('--pct', `${pctNum}%`);
    volumeSliderEl.classList.toggle('is-muted', effectivelyMuted);
  }
  if (volumeValueEl) {
    volumeValueEl.textContent = effectivelyMuted ? t('menu.muted_short') : `${pctNum}%`;
    volumeValueEl.classList.toggle('is-muted', effectivelyMuted);
  }
  if (btnVolumeMuteEl) {
    btnVolumeMuteEl.classList.toggle('is-muted', effectivelyMuted);
    btnVolumeMuteEl.setAttribute('aria-pressed', effectivelyMuted ? 'true' : 'false');
  }
  if (btnHeaderMuteEl) {
    btnHeaderMuteEl.classList.toggle('is-muted', effectivelyMuted);
    btnHeaderMuteEl.setAttribute('aria-pressed', effectivelyMuted ? 'true' : 'false');
  }
}

// The model's coat chosen in the menu; a missing or unknown id counts as the first one, tuxedo.
function activeModelCoat() {
  return MODEL_COATS.find((c) => c.id === settings.coat3d) ?? MODEL_COATS[0];
}

/** The cat's one name tag entry (before the pet window's startup migration: what the active cat showed). */
function activeNameTagEntry(): CatNameTagEntry {
  const activeCat = catList.find((c) => c.id === settings.catBreed) ?? catList[0];
  return resolveCatNameTagEntry(NAME_TAG_KEY, migrateNameTags(settings.catNameTags, settings.catBreed || 'black', activeCat));
}

// Custom skins (cats.json entries that are not built-in), in file order.
function customSkins(): CatSkinConfig[] {
  return catList.filter((c) => c.builtin === false);
}

// The custom skin showing: coat3d "skin" and catBreed a custom skin. A missing one draws the tuxedo.
function activeCustomSkin(): CatSkinConfig | undefined {
  return settings.coat3d === 'skin' ? customSkins().find((c) => c.id === settings.catBreed) : undefined;
}

let renamingSkinId: string | null = null;
let renameDraft = '';
let renameError = '';
let confirmDeleteSkinId: string | null = null;
let confirmDeleteTimer: number | null = null;

function renderBreedPills(): void {
  if (!breedPillsEl) return;

  const customs = customSkins();
  if (renamingSkinId && !customs.some((c) => c.id === renamingSkinId)) renamingSkinId = null;
  if (breedCountEl) {
    breedCountEl.textContent = String(MODEL_COATS.length + customs.length);
  }
  if (breedCardEl) {
    breedCardEl.classList.toggle('is-collapsed', breedCollapsed);
  }
  if (btnBreedCollapseEl) {
    btnBreedCollapseEl.setAttribute('aria-expanded', breedCollapsed ? 'false' : 'true');
  }

  const activeSkin = activeCustomSkin();
  const activeCoat = activeSkin ? null : activeModelCoat();
  if (breedActivePreviewEl) {
    breedActivePreviewEl.textContent = activeSkin ? activeSkin.name : t(coat3dLabelKey(activeCoat!.id));
    breedActivePreviewEl.classList.toggle('hidden', !breedCollapsed);
  }

  // Re-rendering while the user types in the rename field would take its focus away.
  if (document.activeElement?.id === 'skin-rename-input') return;

  breedPillsEl.innerHTML = '';

  let activeBtn: HTMLElement | null = null;
  for (const coat of MODEL_COATS) {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'breed-pill';
    btn.dataset.coat3d = coat.id;
    const label = t(coat3dLabelKey(coat.id));
    btn.title = label;

    const swatch = document.createElement('span');
    swatch.className = 'breed-swatch';
    swatch.style.background = coat.fur;
    btn.appendChild(swatch);

    const text = document.createElement('span');
    text.className = 'breed-pill-label';
    text.textContent = label;
    btn.appendChild(text);

    btn.style.setProperty('--pill-accent', coat.eye);
    const isActiveCoat = coat.id === activeCoat?.id;
    btn.classList.toggle('active', isActiveCoat);
    if (isActiveCoat) activeBtn = btn;
    breedPillsEl.appendChild(btn);
  }

  if (customs.length > 0) {
    const divider = document.createElement('div');
    divider.className = 'breed-divider';
    breedPillsEl.appendChild(divider);
  }

  for (const skin of customs) {
    if (skin.id === renamingSkinId) {
      breedPillsEl.appendChild(renderSkinRenameRow(skin));
      continue;
    }
    // A div, not a button: the pick, rename and delete buttons sit side by side inside it.
    const pill = document.createElement('div');
    pill.className = 'breed-pill skin-pill';
    pill.dataset.skin = skin.id;
    const accent = skinAccent(skin);
    pill.style.setProperty('--pill-accent', accent);
    pill.style.setProperty('--pill-text', textOn(accent));

    const pick = document.createElement('button');
    pick.type = 'button';
    pick.className = 'skin-pick';
    pick.title = skin.name;
    const swatch = document.createElement('span');
    swatch.className = 'breed-swatch';
    swatch.style.background = skinFur(skin);
    const text = document.createElement('span');
    text.className = 'breed-pill-label';
    text.textContent = skin.name;
    pick.append(swatch, text);

    const rename = document.createElement('button');
    rename.type = 'button';
    rename.className = 'skin-action';
    rename.dataset.skinRename = skin.id;
    rename.textContent = '✎';
    rename.title = t('menu.skin_rename');
    rename.setAttribute('aria-label', `${t('menu.skin_rename')} ${skin.name}`);

    const del = document.createElement('button');
    del.type = 'button';
    const confirming = confirmDeleteSkinId === skin.id;
    del.className = confirming ? 'skin-action is-confirm' : 'skin-action';
    del.dataset.skinDelete = skin.id;
    del.textContent = confirming ? t('menu.skin_delete_confirm') : '×';
    del.title = t(confirming ? 'menu.skin_delete_confirm' : 'menu.skin_delete');
    del.setAttribute('aria-label', `${del.title} ${skin.name}`);

    pill.append(pick, rename, del);
    const isActive = skin.id === activeSkin?.id;
    pill.classList.toggle('active', isActive);
    pill.classList.toggle('is-confirming', confirming);
    if (isActive) activeBtn = pill;
    breedPillsEl.appendChild(pill);
  }

  if (!breedCollapsed && shouldScrollActiveBreed && activeBtn) {
    shouldScrollActiveBreed = false;
    requestAnimationFrame(() => {
      activeBtn?.scrollIntoView({ block: 'nearest' });
    });
  }
}

// The inline rename field that stands in for a custom pill: Enter or OK saves, Escape or Cancel closes.
function renderSkinRenameRow(skin: CatSkinConfig): HTMLElement {
  const row = document.createElement('div');
  row.className = 'skin-rename';
  const input = document.createElement('input');
  input.id = 'skin-rename-input';
  input.type = 'text';
  input.maxLength = 24;
  input.value = renameDraft;
  input.setAttribute('aria-label', `${t('menu.skin_rename')} ${skin.name}`);
  input.addEventListener('input', () => {
    renameDraft = input.value;
  });
  input.addEventListener('keydown', (e) => {
    if (e.isComposing) return;
    if (e.key === 'Enter') {
      e.preventDefault();
      void submitSkinRename();
    } else if (e.key === 'Escape') {
      // Keep Escape from closing the menu window.
      e.preventDefault();
      e.stopPropagation();
      cancelSkinRename();
    }
  });
  const ok = document.createElement('button');
  ok.type = 'button';
  ok.className = 'skin-rename-btn is-primary';
  ok.dataset.skinRenameOk = skin.id;
  ok.textContent = t('menu.skin_rename_ok');
  const cancel = document.createElement('button');
  cancel.type = 'button';
  cancel.className = 'skin-rename-btn';
  cancel.dataset.skinRenameCancel = skin.id;
  cancel.textContent = t('menu.skin_cancel');
  const error = document.createElement('div');
  error.className = 'skin-rename-error';
  error.id = 'skin-rename-error';
  error.setAttribute('role', 'alert');
  error.textContent = renameError;
  input.setAttribute('aria-describedby', error.id);
  row.append(input, ok, cancel, error);
  return row;
}

function cancelSkinRename(): void {
  renamingSkinId = null;
  (document.activeElement as HTMLElement | null)?.blur();
  renderBreedPills();
}

async function submitSkinRename(): Promise<void> {
  const id = renamingSkinId;
  if (!id) return;
  const showError = (msg: string) => {
    renameError = msg;
    const errorEl = document.getElementById('skin-rename-error');
    if (errorEl) errorEl.textContent = msg;
  };
  const name = renameDraft.trim();
  if (name.length < 1 || name.length > 24) {
    showError(t('menu.skin_name_invalid'));
    return;
  }
  try {
    const saved = await invoke<CatSkinConfig>('rename_custom_skin', { id, name });
    catList = catList.map((c) => (c.id === saved.id ? saved : c));
    if (renamingSkinId === id) cancelSkinRename();
  } catch (err) {
    showError(String(err));
  }
}

function startSkinRename(id: string): void {
  renamingSkinId = id;
  renameDraft = catList.find((c) => c.id === id)?.name ?? '';
  renameError = '';
  confirmDeleteSkinId = null;
  (document.activeElement as HTMLElement | null)?.blur();
  renderBreedPills();
  const input = document.getElementById('skin-rename-input') as HTMLInputElement | null;
  input?.focus();
  input?.select();
}

// First click arms the × for 3 s ("Delete?"); a second click deletes.
function onSkinDeleteClick(id: string): void {
  if (confirmDeleteTimer !== null) {
    window.clearTimeout(confirmDeleteTimer);
    confirmDeleteTimer = null;
  }
  if (confirmDeleteSkinId === id) {
    confirmDeleteSkinId = null;
    void invoke('delete_custom_skin', { id }).catch((err) => console.error('Failed to delete skin:', err));
    return;
  }
  confirmDeleteSkinId = id;
  confirmDeleteTimer = window.setTimeout(() => {
    confirmDeleteTimer = null;
    confirmDeleteSkinId = null;
    renderBreedPills();
  }, 3000);
  renderBreedPills();
  // The render replaced the button; keep keyboard focus on it.
  breedPillsEl?.querySelector<HTMLButtonElement>(`[data-skin-delete="${CSS.escape(id)}"]`)?.focus();
}

function syncInteractCollapseUI(): void {
  // The keyboard is 65%, TKL or 108 (anything else as 65%).
  const kbLayout = settings.keyboardLayout;
  const kbLabelKey = kbLayout === 'tkl' ? 'menu.kb_tkl_short' : kbLayout === '108' ? 'menu.kb_108_short' : 'menu.kb_65_short';
  if (kbSummaryPillEl) {
    kbSummaryPillEl.textContent = t(kbLabelKey);
    kbSummaryPillEl.classList.toggle('hidden', !interactCollapsed.keyboard);
  }

  const tailMode: TailKeyMode = settings.tailKeyMode === 'off' ? 'off' : 'smart';
  if (peripheralsSummaryPillEl) {
    peripheralsSummaryPillEl.textContent = t(`menu.tail_badge_${tailMode}`);
    peripheralsSummaryPillEl.classList.toggle('hidden', !interactCollapsed.peripherals);
  }

  if (emotionsSummaryPillEl) {
    emotionsSummaryPillEl.classList.toggle('hidden', !interactCollapsed.emotions);
  }

  (Object.keys(interactCollapsed) as InteractSectionId[]).forEach((sectionId) => {
    const collapsed = interactCollapsed[sectionId];
    const card = document.querySelector<HTMLElement>(`[data-collapse-card="${sectionId}"]`);
    const btn = document.querySelector<HTMLButtonElement>(`[data-collapse-toggle="${sectionId}"]`);
    if (card) card.classList.toggle('is-collapsed', collapsed);
    if (btn) btn.setAttribute('aria-expanded', collapsed ? 'false' : 'true');
  });
}

interface TunnelStatus {
  target: string;
  state: 'connecting' | 'connected' | 'retrying' | 'failed' | 'off';
  error?: string | null;
}

let remoteStatuses: TunnelStatus[] = [];
// Mirrors remote_agents::is_valid_target (the backend drops anything else).
const REMOTE_TARGET_RE = /^(?![-@])[A-Za-z0-9._-]+(@(?!-)[A-Za-z0-9._-]+)?(:[1-9][0-9]{0,4})?$/;

function remoteHosts(): RemoteAgentHost[] {
  return Array.isArray(settings.remoteAgents) ? settings.remoteAgents : [];
}

function renderRemoteAgents(): void {
  const list = document.getElementById('remote-agents-list');
  if (!list) return;
  // Don't rebuild under the user's typing; the name input saves on change and re-renders then.
  if (list.contains(document.activeElement) && document.activeElement instanceof HTMLInputElement) return;
  const rows = remoteHosts().map((host) => {
    const status = remoteStatuses.find((s) => s.target === host.target);
    const state = host.enabled && settings.mcpEnabled ? (status?.state ?? 'connecting') : 'off';
    const li = document.createElement('li');
    li.className = 'remote-row';
    const dot = document.createElement('span');
    dot.className = 'remote-dot';
    dot.dataset.state = state;
    const main = document.createElement('div');
    main.className = 'remote-main';
    const name = document.createElement('span');
    name.className = 'remote-target';
    name.textContent = host.target;
    name.title = host.target;
    const stateEl = document.createElement('span');
    stateEl.className = 'remote-state';
    const err = (state === 'retrying' || state === 'failed') && status?.error ? ` · ${status.error}` : '';
    stateEl.textContent = `${t(`menu.remote_state_${state}`)}${err}`;
    const nameInput = document.createElement('input');
    nameInput.className = 'remote-input remote-name';
    nameInput.type = 'text';
    nameInput.maxLength = 24;
    nameInput.spellcheck = false;
    nameInput.value = host.name ?? '';
    nameInput.placeholder = machineLabel(host.target);
    nameInput.title = t('menu.remote_name_title');
    nameInput.dataset.host = host.target;
    main.append(name, stateEl, nameInput);
    const actions = document.createElement('div');
    actions.className = 'remote-actions';
    const sw = document.createElement('button');
    sw.type = 'button';
    sw.className = `remote-switch${host.enabled ? ' is-on' : ''}`;
    sw.dataset.action = 'remote-toggle';
    sw.dataset.host = host.target;
    sw.setAttribute('role', 'switch');
    sw.setAttribute('aria-checked', String(host.enabled));
    sw.setAttribute('aria-label', host.target);
    sw.innerHTML = '<span class="toggle-track" aria-hidden="true"><span class="toggle-thumb"></span></span>';
    const mk = (action: string, label: string) => {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'mcp-copy-btn';
      b.dataset.action = action;
      b.dataset.host = host.target;
      b.textContent = t(label);
      return b;
    };
    if (state === 'failed') actions.append(mk('remote-retry', 'menu.remote_retry'));
    actions.append(
      mk('remote-copy-key', 'menu.remote_copy_key'),
      mk('remote-copy-hook', 'menu.remote_copy_hook'),
      mk('remote-remove', 'menu.remote_remove'),
    );
    li.append(dot, main, sw, actions);
    // ssh says "Permission denied (publickey…)" until this app's key is on that machine.
    if (state === 'failed' && status?.error?.includes('Permission denied')) {
      const help = document.createElement('div');
      help.className = 'remote-help';
      const text = document.createElement('p');
      text.textContent = t('menu.remote_help_denied', { target: host.target });
      help.append(text, mk('remote-copy-install', 'menu.remote_copy_install'));
      li.append(help);
    }
    return li;
  });
  list.replaceChildren(...rows);
}

async function loadRemotePeers(): Promise<void> {
  const datalist = document.getElementById('remote-agent-peers');
  if (!datalist) return;
  const peers = await invoke<string[]>('remote_agents_tailscale_peers').catch(() => [] as string[]);
  datalist.replaceChildren(
    ...peers.map((p) => {
      const opt = document.createElement('option');
      opt.value = p;
      return opt;
    }),
  );
}

function addRemoteHost(): void {
  const input = document.getElementById('remote-agent-input') as HTMLInputElement | null;
  if (!input) return;
  const value = input.value.trim();
  if (!REMOTE_TARGET_RE.test(value)) {
    input.setAttribute('aria-invalid', 'true');
    input.title = t('menu.remote_invalid');
    return;
  }
  input.removeAttribute('aria-invalid');
  input.title = '';
  const hosts = remoteHosts();
  if (!hosts.some((h) => h.target.toLowerCase() === value.toLowerCase())) {
    void applySettingsPatch({ remoteAgents: [...hosts, { target: value, enabled: true }] });
  }
  input.value = '';
}

type RemoteCopyAction = 'remote-copy-key' | 'remote-copy-hook' | 'remote-copy-install';
const REMOTE_COPY_LABELS: Record<RemoteCopyAction, string> = {
  'remote-copy-key': 'menu.remote_copy_key',
  'remote-copy-hook': 'menu.remote_copy_hook',
  'remote-copy-install': 'menu.remote_copy_install',
};

async function copyRemote(action: RemoteCopyAction, host: string, btn: HTMLElement): Promise<void> {
  try {
    const text =
      action === 'remote-copy-key'
        ? await invoke<string>('remote_agents_key_line')
        : action === 'remote-copy-install'
          ? await invoke<string>('remote_agents_install_command')
          : await invoke<string>('remote_agents_hook_setup', { target: host });
    await copyText(text);
    btn.textContent = t('menu.copied_hint');
    setTimeout(() => {
      btn.textContent = t(REMOTE_COPY_LABELS[action]);
    }, 1800);
  } catch (err) {
    console.error('Failed to copy remote agent setup:', err);
  }
}

// K57 reminders: missing from the settings file means the two ready-made rows, saved on the first edit.
function reminderList(): Reminder[] {
  return Array.isArray(settings.reminders) ? settings.reminders : defaultReminders();
}

/** Every row edit: apply the change, clear the row's missed mark, save the whole list. */
function editReminder(id: string, change: (r: Reminder) => Partial<Reminder>): void {
  const next = reminderList().map((r) => (r.id === id ? { ...r, ...change(r), missed: false } : r));
  void applySettingsPatch({ reminders: next });
}

function addReminder(): void {
  const list = reminderList();
  if (list.length >= MAX_REMINDERS) return;
  const at = new Date();
  at.setHours(at.getHours() + 1, 0, 0, 0);
  const id = newReminderId();
  focusReminderId = id;
  void applySettingsPatch({
    reminders: [...list, { id, name: '', at: at.getTime(), repeat: null, enabled: true, missed: false }],
  });
}

/** Keeps a name input within NAME_MAX code points as the user types, the caret where it was. */
function clampReminderNameInput(el: EventTarget | null): void {
  if (!(el instanceof HTMLInputElement) || !el.classList.contains('reminder-name')) return;
  const clamped = clampName(el.value);
  if (clamped === el.value) return;
  const caret = Math.min(el.selectionStart ?? clamped.length, clamped.length);
  el.value = clamped;
  el.setSelectionRange(caret, caret);
}

function onReminderChange(el: HTMLInputElement | HTMLSelectElement, id: string): void {
  if (el.classList.contains('reminder-name')) {
    const name = clampName(el.value).trim();
    // A ready-made name left as shown stays '' so it keeps following the menu language.
    editReminder(id, (r) => ({ name: name === reminderLabel({ ...r, name: '' }, t) ? '' : name }));
  } else if (el.classList.contains('reminder-time')) {
    editReminder(id, (r) => ({ at: anchorFor(el.value, r.repeat !== null) ?? r.at }));
  } else if (el instanceof HTMLInputElement && el.classList.contains('reminder-every')) {
    const n = el.valueAsNumber;
    editReminder(id, (r) =>
      r.repeat && Number.isFinite(n) ? { repeat: { ...r.repeat, every: normalizeEvery(n, r.repeat.unit) } } : {},
    );
  } else if (el.classList.contains('reminder-unit') && isRepeatUnit(el.value)) {
    const unit = el.value;
    editReminder(id, (r) => (r.repeat ? { repeat: { unit, every: normalizeEvery(r.repeat.every, unit) } } : {}));
    el.blur();
  }
}

const REMINDER_REPEAT_ICON =
  '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M17 2l4 4-4 4"></path><path d="M3 11V10a4 4 0 0 1 4-4h14"></path><path d="M7 22l-4-4 4-4"></path><path d="M21 13v1a4 4 0 0 1-4 4H3"></path></svg>';
const REMINDER_TRASH_ICON =
  '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 6h18"></path><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"></path><path d="M10 11v6M14 11v6"></path><path d="M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2"></path></svg>';

function reminderRow(r: Reminder): HTMLLIElement {
  const label = reminderLabel(r, t);
  const mk = <K extends keyof HTMLElementTagNameMap>(tag: K, className: string): HTMLElementTagNameMap[K] => {
    const el = document.createElement(tag);
    el.className = className;
    el.dataset.rid = r.id;
    return el;
  };
  const li = document.createElement('li');
  li.className = `reminder-row${r.missed ? ' is-missed' : ''}${r.enabled ? '' : ' is-off'}`;
  if (r.missed) li.title = t('menu.reminder_missed');

  const name = mk('input', 'reminder-name');
  name.type = 'text';
  name.spellcheck = false;
  name.value = label;
  name.title = label;
  name.placeholder = t('menu.reminder_name_placeholder');
  name.setAttribute('aria-label', name.placeholder);
  const time = mk('input', 'reminder-time');
  if (isMacPlatform()) {
    // WebKit's time field shows no AM/PM, ignores ":" and types minutes over the hour: "14:30" became 23:00.
    time.type = 'text';
    time.classList.toggle('is-12h', clock12h);
    time.value = formatClock(r.at, clock12h);
  } else {
    time.type = 'time';
    time.value = toHhmm(r.at);
  }
  time.setAttribute('aria-label', label);
  const repeatBtn = mk('button', 'reminder-repeat-btn');
  repeatBtn.type = 'button';
  repeatBtn.dataset.action = 'reminder-repeat';
  repeatBtn.title = t('menu.reminder_repeat');
  repeatBtn.setAttribute('aria-label', repeatBtn.title);
  repeatBtn.setAttribute('aria-pressed', String(r.repeat !== null));
  repeatBtn.innerHTML = REMINDER_REPEAT_ICON;
  // Time leads, like an alarm list, so it lines up whether or not the row repeats.
  li.append(time, name);

  if (r.repeat) {
    const group = document.createElement('span');
    group.className = 'reminder-repeat-group';
    const everyLabel = document.createElement('span');
    everyLabel.className = 'reminder-every-label';
    everyLabel.textContent = t('menu.reminder_every');
    const every = mk('input', 'reminder-every');
    every.type = 'number';
    // normalizeEvery clamps to the unit's range, so its ends are the field's min and max.
    every.min = String(normalizeEvery(0, r.repeat.unit));
    every.max = String(normalizeEvery(Number.MAX_SAFE_INTEGER, r.repeat.unit));
    every.step = '1';
    every.value = String(r.repeat.every);
    every.setAttribute('aria-label', t('menu.reminder_every'));
    const unit = mk('select', 'reminder-unit');
    unit.append(
      ...REPEAT_UNITS.map((u) => {
        const opt = document.createElement('option');
        opt.value = u;
        opt.textContent = t(`menu.reminder_unit_${u}`);
        return opt;
      }),
    );
    unit.value = r.repeat.unit;
    group.append(everyLabel, every, unit);
    li.append(group);
  }

  const sw = mk('button', `reminder-switch${r.enabled ? ' is-on' : ''}`);
  sw.type = 'button';
  sw.dataset.action = 'reminder-toggle';
  sw.setAttribute('role', 'switch');
  sw.setAttribute('aria-checked', String(r.enabled));
  sw.setAttribute('aria-label', label);
  sw.title = t('menu.reminder_switch');
  sw.innerHTML = '<span class="toggle-track" aria-hidden="true"><span class="toggle-thumb"></span></span>';
  const remove = mk('button', 'reminder-remove');
  remove.type = 'button';
  remove.dataset.action = 'reminder-remove';
  remove.title = t('menu.reminder_remove');
  remove.setAttribute('aria-label', remove.title);
  remove.innerHTML = REMINDER_TRASH_ICON;
  li.append(repeatBtn, sw, remove);
  return li;
}

/** macOS: the clock shows AM/PM. Read again each time the menu opens, the setting can change. */
let clock12h = false;

async function syncClockFormat(): Promise<void> {
  if (!isMacPlatform()) return;
  const next = await invoke<boolean>('clock_uses_12h').catch(() => false);
  if (next === clock12h) return;
  clock12h = next;
  renderReminders();
}

let reminderRenderQueued = false;
let reminderRenderSkipped = false;
let focusReminderId: string | null = null;

/**
 * Rebuilds the reminder rows on the next task, once focus has moved: a save fired by leaving one field
 * must not swap out the field or button the user is moving to.
 */
function renderReminders(): void {
  const addBtn = document.getElementById('btn-reminder-add') as HTMLButtonElement | null;
  if (addBtn) addBtn.disabled = reminderList().length >= MAX_REMINDERS;
  if (reminderRenderQueued) return;
  reminderRenderQueued = true;
  setTimeout(() => {
    reminderRenderQueued = false;
    const list = document.getElementById('reminder-list');
    if (!list) return;
    // Don't rebuild under the user's typing or a press on a row (focusout and pointerup render again).
    const active = document.activeElement;
    const editing = list.contains(active) && (active instanceof HTMLInputElement || active instanceof HTMLSelectElement);
    reminderRenderSkipped = editing || list.matches(':active');
    if (reminderRenderSkipped) return;
    list.replaceChildren(...reminderList().map(reminderRow));
    if (focusReminderId) {
      const input = list.querySelector<HTMLInputElement>(`.reminder-name[data-rid="${CSS.escape(focusReminderId)}"]`);
      focusReminderId = null;
      input?.focus();
      input?.select();
    }
  }, 0);
}

/** Shows or hides the explanation panel an info button points at (aria-controls). */
function toggleInfoPanel(btn: HTMLElement): void {
  const panel = document.getElementById(btn.getAttribute('aria-controls') || '');
  if (!panel) return;
  panel.hidden = !panel.hidden;
  btn.setAttribute('aria-expanded', panel.hidden ? 'false' : 'true');
}

function setToggleSwitch(id: string, on: boolean): void {
  const el = document.getElementById(id);
  if (!el) return;
  el.classList.toggle('is-on', on);
  el.setAttribute('aria-checked', on ? 'true' : 'false');
}

function syncPetRuntimeUI(): void {
  setToggleSwitch('sw-pet-visible', petRuntimeStatus.visible && !petRuntimeStatus.pausedGuard);
  setToggleSwitch('sw-pause-guard', petRuntimeStatus.pausedGuard);

  if (petStatusBannerEl) {
    const showBanner = petRuntimeStatus.pausedGuard || !petRuntimeStatus.visible;
    petStatusBannerEl.classList.toggle('hidden', !showBanner);
    petStatusBannerEl.classList.toggle('is-paused', petRuntimeStatus.pausedGuard);
    if (petStatusTextEl) {
      const statusText = t(
        petRuntimeStatus.pausedGuard ? 'menu.pet_paused_banner' : 'menu.pet_hidden_banner',
      );
      petStatusTextEl.textContent = statusText;
      petStatusTextEl.title = statusText;
    }
    if (btnPetStatusRestoreEl) {
      btnPetStatusRestoreEl.textContent = t(
        petRuntimeStatus.pausedGuard ? 'menu.resume_pet_btn' : 'menu.show_pet_btn',
      );
    }
  }
}

function syncDisplaySelectTooltip(): void {
  if (!displaySelectEl) return;
  const selectedOpt = displaySelectEl.options[displaySelectEl.selectedIndex];
  displaySelectEl.title = selectedOpt?.textContent ?? '';
}

function syncDisplaySelectorUI(): void {
  if (!displaySelectRowEl || !displaySelectEl) return;
  const shouldShow =
    displaySelectorState.supported &&
    (displaySelectorState.displays.length > 1 || Boolean(displaySelectorState.selectedId));
  displaySelectRowEl.classList.toggle('hidden', !shouldShow);
  if (!shouldShow) {
    displaySelectEl.title = '';
    return;
  }

  const currentVal = displaySelectorState.selectedId ?? '';
  displaySelectEl.innerHTML = '';

  const freeOpt = document.createElement('option');
  freeOpt.value = '';
  freeOpt.textContent = t('menu.display_free');
  displaySelectEl.appendChild(freeOpt);

  for (const d of displaySelectorState.displays) {
    const opt = document.createElement('option');
    opt.value = d.id;
    const role = d.primary ? t('menu.display_primary') : t('menu.display_nth', { n: d.index });
    opt.textContent = d.name ? `${d.name} (${role})` : role;
    displaySelectEl.appendChild(opt);
  }

  displaySelectEl.value = currentVal;
  syncDisplaySelectTooltip();
}

function syncUI(): void {
  setActiveLocale(settings.language, resolvedBackendLocale);
  applyDomTranslations();

  if (lockKbdEl) {
    lockKbdEl.textContent = isMacPlatform() ? 'Option' : 'Alt';
  }
  const macModPrefix = isMacPlatform() ? '⌥⇧' : 'Alt+Shift+';
  if (emotionHotkeysKbdEl) {
    emotionHotkeysKbdEl.textContent = `${macModPrefix}1~6`;
  }
  document.querySelectorAll<HTMLButtonElement>('[data-emotion]').forEach((btn) => {
    const key = btn.dataset.hotkey;
    if (key) {
      btn.title = `${macModPrefix}${key}`;
    }
  });

  setToggleSwitch('sw-privacy', settings.privacyPasswordGuard !== false);
  renderRemoteAgents();
  renderReminders();
  if (activeTab === 'customize') void customize.refresh();
  const reminderStyle = bubbleStyle(settings.reminderBubbleStyle);
  document.querySelectorAll<HTMLButtonElement>('[data-reminderstyle]').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.reminderstyle === reminderStyle);
  });
  setToggleSwitch('sw-privacy-plus', Boolean(settings.accessibilityAccess));
  const privacyPlusBlock = document.getElementById('privacy-plus-block');
  if (privacyPlusBlock) privacyPlusBlock.hidden = !isMacPlatform();
  setToggleSwitch('sw-bubbles', settings.showKeyBubbles);
  setToggleSwitch('sw-show-fps', Boolean(settings.showFps));
  setToggleSwitch('sw-lock', settings.clickThroughLocked);
  setToggleSwitch('sw-sound', settings.soundEnabled);
  setToggleSwitch('sw-reverse-glass', Boolean(settings.reverseGlassSwipe));
  setToggleSwitch('sw-typing-sound', Boolean(settings.typingSoundEnabled));
  setToggleSwitch('sw-reminder-meow', settings.reminderMeow !== false);
  setToggleSwitch('sw-emotion-hotkeys', settings.expressionHotkeys !== false);
  setToggleSwitch('sw-top', settings.alwaysOnTop);
  setToggleSwitch('sw-yield-fullscreen', Boolean(settings.yieldOnFullscreen));
  setToggleSwitch('sw-autostart', settings.autostart);
  setToggleSwitch('sw-autostart-admin', Boolean(settings.autostart && settings.autostartAdmin));
  renderPauseHotkeyUI();
  if (autostartAdminWrapEl) {
    autostartAdminWrapEl.classList.toggle('hidden', !adminStatus.supported);
  }
  syncPetRuntimeUI();
  syncDisplaySelectorUI();
  setToggleSwitch('sw-mcp', settings.mcpEnabled);

  if (btnHeaderLockEl) {
    btnHeaderLockEl.classList.toggle('is-locked', settings.clickThroughLocked);
    btnHeaderLockEl.setAttribute('aria-pressed', settings.clickThroughLocked ? 'true' : 'false');
  }

  const adminText = t(adminStatus.elevated ? 'menu.admin_ready' : 'menu.admin_restart');
  const macDiagText = t('menu.mac_input_diag');
  const showHeaderShield = adminStatus.supported || Boolean(adminStatus.macInputDiag);
  if (btnHeaderAdminEl) {
    btnHeaderAdminEl.classList.toggle('hidden', !showHeaderShield);
    btnHeaderAdminEl.classList.toggle('is-elevated', adminStatus.supported && adminStatus.elevated);
    btnHeaderAdminEl.disabled = adminStatus.supported && adminStatus.elevated;
    btnHeaderAdminEl.dataset.action = adminStatus.supported ? 'restart-admin' : 'mac-input-diag';
    const headerTip = adminStatus.supported ? adminText : macDiagText;
    btnHeaderAdminEl.title = headerTip;
    btnHeaderAdminEl.setAttribute('aria-label', headerTip);
  }
  if (btnRestartAdminEl) {
    btnRestartAdminEl.classList.toggle('hidden', !adminStatus.supported);
    btnRestartAdminEl.classList.toggle('is-elevated', adminStatus.elevated);
    btnRestartAdminEl.disabled = adminStatus.elevated;
    btnRestartAdminEl.title = adminText;
  }
  if (adminRestartLabelEl) {
    adminRestartLabelEl.textContent = adminText;
  }
  if (btnMacInputDiagEl) {
    btnMacInputDiagEl.classList.toggle('hidden', !adminStatus.macInputDiag);
    btnMacInputDiagEl.dataset.action = 'mac-input-diag';
    btnMacInputDiagEl.title = macDiagText;
  }
  if (macInputDiagLabelEl) {
    macInputDiagLabelEl.textContent = macDiagText;
  }

  // Conditionally reveal the MCP body only when enabled
  if (mcpCardBodyEl) {
    mcpCardBodyEl.classList.toggle('hidden', !settings.mcpEnabled);
  }

  const mcpHint = document.getElementById('mcp-copy-hint');
  if (mcpHint && !mcpHint.classList.contains('copied')) {
    mcpHint.textContent = t('menu.copy_mcp');
  }
  const hooksHint = document.getElementById('hooks-copy-hint');
  if (hooksHint && !hooksHint.classList.contains('copied')) {
    hooksHint.textContent = t('menu.copy_hooks');
  }
  const shortcutHint = document.getElementById('shortcut-hint');
  if (shortcutHint && !shortcutHint.classList.contains('copied')) {
    shortcutHint.textContent = t('menu.desktop_shortcut_short');
  }

  if (!sliderDragging) {
    updateScaleSliderVisual(settings.scale);
  }
  if (!opacitySliderDragging) {
    updateOpacitySliderVisual(settings.opacity);
  }
  if (!volumeSliderDragging) {
    updateVolumeSliderVisual(settings.soundVolume, settings.soundMuted);
  }

  syncDeskOptions(settings, isMacPlatform(), padUnavailable);

  const fpsCap = settings.fpsCap === 30 || settings.fpsCap === 0 ? String(settings.fpsCap) : '60';
  document.querySelectorAll<HTMLButtonElement>('[data-fpscap]').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.fpscap === fpsCap);
  });

  const langSetting = normalizeLanguageSetting(settings.language);
  if (langSelectEl) {
    langSelectEl.value = langSetting;
  }

  const tailMode: TailKeyMode = settings.tailKeyMode === 'off' ? 'off' : 'smart';
  document.querySelectorAll<HTMLButtonElement>('[data-tailmode]').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.tailmode === tailMode);
  });
  if (tailModeBadgeEl) {
    tailModeBadgeEl.textContent = t(`menu.tail_badge_${tailMode}`);
  }

  syncInteractCollapseUI();

  renderBreedPills();

  const collarColor = normalizeCollarColor(settings.collarColor);
  document.querySelectorAll<HTMLButtonElement>('[data-collar]').forEach((btn) => {
    const isActive = btn.dataset.collar === collarColor;
    btn.classList.toggle('active', isActive);
    btn.setAttribute('aria-checked', isActive ? 'true' : 'false');
  });
  if (hatSelectEl) hatSelectEl.value = settings.hat ?? 'none';
  setToggleSwitch('sw-random-hat', settings.randomHatDaily === true);
  // K62: the scarf has no name tag, so the tag rows hide while it is chosen.
  const scarf = normalizeNeckwear(settings.neckwear) === 'scarf';
  document.querySelectorAll<HTMLButtonElement>('[data-neckwear]').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.neckwear === (scarf ? 'scarf' : 'collar'));
  });

  const activeTagEntry = activeNameTagEntry();

  document.getElementById('style-card')?.classList.remove('hidden');
  const collarRowEl = document.getElementById('collar-row');
  if (collarRowEl) {
    collarRowEl.classList.remove('hidden');
  }
  if (nameTagSwitch) nameTagSwitch.checked = !activeTagEntry.hidden;
  if (nameTagInputEl?.parentElement) nameTagInputEl.parentElement.hidden = !!activeTagEntry.hidden;
  if (nameTagRowEl) {
    nameTagRowEl.classList.toggle('hidden', scarf);
  }
  if (
    nameTagInputEl &&
    !nameTagComposing &&
    document.activeElement !== nameTagInputEl
  ) {
    nameTagInputEl.value = activeTagEntry.name;
  }
  if (nameTagClearBtnEl) {
    const displayedVal = nameTagInputEl ? nameTagInputEl.value.trim() : activeTagEntry.name;
    nameTagClearBtnEl.classList.toggle('hidden', displayedVal.length === 0);
  }
  if (nameTagMatRowEl) {
    nameTagMatRowEl.classList.toggle(
      'hidden',
      !!activeTagEntry.hidden || activeTagEntry.name.length === 0 || collarColor === 'none' || scarf,
    );
  }
  document.querySelectorAll<HTMLButtonElement>('[data-tagmat]').forEach((btn) => {
    const isActive = btn.dataset.tagmat === activeTagEntry.material;
    btn.classList.toggle('active', isActive);
    btn.setAttribute('aria-checked', isActive ? 'true' : 'false');
  });

  const mouseHand = normalizeMouseHand(settings.mouseHand);
  document.querySelectorAll<HTMLButtonElement>('[data-mousehand]').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.mousehand === mouseHand);
  });

  const eyeGazeMode: 'screen' | 'window' = settings.eyeGazeMode === 'window' ? 'window' : 'screen';
  document.querySelectorAll<HTMLButtonElement>('[data-eyegazemode]').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.eyegazemode === eyeGazeMode);
  });
  document.getElementById('eye-gaze-row')?.classList.remove('hidden');
  document.getElementById('eye-gaze-divider')?.classList.remove('hidden');

  const headerEl = document.getElementById('menu-header');
  const headerSkin = activeCustomSkin();
  const headerCoat = activeModelCoat();
  if (headerEl) {
    headerEl.textContent = `🐱 CatTyping ${headerSkin ? headerSkin.name : t(coat3dLabelKey(headerCoat.id))}`;
    headerEl.style.color = headerSkin ? onDark(skinAccent(headerSkin)) : headerCoat.eye;
  }
}

// Saves run one after another: `update_settings` sends every setting, so one that overtook an edit of the cat would
// put the old look back.
let lastSave: Promise<unknown> = Promise.resolve();
function inOrder<T>(save: () => Promise<T>): Promise<T> {
  const done = lastSave.then(save);
  lastSave = done.catch(() => {});
  return done;
}

const customize = initCustomize<AppSettings>(
  document.querySelector<HTMLElement>('[data-tab-panel="customize"]')!,
  inOrder,
  (updated) => {
    settingsPatchSeq++;
    settings = updated;
    syncUI();
  },
);

async function applySettingsPatch(patch: Partial<AppSettings>): Promise<void> {
  const seq = ++settingsPatchSeq;
  settings = { ...settings, ...patch };
  syncUI();
  try {
    const updated = await inOrder(() => {
      // An edit of the cat that finished while this waited has replaced the settings.
      settings = { ...settings, ...patch };
      return invoke<AppSettings>('update_settings', { patch: settings });
    });
    if (seq !== settingsPatchSeq) return;
    settings = updated;
    syncUI();
  } catch (err) {
    console.error('Failed to update settings:', err);
  }
}

let autostartBusy = false;

async function applyAutostartMode(nextAutostart: boolean, nextAdmin: boolean): Promise<void> {
  if (autostartBusy) return;
  autostartBusy = true;
  if (swAutostartEl) swAutostartEl.disabled = true;
  if (swAutostartAdminEl) swAutostartAdminEl.disabled = true;
  try {
    const updated = await invoke<AppSettings>('set_autostart_mode', {
      autostart: nextAutostart,
      autostartAdmin: nextAutostart && nextAdmin,
    });
    settings = { ...settings, ...updated };
    syncUI();
  } catch (err) {
    // UAC cancelled or OS denied: refresh UI from honest backend state
    console.warn('Autostart mode change aborted:', err);
    syncUI();
  } finally {
    autostartBusy = false;
    if (swAutostartEl) swAutostartEl.disabled = false;
    if (swAutostartAdminEl) swAutostartAdminEl.disabled = false;
  }
}

async function copyText(text: string): Promise<void> {
  if (navigator.clipboard && navigator.clipboard.writeText) {
    await navigator.clipboard.writeText(text);
    return;
  }
  const ta = document.createElement('textarea');
  ta.value = text;
  ta.style.position = 'fixed';
  ta.style.opacity = '0';
  document.body.appendChild(ta);
  ta.select();
  document.execCommand('copy');
  document.body.removeChild(ta);
}

async function copyMcpConfig(): Promise<void> {
  const hint = document.getElementById('mcp-copy-hint');
  try {
    const jsonText = await invoke<string>('get_mcp_config');
    await copyText(jsonText);
    if (hint) {
      hint.textContent = t('menu.copied_hint');
      hint.classList.add('copied');
      setTimeout(() => {
        hint.textContent = t('menu.copy_mcp');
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
    await copyText(jsonText);
    if (hint) {
      hint.textContent = t('menu.copied_hint');
      hint.classList.add('copied');
      setTimeout(() => {
        hint.textContent = t('menu.copy_hooks');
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
        hint.textContent = t('menu.desktop_shortcut_short');
        hint.classList.remove('copied');
      }, 1800);
    }
  } catch (err) {
    console.error('Failed to create shortcut:', err);
    if (hint) {
      hint.textContent = '✕';
      setTimeout(() => {
        hint.textContent = t('menu.desktop_shortcut_short');
      }, 1800);
    }
  }
}

/** K66: the footer's "New version" link and Update button, shown while a newer release is out. */
async function syncUpdateButton(): Promise<void> {
  const [current, latest] = await Promise.all([getVersion(), latestRelease()]);
  document.getElementById('update-version')!.textContent = latest;
  document.getElementById('footer-update')!.classList.toggle('hidden', !isNewerVersion(latest, current));
}

/** On success the app restarts, so only a failure comes back here; the release link is still there for it. */
async function installUpdate(): Promise<void> {
  const btn = document.getElementById('btn-update') as HTMLButtonElement;
  const show = (key: string): void => {
    btn.dataset.i18n = key; // kept through a language change
    btn.textContent = t(key);
  };
  btn.disabled = true;
  show('menu.update_installing');
  try {
    await invoke('install_update');
  } catch (err) {
    console.error('Failed to install the update:', err);
    btn.disabled = false;
    show('menu.update_failed');
  }
}

async function bootstrap(): Promise<void> {
  if (!isWindowsPlatform()) {
    const shortcutBtn = document.getElementById('btn-desktop-shortcut');
    if (shortcutBtn) shortcutBtn.classList.add('hidden');
    const actionRow = document.getElementById('sys-action-row');
    if (actionRow) actionRow.classList.add('single-action');
  }
  void getVersion().then((v) => {
    const el = document.getElementById('about-version');
    if (el) el.textContent = v;
  }).catch(() => {});
  void syncUpdateButton().catch(() => {});
  void syncClockFormat();

  let resolveInitReady!: () => void;
  const initReadyPromise = new Promise<void>((resolve) => {
    resolveInitReady = resolve;
  });

  document.getElementById('btn-open-customize')?.addEventListener('click', () => switchTab('customize'));

  // Register menu click delegation immediately so fast clicks right after side-menu
  // recreation (post 25s idle destroy) are queued behind initial IPC load rather than dropped.
  menuEl.addEventListener('click', (e) => {
    const tabBtn = (e.target as HTMLElement).closest<HTMLButtonElement>('[data-tab]');
    if (tabBtn) {
      const next = MENU_TABS.find((id) => id === tabBtn.dataset.tab);
      if (next) switchTab(next);
      return;
    }

    const collapseBtn = (e.target as HTMLElement).closest<HTMLButtonElement>('[data-collapse-toggle]');
    if (collapseBtn) {
      const section = collapseBtn.dataset.collapseToggle as InteractSectionId | undefined;
      if (section && section in interactCollapsed) {
        interactCollapsed[section] = !interactCollapsed[section];
        saveInteractCollapsed(interactCollapsed);
        syncInteractCollapseUI();
      }
      return;
    }

    const target = (e.target as HTMLElement).closest<HTMLElement>(
      '[data-skin-rename], [data-skin-delete], [data-skin-rename-ok], [data-skin-rename-cancel], [data-skin], [data-action], [data-emotion], [data-coat3d], [data-collar], [data-neckwear], [data-tagmat], [data-mousehand], [data-eyegazemode], [data-kblayout], [data-pointer], [data-finish], [data-tailmode], [data-fpscap], [data-reminderstyle]',
    );
    if (!target) return;

    void initReadyPromise.then(() => {
      const ds = target.dataset;
      if (ds.skinRename) return startSkinRename(ds.skinRename);
      if (ds.skinDelete) return onSkinDeleteClick(ds.skinDelete);
      if (ds.skinRenameOk) return void submitSkinRename();
      if (ds.skinRenameCancel) return cancelSkinRename();
      if (ds.skin) {
        void applySettingsPatch({ catBreed: ds.skin, coat3d: 'skin' });
        return;
      }

      const emotionAttr = target.dataset.emotion;
      if (emotionAttr) {
        target.classList.add('is-fired');
        window.setTimeout(() => target.classList.remove('is-fired'), 180);
        void invoke('trigger_pet_emotion', { emotion: emotionAttr }).catch(() => {});
        return;
      }

      const fpsAttr = target.dataset.fpscap;
      if (fpsAttr === '0' || fpsAttr === '30' || fpsAttr === '60') {
        void applySettingsPatch({ fpsCap: Number(fpsAttr) });
        return;
      }

      const mouseHandAttr = target.dataset.mousehand;
      if (mouseHandAttr !== undefined) {
        void applySettingsPatch({ mouseHand: normalizeMouseHand(mouseHandAttr) });
        return;
      }

      const eyeGazeAttr = target.dataset.eyegazemode;
      if (eyeGazeAttr === 'screen' || eyeGazeAttr === 'window') {
        void applySettingsPatch({ eyeGazeMode: eyeGazeAttr });
        return;
      }

      const collarAttr = target.dataset.collar;
      if (collarAttr === 'none' || normalizeCollarColor(collarAttr) !== 'none') {
        void applySettingsPatch({ collarColor: normalizeCollarColor(collarAttr) });
        return;
      }

      const neckwearAttr = target.dataset.neckwear;
      if (neckwearAttr === 'collar' || neckwearAttr === 'scarf') {
        void applySettingsPatch({ neckwear: neckwearAttr });
        return;
      }

      const tagMatAttr = target.dataset.tagmat;
      if (isNameTagMaterial(tagMatAttr)) {
        void applySettingsPatch({
          catNameTags: {
            ...(settings.catNameTags ?? {}),
            [NAME_TAG_KEY]: { ...activeNameTagEntry(), material: tagMatAttr },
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
      if (kbLayoutAttr === '65' || kbLayoutAttr === 'tkl' || kbLayoutAttr === '108') {
        void applySettingsPatch({ keyboardLayout: kbLayoutAttr });
        return;
      }

      const tailModeAttr = target.dataset.tailmode;
      if (tailModeAttr === 'smart' || tailModeAttr === 'off') {
        void applySettingsPatch({ tailKeyMode: tailModeAttr });
        return;
      }

      const reminderStyleAttr = target.dataset.reminderstyle;
      if (reminderStyleAttr !== undefined) {
        void applySettingsPatch({ reminderBubbleStyle: bubbleStyle(reminderStyleAttr) });
        return;
      }

      const coatAttr = target.dataset.coat3d;
      if (coatAttr !== undefined) {
        void applySettingsPatch({ coat3d: coatAttr });
        return;
      }

      switch (target.dataset.action) {
        case 'toggle-privacy':
          void applySettingsPatch({ privacyPasswordGuard: !(settings.privacyPasswordGuard !== false) });
          break;
        case 'toggle-privacy-plus':
          void applySettingsPatch({ accessibilityAccess: !settings.accessibilityAccess });
          break;
        case 'info-privacy-plus':
        case 'info-remote-agents':
          toggleInfoPanel(target);
          break;
        case 'remote-add':
          addRemoteHost();
          break;
        case 'remote-toggle':
        case 'remote-remove': {
          const host = target.dataset.host;
          const hosts = remoteHosts();
          const next =
            target.dataset.action === 'remote-remove'
              ? hosts.filter((h) => h.target !== host)
              : hosts.map((h) => (h.target === host ? { ...h, enabled: !h.enabled } : h));
          void applySettingsPatch({ remoteAgents: next });
          break;
        }
        case 'reminder-add':
          addReminder();
          break;
        case 'reminder-repeat':
          if (ds.rid) {
            editReminder(ds.rid, (r) => {
              const repeatOn = r.repeat === null;
              return {
                repeat: repeatOn ? { every: 1, unit: 'day' } : null,
                at: anchorFor(toHhmm(r.at), repeatOn) ?? r.at,
              };
            });
          }
          break;
        case 'reminder-toggle':
          if (ds.rid) {
            // A one-time reminder switched back on after its time moves to the next time the clock reads it.
            editReminder(ds.rid, (r) => ({
              enabled: !r.enabled,
              at: !r.enabled && r.repeat === null && r.at <= Date.now() ? (anchorFor(toHhmm(r.at), false) ?? r.at) : r.at,
            }));
          }
          break;
        case 'reminder-remove':
          void applySettingsPatch({ reminders: reminderList().filter((r) => r.id !== ds.rid) });
          break;
        case 'remote-retry':
          if (target.dataset.host) void invoke('remote_agents_retry', { target: target.dataset.host });
          break;
        case 'remote-copy-key':
        case 'remote-copy-hook':
        case 'remote-copy-install':
          if (target.dataset.host) {
            void copyRemote(target.dataset.action as RemoteCopyAction, target.dataset.host, target);
          }
          break;
        case 'toggle-bubbles':
          void applySettingsPatch({ showKeyBubbles: !settings.showKeyBubbles });
          break;
        case 'toggle-show-fps':
          void applySettingsPatch({ showFps: !settings.showFps });
          break;
        case 'toggle-lock':
          void applySettingsPatch({ clickThroughLocked: !settings.clickThroughLocked });
          closeMenu();
          break;
        case 'toggle-sound':
          void applySettingsPatch({ soundEnabled: !settings.soundEnabled });
          break;
        case 'toggle-reverse-glass':
          void applySettingsPatch({ reverseGlassSwipe: !settings.reverseGlassSwipe });
          break;
        case 'toggle-typing-sound':
          void applySettingsPatch({ typingSoundEnabled: !settings.typingSoundEnabled });
          break;
        case 'toggle-random-hat':
          void applySettingsPatch({ randomHatDaily: !settings.randomHatDaily });
          break;
        case 'toggle-reminder-meow':
          void applySettingsPatch({ reminderMeow: settings.reminderMeow === false });
          break;
        case 'toggle-mute': {
          const curVol = normalizeVolume(settings.soundVolume);
          const currentlyMuted = Boolean(settings.soundMuted) || curVol <= 0.001;
          if (currentlyMuted) {
            const nextVol = curVol <= 0.001 ? 0.5 : curVol;
            void invoke('preview_sound_volume', { volume: nextVol, muted: false }).catch(() => {});
            void applySettingsPatch({ soundMuted: false, soundVolume: nextVol });
          } else {
            void invoke('preview_sound_volume', { volume: curVol, muted: true }).catch(() => {});
            void applySettingsPatch({ soundMuted: true });
          }
          break;
        }
        case 'toggle-expression-hotkeys':
          void applySettingsPatch({ expressionHotkeys: !(settings.expressionHotkeys !== false) });
          break;
        case 'toggle-top':
          void applySettingsPatch({ alwaysOnTop: !settings.alwaysOnTop });
          break;
        case 'restore-pet-status':
          void invoke<PetRuntimeStatus>('set_pet_visible_from_menu', { visible: true })
            .then((next) => {
              petRuntimeStatus = next;
              syncPetRuntimeUI();
            })
            .catch(() => {});
          break;
        case 'toggle-pet-visible': {
          const currentlyVisible = petRuntimeStatus.visible && !petRuntimeStatus.pausedGuard;
          void invoke<PetRuntimeStatus>('set_pet_visible_from_menu', {
            visible: !currentlyVisible,
          })
            .then((next) => {
              petRuntimeStatus = next;
              syncPetRuntimeUI();
            })
            .catch(() => {});
          break;
        }
        case 'toggle-pause-guard':
          void invoke<PetRuntimeStatus>('toggle_pause_guard_from_menu')
            .then((next) => {
              petRuntimeStatus = next;
              syncPetRuntimeUI();
            })
            .catch(() => {});
          break;
        case 'toggle-yield-fullscreen':
          void applySettingsPatch({ yieldOnFullscreen: !settings.yieldOnFullscreen });
          break;
        case 'toggle-autostart':
          void applyAutostartMode(!settings.autostart, false);
          break;
        case 'toggle-autostart-admin':
          if (adminStatus.supported) {
            void applyAutostartMode(true, !(settings.autostart && settings.autostartAdmin));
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
            closeMenu();
            void invoke('restart_as_admin').catch(() => {});
          }
          break;
        case 'mac-input-diag':
          if (adminStatus.macInputDiag) {
            closeMenu();
            void invoke('diagnose_macos_input').catch(() => {});
          }
          break;
        case 'desktop-shortcut':
          void createDesktopShortcut();
          break;
        case 'reset-pos':
          void invoke('reset_position');
          closeMenu();
          break;
        case 'open-licenses':
          closeMenu();
          void invoke('open_licenses').catch((err) => console.error('Failed to open the licenses:', err));
          break;
        case 'open-release':
          closeMenu();
          void invoke('open_latest_release').catch((err) => console.error('Failed to open the release:', err));
          break;
        case 'install-update':
          void installUpdate();
          break;
        case 'quit':
          void invoke('quit_app');
          break;
      }
    });
  });

  if (hatSelectEl) {
    hatSelectEl.addEventListener('change', () => {
      void initReadyPromise.then(() => {
        void applySettingsPatch({ hat: hatSelectEl.value });
      });
    });
  }

  if (langSelectEl) {
    langSelectEl.addEventListener('change', () => {
      void initReadyPromise.then(() => {
        void applySettingsPatch({ language: normalizeLanguageSetting(langSelectEl.value) });
      });
    });
  }

  if (displaySelectEl) {
    displaySelectEl.addEventListener('change', () => {
      syncDisplaySelectTooltip();
      const nextId = displaySelectEl.value || null;
      void initReadyPromise.then(() =>
        invoke<DisplaySelectorState>('select_display_from_menu', { displayId: nextId })
          .then((next) => {
            displaySelectorState = next;
            syncDisplaySelectorUI();
          })
          .catch(() => {}),
      );
    });
  }

  const commitNameTagInput = (immediate: boolean) => {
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
      const curEntry = activeNameTagEntry();
      const clean = sanitizeTagName(nameTagInputEl.value);
      if (clean === curEntry.name) {
        return;
      }
      const curCollar = normalizeCollarColor(settings.collarColor);
      const nextTags: CatNameTagMap = {
        ...(settings.catNameTags ?? {}),
        [NAME_TAG_KEY]: { ...curEntry, name: clean },
      };
      const patch: Partial<AppSettings> = { catNameTags: nextTags };
      if (clean.length > 0 && curCollar === 'none') {
        patch.collarColor = 'red';
      }
      void initReadyPromise.then(() => applySettingsPatch(patch));
    };
    if (immediate) {
      flush();
    } else {
      nameTagDebounceTimer = window.setTimeout(flush, 150);
    }
  };

  nameTagSwitch?.addEventListener('change', () => {
    const hidden = !nameTagSwitch.checked;
    void initReadyPromise.then(() => {
      return applySettingsPatch({
        catNameTags: { ...settings.catNameTags, [NAME_TAG_KEY]: { ...activeNameTagEntry(), hidden } },
      });
    });
  });

  if (nameTagInputEl) {
    nameTagInputEl.addEventListener('compositionstart', () => {
      nameTagComposing = true;
    });
    nameTagInputEl.addEventListener('compositionend', () => {
      nameTagComposing = false;
      commitNameTagInput(true);
    });
    nameTagInputEl.addEventListener('input', () => {
      if (nameTagComposing) {
        if (nameTagClearBtnEl) {
          nameTagClearBtnEl.classList.toggle('hidden', nameTagInputEl.value.trim().length === 0);
        }
        return;
      }
      commitNameTagInput(false);
    });
    nameTagInputEl.addEventListener('blur', () => {
      if (nameTagComposing) return;
      const clean = sanitizeTagName(nameTagInputEl.value);
      nameTagInputEl.value = clean;
      commitNameTagInput(true);
    });
    nameTagInputEl.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && !e.isComposing && !nameTagComposing) {
        e.preventDefault();
        const clean = sanitizeTagName(nameTagInputEl.value);
        nameTagInputEl.value = clean;
        commitNameTagInput(true);
        nameTagInputEl.blur();
      } else if (e.key === 'Escape') {
        e.stopPropagation();
        if (!e.isComposing && !nameTagComposing) {
          nameTagInputEl.blur();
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
      void initReadyPromise.then(() =>
        applySettingsPatch({
          catNameTags: {
            ...(settings.catNameTags ?? {}),
            [NAME_TAG_KEY]: { ...curEntry, name: '' },
          },
        }),
      );
    });
  }

  let inTauri = true;
  try {
    const [
      loadedSettings,
      loadedCats,
      resolvedLoc,
      loadedAdmin,
      loadedRuntime,
      loadedDisplays,
    ] = await Promise.all([
      invoke<AppSettings>('get_settings'),
      invoke<CatSkinConfig[]>('get_cats'),
      invoke<string>('get_resolved_locale').catch(() => ''),
      invoke<AdminStatus>('get_admin_status').catch(() => ({ supported: false, elevated: false })),
      invoke<PetRuntimeStatus>('get_pet_runtime_status').catch(() => ({
        visible: true,
        pausedGuard: false,
      })),
      invoke<DisplaySelectorState>('get_display_selector_state').catch(() => ({
        supported: false,
        selectedId: null,
        displays: [],
      })),
    ]);
    settings = loadedSettings;
    adminStatus = loadedAdmin;
    petRuntimeStatus = loadedRuntime;
    displaySelectorState = loadedDisplays;
    if (Array.isArray(loadedCats) && loadedCats.length > 0) {
      catList = loadedCats;
    }
    if (resolvedLoc) {
      resolvedBackendLocale = resolvedLoc;
    }
  } catch (err) {
    inTauri = false;
    console.warn('Running menu outside Tauri IPC:', err);
    // Allow static browser layout verification via ?lang=en-US&tab=system&tail=off
    const params = new URLSearchParams(window.location.search);
    const qLang = params.get('lang');
    if (qLang) {
      settings.language = qLang;
      setActiveLocale(settings.language, resolvedBackendLocale);
    }
    if (params.get('mcp') === '0') settings.mcpEnabled = false;
    const qTail = params.get('tail');
    if (qTail === 'smart' || qTail === 'off') {
      settings.tailKeyMode = qTail;
    }
    const qBreed = params.get('breed');
    if (qBreed) settings.catBreed = qBreed;
    const qCollar = params.get('collar');
    if (qCollar === 'none' || normalizeCollarColor(qCollar) !== 'none') {
      settings.collarColor = normalizeCollarColor(qCollar);
    }
    const qNameTag = params.get('nametag');
    const qTagMat = params.get('tagmat');
    if (qNameTag !== null || isNameTagMaterial(qTagMat)) {
      const baseEntry = activeNameTagEntry();
      const nextName = qNameTag !== null ? sanitizeTagName(qNameTag) : baseEntry.name;
      const nextMat = isNameTagMaterial(qTagMat) ? qTagMat : baseEntry.material;
      settings.catNameTags = {
        ...(settings.catNameTags ?? {}),
        [NAME_TAG_KEY]: { name: nextName, material: nextMat },
      };
      if (nextName && settings.collarColor === 'none') {
        settings.collarColor = 'red';
      }
    }
    activeTab = MENU_TABS.find((id) => id === params.get('tab')) ?? activeTab;
    if (params.get('muted') === '1') settings.soundMuted = true;
    const qVol = params.get('vol');
    if (qVol !== null && Number.isFinite(Number(qVol))) {
      settings.soundVolume = normalizeVolume(Number(qVol));
    }
    if (params.get('collapsed') === '1') breedCollapsed = true;
    if (params.get('admin') === '1') adminStatus = { supported: true, elevated: false };
    // Populate all built-in characters (+ optional ?custom=N for multi-skin layout verification outside Tauri)
    catList = [
      ...DEFAULT_BUILTIN_CATS.slice(0, 2),
      { ...DEFAULT_BUILTIN_CATS[0], id: 'orange-tabby', name: 'Orange Tabby', emoji: '🍊', furColor: '#e89844', accentColor: '#ff9f43', builtin: true },
      { ...DEFAULT_BUILTIN_CATS[0], id: 'calico', name: 'Calico', emoji: '🌸', furColor: '#fbf7f0', accentColor: '#ff7eb3', builtin: true },
      { ...DEFAULT_BUILTIN_CATS[0], id: 'tuxedo', name: 'Tuxedo', emoji: '🐄', furColor: '#1a1b1f', accentColor: '#d0d7de', builtin: true },
      { ...DEFAULT_BUILTIN_CATS[0], id: 'siamese', name: 'Siamese', emoji: '☕', furColor: '#eee5d8', accentColor: '#c9a679', builtin: true },
    ];
    const customN = Math.max(0, Math.min(24, Number(params.get('custom') || '0') || 0));
    for (let i = 1; i <= customN; i++) {
      catList.push({
        ...DEFAULT_BUILTIN_CATS[0],
        id: `custom-pet-${i}`,
        name: `Custom pet ${i}`,
        emoji: i % 2 === 0 ? '🦊' : '🐯',
        furColor: i % 3 === 0 ? '#7ec8e3' : i % 3 === 1 ? '#f4a261' : '#e76f51',
        accentColor: '#c8f538',
        builtin: false,
      });
    }
  }
  await setActiveLocaleAsync(settings.language, resolvedBackendLocale);
  onLocaleLoaded(() => {
    syncUI();
  });
  syncUI();
  switchTab(activeTab);
  resolveInitReady();

  if (btnBreedCollapseEl) {
    btnBreedCollapseEl.addEventListener('click', (e) => {
      e.stopPropagation();
      breedCollapsed = !breedCollapsed;
      saveBreedCollapsed(breedCollapsed);
      if (!breedCollapsed) {
        shouldScrollActiveBreed = true;
      }
      renderBreedPills();
    });
  }

  if (inTauri) {
    const hkStatus = await invoke<string>('get_pause_hotkey_status').catch(() => 'active');
    if (hkStatus === 'conflict' || hkStatus === 'disabled' || hkStatus === 'active') {
      pauseHotkeyStatus = hkStatus;
    }
    syncUI();
    if (isMacPlatform()) {
      await listen<boolean>('kuro-trackpad-unavailable', (ev) => {
        padUnavailable = ev.payload;
        syncUI();
      });
      padUnavailable = await invoke<boolean>('trackpad_unavailable').catch(() => false);
      syncUI();
    }
  }

  document.getElementById('btn-close-menu')?.addEventListener('click', () => closeMenu());

  if (btnPauseHotkeyEl) {
    btnPauseHotkeyEl.addEventListener('click', (e) => {
      e.stopPropagation();
      recordingPauseHotkey = !recordingPauseHotkey;
      renderPauseHotkeyUI();
    });
  }

  if (btnPauseHotkeyClearEl) {
    btnPauseHotkeyClearEl.addEventListener('click', (e) => {
      e.stopPropagation();
      recordingPauseHotkey = false;
      pauseHotkeyStatus = 'disabled';
      void applySettingsPatch({ pauseHotkey: '' });
      renderPauseHotkeyUI();
    });
  }

  window.addEventListener('blur', () => {
    customize.flush();
    if (recordingPauseHotkey) {
      recordingPauseHotkey = false;
      renderPauseHotkeyUI();
    }
  });

  window.addEventListener('click', (e) => {
    if (
      recordingPauseHotkey &&
      e.target instanceof Node &&
      !btnPauseHotkeyEl?.contains(e.target) &&
      !btnPauseHotkeyClearEl?.contains(e.target)
    ) {
      recordingPauseHotkey = false;
      renderPauseHotkeyUI();
    }
  });

  // Browser accelerator blocker (macOS WKWebView lacks Windows SetAreBrowserAcceleratorKeysEnabled)
  window.addEventListener(
    'keydown',
    (e) => {
      if (recordingPauseHotkey) return;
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

  window.addEventListener('keydown', (e) => {
    if (recordingPauseHotkey) {
      e.preventDefault();
      e.stopPropagation();
      if (e.key === 'Escape') {
        recordingPauseHotkey = false;
        renderPauseHotkeyUI();
        return;
      }
      if ((e.key === 'Backspace' || e.key === 'Delete') && !e.ctrlKey && !e.altKey && !e.shiftKey && !e.metaKey) {
        recordingPauseHotkey = false;
        pauseHotkeyStatus = 'disabled';
        void applySettingsPatch({ pauseHotkey: '' });
        renderPauseHotkeyUI();
        return;
      }
      const combo = normalizeKeyboardEventToPauseHotkey(e);
      if (combo) {
        recordingPauseHotkey = false;
        void applySettingsPatch({ pauseHotkey: combo });
        renderPauseHotkeyUI();
      }
      return;
    }
    if (
      e.key === 'Escape' &&
      !e.isComposing &&
      !nameTagComposing &&
      document.activeElement !== nameTagInputEl
    ) {
      closeMenu();
    }
  });

  if (scaleSliderEl) {
    scaleSliderEl.addEventListener('pointerdown', () => {
      sliderDragging = true;
    });
    scaleSliderEl.addEventListener('input', () => {
      sliderDragging = true;
      const nextScale = Math.max(0.2, Math.min(1.5, Number(scaleSliderEl.value) / 100));
      updateScaleSliderVisual(nextScale);
      void invoke('preview_scale', { scale: nextScale }).catch(() => {});
    });
    const commitSliderScale = () => {
      sliderDragging = false;
      const nextScale = Math.max(0.2, Math.min(1.5, Number(scaleSliderEl.value) / 100));
      void applySettingsPatch({ scale: nextScale });
    };
    scaleSliderEl.addEventListener('change', commitSliderScale);
    scaleSliderEl.addEventListener('pointerup', () => {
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
    opacitySliderEl.addEventListener('pointerdown', () => {
      opacitySliderDragging = true;
    });
    opacitySliderEl.addEventListener('input', () => {
      opacitySliderDragging = true;
      const nextOpacity = Math.max(0.2, Math.min(1.0, Number(opacitySliderEl.value) / 100));
      updateOpacitySliderVisual(nextOpacity);
      void invoke('preview_opacity', { opacity: nextOpacity }).catch(() => {});
    });
    const commitSliderOpacity = () => {
      opacitySliderDragging = false;
      const nextOpacity = Math.max(0.2, Math.min(1.0, Number(opacitySliderEl.value) / 100));
      void applySettingsPatch({ opacity: nextOpacity });
    };
    opacitySliderEl.addEventListener('change', commitSliderOpacity);
    opacitySliderEl.addEventListener('pointerup', () => {
      opacitySliderDragging = false;
    });
  }

  if (opacityValueEl) {
    opacityValueEl.addEventListener('click', (e) => {
      e.stopPropagation();
      opacitySliderDragging = false;
      updateOpacitySliderVisual(1.0);
      void invoke('preview_opacity', { opacity: 1.0 }).catch(() => {});
      void applySettingsPatch({ opacity: 1.0 });
    });
  }

  if (volumeSliderEl) {
    volumeSliderEl.addEventListener('pointerdown', () => {
      volumeSliderDragging = true;
    });
    volumeSliderEl.addEventListener('input', () => {
      volumeSliderDragging = true;
      const nextVol = Math.max(0, Math.min(1, Number(volumeSliderEl.value) / 100));
      const nextMuted = nextVol <= 0.001;
      updateVolumeSliderVisual(nextVol, nextMuted);
      void invoke('preview_sound_volume', { volume: nextVol, muted: nextMuted }).catch(() => {});
    });
    const commitSliderVolume = () => {
      volumeSliderDragging = false;
      const nextVol = Math.max(0, Math.min(1, Number(volumeSliderEl.value) / 100));
      const nextMuted = nextVol <= 0.001;
      void applySettingsPatch({ soundVolume: nextVol, soundMuted: nextMuted });
    };
    volumeSliderEl.addEventListener('change', commitSliderVolume);
    volumeSliderEl.addEventListener('pointerup', () => {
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
      void invoke('preview_sound_volume', { volume: nextVol, muted: false }).catch(() => {});
      void applySettingsPatch({ soundVolume: nextVol, soundMuted: false });
    });
  }

  const reminderListEl = document.getElementById('reminder-list');
  reminderListEl?.addEventListener('change', (e) => {
    const el = e.target;
    if ((el instanceof HTMLInputElement || el instanceof HTMLSelectElement) && el.dataset.rid) {
      onReminderChange(el, el.dataset.rid);
    }
  });
  reminderListEl?.addEventListener('input', (e) => {
    if (!(e as InputEvent).isComposing) clampReminderNameInput(e.target);
  });
  // A click selects the whole time, so typing replaces it; after the click has placed its caret.
  reminderListEl?.addEventListener('focusin', (e) => {
    const el = e.target;
    if (el instanceof HTMLInputElement && el.type === 'text' && el.classList.contains('reminder-time')) {
      setTimeout(() => el.select(), 0);
    }
  });
  reminderListEl?.addEventListener('compositionend', (e) => clampReminderNameInput(e.target));
  reminderListEl?.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && !e.isComposing && e.target instanceof HTMLInputElement) e.target.blur();
  });
  // A rebuild skipped while the user typed or pressed runs once they are done.
  const renderSkippedReminders = () => {
    if (reminderRenderSkipped) renderReminders();
  };
  reminderListEl?.addEventListener('focusout', renderSkippedReminders);
  window.addEventListener('pointerup', renderSkippedReminders);
  // A hidden menu keeps its focused field: leave it, so the row shows the saved time and the next click selects it all.
  window.addEventListener('blur', () => {
    const el = document.activeElement;
    if (el instanceof HTMLInputElement && el.type === 'text' && reminderListEl?.contains(el)) el.blur();
  });

  if (!inTauri) return;

  await listen<TunnelStatus[]>('kuro-remote-status', (ev) => {
    remoteStatuses = ev.payload;
    renderRemoteAgents();
  });
  remoteStatuses = await invoke<TunnelStatus[]>('remote_agents_status').catch(() => [] as TunnelStatus[]);
  renderRemoteAgents();
  void loadRemotePeers();
  const remoteList = document.getElementById('remote-agents-list');
  remoteList?.addEventListener('change', (e) => {
    const input = e.target;
    if (!(input instanceof HTMLInputElement) || !input.classList.contains('remote-name')) return;
    const name = input.value.trim().slice(0, 24);
    const next = remoteHosts().map((h) =>
      h.target === input.dataset.host ? { ...h, name: name || undefined } : h,
    );
    input.blur();
    void applySettingsPatch({ remoteAgents: next });
  });
  remoteList?.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && e.target instanceof HTMLInputElement) e.target.blur();
  });
  document.getElementById('remote-agent-input')?.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      addRemoteHost();
    }
  });

  await listen<AppSettings>('kuro-settings', (ev) => {
    const prevWinDisplayId = settings.windowsDisplayId ?? null;
    const prevMacDisplayId = settings.displayId ?? null;
    settings = ev.payload;
    const nextWinDisplayId = settings.windowsDisplayId ?? null;
    const nextMacDisplayId = settings.displayId ?? null;
    syncUI();
    if (
      prevWinDisplayId !== nextWinDisplayId ||
      prevMacDisplayId !== nextMacDisplayId
    ) {
      void invoke<DisplaySelectorState>('get_display_selector_state')
        .then((next) => {
          displaySelectorState = next;
          syncDisplaySelectorUI();
        })
        .catch(() => {});
    }
  });

  await listen<boolean>('kuro-pet-visibility', (ev) => {
    petRuntimeStatus = { ...petRuntimeStatus, visible: Boolean(ev.payload) };
    syncPetRuntimeUI();
  });

  await listen<boolean>('kuro-pause-guard', (ev) => {
    const paused = Boolean(ev.payload);
    petRuntimeStatus = {
      ...petRuntimeStatus,
      pausedGuard: paused,
      visible: paused ? false : petRuntimeStatus.visible,
    };
    syncPetRuntimeUI();
  });

  await listen<string>('kuro-pause-hotkey-status', (ev) => {
    const st = ev.payload;
    if (st === 'active' || st === 'conflict' || st === 'disabled') {
      pauseHotkeyStatus = st;
      renderPauseHotkeyUI();
    }
  });

  await listen<CatSkinConfig[]>('kuro-cats', (ev) => {
    if (Array.isArray(ev.payload) && ev.payload.length > 0) {
      catList = ev.payload;
      syncUI();
    }
  });

  await listen('kuro-menu-opened', async () => {
    void syncUpdateButton().catch(() => {});
    void syncClockFormat();
    try {
      const [
        latestSettings,
        latestCats,
        resolvedLoc,
        hkStatus,
        latestRuntime,
        latestDisplays,
      ] = await Promise.all([
        invoke<AppSettings>('get_settings'),
        invoke<CatSkinConfig[]>('get_cats'),
        invoke<string>('get_resolved_locale').catch(() => ''),
        invoke<string>('get_pause_hotkey_status').catch(() => 'active'),
        invoke<PetRuntimeStatus>('get_pet_runtime_status').catch(() => petRuntimeStatus),
        invoke<DisplaySelectorState>('get_display_selector_state').catch(
          () => displaySelectorState,
        ),
      ]);
      settings = latestSettings;
      petRuntimeStatus = latestRuntime;
      displaySelectorState = latestDisplays;
      recordingPauseHotkey = false;
      nameTagComposing = false;
      if (nameTagDebounceTimer !== null) {
        window.clearTimeout(nameTagDebounceTimer);
        nameTagDebounceTimer = null;
      }
      if (hkStatus === 'active' || hkStatus === 'conflict' || hkStatus === 'disabled') {
        pauseHotkeyStatus = hkStatus;
      }
      if (Array.isArray(latestCats) && latestCats.length > 0) {
        catList = latestCats;
      }
      if (resolvedLoc) {
        resolvedBackendLocale = resolvedLoc;
      }
      syncUI();
      if (tabBodyEl) tabBodyEl.scrollTop = 0;
    } catch {}
  });
}

void bootstrap();
