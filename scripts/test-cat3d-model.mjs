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
  'clear', 'coats', 'destroy', 'fastForwardToSleep', 'keyAt', 'lookAt', 'mouseMoved', 'overBody', 'overHead', 'overPet', 'pause', 'pet',
  'playAct', 'pointerMoved', 'releasePet', 'setInput', 'setOptions', 'setSecure', 'stare', 'state', 'tap',
  'wake', 'wheel', 'mouseChip', 'setPadSource', 'setMood', 'idleScene', 'peekColors', 'overCollar', 'frames',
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
  assert.ok(tested.has('collarPaint'), 'setOptions does not test "collarPaint" in options');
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

/** The declarator named `name`, which must exist. */
function declarator(name) {
  const decl = all('VariableDeclarator').find((p) => isName(p.node.id, name));
  assert.ok(decl, `no ${name}`);
  return decl;
}

const isStateMember = (node, prop) => node?.type === 'MemberExpression' && isName(node.object, 'state') && propName(node) === prop;

/** Assignments `state.<prop> = ...`, optionally only those whose right side is the string `value`. */
function stateAssignments(prop, value) {
  return all('AssignmentExpression').filter(
    (p) => isStateMember(p.node.left, prop) && (value === undefined || (p.node.right.type === 'StringLiteral' && p.node.right.value === value)),
  );
}

test('the stare is time-limited', () => {
  let found = false;
  declarator('isStaring').traverse({ Identifier(p) { if (p.node.name === 'STARE_FOR_MS') found = true; } });
  assert.ok(found, 'isStaring does not use STARE_FOR_MS, so the automatic stare never ends');
});

test('idle pool has stretch and tail', () => {
  const init = declarator('idleActs').node.init;
  assert.equal(init?.type, 'ArrayExpression');
  const acts = init.elements.map((e) => e.value);
  for (const act of ['stretch', 'tail']) assert.ok(acts.includes(act), act);
});

test('autoActs false turns the idle pool off', () => {
  const branch = declarator('idleActs').findParent((p) => p.isIfStatement());
  let guarded = false;
  branch.get('test').traverse({ Identifier(p) { if (p.node.name === 'autoActs') guarded = true; } });
  assert.ok(guarded, 'the idle-act pool runs whatever autoActs says');
  const setOptions = handleObject().properties.find((p) => keyName(p) === 'setOptions');
  let read = false;
  traverse(setOptions.body, {
    noScope: true,
    BinaryExpression(p) { if (p.node.operator === 'in' && p.node.left.value === 'autoActs') read = true; },
  });
  assert.ok(read, 'setOptions does not test "autoActs" in options');
});

test('pounce has a trigger', () => {
  assert.ok(stateAssignments('act', 'pounce').length > 0, 'nothing sets state.act = "pounce"');
});

test('loaf is not pinned to 0', () => {
  const pinned = stateAssignments('loaf').filter((p) => p.node.operator === '=' && p.node.right.type === 'NumericLiteral' && p.node.right.value === 0);
  assert.deepEqual(pinned.map((p) => p.node.loc.start.line), [], 'state.loaf = 0');
});

test('K42: the tail paints coat.ring on a uv-mapped tube, and a custom coat passes ring and ringWide through', () => {
  const tailMap = all('AssignmentExpression').some((p) => p.node.left.type === 'MemberExpression' && propName(p.node.left) === 'map'
    && p.node.left.object.type === 'MemberExpression' && propName(p.node.left.object) === 'tail');
  assert.ok(tailMap, 'nothing sets materials.tail.map');
  const uv = all('CallExpression').some((p) => p.node.callee.type === 'MemberExpression' && propName(p.node.callee) === 'setAttribute'
    && p.node.arguments[0]?.value === 'uv');
  assert.ok(uv, 'the tube geometry has no uv, so a tail texture has nothing to map by');
  const keys = new Set();
  declarator('buildCustomCoat').traverse({ ObjectProperty(p) { keys.add(keyName(p.node)); } });
  for (const k of ['ring', 'ringWide']) assert.ok(keys.has(k), `buildCustomCoat drops ${k}`);
});

