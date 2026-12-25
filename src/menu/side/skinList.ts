// The Looks tab's list of looks: the model coats, then the custom skins with rename and delete.
import { invoke } from '@tauri-apps/api/core';
import type { CatSkinConfig } from '../../cat/catSkins';
import { MODEL_COATS, coat3dLabelKey } from '../../cat3d/modelCoats';
import { skinAccent, skinFur, textOn } from '../../cat3d/skinColors';
import { t } from '../../i18n';
import { catList, setCatList, settings } from './state';

const BREED_COLLAPSED_STORAGE_KEY = 'kurocat_breed_collapsed';

const breedCardEl = document.getElementById('breed-card') as HTMLElement | null;
const btnBreedCollapseEl = document.getElementById('btn-breed-collapse') as HTMLButtonElement | null;
const breedActivePreviewEl = document.getElementById('breed-active-preview') as HTMLSpanElement | null;
const breedPillsEl = document.getElementById('breed-pills') as HTMLDivElement;
const breedCountEl = document.getElementById('breed-count') as HTMLSpanElement | null;

function loadBreedCollapsed(): boolean {
  try {
    return window.localStorage.getItem(BREED_COLLAPSED_STORAGE_KEY) === '1';
  } catch {
    return false;
  }
}

function saveBreedCollapsed(collapsed: boolean): void {
  try {
    window.localStorage.setItem(BREED_COLLAPSED_STORAGE_KEY, collapsed ? '1' : '0');
  } catch {
    // ignore storage errors
  }
}

let breedCollapsed = loadBreedCollapsed();
let shouldScrollActiveBreed = true;

let renamingSkinId: string | null = null;
let renameDraft = '';
let renameError = '';
let confirmDeleteSkinId: string | null = null;
let confirmDeleteTimer: number | null = null;

export function setBreedCollapsed(collapsed: boolean): void {
  breedCollapsed = collapsed;
}

// The model's coat chosen in the menu; a missing or unknown id counts as the first one, tuxedo.
export function activeModelCoat() {
  return MODEL_COATS.find((c) => c.id === settings.coat3d) ?? MODEL_COATS[0];
}

// Custom skins (cats.json entries that are not built-in), in file order.
function customSkins(): CatSkinConfig[] {
  return catList.filter((c) => c.builtin === false);
}

// The custom skin showing: coat3d "skin" and catBreed a custom skin. A missing one draws the tuxedo.
export function activeCustomSkin(): CatSkinConfig | undefined {
  return settings.coat3d === 'skin' ? customSkins().find((c) => c.id === settings.catBreed) : undefined;
}

function renderBreedHead(customCount: number, activeName: string): void {
  if (breedCountEl) {
    breedCountEl.textContent = String(MODEL_COATS.length + customCount);
  }
  if (breedCardEl) {
    breedCardEl.classList.toggle('is-collapsed', breedCollapsed);
  }
  if (btnBreedCollapseEl) {
    btnBreedCollapseEl.setAttribute('aria-expanded', breedCollapsed ? 'false' : 'true');
  }

  if (breedActivePreviewEl) {
    breedActivePreviewEl.textContent = activeName;
    breedActivePreviewEl.classList.toggle('hidden', !breedCollapsed);
  }
}

function coatPill(coat: (typeof MODEL_COATS)[number]): HTMLButtonElement {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = 'breed-pill';
  btn.dataset.coat3d = coat.id;
  const label = t(coat3dLabelKey(coat.id));
  btn.title = label;

  const swatch = document.createElement('span');
  swatch.className = 'breed-swatch';
  swatch.style.background = coat.fur;
  btn.appendChild(swatch);

  const text = document.createElement('span');
  text.className = 'breed-pill-label';
  text.textContent = label;
  btn.appendChild(text);

  btn.style.setProperty('--pill-accent', coat.eye);
  return btn;
}

