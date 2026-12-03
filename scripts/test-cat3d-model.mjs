// Static checks on src/cat3d/catModel3d.js: an ES module the app drives only through its returned API,
// with the demo page, editor and URL switches of the original cat.js removed.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { parse } from '@babel/parser';
import _traverse from '@babel/traverse';

const traverse = _traverse.default ?? _traverse;
const ast = parse(readFileSync(new URL('../src/cat3d/catModel3d.js', import.meta.url), 'utf8'), {
  sourceType: 'module',
});

const HANDLE_KEYS = [
  'clear', 'coats', 'destroy', 'fastForwardToSleep', 'lookAt', 'mouseMoved', 'overHead', 'overPet', 'pause', 'pet',
  'playAct', 'pointerMoved', 'releasePet', 'setInput', 'setOptions', 'setSecure', 'stare', 'state', 'tap',
  'wake', 'wheel', 'mouseChip', 'setPadSource', 'setMood',
];
const CONSTANTS = ['CAMERA_EYE', 'CAMERA_TARGET', 'CAMERA_FOV_WIDE', 'CAMERA_FOV_TALL', 'POINTER_REF_WIDTH'];

/** Paths of every node of `type` in the model. */
function all(type) {
  const found = [];
  traverse(ast, { [type](p) { found.push(p); } });
  return found;
}

const isName = (node, name) => node?.type === 'Identifier' && node.name === name;
const propName = (m) => (m.computed ? null : m.property.name ?? m.property.value);
const keyName = (p) => p.key.name ?? p.key.value;

function exportedNames() {
  const names = [];
  for (const n of ast.program.body) {
    if (n.type !== 'ExportNamedDeclaration') continue;
    const d = n.declaration;
    if (d?.type === 'FunctionDeclaration') names.push(d.id.name);
    if (d?.type === 'VariableDeclaration') for (const v of d.declarations) names.push(v.id.name);
    for (const s of n.specifiers) names.push(s.exported.name);
  }
  return names;
}

function createCat3d() {
  const n = ast.program.body.find(
    (s) => s.type === 'ExportNamedDeclaration' && s.declaration?.type === 'FunctionDeclaration' && s.declaration.id.name === 'createCat3d',
  );
  return n?.declaration;
}

/** The object literal createCat3d returns as its last top-level statement. */
function handleObject() {
  const fn = createCat3d();
  assert.ok(fn, 'createCat3d is not an exported function declaration');
  const ret = fn.body.body.filter((s) => s.type === 'ReturnStatement' && s.argument?.type === 'ObjectExpression');
  assert.equal(ret.length, 1, 'expected exactly one top-level `return { ... }` in createCat3d');
  return ret[0].argument;
}

test('is an ES module importing three', () => {
  const imp = ast.program.body.find((s) => s.type === 'ImportDeclaration' && s.source.value === 'three');
  assert.ok(imp, 'no import from "three"');
  assert.deepEqual(imp.specifiers.map((s) => [s.type, s.local.name]), [['ImportNamespaceSpecifier', 'THREE']]);
});

test('exports createCat3d and no window global', () => {
  assert.ok(exportedNames().includes('createCat3d'));
  assert.ok(createCat3d(), 'createCat3d must be an exported function declaration');
  const assigned = all('AssignmentExpression').filter(
    (p) => p.node.left.type === 'MemberExpression' && isName(p.node.left.object, 'window') && propName(p.node.left) === 'createCat',
  );
  assert.equal(assigned.length, 0, 'window.createCat is still assigned');
});

test('handle has exactly the Cat3dHandle keys', () => {
  const keys = handleObject().properties.map(keyName).sort();
  assert.deepEqual(keys, [...HANDLE_KEYS].sort());
});

