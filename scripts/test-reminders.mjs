// K57 reminders: when each one is due. Runs in a zone with DST so the day repeats are tested across a change.
process.env.TZ = 'America/New_York';

import assert from 'node:assert/strict';
import test from 'node:test';
import { bodyTakes, letterPieces } from '../src/reminders/brush.ts';
import {
  anchorFor,
  catchUpFrom,
  clampName,
  defaultReminders,
  firstAfter,
  formatClock,
  lastAtOrBefore,
  normalizeEvery,
  normalizeGrace,
  parseHhmm,
  parseYmd,
  reminderLabel,
  toHhmm,
  toYmd,
} from '../src/reminders/reminders.ts';

const at = (y, mo, d, h, mi, s = 0) => new Date(y, mo - 1, d, h, mi, s).getTime();
const rem = (over) => ({ id: 'x', name: 'x', at: at(2026, 12, 12, 9, 0), repeat: null, enabled: true, missed: false, doneAt: 0, ...over });

test('a one-time reminder fires once, at its time', () => {
  const r = rem({});
  assert.equal(firstAfter(r, at(2026, 12, 12, 8, 0)), r.at);
  assert.equal(firstAfter(r, r.at), null);
  assert.equal(lastAtOrBefore(r, at(2026, 12, 12, 8, 59, 59)), null);
  assert.equal(lastAtOrBefore(r, r.at), r.at);
  assert.equal(lastAtOrBefore(r, at(2026, 12, 13, 9, 0)), r.at);
});

test('every 45 minutes from 09:00: 9:00, 9:45, 10:30', () => {
  const r = rem({ repeat: { every: 45, unit: 'minute' } });
  assert.equal(firstAfter(r, at(2026, 12, 12, 8, 0)), at(2026, 12, 12, 9, 0));
  assert.equal(firstAfter(r, at(2026, 12, 12, 9, 0)), at(2026, 12, 12, 9, 45));
  assert.equal(firstAfter(r, at(2026, 12, 12, 10, 0)), at(2026, 12, 12, 10, 30));
  assert.equal(lastAtOrBefore(r, at(2026, 12, 12, 10, 29, 59)), at(2026, 12, 12, 9, 45));
  assert.equal(lastAtOrBefore(r, at(2026, 12, 12, 8, 0)), null);
});

test('every 2 hours keeps the grid across days', () => {
  const r = rem({ repeat: { every: 2, unit: 'hour' } });
  assert.equal(firstAfter(r, at(2026, 12, 13, 0, 30)), at(2026, 12, 13, 1, 0));
});

test('every 2 days at 09:00 counts from the anchor day', () => {
  const r = rem({ repeat: { every: 2, unit: 'day' } });
  assert.equal(firstAfter(r, at(2026, 12, 12, 9, 0)), at(2026, 12, 14, 9, 0));
  assert.equal(firstAfter(r, at(2026, 12, 13, 12, 0)), at(2026, 12, 14, 9, 0));
  assert.equal(lastAtOrBefore(r, at(2026, 12, 14, 8, 59)), at(2026, 12, 12, 9, 0));
  assert.equal(lastAtOrBefore(r, at(2026, 12, 15, 23, 0)), at(2026, 12, 14, 9, 0));
});

test('a daily reminder keeps its time of day across the spring DST change', () => {
  // New York springs forward on 2027-03-14.
  const r = rem({ at: at(2027, 3, 13, 9, 0), repeat: { every: 1, unit: 'day' } });
  const next = firstAfter(r, at(2027, 3, 13, 10, 0));
  assert.equal(next, at(2027, 3, 14, 9, 0));
  assert.equal(new Date(next).getHours(), 9);
  assert.equal(firstAfter(r, next), at(2027, 3, 15, 9, 0));
});

