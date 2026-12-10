//! The butterfly of the idle scenes: its flight path (src/cat3d/butterfly3d.js, line for line) and its mesh.
use super::*;

/// Mesh scale: at 1 (wingspan 0.22) it reads as a dot in the 420 px window.
pub(super) const BF_SCALE: f64 = 1.8;
const MAX_SPEED: f64 = 1.6;
const DODGE_SPEED: f64 = 2.4;
/// How fast vel follows the wanted velocity, 1/s.
const TURN_RATE: f64 = 4.0;
const LAND_TURN_RATE: f64 = 10.0;
/// Landing speed = distance * gain, so it slows to a stop on the target.
const LAND_GAIN: f64 = 2.0;
const PERCH_RADIUS: f64 = 0.03;
const WP_REACHED: f64 = 0.12;
/// Waypoints stay this far inside the box.
const MARGIN: f64 = 0.3;
/// Vertical flutter, velocity amplitudes (units/s) at 2.3 Hz and 5.1 Hz.
const BOB_SLOW: f64 = 1.0;
const BOB_FAST: f64 = 0.5;

/// Where it wanders.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct BfBox {
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
    pub z0: f64,
    pub z1: f64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum FlightMode {
    Enter,
    Wander,
    Land,
    Perch,
    Exit,
}

#[derive(Clone, Debug)]
pub(super) struct Flight {
    pub pos: DVec3,
    /// Units per second, without the flutter bob. Zero while perched.
    pub vel: DVec3,
    pub mode: FlightMode,
    /// The perch point in Land and Perch; the model updates it each frame.
    pub target: Option<DVec3>,
    /// An exiting butterfly is out of the frame.
    pub done: bool,
    bx: BfBox,
    outside_x: f64,
    wp: DVec3,
    speed: f64,
    wait: f64,
    t: f64,
    phase: f64,
}

/// Math.hypot of a difference, as the JS computes distances.
fn dist(a: DVec3, b: DVec3) -> f64 {
    (b - a).length()
}

/// A random value in [lo, hi] kept MARGIN (less in thin boxes) from both ends.
fn pick(lo: f64, hi: f64, rng: &mut Rng) -> f64 {
    let m = MARGIN.min((hi - lo) / 4.0);
    lo + m + (hi - lo - 2.0 * m) * rng.range(0.0, 1.0)
}

/// Velocity of length `speed` from `from` toward `to`; zero when they coincide.
fn toward(from: DVec3, to: DVec3, speed: f64) -> DVec3 {
    let d = dist(from, to);
    if d < 1e-6 {
        return DVec3::ZERO;
    }
    (to - from) * (speed / d)
}

impl Flight {
    /// createFlight: just outside the frame on `side`, high in the box, flying in.
    pub fn new(rng: &mut Rng, bx: BfBox, side: f64, outside_x: f64) -> Flight {
        let y = bx.y0 + (bx.y1 - bx.y0) * (0.7 + 0.3 * rng.range(0.0, 1.0));
        let z = bx.z0 + (bx.z1 - bx.z0) * rng.range(0.0, 1.0);
        let pos = DVec3::new(side * outside_x, y, z);
        let phase = rng.range(0.0, 1.0) * TAU;
        let mut f = Flight { pos, vel: DVec3::ZERO, mode: FlightMode::Enter, target: None, done: false, bx, outside_x, wp: pos, speed: 1.4, wait: 0.0, t: 0.0, phase };
        f.new_waypoint(rng);
        f.speed = 1.4;
        f.vel = toward(pos, f.wp, f.speed);
        f
    }

    fn new_waypoint(&mut self, rng: &mut Rng) {
        let b = self.bx;
        let x = pick(b.x0, b.x1, rng);
        let y = pick(b.y0, b.y1, rng);
        let z = pick(b.z0, b.z1, rng);
        self.wp = DVec3::new(x, y, z);
        // Varied speed gives the short glides and hurries.
        self.speed = 0.6 + (MAX_SPEED - 0.6) * rng.range(0.0, 1.0);
        self.wait = 0.8 + 0.8 * rng.range(0.0, 1.0);
    }

    fn steer(&mut self, dt: f64, want: DVec3, rate: f64) {
        let k = (rate * dt).min(1.0);
        self.vel += (want - self.vel) * k;
    }

