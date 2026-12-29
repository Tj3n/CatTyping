//! `update_settings`: which settings an agent may change, and how.

use crate::agents::coat_tools::apply_3d_settings;
use crate::cats::{show_skin, CatSkinConfig};
use crate::config::{self, AppSettings};
use cat_core::behaviour::MUSIC_BOX_TYPES;
use cat_core::looks::{CAPE_HEMS, CAPE_PATTERNS};
use serde_json::Value;

use super::tools::custom_id;

/// Only the user changes these, in the menu: they open ports, start the app or decide what it may watch.
const RESTRICTED_SETTINGS: [&str; 8] = [
    "privacyPasswordGuard",
    "accessibilityAccess",
    "autostart",
    "autostartAdmin",
    "mcpEnabled",
    "mcpPort",
    "remoteAgents",
    "agentDetails",
];

pub(super) const NECKWEAR: [&str; 4] = ["none", "collar", "scarf", "cape"];
pub(super) const BUBBLE_STYLES: [&str; 4] = ["ink", "paper", "clear", "auto"];

pub(super) fn hat_choices() -> Vec<&'static str> {
    std::iter::once("none").chain(cat_scene3d::HAT_IDS).collect()
}

/// `nameTagText` / `nameTagMaterial`: the one tag under `NAME_TAG_KEY`, seeded from what the active cat showed.
pub(super) fn apply_name_tag(s: &mut AppSettings, text: Option<&str>, material: Option<&str>, unlocked: bool) {
    if text.is_none() && material.is_none() {
        return;
    }
    let locale = crate::i18n::effective_locale(&s.language);
    let default_name = crate::config::default_cat_tag_name_for_locale(&s.cat_breed, locale);
    let entry = s
        .cat_name_tags
        .entry(crate::config::NAME_TAG_KEY.to_string())
        .or_insert_with(|| crate::config::CatNameTagEntry {
            hidden: false,
            name: default_name.to_string(),
            material: crate::config::default_name_tag_material(),
        });
    if let Some(nm) = material {
        entry.material = crate::config::normalize_name_tag_material(nm);
    }
    if let Some(nt) = text {
        entry.name = crate::config::normalize_name_tag_text(nt);
        if !entry.name.is_empty() && (s.neckwear == "none" || matches!(s.neckwear.as_str(), "scarf" | "cape") && !unlocked) {
            // K62: the tag hangs on the collar, never the scarf or the cape.
            s.neckwear = crate::config::default_neckwear();
        }
    }
}

/// `args[key]` when it is one of `allowed`; an error naming them when it is something else.
fn choice(args: &Value, key: &str, allowed: &[&str]) -> Result<Option<String>, String> {
    let Some(value) = args.get(key) else { return Ok(None) };
    let given = value.as_str().unwrap_or_default().trim().to_ascii_lowercase();
    if allowed.contains(&given.as_str()) {
        return Ok(Some(given));
    }
    Err(format!("Invalid {key} {value}. Use one of: {}.", allowed.join(", ")))
}

