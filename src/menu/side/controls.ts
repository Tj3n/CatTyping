// Small helpers the parts of the side menu share.
import { invoke } from '@tauri-apps/api/core';
import { t } from '../../i18n';

export function setToggleSwitch(id: string, on: boolean): void {
  const el = document.getElementById(id);
  if (!el) return;
  el.classList.toggle('is-on', on);
  el.setAttribute('aria-checked', on ? 'true' : 'false');
}

/** Shows or hides the explanation panel an info button points at (aria-controls). */
export function toggleInfoPanel(btn: HTMLElement): void {
  const panel = document.getElementById(btn.getAttribute('aria-controls') || '');
  if (!panel) return;
  panel.hidden = !panel.hidden;
  btn.setAttribute('aria-expanded', panel.hidden ? 'false' : 'true');
}

/** Copies what `getText` gives. `label` says how it went for a moment, then `labelKey` again. */
export async function copyAndTell(label: HTMLElement | null, labelKey: string, getText: () => Promise<string>): Promise<void> {
  let copied = true;
  try {
    await invoke('copy_text', { text: await getText() });
  } catch (err) {
    copied = false;
    console.error('Failed to copy:', err);
  }
  if (!label) return;
  label.textContent = t(copied ? 'menu.copied_hint' : 'menu.copy_failed');
  label.classList.toggle('copied', copied);
  setTimeout(() => {
    label.textContent = t(labelKey);
    label.classList.remove('copied');
  }, 1800);
}
