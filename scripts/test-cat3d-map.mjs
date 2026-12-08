import assert from 'node:assert/strict';
import test from 'node:test';
import { frameGap3dMs, mouseChipColors, RIGHT_PAW_CODES, skinToCoat, smallActTimes, vkToCode, yawnDelayMs, sleepDelayMs } from '../src/cat3d/cat3dMap.ts';
import { DEFAULT_BUILTIN_CATS, resolveCustomSkin } from '../src/cat/catSkins.ts';

test('vkToCode maps letters, sided and generic modifiers', () => {
  assert.equal(vkToCode(0x41), 'KeyA'); assert.equal(vkToCode(0x20), 'Space');
  assert.equal(vkToCode(0x0d), 'Enter'); assert.equal(vkToCode(0xc0), 'Backquote');
  assert.equal(vkToCode(0xa0), 'ShiftLeft'); assert.equal(vkToCode(0xa5), 'AltRight');
  assert.equal(vkToCode(0x5b), 'MetaLeft'); assert.equal(vkToCode(0x5c), 'MetaRight');
  assert.equal(vkToCode(0x10), 'ShiftLeft'); assert.equal(vkToCode(0x11), 'ControlLeft'); assert.equal(vkToCode(0x12), 'AltLeft');
  assert.equal(vkToCode(0x10d), 'NumpadEnter'); assert.equal(vkToCode(0x7c), null);
});

test('vkToCode covers digits, F-keys, arrows and the numpad', () => {
  assert.equal(vkToCode(0x31), 'Digit1'); assert.equal(vkToCode(0x30), 'Digit0');
  assert.equal(vkToCode(0x70), 'F1'); assert.equal(vkToCode(0x7b), 'F12');
  assert.equal(vkToCode(0x25), 'ArrowLeft'); assert.equal(vkToCode(0x28), 'ArrowDown');
  assert.equal(vkToCode(0x60), 'Numpad0'); assert.equal(vkToCode(0x6e), 'NumpadDecimal');
  assert.equal(vkToCode(0x14), 'CapsLock'); assert.equal(vkToCode(0x1b), 'Escape');
  assert.equal(vkToCode(0x08), 'Backspace'); assert.equal(vkToCode(0x09), 'Tab');
});

test('skinToCoat: built-in black', () => {
  const b = skinToCoat('black', null).customCoat;
  assert.equal(b.fur, '#141314'); assert.equal(b.eyeLeft, '#d4f044'); assert.equal(b.pattern, 'solid');
  assert.equal(b.bib, undefined); assert.equal(b.mask, undefined);
});

test('every skin gets a custom coat', () => {
  const skins = [
    ['black', null],
    ['ragdoll', null],
    ['s', { id: 's', name: 's', furColor: '#eee5d8', eyeColorTop: 'rgba(0,0,0,0.5)', pattern: 'siamese' }],
    ['o', { id: 'o', name: 'o', furColor: '#e89844', pattern: 'tabby', stripeColor: '#c26a1f', eyeColorTop: '#5c8a3a' }],
  ];
  for (const [id, skin] of skins) {
    const c = skinToCoat(id, skin);
    assert.equal(c.coat, 'custom'); assert.equal(c.eyeColor, ''); assert.ok(c.customCoat);
  }
});

test('skinToCoat: a built-in flagged skin and an unknown breed fall back to the built-ins', () => {
  const flagged = { id: 'ragdoll', name: 'r', builtin: true, furColor: '#000000', eyeColorTop: '#ff0000' };
  assert.deepEqual(skinToCoat('ragdoll', flagged), skinToCoat('ragdoll', null));
  assert.equal(skinToCoat('nope', null).customCoat.fur, '#141314');
});

