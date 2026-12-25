//! K103: the marks over the cat (the cross vein, the dizzy stars and their orbit, the chin hearts, the peek's paws),
//! painted with cat-raster as pet.css drew their SVGs, once per size, colours and scale, and drawn in the chips pass:
//! quads that scale, fade, turn and mirror as `MarkDraw` says, sampled linearly.
use cat_canvas::{Canvas2d, Style};
use cat_scene3d::{DrawList, MarkDraw, MarkKind};
use std::f64::consts::TAU;

/// Room around a mark for its strokes, CSS px.
const MARGIN: f64 = 2.0;

/// An SVG arc command for a circle (`A r r 0 large sweep x2 y2` from the current point x1, y1), as canvas arc().
fn svg_arc(c: &mut cat_raster::Raster, (x1, y1): (f64, f64), r: f64, large: bool, sweep: bool, (x2, y2): (f64, f64)) {
    // SVG 1.1 F.6.5, rx = ry, no rotation.
    let (hx, hy) = ((x1 - x2) / 2.0, (y1 - y2) / 2.0);
    let d2 = hx * hx + hy * hy;
    let r = r.max(d2.sqrt());
    let k = ((r * r - d2) / d2).max(0.0).sqrt() * if large != sweep { 1.0 } else { -1.0 };
    let (cx, cy) = (k * hy, -k * hx);
    let (a1, a2) = ((hy - cy).atan2(hx - cx), (-hy - cy).atan2(-hx - cx));
    c.arc(cx + (x1 + x2) / 2.0, cy + (y1 + y2) / 2.0, r, a1, a2, !sweep);
}

/// The canvas for a `w` x `h` CSS px drawing at `scale`, its origin at the texture's centre and one CSS px per unit.
fn canvas(w: f64, h: f64, margin: f64, scale: f64, fonts: &cat_text::Fonts) -> (cat_raster::Raster<'_>, (u32, u32)) {
    let size = (((w + 2.0 * margin) * scale).ceil() as u32, ((h + 2.0 * margin) * scale).ceil() as u32);
    let mut c = cat_raster::Raster::new(size.0 as usize, size.1 as usize, fonts);
    c.translate(size.0 as f64 / 2.0, size.1 as f64 / 2.0);
    c.scale(scale, scale);
    (c, size)
}

/// `.cat3d-vein`: four arcs bowing in (white under red), turned -8°, in a 0.8em box of 17 units.
fn vein(c: &mut cat_raster::Raster, em: f64) {
    let u = 0.8 * em / 17.0;
    c.scale(u, u);
    c.rotate(-8f64.to_radians());
    c.set_line_cap("round");
    c.begin_path();
    let (a, b) = (0.86, 5.19);
    // The first arc, then the same a quarter turn on each time (the SVG's four).
    for (from, to) in [((-a, -b), (-b, -a)), ((b, -a), (a, -b)), ((a, b), (b, a)), ((-b, a), (-a, b))] {
        c.move_to(from.0, from.1);
        svg_arc(c, from, 5.2, false, true, to);
    }
    for (color, width) in [("#fbfaf3", 5.2), ("#e2483d", 2.6)] {
        c.set_stroke_style(Style::color(color));
        c.set_line_width(width);
        c.stroke();
    }
}

/// `.cat3d-stars i`: the star polygon in a 0.62em box of 23 units.
fn star(c: &mut cat_raster::Raster, em: f64) {
    let u = 0.62 * em / 23.0;
    c.scale(u, u);
    let p = [(0.0, -10.0), (2.59, -3.56), (9.51, -3.09), (4.19, 1.36), (5.88, 8.09), (0.0, 4.4), (-5.88, 8.09), (-4.19, 1.36), (-9.51, -3.09), (-2.59, -3.56)];
    c.begin_path();
    c.move_to(p[0].0, p[0].1);
    for &(x, y) in &p[1..] {
        c.line_to(x, y);
    }
    c.close_path();
    c.set_fill_style(Style::color("#ffe14d"));
    c.fill();
    c.set_stroke_style(Style::color("#251d14"));
    c.set_line_width(1.6);
    c.set_line_join("round");
    c.stroke();
}

