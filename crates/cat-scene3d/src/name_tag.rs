//! The collar's name tag (src/cat2d/catNameTag2d.ts CatNameTag2D + the drawing in src/cat/catNameTag.ts), on Canvas2d.
//! Ported line for line, arithmetic in the JS's order, so it records the JS's op list.
//! Not ported: the 2D cat's hit test (hitTestLogical, lastCollarRect; the 3D model picks the collar itself) and
//! getConfig.
use cat_canvas::{Canvas2d, Style};
use cat_core::looks::NameTagConfig;
use cat_core::time::Rng;
use std::f64::consts::PI;

/// NameTagMaterialPalette: the colours drawCollarTag uses. The 3D tag texture's fields (label, rimHighlight,
/// borderColor, isDarkFace, spec/rim strengths, grainKind) are not ported: nothing here reads them.
#[derive(Debug, PartialEq)]
pub struct Palette {
    pub base_top: &'static str,
    pub base_mid: &'static str,
    pub base_bottom: &'static str,
    pub rim_color: &'static str,
    pub text_color: &'static str,
    pub text_outline_color: &'static str,
    pub paw_color: &'static str,
    pub ring_color: &'static str,
}

const GOLD: Palette = Palette {
    base_top: "#fae8b2",
    base_mid: "#e4c574",
    base_bottom: "#c6a24b",
    rim_color: "#b38e36",
    text_color: "#120a02",
    text_outline_color: "rgba(255, 248, 224, 0.68)",
    paw_color: "rgba(54, 32, 6, 0.74)",
    ring_color: "#dfb14a",
};
const SILVER: Palette = Palette {
    base_top: "#f8fbff",
    base_mid: "#dce4ef",
    base_bottom: "#bcc6d6",
    rim_color: "#919db0",
    text_color: "#090d14",
    text_outline_color: "rgba(255, 255, 255, 0.84)",
    paw_color: "rgba(24, 34, 50, 0.72)",
    ring_color: "#cfd8e4",
};
const ROSE: Palette = Palette {
    base_top: "#f4d8d2",
    base_mid: "#ddb2a9",
    base_bottom: "#bd8d83",
    rim_color: "#a8776d",
    text_color: "#180907",
    text_outline_color: "rgba(255, 242, 238, 0.68)",
    paw_color: "rgba(66, 30, 24, 0.74)",
    ring_color: "#d9a499",
};
const COBALT: Palette = Palette {
    base_top: "#3e6ee8",
    base_mid: "#2349ba",
    base_bottom: "#15318a",
    rim_color: "#2950bd",
    text_color: "#ffffff",
    text_outline_color: "rgba(8, 20, 64, 0.85)",
    paw_color: "rgba(232, 242, 255, 0.88)",
    ring_color: "#cfd8e4",
};
const OBSIDIAN: Palette = Palette {
    base_top: "#2c313b",
    base_mid: "#1b1f27",
    base_bottom: "#101319",
    rim_color: "#565f70",
    text_color: "#f5f8ff",
    text_outline_color: "rgba(0, 0, 0, 0.90)",
    paw_color: "rgba(226, 234, 248, 0.84)",
    ring_color: "#8d98ab",
};
const CREAM: Palette = Palette {
    base_top: "#ffffff",
    base_mid: "#fcf7ec",
    base_bottom: "#f2e8d4",
    rim_color: "#d8af54",
    text_color: "#120e0b",
    text_outline_color: "rgba(255, 255, 255, 0.88)",
    paw_color: "rgba(180, 114, 46, 0.85)",
    ring_color: "#dfb44c",
};
const CRIMSON: Palette = Palette {
    base_top: "#d63e32",
    base_mid: "#b5251c",
    base_bottom: "#881611",
    rim_color: "#e5bc5c",
    text_color: "#fff8e2",
    text_outline_color: "rgba(64, 8, 6, 0.85)",
    paw_color: "rgba(255, 234, 172, 0.88)",
    ring_color: "#e2b858",
};

