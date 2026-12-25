// One row of the reminder list.
import { isMacPlatform, t } from '../../i18n';
import { REPEAT_UNITS, formatClock, normalizeEvery, reminderLabel, toHhmm, toYmd, type Reminder } from '../../reminders/reminders';

const REMINDER_REPEAT_ICON =
  '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M17 2l4 4-4 4"></path><path d="M3 11V10a4 4 0 0 1 4-4h14"></path><path d="M7 22l-4-4 4-4"></path><path d="M21 13v1a4 4 0 0 1-4 4H3"></path></svg>';
const REMINDER_TRASH_ICON =
  '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 6h18"></path><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"></path><path d="M10 11v6M14 11v6"></path><path d="M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2"></path></svg>';

type RowPart = <K extends keyof HTMLElementTagNameMap>(tag: K, className: string) => HTMLElementTagNameMap[K];

/** An element of the row that edits reminder `id`. */
function rowPart<K extends keyof HTMLElementTagNameMap>(id: string, tag: K, className: string): HTMLElementTagNameMap[K] {
  const el = document.createElement(tag);
  el.className = className;
  el.dataset.rid = id;
  return el;
}

function timeField(r: Reminder, label: string, clock12h: boolean, mk: RowPart): HTMLInputElement {
  const time = mk('input', 'reminder-time');
  if (isMacPlatform()) {
    // WebKit's time field shows no AM/PM, ignores ":" and types minutes over the hour: "14:30" became 23:00.
    time.type = 'text';
    time.classList.toggle('is-12h', clock12h);
    time.value = formatClock(r.at, clock12h);
  } else {
    time.type = 'time';
    time.value = toHhmm(r.at);
  }
  time.setAttribute('aria-label', label);
  return time;
}

function repeatGroup(repeat: NonNullable<Reminder['repeat']>, mk: RowPart): HTMLElement {
  const group = document.createElement('span');
  group.className = 'reminder-repeat-group';
  const everyLabel = document.createElement('span');
  everyLabel.className = 'reminder-every-label';
  everyLabel.textContent = t('menu.reminder_every');
  const every = mk('input', 'reminder-every');
  every.type = 'number';
  // normalizeEvery clamps to the unit's range, so its ends are the field's min and max.
  every.min = String(normalizeEvery(0, repeat.unit));
  every.max = String(normalizeEvery(Number.MAX_SAFE_INTEGER, repeat.unit));
  every.step = '1';
  every.value = String(repeat.every);
  every.setAttribute('aria-label', t('menu.reminder_every'));
  const unit = mk('select', 'reminder-unit');
  unit.append(
    ...REPEAT_UNITS.map((u) => {
      const opt = document.createElement('option');
      opt.value = u;
      opt.textContent = t(`menu.reminder_unit_${u}`);
      return opt;
    }),
  );
  unit.value = repeat.unit;
  group.append(everyLabel, every, unit);
  return group;
}

/** `clock12h`: the time reads with AM/PM (macOS). */
export function reminderRow(r: Reminder, clock12h: boolean): HTMLLIElement {
  const label = reminderLabel(r, t);
  const mk: RowPart = (tag, className) => rowPart(r.id, tag, className);
  const li = document.createElement('li');
  li.className = `reminder-row${r.missed ? ' is-missed' : ''}${r.enabled ? '' : ' is-off'}`;
  if (r.missed) li.title = t('menu.reminder_missed');

  const name = mk('input', 'reminder-name');
  name.type = 'text';
  name.spellcheck = false;
  name.value = label;
  name.title = label;
  name.placeholder = t('menu.reminder_name_placeholder');
  name.setAttribute('aria-label', name.placeholder);
  const date = mk('input', 'reminder-date');
  date.type = 'date';
  date.required = true; // no clear button: an empty date has no meaning here
  date.value = toYmd(r.at);
  date.title = t('menu.reminder_date');
  date.setAttribute('aria-label', `${date.title}: ${label}`);
  const time = timeField(r, label, clock12h, mk);
  const repeatBtn = mk('button', 'reminder-repeat-btn');
  repeatBtn.type = 'button';
  repeatBtn.dataset.action = 'reminder-repeat';
  repeatBtn.title = t('menu.reminder_repeat');
  repeatBtn.setAttribute('aria-label', repeatBtn.title);
  repeatBtn.setAttribute('aria-pressed', String(r.repeat !== null));
  repeatBtn.innerHTML = REMINDER_REPEAT_ICON;
  // Date and time lead, like an alarm list, so they line up whether or not the row repeats.
  li.append(date, time, name);

  if (r.repeat) li.append(repeatGroup(r.repeat, mk));

  const sw = mk('button', `reminder-switch${r.enabled ? ' is-on' : ''}`);
  sw.type = 'button';
  sw.dataset.action = 'reminder-toggle';
  sw.setAttribute('role', 'switch');
  sw.setAttribute('aria-checked', String(r.enabled));
  sw.setAttribute('aria-label', label);
  sw.title = t('menu.reminder_switch');
  sw.innerHTML = '<span class="toggle-track" aria-hidden="true"><span class="toggle-thumb"></span></span>';
  const remove = mk('button', 'reminder-remove');
  remove.type = 'button';
  remove.dataset.action = 'reminder-remove';
  remove.title = t('menu.reminder_remove');
  remove.setAttribute('aria-label', remove.title);
  remove.innerHTML = REMINDER_TRASH_ICON;
  li.append(repeatBtn, sw, remove);
  return li;
}
