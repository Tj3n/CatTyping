//! The model's canvas textures as recorded canvas calls: the coat's body, head and tail paint, the dizzy spiral, the
//! glass paw, the collar's bell and name tag (the engine's paintCollar, cat3dEngine.ts, moved into the model) and one
//! letter per key cap. Each repaint replaces a texture's ops and bumps its version.
use super::*;
use crate::name_tag::NameTag;
use crate::paint::{coat, glass, labels, spiral};
use cat_canvas::{Canvas2d, Recorder, TextMeasure};
use cat_core::looks::Collar;

pub(super) const TEX_BODY: u16 = 0;
pub(super) const TEX_HEAD: u16 = 1;
pub(super) const TEX_TAIL: u16 = 2;
pub(super) const TEX_SPIRAL: u16 = 3;
pub(super) const TEX_GLASS: u16 = 4;
pub(super) const TEX_COLLAR: u16 = 5;
/// The first key's letter; key `k` has TEX_LABEL + k.
pub(super) const TEX_LABEL: u16 = 6;
/// The collar canvas: 160 x 90 at COLLAR_RES 3.
const COLLAR_W: f64 = 160.0;
const COLLAR_H: f64 = 90.0;
const COLLAR_RES: f64 = 3.0;

/// No fonts: every text is 0 wide (only the key letters' and the tag's fit loops read it).
struct NoMeasure;

impl TextMeasure for NoMeasure {
    fn measure_text(&self, _font: &str, _text: &str) -> f64 {
        0.0
    }
}

pub(super) struct Textures {
    pub list: Vec<CanvasTexture>,
    measure: Box<dyn TextMeasure + Send>,
    /// The engine's CatNameTag2D and its collarDirty: one more drawing after the tag stops moving.
    name_tag: NameTag,
    collar_dirty: bool,
    /// collarBand: the strap painted round the neck on the body texture while the collar is on.
    band: Option<(&'static str, &'static str)>,
    /// glassPawColors: the fill and line the glass paw was last painted with.
    glass_colors: String,
}

impl Default for Textures {
    fn default() -> Textures {
        let canvas = |w: f64, h: f64, premultiplied: bool| CanvasTexture { width: w as u32, height: h as u32, ops: Vec::new(), version: 0, premultiplied };
        let s = coat::COAT_TEXTURE_SIZE;
        Textures {
            list: vec![
                canvas(s, s, false),
                canvas(s, s, false),
                canvas(s, s, false),
                canvas(spiral::SPIRAL_SIZE, spiral::SPIRAL_SIZE, false),
                // Premultiplied, so linear filtering of its transparent edge leaves no grey halo.
                canvas(256.0, 256.0, true),
                canvas(COLLAR_W * COLLAR_RES, COLLAR_H * COLLAR_RES, false),
            ],
            measure: Box::new(NoMeasure),
            name_tag: NameTag::new(),
            collar_dirty: false,
            band: None,
            glass_colors: String::new(),
        }
    }
}

impl Textures {
    /// Records a new drawing of texture `i`.
    fn paint(&mut self, i: u16, draw: impl FnOnce(&mut dyn Canvas2d)) {
        let mut rec = Recorder::new(Some(&*self.measure));
        draw(&mut rec);
        let t = &mut self.list[i as usize];
        t.ops = rec.ops;
        t.version += 1;
    }
}

impl Cat3d {
    /// The model's canvas textures; DrawItem.texture indexes them.
    pub fn textures(&self) -> &[CanvasTexture] {
        &self.tex.list
    }

    /// What texture `i` is, for the parity tests: body, head, tail, spiral, glass, collar or label:<key code>.
    pub fn texture_role(&self, i: u16) -> String {
        match i {
            TEX_BODY => "body".into(),
            TEX_HEAD => "head".into(),
            TEX_TAIL => "tail".into(),
            TEX_SPIRAL => "spiral".into(),
            TEX_GLASS => "glass".into(),
            TEX_COLLAR => "collar".into(),
            _ => format!("label:{}", self.keys[(i - TEX_LABEL) as usize].code),
        }
    }

    /// The text widths the key letters and the name tag fit by (the app passes its fonts); repaints the letters.
    pub fn set_text_measure(&mut self, m: Box<dyn TextMeasure + Send>) {
        self.tex.measure = m;
        self.paint_labels();
    }

    /// The textures painted once at creation: the spiral and the key letters.
    pub(super) fn paint_fixed_textures(&mut self) {
        self.tex.paint(TEX_SPIRAL, spiral::paint_spiral);
        self.paint_labels();
    }

