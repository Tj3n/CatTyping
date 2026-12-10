// Parity trace for cat-scene3d's name tag (crates/cat-scene3d/src/name_tag.rs): runs the real CatNameTag2D
// (src/cat2d/catNameTag2d.ts, bundled with esbuild) in node on the recording context of lib/canvas-recorder.mjs,
// over scripted cases, and writes crates/cat-scene3d/tests/fixtures/canvas/nametag-node.json: each case's script
// with the ops every action drew. crates/cat-scene3d/tests/parity_nametag.rs runs the same scripts through NameTag
// and compares. Math.random (kick) is the seeded cat_core::time::Rng, one per case.
// Run: node scripts/parity/nametag.mjs
import { build } from 'esbuild';
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { recordContext } from './lib/canvas-recorder.mjs';
import { Rng } from './lib/env.mjs';

const repo = join(dirname(fileURLToPath(import.meta.url)), '../..');
const outFile = join(repo, 'crates/cat-scene3d/tests/fixtures/canvas/nametag-node.json');
const bundle = join(repo, 'target/parity/nametag-bundle.mjs');

await build({
  stdin: {
    contents: [
      "export { CatNameTag2D } from './src/cat2d/catNameTag2d.ts';",
      "export { DEFAULT_CAT_NAME_TAG } from './src/cat/catNameTag.ts';",
    ].join('\n'),
    resolveDir: repo,
    sourcefile: 'parity-entry.ts',
    loader: 'ts',
  },
  bundle: true, format: 'esm', platform: 'node', outfile: bundle, logLevel: 'error',
});
const { CatNameTag2D, DEFAULT_CAT_NAME_TAG } = await import(pathToFileURL(bundle).href);

// The fake text width both sides use: the font's px size (the second word of ctx.font) times 0.55 per code point.
const measure = (font, text) => parseFloat(font.split(' ')[1]) * 0.55 * [...text].length;

/** A config with the tag and collar on; `o` overrides. */
const on = (o = {}) => ({ ...DEFAULT_CAT_NAME_TAG, enabled: true, collarEnabled: true, ...o });
// Both drawings: the 3D engine's (paintCollar: no strap, head straight) and the 2D cat's (strap, head tilted).
const DRAWS = [{ do: 'draw', args: [80, 14, 58, 0, false] }, { do: 'draw', args: [80, 14, 58, 0.3, true] }];
const still = (name, seed, ...configs) => ({ name, seed, script: [...configs.map((config) => ({ do: 'config', config })), ...DRAWS] });

const CASES = [];
let seed = 1;
CASES.push({ name: 'default-off', seed: seed++, script: [...DRAWS] });
for (const material of ['silver', 'gold', 'rose', 'cobalt', 'obsidian', 'cream', 'crimson']) CASES.push(still(`material-${material}`, seed++, on({ material })));
for (const strap of ['red', 'blue', 'caramel', 'pink', 'green', 'black', 'steelchain', 'chain']) CASES.push(still(`strap-${strap}`, seed++, on({ strap })));
for (const size of ['compact', 'standard', 'large']) CASES.push(still(`size-${size}`, seed++, on({ size, name: 'Mochi' })));
for (const fontStyle of ['rounded', 'pixel', 'serif', 'hand']) CASES.push(still(`font-${fontStyle}`, seed++, on({ fontStyle })));
CASES.push(still('bell-off', seed++, on({ withBell: false })));
CASES.push(still('paw-on', seed++, on({ showPawIcon: true })));
CASES.push(still('paw-on-empty-name', seed++, on({ showPawIcon: true, name: '' })));
CASES.push(still('empty-name', seed++, on({ name: '' })));
CASES.push(still('blank-name', seed++, on({ name: '   ' })));
// "Mochi" shrinks part way; the long one is cut to 8 code points and shrinks to the minimum.
CASES.push(still('fit-mid', seed++, on({ name: 'Mochi', material: 'gold' })));
CASES.push(still('long-name', seed++, on({ name: 'Alexander the Great', strap: 'chain' })));
CASES.push(still('spaces', seed++, on({ name: '  Big \t  Cat  ' })));
CASES.push(still('cjk', seed++, on({ name: '奥利奥', size: 'large' })));
CASES.push(still('cjk-spaces-emoji', seed++, on({ name: '　小猫  咪🐱🐱🐱🐱🐱🐱', fontStyle: 'hand' })));
CASES.push(still('collar-off', seed++, on({ collarEnabled: false })));
CASES.push(still('collar-on-tag-hidden', seed++, on({ enabled: false })));
CASES.push(still('collar-unset-tag-on', seed++, { ...DEFAULT_CAT_NAME_TAG, enabled: true }));
// A config without collarEnabled keeps the last one (setConfig merges), so the collar stays on with the tag hidden.
CASES.push(still('collar-kept-by-merge', seed++, on(), { ...DEFAULT_CAT_NAME_TAG, enabled: false }));

