// CatTyping+ in the menu (K112): the locked items greyed out, and the card with the license key.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { t } from '../../i18n';
import type { PlusState } from '../plusLocks';
import { syncUI } from './state';
import { customize, switchTab } from './tabs';

export let plusState: PlusState = { available: false, unlocked: false, status: 'none' };

export function setPlusState(next: PlusState): void {
  plusState = next;
}

/** The hats that need no key: the options without data-plus. */
export const FREE_HATS = [...document.querySelectorAll<HTMLOptionElement>('#hat-select option:not([data-plus])')].map((o) => o.value);

const cardEl = document.getElementById('plus-card') as HTMLElement;
const textEl = document.getElementById('plus-text') as HTMLElement;
const keyRowEl = document.getElementById('plus-key-row') as HTMLElement;
const keyEl = document.getElementById('plus-key') as HTMLInputElement;
const aboutEl = document.getElementById('about-plus') as HTMLElement;
const messageEl = document.getElementById('plus-message') as HTMLElement;
const buttonEl = (id: string) => document.getElementById(id) as HTMLButtonElement;
const badgeEls = document.querySelectorAll<HTMLButtonElement>('.plus-badge');
const activateEl = buttonEl('plus-activate');
const buyEl = buttonEl('plus-buy');
const bannerEl = document.getElementById('plus-banner') as HTMLElement;
const removeEl = buttonEl('plus-remove');
const stepKeyEl = document.getElementById('plus-step-key') as HTMLElement;

/** The Customize tab: while locked one cover lies over all of it. */
const coverEl = document.querySelector<HTMLElement>('.plus-cover')!;

let busy = false;
/** The error shown, as its locale key. */
let error = '';

const ERRORS: Record<string, string> = { unknown: 'menu.plus_err_unknown', refused: 'menu.plus_err_refused' };

async function run(command: string, args?: Record<string, unknown>): Promise<void> {
  if (busy) return;
  busy = true;
  error = '';
  syncPlus();
  try {
    plusState = await invoke<PlusState>(command, args);
    keyEl.value = '';
  } catch (err) {
    error = ERRORS[String(err)] ?? 'menu.plus_err_offline';
  } finally {
    busy = false;
    syncUI();
  }
}

function activate(): void {
  const key = keyEl.value.trim();
  if (key) void run('plus_activate', { key });
  else keyEl.focus();
}

export async function loadPlus(): Promise<void> {
  // Listening first: a change between the two would be missed the other way round.
  await listen<PlusState>('plus-state', (ev) => {
    plusState = ev.payload;
    syncUI();
  });
  plusState = await invoke<PlusState>('plus_state');
}

function openCard(): void {
  switchTab('system');
  if (plusState.available) keyEl.focus();
  else document.querySelector<HTMLElement>('[data-tab="system"]')?.focus();
}

function buy(): void {
  void invoke('plus_buy').catch(() => {});
}

/** `inert` keeps the keyboard and screen readers out of what the cover hides. */
function syncCover(locked: boolean): void {
  if (locked === coverEl.hidden) customize.forget();
  coverEl.hidden = !locked;
  for (const el of coverEl.parentElement!.children) {
    if (el !== coverEl) (el as HTMLElement).inert = locked;
  }
}

export function wirePlus(): void {
  badgeEls.forEach((el) => el.addEventListener('click', openCard));
  coverEl.querySelector('button')!.addEventListener('click', openCard);
  activateEl.addEventListener('click', activate);
  keyEl.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && !e.isComposing) activate();
  });
  buyEl.addEventListener('click', buy);
  buttonEl('plus-unlock').addEventListener('click', () => {
    openCard();
    buy();
  });
  buttonEl('plus-open-card').addEventListener('click', openCard);
  removeEl.addEventListener('click', () => void run('plus_remove'));
}

const NOTES: Partial<Record<PlusState['status'], string>> = { refused: 'menu.plus_refused_note', stale: 'menu.plus_stale_note' };

function cardText(): string {
  if (!plusState.available) return t('menu.plus_source_build');
  if (plusState.unlocked) return t('menu.plus_on');
  return t(NOTES[plusState.status] ?? 'menu.plus_desc');
}

export function syncPlus(): void {
  const { available, unlocked, status } = plusState;
  document.querySelectorAll<HTMLOptionElement | HTMLButtonElement | HTMLSelectElement>('[data-plus]').forEach((el) => {
    el.disabled = !unlocked;
    const own = el.dataset.i18nTitle;
    // An emotion's title is its hotkey, set just before (syncShortcutLabels).
    if (unlocked && el.dataset.hotkey) return;
    el.title = unlocked ? (own ? t(own) : '') : t('menu.plus_locked_tip');
  });
  badgeEls.forEach((el) => (el.hidden = unlocked));
  syncCover(!unlocked);

  const asksKey = available && !unlocked;
  cardEl.setAttribute('aria-busy', String(busy));
  textEl.textContent = cardText();
  aboutEl.hidden = !available;
  keyRowEl.hidden = !asksKey;
  // A waiting key is paid for already.
  const sells = asksKey && status !== 'stale';
  buyEl.hidden = !sells;
  bannerEl.classList.toggle('hidden', !sells);
  // Only the words around the link change, so it keeps its focus.
  const [before, after] = t('menu.plus_step_3').split('{tab}');
  stepKeyEl.firstChild!.nodeValue = before;
  stepKeyEl.lastChild!.nodeValue = after;
  removeEl.hidden = !unlocked;
  messageEl.textContent = error ? t(error) : '';
  for (const el of [keyEl, activateEl, removeEl]) el.disabled = busy;
}
