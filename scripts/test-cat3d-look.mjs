import assert from 'node:assert/strict';
import test from 'node:test';
import { resolveLook } from '../src/cat3d/cat3dMap.ts';
import { DEFAULT_BUILTIN_CATS } from '../src/cat/catSkins.ts';

const black = DEFAULT_BUILTIN_CATS.find((c) => c.id === 'black');
const drawn = { ...black, id: 'tiger', name: 'Tiger', builtin: false };
const coatBased = { ...drawn, id: 'c', name: 'Custom', coat3d: 'orange', coat3dColors: { earColor: '#111111' } };

test('resolveLook: a model coat is drawn as is, an empty one is the tuxedo', () => {
  assert.deepEqual(resolveLook('calico', black), { coat3d: 'calico', colors3d: {}, skin: black });
  assert.deepEqual(resolveLook('', coatBased), { coat3d: 'tuxedo', colors3d: {}, skin: coatBased });
});

test('resolveLook: a coat-based custom skin draws its coat with its tweaks', () => {
  assert.deepEqual(resolveLook('skin', coatBased), { coat3d: 'orange', colors3d: { earColor: '#111111' }, skin: coatBased });
  const plain = { ...coatBased, coat3dColors: undefined };
  assert.deepEqual(resolveLook('skin', plain), { coat3d: 'orange', colors3d: {}, skin: plain });
});

test('resolveLook: a drawn custom skin leaves the coat to the skin', () => {
  assert.deepEqual(resolveLook('skin', drawn), { coat3d: '', colors3d: {}, skin: drawn });
});

test('resolveLook: a missing or built-in cat under "skin" falls back to the tuxedo', () => {
  assert.deepEqual(resolveLook('skin', null), { coat3d: 'tuxedo', colors3d: {}, skin: null });
  assert.equal(resolveLook('skin', black).coat3d, 'tuxedo');
});
