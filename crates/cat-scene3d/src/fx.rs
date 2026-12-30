//! Effects (K104): smoke, fire, sparks, glow, debris and the beam, as plain data in the DrawList like the marks. Each one is a
//! camera-facing quad whose shape the renderer's shader works out; the toon kinds draw with the scene (depth tested,
//! rimmed in ink), the glow kinds over the outline. `FxPool` moves them: particles with velocity, drag, gravity or lift,
//! a size and a life, bursts and one-frame draws, from its own seeded Rng so a scene's effects are the same every run.
use cat_core::time::Rng;
use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FxKind {
    /// A noisy disc of smoke or dust that wears away from the edge.
    Puff,
    /// A teardrop of fire.
    Flame,
    /// A shock ring that grows and thins.
    Ring,
    /// A streak along its velocity (`to`).
    Spark,
    /// A soft halo.
    Glow,
    /// A halo with a four-point star.
    Flare,
    /// A small bright speck.
    Mote,
    /// A ribbon from `at` to `to`, `size` wide at `at`; a cone when `spin` (its width at `to`) is wider. It goes on
    /// past `to` a little, and is cut off where it goes into the desk (y = 0).
    Beam,
    /// A tongue of light licking up from the bottom of its quad, its tip up the screen turned by its spin.
    Wisp,
    /// A thin ring of light, or an arc of `to[0]` radians of it centred up the screen and turned by its spin.
    Arc,
    /// A starburst of sharp rays round a white hot heart.
    Burst,
    /// A tumbling chunk of debris.
    Chunk,
    /// A crosshair of light: a thin ring with four ticks pointing in at a dot, turned by its spin.
    Reticle,
    /// A crown of light thrown up where the beam goes in: sharp spikes fanning up and out, which its seed picks, white
    /// hot and solid along their spines (they cover what is under them, the beam too).
    Splash,
    /// K118: a stage light's flat cartoon cone from `at` to `to`, `size` wide at `at` and `spin` at `to`, fading out along
    /// it. Its seed is its colour, 0xRRGGBB as a number (its ramp is unused).
    Cone,
    /// K118: a soft halo in its seed's colour, as the cone's.
    Lamp,
    /// K118: a glowing music note in its seed's colour, turned by its spin; a beamed pair when `to[0]` is 1.
    Note,
    /// K119: a see-through old screen showing `DrawList::screen`, `size` wide and 3/4 as tall, upright, turned by
    /// `to[0]` radians; `to[1]` is how wild its picture is (0..1, the dark one; -1: its glass is red), `to[2]` how solid its glass. Its age is its power
    /// (0 off, a line, 1 all open), its spin a flash (0..1) and its seed the seconds. In the Soot ramp the
    /// glass is dark.
    Screen,
    /// K126: a raindrop in its seed's colour, a streak along its velocity (`to`); round without one (a droplet, a snowflake).
    Drop,
    /// K126: a jagged bolt of lightning down its quad, turned by its spin, its shape from its seed. It, the sun and the
    /// moon are behind the cat (`behind`).
    Bolt,
    /// K126: a snowflake with six branched arms in its seed's colour, turned by its spin.
    Flake,
    /// K126: a sun with pointed rays, turned by its spin, in a soft halo.
    Sun,
    /// K126: a crescent moon, turned by its spin, in a soft halo.
    Moon,
    /// K139: a sword's slash across its quad, left to right turned by its spin: a thin crescent, fuller toward its head,
    /// bent up by `to[0]` (a part of its half length), `to[1]` as wide. Its age opens it and wears it away from its tail.
    Slash,
}

/// K119: the pixels of `FxKind::Screen`'s picture.
pub const SCREEN_W: usize = 128;
pub const SCREEN_H: usize = 96;

impl FxKind {
    /// Drawn in the scene pass, solid with an ink edge; the others draw as light over the outline.
    pub fn toon(self) -> bool {
        matches!(self, FxKind::Puff | FxKind::Flame | FxKind::Ring | FxKind::Chunk)
    }

    /// Drawn behind the finished cat and its rim; the first in the list is the nearest.
    pub fn behind(self) -> bool {
        matches!(self, FxKind::Bolt | FxKind::Sun | FxKind::Moon)
    }
}

/// The colour steps an effect takes as it ages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FxRamp {
    Fire,
    Smoke,
    Dust,
    /// The cat's power: white core, cyan and blue.
    Atomic,
    Ember,
    Red,
    White,
    /// Dark smoke and charcoal.
    Soot,
}