/// Applies an `update_settings` call to `s`, and to `customs` when it changes the showing skin (then true). Nothing
/// is saved here, so after an `Err` the caller just drops both.
pub(super) fn apply_settings(customs: &mut Vec<CatSkinConfig>, s: &mut AppSettings, args: &Value) -> Result<bool, String> {
    let forbidden: Vec<&str> = RESTRICTED_SETTINGS.into_iter().filter(|k| args.get(*k).is_some()).collect();
    if !forbidden.is_empty() {
        return Err(format!(
            "Security/network settings ({}) cannot be modified via MCP. Please change them directly in CatTyping's menu or tray.",
            forbidden.join(", ")
        ));
    }
    let prev = s.clone();
    let text = |key: &str| args.get(key).and_then(Value::as_str);
    let number = |key: &str| args.get(key).and_then(Value::as_f64);
    if let Some(breed) = text("catBreed") {
        let id = custom_id(customs, breed)?;
        show_skin(s, &id);
    }
    apply_wear(s, args)?;
    apply_switches(s, args);
    if let Some(scale) = number("scale") {
        s.scale = scale.clamp(0.20, 1.50);
    }
    if let Some(opacity) = number("opacity") {
        s.opacity = config::normalize_opacity(opacity);
    }
    if let Some(vol) = number("soundVolume") {
        s.sound_volume = config::normalize_sound_volume(vol);
    }
    if let Some(layout) = text("keyboardLayout") {
        s.keyboard_layout = config::normalize_keyboard_layout(layout);
    }
    if let Some(mode) = text("tailKeyMode") {
        s.tail_key_mode = config::normalize_tail_key_mode(mode);
    }
    if let Some(hand) = text("mouseHand") {
        s.mouse_hand = config::normalize_mouse_hand(hand);
    }
    if let Some(hk) = text("pauseHotkey") {
        s.pause_hotkey = config::normalize_pause_hotkey(hk);
    }
    if let Some(gm) = text("eyeGazeMode") {
        s.eye_gaze_mode = config::normalize_eye_gaze_mode(gm);
    }
    if let Some(minutes) = args.get("reminderGraceMinutes").and_then(Value::as_u64) {
        s.reminder_grace_minutes = config::normalize_reminder_grace_minutes(u32::try_from(minutes).unwrap_or(u32::MAX));
    }
    if let Some(minutes) = args.get("slackOffMinutes").and_then(Value::as_u64) {
        s.slack_off_minutes = config::normalize_slack_off_minutes(u32::try_from(minutes).unwrap_or(u32::MAX));
    }
    if let Some(cap) = args.get("fpsCap").and_then(Value::as_u64) {
        s.fps_cap = config::normalize_fps_cap(cap as u16);
    }
    if let Some(lang) = text("language") {
        s.language = config::normalize_language(lang);
    }
    let shown = apply_3d_settings(customs, s, args);
    config::follow_hat(&prev, s);
    shown
}

/// What the cat wears (collar or scarf, its colour, the name tag, the hat), its music box and its reminder bubble's look.
fn apply_wear(s: &mut AppSettings, args: &Value) -> Result<(), String> {
    let text = |key: &str| args.get(key).and_then(Value::as_str);
    if let Some(cc) = text("collarColor") {
        // "none" was the way to take the neckwear off until K111.
        match config::normalize_collar_color(cc) {
            none if none == "none" => s.neckwear = none,
            color => s.collar_color = color,
        }
    }
    apply_name_tag(s, text("nameTagText"), text("nameTagMaterial"), crate::plus::unlocked_on_disk());
    // After the name tag, which may put the collar on.
    if let Some(neckwear) = choice(args, "neckwear", &NECKWEAR)? {
        s.neckwear = neckwear;
    }
    if let Some(pattern) = choice(args, "capePattern", &CAPE_PATTERNS)? {
        s.cape_pattern = pattern;
    }
    if let Some(hem) = choice(args, "capeHem", &CAPE_HEMS)? {
        s.cape_hem = hem;
    }
    if let Some(hat) = choice(args, "hat", &hat_choices())? {
        s.hat = hat;
    }
    if let Some(kind) = choice(args, "musicBoxType", &MUSIC_BOX_TYPES)? {
        s.music_box_type = kind;
    }
    if let Some(style) = choice(args, "reminderBubbleStyle", &BUBBLE_STYLES)? {
        s.reminder_bubble_style = style;
    }
    Ok(())
}

