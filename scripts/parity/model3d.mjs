// Model parity traces (docs/wgpu-port.md P2.2): runs the real 3D model (src/cat3d/catModel3d.js, three r124, bundled
// with esbuild) in node against lib/model-env.mjs, feeds it each timeline's handle calls (the calls the adapter
// makes, as in the behaviour traces), and writes crates/cat-scene3d/tests/fixtures/model/<name>.json: the calls,
// every frame's time, and every SAMPLE-th frame's world matrices, visibility, materials, moving vertices and vertex
// colours of the model's named objects, each canvas texture's drawing when it changed, the DOM overlays as the frame
// left them, and at a timeline's `probes` times the hit probes on a grid. Also uvs.json: three's uvs
// of every textured mesh of a new model. crates/cat-scene3d/tests/parity_model.rs replays the calls and frames
// through Cat3d and compares. The model file is not changed: the bundle adds a line before its `return {` that hands
// the harness its closure objects by name, and two hooks that let a canvas's op list start over where the model
// repaints the whole canvas (paintCoat, paintGlassPaw). The engine's paintCollar and setNameTag (cat3dEngine.ts) run
// here, on the real CatNameTag2D: a timeline's collarPaint is true, false or a name tag config over the default.
// Run: node scripts/parity/model3d.mjs [timeline ...]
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
const UV_STEP = 7;
const UV_MESHES = ['looks.head', 'bodyMesh', 'tailMesh', 'collarMesh', 'looks.labels.KeyA', 'looks.labels.Space',
  'eyes[0].spiral', 'eyes[1].spiral', 'legs.L.glassSprite'];
// The textures sampled: the model's canvases by role, and three of the key letters.
const LABELS = ['KeyA', 'Enter', 'Space'];

const NAMES = `{ catGroup, bodyShearGroup, bodyGroup, bodyMesh, chestPatch, headShearGroup, headGroup, earPivots, tongue,
  chinPatch, mouthMesh, tailMesh, keyboardGroup, keyboardBase, mouseGroup, mouseBody, mouseWheel, leftButtonCover,
  rightButtonCover, legs, eyes, whiskers, collarMesh, foreheadStripes, get pad() { return pad; },
  get butterfly() { return bfMesh && { group: bfMesh.group, wings: bfMesh.group.children.slice(2) }; },
  get bfWing() { return bfMesh && bfMesh.group.children[2].children[1]; },
  tex: { body: bodyPaint.t, head: headPaint.t, tail: tailPaint.t, spiral: spiralTexture, glass: glassPawTexture, collar: collarTexture },
  looks: { head: headGroup.children[0], ears: earPivots.map((p) => p.children[0]), inner: earPivots.map((p) => p.children[1]),
    whisker: whiskers[0].pivot.children, feet: footGroups[0].children, paws: legs.L.foot.children,
    labels: Object.fromEntries(['KeyA', 'Enter', 'Space'].map((c) => [c, keyByCode.get(c).labelMesh])) },
  keyByCode, state, overlay: { camera, zzzEl, veinEl, starsEl, hearts } }`;
const RETURN = '\n  return {\n    coats: coats.map(';
// [source, replacement]: the canvases' ops start over where the model repaints the whole canvas.
const HOOKS = [
  ['function paintCoat(coat) {', 'function paintCoat(coat) {\n    globalThis.__paintCoat(bodyPaint.g, headPaint.g, tailPaint.g, coat);'],
  ['glassPawContext.clearRect(0, 0, 256, 256);', 'glassPawContext.ops.length = 0;\n    glassPawContext.clearRect(0, 0, 256, 256);'],
];
globalThis.__paintCoat = (body, head, tail, coat) => {
  for (const g of coat.ring ? [body, head, tail] : [body, head]) g.ops.length = 0;
};

