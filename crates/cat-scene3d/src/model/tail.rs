//! K108: the awake tail's poses. It takes another one after each act, scene or mood and when typing ends, with a small
//! wag on the way. pose_tail (body.rs) blends the sleeping curl, the flick and the key reach over what this gives.
use super::*;

pub(super) type TailPoints = [DVec3; 6];

pub(super) struct TailPose {
    /// The points from the root out. A root lowered from `HIP` is for a resting cat only (`TailPose::resting`).
    pub(super) points: TailPoints,
    /// Which way the tip swings: across the tail, and never into the body or the desk.
    pub(super) swing: DVec3,
}

impl TailPose {
    /// The root is lowered: the tail lifts back to the first pose as soon as something plays or keys are typed.
    fn resting(&self) -> bool {
        self.points[0] != HIP
    }
}

const HIP: DVec3 = DVec3::new(0.3, 0.36, -0.75);
/// From one pose to the next.
const MOVE_MS: f64 = 900.0;

pub(super) const TAIL_POSES: [TailPose; 4] = [
    // Curved up at the hip: the pose the app starts with.
    TailPose { points: [HIP, DVec3::new(0.82, 0.2, -0.64), DVec3::new(1.16, 0.3, -0.5), DVec3::new(1.3, 0.58, -0.42), DVec3::new(1.46, 0.8, -0.37), DVec3::new(1.66, 0.87, -0.35)], swing: DVec3::X },
    // Along the desk from a lowered root, out to the side.
    TailPose { points: [DVec3::new(0.3, 0.2, -0.6), DVec3::new(0.66, 0.14, -0.42), DVec3::new(0.98, 0.13, -0.14), DVec3::new(1.28, 0.13, 0.08), DVec3::new(1.58, 0.13, 0.2), DVec3::new(1.88, 0.13, 0.25)], swing: DVec3::Y },
    // Round the flank to the front, the tip up.
    TailPose { points: [HIP, DVec3::new(0.86, 0.15, -0.62), DVec3::new(1.22, 0.13, -0.36), DVec3::new(1.32, 0.13, 0.08), DVec3::new(1.18, 0.14, 0.44), DVec3::new(0.9, 0.22, 0.66)], swing: DVec3::Y },
    // One arc, out and up, the tip pointing up.
    TailPose { points: [HIP, DVec3::new(0.86, 0.18, -0.62), DVec3::new(1.28, 0.3, -0.5), DVec3::new(1.52, 0.66, -0.42), DVec3::new(1.58, 1.1, -0.38), DVec3::new(1.5, 1.52, -0.35)], swing: DVec3::X },
];

/// The way from one pose to the next.
pub(super) struct TailMove {
    pub(super) pose: usize,
    /// The pose picked last: not `pose` once the tail lifted from it.
    picked: usize,
    from: TailPoints,
    at: f64,
    /// Something played (or keys were typed) since the last change: change once the cat is free again.
    due: bool,
}

impl TailMove {
    pub(super) fn new() -> Self {
        TailMove { pose: 0, picked: 0, from: TAIL_POSES[0].points, at: NEVER, due: false }
    }

    /// The points without the wag.
    fn points(&self, now: f64) -> TailPoints {
        let t = smoothstep(0.0, 1.0, self.progress(now));
        std::array::from_fn(|i| self.from[i].lerp(TAIL_POSES[self.pose].points[i], t))
    }

    fn progress(&self, now: f64) -> f64 {
        clamp((now - self.at) / MOVE_MS, 0.0, 1.0)
    }

    pub(super) fn change(&mut self, pose: usize, now: f64) {
        self.from = self.points(now);
        self.pose = pose;
        self.at = now;
    }
}

impl Cat3d {
    /// The awake tail this frame: the pose, or the way to it with the wag.
    pub(super) fn tail_points(&self, now: f64) -> TailPoints {
        let mut points = self.tail_move.points(now);
        let p = self.tail_move.progress(now);
        if p >= 1.0 || self.reduced_motion {
            return points;
        }
        let swing = TAIL_POSES[self.tail_move.pose].swing;
        for (i, point) in points.iter_mut().enumerate().skip(1) {
            *point += swing * wag(i as f64 / 5.0, p);
            // A tail lying down swings up from the desk, not through it.
            point.y = point.y.max(0.12);
        }
        points
    }

    /// After the acts: something playing makes a change due, a free cat makes it.
    pub(super) fn step_tail(&mut self, st: &Step) {
        let playing = self.act.is_some() || self.scene.is_some() || st.mood_now.is_some() || st.is_typing;
        if playing {
            self.tail_move.due = true;
            if TAIL_POSES[self.tail_move.pose].resting() {
                self.tail_move.change(0, st.now);
            }
        } else if self.tail_move.due && !st.asleep && !st.happy && !self.tail_tap.held {
            self.tail_move.due = false;
            // Any pose but this one and the last pick.
            let others: Vec<usize> = (0..TAIL_POSES.len()).filter(|&p| p != self.tail_move.pose && p != self.tail_move.picked).collect();
            let pose = others[((self.rand(0.0, 1.0) * others.len() as f64) as usize).min(others.len() - 1)];
            self.tail_move.picked = pose;
            self.tail_move.change(pose, st.now);
        }
    }
}