    fn paint_labels(&mut self) {
        let rows: Vec<(&'static str, f64)> = self.keys.iter().map(|k| (k.code, k.w / UNIT)).collect();
        for (k, (code, w)) in rows.into_iter().enumerate() {
            let label = key_label(code);
            let i = TEX_LABEL + k as u16;
            if self.tex.list.len() <= i as usize {
                let width = labels::key_label_width(w) as u32;
                self.tex.list.push(CanvasTexture { width, height: labels::KEY_LABEL_HEIGHT as u32, ops: Vec::new(), version: 0, premultiplied: false });
            }
            self.tex.paint(i, |g| labels::paint_key_label(g, label, w));
        }
    }

    /// paintCoat: the painted coat with the collar band; the tail takes its canvas only when the coat has rings.
    pub(super) fn paint_coat(&mut self) {
        let Some(c) = self.looks.painted.clone() else { return };
        let (mut body, mut head, mut tail) = (Recorder::new(None), Recorder::new(None), Recorder::new(None));
        let ringed = coat::paint_coat(&mut body, &mut head, &mut tail, &c, self.tex.band);
        let mut put = |i: u16, rec: Recorder| {
            let t = &mut self.tex.list[i as usize];
            t.ops = rec.ops;
            t.version += 1;
        };
        put(TEX_BODY, body);
        put(TEX_HEAD, head);
        if ringed {
            put(TEX_TAIL, tail);
        }
        let p = self.part_mut(self.tail);
        p.texture = ringed.then_some(TEX_TAIL);
    }

    /// paintGlassPaw, at the start of a glass run: the arm's line takes the rim colour, and the paw is repainted
    /// when its fill or line changed.
    pub(super) fn paint_glass_paw(&mut self) {
        let rgb = |c: DVec3| format!("#{:06x}", coats::color_hex(c.to_array()));
        let (fill, _) = self.peek_colors();
        self.looks.glass_line = self.looks.rim;
        let line = rgb(self.looks.rim);
        if fill.clone() + &line == self.tex.glass_colors {
            return;
        }
        self.tex.glass_colors = fill.clone() + &line;
        self.tex.paint(TEX_GLASS, |g| {
            g.clear_rect(0.0, 0.0, 256.0, 256.0);
            glass::draw_glass_paw(g, 128.0, 128.0, 232.0, &fill, &line, glass::GLASS_PAD_COLOR);
        });
    }

    /// setNameTag's model half: the tag takes the config (a new name glints and kicks: one draw from the model's
    /// Math.random, as the engine's setConfig runs just before its setOptions), the collar plane shows while on and
    /// the strap goes round the neck on the body texture.
    pub(super) fn set_collar(&mut self, c: &Collar) {
        self.tex.name_tag.set_config(&c.tag, &mut self.rng);
        self.tex.collar_dirty = true;
        self.nodes[self.collar].visible = c.on;
        if !c.on {
            // The model clears the collar canvas.
            let t = &mut self.tex.list[TEX_COLLAR as usize];
            t.ops.clear();
            t.version += 1;
        }
        if c.band() != self.tex.band {
            self.tex.band = c.band();
            self.paint_coat();
        }
    }

    /// The engine's paintCollar, each frame the collar shows: the tag swings with the neck's sideways position
    /// (`sway`, in canvas units) and is redrawn while it moves, and once more when it stops.
    pub(super) fn paint_collar(&mut self, dt: f64, sway: f64) {
        self.tex.name_tag.step(dt, sway, 0.0, 0.0);
        let moving = self.tex.name_tag.is_animating();
        if !moving && !self.tex.collar_dirty {
            return;
        }
        self.tex.collar_dirty = moving;
        let tag = self.tex.name_tag.clone();
        self.tex.paint(TEX_COLLAR, |g| {
            g.set_transform(COLLAR_RES, 0.0, 0.0, COLLAR_RES, 0.0, 0.0);
            g.clear_rect(0.0, 0.0, COLLAR_W, COLLAR_H);
            tag.draw_collar_tag(g, 80.0, 14.0, 58.0, 0.0, false);
        });
    }
}

/// KEY_ROWS' cap letters (the macOS rows, as the keyboard's).
pub(super) fn key_label(code: &str) -> &'static str {
    match code {
        "Backquote" => "`",
        "Minus" => "-",
        "Equal" => "=",
        "Backspace" => "⌫",
        "Tab" => "⇥",
        "BracketLeft" => "[",
        "BracketRight" => "]",
        "Backslash" => "\\",
        "CapsLock" => "⇪",
        "Semicolon" => ";",
        "Quote" => "'",
        "Enter" => "⏎",
        "ShiftLeft" | "ShiftRight" => "⇧",
        "Comma" => ",",
        "Period" => ".",
        "Slash" => "/",
        "ControlLeft" | "ControlRight" => "⌃",
        "AltLeft" | "AltRight" => "⌥",
        "MetaLeft" | "MetaRight" => "⌘",
        "Space" => "space",
        _ => {
            const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
            const LETTERS: [&str; 26] = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z"];
            let last = code.as_bytes()[code.len() - 1];
            if code.starts_with("Digit") { DIGITS[(last - b'0') as usize] } else { LETTERS[(last - b'A') as usize] }
        }
    }
}
