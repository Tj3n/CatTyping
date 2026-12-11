import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import test from 'node:test';
import { MODEL_COATS, coat3dLabelKey, isModelCoat } from '../src/cat3d/modelCoats.ts';

test('MODEL_COATS lists the 14 offered presets in model order', () => {
  assert.deepEqual(
    MODEL_COATS.map((c) => c.id),
    ['tuxedo', 'black-green', 'orange', 'tabby', 'calico', 'white', 'blue', 'gray-white', 'orange-white', 'tortie', 'cream', 'silver', 'siamese', 'flame-point'],
  );
  for (const c of MODEL_COATS) {
    assert.match(c.fur, /^#[0-9a-f]{6}$/);
    assert.match(c.eye, /^#[0-9a-f]{6}$/);
  }
});

test('isModelCoat', () => {
  assert.equal(isModelCoat('tortie'), true);
  for (const bad of ['custom', '', undefined, null, 'Tortie']) assert.equal(isModelCoat(bad), false);
});

test('coat3dLabelKey replaces dashes with underscores', () => {
  assert.equal(coat3dLabelKey('flame-point'), 'menu.coat3d_flame_point');
  assert.equal(coat3dLabelKey('tuxedo'), 'menu.coat3d_tuxedo');
});

test('every coat label and the group label exist in all 9 locales', () => {
  const dir = new URL('../locales/', import.meta.url);
  const files = readdirSync(dir).filter((f) => f.endsWith('.json'));
  assert.equal(files.length, 9);
  for (const f of files) {
    const menu = JSON.parse(readFileSync(new URL(f, dir), 'utf8')).menu;
    for (const key of ['menu.coat3d_group', ...MODEL_COATS.map((c) => coat3dLabelKey(c.id))]) {
      const v = menu[key.slice('menu.'.length)];
      assert.ok(typeof v === 'string' && v.length > 0, `${f}: ${key}`);
    }
  }
});

// The model keeps black-blue and black-gold (parity with the Rust model); the menu and settings no longer offer them.
test('the model and the Rust setting check list the same coats as MODEL_COATS', () => {
  const ids = MODEL_COATS.map((c) => c.id);
  const model = readFileSync(new URL('../src/cat3d/catModel3d.js', import.meta.url), 'utf8');
  const coats = model.slice(model.indexOf('const coats = ['), model.indexOf('}];', model.indexOf('const coats = [')));
  const modelIds = [...coats.matchAll(/^ {4}id: "([^"]+)"/gm)].map((m) => m[1]).filter((id) => id !== 'custom' && id !== 'black-blue' && id !== 'black-gold');
  assert.deepEqual(modelIds, ids);
  const config = readFileSync(new URL('../src-tauri/src/config.rs', import.meta.url), 'utf8');
  const list = config.slice(config.indexOf('pub const MODEL_COAT_IDS'), config.indexOf('];', config.indexOf('pub const MODEL_COAT_IDS')));
  assert.deepEqual([...list.matchAll(/"([^"]+)"/g)].map((m) => m[1]), ids);
});
