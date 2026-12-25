//! Where the stage (the webview's pet box, `#pet-canvas`) sits in the window, and the edge-peek turn. The renderer
//! applies `clip_transform` so the native cat lands on the stage, turned as pet.css turned `#pet-3d` (gone since K103).
use cat_core::behaviour::PEEK_HEAD;
use glam::{DMat4, DVec2, DVec4};

/// The stage rect and the window's viewport, logical px: the window less the bubble insets (`Stage::inset`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stage {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub view_w: f64,
    pub view_h: f64,
}

impl Stage {
    /// The whole window, until the webview reports its stage.
    pub fn window(view_w: f64, view_h: f64) -> Stage {
        Stage { x: 0.0, y: 0.0, w: view_w, h: view_h, view_w, view_h }
    }

    /// What the bubble insets leave of the window, as pet.css lays out `.pet-stage`; the whole window when they would
    /// leave under 32 px (as `sanitize_log_insets_for_window`).
    pub fn inset(view_w: f64, view_h: f64, ins: Insets) -> Stage {
        let (w, h) = (view_w - ins.left - ins.right, view_h - ins.top);
        if w < 32.0 || h < 32.0 {
            return Stage::window(view_w, view_h);
        }
        Stage { x: ins.left, y: ins.top, w, h, view_w, view_h }
    }

    /// A window-relative point (0..1) as a stage-relative one.
    pub fn to_stage(self, rx: f64, ry: f64) -> (f64, f64) {
        ((rx * self.view_w - self.x) / self.w, (ry * self.view_h - self.y) / self.h)
    }

    /// The clip-space transform from the stage's NDC, turned by `pose`, to the window's NDC.
    pub fn clip_transform(&self, pose: Pose) -> DMat4 {
        let (s, c) = pose.rot.sin_cos();
        let origin = DVec2::new(PEEK_HEAD.0 * self.w, PEEK_HEAD.1 * self.h);
        let shift = DVec2::new(pose.dx * self.w, pose.dy * self.h);
        // pet.css: translate(dx%, dy%) rotate(rot) about the head, in y-down px; then the window's NDC.
        let map = |x: f64, y: f64| {
            let p = DVec2::new((x + 1.0) / 2.0 * self.w, (1.0 - y) / 2.0 * self.h) - origin;
            let q = origin + shift + DVec2::new(p.x * c - p.y * s, p.x * s + p.y * c);
            DVec2::new(2.0 * (self.x + q.x) / self.view_w - 1.0, 1.0 - 2.0 * (self.y + q.y) / self.view_h)
        };
        let o = map(0.0, 0.0);
        let (ax, ay) = (map(1.0, 0.0) - o, map(0.0, 1.0) - o);
        // Affine in NDC, so linear in clip space: x' = a x + b y + c w.
        DMat4::from_cols(DVec4::new(ax.x, ax.y, 0.0, 0.0), DVec4::new(ay.x, ay.y, 0.0, 0.0), DVec4::Z, DVec4::new(o.x, o.y, 0.0, 1.0))
    }
}

/// K106: the bubble insets (`window/bubble_headroom.rs`) and the window size they were set for, logical px.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Insets {
    pub top: f64,
    pub left: f64,
    pub right: f64,
    pub view_w: f64,
    pub view_h: f64,
}

impl Insets {
    /// Set for a window of this logical size.
    pub fn fit(&self, view_w: f64, view_h: f64) -> bool {
        (view_w - self.view_w).abs() < 1.0 && (view_h - self.view_h).abs() < 1.0
    }
}

/// The stage's turn: dx, dy (stage fractions) and rot (radians), as cat3dEngine's peekPose.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub dx: f64,
    pub dy: f64,
    pub rot: f64,
}

const EASE_MS: f64 = 500.0;

/// pet.css `transition: transform 0.5s cubic-bezier(0.34, 1.35, 0.64, 1)`: a new target starts from where the
/// stage is now.
#[derive(Default)]
pub struct PoseEase {
    from: Pose,
    to: Pose,
    start: f64,
}

impl PoseEase {
    pub fn set(&mut self, to: Pose, now: f64) {
        if to != self.to {
            self.from = self.at(now);
            self.to = to;
            self.start = now;
        }
    }

    pub fn at(&self, now: f64) -> Pose {
        let k = ease((now - self.start) / EASE_MS);
        let mix = |a: f64, b: f64| a + (b - a) * k;
        Pose { dx: mix(self.from.dx, self.to.dx), dy: mix(self.from.dy, self.to.dy), rot: mix(self.from.rot, self.to.rot) }
    }

    pub fn moving(&self, now: f64) -> bool {
        now - self.start < EASE_MS && self.from != self.to
    }
}

