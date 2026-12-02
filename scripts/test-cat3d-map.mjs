import assert from 'node:assert/strict';
import test from 'node:test';
import { cursorToStage, skinToCoat, vkToCode, yawnDelayMs, SLEEP_MS } from '../src/cat3d/cat3dMap.ts';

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

test('skinToCoat: built-in black and ragdoll', () => {
  const b = skinToCoat('black', null).customCoat;
  assert.equal(b.fur, '#141314'); assert.equal(b.eyeLeft, '#d4f044'); assert.equal(b.pattern, 'solid');
  assert.deepEqual(skinToCoat('ragdoll', null), { coat: 'siamese', eyeColor: '#2c5594' });
});

test('skinToCoat selects the custom coat and clears the siamese eye colour', () => {
  const b = skinToCoat('black', null);
  assert.equal(b.coat, 'custom'); assert.equal(b.eyeColor, '');
  const tab = skinToCoat('o', { id: 'o', name: 'o', furColor: '#e89844', pattern: 'tabby', stripeColor: '#c26a1f', eyeColorTop: '#5c8a3a' });
  assert.equal(tab.coat, 'custom'); assert.equal(tab.eyeColor, '');
  assert.equal(tab.customCoat.pattern, 'tabby');
  assert.deepEqual(skinToCoat('s', { id: 's', name: 's', furColor: '#eee5d8', eyeColorTop: 'rgba(0,0,0,0.5)', pattern: 'siamese' }), { coat: 'siamese', eyeColor: '' });
});

test('skinToCoat: a built-in flagged skin and an unknown breed fall back to the built-ins', () => {
  const flagged = { id: 'ragdoll', name: 'r', builtin: true, furColor: '#000000', eyeColorTop: '#ff0000' };
  assert.deepEqual(skinToCoat('ragdoll', flagged), { coat: 'siamese', eyeColor: '#2c5594' });
  assert.equal(skinToCoat('nope', null).customCoat.fur, '#141314');
});

test('skinToCoat: patterns', () => {
  assert.deepEqual(skinToCoat('s', { id: 's', name: 's', furColor: '#eee5d8', eyeColorTop: '#3a6ea5', pattern: 'siamese' }), { coat: 'siamese', eyeColor: '#3a6ea5' });
  const cal = skinToCoat('c', { id: 'c', name: 'c', furColor: '#fbf7f0', pattern: 'calico', maskColor: '#ea9446', calicoPatchColor: '#3a3533', eyeColorTop: '#c79a2e' }).customCoat;
  assert.equal(cal.pattern, 'calico'); assert.equal(cal.spotA, '#ea9446'); assert.equal(cal.spotB, '#3a3533');
  const tux = skinToCoat('t', { id: 't', name: 't', furColor: '#1a1b1f', pattern: 'tuxedo', eyeColorTop: '#e2b93b' }).customCoat;
  assert.equal(tux.pattern, 'bicolor'); assert.equal(tux.white, '#faf9f5');
  const tab = skinToCoat('o', { id: 'o', name: 'o', furColor: '#e89844', pattern: 'tabby', stripeColor: '#c26a1f', eyeColorTop: '#5c8a3a' }).customCoat;
  assert.equal(tab.pattern, 'tabby'); assert.equal(tab.stripe, '#c26a1f');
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

test('skinToCoat normalizes colours', () => {
  const c = skinToCoat('x', { id: 'x', name: 'x', furColor: '#ABC', eyeColorTop: '#5A94D6', earInnerColor: 'rgba(1,2,3,0.5)' }).customCoat;
  assert.equal(c.fur, '#aabbcc'); assert.equal(c.eyeLeft, '#5a94d6'); assert.equal(c.inner, undefined);
  assert.equal(skinToCoat('y', { id: 'y', name: 'y', furColor: '', eyeColorTop: '' }).customCoat.fur, '#f2a452');
});

test('cursorToStage centres on the stage in half-widths', () => {
  const st = { left: 0, top: 0, width: 420, height: 440 }, vp = { width: 420, height: 440 };
  assert.deepEqual(cursorToStage(0.5, 0.5, st, vp), { x: 0, y: 0 });
  assert.deepEqual(cursorToStage(1, 1, st, vp), { x: 1, y: 1 });
  assert.deepEqual(cursorToStage(-1, 0.5, st, vp), { x: -3, y: 0 });
});

test('cursorToStage allows a stage that is smaller than the window', () => {
  const st = { left: 100, top: 40, width: 200, height: 100 }, vp = { width: 400, height: 200 };
  assert.deepEqual(cursorToStage(0.5, 0.7, st, vp), { x: 0, y: 1 });
  assert.deepEqual(cursorToStage(0.25, 0.7, st, vp), { x: -1, y: 1 });
});

test('yawnDelayMs matches the 2D milestones', () => {
  assert.equal(yawnDelayMs(23), 11_500); assert.equal(yawnDelayMs(3), 11_500); assert.equal(yawnDelayMs(12), 14_500);
  assert.equal(yawnDelayMs(5), 14_500); assert.equal(yawnDelayMs(4), 11_500); assert.equal(yawnDelayMs(22), 14_500);
});

test('SLEEP_MS is the 2D sleep milestone', () => {
  assert.equal(SLEEP_MS, 28_000);
});
