// K57 reminders: when each one is due. Runs in a zone with DST so the day repeats are tested across a change.
process.env.TZ = 'America/New_York';

import assert from 'node:assert/strict';
import test from 'node:test';
import {
  anchorFor,
  clampName,
  defaultReminders,
  firstAfter,
  lastAtOrBefore,
  normalizeEvery,
  parseHhmm,
  reminderLabel,
  toHhmm,
} from '../src/reminders/reminders.ts';

const at = (y, mo, d, h, mi, s = 0) => new Date(y, mo - 1, d, h, mi, s).getTime();
const rem = (over) => ({ id: 'x', name: 'x', at: at(2026, 12, 12, 9, 0), repeat: null, enabled: true, missed: false, ...over });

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

test('anchorFor: a repeat anchors today, a one-time reminder takes the next such time', () => {
  const now = new Date(at(2026, 12, 12, 14, 10));
  assert.equal(anchorFor('09:00', true, now), at(2026, 12, 12, 9, 0));
  assert.equal(anchorFor('15:30', false, now), at(2026, 12, 12, 15, 30));
  assert.equal(anchorFor('09:00', false, now), at(2026, 12, 13, 9, 0));
  assert.equal(anchorFor('14:10', false, now), at(2026, 12, 13, 14, 10));
  assert.equal(anchorFor('25:00', false, now), null);
  assert.equal(anchorFor('', true, now), null);
});

test('HH:MM round trip', () => {
  assert.equal(toHhmm(at(2026, 12, 12, 7, 5)), '07:05');
  assert.deepEqual(parseHhmm('7:05'), [7, 5]);
  assert.equal(parseHhmm('12:60'), null);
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
