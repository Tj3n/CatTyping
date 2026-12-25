//! The dizzy eye's spiral texture (catModel3d.js, K33): an Archimedean spiral on a 128 x 128 canvas, as
//! drawDizzySpiralEye in 2D. The model maps it over each iris and turns it by the texture's rotation.
use cat_canvas::{Canvas2d, Style};
use std::f64::consts::PI;

/// The spiral canvas's side, in pixels.
pub const SPIRAL_SIZE: f64 = 128.0;

pub fn paint_spiral(ctx: &mut dyn Canvas2d) {
    ctx.set_stroke_style(Style::color("#0e0e10"));
    ctx.set_line_width(10.5);
    // `lineCap = lineJoin = "round"` in the JS sets lineJoin first.
    ctx.set_line_join("round");
    ctx.set_line_cap("round");
    ctx.begin_path();
    for i in 0..=120 {
        let t = i as f64 / 120.0;
        let angle = t * 2.25 * PI * 2.0;
        ctx.line_to(64.0 + angle.cos() * t * 55.0, 64.0 + angle.sin() * t * 55.0);
    }
    ctx.stroke();
}
