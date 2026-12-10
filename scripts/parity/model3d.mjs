// Model parity traces (docs/wgpu-port.md P2.2): runs the real 3D model (src/cat3d/catModel3d.js, three r124, bundled
// with esbuild) in node against lib/model-env.mjs, feeds it each timeline's handle calls (the calls the adapter
// makes, as in the behaviour traces), and writes crates/cat-scene3d/tests/fixtures/model/<name>.json: the calls,
// every frame's time, and every SAMPLE-th frame's world matrices, visibility, materials, moving vertices and vertex
// colours of the model's named objects. crates/cat-scene3d/tests/parity_model.rs replays the calls and frames through Cat3d and compares.
// The model file is not changed: the bundle only adds a line before its `return {` that hands the harness its
// closure objects by name. Run: node scripts/parity/model3d.mjs [timeline ...]
import { build } from 'esbuild';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { makeModelWorld } from './lib/model-env.mjs';
import { TIMELINES, INITIAL_OPTIONS } from './lib/model-timelines.mjs';

const repo = join(dirname(fileURLToPath(import.meta.url)), '../..');
const outDir = join(repo, 'crates/cat-scene3d/tests/fixtures/model');
const bundle = join(repo, 'target/parity/model3d-bundle.mjs');
const SAMPLE = 8;
// Every this-many-th vertex of a mesh whose vertices moved.
const VERTEX_STEP = 23;

const NAMES = `{ catGroup, bodyShearGroup, bodyGroup, bodyMesh, chestPatch, headShearGroup, headGroup, earPivots, tongue,
  chinPatch, mouthMesh, tailMesh, keyboardGroup, keyboardBase, mouseGroup, mouseBody, mouseWheel, leftButtonCover,
  rightButtonCover, legs, eyes, whiskers, collarMesh, foreheadStripes, get pad() { return pad; },
  get butterfly() { return bfMesh && { group: bfMesh.group, wings: bfMesh.group.children.slice(2) }; },
  get bfWing() { return bfMesh && bfMesh.group.children[2].children[1]; },
  looks: { head: headGroup.children[0], ears: earPivots.map((p) => p.children[0]), inner: earPivots.map((p) => p.children[1]),
    whisker: whiskers[0].pivot.children, feet: footGroups[0].children, paws: legs.L.foot.children,
    labels: Object.fromEntries(['KeyA', 'Enter', 'Space'].map((c) => [c, keyByCode.get(c).labelMesh])) },
  keyByCode, state }`;
const RETURN = '\n  return {\n    coats: coats.map(';

const inject = {
  name: 'model-names',
  setup(b) {
    b.onResolve({ filter: /^three$/ }, (a) => (a.importer.endsWith('three-shim.mjs') ? undefined : { path: join(repo, 'scripts/parity/lib/three-shim.mjs') }));
    b.onLoad({ filter: /catModel3d\.js$/ }, (a) => {
      const src = readFileSync(a.path, 'utf8');
      if (src.split(RETURN).length !== 2) throw new Error('catModel3d.js: the handle return moved; update RETURN');
      return { contents: src.replace(RETURN, `\n  globalThis.__cat3dNodes = ${NAMES};${RETURN}`), loader: 'js' };
    });
  },
};

await build({
  entryPoints: [join(repo, 'src/cat3d/catModel3d.js')], bundle: true, format: 'esm', platform: 'node',
  outfile: bundle, logLevel: 'error', plugins: [inject], nodePaths: [join(repo, 'node_modules')],
});
const { createCat3d } = await import(pathToFileURL(bundle).href);

const r6 = (x) => Math.round(x * 1e6) / 1e6;

/** name -> Object3D, flattening arrays and plain objects two levels deep (legs.L.rim, eyes[0].iris). */
function named(nodes) {
  const out = new Map();
  const walk = (name, v, depth) => {
    if (!v || typeof v !== 'object') return;
    if (v.isObject3D) {
      out.set(name, v);
      return;
    }
    if (depth >= 2 || v instanceof Map || v.isVector3 || v.isColor) return;
    for (const [k, c] of Object.entries(v)) walk(Array.isArray(v) ? `${name}[${k}]` : `${name}.${k}`, c, depth + 1);
  };
  for (const [k, v] of Object.entries(nodes)) if (k !== 'keyByCode' && k !== 'state') walk(k, v, 0);
  return out;
}

// collarPaint is a painter function in the app (it draws the bell and name tag); a timeline gives true/false.
function collarArgs(c) {
  if (c.call !== 'setOptions' || !('collarPaint' in c.args[0])) return c.args;
  return [{ ...c.args[0], collarPaint: c.args[0].collarPaint ? () => false : null }];
}

