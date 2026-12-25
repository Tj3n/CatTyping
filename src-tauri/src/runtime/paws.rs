//! K103: the edge peek's gripping paws on the stage's edge beside the turned head, drawn by the renderer as marks,
//! sliding in and out as pet.css's `.cat3d-peek-paw` transitions moved them (0.4 s, faded over 0.3 s, eased out).
use super::stage::Stage;
use cat_scene3d::marks::ease_out;
use cat_scene3d::{MarkAt, MarkDraw, MarkKind};

const SLIDE_MS: f64 = 400.0;
const FADE_MS: f64 = 300.0;
/// The paws' centres, fractions of the stage height.
const PAW_Y: [f64; 2] = [0.41, 0.66];
/// A paw's width, a fraction of the stage width (its height follows the drawing, 26 / 19 of it).
const PAW_W: f64 = 0.045;

#[derive(Default)]
pub struct Paws {
    right: bool,
    /// The coat's paw and line colours (CSS), as the last peek left them.
    colors: (String, String),
    shown: bool,
    /// Slide (0 out past the edge, 1 in) and opacity when `shown` last changed, at `since`.
    from: (f64, f64),
    since: f64,
}

impl Paws {
    /// This frame's peek: the edge (true: right) and the coat's paw colours, None while not peeking. A change starts
    /// from where the paws are.
    pub fn set(&mut self, peek: Option<(bool, (String, String))>, now: f64) {
        let shown = peek.is_some();
        if shown != self.shown {
            self.from = self.at(now);
            (self.shown, self.since) = (shown, now);
        }
        if let Some((right, colors)) = peek {
            (self.right, self.colors) = (right, colors);
        }
    }

    // shortcut: a reversal mid-way takes the whole 0.4 s from where the paws are (CSS shortens it); a peek is seconds.
    fn at(&self, now: f64) -> (f64, f64) {
        let to = if self.shown { 1.0 } else { 0.0 };
        let k = |ms: f64| ease_out((now - self.since) / ms);
        (self.from.0 + (to - self.from.0) * k(SLIDE_MS), self.from.1 + (to - self.from.1) * k(FADE_MS))
    }

    pub fn moving(&self, now: f64) -> bool {
        now - self.since < SLIDE_MS
    }

    /// The two paws as marks in the window's clip space: on the stage's edge, slid out by their width while hidden,
    /// mirrored on the right; none once faded out.
    pub fn marks(&self, stage: &Stage, now: f64) -> Vec<MarkDraw> {
        let (slide, opacity) = self.at(now);
        if opacity <= 0.0 {
            return Vec::new();
        }
        let w = PAW_W * stage.w;
        let x = stage.x + if self.right { stage.w - (slide - 0.5) * w } else { (slide - 0.5) * w };
        let kind = MarkKind::Paw { fill: self.colors.0.clone(), line: self.colors.1.clone() };
        PAW_Y.iter().map(|fy| {
            let y = stage.y + fy * stage.h;
            let at = MarkAt::Clip([(2.0 * x / stage.view_w - 1.0) as f32, (1.0 - 2.0 * y / stage.view_h) as f32]);
            MarkDraw { opacity: opacity as f32, mirror: self.right, ..MarkDraw::new(kind.clone(), at, w as f32) }
        }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn centre_x(m: &MarkDraw, st: &Stage) -> f64 {
        let MarkAt::Clip([x, _]) = m.at else { panic!("clip space") };
        (x as f64 + 1.0) / 2.0 * st.view_w
    }

    #[test]
    fn slide_in_on_the_peeked_edge_and_out_again() {
        let st = Stage { x: 10.0, y: 100.0, w: 400.0, h: 440.0, view_w: 420.0, view_h: 540.0 };
        let mut p = Paws::default();
        assert!(p.marks(&st, 0.0).is_empty(), "none before a peek");
        let colors = ("#fff".to_string(), "#222".to_string());
        p.set(Some((false, colors.clone())), 1000.0);
        assert!(p.marks(&st, 1000.0).is_empty(), "faded out at the start");
        let m = p.marks(&st, 1400.0);
        assert_eq!(m.len(), 2);
        // In: the box from the edge to 18 px in, its centre 9 px in; fully opaque, unmirrored, 18 px wide.
        assert!((centre_x(&m[0], &st) - 19.0).abs() < 1e-4 && m[0].opacity == 1.0 && !m[0].mirror && m[0].size_px == 18.0, "{m:?}");
        let MarkAt::Clip([_, y]) = m[1].at else { panic!() };
        assert!(((1.0 - y as f64) / 2.0 * 540.0 - (100.0 + 0.66 * 440.0)).abs() < 1e-3);
        assert!(p.moving(1399.0) && !p.moving(1400.0));
        p.set(None, 2000.0);
        assert_eq!(p.marks(&st, 2000.0)[0].kind, MarkKind::Paw { fill: colors.0.clone(), line: colors.1.clone() }, "the last colours slide out");
        assert!(p.marks(&st, 2300.0).is_empty(), "faded out after 0.3 s");
        p.set(Some((true, colors)), 3000.0);
        let m = p.marks(&st, 3400.0);
        assert!((centre_x(&m[0], &st) - 401.0).abs() < 1e-4 && m[0].mirror, "the right edge, mirrored: {m:?}");
    }
}
