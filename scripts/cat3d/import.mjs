// Turns the obfuscated cat.js (Three.js cat model) into a readable module, and proves
// that renaming its `_0x...` bindings changed no logic.
//
//   node scripts/cat3d/import.mjs <cat.js> --emit-clean <clean.js>
//   node scripts/cat3d/import.mjs <cat.js> --out <model.js> [--map <rename-map.json>]
//   node scripts/cat3d/import.mjs <cat.js> --check <model.js>
//
// The clean stage is: split top-level comma statements, inline the string array lookups,
// run webcrack, drop the dead decoder aliases. Renaming is checked by comparing
// canonical(clean) with canonical(model): both with every binding renamed to v0, v1, ...
import { createHash } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';
import { parse } from '@babel/parser';
import _generate from '@babel/generator';
import _traverse from '@babel/traverse';
import * as t from '@babel/types';
import { webcrack } from 'webcrack';

const traverse = _traverse.default ?? _traverse;
const generate = _generate.default ?? _generate;

export const INPUT_SHA256 = '8a235736dc550f3e4c36b6c40f2be3be9563cba14b128b45689d02060b6bb5be';
export const DEFAULT_MAP = fileURLToPath(new URL('./rename-map.json', import.meta.url));
export const HEADER = [
  '// 3D cat model imported from a fork of KuroCat. MIT License, Copyright (c) 2026 KuroCat Contributors.',
  `// Generated from cat.js (sha256 ${INPUT_SHA256})`,
  '// by scripts/cat3d/import.mjs with names from scripts/cat3d/rename-map.json.',
  '// Commit 1 is generated only (verify with --check); later commits edit this file by hand.',
].join('\n');

const OBFUSCATED_NAME = /^_0x[0-9a-f]+$/;
const parseJs = (code) => parse(code, { sourceType: 'script' });
const gen = (node, opts = {}) => generate(node, { jsescOption: { minimal: true }, ...opts }).code;
const lineOf = (node) => node?.loc?.start.line ?? '?';

// Every scope of the program once, in traversal order, with its own bindings in source order.
function scopesWithBindings(ast) {
  const seen = new Set();
  const out = [];
  let programPath;
  traverse(ast, {
    Program(p) {
      programPath = p;
    },
    Scopable(p) {
      if (seen.has(p.scope)) return;
      seen.add(p.scope);
      out.push(p.scope);
    },
  });
  const ownBindings = (scope) =>
    Object.values(scope.bindings).sort((a, b) => a.identifier.start - b.identifier.start);
  return { programPath, scopes: out, ownBindings };
}

// 1. The rotator call sits in a top-level comma expression, which webcrack misreads.
export function splitTopLevelSequences(code) {
  const ast = parseJs(code);
  ast.program.body = ast.program.body.flatMap((n) =>
    t.isExpressionStatement(n) && t.isSequenceExpression(n.expression)
      ? n.expression.expressions.map((e) => t.expressionStatement(e))
      : [n],
  );
  return gen(ast);
}

// 2. The string array, decoder and rotator are plain top-level functions, so webcrack's
// matcher misses them. Run them in a vm and replace every decoder call by its string.
export function inlineStringArray(code, stats = {}) {
  const ast = parseJs(code);
  const body = ast.program.body;
  const arrFn = body.find(
    (n) =>
      t.isFunctionDeclaration(n) &&
      t.isVariableDeclaration(n.body.body[0]) &&
      t.isArrayExpression(n.body.body[0].declarations[0]?.init),
  );
  if (!arrFn) throw new Error('string array function not found');
  const arrName = arrFn.id.name;
  const decFns = body.filter(
    (n) => t.isFunctionDeclaration(n) && n !== arrFn && gen(n).includes(`${arrName}()`),
  );
  const rots = body.filter((n) => t.isExpressionStatement(n) && gen(n).includes(`(${arrName},`));
  if (decFns.length !== 1 || rots.length !== 1) {
    throw new Error(`expected 1 decoder and 1 rotator, found ${decFns.length} and ${rots.length}`);
  }
  const [decFn] = decFns;
  const [rot] = rots;
  const decName = decFn.id.name;
  const ctx = Object.create(null);
  vm.runInNewContext(
    [gen(arrFn), gen(decFn), gen(rot), `this.__d=${decName};`].join(';\n'),
    ctx,
    { timeout: 10000 },
  );

  let replaced = 0;
  traverse(ast, {
    CallExpression(p) {
      const { callee, arguments: args } = p.node;
      if (!t.isIdentifier(callee) || !t.isNumericLiteral(args[0])) return;
      // Follow the chain of unreassigned `const alias = <ident>` back to the decoder.
      let name = callee.name;
      let scope = p.scope;
      let reachesDecoder = false;
      for (let hop = 0; hop < 20; hop++) {
        const binding = scope.getBinding(name);
        if (!binding) break;
        if (binding.kind === 'hoisted' && binding.path.node === decFn) {
          reachesDecoder = true;
          break;
        }
        const init = binding.path.isVariableDeclarator() && binding.path.node.init;
        if (!t.isIdentifier(init) || binding.constantViolations.length) break;
        name = init.name;
        scope = binding.path.scope;
      }
      if (!reachesDecoder) return;
      const v = ctx.__d(args[0].value, args[1]?.value);
      if (typeof v !== 'string') {
        throw new Error(`decoder returned ${typeof v} for ${args[0].value} at line ${lineOf(p.node)}`);
      }
      p.replaceWith(t.stringLiteral(v));
      replaced++;
    },
  });
  ast.program.body = body.filter((n) => n !== arrFn && n !== decFn && n !== rot);
  stats.decoderName = decName;
  stats.replaced = replaced;
  return gen(ast);
}

