//! K103: the drawings laid over the cat that were DOM elements styled by pet.css until K103 (the cross vein, the dizzy
//! stars and their orbit, the chin hearts, the peek's gripping paws), as the renderer draws them: each painted once per
//! size (cat-render's r3d/marks.rs), placed, scaled, faded and turned per frame as pet.css's keyframes and transitions
//! moved them.
use glam::{Mat4, Vec2};
use serde::{Deserialize, Serialize};

/// What a mark shows, as pet.css drew it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum MarkKind {
    /// `.cat3d-vein`: one em is 1.25 of its box.
    Vein,
    /// `.cat3d-stars::before`: the dashed ellipse the stars run on.
    Orbit,
    /// `.cat3d-stars i`.
    Star,
    /// `.cat3d-heart`.
    Heart,
    /// `.cat3d-peek-paw` in the coat's paw and line colours (CSS); its size is the paw's width.
    Paw { fill: String, line: String },
}

/// Where a mark's centre is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum MarkAt {
    /// A point of the model's world, placed by `DrawList::view_proj`.
    World([f32; 3]),
    /// The window's clip space (the peek paws, on the stage's edge, unturned).
    Clip([f32; 2]),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MarkDraw {
    pub kind: MarkKind,
    pub at: MarkAt,
    /// The size it is painted at, CSS px: the overlays' em (the stage width x 0.063), a paw's width.
    pub size_px: f32,
    /// From `at` to the mark's centre, CSS px, y down, before the turn.
    pub offset: [f32; 2],
    /// Of the painted size (a pulse, a heart's pop).
    pub scale: f32,
    pub opacity: f32,
    /// The stage's turn while peeking (radians): the mark and its offset turn with it, as inside the former `#pet-3d`.
    pub turn: f32,
    /// Flipped left to right (the right edge's paws).
    pub mirror: bool,
}

impl MarkDraw {
    pub fn new(kind: MarkKind, at: MarkAt, size_px: f32) -> MarkDraw {
        MarkDraw { kind, at, size_px, offset: [0.0, 0.0], scale: 1.0, opacity: 1.0, turn: 0.0, mirror: false }
    }

    /// The mark's centre in device pixels (y down) on a `w` x `h` target at `scale` device pixels per CSS pixel,
    /// a world point placed by `view_proj`.
    pub fn centre(&self, view_proj: Mat4, (w, h, scale): (u32, u32, f32)) -> Vec2 {
        let [x, y] = match self.at {
            MarkAt::World(p) => view_proj.project_point3(p.into()).truncate().to_array(),
            MarkAt::Clip(p) => p,
        };
        let (sin, cos) = self.turn.sin_cos();
        let [ox, oy] = self.offset.map(|v| v * scale);
        Vec2::new((x + 1.0) / 2.0 * w as f32 + ox * cos - oy * sin, (1.0 - y) / 2.0 * h as f32 + ox * sin + oy * cos)
    }
}

/// A CSS cubic-bezier(x1, y1, x2, y2) timing function at time fraction `x` (0..1), by bisection on x(s).
pub fn css_ease(x1: f64, y1: f64, x2: f64, y2: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let bez = |a: f64, b: f64, s: f64| 3.0 * (1.0 - s) * (1.0 - s) * s * a + 3.0 * (1.0 - s) * s * s * b + s * s * s;
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..30 {
        let s = (lo + hi) / 2.0;
        if bez(x1, x2, s) < x {
            lo = s;
        } else {
            hi = s;
        }
    }
    bez(y1, y2, (lo + hi) / 2.0)
}

/// CSS `ease-out`.
pub fn ease_out(x: f64) -> f64 {
    css_ease(0.0, 0.0, 0.58, 1.0, x)
}

fn ease_in_out(x: f64) -> f64 {
    css_ease(0.42, 0.0, 0.58, 1.0, x)
}

/// cat3d-vein-pulse: 1 to 1.14 and back every 0.9 s, eased in and out each way; `seconds` since the vein showed.
pub fn vein_scale(seconds: f64, still: bool) -> f32 {
    if still {
        return 1.0;
    }
    let t = (seconds / 0.9).fract() * 2.0;
    let k = if t < 1.0 { ease_in_out(t) } else { 1.0 - ease_in_out(t - 1.0) };
    (1.0 + 0.14 * k) as f32
}