/// The plain on/off settings.
fn apply_switches(s: &mut AppSettings, args: &Value) {
    // As in the menu: picking a keyboard colour or a pointer ends its Auto, which would hide the choice.
    for (key, auto) in [("whiteKeyboard", &mut s.keyboard_color_auto), ("trackpadEnabled", &mut s.pointer_auto)] {
        if args.get(key).is_some_and(Value::is_boolean) {
            *auto = false;
        }
    }
    let switches = [
        ("whiteKeyboard", &mut s.white_keyboard),
        ("trackpadEnabled", &mut s.trackpad_enabled),
        ("showKeyBubbles", &mut s.show_key_bubbles),
        ("soundEnabled", &mut s.sound_enabled),
        ("typingSoundEnabled", &mut s.typing_sound_enabled),
        ("soundMuted", &mut s.sound_muted),
        ("alwaysOnTop", &mut s.always_on_top),
        ("yieldOnFullscreen", &mut s.yield_on_fullscreen),
        ("clickThroughLocked", &mut s.click_through_locked),
        ("expressionHotkeys", &mut s.expression_hotkeys),
        ("keyboardColorAuto", &mut s.keyboard_color_auto),
        ("pointerAuto", &mut s.pointer_auto),
        ("catUsesMouse", &mut s.cat_uses_mouse),
        ("hideInCalls", &mut s.hide_in_calls),
        ("slackOff", &mut s.slack_off),
        ("reverseGlassSwipe", &mut s.reverse_glass_swipe),
        ("randomHatDaily", &mut s.random_hat_daily),
        ("neckwearFollowHat", &mut s.neckwear_follow_hat),
        ("tailRibbon", &mut s.tail_ribbon),
        ("reactToMusic", &mut s.react_to_music),
        ("reminderMeow", &mut s.reminder_meow),
        ("agentDoneMeow", &mut s.agent_done_meow),
        ("showFps", &mut s.show_fps),
    ];
    for (key, field) in switches {
        if let Some(on) = args.get(key).and_then(Value::as_bool) {
            *field = on;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tool_schema::tool_definitions;
    use super::*;
    use serde_json::json;

    fn apply(s: &mut AppSettings, args: Value) -> Result<bool, String> {
        apply_settings(&mut Vec::new(), s, &args)
    }

    /// A new setting must be offered to agents or listed here as the user's own.
    #[test]
    fn every_setting_is_offered_or_kept_back_on_purpose() {
        const KEPT_BACK: [&str; 11] = [
            "x", "y", "macOriginX", "macOriginY", "displayId", "windowsDisplayId", // where the window is
            "randomHatDay", "randomHatLast", // the app's own notes
            "catNameTags", // nameTagText and nameTagMaterial
            "reminders",   // set_reminder and delete_reminder
            "mcpPort",
        ];
        let tools = tool_definitions();
        let tool = |name: &str| tools.as_array().unwrap().iter().find(|t| t["name"] == name).cloned();
        let props = tool("update_settings").unwrap()["inputSchema"]["properties"].clone();
        let all = serde_json::to_value(AppSettings { reminders: Some(Vec::new()), ..Default::default() }).unwrap();
        let missing: Vec<&String> = all.as_object().unwrap().keys()
            .filter(|k| props.get(k.as_str()).is_none() && !KEPT_BACK.contains(&k.as_str()) && !RESTRICTED_SETTINGS.contains(&k.as_str()))
            .collect();
        assert!(missing.is_empty(), "update_settings does not offer {missing:?}");
        assert!(tool("set_reminder").is_some() && tool("delete_reminder").is_some());
        for key in RESTRICTED_SETTINGS {
            assert!(props.get(key).is_none(), "{key} must not be offered");
            assert!(apply(&mut AppSettings::default(), json!({ key: true })).is_err(), "{key}");
        }
    }

    #[test]
    fn hat_and_neckwear_are_set_or_refused() {
        let mut s = AppSettings::default();
        apply(&mut s, json!({ "hat": "Witch", "neckwear": "scarf", "collarColor": "#8fa08a", "randomHatDaily": false })).unwrap();
        assert_eq!((s.hat.as_str(), s.neckwear.as_str(), s.collar_color.as_str()), ("witch", "scarf", "#8fa08a"));
        apply(&mut s, json!({ "hat": "none" })).unwrap();
        assert_eq!(s.hat, "none");
        // K99: the neckwear follows the hat until a colour is asked for.
        apply(&mut s, json!({ "neckwearFollowHat": true, "hat": "frog" })).unwrap();
        assert_eq!((s.collar_color.as_str(), s.neckwear_follow_hat), ("#6aa843", true));
        apply(&mut s, json!({ "collarColor": "blue" })).unwrap();
        assert_eq!((s.collar_color.as_str(), s.neckwear_follow_hat), ("blue", false));
        let err = apply(&mut s, json!({ "hat": "crown" })).unwrap_err();
        assert!(err.contains("crown") && err.contains("capybara"), "{err}");
        assert!(apply(&mut s, json!({ "neckwear": "tie" })).is_err());
        apply(&mut s, json!({ "neckwear": "cape", "capePattern": "daisy", "capeHem": "fringe" })).unwrap();
        assert_eq!((s.neckwear.as_str(), s.cape_pattern.as_str(), s.cape_hem.as_str()), ("cape", "daisy", "fringe"));
        assert!(apply(&mut s, json!({ "capePattern": "tartan" })).is_err());
        assert!(apply(&mut s, json!({ "capeHem": "torn" })).is_err());
        assert!(apply(&mut s, json!({ "hat": 3 })).is_err());
    }

    #[test]
    fn the_music_settings_are_set_or_refused() {
        let mut s = AppSettings::default();
        assert_eq!((s.react_to_music, s.music_box_type.as_str()), (true, "random"));
        apply(&mut s, json!({ "reactToMusic": false, "musicBoxType": "Radio" })).unwrap();
        assert_eq!((s.react_to_music, s.music_box_type.as_str()), (false, "radio"));
        assert!(apply(&mut s, json!({ "musicBoxType": "gramophone" })).is_err());
    }

    /// K112: a locked scarf is not on the cat, so the tag gets a collar to hang on, as with nothing on.
    #[test]
    fn a_name_tag_replaces_a_scarf_only_while_it_is_locked() {
        for (unlocked, worn) in [(true, "scarf"), (false, "collar")] {
            let mut s = AppSettings { neckwear: "scarf".into(), ..Default::default() };
            apply_name_tag(&mut s, Some("Mochi"), None, unlocked);
            assert_eq!(s.neckwear, worn);
        }
    }

    /// The tag hangs on the collar, so a call that names the cat and asks for a scarf keeps what it asked for.
    #[test]
    fn an_asked_for_scarf_wins_over_the_name_tags_collar() {
        let mut s = AppSettings::default();
        apply(&mut s, json!({ "nameTagText": "Mochi", "neckwear": "scarf" })).unwrap();
        assert_eq!((s.neckwear.as_str(), s.collar_color.as_str()), ("scarf", "red"));
        // K111: either way takes it off, and the colour stays for the tail ribbon.
        for off in [json!({ "neckwear": "none" }), json!({ "collarColor": "none" })] {
            apply(&mut s, json!({ "neckwear": "scarf", "collarColor": "blue" })).unwrap();
            apply(&mut s, off).unwrap();
            assert_eq!((s.neckwear.as_str(), s.collar_color.as_str()), ("none", "blue"));
        }
    }

    #[test]
    fn a_keyboard_colour_or_pointer_turns_its_auto_off() {
        let mut s = AppSettings { keyboard_color_auto: true, pointer_auto: true, ..Default::default() };
        apply(&mut s, json!({ "whiteKeyboard": true, "trackpadEnabled": true })).unwrap();
        assert_eq!((s.keyboard_color_auto, s.white_keyboard), (false, true), "else the keyboard keeps the fur's colour");
        assert_eq!((s.pointer_auto, s.trackpad_enabled), (false, true));
        apply(&mut s, json!({ "keyboardColorAuto": true, "pointerAuto": true, "whiteKeyboard": false })).unwrap();
        assert!(s.keyboard_color_auto && s.pointer_auto);
    }

    #[test]
    fn reminder_look_and_the_new_switches() {
        let mut s = AppSettings::default();
        apply(&mut s, json!({ "reminderBubbleStyle": "auto", "reminderMeow": false, "reminderGraceMinutes": 45,
            "reverseGlassSwipe": true, "showFps": true, "randomHatDaily": true, "tailRibbon": true, "agentDoneMeow": true, "catUsesMouse": false, "hideInCalls": true, "slackOff": true })).unwrap();
        assert_eq!((s.reminder_bubble_style.as_str(), s.reminder_meow, s.reminder_grace_minutes), ("auto", false, 45));
        assert!(!s.cat_uses_mouse && s.hide_in_calls && s.slack_off && s.reverse_glass_swipe && s.show_fps && s.random_hat_daily && s.tail_ribbon && s.agent_done_meow);
        apply(&mut s, json!({ "reminderGraceMinutes": 5000, "slackOffMinutes": 5000 })).unwrap();
        assert_eq!((s.reminder_grace_minutes, s.slack_off_minutes), (1440, 120));
        assert!(apply(&mut s, json!({ "reminderBubbleStyle": "neon" })).is_err());
    }
}
