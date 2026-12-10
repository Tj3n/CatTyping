// The coat objects behind the coat-* canvas cases (crates/cat-scene3d/tests/parity_canvas.rs builds its Coat values
// from them). The model keeps the painted coat in a closure, so this runs it in node as scripts/parity/model3d.mjs
// does (three r124 bundled with esbuild, lib/model-env.mjs as the world) with one line added before the handle's
// `return {` that hands out `paintedCoat`. Each case is created and set exactly as entry.mjs does in WebKit.
// Writes crates/cat-scene3d/tests/fixtures/canvas/coats.json: { "<case>": { coat, collarBand } }.
// Run: node scripts/parity/canvas/coats.mjs
import { build } from 'esbuild';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { makeModelWorld } from '../lib/model-env.mjs';
import { CASES } from './cases.mjs';

const repo = join(dirname(fileURLToPath(import.meta.url)), '../../..');
const bundle = join(repo, 'target/parity/canvas-coats-bundle.mjs');
const RETURN = '\n  return {\n    coats: coats.map(';

const inject = {
  name: 'painted-coat',
  setup(b) {
    b.onResolve({ filter: /^three$/ }, (a) => (a.importer.endsWith('three-shim.mjs') ? undefined : { path: join(repo, 'scripts/parity/lib/three-shim.mjs') }));
    b.onLoad({ filter: /catModel3d\.js$/ }, (a) => {
      const src = readFileSync(a.path, 'utf8');
      if (src.split(RETURN).length !== 2) throw new Error('catModel3d.js: the handle return moved; update RETURN');
      return { contents: src.replace(RETURN, `\n  globalThis.__cat3dPaintedCoat = () => paintedCoat;${RETURN}`), loader: 'js' };
    });
  },
};

mkdirSync(dirname(bundle), { recursive: true });
await build({
  entryPoints: [join(repo, 'src/cat3d/catModel3d.js')], bundle: true, format: 'esm', platform: 'node',
  outfile: bundle, logLevel: 'error', plugins: [inject], nodePaths: [join(repo, 'node_modules')],
});
const { createCat3d } = await import(pathToFileURL(bundle).href);

const out = {};
for (const spec of CASES.filter((c) => c.name.startsWith('coat-'))) {
  const w = makeModelWorld({ seed: 1, stage: { w: 420, h: 440 }, reducedMotion: false });
  w.install();
  try {
    const handle = createCat3d(w.element(), spec.options);
    if (spec.set) handle.setOptions(spec.set);
    // A copy: JSON drops the coat's undefined fields, as the Rust Coat's None.
    out[spec.name] = { coat: JSON.parse(JSON.stringify(globalThis.__cat3dPaintedCoat())), collarBand: spec.set?.collarBand ?? null };
    handle.destroy();
  } finally {
    w.uninstall();
  }
}
const lines = Object.entries(out).map(([k, v]) => `  ${JSON.stringify(k)}: ${JSON.stringify(v)}`);
writeFileSync(join(repo, 'crates/cat-scene3d/tests/fixtures/canvas/coats.json'), `{\n${lines.join(',\n')}\n}\n`);
console.log(`coats.json: ${lines.length} coats`);
// The model's timers would keep node running.
process.exit(0);
