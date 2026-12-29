use cat_core::behaviour::MUSIC_BOX_TYPES;
use cat_core::looks::{CAPE_HEMS, CAPE_PATTERNS};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

fn default_cat_breed() -> String {
    "black".to_string()
}

fn default_mcp_enabled() -> bool {
    false
}

fn default_pointer_auto() -> bool {
    true
}

fn default_cat_uses_mouse() -> bool {
    true
}

fn default_privacy_password_guard() -> bool {
    true
}

fn default_expression_hotkeys() -> bool {
    true
}

pub fn default_pause_hotkey() -> String {
    "Alt+Shift+P".to_string()
}

/// Canonicalizes a user-configured global Pause/Resume hotkey string (e.g. `"Ctrl+Alt+P"`,
/// `"Alt+Shift+P"`, `"F9"`, or `""` when disabled). Returns `""` if disabled or invalid.
pub fn normalize_pause_hotkey(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("none")
        || trimmed.eq_ignore_ascii_case("off")
    {
        return String::new();
    }
    let mut has_ctrl = false;
    let mut has_alt = false;
    let mut has_shift = false;
    let mut key: Option<String> = None;

    for part in trimmed.split('+') {
        let token = part.trim();
        if token.is_empty() {
            continue;
        }
        let lower = token.to_ascii_lowercase();
        match lower.as_str() {
            "ctrl" | "control" | "cmd" | "command" | "meta" | "super" => {
                has_ctrl = true;
                continue;
            }
            "alt" | "option" | "opt" => {
                has_alt = true;
                continue;
            }
            "shift" => {
                has_shift = true;
                continue;
            }
            _ => {}
        }
        if key.is_some() {
            return String::new();
        }
        let canonical = canonicalize_hotkey_key(&lower);
        if canonical.is_none() {
            return String::new();
        }
        key = canonical;
    }

    let Some(k) = key else {
        return String::new();
    };
    let is_standalone_safe = matches!(
        k.as_str(),
        "F1" | "F2"
            | "F3"
            | "F4"
            | "F5"
            | "F6"
            | "F7"
            | "F8"
            | "F9"
            | "F10"
            | "F11"
            | "F12"
            | "Pause"
            | "ScrollLock"
    );
    if !is_standalone_safe && !has_ctrl && !has_alt && !has_shift {
        return String::new();
    }

    let mut out: Vec<&str> = Vec::with_capacity(4);
    if has_ctrl {
        out.push("Ctrl");
    }
    if has_alt {
        out.push("Alt");
    }
    if has_shift {
        out.push("Shift");
    }
    out.push(&k);
    out.join("+")
}

fn canonicalize_hotkey_key(lower: &str) -> Option<String> {
    if lower.len() == 1 {
        let ch = lower.chars().next()?;
        if ch.is_ascii_alphabetic() {
            return Some(ch.to_ascii_uppercase().to_string());
        }
        if ch.is_ascii_digit() {
            return Some(ch.to_string());
        }
    }
    if let Some(rest) = lower.strip_prefix("key") {
        if rest.len() == 1 && rest.chars().next()?.is_ascii_alphabetic() {
            return Some(rest.to_ascii_uppercase());
        }
    }
    if let Some(rest) = lower.strip_prefix("digit") {
        if rest.len() == 1 && rest.chars().next()?.is_ascii_digit() {
            return Some(rest.to_string());
        }
    }
    if let Some(rest) = lower.strip_prefix('f') {
        if let Ok(n) = rest.parse::<u8>() {
            if (1..=12).contains(&n) {
                return Some(format!("F{n}"));
            }
        }
    }
    let named = match lower {
        "pause" => "Pause",
        "scrolllock" | "scroll" => "ScrollLock",
        "insert" | "ins" => "Insert",
        "delete" | "del" => "Delete",
        "home" => "Home",
        "end" => "End",
        "pageup" | "pgup" => "PageUp",
        "pagedown" | "pgdn" => "PageDown",
        "space" | "spacebar" => "Space",
        "backquote" | "`" | "~" => "Backquote",
        "minus" | "-" => "Minus",
        "equal" | "=" => "Equal",
        "bracketleft" | "[" => "BracketLeft",
        "bracketright" | "]" => "BracketRight",
        "semicolon" | ";" => "Semicolon",
        "quote" | "'" => "Quote",
        "comma" | "," => "Comma",
        "period" | "." => "Period",
        "slash" | "/" => "Slash",
        "backslash" | "\\" => "Backslash",
        _ => return None,
    };
    Some(named.to_string())
}

/// Parses a normalized hotkey spec into `(ctrl, alt, shift, win_vk)` for OS registration & matching.
pub fn parse_pause_hotkey_vk(raw: &str) -> Option<(bool, bool, bool, u32)> {
    let norm = normalize_pause_hotkey(raw);
    if norm.is_empty() {
        return None;
    }
    let mut ctrl = false;
    let mut alt = false;
    let mut shift = false;
    let mut vk: Option<u32> = None;
    for part in norm.split('+') {
        match part {
            "Ctrl" => ctrl = true,
            "Alt" => alt = true,
            "Shift" => shift = true,
            k => {
                vk = hotkey_key_to_win_vk(k);
            }
        }
    }
    Some((ctrl, alt, shift, vk?))
}

fn hotkey_key_to_win_vk(key: &str) -> Option<u32> {
    if key.len() == 1 {
        let b = key.as_bytes()[0];
        if b.is_ascii_uppercase() || b.is_ascii_digit() {
            return Some(u32::from(b));
        }
    }
    if let Some(rest) = key.strip_prefix('F') {
        if let Ok(n) = rest.parse::<u32>() {
            if (1..=12).contains(&n) {
                return Some(0x70 + (n - 1));
            }
        }
    }
    let code = match key {
        "Pause" => 0x13,
        "ScrollLock" => 0x91,
        "Insert" => 0x2D,
        "Delete" => 0x2E,
        "Home" => 0x24,
        "End" => 0x23,
        "PageUp" => 0x21,
        "PageDown" => 0x22,
        "Space" => 0x20,
        "Backquote" => 0xC0,
        "Minus" => 0xBD,
        "Equal" => 0xBB,
        "BracketLeft" => 0xDB,
        "BracketRight" => 0xDD,
        "Semicolon" => 0xBA,
        "Quote" => 0xDE,
        "Comma" => 0xBC,
        "Period" => 0xBE,
        "Slash" => 0xBF,
        "Backslash" => 0xDC,
        _ => return None,
    };
    Some(code)
}

fn default_autostart() -> bool {
    false
}

fn default_mcp_port() -> u16 {
    27420
}

pub fn default_opacity() -> f64 {
    1.0
}

pub fn normalize_opacity(raw: f64) -> f64 {
    if !raw.is_finite() {
        return default_opacity();
    }
    let normalized = if (10.0..=100.0).contains(&raw) {
        raw / 100.0
    } else {
        raw
    };
    normalized.clamp(0.20, 1.0)
}

pub fn default_sound_volume() -> f64 {
    1.0
}

pub fn normalize_sound_volume(raw: f64) -> f64 {
    if !raw.is_finite() {
        return default_sound_volume();
    }
    let normalized = if (10.0..=100.0).contains(&raw) {
        raw / 100.0
    } else {
        raw
    };
    normalized.clamp(0.0, 1.0)
}

/// What a file without a colour gets: from before the collar, so nothing is worn (`normalize_neck`).
pub fn default_collar_color() -> String {
    "none".to_string()
}

/// One of the names, or (K75) a hex colour as "#rrggbb"; anything else is "none".
pub fn normalize_collar_color(raw: &str) -> String {
    if let Some(hex) = cat_core::skins::hex6(Some(raw)) {
        return hex;
    }
    match raw.trim().to_ascii_lowercase().as_str() {
        "red" => "red".to_string(),
        "blue" => "blue".to_string(),
        "pink" => "pink".to_string(),
        "green" => "green".to_string(),
        "black" => "black".to_string(),
        "grey" => "grey".to_string(),
        _ => "none".to_string(),
    }
}

/// K61: the hat the 3D cat wears, "none" or one of cat-scene3d's HAT_IDS.
pub fn default_hat() -> String {
    "none".to_string()
}

pub fn normalize_hat(raw: &str) -> String {
    let id = raw.trim().to_ascii_lowercase();
    if cat_scene3d::HAT_IDS.contains(&id.as_str()) { id } else { default_hat() }
}

/// K67: with Random Hat Daily on, puts on another hat the first time it is asked on a new `day` (the local date);
/// true when it did. `roll` picks among the hats the cat did not have yesterday: not the one it wears, nor the last one
/// picked here, which the user may have swapped by hand since. While CatTyping+ is locked only the free hats count (K112);
/// when none of those is left, yesterday's pick may come back.
pub fn apply_daily_hat(s: &mut AppSettings, day: &str, roll: usize, unlocked: bool) -> bool {
    if !s.random_hat_daily || s.random_hat_day == day {
        return false;
    }
    let pool: &[&str] = if unlocked { &cat_scene3d::HAT_IDS } else { &cat_scene3d::FREE_HATS };
    let mut others: Vec<&str> = pool.iter().copied().filter(|id| *id != s.hat && *id != s.random_hat_last).collect();
    if others.is_empty() {
        others = pool.iter().copied().filter(|id| *id != s.hat).collect();
    }
    s.hat = others[roll % others.len()].to_string();
    s.random_hat_last = s.hat.clone();
    s.random_hat_day = day.to_string();
    if s.neckwear_follow_hat {
        wear_hat_color(s);
    }
    true
}

/// K99: the neckwear takes the hat's colour. A cat with no hat keeps what it has.
fn wear_hat_color(s: &mut AppSettings) {
    if let Some(i) = cat_scene3d::HAT_IDS.iter().position(|id| *id == s.hat) {
        s.collar_color = cat_scene3d::HAT_COLORS[i].to_string();
    }
}

