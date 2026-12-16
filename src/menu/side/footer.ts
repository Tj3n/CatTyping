// One-shot buttons: copy a setup text, make a desktop shortcut, update the app.
import { getVersion } from '@tauri-apps/api/app';
import { invoke } from '@tauri-apps/api/core';
import { t } from '../../i18n';
import { isNewerVersion, latestRelease } from '../updateCheck';
import { copyText } from './controls';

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

/** K66: the footer's "New version" link and Update button, shown while a newer release is out. */
export async function syncUpdateButton(): Promise<void> {
  const [current, latest] = await Promise.all([getVersion(), latestRelease()]);
  document.getElementById('update-version')!.textContent = latest;
  document.getElementById('footer-update')!.classList.toggle('hidden', !isNewerVersion(latest, current));
}

/** On success the app restarts, so only a failure comes back here; the release link is still there for it. */
export async function installUpdate(): Promise<void> {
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
