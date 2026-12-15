import assert from 'node:assert/strict';
import test from 'node:test';
import { resolveLook } from '../src/cat3d/cat3dMap.ts';
import { onDark, skinAccent, skinFur, textOn } from '../src/cat3d/skinColors.ts';
import { DEFAULT_BUILTIN_CATS } from '../src/cat/catSkins.ts';

const black = DEFAULT_BUILTIN_CATS.find((c) => c.id === 'black');
const drawn = { ...black, id: 'tiger', name: 'Tiger', builtin: false };
const coatBased = { ...drawn, id: 'c', name: 'Custom', coat3d: 'orange', coat3dColors: { earColor: '#111111' } };

test('resolveLook: a model coat is drawn as is, an empty one is the tuxedo', () => {
  assert.deepEqual(resolveLook('calico', black), { coat3d: 'calico', colors3d: {}, style3d: {}, skin: black });
  assert.deepEqual(resolveLook('', coatBased), { coat3d: 'tuxedo', colors3d: {}, style3d: {}, skin: coatBased });
});

test('resolveLook: a coat-based custom skin draws its coat with its tweaks', () => {
  assert.deepEqual(resolveLook('skin', coatBased), { coat3d: 'orange', colors3d: { earColor: '#111111' }, style3d: {}, skin: coatBased });
  const plain = { ...coatBased, coat3dColors: undefined };
  assert.deepEqual(resolveLook('skin', plain), { coat3d: 'orange', colors3d: {}, style3d: {}, skin: plain });
});

test('resolveLook: a drawn custom skin leaves the coat to the skin', () => {
  assert.deepEqual(resolveLook('skin', drawn), { coat3d: '', colors3d: {}, style3d: {}, skin: drawn });
});

test('resolveLook: a missing or built-in cat under "skin" falls back to the tuxedo', () => {
  assert.deepEqual(resolveLook('skin', null), { coat3d: 'tuxedo', colors3d: {}, style3d: {}, skin: null });
  assert.equal(resolveLook('skin', black).coat3d, 'tuxedo');
});

test('a drawn skin carries its tweaks and layers', () => {
  const skin = { ...drawn, coat3dColors: { tailColor: '#111111' }, coat3dStyle: { chest: 'cow' } };
  assert.deepEqual(resolveLook('skin', skin), { coat3d: '', colors3d: { tailColor: '#111111' }, style3d: { chest: 'cow' }, skin });
});

test('a preview draws over the saved look', () => {
  const preview = { ...coatBased, coat3dStyle: { marking: 'ticked' } };
  assert.deepEqual(resolveLook('calico', black, preview), { coat3d: 'orange', colors3d: { earColor: '#111111' }, style3d: { marking: 'ticked' }, skin: preview });
});

test('a saved look ends the preview', () => {
  assert.deepEqual(resolveLook('orange', null, null), { coat3d: 'orange', colors3d: {}, style3d: {}, skin: null });
});

test('accent and swatch follow the tweaks', () => {
  assert.equal(skinAccent(coatBased), '#b9c47e');
  assert.equal(skinFur(coatBased), '#e9973f');
  assert.equal(skinAccent({ ...drawn, accentColor: '#7ac7ff' }), '#7ac7ff');
  assert.equal(skinAccent({ ...drawn, accentColor: undefined }), '#ffb03b');
  assert.equal(skinFur(drawn), black.furColor);
  for (const skin of [coatBased, drawn]) {
    const own = { ...skin, coat3dColors: { accentColor: '#7f8b99', bodyColor: '#8fa08a' } };
    assert.deepEqual([skinAccent(own), skinFur(own)], ['#7f8b99', '#8fa08a']);
  }
});

function contrast(a, b) {
  const lum = (hex) => {
    const [r, g, bl] = [1, 3, 5].map((i) => {
      const v = parseInt(hex.slice(i, i + 2), 16) / 255;
      return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * bl;
  };
  const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}
const PALETTE = ['#efe6d6', '#cdb393', '#b9824f', '#b8694a', '#6b4f3f', '#3a3735', '#7f8b99', '#8fa08a', '#c99a98', '#9a8aa5'];

test('text stays readable on the accent', () => {
  assert.equal(textOn('#3a3735'), '#f5f6f8');
  assert.equal(textOn('#d2f244'), '#111214');
  for (const c of PALETTE) assert.ok(contrast(c, textOn(c)) >= 4.5, c);
});

test('a dark accent is lightened for the title on the dark menu', () => {
  assert.equal(onDark('#d2f244'), '#d2f244');
  for (const c of [...PALETTE, '#000000', '#0000ff']) assert.ok(contrast(onDark(c), '#1c1e24') >= 4.5, c);
});