test('K45: gray-white is a tabby with a white face blaze, chest and front legs, and long forehead stripes', () => {
  const coat = (id) => {
    const obj = declarator('coats').node.init.elements.find((o) => o.properties.some((p) => keyName(p) === 'id' && p.value.value === id));
    return Object.fromEntries(obj.properties.map((p) => [keyName(p), p.value.value]));
  };
  const gw = coat('gray-white');
  assert.ok(gw.pattern.split(' ').includes('bicolor'), 'gray-white pattern');
  assert.ok(gw.blaze > 0 && gw.blaze < 1, 'gray-white blaze');
  assert.equal(gw.legTop, gw.patch, 'gray-white leg top');
  assert.equal(gw.leg, gw.patch, 'gray-white leg');
  assert.equal(coat('gray-white').brow, true);
  assert.ok(coat('gray-white').pattern.split(' ').includes('tabby'), 'gray-white has no tabby stripes on the body');
  assert.notEqual(coat('gray-white').stripe, coat('gray-white').fur, 'the forehead stripes hide in the fur');
  const fn = all('FunctionDeclaration').find((p) => isName(p.node.id, 'applyCoat'));
  let places = false;
  fn.traverse({ CallExpression(p) { if (isName(p.node.callee, 'placeForeheadStripes')) places = true; } });
  assert.ok(places, 'applyCoat does not re-place the forehead stripes, so switching to or from gray-white keeps the old marks');
});

test('stretch after waking', () => {
  let sets = false;
  declarator('markInput').traverse({ AssignmentExpression(p) { if (isStateMember(p.node.left, 'stretchBy')) sets = true; } });
  assert.ok(sets, 'markInput does not set state.stretchBy');
  const left = all('Identifier').filter((p) => p.node.name === 'wantStretch');
  assert.deepEqual(left.map((p) => p.node.loc.start.line), [], 'wantStretch is still used');
});

test('scenes are quiet-exempt', () => {
  let reads = false;
  declarator('isQuiet').traverse({ MemberExpression(p) { if (isStateMember(p.node, 'scene')) reads = true; } });
  assert.ok(reads, 'isQuiet ignores state.scene, so a scene would run at the quiet frame rate');
});

test('both idle scenes have a stepper, and the butterfly a cleanup', () => {
  const imp = ast.program.body.find((s) => s.type === 'ImportDeclaration' && s.source.value === './butterfly3d.js');
  assert.ok(imp, 'no import from "./butterfly3d.js"');
  const assigned = (table, kind) => all('AssignmentExpression').some(
    (p) => p.node.left.type === 'MemberExpression' && isName(p.node.left.object, table) && propName(p.node.left) === kind,
  );
  for (const kind of ['keyboard', 'butterfly']) assert.ok(assigned('sceneSteppers', kind), `no sceneSteppers.${kind}`);
  assert.ok(assigned('sceneCleanups', 'butterfly'), 'no sceneCleanups.butterfly, so the butterfly stays on screen after the scene');
});

test('the collar strap is painted on the body and the tag follows the body unskewed, so the head covers both', () => {
  const adds = all('CallExpression').filter((p) => {
    const c = p.node.callee;
    return c.type === 'MemberExpression' && propName(c) === 'add' && isName(p.node.arguments[0], 'collarMesh');
  });
  assert.equal(adds.length, 1, 'expected one parent for collarMesh');
  // In bodyShearGroup the lean would skew (stretch) the tag; in headShearGroup it would leave the neck.
  assert.ok(isName(adds[0].node.callee.object, 'catGroup'), 'the tag plane is not in catGroup, so a lean stretches it or moves it off the neck');
  const followsShear = all('CallExpression').some((p) => {
    const c = p.node.callee;
    const arg = p.node.arguments[0];
    return c.type === 'MemberExpression' && propName(c) === 'applyMatrix4' && arg?.type === 'MemberExpression'
      && isName(arg.object, 'bodyShearGroup') && propName(arg) === 'matrix';
  });
  assert.ok(followsShear, "the tag's spot never takes bodyShearGroup.matrix, so it stays put while the strap leans");
  const paintCoat = all('FunctionDeclaration').find((p) => isName(p.node.id, 'paintCoat'));
  let readsBand = false;
  paintCoat.traverse({ Identifier(p) { if (p.node.name === 'collarBand') readsBand = true; } });
  assert.ok(readsBand, 'paintCoat never paints collarBand onto the body texture');
});
