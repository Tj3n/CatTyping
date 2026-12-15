//! K71: the Customize tab's markings, chests and faces, painted on the body and head canvases (u 0.25 is the front,
//! 0.75 the back, v runs up).
use super::coat::{has, paint_face_patch, paint_stripe, S};
use super::Coat;
use cat_canvas::{Canvas2d, Style};

/// Mirrors a point about the front centre line (u 0.25).
fn both(u: f64) -> [f64; 2] {
    [u, 0.5 - u]
}

/// A small seeded random, so a coat always paints the same.
pub(super) struct Rng(pub u32);

impl Rng {
    /// 0 to 1.
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f64 / (1u32 << 24) as f64
    }
}

/// Adds an irregular patch to the path: a ring of points round (u, v) joined by quadratic curves.
fn patch_path(ctx: &mut dyn Canvas2d, [u, v]: [f64; 2], [ru, rv]: [f64; 2], seed: u32) {
    const N: usize = 9;
    let mut rng = Rng(seed);
    let pts: [[f64; 2]; N] = std::array::from_fn(|i| {
        let a = i as f64 / N as f64 * std::f64::consts::TAU;
        let k = 0.72 + rng.next() * 0.5;
        [(u + a.cos() * ru * k) * S, (1.0 - v - a.sin() * rv * k) * S]
    });
    let mid = |a: [f64; 2], b: [f64; 2]| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let start = mid(pts[N - 1], pts[0]);
    ctx.move_to(start[0], start[1]);
    for i in 0..N {
        let end = mid(pts[i], pts[(i + 1) % N]);
        ctx.quadratic_curve_to(pts[i][0], pts[i][1], end[0], end[1]);
    }
    ctx.close_path();
}

/// An irregular patch of `color`, not wrapped (the arms and the tail).
pub(super) fn spot(ctx: &mut dyn Canvas2d, at: [f64; 2], radius: [f64; 2], color: &str, seed: u32) {
    ctx.set_fill_style(Style::color(color));
    ctx.begin_path();
    patch_path(ctx, at, radius, seed);
    ctx.fill();
}

/// An irregular patch wrapped round the seam.
fn patch(ctx: &mut dyn Canvas2d, [u, v]: [f64; 2], radius: [f64; 2], color: &str, seed: u32) {
    for wrap in [-1.0, 0.0, 1.0] {
        spot(ctx, [u + wrap, v], radius, color, seed);
    }
}

/// `color` everywhere but in the patches of `holes`: [u, v, radius u, radius v], seed.
fn all_but(ctx: &mut dyn Canvas2d, color: &str, holes: &[([f64; 4], u32)]) {
    ctx.set_fill_style(Style::color(color));
    ctx.begin_path();
    ctx.rect(-2.0 * S, -2.0 * S, 5.0 * S, 5.0 * S);
    for &([u, v, ru, rv], seed) in holes {
        for wrap in [-1.0, 0.0, 1.0] {
            patch_path(ctx, [u + wrap, v], [ru, rv], seed);
        }
    }
    ctx.fill_with("evenodd");
}

/// A brush stroke along a quadratic curve, tapering at both ends; `w` is its half width.
pub(super) fn swoosh(ctx: &mut dyn Canvas2d, color: &str, p: [[f64; 2]; 3], w: f64, wraps: &[f64]) {
    const N: usize = 12;
    let at = |t: f64| {
        let k = 1.0 - t;
        let f = |i: usize| k * k * p[0][i] + 2.0 * k * t * p[1][i] + t * t * p[2][i];
        let d = |i: usize| 2.0 * k * (p[1][i] - p[0][i]) + 2.0 * t * (p[2][i] - p[1][i]);
        let len = d(0).hypot(d(1)).max(1e-9);
        ([f(0), f(1)], [-d(1) / len, d(0) / len])
    };
    ctx.set_fill_style(Style::color(color));
    for wrap in wraps {
        ctx.begin_path();
        for i in 0..=2 * N {
            let (t, side) = if i <= N { (i as f64 / N as f64, 1.0) } else { ((2 * N - i) as f64 / N as f64, -1.0) };
            let ([u, v], [nu, nv]) = at(t);
            // Fullest a third of the way in, so it reads as a brush stroke and not a lens.
            let r = w * (t * (1.0 - t) * 4.0).powf(0.7) * (1.25 - t * 0.5) * side;
            let (x, y) = ((u + wrap + nu * r) * S, (1.0 - v - nv * r) * S);
            if i == 0 { ctx.move_to(x, y) } else { ctx.line_to(x, y) }
        }
        ctx.close_path();
        ctx.fill();
    }
}

