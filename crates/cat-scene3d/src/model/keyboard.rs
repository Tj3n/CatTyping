//! The desk keyboard: base, instanced caps per key size, key sink and glow. Three layouts (60%, TKL, 108), each
//! built on first use and kept, so switching back and forth adds nothing.
use super::*;

// The macOS key rows of KEY_ROWS: code and width in key units (`windows_code` makes the Windows ones).
const KEY_ROWS: [&[(&str, f64)]; 5] = [
    &[("Backquote", 1.0), ("Digit1", 1.0), ("Digit2", 1.0), ("Digit3", 1.0), ("Digit4", 1.0), ("Digit5", 1.0), ("Digit6", 1.0), ("Digit7", 1.0), ("Digit8", 1.0), ("Digit9", 1.0), ("Digit0", 1.0), ("Minus", 1.0), ("Equal", 1.0), ("Backspace", 2.0)],
    &[("Tab", 1.5), ("KeyQ", 1.0), ("KeyW", 1.0), ("KeyE", 1.0), ("KeyR", 1.0), ("KeyT", 1.0), ("KeyY", 1.0), ("KeyU", 1.0), ("KeyI", 1.0), ("KeyO", 1.0), ("KeyP", 1.0), ("BracketLeft", 1.0), ("BracketRight", 1.0), ("Backslash", 1.5)],
    &[("CapsLock", 1.75), ("KeyA", 1.0), ("KeyS", 1.0), ("KeyD", 1.0), ("KeyF", 1.0), ("KeyG", 1.0), ("KeyH", 1.0), ("KeyJ", 1.0), ("KeyK", 1.0), ("KeyL", 1.0), ("Semicolon", 1.0), ("Quote", 1.0), ("Enter", 2.25)],
    &[("ShiftLeft", 2.25), ("KeyZ", 1.0), ("KeyX", 1.0), ("KeyC", 1.0), ("KeyV", 1.0), ("KeyB", 1.0), ("KeyN", 1.0), ("KeyM", 1.0), ("Comma", 1.0), ("Period", 1.0), ("Slash", 1.0), ("ShiftRight", 2.75)],
    &[("ControlLeft", 1.25), ("AltLeft", 1.25), ("MetaLeft", 1.25), ("Space", 7.5), ("MetaRight", 1.25), ("AltRight", 1.25), ("ControlRight", 1.25)],
];

/// The 60% base's half width: the toy mouse moves out by how much wider a board is.
const COMPACT_HALF: f64 = (UNIT * 15.0 + 0.2) / 2.0;

/// The keyboard the desk shows: the app's `keyboardLayout` setting, "tkl" and "108"; anything else is the 60%.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyboardLayout {
    #[default]
    Compact,
    Tkl,
    Full,
}

/// The native app's keyboard colours, over the BoardColor option: a light grey (a touch darker than the JS's white),
/// or the coat's fur, a shade darker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardTone {
    White,
    Fur,
}

