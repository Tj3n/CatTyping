//! The Customize tab's commands (K71): what the cat wears now, one edit of it, and the live preview of an edit. The
//! editing itself is part of CatTyping+ (K112), in `edit`.
use crate::cats::{builtin_cats, load_custom_cats, save_custom_cats, showing_custom, CatSkinConfig};
use crate::config::{default_coat_3d, known_coat_3d, AppSettings};
use crate::AppState;
use cat_core::looks::{CoatLayers, CoatStyle};
use cat_core::skins::{skin_to_coat, Coat3dColors, SkinConfig};
use cat_scene3d::{base_coat, look_in_effect};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tauri::{AppHandle, Emitter, Manager, State};

#[cfg(feature = "plus")]
#[path = "../../plus/app/customize/edit.rs"]
mod edit;
#[cfg(not(feature = "plus"))]
#[path = "customize/edit_stub.rs"]
mod edit;

/// The model's orange keys and mouse, on every coat that names no accent.
const DEFAULT_ACCENT: &str = "#f2b25c";
/// One edit: colours by their JSON key ("" gives the part back to the coat), layer fields (null likewise).
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CustomizePatch {
    colors: BTreeMap<String, String>,
    style: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomizeState {
    /// The custom skin on screen; None on a built-in coat.
    skin_id: Option<String>,
    name: String,
    /// The model coat under it; None for a drawn skin.
    base_coat: Option<String>,
    /// The layers on show, every field set.
    style: CoatLayers,
    /// Only what the user set, so an edit can be undone.
    own_style: CoatLayers,
    colors: BTreeMap<String, ColorState>,
    /// The look to share (K89); None for a drawn skin, and without CatTyping+.
    code: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ColorState {
    value: String,
    /// The user set it.
    own: bool,
}

#[derive(Debug, Serialize)]
pub struct CustomizeResult {
    state: CustomizeState,
    settings: AppSettings,
}

/// The skin on screen, or an unsaved one on the coat that shows.
fn current(customs: &[CatSkinConfig], s: &AppSettings) -> CatSkinConfig {
    if let Some(i) = showing_custom(customs, s) {
        return customs[i].clone();
    }
    skin_on(&known_coat_3d(&s.coat_3d).unwrap_or_else(default_coat_3d))
}

/// A skin on the model coat `coat`, without an id or a name yet.
fn skin_on(coat: &str) -> CatSkinConfig {
    let mut cat = builtin_cats().remove(0);
    (cat.id, cat.name, cat.emoji, cat.builtin) = (String::new(), String::new(), None, false);
    cat.coat3d = Some(coat.to_string());
    cat
}

fn skin_config(cat: &CatSkinConfig) -> SkinConfig {
    SkinConfig::from_json(&serde_json::to_value(cat).unwrap_or_default())
}

fn coat_of(cat: &CatSkinConfig) -> cat_scene3d::paint::Coat {
    base_coat(cat.coat3d.as_deref().unwrap_or_default(), &cat.id, Some(&skin_config(cat)))
}

fn state_of(customs: &[CatSkinConfig], s: &AppSettings) -> CustomizeState {
    let cat = current(customs, s);
    let mut own = cat.coat3d_colors.clone().unwrap_or_default();
    let own_style = cat.coat3d_style.clone().unwrap_or_default();
    let colors = Coat3dColors::from_json(&serde_json::to_value(&own).unwrap_or_default());
    let (style, shown) = look_in_effect(&coat_of(&cat), &CoatStyle { layers: own_style.clone(), colors });
    let accent = if cat.coat3d.is_some() { DEFAULT_ACCENT.to_string() } else { skin_to_coat(&cat.id, Some(&skin_config(&cat))).1 };
    let accent = if own.accent_color.is_empty() { accent } else { own.accent_color.clone() };
    let both_eyes = !own.eye_color.is_empty();
    let mut set: BTreeMap<&str, bool> = own.fields_mut().into_iter().map(|(k, v)| (k, !v.is_empty())).collect();
    for eye in ["leftEyeColor", "rightEyeColor"] {
        *set.entry(eye).or_default() |= both_eyes;
    }
    CustomizeState {
        code: edit::code_of(&cat),
        skin_id: Some(cat.id).filter(|id| !id.is_empty()),
        name: cat.name,
        base_coat: cat.coat3d,
        style,
        own_style,
        colors: shown.into_iter().chain([("accentColor", accent)])
            .map(|(key, value)| (key.to_string(), ColorState { value, own: set[key] }))
            .collect(),
    }
}

#[tauri::command]
pub async fn customize_state(app: AppHandle) -> Result<CustomizeState, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let s = state.settings.lock().unwrap().clone();
        state_of(&load_custom_cats(), &s)
    })
    .await
    .map_err(|e| e.to_string())
}