/// The bars every striped or spotted cat has on its head: up the forehead and back over the cheeks.
fn face_bars(head: &mut dyn Canvas2d, c: &str, w: f64) {
    let bars = [
        ([0.245, 0.74], [0.235, 0.95], w), ([0.20, 0.75], [0.16, 0.93], w), ([0.14, 0.74], [0.07, 0.9], w),
        ([0.12, 0.5], [-0.06, 0.6], w * 0.9), ([0.115, 0.42], [-0.06, 0.46], w * 0.9), ([0.13, 0.33], [-0.04, 0.32], w * 0.9),
    ];
    for (from, to, w) in bars {
        for k in [0, 1] {
            paint_stripe(head, c, both(from[0])[k], from[1], both(to[0])[k], to[1], w);
        }
    }
}

/// A few full strokes from the sides, drooping toward the chest: thin (mackerel) or broad (classic).
fn stripes(body: &mut dyn Canvas2d, head: &mut dyn Canvas2d, c: &str, broad: bool) {
    face_bars(head, c, if broad { 0.022 } else { 0.016 });
    let wraps = [-1.0, 0.0, 1.0];
    let (n, w) = if broad { (5, 0.03) } else { (8, 0.0165) };
    for i in 0..n {
        let v = 0.09 + i as f64 * 0.62 / (n - 1) as f64;
        let reach = [0.17, 0.12, 0.155][i % 3] - if v > 0.55 { 0.03 } else { 0.0 };
        for k in [0, 1] {
            swoosh(body, c, [[both(-0.2)[k], v + 0.02], [both(0.0)[k], v + 0.07], [both(reach)[k], v - 0.03]], w, &wraps);
        }
    }
    swoosh(body, c, [[0.75, 0.0], [0.75, 0.4], [0.75, 0.8]], 0.035, &wraps);
}

/// Rows of spots, or of rings round `centre`, with a clear strip down the chest.
fn spots(body: &mut dyn Canvas2d, head: &mut dyn Canvas2d, c: &str, centre: Option<&str>) {
    face_bars(head, c, 0.013);
    let mut rng = Rng(7);
    for row in 0..8 {
        let v = 0.08 + row as f64 * 0.085;
        for col in 0..11 {
            let u = (col as f64 + if row % 2 == 0 { 0.0 } else { 0.5 }) / 11.0 + (rng.next() - 0.5) * 0.025;
            if (u - 0.25).abs() < if v > 0.5 { 0.1 } else { 0.05 } {
                continue;
            }
            let v = v + (rng.next() - 0.5) * 0.02;
            let seed = row * 11 + col;
            match centre {
                Some(centre) => {
                    patch(body, [u, v], [0.034, 0.04], c, 100 + seed);
                    patch(body, [u + 0.003, v - 0.003], [0.019, 0.022], centre, 400 + seed);
                }
                None => patch(body, [u, v], [0.021, 0.027], c, 100 + seed),
            }
        }
    }
}

/// Short hairs of the marking's colour all over.
fn ticking<'a>(body: &'a mut dyn Canvas2d, head: &'a mut dyn Canvas2d, c: &str) {
    face_bars(head, c, 0.009);
    let mut rng = Rng(3);
    for (ctx, hairs) in [(body, 900), (head, 700)] {
        ctx.set_stroke_style(Style::color(c));
        ctx.set_line_width(1.1);
        ctx.set_line_cap("round");
        ctx.set_global_alpha(0.55);
        ctx.begin_path();
        for _ in 0..hairs {
            let (x, y, len) = (rng.next() * S, rng.next() * S, 2.5 + rng.next() * 3.0);
            ctx.move_to(x, y);
            ctx.line_to(x + (rng.next() - 0.5) * 1.5, y + len);
        }
        ctx.stroke();
        ctx.set_global_alpha(1.0);
    }
}

