//! The Canvas 2D contract shared by coat painting, the 2D cat (P3) and tests. `Canvas2d` mirrors
//! CanvasRenderingContext2D call for call, property sets included, so a painter ported line for line from the JS
//! records the same op list as the JS does (scripts/parity/canvas). `Recorder` records; `cat-render::raster` draws.
use serde_json::{json, Value};

/// A fill or stroke style as the JS assigns it: a CSS colour string, or a gradient with its colour stops.
#[derive(Clone, Debug, PartialEq)]
pub enum Style {
    Color(String),
    /// createLinearGradient(x0, y0, x1, y1).
    Linear { from: [f64; 2], to: [f64; 2], stops: Vec<(f64, String)> },
    /// createRadialGradient(x0, y0, r0, x1, y1, r1).
    Radial { from: [f64; 3], to: [f64; 3], stops: Vec<(f64, String)> },
}

impl Style {
    pub fn color(c: impl Into<String>) -> Style {
        Style::Color(c.into())
    }

    /// The op-list form: the string, or { type, args, stops } as scripts/parity/canvas records a gradient.
    pub fn to_json(&self) -> Value {
        let stops = |s: &[(f64, String)]| s.iter().map(|(o, c)| json!([o, c])).collect::<Vec<_>>();
        match self {
            Style::Color(c) => json!(c),
            Style::Linear { from, to, stops: s } => json!({ "type": "linear", "args": [from[0], from[1], to[0], to[1]], "stops": stops(s) }),
            Style::Radial { from, to, stops: s } => {
                json!({ "type": "radial", "args": [from[0], from[1], from[2], to[0], to[1], to[2]], "stops": stops(s) })
            }
        }
    }

    pub fn from_json(v: &Value) -> Style {
        if let Some(c) = v.as_str() {
            return Style::Color(c.to_string());
        }
        let a: Vec<f64> = v["args"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        let stops = v["stops"].as_array().unwrap().iter().map(|s| (s[0].as_f64().unwrap(), s[1].as_str().unwrap().to_string())).collect();
        match v["type"].as_str().unwrap() {
            "linear" => Style::Linear { from: [a[0], a[1]], to: [a[2], a[3]], stops },
            _ => Style::Radial { from: [a[0], a[1], a[2]], to: [a[3], a[4], a[5]], stops },
        }
    }
}

/// Text width for a CSS font string (ctx.font), as measureText(text).width.
pub trait TextMeasure {
    fn measure_text(&self, font: &str, text: &str) -> f64;
}

/// CanvasRenderingContext2D, the subset the painters use. Names are the JS's in snake case; `fill_with` and
/// `clip_with` are fill(rule) and clip(rule); arc and ellipse take the JS's optional anticlockwise flag.
pub trait Canvas2d {
    fn save(&mut self);
    fn restore(&mut self);
    /// beginLayer with a globalAlpha filter: all that follows, up to end_layer, goes on as one picture at `alpha`,
    /// so strokes that overlap don't add up. The state set inside ends with it.
    fn begin_layer(&mut self, alpha: f64);
    fn end_layer(&mut self);
    fn translate(&mut self, x: f64, y: f64);
    fn rotate(&mut self, angle: f64);
    fn scale(&mut self, x: f64, y: f64);
    fn set_transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64);
    fn begin_path(&mut self);
    fn move_to(&mut self, x: f64, y: f64);
    fn line_to(&mut self, x: f64, y: f64);
    fn quadratic_curve_to(&mut self, cpx: f64, cpy: f64, x: f64, y: f64);
    fn bezier_curve_to(&mut self, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64);
    fn arc(&mut self, x: f64, y: f64, r: f64, start: f64, end: f64, ccw: bool);
    #[allow(clippy::too_many_arguments)]
    fn ellipse(&mut self, x: f64, y: f64, rx: f64, ry: f64, rotation: f64, start: f64, end: f64, ccw: bool);
    fn rect(&mut self, x: f64, y: f64, w: f64, h: f64);
    fn close_path(&mut self);
    fn fill(&mut self);
    fn fill_with(&mut self, rule: &str);
    fn stroke(&mut self);
    fn clip(&mut self);
    fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64);
    fn stroke_rect(&mut self, x: f64, y: f64, w: f64, h: f64);
    fn clear_rect(&mut self, x: f64, y: f64, w: f64, h: f64);
    fn set_fill_style(&mut self, s: Style);
    fn set_stroke_style(&mut self, s: Style);
    fn set_line_width(&mut self, w: f64);
    fn set_line_cap(&mut self, cap: &str);
    fn set_line_join(&mut self, join: &str);
    fn set_global_alpha(&mut self, a: f64);
    fn set_shadow_color(&mut self, c: &str);
    fn set_shadow_blur(&mut self, b: f64);
    fn set_shadow_offset_x(&mut self, x: f64);
    fn set_shadow_offset_y(&mut self, y: f64);
    fn set_font(&mut self, font: &str);
    fn set_text_align(&mut self, align: &str);
    fn set_text_baseline(&mut self, baseline: &str);
    fn measure_text(&mut self, text: &str) -> f64;
    fn fill_text(&mut self, text: &str, x: f64, y: f64, max_width: Option<f64>);
    fn stroke_text(&mut self, text: &str, x: f64, y: f64, max_width: Option<f64>);
}

