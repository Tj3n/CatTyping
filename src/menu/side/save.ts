// Saving the settings, one save at a time.
import { invoke } from '@tauri-apps/api/core';
import { setSettings, settings, syncUI } from './state';
import type { AppSettings } from './types';

let settingsPatchSeq = 0;

// Saves run one after another: `update_settings` sends every setting, so one that overtook an edit of the cat would
// put the old look back.
let lastSave: Promise<unknown> = Promise.resolve();
export function inOrder<T>(save: () => Promise<T>): Promise<T> {
  const done = lastSave.then(save);
  lastSave = done.catch(() => {});
  return done;
}

/** Settings a save of its own brought back (the Customize tab); an older save on its way no longer counts. */
export function takeSettings(updated: AppSettings): void {
  settingsPatchSeq++;
  setSettings(updated);
  syncUI();
}

export async function applySettingsPatch(patch: Partial<AppSettings>): Promise<void> {
  const seq = ++settingsPatchSeq;
  setSettings({ ...settings, ...patch });
  syncUI();
  try {
    const updated = await inOrder(() => {
      // An edit of the cat that finished while this waited has replaced the settings.
      setSettings({ ...settings, ...patch });
      return invoke<AppSettings>('update_settings', { patch: settings });
    });
    if (seq !== settingsPatchSeq) return;
    setSettings(updated);
    syncUI();
  } catch (err) {
    console.error('Failed to update settings:', err);
  }
}