test('a late reminder still shows at launch or on waking, within the grace minutes', () => {
  const woke = at(2026, 12, 13, 9, 10);
  const due = (r, done, grace) => (lastAtOrBefore(r, woke) ?? 0) > catchUpFrom(done, woke, grace);
  const longAgo = at(2026, 12, 12, 23, 0);
  // 9:00, ten minutes late: whatever the repeat.
  for (const repeat of [null, { every: 45, unit: 'minute' }, { every: 2, unit: 'hour' }, { every: 1, unit: 'day' }]) {
    const r = rem({ at: at(2026, 12, repeat ? 12 : 13, 9, 0), repeat });
    const last = lastAtOrBefore(r, woke);
    const late = Math.round((woke - last) / 60_000);
    assert.equal(due(r, longAgo, late + 5), true, `${repeat?.unit}: within`);
    assert.equal(due(r, longAgo, late - 1), false, `${repeat?.unit}: too late`);
    assert.equal(due(r, longAgo, 0), false, `${repeat?.unit}: no grace`);
    assert.equal(due(r, last, late + 5), false, `${repeat?.unit}: that one was shown before`);
  }
});

test('a bubble clicked on its dots is done before its time, and a clock set back does not silence it for long', () => {
  const now = at(2026, 12, 13, 9, 10);
  assert.equal(catchUpFrom(now + 5000, now, 15), now + 5000);
  assert.equal(catchUpFrom(now + 86_400_000, now, 15), now + 10_000);
});

test('the grace minutes: 15 unless set, whole, 0 to a day', () => {
  for (const [v, want] of [[undefined, 15], [Number.NaN, 15], [0, 0], [-3, 0], [7.6, 8], [99_999, 1440]]) {
    assert.equal(normalizeGrace(v), want, String(v));
  }
});

test('anchorFor: a repeat anchors today, a one-time reminder takes the next such time', () => {
  const now = new Date(at(2026, 12, 12, 14, 10));
  assert.equal(anchorFor('09:00', true, now), at(2026, 12, 12, 9, 0));
  assert.equal(anchorFor('15:30', false, now), at(2026, 12, 12, 15, 30));
  assert.equal(anchorFor('09:00', false, now), at(2026, 12, 13, 9, 0));
  assert.equal(anchorFor('14:10', false, now), at(2026, 12, 13, 14, 10));
  assert.equal(anchorFor('25:00', false, now), null);
  assert.equal(anchorFor('', true, now), null);
});

test('anchorFor on a start date: a repeat keeps it, a one-time reminder keeps it while it is ahead', () => {
  const now = new Date(at(2026, 12, 12, 14, 10));
  const future = new Date(2026, 11, 20);
  const past = new Date(2026, 11, 1);
  assert.equal(anchorFor('09:00', true, now, future), at(2026, 12, 20, 9, 0));
  assert.equal(anchorFor('09:00', true, now, past), at(2026, 12, 1, 9, 0));
  assert.equal(anchorFor('09:00', false, now, future), at(2026, 12, 20, 9, 0));
  assert.equal(anchorFor('09:00', false, now, past), at(2026, 12, 13, 9, 0));
  assert.equal(anchorFor('15:30', false, now, past), at(2026, 12, 12, 15, 30));
});

test('YYYY-MM-DD round trip', () => {
  assert.equal(toYmd(at(2026, 3, 8, 9, 5)), '2026-03-08');
  assert.equal(parseYmd('2026-03-08').getTime(), at(2026, 3, 8, 0, 0));
  for (const bad of ['', '2026-02-30', '2026-3-8', 'x']) assert.equal(parseYmd(bad), null, bad);
});

test('HH:MM round trip', () => {
  assert.equal(toHhmm(at(2026, 12, 12, 7, 5)), '07:05');
  assert.deepEqual(parseHhmm('7:05'), [7, 5]);
  assert.equal(parseHhmm('12:60'), null);
});