/// K99: with `neckwear_follow_hat` on, a new hat (or the switch just turned on) brings the hat's colour; a neckwear
/// colour that changed from `prev` is the user's own, and turns the switch off.
pub fn follow_hat(prev: &AppSettings, s: &mut AppSettings) {
    if !s.neckwear_follow_hat {
        return;
    }
    if s.collar_color != prev.collar_color {
        s.neckwear_follow_hat = false;
    } else if s.hat != prev.hat || !prev.neckwear_follow_hat {
        wear_hat_color(s);
    }
}

/// K62: what the cat wears in the collar colour: "collar", "scarf", (K116) "cape" or (K111) "none".
pub fn default_neckwear() -> String {
    "collar".to_string()
}

pub fn normalize_neckwear(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "scarf" => "scarf".to_string(),
        "cape" => "cape".to_string(),
        "none" => "none".to_string(),
        _ => default_neckwear(),
    }
}

/// K116: the cape's pattern, one of cat-core's CAPE_PATTERNS.
pub fn default_cape_pattern() -> String {
    CAPE_PATTERNS[0].to_string()
}

pub fn normalize_cape_pattern(raw: &str) -> String {
    let id = raw.trim().to_ascii_lowercase();
    if CAPE_PATTERNS.contains(&id.as_str()) { id } else { default_cape_pattern() }
}

/// How its lower edge is cut, one of cat-core's CAPE_HEMS.
pub fn default_cape_hem() -> String {
    CAPE_HEMS[0].to_string()
}

pub fn normalize_cape_hem(raw: &str) -> String {
    let id = raw.trim().to_ascii_lowercase();
    if CAPE_HEMS.contains(&id.as_str()) { id } else { default_cape_hem() }
}

fn default_react_to_music() -> bool {
    true
}

/// K132: which music box shows, one of cat-core's MUSIC_BOX_TYPES.
pub fn default_music_box_type() -> String {
    MUSIC_BOX_TYPES[0].to_string()
}

pub fn normalize_music_box_type(raw: &str) -> String {
    let id = raw.trim().to_ascii_lowercase();
    if MUSIC_BOX_TYPES.contains(&id.as_str()) { id } else { default_music_box_type() }
}

/// K111: "none" moved from the colour to the neckwear, so the tail ribbon always has a colour. Settings saved before
/// that with the colour "none" wear nothing, in red.
pub fn normalize_neck(s: &mut AppSettings) {
    s.collar_color = normalize_collar_color(&s.collar_color);
    s.neckwear = normalize_neckwear(&s.neckwear);
    s.cape_pattern = normalize_cape_pattern(&s.cape_pattern);
    s.cape_hem = normalize_cape_hem(&s.cape_hem);
    if s.collar_color == "none" {
        s.collar_color = "red".to_string();
        s.neckwear = "none".to_string();
    }
}

pub fn default_cat_tag_name_for_locale(cat_id: &str, locale: &str) -> &'static str {
    let is_zh = locale
        .trim()
        .replace('_', "-")
        .to_ascii_lowercase()
        .split('-')
        .next()
        .is_some_and(|primary| primary == "zh");
    if is_zh {
        match cat_id {
            "black" => "Kuro",
            "ragdoll" => "朵朵",
            "orange-tabby" => "大橘",
            "calico" => "花卷",
            "tuxedo" => "奥利奥",
            "siamese" => "煤球",
            _ => "",
        }
    } else {
        match cat_id {
            "black" => "Kuro",
            "ragdoll" => "Latte",
            "orange-tabby" => "Mango",
            "calico" => "Mochi",
            "tuxedo" => "Oreo",
            "siamese" => "Mocha",
            _ => "",
        }
    }
}

pub fn normalize_name_tag_text(raw: &str) -> String {
    let collapsed = raw
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    collapsed.chars().take(8).collect()
}

pub fn default_name_tag_material() -> String {
    "silver".to_string()
}

pub fn normalize_name_tag_material(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "gold" => "gold".to_string(),
        "silver" => "silver".to_string(),
        "rose" => "rose".to_string(),
        "cobalt" => "cobalt".to_string(),
        "obsidian" => "obsidian".to_string(),
        "cream" => "cream".to_string(),
        "crimson" => "crimson".to_string(),
        _ => "silver".to_string(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CatNameTagEntry {
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_name_tag_material")]
    pub material: String,
}

pub fn normalize_cat_name_tags(
    raw: BTreeMap<String, CatNameTagEntry>,
) -> BTreeMap<String, CatNameTagEntry> {
    let mut out = BTreeMap::new();
    for (k, v) in raw {
        if out.len() >= 128 {
            break;
        }
        let id = k.trim().to_string();
        if id.is_empty() {
            continue;
        }
        out.insert(
            id,
            CatNameTagEntry {
                hidden: v.hidden,
                name: normalize_name_tag_text(&v.name),
                material: normalize_name_tag_material(&v.material),
            },
        );
    }
    out
}

/// K57: the reminder bubble's look: "ink" (black with a white line, like the cat), "paper", "clear" or "auto"
/// (the line in the cat's accent colour).
pub fn default_reminder_bubble_style() -> String {
    "ink".to_string()
}

/// K59: the cat meows once when a reminder is due.
fn default_reminder_meow() -> bool {
    true
}

fn default_slack_off_minutes() -> u32 {
    3
}

/// The limits of the field in menu.html.
pub fn normalize_slack_off_minutes(raw: u32) -> u32 {
    raw.clamp(1, 120)
}

fn default_reminder_grace_minutes() -> u32 {
    15
}

/// A day at most, as `MAX_GRACE_MINUTES` in `src/reminders/reminders.ts`.
pub fn normalize_reminder_grace_minutes(raw: u32) -> u32 {
    raw.min(1440)
}

pub fn normalize_reminder_bubble_style(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        s @ ("paper" | "clear" | "auto") => s.to_string(),
        _ => default_reminder_bubble_style(),
    }
}

pub fn default_eye_gaze_mode() -> String {
    "screen".to_string()
}

pub fn normalize_eye_gaze_mode(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "window" => "window".to_string(),
        _ => "screen".to_string(),
    }
}

/// The 3D coats the menu offers (the model also has "black-blue" and "black-gold", no longer offered).
pub const MODEL_COAT_IDS: [&str; 14] = [
    "tuxedo",
    "black-green",
    "orange",
    "tabby",
    "calico",
    "white",
    "blue",
    "gray-white",
    "orange-white",
    "tortie",
    "cream",
    "silver",
    "siamese",
    "flame-point",
];

pub fn default_coat_3d() -> String {
    "tuxedo".to_string()
}

/// A coat id the 3D cat knows: a `MODEL_COAT_IDS` id, or a removed one mapped to its successor
/// ("black-blue" and "black-gold" to "black-green"). None for anything else, "" (the removed Same as 2D) too.
pub fn known_coat_3d(raw: &str) -> Option<String> {
    let id = raw.trim().to_ascii_lowercase();
    match id.as_str() {
        "black-blue" | "black-gold" => Some("black-green".to_string()),
        _ if MODEL_COAT_IDS.contains(&id.as_str()) => Some(id),
        _ => None,
    }
}

/// Settings `coat3d` value meaning "draw the custom skin `catBreed` names".
pub const COAT_SKIN: &str = "skin";

/// The one key of `catNameTags` every reader and writer uses: one name tag for the whole cat.
pub const NAME_TAG_KEY: &str = "cat";

/// The en-US menu name of a `MODEL_COAT_IDS` coat (`menu.coat3d_*`), for names of custom skins.
pub fn coat_3d_english_name(id: &str) -> &'static str {
    match id {
        "black-green" => "Black, green eyes",
        "orange" => "Orange tabby",
        "tabby" => "Brown tabby",
        "calico" => "Calico",
        "white" => "White",
        "blue" => "Blue",
        "gray-white" => "Grey and white",
        "orange-white" => "Orange and white",
        "tortie" => "Tortoiseshell",
        "cream" => "Cream tabby",
        "silver" => "Silver",
        "siamese" => "Siamese",
        "flame-point" => "Flame point",
        _ => "Tuxedo",
    }
}

/// The 3D cat's coat chosen in the menu, or `COAT_SKIN`; anything unknown (an old "" too) is the default tuxedo.
pub fn normalize_coat_3d(raw: &str) -> String {
    if raw.trim().eq_ignore_ascii_case(COAT_SKIN) {
        return COAT_SKIN.to_string();
    }
    known_coat_3d(raw).unwrap_or_else(default_coat_3d)
}

/// `"#rgb"` or `"#rrggbb"` in any case becomes lower-case `"#rrggbb"`; anything else is `None`.
pub fn normalize_hex_color(raw: &str) -> Option<String> {
    let hex = raw.trim().strip_prefix('#')?;
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match hex.len() {
        6 => Some(format!("#{}", hex.to_ascii_lowercase())),
        3 => Some(hex.chars().fold("#".to_string(), |mut out, c| {
            out.extend([c.to_ascii_lowercase(); 2]);
            out
        })),
        _ => None,
    }
}

/// The user's colours over a coat (K35, K71). Each field is `"#rrggbb"`, or `""` for the coat's own colour.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Coat3dColors {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub arm_color: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub paw_color: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub eye_color: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub right_eye_color: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ear_color: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub inner_ear_color: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub accent_color: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub body_color: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub marking_color: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub patch_a_color: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub patch_b_color: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub patches_color: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub points_color: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub upper_arm_color: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tail_color: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub left_eye_color: String,
}