/// NAME_TAG_MATERIALS[id]. The JS has no fallback (an unknown id throws); here it is silver, the default.
pub fn material(id: &str) -> &'static Palette {
    match id {
        "gold" => &GOLD,
        "rose" => &ROSE,
        "cobalt" => &COBALT,
        "obsidian" => &OBSIDIAN,
        "cream" => &CREAM,
        "crimson" => &CRIMSON,
        _ => &SILVER,
    }
}

/// NameTagStrapStyle (without id and label, which only the settings menu shows).
#[derive(Debug, PartialEq)]
pub struct Strap {
    pub color: &'static str,
    pub edge_color: &'static str,
    pub is_chain: bool,
    pub chain_color: Option<&'static str>,
    pub chain_highlight: Option<&'static str>,
}

const fn band(color: &'static str, edge_color: &'static str) -> Strap {
    Strap { color, edge_color, is_chain: false, chain_color: None, chain_highlight: None }
}

const RED: Strap = band("#c9382e", "#8d1f18");
const BLUE: Strap = band("#477cc0", "#2b548a");
const CARAMEL: Strap = band("#b56a35", "#7a421b");
const PINK: Strap = band("#e47c99", "#b5506d");
const GREEN: Strap = band("#458f5f", "#2a613d");
const BLACK: Strap = band("#242730", "#0f1116");
/// K62: a blue-point Siamese grey.
const GREY: Strap = band("#7d8592", "#535a66");
const STEEL_CHAIN: Strap =
    Strap { color: "#cfd8e4", edge_color: "#7c8799", is_chain: true, chain_color: Some("#cfd8e4"), chain_highlight: Some("#ffffff") };
const GOLD_CHAIN: Strap =
    Strap { color: "#e2b855", edge_color: "#a87f24", is_chain: true, chain_color: Some("#e4bd5c"), chain_highlight: Some("#fff6d4") };

/// NAME_TAG_STRAPS[id]; an unknown id is red, as cat_core::looks::NameTagConfig::strap_colors has it. A hex colour
/// (K75) is red here too: the 3D cat's strap is painted on the body with `strap_colors`.
pub fn strap(id: &str) -> &'static Strap {
    match id {
        "blue" => &BLUE,
        "caramel" => &CARAMEL,
        "pink" => &PINK,
        "green" => &GREEN,
        "black" => &BLACK,
        "grey" => &GREY,
        "steelchain" => &STEEL_CHAIN,
        "chain" => &GOLD_CHAIN,
        _ => &RED,
    }
}

/// NAME_TAG_SIZE_SCALE[id]; an unknown id is standard (the JS would get NaN).
pub fn size_scale(id: &str) -> f64 {
    match id {
        "compact" => 0.86,
        "large" => 1.18,
        _ => 1.0,
    }
}

/// JS's `\s` and String.prototype.trim: Unicode White_Space plus the BOM, but not NEL (U+0085), which Rust's
/// char::is_whitespace counts.
fn js_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

/// sanitizeTagName: trimmed, runs of white space made one space, at most 8 code points (Array.from counts those).
pub fn sanitize_tag_name(raw: &str) -> String {
    let mut out = String::new();
    let mut in_space = false;
    for c in raw.trim_matches(js_space).chars() {
        if js_space(c) {
            if !in_space {
                out.push(' ');
            }
            in_space = true;
        } else {
            out.push(c);
            in_space = false;
        }
    }
    out.chars().take(8).collect()
}

/// getTagFontFamily; anything unknown is rounded, as the JS's default branch.
pub fn tag_font_family(style: &str) -> &'static str {
    match style {
        "pixel" => r#""Consolas", "JetBrains Mono", "Courier New", "Microsoft YaHei UI", monospace"#,
        "serif" => r#""Noto Serif SC", "Songti SC", "SimSun", Georgia, serif"#,
        "hand" => r#""YouYuan", "PingFang SC", "KaiTi", "Microsoft YaHei UI", sans-serif"#,
        _ => r#""PingFang SC", "Microsoft YaHei UI", "Hiragino Sans GB", "Segoe UI", system-ui, sans-serif"#,
    }
}

