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

test('K132: the music switch is free, the choice of box is locked and offers the types Rust knows', () => {
  const card = read('menu.html').match(/id="music-card">([\s\S]*?)<\/section>/)[1];
  assert.match(card, /data-action="toggle-react-to-music" type="button"/);
  assert.match(card, /id="music-box-select" data-plus/);
  assert.match(card, /class="plus-badge"/);
  const types = read('crates/cat-core/src/behaviour/music_box.rs').match(/MUSIC_BOX_TYPES: \[&str; \d+\] = \[([^\]]*)\]/)[1];
  assert.deepEqual([...card.matchAll(/<option value="(\w+)"/g)].map((m) => m[1]), [...types.matchAll(/"(\w+)"/g)].map((m) => m[1]));
});

test('K112: the cover is a child of the Customize panel, before everything it covers', () => {
  assert.match(read('src/menu/customizePage.ts'), /PAGE = `\s*<div class="plus-cover" hidden>/);
  assert.match(read('menu.html'), /data-collar="custom" data-plus/);
});

test('K133: slacking off needs CatTyping+', () => {
  assert.match(read('menu.html'), /<button [^>]*data-action="toggle-slack-off" data-plus/);
  assert.match(read('src/menu/side/sync.ts'), /'sw-slack-off', settings\.slackOff === true && plusState\.unlocked/);
  assert.match(read('src/menu/side/slackOff.ts'), /'hidden', !\(settings\.slackOff === true && plusState\.unlocked\)/);
});
