// K57 reminders: the list the menu edits and the cat window times, and when each one is due. No DOM here.

export type RepeatUnit = 'minute' | 'hour' | 'day';

export interface ReminderRepeat {
  every: number;
  unit: RepeatUnit;
}

export interface Reminder {
  /** 'water' and 'eyes' for the ready-made rows, else 'r' + random. */
  id: string;
  /** Empty on a ready-made row: the translated default name. */
  name: string;
  /** Epoch ms of the date and time of day last set: a one-time reminder's time, or a repeat's anchor. */
  at: number;
  repeat: ReminderRepeat | null;
  enabled: boolean;
  /** The last bubble closed without a click. */
  missed: boolean;
}

export const NAME_MAX = 40;
export const MAX_REMINDERS = 30;
/** The dots show this long before the time. */
export const PRE_ALERT_MS = 10_000;
/** The name shows this long before the bubble closes as missed. */
export const SHOW_MS = 60_000;
export const REPEAT_UNITS: readonly RepeatUnit[] = ['minute', 'hour', 'day'];
/** The bubble's look (settings `reminderBubbleStyle`): ink is black with a white line, like the cat; auto draws
 * the line in the cat's accent colour. */
export type ReminderBubbleStyle = 'ink' | 'paper' | 'clear' | 'auto';
export const REMINDER_BUBBLE_STYLES: readonly ReminderBubbleStyle[] = ['ink', 'paper', 'clear', 'auto'];

export function bubbleStyle(v: unknown): ReminderBubbleStyle {
  return REMINDER_BUBBLE_STYLES.find((s) => s === v) ?? 'ink';
}

const UNIT_MS = { minute: 60_000, hour: 3_600_000 } as const;
const EVERY_LIMITS: Record<RepeatUnit, readonly [number, number]> = {
  minute: [5, 1440],
  hour: [1, 999],
  day: [1, 365],
};

const PRESET_NAME_KEYS: Record<string, string> = { water: 'reminder.water', eyes: 'reminder.eyes' };

function atTimeOn(day: Date, hours: number, minutes: number): number {
  return new Date(day.getFullYear(), day.getMonth(), day.getDate(), hours, minutes).getTime();
}

/** The two ready-made rows, switched off, anchored today at 09:00. */
export function defaultReminders(now = new Date()): Reminder[] {
  const nine = atTimeOn(now, 9, 0);
  return [
    { id: 'water', name: '', at: nine, repeat: { every: 45, unit: 'minute' }, enabled: false, missed: false },
    { id: 'eyes', name: '', at: nine, repeat: { every: 20, unit: 'minute' }, enabled: false, missed: false },
  ];
}

export function newReminderId(): string {
  return `r${Date.now().toString(36)}${Math.random().toString(36).slice(2, 6)}`;
}

export function isRepeatUnit(v: unknown): v is RepeatUnit {
  return v === 'minute' || v === 'hour' || v === 'day';
}

/** Clamps a repeat interval to its unit's range (minutes 5 to 1440, hours 1 to 999, days 1 to 365). */
export function normalizeEvery(every: number, unit: RepeatUnit): number {
  const [lo, hi] = EVERY_LIMITS[unit];
  const n = Math.round(Number(every));
  return Number.isFinite(n) ? Math.min(hi, Math.max(lo, n)) : lo;
}

/** Drops control characters and keeps NAME_MAX code points, so an emoji counts as one (as Rust's `chars()`). */
export function clampName(raw: string): string {
  return Array.from(raw.replace(/\p{Cc}/gu, '')).slice(0, NAME_MAX).join('');
}

export function reminderLabel(r: Reminder, t: (key: string) => string): string {
  const name = r.name.trim();
  if (name) return name;
  return t(PRESET_NAME_KEYS[r.id] ?? 'reminder.untitled');
}

const pad2 = (n: number) => String(n).padStart(2, '0');

/** Local "HH:MM" of an epoch ms. */
export function toHhmm(ms: number): string {
  const d = new Date(ms);
  return `${pad2(d.getHours())}:${pad2(d.getMinutes())}`;
}

