//! CoreGraphics behind Canvas2d, call by call the way WebKit's canvas maps onto it (CanvasRenderingContext2D,
//! PathCG, GraphicsContextCG). The path is kept in canvas pixels (y down) with each call's transform applied as it
//! is made, as the canvas does; a fill draws it as is, a stroke maps it back through the transform so the line
//! width follows the transform at stroke time.
use crate::color::parse_color;
use cat_canvas::{Canvas2d, Style};
use cat_text::{Fonts, Seg};
use objc2_core_foundation::{CFRetained, CGAffineTransform, CGPoint, CGRect, CGSize, Type};
use objc2_core_graphics::{
    kCGColorSpaceSRGB, CGBitmapContextCreate, CGColor, CGColorSpace, CGContext, CGGradient, CGGradientDrawingOptions,
    CGImageAlphaInfo, CGLineCap, CGLineJoin, CGMutablePath, CGPath, CGTextDrawingMode,
};
use objc2_core_text::CTFont;
use std::ptr::NonNull;
use std::f64::consts::TAU;

type M = [f64; 6];
const ID: M = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

fn mul(m: &M, n: &M) -> M {
    [
        m[0] * n[0] + m[2] * n[1],
        m[1] * n[0] + m[3] * n[1],
        m[0] * n[2] + m[2] * n[3],
        m[1] * n[2] + m[3] * n[3],
        m[0] * n[4] + m[2] * n[5] + m[4],
        m[1] * n[4] + m[3] * n[5] + m[5],
    ]
}

fn invert(m: &M) -> Option<M> {
    let det = m[0] * m[3] - m[1] * m[2];
    if det == 0.0 || !det.is_finite() {
        return None;
    }
    let (a, b, c, d) = (m[3] / det, -m[1] / det, -m[2] / det, m[0] / det);
    Some([a, b, c, d, -(a * m[4] + c * m[5]), -(b * m[4] + d * m[5])])
}

fn cg(m: &M) -> CGAffineTransform {
    CGAffineTransform { a: m[0], b: m[1], c: m[2], d: m[3], tx: m[4], ty: m[5] }
}

/// WebKit's adjustEndAngle: a sweep of a full turn or more draws one full circle, else the end wraps to the side
/// the direction asks for.
fn end_angle(start: f64, end: f64, ccw: bool) -> f64 {
    if !ccw && end - start >= TAU {
        start + TAU
    } else if ccw && start - end >= TAU {
        start - TAU
    } else if !ccw && start > end {
        start + (TAU - (start - end) % TAU)
    } else if ccw && start < end {
        start - (TAU - (end - start) % TAU)
    } else {
        end
    }
}

#[derive(Clone)]
struct State {
    m: M,
    fill: Style,
    stroke: Style,
    line_width: f64,
    cap: CGLineCap,
    join: CGLineJoin,
    alpha: f64,
    shadow: [f64; 4],
    shadow_blur: f64,
    shadow_offset: (f64, f64),
    font: String,
    align: String,
    baseline: String,
}

/// Paints into width x height RGBA pixels.
pub struct Raster<'a> {
    /// Declared before `data`: fields drop in order, and the context draws into data.
    ctx: CFRetained<CGContext>,
    w: usize,
    h: usize,
    /// Premultiplied RGBA, top row first; CoreGraphics draws into it.
    data: Vec<u8>,
    space: CFRetained<CGColorSpace>,
    path: CFRetained<CGMutablePath>,
    has_point: bool,
    st: Vec<State>,
    fonts: &'a Fonts,
}

enum Paint {
    Fill(bool),
    Stroke,
}

