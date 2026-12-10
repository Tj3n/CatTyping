//! The desk keyboard: base, instanced caps per key width, key sink and glow.
use super::*;

// The macOS key rows of KEY_ROWS: code and width in key units.
const KEY_ROWS: [&[(&str, f64)]; 5] = [
    &[("Backquote", 1.0), ("Digit1", 1.0), ("Digit2", 1.0), ("Digit3", 1.0), ("Digit4", 1.0), ("Digit5", 1.0), ("Digit6", 1.0), ("Digit7", 1.0), ("Digit8", 1.0), ("Digit9", 1.0), ("Digit0", 1.0), ("Minus", 1.0), ("Equal", 1.0), ("Backspace", 2.0)],
    &[("Tab", 1.5), ("KeyQ", 1.0), ("KeyW", 1.0), ("KeyE", 1.0), ("KeyR", 1.0), ("KeyT", 1.0), ("KeyY", 1.0), ("KeyU", 1.0), ("KeyI", 1.0), ("KeyO", 1.0), ("KeyP", 1.0), ("BracketLeft", 1.0), ("BracketRight", 1.0), ("Backslash", 1.5)],
    &[("CapsLock", 1.75), ("KeyA", 1.0), ("KeyS", 1.0), ("KeyD", 1.0), ("KeyF", 1.0), ("KeyG", 1.0), ("KeyH", 1.0), ("KeyJ", 1.0), ("KeyK", 1.0), ("KeyL", 1.0), ("Semicolon", 1.0), ("Quote", 1.0), ("Enter", 2.25)],
    &[("ShiftLeft", 2.25), ("KeyZ", 1.0), ("KeyX", 1.0), ("KeyC", 1.0), ("KeyV", 1.0), ("KeyB", 1.0), ("KeyN", 1.0), ("KeyM", 1.0), ("Comma", 1.0), ("Period", 1.0), ("Slash", 1.0), ("ShiftRight", 2.75)],
    &[("ControlLeft", 1.25), ("AltLeft", 1.25), ("MetaLeft", 1.25), ("Space", 7.5), ("MetaRight", 1.25), ("AltRight", 1.25), ("ControlRight", 1.25)],
];

impl Cat3d {
    /// Keyboard: base and one instanced cap mesh per key width.
    pub(super) fn build_keyboard(&mut self) {
        self.keyboard = self.node(None, DVec3::ZERO);
        self.name("keyboardGroup", self.keyboard);
        let base_mesh = self.mesh(rounded_slab(UNIT * 15.0 + 0.2, UNIT * 5.0 + 0.2, 0.11, 0.1));
        let base = self.part(Some(self.keyboard), base_mesh, hex("#22231f"), Side::Front);
        self.nodes[base].pos = DVec3::new(KEYBOARD_X, 0.0, Z0 + UNIT * 2.5);
        self.name("keyboardBase", base);
        self.keyboard_base = base;
        let positions = &self.meshes[base_mesh].positions;
        self.kb_half = positions.iter().map(|p| p[0] as f64).fold(f64::MIN, f64::max);
        self.kb_back_z = self.nodes[base].pos.z + positions.iter().map(|p| p[2] as f64).fold(f64::MAX, f64::min);
        let mut widths: Vec<f64> = Vec::new();
        let mut label_meshes: Vec<(f64, usize)> = Vec::new();
        for (r, row) in KEY_ROWS.iter().enumerate() {
            let mut cursor = 0.0;
            for &(code, w) in row.iter() {
                let group = match widths.iter().position(|x| *x == w) {
                    Some(g) => g,
                    None => {
                        widths.push(w);
                        let m = rounded_slab(w * UNIT - 0.03, UNIT - 0.03, 0.035, 0.09)
                            .transformed(DMat4::from_translation(DVec3::new(0.0, -0.045, 0.0)));
                        let id = self.mesh(m);
                        self.cap_meshes.push(id);
                        widths.len() - 1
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
                        let m = self.mesh(uv::plane(w * UNIT - 0.05, UNIT - 0.05, 0.0));
                        label_meshes.push((w, m));
                        m
                    }
                };
                let label = self.part(Some(self.keyboard), plane_mesh, DVec3::ONE, Side::Front);
                let texture = textures::TEX_LABEL + self.keys.len() as u16;
                let p = self.part_mut(label);
                *p = p.decal(texture);
                (p.order, p.raycast) = (2, false);
                self.nodes[label].rot = DVec3::new(-PI / 2.0, 0.0, PI);
                self.nodes[label].visible = false;
                self.name(format!("looks.labels.{code}"), label);
                self.keys.push(Key {
                    code,
                    group,
                    ox: (7.5 - (cursor + w / 2.0)) * UNIT,
                    x: KEYBOARD_X + (7.5 - (cursor + w / 2.0)) * UNIT,
                    y: 0.145,
                    z: Z0 + (4.0 - r as f64 + 0.5) * UNIT,
                    w: w * UNIT,
                    base,
                    tint: base,
                    down: false,
                    glow: 0.0,
                    label,
                });
                cursor += w;
            }
        }
        self.sync_labels();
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
        kb.rot.z = self.kb_scene.tilt;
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
        self.mouse_rest.x = (-1.795 + KEYBOARD_X) * self.mouse_sign;
        self.sync_labels();
    }
}
