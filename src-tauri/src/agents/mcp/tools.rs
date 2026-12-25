//! What each MCP tool does.

use super::event::AgentCompanionEvent;
use super::hook_payload::parse_hook_payload;
use super::reminder_tool::{delete_reminder, set_reminder};
use super::settings_tool::apply_settings;
use super::tool_schema::tool_definitions;
use crate::cats::{
    apply_patch, builtin_cats, cat_schema_guide, cats_path, load_custom_cats, sanitize_cat_id, save_custom,
    save_custom_cats, show_skin, CatSkinConfig,
};
use crate::config::{load_settings, save_settings, AppSettings, MODEL_COAT_IDS};
use serde_json::{json, Value};

/// Adds an MCP call to the totals; a name no tool has is left out.
pub(super) fn count_tool(name: &str) {
    if tool_definitions().as_array().is_some_and(|tools| tools.iter().any(|t| t["name"] == name)) {
        crate::stats::add("mcp.total");
        crate::stats::add(&format!("mcp.tool.{name}"));
    }
}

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
            if let Err(e) = crate::plus::check_locked(&Value::Object(fields.clone()), crate::plus::unlocked_on_disk()) {
                return err_text(&e);
            }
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
            let mut customs = load_custom_cats();
            let mut s = load_settings();
            if let Err(e) = crate::plus::check_locked(&asked_for(args, &s), crate::plus::unlocked_on_disk()) {
                return err_text(&e);
            }
            match apply_settings(&mut customs, &mut s, args) {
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
        "set_reminder" | "delete_reminder" => {
            let mut s = load_settings();
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as i64);
            let done = if name == "set_reminder" {
                set_reminder(&mut s, args, now).map(|r| json!({ "status": "saved", "reminder": r }))
            } else {
                delete_reminder(&mut s, args).map(|id| json!({ "status": "deleted", "id": id }))
            };
            match done {
                Ok(payload) => {
                    save_settings(&s);
                    on_change();
                    ok_text(payload)
                }
                Err(e) => err_text(&e),
            }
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
                return err_text("Invalid 'action'. Expected one of: happy, pet, angry, boop, chin, dizzy, sparkle, stars, idea, drowsy, curious, sleep, wake, tail_pat.");
            };
            if ev.action.as_deref().is_some_and(|a| crate::plus::mood_locked(a, crate::plus::unlocked_on_disk())) {
                return err_text("This action needs CatTyping+, which is not unlocked here. Free: happy, pet, angry, boop, chin, dizzy, curious, sleep, wake, tail_pat.");
            }
            on_agent_event(ev.clone());
            ok_text(json!({
                "status": "dispatched",
                "event": ev
            }))
        }
        _ => err_text(&format!("Unknown tool: {}", name)),
    }
}

/// `args` without the settings that already have that value. `coat3dColors` stays: in a call it edits a skin.
fn asked_for(args: &Value, s: &AppSettings) -> Value {
    let saved = serde_json::to_value(s).unwrap_or_default();
    let mut asked = args.clone();
    if let Some(fields) = asked.as_object_mut() {
        fields.retain(|key, value| key == "coat3dColors" || saved.get(key) != Some(value));
    }
    asked
}

#[cfg(all(test, feature = "plus"))]
mod tests {
    use super::*;

    /// An agent's `--mcp` is a process of its own: only plus.json tells it about the key, also one given later.
    #[test]
    fn plus_agents_see_the_key_the_app_saved() {
        // The unknown skin stops each call right after the lock, before anything is saved.
        let calls = [
            ("update_settings", json!({ "hat": "witch", "catBreed": "no such skin" })),
            ("patch_cat", json!({ "id": "no such skin", "patch": { "coat3dColors": { "bodyColor": "#111111" } } })),
        ];
        let ask = || calls.each_ref().map(|(tool, args)| {
            let answer = execute_tool(tool, args, &|| {}, &|_| {});
            answer["content"][0]["text"].as_str().unwrap().contains("CatTyping+")
        });
        let file = crate::config::app_data_dir().join("plus.json");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        for (saved, refused) in [(None, true), (Some(false), false), (Some(true), true)] {
            if let Some(locked) = saved {
                std::fs::write(&file, json!({ "key": "K", "activationId": "a", "checkedAt": now, "locked": locked }).to_string()).unwrap();
            }
            assert_eq!(ask(), [refused; 2], "{saved:?}");
        }
        std::fs::remove_file(&file).unwrap();
    }

    /// An agent that reads the settings and sends them back with one change is not asking for the locked ones it repeats.
    #[test]
    fn plus_items_an_agent_repeats_are_no_change() {
        let s = AppSettings { hat: "witch".into(), collar_color: "#8fa08a".into(), ..Default::default() };
        let same = json!({ "hat": "witch", "collarColor": "#8fa08a", "volume": 0.2 });
        assert_eq!(asked_for(&same, &s), json!({ "volume": 0.2 }));
        assert_eq!(asked_for(&json!({ "hat": "bat" }), &s), json!({ "hat": "bat" }));
        // Sent back, the old per-coat colours are an edit: they make a skin.
        let old = json!({ "coat3dColors": { "orange": { "bodyColor": "#111111" } } });
        let mut all = serde_json::to_value(AppSettings::default()).unwrap();
        all["coat3dColors"] = old["coat3dColors"].clone();
        let s: AppSettings = serde_json::from_value(all).unwrap();
        assert_eq!(serde_json::to_value(&s).unwrap()["coat3dColors"], old["coat3dColors"], "saved the same");
        assert_eq!(asked_for(&old, &s), old);
    }
}
