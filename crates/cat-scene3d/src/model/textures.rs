//! The model's canvas textures as recorded canvas calls: the coat's body, head and tail paint, the dizzy spiral, the
//! glass paw, the collar's bell and name tag (the engine's paintCollar, cat3dEngine.ts, moved into the model) and one
//! letter per key cap. A repaint that changes a texture's ops bumps its version.
use super::*;
use crate::name_tag::NameTag;
use crate::paint::{coat, glass, labels, limbs, spiral};
use cat_canvas::{Canvas2d, Op, Recorder, TextMeasure};
use crate::draw_list::DrawItem;
use cat_core::looks::Collar;

pub(super) const TEX_BODY: u16 = 0;
pub(super) const TEX_HEAD: u16 = 1;
pub(super) const TEX_TAIL: u16 = 2;
pub(super) const TEX_SPIRAL: u16 = 3;
pub(super) const TEX_GLASS: u16 = 4;
pub(super) const TEX_COLLAR: u16 = 5;
/// The collar's bell and fish on canvases of their own, when the renderer swings them (`set_swing_on_gpu`).
pub(super) const TEX_BELL: u16 = 6;
pub(super) const TEX_TAG: u16 = 7;
/// The arms' canvases, left and right, worn while a layer shows on them.
pub(super) const TEX_ARM: u16 = 8;
/// K114: with CatTyping+ two more, the pictures its moods lay over the eyes.
/// The first key's letter: the 60%'s key `k` has TEX_LABEL + k, other boards' letters follow.
pub(super) const TEX_LABEL: u16 = if cfg!(feature = "plus") { 12 } else { 10 };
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
    pub(super) name_tag: NameTag,
    collar_dirty: bool,
    /// The native app's collar: the bell and the fish painted once (TEX_BELL, TEX_TAG) and swung by the GPU, so the
    /// renderer stops rasterising and uploading the collar canvas every frame the tag moves. The canvas is still
    /// recorded (the tap's overCollar mask reads it).
    swing_on_gpu: bool,
    /// The layers need a new painting: the tag's look changed, or its glint ended.
    layers_dirty: bool,
    layers_glint: bool,
    /// collarBand: the strap painted round the neck on the body texture while the collar is on.
    pub(super) band: Option<(String, String)>,
    /// glassPawColors: the fill and line the glass paw was last painted with.
    glass_colors: String,
}

impl Default for Textures {
    fn default() -> Textures {
        let canvas = |w: f64, h: f64, premultiplied: bool| CanvasTexture { width: w as u32, height: h as u32, ops: Vec::new(), version: 0, premultiplied, image: None, repeat: false };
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
                canvas(COLLAR_W * COLLAR_RES, COLLAR_H * COLLAR_RES, false),
                canvas(COLLAR_W * COLLAR_RES, COLLAR_H * COLLAR_RES, false),
                canvas(s, s, false),
                canvas(s, s, false),
            ],
            measure: Box::new(NoMeasure),
            name_tag: NameTag::new(),
            collar_dirty: false,
            swing_on_gpu: false,
            layers_dirty: true,
            layers_glint: false,
            band: None,
            glass_colors: String::new(),
        }
    }
}

impl Textures {
    /// Records a new drawing of texture `i`.
    pub(super) fn paint(&mut self, i: u16, draw: impl FnOnce(&mut dyn Canvas2d)) {
        let mut rec = Recorder::new(Some(&*self.measure));
        draw(&mut rec);
        let ops = rec.ops;
        self.put(i, ops);
    }

    /// Texture `i` shows `ops`; the renderer draws and uploads it again only when they changed.
    fn put(&mut self, i: u16, ops: Vec<Op>) {
        let t = &mut self.list[i as usize];
        if t.ops != ops {
            t.ops = ops;
            t.version += 1;
        }
    }
}

impl Cat3d {
    /// The model's canvas textures; DrawItem.texture indexes them.
    pub fn textures(&self) -> &[CanvasTexture] {
        &self.tex.list
    }

    /// The text widths the key letters and the name tag fit by (the app passes its fonts); repaints the letters.
    pub fn set_text_measure(&mut self, m: Box<dyn TextMeasure + Send>) {
        self.tex.measure = m;
        self.tex.layers_dirty = true;
        self.paint_labels();
    }

    /// The textures painted once at creation: the eyes' pictures and the key letters.
    pub(super) fn paint_fixed_textures(&mut self) {
        self.tex.paint(TEX_SPIRAL, spiral::paint_spiral);
        self.paint_mood_eyes();
        self.paint_labels();
    }

