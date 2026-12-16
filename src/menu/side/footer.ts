// One-shot buttons: copy a setup text, make a desktop shortcut, update the app.
import { getVersion } from '@tauri-apps/api/app';
import { invoke } from '@tauri-apps/api/core';
import { t } from '../../i18n';
import { askLatestRelease, isNewerVersion, latestRelease } from '../updateCheck';
import { copyText } from './controls';

function setLabel(btn: HTMLElement, key: string): void {
  btn.dataset.i18n = key; // kept through a language change
  btn.textContent = t(key);
}

/** The buttons' labels, except on one that is saying "Copied". */
export function syncCopyHints(): void {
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
}

export async function copyMcpConfig(): Promise<void> {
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

export async function copyAgentHooksConfig(): Promise<void> {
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

export async function createDesktopShortcut(): Promise<void> {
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

const checkButton = () => document.getElementById('btn-check-update') as HTMLButtonElement;

/** K66: the footer's "New version" link and Update button take the check button's place while a newer release is out. */
function showUpdate(latest: string, current: string): boolean {
  const newer = isNewerVersion(latest, current);
  document.getElementById('update-version')!.textContent = latest;
  document.getElementById('footer-update')!.classList.toggle('hidden', !newer);
  checkButton().classList.toggle('hidden', newer);
  return newer;
}

/** When the menu opens: the stored answer, at most a day old. */
export async function syncUpdateButton(): Promise<void> {
  // The result of an earlier check by hand has been read.
  if (!checkButton().disabled) setLabel(checkButton(), 'menu.update_check');
  const [current, latest] = await Promise.all([getVersion(), latestRelease()]);
  showUpdate(latest, current);
}

/** K73: the "Check for updates" button. */
export async function checkForUpdate(): Promise<void> {
  const btn = checkButton();
  const focused = document.activeElement === btn;
  btn.disabled = true;
  setLabel(btn, 'menu.update_checking');
  let result = 'menu.update_none';
  let newer = false;
  try {
    const [current, latest] = await Promise.all([getVersion(), askLatestRelease()]);
    newer = showUpdate(latest, current);
  } catch (err) {
    console.error('Failed to check for an update:', err);
    result = 'menu.update_check_failed';
  }
  btn.disabled = false;
  setLabel(btn, result);
  if (focused) (newer ? document.getElementById('btn-update')! : btn).focus();
}

/** On success the app restarts, so only a failure comes back here; the release link is still there for it. */
export async function installUpdate(): Promise<void> {
  const btn = document.getElementById('btn-update') as HTMLButtonElement;
  btn.disabled = true;
  setLabel(btn, 'menu.update_installing');
  try {
    await invoke('install_update');
  } catch (err) {
    console.error('Failed to install the update:', err);
    btn.disabled = false;
    setLabel(btn, 'menu.update_failed');
  }
}
