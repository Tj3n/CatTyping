//! What each MCP tool does.

use super::event::AgentCompanionEvent;
use super::hook_payload::parse_hook_payload;
use crate::agents::coat_tools::apply_3d_settings;
use crate::cats::{
    apply_patch, builtin_cats, cat_schema_guide, cats_path, load_custom_cats, sanitize_cat_id, save_custom,
    save_custom_cats, show_skin, CatSkinConfig,
};
use crate::config::{load_settings, save_settings, AppSettings, MODEL_COAT_IDS};
use serde_json::{json, Value};

fn ok_text(payload: Value) -> Value {
    let text = serde_json::to_string_pretty(&payload).unwrap_or_else(|_| payload.to_string());
    json!({
        "content": [{ "type": "text", "text": text }],
        "isError": false
    })
}

pub(super) fn err_text(msg: &str) -> Value {
    json!({
        "content": [{ "type": "text", "text": msg }],
        "isError": true
    })
}

/// A custom skin `id` must name; the error lists them and points built-in looks at coat3d.
pub(super) fn custom_id(customs: &[CatSkinConfig], raw: &str) -> Result<String, String> {
    let id = sanitize_cat_id(raw);
    if customs.iter().any(|c| c.id == id) {
        return Ok(id);
    }
    let ids: Vec<&str> = customs.iter().map(|c| c.id.as_str()).collect();
    Err(format!(
        "'{id}' is not a custom skin. Custom skins: {ids:?}. Built-in looks are the 3D coats; show one with update_settings coat3d: {}.",
        MODEL_COAT_IDS.join(", ")
    ))
}

/// A skin from an upsert_cat `cat` object; a coat-based one takes the drawn-skin fields it leaves out from black.
fn skin_from_fields(fields: &serde_json::Map<String, Value>) -> Result<CatSkinConfig, String> {
    let mut base = CatSkinConfig::default();
    if fields.get("coat3d").is_some_and(Value::is_string) {
        base = builtin_cats().remove(0);
        base.name.clear();
        base.emoji = None;
    }
    apply_patch(&base, fields)
}

/// upsert_cat and patch_cat: `id` naming a custom skin saves over it (`merge` patches it, else `fields`
/// replace it); any other id saves a new custom skin, from the built-in `id` patched when `merge`.
/// Returns the saved skin and "saved" or "created".
pub(super) fn write_skin(
    customs: &mut Vec<CatSkinConfig>,
    id: &str,
    fields: &serde_json::Map<String, Value>,
    merge: bool,
) -> Result<(CatSkinConfig, &'static str), String> {
    let id = sanitize_cat_id(id);
    if let Some(cur) = customs.iter().find(|c| c.id == id) {
        let mut cat = if merge { apply_patch(cur, fields)? } else { skin_from_fields(fields)? };
        cat.id = id.clone();
        return Ok((save_custom(customs, cat, Some(&id))?, "saved"));
    }
    let builtin = builtin_cats().into_iter().find(|c| c.id == id);
    let mut cat = match &builtin {
        Some(b) if merge => apply_patch(b, fields)?,
        _ => skin_from_fields(fields)?,
    };
    if builtin.is_some() {
        cat.id.clear();
        if !fields.contains_key("name") {
            cat.name.clear(); // "Custom", not the built-in's name
        }
    } else {
        cat.id = id;
    }
    Ok((save_custom(customs, cat, None)?, "created"))
}

/// `nameTagText` / `nameTagMaterial`: the one tag under `NAME_TAG_KEY`, seeded from what the active cat showed.
pub(super) fn apply_name_tag(s: &mut AppSettings, text: Option<&str>, material: Option<&str>) {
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
        if !entry.name.is_empty() && s.collar_color == "none" {
            s.collar_color = "red".to_string();
            // K62: the tag hangs on the collar, never the scarf.
            s.neckwear = crate::config::default_neckwear();
        }
    }
}

/// Saves `customs`, and `s` when it differs from `before`, after an MCP skin write.
fn store_skins(customs: &[CatSkinConfig], s: &AppSettings, before: &AppSettings) -> Result<(), String> {
    save_custom_cats(customs)?;
    if s != before {
        save_settings(s);
    }
    Ok(())
}

