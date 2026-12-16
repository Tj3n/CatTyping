// Reading the state from the Rust side: once at the start, then on its events and each time the menu opens.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { CatSkinConfig } from '../../cat/catSkins';
import { isMacPlatform } from '../../i18n';
import { syncUpdateButton } from './footer';
import { dropNameTagEdit } from './nameTag';
import { dropRecording, renderPauseHotkeyUI, setPauseHotkeyStatus } from './pauseHotkey';
import {
  displaySelectorState,
  onPauseGuard,
  onPetVisibility,
  petRuntimeStatus,
  reloadDisplays,
  setDisplays,
  setPetRuntime,
} from './petStatus';
import { syncClockFormat } from './reminderList';
import { setAdminStatus } from './startup';
import { setCatList, setPadUnavailable, setResolvedLocale, setSettings, settings, syncUI } from './state';
import { customize, tabBodyEl } from './tabs';
import type { AdminStatus, AppSettings, DisplaySelectorState, PetRuntimeStatus } from './types';

/** Throws outside Tauri. */
export async function loadState(): Promise<void> {
  const [loadedSettings, loadedCats, resolvedLoc, loadedAdmin, loadedRuntime, loadedDisplays] = await Promise.all([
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
  setSettings(loadedSettings);
  setAdminStatus(loadedAdmin);
  setPetRuntime(loadedRuntime);
  setDisplays(loadedDisplays);
  setCatList(loadedCats);
  setResolvedLocale(resolvedLoc);
}

/** What the first drawing can do without: the pause shortcut's status and, on macOS, the trackpad's. */
export async function loadInputStatus(): Promise<void> {
  setPauseHotkeyStatus(await invoke<string>('get_pause_hotkey_status').catch(() => 'active'));
  syncUI();
  if (isMacPlatform()) {
    await listen<boolean>('kuro-trackpad-unavailable', (ev) => {
      setPadUnavailable(ev.payload);
      syncUI();
    });
    setPadUnavailable(await invoke<boolean>('trackpad_unavailable').catch(() => false));
    syncUI();
  }
}

async function onMenuOpened(): Promise<void> {
  customize.forget();
  void syncUpdateButton().catch(() => {});
  void syncClockFormat();
  try {
    const [latestSettings, latestCats, resolvedLoc, hkStatus, latestRuntime, latestDisplays] = await Promise.all([
      invoke<AppSettings>('get_settings'),
      invoke<CatSkinConfig[]>('get_cats'),
      invoke<string>('get_resolved_locale').catch(() => ''),
      invoke<string>('get_pause_hotkey_status').catch(() => 'active'),
      invoke<PetRuntimeStatus>('get_pet_runtime_status').catch(() => petRuntimeStatus),
      invoke<DisplaySelectorState>('get_display_selector_state').catch(() => displaySelectorState),
    ]);
    setSettings(latestSettings);
    setPetRuntime(latestRuntime);
    setDisplays(latestDisplays);
    dropRecording();
    dropNameTagEdit();
    setPauseHotkeyStatus(hkStatus);
    setCatList(latestCats);
    setResolvedLocale(resolvedLoc);
    syncUI();
    if (tabBodyEl) tabBodyEl.scrollTop = 0;
  } catch {}
}

export async function listenForChanges(): Promise<void> {
  await listen<AppSettings>('kuro-settings', (ev) => {
    const prevWinDisplayId = settings.windowsDisplayId ?? null;
    const prevMacDisplayId = settings.displayId ?? null;
    setSettings(ev.payload);
    const nextWinDisplayId = settings.windowsDisplayId ?? null;
    const nextMacDisplayId = settings.displayId ?? null;
    syncUI();
    if (
      prevWinDisplayId !== nextWinDisplayId ||
      prevMacDisplayId !== nextMacDisplayId
    ) {
      reloadDisplays();
    }
  });

  await listen<boolean>('kuro-pet-visibility', (ev) => onPetVisibility(Boolean(ev.payload)));

  await listen<boolean>('kuro-pause-guard', (ev) => onPauseGuard(Boolean(ev.payload)));

  await listen<string>('kuro-pause-hotkey-status', (ev) => {
    if (setPauseHotkeyStatus(ev.payload)) renderPauseHotkeyUI();
  });

  await listen<CatSkinConfig[]>('kuro-cats', (ev) => {
    if (Array.isArray(ev.payload) && ev.payload.length > 0) {
      setCatList(ev.payload);
      syncUI();
    }
  });

  await listen('kuro-menu-opened', onMenuOpened);
}
