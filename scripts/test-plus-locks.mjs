import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { shownHat, shownNeckwear } from '../src/menu/plusLocks.ts';

const read = (path) => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');

test('K112: a locked hat shows as none, the free ones stay', () => {
  const free = ['xmas', 'party'];
  assert.equal(shownHat('witch', false, free), 'none');
  assert.equal(shownHat('party', false, free), 'party');
  assert.equal(shownHat('witch', true, free), 'witch');
  assert.equal(shownHat(undefined, false, free), 'none');
  assert.equal(shownHat(undefined, true, free), 'none');
});

test('K112: a locked scarf shows as none', () => {
  assert.equal(shownNeckwear('scarf', false), 'none');
  assert.equal(shownNeckwear('scarf', true), 'scarf');
  assert.equal(shownNeckwear('cape', false), 'none');
  assert.equal(shownNeckwear('cape', true), 'cape');
  assert.equal(shownNeckwear('collar', false), 'collar');
});

test('K112: the menu locks the hats Rust locks', () => {
  const rust = read('crates/cat-scene3d/src/model/hats.rs');
  const ids = (name) => {
    const list = rust.match(new RegExp(`const ${name}: \\[&str; \\d+\\] =\\s*\\[([^\\]]*)\\]`))[1];
    return [...list.matchAll(/"(\w+)"/g)].map((m) => m[1]).sort();
  };
  const select = read('menu.html').match(/id="hat-select">([\s\S]*?)<\/select>/)[1];
  const options = [...select.matchAll(/<option value="(\w+)"([^>]*)>/g)].filter((m) => m[1] !== 'none');
  assert.deepEqual(options.map((m) => m[1]).sort(), ids('HAT_IDS'));
  assert.deepEqual(options.slice(0, 2).map((m) => m[1]), ['xmas', 'party'], 'the free hats come first');
  assert.deepEqual(options.filter((m) => !m[2].includes('data-plus')).map((m) => m[1]).sort(), ids('FREE_HATS'));
});

test('K112: the cover is a child of the Customize panel, before everything it covers', () => {
  assert.match(read('src/menu/customizePage.ts'), /PAGE = `\s*<div class="plus-cover" hidden>/);
  assert.match(read('menu.html'), /data-collar="custom" data-plus/);
});

test('K133: slacking off needs CatTyping+', () => {
  assert.match(read('menu.html'), /<button [^>]*data-action="toggle-slack-off" data-plus/);
  assert.match(read('src/menu/side/sync.ts'), /'sw-slack-off', settings\.slackOff === true && plusState\.unlocked/);
});