pub(super) fn execute_tool(
    name: &str,
    args: &Value,
    on_change: &dyn Fn(),
    on_agent_event: &dyn Fn(AgentCompanionEvent),
) -> Value {
    match name {
        "list_cats" => {
            let settings = load_settings();
            let cats = load_custom_cats();
            ok_text(json!({
                "activeCatId": settings.cat_breed,
                "coat3d": settings.coat_3d,
                "coats": MODEL_COAT_IDS,
                "storagePath": cats_path().to_string_lossy(),
                "count": cats.len(),
                "cats": cats
            }))
        }
        "get_cat_schema" => ok_text(cat_schema_guide()),
        "upsert_cat" | "patch_cat" => {
            let upsert = name == "upsert_cat";
            let (id, fields, merge) = if upsert {
                let Some(fields) = args.get("cat").and_then(|v| v.as_object()) else {
                    return err_text("Missing required 'cat' object argument.");
                };
                let Some(id) = fields.get("id").and_then(|v| v.as_str()) else {
                    return err_text("Missing required 'cat.id' string.");
                };
                (id, fields, args.get("merge").and_then(|v| v.as_bool()).unwrap_or(false))
            } else {
                let Some(id) = args.get("id").and_then(|v| v.as_str()) else {
                    return err_text("Missing required 'id' string argument.");
                };
                let Some(patch) = args.get("patch").and_then(|v| v.as_object()) else {
                    return err_text("Missing required 'patch' object argument.");
                };
                (id, patch, true)
            };
            let mut customs = load_custom_cats();
            let clean = sanitize_cat_id(id);
            if !upsert
                && !customs.iter().any(|c| c.id == clean)
                && !builtin_cats().iter().any(|c| c.id == clean)
            {
                return err_text(&format!("Cat '{clean}' not found. Use upsert_cat to create a new cat."));
            }
            let before = load_settings();
            let mut s = before.clone();
            let (saved, status) = match write_skin(&mut customs, id, fields, merge) {
                Ok(done) => done,
                Err(e) => return err_text(&format!("Failed to save cat: {e}")),
            };
            let activate = args.get("activate").and_then(|v| v.as_bool()).unwrap_or(true);
            if activate {
                show_skin(&mut s, &saved.id);
            }
            if let Err(e) = store_skins(&customs, &s, &before) {
                return err_text(&format!("Failed to save cat: {e}"));
            }
            on_change();
            ok_text(json!({
                "status": status,
                "activated": activate,
                "id": saved.id,
                "name": saved.name,
                "cat": saved
            }))
        }
        "switch_cat" => {
            let Some(id_raw) = args.get("id").and_then(|v| v.as_str()) else {
                return err_text("Missing required 'id' string argument.");
            };
            let id = match custom_id(&load_custom_cats(), id_raw) {
                Ok(id) => id,
                Err(e) => return err_text(&e),
            };
            let mut s = load_settings();
            show_skin(&mut s, &id);
            save_settings(&s);
            on_change();
            ok_text(json!({
                "status": "switched",
                "activeCatId": id
            }))
        }
        "delete_cat" => {
            let Some(id_raw) = args.get("id").and_then(|v| v.as_str()) else {
                return err_text("Missing required 'id' string argument.");
            };
            let mut customs = load_custom_cats();
            let before = load_settings();
            let mut s = before.clone();
            if let Err(e) = crate::cats::delete_custom(&mut customs, &mut s, id_raw) {
                return err_text(&e);
            }
            if let Err(e) = store_skins(&customs, &s, &before) {
                return err_text(&format!("Failed to delete cat: {e}"));
            }
            on_change();
            ok_text(json!({
                "status": "deleted",
                "id": sanitize_cat_id(id_raw)
            }))
        }
        "get_settings" => ok_text(serde_json::to_value(load_settings()).unwrap_or(json!({}))),
        "update_settings" => {
            const RESTRICTED_SETTINGS: &[&str] = &[
                "privacyPasswordGuard",
                "autostart",
                "autostartAdmin",
                "mcpEnabled",
                "mcpPort",
            ];
            let forbidden: Vec<&str> = RESTRICTED_SETTINGS
                .iter()
                .copied()
                .filter(|k| args.get(*k).is_some())
                .collect();
            if !forbidden.is_empty() {
                return err_text(&format!(
                    "Security/network settings ({}) cannot be modified via MCP. Please change them directly in CatTyping's menu or tray.",
                    forbidden.join(", ")
                ));
            }
            let mut customs = load_custom_cats();
            let mut s = load_settings();
            if let Some(breed) = args.get("catBreed").and_then(|v| v.as_str()) {
                match custom_id(&customs, breed) {
                    Ok(id) => show_skin(&mut s, &id),
                    Err(e) => return err_text(&e),
                }
            }
            if let Some(scale) = args.get("scale").and_then(|v| v.as_f64()) {
                s.scale = scale.clamp(0.20, 1.50);
            }
            if let Some(opacity) = args.get("opacity").and_then(|v| v.as_f64()) {
                s.opacity = crate::config::normalize_opacity(opacity);
            }
            if let Some(cc) = args.get("collarColor").and_then(|v| v.as_str()) {
                s.collar_color = crate::config::normalize_collar_color(cc);
            }
            apply_name_tag(
                &mut s,
                args.get("nameTagText").and_then(|v| v.as_str()),
                args.get("nameTagMaterial").and_then(|v| v.as_str()),
            );
            if let Some(layout) = args.get("keyboardLayout").and_then(|v| v.as_str()) {
                s.keyboard_layout = crate::config::normalize_keyboard_layout(layout);
            }
            if let Some(b) = args.get("whiteKeyboard").and_then(|v| v.as_bool()) {
                s.white_keyboard = b;
            }
            if let Some(b) = args.get("trackpadEnabled").and_then(|v| v.as_bool()) {
                s.trackpad_enabled = b;
            }
            if let Some(mode) = args.get("tailKeyMode").and_then(|v| v.as_str()) {
                s.tail_key_mode = crate::config::normalize_tail_key_mode(mode);
            }
            if let Some(hand) = args.get("mouseHand").and_then(|v| v.as_str()) {
                s.mouse_hand = crate::config::normalize_mouse_hand(hand);
            }
            if let Some(b) = args.get("showKeyBubbles").and_then(|v| v.as_bool()) {
                s.show_key_bubbles = b;
            }
            if let Some(b) = args.get("soundEnabled").and_then(|v| v.as_bool()) {
                s.sound_enabled = b;
            }
            if let Some(b) = args.get("typingSoundEnabled").and_then(|v| v.as_bool()) {
                s.typing_sound_enabled = b;
            }
            if let Some(vol) = args.get("soundVolume").and_then(|v| v.as_f64()) {
                s.sound_volume = crate::config::normalize_sound_volume(vol);
            }
            if let Some(b) = args.get("soundMuted").and_then(|v| v.as_bool()) {
                s.sound_muted = b;
            }
            if let Some(b) = args.get("alwaysOnTop").and_then(|v| v.as_bool()) {
                s.always_on_top = b;
            }
            if let Some(b) = args.get("yieldOnFullscreen").and_then(|v| v.as_bool()) {
                s.yield_on_fullscreen = b;
            }
            if let Some(b) = args.get("clickThroughLocked").and_then(|v| v.as_bool()) {
                s.click_through_locked = b;
            }
            if let Some(b) = args.get("expressionHotkeys").and_then(|v| v.as_bool()) {
                s.expression_hotkeys = b;
            }
            if let Some(hk) = args.get("pauseHotkey").and_then(|v| v.as_str()) {
                s.pause_hotkey = crate::config::normalize_pause_hotkey(hk);
            }
            if let Some(gm) = args.get("eyeGazeMode").and_then(|v| v.as_str()) {
                s.eye_gaze_mode = crate::config::normalize_eye_gaze_mode(gm);
            }
            if let Some(cap) = args.get("fpsCap").and_then(|v| v.as_u64()) {
                s.fps_cap = crate::config::normalize_fps_cap(cap as u16);
            }
            if let Some(lang) = args.get("language").and_then(|v| v.as_str()) {
                s.language = crate::config::normalize_language(lang);
            }
            match apply_3d_settings(&mut customs, &mut s, args) {
                Ok(true) => {
                    if let Err(e) = save_custom_cats(&customs) {
                        return err_text(&format!("Failed to save the custom skin: {e}"));
                    }
                }
                Ok(false) => {}
                Err(e) => return err_text(&e),
            }
            save_settings(&s);
            on_change();
            ok_text(serde_json::to_value(&s).unwrap_or(json!({})))
        }
        "set_agent_status" => {
            let default_src = if args.get("source").and_then(|v| v.as_str()).is_some() {
                None
            } else {
                Some("MCP")
            };
            let Some(ev) = parse_hook_payload(args, default_src, None, None) else {
                return err_text("Invalid 'status'. Expected one of: working, thinking, waiting, done, error, idle.");
            };
            on_agent_event(ev.clone());
            ok_text(json!({
                "status": "dispatched",
                "event": ev
            }))
        }
        "trigger_action" => {
            let default_src = if args.get("source").and_then(|v| v.as_str()).is_some() {
                None
            } else {
                Some("MCP")
            };
            let Some(ev) = parse_hook_payload(args, default_src, None, None) else {
                return err_text("Invalid 'action'. Expected one of: happy, pet, angry, boop, chin, dizzy, curious, sleep, wake, tail_pat.");
            };
            on_agent_event(ev.clone());
            ok_text(json!({
                "status": "dispatched",
                "event": ev
            }))
        }
        _ => err_text(&format!("Unknown tool: {}", name)),
    }
}