test('ragdoll: grey-brown points, a white blaze and white feet', () => {
  const c = skinToCoat('ragdoll', null).customCoat;
  assert.equal(c.mask, '#9e8e7f'); assert.equal(c.bib, true); assert.equal(c.white, '#fbf9f3');
  assert.equal(c.blaze, 0.4, 'ragdoll keeps its mask beside a narrow blaze, as in 2D');
  assert.equal(c.leg, '#f9f6ef'); assert.equal(c.ear, '#8b7c6e'); assert.equal(c.tail, '#726356');
  assert.equal(c.eyeLeft, '#2c5594'); assert.equal(c.eyeLeftBottom, '#a3d2f2'); assert.equal(c.shut, '#212533');
  assert.equal(c.pattern, 'solid');
});

test('tuxedo: bib and white feet', () => {
  const c = skinToCoat('t', { id: 't', name: 't', furColor: '#1d1f24', pattern: 'tuxedo', bellyBibColor: '#faf9f5', pawColor: '#faf9f5', eyeColorTop: '#e2b93b' }).customCoat;
  assert.equal(c.bib, true); assert.equal(c.white, '#faf9f5'); assert.equal(c.pattern, 'solid'); assert.equal(c.mask, undefined);
  assert.equal(c.blaze, undefined, 'tuxedo keeps the model\'s full face blaze');
});

test('orange tabby: stripes with a white bib', () => {
  const c = skinToCoat('o', { id: 'o', name: 'o', furColor: '#f2a452', pattern: 'tabby', stripeColor: '#c26a1f', bellyBibColor: '#fdf6e8', pawColor: '#fdf6e8', eyeColorTop: '#5c8a3a' }).customCoat;
  assert.equal(c.pattern, 'tabby'); assert.equal(c.bib, true); assert.equal(c.white, '#fdf6e8'); assert.equal(c.blaze, 0, 'the 2D tabby has a white belly but no white face'); assert.equal(c.stripe, '#c26a1f');
});

test('built-in orange tabby has green eyes in 3D only; a custom orange skin keeps its own', () => {
  const skin = { id: 'orange-tabby', name: 'o', builtin: true, furColor: '#f2a452', pattern: 'tabby', stripeColor: '#b85d19', bellyBibColor: '#fdf6e8', eyeColorTop: '#b86b14', eyeColorBottom: '#ffd369' };
  const c = skinToCoat('orange-tabby', skin).customCoat;
  assert.deepEqual([c.eyeLeft, c.eyeLeftBottom, c.eyeRight, c.eyeRightBottom], ['#5c8a3a', '#c9e87c', '#5c8a3a', '#c9e87c']);
  const own = skinToCoat('mine', { ...skin, id: 'mine', builtin: false }).customCoat;
  assert.deepEqual([own.eyeLeft, own.eyeLeftBottom], ['#b86b14', '#ffd369']);
});

test('siamese: points in its own colours, legs pointed, no bib', () => {
  const c = skinToCoat('s', { id: 's', name: 's', furColor: '#eee5d8', pattern: 'siamese', maskColor: '#4a382c', armColor: '#5a4638', pawColor: '#3c2c22', eyeColorTop: '#3a6ea5' }).customCoat;
  assert.equal(c.mask, '#4a382c'); assert.equal(c.leg, '#5a4638'); assert.equal(c.white, '#3c2c22');
  assert.equal(c.bib, undefined); assert.equal(c.pattern, 'solid');
});

test('skinToCoat: calico keeps its patches and a belly bib that differs from the fur', () => {
  const cal = skinToCoat('c', { id: 'c', name: 'c', furColor: '#fbf7f0', pattern: 'calico', maskColor: '#ea9446', calicoPatchColor: '#3a3533', eyeColorTop: '#c79a2e' }).customCoat;
  assert.equal(cal.pattern, 'calico'); assert.equal(cal.spotA, '#ea9446'); assert.equal(cal.spotB, '#3a3533');
  assert.equal(cal.bib, undefined); assert.equal(cal.mask, undefined);
  const withBib = skinToCoat('c', { id: 'c', name: 'c', furColor: '#fbf7f0', pattern: 'calico', bellyBibColor: '#ffffff' }).customCoat;
  assert.equal(withBib.bib, true);
});

