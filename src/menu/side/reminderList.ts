// The Reminders tab: the list, its edits and when it may be drawn again.
import { invoke } from '@tauri-apps/api/core';
import { isMacPlatform, t } from '../../i18n';
import {
  MAX_REMINDERS,
  anchorFor,
  clampName,
  defaultReminders,
  isRepeatUnit,
  newReminderId,
  normalizeEvery,
  normalizeGrace,
  parseYmd,
  reminderLabel,
  toHhmm,
  type Reminder,
} from '../../reminders/reminders';
import { reminderRow } from './reminderRow';
import { applySettingsPatch } from './save';
import { settings } from './state';

/** macOS: the clock shows AM/PM. Read again each time the menu opens, the setting can change. */
let clock12h = false;
let reminderRenderQueued = false;
let reminderRenderSkipped = false;
let focusReminderId: string | null = null;

// K57 reminders: missing from the settings file means the two ready-made rows, saved on the first edit.
function reminderList(): Reminder[] {
  return Array.isArray(settings.reminders) ? settings.reminders : defaultReminders();
}

/** Every row edit: apply the change, clear the row's missed mark, save the whole list. What passed before it is done. */
function editReminder(id: string, change: (r: Reminder) => Partial<Reminder>): void {
  const next = reminderList().map((r) => (r.id === id ? { ...r, ...change(r), missed: false, doneAt: Date.now() } : r));
  void applySettingsPatch({ reminders: next });
}

function addReminder(): void {
  const list = reminderList();
  if (list.length >= MAX_REMINDERS) return;
  const at = new Date();
  at.setHours(at.getHours() + 1, 0, 0, 0);
  const id = newReminderId();
  focusReminderId = id;
  void applySettingsPatch({
    reminders: [...list, { id, name: '', at: at.getTime(), repeat: null, enabled: true, missed: false, doneAt: 0 }],
  });
}

/** Keeps a name input within NAME_MAX code points as the user types, the caret where it was. */
function clampReminderNameInput(el: EventTarget | null): void {
  if (!(el instanceof HTMLInputElement) || !el.classList.contains('reminder-name')) return;
  const clamped = clampName(el.value);
  if (clamped === el.value) return;
  const caret = Math.min(el.selectionStart ?? clamped.length, clamped.length);
  el.value = clamped;
  el.setSelectionRange(caret, caret);
}

function onReminderChange(el: HTMLInputElement | HTMLSelectElement, id: string): void {
  if (el.classList.contains('reminder-name')) {
    const name = clampName(el.value).trim();
    // A ready-made name left as shown stays '' so it keeps following the menu language.
    editReminder(id, (r) => ({ name: name === reminderLabel({ ...r, name: '' }, t) ? '' : name }));
  } else if (el.classList.contains('reminder-time')) {
    editReminder(id, (r) => ({ at: anchorFor(el.value, r.repeat !== null, new Date(), new Date(r.at)) ?? r.at }));
  } else if (el.classList.contains('reminder-date')) {
    const day = parseYmd(el.value);
    editReminder(id, (r) => ({ at: (day && anchorFor(toHhmm(r.at), r.repeat !== null, new Date(), day)) ?? r.at }));
  } else if (el instanceof HTMLInputElement && el.classList.contains('reminder-every')) {
    const n = el.valueAsNumber;
    editReminder(id, (r) =>
      r.repeat && Number.isFinite(n) ? { repeat: { ...r.repeat, every: normalizeEvery(n, r.repeat.unit) } } : {},
    );
  } else if (el.classList.contains('reminder-unit') && isRepeatUnit(el.value)) {
    const unit = el.value;
    editReminder(id, (r) => (r.repeat ? { repeat: { unit, every: normalizeEvery(r.repeat.every, unit) } } : {}));
    el.blur();
  }
}

const graceEl = document.getElementById('reminder-grace') as HTMLInputElement | null;

/** The grace minutes as saved; left alone while the user types there. */
export function syncGrace(): void {
  if (graceEl && document.activeElement !== graceEl) graceEl.value = String(normalizeGrace(settings.reminderGraceMinutes));
}

/** An empty or unreadable number goes back to the saved one. */
function onGraceChange(el: HTMLInputElement): void {
  const minutes = normalizeGrace(Number.isFinite(el.valueAsNumber) ? el.valueAsNumber : settings.reminderGraceMinutes);
  el.value = String(minutes);
  void applySettingsPatch({ reminderGraceMinutes: minutes });
}