test('demo, editor and debug switches are gone', () => {
  const members = all('MemberExpression').map((p) => p.node);
  assert.deepEqual(
    members.filter((m) => isName(m.object, 'location') || propName(m) === 'location').map((m) => m.loc.start.line),
    [],
    'location is read',
  );
  assert.deepEqual(all('Identifier').filter((p) => p.node.name === 'URLSearchParams').map((p) => p.node.loc.start.line), []);
  assert.deepEqual(
    members.filter((m) => isName(m.object, 'navigator') && propName(m) === 'clipboard').map((m) => m.loc.start.line),
    [],
  );
  const listeners = all('CallExpression').filter((p) => {
    const c = p.node.callee;
    return isName(c, 'addEventListener') || (c.type === 'MemberExpression' && propName(c) === 'addEventListener');
  });
  assert.deepEqual(listeners.map((p) => p.node.loc.start.line), [], 'addEventListener is called');
  const cjk = /[㐀-鿿]/;
  const texts = [
    ...all('StringLiteral').map((p) => [p.node.value, p.node.loc.start.line]),
    ...all('TemplateElement').map((p) => [p.node.value.cooked ?? p.node.value.raw, p.node.loc.start.line]),
  ];
  assert.deepEqual(texts.filter(([v]) => cjk.test(v)), [], 'CJK demo text is left');
});

test('chip, zzz and mood overlay classes are namespaced', () => {
  const strings = new Set(all('StringLiteral').map((p) => p.node.value));
  for (const c of ['cat3d-chip', 'cat3d-zzz', 'cat3d-vein', 'cat3d-stars', 'cat3d-heart']) assert.ok(strings.has(c), c);
  assert.ok(!strings.has('chip'), 'bare "chip" class is left');
  assert.ok(!strings.has('zzz'), 'bare "zzz" class is left');
});

test('the camera spin is gone', () => {
  const decl = all('VariableDeclarator').find((p) => isName(p.node.id, 'state') && p.node.init?.type === 'ObjectExpression');
  assert.ok(decl, 'no state object');
  const keys = decl.node.init.properties.map(keyName);
  assert.ok(!keys.includes('spin') && !keys.includes('spinning'), 'state still has spin or spinning');
  const used = all('MemberExpression').filter((p) => isName(p.node.object, 'state') && ['spin', 'spinning'].includes(propName(p.node)));
  assert.deepEqual(used.map((p) => p.node.loc.start.line), [], 'state.spin or state.spinning is used');
});

test('a mood ends a running idle act and blocks new ones, as in 2D', () => {
  // The frame loop drops state.act whenever isIdle is false, and only starts acts while it is true.
  const decl = all('VariableDeclarator').find((p) => isName(p.node.id, 'isIdle'));
  assert.ok(decl, 'no isIdle');
  let readsMood = false;
  decl.traverse({ Identifier(p) { if (p.node.name === 'moodNow') readsMood = true; } });
  assert.ok(readsMood, 'isIdle ignores moodNow, so a lick keeps the eyes shut through a boop');
});

test('setOptions understands sleepMs and fpsCap', () => {
  const method = handleObject().properties.find((p) => keyName(p) === 'setOptions');
  assert.ok(method, 'no setOptions');
  const tested = new Set();
  traverse(method.body, {
    noScope: true,
    BinaryExpression(p) {
      if (p.node.operator === 'in' && p.node.left.type === 'StringLiteral') tested.add(p.node.left.value);
    },
  });
  assert.ok(tested.has('sleepMs'), 'setOptions does not test "sleepMs" in options');
  assert.ok(tested.has('fpsCap'), 'setOptions does not test "fpsCap" in options');
  assert.ok(!tested.has('sleepMinutes'), 'sleepMinutes is replaced by sleepMs');
});

test('the model reads every K35 colour option the adapter sends', () => {
  const decl = all('VariableDeclarator').find((p) => isName(p.node.id, 'overrides'));
  assert.ok(decl, 'no overrides object');
  const keys = decl.node.init.properties.map(keyName);
  for (const k of ['eyeColor', 'eyeColorRight', 'earColor', 'innerEarColor', 'armColor', 'pawColor', 'accentColor']) assert.ok(keys.includes(k), k);
});

test('camera and pointer constants are exported', () => {
  const names = exportedNames();
  for (const c of CONSTANTS) assert.ok(names.includes(c), `${c} is not exported`);
});

test('the paw split comes from cat3dMap', () => {
  const imp = ast.program.body.find((s) => s.type === 'ImportDeclaration' && s.source.value === './cat3dMap.ts');
  assert.ok(imp, 'no import from "./cat3dMap.ts"');
  assert.ok(imp.specifiers.some((s) => s.imported?.name === 'RIGHT_PAW_CODES'), 'RIGHT_PAW_CODES is not imported');
  const own = all('VariableDeclarator').filter((p) => isName(p.node.id, 'rightPawCodes'));
  assert.deepEqual(own.map((p) => p.node.loc.start.line), [], 'rightPawCodes is still declared');
});
