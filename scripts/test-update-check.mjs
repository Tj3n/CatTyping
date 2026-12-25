import assert from 'node:assert/strict';
import test from 'node:test';
import { askLatestRelease, isNewerVersion, latestRelease, storedRelease } from '../src/menu/updateCheck.ts';

const DAY = 86_400_000;

function stub(reply) {
  const store = new Map();
  globalThis.localStorage = { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) };
  const calls = { count: 0, store };
  globalThis.fetch = async () => {
    calls.count += 1;
    return reply();
  };
  return calls;
}
const release = (tag) => () => ({ ok: true, json: async () => ({ tag_name: tag }) });

test('K66: versions compare as numbers, and anything else is never newer', () => {
  assert.equal(isNewerVersion('1.2.4', '1.2.3'), true);
  assert.equal(isNewerVersion('1.10.0', '1.9.9'), true);
  assert.equal(isNewerVersion('2.0.0', '1.9.9'), true);
  assert.equal(isNewerVersion('1.2.3', '1.2.3'), false);
  assert.equal(isNewerVersion('1.2.3', '1.3.0'), false);
  assert.equal(isNewerVersion('', '1.2.3'), false);
  assert.equal(isNewerVersion('nightly', '1.2.3'), false);
});

test('K66: GitHub is asked once a day, the stored answer serves the rest', async () => {
  const calls = stub(release('v1.2.4'));
  assert.equal(await latestRelease(DAY), '1.2.4');
  assert.equal(await latestRelease(2 * DAY - 1), '1.2.4');
  assert.equal(calls.count, 1);
  assert.equal(await latestRelease(2 * DAY), '1.2.4');
  assert.equal(calls.count, 2);
  // The clock was set back: the stored time is in the future.
  assert.equal(await latestRelease(DAY), '1.2.4');
  assert.equal(calls.count, 3);
});

test('K66: a failed check keeps the known version and is tried again', async () => {
  const calls = stub(release('v1.2.4'));
  await latestRelease(DAY);
  globalThis.fetch = async () => { throw new Error('offline'); };
  assert.equal(await latestRelease(3 * DAY), '1.2.4');
  globalThis.fetch = async () => ({ ok: false, json: async () => ({}) });
  assert.equal(await latestRelease(3 * DAY), '1.2.4');
  globalThis.fetch = release('v1.2.5');
  assert.equal(await latestRelease(3 * DAY), '1.2.5');
  for (const key of calls.store.keys()) calls.store.set(key, 'not json');
  assert.equal(await latestRelease(3 * DAY), '1.2.5');
});

test('K66: a tag that is not a version is not shown', async () => {
  stub(release('<b>x</b>'));
  assert.equal(await latestRelease(DAY), '');
});

test('K73: a check by hand asks GitHub however fresh the stored answer is, and stores the new one', async () => {
  const calls = stub(release('v1.3.0'));
  await latestRelease(DAY);
  globalThis.fetch = release('v1.3.1');
  assert.equal(await latestRelease(DAY + 1), '1.3.0');
  assert.equal(await askLatestRelease(DAY + 1), '1.3.1');
  assert.equal(await latestRelease(DAY + 2), '1.3.1');
  assert.equal(calls.count, 1);
});

test('K73: a check by hand that fails says so and keeps the stored answer', async () => {
  stub(release('v1.3.0'));
  await latestRelease(DAY);
  globalThis.fetch = async () => ({ ok: false, status: 403, json: async () => ({}) });
  await assert.rejects(askLatestRelease(DAY + 1));
  globalThis.fetch = async () => { throw new Error('offline'); };
  await assert.rejects(askLatestRelease(DAY + 1));
  assert.equal(await latestRelease(DAY + 2), '1.3.0');
});

test('K96: the menu reads the stored answer and never asks GitHub, however old it is', async () => {
  const calls = stub(release('v1.3.0'));
  assert.equal(storedRelease(), '');
  await latestRelease(DAY);
  assert.equal(storedRelease(), '1.3.0');
  assert.equal(calls.count, 1);
});
