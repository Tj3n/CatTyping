import assert from 'node:assert/strict';
import test from 'node:test';
import { normalizeMouseHand, screenHalfIsLeft, wantsLeftMouse } from '../src/devices/mouseHand.ts';

test('normalizeMouseHand keeps left and auto, anything else is right', () => {
  assert.equal(normalizeMouseHand('left'), 'left');
  assert.equal(normalizeMouseHand('auto'), 'auto');
  assert.equal(normalizeMouseHand('LEFT'), 'right');
  assert.equal(normalizeMouseHand(undefined), 'right');
});

test('wantsLeftMouse: fixed sides ignore the window, auto follows the screen half', () => {
  assert.equal(wantsLeftMouse('right', true), false);
  assert.equal(wantsLeftMouse('left', false), true);
  assert.equal(wantsLeftMouse('auto', true), true);
  assert.equal(wantsLeftMouse('auto', false), false);
  assert.equal(wantsLeftMouse('auto', null), false);
});

test('screenHalfIsLeft compares the window centre with its monitor centre', () => {
  assert.equal(screenHalfIsLeft(0, 400, 0, 1920), true);
  assert.equal(screenHalfIsLeft(1500, 400, 0, 1920), false);
  assert.equal(screenHalfIsLeft(2000, 400, 1920, 1920), true);
  assert.equal(screenHalfIsLeft(3500, 400, 1920, 1920), false);
});