/// cubic-bezier(0.34, 1.35, 0.64, 1) at time fraction `t`.
fn ease(t: f64) -> f64 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let (x1, y1, x2, y2) = (0.34, 1.35, 0.64, 1.0);
    let bez = |a: f64, b: f64, s: f64| 3.0 * a * s * (1.0 - s).powi(2) + 3.0 * b * s * s * (1.0 - s) + s.powi(3);
    // x(s) is increasing (x1, x2 in 0..1): bisect for s with x(s) = t.
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        if bez(x1, x2, mid) < t { lo = mid } else { hi = mid }
    }
    bez(y1, y2, (lo + hi) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(m: DMat4, x: f64, y: f64) -> (f64, f64) {
        let v = m * DVec4::new(x, y, 0.5, 1.0);
        (v.x / v.w, v.y / v.w)
    }

    #[test]
    fn whole_window_and_no_turn_is_identity() {
        let m = Stage::window(420.0, 440.0).clip_transform(Pose::default());
        assert!(m.abs_diff_eq(DMat4::IDENTITY, 1e-12));
    }

    #[test]
    fn stage_below_headroom_maps_its_corners() {
        // A 420 x 440 stage at the bottom of a 420 x 540 window (100 px headroom).
        let st = Stage { x: 0.0, y: 100.0, w: 420.0, h: 440.0, view_w: 420.0, view_h: 540.0 };
        let m = st.clip_transform(Pose::default());
        let (_, top) = apply(m, 0.0, 1.0);
        let (_, bottom) = apply(m, 0.0, -1.0);
        assert!((top - (1.0 - 2.0 * 100.0 / 540.0)).abs() < 1e-12);
        assert!((bottom + 1.0).abs() < 1e-12);
        assert_eq!(st.to_stage(0.5, 100.0 / 540.0), (0.5, 0.0));
    }

    #[test]
    fn insets_leave_the_stage_or_the_whole_window() {
        let ins = Insets { top: 98.0, left: 40.0, right: 40.0, view_w: 500.0, view_h: 538.0 };
        assert!(ins.fit(500.0, 538.0) && !ins.fit(500.0, 453.0));
        let st = Stage::inset(500.0, 538.0, ins);
        assert_eq!(st, Stage { x: 40.0, y: 98.0, w: 420.0, h: 440.0, view_w: 500.0, view_h: 538.0 });
        assert_eq!(Stage::inset(420.0, 440.0, Insets::default()), Stage::window(420.0, 440.0));
        let tall = Insets { top: 80.0, ..Insets::default() };
        assert_eq!(Stage::inset(100.0, 100.0, tall), Stage::window(100.0, 100.0));
    }

    #[test]
    fn turn_keeps_the_head_point_fixed_and_matches_unpeek() {
        let st = Stage::window(420.0, 440.0);
        let pose = Pose { dx: 0.0, dy: 0.0, rot: 1.28 };
        let m = st.clip_transform(pose);
        let head = (PEEK_HEAD.0 * 2.0 - 1.0, 1.0 - PEEK_HEAD.1 * 2.0);
        let (x, y) = apply(m, head.0, head.1);
        assert!((x - head.0).abs() < 1e-12 && (y - head.1).abs() < 1e-12);
        // A stage point 0.1 right of the head lands where cat-core's unpeek sends it back from.
        let (x, y) = apply(m, head.0 + 0.2, head.1);
        let (rel_x, rel_y) = ((x + 1.0) / 2.0, (1.0 - y) / 2.0);
        let (px, py) = ((rel_x - PEEK_HEAD.0) * 420.0, (rel_y - PEEK_HEAD.1) * 440.0);
        let (s, c) = pose.rot.sin_cos();
        let back = (PEEK_HEAD.0 + (px * c + py * s) / 420.0, PEEK_HEAD.1 + (py * c - px * s) / 440.0);
        assert!((back.0 - (PEEK_HEAD.0 + 0.1)).abs() < 1e-12 && (back.1 - PEEK_HEAD.1).abs() < 1e-12);
    }

    #[test]
    fn ease_overshoots_and_settles() {
        assert_eq!(ease(0.0), 0.0);
        assert_eq!(ease(1.0), 1.0);
        assert!((0..100).map(|i| ease(i as f64 / 100.0)).any(|v| v > 1.0));
        let mut e = PoseEase::default();
        e.set(Pose { dx: 0.1, dy: 0.0, rot: 1.0 }, 0.0);
        assert!(e.moving(100.0));
        assert_eq!(e.at(600.0), Pose { dx: 0.1, dy: 0.0, rot: 1.0 });
        assert!(!e.moving(600.0));
    }
}
