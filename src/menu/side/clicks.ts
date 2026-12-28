// Every click in the menu comes through here and goes to the part it belongs to.
import { invoke } from '@tauri-apps/api/core';
import { NAME_TAG_KEY, isNameTagMaterial, normalizeCollarColor } from '../../cat/catNameTag';
import { normalizeMouseHand } from '../../devices/mouseHand';
import { bubbleStyle } from '../../reminders/reminders';
import { onCustomCollar } from './collarPicker';
import { toggleInfoPanel } from './controls';
import { checkForUpdate, copyAgentHooksConfig, copyMcpConfig, createDesktopShortcut, installUpdate } from './footer';
import { toggleInteractCard } from './interactCards';
import { activeNameTagEntry } from './nameTag';
import { onPetStatusAction } from './petStatus';
import { onReminderAction } from './reminderList';
import { onRemoteAction } from './remoteList';
import { applySettingsPatch } from './save';
import { cancelSkinRename, onSkinDeleteClick, startSkinRename, submitSkinRename } from './skinList';
import { toggleMute } from './sliders';
import { onStartupAction } from './startup';
import { ready, settings } from './state';
import { MENU_TABS, closeMenu, menuEl, switchTab } from './tabs';
import type { AppSettings } from './types';

/** What each switch saves. */
const TOGGLES: Record<string, () => Partial<AppSettings>> = {
  'toggle-privacy': () => ({ privacyPasswordGuard: !(settings.privacyPasswordGuard !== false) }),
  'toggle-privacy-plus': () => ({ accessibilityAccess: !settings.accessibilityAccess }),
  'toggle-bubbles': () => ({ showKeyBubbles: !settings.showKeyBubbles }),
  'toggle-show-fps': () => ({ showFps: !settings.showFps }),
  'toggle-lock': () => ({ clickThroughLocked: !settings.clickThroughLocked }),
  'toggle-sound': () => ({ soundEnabled: !settings.soundEnabled }),
  'toggle-cat-uses-mouse': () => ({ catUsesMouse: settings.catUsesMouse === false }),
  'toggle-hide-in-calls': () => ({ hideInCalls: !settings.hideInCalls }),
  'toggle-slack-off': () => ({ slackOff: !settings.slackOff }),
  'toggle-reverse-glass': () => ({ reverseGlassSwipe: !settings.reverseGlassSwipe }),
  'toggle-typing-sound': () => ({ typingSoundEnabled: !settings.typingSoundEnabled }),
  'toggle-random-hat': () => ({ randomHatDaily: !settings.randomHatDaily }),
  'toggle-follow-hat': () => ({ neckwearFollowHat: !settings.neckwearFollowHat }),
  'toggle-tail-ribbon': () => ({ tailRibbon: !settings.tailRibbon }),
  'toggle-react-to-music': () => ({ reactToMusic: settings.reactToMusic === false }),
  'toggle-reminder-meow': () => ({ reminderMeow: settings.reminderMeow === false }),
  'toggle-agent-done-meow': () => ({ agentDoneMeow: !settings.agentDoneMeow }),
  'toggle-agent-details': () => ({ agentDetails: !settings.agentDetails }),
  'toggle-expression-hotkeys': () => ({ expressionHotkeys: !(settings.expressionHotkeys !== false) }),
  'toggle-top': () => ({ alwaysOnTop: !settings.alwaysOnTop }),
  'toggle-yield-fullscreen': () => ({ yieldOnFullscreen: !settings.yieldOnFullscreen }),
  'toggle-mcp': () => ({ mcpEnabled: !settings.mcpEnabled }),
};

