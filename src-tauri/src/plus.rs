//! K112: CatTyping+, the paid part: whether it is unlocked, what is taken off the cat while it is not, and the menu's
//! commands. The parts themselves and the license key's code are in the private submodule plus/, compiled in by the
//! `plus` feature; a build without it is always locked.
use cat_core::behaviour::BehaviourSettings;
use cat_core::looks::NameTagConfig;
use cat_scene3d::{FREE_HATS, HAT_IDS};
use serde::Serialize;
use serde_json::Value;
use std::sync::atomic::{AtomicU8, Ordering};
use tauri::AppHandle;

#[cfg(feature = "plus")]
#[path = "../../plus/app/license.rs"]
mod license;

/// The key: none here, one that works, one Polar no longer takes, or one Polar has not confirmed for 30 days.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(not(feature = "plus"), allow(dead_code))]
pub enum PlusStatus {
    None,
    On,
    Refused,
    Stale,
}

static STATUS: AtomicU8 = AtomicU8::new(PlusStatus::None as u8);

#[derive(Clone, Serialize)]
pub struct PlusState {
    /// This build has CatTyping+ in it.
    available: bool,
    unlocked: bool,
    status: PlusStatus,
}

pub fn unlocked() -> bool {
    STATUS.load(Ordering::Relaxed) == PlusStatus::On as u8
}

/// The same from plus.json: an agent's `--mcp` server is a process of its own, where `start` never runs.
pub fn unlocked_on_disk() -> bool {
    #[cfg(feature = "plus")]
    return license::saved_status() == PlusStatus::On;
    #[cfg(not(feature = "plus"))]
    false
}

/// A key that is paid for but waits for Polar's answer.
pub fn waiting() -> bool {
    STATUS.load(Ordering::Relaxed) == PlusStatus::Stale as u8
}

fn state() -> PlusState {
    let status = match STATUS.load(Ordering::Relaxed) {
        s if s == PlusStatus::On as u8 => PlusStatus::On,
        s if s == PlusStatus::Refused as u8 => PlusStatus::Refused,
        s if s == PlusStatus::Stale as u8 => PlusStatus::Stale,
        _ => PlusStatus::None,
    };
    PlusState { available: cfg!(feature = "plus"), unlocked: unlocked(), status }
}

/// Whether hat `id` (of HAT_IDS) needs CatTyping+.
fn plus_hat(id: &str) -> bool {
    HAT_IDS.contains(&id) && !FREE_HATS.contains(&id)
}

/// K114: the emotions that need CatTyping+. The core plays none while locked (`strip_settings` turns `scenes` off).
const PLUS_MOODS: [&str; 4] = ["sparkle", "stars", "idea", "drowsy"];

pub fn mood_locked(emotion: &str, unlocked: bool) -> bool {
    !unlocked && PLUS_MOODS.contains(&emotion)
}

/// Takes the locked items off the cat. Only the cat's copy: the saved settings keep them for when the key is back.
pub fn strip_settings(s: &mut BehaviourSettings, unlocked: bool) {
    s.scenes = unlocked;
    if unlocked {
        return;
    }
    if plus_hat(&s.hat) {
        s.hat.clear();
    }
    s.tail_ribbon = false;
    s.slack_off = false;
    s.music_box = false;
}

/// The same for the name tag's config, which carries the scarf and the cape.
pub fn strip_tag(tag: &mut NameTagConfig, unlocked: bool) {
    tag.scarf &= unlocked;
    tag.cape &= unlocked;
}

/// An agent's `update_settings`, or the fields of a skin it writes, with a locked item is refused with the reason.
pub fn check_locked(args: &Value, unlocked: bool) -> Result<(), String> {
    let text = |key: &str| args[key].as_str().unwrap_or_default().trim().to_ascii_lowercase();
    let coat = |key: &str| !args[key].is_null();
    let locked = plus_hat(&text("hat")) || matches!(text("neckwear").as_str(), "scarf" | "cape") || args["tailRibbon"] == true || args["slackOff"] == true
        || !matches!(text("capePattern").as_str(), "" | "plain")
        || !matches!(text("capeHem").as_str(), "" | "round")
        || !matches!(text("musicBoxType").as_str(), "" | "random")
        || text("collarColor").starts_with('#') || coat("coat3dColors") || coat("coat3dStyle");
    if locked && !unlocked {
        return Err(format!(
            "This needs CatTyping+, which is not unlocked here. Free: the hats {}, the collar in its named colours, and every coat3d as it is. patch_cat with only the fields that change keeps the rest of a skin.",
            FREE_HATS.join(" and ")
        ));
    }
    Ok(())
}

/// For the commands that edit a look: the error is a code, the menu covers the tab anyway.
pub fn require() -> Result<(), String> {
    if unlocked() { Ok(()) } else { Err("locked".into()) }
}

#[tauri::command]
pub(crate) fn plus_state() -> PlusState {
    state()
}

/// The idle scenes a test build's button plays, the newest first; none in any other build, which has no button.
#[tauri::command]
pub(crate) fn test_scenes() -> Vec<&'static str> {
    #[cfg(feature = "plus")]
    if license::TEST_BUILD {
        return cat_core::behaviour::IdleScene::newest_first().map(|s| s.id()).collect();
    }
    Vec::new()
}

/// Reads the saved key before the cat is drawn, and keeps asking Polar about it: every 12 hours, every minute
/// while it waits for an answer.
#[cfg(feature = "plus")]
pub fn start(app: &AppHandle) {
    license::print_build_kind();
    STATUS.store(license::saved_status() as u8, Ordering::Relaxed);
    let app = app.clone();
    std::thread::spawn(move || loop {
        if asks(state().status, license::due()) {
            tauri::async_runtime::block_on(refresh(&app));
        }
        std::thread::sleep(pause(state().status));
    });
}

