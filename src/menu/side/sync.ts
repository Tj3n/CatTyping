// Draws the whole menu from the state.
import { isCustomCollar, normalizeCollarColor, normalizeNeckwear } from '../../cat/catNameTag';
import type { TailKeyMode } from '../../cat/tailKeyTypes';
import { coat3dLabelKey } from '../../cat3d/modelCoats';
import { onDark, skinAccent } from '../../cat3d/skinColors';
import { normalizeMouseHand } from '../../devices/mouseHand';
import { applyDomTranslations, isMacPlatform, normalizeLanguageSetting, setActiveLocale, t } from '../../i18n';
import { bubbleStyle } from '../../reminders/reminders';
import { syncDeskOptions } from '../deskOptions';
import { shownHat, shownNeckwear } from '../plusLocks';
import { syncCollarPicker } from './collarPicker';
import { setToggleSwitch } from './controls';
import { syncCopyHints } from './footer';
import { syncInteractCollapseUI } from './interactCards';
import { syncNameTagUI } from './nameTag';
import { renderPauseHotkeyUI } from './pauseHotkey';
import { syncDisplaySelectorUI, syncPetRuntimeUI } from './petStatus';
import { FREE_HATS, plusState, syncPlus } from './plus';
import { renderReminders, syncGrace } from './reminderList';
import { renderRemoteAgents } from './remoteList';
import { activeCustomSkin, activeModelCoat, renderBreedPills } from './skinList';
import { syncSlackOff } from './slackOff';
import { syncSliders } from './sliders';
import { syncStartupUI } from './startup';
import { padUnavailable, resolvedBackendLocale, settings } from './state';
import { activeTab, customize } from './tabs';

const tailModeBadgeEl = document.getElementById('tail-mode-badge') as HTMLSpanElement;
const langSelectEl = document.getElementById('lang-select') as HTMLSelectElement | null;
const hatSelectEl = document.getElementById('hat-select') as HTMLSelectElement | null;
const capeHemSelectEl = document.getElementById('cape-hem-select') as HTMLSelectElement | null;
const capeSelectEl = document.getElementById('cape-select') as HTMLSelectElement | null;
const musicBoxSelectEl = document.getElementById('music-box-select') as HTMLSelectElement | null;
const btnHeaderLockEl = document.getElementById('btn-header-lock') as HTMLButtonElement | null;
const mcpCardBodyEl = document.getElementById('mcp-card-body') as HTMLDivElement | null;
const lockKbdEl = document.getElementById('lock-kbd') as HTMLElement | null;
const emotionHotkeysKbdEl = document.getElementById('emotion-hotkeys-kbd') as HTMLElement | null;

function syncShortcutLabels(): void {
  if (lockKbdEl) {
    lockKbdEl.textContent = isMacPlatform() ? 'Option' : 'Alt';
  }
  const macModPrefix = isMacPlatform() ? '⌥⇧' : 'Alt+Shift+';
  if (emotionHotkeysKbdEl) {
    emotionHotkeysKbdEl.textContent = `${macModPrefix}1~${plusState.unlocked ? 9 : 6}`;
  }
  document.querySelectorAll<HTMLButtonElement>('[data-emotion]').forEach((btn) => {
    const key = btn.dataset.hotkey;
    if (key) {
      btn.title = `${macModPrefix}${key}`;
    }
  });
}

function syncSwitches(): void {
  setToggleSwitch('sw-privacy', settings.privacyPasswordGuard !== false);
  setToggleSwitch('sw-privacy-plus', Boolean(settings.accessibilityAccess));
  const privacyPlusBlock = document.getElementById('privacy-plus-block');
  if (privacyPlusBlock) privacyPlusBlock.hidden = !isMacPlatform();
  setToggleSwitch('sw-bubbles', settings.showKeyBubbles);
  setToggleSwitch('sw-show-fps', Boolean(settings.showFps));
  setToggleSwitch('sw-lock', settings.clickThroughLocked);
  setToggleSwitch('sw-sound', settings.soundEnabled);
  setToggleSwitch('sw-cat-uses-mouse', settings.catUsesMouse !== false);
  setToggleSwitch('sw-hide-in-calls', Boolean(settings.hideInCalls));
  setToggleSwitch('sw-slack-off', settings.slackOff === true && plusState.unlocked);
  syncSlackOff();
  setToggleSwitch('sw-reverse-glass', Boolean(settings.reverseGlassSwipe));
  setToggleSwitch('sw-typing-sound', Boolean(settings.typingSoundEnabled));
  setToggleSwitch('sw-reminder-meow', settings.reminderMeow !== false);
  setToggleSwitch('sw-agent-done-meow', Boolean(settings.agentDoneMeow));
  setToggleSwitch('sw-emotion-hotkeys', settings.expressionHotkeys !== false);
  setToggleSwitch('sw-top', settings.alwaysOnTop);
  setToggleSwitch('sw-yield-fullscreen', Boolean(settings.yieldOnFullscreen));
  setToggleSwitch('sw-mcp', settings.mcpEnabled);
  setToggleSwitch('sw-agent-details', Boolean(settings.agentDetails));

  if (btnHeaderLockEl) {
    btnHeaderLockEl.classList.toggle('is-locked', settings.clickThroughLocked);
    btnHeaderLockEl.setAttribute('aria-pressed', settings.clickThroughLocked ? 'true' : 'false');
  }

  // Conditionally reveal the MCP body only when enabled
  if (mcpCardBodyEl) {
    mcpCardBodyEl.classList.toggle('hidden', !settings.mcpEnabled);
  }
}