impl Coat3dColors {
    /// Every field with its JSON key, so callers do not repeat the list.
    pub fn fields_mut(&mut self) -> [(&'static str, &mut String); 16] {
        [
            ("armColor", &mut self.arm_color),
            ("pawColor", &mut self.paw_color),
            ("eyeColor", &mut self.eye_color),
            ("rightEyeColor", &mut self.right_eye_color),
            ("earColor", &mut self.ear_color),
            ("innerEarColor", &mut self.inner_ear_color),
            ("accentColor", &mut self.accent_color),
            ("bodyColor", &mut self.body_color),
            ("markingColor", &mut self.marking_color),
            ("patchAColor", &mut self.patch_a_color),
            ("patchBColor", &mut self.patch_b_color),
            ("patchesColor", &mut self.patches_color),
            ("pointsColor", &mut self.points_color),
            ("upperArmColor", &mut self.upper_arm_color),
            ("tailColor", &mut self.tail_color),
            ("leftEyeColor", &mut self.left_eye_color),
        ]
    }

    /// Sets the colour `key` ("" gives the part back to the coat); an unknown key or a bad colour is refused.
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        let (_, field) = self.fields_mut().into_iter().find(|(k, _)| *k == key).ok_or_else(|| format!("Unknown colour field '{key}'."))?;
        *field = if value.trim().is_empty() {
            String::new()
        } else {
            normalize_hex_color(value).ok_or_else(|| format!("{key} '{value}' is not a '#rrggbb' colour."))?
        };
        Ok(())
    }
}

/// Keeps model coat ids only, turns colours into `#rrggbb`, and drops bad colours and empty entries.
pub fn normalize_coat_3d_colors(
    map: BTreeMap<String, Coat3dColors>,
) -> BTreeMap<String, Coat3dColors> {
    map.into_iter()
        .filter_map(|(id, mut colors)| {
            let id = id.trim().to_ascii_lowercase();
            let mut any = false;
            for (_, field) in colors.fields_mut() {
                *field = normalize_hex_color(field).unwrap_or_default();
                any |= !field.is_empty();
            }
            (MODEL_COAT_IDS.contains(&id.as_str()) && any).then_some((id, colors))
        })
        .collect()
}

/// 60 fps; 0 is uncapped (the native 3D cat draws at the display's rate) and 30 is eco.
pub fn default_fps_cap() -> u16 {
    60
}

pub fn normalize_fps_cap(raw: u16) -> u16 {
    match raw {
        30 => 30,
        60 => 60,
        _ => 0,
    }
}

pub fn default_language() -> String {
    "en-US".to_string()
}

pub fn normalize_language(raw: &str) -> String {
    crate::i18n::normalize_language_setting(raw)
}

pub fn default_keyboard_layout() -> String {
    if cfg!(feature = "layout-108") {
        "108".to_string()
    } else {
        "65".to_string()
    }
}

/// "65", "tkl" or "108"; anything else (the 2D cat's old "98" and "macbook" too) is the 65.
pub fn normalize_keyboard_layout(raw: &str) -> String {
    match raw.trim() {
        "108" => "108".to_string(),
        "tkl" => "tkl".to_string(),
        _ => "65".to_string(),
    }
}

fn default_keyboard_color_auto() -> bool {
    true
}

pub fn default_tail_key_mode() -> String {
    "smart".to_string()
}

pub fn normalize_tail_key_mode(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "off" => "off".to_string(),
        _ => "smart".to_string(),
    }
}

/// K15: the paw that holds the 3D cat's toy mouse ("right", "left" or "auto").
pub fn default_mouse_hand() -> String {
    "right".to_string()
}

pub fn normalize_mouse_hand(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "left" => "left".to_string(),
        "auto" => "auto".to_string(),
        _ => "right".to_string(),
    }
}

/// A machine whose AI agents report to this CatTyping through a reverse SSH tunnel
/// (`agents/remote.rs`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteAgentHost {
    /// `user@host` or `user@host:port`
    pub target: String,
    #[serde(default = "default_remote_enabled")]
    pub enabled: bool,
    /// Short name shown on this machine's agent bubbles (default: the host's first label).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

fn default_remote_enabled() -> bool {
    true
}

/// K57: how often a reminder comes back (`unit` is "minute", "hour" or "day").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderRepeat {
    pub every: u32,
    pub unit: String,
}

/// K57: one row of the Reminders tab; `src/reminders/reminders.ts` has the same shape and limits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reminder {
    // Defaults so one broken row is dropped by `normalize_reminders` instead of failing the whole settings file.
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// Epoch ms: a one-time reminder's time, or a repeat's anchor.
    #[serde(default)]
    pub at: i64,
    #[serde(default)]
    pub repeat: Option<ReminderRepeat>,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub missed: bool,
    /// Epoch ms: its times up to this one were shown or skipped, so a restart does not show them again.
    #[serde(default)]
    pub done_at: i64,
}

pub const MAX_REMINDERS: usize = 30;

/// Drops rows with a bad or repeated id, cleans names, repeats and intervals, keeps at most `MAX_REMINDERS`.
pub fn normalize_reminders(list: &mut Option<Vec<Reminder>>) {
    let Some(list) = list else { return };
    let mut seen = std::collections::HashSet::new();
    list.retain(|r| {
        !r.id.is_empty()
            && r.id.len() <= 40
            && r.id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            && seen.insert(r.id.clone())
    });
    list.truncate(MAX_REMINDERS);
    for r in list.iter_mut() {
        let name: String = r.name.chars().filter(|c| !c.is_control()).take(40).collect();
        r.name = name.trim().to_string();
        r.repeat = r.repeat.take().and_then(|rep| {
            let (lo, hi) = match rep.unit.as_str() {
                "minute" => (5, 1440),
                "hour" => (1, 999),
                "day" => (1, 365),
                _ => return None,
            };
            Some(ReminderRepeat { every: rep.every.clamp(lo, hi), unit: rep.unit })
        });
    }
}

/// Sets the given fields on the reminder `id`; true only when one of them changed.
pub fn apply_reminder_mark(
    list: &mut [Reminder],
    id: &str,
    enabled: Option<bool>,
    missed: Option<bool>,
    done_at: Option<i64>,
) -> bool {
    let Some(r) = list.iter_mut().find(|r| r.id == id) else { return false };
    let before = (r.enabled, r.missed, r.done_at);
    r.enabled = enabled.unwrap_or(r.enabled);
    r.missed = missed.unwrap_or(r.missed);
    r.done_at = done_at.unwrap_or(r.done_at);
    before != (r.enabled, r.missed, r.done_at)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub x: Option<i32>,
    pub y: Option<i32>,
    #[cfg(any(target_os = "macos", test))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mac_origin_x: Option<f64>,
    #[cfg(any(target_os = "macos", test))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mac_origin_y: Option<f64>,
    #[cfg(target_os = "macos")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_id: Option<String>,
    #[cfg(windows)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub windows_display_id: Option<String>,
    pub scale: f64,
    #[serde(default = "default_opacity")]
    pub opacity: f64,
    pub always_on_top: bool,
    #[serde(default)]
    pub yield_on_fullscreen: bool,
    pub click_through_locked: bool,
    pub show_key_bubbles: bool,
    pub sound_enabled: bool,
    #[serde(default)]
    pub typing_sound_enabled: bool,
    #[serde(default = "default_sound_volume")]
    pub sound_volume: f64,
    #[serde(default)]
    pub sound_muted: bool,
    #[serde(default = "default_expression_hotkeys")]
    pub expression_hotkeys: bool,
    #[serde(default = "default_pause_hotkey")]
    pub pause_hotkey: String,
    #[serde(default = "default_autostart")]
    pub autostart: bool,
    #[serde(default)]
    pub autostart_admin: bool,
    #[serde(default = "default_cat_breed")]
    pub cat_breed: String,
    #[serde(default = "default_mcp_enabled")]
    pub mcp_enabled: bool,
    #[serde(default = "default_mcp_port")]
    pub mcp_port: u16,
    #[serde(default = "default_keyboard_layout")]
    pub keyboard_layout: String,
    #[serde(default)]
    pub trackpad_enabled: bool,
    /// macOS: pick mouse or trackpad on the fly from which one moves the cursor
    /// (overrides `trackpad_enabled` while on).
    #[serde(default = "default_pointer_auto")]
    pub pointer_auto: bool,
    /// K88: off, the cat only watches the pointer, and swipes on the glass for scrolling. The mouse or trackpad stays on the desk.
    #[serde(default = "default_cat_uses_mouse")]
    pub cat_uses_mouse: bool,
    /// K100: while an app uses the microphone, the cat goes to the nearest screen edge and makes no sound. Off by default.
    #[serde(default)]
    pub hide_in_calls: bool,
    /// K133: after `slack_off_minutes` of unbroken work the cat plays an idle scene that input does not end. Off by
    /// default: it takes the paws off the user's typing.
    #[serde(default)]
    pub slack_off: bool,
    #[serde(default = "default_slack_off_minutes")]
    pub slack_off_minutes: u32,
    /// The glass paws swipe the other way up and down (like natural scrolling). Off by default.
    #[serde(default)]
    pub reverse_glass_swipe: bool,
    /// Machines whose agents report through reverse SSH tunnels; used while MCP is on.
    #[serde(default)]
    pub remote_agents: Vec<RemoteAgentHost>,
    #[serde(default)]
    pub white_keyboard: bool,
    /// 3D (native): the keyboard takes the coat's fur colour; off, white_keyboard picks white or black.
    #[serde(default = "default_keyboard_color_auto")]
    pub keyboard_color_auto: bool,
    #[serde(default = "default_privacy_password_guard")]
    pub privacy_password_guard: bool,
    /// macOS "Password Privacy Guard +": opt in to Accessibility (AX password-field detection in
    /// web/Electron logins and the AppKit key fallback). Off by default; turning it on prompts.
    #[serde(default)]
    pub accessibility_access: bool,
    #[serde(default = "default_tail_key_mode")]
    pub tail_key_mode: String,
    #[serde(default = "default_mouse_hand")]
    pub mouse_hand: String,
    #[serde(default = "default_collar_color")]
    pub collar_color: String,
    #[serde(default = "default_hat")]
    pub hat: String,
    #[serde(default)]
    pub random_hat_daily: bool,
    /// The local date `random_hat_daily` last changed the hat; only `apply_daily_hat` sets it.
    #[serde(default)]
    pub random_hat_day: String,
    /// The hat `apply_daily_hat` picked last.
    #[serde(default)]
    pub random_hat_last: String,
    #[serde(default = "default_neckwear")]
    pub neckwear: String,
    /// K116: the cape's pattern.
    #[serde(default = "default_cape_pattern")]
    pub cape_pattern: String,
    #[serde(default = "default_cape_hem")]
    pub cape_hem: String,
    /// K99: the neckwear's colour follows the hat (`follow_hat`).
    #[serde(default)]
    pub neckwear_follow_hat: bool,
    /// K111: the ribbon with a bow on the tail.
    #[serde(default)]
    pub tail_ribbon: bool,
    /// The one switch for K131's sway and K132's music box; off, nothing listens for music (`input::music_detect`).
    #[serde(default = "default_react_to_music")]
    pub react_to_music: bool,
    /// K132: which music box stands behind the tail while music plays (CatTyping+).
    #[serde(default = "default_music_box_type")]
    pub music_box_type: String,
    #[serde(default)]
    pub cat_name_tags: BTreeMap<String, CatNameTagEntry>,
    #[serde(default = "default_eye_gaze_mode")]
    pub eye_gaze_mode: String,
    #[serde(default = "default_coat_3d")]
    pub coat_3d: String,
    /// Colour tweaks per 3D model coat (key: a `MODEL_COAT_IDS` id).
    #[serde(default)]
    pub coat_3d_colors: BTreeMap<String, Coat3dColors>,
    #[serde(default = "default_fps_cap")]
    pub fps_cap: u16,
    /// A frames-per-second readout over the pet.
    #[serde(default)]
    pub show_fps: bool,
    #[serde(default = "default_language")]
    pub language: String,
    /// K57 reminders; None (never edited) makes the menu show the two ready-made rows, switched off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reminders: Option<Vec<Reminder>>,
    #[serde(default = "default_reminder_bubble_style")]
    pub reminder_bubble_style: String,
    #[serde(default = "default_reminder_meow")]
    pub reminder_meow: bool,
    /// K85: the cat meows when an agent reports a finished task, instead of the chime.
    #[serde(default)]
    pub agent_done_meow: bool,
    /// K87: the agent bubbles also show the file, tests, changed lines, progress and time.
    #[serde(default)]
    pub agent_details: bool,
    /// K79: a reminder this many minutes late still shows when the app starts or the computer wakes; 0 is never.
    #[serde(default = "default_reminder_grace_minutes")]
    pub reminder_grace_minutes: u32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            x: None,
            y: None,
            #[cfg(any(target_os = "macos", test))]
            mac_origin_x: None,
            #[cfg(any(target_os = "macos", test))]
            mac_origin_y: None,
            #[cfg(target_os = "macos")]
            display_id: None,
            #[cfg(windows)]
            windows_display_id: None,
            scale: 1.0,
            opacity: default_opacity(),
            always_on_top: true,
            yield_on_fullscreen: false,
            click_through_locked: false,
            show_key_bubbles: true,
            sound_enabled: true,
            typing_sound_enabled: false,
            sound_volume: default_sound_volume(),
            sound_muted: false,
            expression_hotkeys: default_expression_hotkeys(),
            pause_hotkey: default_pause_hotkey(),
            autostart: default_autostart(),
            autostart_admin: false,
            cat_breed: default_cat_breed(),
            mcp_enabled: default_mcp_enabled(),
            mcp_port: default_mcp_port(),
            keyboard_layout: default_keyboard_layout(),
            trackpad_enabled: false,
            pointer_auto: default_pointer_auto(),
            cat_uses_mouse: default_cat_uses_mouse(),
            hide_in_calls: false,
            slack_off: false,
            slack_off_minutes: default_slack_off_minutes(),
            reverse_glass_swipe: false,
            remote_agents: Vec::new(),
            white_keyboard: false,
            keyboard_color_auto: default_keyboard_color_auto(),
            privacy_password_guard: default_privacy_password_guard(),
            accessibility_access: false,
            tail_key_mode: default_tail_key_mode(),
            mouse_hand: default_mouse_hand(),
            collar_color: "red".to_string(),
            hat: default_hat(),
            random_hat_daily: false,
            random_hat_day: String::new(),
            random_hat_last: String::new(),
            neckwear: "none".to_string(),
            cape_pattern: default_cape_pattern(),
            cape_hem: default_cape_hem(),
            neckwear_follow_hat: false,
            tail_ribbon: false,
            react_to_music: default_react_to_music(),
            music_box_type: default_music_box_type(),
            cat_name_tags: BTreeMap::new(),
            eye_gaze_mode: default_eye_gaze_mode(),
            coat_3d: default_coat_3d(),
            coat_3d_colors: BTreeMap::new(),
            fps_cap: default_fps_cap(),
            show_fps: false,
            language: default_language(),
            reminders: None,
            reminder_bubble_style: default_reminder_bubble_style(),
            reminder_meow: default_reminder_meow(),
            agent_done_meow: false,
            agent_details: false,
            reminder_grace_minutes: default_reminder_grace_minutes(),
        }
    }
}

