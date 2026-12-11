import assert from 'node:assert/strict';
import test from 'node:test';
import { NAME_TAG_KEY, NAME_TAG_SIZE_SCALE, buildNameTagConfigForCat, migrateNameTags } from '../src/cat/catNameTag.ts';
import { CatNameTag2D } from '../src/cat3d/catNameTag2d.ts';

// The fish eye's radius on a standard tag.
const EYE_R = 1.2 * NAME_TAG_SIZE_SCALE.standard;
const isEye = (r) => Math.abs(r - EYE_R) < 1e-9;

/** A 2D context that records arc radii and the text it fills. */
function recordingContext() {
  const calls = { arcs: [], texts: [] };
  const gradient = { addColorStop() {} };
  const ctx = new Proxy({}, {
    get(target, key) {
      if (key === 'arc') return (x, y, r) => calls.arcs.push(r);
      if (key === 'fillText') return (text) => calls.texts.push(text);
      if (key === 'measureText') return (text) => ({ width: text.length * 6 });
      if (key === 'createLinearGradient' || key === 'createRadialGradient') return () => gradient;
      if (key in target) return target[key];
      return () => {};
    },
    set(target, key, value) { target[key] = value; return true; },
  });
  return { ctx, calls };
}

function draw(name) {
  const tag = new CatNameTag2D();
  tag.setConfig({ enabled: true, collarEnabled: true, name, size: 'standard' });
  const { ctx, calls } = recordingContext();
  tag.drawCollarTag(ctx, 80, 14, 58, 0, false);
  return calls;
}

test('K44: a named tag shows the name and no fish eye', () => {
  const calls = draw('Momo');
  assert.ok(calls.texts.includes('Momo'), `texts: ${calls.texts}`);
  assert.ok(!calls.arcs.some(isEye), `the eye was drawn: ${calls.arcs}`);
});

test('K44: a blank tag stays blank, with only the fish eye', () => {
  const calls = draw('');
  assert.deepEqual(calls.texts, [], 'a blank tag fell back to a default name');
  assert.ok(calls.arcs.some(isEye), `no eye: ${calls.arcs}`);
});

test('K44: a cleared name keeps the fish on the collar; the switch still hides it', () => {
  const build = (entry) => buildNameTagConfigForCat({ catId: 'black', collarColor: 'red', catNameTags: { black: entry } });
  const blank = build({ name: '', material: 'cobalt', hidden: false });
  assert.equal(blank.enabled, true);
  assert.equal(blank.name, '');
  assert.equal(build({ name: '', material: 'cobalt', hidden: true }).enabled, false);
  assert.equal(buildNameTagConfigForCat({ catId: 'black', collarColor: 'none', catNameTags: { black: { name: '' } } }).enabled, false);
});

test('K32: the name tag reports motion only while it swings or glints', () => {
  const tag = new CatNameTag2D();
  tag.setConfig({ enabled: true, collarEnabled: true });
  assert.equal(tag.isAnimating(), true); // enabling glints and kicks
  for (let i = 0; i < 300; i++) tag.step(1 / 60, 0, 0, 0);
  assert.equal(tag.isAnimating(), false);
  tag.onTypingImpulse(1);
  assert.equal(tag.isAnimating(), true);
});

test('custom skins: old per-cat tags move to the one cat tag, once', () => {
  assert.equal(NAME_TAG_KEY, 'cat');
  assert.deepEqual(migrateNameTags({ black: { name: 'Mochi', material: 'gold' } }, 'black'), {
    cat: { hidden: false, name: 'Mochi', material: 'gold' },
  });
  // No saved entry: a built-in's default name is kept.
  assert.equal(migrateNameTags(undefined, 'black').cat.name, 'Kuro');
  assert.equal(migrateNameTags({}, 'mine', { id: 'mine', name: 'Tiger', builtin: false }).cat.name, 'Tiger');
  const done = { cat: { name: 'Momo', material: 'rose' }, black: { name: 'Old', material: 'gold' } };
  assert.equal(migrateNameTags(done, 'black'), done);
});

test('custom skins: the tag stays the same when the coat or skin changes', () => {
  const tags = { cat: { name: 'Momo', material: 'rose' } };
  const forCat = (catId) => buildNameTagConfigForCat({ catId: NAME_TAG_KEY, collarColor: 'red', catNameTags: migrateNameTags(tags, catId) });
  assert.deepEqual(forCat('black'), forCat('tiger'));
  assert.equal(forCat('tiger').name, 'Momo');
});