function sample(nodes) {
  const objs = {};
  const verts = {};
  const vcolors = {};
  for (const [name, o] of named(nodes)) {
    // 16 world-matrix values, visible, and the colour of a mesh's flat material as 0xRRGGBB; -1 for none or a
    // textured or vertex-coloured one. Then the material whatever it draws with: its colour (-1 for no material),
    // textured, vertex-coloured, opacity.
    const m = o.isMesh && !Array.isArray(o.material) ? o.material : null;
    const color = m && m.color && !m.map && !m.vertexColors ? m.color.getHex() : -1;
    const material = m && m.color ? [m.color.getHex(), m.map ? 1 : 0, m.vertexColors ? 1 : 0, r6(m.opacity)] : [-1, 0, 0, 1];
    objs[name] = [...Array.from(o.matrixWorld.elements, r6), o.visible ? 1 : 0, color, ...material];
    const pos = o.geometry?.attributes?.position;
    if (pos && pos.version > 0 && !o.isInstancedMesh) {
      const v = [];
      for (let i = 0; i < pos.count; i += VERTEX_STEP) v.push(r6(pos.getX(i)), r6(pos.getY(i)), r6(pos.getZ(i)));
      verts[name] = v;
    }
    const col = o.geometry?.attributes?.color;
    if (col && col.version > 0 && !o.isInstancedMesh) {
      const v = [];
      for (let i = 0; i < col.count; i += VERTEX_STEP) v.push(r6(col.getX(i)), r6(col.getY(i)), r6(col.getZ(i)));
      vcolors[name] = v;
    }
  }
  const keys = [];
  for (const [code, k] of nodes.keyByCode) if (k.down || k.glow > 0) keys.push([code, r6(k.y), r6(k.glow)]);
  return { objs, verts, vcolors, keys };
}

function run(tl) {
  const w = makeModelWorld(tl);
  w.install();
  try {
    let frames = [];
    let samples = [];
    globalThis.__onRender = (scene) => {
      if (scene.children.length < 3) return; // the outline pass's scene
      frames.push(w.now);
      if (frames.length % SAMPLE === 0) samples.push({ t: w.now, ...sample(globalThis.__cat3dNodes) });
    };
    const handle = createCat3d(w.element(), { ...INITIAL_OPTIONS, ...tl.options });
    if (!handle) throw new Error('createCat3d returned null');
    // padSource is a function the adapter passes; it returns the trackpad's latest frame (a timeline's padFrame).
    let padFrame = null;
    for (const c of tl.calls) {
      w.run(c.t);
      if (c.call === 'padFrame') {
        padFrame = c.args[0];
        continue;
      }
      if (c.call === 'setPadSource') {
        handle.setPadSource(c.args[0] ? () => padFrame : null);
        continue;
      }
      const args = c.call === 'setInput' ? c.args.map((a) => new Set(a)) : collarArgs(c);
      handle[c.call](...args);
    }
    w.run(tl.end);
    handle.destroy();
    // [t, drawn]: every animateFrame call; the ones frame pacing cut short still ease the mouse and moods.
    const drawn = new Set(frames);
    return { frames: w.attempts.map((t) => [t, drawn.has(t) ? 1 : 0]), samples };
  } finally {
    delete globalThis.__onRender;
    w.uninstall();
  }
}

mkdirSync(outDir, { recursive: true });
const only = process.argv.slice(2);
const line = (v) => JSON.stringify(v);
for (const tl of TIMELINES.filter((t) => only.length === 0 || only.includes(t.name))) {
  const { frames, samples } = run(tl);
  const text = [
    '{',
    `  "name": ${line(tl.name)}, "seed": ${tl.seed}, "reducedMotion": ${tl.reducedMotion}, "end": ${tl.end}, "sample": ${SAMPLE},`,
    `  "stage": ${line(tl.stage)}, "options": ${line({ ...INITIAL_OPTIONS, ...tl.options })},`,
    '  "calls": [',
    tl.calls.map((c) => `    ${line(c)}`).join(',\n'),
    '  ],',
    `  "frames": ${line(frames)},`,
    '  "samples": [',
    samples.map((s) => `    ${line(s)}`).join(',\n'),
    '  ]',
    '}',
    '',
  ].join('\n');
  writeFileSync(join(outDir, `${tl.name}.json`), text);
  const names = samples.length ? Object.keys(samples[0].objs).length : 0;
  console.log(`${tl.name}: ${tl.calls.length} calls, ${frames.length} frames, ${samples.length} samples of ${names} objects, ${(text.length / 1e6).toFixed(2)} MB`);
}
// The model's timers would keep node running.
process.exit(0);