pub fn app_data_dir() -> PathBuf {
    #[cfg(windows)]
    {
        let base = std::env::var("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("."));
        base.join("com.tienvu.cat")
    }
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("."));
        home.join("Library")
            .join("Application Support")
            .join("com.tienvu.cat")
    }
}

pub fn config_path() -> PathBuf {
    app_data_dir().join("settings.json")
}

pub fn load_settings() -> AppSettings {
    fs::read_to_string(config_path())
        .ok()
        .and_then(|content| parse_settings(&content))
        .unwrap_or_default()
}

/// A settings file's JSON, normalised; None when it does not parse. Fields it no longer knows are ignored.
fn parse_settings(content: &str) -> Option<AppSettings> {
    let mut parsed = serde_json::from_str::<AppSettings>(content).ok()?;
    #[cfg(any(target_os = "macos", test))]
    {
        if parsed.mac_origin_x.is_some_and(|v| !v.is_finite()) {
            parsed.mac_origin_x = None;
        }
        if parsed.mac_origin_y.is_some_and(|v| !v.is_finite()) {
            parsed.mac_origin_y = None;
        }
    }
    parsed.scale = parsed.scale.clamp(0.20, 1.50);
    parsed.opacity = normalize_opacity(parsed.opacity);
    parsed.sound_volume = normalize_sound_volume(parsed.sound_volume);
    parsed.keyboard_layout = normalize_keyboard_layout(&parsed.keyboard_layout);
    parsed.tail_key_mode = normalize_tail_key_mode(&parsed.tail_key_mode);
    parsed.mouse_hand = normalize_mouse_hand(&parsed.mouse_hand);
    crate::agents::remote::normalize_hosts(&mut parsed.remote_agents);
    parsed.hat = normalize_hat(&parsed.hat);
    normalize_neck(&mut parsed);
    parsed.music_box_type = normalize_music_box_type(&parsed.music_box_type);
    parsed.cat_name_tags = normalize_cat_name_tags(parsed.cat_name_tags);
    parsed.eye_gaze_mode = normalize_eye_gaze_mode(&parsed.eye_gaze_mode);
    parsed.coat_3d = normalize_coat_3d(&parsed.coat_3d);
    parsed.coat_3d_colors = normalize_coat_3d_colors(parsed.coat_3d_colors);
    parsed.fps_cap = normalize_fps_cap(parsed.fps_cap);
    parsed.language = normalize_language(&parsed.language);
    parsed.pause_hotkey = normalize_pause_hotkey(&parsed.pause_hotkey);
    normalize_reminders(&mut parsed.reminders);
    parsed.reminder_bubble_style = normalize_reminder_bubble_style(&parsed.reminder_bubble_style);
    parsed.reminder_grace_minutes = normalize_reminder_grace_minutes(parsed.reminder_grace_minutes);
    parsed.slack_off_minutes = normalize_slack_off_minutes(parsed.slack_off_minutes);
    Some(parsed)
}

pub fn save_settings(settings: &AppSettings) {
    let _ = try_save_settings(settings);
}

pub fn try_save_settings(settings: &AppSettings) -> std::io::Result<()> {
    static NEXT_WRITE: AtomicUsize = AtomicUsize::new(0);
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(std::io::Error::other)?;
    let write_id = NEXT_WRITE.fetch_add(1, Ordering::Relaxed);
    let temporary_path = path.with_extension(format!("json.{}.{write_id}.tmp", std::process::id()));
    let result = fs::write(&temporary_path, json).and_then(|()| fs::rename(&temporary_path, path));
    if result.is_err() {
        let _ = fs::remove_file(temporary_path);
    }
    result
}

#[cfg(windows)]
pub fn set_windows_autostart(enabled: bool) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_SET_VALUE, REG_SZ,
    };

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    let subkey = to_wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let value_name = to_wide("CatTyping");
    let legacy_value_name = to_wide("KuroCatPet");

    unsafe {
        let mut hkey: HKEY = std::ptr::null_mut();
        let status = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        );
        if status != 0 {
            return Err(format!("RegOpenKeyExW failed with code {}", status));
        }

        // Clean up legacy autostart key so users upgrading from <=v4.2 never run two copies
        let _ = RegDeleteValueW(hkey, legacy_value_name.as_ptr());

        let result = if enabled {
            let exe = std::env::current_exe()
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .to_string();
            let quoted = format!("\"{}\"", exe);
            let data = to_wide(&quoted);
            let byte_len = (data.len() * std::mem::size_of::<u16>()) as u32;
            let st = RegSetValueExW(
                hkey,
                value_name.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr() as *const u8,
                byte_len,
            );
            if st == 0 {
                Ok(())
            } else {
                Err(format!("RegSetValueExW failed with code {}", st))
            }
        } else {
            let _ = RegDeleteValueW(hkey, value_name.as_ptr());
            Ok(())
        };

        RegCloseKey(hkey);
        result
    }
}

#[cfg(target_os = "macos")]
fn launch_agent_path() -> Result<PathBuf, String> {
    let home = std::env::var("HOME").map_err(|e| e.to_string())?;
    Ok(PathBuf::from(home).join("Library").join("LaunchAgents").join("com.tienvu.cat.plist"))
}

#[cfg(target_os = "macos")]
fn current_exe_string() -> Result<String, String> {
    Ok(std::env::current_exe().map_err(|e| e.to_string())?.to_string_lossy().to_string())
}