#[cfg(not(feature = "plus"))]
pub fn start(_app: &AppHandle) {}

#[cfg(feature = "plus")]
fn asks(status: PlusStatus, due: bool) -> bool {
    due || status == PlusStatus::Stale
}

#[cfg(feature = "plus")]
fn pause(status: PlusStatus) -> std::time::Duration {
    std::time::Duration::from_secs(if status == PlusStatus::Stale { 60 } else { 3600 })
}

/// Asks Polar about the saved key.
#[cfg(feature = "plus")]
async fn refresh(app: &AppHandle) {
    let status = license::check_here().await;
    changed(app, status);
}

/// Tells the menu, and has the pet's window send the cat its settings again (`kuro-settings`), now with other items
/// allowed.
#[cfg(feature = "plus")]
fn changed(app: &AppHandle, status: PlusStatus) {
    use tauri::{Emitter, Manager};
    if STATUS.swap(status as u8, Ordering::Relaxed) == status as u8 {
        return;
    }
    let _ = app.emit("plus-state", state());
    let settings = app.state::<crate::AppState>().settings.lock().unwrap().clone();
    let _ = app.emit("kuro-settings", settings);
}

/// The errors are codes the menu puts in words: "unknown", "refused", "offline".
#[tauri::command]
pub(crate) async fn plus_activate(app: AppHandle, key: String) -> Result<PlusState, String> {
    #[cfg(feature = "plus")]
    {
        changed(&app, license::activate_here(&key).await?);
        Ok(state())
    }
    #[cfg(not(feature = "plus"))]
    {
        let _ = (app, key);
        Err("unknown".into())
    }
}

#[tauri::command]
pub(crate) async fn plus_remove(app: AppHandle) -> Result<PlusState, String> {
    #[cfg(feature = "plus")]
    changed(&app, license::remove_here().await?);
    let _ = app;
    Ok(state())
}

/// The checkout page. The address is fixed in Rust, so the webview cannot open any other.
#[tauri::command]
pub(crate) fn plus_buy() {
    #[cfg(feature = "plus")]
    crate::updates::open_page(license::checkout_url());
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A paid user back after a month, before the wifi has joined, must not wait an hour.
    #[test]
    #[cfg(feature = "plus")]
    fn plus_asks_every_minute_while_the_key_waits() {
        assert!(asks(PlusStatus::Stale, false) && asks(PlusStatus::On, true) && !asks(PlusStatus::On, false));
        assert_eq!((pause(PlusStatus::Stale).as_secs(), pause(PlusStatus::On).as_secs()), (60, 3600));
    }

    #[test]
    fn only_a_test_build_has_the_scene_button() {
        assert!(test_scenes().is_empty());
    }

    #[test]
    fn plus_items_come_off_only_while_locked() {
        for (hat, locked) in [("witch", ""), ("dino", ""), ("party", "party"), ("xmas", "xmas"), ("none", "none")] {
            let mut s = BehaviourSettings { hat: hat.into(), tail_ribbon: true, slack_off: true, music_box: true, ..Default::default() };
            strip_settings(&mut s, true);
            assert_eq!((s.hat.as_str(), s.tail_ribbon, s.slack_off, s.scenes, s.music_box), (hat, true, true, true, true));
            strip_settings(&mut s, false);
            assert_eq!((s.hat.as_str(), s.tail_ribbon, s.slack_off, s.scenes, s.music_box), (locked, false, false, false, false));
            // The next settings start from these: the key turns the scenes on again.
            strip_settings(&mut s, true);
            assert!(s.scenes);
        }
        let mut tag = NameTagConfig { scarf: true, cape: true, ..Default::default() };
        strip_tag(&mut tag, true);
        assert!(tag.scarf && tag.cape);
        strip_tag(&mut tag, false);
        assert!(!tag.scarf && !tag.cape);
    }

    #[test]
    fn plus_moods_are_locked_and_the_others_never() {
        assert!(PLUS_MOODS.iter().all(|m| mood_locked(m, false) && !mood_locked(m, true)));
        assert!(!mood_locked("happy", false) && !mood_locked("sleep", false));
    }

    #[test]
    fn plus_items_are_refused_to_agents_only_while_locked() {
        for args in [json!({ "hat": " Witch" }), json!({ "neckwear": "scarf" }), json!({ "neckwear": "cape" }), json!({ "capePattern": "daisy" }), json!({ "capeHem": "fringe" }), json!({ "tailRibbon": true, "hat": "party" }),
            json!({ "musicBoxType": "Radio" }), json!({ "slackOff": true }),
            json!({ "collarColor": "#8fa08a" }), json!({ "coat3dColors": { "orange": null } }), json!({ "id": "mine", "coat3dStyle": { "marking": "tabby" } })] {
            assert!(check_locked(&args, false).unwrap_err().contains("CatTyping+"), "{args}");
            assert!(check_locked(&args, true).is_ok());
        }
        for args in [json!({ "hat": "none" }), json!({ "hat": "party" }), json!({ "hat": "crown" }), json!({ "tailRibbon": false, "slackOff": false, "neckwear": "collar" }),
            json!({ "reactToMusic": true, "musicBoxType": "random" }),
            json!({ "collarColor": "blue", "coat3d": "orange" }), json!({ "id": "mine", "furColor": "#111111", "coat3dColors": null }), json!({})] {
            assert!(check_locked(&args, false).is_ok(), "{args}");
        }
    }
}
