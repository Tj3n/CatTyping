//! drawGlassPaw (src/cat/glassPaws.ts): the paw pressed on the glass, seen from its sole. The model paints it on a
//! 256 x 256 canvas at the start of a glass run: clear_rect(0, 0, 256, 256), then draw_glass_paw(ctx, 128, 128,
//! 232, paw colour, outline rim colour, GLASS_PAD_COLOR).
use cat_canvas::{Canvas2d, Style};
use std::f64::consts::PI;

/// The toe beans' and palm pad's pink, drawGlassPaw's default `pad`.
pub const GLASS_PAD_COLOR: &str = "#f2b3c4";
const GLASS_INK: &str = "#1d1a1a";

// Silhouette parts in units of `size`: the sole and four toe bumps whose overlaps leave small notches on top.
const SOLE: [f64; 4] = [0.0, 0.08, 0.47, 0.36];
const TOE_BUMPS: [[f64; 3]; 4] = [[-0.34, -0.08, 0.17], [-0.13, -0.24, 0.18], [0.13, -0.24, 0.18], [0.34, -0.08, 0.17]];
// Toe beans: x, y, rx, ry, tilt
const BEANS: [[f64; 5]; 4] = [[-0.32, 0.0, 0.065, 0.085, -0.5], [-0.12, -0.17, 0.07, 0.1, -0.2], [0.12, -0.17, 0.07, 0.1, 0.2], [0.32, 0.0, 0.065, 0.085, 0.5]];

/// A paw about `size` wide centred on (cx, cy): a round sole with notched toes, four inked toe beans and a
/// bell-shaped palm pad. `outline` is the cat's own outline colour, so the paw matches the body.
pub fn draw_glass_paw(ctx: &mut dyn Canvas2d, cx: f64, cy: f64, size: f64, fill: &str, outline: &str, pad: &str) {
    let x = |u: f64| cx + u * size;
    let y = |v: f64| cy + v * size;
    let parts = |ctx: &mut dyn Canvas2d| {
        ctx.begin_path();
        ctx.ellipse(x(SOLE[0]), y(SOLE[1]), SOLE[2] * size, SOLE[3] * size, 0.0, 0.0, PI * 2.0, false);
        for [bx, by, r] in TOE_BUMPS {
            ctx.move_to(x(bx + r), y(by));
            ctx.arc(x(bx), y(by), r * size, 0.0, PI * 2.0, false);
        }
    };
    ctx.save();
    // Stroke the parts, then fill them over it: only the outer half of the stroke stays, tracing the union.
    ctx.set_stroke_style(Style::color(outline));
    ctx.set_line_join("round");
    ctx.set_line_width(size * 0.02);
    parts(ctx);
    ctx.stroke();
    ctx.set_fill_style(Style::color(fill));
    parts(ctx);
    ctx.fill_with("nonzero");
    ctx.set_fill_style(Style::color(pad));
    ctx.set_stroke_style(Style::color(GLASS_INK));
    ctx.set_line_width(size * 0.022);
    for [bx, by, rx, ry, tilt] in BEANS {
        ctx.begin_path();
        ctx.ellipse(x(bx), y(by), rx * size, ry * size, tilt, 0.0, PI * 2.0, false);
        ctx.fill();
        ctx.stroke();
    }
    // Palm pad: a domed top, two soft lobes and a shallow notch underneath
    ctx.begin_path();
    ctx.move_to(x(-0.22), y(0.24));
    ctx.bezier_curve_to(x(-0.24), y(0.1), x(-0.1), y(0.02), x(0.0), y(0.02));
    ctx.bezier_curve_to(x(0.1), y(0.02), x(0.24), y(0.1), x(0.22), y(0.24));
    ctx.bezier_curve_to(x(0.21), y(0.31), x(0.14), y(0.32), x(0.08), y(0.29));
    ctx.bezier_curve_to(x(0.04), y(0.27), x(-0.04), y(0.27), x(-0.08), y(0.29));
    ctx.bezier_curve_to(x(-0.14), y(0.32), x(-0.21), y(0.31), x(-0.22), y(0.24));
    ctx.close_path();
    ctx.fill();
    ctx.stroke();
    ctx.restore();
}