    fn advance(&mut self, dt: f64, flutter: bool) {
        let bob = if flutter { BOB_SLOW * (TAU * 2.3 * self.t + self.phase).cos() + BOB_FAST * (TAU * 5.1 * self.t).cos() } else { 0.0 };
        self.pos.x += self.vel.x * dt;
        self.pos.y += (self.vel.y + bob) * dt;
        self.pos.z += self.vel.z * dt;
    }

    /// stepFlight: advance by `dt` seconds.
    pub fn step(&mut self, dt: f64, rng: &mut Rng) {
        if self.done {
            return;
        }
        self.t += dt;
        if self.mode == FlightMode::Perch {
            if let Some(t) = self.target {
                self.pos = t;
            }
            return;
        }
        if self.mode == FlightMode::Land {
            let target = self.target.unwrap();
            let d = dist(self.pos, target);
            if d < PERCH_RADIUS {
                self.mode = FlightMode::Perch;
                self.vel = DVec3::ZERO;
                self.pos = target;
                return;
            }
            self.steer(dt, toward(self.pos, target, MAX_SPEED.min(d * LAND_GAIN)), LAND_TURN_RATE);
            self.advance(dt, false);
            return;
        }
        if self.mode == FlightMode::Enter && self.pos.x >= self.bx.x0 && self.pos.x <= self.bx.x1 {
            self.mode = FlightMode::Wander;
            self.new_waypoint(rng);
        } else if self.mode == FlightMode::Wander {
            self.wait -= dt;
            if self.wait <= 0.0 || dist(self.pos, self.wp) < WP_REACHED {
                self.new_waypoint(rng);
            }
        }
        self.steer(dt, toward(self.pos, self.wp, self.speed), TURN_RATE);
        self.advance(dt, true);
        if self.mode == FlightMode::Exit && self.pos.x.abs() > self.outside_x {
            self.done = true;
        }
    }

    /// dodgeFlight: dart up and away from `away_x` (the cat's paw), then wander again. Also leaves a perch.
    pub fn dodge(&mut self, away_x: f64, rng: &mut Rng) {
        let b = self.bx;
        let dir = if self.pos.x >= away_x { 1.0 } else { -1.0 };
        self.mode = FlightMode::Wander;
        self.target = None;
        let x = clamp(self.pos.x + dir * (0.6 + 0.4 * rng.range(0.0, 1.0)), b.x0 - MARGIN, b.x1 + MARGIN);
        let y = clamp(self.pos.y + 0.5 + 0.3 * rng.range(0.0, 1.0), b.y0, b.y1 + MARGIN);
        let z = pick(b.z0, b.z1, rng);
        self.wp = DVec3::new(x, y, z);
        self.speed = DODGE_SPEED;
        self.wait = 0.4 + 0.3 * rng.range(0.0, 1.0);
        self.vel = toward(self.pos, self.wp, DODGE_SPEED);
    }

    /// landFlight: fly to `point` and perch there.
    pub fn land(&mut self, point: DVec3) {
        self.mode = FlightMode::Land;
        self.target = Some(point);
    }

    /// leaveFlight: out of the frame on the nearer side; `done` once out.
    pub fn leave(&mut self) {
        let side = if self.pos.x < 0.0 { -1.0 } else { 1.0 };
        self.mode = FlightMode::Exit;
        self.target = None;
        self.wp = DVec3::new(side * (self.outside_x + 0.5), self.pos.y + 0.3, self.pos.z);
        self.speed = MAX_SPEED;
    }
}

/// The butterfly mesh's nodes: the group the model moves and the two wing pivots flap turns.
#[derive(Clone, Copy, Default)]
pub(super) struct BfMesh {
    pub group: usize,
    pub pivots: [usize; 2],
    /// The wings' edge and fill ellipses, which paint_butterfly colours.
    pub edges: [usize; 4],
    pub fills: [usize; 4],
}