// 3. webcrack with a node:vm sandbox (isolated-vm does not build on Node 26). The sandbox runs
// only code webcrack extracted from the input, in an empty context without require/process.
const sandbox = async (code) =>
  JSON.parse(JSON.stringify(vm.runInNewContext(code, Object.create(null), { timeout: 10000 })));
export async function cleanWithWebcrack(code) {
  return (await webcrack(code, { sandbox })).code;
}

// 4. Inlining leaves `const X = <decoder>` aliases behind. They are dead, and without removing
// them the output throws ReferenceError on load, because the decoder itself is gone.
export function dropDecoderAliases(code, decoderName, stats = {}) {
  const ast = parseJs(code);
  const declarators = [];
  traverse(ast, {
    VariableDeclarator(p) {
      if (p.parent.kind === 'const' && t.isIdentifier(p.node.id) && t.isIdentifier(p.node.init)) {
        declarators.push(p);
      }
    },
  });
  // A: the closure of declarators `const X = Y` where Y is the decoder or a binding already in A.
  const aliases = new Set(); // Binding
  const dropped = new Set(); // declarator path
  const inA = (scope, name) => {
    const binding = scope.getBinding(name);
    return binding ? aliases.has(binding) : name === decoderName;
  };
  for (let grew = true; grew; ) {
    grew = false;
    for (const p of declarators) {
      if (dropped.has(p) || !inA(p.scope, p.node.init.name)) continue;
      dropped.add(p);
      aliases.add(p.scope.getBinding(p.node.id.name));
      grew = true;
    }
  }
  traverse(ast, {
    ReferencedIdentifier(p) {
      if (!inA(p.scope, p.node.name)) return;
      const d = p.parentPath;
      if (d.isVariableDeclarator() && d.node.init === p.node && dropped.has(d)) return;
      throw new Error(`string lookup left un-inlined: ${p.node.name} line ${lineOf(p.node)}`);
    },
  });
  for (const p of dropped) p.remove();
  stats.droppedAliases = dropped.size;
  return gen(ast);
}

// Every `_0x...` binding of the clean code, in source order.
export function listBindings(code) {
  const { scopes, ownBindings } = scopesWithBindings(parseJs(code));
  return scopes
    .flatMap(ownBindings)
    .filter((b) => OBFUSCATED_NAME.test(b.identifier.name))
    .map((b) => ({ name: b.identifier.name, kind: b.kind, line: lineOf(b.identifier) }))
    .sort((a, b) => a.line - b.line);
}

const RESERVED = new Set(['arguments', 'eval', 'undefined', 'NaN', 'Infinity']);
function checkMapValue(key, value) {
  if (
    typeof value !== 'string' ||
    !/^[A-Za-z_$][\w$]*$/.test(value) ||
    !t.isValidIdentifier(value) ||
    RESERVED.has(value) ||
    value.startsWith('_0x')
  ) {
    throw new Error(`invalid new name for ${key}: ${JSON.stringify(value)}`);
  }
}

// Rename every `_0x...` binding with map[oldName]; throws on any mismatch between map and code.
export function renameBindings(code, map) {
  for (const [key, value] of Object.entries(map)) checkMapValue(key, value);
  const ast = parseJs(code);
  const { programPath, scopes, ownBindings } = scopesWithBindings(ast);
  const globals = programPath.scope.globals;
  const obfuscated = (scope) => ownBindings(scope).filter((b) => OBFUSCATED_NAME.test(b.identifier.name));

  const seen = new Set();
  const missing = new Set();
  for (const scope of scopes) {
    for (const b of obfuscated(scope)) {
      seen.add(b.identifier.name);
      if (!Object.hasOwn(map, b.identifier.name)) missing.add(b.identifier.name);
    }
  }
  const unknown = Object.keys(map).filter((k) => !seen.has(k));
  if (missing.size || unknown.length) {
    throw new Error(
      [
        missing.size && `rename map is missing ${missing.size} name(s): ${[...missing].join(' ')}`,
        unknown.length && `rename map has ${unknown.length} key(s) with no binding: ${unknown.join(' ')}`,
      ]
        .filter(Boolean)
        .join('\n'),
    );
  }

  const usesOf = (binding) => [...binding.referencePaths, ...binding.constantViolations];
  for (const scope of scopes) {
    for (const binding of obfuscated(scope)) {
      const old = binding.identifier.name;
      const next = map[old];
      const at = `scope at line ${lineOf(scope.block)}`;
      if (scope.hasOwnBinding(next)) throw new Error(`collision ${next} in ${at}`);
      if (Object.hasOwn(globals, next)) throw new Error(`${next} is a free global of the program (${old} in ${at})`);
      // The new name must not capture, or be captured by, a binding of another scope.
      for (const use of usesOf(binding)) {
        for (let s = use.scope; s && s !== scope; s = s.parent) {
          if (s.hasOwnBinding(next)) throw new Error(`${next} shadows ${old} inside ${at}`);
        }
      }
      for (let outer = scope.parent; outer; outer = outer.parent) {
        const other = outer.getOwnBinding(next);
        if (!other) continue;
        for (const use of usesOf(other)) {
          for (let s = use.scope; s && s !== outer; s = s.parent) {
            if (s === scope) throw new Error(`${next} would capture an outer ${next} used inside ${at}`);
          }
        }
      }
      scope.rename(old, next);
    }
  }
  return gen(ast);
}