/// drawMiniPawVector: a pad and four toes.
pub fn draw_mini_paw(g: &mut dyn Canvas2d, cx: f64, cy: f64, r: f64, color: &str) {
    g.save();
    g.set_fill_style(Style::color(color));
    g.begin_path();
    g.ellipse(cx, cy + r * 0.28, r * 0.62, r * 0.46, 0.0, 0.0, PI * 2.0, false);
    g.fill();
    const TOES: [[f64; 5]; 4] =
        [[-0.64, -0.22, 0.24, 0.30, -0.35], [-0.22, -0.52, 0.24, 0.32, -0.10], [0.22, -0.52, 0.24, 0.32, 0.10], [0.64, -0.22, 0.24, 0.30, 0.35]];
    for [tx, ty, rx, ry, rot] in TOES {
        g.begin_path();
        g.ellipse(cx + tx * r, cy + ty * r, rx * r, ry * r, rot, 0.0, PI * 2.0, false);
        g.fill();
    }
    g.restore();
}

/// drawEngravedTextFitted: the name, shrunk half a pixel at a time until it fits `max_width` (not below
/// `min_font_px`), with a thin contrast halo behind it. Returns the font size used.
#[allow(clippy::too_many_arguments)]
pub fn draw_engraved_text_fitted(
    g: &mut dyn Canvas2d,
    text: &str,
    cx: f64,
    cy: f64,
    max_width: f64,
    max_font_px: f64,
    min_font_px: f64,
    font_style: &str,
    pal: &Palette,
    weight: f64,
) -> f64 {
    let family = tag_font_family(font_style);
    let display = if text.is_empty() { "Kuro" } else { text };
    let effective_weight = weight.min(700.0);
    let fit_step = 0.5;
    // f64's Display prints the shortest round-trip digits, as JS's number-to-string does, so the fonts match.
    let font = |px: f64| format!("{effective_weight} {px}px {family}");

    let mut font_px = max_font_px;
    g.set_text_align("center");
    g.set_text_baseline("middle");
    while font_px > min_font_px {
        g.set_font(&font(font_px));
        if g.measure_text(display) <= max_width {
            break;
        }
        font_px = min_font_px.max(font_px - fit_step);
    }
    g.set_font(&font(font_px));
    g.set_line_join("round");
    g.set_line_cap("round");

    // No thickening stroke (it blobs CJK glyphs at this size): only a thin halo behind the fill.
    g.set_stroke_style(Style::color(pal.text_outline_color));
    g.set_line_width(0.55f64.max(1.15f64.min(font_px * 0.085)));
    g.stroke_text(display, cx, cy + font_px * 0.03, Some(max_width));

    g.set_fill_style(Style::color(pal.text_color));
    g.fill_text(display, cx, cy, Some(max_width));
    font_px
}

/// traceFishPath2D: the fish outline, centred on the origin, `w` wide and `h` tall.
fn trace_fish_path(ctx: &mut dyn Canvas2d, w: f64, h: f64) {
    let sx = w / 0.54;
    let sy = -h / 0.304;
    ctx.begin_path();
    ctx.move_to(-0.268 * sx, 0.0);
    ctx.bezier_curve_to(-0.265 * sx, 0.112 * sy, -0.155 * sx, 0.150 * sy, -0.045 * sx, 0.150 * sy);
    ctx.bezier_curve_to(0.055 * sx, 0.150 * sy, 0.120 * sx, 0.088 * sy, 0.150 * sx, 0.038 * sy);
    ctx.bezier_curve_to(0.185 * sx, 0.082 * sy, 0.232 * sx, 0.125 * sy, 0.265 * sx, 0.118 * sy);
    ctx.bezier_curve_to(0.275 * sx, 0.095 * sy, 0.245 * sx, 0.036 * sy, 0.214 * sx, 0.0);
    ctx.bezier_curve_to(0.245 * sx, -0.036 * sy, 0.275 * sx, -0.095 * sy, 0.265 * sx, -0.118 * sy);
    ctx.bezier_curve_to(0.232 * sx, -0.125 * sy, 0.185 * sx, -0.082 * sy, 0.150 * sx, -0.038 * sy);
    ctx.bezier_curve_to(0.120 * sx, -0.088 * sy, 0.055 * sx, -0.150 * sy, -0.045 * sx, -0.150 * sy);
    ctx.bezier_curve_to(-0.155 * sx, -0.150 * sy, -0.265 * sx, -0.112 * sy, -0.268 * sx, 0.0);
    ctx.close_path();
}

