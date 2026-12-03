// Butterfly for the 3D cat's idle scenes: the flight path (pure, no THREE) and the mesh (THREE is passed in).
// The model calls stepFlight every frame, places the mesh at flight.pos, turns it with group.rotation.y = atan2(vel.x, vel.z)
// (the butterfly's nose is +z; skip the turn while vel is zero) and calls flap.

/** @typedef {{ x: number, y: number, z: number }} Vec3 */
/** @typedef {{ x0: number, x1: number, y0: number, y1: number, z0: number, z1: number }} Box */
/**
 * @typedef {Object} Flight
 * @property {Vec3} pos
 * @property {Vec3} vel Units per second, without the flutter bob. Zero while perched.
 * @property {'enter'|'wander'|'land'|'perch'|'exit'} mode
 * @property {Vec3 | null} target Perch point in `land` and `perch`; the model updates it each frame while perched.
 * @property {boolean} done True once an exiting butterfly is out of the frame.
 * @property {Box} box Internal: where it wanders.
 * @property {number} outsideX Internal: |x| of the frame edge plus a margin.
 * @property {Vec3} wp Internal: the waypoint it steers to.
 * @property {number} speed Internal: cruise speed toward `wp`.
 * @property {number} wait Internal: seconds until the next waypoint.
 * @property {number} t Internal: seconds flown, drives the flutter.
 * @property {number} phase Internal: flutter phase offset.
 */

const MAX_SPEED = 1.6;
const DODGE_SPEED = 2.4;
const TURN_RATE = 4; // how fast vel follows the wanted velocity, 1/s
const LAND_TURN_RATE = 10;
const LAND_GAIN = 2; // landing speed = distance * gain, so it slows to a stop on the target
const PERCH_RADIUS = 0.03;
const WP_REACHED = 0.12;
const MARGIN = 0.3; // waypoints stay this far inside the box; the flutter and turn lag stay well under the rest
const BOB_SLOW = 1.0; // vertical flutter, velocity amplitudes (units/s) at 2.3 Hz and 5.1 Hz
const BOB_FAST = 0.5;

const TAU = Math.PI * 2;

/** A random value in [lo, hi] kept `MARGIN` (less in thin boxes) away from both ends. */
function pick(lo, hi, rand) {
  const m = Math.min(MARGIN, (hi - lo) / 4);
  return lo + m + (hi - lo - 2 * m) * rand();
}

const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));

/** Velocity of length `speed` from `from` toward `to`; zero when they coincide. */
function toward(from, to, speed) {
  const dx = to.x - from.x, dy = to.y - from.y, dz = to.z - from.z;
  const d = Math.hypot(dx, dy, dz);
  if (d < 1e-6) return { x: 0, y: 0, z: 0 };
  const k = speed / d;
  return { x: dx * k, y: dy * k, z: dz * k };
}

function newWaypoint(f, rand) {
  const b = f.box;
  f.wp = { x: pick(b.x0, b.x1, rand), y: pick(b.y0, b.y1, rand), z: pick(b.z0, b.z1, rand) };
  f.speed = 0.6 + (MAX_SPEED - 0.6) * rand(); // varied speed gives the short glides and hurries
  f.wait = 0.8 + 0.8 * rand();
}

function steer(f, dt, want, rate) {
  const k = Math.min(1, rate * dt);
  f.vel.x += (want.x - f.vel.x) * k;
  f.vel.y += (want.y - f.vel.y) * k;
  f.vel.z += (want.z - f.vel.z) * k;
}

function move(f, dt, flutter) {
  const bob = flutter ? BOB_SLOW * Math.cos(TAU * 2.3 * f.t + f.phase) + BOB_FAST * Math.cos(TAU * 5.1 * f.t) : 0;
  f.pos.x += f.vel.x * dt;
  f.pos.y += (f.vel.y + bob) * dt;
  f.pos.z += f.vel.z * dt;
}

/**
 * A butterfly just outside the frame on `side`, high in the box, flying in.
 * @param {() => number} rand Uniform [0, 1).
 * @param {Box} box Where it wanders.
 * @param {-1 | 1} side
 * @param {number} outsideX |x| of the start, beyond the frame edge.
 * @returns {Flight}
 */
export function createFlight(rand, box, side, outsideX) {
  const pos = {
    x: side * outsideX,
    y: box.y0 + (box.y1 - box.y0) * (0.7 + 0.3 * rand()),
    z: box.z0 + (box.z1 - box.z0) * rand(),
  };
  /** @type {Flight} */
  const f = {
    pos, vel: { x: 0, y: 0, z: 0 }, mode: 'enter', target: null, done: false,
    box, outsideX, wp: pos, speed: 1.4, wait: 0, t: 0, phase: rand() * TAU,
  };
  newWaypoint(f, rand);
  f.speed = 1.4;
  f.vel = toward(pos, f.wp, f.speed);
  return f;
}

/**
 * Advance the flight by `dt` seconds.
 * @param {Flight} f
 * @param {number} dt
 * @param {() => number} rand
 */
