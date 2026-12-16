import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { BUILTIN_CAT_NAMES, hasBuiltinName } from '../src/cat/catSkins.ts';

test('K43: BUILTIN_CAT_NAMES matches the built-in cats in builtin.rs', () => {
  const rust = readFileSync(new URL('../src-tauri/src/cats/builtin.rs', import.meta.url), 'utf8');
  const pairs = [...rust.matchAll(/id: "([^"]+)"\.to_string\(\),\s*name: "([^"]+)"\.to_string\(\),/g)];
  assert.ok(pairs.length >= 7, `found ${pairs.length} built-in cats in builtin.rs`);
  assert.deepEqual(Object.fromEntries(pairs.map(([, id, name]) => [id, name])), BUILTIN_CAT_NAMES);
});

test('K43: a built-in patched over MCP keeps its translated name unless the patch renamed it', () => {
  assert.equal(hasBuiltinName('black', 'Black Cat', true), true);
  assert.equal(hasBuiltinName('black', 'Black Cat', undefined), true);
  // patch_cat saves a built-in as a custom cat (builtin: false) under the built-in's own name.
  assert.equal(hasBuiltinName('black', 'Black Cat', false), true);
  assert.equal(hasBuiltinName('tuxedo', 'Tuxedo', false), true);
  assert.equal(hasBuiltinName('black', 'Midnight', false), false);
  assert.equal(hasBuiltinName('banded-test', 'Banded', false), false);
});
