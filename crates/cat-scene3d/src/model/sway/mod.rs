//! K63: one spring-bone rig for every accessory. A rig hangs from an anchor (the head for hats), its bones bend as
//! damped springs toward their rest shape, a key press kicks them and adds a short shiver, the anchor's acceleration
//! drags them, and their tips keep clear of the cat's colliders. When everything has settled the rig is still and
//! costs nothing until the next kick or a real move of the anchor.
use super::*;
use glam::DQuat;

mod collide;
mod feel;
mod weights;
#[cfg(test)]
mod tests;

pub(super) use collide::CatColliders;
pub(super) use feel::{Feel, BOUNCY, DRAPED, EARS, FELT, KNIT, STARCHED};
pub(super) use weights::Chain;
use collide::*;

/// One bone: bends about its root, `angle.x` sideways (about the anchor's z), `angle.y` front to back (about x).
pub(super) struct SwayBone {
    pub(super) parent: Option<usize>,
    pub(super) root: DVec3,
    tip: DVec3,
    /// How thick the part is round its outer half: its tip keeps this far out of the colliders.
    pub(super) radius: f64,
    pub(super) angle: DVec2,
    speed: DVec2,
}

/// A weighted vertex: its index and up to two bones with their weights (255: none); the rest of the weight is the
/// rest shape.
type Weight = (u32, [(u8, f32); 2]);

const NONE: u8 = 255;
/// Sub-steps per second: fast typing stays stable.
const RATE: f64 = 120.0;
/// While still, an anchor acceleration below this (units/s²) wakes nothing: breathing and sleep stay below it.
const WAKE: f64 = 0.6;
/// A tilt of the anchor below this (rad) pulls nothing toward the ground: a head that rests a little tipped keeps its
/// hat at its exact rest shape.
const TILT_DEAD: f64 = 0.05;
/// While held still under a tilt, a change of the tilt below this (rad) wakes nothing.
const TILT_WAKE: f64 = 0.03;
/// Settled: every bone within this of where its springs hold it (rad; under half a pixel at 1x) and slower than
/// `SETTLE_SPEED` (rad/s).
const SETTLE_ANGLE: f64 = 4e-3;
const SETTLE_SPEED: f64 = 3e-2;

pub(super) struct SwayRig {
    pub(super) bones: Vec<SwayBone>,
    feel: Feel,
    weights: Vec<Weight>,
    rest: Arc<MeshData>,
    /// The anchors of the two frames before, for its acceleration (none yet after a reset), and the time between them.
    prev: [Option<DMat4>; 2],
    gap: f64,
    /// The shiver: its size, decaying, and its phase.
    shake: f64,
    phase: f64,
    still: bool,
    /// The anchor's tilt (the ground's way, anchor space, past the dead zone) it last settled under.
    held: DVec3,
}

impl SwayRig {
    pub(super) fn rest(&self) -> &Arc<MeshData> {
        &self.rest
    }

    pub(super) fn is_still(&self) -> bool {
        self.still
    }

    #[cfg(all(test, feature = "plus"))]
    pub(super) fn bone_count(&self) -> usize {
        self.bones.len()
    }

    /// Each chain's last bone and the chain's length.
    #[cfg(all(test, feature = "plus"))]
    pub(super) fn ends(&self) -> Vec<(usize, f64)> {
        (0..self.bones.len()).filter(|&i| !self.bones.iter().any(|b| b.parent == Some(i))).map(|i| {
            let (mut len, mut k) = (0.0, Some(i));
            while let Some(j) = k {
                len += self.bones[j].tip.distance(self.bones[j].root);
                k = self.bones[j].parent;
            }
            (i, len)
        }).collect()
    }

    /// Bone `i`'s tip at rest, under `anchor`.
    #[cfg(all(test, feature = "plus"))]
    pub(super) fn rest_tip(&self, i: usize, anchor: DMat4) -> DVec3 {
        anchor.transform_point3(self.bones[i].tip)
    }

    /// The shiver's turn of each bone now (rad).
    #[cfg(test)]
    pub(super) fn shiver(&self) -> f64 {
        self.shake * self.phase.sin()
    }

    #[cfg(all(test, feature = "plus"))]
    pub(super) fn weighted(&self) -> usize {
        self.weights.len()
    }

    /// Back to rest, still; the next step only records the anchor.
    pub(super) fn reset(&mut self) {
        for b in &mut self.bones {
            (b.angle, b.speed) = (DVec2::ZERO, DVec2::ZERO);
        }
        (self.shake, self.prev, self.still, self.held) = (0.0, [None; 2], true, DVec3::ZERO);
    }

    /// How the ground's way has turned in `anchor`'s space since it stood upright, past the dead zone.
    fn tilt(anchor: DMat4) -> DVec3 {
        let down = anchor.inverse().transform_vector3(DVec3::NEG_Y).normalize_or(DVec3::NEG_Y) - DVec3::NEG_Y;
        down * ((down.length() - TILT_DEAD).max(0.0) / down.length().max(1e-12))
    }