/// `.cat3d-stars::before`: a 3.4em x 0.96em ellipse in a 1 px dashed border (dashes and gaps 3 px along it).
fn orbit(c: &mut cat_raster::Raster, em: f64) {
    let (rx, ry) = (1.7 * em - 0.5, 0.48 * em - 0.5);
    // The ellipse by arc length: dashes spaced along it, not along its angle.
    let steps = 720;
    let at = |i: usize| {
        let t = TAU * i as f64 / steps as f64;
        (rx * t.cos(), ry * t.sin())
    };
    let mut lengths = vec![0.0];
    for i in 1..=steps {
        let ((x0, y0), (x1, y1)) = (at(i - 1), at(i));
        lengths.push(lengths[i - 1] + (x1 - x0).hypot(y1 - y0));
    }
    let total = lengths[steps];
    let dashes = (total / 6.0).round().max(1.0);
    let dash = total / dashes / 2.0;
    c.begin_path();
    for k in 0..dashes as usize {
        let (from, to) = (k as f64 * 2.0 * dash, (k as f64 * 2.0 + 1.0) * dash);
        let mut first = true;
        for i in (0..=steps).filter(|&i| lengths[i] >= from && lengths[i] <= to) {
            let (x, y) = at(i);
            if std::mem::take(&mut first) {
                c.move_to(x, y);
            } else {
                c.line_to(x, y);
            }
        }
    }
    c.set_stroke_style(Style::color("rgba(255, 229, 102, 0.42)"));
    c.set_line_width(1.0);
    c.stroke();
}

/// `.cat3d-heart`: the heart path in a 0.62em x 0.55em box (viewBox -11 -9 22 19.5, centred).
fn heart(c: &mut cat_raster::Raster, em: f64) {
    let u = (0.62 * em / 22.0).min(0.55 * em / 19.5);
    c.scale(u, u);
    c.translate(0.0, -0.75);
    c.begin_path();
    c.move_to(0.0, 9.0);
    c.bezier_curve_to(-14.5, -1.0, -11.0, -13.5, 0.0, -4.5);
    c.bezier_curve_to(11.0, -13.5, 14.5, -1.0, 0.0, 9.0);
    c.close_path();
    c.set_fill_style(Style::color("#ffcb52"));
    c.fill();
    c.set_stroke_style(Style::color("#241f1c"));
    c.set_line_width(1.9);
    c.set_line_join("round");
    c.stroke();
}

/// `.cat3d-peek-paw`: the part of the 2D gripping paw inside the edge (viewBox 0 -13 19 26, clipped to it), `w` wide.
fn paw(c: &mut cat_raster::Raster, w: f64, fill: &str, line: &str) {
    let u = w / 19.0;
    c.scale(u, u);
    c.translate(-9.5, 0.0);
    c.begin_path();
    c.rect(0.0, -13.0, 19.0, 26.0);
    c.clip();
    c.begin_path();
    c.move_to(-18.0, -11.5);
    c.line_to(5.5, -11.5);
    c.bezier_curve_to(14.5, -11.5, 17.5, -5.5, 17.5, 0.0);
    c.bezier_curve_to(17.5, 5.5, 14.5, 11.5, 5.5, 11.5);
    c.line_to(-18.0, 11.5);
    c.close_path();
    c.set_fill_style(Style::color(fill));
    c.fill();
    c.set_stroke_style(Style::color(line));
    c.set_line_width(1.65);
    c.stroke();
    c.begin_path();
    for y in [-1.0, 1.0] {
        c.move_to(15.6, 4.2 * y);
        c.line_to(10.6, 3.5 * y);
    }
    c.set_line_width(1.3);
    c.set_line_cap("round");
    c.stroke();
}

/// The mark at `size_px` (its em, or a paw's width) and `scale` device px per CSS px, centred in its texture:
/// premultiplied RGBA and its size.
pub fn paint(kind: &MarkKind, size_px: f64, scale: f64, fonts: &cat_text::Fonts) -> (Vec<u8>, (u32, u32)) {
    let em = size_px;
    let (mut c, size) = match kind {
        MarkKind::Vein => canvas(0.8 * em, 0.8 * em, MARGIN, scale, fonts),
        MarkKind::Star => canvas(0.62 * em, 0.62 * em, MARGIN, scale, fonts),
        MarkKind::Orbit => canvas(3.4 * em, 0.96 * em, MARGIN, scale, fonts),
        MarkKind::Heart => canvas(0.62 * em, 0.55 * em, MARGIN, scale, fonts),
        MarkKind::Paw { .. } => canvas(size_px, size_px * 26.0 / 19.0, 0.0, scale, fonts),
    };
    match kind {
        MarkKind::Vein => vein(&mut c, em),
        MarkKind::Star => star(&mut c, em),
        MarkKind::Orbit => orbit(&mut c, em),
        MarkKind::Heart => heart(&mut c, em),
        MarkKind::Paw { fill, line } => paw(&mut c, size_px, fill, line),
    }
    (c.premultiplied().to_vec(), size)
}