/// Saves what `edit` makes of the skins and the settings, unless it gives false. The settings stay locked from load to
/// save, so two quick first edits make one skin.
async fn save_edit(
    app: AppHandle,
    edit: impl FnOnce(&mut Vec<CatSkinConfig>, &mut AppSettings) -> Result<bool, String> + Send + 'static,
) -> Result<Option<CustomizeResult>, String> {
    crate::plus::require()?;
    tauri::async_runtime::spawn_blocking(move || {
        let result = {
            let state = app.state::<AppState>();
            let mut s = state.settings.lock().unwrap();
            let mut customs = load_custom_cats();
            let mut settings = s.clone();
            if !edit(&mut customs, &mut settings)? {
                return Ok(None);
            }
            save_custom_cats(&customs)?;
            crate::config::save_settings(&settings);
            *s = settings.clone();
            CustomizeResult { state: state_of(&customs, &settings), settings }
        };
        let _ = app.emit("kuro-cats", crate::cats::all_cats());
        let _ = app.emit("kuro-settings", &result.settings);
        Ok(Some(result))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn customize_cat(app: AppHandle, patch: CustomizePatch) -> Result<Option<CustomizeResult>, String> {
    save_edit(app, move |customs, s| edit::save_patch(customs, s, &patch).map(|()| true)).await
}

/// Adds the look of a shared code as a new skin; null when `code` is none.
#[tauri::command]
pub async fn use_look_code(app: AppHandle, code: String) -> Result<Option<CustomizeResult>, String> {
    save_edit(app, move |customs, s| edit::add_look(customs, s, &code)).await
}

/// Takes back a change that made the skin `added`.
#[tauri::command]
pub async fn drop_added_look(app: AppHandle, added: String, skin_id: Option<String>, coat: Option<String>) -> Result<Option<CustomizeResult>, String> {
    save_edit(app, move |customs, s| edit::drop_added(customs, s, &added, skin_id.as_deref(), coat.as_deref()).map(|()| true)).await
}

/// Shows `patch` on the pet without saving it, until the next `kuro-settings` (or `kuro-cats` while a skin shows). Not
/// async, so previews reach the pet in the order they were sent.
#[tauri::command]
pub fn preview_customize(app: AppHandle, state: State<'_, AppState>, patch: CustomizePatch) -> Result<(), String> {
    crate::plus::require()?;
    let s = state.settings.lock().unwrap().clone();
    let cat = edit::patched(&load_custom_cats(), &s, &patch)?;
    app.emit("kuro-cat-preview", cat).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on_coat(coat: &str) -> AppSettings {
        AppSettings { coat_3d: coat.to_string(), ..Default::default() }
    }

    fn colour(customs: &[CatSkinConfig], s: &AppSettings, key: &str) -> (String, bool) {
        let c = state_of(customs, s).colors.remove(key).unwrap_or_else(|| panic!("{key} missing"));
        (c.value, c.own)
    }

    #[test]
    fn state_shows_what_is_drawn() {
        let style = |coat: &str| state_of(&[], &on_coat(coat)).style;
        assert_eq!(style("siamese").points, Some(true));
        assert_eq!(colour(&[], &on_coat("siamese"), "pointsColor"), ("#2e2521".into(), false));
        let gray = style("gray-white");
        assert_eq!((gray.chest.as_deref(), gray.face.as_deref()), (Some("cow"), Some("blaze")));
        assert_eq!(style("tuxedo").chest.as_deref(), Some("none"));
        assert_eq!(colour(&[], &on_coat("tuxedo"), "accentColor"), ("#f2b25c".into(), false));
        assert_eq!(state_of(&[], &on_coat("tuxedo")).own_style, CoatLayers::default());
    }

    /// K112: a skin made with CatTyping+ still shows in a build without it, but cannot be edited or shared.
    #[test]
    #[cfg(not(feature = "plus"))]
    fn the_free_build_shows_a_custom_skin_and_edits_nothing() {
        let mut cat = skin_on("orange");
        cat.id = "mine".into();
        cat.coat3d_colors = Some(crate::config::Coat3dColors { tail_color: "#111111".into(), ..Default::default() });
        let (mut customs, mut s) = (vec![cat], AppSettings { coat_3d: "skin".into(), cat_breed: "mine".into(), ..Default::default() });
        let before = (serde_json::to_value(&customs).unwrap(), s.clone());
        assert_eq!(colour(&customs, &s, "tailColor"), ("#111111".into(), true));
        assert_eq!(state_of(&customs, &s).code, None);
        let patch: CustomizePatch = serde_json::from_value(serde_json::json!({ "colors": { "bodyColor": "#8fa08a" } })).unwrap();
        assert!(edit::save_patch(&mut customs, &mut s, &patch).is_err());
        assert!(edit::add_look(&mut customs, &mut s, "3Qm").is_err());
        assert_eq!((serde_json::to_value(&customs).unwrap(), s), before);
    }
}