/// One key on a layout: code, column and row of its top-left corner, width and height, in key units.
type KeyDef = (&'static str, f64, f64, f64, f64);

impl KeyboardLayout {
    pub fn from_setting(id: &str) -> KeyboardLayout {
        match id {
            "tkl" => KeyboardLayout::Tkl,
            "108" => KeyboardLayout::Full,
            _ => KeyboardLayout::Compact,
        }
    }

    /// The key unit: wider boards get smaller keys, as upstream's keyboard3d.ts does (108: 0.122 of its 65%'s 0.150).
    fn unit(self) -> f64 {
        match self {
            KeyboardLayout::Compact => UNIT,
            KeyboardLayout::Tkl => UNIT * 0.87,
            KeyboardLayout::Full => UNIT * 0.813,
        }
    }

    fn keys(self) -> Vec<KeyDef> {
        let mut v = Vec::new();
        match self {
            KeyboardLayout::Compact => {
                for (r, keys) in KEY_ROWS.iter().enumerate() {
                    row(&mut v, r as f64, 0.0, keys);
                }
            }
            KeyboardLayout::Tkl | KeyboardLayout::Full => {
                // ANSI, with upstream's quarter-unit gap under the F row; the macOS modifier order of KEY_ROWS.
                row(&mut v, 0.0, 0.0, &[("Escape", 1.0)]);
                row(&mut v, 0.0, 2.0, &[("F1", 1.0), ("F2", 1.0), ("F3", 1.0), ("F4", 1.0)]);
                row(&mut v, 0.0, 6.5, &[("F5", 1.0), ("F6", 1.0), ("F7", 1.0), ("F8", 1.0)]);
                row(&mut v, 0.0, 11.0, &[("F9", 1.0), ("F10", 1.0), ("F11", 1.0), ("F12", 1.0)]);
                row(&mut v, 0.0, 15.25, &[("PrintScreen", 1.0), ("ScrollLock", 1.0), ("Pause", 1.0)]);
                for (r, keys) in KEY_ROWS[..4].iter().enumerate() {
                    row(&mut v, 1.25 + r as f64, 0.0, keys);
                }
                let bottom = [("ControlLeft", 1.25), ("AltLeft", 1.25), ("MetaLeft", 1.25), ("Space", 6.25), ("MetaRight", 1.25), ("AltRight", 1.25), ("ContextMenu", 1.25), ("ControlRight", 1.25)];
                row(&mut v, 5.25, 0.0, &bottom);
                row(&mut v, 1.25, 15.25, &[("Insert", 1.0), ("Home", 1.0), ("PageUp", 1.0)]);
                row(&mut v, 2.25, 15.25, &[("Delete", 1.0), ("End", 1.0), ("PageDown", 1.0)]);
                row(&mut v, 4.25, 16.25, &[("ArrowUp", 1.0)]);
                row(&mut v, 5.25, 15.25, &[("ArrowLeft", 1.0), ("ArrowDown", 1.0), ("ArrowRight", 1.0)]);
                if self == KeyboardLayout::Full {
                    row(&mut v, 1.25, 18.5, &[("NumLock", 1.0), ("NumpadDivide", 1.0), ("NumpadMultiply", 1.0), ("NumpadSubtract", 1.0)]);
                    row(&mut v, 2.25, 18.5, &[("Numpad7", 1.0), ("Numpad8", 1.0), ("Numpad9", 1.0)]);
                    v.push(("NumpadAdd", 21.5, 2.25, 1.0, 2.0));
                    row(&mut v, 3.25, 18.5, &[("Numpad4", 1.0), ("Numpad5", 1.0), ("Numpad6", 1.0)]);
                    row(&mut v, 4.25, 18.5, &[("Numpad1", 1.0), ("Numpad2", 1.0), ("Numpad3", 1.0)]);
                    v.push(("NumpadEnter", 21.5, 4.25, 1.0, 2.0));
                    row(&mut v, 5.25, 18.5, &[("Numpad0", 2.0), ("NumpadDecimal", 1.0)]);
                }
            }
        }
        v
    }
}

/// A Windows board puts the Windows key inside Alt. Both are 1.25 wide, so the Mac rows become Windows rows by
/// trading the two codes (the same swap goes back).
fn windows_code(code: &'static str) -> &'static str {
    match code {
        "AltLeft" => "MetaLeft",
        "MetaLeft" => "AltLeft",
        "AltRight" => "MetaRight",
        "MetaRight" => "AltRight",
        c => c,
    }
}

/// Keys of one height-1 row from column `x`, side by side.
fn row(v: &mut Vec<KeyDef>, y: f64, mut x: f64, keys: &[(&'static str, f64)]) {
    for &(code, w) in keys {
        v.push((code, x, y, w, 1.0));
        x += w;
    }
}

/// A built keyboard: what `Cat3d` holds for the shown one, kept for the others.
pub(super) struct Board {
    layout: KeyboardLayout,
    base: usize,
    keys: Vec<Key>,
    cap_meshes: Vec<usize>,
    half: f64,
    back_z: f64,
}

impl Cat3d {
    /// Keyboard: the group, then the 60% board.
    pub(super) fn build_keyboard(&mut self) {
        self.keyboard = self.node(None, DVec3::ZERO);
        self.name("keyboardGroup", self.keyboard);
        let board = self.build_board(KeyboardLayout::Compact);
        self.install_board(board);
    }

    /// One layout's base, caps (one instanced mesh per key size) and letter planes, under the keyboard group.
    fn build_board(&mut self, layout: KeyboardLayout) -> Board {
        let unit = layout.unit();
        let defs = layout.keys();
        let cols = defs.iter().map(|d| d.1 + d.3).fold(0.0, f64::max);
        let rows = defs.iter().map(|d| d.2 + d.4).fold(0.0, f64::max);
        let base_mesh = self.mesh(rounded_slab(unit * cols + 0.2, unit * rows + 0.2, 0.11, 0.1));
        let base = self.part(Some(self.keyboard), base_mesh, hex("#22231f"), Side::Front);
        self.nodes[base].pos = DVec3::new(KEYBOARD_X, 0.0, Z0 + unit * rows / 2.0);
        // The 60% keeps the JS names.
        if layout == KeyboardLayout::Compact {
            self.name("keyboardBase", base);
        }
        let positions = &self.meshes[base_mesh].positions;
        let half = positions.iter().map(|p| p[0] as f64).fold(f64::MIN, f64::max);
        let back_z = self.nodes[base].pos.z + positions.iter().map(|p| p[2] as f64).fold(f64::MAX, f64::min);
        // The letters' textures follow the ones made so far (the 60%'s start at TEX_LABEL).
        let first_tex = self.tex.list.len().max(textures::TEX_LABEL as usize) as u16;
        let mut sizes: Vec<(f64, f64)> = Vec::new();
        let mut cap_meshes = Vec::new();
        let mut label_meshes: Vec<(f64, usize)> = Vec::new();
        let mut keys = Vec::with_capacity(defs.len());
        for &(code, cx, cy, w, h) in &defs {
            let code = if self.windows_keys { windows_code(code) } else { code };
            let group = match sizes.iter().position(|s| *s == (w, h)) {
                Some(g) => g,
                None => {
                    sizes.push((w, h));
                    let m = rounded_slab(w * unit - 0.03, h * unit - 0.03, 0.035, 0.09)
                        .transformed(DMat4::from_translation(DVec3::new(0.0, -0.045, 0.0)));
                    cap_meshes.push(self.mesh(m));
                    sizes.len() - 1
                }
            };
            let accent = code == "Enter" || code == "Backquote";
            let modifier = (w > 1.0 && code != "Space") || code.starts_with("Alt") || code.starts_with("Meta") || code.starts_with("Control");
            let base = hex(if accent { "#f2b25c" } else if modifier { "#e3dfce" } else { "#fbfbf3" });
            // The letter plane over the cap (capLetters, off by default), mapped with the key's letter canvas.
            // shortcut: not raycast, though the JS's keyAt also answers from a shown letter; upgrade if cap
            // letters ship.
            let plane_mesh = match label_meshes.iter().find(|(lw, _)| *lw == w) {
                Some(&(_, m)) => m,
                None => {
                    let m = self.mesh(uv::plane(w * unit - 0.05, unit - 0.05, 0.0));
                    label_meshes.push((w, m));
                    m
                }
            };
            let label = self.part(Some(self.keyboard), plane_mesh, DVec3::ONE, Side::Front);
            let texture = first_tex + keys.len() as u16;
            let p = self.part_mut(label);
            *p = p.decal(texture);
            (p.order, p.raycast) = (2, false);
            self.nodes[label].rot = DVec3::new(-PI / 2.0, 0.0, PI);
            self.nodes[label].visible = false;
            if layout == KeyboardLayout::Compact {
                self.name(format!("looks.labels.{code}"), label);
            }
            let ox = (cols / 2.0 - (cx + w / 2.0)) * unit;
            keys.push(Key {
                code,
                group,
                ox,
                x: KEYBOARD_X + ox,
                y: 0.145,
                z: Z0 + (rows - (cy + h / 2.0)) * unit,
                w: w * unit,
                units: w,
                tex: texture,
                base,
                tint: base,
                down: false,
                glow: 0.0,
                label,
            });
        }
        Board { layout, base, keys, cap_meshes, half, back_z }
    }

    fn install_board(&mut self, b: Board) {
        self.layout = b.layout;
        self.keyboard_base = b.base;
        self.keys = b.keys;
        self.cap_meshes = b.cap_meshes;
        self.kb_half = b.half;
        self.kb_back_z = b.back_z;
        self.sync_labels();
    }

    /// The app's keyboardLayout: the shown board swaps for that layout's (built now the first time). Held keys stay
    /// held on the new board; a paw on its way to a key lands on nothing.
    pub fn set_keyboard_layout(&mut self, layout: KeyboardLayout) {
        if layout == self.layout {
            return;
        }
        let letters = self.keys.first().is_some_and(|k| self.nodes[k.label].visible);
        let old = Board {
            layout: self.layout,
            base: self.keyboard_base,
            keys: std::mem::take(&mut self.keys),
            cap_meshes: std::mem::take(&mut self.cap_meshes),
            half: self.kb_half,
            back_z: self.kb_back_z,
        };
        self.nodes[old.base].visible = false;
        for k in &old.keys {
            self.nodes[k.label].visible = false;
        }
        let kept = self.boards.iter().position(|b| b.layout == layout).map(|i| self.boards.swap_remove(i));
        self.boards.push(old);
        let fresh = kept.is_none();
        let board = match kept {
            Some(b) => b,
            None => self.build_board(layout),
        };
        self.install_board(board);
        self.nodes[self.keyboard_base].visible = true;
        self.apply_board_color();
        for k in 0..self.keys.len() {
            let key = &mut self.keys[k];
            key.down = self.down.contains_key(key.code);
            key.glow = 0.0;
            self.nodes[key.label].visible = letters;
        }
        // Key indices into the old board.
        for leg in &mut self.legs {
            leg.pending = None;
        }
        self.tail_tap.pending = None;
        self.overlay.forget_keys();
        if fresh {
            self.paint_labels();
        }
        // Places the keys, the base and the toy mouse for this board's width.
        self.set_left_mouse(self.mouse_sign < 0.0);
        // The app draws and picks before the next animate: the new board's nodes need their matrices now.
        update_world_matrices(&self.nodes, &mut self.world, &mut self.hidden_scratch);
    }

    /// Windows key labels and order: ctrl, win, alt and alt, win, (menu,) ctrl around the space bar. The built boards
    /// trade their Alt and Meta codes in place and repaint their letters; boards built later follow.
    pub fn set_windows_keys(&mut self, on: bool) {
        if on == self.windows_keys {
            return;
        }
        self.windows_keys = on;
        let mut rows = Vec::new();
        for k in self.keys.iter_mut().chain(self.boards.iter_mut().flat_map(|b| b.keys.iter_mut())) {
            k.code = windows_code(k.code);
            rows.push((k.code, k.units, k.tex));
        }
        self.paint_label_rows(rows);
    }

    /// The board's colour from `board_tone` (the native app's choice) or else the BoardColor option.
    pub fn set_board_tone(&mut self, tone: Option<BoardTone>) {
        self.board_tone = tone;
        self.apply_board_color();
    }

    /// The Auto board's colour: the fur a shade darker, so the light caps still stand out on a white cat's board.
    pub(super) fn fur_shade(&self) -> DVec3 {
        hex(&self.looks.current.fur) * 0.88
    }

    pub(super) fn apply_board_color(&mut self) {
        let color = match self.board_tone {
            // The board Fur gives a siamese (its fur, a shade darker).
            Some(BoardTone::White) => hex("#e2d6c0") * 0.88,
            Some(BoardTone::Fur) => self.fur_shade(),
            None => hex(if self.board_color.is_empty() { "#22231f" } else { &self.board_color }),
        };
        let node = self.keyboard_base;
        self.part_mut(node).color = color;
    }

    /// syncKey's label half: each letter plane just above its cap.
    fn sync_labels(&mut self) {
        for k in &self.keys {
            self.nodes[k.label].pos = DVec3::new(k.x, k.y + 0.047, k.z);
        }
    }

    /// Board dip on a paw landing; caps sink while held and their glow fades.
    pub(super) fn animate_keyboard(&mut self, st: &Step) {
        let Step { now, dt, .. } = *st;
        let dip = (-(now - self.jolt) / 55.0).exp() * 0.03;
        let kb = &mut self.nodes[self.keyboard];
        kb.pos.x = self.kb_scene.x;
        kb.pos.y = self.kb_scene.y - dip;
        kb.pos.z = self.kb_scene.z;
        kb.rot = DVec3::new(self.kb_scene.pitch, 0.0, self.kb_scene.tilt);
        for k in &mut self.keys {
            if !k.down && k.glow > 0.0 {
                k.glow = (k.glow - dt * 5.0).max(0.0);
            }
            k.y = 0.145 - if k.down { 0.045 } else { 0.0 };
            k.tint = k.base.lerp(self.key_glow, k.glow);
        }
        self.sync_labels();
    }

    /// setLeftMouse: the toy mouse (and the board's offset) to the left or right of the desk.
    pub(super) fn set_left_mouse(&mut self, left: bool) {
        self.mouse_sign = if left { -1.0 } else { 1.0 };
        self.mouse_paw = if left { R } else { L };
        self.nodes[self.keyboard_base].pos.x = KEYBOARD_X * self.mouse_sign;
        for k in &mut self.keys {
            k.x = KEYBOARD_X * self.mouse_sign + k.ox;
        }
        // A wider board pushes the toy mouse out by as much.
        let wider = if self.layout == KeyboardLayout::Compact { 0.0 } else { self.kb_half - COMPACT_HALF };
        self.mouse_rest.x = (-1.795 + KEYBOARD_X - wider) * self.mouse_sign;
        self.sync_labels();
    }
}
