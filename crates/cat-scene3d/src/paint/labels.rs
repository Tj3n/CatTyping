//! The keycap letters (catModel3d.js, the key loop): one canvas per key, key_label_width(key width) x 96, the label
//! centred, its bold font shrunk until it fits.
use cat_canvas::{Canvas2d, Style};

/// The label canvas's height, in pixels.
pub const KEY_LABEL_HEIGHT: f64 = 96.0;

/// The label canvas's width for a key `key_width` units wide: Math.round(Math.max(1, keyWidth) * 96).
pub fn key_label_width(key_width: f64) -> f64 {
    (key_width.max(1.0) * 96.0).round()
}

pub fn paint_key_label(ctx: &mut dyn Canvas2d, label: &str, key_width: f64) {
    let width = key_label_width(key_width);
    ctx.set_fill_style(Style::color("#4a473e"));
    ctx.set_text_align("center");
    ctx.set_text_baseline("middle");
    // The JS's length counts UTF-16 units.
    let len = label.encode_utf16().count();
    let mut font_size = if len <= 1 { 62 } else if len <= 3 { 40 } else { 30 };
    ctx.set_font(&format!("700 {font_size}px ui-rounded, 'SF Pro Rounded', system-ui, sans-serif"));
    while ctx.measure_text(label) > width * 0.86 && font_size > 14 {
        font_size -= 2;
        ctx.set_font(&format!("700 {font_size}px ui-rounded, system-ui, sans-serif"));
    }
    ctx.fill_text(label, width / 2.0, 50.0, None);
}