const inject = {
  name: 'model-names',
  setup(b) {
    b.onResolve({ filter: /^three$/ }, (a) => (a.importer.endsWith('three-shim.mjs') ? undefined : { path: join(repo, 'scripts/parity/lib/three-shim.mjs') }));
    b.onLoad({ filter: /catModel3d\.js$/ }, (a) => {
      const src = readFileSync(a.path, 'utf8');
      if (src.split(RETURN).length !== 2) throw new Error('catModel3d.js: the handle return moved; update RETURN');
      let contents = src.replace(RETURN, `\n  globalThis.__cat3dNodes = ${NAMES};${RETURN}`);
      for (const [from, to] of HOOKS) {
        if (contents.split(from).length !== 2) throw new Error(`catModel3d.js: no single "${from}"; update HOOKS`);
        contents = contents.replace(from, to);
      }
      return { contents, loader: 'js' };
    });
  },
};

await build({
  stdin: {
    contents: [
      "export { createCat3d } from './src/cat3d/catModel3d.js';",
      "export { CatNameTag2D } from './src/cat2d/catNameTag2d.ts';",
      "export { DEFAULT_CAT_NAME_TAG, NAME_TAG_STRAPS } from './src/cat/catNameTag.ts';",
      "export { SphereBufferGeometry, ParametricBufferGeometry, PlaneBufferGeometry } from 'three';",
    ].join('\n'),
    resolveDir: repo,
    sourcefile: 'parity-entry.ts',
    loader: 'ts',
  },
  bundle: true, format: 'esm', platform: 'node',
  outfile: bundle, logLevel: 'error', plugins: [inject], nodePaths: [join(repo, 'node_modules')],
});
const { createCat3d, CatNameTag2D, DEFAULT_CAT_NAME_TAG, NAME_TAG_STRAPS, SphereBufferGeometry, ParametricBufferGeometry,
  PlaneBufferGeometry } = await import(pathToFileURL(bundle).href);

/** A legacy Geometry's uvs as three draws them: per face corner, the buffer geometry's uv at that index. */
function bufferOf(g) {
  const p = g.parameters;
  if (g.type === 'SphereGeometry') return new SphereBufferGeometry(p.radius, p.widthSegments, p.heightSegments, p.phiStart, p.phiLength, p.thetaStart, p.thetaLength);
  if (g.type === 'ParametricGeometry') return new ParametricBufferGeometry(p.func, p.slices, p.stacks);
  if (g.type === 'PlaneGeometry') return new PlaneBufferGeometry(p.width, p.height, p.widthSegments, p.heightSegments);
  return g;
}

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
  for (const [k, v] of Object.entries(nodes)) if (!['keyByCode', 'state', 'tex', 'overlay'].includes(k)) walk(k, v, 0);
  return out;
}

// The engine's name tag half (Cat3dEngine.setNameTag and paintCollar): a timeline's collarPaint (true, false or a
// config over DEFAULT_CAT_NAME_TAG with the tag on) goes to setConfig, then the model gets the painter and the band.
function nameTagEngine() {
  const tag = new CatNameTag2D();
  let dirty = false;
  const paintCollar = (ctx, dt, sway) => {
    // The model sets the canvas transform every frame; it is only part of the drawing when the tag is redrawn.
    if (ctx.ops.at(-1)?.[0] === 'setTransform') ctx.ops.pop();
    tag.step(dt, sway, 0, 0);
    const moving = tag.isAnimating();
    if (!moving && !dirty) return false;
    dirty = moving;
    ctx.ops.length = 0;
    ctx.setTransform(3, 0, 0, 3, 0, 0);
    ctx.clearRect(0, 0, 160, 90);
    tag.drawCollarTag(ctx, 80, 14, 58, 0, false);
    return true;
  };
  return (c) => {
    if (c.call !== 'setOptions' || !('collarPaint' in c.args[0])) return c.args;
    const v = c.args[0].collarPaint;
    const config = { ...DEFAULT_CAT_NAME_TAG, ...(typeof v === 'object' ? { enabled: true, ...v } : { enabled: !!v }) };
    tag.setConfig(config);
    dirty = true;
    const on = tag.isCollarActive();
    const strap = NAME_TAG_STRAPS[config.strap] ?? NAME_TAG_STRAPS.red;
    return [{ ...c.args[0], collarPaint: on ? paintCollar : null, collarBand: on ? { color: strap.color, edge: strap.edgeColor } : null }];
  };
}