/** The time of day as the Mac's clock shows it: "14:30", or "2:30 PM". */
export function formatClock(ms: number, hour12: boolean): string {
  if (!hour12) return toHhmm(ms);
  const d = new Date(ms);
  const h = d.getHours();
  return `${h % 12 || 12}:${pad2(d.getMinutes())} ${h < 12 ? 'AM' : 'PM'}`;
}

/**
 * A typed time as [hours, minutes]: "14:30", "1430", "14", "2:30 PM". Without AM/PM it is a 24-hour time, and an hour
 * no 12-hour clock has (0, 13 to 23) ignores them: "14:30 AM" is what typing over the digits of "9:00 AM" leaves.
 */
export function parseHhmm(s: string): [number, number] | null {
  // NFKC: a Chinese or Japanese input method types full-width digits and colons.
  const m = /^(\d{1,2})(?:[:.]?(\d{2}))?\s*(?:([ap])\.?m\.?)?$/i.exec(s.normalize('NFKC').trim());
  if (!m) return null;
  let h = Number(m[1]);
  const min = Number(m[2] ?? 0);
  if (m[3] && h >= 1 && h <= 12) h = (h % 12) + (m[3].toLowerCase() === 'p' ? 12 : 0);
  return h < 24 && min < 60 ? [h, min] : null;
}

/**
 * The `at` for a time of day the user set: with repeat, today at HH:MM (past or not, it anchors the grid);
 * without, the next time the clock reads HH:MM (today, or tomorrow when it has passed).
 */
export function anchorFor(hhmm: string, repeat: boolean, now = new Date()): number | null {
  const p = parseHhmm(hhmm);
  if (!p) return null;
  const today = atTimeOn(now, p[0], p[1]);
  if (repeat || today > now.getTime()) return today;
  return atTimeOn(new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1), p[0], p[1]);
}

/** The n-th time (n ≥ 0) a repeating reminder fires. Days follow the calendar, so DST keeps the time of day. */
function occurrence(r: Reminder, rep: ReminderRepeat, n: number): number {
  const every = Math.max(1, rep.every);
  if (rep.unit === 'day') {
    const a = new Date(r.at);
    return new Date(a.getFullYear(), a.getMonth(), a.getDate() + n * every, a.getHours(), a.getMinutes()).getTime();
  }
  return r.at + n * every * UNIT_MS[rep.unit];
}

/** Index of the latest occurrence at or before t; -1 when t is before the anchor. */
function lastIndex(r: Reminder, rep: ReminderRepeat, t: number): number {
  if (t < r.at) return -1;
  const every = Math.max(1, rep.every);
  if (rep.unit === 'day') {
    const a = new Date(r.at);
    const b = new Date(t);
    const days = Math.round(
      (Date.UTC(b.getFullYear(), b.getMonth(), b.getDate()) - Date.UTC(a.getFullYear(), a.getMonth(), a.getDate())) /
        86_400_000,
    );
    const n = Math.floor(days / every);
    return occurrence(r, rep, n) > t ? n - 1 : n;
  }
  return Math.floor((t - r.at) / (every * UNIT_MS[rep.unit]));
}

/** The latest time the reminder fired at or before t, or null. */
export function lastAtOrBefore(r: Reminder, t: number): number | null {
  if (!r.repeat) return r.at <= t ? r.at : null;
  const n = lastIndex(r, r.repeat, t);
  return n < 0 ? null : occurrence(r, r.repeat, n);
}

/**
 * Its times up to this one are done once the computer wakes: one every few minutes or hours skips those it slept
 * through; a set time (once, or every x days) keeps `done`, so the latest one it missed still shows.
 */
export function doneAfterSleep(r: Reminder, done: number, now: number): number {
  return r.repeat && r.repeat.unit !== 'day' ? Math.max(done, now) : done;
}

/** The first time the reminder fires after t, or null (a one-time reminder that has passed). */
export function firstAfter(r: Reminder, t: number): number | null {
  if (!r.repeat) return r.at > t ? r.at : null;
  return occurrence(r, r.repeat, lastIndex(r, r.repeat, t) + 1);
}