    pub(super) fn paint_labels(&mut self) {
        let rows: Vec<(&'static str, f64, u16)> = self.keys.iter().map(|k| (k.code, k.units, k.tex)).collect();
        self.paint_label_rows(rows);
    }

    /// The letters of these keys: code, width in key units, texture.
    pub(super) fn paint_label_rows(&mut self, rows: Vec<(&'static str, f64, u16)>) {
        for (code, w, i) in rows {
            let label = key_label(code, self.windows_keys);
            if self.tex.list.len() <= i as usize {
                let width = labels::key_label_width(w) as u32;
                self.tex.list.push(CanvasTexture { width, height: labels::KEY_LABEL_HEIGHT as u32, ops: Vec::new(), version: 0, premultiplied: false, image: None, repeat: false });
            }
            self.tex.paint(i, |g| labels::paint_key_label(g, label, w));
        }
    }

    /// paintCoat: the painted coat with the collar band; the tail and the arms take their
    /// canvases only when something shows on them.
    pub(super) fn paint_coat(&mut self) {
        let Some(c) = self.looks.painted.clone() else { return };
        let (mut body, mut head, mut tail) = (Recorder::new(None), Recorder::new(None), Recorder::new(None));
        let ringed = coat::paint_coat(&mut body, &mut head, &mut tail, &c, self.tex.band.as_ref().map(|(color, edge)| (color.as_str(), edge.as_str())));
        self.tex.put(TEX_BODY, body.ops);
        self.tex.put(TEX_HEAD, head.ops);
        if ringed {
            self.tex.put(TEX_TAIL, tail.ops);
        }
        let p = self.part_mut(self.tail);
        p.texture = ringed.then_some(TEX_TAIL);
        for side in [L, R] {
            let mut arm = Recorder::new(None);
            let tex = limbs::paint_arm(&mut arm, &c, side).then_some(TEX_ARM + side as u16);
            if let Some(i) = tex {
                self.tex.put(i, arm.ops);
            }
            let core = self.legs[side].core;
            self.part_mut(core).texture = tex;
        }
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
        self.tex.layers_dirty = true;
        self.nodes[self.collar].visible = c.on;
        if !c.on {
            // The model clears the collar canvas.
            self.tex.put(TEX_COLLAR, Vec::new());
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
        if self.tex.swing_on_gpu {
            self.paint_collar_layers();
        }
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

    /// The native app swings the collar's bell and fish on the GPU instead of repainting the canvas (`swing_collar`).
    pub fn set_swing_on_gpu(&mut self, on: bool) {
        self.tex.swing_on_gpu = on;
        self.tex.layers_dirty = true;
    }

    /// The bell and the fish hanging straight, each on its own canvas: painted again only when the tag's look
    /// changes, and the fish while it glints (and once after).
    fn paint_collar_layers(&mut self) {
        let glint = self.tex.name_tag.glinting();
        let (bell, fish) = (self.tex.layers_dirty, self.tex.layers_dirty || glint || self.tex.layers_glint);
        self.tex.layers_dirty = false;
        self.tex.layers_glint = glint;
        for (i, on, is_bell) in [(TEX_BELL, bell, true), (TEX_TAG, fish, false)] {
            if on {
                let tag = self.tex.name_tag.layer(is_bell);
                self.tex.paint(i, |g| {
                    g.set_transform(COLLAR_RES, 0.0, 0.0, COLLAR_RES, 0.0, 0.0);
                    g.clear_rect(0.0, 0.0, COLLAR_W, COLLAR_H);
                    tag.draw_collar_tag(g, 80.0, 14.0, 58.0, 0.0, false);
                });
            }
        }
    }

    /// With the swing on the GPU, the collar's draw item becomes its two layers: the bell, then the fish over it,
    /// each turned about where it hangs (canvas units from the strap centre, y down; the plane's origin, y up).
    pub(super) fn swing_collar(&self, items: &mut Vec<DrawItem>) {
        if !self.tex.swing_on_gpu {
            return;
        }
        let Some(at) = items.iter().position(|i| i.texture == Some(TEX_COLLAR)) else { return };
        let w = self.world[self.collar];
        let [bell, fish] = self.tex.name_tag.swings().map(|((x, y), angle)| {
            let pivot = DVec3::new(x * COLLAR_UNIT, -y * COLLAR_UNIT, 0.0);
            (w * DMat4::from_translation(pivot) * DMat4::from_rotation_z(-angle) * DMat4::from_translation(-pivot)).as_mat4()
        });
        let item = items[at];
        items.splice(at..=at, [DrawItem { texture: Some(TEX_BELL), world: bell, ..item }, DrawItem { texture: Some(TEX_TAG), world: fish, ..item }]);
    }
}

/// KEY_ROWS' cap letters (the macOS rows, as the keyboard's).
pub(super) fn key_label(code: &str, windows: bool) -> &'static str {
    match code {
        "ControlLeft" | "ControlRight" if windows => "ctrl",
        "AltLeft" | "AltRight" if windows => "alt",
        "MetaLeft" | "MetaRight" if windows => "win",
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
        // The TKL and 108 boards.
        "Escape" => "esc",
        "F1" => "F1",
        "F2" => "F2",
        "F3" => "F3",
        "F4" => "F4",
        "F5" => "F5",
        "F6" => "F6",
        "F7" => "F7",
        "F8" => "F8",
        "F9" => "F9",
        "F10" => "F10",
        "F11" => "F11",
        "F12" => "F12",
        "PrintScreen" => "prt",
        "ScrollLock" => "scr",
        "Pause" => "pau",
        "Insert" => "ins",
        "Home" => "home",
        "PageUp" => "pgup",
        "Delete" => "del",
        "End" => "end",
        "PageDown" => "pgdn",
        "ArrowUp" => "↑",
        "ArrowDown" => "↓",
        "ArrowLeft" => "←",
        "ArrowRight" => "→",
        "ContextMenu" => "menu",
        "NumLock" => "num",
        "NumpadDivide" => "/",
        "NumpadMultiply" => "*",
        "NumpadSubtract" => "-",
        "NumpadAdd" => "+",
        "NumpadEnter" => "⏎",
        "NumpadDecimal" => ".",
        _ if code.starts_with("Numpad") => {
            const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
            DIGITS[(code.as_bytes()[code.len() - 1] - b'0') as usize]
        }
        _ => {
            const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
            const LETTERS: [&str; 26] = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z"];
            let last = code.as_bytes()[code.len() - 1];
            if code.starts_with("Digit") { DIGITS[(last - b'0') as usize] } else { LETTERS[(last - b'A') as usize] }
        }
    }
}