/// One drawn effect.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FxDraw {
    pub kind: FxKind,
    pub ramp: FxRamp,
    /// Centre, world space.
    pub at: [f32; 3],
    /// Beam: the far end; Spark and Drop: its velocity in world units per second; Arc: `to[0]` is its sweep in radians (0, as
    /// a particle has it: a whole ring); otherwise unused.
    pub to: [f32; 3],
    /// World units (Beam: its width at `at`).
    pub size: f32,
    /// Radians on screen. Beam (which has no turn): its width at `to`, world units; 0 keeps `size`.
    pub spin: f32,
    /// 0..1 of its life.
    pub age: f32,
    pub alpha: f32,
    pub seed: f32,
}

/// One effect alive in the pool: moved, aged and drawn each frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    pub kind: FxKind,
    pub ramp: FxRamp,
    pub pos: Vec3,
    /// World units per second.
    pub vel: Vec3,
    /// World units per second², gravity or lift.
    pub accel: Vec3,
    /// Per second: the speed falls to e^-drag of itself each second.
    pub drag: f32,
    pub home: Option<Home>,
    /// World units, at birth and at death (eased out in between).
    pub size: [f32; 2],
    /// Radians on screen (a flame's tip is up at 0).
    pub spin: f32,
    /// Radians per second.
    pub spin_rate: f32,
    pub alpha: f32,
    /// ms
    pub life: f32,
    /// ms
    pub age: f32,
    pub seed: f32,
}

impl Default for Particle {
    fn default() -> Particle {
        Particle { kind: FxKind::Puff, ramp: FxRamp::Smoke, pos: Vec3::ZERO, vel: Vec3::ZERO, accel: Vec3::ZERO, drag: 0.0, home: None, size: [0.1; 2], spin: 0.0, spin_rate: 0.0, alpha: 1.0, life: 1000.0, age: 0.0, seed: 0.0 }
    }
}

impl Particle {
    fn draw(&self) -> FxDraw {
        let t = if self.life > 0.0 { (self.age / self.life).clamp(0.0, 1.0) } else { 1.0 };
        let grown = 1.0 - (1.0 - t) * (1.0 - t);
        let to = if self.kind == FxKind::Spark { self.vel.into() } else { [0.0; 3] };
        FxDraw { kind: self.kind, ramp: self.ramp, at: self.pos.into(), to, size: self.size[0] + (self.size[1] - self.size[0]) * grown, spin: self.spin, age: t, alpha: self.alpha, seed: self.seed }
    }
}

/// Steers a particle into `to`, circling it on the way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Home {
    pub to: Vec3,
    /// Per second: the distance to `to` falls to e^-pull of itself each second.
    pub pull: f32,
    /// Radians per second round `to`, about the axis toward the camera (+z).
    pub swirl: f32,
}

/// A burst of particles from one point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Emit {
    pub kind: FxKind,
    pub ramp: FxRamp,
    /// How many, both ends included.
    pub count: [u32; 2],
    /// The burst's middle direction; zero: all round.
    pub dir: Vec3,
    /// Half angle round `dir`, radians.
    pub cone: f32,
    /// World units per second.
    pub speed: [f32; 2],
    /// Birth size, world units.
    pub size: [f32; 2],
    /// Death size = birth size × grow.
    pub grow: f32,
    /// ms
    pub life: [f32; 2],
    pub drag: f32,
    pub accel: Vec3,
    pub alpha: f32,
    pub home: Option<Home>,
}

impl Default for Emit {
    fn default() -> Emit {
        Emit { kind: FxKind::Puff, ramp: FxRamp::Smoke, count: [1, 1], dir: Vec3::ZERO, cone: PI, speed: [0.0; 2], size: [0.1; 2], grow: 1.0, life: [1000.0; 2], drag: 0.0, accel: Vec3::ZERO, alpha: 1.0, home: None }
    }
}

/// The live effects: CPU particles (a few hundred cost little, and the scene's tests can see them) and the frame's
/// one-off draws.
pub struct FxPool {
    rng: Rng,
    /// Oldest first.
    live: VecDeque<Particle>,
    once: Vec<FxDraw>,
    /// K119: the picture `FxKind::Screen` shows.
    pub screen: Vec<u8>,
}

