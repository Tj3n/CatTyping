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

test('K75: a colour of the user\'s own stays; anything else that is not a colour is none', () => {
  assert.equal(normalizeCollarColor('#8fa08a'), '#8fa08a');
  assert.equal(normalizeCollarColor('#8FA08A'), '#8fa08a');
  assert.equal(normalizeCollarColor('8fa08a'), 'none');
  assert.equal(normalizeCollarColor('#8fa08'), 'none');
  assert.equal(normalizeCollarColor('custom'), 'none');
  const of = (neckwear) => buildNameTagConfigForCat({ catId: 'cat', collarColor: '#8fa08a', neckwear, catNameTags: tags });
  assert.deepEqual([of('collar').strap, of('collar').collarEnabled], ['#8fa08a', true]);
  assert.deepEqual([of('scarf').strap, of('scarf').scarf], ['#8fa08a', true]);
  const cape = of('cape');
  assert.deepEqual([cape.strap, cape.cape, cape.scarf, cape.collarEnabled, cape.enabled], ['#8fa08a', true, false, false, false]);
  assert.deepEqual([cape.capePattern, cape.capeHem], ['plain', 'round']);
  const daisy = buildNameTagConfigForCat({ catId: 'cat', collarColor: 'red', neckwear: 'cape', capePattern: 'daisy', capeHem: 'zigzag', catNameTags: tags });
  assert.deepEqual([daisy.capePattern, daisy.capeHem], ['daisy', 'zigzag']);
});

test('K62: neckwear is the collar unless it says scarf or none', () => {
  assert.equal(normalizeNeckwear('scarf'), 'scarf');
  assert.equal(normalizeNeckwear('cape'), 'cape');
  assert.equal(normalizeNeckwear('none'), 'none');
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

test('K111: with no neckwear the colour still goes to the tail ribbon', () => {
  const c = buildNameTagConfigForCat({ catId: 'cat', collarColor: 'blue', neckwear: 'none', catNameTags: tags });
  assert.deepEqual([c.scarf, c.collarEnabled, c.enabled, c.strap], [false, false, false, 'blue']);
});
