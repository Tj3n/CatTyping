// A recording CanvasRenderingContext2D: every call and property set becomes an op, in the shape cat-canvas's
// Recorder writes (crates/cat-canvas/src/lib.rs): [name, ...args] with the JS name; property sets are [prop, value];
// gradients are recorded where they are assigned, as { type, args, stops }; arc/ellipse drop a false anticlockwise
// flag; fillText/strokeText keep maxWidth only when given; measureText is [text, width].
// recordContext(real, measure): `real` is a real 2D context to draw on too (in WebKit), or null (node); `measure`
// gives the width for measureText when there is no real context.

const METHODS = ['save', 'restore', 'translate', 'rotate', 'scale', 'setTransform', 'beginPath', 'moveTo', 'lineTo',
  'quadraticCurveTo', 'bezierCurveTo', 'arc', 'ellipse', 'rect', 'closePath', 'fill', 'stroke', 'clip', 'fillRect',
  'strokeRect', 'clearRect', 'fillText', 'strokeText'];
const PROPS = ['fillStyle', 'strokeStyle', 'lineWidth', 'lineCap', 'lineJoin', 'globalAlpha', 'shadowColor',
  'shadowBlur', 'shadowOffsetX', 'shadowOffsetY', 'font', 'textAlign', 'textBaseline'];
const DEFAULTS = { fillStyle: '#000000', strokeStyle: '#000000', lineWidth: 1, lineCap: 'butt', lineJoin: 'miter',
  globalAlpha: 1, shadowColor: 'rgba(0, 0, 0, 0)', shadowBlur: 0, shadowOffsetX: 0, shadowOffsetY: 0,
  font: '10px sans-serif', textAlign: 'start', textBaseline: 'alphabetic' };

class Gradient {
  constructor(type, args, real) {
    this.type = type;
    this.args = args;
    this.stops = [];
    this.real = real;
  }
  addColorStop(offset, color) {
    this.stops.push([offset, color]);
    this.real?.addColorStop(offset, color);
  }
  toJSON() {
    return { type: this.type, args: this.args, stops: this.stops };
  }
}

export function recordContext(real, measure = () => 0) {
  const ops = [];
  const state = [{ ...DEFAULTS }];
  const ctx = {
    ops,
    canvas: real?.canvas,
    createLinearGradient: (...a) => new Gradient('linear', a, real?.createLinearGradient(...a)),
    createRadialGradient: (...a) => new Gradient('radial', a, real?.createRadialGradient(...a)),
    measureText(text) {
      const width = real ? real.measureText(text).width : measure(state[state.length - 1].font, text);
      ops.push(['measureText', String(text), width]);
      return { width };
    },
  };
  for (const m of METHODS) {
    ctx[m] = (...a) => {
      let args = a;
      if ((m === 'arc' && a.length > 5) || (m === 'ellipse' && a.length > 7)) {
        const n = m === 'arc' ? 5 : 7;
        args = a[n] ? [...a.slice(0, n), true] : a.slice(0, n);
      }
      if ((m === 'fillText' || m === 'strokeText') && a.length > 3 && a[3] === undefined) args = a.slice(0, 3);
      if ((m === 'fill' || m === 'clip') && a.length > 0 && a[0] === undefined) args = [];
      ops.push([m, ...args]);
      if (m === 'save') state.push({ ...state[state.length - 1] });
      if (m === 'restore' && state.length > 1) state.pop();
      real?.[m](...a);
    };
  }
  for (const p of PROPS) {
    Object.defineProperty(ctx, p, {
      get: () => state[state.length - 1][p],
      set: (v) => {
        state[state.length - 1][p] = v;
        ops.push([p, v instanceof Gradient ? v.toJSON() : v]);
        if (real) real[p] = v instanceof Gradient ? v.real : v;
      },
    });
  }
  return ctx;
}