/// cat3d-stars-orbit: star `i`'s centre from the stars' anchor, in em, y down. A full turn every 1.85 s on a flat
/// ellipse (1.7em across, 0.28 of that high), clockwise on screen, the second and third star 0.617 s and 1.233 s
/// ahead. Held still at those starts (animation-play-state: paused).
pub fn star_offset(seconds: f64, i: usize, still: bool) -> [f32; 2] {
    let ahead = [0.0, 0.617, 1.233][i.min(2)];
    let t = if still { ahead } else { seconds + ahead };
    let a = std::f64::consts::TAU * (t / 1.85).fract();
    [(1.7 * a.cos()) as f32, (0.28 * 1.7 * a.sin()) as f32]
}

/// How long a heart floats, seconds (animationend removes it).
pub const HEART_S: f64 = 1.45;

/// cat3d-heart-float at `seconds` since it spawned, for a heart drifting to `side` (-1 or 1): its offset in em (y
/// down), scale and opacity. Each keyframe interval eases out; the transform's are 0-18-100 %, the opacity's
/// 0-18-70-100 %. Reduced motion: cat3d-heart-fade, which only fades.
pub fn heart_pose(seconds: f64, side: f64, still: bool) -> ([f32; 2], f32, f32) {
    let p = (seconds / HEART_S).clamp(0.0, 1.0);
    let opacity = if p < 0.18 { ease_out(p / 0.18) } else if p < 0.7 { 1.0 } else { 1.0 - ease_out((p - 0.7) / 0.3) };
    if still {
        return ([0.0, 0.0], 1.0, opacity as f32);
    }
    let (dx, dy, s) = if p < 0.18 {
        let k = ease_out(p / 0.18);
        (0.1 * k, -0.3 * k, 0.65 + 0.45 * k)
    } else {
        let k = ease_out((p - 0.18) / 0.82);
        (0.1 + 0.3 * k, -0.3 - 1.3 * k, 1.1 - 0.15 * k)
    };
    ([(side * dx) as f32, dy as f32], s as f32, opacity as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-4, "{a} vs {b}");
    }

    #[test]
    fn css_curves_match_the_browsers() {
        near(ease_in_out(0.25), 0.129162);
        near(ease_out(0.0), 0.0);
        near(ease_out(1.0), 1.0);
        near(ease_out(0.5), 0.684643);
    }

    #[test]
    fn the_vein_pulses_every_0_9_s() {
        assert_eq!(vein_scale(0.0, false), 1.0);
        near(vein_scale(0.45, false) as f64, 1.14);
        near(vein_scale(0.9, false) as f64, 1.0);
        assert_eq!(vein_scale(0.45, true), 1.0, "reduced motion");
    }

    #[test]
    fn stars_run_a_flat_ellipse_a_third_apart() {
        let [x, y] = star_offset(0.0, 0, false);
        near(x as f64, 1.7);
        near(y as f64, 0.0);
        // A quarter of 1.85 s on: straight down (clockwise, y down), 0.476em.
        let [x, y] = star_offset(1.85 / 4.0, 0, false);
        near(x as f64, 0.0);
        near(y as f64, 0.476);
        assert_eq!(star_offset(0.0, 1, true), star_offset(0.617, 0, false), "held at its start");
    }

    #[test]
    fn hearts_pop_rise_and_fade() {
        assert_eq!(heart_pose(0.0, 1.0, false), ([0.0, 0.0], 0.65, 0.0));
        let (at, s, o) = heart_pose(0.18 * HEART_S, -1.0, false);
        assert!((at[0] + 0.1).abs() < 1e-5 && (at[1] + 0.3).abs() < 1e-5 && (s - 1.1).abs() < 1e-5 && (o - 1.0).abs() < 1e-5, "{at:?} {s} {o}");
        let (at, s, o) = heart_pose(HEART_S, 1.0, false);
        assert!((at[0] - 0.4).abs() < 1e-5 && (at[1] + 1.6).abs() < 1e-5 && (s - 0.95).abs() < 1e-5 && o == 0.0, "{at:?} {s} {o}");
        let (at, s, o) = heart_pose(0.5 * HEART_S, 1.0, true);
        assert_eq!((at, s, o), ([0.0, 0.0], 1.0, 1.0), "reduced motion: only fades");
    }
}