/// Small blotches of two colours all over.
fn blotches<'a>(body: &'a mut dyn Canvas2d, head: &'a mut dyn Canvas2d, a: &str, b: &str) {
    let mut rng = Rng(21);
    for (ctx, rows, cols) in [(&mut *body, 8, 8), (&mut *head, 6, 7)] {
        for i in 0..rows * cols {
            if rng.next() < 0.12 {
                continue;
            }
            let u = ((i % cols) as f64 + rng.next() * 0.9) / cols as f64;
            let v = ((i / cols) as f64 + 0.1 + rng.next() * 0.8) / rows as f64;
            let radius = [0.025 + rng.next() * 0.05, 0.025 + rng.next() * 0.055];
            patch(ctx, [u, v], radius, if i % 3 == 0 { b } else { a }, 900 + i as u32);
        }
    }
    // The split face many torties have.
    patch(head, [0.15, 0.55], [0.085, 0.2], a, 5);
}

/// The marking, unless it is one of the JS model's (tabby, calico).
pub(super) fn paint_marking(body: &mut dyn Canvas2d, head: &mut dyn Canvas2d, coat: &Coat) {
    let c = coat.stripe.as_str();
    let [a, b] = [&coat.patch_a, &coat.patch_b].map(|c| c.as_deref().unwrap_or(&coat.fur));
    if has(coat, "mackerel") {
        stripes(body, head, c, false);
    }
    if has(coat, "classic") {
        stripes(body, head, c, true);
    }
    if has(coat, "spotted") {
        spots(body, head, c, None);
    }
    if has(coat, "rosette") {
        spots(body, head, c, Some(a));
    }
    if has(coat, "ticked") {
        ticking(body, head, c);
    }
    if has(coat, "tortie") {
        blotches(body, head, a, b);
    }
}

/// The Light chest, a pale shield under the marking.
pub(super) fn paint_light(body: &mut dyn Canvas2d, w: &str) {
    let p = |u: f64, v: f64| ((0.25 + u) * S, (1.0 - v) * S);
    soft_edge(body, w, 0.02);
    body.begin_path();
    let (x, y) = p(-0.08, 0.8);
    body.move_to(x, y);
    for [c1, e1, c2, e2] in [[p(-0.13, 0.64), p(-0.075, 0.54), p(-0.03, 0.42), p(0.0, 0.26)], [p(0.03, 0.42), p(0.075, 0.54), p(0.13, 0.64), p(0.08, 0.8)]] {
        body.quadratic_curve_to(c1.0, c1.1, e1.0, e1.1);
        body.quadratic_curve_to(c2.0, c2.1, e2.0, e2.1);
    }
    body.close_path();
    body.fill();
    body.restore();
}

/// Fills of `color` with a glow of it round them, until restore().
fn soft_edge(ctx: &mut dyn Canvas2d, color: &str, blur: f64) {
    ctx.save();
    ctx.set_shadow_color(color);
    ctx.set_shadow_blur(S * blur);
    ctx.set_fill_style(Style::color(color));
}

/// The chests and faces over the marking.
pub(super) fn paint_patches(body: &mut dyn Canvas2d, head: &mut dyn Canvas2d, coat: &Coat) {
    let w = coat.patch.as_str();
    if has(coat, "locket") {
        patch(body, [0.25, 0.6], [0.075, 0.1], w, 11);
    }
    if has(coat, "tuxedo") {
        tuxedo(body, w);
    }
    if has(coat, "cow") {
        // All down the front; the coat's own colour stays on the back, the shoulders and the thighs.
        all_but(body, w, &[([0.02, 0.2, 0.085, 0.17], 51), ([0.485, 0.45, 0.085, 0.14], 58), ([0.5, 0.16, 0.07, 0.11], 57), ([0.75, 0.45, 0.19, 0.42], 53)]);
    }
    if has(coat, "van") {
        // All but the tail's root and the top of the head.
        all_but(body, w, &[([0.75, 0.12, 0.12, 0.1], 41)]);
        all_but(head, w, &[([0.1, 0.8, 0.1, 0.13], 42), ([0.4, 0.8, 0.1, 0.13], 43)]);
    }
    if has(coat, "muzzle") {
        paint_face_patch(head, w);
    }
    if has(coat, "blaze") {
        blaze(head, w);
    }
}

