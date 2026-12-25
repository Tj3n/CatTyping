//! tiny-skia behind Canvas2d, for the platforms without CoreGraphics (Windows), mapping each call the way mac.rs
//! does (WebKit's canvas on CoreGraphics). The path is kept in canvas pixels (y down) with each call's transform
//! applied as it is made; drawing maps it back through the transform and lets tiny-skia apply it again, so the line
//! width and a gradient follow the transform at draw time. tiny-skia has no shadows; `shadow` draws them as
//! CoreGraphics does.
use crate::color::parse_color;
use crate::common::{align, end_angle, invert, mul, straight, ID, M};
use cat_canvas::{Canvas2d, Style};
use cat_text::{Fonts, Seg};
use std::f64::consts::FRAC_PI_2;
use tiny_skia as sk;
use tiny_skia::{
    BlendMode, Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Path, PathBuilder, Pixmap,
    PixmapPaint, Point, RadialGradient, Shader, SpreadMode, Stroke, Transform,
};

/// A segment through the transform m.
fn mapped(m: &M, seg: Seg) -> Seg {
    let p = |x: f64, y: f64| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
    match seg {
        Seg::Move(x, y) => {
            let (x, y) = p(x, y);
            Seg::Move(x, y)
        }
        Seg::Line(x, y) => {
            let (x, y) = p(x, y);
            Seg::Line(x, y)
        }
        Seg::Quad(a, b, x, y) => {
            let ((a, b), (x, y)) = (p(a, b), p(x, y));
            Seg::Quad(a, b, x, y)
        }
        Seg::Cubic(a, b, c, d, x, y) => {
            let ((a, b), (c, d), (x, y)) = (p(a, b), p(c, d), p(x, y));
            Seg::Cubic(a, b, c, d, x, y)
        }
        Seg::Close => Seg::Close,
    }
}

/// The segments as a tiny-skia path, or None when they enclose nothing to draw (no segment past a move).
fn build(segs: &[Seg]) -> Option<Path> {
    let mut b = PathBuilder::new();
    for seg in segs {
        match *seg {
            Seg::Move(x, y) => b.move_to(x as f32, y as f32),
            Seg::Line(x, y) => b.line_to(x as f32, y as f32),
            Seg::Quad(a, c, x, y) => b.quad_to(a as f32, c as f32, x as f32, y as f32),
            Seg::Cubic(a, c, d, e, x, y) => b.cubic_to(a as f32, c as f32, d as f32, e as f32, x as f32, y as f32),
            Seg::Close => b.close(),
        }
    }
    b.finish()
}

fn transform(m: &M) -> Transform {
    Transform::from_row(m[0] as f32, m[1] as f32, m[2] as f32, m[3] as f32, m[4] as f32, m[5] as f32)
}

fn color([r, g, b, a]: [f64; 4]) -> Color {
    Color::from_rgba(r as f32, g as f32, b as f32, a as f32).unwrap_or(Color::TRANSPARENT)
}

/// A style as a tiny-skia shader at global alpha `alpha`, in the user space of the draw; None paints nothing.
fn shader(style: &Style, alpha: f64) -> Option<Shader<'static>> {
    let stops = |s: &[(f64, String)]| -> Vec<GradientStop> {
        s.iter().map(|(o, c)| GradientStop::new(o.clamp(0.0, 1.0) as f32, color(parse_color(c).unwrap_or([0.0; 4])))).collect()
    };
    let pt = |x: f64, y: f64| Point::from_xy(x as f32, y as f32);
    let mut shader = match style {
        Style::Color(c) => Shader::SolidColor(color(parse_color(c)?)),
        // A gradient with no stops paints nothing (transparent black), and so does a zero-size one, as in WebKit.
        Style::Linear { stops: s, .. } | Style::Radial { stops: s, .. } if s.is_empty() => return None,
        Style::Linear { from, to, .. } if from == to => return None,
        Style::Radial { from, to, .. } if from == to => return None,
        Style::Linear { from, to, stops: s } => {
            LinearGradient::new(pt(from[0], from[1]), pt(to[0], to[1]), stops(s), SpreadMode::Pad, Transform::identity())?
        }
        // tiny-skia's radial gradient is the canvas's two-point conical one.
        Style::Radial { from, to, stops: s } => RadialGradient::new(
            pt(from[0], from[1]),
            from[2] as f32,
            pt(to[0], to[1]),
            to[2] as f32,
            stops(s),
            SpreadMode::Pad,
            Transform::identity(),
        )?,
    };
    shader.apply_opacity(alpha as f32);
    Some(shader)
}