/// One recorded call: [name, args...] with the JS's camelCase name; property sets are ["fillStyle", value].
pub type Op = Value;

/// Records every call as an `Op`. measure_text asks the `TextMeasure` for the current font (0 without one) and
/// records ["measureText", text, width].
pub struct Recorder<'a> {
    pub ops: Vec<Op>,
    measure: Option<&'a dyn TextMeasure>,
    /// ctx.font, with save/restore.
    font: Vec<String>,
}

impl<'a> Recorder<'a> {
    pub fn new(measure: Option<&'a dyn TextMeasure>) -> Recorder<'a> {
        Recorder { ops: Vec::new(), measure, font: vec!["10px sans-serif".into()] }
    }

    fn op(&mut self, name: &str, args: &[Value]) {
        let mut v = vec![json!(name)];
        v.extend_from_slice(args);
        self.ops.push(Value::Array(v));
    }
}

/// Replays an op list on a canvas (the raster, or another recorder).
pub fn replay(ops: &[Op], c: &mut dyn Canvas2d) {
    for op in ops {
        let a = op.as_array().unwrap();
        let f = |i: usize| a[i].as_f64().unwrap();
        let s = |i: usize| a[i].as_str().unwrap();
        let flag = |i: usize| a.get(i).and_then(Value::as_bool).unwrap_or(false);
        let max_w = |i: usize| a.get(i).and_then(Value::as_f64);
        match s(0) {
            "save" => c.save(),
            "restore" => c.restore(),
            "beginLayer" => c.begin_layer(f(1)),
            "endLayer" => c.end_layer(),
            "translate" => c.translate(f(1), f(2)),
            "rotate" => c.rotate(f(1)),
            "scale" => c.scale(f(1), f(2)),
            "setTransform" => c.set_transform(f(1), f(2), f(3), f(4), f(5), f(6)),
            "beginPath" => c.begin_path(),
            "moveTo" => c.move_to(f(1), f(2)),
            "lineTo" => c.line_to(f(1), f(2)),
            "quadraticCurveTo" => c.quadratic_curve_to(f(1), f(2), f(3), f(4)),
            "bezierCurveTo" => c.bezier_curve_to(f(1), f(2), f(3), f(4), f(5), f(6)),
            "arc" => c.arc(f(1), f(2), f(3), f(4), f(5), flag(6)),
            "ellipse" => c.ellipse(f(1), f(2), f(3), f(4), f(5), f(6), f(7), flag(8)),
            "rect" => c.rect(f(1), f(2), f(3), f(4)),
            "closePath" => c.close_path(),
            "fill" if a.len() > 1 => c.fill_with(s(1)),
            "fill" => c.fill(),
            "stroke" => c.stroke(),
            "clip" => c.clip(),
            "fillRect" => c.fill_rect(f(1), f(2), f(3), f(4)),
            "strokeRect" => c.stroke_rect(f(1), f(2), f(3), f(4)),
            "clearRect" => c.clear_rect(f(1), f(2), f(3), f(4)),
            "fillStyle" => c.set_fill_style(Style::from_json(&a[1])),
            "strokeStyle" => c.set_stroke_style(Style::from_json(&a[1])),
            "lineWidth" => c.set_line_width(f(1)),
            "lineCap" => c.set_line_cap(s(1)),
            "lineJoin" => c.set_line_join(s(1)),
            "globalAlpha" => c.set_global_alpha(f(1)),
            "shadowColor" => c.set_shadow_color(s(1)),
            "shadowBlur" => c.set_shadow_blur(f(1)),
            "shadowOffsetX" => c.set_shadow_offset_x(f(1)),
            "shadowOffsetY" => c.set_shadow_offset_y(f(1)),
            "font" => c.set_font(s(1)),
            "textAlign" => c.set_text_align(s(1)),
            "textBaseline" => c.set_text_baseline(s(1)),
            "measureText" => {
                c.measure_text(s(1));
            }
            "fillText" => c.fill_text(s(1), f(2), f(3), max_w(4)),
            "strokeText" => c.stroke_text(s(1), f(2), f(3), max_w(4)),
            other => panic!("canvas replay: no op {other}"),
        }
    }
}

impl Canvas2d for Recorder<'_> {
    fn save(&mut self) {
        let f = self.font.last().unwrap().clone();
        self.font.push(f);
        self.op("save", &[]);
    }
    fn restore(&mut self) {
        if self.font.len() > 1 {
            self.font.pop();
        }
        self.op("restore", &[]);
    }
    fn begin_layer(&mut self, alpha: f64) {
        let f = self.font.last().unwrap().clone();
        self.font.push(f);
        self.op("beginLayer", &[json!(alpha)]);
    }
    fn end_layer(&mut self) {
        self.font.pop();
        self.op("endLayer", &[]);
    }
    fn translate(&mut self, x: f64, y: f64) {
        self.op("translate", &[json!(x), json!(y)]);
    }
    fn rotate(&mut self, angle: f64) {
        self.op("rotate", &[json!(angle)]);
    }
    fn scale(&mut self, x: f64, y: f64) {
        self.op("scale", &[json!(x), json!(y)]);
    }
    fn set_transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        self.op("setTransform", &[json!(a), json!(b), json!(c), json!(d), json!(e), json!(f)]);
    }
    fn begin_path(&mut self) {
        self.op("beginPath", &[]);
    }
    fn move_to(&mut self, x: f64, y: f64) {
        self.op("moveTo", &[json!(x), json!(y)]);
    }
    fn line_to(&mut self, x: f64, y: f64) {
        self.op("lineTo", &[json!(x), json!(y)]);
    }
    fn quadratic_curve_to(&mut self, cpx: f64, cpy: f64, x: f64, y: f64) {
        self.op("quadraticCurveTo", &[json!(cpx), json!(cpy), json!(x), json!(y)]);
    }
    fn bezier_curve_to(&mut self, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64) {
        self.op("bezierCurveTo", &[json!(c1x), json!(c1y), json!(c2x), json!(c2y), json!(x), json!(y)]);
    }
    fn arc(&mut self, x: f64, y: f64, r: f64, start: f64, end: f64, ccw: bool) {
        let mut a = vec![json!(x), json!(y), json!(r), json!(start), json!(end)];
        if ccw {
            a.push(json!(true));
        }
        self.op("arc", &a);
    }
    fn ellipse(&mut self, x: f64, y: f64, rx: f64, ry: f64, rotation: f64, start: f64, end: f64, ccw: bool) {
        let mut a = vec![json!(x), json!(y), json!(rx), json!(ry), json!(rotation), json!(start), json!(end)];
        if ccw {
            a.push(json!(true));
        }
        self.op("ellipse", &a);
    }
    fn rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.op("rect", &[json!(x), json!(y), json!(w), json!(h)]);
    }
    fn close_path(&mut self) {
        self.op("closePath", &[]);
    }
    fn fill(&mut self) {
        self.op("fill", &[]);
    }
    fn fill_with(&mut self, rule: &str) {
        self.op("fill", &[json!(rule)]);
    }
    fn stroke(&mut self) {
        self.op("stroke", &[]);
    }
    fn clip(&mut self) {
        self.op("clip", &[]);
    }
    fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.op("fillRect", &[json!(x), json!(y), json!(w), json!(h)]);
    }
    fn stroke_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.op("strokeRect", &[json!(x), json!(y), json!(w), json!(h)]);
    }
    fn clear_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.op("clearRect", &[json!(x), json!(y), json!(w), json!(h)]);
    }
    fn set_fill_style(&mut self, s: Style) {
        self.op("fillStyle", &[s.to_json()]);
    }
    fn set_stroke_style(&mut self, s: Style) {
        self.op("strokeStyle", &[s.to_json()]);
    }
    fn set_line_width(&mut self, w: f64) {
        self.op("lineWidth", &[json!(w)]);
    }
    fn set_line_cap(&mut self, cap: &str) {
        self.op("lineCap", &[json!(cap)]);
    }
    fn set_line_join(&mut self, join: &str) {
        self.op("lineJoin", &[json!(join)]);
    }
    fn set_global_alpha(&mut self, a: f64) {
        self.op("globalAlpha", &[json!(a)]);
    }
    fn set_shadow_color(&mut self, c: &str) {
        self.op("shadowColor", &[json!(c)]);
    }
    fn set_shadow_blur(&mut self, b: f64) {
        self.op("shadowBlur", &[json!(b)]);
    }
    fn set_shadow_offset_x(&mut self, x: f64) {
        self.op("shadowOffsetX", &[json!(x)]);
    }
    fn set_shadow_offset_y(&mut self, y: f64) {
        self.op("shadowOffsetY", &[json!(y)]);
    }
    fn set_font(&mut self, font: &str) {
        *self.font.last_mut().unwrap() = font.to_string();
        self.op("font", &[json!(font)]);
    }
    fn set_text_align(&mut self, align: &str) {
        self.op("textAlign", &[json!(align)]);
    }
    fn set_text_baseline(&mut self, baseline: &str) {
        self.op("textBaseline", &[json!(baseline)]);
    }
    fn measure_text(&mut self, text: &str) -> f64 {
        let w = self.measure.map_or(0.0, |m| m.measure_text(self.font.last().unwrap(), text));
        self.op("measureText", &[json!(text), json!(w)]);
        w
    }
    fn fill_text(&mut self, text: &str, x: f64, y: f64, max_width: Option<f64>) {
        let mut a = vec![json!(text), json!(x), json!(y)];
        a.extend(max_width.map(|w| json!(w)));
        self.op("fillText", &a);
    }
    fn stroke_text(&mut self, text: &str, x: f64, y: f64, max_width: Option<f64>) {
        let mut a = vec![json!(text), json!(x), json!(y)];
        a.extend(max_width.map(|w| json!(w)));
        self.op("strokeText", &a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixed;
    impl TextMeasure for Fixed {
        fn measure_text(&self, font: &str, text: &str) -> f64 {
            if font.starts_with("700 ") { 10.0 * text.len() as f64 } else { 1.0 }
        }
    }

    #[test]
    fn records_js_names_and_replays_to_the_same_list() {
        let mut r = Recorder::new(Some(&Fixed));
        r.save();
        r.set_font("700 40px ui-rounded");
        r.set_fill_style(Style::Linear { from: [0.0, 1.0], to: [0.0, 2.0], stops: vec![(0.0, "red".into()), (1.0, "blue".into())] });
        r.arc(1.0, 2.0, 3.0, 0.0, 7.0, false);
        assert_eq!(r.measure_text("ab"), 20.0);
        r.fill_text("ab", 5.0, 6.0, Some(7.0));
        r.restore();
        assert_eq!(r.measure_text("ab"), 1.0, "restore brings the font back");
        assert_eq!(r.ops[3], json!(["arc", 1.0, 2.0, 3.0, 0.0, 7.0]));
        assert_eq!(r.ops[2][1]["type"], "linear");
        let mut again = Recorder::new(Some(&Fixed));
        replay(&r.ops, &mut again);
        assert_eq!(again.ops, r.ops);
    }
}
