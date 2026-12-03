import assert from 'node:assert/strict';
import test from 'node:test';
import { tailTakesKey } from '../src/tailKeyTypes.ts';

const BASE = {
  isSpace: false, onTailHalf: true, pawKeysHeld: 0,
  tailPawBusy: false, mousing: false, keysLastSecond: 0,
};
const ctx = (over) => ({ ...BASE, ...over });

test('tailTakesKey follows the K30 rule', () => {
  assert.equal(tailTakesKey('off', ctx({ isSpace: true, keysLastSecond: 10, pawKeysHeld: 2 })), false);

  // Fast typing: the tail presses Space.
  assert.equal(tailTakesKey('smart', ctx({ isSpace: true, onTailHalf: false, keysLastSecond: 6 })), true);
  assert.equal(tailTakesKey('smart', ctx({ isSpace: true, onTailHalf: false, keysLastSecond: 5 })), false);

  // Third hand: both paws hold a key.
  assert.equal(tailTakesKey('smart', ctx({ pawKeysHeld: 2 })), true);
  assert.equal(tailTakesKey('smart', ctx({ pawKeysHeld: 2, onTailHalf: false })), false);
  assert.equal(tailTakesKey('smart', ctx({ pawKeysHeld: 2, isSpace: true, onTailHalf: false })), true);
  assert.equal(tailTakesKey('smart', ctx({ pawKeysHeld: 1 })), false);

  // Third hand: one paw on the mouse, the other just typed.
  assert.equal(tailTakesKey('smart', ctx({ mousing: true, tailPawBusy: true })), true);
  assert.equal(tailTakesKey('smart', ctx({ mousing: true, tailPawBusy: false })), false);
  assert.equal(tailTakesKey('smart', ctx({ mousing: false, tailPawBusy: true })), false);

  // A slow, single key stays with the paws.
  assert.equal(tailTakesKey('smart', ctx({})), false);
});
