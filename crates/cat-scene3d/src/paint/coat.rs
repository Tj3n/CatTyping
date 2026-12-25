//! paintCoat and paintBlob (catModel3d.js): the body, head and tail textures a coat paints, call for call.
use super::{limbs, markings, Coat};
use cat_canvas::{Canvas2d, Style};

/// The side of each square coat texture, in pixels.
pub const COAT_TEXTURE_SIZE: f64 = 256.0;
/// heightT of the strap on the body (bodyY / BODY_HEIGHT).
pub const COLLAR_BAND_T: f64 = 0.72;
pub(super) const S: f64 = COAT_TEXTURE_SIZE;

/// The JS's truthiness of an optional colour: undefined and "" are both unset.
pub(super) fn set(c: &Option<String>) -> Option<&str> {
    c.as_deref().filter(|c| !c.is_empty())
}

/// Whether `layer` is one of the coat's pattern words.
pub(super) fn has(coat: &Coat, layer: &str) -> bool {
    coat.pattern.split(' ').any(|w| w == layer)
}

/// Draws one layer on the body and the head, at `opacity` as a whole when it is below 1.
fn layer<'a>(body: &'a mut dyn Canvas2d, head: &'a mut dyn Canvas2d, opacity: Option<f64>, draw: impl FnOnce(&mut dyn Canvas2d, &mut dyn Canvas2d)) {
    let opacity = opacity.filter(|o| *o < 1.0);
    if let Some(o) = opacity {
        body.begin_layer(o);
        head.begin_layer(o);
    }
    draw(body, head);
    if opacity.is_some() {
        body.end_layer();
        head.end_layer();
    }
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
pub(super) fn paint_stripe(ctx: &mut dyn Canvas2d, stripe: &str, from_u: f64, from_v: f64, to_u: f64, to_v: f64, half_width: f64) {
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
pub(super) fn rgb_bytes(hex: &str) -> String {
    let byte = |i: usize| (u8::from_str_radix(&hex[1 + 2 * i..3 + 2 * i], 16).unwrap() as f64 / 255.0 * 255.0).round();
    format!("{},{},{}", byte(0), byte(1), byte(2))
}

/// A soft round patch over the face, wrapped round the seam: the points mask, and the muzzle in the patches' colour.
pub(super) fn paint_face_patch(head: &mut dyn Canvas2d, color: &str) {
    let rgb = rgb_bytes(color);
    let rgba = |a: &str| format!("rgba({rgb},{a})");
    for wrap in [-1.0, 0.0, 1.0] {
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

fn paint_tabby(body: &mut dyn Canvas2d, head: &mut dyn Canvas2d, stripe: &str) {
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

fn paint_calico(body: &mut dyn Canvas2d, head: &mut dyn Canvas2d, coat: &Coat) {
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

/// The points mask. A bicolor mask (the app's ragdoll) caps the whole upper head, as in 2D; the bicolor blaze then
/// carves its white V.
fn paint_points(head: &mut dyn Canvas2d, mask: &str, bicolor: bool) {
    if !bicolor {
        return paint_face_patch(head, mask);
    }
    let rgb = rgb_bytes(mask);
    head.set_fill_style(Style::Linear {
        from: [0.0, (1.0 - 0.48) * S],
        to: [0.0, (1.0 - 0.36) * S],
        stops: vec![(0.0, format!("rgba({rgb},1)")), (1.0, format!("rgba({rgb},0)"))],
    });
    head.fill_rect(0.0, 0.0, S, (1.0 - 0.36) * S);
}

/// The bicolor bib and blaze.
fn paint_bicolor<'a>(body: &'a mut dyn Canvas2d, head: &'a mut dyn Canvas2d, coat: &Coat) {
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
    for ctx in [body, head] {
        ctx.restore();
    }
}

/// paintCoat: fur, then each layer of `coat.pattern` (K71's light chest, the marking, the points mask, the bicolor
/// bib and blaze and the other patches), then the collar band (`collar_band` is (color, edge), set while the collar
/// is on). The tail canvas is painted only when something shows on it; returns whether it was (the model then maps
/// it on the tail, else the tail is a flat `coat.tail || coat.fur`).
pub fn paint_coat<'a>(
    body: &'a mut dyn Canvas2d,
    head: &'a mut dyn Canvas2d,
    tail: &mut dyn Canvas2d,
    coat: &Coat,
    collar_band: Option<(&str, &str)>,
) -> bool {
    for ctx in [&mut *body, &mut *head] {
        ctx.set_fill_style(Style::color(&coat.fur));
        ctx.fill_rect(0.0, 0.0, S, S);
    }
    if has(coat, "light") {
        layer(body, head, coat.patches_opacity, |body, _| markings::paint_light(body, &coat.patch));
    }
    layer(body, head, coat.marking_opacity, |body, head| {
        if has(coat, "tabby") {
            paint_tabby(body, head, &coat.stripe);
        }
        if has(coat, "calico") {
            paint_calico(body, head, coat);
        }
        markings::paint_marking(body, head, coat);
    });
    let bicolor = has(coat, "bicolor");
    // A points coat always has its mask colour (buildCustomCoat adds "points" only with one).
    if let (true, Some(mask)) = (has(coat, "points"), set(&coat.mask)) {
        layer(body, head, coat.points_opacity, |_, head| paint_points(head, mask, bicolor));
    }
    layer(body, head, coat.patches_opacity, |body, head| {
        if bicolor {
            paint_bicolor(body, head, coat);
        }
        markings::paint_patches(body, head, coat);
    });
    if let Some((color, edge)) = collar_band {
        let band_y = (1.0 - COLLAR_BAND_T) * S;
        body.set_fill_style(Style::color("rgba(0,0,0,0.26)"));
        body.fill_rect(0.0, band_y - 3.0, S, 7.5);
        body.set_fill_style(Style::color(edge));
        body.fill_rect(0.0, band_y - 3.5, S, 7.0);
        body.set_fill_style(Style::color(color));
        body.fill_rect(0.0, band_y - 2.3, S, 4.6);
    }
    limbs::paint_tail(tail, coat)
}