test('Black Mittens: white feet without a bib', () => {
  const m = skinToCoat('black-mittens', { id: 'black-mittens', name: 'm', furColor: '#151515', pattern: 'solid', pawColor: '#FAF5ED' }).customCoat;
  assert.equal(m.pattern, 'solid'); assert.equal(m.white, '#faf5ed'); assert.equal(m.bib, undefined); assert.equal(m.mask, undefined);
});

test('eyes: both stops per eye and the closed-eye colour', () => {
  const c = skinToCoat('e', {
    id: 'e', name: 'e', furColor: '#808080', eyeColorTop: '#112233', eyeColorBottom: '#aabbcc',
    rightEyeColorTop: '#445566', rightEyeColorBottom: '#ddeeff', squintColor: '#0a0b0c',
  }).customCoat;
  assert.equal(c.eyeLeft, '#112233'); assert.equal(c.eyeLeftBottom, '#aabbcc');
  assert.equal(c.eyeRight, '#445566'); assert.equal(c.eyeRightBottom, '#ddeeff'); assert.equal(c.shut, '#0a0b0c');
});

test('mouseChipColors follows the 2D rule', () => {
  assert.deepEqual(mouseChipColors('black', null), { left: '#d4f044', right: '#ff7b3b', middle: '#92ba12' });
  assert.deepEqual(mouseChipColors('ragdoll', null), { left: '#7ac7ff', right: '#ff7b3b', middle: '#4690d8' });
  const skin = { id: 'x', name: 'x', furColor: '#808080', eyeColorTop: '#112233', accentColor: '#ffb347', accentSideColor: '#cc7a16' };
  assert.deepEqual(mouseChipColors('x', skin), { left: '#ffb347', right: '#58c7ff', middle: '#cc7a16' });
  // A built-in flagged skin under a built-in breed is still the breed; an unknown breed with no skin is black.
  assert.deepEqual(mouseChipColors('ragdoll', { ...skin, builtin: true }), mouseChipColors('ragdoll', null));
  assert.deepEqual(mouseChipColors('nope', null), mouseChipColors('black', null));
});

test('skinToCoat: white, ear, tail, inner and eye fields follow the table', () => {
  const c = skinToCoat('k', {
    id: 'k', name: 'k', furColor: '#808080', eyeColorTop: '#112233', rightEyeColorTop: '#445566', pupilColor: '#010203',
    bellyBibColor: '#fefefe', pawColor: '#aaaaaa', earOuterColor: '#303030', tailColor: '#404040', earInnerColor: '#ffc0cb',
  }).customCoat;
  assert.equal(c.white, '#fefefe'); assert.equal(c.ear, '#303030'); assert.equal(c.tail, '#404040'); assert.equal(c.inner, '#ffc0cb');
  assert.equal(c.eyeLeft, '#112233'); assert.equal(c.eyeRight, '#445566');
  assert.equal(c.pupilLeft, '#010203'); assert.equal(c.pupilRight, '#010203');
  const p = skinToCoat('p', { id: 'p', name: 'p', furColor: '#808080', eyeColorTop: '#112233', pawColor: '#bbbbbb' }).customCoat;
  assert.equal(p.white, '#bbbbbb');
});

test('skinToCoat carries arm, paw and accent', () => {
  const o = skinToCoat('m', { id: 'm', name: 'm', furColor: '#808080', pattern: 'solid', armColor: '#334455', pawColor: '#fafafa', accentColor: '#7ac7ff' });
  assert.equal(o.customCoat.leg, '#334455'); assert.equal(o.customCoat.paw, '#fafafa'); assert.equal(o.accentColor, '#7ac7ff');
  const black = DEFAULT_BUILTIN_CATS.find((c) => c.id === 'black');
  assert.equal(skinToCoat('black', null).accentColor, resolveCustomSkin(black).accentColor);
});