/// CatNameTag2D: the collar (strap or ball chain, bell) and the little fish tag, with its swing and bell springs
/// and the glint that runs across it when the name changes.
#[derive(Clone, Debug)]
pub struct NameTag {
    pub(crate) config: NameTagConfig,
    swing_angle: f64,
    swing_vel: f64,
    bell_angle: f64,
    bell_vel: f64,
    prev_neck_x: f64,
    has_prev_neck: bool,
    glint: f64,
    glint_active: bool,
}

impl Default for NameTag {
    fn default() -> NameTag {
        NameTag::new()
    }
}

impl NameTag {
    pub fn new() -> NameTag {
        NameTag {
            config: NameTagConfig::default(),
            swing_angle: 0.0,
            swing_vel: 0.0,
            bell_angle: 0.0,
            bell_vel: 0.0,
            prev_neck_x: 0.0,
            has_prev_neck: false,
            glint: -1.2,
            glint_active: false,
        }
    }

    /// setConfig. The JS merges a partial config over the old one, so a config without collarEnabled keeps the old
    /// value; `collar_enabled: None` does the same here. A new name, or the tag switched on, glints and kicks (one
    /// draw from `rng`, where the JS calls Math.random).
    pub fn set_config(&mut self, c: &NameTagConfig, rng: &mut Rng) {
        let prev_name = std::mem::take(&mut self.config.name);
        let prev_enabled = self.config.enabled;
        let collar_enabled = c.collar_enabled.or(self.config.collar_enabled);
        self.config = NameTagConfig { collar_enabled, ..c.clone() };
        if self.config.enabled && (self.config.name != prev_name || !prev_enabled) {
            self.trigger_glint();
            self.kick(0.6, rng);
        }
    }

    pub fn is_collar_active(&self) -> bool {
        self.config.collar_active()
    }

    pub fn trigger_glint(&mut self) {
        self.glint = -0.6;
        self.glint_active = true;
    }

