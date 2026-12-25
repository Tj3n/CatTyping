import assert from 'node:assert/strict';
import test from 'node:test';
import { PALETTE, parseHex } from '../src/menu/palette.ts';
import { CHESTS, FACES, MARKINGS, randomLook, undoPatch, visibleColors } from '../src/menu/customizeModel.ts';

const shown = (style) => visibleColors({ marking: 'none', chest: 'none', face: 'none', points: false, ...style });
const LAYER_COLORS = ['markingColor', 'patchAColor', 'patchBColor', 'patchesColor', 'pointsColor'];
const layerColors = (style) => shown(style).filter((c) => LAYER_COLORS.includes(c));

test('only useful colours show', () => {
  assert.deepEqual(layerColors({}), []);
  assert.deepEqual(layerColors({ marking: 'mackerel' }), ['markingColor']);
  for (const marking of ['tortie', 'calico']) assert.deepEqual(layerColors({ marking }), ['patchAColor', 'patchBColor']);
  assert.deepEqual(layerColors({ marking: 'rosette' }), ['markingColor', 'patchAColor']);
  assert.deepEqual(layerColors({ chest: 'light' }), ['patchesColor']);
  assert.deepEqual(layerColors({ face: 'blaze' }), ['patchesColor']);
  assert.deepEqual(layerColors({ points: true }), ['pointsColor']);
  for (const part of ['bodyColor', 'earColor', 'innerEarColor', 'leftEyeColor', 'rightEyeColor', 'upperArmColor', 'armColor', 'pawColor', 'tailColor', 'accentColor']) {
    assert.ok(shown({}).includes(part), part);
  }
});

test('hex field', () => {
  assert.equal(parseHex('#ABC'), '#aabbcc');
  assert.equal(parseHex(' b9824f '), '#b9824f');
  for (const bad of ['red', '#12345', '', '#1234567', '#ggg']) assert.equal(parseHex(bad), null, bad);
});

test('the palette is ten colours in lower-case hex', () => {
  assert.equal(new Set(PALETTE).size, 10);
  for (const c of PALETTE) assert.equal(parseHex(c), c);
});

/** A small seeded generator, so a failure repeats. */
function rng(seed) {
  return () => {
    seed = (seed * 1103515245 + 12345) % 2147483648;
    return seed / 2147483648;
  };
}

test('a random look uses the palette only', () => {
  const random = rng(7);
  const seen = { marking: new Set(), chest: new Set(), face: new Set(), points: new Set() };
  for (let i = 0; i < 500; i++) {
    const { colors, style } = randomLook(random);
    assert.equal(Object.keys(colors).length, 16, 'every colour, so none of the old look stays');
    assert.equal(Object.keys(style).length, 8, 'every layer field');
    for (const [key, c] of Object.entries(colors)) assert.ok(c === '' || PALETTE.includes(c), `${key} ${c}`);
    assert.ok(PALETTE.includes(colors.bodyColor));
    for (const key of LAYER_COLORS.filter((k) => shown(style).includes(k))) {
      assert.ok(colors[key] && colors[key] !== colors.bodyColor, `${key} shows on the body`);
    }
    if (shown(style).includes('patchBColor')) assert.notEqual(colors.patchAColor, colors.patchBColor);
    assert.ok(MARKINGS.includes(style.marking) && CHESTS.includes(style.chest) && FACES.includes(style.face));
    for (const key of Object.keys(seen)) seen[key].add(style[key]);
  }
  assert.deepEqual([seen.marking.size, seen.chest.size, seen.face.size, seen.points.size], [9, 6, 3, 2]);
});

test('undo sends back only what the user had set', () => {
  const state = {
    ownStyle: { marking: 'ticked', markingOpacity: 0.5 },
    colors: { bodyColor: { value: '#e9973f', own: false }, tailColor: { value: '#111111', own: true } },
  };
  const { colors, style } = undoPatch(state);
  assert.deepEqual(colors, { bodyColor: '', tailColor: '#111111' });
  assert.deepEqual([style.marking, style.markingOpacity, style.chest, style.points], ['ticked', 0.5, null, null]);
  assert.equal(Object.keys(style).length, 8);
});
