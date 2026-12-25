// The pet's own state in the menu: shown, hidden or paused, and which display it stays on.
import { invoke } from '@tauri-apps/api/core';
import { t } from '../../i18n';
import { setToggleSwitch } from './controls';
import { ready } from './state';
import type { DisplaySelectorState, PetRuntimeStatus } from './types';

const petStatusBannerEl = document.getElementById('pet-status-banner') as HTMLDivElement | null;
const petStatusTextEl = document.getElementById('pet-status-text') as HTMLSpanElement | null;
const btnPetStatusRestoreEl = document.getElementById('btn-pet-status-restore') as HTMLButtonElement | null;
const displaySelectRowEl = document.getElementById('display-select-row') as HTMLDivElement | null;
const displaySelectEl = document.getElementById('display-select') as HTMLSelectElement | null;

export let petRuntimeStatus: PetRuntimeStatus = { visible: true, pausedGuard: false };
export let displaySelectorState: DisplaySelectorState = {
  supported: false,
  selectedId: null,
  displays: [],
};

export function setPetRuntime(next: PetRuntimeStatus): void {
  petRuntimeStatus = next;
}

export function setDisplays(next: DisplaySelectorState): void {
  displaySelectorState = next;
}

export function syncPetRuntimeUI(): void {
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

export function syncDisplaySelectorUI(): void {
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

function showPetRuntime(next: PetRuntimeStatus): void {
  petRuntimeStatus = next;
  syncPetRuntimeUI();
}

/** A click on one of these switches; false when `action` is not one of them. */
export function onPetStatusAction(action: string | undefined): boolean {
  switch (action) {
    case 'restore-pet-status':
      void invoke<PetRuntimeStatus>('set_pet_visible_from_menu', { visible: true }).then(showPetRuntime).catch(() => {});
      return true;
    case 'toggle-pet-visible': {
      const currentlyVisible = petRuntimeStatus.visible && !petRuntimeStatus.pausedGuard;
      void invoke<PetRuntimeStatus>('set_pet_visible_from_menu', { visible: !currentlyVisible })
        .then(showPetRuntime)
        .catch(() => {});
      return true;
    }
    case 'toggle-pause-guard':
      void invoke<PetRuntimeStatus>('toggle_pause_guard_from_menu').then(showPetRuntime).catch(() => {});
      return true;
    default:
      return false;
  }
}

export function onPetVisibility(visible: boolean): void {
  showPetRuntime({ ...petRuntimeStatus, visible });
}

export function onPauseGuard(paused: boolean): void {
  showPetRuntime({
    ...petRuntimeStatus,
    pausedGuard: paused,
    visible: paused ? false : petRuntimeStatus.visible,
  });
}

/** Asks for the displays again: the one in the settings has changed. */
export function reloadDisplays(): void {
  void invoke<DisplaySelectorState>('get_display_selector_state')
    .then((next) => {
      displaySelectorState = next;
      syncDisplaySelectorUI();
    })
    .catch(() => {});
}

export function wireDisplaySelect(): void {
  if (displaySelectEl) {
    displaySelectEl.addEventListener('change', () => {
      syncDisplaySelectTooltip();
      const nextId = displaySelectEl.value || null;
      void ready.then(() =>
        invoke<DisplaySelectorState>('select_display_from_menu', { displayId: nextId })
          .then((next) => {
            displaySelectorState = next;
            syncDisplaySelectorUI();
          })
          .catch(() => {}),
      );
    });
  }
}
