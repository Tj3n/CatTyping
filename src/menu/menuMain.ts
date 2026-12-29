// The side menu window's entry: wires the parts in `side/`, loads the state and draws it.
import './style.css';
import { getVersion } from '@tauri-apps/api/app';
import {
  isWindowsPlatform,
  normalizeLanguageSetting,
  onLocaleLoaded,
  setActiveLocaleAsync,
} from '../i18n';
import { useQuerySettings } from './side/browserPreview';
import { wireClicks } from './side/clicks';
import { syncUpdateButton } from './side/footer';
import { listenForChanges, loadInputStatus, loadState } from './side/load';
import { isEditingNameTag, wireNameTag } from './side/nameTag';
import { onRecordingKey, recordingPauseHotkey, stopRecording, wirePauseHotkey } from './side/pauseHotkey';
import { loadPlus, wirePlus } from './side/plus';
import { wireDisplaySelect } from './side/petStatus';
import { syncClockFormat, wireReminders } from './side/reminderList';
import { startRemoteList } from './side/remoteList';
import { applySettingsPatch } from './side/save';
import { wireSkinList } from './side/skinList';
import { wireSlackOff } from './side/slackOff';
import { wireSliders } from './side/sliders';
import { markReady, ready, resolvedBackendLocale, setSyncUI, settings, syncUI } from './side/state';
import { drawMenu } from './side/sync';
import { activeTab, closeMenu, flushDrags, switchTab } from './side/tabs';
import type { AppSettings } from './side/types';

/** The parts of the page that depend only on the platform and the app's version. */
function prepareFooter(): void {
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
}

function wireSelect(id: string, patch: (value: string) => Partial<AppSettings>): void {
  const select = document.getElementById(id) as HTMLSelectElement | null;
  select?.addEventListener('change', () => {
    void ready.then(() => {
      void applySettingsPatch(patch(select.value));
    });
  });
}

// Browser accelerator blocker (macOS WKWebView lacks Windows SetAreBrowserAcceleratorKeysEnabled)
function blockBrowserKeys(e: KeyboardEvent): void {
  if (recordingPauseHotkey) return;
  const k = e.key.toLowerCase();
  const mod = e.ctrlKey || e.metaKey;
  const isReload = e.key === 'F5' || (mod && k === 'r');
  const isBrowserChrome = mod && (k === 'p' || k === 'f' || k === 'g' || k === '+' || k === '-' || k === '=' || k === '0');
  const isHistoryNav = e.altKey && !mod && (e.key === 'ArrowLeft' || e.key === 'ArrowRight');
  if (isReload || isBrowserChrome || isHistoryNav) {
    e.preventDefault();
  }
}

function wireWindow(): void {
  window.addEventListener('blur', () => {
    flushDrags();
    stopRecording();
  });
  window.addEventListener('keydown', blockBrowserKeys, true);
  window.addEventListener('keydown', (e) => {
    if (recordingPauseHotkey) {
      onRecordingKey(e);
      return;
    }
    if (e.key === 'Escape' && !e.isComposing && !isEditingNameTag()) closeMenu();
  });
}

async function bootstrap(): Promise<void> {
  setSyncUI(drawMenu);
  prepareFooter();
  void syncClockFormat();

  document.getElementById('btn-open-customize')?.addEventListener('click', () => switchTab('customize'));
  wireClicks();
  wireSelect('hat-select', (hat) => ({ hat }));
  wireSelect('cape-hem-select', (capeHem) => ({ capeHem }));
  wireSelect('cape-select', (capePattern) => ({ capePattern }));
  wireSelect('music-box-select', (musicBoxType) => ({ musicBoxType }));
  wireSelect('lang-select', (language) => ({ language: normalizeLanguageSetting(language) }));
  wireDisplaySelect();
  wireNameTag();
  wireSlackOff();
  wirePlus();

  let inTauri = true;
  try {
    await Promise.all([loadState(), loadPlus()]);
  } catch (err) {
    inTauri = false;
    console.warn('Running menu outside Tauri IPC:', err);
    useQuerySettings();
  }
  await setActiveLocaleAsync(settings.language, resolvedBackendLocale);
  onLocaleLoaded(() => {
    syncUI();
  });
  syncUI();
  switchTab(activeTab);
  markReady();

  wireSkinList();
  if (inTauri) await loadInputStatus();
  document.getElementById('btn-close-menu')?.addEventListener('click', () => closeMenu());
  wirePauseHotkey();
  wireWindow();
  wireSliders();
  wireReminders();

  if (!inTauri) return;
  await startRemoteList();
  await listenForChanges();
}

void bootstrap();