/// A bib that ends in a point above the arms, with tufts of fur along its lower edge.
fn tuxedo(body: &mut dyn Canvas2d, w: &str) {
    let p = |u: f64, v: f64| ((0.25 + u) * S, (1.0 - v) * S);
    let half = [[0.11, 0.82], [0.125, 0.7], [0.1, 0.635], [0.093, 0.652], [0.07, 0.585], [0.063, 0.602], [0.04, 0.53], [0.034, 0.547], [0.0, 0.45]];
    soft_edge(body, w, 0.008);
    body.begin_path();
    let mut last = [-half[0][0], half[0][1]];
    let (x, y) = p(last[0], last[1]);
    body.move_to(x, y);
    let left = half[1..].iter().map(|[u, v]| [-u, *v]);
    let right = half[..8].iter().rev().copied();
    for to in left.chain(right) {
        let (c, e) = (p((last[0] + to[0]) / 2.0 * 1.06, (last[1] + to[1]) / 2.0 - 0.006), p(to[0], to[1]));
        body.quadratic_curve_to(c.0, c.1, e.0, e.1);
        last = to;
    }
    body.close_path();
    body.fill();
    body.restore();
}

/// An upside-down V from between the ears, opening over the cheeks.
fn blaze(head: &mut dyn Canvas2d, w: &str) {
    let p = |u: f64, v: f64| ((0.25 + u) * S, (1.0 - v) * S);
    // Down the right side, across under the chin, up the left side.
    let right = [[(0.025, 0.68), (0.05, 0.6), (0.12, 0.5)], [(0.2, 0.42), (0.27, 0.3), (0.25, -0.02)]];
    let left = [[(0.27, 0.3), (0.2, 0.42), (0.12, 0.5)], [(0.05, 0.6), (0.025, 0.68), (0.0, 0.83)]];
    let curve = |head: &mut dyn Canvas2d, side: f64, pts: [(f64, f64); 3]| {
        let [a, b, c] = pts.map(|(u, v)| p(u * side, v));
        head.bezier_curve_to(a.0, a.1, b.0, b.1, c.0, c.1);
    };
    head.set_fill_style(Style::color(w));
    head.begin_path();
    let (x, y) = p(0.0, 0.83);
    head.move_to(x, y);
    for pts in right {
        curve(head, 1.0, pts);
    }
    let (x, y) = p(-0.25, -0.02);
    head.line_to(x, y);
    for pts in left {
        curve(head, -1.0, pts);
    }
    head.fill();
}

#[cfg(test)]
mod tests {
    use super::super::{coat::paint_coat, limbs::paint_arm, Coat};
    use cat_canvas::Recorder;

    /// The calls named `op` in a recording.
    fn count(rec: &Recorder, op: &str) -> usize {
        rec.ops.iter().filter(|o| o[0] == op).count()
    }

    #[test]
    fn every_layer_combination_paints() {
        let mut seen = std::collections::HashSet::new();
        for marking in ["", "tabby", "mackerel", "classic", "spotted", "rosette", "ticked", "tortie", "calico"] {
            for chest in ["", "locket", "light", "tuxedo", "cow", "van"] {
                for face in ["", "muzzle", "blaze"] {
                    for points in ["", "points"] {
                        let coat = Coat {
                            pattern: format!("{marking} {chest} {face} {points} armmarks tailmarks"),
                            fur: "#b9a083".into(),
                            stripe: "#5f4a38".into(),
                            patch: "#f4eee2".into(),
                            patch_a: Some("#c07a45".into()),
                            patch_b: Some("#3a302b".into()),
                            mask: Some("#3a3735".into()),
                            marking_opacity: Some(0.9),
                            patches_opacity: Some(0.8),
                            points_opacity: Some(0.7),
                            ..Default::default()
                        };
                        let [mut body, mut head, mut tail, mut arm] = [(); 4].map(|_| Recorder::new(None));
                        paint_coat(&mut body, &mut head, &mut tail, &coat, None);
                        let on_arm = paint_arm(&mut arm, &coat, 0);
                        assert_eq!(on_arm, !marking.is_empty(), "{}", coat.pattern);
                        for rec in [&body, &head, &tail, &arm] {
                            assert_eq!(count(rec, "beginLayer"), count(rec, "endLayer"), "{}", coat.pattern);
                        }
                        assert!(seen.insert(format!("{:?}{:?}", body.ops, head.ops)), "{} looks like another", coat.pattern);
                    }
                }
            }
        }
    }

    #[test]
    fn a_full_layer_records_no_opacity() {
        let coat = Coat { pattern: "mackerel tuxedo".into(), fur: "#b9a083".into(), stripe: "#5f4a38".into(), patch: "#f4eee2".into(), ..Default::default() };
        let [mut body, mut head, mut tail] = [(); 3].map(|_| Recorder::new(None));
        paint_coat(&mut body, &mut head, &mut tail, &coat, None);
        assert_eq!(count(&body, "beginLayer") + count(&head, "beginLayer"), 0);
    }
}