/// How far along `swing` a point `k` of the way out (0 the root, 1 the tip) is, `p` of the way through the change: the
/// outer half goes once there and back.
fn wag(k: f64, p: f64) -> f64 {
    (2.0 * PI * p).sin() * (PI * p).sin() * 0.26 * k * k
}

#[cfg(test)]
mod tests {
    use super::*;
    use cat_core::behaviour::{Act, ModelCall};

    /// Runs the cat from `t` for `ms`.
    fn run(c: &mut Cat3d, t: &mut f64, ms: f64) {
        let end = *t + ms;
        while *t < end {
            *t += 16.0;
            c.animate(*t);
        }
    }

    fn cat() -> (Cat3d, f64) {
        let mut c = Cat3d::new(420.0, 440.0, 0.0);
        c.auto_acts = false;
        let mut t = 0.0;
        run(&mut c, &mut t, 1000.0);
        (c, t)
    }

    fn hold(c: &mut Cat3d, key: bool, t: f64) {
        let keys = if key { vec!["KeyF".into()] } else { vec![] };
        c.call(&ModelCall::SetInput { keys, buttons: vec![], tail: vec![] }, t);
    }

    #[test]
    fn every_act_ends_in_another_pose_and_the_tail_arrives_there() {
        let (mut c, mut t) = cat();
        let mut seen = std::collections::HashSet::new();
        for _ in 0..60 {
            // The mouse keeps the cat awake; an act only plays once it rests.
            c.call(&ModelCall::MouseMoved, t);
            run(&mut c, &mut t, 2500.0);
            let before = c.tail_move.pose;
            c.call(&ModelCall::PlayAct(Act::Ear), t);
            run(&mut c, &mut t, 100.0);
            let during = if TAIL_POSES[before].resting() { 0 } else { before };
            assert_eq!(c.tail_move.pose, during, "not while the act plays");
            run(&mut c, &mut t, 3500.0);
            let pose = c.tail_move.pose;
            assert_ne!(pose, before);
            assert_eq!(c.tail_points(t), TAIL_POSES[pose].points);
            seen.insert(pose);
        }
        assert_eq!(seen.len(), TAIL_POSES.len());
    }

    #[test]
    fn typing_changes_the_pose_once_after_it_ends() {
        let (mut c, mut t) = cat();
        for _ in 0..4 {
            hold(&mut c, true, t);
            run(&mut c, &mut t, 100.0);
            hold(&mut c, false, t);
            run(&mut c, &mut t, 1000.0);
            assert_eq!(c.tail_move.pose, 0, "a pause in the typing keeps the pose");
        }
        run(&mut c, &mut t, 3000.0);
        let pose = c.tail_move.pose;
        assert_ne!(pose, 0);
        run(&mut c, &mut t, 5000.0);
        assert_eq!(c.tail_move.pose, pose, "nothing played: the pose stays");
    }

    #[test]
    fn a_lowered_root_goes_back_up_when_typing_starts() {
        let (mut c, mut t) = cat();
        let low = TAIL_POSES.iter().position(TailPose::resting).unwrap();
        c.tail_move.change(low, t);
        run(&mut c, &mut t, 1500.0);
        assert_eq!(c.tail_points(t)[0], TAIL_POSES[low].points[0]);
        hold(&mut c, true, t);
        run(&mut c, &mut t, 100.0);
        hold(&mut c, false, t);
        run(&mut c, &mut t, 1200.0);
        assert_eq!(c.tail_points(t), TAIL_POSES[0].points);
    }

    #[test]
    fn a_sleeping_cat_keeps_its_pose() {
        let (mut c, mut t) = cat();
        c.tail_move.due = true;
        c.call(&ModelCall::FastForwardToSleep, t);
        run(&mut c, &mut t, 5000.0);
        assert!(c.clock.asleep(t));
        assert_eq!(c.tail_move.pose, 0);
    }

    #[test]
    fn the_wag_starts_and_ends_at_rest_without_a_jump() {
        for k in 1..=5 {
            let k = k as f64 / 5.0;
            assert!(wag(k, 0.0).abs() < 1e-9 && wag(k, 1.0).abs() < 1e-9);
            for i in 0..100 {
                let p = i as f64 / 100.0;
                assert!((wag(k, p + 0.01) - wag(k, p)).abs() < 0.05, "{k} {p}");
            }
        }
    }
}
