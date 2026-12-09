//! Keys: the KeyboardEvent codes the models use and the Windows virtual keys the hook reports (cat3dMap.ts).

/// cat3dMap.ts CODE_TO_VK.
pub const CODE_TO_VK: [(&str, u32); 104] = [
    ("Escape", 0x1b), ("Backquote", 0xc0), ("Digit1", 0x31), ("Digit2", 0x32), ("Digit3", 0x33), ("Digit4", 0x34), ("Digit5", 0x35),
    ("Digit6", 0x36), ("Digit7", 0x37), ("Digit8", 0x38), ("Digit9", 0x39), ("Digit0", 0x30), ("Minus", 0xbd), ("Equal", 0xbb),
    ("Backspace", 0x08), ("Tab", 0x09), ("KeyQ", 0x51), ("KeyW", 0x57), ("KeyE", 0x45), ("KeyR", 0x52), ("KeyT", 0x54), ("KeyY", 0x59),
    ("KeyU", 0x55), ("KeyI", 0x49), ("KeyO", 0x4f), ("KeyP", 0x50), ("BracketLeft", 0xdb), ("BracketRight", 0xdd), ("Backslash", 0xdc),
    ("CapsLock", 0x14), ("KeyA", 0x41), ("KeyS", 0x53), ("KeyD", 0x44), ("KeyF", 0x46), ("KeyG", 0x47), ("KeyH", 0x48), ("KeyJ", 0x4a),
    ("KeyK", 0x4b), ("KeyL", 0x4c), ("Semicolon", 0xba), ("Quote", 0xde), ("Enter", 0x0d), ("ShiftLeft", 0xa0), ("KeyZ", 0x5a),
    ("KeyX", 0x58), ("KeyC", 0x43), ("KeyV", 0x56), ("KeyB", 0x42), ("KeyN", 0x4e), ("KeyM", 0x4d), ("Comma", 0xbc), ("Period", 0xbe),
    ("Slash", 0xbf), ("ShiftRight", 0xa1), ("ControlLeft", 0xa2), ("MetaLeft", 0x5b), ("AltLeft", 0xa4), ("Space", 0x20),
    ("AltRight", 0xa5), ("MetaRight", 0x5c), ("ContextMenu", 0x5d), ("ControlRight", 0xa3), ("ArrowLeft", 0x25),
    ("ArrowDown", 0x28), ("ArrowUp", 0x26), ("ArrowRight", 0x27), ("F1", 0x70), ("F2", 0x71), ("F3", 0x72), ("F4", 0x73), ("F5", 0x74),
    ("F6", 0x75), ("F7", 0x76), ("F8", 0x77), ("F9", 0x78), ("F10", 0x79), ("F11", 0x7a), ("F12", 0x7b), ("PrintScreen", 0x2c),
    ("ScrollLock", 0x91), ("Pause", 0x13), ("Insert", 0x2d), ("Home", 0x24), ("PageUp", 0x21), ("Delete", 0x2e), ("End", 0x23),
    ("PageDown", 0x22), ("NumLock", 0x90), ("NumpadDivide", 0x6f), ("NumpadMultiply", 0x6a), ("NumpadSubtract", 0x6d),
    ("Numpad7", 0x67), ("Numpad8", 0x68), ("Numpad9", 0x69), ("NumpadAdd", 0x6b), ("Numpad4", 0x64), ("Numpad5", 0x65),
    ("Numpad6", 0x66), ("Numpad1", 0x61), ("Numpad2", 0x62), ("Numpad3", 0x63), ("Numpad0", 0x60), ("NumpadDecimal", 0x6e),
    ("NumpadEnter", 0x10d),
];

/// vkToCode: the KeyboardEvent code of a Windows virtual key, as the hook reports them; unknown keys get `Vk<hex>`.
pub fn code_for_vk(vk: u32) -> String {
    let generic = match vk {
        0x10 => Some("ShiftLeft"),
        0x11 => Some("ControlLeft"),
        0x12 => Some("AltLeft"),
        _ => None,
    };
    generic
        .or_else(|| CODE_TO_VK.iter().find(|(_, v)| *v == vk).map(|(c, _)| *c))
        .map(str::to_string)
        .unwrap_or_else(|| format!("Vk{vk:x}"))
}

pub fn vk_for_code(code: &str) -> Option<u32> {
    CODE_TO_VK.iter().find(|(c, _)| *c == code).map(|(_, v)| *v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_and_vks_round_trip() {
        for (code, vk) in CODE_TO_VK {
            assert_eq!(vk_for_code(code), Some(vk));
            assert_eq!(code_for_vk(vk), code);
        }
    }

    #[test]
    fn generic_modifiers_and_unknown_keys() {
        assert_eq!(code_for_vk(0x10), "ShiftLeft");
        assert_eq!(code_for_vk(0x11), "ControlLeft");
        assert_eq!(code_for_vk(0x12), "AltLeft");
        assert_eq!(code_for_vk(0x7c), "Vk7c");
        assert_eq!(vk_for_code("Vk7c"), None);
    }
}