function skinPill(skin: CatSkinConfig): HTMLElement {
  // A div, not a button: the pick, rename and delete buttons sit side by side inside it.
  const pill = document.createElement('div');
  pill.className = 'breed-pill skin-pill';
  pill.dataset.skin = skin.id;
  const accent = skinAccent(skin);
  pill.style.setProperty('--pill-accent', accent);
  pill.style.setProperty('--pill-text', textOn(accent));

  const pick = document.createElement('button');
  pick.type = 'button';
  pick.className = 'skin-pick';
  pick.title = skin.name;
  const swatch = document.createElement('span');
  swatch.className = 'breed-swatch';
  swatch.style.background = skinFur(skin);
  const text = document.createElement('span');
  text.className = 'breed-pill-label';
  text.textContent = skin.name;
  pick.append(swatch, text);

  const rename = document.createElement('button');
  rename.type = 'button';
  rename.className = 'skin-action';
  rename.dataset.skinRename = skin.id;
  rename.textContent = '✎';
  rename.title = t('menu.skin_rename');
  rename.setAttribute('aria-label', `${t('menu.skin_rename')} ${skin.name}`);

  const del = document.createElement('button');
  del.type = 'button';
  const confirming = confirmDeleteSkinId === skin.id;
  del.className = confirming ? 'skin-action is-confirm' : 'skin-action';
  del.dataset.skinDelete = skin.id;
  del.textContent = confirming ? t('menu.skin_delete_confirm') : '×';
  del.title = t(confirming ? 'menu.skin_delete_confirm' : 'menu.skin_delete');
  del.setAttribute('aria-label', `${del.title} ${skin.name}`);

  pill.append(pick, rename, del);
  pill.classList.toggle('is-confirming', confirming);
  return pill;
}

export function renderBreedPills(): void {
  if (!breedPillsEl) return;

  const customs = customSkins();
  if (renamingSkinId && !customs.some((c) => c.id === renamingSkinId)) renamingSkinId = null;
  const activeSkin = activeCustomSkin();
  const activeCoat = activeSkin ? null : activeModelCoat();
  renderBreedHead(customs.length, activeSkin?.name ?? t(coat3dLabelKey(activeCoat!.id)));

  // Re-rendering while the user types in the rename field would take its focus away.
  if (document.activeElement?.id === 'skin-rename-input') return;

  breedPillsEl.innerHTML = '';

  let activeBtn: HTMLElement | null = null;
  for (const coat of MODEL_COATS) {
    const btn = coatPill(coat);
    const isActiveCoat = coat.id === activeCoat?.id;
    btn.classList.toggle('active', isActiveCoat);
    if (isActiveCoat) activeBtn = btn;
    breedPillsEl.appendChild(btn);
  }

  if (customs.length > 0) {
    const divider = document.createElement('div');
    divider.className = 'breed-divider';
    breedPillsEl.appendChild(divider);
  }

  for (const skin of customs) {
    if (skin.id === renamingSkinId) {
      breedPillsEl.appendChild(renderSkinRenameRow(skin));
      continue;
    }
    const pill = skinPill(skin);
    const isActive = skin.id === activeSkin?.id;
    pill.classList.toggle('active', isActive);
    if (isActive) activeBtn = pill;
    breedPillsEl.appendChild(pill);
  }

  if (!breedCollapsed && shouldScrollActiveBreed && activeBtn) {
    shouldScrollActiveBreed = false;
    requestAnimationFrame(() => {
      activeBtn?.scrollIntoView({ block: 'nearest' });
    });
  }
}

