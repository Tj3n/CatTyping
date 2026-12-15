//! K71: the arms' and the tail's canvases, seen from the front: u runs left to right across the limb, v along it from
//! the shoulder or the tail's root (0) to the paw or the tip (1).
use super::coat::{has, rgb_bytes, set, S};
use super::markings::{spot, swoosh, Rng};
use super::Coat;
use cat_canvas::{Canvas2d, Style};

/// A layer's drawing on one canvas, at `opacity` as a whole when it is below 1.
fn layer(ctx: &mut dyn Canvas2d, opacity: Option<f64>, draw: impl FnOnce(&mut dyn Canvas2d)) {
    let opacity = opacity.filter(|o| *o < 1.0);
    if let Some(o) = opacity {
        ctx.begin_layer(o);
    }
    draw(ctx);
    if opacity.is_some() {
        ctx.end_layer();
    }
}

/// A fill that goes from one colour to the other along the arm, over `fade`.
fn along_arm([from, to]: [f64; 2], top: String, low: String) -> Style {
    Style::Linear { from: [0.0, (1.0 - from) * S], to: [0.0, (1.0 - to) * S], stops: vec![(0.0, top), (1.0, low)] }
}

/// Paints what shows on one arm (`side` 0 is the left one) over the arm's own colours. False when nothing does: the
/// arm then keeps its colours in its vertices.
pub fn paint_arm(ctx: &mut dyn Canvas2d, coat: &Coat, side: usize) -> bool {
    let marks = has(coat, "armmarks") && ["tabby", "mackerel", "classic", "spotted", "rosette", "ticked", "tortie", "calico"].iter().any(|m| has(coat, m));
    let cover = has(coat, "armpatch");
    if !marks && !cover {
        return false;
    }
    let top = set(&coat.leg_top).unwrap_or(&coat.fur).to_string();
    let low = set(&coat.leg).unwrap_or(&coat.fur).to_string();
    let [from, to] = coat.leg_fade.unwrap_or([0.5, 0.5]);
    ctx.set_fill_style(along_arm([from, to.max(from + 0.001)], top, low));
    ctx.fill_rect(0.0, 0.0, S, S);
    if marks {
        layer(ctx, coat.marking_opacity, |ctx| arm_marks(ctx, coat, side));
    }
    if cover {
        layer(ctx, coat.patches_opacity, |ctx| {
            let rgb = rgb_bytes(&coat.patch);
            // The dark parts keep the lower arm.
            let low = if has(coat, "points") { 0 } else { 1 };
            ctx.set_fill_style(along_arm([0.38, 0.62], format!("rgba({rgb},1)"), format!("rgba({rgb},{low})")));
            ctx.fill_rect(0.0, 0.0, S, S);
        });
    }
    true
}

fn arm_marks(ctx: &mut dyn Canvas2d, coat: &Coat, side: usize) {
    let c = coat.stripe.as_str();
    let [a, b] = [&coat.patch_a, &coat.patch_b].map(|c| c.as_deref().unwrap_or(&coat.fur));
    let mut rng = Rng(60 + side as u32 * 17);
    if has(coat, "tabby") || has(coat, "mackerel") {
        arm_bars(ctx, c, side, &[(0.26, 0.8, true), (0.38, 0.6, false), (0.5, 0.85, true), (0.62, 0.6, false), (0.74, 0.8, true)], 0.03);
    }
    if has(coat, "classic") {
        arm_bars(ctx, c, side, &[(0.3, 0.85, true), (0.5, 0.75, false), (0.7, 0.8, true)], 0.05);
    }
    if has(coat, "spotted") || has(coat, "rosette") {
        for row in 0..6 {
            for col in 0..3 {
                let u = (col as f64 + if row % 2 == 0 { 0.25 } else { 0.7 }) / 3.0 + (rng.next() - 0.5) * 0.08;
                let v = 0.2 + row as f64 * 0.125 + (rng.next() - 0.5) * 0.03;
                let k = 0.85 + rng.next() * 0.4;
                let seed = 700 + row * 3 + col + side as u32 * 31;
                if has(coat, "rosette") {
                    spot(ctx, [u, v], [0.15 * k, 0.042 * k], c, seed);
                    spot(ctx, [u, v], [0.08 * k, 0.022 * k], a, seed + 50);
                } else {
                    spot(ctx, [u, v], [0.095 * k, 0.032 * k], c, seed);
                }
            }
        }
    }
    if has(coat, "ticked") {
        ctx.set_stroke_style(Style::color(c));
        ctx.set_line_width(2.0);
        ctx.set_global_alpha(0.5);
        ctx.begin_path();
        for _ in 0..150 {
            let (x, y) = (rng.next() * S, (0.1 + rng.next() * 0.8) * S);
            ctx.move_to(x, y);
            ctx.line_to(x, y - 4.0);
        }
        ctx.stroke();
        ctx.set_global_alpha(1.0);
    }
    if has(coat, "calico") {
        let [left, right] = [([0.2, 0.34], a), ([0.8, 0.46], b)];
        let (at, color) = if side == 0 { left } else { right };
        spot(ctx, at, [0.5, 0.11], color, 861 + side as u32);
    }
    if has(coat, "tortie") {
        for i in 0..9 {
            let at = [rng.next(), 0.12 + i as f64 * 0.1 + rng.next() * 0.04];
            let radius = [0.2 + rng.next() * 0.25, 0.04 + rng.next() * 0.04];
            spot(ctx, at, radius, if i % 4 == 3 { b } else { a }, 800 + i + side as u32 * 40);
        }
    }
}

