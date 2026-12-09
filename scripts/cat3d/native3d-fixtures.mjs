// Writes src-tauri/src/native3d/fixtures.json: what three r124 (node_modules/three 0.124.0) computes for the
// generators and curves the native3d port uses, with the inputs src/cat3d/catModel3d.js gives them.
// Run: node scripts/cat3d/native3d-fixtures.mjs
import * as THREE from 'three';
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const out = fileURLToPath(new URL('../../src-tauri/src/native3d/fixtures.json', import.meta.url));
const r6 = (x) => Math.round(x * 1e6) / 1e6;
const v3 = (v) => [r6(v.x), r6(v.y), r6(v.z)];
const positions = (g) => Array.from(g.attributes.position.array, r6);
const indices = (g) => (g.index ? Array.from(g.index.array) : null);
const mesh = (g) => ({ positions: positions(g), indices: indices(g) });
const vec3 = (x, y, z) => new THREE.Vector3(x, y, z);

// Model helpers, copied from catModel3d.js.
const clamp = (value, min, max) => Math.max(min, Math.min(max, value));
const lerp = (a, b, t) => a + (b - a) * t;
const smoothstep = (e0, e1, value) => {
  const r = clamp((value - e0) / (e1 - e0), 0, 1);
  return r * r * (3 - r * 2);
};
const makeProfile = (points) => {
  const curve = new THREE.SplineCurve(points.map(([x, y]) => new THREE.Vector2(x, y)));
  const samples = curve.getPoints(120);
  return (along) => {
    let index = 0;
    while (index < samples.length - 2 && samples[index + 1].x < along) index++;
    const lower = samples[index];
    const upper = samples[index + 1];
    const fraction = clamp((along - lower.x) / Math.max(0.000001, upper.x - lower.x), 0, 1);
    return lower.y + (upper.y - lower.y) * fraction;
  };
};

const fx = {};

fx.euler = Array.from(new THREE.Matrix4().makeRotationFromEuler(new THREE.Euler(0.3, -0.7, 1.1)).elements, r6);

const sampleTs = [0, 0.13, 0.5, 0.97, 1];
const curveSamples = (c) => sampleTs.map((t) => ({ t, point: v3(c.getPoint(t)), tangent: v3(c.getTangent(t)) }));
const tailPoints = [vec3(0.3, 0.36, -0.75), vec3(0.82, 0.2, -0.64), vec3(1.16, 0.3, -0.5), vec3(1.3, 0.58, -0.42), vec3(1.46, 0.8, -0.37), vec3(1.66, 0.87, -0.35)];
fx.tail_points = tailPoints.map(v3);
fx.catmull_tension = curveSamples(new THREE.CatmullRomCurve3(tailPoints, false, 'catmullrom', 0.5));
fx.catmull_centripetal = curveSamples(new THREE.CatmullRomCurve3(tailPoints));

const whiskerPoints = new THREE.QuadraticBezierCurve3(vec3(0, 0, 0), vec3(0.24, 0.005, 0), vec3(0.44, -0.075, 0)).getPoints(14);
fx.quad_bezier = whiskerPoints.map(v3);
fx.whisker_tube = mesh(new THREE.TubeBufferGeometry(new THREE.CatmullRomCurve3(whiskerPoints.slice(0, 7)), 8, 0.008, 5));

const BODY_HEIGHT = 2.5;
const bodyRadiusXPoints = [[0, 0.86], [0.07, 0.9], [0.3, 1], [0.62, 1.03], [0.95, 0.93], [1.3, 0.75], [1.6, 0.58], [1.85, 0.47], [2.02, 0.41], [BODY_HEIGHT, 0.37]];
const bodyRadiusX = makeProfile(bodyRadiusXPoints);
fx.profile_points = bodyRadiusXPoints;
fx.profile = [0, 0.4, 1.3, 2.5].map((a) => [a, r6(bodyRadiusX(a))]);