export async function syncClockFormat(): Promise<void> {
  if (!isMacPlatform()) return;
  const next = await invoke<boolean>('clock_uses_12h').catch(() => false);
  if (next === clock12h) return;
  clock12h = next;
  renderReminders();
}

/**
 * Rebuilds the reminder rows on the next task, once focus has moved: a save fired by leaving one field
 * must not swap out the field or button the user is moving to.
 */
export function renderReminders(): void {
  const addBtn = document.getElementById('btn-reminder-add') as HTMLButtonElement | null;
  if (addBtn) addBtn.disabled = reminderList().length >= MAX_REMINDERS;
  if (reminderRenderQueued) return;
  reminderRenderQueued = true;
  setTimeout(() => {
    reminderRenderQueued = false;
    const list = document.getElementById('reminder-list');
    if (!list) return;
    // Don't rebuild under the user's typing or a press on a row (focusout and pointerup render again).
    const active = document.activeElement;
    const editing = list.contains(active) && (active instanceof HTMLInputElement || active instanceof HTMLSelectElement);
    reminderRenderSkipped = editing || list.matches(':active');
    if (reminderRenderSkipped) return;
    list.replaceChildren(...reminderList().map((r) => reminderRow(r, clock12h)));
    if (focusReminderId) {
      const input = list.querySelector<HTMLInputElement>(`.reminder-name[data-rid="${CSS.escape(focusReminderId)}"]`);
      focusReminderId = null;
      input?.focus();
      input?.select();
    }
  }, 0);
}

/** A click on one of this list's buttons; false when `action` is not one of them. */
export function onReminderAction(action: string | undefined, rid: string | undefined): boolean {
  switch (action) {
    case 'reminder-add':
      addReminder();
      return true;
    case 'reminder-repeat':
      if (rid) {
        editReminder(rid, (r) => {
          const repeatOn = r.repeat === null;
          return {
            repeat: repeatOn ? { every: 1, unit: 'day' } : null,
            at: anchorFor(toHhmm(r.at), repeatOn, new Date(), new Date(r.at)) ?? r.at,
          };
        });
      }
      return true;
    case 'reminder-toggle':
      if (rid) {
        // A one-time reminder switched back on after its time moves to the next time the clock reads it.
        editReminder(rid, (r) => ({
          enabled: !r.enabled,
          at: !r.enabled && r.repeat === null && r.at <= Date.now() ? (anchorFor(toHhmm(r.at), false) ?? r.at) : r.at,
        }));
      }
      return true;
    case 'reminder-remove':
      void applySettingsPatch({ reminders: reminderList().filter((r) => r.id !== rid) });
      return true;
    default:
      return false;
  }
}

export function wireReminders(): void {
  graceEl?.addEventListener('change', () => onGraceChange(graceEl));
  graceEl?.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') graceEl.blur();
  });
  const reminderListEl = document.getElementById('reminder-list');
  reminderListEl?.addEventListener('change', (e) => {
    const el = e.target;
    if ((el instanceof HTMLInputElement || el instanceof HTMLSelectElement) && el.dataset.rid) {
      onReminderChange(el, el.dataset.rid);
    }
  });
  reminderListEl?.addEventListener('input', (e) => {
    if (!(e as InputEvent).isComposing) clampReminderNameInput(e.target);
  });
  // A click selects the whole time, so typing replaces it; after the click has placed its caret.
  reminderListEl?.addEventListener('focusin', (e) => {
    const el = e.target;
    if (el instanceof HTMLInputElement && el.type === 'text' && el.classList.contains('reminder-time')) {
      setTimeout(() => el.select(), 0);
    }
  });
  reminderListEl?.addEventListener('compositionend', (e) => clampReminderNameInput(e.target));
  reminderListEl?.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && !e.isComposing && e.target instanceof HTMLInputElement) e.target.blur();
  });
  // A rebuild skipped while the user typed or pressed runs once they are done.
  const renderSkippedReminders = () => {
    if (reminderRenderSkipped) renderReminders();
  };
  reminderListEl?.addEventListener('focusout', renderSkippedReminders);
  window.addEventListener('pointerup', renderSkippedReminders);
  // A hidden menu keeps its focused field: leave it, so the row shows the saved time and the next click selects it all.
  window.addEventListener('blur', () => {
    const el = document.activeElement;
    if (el instanceof HTMLInputElement && el.type === 'text' && reminderListEl?.contains(el)) el.blur();
  });
}