/// Bars across an arm, (v, how far across, from the outer edge), mirrored on the right arm.
fn arm_bars(ctx: &mut dyn Canvas2d, c: &str, side: usize, bars: &[(f64, f64, bool)], w: f64) {
    for &(v, reach, outer) in bars {
        let u = |t: f64| if outer == (side == 0) { t } else { 1.0 - t };
        swoosh(ctx, c, [[u(-0.35), v - 0.035], [u(reach * 0.5), v - 0.01], [u(reach), v + 0.03]], w, &[0.0]);
    }
}

/// K42's rings where the 2D tail has them: four wide bands, or thin lines. Then K71's: rings with a dark tip, tortie
/// blotches, calico bands, and a tip in the patches' colour. False when the tail is one flat colour.
pub(super) fn paint_tail(tail: &mut dyn Canvas2d, coat: &Coat) -> bool {
    let ring = set(&coat.ring);
    let marks = has(coat, "tailmarks");
    let rings = marks && ["tabby", "mackerel", "classic", "spotted", "rosette"].iter().any(|m| has(coat, m));
    let (tortie, calico) = (marks && has(coat, "tortie"), marks && has(coat, "calico"));
    let tip = has(coat, "tailtip");
    if !(ring.is_some() || rings || tortie || calico || tip) {
        return false;
    }
    tail.set_fill_style(Style::color(set(&coat.tail).unwrap_or(&coat.fur)));
    tail.fill_rect(0.0, 0.0, S, S);
    if let Some(ring) = ring {
        tail.set_fill_style(Style::color(ring));
        let bands: [[f64; 2]; 4] = if coat.ring_wide {
            [0.18, 0.4, 0.62, 0.84].map(|from| [from, from + 0.1])
        } else {
            [0.24, 0.44, 0.64, 0.82].map(|at| [at - 0.015, at + 0.015])
        };
        for [from, to] in bands {
            tail.fill_rect(0.0, (1.0 - to) * S, S, (to - from) * S);
        }
    }
    let [a, b] = [&coat.patch_a, &coat.patch_b].map(|c| c.as_deref().unwrap_or(&coat.fur));
    if rings || tortie || calico {
        layer(tail, coat.marking_opacity, |tail| {
            if rings {
                for (i, v) in [0.14, 0.29, 0.44, 0.59, 0.74].into_iter().enumerate() {
                    spot(tail, [0.5, v], [0.95, if i % 2 == 0 { 0.045 } else { 0.036 }], &coat.stripe, 300 + i as u32);
                }
                spot(tail, [0.5, 1.02], [1.1, 0.14], &coat.stripe, 309);
            }
            if tortie {
                let mut rng = Rng(91);
                for i in 0..12 {
                    let at = [rng.next(), 0.05 + i as f64 * 0.08];
                    let radius = [0.25 + rng.next() * 0.3, 0.03 + rng.next() * 0.035];
                    spot(tail, at, radius, if i % 4 == 3 { b } else { a }, 320 + i);
                }
            }
            if calico {
                for (i, v) in [0.08, 0.24, 0.4, 0.56, 0.72].into_iter().enumerate() {
                    let (u, color) = if i % 2 == 0 { (0.62, b) } else { (0.38, a) };
                    spot(tail, [u, v], [0.95, 0.1], color, 340 + i as u32);
                }
            }
        });
    }
    if tip {
        layer(tail, coat.patches_opacity, |tail| spot(tail, [0.5, 1.02], [1.1, 0.2], &coat.patch, 350));
    }
    true
}