impl<'a> Raster<'a> {
    pub fn new(w: usize, h: usize, fonts: &'a Fonts) -> Raster<'a> {
        let mut data = vec![0u8; w * h * 4];
        // SAFETY: the buffer holds w * h * 4 bytes as the arguments say, and outlives the context (field order).
        let (ctx, space) = unsafe {
            let space = CGColorSpace::with_name(Some(kCGColorSpaceSRGB)).unwrap();
            let ctx = CGBitmapContextCreate(data.as_mut_ptr().cast(), w, h, 8, w * 4, Some(&space), CGImageAlphaInfo::PremultipliedLast.0)
                .expect("CGBitmapContextCreate");
            (ctx, space)
        };
        // Canvas pixels: y down from the top.
        CGContext::concat_ctm(Some(&ctx), cg(&[1.0, 0.0, 0.0, -1.0, 0.0, h as f64]));
        let black = Style::color("#000000");
        let st = State {
            m: ID,
            fill: black.clone(),
            stroke: black,
            line_width: 1.0,
            cap: CGLineCap::Butt,
            join: CGLineJoin::Miter,
            alpha: 1.0,
            shadow: [0.0; 4],
            shadow_blur: 0.0,
            shadow_offset: (0.0, 0.0),
            font: "10px sans-serif".into(),
            align: "start".into(),
            baseline: "alphabetic".into(),
        };
        Raster { ctx, w, h, data, space, path: CGMutablePath::new(), has_point: false, st: vec![st], fonts }
    }

    pub fn width(&self) -> usize {
        self.w
    }

    pub fn height(&self) -> usize {
        self.h
    }

    /// The pixels as WebGL uploads a canvas with premultipliedAlpha: premultiplied RGBA, top row first.
    pub fn premultiplied(&self) -> &[u8] {
        &self.data
    }

    /// The pixels as getImageData / toDataURL give them: straight RGBA.
    pub fn rgba(&self) -> Vec<u8> {
        let mut out = self.data.clone();
        for p in out.as_chunks_mut::<4>().0 {
            let a = p[3] as u32;
            if a != 0 && a != 255 {
                for c in &mut p[..3] {
                    *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        out
    }

    fn s(&self) -> &State {
        self.st.last().unwrap()
    }

    fn s_mut(&mut self) -> &mut State {
        self.st.last_mut().unwrap()
    }

    fn color(&self, c: [f64; 4]) -> CFRetained<CGColor> {
        CGColor::new_srgb(c[0], c[1], c[2], c[3])
    }

    /// Fills or strokes `path` (canvas pixels) with the current style, alpha and shadow.
    fn draw(&self, path: &CGPath, how: Paint) {
        let s = self.s();
        let ctx = Some(&*self.ctx);
        let m = s.m;
        let Some(inv) = invert(&m) else { return };
        CGContext::save_g_state(ctx);
        CGContext::set_alpha(ctx, s.alpha);
        if s.shadow[3] > 0.0 && (s.shadow_blur > 0.0 || s.shadow_offset != (0.0, 0.0)) {
            let (dx, dy) = s.shadow_offset;
            // Shadow offsets live in the base space, which CoreGraphics has y up.
            CGContext::set_shadow_with_color(ctx, CGSize::new(dx, -dy), s.shadow_blur, Some(&self.color(s.shadow)));
        }
        let style = match how {
            Paint::Fill(_) => &s.fill,
            Paint::Stroke => &s.stroke,
        };
        // SAFETY: the transform pointer is to a local.
        let user = unsafe { CGPath::new_copy_by_transforming_path(Some(path), &cg(&inv)) };
        CGContext::concat_ctm(ctx, cg(&m));
        CGContext::begin_path(ctx);
        CGContext::add_path(ctx, user.as_deref());
        match (style, &how) {
            (Style::Color(c), how) => {
                if let Some(c) = parse_color(c) {
                    let c = self.color(c);
                    match how {
                        Paint::Fill(eo) => {
                            CGContext::set_fill_color_with_color(ctx, Some(&c));
                            if *eo { CGContext::eo_fill_path(ctx) } else { CGContext::fill_path(ctx) }
                        }
                        Paint::Stroke => {
                            self.set_line(ctx);
                            CGContext::set_stroke_color_with_color(ctx, Some(&c));
                            CGContext::stroke_path(ctx);
                        }
                    }
                }
            }
            (gradient, how) => {
                // shortcut: a gradient draws without its shadow (CoreGraphics would shadow each piece); no painter
                // shadows a gradient.
                CGContext::set_shadow_with_color(ctx, CGSize::new(0.0, 0.0), 0.0, None);
                match how {
                    Paint::Fill(eo) => {
                        if *eo { CGContext::eo_clip(ctx) } else { CGContext::clip(ctx) }
                    }
                    Paint::Stroke => {
                        self.set_line(ctx);
                        CGContext::replace_path_with_stroked_path(ctx);
                        CGContext::clip(ctx);
                    }
                }
                self.draw_gradient(gradient);
            }
        }
        CGContext::restore_g_state(ctx);
    }

    fn set_line(&self, ctx: Option<&CGContext>) {
        let s = self.s();
        CGContext::set_line_width(ctx, s.line_width);
        CGContext::set_line_cap(ctx, s.cap);
        CGContext::set_line_join(ctx, s.join);
    }

    fn draw_gradient(&self, g: &Style) {
        let stops = match g {
            Style::Linear { stops, .. } | Style::Radial { stops, .. } => stops,
            Style::Color(_) => return,
        };
        // A gradient with no stops paints nothing (transparent black).
        if stops.is_empty() {
            return;
        }
        let mut comps = Vec::new();
        let mut locs = Vec::new();
        for (o, c) in stops {
            comps.extend(parse_color(c).unwrap_or([0.0; 4]));
            locs.push(o.clamp(0.0, 1.0));
        }
        // SAFETY: comps holds 4 components per location.
        let grad = unsafe { CGGradient::with_color_components(Some(&self.space), comps.as_ptr(), locs.as_ptr(), locs.len()) };
        let opts = CGGradientDrawingOptions::DrawsBeforeStartLocation | CGGradientDrawingOptions::DrawsAfterEndLocation;
        let ctx = Some(&*self.ctx);
        match g {
            Style::Linear { from, to, .. } => {
                CGContext::draw_linear_gradient(ctx, grad.as_deref(), CGPoint::new(from[0], from[1]), CGPoint::new(to[0], to[1]), opts)
            }
            Style::Radial { from, to, .. } => CGContext::draw_radial_gradient(
                ctx,
                grad.as_deref(),
                CGPoint::new(from[0], from[1]),
                from[2],
                CGPoint::new(to[0], to[1]),
                to[2],
                opts,
            ),
            Style::Color(_) => {}
        }
    }

    fn ensure_point(&mut self, x: f64, y: f64) {
        if !self.has_point {
            self.move_to(x, y);
        }
    }

    fn rect_path(&self, x: f64, y: f64, w: f64, h: f64) -> CFRetained<CGMutablePath> {
        let p = CGMutablePath::new();
        // SAFETY: the transform pointer is to a local.
        unsafe { CGMutablePath::add_rect(Some(&p), &cg(&self.s().m), CGRect::new(CGPoint::new(x, y), CGSize::new(w, h))) };
        p
    }

    fn text(&mut self, text: &str, x: f64, y: f64, max_width: Option<f64>, how: Paint) {
        let s = self.s().clone();
        let style = match how {
            Paint::Fill(_) => &s.fill,
            Paint::Stroke => &s.stroke,
        };
        if let Style::Color(c) = style {
            if let Some(c) = parse_color(c) {
                self.glyphs(text, x, y, max_width, how, c);
            }
            return;
        }
        // shortcut: gradient text fills its outlines, a little lighter than CoreText's glyphs; no painter uses it.
        let line = self.fonts.line(&s.font, text);
        let (dx, dy) = align(&s, &line);
        // maxWidth squeezes the line horizontally about its anchor.
        let sx = match max_width {
            Some(mw) if mw <= 0.0 || !mw.is_finite() => return,
            Some(mw) if line.width > mw => mw / line.width,
            _ => 1.0,
        };
        let t = mul(&s.m, &[sx, 0.0, 0.0, 1.0, x, y]);
        let t = cg(&mul(&t, &[1.0, 0.0, 0.0, 1.0, dx, dy]));
        let p = CGMutablePath::new();
        // SAFETY: the transform pointer is to a local.
        unsafe {
            for seg in &line.outline {
                match *seg {
                    Seg::Move(x, y) => CGMutablePath::move_to_point(Some(&p), &t, x, y),
                    Seg::Line(x, y) => CGMutablePath::add_line_to_point(Some(&p), &t, x, y),
                    Seg::Quad(a, b, x, y) => CGMutablePath::add_quad_curve_to_point(Some(&p), &t, a, b, x, y),
                    Seg::Cubic(a, b, c, d, x, y) => CGMutablePath::add_curve_to_point(Some(&p), &t, a, b, c, d, x, y),
                    Seg::Close => CGMutablePath::close_subpath(Some(&p)),
                }
            }
        }
        self.draw(&p, how);
    }

    /// Text in a solid colour, drawn as WebKit draws it: CoreText glyphs with the context's colour.
    fn glyphs(&mut self, text: &str, x: f64, y: f64, max_width: Option<f64>, how: Paint, color: [f64; 4]) {
        let s = self.s().clone();
        let ctx = Some(&*self.ctx);
        let mut runs: Vec<(CFRetained<CTFont>, Vec<u16>, Vec<CGPoint>)> = Vec::new();
        let line = self.fonts.glyph_runs(&s.font, text, &mut |f, g, p| {
            runs.push((f.retain(), g.to_vec(), p.iter().map(|p| CGPoint::new(p.x, -p.y)).collect()))
        });
        let (dx, dy) = align(&s, &line);
        let sx = match max_width {
            Some(mw) if mw <= 0.0 || !mw.is_finite() => return,
            Some(mw) if line.width > mw => mw / line.width,
            _ => 1.0,
        };
        let t = mul(&mul(&s.m, &[sx, 0.0, 0.0, 1.0, x, y]), &[1.0, 0.0, 0.0, 1.0, dx, dy]);
        let c = self.color(color);
        CGContext::save_g_state(ctx);
        CGContext::set_alpha(ctx, s.alpha);
        if s.shadow[3] > 0.0 && (s.shadow_blur > 0.0 || s.shadow_offset != (0.0, 0.0)) {
            let (ox, oy) = s.shadow_offset;
            CGContext::set_shadow_with_color(ctx, CGSize::new(ox, -oy), s.shadow_blur, Some(&self.color(s.shadow)));
        }
        CGContext::concat_ctm(ctx, cg(&t));
        // Glyphs are drawn y up; the canvas space here is y down.
        CGContext::set_text_matrix(ctx, cg(&[1.0, 0.0, 0.0, -1.0, 0.0, 0.0]));
        match how {
            Paint::Fill(_) => {
                CGContext::set_fill_color_with_color(ctx, Some(&c));
                CGContext::set_text_drawing_mode(ctx, CGTextDrawingMode::Fill);
            }
            Paint::Stroke => {
                self.set_line(ctx);
                CGContext::set_stroke_color_with_color(ctx, Some(&c));
                CGContext::set_text_drawing_mode(ctx, CGTextDrawingMode::Stroke);
            }
        }
        for (font, mut g, mut p) in runs {
            // SAFETY: g and p hold the same count of glyphs and positions.
            unsafe {
                font.draw_glyphs(NonNull::new(g.as_mut_ptr()).unwrap(), NonNull::new(p.as_mut_ptr()).unwrap(), g.len(), &self.ctx)
            };
        }
        CGContext::restore_g_state(ctx);
    }
}

/// textAlign and textBaseline as offsets from the anchor, from the primary font's ascent and descent as WebKit
/// takes them.
fn align(s: &State, l: &cat_text::TextLine) -> (f64, f64) {
    let (width, ascent, descent) = (l.width, l.ascent, l.descent);
    let dx = match s.align.as_str() {
        "center" => -width / 2.0,
        "right" | "end" => -width,
        _ => 0.0,
    };
    let dy = match s.baseline.as_str() {
        "top" | "hanging" => ascent,
        "middle" => l.middle,
        "bottom" | "ideographic" => -descent,
        _ => 0.0,
    };
    (dx, dy)
}

impl Canvas2d for Raster<'_> {
    fn save(&mut self) {
        let s = self.s().clone();
        self.st.push(s);
        CGContext::save_g_state(Some(&self.ctx));
    }
    fn restore(&mut self) {
        if self.st.len() > 1 {
            self.st.pop();
            CGContext::restore_g_state(Some(&self.ctx));
        }
    }
    fn translate(&mut self, x: f64, y: f64) {
        let m = mul(&self.s().m, &[1.0, 0.0, 0.0, 1.0, x, y]);
        self.s_mut().m = m;
    }
    fn rotate(&mut self, a: f64) {
        let (s, c) = a.sin_cos();
        let m = mul(&self.s().m, &[c, s, -s, c, 0.0, 0.0]);
        self.s_mut().m = m;
    }
    fn scale(&mut self, x: f64, y: f64) {
        let m = mul(&self.s().m, &[x, 0.0, 0.0, y, 0.0, 0.0]);
        self.s_mut().m = m;
    }
    fn set_transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        self.s_mut().m = [a, b, c, d, e, f];
    }
    fn begin_path(&mut self) {
        self.path = CGMutablePath::new();
        self.has_point = false;
    }
    fn move_to(&mut self, x: f64, y: f64) {
        // SAFETY: the transform pointer is to a local.
        unsafe { CGMutablePath::move_to_point(Some(&self.path), &cg(&self.s().m), x, y) };
        self.has_point = true;
    }
    fn line_to(&mut self, x: f64, y: f64) {
        if !self.has_point {
            return self.move_to(x, y);
        }
        // SAFETY: as above.
        unsafe { CGMutablePath::add_line_to_point(Some(&self.path), &cg(&self.s().m), x, y) };
    }
    fn quadratic_curve_to(&mut self, cpx: f64, cpy: f64, x: f64, y: f64) {
        self.ensure_point(cpx, cpy);
        // SAFETY: as above.
        unsafe { CGMutablePath::add_quad_curve_to_point(Some(&self.path), &cg(&self.s().m), cpx, cpy, x, y) };
    }
    fn bezier_curve_to(&mut self, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64) {
        self.ensure_point(c1x, c1y);
        // SAFETY: as above.
        unsafe { CGMutablePath::add_curve_to_point(Some(&self.path), &cg(&self.s().m), c1x, c1y, c2x, c2y, x, y) };
    }
    fn arc(&mut self, x: f64, y: f64, r: f64, start: f64, end: f64, ccw: bool) {
        self.ellipse(x, y, r, r, 0.0, start, end, ccw);
    }
    fn ellipse(&mut self, x: f64, y: f64, rx: f64, ry: f64, rotation: f64, start: f64, end: f64, ccw: bool) {
        if rx < 0.0 || ry < 0.0 {
            return;
        }
        let end = end_angle(start, end, ccw);
        let (s, c) = rotation.sin_cos();
        // A unit circle through translate(x, y) rotate(rotation) scale(rx, ry), as WebKit's ellipse does; PathCG
        // passes the anticlockwise flag as CoreGraphics' clockwise (its y axis is flipped against the math one).
        let m = mul(&self.s().m, &[c * rx, s * rx, -s * ry, c * ry, x, y]);
        // SAFETY: as above.
        unsafe { CGMutablePath::add_arc(Some(&self.path), &cg(&m), 0.0, 0.0, 1.0, start, end, ccw) };
        self.has_point = true;
    }
    fn rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.move_to(x, y);
        self.line_to(x + w, y);
        self.line_to(x + w, y + h);
        self.line_to(x, y + h);
        self.close_path();
    }
    fn close_path(&mut self) {
        if self.has_point {
            CGMutablePath::close_subpath(Some(&self.path));
        }
    }
    fn fill(&mut self) {
        let p = self.path.clone();
        self.draw(&p, Paint::Fill(false));
    }
    fn fill_with(&mut self, rule: &str) {
        let p = self.path.clone();
        self.draw(&p, Paint::Fill(rule == "evenodd"));
    }
    fn stroke(&mut self) {
        let p = self.path.clone();
        self.draw(&p, Paint::Stroke);
    }
    fn clip(&mut self) {
        let ctx = Some(&*self.ctx);
        CGContext::begin_path(ctx);
        CGContext::add_path(ctx, Some(&self.path));
        CGContext::clip(ctx);
    }
    fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let p = self.rect_path(x, y, w, h);
        self.draw(&p, Paint::Fill(false));
    }
    fn stroke_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let p = self.rect_path(x, y, w, h);
        self.draw(&p, Paint::Stroke);
    }
    fn clear_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let ctx = Some(&*self.ctx);
        CGContext::save_g_state(ctx);
        CGContext::concat_ctm(ctx, cg(&self.s().m));
        CGContext::clear_rect(ctx, CGRect::new(CGPoint::new(x, y), CGSize::new(w, h)));
        CGContext::restore_g_state(ctx);
    }
    fn set_fill_style(&mut self, s: Style) {
        // An invalid colour string leaves the style as it was.
        if !matches!(&s, Style::Color(c) if parse_color(c).is_none()) {
            self.s_mut().fill = s;
        }
    }
    fn set_stroke_style(&mut self, s: Style) {
        if !matches!(&s, Style::Color(c) if parse_color(c).is_none()) {
            self.s_mut().stroke = s;
        }
    }
    fn set_line_width(&mut self, w: f64) {
        if w > 0.0 && w.is_finite() {
            self.s_mut().line_width = w;
        }
    }
    fn set_line_cap(&mut self, cap: &str) {
        self.s_mut().cap = match cap {
            "round" => CGLineCap::Round,
            "square" => CGLineCap::Square,
            _ => CGLineCap::Butt,
        };
    }
    fn set_line_join(&mut self, join: &str) {
        self.s_mut().join = match join {
            "round" => CGLineJoin::Round,
            "bevel" => CGLineJoin::Bevel,
            _ => CGLineJoin::Miter,
        };
    }
    fn set_global_alpha(&mut self, a: f64) {
        if (0.0..=1.0).contains(&a) {
            self.s_mut().alpha = a;
        }
    }
    fn set_shadow_color(&mut self, c: &str) {
        if let Some(c) = parse_color(c) {
            self.s_mut().shadow = c;
        }
    }
    fn set_shadow_blur(&mut self, b: f64) {
        if b >= 0.0 && b.is_finite() {
            self.s_mut().shadow_blur = b;
        }
    }
    fn set_shadow_offset_x(&mut self, x: f64) {
        self.s_mut().shadow_offset.0 = x;
    }
    fn set_shadow_offset_y(&mut self, y: f64) {
        self.s_mut().shadow_offset.1 = y;
    }
    fn set_font(&mut self, font: &str) {
        if cat_text::FontSpec::parse(font).is_some() {
            self.s_mut().font = font.to_string();
        }
    }
    fn set_text_align(&mut self, align: &str) {
        self.s_mut().align = align.to_string();
    }
    fn set_text_baseline(&mut self, baseline: &str) {
        self.s_mut().baseline = baseline.to_string();
    }
    fn measure_text(&mut self, text: &str) -> f64 {
        self.fonts.measure(&self.s().font, text)
    }
    fn fill_text(&mut self, text: &str, x: f64, y: f64, max_width: Option<f64>) {
        self.text(text, x, y, max_width, Paint::Fill(false));
    }
    fn stroke_text(&mut self, text: &str, x: f64, y: f64, max_width: Option<f64>) {
        self.text(text, x, y, max_width, Paint::Stroke);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_red_square_lands_top_left() {
        let fonts = Fonts::new();
        let mut r = Raster::new(4, 4, &fonts);
        r.set_fill_style(Style::color("#ff0000"));
        r.fill_rect(0.0, 0.0, 2.0, 1.0);
        let px = r.rgba();
        assert_eq!(&px[..4], &[255, 0, 0, 255]);
        assert_eq!(&px[16..20], &[0, 0, 0, 0], "row 1 stays clear");
        assert_eq!(end_angle(0.0, 7.0, false), TAU);
    }
}