/// A glow this far (world units) behind an occluder's edge is gone; nearer the edge it fades.
const COVER: f32 = 0.1;

impl FxPool {
    pub const MAX: usize = 600;

    pub fn new(seed: u64) -> FxPool {
        FxPool { rng: Rng::new(seed), live: VecDeque::new(), once: Vec::new(), screen: Vec::new() }
    }

    pub fn clear(&mut self) {
        self.live.clear();
        self.once.clear();
        self.screen.clear();
    }

    /// Live particles.
    pub fn len(&self) -> usize {
        self.live.len()
    }

    /// No particles and no one-frame draws.
    pub fn is_empty(&self) -> bool {
        self.live.is_empty() && self.once.is_empty()
    }

    /// Ages, moves and expires the particles, and drops the last step's one-frame draws.
    pub fn step(&mut self, dt_ms: f32) {
        self.once.clear();
        let dt = dt_ms / 1000.0;
        self.live.retain_mut(|p| {
            p.age += dt_ms;
            if p.age >= p.life {
                return false;
            }
            p.vel = (p.vel + p.accel * dt) * (-p.drag * dt).exp();
            p.pos += p.vel * dt;
            if let Some(h) = p.home {
                p.pos = h.to + Quat::from_rotation_z(h.swirl * dt) * (p.pos - h.to) * (-h.pull * dt).exp();
            }
            p.spin += p.spin_rate * dt;
            true
        });
    }

    /// A one-frame effect (an eye's halo, the beam), drawn until the next step.
    pub fn push(&mut self, d: FxDraw) {
        self.once.push(d);
    }

    pub fn spawn(&mut self, p: Particle) {
        if self.live.len() >= Self::MAX {
            self.live.pop_front();
        }
        self.live.push_back(p);
    }

    fn rand(&mut self, lo: f32, hi: f32) -> f32 {
        self.rng.range(lo as f64, hi as f64) as f32
    }

    /// A direction within `cone` of `dir`, even over the sphere's cap; all round for a zero `dir`.
    fn direction(&mut self, dir: Vec3, cone: f32) -> Vec3 {
        let (dir, cone) = match dir.try_normalize() {
            Some(d) => (d, cone),
            None => (Vec3::Y, PI),
        };
        let cos = self.rand(cone.cos(), 1.0);
        let turn = self.rand(0.0, TAU);
        let (a, b) = dir.any_orthonormal_pair();
        dir * cos + (a * turn.cos() + b * turn.sin()) * (1.0 - cos * cos).max(0.0).sqrt()
    }

    /// A burst from `at`: `count` particles thrown within `cone` of `dir`, each with its own speed, size, life and seed.
    pub fn emit(&mut self, at: Vec3, e: &Emit) {
        let n = (e.count[0] as f32 + self.rand(0.0, (e.count[1].max(e.count[0]) - e.count[0] + 1) as f32)) as u32;
        for _ in 0..n {
            let vel = self.direction(e.dir, e.cone) * self.rand(e.speed[0], e.speed[1]);
            let size = self.rand(e.size[0], e.size[1]);
            // A flame points the way it is thrown (as the camera sees it, near enough), upright when it is not; anything
            // else turns any way.
            let (spin, spin_rate) = match e.kind {
                FxKind::Flame if vel.truncate().length() > 1e-4 => ((-vel.x).atan2(vel.y) + self.rand(-0.25, 0.25), 0.0),
                FxKind::Flame => (self.rand(-0.3, 0.3), 0.0),
                _ => (self.rand(0.0, TAU), self.rand(-1.0, 1.0)),
            };
            let (life, seed) = (self.rand(e.life[0], e.life[1]), self.rand(0.0, 64.0));
            let (kind, ramp, accel, drag, alpha, home) = (e.kind, e.ramp, e.accel, e.drag, e.alpha, e.home);
            self.spawn(Particle { kind, ramp, pos: at, vel, accel, drag, home, size: [size, size * e.grow], spin, spin_rate, alpha, life, age: 0.0, seed });
        }
    }

