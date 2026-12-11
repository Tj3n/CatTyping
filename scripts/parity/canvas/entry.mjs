// The canvas parity probe's page script (run by probe.swift in a WKWebView, so measureText and the pixels are
// WebKit's): every 2D context is a recording one (lib/canvas-recorder.mjs) over the real context. ?case=<name>
// runs one case; window.__out gets { case, canvases: [{ role, w, h, ops, png }] } and the title becomes "done <case>".
import { createCat3d } from '../../../src/cat3d/catModel3d.js';
import { drawGlassPaw } from '../../../src/cat/glassPaws.ts';
import { CatNameTag2D } from '../../../src/cat3d/catNameTag2d.ts';
import { DEFAULT_CAT_NAME_TAG } from '../../../src/cat/catNameTag.ts';
import { recordContext } from '../lib/canvas-recorder.mjs';
import { CASES } from './cases.mjs';

const made = [];
const getContext = HTMLCanvasElement.prototype.getContext;
HTMLCanvasElement.prototype.getContext = function (type, ...rest) {
  const real = getContext.call(this, type, ...rest);
  if (type !== '2d' || !real) return real;
  if (!this.__rec) {
    this.__rec = recordContext(real);
    made.push(this);
  }
  return this.__rec;
};
const fresh = (w, h) => {
  const c = document.createElement('canvas');
  c.width = w;
  c.height = h;
  return c;
};
const dump = (role, c) => ({ role, w: c.width, h: c.height, ops: c.__rec.ops, png: c.toDataURL('image/png') });

const name = new URLSearchParams(location.search).get('case');
const spec = CASES.find((c) => c.name === name);
const out = { case: name, canvases: [] };
if (spec.kind === 'model') {
  // createCat3d paints the key labels, the coat layers (body, head, tail) and the spiral at build; the collar
  // canvas stays blank and the glass paw is painted on the first glass run (cases of their own below).
  // A case with `set` records only what setOptions(set) paints after the build (custom coats, the collar band).
  const handle = createCat3d(document.getElementById('stage'), spec.options);
  if (spec.set) {
    for (const c of made) c.__rec.ops.length = 0;
    handle.setOptions(spec.set);
  }
  const roles = ['body', 'head', 'tail'];
  let layer = 0;
  for (const c of made) {
    const role = c.width === 128 ? 'spiral' : c.height === 96 ? 'label' : c.width === 256 && layer < 3 ? roles[layer++] : c.width === 480 ? 'collar' : 'other';
    if (spec.roles.includes(role)) out.canvases.push(dump(role, c));
  }
  handle.destroy();
} else if (spec.kind === 'glassPaw') {
  const c = fresh(256, 256);
  const ctx = c.getContext('2d');
  ctx.clearRect(0, 0, 256, 256);
  drawGlassPaw(ctx, 128, 128, 232, spec.fill, spec.line);
  out.canvases.push(dump('glassPaw', c));
} else if (spec.kind === 'nameTag') {
  // As the model and cat3dEngine.paintCollar draw it: a 160 x 90 box at 3x, the strap centre at (80, 14).
  for (const config of spec.configs) {
    const tag = new CatNameTag2D();
    tag.setConfig({ ...DEFAULT_CAT_NAME_TAG, ...config });
    const c = fresh(480, 270);
    const ctx = c.getContext('2d');
    ctx.setTransform(3, 0, 0, 3, 0, 0);
    ctx.clearRect(0, 0, 160, 90);
    tag.drawCollarTag(ctx, 80, 14, 58, 0, false);
    out.canvases.push(dump(JSON.stringify(config), c));
  }
} else if (spec.kind === 'metrics') {
  const ctx = fresh(8, 8).getContext('2d');
  for (const font of spec.fonts) {
    ctx.font = font;
    for (const text of spec.texts) ctx.measureText(text);
  }
  out.canvases.push({ role: 'metrics', w: 8, h: 8, ops: ctx.ops, png: '' });
}
window.__out = out;
document.title = `done ${name}`;