/** The rows of buttons of which one is on. */
function syncChoices(): void {
  const reminderStyle = bubbleStyle(settings.reminderBubbleStyle);
  document.querySelectorAll<HTMLButtonElement>('[data-reminderstyle]').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.reminderstyle === reminderStyle);
  });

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
}

/** The Looks tab's cards under the list: collar or scarf, hat, name tag. */
function syncStyleCard(): void {
  const collarColor = normalizeCollarColor(settings.collarColor);
  const swatch = isCustomCollar(collarColor) ? 'custom' : collarColor;
  document.querySelectorAll<HTMLButtonElement>('[data-collar]').forEach((btn) => {
    const isActive = btn.dataset.collar === swatch;
    btn.classList.toggle('active', isActive);
    btn.setAttribute('aria-checked', isActive ? 'true' : 'false');
  });
  syncCollarPicker(collarColor, plusState.unlocked);
  if (hatSelectEl) hatSelectEl.value = shownHat(settings.hat, plusState.unlocked, FREE_HATS);
  setToggleSwitch('sw-random-hat', settings.randomHatDaily === true);
  setToggleSwitch('sw-follow-hat', settings.neckwearFollowHat === true);
  setToggleSwitch('sw-tail-ribbon', settings.tailRibbon === true && plusState.unlocked);
  setToggleSwitch('sw-react-to-music', settings.reactToMusic !== false);
  if (musicBoxSelectEl) musicBoxSelectEl.value = settings.musicBoxType ?? 'random';
  // K62: the scarf has no name tag, so the tag rows hide while it is chosen.
  const neckwear = shownNeckwear(normalizeNeckwear(settings.neckwear), plusState.unlocked);
  document.querySelectorAll<HTMLButtonElement>('[data-neckwear]').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.neckwear === neckwear);
  });

  for (const id of ['cape-hem-row', 'cape-row']) document.getElementById(id)?.classList.toggle('hidden', neckwear !== 'cape');
  if (capeHemSelectEl) capeHemSelectEl.value = settings.capeHem ?? 'round';
  if (capeSelectEl) capeSelectEl.value = settings.capePattern ?? 'plain';

  document.getElementById('style-card')?.classList.remove('hidden');
  const collarRowEl = document.getElementById('collar-row');
  if (collarRowEl) {
    collarRowEl.classList.remove('hidden');
  }
  syncNameTagUI(neckwear);
}

function syncHeader(): void {
  const headerEl = document.getElementById('menu-header');
  const headerSkin = activeCustomSkin();
  const headerCoat = activeModelCoat();
  if (headerEl) {
    headerEl.textContent = `🐱 CatTyping ${headerSkin ? headerSkin.name : t(coat3dLabelKey(headerCoat.id))}`;
    headerEl.style.color = headerSkin ? onDark(skinAccent(headerSkin)) : headerCoat.eye;
  }
}

export function drawMenu(): void {
  setActiveLocale(settings.language, resolvedBackendLocale);
  applyDomTranslations();

  syncShortcutLabels();
  renderRemoteAgents();
  renderReminders();
  syncGrace();
  if (activeTab === 'customize') void customize.refresh();
  syncSwitches();
  syncStartupUI();
  renderPauseHotkeyUI();
  syncPetRuntimeUI();
  syncDisplaySelectorUI();
  syncCopyHints();
  syncSliders();
  syncDeskOptions(settings, isMacPlatform(), padUnavailable);
  syncChoices();
  syncInteractCollapseUI();
  renderBreedPills();
  syncStyleCard();
  syncPlus();
  syncHeader();
}