    /// A missile's hit, every size and speed × `scale`: a white flash for two frames and a flare, fire puffs bursting
    /// out and rising (white, yellow, orange, red, then smoke), sparks thrown out and falling, a shock ring and slow
    /// smoke that stays 1.5 to 2.5 s. The fire and smoke burst up and toward the camera (+z): they cover what is behind.
    pub fn explosion(&mut self, at: Vec3, scale: f32) {
        let s = scale;
        let one = |kind, ramp, size: [f32; 2], life, spin| Particle { kind, ramp, pos: at, size, life, spin, ..Default::default() };
        self.spawn(one(FxKind::Glow, FxRamp::White, [1.1 * s, 1.3 * s], 33.0, 0.0));
        let spin = self.rand(0.0, TAU);
        self.spawn(one(FxKind::Flare, FxRamp::White, [1.0 * s, 1.5 * s], 240.0, spin));
        let toward = Vec3::new(0.0, 0.6, 1.0);
        self.emit(at, &Emit { kind: FxKind::Flame, ramp: FxRamp::Fire, count: [5, 7], dir: toward, cone: 1.6, speed: [1.4 * s, 2.6 * s], size: [0.4 * s, 0.55 * s], grow: 1.6, life: [550.0, 850.0], drag: 3.5, accel: Vec3::Y * 3.0 * s, ..Default::default() });
        self.emit(at, &Emit { kind: FxKind::Spark, ramp: FxRamp::Fire, count: [10, 16], cone: PI, speed: [3.0 * s, 5.5 * s], size: [0.05 * s, 0.07 * s], grow: 0.6, life: [260.0, 480.0], drag: 1.2, accel: Vec3::Y * -7.0 * s, ..Default::default() });
        self.spawn(one(FxKind::Ring, FxRamp::White, [0.4 * s, 1.7 * s], 220.0, 0.0));
        self.emit(at, &Emit { kind: FxKind::Puff, ramp: FxRamp::Smoke, count: [3, 5], dir: toward, cone: 1.6, speed: [0.25 * s, 0.6 * s], size: [0.55 * s, 0.75 * s], grow: 1.6, life: [1500.0, 2500.0], drag: 1.2, accel: Vec3::Y * 0.12 * s, ..Default::default() });
    }

    /// What to draw, seen from `eye`: the toon effects far to near, then the glow ones (the beam under the rest, then
    /// far to near). A glow behind an occluder (the unit sphere under each matrix) fades over the last `COVER` of its
    /// cover and is dropped at zero; the beam is never hidden.
    pub fn draws(&self, eye: Vec3, occluders: &[Mat4]) -> Vec<FxDraw> {
        let (mut toon, mut glow) = (Vec::new(), Vec::new());
        for mut d in self.live.iter().map(Particle::draw).chain(self.once.iter().copied()) {
            if d.kind.toon() {
                toon.push(d);
                continue;
            }
            if !matches!(d.kind, FxKind::Beam | FxKind::Cone) && !d.kind.behind() {
                let cover = occluders.iter().map(|m| cover(*m, Vec3::from(d.at), eye)).fold(0.0, f32::max);
                d.alpha *= (1.0 - cover / COVER).clamp(0.0, 1.0);
            }
            if d.alpha > 0.0 {
                glow.push(d);
            }
        }
        let far = |d: &FxDraw| eye.distance_squared(Vec3::from(d.at));
        toon.sort_by(|a, b| far(b).total_cmp(&far(a)));
        glow.sort_by(|a, b| (b.kind == FxKind::Beam).cmp(&(a.kind == FxKind::Beam)).then(far(b).total_cmp(&far(a))));
        toon.extend(glow);
        toon
    }
}