/// three's CylinderBufferGeometry with one height segment and both caps.
fn cylinder(radius: f64, height: f64, radial: u32) -> MeshData {
    let half = height / 2.0;
    let mut pts = Vec::new();
    let mut idx = Vec::new();
    for y in 0..=1u32 {
        for x in 0..=radial {
            let theta = x as f64 / radial as f64 * TAU;
            pts.push(DVec3::new(radius * theta.sin(), -(y as f64) * height + half, radius * theta.cos()));
        }
    }
    for x in 0..radial {
        let (a, b, c, d) = (x, radial + 1 + x, radial + 2 + x, x + 1);
        idx.extend([a, b, d, b, c, d]);
    }
    for top in [true, false] {
        let sign = if top { 1.0 } else { -1.0 };
        let centers = pts.len() as u32;
        for _ in 1..=radial {
            pts.push(DVec3::new(0.0, half * sign, 0.0));
        }
        let ring = pts.len() as u32;
        for x in 0..=radial {
            let theta = x as f64 / radial as f64 * TAU;
            pts.push(DVec3::new(radius * theta.sin(), half * sign, radius * theta.cos()));
        }
        for x in 0..radial {
            let (c, i) = (centers + x, ring + x);
            idx.extend(if top { [i, i + 1, c] } else { [i + 1, i, c] });
        }
    }
    MeshData::from(pts, idx)
}

impl Cat3d {
    /// createButterflyMesh (built once, hidden until a butterfly scene, which colours it with show_butterfly; the
    /// JS builds one per colour on first use). Wingspan about 0.22 before the model's scale, nose along +z.
    pub(super) fn build_butterfly(&mut self) {
        let color = hex("#ff9f1c");
        let (mut edges, mut fills) = (Vec::new(), Vec::new());
        let group = self.node(None, DVec3::ZERO);
        self.nodes[group].visible = false;
        self.nodes[group].scale = DVec3::splat(BF_SCALE);
        let g = Some(group);
        let body_color = hex("#241c2b");
        let body_mesh = self.mesh(cylinder(0.008, 0.1, 6).transformed(DMat4::from_rotation_x(PI / 2.0)));
        self.part(g, body_mesh, body_color, Side::Front);
        let head_mesh = self.mesh(sphere(0.013, 8, 6, 0.0, TAU, 0.0, PI));
        let head = self.part(g, head_mesh, body_color, Side::Front);
        self.nodes[head].pos.z = 0.055;
        let mut pivots = [0; 2];
        for (i, s) in [-1.0, 1.0].into_iter().enumerate() {
            let pivot = self.node(g, DVec3::new(0.0, 0.0, 0.01));
            for [cx, cz, rx, rz] in [[0.065, 0.025, 0.05, 0.05], [0.05, -0.04, 0.035, 0.035]] {
                // The fill sits on the edge-coloured ellipse; polygon offset layer 1 keeps it in front.
                for (k, layer, c) in [(1.0, 0, color * 0.5), (0.8, 1, color)] {
                    let m = circle(1.0, 16).transformed(
                        DMat4::from_translation(DVec3::new(s * cx, 0.0, cz))
                            * DMat4::from_scale(DVec3::new(rx * k, 1.0, rz * k))
                            * DMat4::from_rotation_x(-PI / 2.0),
                    );
                    let mesh = self.mesh(m);
                    let part = self.part(Some(pivot), mesh, c, Side::Double);
                    self.part_mut(part).layer = layer;
                    if layer == 0 { edges.push(part) } else { fills.push(part) }
                }
            }
            pivots[i] = pivot;
        }
        self.name("butterfly.group", group);
        self.name("butterfly.wings[0]", pivots[0]);
        self.name("butterfly.wings[1]", pivots[1]);
        self.name("bfWing", fills[0]);
        self.bf_mesh = BfMesh { group, pivots, edges: edges.try_into().unwrap(), fills: fills.try_into().unwrap() };
    }

    /// flap: the wings' lift above horizontal.
    pub(super) fn flap(&mut self, now: f64, perched: bool) {
        const FLAP_HZ: f64 = 9.0;
        const GLIDE_PERIOD_MS: f64 = 1500.0;
        // Wings held up for the last 240 ms of each period.
        const GLIDE_START_MS: f64 = 1260.0;
        const GLIDE_ANGLE: f64 = 0.5;
        const PERCH_HZ: f64 = 0.6;
        let angle = if perched {
            0.8 + 0.5 * (TAU * PERCH_HZ * now / 1000.0).sin()
        } else {
            let c = now % GLIDE_PERIOD_MS;
            let w = (c / 60.0).min(((GLIDE_START_MS - c) / 60.0).max(0.0)).min(1.0);
            GLIDE_ANGLE + w * (0.2 + 0.85 * (TAU * FLAP_HZ * now / 1000.0).sin() - GLIDE_ANGLE)
        };
        let [l, r] = self.bf_mesh.pivots;
        self.nodes[l].rot.z = -angle;
        self.nodes[r].rot.z = angle;
    }
}