    /// Gravity's pull on bone `i` under `tilt` (rad/s²): on a chain's first bone only, as the rest follow it, so a
    /// longer chain hangs no further; a flat part only sideways.
    fn pull(&self, i: usize, tilt: DVec3) -> DVec2 {
        let (sx, sy) = self.swing(i);
        let Feel { stiffness, gravity, flat, .. } = self.feel;
        match self.bones[i].parent {
            None => stiffness * gravity * DVec2::new(tilt.dot(sx), if flat { 0.0 } else { tilt.dot(sy) }),
            Some(_) => DVec2::ZERO,
        }
    }

    /// Still where gravity holds it under `anchor`, without swinging there (reduced motion); the next step only records
    /// the anchor.
    pub(super) fn hold(&mut self, anchor: DMat4) {
        self.reset();
        let tilt = SwayRig::tilt(anchor);
        let Feel { stiffness, max_angle, .. } = self.feel;
        for i in 0..self.bones.len() {
            self.bones[i].angle = (self.pull(i, tilt) / stiffness).clamp(DVec2::splat(-max_angle), DVec2::splat(max_angle));
        }
        self.held = tilt;
    }

    /// Which way a bend of `angle.x` and `angle.y` moves the bone's tip, per radian.
    fn swing(&self, i: usize) -> (DVec3, DVec3) {
        let v = (self.bones[i].tip - self.bones[i].root).normalize_or_zero();
        (DVec3::Z.cross(v), DVec3::X.cross(v))
    }

    /// A key press on the board's left (-1) or right (1) half: it swings toward that side, and a shiver (both smaller
    /// for a `side` nearer 0; a weaker shiver than the one running leaves that one be).
    pub(super) fn kick(&mut self, side: f64) {
        if self.bones.is_empty() {
            return;
        }
        self.push(side * self.feel.kick);
        self.shake = self.shake.max(self.feel.shiver * side.abs().min(1.0));
    }

    /// Swings it sideways at `speed` (rad/s, toward +x): every bone, or with `follow` the chains' first bones, the ones
    /// below keeping their own momentum, left behind to catch up.
    pub(super) fn push(&mut self, speed: f64) {
        let f = self.feel.follow;
        // Each bone's own gain in speed; a bone's speed is relative to its parent's, of which it keeps `follow`.
        let mut gained = vec![0.0; self.bones.len()];
        for i in 0..self.bones.len() {
            let toward = self.swing(i).0.x;
            let (own, parent) = match self.bones[i].parent {
                None => (speed * toward, 0.0),
                Some(p) => ((1.0 - f) * speed * toward, gained[p]),
            };
            self.bones[i].speed.x += own - f * parent;
            gained[i] = own;
        }
        self.still = self.bones.is_empty();
    }

    /// Each bone's turn and where its root went, in the anchor's space.
    fn pose(&self) -> Vec<(DQuat, DVec3)> {
        let shiver = self.shake * self.phase.sin();
        let mut out: Vec<(DQuat, DVec3)> = Vec::with_capacity(self.bones.len());
        for b in &self.bones {
            let own = DQuat::from_rotation_z(b.angle.x + shiver) * DQuat::from_rotation_x(b.angle.y);
            out.push(match b.parent {
                Some(p) => (out[p].0 * own, out[p].0 * (b.root - self.bones[p].root) + out[p].1),
                None => (own, b.root),
            });
        }
        out
    }

    /// Each bone's bent root and tip, world space under `anchor`.
    #[cfg(test)]
    pub(super) fn bones_at(&self, anchor: DMat4) -> Vec<(DVec3, DVec3)> {
        self.pose().iter().zip(&self.bones).map(|((q, at), b)| {
            (anchor.transform_point3(*at), anchor.transform_point3(*q * (b.tip - b.root) + *at))
        }).collect()
    }

    /// The rest positions bent by the bones: writes only the weighted vertices (`out` starts as the rest shape).
    pub(super) fn skin(&self, out: &mut [[f32; 3]]) {
        let pose = self.pose();
        for &(v, pair) in &self.weights {
            let p = DVec3::from(self.rest.positions[v as usize].map(f64::from));
            let mut q = p;
            for (b, w) in pair {
                if b != NONE {
                    let (rot, at) = pose[b as usize];
                    q += (rot * (p - self.bones[b as usize].root) + at - p) * w as f64;
                }
            }
            out[v as usize] = [q.x as f32, q.y as f32, q.z as f32];
        }
    }