/// The radii of three box blurs that together approximate a Gaussian of `sigma` (Kutskir's boxesForGauss).
fn boxes(sigma: f64) -> [usize; 3] {
    let n = 3.0;
    let ideal = (12.0 * sigma * sigma / n + 1.0).sqrt();
    let mut wl = ideal.floor();
    if wl as i64 % 2 == 0 {
        wl -= 1.0;
    }
    let m = ((12.0 * sigma * sigma - n * wl * wl - 4.0 * n * wl - 3.0 * n) / (-4.0 * wl - 4.0)).round();
    [0.0, 1.0, 2.0].map(|i| {
        let w = if i < m { wl } else { wl + 2.0 };
        (w as usize - 1) / 2
    })
}

/// One box blur of radius r along a line, with nothing beyond its ends.
fn box_blur(src: &[f32], dst: &mut Vec<f32>, r: usize) {
    let n = src.len();
    let k = 1.0 / (2 * r + 1) as f32;
    let mut sum: f32 = src[..(r + 1).min(n)].iter().sum();
    dst.clear();
    for i in 0..n {
        dst.push(sum * k);
        if i + r + 1 < n {
            sum += src[i + r + 1];
        }
        if i >= r {
            sum -= src[i - r];
        }
    }
}

/// A Gaussian blur of a w x h plane, as three box blurs each way.
// shortcut: three box blurs, not an exact Gaussian (within 21 levels of CoreGraphics on the fur bibs); upgrade if a
// wide soft shadow shows steps.
fn blur(a: &mut [f32], w: usize, h: usize, sigma: f64) {
    let radii = boxes(sigma);
    let (mut line, mut tmp) = (Vec::new(), Vec::new());
    let mut pass = |line: &mut Vec<f32>| {
        for r in radii {
            box_blur(line, &mut tmp, r);
            std::mem::swap(line, &mut tmp);
        }
    };
    for row in a.chunks_mut(w) {
        line.clear();
        line.extend_from_slice(row);
        pass(&mut line);
        row.copy_from_slice(&line);
    }
    for x in 0..w {
        line.clear();
        line.extend((0..h).map(|y| a[y * w + x]));
        pass(&mut line);
        for (y, v) in line.iter().enumerate() {
            a[y * w + x] = *v;
        }
    }
}

#[derive(Clone)]
struct State {
    m: M,
    fill: Style,
    stroke: Style,
    line_width: f64,
    cap: LineCap,
    join: LineJoin,
    alpha: f64,
    shadow: [f64; 4],
    shadow_blur: f64,
    shadow_offset: (f64, f64),
    font: String,
    align: String,
    baseline: String,
    /// The clip so far in canvas pixels; None is the whole canvas.
    clip: Option<Mask>,
}

/// Paints into width x height RGBA pixels.
pub struct Raster<'a> {
    /// Premultiplied RGBA, top row first.
    pm: Pixmap,
    /// The pictures under the open layers, each with the opacity of the layer over it.
    below: Vec<(Pixmap, f64)>,
    /// The current path in canvas pixels.
    path: Vec<Seg>,
    has_point: bool,
    st: Vec<State>,
    fonts: &'a Fonts,
}

enum Paint {
    Fill(bool),
    Stroke,
}

/// Fills or strokes a user-space path onto `pm` under the transform `ts`.
fn paint_path(pm: &mut Pixmap, user: &Path, paint: &sk::Paint, how: &Paint, stroke: &Stroke, ts: Transform, clip: Option<&Mask>) {
    match how {
        Paint::Fill(eo) => pm.fill_path(user, paint, if *eo { FillRule::EvenOdd } else { FillRule::Winding }, ts, clip),
        Paint::Stroke => pm.stroke_path(user, paint, stroke, ts, clip),
    }
}