const earProfile = makeProfile([[0, 0.3], [0.12, 0.285], [0.32, 0.22], [0.48, 0.13], [0.56, 0.062], [0.588, 0]]);
const EAR_HEIGHT = 0.588;
const EAR_DEPTH = 0.5;
fx.ear_lathe = mesh(new THREE.LatheBufferGeometry(Array.from({ length: 29 }, (_, step) => new THREE.Vector2(Math.max(0, earProfile(step / 28 * EAR_HEIGHT)), step / 28 * EAR_HEIGHT)), 32));
fx.inner_ear = mesh(new THREE.ParametricBufferGeometry((acrossT, earT, p) => {
  const earY = lerp(0.1, 0.47, earT);
  const earRadius = earProfile(earY);
  const sweep = (acrossT - 0.5) * 2 * 0.72 * Math.sqrt(Math.max(0, 1 - earT ** 5)) * (0.72 + Math.min(1, earT * 6) * 0.28);
  p.set(earRadius * Math.sin(sweep), earY, earRadius * Math.cos(sweep) * EAR_DEPTH + 0.007);
}, 20, 28));

const bodyFrontZ = makeProfile([[0, 0.4], [0.07, 0.43], [0.3, 0.5], [0.6, 0.54], [0.95, 0.52], [1.3, 0.48], [1.6, 0.46], [1.9, 0.42], [2.02, 0.4], [BODY_HEIGHT, 0.36]]);
const bodyBackZ = makeProfile([[0, -1.14], [0.07, -1.19], [0.3, -1.32], [0.6, -1.38], [0.95, -1.24], [1.3, -1], [1.6, -0.76], [1.9, -0.56], [2.02, -0.5], [BODY_HEIGHT, -0.44]]);
const neckWidth = 1.31;
const shoulderWidth = 1.15;
fx.body = mesh(new THREE.ParametricBufferGeometry((aroundT, heightT, p) => {
  const bodyY = heightT * BODY_HEIGHT;
  const angle = aroundT * Math.PI * 2;
  const baseRound = Math.sqrt(1 - (1 - Math.min(1, bodyY / 0.12)) ** 2);
  const widthScale = (1 + (neckWidth - 1) * smoothstep(1.15, 1.95, bodyY)) * (1 + (shoulderWidth - 1) * smoothstep(0.55, 1.4, bodyY) * (1 - smoothstep(1.6, 2.25, bodyY))) * (1 + smoothstep(1.72, 2.2, bodyY) * 0.34);
  const depthScale = 1 + (widthScale / (1 + smoothstep(1.72, 2.2, bodyY) * 0.34) - 1) * 0.3;
  const topTaper = 1 - smoothstep(2.17, 2.46, bodyY) * 0.8;
  const radiusZ = (bodyFrontZ(bodyY) - bodyBackZ(bodyY)) / 2;
  const centerZ = (bodyFrontZ(bodyY) + bodyBackZ(bodyY)) / 2;
  p.set(Math.cos(angle) * bodyRadiusX(bodyY) * widthScale * baseRound * topTaper, bodyY, centerZ + (1 - topTaper) * 0.1 + Math.sin(angle) * radiusZ * depthScale * baseRound * topTaper);
}, 56, 44));

fx.sphere_partial = mesh(new THREE.SphereBufferGeometry(0.303, 16, 8, Math.PI / 2, Math.PI / 2, 0, 1.5));
fx.sphere_full = mesh(new THREE.SphereBufferGeometry(1, 40, 28));
fx.box = mesh(new THREE.BoxBufferGeometry(0.04, 0.03, 0.09));