/// ProcessType Interactive: without it launchd delays the app's timers, and the cat draws at about 17 fps.
#[cfg(target_os = "macos")]
fn launch_agent_plist(exe: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.tienvu.cat</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>ProcessType</key>
    <string>Interactive</string>
</dict>
</plist>
"#,
        exe
    )
}

/// Versions up to 1.3.1 wrote the plist without ProcessType: writes it again, for the next login.
#[cfg(target_os = "macos")]
pub fn refresh_launch_agent() -> Result<(), String> {
    refresh_launch_agent_at(&launch_agent_path()?, &current_exe_string()?)
}

#[cfg(target_os = "macos")]
fn refresh_launch_agent_at(path: &std::path::Path, exe: &str) -> Result<(), String> {
    match fs::read_to_string(path) {
        Ok(old) if !old.contains("<key>ProcessType</key>") => fs::write(path, launch_agent_plist(exe)).map_err(|e| e.to_string()),
        _ => Ok(()),
    }
}

#[cfg(target_os = "macos")]
pub fn set_windows_autostart(enabled: bool) -> Result<(), String> {
    let plist_path = launch_agent_path()?;

    if enabled {
        if let Some(agents_dir) = plist_path.parent() {
            fs::create_dir_all(agents_dir).map_err(|e| e.to_string())?;
        }
        fs::write(plist_path, launch_agent_plist(&current_exe_string()?)).map_err(|e| e.to_string())
    } else {
        if plist_path.exists() {
            let _ = fs::remove_file(plist_path);
        }
        Ok(())
    }
}


#[cfg(windows)]
pub fn create_desktop_shortcut() -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe_str = exe_path.to_string_lossy().replace('\'', "''");
    let work_dir = exe_path
        .parent()
        .map(|p| p.to_string_lossy().replace('\'', "''"))
        .unwrap_or_default();

    let script = format!(
        "$desktop = [Environment]::GetFolderPath('Desktop'); \
         $lnk = Join-Path $desktop 'CatTyping.lnk'; \
         $ws = New-Object -ComObject WScript.Shell; \
         $s = $ws.CreateShortcut($lnk); \
         $s.TargetPath = '{exe}'; \
         $s.WorkingDirectory = '{wd}'; \
         $s.IconLocation = '{exe},0'; \
         $s.Description = 'CatTyping Desktop Companion'; \
         $s.Save(); \
         Write-Output $lnk",
        exe = exe_str,
        wd = work_dir,
    );

    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Failed to invoke PowerShell: {}", e))?;

    if output.status.success() {
        let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Ok(path)
    } else {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(if err.is_empty() {
            "Failed to create desktop shortcut".to_string()
        } else {
            err
        })
    }
}