// The inline rename field that stands in for a custom pill: Enter or OK saves, Escape or Cancel closes.
function renderSkinRenameRow(skin: CatSkinConfig): HTMLElement {
  const row = document.createElement('div');
  row.className = 'skin-rename';
  const input = document.createElement('input');
  input.id = 'skin-rename-input';
  input.type = 'text';
  input.maxLength = 24;
  input.value = renameDraft;
  input.setAttribute('aria-label', `${t('menu.skin_rename')} ${skin.name}`);
  input.addEventListener('input', () => {
    renameDraft = input.value;
  });
  input.addEventListener('keydown', (e) => {
    if (e.isComposing) return;
    if (e.key === 'Enter') {
      e.preventDefault();
      void submitSkinRename();
    } else if (e.key === 'Escape') {
      // Keep Escape from closing the menu window.
      e.preventDefault();
      e.stopPropagation();
      cancelSkinRename();
    }
  });
  const ok = document.createElement('button');
  ok.type = 'button';
  ok.className = 'skin-rename-btn is-primary';
  ok.dataset.skinRenameOk = skin.id;
  ok.textContent = t('menu.skin_rename_ok');
  const cancel = document.createElement('button');
  cancel.type = 'button';
  cancel.className = 'skin-rename-btn';
  cancel.dataset.skinRenameCancel = skin.id;
  cancel.textContent = t('menu.skin_cancel');
  const error = document.createElement('div');
  error.className = 'skin-rename-error';
  error.id = 'skin-rename-error';
  error.setAttribute('role', 'alert');
  error.textContent = renameError;
  input.setAttribute('aria-describedby', error.id);
  row.append(input, ok, cancel, error);
  return row;
}

export function cancelSkinRename(): void {
  renamingSkinId = null;
  (document.activeElement as HTMLElement | null)?.blur();
  renderBreedPills();
}

export async function submitSkinRename(): Promise<void> {
  const id = renamingSkinId;
  if (!id) return;
  const showError = (msg: string) => {
    renameError = msg;
    const errorEl = document.getElementById('skin-rename-error');
    if (errorEl) errorEl.textContent = msg;
  };
  const name = renameDraft.trim();
  if (name.length < 1 || name.length > 24) {
    showError(t('menu.skin_name_invalid'));
    return;
  }
  try {
    const saved = await invoke<CatSkinConfig>('rename_custom_skin', { id, name });
    setCatList(catList.map((c) => (c.id === saved.id ? saved : c)));
    if (renamingSkinId === id) cancelSkinRename();
  } catch (err) {
    showError(String(err));
  }
}

export function startSkinRename(id: string): void {
  renamingSkinId = id;
  renameDraft = catList.find((c) => c.id === id)?.name ?? '';
  renameError = '';
  confirmDeleteSkinId = null;
  (document.activeElement as HTMLElement | null)?.blur();
  renderBreedPills();
  const input = document.getElementById('skin-rename-input') as HTMLInputElement | null;
  input?.focus();
  input?.select();
}

// First click arms the × for 3 s ("Delete?"); a second click deletes.
export function onSkinDeleteClick(id: string): void {
  if (confirmDeleteTimer !== null) {
    window.clearTimeout(confirmDeleteTimer);
    confirmDeleteTimer = null;
  }
  if (confirmDeleteSkinId === id) {
    confirmDeleteSkinId = null;
    void invoke('delete_custom_skin', { id }).catch((err) => console.error('Failed to delete skin:', err));
    return;
  }
  confirmDeleteSkinId = id;
  confirmDeleteTimer = window.setTimeout(() => {
    confirmDeleteTimer = null;
    confirmDeleteSkinId = null;
    renderBreedPills();
  }, 3000);
  renderBreedPills();
  // The render replaced the button; keep keyboard focus on it.
  breedPillsEl?.querySelector<HTMLButtonElement>(`[data-skin-delete="${CSS.escape(id)}"]`)?.focus();
}

export function wireSkinList(): void {
  if (btnBreedCollapseEl) {
    btnBreedCollapseEl.addEventListener('click', (e) => {
      e.stopPropagation();
      breedCollapsed = !breedCollapsed;
      saveBreedCollapsed(breedCollapsed);
      if (!breedCollapsed) {
        shouldScrollActiveBreed = true;
      }
      renderBreedPills();
    });
  }
}
