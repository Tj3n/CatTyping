// The name tag rows of the Looks tab: the switch, the name field and the tag's material.
import {
  NAME_TAG_KEY,
  migrateNameTags,
  normalizeNeckwear,
  resolveCatNameTagEntry,
  sanitizeTagName,
  type CatNameTagEntry,
  type CatNameTagMap,
  type Neckwear,
} from '../../cat/catNameTag';
import { shownNeckwear } from '../plusLocks';
import { plusState } from './plus';
import { applySettingsPatch } from './save';
import { catList, ready, settings } from './state';
import type { AppSettings } from './types';

const nameTagSwitch = document.querySelector<HTMLInputElement>('#nametag-enabled');
const nameTagRowEl = document.getElementById('nametag-row') as HTMLDivElement | null;
const nameTagInputEl = document.getElementById('nametag-input') as HTMLInputElement | null;
const nameTagClearBtnEl = document.getElementById('nametag-clear-btn') as HTMLButtonElement | null;
const nameTagMatRowEl = document.getElementById('nametag-mat-row') as HTMLDivElement | null;

let nameTagComposing = false;
let nameTagDebounceTimer: number | null = null;

/** The cat's one name tag entry (before the pet window's startup migration: what the active cat showed). */
export function activeNameTagEntry(): CatNameTagEntry {
  const activeCat = catList.find((c) => c.id === settings.catBreed) ?? catList[0];
  return resolveCatNameTagEntry(NAME_TAG_KEY, migrateNameTags(settings.catNameTags, settings.catBreed || 'black', activeCat));
}

/** The user is in the name field: Escape belongs to it, not to the menu. */
export function isEditingNameTag(): boolean {
  return nameTagComposing || document.activeElement === nameTagInputEl;
}

/** Forgets a name typed but not saved yet. */
export function dropNameTagEdit(): void {
  nameTagComposing = false;
  if (nameTagDebounceTimer !== null) {
    window.clearTimeout(nameTagDebounceTimer);
    nameTagDebounceTimer = null;
  }
}

export function syncNameTagUI(neckwear: Neckwear): void {
  const activeTagEntry = activeNameTagEntry();
  if (nameTagSwitch) nameTagSwitch.checked = !activeTagEntry.hidden;
  if (nameTagInputEl?.parentElement) nameTagInputEl.parentElement.hidden = !!activeTagEntry.hidden;
  if (nameTagRowEl) {
    nameTagRowEl.classList.toggle('hidden', neckwear === 'scarf' || neckwear === 'cape');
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
      !!activeTagEntry.hidden || activeTagEntry.name.length === 0 || neckwear !== 'collar',
    );
  }
  document.querySelectorAll<HTMLButtonElement>('[data-tagmat]').forEach((btn) => {
    const isActive = btn.dataset.tagmat === activeTagEntry.material;
    btn.classList.toggle('active', isActive);
    btn.setAttribute('aria-checked', isActive ? 'true' : 'false');
  });
}

function commitNameTagInput(immediate: boolean): void {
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
    const nextTags: CatNameTagMap = {
      ...(settings.catNameTags ?? {}),
      [NAME_TAG_KEY]: { ...curEntry, name: clean },
    };
    const patch: Partial<AppSettings> = { catNameTags: nextTags };
    if (clean.length > 0 && shownNeckwear(normalizeNeckwear(settings.neckwear), plusState.unlocked) === 'none') {
      patch.neckwear = 'collar';
    }
    void ready.then(() => applySettingsPatch(patch));
  };
  if (immediate) {
    flush();
  } else {
    nameTagDebounceTimer = window.setTimeout(flush, 150);
  }
}

function wireNameTagInput(): void {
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
}

export function wireNameTag(): void {
  nameTagSwitch?.addEventListener('change', () => {
    const hidden = !nameTagSwitch.checked;
    void ready.then(() => {
      return applySettingsPatch({
        catNameTags: { ...settings.catNameTags, [NAME_TAG_KEY]: { ...activeNameTagEntry(), hidden } },
      });
    });
  });

  wireNameTagInput();

  if (nameTagClearBtnEl) {
    nameTagClearBtnEl.addEventListener('click', (e) => {
      e.stopPropagation();
      dropNameTagEdit();
      if (nameTagInputEl) {
        nameTagInputEl.value = '';
      }
      const curEntry = activeNameTagEntry();
      void ready.then(() =>
        applySettingsPatch({
          catNameTags: {
            ...(settings.catNameTags ?? {}),
            [NAME_TAG_KEY]: { ...curEntry, name: '' },
          },
        }),
      );
    });
  }
}