#[cfg(not(windows))]
pub fn create_desktop_shortcut() -> Result<String, String> {
    Ok("Desktop shortcut is managed via Applications on this OS".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hat_normalizes_safely() {
        assert_eq!(normalize_hat(" Frog "), "frog");
        assert_eq!(normalize_hat("capybara"), "capybara");
        assert_eq!(normalize_hat("tophat"), "none");
        assert_eq!(normalize_hat(""), "none");
    }

    #[test]
    fn daily_hat_changes_once_a_day_to_another_hat() {
        let mut s = AppSettings::default();
        assert!(!apply_daily_hat(&mut s, "2026-12-15", 0, true), "off by default");
        assert_eq!(s.hat, "none");
        s.random_hat_daily = true;
        for roll in 0..20 {
            let before = s.hat.clone();
            let day = format!("day {roll}");
            assert!(apply_daily_hat(&mut s, &day, roll, true));
            assert_ne!(s.hat, before);
            assert_eq!(normalize_hat(&s.hat), s.hat, "a known hat");
            let worn = s.hat.clone();
            assert!(!apply_daily_hat(&mut s, &day, roll + 1, true), "once a day");
            assert_eq!(s.hat, worn);
        }
        // Swapped by hand after the daily change: neither yesterday's pick nor the hand-picked hat comes back.
        for roll in 0..20 {
            s.random_hat_last = "crab".to_string();
            s.hat = "frog".to_string();
            assert!(apply_daily_hat(&mut s, &format!("later {roll}"), roll, true));
            assert!(s.hat != "crab" && s.hat != "frog", "{}", s.hat);
        }
    }

    #[test]
    fn daily_hat_while_locked_is_the_other_free_one() {
        let mut s = AppSettings { random_hat_daily: true, ..Default::default() };
        for roll in 0..30 {
            let before = s.hat.clone();
            assert!(apply_daily_hat(&mut s, &format!("day {roll}"), roll, false));
            assert!(s.hat != before && cat_scene3d::FREE_HATS.contains(&s.hat.as_str()), "{}", s.hat);
        }
        for roll in 0..4 {
            (s.hat, s.random_hat_last) = ("xmas".into(), "party".into());
            assert!(apply_daily_hat(&mut s, &format!("later {roll}"), roll, false));
            assert_eq!(s.hat, "party");
        }
    }

    #[test]
    fn k99_neckwear_follows_the_hat_until_the_user_picks_a_colour() {
        let on = |hat: &str, color: &str| AppSettings {
            hat: hat.into(),
            collar_color: color.into(),
            neckwear_follow_hat: true,
            ..Default::default()
        };
        let followed = |prev: &AppSettings, mut s: AppSettings| {
            follow_hat(prev, &mut s);
            (s.collar_color, s.neckwear_follow_hat)
        };
        // Turned on: the hat worn now gives its colour; a new hat brings its own.
        let off = AppSettings { neckwear_follow_hat: false, ..on("frog", "red") };
        assert_eq!(followed(&off, on("frog", "red")), ("#6aa843".into(), true));
        assert_eq!(followed(&on("frog", "#6aa843"), on("bat", "#6aa843")), ("black".into(), true));
        // No hat: the colour stays.
        assert_eq!(followed(&on("frog", "#6aa843"), on("none", "#6aa843")), ("#6aa843".into(), true));
        // A colour of the user's own turns it off, even with a new hat in the same change.
        assert_eq!(followed(&on("frog", "#6aa843"), on("frog", "blue")), ("blue".into(), false));
        assert_eq!(followed(&on("frog", "#6aa843"), on("bat", "blue")), ("blue".into(), false));
        // Off: nothing follows.
        assert_eq!(followed(&off, AppSettings { neckwear_follow_hat: false, ..on("bat", "red") }), ("red".into(), false));
        // The daily hat brings its colour too.
        let mut s = AppSettings { random_hat_daily: true, ..on("none", "red") };
        assert!(apply_daily_hat(&mut s, "2026-12-18", 0, true));
        let i = cat_scene3d::HAT_IDS.iter().position(|id| *id == s.hat).unwrap();
        assert_eq!(normalize_collar_color(&s.collar_color), cat_scene3d::HAT_COLORS[i]);
        for c in cat_scene3d::HAT_COLORS {
            assert_eq!(normalize_collar_color(c), c, "a colour the collar takes");
        }
    }

    #[test]
    fn reminder_bubble_style_normalizes_safely() {
        assert_eq!(normalize_reminder_bubble_style(" Paper "), "paper");
        assert_eq!(normalize_reminder_bubble_style("auto"), "auto");
        assert_eq!(normalize_reminder_bubble_style("clear"), "clear");
        assert_eq!(normalize_reminder_bubble_style("amber"), "ink");
        assert_eq!(AppSettings::default().reminder_bubble_style, "ink");
    }

    #[test]
    fn reminder_grace_defaults_to_15_minutes_and_stays_within_a_day() {
        let mut json = serde_json::to_value(AppSettings::default()).unwrap();
        assert_eq!(json["reminderGraceMinutes"], 15);
        json.as_object_mut().unwrap().remove("reminderGraceMinutes");
        assert_eq!(parse_settings(&json.to_string()).unwrap().reminder_grace_minutes, 15, "older settings files");
        for (saved, want) in [(0, 0), (40, 40), (9999, 1440)] {
            json["reminderGraceMinutes"] = saved.into();
            assert_eq!(parse_settings(&json.to_string()).unwrap().reminder_grace_minutes, want);
        }
    }

    #[test]
    fn slack_off_defaults_to_3_minutes_and_stays_in_its_limits() {
        let mut json = serde_json::to_value(AppSettings::default()).unwrap();
        assert_eq!(json["slackOffMinutes"], 3);
        json.as_object_mut().unwrap().remove("slackOffMinutes");
        assert_eq!(parse_settings(&json.to_string()).unwrap().slack_off_minutes, 3, "older settings files");
        for (saved, want) in [(0, 1), (10, 10), (9999, 120)] {
            json["slackOffMinutes"] = saved.into();
            assert_eq!(parse_settings(&json.to_string()).unwrap().slack_off_minutes, want);
        }
    }

    #[test]
    fn reminder_meow_defaults_on_and_round_trips() {
        let base = r#""x": null, "y": null, "scale": 1.0, "alwaysOnTop": true, "clickThroughLocked": false,
            "showKeyBubbles": true, "soundEnabled": true, "autostart": false"#;
        let parsed: AppSettings = serde_json::from_str(&format!("{{{base}}}")).expect("older settings parse");
        assert!(parsed.reminder_meow, "older settings files get the meow");
        let off: AppSettings = serde_json::from_str(&format!(r#"{{{base}, "reminderMeow": false}}"#)).expect("parse");
        assert!(!off.reminder_meow);
        assert_eq!(serde_json::to_value(&off).unwrap()["reminderMeow"], false);
    }

    #[test]
    fn tail_key_mode_normalizes_safely() {
        assert_eq!(normalize_tail_key_mode("smart"), "smart");
        assert_eq!(normalize_tail_key_mode(" CUSTOM "), "smart");
        assert_eq!(normalize_tail_key_mode(" EDGE "), "smart");
        assert_eq!(normalize_tail_key_mode("OFF"), "off");
        assert_eq!(normalize_tail_key_mode(" off "), "off");
        assert_eq!(normalize_tail_key_mode("invalid"), "smart");
    }

    #[test]
    fn old_tail_settings_load_as_smart() {
        let old = r#"{
            "x": null,
            "y": null,
            "scale": 1.0,
            "alwaysOnTop": true,
            "clickThroughLocked": false,
            "showKeyBubbles": true,
            "soundEnabled": true,
            "autostart": false,
            "tailKeyMode": "custom",
            "tailKeyIds": ["enter"]
        }"#;
        let mut parsed: AppSettings = serde_json::from_str(old).expect("old json should parse");
        parsed.tail_key_mode = normalize_tail_key_mode(&parsed.tail_key_mode);
        assert_eq!(parsed.tail_key_mode, "smart");
        let value = serde_json::to_value(&parsed).expect("settings should serialize");
        assert!(value.get("tailKeyIds").is_none());
    }

    #[test]
    fn legacy_settings_json_deserializes_with_tail_defaults() {
        let legacy = r#"{
            "x": null,
            "y": null,
            "scale": 1.0,
            "alwaysOnTop": true,
            "clickThroughLocked": false,
            "showKeyBubbles": true,
            "soundEnabled": true,
            "autostart": false
        }"#;
        let parsed: AppSettings = serde_json::from_str(legacy).expect("legacy json should parse");
        assert_eq!(parsed.tail_key_mode, "smart");
        assert_eq!(parsed.mouse_hand, "right");
        assert!(!parsed.typing_sound_enabled);
    }

    #[test]
    fn mouse_hand_normalizes_safely() {
        assert_eq!(normalize_mouse_hand(" Left "), "left");
        assert_eq!(normalize_mouse_hand("AUTO"), "auto");
        assert_eq!(normalize_mouse_hand("right"), "right");
        assert_eq!(normalize_mouse_hand("x"), "right");
    }

    #[test]
    fn typing_sound_enabled_round_trips_camel_case() {
        let raw = r#"{
            "x": null,
            "y": null,
            "scale": 1.0,
            "alwaysOnTop": true,
            "clickThroughLocked": false,
            "showKeyBubbles": true,
            "soundEnabled": true,
            "typingSoundEnabled": true,
            "autostart": false
        }"#;
        let parsed: AppSettings = serde_json::from_str(raw).expect("settings with typingSoundEnabled should parse");
        assert!(parsed.typing_sound_enabled);

        let serialized = serde_json::to_value(&parsed).expect("settings should serialize");
        assert_eq!(serialized.get("typingSoundEnabled").and_then(|v| v.as_bool()), Some(true));

        let round_tripped: AppSettings = serde_json::from_value(serialized).expect("round-trip should parse");
        assert!(round_tripped.typing_sound_enabled);
    }

    #[test]
    fn opacity_defaults_normalize_and_round_trip() {
        let legacy = r#"{
            "x": null,
            "y": null,
            "scale": 1.0,
            "alwaysOnTop": true,
            "clickThroughLocked": false,
            "showKeyBubbles": true,
            "soundEnabled": true,
            "autostart": false
        }"#;
        let parsed: AppSettings = serde_json::from_str(legacy).expect("legacy json should parse");
        assert!((parsed.opacity - 1.0).abs() < 1e-6);

        assert!((normalize_opacity(0.65) - 0.65).abs() < 1e-6);
        assert!((normalize_opacity(65.0) - 0.65).abs() < 1e-6);
        assert!((normalize_opacity(0.05) - 0.20).abs() < 1e-6);
        assert!((normalize_opacity(1.8) - 1.0).abs() < 1e-6);
        assert!((normalize_opacity(150.0) - 1.0).abs() < 1e-6);
        assert!((normalize_opacity(f64::NAN) - 1.0).abs() < 1e-6);

        let s = AppSettings { opacity: normalize_opacity(0.55), ..Default::default() };
        let serialized = serde_json::to_value(&s).expect("settings should serialize");
        assert_eq!(serialized.get("opacity").and_then(|v| v.as_f64()), Some(0.55));
        let round_tripped: AppSettings =
            serde_json::from_value(serialized).expect("round-trip should parse");
        assert!((round_tripped.opacity - 0.55).abs() < 1e-6);
    }

    #[test]
    fn sound_volume_and_mute_defaults_normalize_and_round_trip() {
        let legacy = r#"{
            "x": null,
            "y": null,
            "scale": 1.0,
            "alwaysOnTop": true,
            "clickThroughLocked": false,
            "showKeyBubbles": true,
            "soundEnabled": true,
            "autostart": false
        }"#;
        let parsed: AppSettings = serde_json::from_str(legacy).expect("legacy json should parse");
        assert!((parsed.sound_volume - 1.0).abs() < 1e-6);
        assert!(!parsed.sound_muted);

        assert!((normalize_sound_volume(0.0) - 0.0).abs() < 1e-6);
        assert!((normalize_sound_volume(0.65) - 0.65).abs() < 1e-6);
        assert!((normalize_sound_volume(65.0) - 0.65).abs() < 1e-6);
        assert!((normalize_sound_volume(-0.2) - 0.0).abs() < 1e-6);
        assert!((normalize_sound_volume(1.8) - 1.0).abs() < 1e-6);
        assert!((normalize_sound_volume(150.0) - 1.0).abs() < 1e-6);
        assert!((normalize_sound_volume(f64::NAN) - 1.0).abs() < 1e-6);

        let s = AppSettings {
            sound_volume: normalize_sound_volume(0.42),
            sound_muted: true,
            ..Default::default()
        };
        let serialized = serde_json::to_value(&s).expect("settings should serialize");
        assert_eq!(serialized.get("soundVolume").and_then(|v| v.as_f64()), Some(0.42));
        assert_eq!(serialized.get("soundMuted").and_then(|v| v.as_bool()), Some(true));
        let round_tripped: AppSettings =
            serde_json::from_value(serialized).expect("round-trip should parse");
        assert!((round_tripped.sound_volume - 0.42).abs() < 1e-6);
        assert!(round_tripped.sound_muted);
    }

    #[test]
    fn layout_tkl_and_yield_on_fullscreen_round_trip() {
        assert_eq!(normalize_keyboard_layout("65"), "65");
        assert_eq!(normalize_keyboard_layout("98"), "65");
        assert_eq!(normalize_keyboard_layout("macbook"), "65");
        assert_eq!(normalize_keyboard_layout("108"), "108");
        assert_eq!(normalize_keyboard_layout(" tkl "), "tkl");
        assert_eq!(normalize_keyboard_layout("unknown"), "65");

        let mut s = AppSettings::default();
        assert!(!s.yield_on_fullscreen);
        s.keyboard_layout = normalize_keyboard_layout("tkl");
        s.yield_on_fullscreen = true;
        let serialized = serde_json::to_value(&s).expect("settings should serialize");
        assert_eq!(
            serialized.get("keyboardLayout").and_then(|v| v.as_str()),
            Some("tkl")
        );
        assert_eq!(
            serialized.get("yieldOnFullscreen").and_then(|v| v.as_bool()),
            Some(true)
        );
        let round_tripped: AppSettings =
            serde_json::from_value(serialized).expect("round-trip should parse");
        assert_eq!(round_tripped.keyboard_layout, "tkl");
        assert!(round_tripped.yield_on_fullscreen);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn old_launch_agents_become_interactive() {
        let path = std::env::temp_dir().join(format!("cattyping-agent-{}.plist", std::process::id()));
        // Launch at login is off: nothing is created.
        let _ = std::fs::remove_file(&path);
        super::refresh_launch_agent_at(&path, "/new/CatTyping").unwrap();
        assert!(!path.exists());
        // Written by 1.3.1 or older.
        std::fs::write(&path, "<plist><dict><key>RunAtLoad</key><true/></dict></plist>").unwrap();
        super::refresh_launch_agent_at(&path, "/new/CatTyping").unwrap();
        let fixed = std::fs::read_to_string(&path).unwrap();
        assert!(fixed.contains("<key>ProcessType</key>\n    <string>Interactive</string>"));
        assert!(fixed.contains("<string>/new/CatTyping</string>"));
        // Already fine: another copy of the app does not take it over.
        super::refresh_launch_agent_at(&path, "/other/CatTyping").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), fixed);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn autostart_admin_defaults_false_and_round_trips() {
        let legacy = r#"{
            "x": null,
            "y": null,
            "scale": 1.0,
            "alwaysOnTop": true,
            "clickThroughLocked": false,
            "showKeyBubbles": true,
            "soundEnabled": true,
            "autostart": true
        }"#;
        let parsed: AppSettings = serde_json::from_str(legacy).expect("legacy json should parse");
        assert!(parsed.autostart);
        assert!(!parsed.autostart_admin);

        let mut s = AppSettings::default();
        // Launch at login and the local MCP server are opt-in.
        assert!(!s.autostart);
        assert!(!s.autostart_admin);
        assert!(!s.mcp_enabled);
        // Existing user settings.json with explicit autostart=false must stay false across upgrades
        let existing_off = r#"{
            "x": null,
            "y": null,
            "scale": 1.0,
            "alwaysOnTop": true,
            "clickThroughLocked": false,
            "showKeyBubbles": true,
            "soundEnabled": true,
            "autostart": false
        }"#;
        let parsed_off: AppSettings =
            serde_json::from_str(existing_off).expect("existing off json should parse");
        assert!(!parsed_off.autostart);
        s.autostart = true;
        s.autostart_admin = true;
        let serialized = serde_json::to_value(&s).expect("settings should serialize");
        assert_eq!(
            serialized.get("autostartAdmin").and_then(|v| v.as_bool()),
            Some(true)
        );
        let round_tripped: AppSettings =
            serde_json::from_value(serialized).expect("round-trip should parse");
        assert!(round_tripped.autostart);
        assert!(round_tripped.autostart_admin);
    }

    #[test]
    fn pause_hotkey_normalizes_parses_and_round_trips() {
        assert_eq!(default_pause_hotkey(), "Alt+Shift+P");
        assert_eq!(normalize_pause_hotkey("shift+alt+p"), "Alt+Shift+P");
        assert_eq!(normalize_pause_hotkey("ctrl + alt + KeyH"), "Ctrl+Alt+H");
        assert_eq!(normalize_pause_hotkey("f9"), "F9");
        assert_eq!(normalize_pause_hotkey("a"), "");
        assert_eq!(normalize_pause_hotkey("off"), "");
        assert_eq!(normalize_pause_hotkey(""), "");
        assert_eq!(parse_pause_hotkey_vk("Alt+Shift+P"), Some((false, true, true, 0x50)));
        assert_eq!(parse_pause_hotkey_vk("Ctrl+F9"), Some((true, false, false, 0x78)));
        assert_eq!(parse_pause_hotkey_vk(""), None);

        let mut s = AppSettings::default();
        assert_eq!(s.pause_hotkey, "Alt+Shift+P");
        s.pause_hotkey = normalize_pause_hotkey("ctrl+shift+k");
        let saved = serde_json::to_value(&s).unwrap();
        assert_eq!(saved["pauseHotkey"].as_str(), Some("Ctrl+Shift+K"));
        let back: AppSettings = serde_json::from_value(saved).unwrap();
        assert_eq!(back.pause_hotkey, "Ctrl+Shift+K");
    }

    #[test]
    fn eye_gaze_mode_defaults_screen_and_round_trips() {
        assert_eq!(default_eye_gaze_mode(), "screen");
        assert_eq!(normalize_eye_gaze_mode("window"), "window");
        assert_eq!(normalize_eye_gaze_mode(" WINDOW "), "window");
        assert_eq!(normalize_eye_gaze_mode("screen"), "screen");
        assert_eq!(normalize_eye_gaze_mode("unknown"), "screen");

        let mut s = AppSettings::default();
        assert_eq!(s.eye_gaze_mode, "screen");
        s.eye_gaze_mode = normalize_eye_gaze_mode("window");
        let saved = serde_json::to_value(&s).unwrap();
        assert_eq!(saved["eyeGazeMode"].as_str(), Some("window"));
        let back: AppSettings = serde_json::from_value(saved).unwrap();
        assert_eq!(back.eye_gaze_mode, "window");
    }

    #[test]
    fn coat_3d_defaults_tuxedo_round_trips_and_maps_unknown() {
        let mut s = AppSettings::default();
        assert_eq!(s.coat_3d, "tuxedo");
        s.coat_3d = "tortie".to_string();
        let saved = serde_json::to_value(&s).unwrap();
        assert_eq!(saved["coat3d"].as_str(), Some("tortie"));
        let back: AppSettings = serde_json::from_value(saved).unwrap();
        assert_eq!(back.coat_3d, "tortie");
        assert_eq!(normalize_coat_3d(" TORTIE "), "tortie");
        assert_eq!(normalize_coat_3d("nope"), "tuxedo");
        assert_eq!(normalize_coat_3d("custom"), "tuxedo");
        assert_eq!(normalize_coat_3d(""), "tuxedo");
        assert_eq!(normalize_coat_3d("black-blue"), "black-green");
        assert_eq!(normalize_coat_3d(" Black-Gold "), "black-green");
        assert_eq!(known_coat_3d(""), None);
        assert_eq!(known_coat_3d("black-gold").as_deref(), Some("black-green"));
        assert_eq!(normalize_coat_3d(" Skin "), COAT_SKIN);
        assert_eq!(known_coat_3d("skin"), None);
    }

    #[test]
    fn coat_3d_english_names_match_the_en_us_menu() {
        let en: serde_json::Value = serde_json::from_str(include_str!("../../locales/en-US.json")).unwrap();
        for id in MODEL_COAT_IDS {
            let key = format!("coat3d_{}", id.replace('-', "_"));
            assert_eq!(en["menu"][&key].as_str(), Some(coat_3d_english_name(id)), "{id}");
        }
    }

    #[test]
    fn old_coat_3d_values_load_as_offered_coats() {
        for (old, want) in [("", "tuxedo"), ("black-gold", "black-green"), ("black-blue", "black-green")] {
            let mut json = serde_json::to_value(AppSettings::default()).unwrap();
            json["coat3d"] = serde_json::json!(old);
            json["coat3dColors"] = serde_json::json!({"black-gold": {"eyeColor": "#5aa9c9"}, "tabby": {"eyeColor": "#5aa9c9"}});
            let parsed = parse_settings(&json.to_string()).expect("loads");
            assert_eq!(parsed.coat_3d, want, "{old:?}");
            assert_eq!(parsed.coat_3d_colors.keys().collect::<Vec<_>>(), ["tabby"]);
        }
        let mut json = serde_json::to_value(AppSettings::default()).unwrap();
        json.as_object_mut().unwrap().remove("coat3d");
        assert_eq!(parse_settings(&json.to_string()).unwrap().coat_3d, "tuxedo");
    }

    #[test]
    fn normalize_hex_color_expands_and_rejects() {
        assert_eq!(normalize_hex_color("#ABC").as_deref(), Some("#aabbcc"));
        assert_eq!(normalize_hex_color(" #5AA9C9 ").as_deref(), Some("#5aa9c9"));
        for bad in ["#12345", "red", "", "#", "#ggg", "#12345g", "123456", "#1234567"] {
            assert_eq!(normalize_hex_color(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn normalize_coat_3d_colors_keeps_model_coats_and_good_colours() {
        let tweak = |f: &dyn Fn(&mut Coat3dColors)| {
            let mut c = Coat3dColors::default();
            f(&mut c);
            c
        };
        let mut map = BTreeMap::new();
        map.insert(
            "orange".to_string(),
            tweak(&|c| {
                c.eye_color = "#ABC".to_string();
                c.paw_color = "red".to_string();
            }),
        );
        map.insert("dragon".to_string(), tweak(&|c| c.eye_color = "#5aa9c9".to_string()));
        map.insert("tabby".to_string(), tweak(&|c| c.arm_color = "nope".to_string()));
        map.insert("white".to_string(), Coat3dColors::default());
        let out = normalize_coat_3d_colors(map);
        assert_eq!(out.keys().collect::<Vec<_>>(), ["orange"]);
        assert_eq!(out["orange"].eye_color, "#aabbcc");
        assert_eq!(out["orange"].paw_color, "");
    }

    #[test]
    fn full_settings_save_keeps_coat_3d_colors() {
        let tweaks = serde_json::json!({"orange": {"eyeColor": "#5aa9c9"}});
        let mut json = serde_json::to_value(AppSettings::default()).unwrap();
        json["coat3dColors"] = tweaks.clone();
        let s: AppSettings = serde_json::from_value(json).unwrap();
        assert_eq!(s.coat_3d_colors["orange"].eye_color, "#5aa9c9");
        // Empty fields are not written back.
        assert_eq!(serde_json::to_value(&s).unwrap()["coat3dColors"], tweaks);
        // A settings file from before K35 still loads.
        let mut old = serde_json::to_value(AppSettings::default()).unwrap();
        old.as_object_mut().unwrap().remove("coat3dColors");
        let parsed: AppSettings = serde_json::from_value(old).unwrap();
        assert!(parsed.coat_3d_colors.is_empty());
    }

    #[test]
    fn settings_with_removed_2d_fields_still_load() {
        let mut json = serde_json::to_value(AppSettings::default()).unwrap();
        let obj = json.as_object_mut().unwrap();
        for (k, v) in [
            ("renderer", serde_json::json!("2d")),
            ("renderMode", serde_json::json!("keycat")),
            ("headphoneMode", serde_json::json!("on")),
            ("tabletMode", serde_json::json!("tablet")),
            ("gamepadMode", serde_json::json!("on")),
            ("keyboardOrientation", serde_json::json!("viewer")),
            ("idlePurrEnabled", serde_json::json!(true)),
            ("renderBackend", serde_json::json!("js")),
            ("keyboardLayout", serde_json::json!("macbook")),
            ("scale", serde_json::json!(0.7)),
        ] {
            obj.insert(k.to_string(), v);
        }
        let parsed = parse_settings(&json.to_string()).expect("an old settings file loads");
        assert_eq!(parsed.keyboard_layout, "65");
        assert!((parsed.scale - 0.7).abs() < 1e-6);
        let saved = serde_json::to_value(&parsed).unwrap();
        for gone in ["renderer", "headphoneMode", "tabletMode", "gamepadMode", "keyboardOrientation", "idlePurrEnabled", "renderBackend"] {
            assert!(saved.get(gone).is_none(), "{gone} is not written back");
        }
    }

    #[test]
    fn default_keyboard_layout_is_65() {
        let expected = if cfg!(feature = "layout-108") { "108" } else { "65" };
        assert_eq!(default_keyboard_layout(), expected);
        assert_eq!(AppSettings::default().keyboard_layout, expected);
    }

    #[test]
    fn name_tag_normalizes_and_round_trips() {
        assert_eq!(default_collar_color(), "none");
        assert_eq!(default_name_tag_material(), "silver");
        assert_eq!(default_cat_tag_name_for_locale("black", "zh-CN"), "Kuro");
        assert_eq!(default_cat_tag_name_for_locale("ragdoll", "zh-CN"), "朵朵");
        assert_eq!(default_cat_tag_name_for_locale("orange-tabby", "zh-CN"), "大橘");
        assert_eq!(default_cat_tag_name_for_locale("calico", "zh-CN"), "花卷");
        assert_eq!(default_cat_tag_name_for_locale("tuxedo", "zh-CN"), "奥利奥");
        assert_eq!(default_cat_tag_name_for_locale("siamese", "zh-CN"), "煤球");
        assert_eq!(default_cat_tag_name_for_locale("black", "en-US"), "Kuro");
        assert_eq!(default_cat_tag_name_for_locale("ragdoll", "en-US"), "Latte");
        assert_eq!(default_cat_tag_name_for_locale("orange-tabby", "en-US"), "Mango");
        assert_eq!(default_cat_tag_name_for_locale("calico", "en-US"), "Mochi");
        assert_eq!(default_cat_tag_name_for_locale("tuxedo", "ja-JP"), "Oreo");
        assert_eq!(default_cat_tag_name_for_locale("siamese", "de-DE"), "Mocha");
        assert_eq!(default_cat_tag_name_for_locale("ragdoll", "zh-TW"), "朵朵");
        assert_eq!(normalize_name_tag_text("  小煤球  "), "小煤球");
        assert_eq!(normalize_name_tag_text("  Kuro   Cat  "), "Kuro Cat");
        assert_eq!(normalize_name_tag_text("一二三四五六七八九十"), "一二三四五六七八");
        assert_eq!(normalize_name_tag_material(" GOLD "), "gold");
        assert_eq!(normalize_name_tag_material("crimson"), "crimson");
        assert_eq!(normalize_name_tag_material("unknown"), "silver");

        let mut s = AppSettings::default();
        assert_eq!((s.collar_color.as_str(), s.neckwear.as_str()), ("red", "none"));
        assert!(s.cat_name_tags.is_empty());
        s.cat_name_tags.insert(
            "black".to_string(),
            CatNameTagEntry {
                hidden: true,
                name: normalize_name_tag_text(" Kuro "),
                material: normalize_name_tag_material("silver"),
            },
        );
        s.cat_name_tags.insert(
            "ragdoll".to_string(),
            CatNameTagEntry {
                hidden: false,
                name: normalize_name_tag_text(" 朵朵 "),
                material: normalize_name_tag_material("rose"),
            },
        );
        s.cat_name_tags = normalize_cat_name_tags(s.cat_name_tags);
        let saved = serde_json::to_value(&s).unwrap();
        assert_eq!(saved["catNameTags"]["black"]["name"].as_str(), Some("Kuro"));
        assert_eq!(saved["catNameTags"]["ragdoll"]["material"].as_str(), Some("rose"));
        let back: AppSettings = serde_json::from_value(saved).unwrap();
        assert!(back.cat_name_tags["black"].hidden);
        let legacy: CatNameTagEntry = serde_json::from_str(r#"{"name":"Kuro"}"#).unwrap();
        assert!(!legacy.hidden);
        assert_eq!(back.cat_name_tags.get("black").unwrap().name, "Kuro");
        assert_eq!(back.cat_name_tags.get("ragdoll").unwrap().material, "rose");
    }

    #[test]
    fn k62_neckwear_and_palette_normalize_and_round_trip() {
        assert_eq!(normalize_collar_color(" Black "), "black");
        assert_eq!(normalize_collar_color("grey"), "grey");
        assert_eq!(normalize_collar_color("gray"), "none");
        // K75: a colour of the user's own.
        assert_eq!(normalize_collar_color(" #8FA08A "), "#8fa08a");
        assert_eq!(normalize_collar_color("#abc"), "#aabbcc");
        assert_eq!(normalize_collar_color("#8fa08"), "none");
        assert_eq!(normalize_collar_color("8fa08a"), "none");
        assert_eq!(normalize_neckwear("SCARF"), "scarf");
        assert_eq!(normalize_neckwear("cape"), "cape");
        assert_eq!(normalize_neckwear("bandana"), "collar");
        assert_eq!([" Daisy", "plain", "tartan"].map(normalize_cape_pattern), ["daisy", "plain", "plain"]);
        assert_eq!([" Fringe", "round", "torn"].map(normalize_cape_hem), ["fringe", "round", "round"]);
        assert_eq!([" Radio", "random", "gramophone"].map(normalize_music_box_type), ["radio", "random", "random"]);
        // Settings saved before K62 have no neckwear: the collar.
        let mut old = serde_json::to_value(AppSettings::default()).unwrap();
        old.as_object_mut().unwrap().retain(|k, _| k != "neckwear" && k != "capePattern" && k != "capeHem");
        let old: AppSettings = serde_json::from_value(old).unwrap();
        assert_eq!((old.neckwear.as_str(), old.cape_pattern.as_str(), old.cape_hem.as_str()), ("collar", "plain", "round"));
        let s = AppSettings { collar_color: "grey".into(), neckwear: "scarf".into(), ..Default::default() };
        let saved = serde_json::to_value(&s).unwrap();
        assert_eq!(saved["neckwear"].as_str(), Some("scarf"));
        let back: AppSettings = serde_json::from_value(saved).unwrap();
        assert_eq!((back.collar_color.as_str(), back.neckwear.as_str()), ("grey", "scarf"));
    }

    #[test]
    fn k111_a_colour_of_none_becomes_no_neckwear() {
        let neck = |json: &str| {
            let mut file = serde_json::to_value(AppSettings::default()).unwrap();
            let file_map = file.as_object_mut().unwrap();
            file_map.remove("collarColor");
            file_map.remove("neckwear");
            file_map.extend(serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(json).unwrap());
            let s = parse_settings(&file.to_string()).unwrap();
            (s.collar_color, s.neckwear)
        };
        let is = |color: &str, neckwear: &str| (color.to_string(), neckwear.to_string());
        assert_eq!(neck(r#"{"collarColor":"none","neckwear":"collar"}"#), is("red", "none"));
        assert_eq!(neck(r#"{"collarColor":"none","neckwear":"scarf"}"#), is("red", "none"));
        assert_eq!(neck("{}"), is("red", "none"));
        assert_eq!(neck(r#"{"collarColor":"blue"}"#), is("blue", "collar"));
        assert_eq!(neck(r#"{"collarColor":"blue","neckwear":"scarf"}"#), is("blue", "scarf"));
        assert_eq!(neck(r#"{"collarColor":"blue","neckwear":"none"}"#), is("blue", "none"));
    }

    fn reminder(id: &str) -> Reminder {
        Reminder { id: id.to_string(), name: String::new(), at: 0, repeat: None, enabled: false, missed: false, done_at: 0 }
    }

    fn repeat(every: u32, unit: &str) -> Option<ReminderRepeat> {
        Some(ReminderRepeat { every, unit: unit.to_string() })
    }

    #[test]
    fn normalize_reminders_drops_bad_rows_and_clamps_fields() {
        let mut none = None;
        normalize_reminders(&mut none);
        assert_eq!(none, None);

        let long_id = "a".repeat(41);
        let mut rows: Vec<Reminder> = ["water", "", "bad id", "é", long_id.as_str(), "water", "r-1_x"]
            .into_iter()
            .map(reminder)
            .collect();
        rows[0].name = format!("\u{7}{}abc", "🐱".repeat(39));
        rows[0].repeat = repeat(1, "minute");
        rows[6].name = "  Stretch\n ".to_string();
        rows[6].repeat = repeat(1, "week");
        let mut list = Some(rows);
        normalize_reminders(&mut list);
        let list = list.unwrap();
        assert_eq!(list.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["water", "r-1_x"]);
        // Control characters go and an emoji counts as one of the 40 characters.
        assert_eq!(list[0].name, format!("{}a", "🐱".repeat(39)));
        assert_eq!(list[0].repeat, repeat(5, "minute"));
        assert_eq!(list[1].name, "Stretch");
        assert_eq!(list[1].repeat, None, "unknown unit");

        for (every, unit, want) in [
            (0, "minute", 5),
            (2000, "minute", 1440),
            (0, "hour", 1),
            (1000, "hour", 999),
            (12, "hour", 12),
            (0, "day", 1),
            (400, "day", 365),
        ] {
            let mut r = reminder("r");
            r.repeat = repeat(every, unit);
            let mut list = Some(vec![r]);
            normalize_reminders(&mut list);
            assert_eq!(list.unwrap()[0].repeat, repeat(want, unit), "{every} {unit}");
        }

        let mut many = Some((0..35).map(|i| reminder(&format!("r{i}"))).collect::<Vec<_>>());
        normalize_reminders(&mut many);
        assert_eq!(many.unwrap().len(), MAX_REMINDERS);
    }

    #[test]
    fn apply_reminder_mark_reports_changes() {
        let mut list = vec![reminder("water"), reminder("eyes")];
        list[0].enabled = true;
        assert!(apply_reminder_mark(&mut list, "water", Some(false), Some(true), None));
        assert!(!list[0].enabled && list[0].missed);
        assert!(!apply_reminder_mark(&mut list, "water", Some(false), None, None), "no change");
        assert!(!apply_reminder_mark(&mut list, "water", None, None, None), "nothing given");
        assert!(!apply_reminder_mark(&mut list, "nope", Some(true), Some(true), Some(9)), "unknown id");
        assert!(apply_reminder_mark(&mut list, "eyes", None, Some(true), None));
        assert!(!list[1].enabled && list[1].missed);
        assert!(apply_reminder_mark(&mut list, "eyes", None, None, Some(1_765_500_000_000)), "a later time shown");
        assert_eq!(list[1].done_at, 1_765_500_000_000);
    }

    #[test]
    fn reminders_serde_camel_case_and_missing_field() {
        let mut json = serde_json::to_value(AppSettings::default()).unwrap();
        assert!(json.get("reminders").is_none(), "None is not written");
        json.as_object_mut().unwrap().remove("reminders");
        assert_eq!(parse_settings(&json.to_string()).unwrap().reminders, None);

        let mut r = reminder("water");
        r.at = 1_765_500_000_000;
        r.repeat = repeat(45, "minute");
        r.enabled = true;
        r.done_at = 1_765_502_700_000;
        let v = serde_json::to_value(&r).unwrap();
        assert_eq!(
            v,
            serde_json::json!({
                "id": "water", "name": "", "at": 1_765_500_000_000_i64,
                "repeat": {"every": 45, "unit": "minute"}, "enabled": true, "missed": false,
                "doneAt": 1_765_502_700_000_i64
            })
        );
        assert_eq!(serde_json::from_value::<Reminder>(v).unwrap(), r);
        let one_time: Reminder = serde_json::from_str(r#"{"id":"r1","at":5,"repeat":null}"#).unwrap();
        assert_eq!(one_time.repeat, None);
        assert!(!one_time.enabled && !one_time.missed);
        assert_eq!(one_time.done_at, 0, "rows of older settings files");

        // A row without id/at must not fail the whole file; normalize drops it.
        json["reminders"] = serde_json::json!([{"name": "broken"}, {"id": "ok", "at": 5}]);
        let parsed = parse_settings(&json.to_string()).expect("settings still parse");
        assert_eq!(parsed.reminders.unwrap().iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["ok"]);
    }
}
