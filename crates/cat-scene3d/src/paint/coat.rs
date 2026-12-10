//! paintCoat and paintBlob (catModel3d.js): the body, head and tail textures a coat paints, call for call.
use super::Coat;
use cat_canvas::{Canvas2d, Style};

/// The side of each square coat texture, in pixels.
pub const COAT_TEXTURE_SIZE: f64 = 256.0;
/// heightT of the strap on the body (bodyY / BODY_HEIGHT).
pub const COLLAR_BAND_T: f64 = 0.72;
const S: f64 = COAT_TEXTURE_SIZE;

/// The JS's truthiness of an optional colour: undefined and "" are both unset.
fn set(c: &Option<String>) -> Option<&str> {
    c.as_deref().filter(|c| !c.is_empty())
}

/// An ellipse of `color` at (u, v), drawn three times a texture apart so it wraps round the seam.
#[allow(clippy::too_many_arguments)]
fn paint_blob(ctx: &mut dyn Canvas2d, center_u: f64, center_v: f64, radius_u: f64, radius_v: f64, color: &str, rotation: f64) {
    ctx.set_fill_style(Style::color(color));
    for wrap in [-1.0, 0.0, 1.0] {
        ctx.begin_path();
        ctx.ellipse((center_u + wrap) * S, (1.0 - center_v) * S, radius_u * S, radius_v * S, rotation, 0.0, 7.0, false);
        ctx.fill();
    }
}

/// A tabby stripe from (from_u, from_v) to (to_u, to_v): a lens of two quadratic curves bulging `half_width` either
/// side, wrapped round the seam like a blob.
#[allow(clippy::too_many_arguments)]
fn paint_stripe(ctx: &mut dyn Canvas2d, stripe: &str, from_u: f64, from_v: f64, to_u: f64, to_v: f64, half_width: f64) {
    ctx.set_fill_style(Style::color(stripe));
    for wrap in [-1.0, 0.0, 1.0] {
        let start_x = (from_u + wrap) * S;
        let start_y = (1.0 - from_v) * S;
        let end_x = (to_u + wrap) * S;
        let end_y = (1.0 - to_v) * S;
        let mid_x = (start_x + end_x) / 2.0;
        let mid_y = (start_y + end_y) / 2.0;
        let stroke_length = (end_x - start_x).hypot(end_y - start_y);
        let bulge_x = -(end_y - start_y) / stroke_length * half_width * S;
        let bulge_y = (end_x - start_x) / stroke_length * half_width * S;
        ctx.begin_path();
        ctx.move_to(start_x, start_y);
        ctx.quadratic_curve_to(mid_x + bulge_x, mid_y + bulge_y, end_x, end_y);
        ctx.quadratic_curve_to(mid_x - bulge_x * 0.9, mid_y - bulge_y * 0.9, start_x, start_y);
        ctx.fill();
    }
}

/// `new THREE.Color(hex)` read back as "r,g,b" bytes. three r124 parses "#rrggbb" as byte / 255 with no colour
/// management, so this gives the hex bytes back; the arithmetic is kept so the rounding is the JS's.
fn rgb_bytes(hex: &str) -> String {
    let byte = |i: usize| (u8::from_str_radix(&hex[1 + 2 * i..3 + 2 * i], 16).unwrap() as f64 / 255.0 * 255.0).round();
    format!("{},{},{}", byte(0), byte(1), byte(2))
}