// The code with every binding renamed to v$0, v$1, ... in traversal order and comments dropped.
// Two codes are the same program up to binding names exactly when their canonical forms are equal.
export function canonical(code) {
  const ast = parseJs(code);
  const names = new Set();
  traverse(ast, {
    Identifier(p) {
      names.add(p.node.name);
    },
  });
  // A fixed prefix: both sides of the check must use the same canonical names.
  if ([...names].some((n) => /^v\$\d+$/.test(n))) throw new Error('canonical: the code already uses v$<n> names');
  const { scopes, ownBindings } = scopesWithBindings(ast);
  let n = 0;
  for (const scope of scopes) {
    for (const binding of ownBindings(scope)) scope.rename(binding.identifier.name, `v$${n++}`);
  }
  return gen(ast, { comments: false });
}

export async function cleanPipeline(source, stats = {}) {
  let code = splitTopLevelSequences(source);
  code = inlineStringArray(code, stats);
  code = await cleanWithWebcrack(code);
  return dropDecoderAliases(code, stats.decoderName, stats);
}

// First differing line of two codes, or null when they are equal.
export function firstDifference(a, b) {
  const x = a.split('\n');
  const y = b.split('\n');
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    if (x[i] !== y[i]) return { line: i + 1, expected: x[i], actual: y[i] };
  }
  return null;
}

// Throws when `model` is not `clean` with renamed bindings; returns the binding count otherwise.
export function checkRename(clean, model) {
  const diff = firstDifference(canonical(clean), canonical(model));
  if (diff) {
    throw new Error(
      `rename check FAILED at canonical line ${diff.line}\n  clean: ${diff.expected}\n  model: ${diff.actual}`,
    );
  }
  return listBindings(clean).length;
}

async function main(argv) {
  const [input, mode, target, ...rest] = argv;
  const modes = ['--emit-clean', '--out', '--check'];
  const mapIdx = rest.indexOf('--map');
  const mapPath = mapIdx >= 0 ? rest[mapIdx + 1] : DEFAULT_MAP;
  if (!input || !modes.includes(mode) || !target || (rest.length && mapIdx < 0) || (mapIdx >= 0 && !mapPath)) {
    console.error('usage: import.mjs <cat.js> (--emit-clean <clean.js> | --out <model.js> [--map <map.json>] | --check <model.js>)');
    return 2;
  }
  const source = await readFile(input, 'utf8');
  const sha = createHash('sha256').update(source).digest('hex');
  if (sha !== INPUT_SHA256) {
    console.error(`unexpected input sha256 ${sha}`);
    return 1;
  }
  const stats = {};
  const clean = await cleanPipeline(source, stats);

  if (mode === '--emit-clean') {
    const bindings = listBindings(clean);
    await writeFile(target, clean);
    await writeFile(`${target}.bindings.json`, `${JSON.stringify(bindings, null, 1)}\n`);
    const lines = new Map();
    for (const b of bindings) lines.set(b.name, [...(lines.get(b.name) ?? []), b.line]);
    const multi = [...lines].filter(([, l]) => l.length > 1);
    console.log(`string replacements: ${stats.replaced}`);
    console.log(`decoder aliases removed: ${stats.droppedAliases}`);
    console.log(`bindings: ${bindings.length} (${lines.size} distinct names)`);
    console.log(`names bound in more than one scope: ${multi.length}`);
    for (const [name, l] of multi.slice(0, 10)) console.log(`  ${name} at lines ${l.join(', ')}`);
    return 0;
  }

  if (mode === '--out') {
    const map = JSON.parse(await readFile(mapPath, 'utf8'));
    const model = renameBindings(clean, map);
    await writeFile(target, `${HEADER}\n\n${model}\n`);
    console.log(`rename check: OK (${checkRename(clean, await readFile(target, 'utf8'))} bindings)`);
    return 0;
  }

  console.log(`rename check: OK (${checkRename(clean, await readFile(target, 'utf8'))} bindings)`);
  return 0;
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  main(process.argv.slice(2)).then(
    (code) => process.exit(code),
    (err) => {
      console.error(err.message);
      process.exit(1);
    },
  );
}