/** What a button of a row of choices saves; null when the button is not one. */
function choicePatch(ds: DOMStringMap): Partial<AppSettings> | null {
  const fpsAttr = ds.fpscap;
  if (fpsAttr === '0' || fpsAttr === '30' || fpsAttr === '60') {
    return { fpsCap: Number(fpsAttr) };
  }

  const mouseHandAttr = ds.mousehand;
  if (mouseHandAttr !== undefined) {
    return { mouseHand: normalizeMouseHand(mouseHandAttr) };
  }

  const eyeGazeAttr = ds.eyegazemode;
  if (eyeGazeAttr === 'screen' || eyeGazeAttr === 'window') {
    return { eyeGazeMode: eyeGazeAttr };
  }

  const collarAttr = ds.collar;
  if (normalizeCollarColor(collarAttr) !== 'none') {
    return { collarColor: normalizeCollarColor(collarAttr) };
  }

  const neckwearAttr = ds.neckwear;
  if (neckwearAttr === 'none' || neckwearAttr === 'collar' || neckwearAttr === 'scarf' || neckwearAttr === 'cape') {
    return { neckwear: neckwearAttr };
  }

  const tagMatAttr = ds.tagmat;
  if (isNameTagMaterial(tagMatAttr)) {
    return {
      catNameTags: {
        ...(settings.catNameTags ?? {}),
        [NAME_TAG_KEY]: { ...activeNameTagEntry(), material: tagMatAttr },
      },
    };
  }

  const pointer = ds.pointer;
  if (pointer === 'auto') {
    return { pointerAuto: true };
  }
  if (pointer === 'mouse' || pointer === 'trackpad') {
    return { pointerAuto: false, trackpadEnabled: pointer === 'trackpad' };
  }

  const finish = ds.finish;
  if (finish === 'auto') {
    return { keyboardColorAuto: true };
  }
  if (finish === 'black' || finish === 'white') {
    return { keyboardColorAuto: false, whiteKeyboard: finish === 'white' };
  }

  const kbLayoutAttr = ds.kblayout;
  if (kbLayoutAttr === '65' || kbLayoutAttr === 'tkl' || kbLayoutAttr === '108') {
    return { keyboardLayout: kbLayoutAttr };
  }

  const tailModeAttr = ds.tailmode;
  if (tailModeAttr === 'smart' || tailModeAttr === 'off') {
    return { tailKeyMode: tailModeAttr };
  }

  const reminderStyleAttr = ds.reminderstyle;
  if (reminderStyleAttr !== undefined) {
    return { reminderBubbleStyle: bubbleStyle(reminderStyleAttr) };
  }

  const coatAttr = ds.coat3d;
  if (coatAttr !== undefined) {
    return { coat3d: coatAttr };
  }

  return null;
}

/** A click on a custom skin's row; false when it was somewhere else. */
function onSkinClick(ds: DOMStringMap): boolean {
  if (ds.skinRename) startSkinRename(ds.skinRename);
  else if (ds.skinDelete) onSkinDeleteClick(ds.skinDelete);
  else if (ds.skinRenameOk) void submitSkinRename();
  else if (ds.skinRenameCancel) cancelSkinRename();
  else if (ds.skin) void applySettingsPatch({ catBreed: ds.skin, coat3d: 'skin' });
  else return false;
  return true;
}

function onAction(target: HTMLElement): void {
  const action = target.dataset.action;
  if (onRemoteAction(action, target) || onReminderAction(action, target.dataset.rid)) return;
  if (onPetStatusAction(action) || onStartupAction(action)) return;
  const patch = TOGGLES[action ?? '']?.();
  if (patch) void applySettingsPatch(patch);
  switch (action) {
    case 'toggle-lock':
      closeMenu();
      break;
    case 'info-privacy-plus':
    case 'info-remote-agents':
    case 'info-agent-details':
    case 'info-reminder-grace':
      toggleInfoPanel(target);
      break;
    case 'custom-collar':
      onCustomCollar();
      break;
    case 'toggle-mute':
      toggleMute();
      break;
    case 'copy-mcp':
      void copyMcpConfig();
      break;
    case 'copy-hooks':
      void copyAgentHooksConfig();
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
    case 'check-update':
      void checkForUpdate();
      break;
    case 'install-update':
      void installUpdate();
      break;
    case 'quit':
      void invoke('quit_app');
      break;
  }
}

function onClick(target: HTMLElement): void {
  if (onSkinClick(target.dataset)) return;

  const emotionAttr = target.dataset.emotion;
  if (emotionAttr) {
    target.classList.add('is-fired');
    window.setTimeout(() => target.classList.remove('is-fired'), 180);
    void invoke('trigger_pet_emotion', { emotion: emotionAttr }).catch(() => {});
    return;
  }

  const patch = choicePatch(target.dataset);
  if (patch) void applySettingsPatch(patch);
  else onAction(target);
}

// One listener on the menu, there from the start: a fast click right after the window was made again (it is dropped
// after 25 s idle) waits for the first load instead of being lost.
export function wireClicks(): void {
  menuEl.addEventListener('click', (e) => {
    const tabBtn = (e.target as HTMLElement).closest<HTMLButtonElement>('[data-tab]');
    if (tabBtn) {
      const next = MENU_TABS.find((id) => id === tabBtn.dataset.tab);
      if (next) switchTab(next);
      return;
    }

    const collapseBtn = (e.target as HTMLElement).closest<HTMLButtonElement>('[data-collapse-toggle]');
    if (collapseBtn) {
      toggleInteractCard(collapseBtn.dataset.collapseToggle);
      return;
    }

    const target = (e.target as HTMLElement).closest<HTMLElement>(
      '[data-skin-rename], [data-skin-delete], [data-skin-rename-ok], [data-skin-rename-cancel], [data-skin], [data-action], [data-emotion], [data-coat3d], [data-collar], [data-neckwear], [data-tagmat], [data-mousehand], [data-eyegazemode], [data-kblayout], [data-pointer], [data-finish], [data-tailmode], [data-fpscap], [data-reminderstyle]',
    );
    if (target) void ready.then(() => onClick(target));
  });
}