    /// Advances `dt` seconds under the anchor's world matrix; true while anything moves.
    pub(super) fn step(&mut self, dt: f64, anchor: DMat4, colliders: &CatColliders) -> bool {
        if self.bones.is_empty() || dt <= 0.0 {
            return !self.still;
        }
        let ([a0, a1], d1) = (self.prev, self.gap);
        (self.prev, self.gap) = ([a1, Some(anchor)], dt);
        // Each bone's drive from the anchor's acceleration, at its rest tip, in the anchor's space; none until two
        // frames are known (one would read the anchor's speed as a jolt).
        let to_local = anchor.inverse();
        let accel: Vec<DVec3> = self.bones.iter().map(|b| match (a0, a1) {
            (Some(a0), Some(a1)) => {
                // For uneven frame gaps (a wake from the slower sleep pace, a hitch, a fast display).
                let [x0, x1, x2] = [a0, a1, anchor].map(|a| a.transform_point3(b.tip));
                let world = 2.0 * ((x2 - x1) / dt - (x1 - x0) / d1) / (d1 + dt);
                to_local.transform_vector3(world)
            }
            _ => DVec3::ZERO,
        }).collect();
        let tilt = SwayRig::tilt(anchor);
        if self.still {
            if accel.iter().all(|a| a.length() < WAKE) && tilt.distance(self.held) < TILT_WAKE {
                return false;
            }
            self.still = false;
        }
        let Feel { stiffness, drag, max_angle, flat, .. } = self.feel;
        // Only what is over the wake threshold drags: below it a woken rig still settles (breathing, a slow look round).
        // A tilt pulls each tip toward the ground; the rest shape is what hangs from an upright anchor.
        // (the drive, the gravity part of it alone: only that one can hold a part off its rest shape)
        let (drive, pull): (Vec<DVec2>, Vec<DVec2>) = (0..self.bones.len()).map(|i| {
            let (sx, sy) = self.swing(i);
            let a = accel[i] * ((accel[i].length() - WAKE).max(0.0) / accel[i].length().max(1e-12));
            let pull = self.pull(i, tilt);
            (pull - stiffness * drag * DVec2::new(a.dot(sx), if flat { 0.0 } else { a.dot(sy) }), pull)
        }).unzip();
        let mut pushed = Vec::new();
        let clear = self.clearances(anchor, colliders);
        // Even sub-steps of at most 1/RATE: every frame moves, however short.
        let n = (dt * RATE).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as usize {
            let Feel { stiffness, damping, max_angle, follow, stiffen, .. } = self.feel;
            // Each bone's speed and acceleration in the anchor's space (its own on top of its parent's): with `follow`
            // a bone keeps its own momentum, so it is left behind as the one above moves, and is damped by the air.
            let mut moving: Vec<(DVec2, DVec2, f64)> = Vec::with_capacity(self.bones.len());
            for (i, d) in drive.iter().enumerate() {
                // Each bone down a chain `stiffen` times as stiff as the one above, as damped.
                let (pv, pa, k) = self.bones[i].parent.map_or((DVec2::ZERO, DVec2::ZERO, 1.0), |p| { let (v, a, k) = moving[p]; (v, a, k * stiffen) });
                let b = &mut self.bones[i];
                let acc = -stiffness * k * b.angle - damping * k.sqrt() * (b.speed + follow * pv) + *d - follow * pa;
                b.speed += acc * h;
                b.angle += b.speed * h;
                for (a, s) in [(&mut b.angle.x, &mut b.speed.x), (&mut b.angle.y, &mut b.speed.y)] {
                    if a.abs() > max_angle {
                        *a = a.signum() * max_angle;
                        if *s * *a > 0.0 {
                            *s = 0.0;
                        }
                    }
                }
                moving.push((b.speed + pv, acc + pa, k));
            }
            self.shake *= (-16.0 * h).exp();
            self.phase = (self.phase + TAU * 14.0 * h) % TAU;
            pushed = self.keep_clear(anchor, colliders, &clear);
        }
        // Settled where gravity holds it (or where a collider does), not just slow: a swing is slow at its ends, and one
        // pinned at its limit by a jolt is not held there.
        let calm = self.bones.iter().zip(&pull).enumerate().all(|(i, (b, d))| {
            let hold = (*d / stiffness).clamp(DVec2::splat(-max_angle), DVec2::splat(max_angle));
            b.speed.abs().max_element() < SETTLE_SPEED && (pushed.get(i) == Some(&true) || (b.angle - hold).abs().max_element() < SETTLE_ANGLE)
        });
        if calm && self.shake < 1e-3 {
            if self.bones.iter().all(|b| b.angle.abs().max_element() < SETTLE_ANGLE) {
                self.reset();
                (self.prev, self.gap, self.held) = ([a1, Some(anchor)], dt, tilt);
                return false;
            }
            // Held off its rest shape (a tilted head): still from here on, this frame's shape kept.
            for b in &mut self.bones {
                b.speed = DVec2::ZERO;
            }
            (self.still, self.held) = (true, tilt);
        }
        true
    }

}
