//! The cat's colliders and keeping a rig's bone tips out of them.
use super::*;

/// What a rig keeps clear of, world space: the chest and the head as ellipsoids (the unit sphere under the matrix).
pub(in crate::model) struct CatColliders {
    pub(in crate::model) chest: DMat4,
    pub(in crate::model) head: DMat4,
}

impl Default for CatColliders {
    /// Nothing anywhere near the cat.
    fn default() -> CatColliders {
        let away = DMat4::from_translation(DVec3::splat(1e6));
        CatColliders { chest: away, head: away }
    }
}

pub(super) fn seg(p: DVec3, a: DVec3, b: DVec3) -> (f64, f64) {
    let ab = b - a;
    let s = ((p - a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0);
    (s, p.distance(a + ab * s))
}

/// The first point outside `inside` on the way from `p` along `dir` (convex shapes: one crossing), within `far`.
pub(super) fn exit_along(p: DVec3, dir: DVec3, far: f64, inside: &dyn Fn(DVec3) -> bool) -> DVec3 {
    let (mut lo, mut hi) = (0.0, far);
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        if inside(p + dir * mid) { lo = mid } else { hi = mid }
    }
    p + dir * hi
}

/// The ellipsoid `m` grown by `r` on every axis, the body's shear kept.
pub(super) fn grown(m: DMat4, r: f64) -> DMat4 {
    m * DMat4::from_scale(DVec3::ONE + r / DVec3::new(m.x_axis.length(), m.y_axis.length(), m.z_axis.length()))
}

impl SwayRig {
    /// Per bone, the clearance its tip keeps under `anchor`: its radius, or as much of it as its rest shape has, so a
    /// part that rests against the cat (a hat's cone on the head) is never held bent; none when its rest tip is inside.
    pub(super) fn clearances(&self, anchor: DMat4, c: &CatColliders) -> Vec<Option<f64>> {
        self.bones.iter().map(|b| {
            let rest = anchor.transform_point3(b.tip);
            if push_out(rest, 0.0, c) != rest {
                return None;
            }
            let mut r = b.radius;
            if push_out(rest, r, c) != rest {
                let mut clear = 0.0;
                for _ in 0..10 {
                    let mid = (clear + r) / 2.0;
                    if push_out(rest, mid, c) == rest { clear = mid } else { r = mid }
                }
                r = clear;
            }
            Some(r)
        }).collect()
    }

    /// Pushes every bone's tip, with its clearance, out of the head (along its surface's outward way) and forward out
    /// of the chest, re-aiming the bone at where it was pushed. Returns which bones were pushed.
    pub(super) fn keep_clear(&mut self, anchor: DMat4, c: &CatColliders, clear: &[Option<f64>]) -> Vec<bool> {
        let to_local = anchor.inverse();
        let mut pushed = vec![false; self.bones.len()];
        for i in 0..self.bones.len() {
            let Some(r) = clear[i] else { continue };
            // A pushed tip re-aims its bone; a few rounds, as the new aim can land short of the pushed point.
            for _ in 0..4 {
                let pose = self.pose();
                let (rot, at) = pose[i];
                let b = &self.bones[i];
                let tip = anchor.transform_point3(rot * (b.tip - b.root) + at);
                let out = push_out(tip, r, c);
                if out == tip {
                    break;
                }
                let (from, to) = (rot * (b.tip - b.root), to_local.transform_point3(out) - at);
                let parent = b.parent.map_or(DQuat::IDENTITY, |p| pose[p].0);
                let turn = (parent.inverse() * DQuat::from_rotation_arc(from.normalize(), to.normalize()) * parent).to_scaled_axis();
                let b = &mut self.bones[i];
                b.angle += DVec2::new(turn.z, turn.x);
                b.speed = DVec2::ZERO;
                pushed[i] = true;
            }
        }
        pushed
    }
}

/// `p`, a ball of radius `r`, moved out of every collider it is in.
pub(super) fn push_out(mut p: DVec3, r: f64, c: &CatColliders) -> DVec3 {
    let head = grown(c.head, r);
    let to_head = head.inverse();
    let into_head = |q: DVec3| to_head.transform_point3(q).length() < 1.0;
    if into_head(p) {
        let centre = head.w_axis.truncate();
        let out = (p - centre).try_normalize().unwrap_or(DVec3::Y);
        p = exit_along(p, out, head.x_axis.length() + head.y_axis.length() + head.z_axis.length(), &into_head);
    }
    let chest = grown(c.chest, r);
    let to_chest = chest.inverse();
    let into_chest = |q: DVec3| to_chest.transform_point3(q).length() < 1.0;
    if into_chest(p) {
        p = exit_along(p, DVec3::Z, 2.0 * (chest.x_axis.length() + chest.y_axis.length() + chest.z_axis.length()), &into_chest);
    }
    p
}
