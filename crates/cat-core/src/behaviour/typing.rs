//! Keys: held keys for the paws, the tail rule (src/cat/tailKeyTypes.ts, K30) and the typing annoyance.
use super::{CatCore, TailKeyMode};
use crate::keys::code_for_vk;

/// Presses in the last 1000 ms (this one included) from which the tail takes Space.
pub const TAIL_SPACE_MIN_KEYS_PER_S: usize = 6;
/// The screen-right paw counts as busy this long after it tapped a key.
pub const PAW_BUSY_MS: f64 = 135.0;
/// A pointer move this recent counts as mousing.
const MOUSING_MS: f64 = 320.0;

/// The keys the screen-right paw types (cat3dMap.ts RIGHT_PAW_CODES).
pub const RIGHT_PAW_CODES: [&str; 33] = [
    "Escape", "F1", "F2", "F3", "F4", "F5", "Backquote", "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Tab", "KeyQ",
    "KeyW", "KeyE", "KeyR", "KeyT", "CapsLock", "KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "ShiftLeft", "KeyZ", "KeyX", "KeyC",
    "KeyV", "KeyB", "ControlLeft", "AltLeft", "MetaLeft",
];

pub struct TailKeyContext {
    pub is_space: bool,
    /// A key the screen-right paw would type.
    pub on_tail_half: bool,
    /// Keys held by the paws (not by the tail).
    pub paw_keys_held: usize,
    /// The screen-right paw holds a key or tapped < PAW_BUSY_MS ago.
    pub tail_paw_busy: bool,
    /// A mouse button down, or the pointer moved < 320 ms ago.
    pub mousing: bool,
    pub keys_last_second: usize,
}

pub fn tail_takes_key(mode: TailKeyMode, c: &TailKeyContext) -> bool {
    if mode == TailKeyMode::Off {
        return false;
    }
    if c.is_space && c.keys_last_second >= TAIL_SPACE_MIN_KEYS_PER_S {
        return true;
    }
    let paws_busy = c.paw_keys_held >= 2 || (c.mousing && c.tail_paw_busy);
    paws_busy && (c.on_tail_half || c.is_space)
}

fn right_paw(code: &str) -> bool {
    RIGHT_PAW_CODES.contains(&code)
}

impl CatCore {
    pub(super) fn on_key_down(&mut self, vk: u32, repeat: bool) {
        self.touch();
        if repeat || self.paused {
            return;
        }
        let code = code_for_vk(vk);
        if self.keys.contains(&code) {
            return;
        }
        let now = self.now;
        self.key_times.retain(|t| now - t < 1000.0);
        self.key_times.push(now);
        let paw_keys: Vec<&String> = self.keys.iter().filter(|k| !self.tail_keys.contains(k)).collect();
        let on_tail_half = right_paw(&code);
        let takes = tail_takes_key(
            self.s.tail_key_mode,
            &TailKeyContext {
                is_space: code == "Space",
                on_tail_half,
                paw_keys_held: paw_keys.len(),
                tail_paw_busy: paw_keys.iter().any(|k| right_paw(k)) || now - self.right_tap_at < PAW_BUSY_MS,
                mousing: self.s.use_mouse && (!self.buttons.is_empty() || now - self.last_mouse_at < MOUSING_MS),
                keys_last_second: self.key_times.len(),
            },
        );
        if takes {
            self.tail_keys.push(code.clone());
        } else if on_tail_half {
            self.right_tap_at = now;
        }
        self.press_key(code);
        if !self.privacy {
            self.annoyance.on_key_down(now, &self.key_times);
        }
        self.step_annoy(now);
    }

    pub(super) fn on_key_up(&mut self, vk: u32) {
        self.touch();
        let code = code_for_vk(vk);
        self.tail_keys.retain(|k| *k != code);
        if let Some(i) = self.keys.iter().position(|k| *k == code) {
            self.keys.remove(i);
            self.push_input();
        }
    }
}