/// paintCoat: fur, then each layer of `coat.pattern` (tabby stripes, calico blobs, the points mask, the bicolor
/// bib and blaze), then the collar band (`collar_band` is (color, edge), set while the collar is on). The tail
/// canvas is painted only for a ringed coat; returns whether it was (the model then maps it on the tail, else the
/// tail is a flat `coat.tail || coat.fur`).
pub fn paint_coat<'a>(
    body: &'a mut dyn Canvas2d,
    head: &'a mut dyn Canvas2d,
    tail: &mut dyn Canvas2d,
    coat: &Coat,
    collar_band: Option<(&str, &str)>,
) -> bool {
    let pattern = coat.pattern.as_str();
    for layer in [&mut *body, &mut *head] {
        layer.set_fill_style(Style::color(&coat.fur));
        layer.fill_rect(0.0, 0.0, S, S);
    }
    if pattern.contains("tabby") {
        let stripe = coat.stripe.as_str();
        let rib_stripes = [[0.2, 0.17, 0.05], [0.285, 0.1, 0.03], [0.37, 0.19, 0.06], [0.455, 0.12, 0.035], [0.54, 0.16, 0.05], [0.62, 0.09, 0.03]];
        for [rib_v, rib_reach_u, rib_drop_v] in rib_stripes {
            paint_stripe(body, stripe, 0.86, rib_v + 0.02, 0.86 + rib_reach_u + 0.12, rib_v - rib_drop_v, 0.02);
            paint_stripe(body, stripe, 0.64, rib_v + 0.02, 0.64 - rib_reach_u - 0.12, rib_v - rib_drop_v, 0.02);
        }
        paint_stripe(body, stripe, 0.75, 0.12, 0.75, 0.7, 0.02);
        paint_stripe(head, stripe, 0.75, 0.35, 0.75, 0.85, 0.022);
        paint_stripe(head, stripe, 0.68, 0.45, 0.62, 0.72, 0.016);
        paint_stripe(head, stripe, 0.82, 0.45, 0.88, 0.72, 0.016);
    }
    if pattern.contains("calico") {
        // Every calico coat has both patch colours (buildCustomCoat defaults them).
        let a = coat.patch_a.as_deref().unwrap_or_default();
        let b = coat.patch_b.as_deref().unwrap_or_default();
        paint_blob(body, 0.04, 0.42, 0.15, 0.2, a, 0.0);
        paint_blob(body, 0.56, 0.22, 0.13, 0.13, b, 0.0);
        paint_blob(body, 0.78, 0.5, 0.16, 0.22, b, 0.0);
        paint_blob(body, 0.5, 0.56, 0.1, 0.12, a, 0.0);
        paint_blob(head, 0.11, 0.7, 0.13, 0.24, a, 0.3);
        paint_blob(head, 0.42, 0.72, 0.11, 0.22, b, -0.3);
        paint_blob(head, 0.75, 0.5, 0.2, 0.3, b, 0.0);
    }
    let bicolor = pattern.contains("bicolor");
    if pattern.contains("points") {
        // A points coat always has its mask colour (buildCustomCoat adds "points" only with one).
        let mask_rgb = rgb_bytes(coat.mask.as_deref().unwrap());
        let rgba = |a: &str| format!("rgba({mask_rgb},{a})");
        // A bicolor mask (the app's ragdoll) caps the whole upper head, as in 2D; the bicolor blaze then carves its white V.
        if bicolor {
            head.set_fill_style(Style::Linear {
                from: [0.0, (1.0 - 0.48) * S],
                to: [0.0, (1.0 - 0.36) * S],
                stops: vec![(0.0, rgba("1")), (1.0, rgba("0"))],
            });
            head.fill_rect(0.0, 0.0, S, (1.0 - 0.36) * S);
        }
        let wraps: &[f64] = if bicolor { &[] } else { &[-1.0, 0.0, 1.0] };
        for &wrap in wraps {
            head.save();
            head.translate((0.25 + wrap) * S, S * 0.5349999999999999);
            head.scale(S * 0.18, S * 0.24);
            head.set_fill_style(Style::Radial {
                from: [0.0, 0.0, 0.0],
                to: [0.0, 0.0, 1.0],
                stops: vec![(0.0, rgba("1")), (0.62, rgba("1")), (1.0, rgba("0"))],
            });
            head.begin_path();
            head.arc(0.0, 0.0, 1.0, 0.0, 7.0, false);
            head.fill();
            head.restore();
        }
    }
    if bicolor {
        // The JS also builds a seeded random, an ellipse point and a bezier point helper here that nothing calls;
        // they draw nothing, so they are left out.
        let px = |u: f64| u * S;
        let py = |v: f64| (1.0 - v) * S;
        let blaze_width = coat.blaze.unwrap_or(1.0);
        let edge = |pts: [[f64; 2]; 4]| pts.map(|[u, v]| [0.25 + (u - 0.25) * blaze_width, v]);
        let left = edge([[0.25, 0.715], [0.17, 0.715], [0.09, 0.5], [0.04, 0.02]]);
        let right = edge([[0.25, 0.715], [0.33, 0.715], [0.41, 0.5], [0.46, 0.02]]);
        for ctx in [&mut *body, &mut *head] {
            ctx.save();
            ctx.set_shadow_color(&coat.patch);
            ctx.set_shadow_blur(S * 0.03);
            ctx.set_fill_style(Style::color(&coat.patch));
        }
        body.begin_path();
        body.ellipse(px(0.25), py(0.28), S * 0.15, S * 0.38, 0.0, 0.0, 7.0, false);
        body.fill();
        if blaze_width > 0.0 {
            head.begin_path();
            head.move_to(px(left[0][0]), py(left[0][1]));
            head.bezier_curve_to(px(left[1][0]), py(left[1][1]), px(left[2][0]), py(left[2][1]), px(left[3][0]), py(left[3][1]));
            head.line_to(px(right[3][0]), py(right[3][1]));
            head.bezier_curve_to(px(right[2][0]), py(right[2][1]), px(right[1][0]), py(right[1][1]), px(right[0][0]), py(right[0][1]));
            head.fill();
        }
        for ctx in [&mut *body, &mut *head] {
            ctx.restore();
        }
    }
    if let Some((color, edge)) = collar_band {
        let band_y = (1.0 - COLLAR_BAND_T) * S;
        body.set_fill_style(Style::color("rgba(0,0,0,0.26)"));
        body.fill_rect(0.0, band_y - 3.0, S, 7.5);
        body.set_fill_style(Style::color(edge));
        body.fill_rect(0.0, band_y - 3.5, S, 7.0);
        body.set_fill_style(Style::color(color));
        body.fill_rect(0.0, band_y - 2.3, S, 4.6);
    }
    let Some(ring) = set(&coat.ring) else { return false };
    // K42: rings where the 2D tail has them (v is the tail curve's t): four wide bands, or thin lines.
    tail.set_fill_style(Style::color(set(&coat.tail).unwrap_or(&coat.fur)));
    tail.fill_rect(0.0, 0.0, S, S);
    tail.set_fill_style(Style::color(ring));
    let rings: [[f64; 2]; 4] = if coat.ring_wide {
        [0.18, 0.4, 0.62, 0.84].map(|from| [from, from + 0.1])
    } else {
        [0.24, 0.44, 0.64, 0.82].map(|at| [at - 0.015, at + 0.015])
    };
    for [from, to] in rings {
        tail.fill_rect(0.0, (1.0 - to) * S, S, (to - from) * S);
    }
    true
}