// makeRoundedSlab (Extrude, curveSegments 6, rotateX(-PI/2)): compared as a vertex set plus areas.
const makeRoundedSlab = (width, length, radius, height) => {
  const s = new THREE.Shape();
  const hw = width / 2;
  const hl = length / 2;
  s.moveTo(-hw + radius, -hl);
  s.lineTo(hw - radius, -hl);
  s.quadraticCurveTo(hw, -hl, hw, -hl + radius);
  s.lineTo(hw, hl - radius);
  s.quadraticCurveTo(hw, hl, hw - radius, hl);
  s.lineTo(-hw + radius, hl);
  s.quadraticCurveTo(-hw, hl, -hw, hl - radius);
  s.lineTo(-hw, -hl + radius);
  s.quadraticCurveTo(-hw, -hl, -hw + radius, -hl);
  const g = new THREE.ExtrudeBufferGeometry(s, { depth: height, bevelEnabled: false, curveSegments: 6 });
  g.rotateX(-Math.PI / 2);
  return g;
};
const slabSummary = (g) => {
  const p = g.attributes.position.array;
  const tri = p.length / 9;
  const set = new Map();
  let capArea = 0;
  let sideArea = 0;
  const a = new THREE.Vector3(), b = new THREE.Vector3(), c = new THREE.Vector3(), n = new THREE.Vector3();
  for (let i = 0; i < tri; i++) {
    a.fromArray(p, i * 9); b.fromArray(p, i * 9 + 3); c.fromArray(p, i * 9 + 6);
    n.subVectors(b, a).cross(c.clone().sub(a));
    const area = n.length() / 2;
    // After rotateX(-PI/2) the caps face +-y.
    if (Math.abs(n.y) > 0.999 * n.length()) capArea += area; else sideArea += area;
  }
  for (let i = 0; i < p.length; i += 3) {
    const k = [r6(p[i]), r6(p[i + 1]), r6(p[i + 2])];
    set.set(k.join(','), k);
  }
  const vertices = [...set.values()].sort((u, v) => u[0] - v[0] || u[1] - v[1] || u[2] - v[2]);
  return { triangles: tri, vertices, cap_area: r6(capArea), side_area: r6(sideArea) };
};
fx.slab_1u = slabSummary(makeRoundedSlab(0.18 - 0.03, 0.18 - 0.03, 0.035, 0.09));
fx.board = slabSummary(makeRoundedSlab(0.18 * 15 + 0.2, 0.18 * 5 + 0.2, 0.11, 0.1));

// updateTube on the tail curve, copied from catModel3d.js (TUBE_STEPS 48, TUBE_SIDES 14, TUBE_CAP_STEPS 5).
{
  const TUBE_STEPS = 48, TUBE_SIDES = 14, TUBE_CAP_STEPS = 5, TUBE_ROWS = TUBE_STEPS + 1 + TUBE_CAP_STEPS;
  const curve = new THREE.CatmullRomCurve3(tailPoints, false, 'catmullrom', 0.5);
  const radiusAt = (t) => 0.73 * 0.16 * (1 + (1 - smoothstep(0, 0.16, t)) ** 2 * 0.7);
  const up = vec3(0, 0, 1);
  const out = [];
  const P = vec3(0, 0, 0), T = vec3(0, 0, 0), N = vec3(0, 0, 0), B = vec3(0, 0, 0);
  let endRadius = 0;
  for (let row = 0; row < TUBE_ROWS; row++) {
    let radius;
    if (row <= TUBE_STEPS) {
      const t = row / TUBE_STEPS;
      curve.getPoint(t, P); curve.getTangent(t, T); radius = radiusAt(t);
      if (row === TUBE_STEPS) endRadius = radius;
    } else {
      const capAngle = (row - TUBE_STEPS) / TUBE_CAP_STEPS * Math.PI / 2;
      curve.getPoint(1, P); curve.getTangent(1, T);
      P.addScaledVector(T, endRadius * Math.sin(capAngle));
      radius = endRadius * Math.cos(capAngle);
    }
    N.copy(up).addScaledVector(T, -up.dot(T)).normalize();
    B.crossVectors(T, N);
    for (let col = 0; col < TUBE_SIDES; col++) {
      const ang = col / TUBE_SIDES * Math.PI * 2;
      const no = Math.cos(ang) * radius, bo = Math.sin(ang) * radius;
      out.push(r6(P.x + N.x * no + B.x * bo), r6(P.y + N.y * no + B.y * bo), r6(P.z + N.z * no + B.z * bo));
    }
  }
  fx.update_tube = out;
}

writeFileSync(out, JSON.stringify(fx));
console.log('wrote', out);