impl<'a> Raster<'a> {
    pub fn new(w: usize, h: usize, fonts: &'a Fonts) -> Raster<'a> {
        let pm = Pixmap::new(w as u32, h as u32).expect("canvas size");
        let black = Style::color("#000000");
        let st = State {
            m: ID,
            fill: black.clone(),
            stroke: black,
            line_width: 1.0,
            cap: LineCap::Butt,
            join: LineJoin::Miter,
            alpha: 1.0,
            shadow: [0.0; 4],
            shadow_blur: 0.0,
            shadow_offset: (0.0, 0.0),
            font: "10px sans-serif".into(),
            align: "start".into(),
            baseline: "alphabetic".into(),
            clip: None,
        };
        Raster { pm, below: Vec::new(), path: Vec::new(), has_point: false, st: vec![st], fonts }
    }

    pub fn width(&self) -> usize {
        self.pm.width() as usize
    }

    pub fn height(&self) -> usize {
        self.pm.height() as usize
    }

    /// The pixels as WebGL uploads a canvas with premultipliedAlpha: premultiplied RGBA, top row first.
    pub fn premultiplied(&self) -> &[u8] {
        self.pm.data()
    }

    /// The pixels as getImageData / toDataURL give them: straight RGBA.
    pub fn rgba(&self) -> Vec<u8> {
        straight(self.pm.data())
    }

    fn s(&self) -> &State {
        self.st.last().unwrap()
    }

    fn s_mut(&mut self) -> &mut State {
        self.st.last_mut().unwrap()
    }

    /// Fills or strokes `path` (canvas pixels) with the current style, alpha, shadow and clip; `m` is the user space
    /// the line width and a gradient live in (the current transform, or a squeezed one for text).
    fn draw(&mut self, path: &[Seg], how: Paint, m: M) {
        let s = self.st.last().unwrap();
        let Some(inv) = invert(&m) else { return };
        let Some(user) = build(&path.iter().map(|seg| mapped(&inv, *seg)).collect::<Vec<_>>()) else { return };
        let style = match how {
            Paint::Fill(_) => &s.fill,
            Paint::Stroke => &s.stroke,
        };
        let Some(shader) = shader(style, s.alpha) else { return };
        let ts = transform(&m);
        // The canvas's miter limit is 10.
        let stroke = Stroke { width: s.line_width as f32, miter_limit: 10.0, line_cap: s.cap, line_join: s.join, dash: None };
        // shortcut: as in mac.rs, a gradient draws without its shadow; no painter shadows a gradient.
        if let Style::Color(c) = style {
            if s.shadow[3] > 0.0 && (s.shadow_blur > 0.0 || s.shadow_offset != (0.0, 0.0)) {
                shadow(&mut self.pm, s, &user, &how, parse_color(c).map_or(0.0, |c| c[3]), &stroke, ts);
            }
        }
        let paint = sk::Paint { shader, ..Default::default() };
        paint_path(&mut self.pm, &user, &paint, &how, &stroke, ts, s.clip.as_ref());
    }

    fn ensure_point(&mut self, x: f64, y: f64) {
        if !self.has_point {
            self.move_to(x, y);
        }
    }

    /// Adds a segment in user space to the path, in canvas pixels.
    fn push(&mut self, seg: Seg) {
        let seg = mapped(&self.s().m, seg);
        self.path.push(seg);
    }

    fn rect_path(&self, x: f64, y: f64, w: f64, h: f64) -> Vec<Seg> {
        let r = [Seg::Move(x, y), Seg::Line(x + w, y), Seg::Line(x + w, y + h), Seg::Line(x, y + h), Seg::Close];
        r.map(|seg| mapped(&self.s().m, seg)).to_vec()
    }

    fn text(&mut self, text: &str, x: f64, y: f64, max_width: Option<f64>, how: Paint) {
        let s = self.s();
        let line = self.fonts.line(&s.font, text);
        let (dx, dy) = align(&s.align, &s.baseline, &line);
        let sx = match max_width {
            Some(mw) if mw <= 0.0 || !mw.is_finite() => return,
            Some(mw) if line.width > mw => mw / line.width,
            _ => 1.0,
        };
        // maxWidth squeezes the line horizontally about where it starts, as WebKit scales the context there; the
        // line width and a gradient squeeze with it.
        let lx = x + sx * dx;
        let m = mul(&s.m, &[sx, 0.0, 0.0, 1.0, lx * (1.0 - sx), 0.0]);
        let t = mul(&m, &[1.0, 0.0, 0.0, 1.0, lx, y + dy]);
        let p: Vec<Seg> = line.outline.iter().map(|seg| mapped(&t, *seg)).collect();
        self.draw(&p, how, m);
    }
}

/// The shadow under a shape, as CoreGraphics draws it for WebKit: the shape's coverage at its colour's alpha, moved
/// by the offset and blurred (sigma = shadowBlur / 2) in canvas pixels whatever the transform, in the shadow colour,
/// at the global alpha and inside the clip.
fn shadow(pm: &mut Pixmap, s: &State, user: &Path, how: &Paint, alpha: f64, stroke: &Stroke, ts: Transform) {
    let sigma = s.shadow_blur / 2.0;
    // Room around the canvas for what blurs in from outside it.
    let pad = (3.0 * sigma).ceil() as u32;
    let Some(mut layer) = Pixmap::new(pm.width() + 2 * pad, pm.height() + 2 * pad) else { return };
    let (ox, oy) = s.shadow_offset;
    let ts = ts.post_translate((ox + pad as f64) as f32, (oy + pad as f64) as f32);
    let paint = sk::Paint { shader: Shader::SolidColor(color([0.0, 0.0, 0.0, alpha])), ..Default::default() };
    paint_path(&mut layer, user, &paint, how, stroke, ts, None);
    let mut a: Vec<f32> = layer.data().iter().skip(3).step_by(4).map(|&a| a as f32 / 255.0).collect();
    if sigma > 0.0 {
        blur(&mut a, layer.width() as usize, layer.height() as usize, sigma);
    }
    let [r, g, b, sa] = s.shadow.map(|c| c as f32);
    for (p, a) in layer.data_mut().as_chunks_mut::<4>().0.iter_mut().zip(a) {
        let a = a.clamp(0.0, 1.0) * sa;
        *p = [r * a, g * a, b * a, a].map(|c| (c * 255.0 + 0.5) as u8);
    }
    let paint = PixmapPaint { opacity: s.alpha as f32, ..Default::default() };
    pm.draw_pixmap(-(pad as i32), -(pad as i32), layer.as_ref(), &paint, Transform::identity(), s.clip.as_ref());
}

impl Canvas2d for Raster<'_> {
    fn save(&mut self) {
        let s = self.s().clone();
        self.st.push(s);
    }
    fn restore(&mut self) {
        if self.st.len() > 1 {
            self.st.pop();
        }
    }
    fn begin_layer(&mut self, alpha: f64) {
        self.save();
        let empty = Pixmap::new(self.pm.width(), self.pm.height()).expect("canvas size");
        self.below.push((std::mem::replace(&mut self.pm, empty), alpha));
    }
    fn end_layer(&mut self) {
        let Some((below, alpha)) = self.below.pop() else { return };
        let layer = std::mem::replace(&mut self.pm, below);
        let paint = PixmapPaint { opacity: alpha as f32, ..Default::default() };
        self.pm.draw_pixmap(0, 0, layer.as_ref(), &paint, Transform::identity(), None);
        self.restore();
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
        self.path.clear();
        self.has_point = false;
    }
    fn move_to(&mut self, x: f64, y: f64) {
        self.push(Seg::Move(x, y));
        self.has_point = true;
    }
    fn line_to(&mut self, x: f64, y: f64) {
        if !self.has_point {
            return self.move_to(x, y);
        }
        self.push(Seg::Line(x, y));
    }
    fn quadratic_curve_to(&mut self, cpx: f64, cpy: f64, x: f64, y: f64) {
        self.ensure_point(cpx, cpy);
        self.push(Seg::Quad(cpx, cpy, x, y));
    }
    fn bezier_curve_to(&mut self, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64) {
        self.ensure_point(c1x, c1y);
        self.push(Seg::Cubic(c1x, c1y, c2x, c2y, x, y));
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
        // A unit circle through translate(x, y) rotate(rotation) scale(rx, ry), as WebKit's ellipse does, joined to
        // the path by a line as CoreGraphics' addArc joins it, in cubic pieces of at most a quarter turn.
        let m = mul(&self.s().m, &[c * rx, s * rx, -s * ry, c * ry, x, y]);
        let sweep = end - start;
        let n = (sweep.abs() / FRAC_PI_2).ceil() as usize;
        let step = sweep / n.max(1) as f64;
        let k = 4.0 / 3.0 * (step / 4.0).tan();
        let (s0, c0) = start.sin_cos();
        self.path.push(mapped(&m, if self.has_point { Seg::Line(c0, s0) } else { Seg::Move(c0, s0) }));
        for i in 0..n {
            let (s0, c0) = (start + step * i as f64).sin_cos();
            let (s1, c1) = (start + step * (i + 1) as f64).sin_cos();
            self.path.push(mapped(&m, Seg::Cubic(c0 - k * s0, s0 + k * c0, c1 + k * s1, s1 - k * c1, c1, s1)));
        }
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
            self.path.push(Seg::Close);
        }
    }
    fn fill(&mut self) {
        let p = self.path.clone();
        self.draw(&p, Paint::Fill(false), self.s().m);
    }
    fn fill_with(&mut self, rule: &str) {
        let p = self.path.clone();
        self.draw(&p, Paint::Fill(rule == "evenodd"), self.s().m);
    }
    fn stroke(&mut self) {
        let p = self.path.clone();
        self.draw(&p, Paint::Stroke, self.s().m);
    }
    fn clip(&mut self) {
        let (w, h) = (self.pm.width(), self.pm.height());
        let path = build(&self.path);
        let s = self.st.last_mut().unwrap();
        let mut mask = s.clip.take().unwrap_or_else(|| {
            let mut m = Mask::new(w, h).unwrap();
            m.data_mut().fill(255);
            m
        });
        match path {
            Some(p) => mask.intersect_path(&p, FillRule::Winding, true, Transform::identity()),
            None => mask.clear(),
        }
        s.clip = Some(mask);
    }
    fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let p = self.rect_path(x, y, w, h);
        self.draw(&p, Paint::Fill(false), self.s().m);
    }
    fn stroke_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let p = self.rect_path(x, y, w, h);
        self.draw(&p, Paint::Stroke, self.s().m);
    }
    fn clear_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let Some(p) = build(&self.rect_path(x, y, w, h)) else { return };
        let paint = sk::Paint { blend_mode: BlendMode::Clear, ..Default::default() };
        self.pm.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), self.st.last().unwrap().clip.as_ref());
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
            "round" => LineCap::Round,
            "square" => LineCap::Square,
            _ => LineCap::Butt,
        };
    }
    fn set_line_join(&mut self, join: &str) {
        self.s_mut().join = match join {
            "round" => LineJoin::Round,
            "bevel" => LineJoin::Bevel,
            _ => LineJoin::Miter,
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
    }

    #[test]
    fn three_boxes_blur_like_the_gaussian() {
        // The boxes' variances add up to sigma squared, within a box's rounding.
        for sigma in [1.0, 3.84, 10.0] {
            let var: f64 = boxes(sigma).iter().map(|&r| ((2 * r + 1).pow(2) - 1) as f64 / 12.0).sum();
            assert!((var.sqrt() - sigma).abs() < 0.35, "sigma {sigma}: {}", var.sqrt());
        }
        // A blurred dot keeps its mass and spreads both ways.
        let mut a = vec![0.0; 21 * 21];
        a[10 * 21 + 10] = 1.0;
        blur(&mut a, 21, 21, 2.0);
        assert!((a.iter().sum::<f32>() - 1.0).abs() < 1e-4);
        assert!(a[10 * 21 + 7] > 0.01 && (a[10 * 21 + 7] - a[7 * 21 + 10]).abs() < 1e-6);
    }

    #[test]
    fn a_shadow_falls_by_its_offset_and_the_clip_holds() {
        let fonts = Fonts::new();
        let mut r = Raster::new(8, 8, &fonts);
        r.set_shadow_color("#0000ff");
        r.set_shadow_offset_x(4.0);
        r.set_shadow_offset_y(4.0);
        r.scale(2.0, 2.0);
        r.fill_rect(0.0, 0.0, 1.0, 1.0);
        let px = r.rgba();
        let at = |x: usize, y: usize| &px[(y * 8 + x) * 4..(y * 8 + x) * 4 + 4];
        assert_eq!(at(0, 0), &[0, 0, 0, 255]);
        assert_eq!(at(5, 5), &[0, 0, 255, 255], "the offset ignores the scale");
        assert_eq!(at(7, 7), &[0, 0, 0, 0]);
        r.begin_path();
        r.rect(0.0, 0.0, 1.0, 1.0);
        r.clip();
        r.clear_rect(0.0, 0.0, 4.0, 4.0);
        assert_eq!(&r.rgba()[..4], &[0, 0, 0, 0], "cleared inside the clip");
        assert_eq!(&r.rgba()[(5 * 8 + 5) * 4..(5 * 8 + 5) * 4 + 4], &[0, 0, 255, 255], "kept outside it");
    }
}