test('parseHhmm takes a time as people type it, 24-hour or with AM/PM', () => {
  for (const [typed, want] of [
    ['14:30', [14, 30]],
    ['1430', [14, 30]],
    ['930', [9, 30]],
    ['14.30', [14, 30]],
    ['14', [14, 0]],
    ['\uFF11\uFF14\uFF1A\uFF13\uFF10', [14, 30]],
    ['2:30 PM', [14, 30]],
    ['2:30pm', [14, 30]],
    ['2 p.m.', [14, 0]],
    ['12:05 AM', [0, 5]],
    ['12:05 PM', [12, 5]],
    // A 24-hour time typed over the digits of "9:00 AM" keeps its own meaning.
    ['14:30 AM', [14, 30]],
    ['0:15 PM', [0, 15]],
  ]) {
    assert.deepEqual(parseHhmm(typed), want, typed);
  }
  for (const bad of ['', 'pm', '24:00', '2:3', '09:14:30', '2:30 xm']) assert.equal(parseHhmm(bad), null, bad);
});

test('formatClock follows the 12 or 24-hour clock and reads back', () => {
  for (const [h, mi, h24, h12] of [
    [0, 5, '00:05', '12:05 AM'],
    [9, 0, '09:00', '9:00 AM'],
    [12, 0, '12:00', '12:00 PM'],
    [14, 30, '14:30', '2:30 PM'],
  ]) {
    const ms = at(2026, 12, 12, h, mi);
    assert.equal(formatClock(ms, false), h24);
    assert.equal(formatClock(ms, true), h12);
    assert.deepEqual(parseHhmm(h24), [h, mi]);
    assert.deepEqual(parseHhmm(h12), [h, mi]);
  }
});

test('names keep 40 characters, an emoji counting as one', () => {
  const long = '💧'.repeat(50);
  assert.equal(Array.from(clampName(long)).length, 40);
  assert.equal(clampName('a\u0007b\nc'), 'abc');
});

test('repeat limits per unit', () => {
  assert.equal(normalizeEvery(1, 'minute'), 5);
  assert.equal(normalizeEvery(5000, 'minute'), 1440);
  assert.equal(normalizeEvery(0, 'hour'), 1);
  assert.equal(normalizeEvery(400, 'day'), 365);
  assert.equal(normalizeEvery(Number.NaN, 'day'), 1);
  assert.equal(normalizeEvery(2.6, 'day'), 3);
});

test('ready-made rows start off and take translated names until renamed', () => {
  const list = defaultReminders(new Date(at(2026, 12, 12, 14, 0)));
  assert.deepEqual(list.map((r) => [r.id, r.enabled, r.repeat]), [
    ['water', false, { every: 45, unit: 'minute' }],
    ['eyes', false, { every: 20, unit: 'minute' }],
  ]);
  assert.equal(toHhmm(list[0].at), '09:00');
  const t = (k) => `<${k}>`;
  assert.equal(reminderLabel(list[0], t), '<reminder.water>');
  assert.equal(reminderLabel({ ...list[0], name: ' Tea ' }, t), 'Tea');
  assert.equal(reminderLabel(rem({ name: '' }), t), '<reminder.untitled>');
});

test('letters lean one by one with their accents; joined scripts and emoji stay whole', () => {
  const pieces = (text) => letterPieces(text).map((p) => (p.leans ? p.text : `[${p.text}]`));
  assert.deepEqual(pieces('Nước!'), ['N', 'ư', 'ớ', 'c', '[!]']);
  assert.deepEqual(pieces('o\u0302\u0301n'), ['o\u0302\u0301', 'n']);
  assert.deepEqual(pieces('مرحبا'), ['[مرحبا]']);
  assert.deepEqual(pieces('a👩‍💻水'), ['a', '[👩‍💻水]']);
  assert.deepEqual(pieces(''), []);
});

test('the bubble is drawn in three takes that differ, with no broken numbers', () => {
  const takes = bodyTakes(200, 72).split('<g ').slice(1);
  assert.equal(takes.length, 3);
  assert.equal(new Set(takes).size, 3);
  assert.doesNotMatch(takes.join(''), /NaN|Infinity/);
});