export function stepFlight(f, dt, rand) {
  if (f.done) return;
  f.t += dt;
  if (f.mode === 'perch') {
    if (f.target) Object.assign(f.pos, f.target);
    return;
  }
  if (f.mode === 'land') {
    const d = Math.hypot(f.target.x - f.pos.x, f.target.y - f.pos.y, f.target.z - f.pos.z);
    if (d < PERCH_RADIUS) {
      f.mode = 'perch';
      f.vel = { x: 0, y: 0, z: 0 };
      Object.assign(f.pos, f.target);
      return;
    }
    steer(f, dt, toward(f.pos, f.target, Math.min(MAX_SPEED, d * LAND_GAIN)), LAND_TURN_RATE);
    move(f, dt, false);
    return;
  }
  if (f.mode === 'enter' && f.pos.x >= f.box.x0 && f.pos.x <= f.box.x1) {
    f.mode = 'wander';
    newWaypoint(f, rand);
  } else if (f.mode === 'wander') {
    f.wait -= dt;
    if (f.wait <= 0 || Math.hypot(f.wp.x - f.pos.x, f.wp.y - f.pos.y, f.wp.z - f.pos.z) < WP_REACHED) newWaypoint(f, rand);
  }
  steer(f, dt, toward(f.pos, f.wp, f.speed), TURN_RATE);
  move(f, dt, true);
  if (f.mode === 'exit' && Math.abs(f.pos.x) > f.outsideX) f.done = true;
}

/**
 * Dart up and away from `awayX` (the cat's paw), then go back to wandering. Also leaves a perch.
 * @param {Flight} f
 * @param {number} awayX
 * @param {() => number} rand
 */
export function dodgeFlight(f, awayX, rand) {
  const b = f.box;
  const dir = f.pos.x >= awayX ? 1 : -1;
  f.mode = 'wander';
  f.target = null;
  f.wp = {
    x: clamp(f.pos.x + dir * (0.6 + 0.4 * rand()), b.x0 - MARGIN, b.x1 + MARGIN),
    y: clamp(f.pos.y + 0.5 + 0.3 * rand(), b.y0, b.y1 + MARGIN),
    z: pick(b.z0, b.z1, rand),
  };
  f.speed = DODGE_SPEED;
  f.wait = 0.4 + 0.3 * rand();
  f.vel = toward(f.pos, f.wp, DODGE_SPEED);
}

/**
 * Fly to `point` and perch there. The model keeps `f.target` on the cat's nose or ear while perched.
 * @param {Flight} f
 * @param {Vec3} point
 */
export function landFlight(f, point) {
  f.mode = 'land';
  f.target = { x: point.x, y: point.y, z: point.z };
}

/**
 * Fly out of the frame on the nearer side; `f.done` turns true once it is out.
 * @param {Flight} f
 */
export function leaveFlight(f) {
  const side = f.pos.x < 0 ? -1 : 1;
  f.mode = 'exit';
  f.target = null;
  f.wp = { x: side * (f.outsideX + 0.5), y: f.pos.y + 0.3, z: f.pos.z };
  f.speed = MAX_SPEED;
}

/**
 * Butterfly mesh: a thin dark body and two pairs of flat wings, wingspan about 0.22 units, nose along +z.
 * @param {typeof import('three')} THREE
 * @param {string} color Wing color; the wing edge is a darker shade of it.
 * @returns {{ group: import('three').Group, flap: (nowMs: number, perched: boolean) => void }}
 */
export function createButterflyMesh(THREE, color) {
  const group = new THREE.Group();
  const bodyMat = new THREE.MeshBasicMaterial({ color: '#241c2b' });
  // The fill sits on the edge-colored ellipse; polygon offset keeps it in front without z-fighting.
  const fillMat = new THREE.MeshBasicMaterial({
    color, side: THREE.DoubleSide, polygonOffset: true, polygonOffsetFactor: -4, polygonOffsetUnits: -4,
  });
  const edgeMat = new THREE.MeshBasicMaterial({ color: new THREE.Color(color).multiplyScalar(0.5), side: THREE.DoubleSide });

  const body = new THREE.Mesh(new THREE.CylinderGeometry(0.008, 0.008, 0.1, 6).rotateX(Math.PI / 2), bodyMat);
  const head = new THREE.Mesh(new THREE.SphereGeometry(0.013, 8, 6), bodyMat);
  head.position.z = 0.055;
  group.add(body, head);

  /** An ellipse lying flat (XZ plane) centered at (cx, cz) with radii (rx, rz). */
  const ellipse = (mat, cx, cz, rx, rz) => {
    const g = new THREE.CircleGeometry(1, 16).rotateX(-Math.PI / 2).scale(rx, 1, rz).translate(cx, 0, cz);
    return new THREE.Mesh(g, mat);
  };
  // pivots[0] is the left wing pair, pivots[1] the right; each rotates about the body axis (z).
  const pivots = [-1, 1].map(s => {
    const pivot = new THREE.Group();
    pivot.position.z = 0.01;
    for (const [cx, cz, rx, rz] of [[0.065, 0.025, 0.05, 0.05], [0.05, -0.04, 0.035, 0.035]]) {
      pivot.add(ellipse(edgeMat, s * cx, cz, rx, rz), ellipse(fillMat, s * cx, cz, rx * 0.8, rz * 0.8));
    }
    group.add(pivot);
    return pivot;
  });

  const FLAP_HZ = 9;
  const GLIDE_PERIOD_MS = 1500;
  const GLIDE_START_MS = 1260; // wings held up for the last 240 ms of each period
  const GLIDE_ANGLE = 0.5;
  const PERCH_HZ = 0.6;

  /** @param {number} nowMs @param {boolean} perched */
  function flap(nowMs, perched) {
    let angle; // wing lift above horizontal, radians
    if (perched) {
      angle = 0.8 + 0.5 * Math.sin(TAU * PERCH_HZ * nowMs / 1000);
    } else {
      const c = nowMs % GLIDE_PERIOD_MS;
      const w = Math.min(1, c / 60, Math.max(0, (GLIDE_START_MS - c) / 60)); // 0 in the glide, eased in and out
      angle = GLIDE_ANGLE + w * (0.2 + 0.85 * Math.sin(TAU * FLAP_HZ * nowMs / 1000) - GLIDE_ANGLE);
    }
    pivots[0].rotation.z = -angle;
    pivots[1].rotation.z = angle;
  }

  return { group, flap };
}