test('mouseChipColors with an accent', () => {
  const c = mouseChipColors('black', null, '#7ac7ff');
  assert.equal(c.left, '#7ac7ff'); assert.equal(c.middle, '#7ac7ff'); assert.equal(c.right, '#ff7b3b');
});

test('skinToCoat normalizes colours', () => {
  const c = skinToCoat('x', { id: 'x', name: 'x', furColor: '#ABC', eyeColorTop: '#5A94D6', earInnerColor: 'rgba(1,2,3,0.5)' }).customCoat;
  assert.equal(c.fur, '#aabbcc'); assert.equal(c.eyeLeft, '#5a94d6'); assert.equal(c.inner, undefined);
  assert.equal(skinToCoat('y', { id: 'y', name: 'y', furColor: '', eyeColorTop: '' }).customCoat.fur, '#f2a452');
});

test('yawn and sleep delays: 2 to 2.5 minutes by day, sooner late at night', () => {
  for (const h of [5, 12, 22]) { assert.equal(yawnDelayMs(h), 120_000); assert.equal(sleepDelayMs(h), 150_000); }
  for (const h of [23, 0, 3, 4]) { assert.equal(yawnDelayMs(h), 95_000); assert.equal(sleepDelayMs(h), 120_000); }
});

test('smallActTimes splits the span in thirds, rounded', () => {
  assert.deepEqual(smallActTimes(10_000, 40_000), [20_000, 30_000]);
  assert.deepEqual(smallActTimes(0, 10_000), [3_333, 6_667]);
});

test('3D frame gap: full rate for input, 30 fps for a scene or the pointer alone, slower when quiet and asleep', () => {
  const gap = (o) => frameGap3dMs({ activeMs: 16, scene: false, quiet: false, asleepForMs: null, pointerOnly: false, ...o });
  assert.equal(gap({}), 16);
  assert.equal(gap({ pointerOnly: true }), 33);
  assert.equal(gap({ pointerOnly: true, activeMs: 33 }), 33);
  assert.equal(gap({ scene: true }), 33);
  assert.equal(gap({ quiet: true }), 66);
  assert.equal(gap({ quiet: true, asleepForMs: 0 }), 125);
  assert.equal(gap({ quiet: true, asleepForMs: 2_999 }), 125);
  assert.equal(gap({ quiet: true, asleepForMs: 3_000 }), 250);
});

test("RIGHT_PAW_CODES has the screen-right paw's keys", () => {
  for (const code of ['Backquote', 'Tab', 'CapsLock', 'ShiftLeft', 'ControlLeft', 'KeyT', 'KeyB']) assert.ok(RIGHT_PAW_CODES.has(code), code);
  for (const code of ['KeyY', 'Enter', 'Space']) assert.ok(!RIGHT_PAW_CODES.has(code), code);
});

test('K42: tail bands and tail rings reach the 3D tail in the 2D ring colour', () => {
  const base = { id: 'x', name: 'x', furColor: '#9a9ca1', tailColor: '#c8c9cc', stripeColor: '#4b4d53' };
  assert.equal(resolveCustomSkin(base).tailBands, false);
  assert.equal(resolveCustomSkin({ ...base, tailBands: true }).tailBands, true);
  const bands = skinToCoat('x', { ...base, tailBands: true }).customCoat;
  assert.equal(bands.ring, '#4b4d53'); assert.equal(bands.ringWide, true);
  const rings = skinToCoat('x', { ...base, tailStripes: true }).customCoat;
  assert.equal(rings.ring, '#4b4d53'); assert.equal(rings.ringWide, undefined);
  const plain = skinToCoat('x', base).customCoat;
  assert.equal(plain.ring, undefined); assert.equal(plain.ringWide, undefined);
  // As in 2D, rings without a stripe colour take the tail tip's.
  assert.equal(skinToCoat('x', { id: 'x', name: 'x', furColor: '#9a9ca1', tailTipColor: '#222222', tailBands: true }).customCoat.ring, '#222222');
});