/// How far (world units) the line of sight from `p` to `eye` runs inside the edge of the unit sphere under `m`: from
/// its nearest point to the sphere's middle out to the surface. 0 when it misses, or `p` is in front.
fn cover(m: Mat4, p: Vec3, eye: Vec3) -> f32 {
    if m.determinant().abs() < 1e-12 {
        return 0.0;
    }
    let inv = m.inverse();
    let (a, d) = (inv.transform_point3(p), inv.transform_point3(eye) - inv.transform_point3(p));
    let t = (-a.dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
    let c = a + d * t;
    let r = c.length();
    if r >= 1.0 {
        return 0.0;
    }
    let out = if r > 1e-6 { c / r } else { d.normalize_or(Vec3::Z).any_orthonormal_vector() };
    m.transform_vector3(out * (1.0 - r)).length()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glow(at: [f32; 3]) -> FxDraw {
        FxDraw { kind: FxKind::Glow, ramp: FxRamp::Atomic, at, to: [0.0; 3], size: 0.3, spin: 0.0, age: 0.0, alpha: 1.0, seed: 0.0 }
    }

    fn puff(at: [f32; 3]) -> FxDraw {
        FxDraw { kind: FxKind::Puff, ramp: FxRamp::Smoke, ..glow(at) }
    }

    const EYE: Vec3 = Vec3::new(0.0, 0.0, 10.0);

    #[test]
    fn emitted_particles_age_and_expire() {
        let mut pool = FxPool::new(1);
        pool.emit(Vec3::ZERO, &Emit { count: [10, 10], speed: [1.0, 2.0], life: [500.0, 500.0], ..Default::default() });
        assert_eq!(pool.len(), 10);
        pool.step(400.0);
        assert_eq!(pool.len(), 10);
        assert!(pool.draws(EYE, &[]).iter().all(|d| (d.age - 0.8).abs() < 1e-6 && Vec3::from(d.at).length() > 0.3), "aged and moved");
        pool.step(200.0);
        assert_eq!(pool.len(), 0);
        assert!(pool.is_empty());
    }

    #[test]
    fn the_cap_drops_the_oldest() {
        let mut pool = FxPool::new(1);
        for i in 0..650 {
            pool.spawn(Particle { seed: i as f32, ..Default::default() });
        }
        assert_eq!(pool.len(), FxPool::MAX);
        let seeds: Vec<f32> = pool.live.iter().map(|p| p.seed).collect();
        assert_eq!(seeds, (50..650).map(|i| i as f32).collect::<Vec<_>>());
    }

    #[test]
    fn the_same_seed_makes_the_same_burst() {
        let burst = |seed| {
            let mut pool = FxPool::new(seed);
            pool.explosion(Vec3::ZERO, 1.0);
            pool.step(50.0);
            pool.draws(EYE, &[])
        };
        assert_eq!(burst(7), burst(7));
        assert_ne!(burst(7), burst(8));
    }

    #[test]
    fn a_glow_behind_an_occluder_is_hidden() {
        let mut pool = FxPool::new(1);
        pool.push(glow([0.0, 0.0, -2.0]));
        pool.push(glow([0.0, 0.0, 2.0]));
        pool.push(puff([0.0, 0.0, -2.0]));
        pool.push(FxDraw { kind: FxKind::Beam, to: [0.0, 0.0, -3.0], ..glow([0.0, 0.0, -2.0]) });
        let drawn = pool.draws(EYE, &[Mat4::IDENTITY]);
        let at = |kind: FxKind| drawn.iter().filter(|d| d.kind == kind).map(|d| d.at[2]).collect::<Vec<_>>();
        assert_eq!(at(FxKind::Glow), [2.0], "the one behind is hidden");
        assert_eq!(at(FxKind::Puff), [-2.0], "the GPU's depth test hides a toon effect");
        assert_eq!(at(FxKind::Beam), [-2.0], "the beam is never hidden");
        // Near the edge (seen from far away, the sphere's rim at x = 1) it fades: half way at 0.05 inside.
        let mut pool = FxPool::new(1);
        let far = Vec3::new(0.0, 0.0, 1e4);
        for x in [1.01, 0.95, 0.85] {
            pool.push(glow([x, 0.0, -2.0]));
        }
        let alphas: Vec<f32> = pool.draws(far, &[Mat4::IDENTITY]).iter().map(|d| d.alpha).collect();
        assert_eq!(alphas.len(), 2, "{alphas:?}");
        assert!((alphas[0] - 1.0).abs() < 1e-3 && (alphas[1] - 0.5).abs() < 0.01, "{alphas:?}");
        // An ellipsoid: the body, twice as tall as wide.
        let body = Mat4::from_scale(Vec3::new(0.5, 1.0, 0.5));
        let mut pool = FxPool::new(1);
        pool.push(glow([0.0, 0.8, -2.0]));
        pool.push(glow([0.6, 0.0, -2.0]));
        let drawn = pool.draws(far, &[body]);
        assert_eq!(drawn.iter().map(|d| d.at[0]).collect::<Vec<_>>(), [0.6], "hidden inside the tall body, drawn beside it");
    }

    #[test]
    fn one_frame_draws_last_until_the_next_step() {
        let mut pool = FxPool::new(1);
        pool.push(glow([0.0, 1.0, 0.0]));
        assert!(!pool.is_empty());
        assert_eq!(pool.len(), 0, "not a particle");
        assert_eq!(pool.draws(EYE, &[]), [glow([0.0, 1.0, 0.0])], "as given");
        assert_eq!(pool.draws(EYE, &[]).len(), 1, "drawn again until the step");
        pool.step(0.0);
        assert!(pool.draws(EYE, &[]).is_empty());
        assert!(pool.is_empty());
    }

    #[test]
    fn toon_draws_come_first_far_to_near() {
        let mut pool = FxPool::new(1);
        pool.push(glow([0.0, 0.0, 5.0]));
        pool.push(puff([0.0, 0.0, 4.0]));
        pool.push(FxDraw { kind: FxKind::Beam, to: [1.0, 0.0, 0.0], ..glow([0.0, 0.0, 6.0]) });
        pool.push(glow([0.0, 0.0, -5.0]));
        pool.push(FxDraw { kind: FxKind::Ring, ..puff([0.0, 0.0, -4.0]) });
        pool.spawn(Particle { kind: FxKind::Flame, ramp: FxRamp::Fire, pos: Vec3::new(0.0, 0.0, 1.0), ..Default::default() });
        let order: Vec<(FxKind, f32)> = pool.draws(EYE, &[]).iter().map(|d| (d.kind, d.at[2])).collect();
        use FxKind::*;
        assert_eq!(order, [(Ring, -4.0), (Flame, 1.0), (Puff, 4.0), (Beam, 6.0), (Glow, -5.0), (Glow, 5.0)]);
    }

    #[test]
    fn an_explosion_follows_the_recipe() {
        let mut pool = FxPool::new(3);
        pool.explosion(Vec3::new(0.0, 2.0, 1.0), 1.0);
        let count = |pool: &FxPool, kind: FxKind, ramp: FxRamp| pool.draws(EYE, &[]).iter().filter(|d| d.kind == kind && d.ramp == ramp).count();
        assert_eq!(count(&pool, FxKind::Glow, FxRamp::White), 1, "the flash");
        assert_eq!(count(&pool, FxKind::Flare, FxRamp::White), 1);
        assert!((5..=7).contains(&count(&pool, FxKind::Flame, FxRamp::Fire)));
        assert!((10..=16).contains(&count(&pool, FxKind::Spark, FxRamp::Fire)));
        assert_eq!(count(&pool, FxKind::Ring, FxRamp::White), 1);
        assert!((3..=5).contains(&count(&pool, FxKind::Puff, FxRamp::Smoke)));
        // The flash shows for two frames at 60 fps; the fire rises; the sparks fall; the smoke stays 1.5 to 2.5 s.
        let smoke = count(&pool, FxKind::Puff, FxRamp::Smoke);
        let frame = 1000.0 / 60.0;
        pool.step(frame);
        assert_eq!(count(&pool, FxKind::Glow, FxRamp::White), 1);
        pool.step(frame);
        assert_eq!(count(&pool, FxKind::Glow, FxRamp::White), 0);
        for _ in 2..20 {
            pool.step(frame);
        }
        let drawn = pool.draws(EYE, &[]);
        let mean_y = |kind| {
            let ys: Vec<f32> = drawn.iter().filter(|d| d.kind == kind).map(|d| d.at[1]).collect();
            ys.iter().sum::<f32>() / ys.len() as f32
        };
        assert!(mean_y(FxKind::Flame) > 2.05 && mean_y(FxKind::Spark) < 1.9, "{} {}", mean_y(FxKind::Flame), mean_y(FxKind::Spark));
        for _ in 20..89 {
            pool.step(frame);
        }
        assert_eq!(count(&pool, FxKind::Puff, FxRamp::Smoke), smoke, "all the smoke still there at 1.48 s");
        for _ in 89..151 {
            pool.step(frame);
        }
        assert!(pool.is_empty(), "{} left at 2.52 s", pool.len());
    }

    #[test]
    fn homing_particles_spiral_in() {
        let mut pool = FxPool::new(1);
        let to = Vec3::new(0.0, 2.0, 1.0);
        pool.spawn(Particle { kind: FxKind::Mote, ramp: FxRamp::Atomic, pos: to + Vec3::X, home: Some(Home { to, pull: 3.0, swirl: 4.0 }), ..Default::default() });
        pool.step(250.0);
        let p = pool.live[0].pos - to;
        assert!((p.length() - (-0.75f32).exp()).abs() < 1e-4 && (p.y.atan2(p.x) - 1.0).abs() < 1e-3, "{p}");
    }
}