    /// kick: a push to the tag and the bell in opposite directions, the side drawn from `rng` (Math.random).
    pub fn kick(&mut self, strength: f64, rng: &mut Rng) {
        let dir = if rng.range(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
        self.swing_vel += dir * 2.7 * strength;
        self.bell_vel -= dir * 3.5 * strength;
    }

    /// The glint or a spring is still moving, so a cached drawing of the tag is stale (the 3D collar texture).
    pub fn is_animating(&self) -> bool {
        let moving = |v: f64| v.abs() > 0.002;
        self.glint_active || moving(self.swing_angle) || moving(self.swing_vel) || moving(self.bell_angle) || moving(self.bell_vel)
    }

    pub fn glinting(&self) -> bool {
        self.glint_active
    }

    /// The bell (`bell`) or the fish charm alone, hanging straight: the layers a renderer that swings them itself
    /// paints once (`swings`). The glint stays on the fish.
    pub fn layer(&self, bell: bool) -> NameTag {
        let mut t = self.clone();
        (t.swing_angle, t.bell_angle) = (0.0, 0.0);
        if bell {
            // draw_collar_tag stops after the bell when the tag is off; the collar stays as it was.
            t.config.collar_enabled = Some(t.config.collar_active());
            t.config.enabled = false;
        } else {
            t.config.with_bell = false;
        }
        t
    }

    /// Where draw_collar_tag hangs the bell and the fish (canvas units from the neck point, no head tilt), each with
    /// its swing angle (the canvas's rotate).
    pub fn swings(&self) -> [((f64, f64), f64); 2] {
        let dip = 10.0;
        [((15.2 * size_scale(&self.config.size), dip + 2.8), self.bell_angle), ((0.0, dip + 3.2), self.swing_angle)]
    }

    /// onTypingImpulse: a key on one half nudges the tag; `side` is -1 or 1.
    pub fn on_typing_impulse(&mut self, side: f64) {
        if !self.config.enabled {
            return;
        }
        self.swing_vel += side * 0.68;
        self.bell_vel += side * 1.05;
    }

    /// step: the glint moves on, and the tag and bell swing on damped springs towards the neck's sideways speed.
    pub fn step(&mut self, dt_raw: f64, neck_x: f64, scruff_swing: f64, scruff_amt: f64) {
        let dt = 0.001f64.max(0.05f64.min(dt_raw));
        if self.glint_active {
            self.glint += dt * 2.2;
            if self.glint > 1.8 {
                self.glint_active = false;
                self.glint = -1.2;
            }
        }
        let dx = if self.has_prev_neck { (neck_x - self.prev_neck_x) / dt } else { 0.0 };
        self.prev_neck_x = neck_x;
        self.has_prev_neck = true;

        let target = (-0.42f64).max(0.42f64.min(-dx * 0.0022 + scruff_swing * scruff_amt * 0.34));
        let w = 2.0 * PI * 2.4;
        let damp = 0.36;
        self.swing_vel += (w * w * (target - self.swing_angle) - 2.0 * damp * w * self.swing_vel) * dt;
        self.swing_angle += self.swing_vel * dt;

        let wb = 2.0 * PI * 2.9;
        self.bell_vel += (wb * wb * (target * 1.15 - self.bell_angle) - 2.0 * 0.32 * wb * self.bell_vel) * dt;
        self.bell_angle += self.bell_vel * dt;
    }

    /// drawCollarTag: the collar round the neck at (`neck_x`, `neck_y`), the strap only `with_strap` (the 3D cat
    /// paints its strap on the body), then the bell and the fish tag hanging from it.
    pub fn draw_collar_tag(&self, ctx: &mut dyn Canvas2d, neck_x: f64, neck_y: f64, neck_half_w: f64, head_tilt: f64, with_strap: bool) {
        if !self.is_collar_active() {
            return;
        }

        let pal = material(&self.config.material);
        let strap = strap(&self.config.strap);
        let scale = size_scale(&self.config.size);
        let name = sanitize_tag_name(&self.config.name);

        ctx.save();
        ctx.translate(neck_x, neck_y);
        ctx.rotate(head_tilt * 0.32);

        let rx = neck_half_w * 0.96;
        let dip = 10.0;

        // 1) Collar strap or ball chain
        if with_strap && strap.is_chain {
            let beads = 19;
            for i in 0..=beads {
                let u = i as f64 / beads as f64;
                let bx = (u * 2.0 - 1.0) * rx;
                let by = (1.0 - (u * 2.0 - 1.0) * (u * 2.0 - 1.0)) * dip;
                ctx.set_fill_style(Style::color(strap.chain_color.unwrap_or(pal.ring_color)));
                ctx.begin_path();
                ctx.arc(bx, by, 2.2, 0.0, PI * 2.0, false);
                ctx.fill();
                ctx.set_fill_style(Style::color(strap.chain_highlight.unwrap_or("#ffffff")));
                ctx.begin_path();
                ctx.arc(bx - 0.6, by - 0.6, 0.8, 0.0, PI * 2.0, false);
                ctx.fill();
            }
        } else if with_strap {
            ctx.begin_path();
            ctx.move_to(-rx, 1.4);
            ctx.quadratic_curve_to(0.0, dip + 6.0, rx, 1.4);
            ctx.set_stroke_style(Style::color("rgba(0,0,0,0.26)"));
            ctx.set_line_width(6.4);
            ctx.set_line_cap("round");
            ctx.stroke();

            ctx.begin_path();
            ctx.move_to(-rx, 0.0);
            ctx.quadratic_curve_to(0.0, dip + 4.8, rx, 0.0);
            ctx.set_stroke_style(Style::color(strap.edge_color));
            ctx.set_line_width(5.4);
            ctx.set_line_cap("round");
            ctx.stroke();

            ctx.begin_path();
            ctx.move_to(-rx, -0.4);
            ctx.quadratic_curve_to(0.0, dip + 4.1, rx, -0.4);
            ctx.set_stroke_style(Style::color(strap.color));
            ctx.set_line_width(3.8);
            ctx.set_line_cap("round");
            ctx.stroke();
        }

        // 2) Optional petite micro-bell
        if self.config.with_bell {
            ctx.save();
            ctx.translate(15.2 * scale, dip + 2.8);
            ctx.rotate(self.bell_angle - head_tilt * 0.32);
            ctx.set_fill_style(Style::color("#e8b842"));
            ctx.set_stroke_style(Style::color("#735012"));
            ctx.set_line_width(0.95);
            ctx.begin_path();
            ctx.arc(0.0, 4.9, 3.8 * scale, 0.0, PI * 2.0, false);
            ctx.fill();
            ctx.stroke();
            ctx.set_fill_style(Style::color("#332208"));
            ctx.fill_rect(-2.1 * scale, 5.7, 4.2 * scale, 1.05);
            ctx.set_fill_style(Style::color("#fff8dc"));
            ctx.begin_path();
            ctx.arc(-1.2 * scale, 3.5, 1.05 * scale, 0.0, PI * 2.0, false);
            ctx.fill();
            ctx.restore();
        }

        if !self.config.enabled {
            ctx.restore();
            return;
        }

        // 3) Little fish charm
        let w = 48.0 * scale;
        let h = 26.5 * scale;

        ctx.save();
        ctx.translate(0.0, dip + 3.2);
        ctx.rotate(self.swing_angle - head_tilt * 0.32);

        ctx.set_stroke_style(Style::color(strap.chain_color.unwrap_or(pal.ring_color)));
        ctx.set_line_width(1.6);
        ctx.begin_path();
        ctx.arc(0.0, 2.5, 2.7, 0.0, PI * 2.0, false);
        ctx.stroke();

        let tag_cy = h * 0.5 + 4.1;
        ctx.translate(0.0, tag_cy);

        // Soft cast shadow on fur
        ctx.save();
        ctx.translate(0.0, 1.8);
        trace_fish_path(ctx, w, h);
        ctx.set_fill_style(Style::color("rgba(0, 0, 0, 0.28)"));
        ctx.fill();
        ctx.restore();

        // Main brushed/enamel fill
        trace_fish_path(ctx, w, h);
        ctx.set_fill_style(Style::Linear {
            from: [-w * 0.35, -h * 0.5],
            to: [w * 0.35, h * 0.5],
            stops: vec![(0.0, pal.base_top.into()), (0.55, pal.base_mid.into()), (1.0, pal.base_bottom.into())],
        });
        ctx.fill();
        ctx.set_line_width(1.5);
        ctx.set_stroke_style(Style::color(pal.rim_color));
        ctx.stroke();

        ctx.save();
        trace_fish_path(ctx, w, h);
        ctx.clip();

        if self.config.show_paw_icon {
            draw_mini_paw(ctx, -w * 0.05, -h * 0.26, 2.2 * scale, pal.paw_color);
        }
        if !name.is_empty() {
            let cy = if self.config.show_paw_icon { h * 0.09 } else { 0.45 };
            draw_engraved_text_fitted(ctx, &name, -w * 0.05, cy, w * 0.58, 11.8 * scale, 7.2 * scale, &self.config.font_style, pal, 700.0);
        } else {
            // A blank tag (the name cleared) is a plain fish: just its eye. A name takes the eye's place.
            ctx.set_fill_style(Style::color(pal.text_color));
            ctx.begin_path();
            ctx.arc(-w * 0.385, -h * 0.04, 1.2 * scale, 0.0, PI * 2.0, false);
            ctx.fill();
        }

        if self.glint_active {
            let gx = (self.glint - 0.5) * w * 1.4;
            ctx.set_fill_style(Style::Linear {
                from: [gx - 14.0, -h * 0.5],
                to: [gx + 14.0, h * 0.5],
                stops: vec![(0.0, "rgba(255,250,225,0)".into()), (0.5, "rgba(255,250,225,0.62)".into()), (1.0, "rgba(255,250,225,0)".into())],
            });
            ctx.fill_rect(-w * 0.6, -h * 0.6, w * 1.2, h * 1.2);
        }
        ctx.restore();

        ctx.restore();
        ctx.restore();
    }
}
