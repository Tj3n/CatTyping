import assert from 'node:assert/strict';
import test from 'node:test';
import { buildNameTagConfigForCat, normalizeCollarColor, normalizeNeckwear } from '../src/cat/catNameTag.ts';

const tags = { cat: { name: 'Mochi', material: 'gold' } };

test('K62: the shared palette has black and the Siamese grey', () => {
  assert.equal(normalizeCollarColor('black'), 'black');
  assert.equal(normalizeCollarColor('grey'), 'grey');
  assert.equal(normalizeCollarColor('gray'), 'none');
  assert.equal(normalizeCollarColor(undefined), 'none');
});

test('K62: neckwear is the collar unless it says scarf', () => {
  assert.equal(normalizeNeckwear('scarf'), 'scarf');
  assert.equal(normalizeNeckwear(undefined), 'collar');
  assert.equal(normalizeNeckwear('SCARF'), 'collar');
});

test('K62: the scarf turns the collar and the name tag off and takes the colour', () => {
  const c = buildNameTagConfigForCat({ catId: 'cat', collarColor: 'grey', neckwear: 'scarf', catNameTags: tags });
  assert.equal(c.scarf, true);
  assert.equal(c.collarEnabled, false);
  assert.equal(c.enabled, false);
  assert.equal(c.strap, 'grey');
});

test('K62: the collar keeps its tag; no colour means no scarf either', () => {
  const collar = buildNameTagConfigForCat({ catId: 'cat', collarColor: 'black', neckwear: 'collar', catNameTags: tags });
  assert.deepEqual([collar.scarf, collar.collarEnabled, collar.enabled, collar.strap], [false, true, true, 'black']);
  const none = buildNameTagConfigForCat({ catId: 'cat', collarColor: 'none', neckwear: 'scarf', catNameTags: tags });
  assert.deepEqual([none.scarf, none.collarEnabled, none.enabled], [false, false, false]);
});