/** role -> texture, for a model's closure objects. */
function textures(nodes) {
  return new Map([...Object.entries(nodes.tex), ...[...nodes.keyByCode].map(([code, k]) => [`label:${code}`, k.labelMesh.material.map])]);
}

function sample(nodes, drawn) {
  const roles = new Map([...textures(nodes)].map(([role, t]) => [t, role]));
  const objs = {};
  const verts = {};
  const vcolors = {};
  for (const [name, o] of named(nodes)) {
    // 16 world-matrix values, visible, and the colour of a mesh's flat material as 0xRRGGBB; -1 for none or a
    // textured or vertex-coloured one. Then the material whatever it draws with: its colour (-1 for no material),
    // textured, vertex-coloured, opacity.
    // Then the map's role (null for none), transparent, blending, depthTest and depthWrite.
    const m = (o.isMesh || o.isSprite) && !Array.isArray(o.material) ? o.material : null;
    const color = m && m.color && !m.map && !m.vertexColors ? m.color.getHex() : -1;
    const material = m && m.color
      ? [m.color.getHex(), m.map ? 1 : 0, m.vertexColors ? 1 : 0, r6(m.opacity), m.map ? roles.get(m.map) ?? '?' : null,
        m.transparent ? 1 : 0, m.blending, m.depthTest ? 1 : 0, m.depthWrite ? 1 : 0]
      : [-1, 0, 0, 1, null, 0, 0, 1, 1];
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
  // Each texture's drawing (op list) when it changed since the last sample; the tail's only while the tail maps it,
  // the collar's only while it shows.
  const tex = {};
  const all = textures(nodes);
  for (const role of ['body', 'head', 'tail', 'spiral', 'glass', 'collar', ...LABELS.map((c) => `label:${c}`)]) {
    if (role === 'tail' && nodes.tailMesh.material.map !== all.get('tail')) continue;
    if (role === 'collar' && !nodes.collarMesh.visible) continue;
    const ops = all.get(role).image.getContext('2d').ops;
    const text = JSON.stringify(ops);
    if (drawn.get(role) !== text) {
      drawn.set(role, text);
      tex[role] = JSON.parse(text);
    }
  }
  return { objs, verts, vcolors, keys, tex };
}

// The hit probes on a GRID x GRID grid over -1.05..1.05 (model NDC, y down), row by row; overCollar on a COLLAR_GRID
// grid round the collar, against COLLAR_ALPHA standing in for the painted canvas (parity_model.rs has the same).
const GRID = 21;
const COLLAR_GRID = 31;
const COLLAR_ALPHA = (x, y) => (x < 0 || y < 0 || x >= 480 || y >= 270 ? 0 : ((x >> 4) + (y >> 4)) & 1 ? 255 : 0);

function probes(handle, nodes) {
  const bits = (xs, ys, f) => ys.map((y) => xs.map((x) => (f(x, y) ? 1 : 0)).join('')).join('');
  const axis = (lo, hi, n) => Array.from({ length: n }, (_, i) => r6(lo + ((hi - lo) * i) / (n - 1)));
  const g = axis(-1.05, 1.05, GRID);
  // overBody first: nearestShownHit drops the legs' and tail's stale bounding spheres, which overPet would use.
  const body = bits(g, g, (x, y) => handle.overBody(x, y));
  const out = { pet: bits(g, g, (x, y) => handle.overPet(x, y)), head: bits(g, g, (x, y) => handle.overHead(x, y)), body };
  const c = nodes.collarMesh.getWorldPosition(new nodes.collarMesh.position.constructor()).project(nodes.overlay.camera);
  const grid = [r6(c.x - 0.4), r6(c.x + 0.4), r6(-c.y - 0.1), r6(-c.y + 0.4), COLLAR_GRID];
  const ctx = nodes.tex.collar.image.getContext('2d');
  ctx.getImageData = (x, y) => ({ data: [0, 0, 0, COLLAR_ALPHA(x, y)] });
  out.collar = { grid, hits: bits(axis(grid[0], grid[1], COLLAR_GRID), axis(grid[2], grid[3], COLLAR_GRID), (x, y) => handle.overCollar(x, y)) };
  return out;
}

/** The DOM overlays as the frame left them: stage fractions, opacity; chips [label, x, y px with the fade's 8 px, fade]. */
function anchors(nodes, now, stage) {
  const o = nodes.overlay;
  const at = (el) => [r6(parseFloat(el.style.left) / stage.w), r6(parseFloat(el.style.top) / stage.h)];
  const shown = (el, op) => (el.style.display === 'block' ? (op ? [...at(el), r6(+el.style.opacity)] : at(el)) : null);
  const hearts = [...o.hearts].map((h) => {
    const css = Object.fromEntries(h.style.cssText.split(';').map((kv) => kv.split(':')));
    return [r6(parseFloat(css.left) / stage.w), r6(parseFloat(css.top) / stage.h), +css['--side']];
  });
  const chips = nodes.state.chips.filter((c) => c.el.style.display !== 'none').map((c) => {
    const fade = c.gone ? (now - c.gone) / 240 : 0;
    return [c.el.textContent, r6(parseFloat(c.el.style.left) / stage.w), r6(parseFloat(c.el.style.top) + fade * 8), r6(fade), c.el.style.background ?? null];
  });
  return { zzz: shown(o.zzzEl), vein: shown(o.veinEl, true), stars: shown(o.starsEl, true), hearts, chips };
}

function run(tl) {
  const w = makeModelWorld(tl);
  w.install();
  try {
    let frames = [];
    let samples = [];
    const painted = new Map();
    const collarArgs = nameTagEngine();
    const probeAt = [...tl.probes];
    let handle = null;
    let last = null;
    globalThis.__onRender = (scene) => {
      if (scene.children.length < 3) return; // the outline pass's scene
      frames.push(w.now);
      if (frames.length % SAMPLE === 0) {
        last = { t: w.now, ...sample(globalThis.__cat3dNodes, painted) };
        // The probes see the frame as rendered (the tongue and the yawn's mouth change after renderScene).
        if (probeAt.length && w.now >= probeAt[0]) {
          probeAt.shift();
          last.probes = probes(handle, globalThis.__cat3dNodes);
        }
        samples.push(last);
      }
    };
    // The overlays are placed after renderScene, at the end of the frame.
    globalThis.__afterFrame = (t) => {
      if (last && last.t === t && !last.anchors) last.anchors = anchors(globalThis.__cat3dNodes, t, tl.stage);
    };
    handle = createCat3d(w.element(), { ...INITIAL_OPTIONS, ...tl.options });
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
    delete globalThis.__afterFrame;
    w.uninstall();
  }
}

/** three's uvs of each textured mesh of a new model, every UV_STEP-th. */
function uvs() {
  const w = makeModelWorld({ seed: 1, stage: TIMELINES[0].stage, reducedMotion: false });
  w.install();
  try {
    const handle = createCat3d(w.element(), INITIAL_OPTIONS);
    const out = {};
    for (const [name, o] of named(globalThis.__cat3dNodes)) {
      if (!UV_MESHES.includes(name)) continue;
      const uv = bufferOf(o.geometry).attributes.uv;
      const v = [];
      for (let i = 0; i < uv.count; i += UV_STEP) v.push(r6(uv.getX(i)), r6(uv.getY(i)));
      out[name] = v;
    }
    handle.destroy();
    return out;
  } finally {
    w.uninstall();
  }
}

mkdirSync(outDir, { recursive: true });
const only = process.argv.slice(2);
if (only.length === 0 || only.includes('uvs')) {
  const u = uvs();
  writeFileSync(join(outDir, 'uvs.json'), `{\n  "step": ${UV_STEP},\n${Object.entries(u).map(([n, v]) => `  ${JSON.stringify(n)}: ${JSON.stringify(v)}`).join(',\n')}\n}\n`);
  console.log(`uvs: ${Object.keys(u).join(', ')}`);
}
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