/// The mark's quad as chips.wgsl takes it (x, y in clip space, u, v, opacity), for its texture of `size` device px on
/// a `w` x `h` target at `scale`: centred where the mark says, scaled, turned about its centre, mirrored.
pub(super) fn quad(m: &MarkDraw, list: &DrawList, size: (u32, u32), (w, h, scale): (u32, u32, f32), out: &mut Vec<f32>) {
    let c = m.centre(list.view_proj, (w, h, scale));
    let (hw, hh) = (size.0 as f32 / 2.0 * m.scale, size.1 as f32 / 2.0 * m.scale);
    let (sin, cos) = m.turn.sin_cos();
    let (u0, u1) = if m.mirror { (1.0, 0.0) } else { (0.0, 1.0) };
    for (x, y, u, v) in [(-hw, -hh, u0, 0.0), (hw, -hh, u1, 0.0), (-hw, hh, u0, 1.0), (-hw, hh, u0, 1.0), (hw, -hh, u1, 0.0), (hw, hh, u1, 1.0)] {
        let (x, y) = (c.x + x * cos - y * sin, c.y + x * sin + y * cos);
        out.extend([2.0 * x / w as f32 - 1.0, 1.0 - 2.0 * y / h as f32, u, v, m.opacity]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cat_scene3d::MarkAt;

    fn alpha(px: &[u8], w: u32, x: u32, y: u32) -> u8 {
        px[((y * w + x) * 4 + 3) as usize]
    }

    /// Each mark inks its middle, leaves its corners clear (the paw fills its box), and keeps inside its texture.
    #[test]
    fn paints_each_mark_centred() {
        let fonts = cat_text::Fonts::new();
        let paw = MarkKind::Paw { fill: "#ffffff".into(), line: "#000000".into() };
        for kind in [MarkKind::Vein, MarkKind::Star, MarkKind::Orbit, MarkKind::Heart, paw] {
            let (px, (w, h)) = paint(&kind, 26.46, 2.0, &fonts);
            assert_eq!(px.len(), (w * h * 4) as usize);
            let inked = px.chunks(4).filter(|p| p[3] > 0).count();
            assert!(inked > 50, "{kind:?}: {inked} pixels inked");
            if kind == MarkKind::Orbit {
                // A ring: ink at the ends of its long axis, none in the middle.
                assert!(alpha(&px, w, w / 2, h / 2) == 0 && (0..w / 8).any(|x| alpha(&px, w, x, h / 2) > 0), "{kind:?}");
            } else if matches!(kind, MarkKind::Paw { .. }) {
                assert!(alpha(&px, w, 1, h / 2) == 255, "the paw runs off its left edge");
            } else {
                assert!(alpha(&px, w, w / 2, h / 2) > 0 || kind == MarkKind::Vein, "{kind:?} inks its middle");
                assert_eq!(alpha(&px, w, 0, 0), 0, "{kind:?} clear corner");
            }
        }
    }

    /// The quad sits on the mark's centre, scaled about it and turned with it; mirrored, u runs right to left.
    #[test]
    fn places_the_quad_on_the_centre() {
        let list = cat_scene3d::Cat3d::new(420.0, 440.0, 0.0).draw_list();
        let mut m = MarkDraw::new(MarkKind::Star, MarkAt::Clip([0.0, 0.0]), 20.0);
        m.offset = [10.0, 0.0];
        m.scale = 2.0;
        let mut out = Vec::new();
        quad(&m, &list, (10, 20), (400, 400, 1.0), &mut out);
        let px = |out: &[f32], k: usize| ((out[k * 5] + 1.0) / 2.0 * 400.0, (1.0 - out[k * 5 + 1]) / 2.0 * 400.0);
        assert_eq!((px(&out, 0), px(&out, 5)), ((200.0, 180.0), (220.0, 220.0)), "10 px right, 20 x 40");
        m.turn = std::f32::consts::FRAC_PI_2;
        m.mirror = true;
        out.clear();
        quad(&m, &list, (10, 20), (400, 400, 1.0), &mut out);
        let (x, y) = px(&out, 0);
        assert!((x - 220.0).abs() < 1e-3 && (y - 200.0).abs() < 1e-3, "turned a quarter about (200, 210): {x} {y}");
        assert_eq!(out[2], 1.0, "mirrored");
    }
}