// The swing: the tag switched on (glint + kick), the neck swaying under paintCollar's frames, a new name (kick
// again), the same name (no kick), then still until it settles and paintCollar stops drawing.
const swing = [{ do: 'config', config: on({ name: 'Mochi', showPawIcon: true }) }];
for (let i = 0; i < 40; i++) swing.push({ do: 'paint', dt: 1 / 60, sway: 80 + 6 * Math.sin(i / 3) + (i % 5) * 0.7 });
swing.push({ do: 'config', config: on({ name: 'Oreo', showPawIcon: true }) });
swing.push({ do: 'config', config: on({ name: 'Oreo', showPawIcon: true, material: 'cobalt' }) });
for (let i = 0; i < 160; i++) swing.push({ do: 'paint', dt: i % 7 === 3 ? 1 / 30 : i % 11 === 5 ? 0.2 : 1 / 60, sway: 80 });
// The rest of the API: a typing nudge, a scruff swing, a glint and a kick by hand.
swing.push({ do: 'impulse', side: 1 }, { do: 'impulse', side: -1 }, { do: 'step', args: [1 / 60, 81, 0.8, 0.5] }, { do: 'step', args: [0.0001, 79, -1, 1] });
swing.push({ do: 'glint' }, { do: 'kick', strength: 1.15 }, ...DRAWS);
for (let i = 0; i < 10; i++) swing.push({ do: 'paint', dt: 1 / 60, sway: 79 - i });
CASES.push({ name: 'swing', seed: seed++, script: swing });

const realRandom = Math.random;
for (const c of CASES) {
  // Cases share action objects (DRAWS); each gets its own copies to hold its ops.
  c.script = c.script.map((a) => ({ ...a }));
  const rng = new Rng(c.seed);
  Math.random = () => rng.range(0, 1);
  const tag = new CatNameTag2D();
  // paintCollar (src/cat3d/cat3dEngine.ts) is private to the engine; these are its lines.
  let collarDirty = false;
  for (const a of c.script) {
    const ctx = recordContext(null, measure);
    switch (a.do) {
      case 'config': tag.setConfig(a.config); break;
      case 'draw': tag.drawCollarTag(ctx, ...a.args); break;
      case 'step': tag.step(...a.args); break;
      case 'glint': tag.triggerGlint(); break;
      case 'kick': tag.kick(a.strength); break;
      case 'impulse': tag.onTypingImpulse(a.side); break;
      case 'paint': {
        tag.step(a.dt, a.sway, 0, 0);
        const moving = tag.isAnimating();
        if (!moving && !collarDirty) break;
        collarDirty = moving;
        ctx.clearRect(0, 0, 160, 90);
        tag.drawCollarTag(ctx, 80, 14, 58, 0, false);
        break;
      }
      default: throw new Error(`unknown action ${a.do}`);
    }
    a.ops = ctx.ops;
  }
}
Math.random = realRandom;

mkdirSync(dirname(outFile), { recursive: true });
const line = (v) => JSON.stringify(v);
const text = [
  '{',
  '  "cases": [',
  CASES.map((c) => [
    `    { "name": ${line(c.name)}, "seed": ${c.seed}, "script": [`,
    c.script.map((a) => {
      const { ops, ...act } = a;
      return [`      { "act": ${line(act)}, "ops": [`, ops.map((o) => `        ${line(o)}`).join(',\n'), '      ] }'].join('\n');
    }).join(',\n'),
    '    ] }',
  ].join('\n')).join(',\n'),
  '  ]',
  '}',
  '',
].join('\n');
writeFileSync(outFile, text);
const paints = CASES.at(-1).script.filter((a) => a.do === 'paint');
console.log(`${CASES.length} cases, ${CASES.reduce((n, c) => n + c.script.reduce((m, a) => m + a.ops.length, 0), 0)} ops; swing painted ${paints.filter((a) => a.ops.length).length} of ${paints.length} frames`);
