//! The Customize tab's commands (K71): what the cat wears now, one edit of it, and the live preview of an edit.
use crate::cats::{builtin_cats, delete_custom, load_custom_cats, merge_layers, save_custom, save_custom_cats, show_skin, showing_custom, CatSkinConfig};
use crate::config::{default_coat_3d, known_coat_3d, AppSettings};
use crate::AppState;
use cat_core::looks::{CoatLayers, CoatStyle};
use cat_core::skins::{skin_to_coat, Coat3dColors, SkinConfig};
use cat_scene3d::{base_coat, look_in_effect, styled_coat};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tauri::{AppHandle, Emitter, Manager, State};

mod look_code;

/// The model's orange keys and mouse, on every coat that names no accent.
const DEFAULT_ACCENT: &str = "#f2b25c";
const MARKING_START: f64 = 0.9;
const SOFT_PATCHES_START: f64 = 0.8;
const PATCHES_START: f64 = 0.96;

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
    /// The look to share (K89); None for a drawn skin.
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

/// Takes layers off that only repeat the coat, and gives a newly chosen shape the opacity it looks best at, unless the
/// user moved that slider or `patch` sets it.
fn settle(cat: &CatSkinConfig, l: &mut CoatLayers, patch: &serde_json::Map<String, serde_json::Value>) {
    if patch.is_empty() {
        return;
    }
    let base = coat_of(cat);
    let repeats = |layers: CoatLayers| styled_coat(&base, &CoatStyle { layers, ..Default::default() }) == base;
    let start = |field: &str, opacity: &mut Option<f64>, value: Option<f64>| {
        let moved = opacity.is_some_and(|o| ![SOFT_PATCHES_START, MARKING_START, PATCHES_START].contains(&o));
        if !moved && !patch.contains_key(field) {
            *opacity = value;
        }
    };
    if patch.contains_key("marking") {
        if repeats(CoatLayers { marking: l.marking.clone(), ..Default::default() }) {
            l.marking = None;
        }
        let shape = l.marking.as_deref().filter(|m| *m != "none");
        start("markingOpacity", &mut l.marking_opacity, shape.map(|_| MARKING_START));
    }
    if patch.contains_key("chest") || patch.contains_key("face") {
        if repeats(CoatLayers { chest: l.chest.clone(), face: l.face.clone(), ..Default::default() }) {
            (l.chest, l.face) = (None, None);
        }
        let on = look_in_effect(&base, &CoatStyle { layers: l.clone(), ..Default::default() }).0;
        let value = match (on.chest.as_deref(), on.face.as_deref()) {
            _ if l.chest.is_none() && l.face.is_none() => None,
            (Some("none"), Some("none")) => None,
            (Some("light"), _) | (Some("none"), Some("muzzle")) => Some(SOFT_PATCHES_START),
            _ => Some(PATCHES_START),
        };
        start("patchesOpacity", &mut l.patches_opacity, value);
    }
    if patch.contains_key("points") && repeats(CoatLayers { points: l.points, ..Default::default() }) {
        l.points = None;
    }
}

/// The skin on screen with `patch` on it; saves nothing.
fn patched(customs: &[CatSkinConfig], s: &AppSettings, patch: &CustomizePatch) -> Result<CatSkinConfig, String> {
    let mut cat = current(customs, s);
    let mut colors = cat.coat3d_colors.take().unwrap_or_default();
    // An older skin's one colour for both eyes becomes two, so an edit of one eye leaves the other.
    if !colors.eye_color.is_empty() && ["leftEyeColor", "rightEyeColor"].iter().any(|k| patch.colors.contains_key(*k)) {
        let both = std::mem::take(&mut colors.eye_color);
        for eye in [&mut colors.left_eye_color, &mut colors.right_eye_color] {
            if eye.is_empty() {
                eye.clone_from(&both);
            }
        }
    }
    for (key, value) in &patch.colors {
        colors.set(key, value)?;
    }
    let mut layers = merge_layers(&cat.coat3d_style.take().unwrap_or_default(), &patch.style)?;
    settle(&cat, &mut layers, &patch.style);
    (cat.coat3d_colors, cat.coat3d_style) = (Some(colors), Some(layers));
    Ok(cat)
}

/// Saves `patch` over the custom skin on screen, or as a new one, and shows it.
fn save_patch(customs: &mut Vec<CatSkinConfig>, s: &mut AppSettings, patch: &CustomizePatch) -> Result<(), String> {
    let cat = patched(customs, s, patch)?;
    let existing = showing_custom(customs, s).map(|i| customs[i].id.clone());
    let saved = save_custom(customs, cat, existing.as_deref())?;
    show_skin(s, &saved.id);
    Ok(())
}

/// Saves the look of `code` as a new skin and shows it; false when that is no code.
fn add_look(customs: &mut Vec<CatSkinConfig>, s: &mut AppSettings, code: &str) -> Result<bool, String> {
    let Some(cat) = look_code::decode(code) else { return Ok(false) };
    let saved = save_custom(customs, cat, None)?;
    show_skin(s, &saved.id);
    Ok(true)
}

/// Deletes the skin `added` and shows what was there before it: the custom skin `skin_id`, else the model coat `coat`.
fn drop_added(customs: &mut Vec<CatSkinConfig>, s: &mut AppSettings, added: &str, skin_id: Option<&str>, coat: Option<&str>) -> Result<(), String> {
    delete_custom(customs, s, added)?;
    match skin_id.filter(|id| customs.iter().any(|c| c.id == *id)) {
        Some(id) => show_skin(s, id),
        None => s.coat_3d = coat.and_then(known_coat_3d).unwrap_or_else(default_coat_3d),
    }
    Ok(())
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
        code: look_code::encode(&cat),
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
    save_edit(app, move |customs, s| save_patch(customs, s, &patch).map(|()| true)).await
}

/// Adds the look of a shared code as a new skin; null when `code` is none.
#[tauri::command]
pub async fn use_look_code(app: AppHandle, code: String) -> Result<Option<CustomizeResult>, String> {
    save_edit(app, move |customs, s| add_look(customs, s, &code)).await
}

/// Takes back a change that made the skin `added`.
#[tauri::command]
pub async fn drop_added_look(app: AppHandle, added: String, skin_id: Option<String>, coat: Option<String>) -> Result<Option<CustomizeResult>, String> {
    save_edit(app, move |customs, s| drop_added(customs, s, &added, skin_id.as_deref(), coat.as_deref()).map(|()| true)).await
}

/// Shows `patch` on the pet without saving it, until the next `kuro-settings` (or `kuro-cats` while a skin shows). Not
/// async, so previews reach the pet in the order they were sent.
#[tauri::command]
pub fn preview_customize(app: AppHandle, state: State<'_, AppState>, patch: CustomizePatch) -> Result<(), String> {
    let s = state.settings.lock().unwrap().clone();
    let cat = patched(&load_custom_cats(), &s, &patch)?;
    app.emit("kuro-cat-preview", cat).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Coat3dColors;
    use serde_json::json;

    fn patch(v: serde_json::Value) -> CustomizePatch {
        serde_json::from_value(v).unwrap()
    }

    fn on_coat(coat: &str) -> AppSettings {
        AppSettings { coat_3d: coat.to_string(), ..Default::default() }
    }

    fn colour(customs: &[CatSkinConfig], s: &AppSettings, key: &str) -> (String, bool) {
        let c = state_of(customs, s).colors.remove(key).unwrap_or_else(|| panic!("{key} missing"));
        (c.value, c.own)
    }

    /// The skin "mine", showing, on `coat` or drawn.
    fn showing(coat: Option<&str>, colors: Coat3dColors) -> (Vec<CatSkinConfig>, AppSettings) {
        let mut cat = builtin_cats().remove(0);
        (cat.id, cat.name, cat.builtin) = ("mine".into(), "Mine".into(), false);
        (cat.fur_color, cat.coat3d, cat.coat3d_colors) = ("#f49235".into(), coat.map(String::from), Some(colors));
        (vec![cat], AppSettings { coat_3d: "skin".into(), cat_breed: "mine".into(), ..Default::default() })
    }

    #[test]
    fn first_edit_copies_the_coat_then_edits_it() {
        let (mut customs, mut s) = (Vec::new(), on_coat("orange"));
        save_patch(&mut customs, &mut s, &patch(json!({ "colors": { "bodyColor": "#8FA08A" } }))).unwrap();
        assert_eq!((customs.len(), customs[0].name.as_str(), customs[0].coat3d.as_deref()), (1, "Custom", Some("orange")));
        assert_eq!((s.coat_3d.as_str(), &s.cat_breed), ("skin", &customs[0].id));
        save_patch(&mut customs, &mut s, &patch(json!({ "colors": { "tailColor": "#3a3735" } }))).unwrap();
        let c = customs[0].coat3d_colors.as_ref().unwrap();
        assert_eq!((customs.len(), c.body_color.as_str(), c.tail_color.as_str()), (1, "#8fa08a", "#3a3735"));
        let state = state_of(&customs, &s);
        assert_eq!((state.skin_id.as_deref(), state.name.as_str(), state.base_coat.as_deref()), (Some(s.cat_breed.as_str()), "Custom", Some("orange")));
    }

    #[test]
    fn a_shared_code_becomes_a_new_skin() {
        let (mut customs, mut s) = showing(Some("orange"), Coat3dColors { tail_color: "#8fa08a".into(), ..Default::default() });
        let code = state_of(&customs, &s).code.unwrap();
        let before = serde_json::to_value(&customs).unwrap();
        assert_eq!(add_look(&mut customs, &mut s, "not a code!"), Ok(false));
        assert_eq!((serde_json::to_value(&customs).unwrap(), s.cat_breed.as_str()), (before.clone(), "mine"));
        s.coat_3d = "white".into();
        assert_eq!(add_look(&mut customs, &mut s, &code), Ok(true));
        assert_eq!((customs.len(), serde_json::to_value(&customs[..1]).unwrap()), (2, before), "the old skin stays");
        let state = state_of(&customs, &s);
        assert_eq!((state.skin_id.as_ref(), state.base_coat.as_deref(), state.code), (Some(&customs[1].id), Some("orange"), Some(code)));
        assert_eq!(colour(&customs, &s, "tailColor"), ("#8fa08a".into(), true));
    }

    #[test]
    fn going_back_removes_the_added_skin_only() {
        for (coat, skin_id, shows) in [("skin", Some("mine"), ("skin", "mine")), ("white", None, ("white", "black"))] {
            let (mut customs, mut s) = showing(Some("orange"), Coat3dColors::default());
            s.coat_3d = coat.into();
            let before = serde_json::to_value(&customs).unwrap();
            add_look(&mut customs, &mut s, "3Qm").unwrap();
            let added = s.cat_breed.clone();
            drop_added(&mut customs, &mut s, &added, skin_id, Some("white")).unwrap();
            assert_eq!((serde_json::to_value(&customs).unwrap(), s.coat_3d.as_str(), s.cat_breed.as_str()), (before, shows.0, shows.1));
        }
    }

    #[test]
    fn clearing_a_colour_gives_the_coats_own() {
        let (mut customs, mut s) = (Vec::new(), on_coat("orange"));
        save_patch(&mut customs, &mut s, &patch(json!({ "colors": { "bodyColor": "#8fa08a" } }))).unwrap();
        assert_eq!(colour(&customs, &s, "bodyColor"), ("#8fa08a".into(), true));
        save_patch(&mut customs, &mut s, &patch(json!({ "colors": { "bodyColor": "" } }))).unwrap();
        assert_eq!(colour(&customs, &s, "bodyColor"), ("#e9973f".into(), false));
        assert_eq!(customs[0].coat3d_colors, None);
    }

    #[test]
    fn bad_patches_change_nothing() {
        for bad in [
            json!({ "colors": { "bodyColor": "red" } }),
            json!({ "colors": { "noseColor": "#111111" } }),
            json!({ "style": { "marking": "zebra" } }),
            json!({ "style": { "stripes": true } }),
            json!({ "colors": { "bodyColor": "#111111" }, "style": { "points": "yes" } }),
        ] {
            let (mut customs, mut s) = showing(Some("orange"), Coat3dColors::default());
            let before = (serde_json::to_value(&customs).unwrap(), s.clone());
            assert!(save_patch(&mut customs, &mut s, &patch(bad.clone())).is_err(), "{bad}");
            assert_eq!((serde_json::to_value(&customs).unwrap(), s), before, "{bad}");
        }
    }

    #[test]
    fn edit_after_the_skin_is_gone_starts_from_tuxedo() {
        let mut s = AppSettings { coat_3d: "skin".into(), cat_breed: "gone".into(), ..Default::default() };
        let mut customs = Vec::new();
        let state = state_of(&customs, &s);
        assert_eq!((state.skin_id, state.base_coat.as_deref()), (None, Some("tuxedo")));
        save_patch(&mut customs, &mut s, &patch(json!({ "colors": { "tailColor": "#111111" } }))).unwrap();
        assert_eq!((customs[0].coat3d.as_deref(), &s.cat_breed), (Some("tuxedo"), &customs[0].id));
    }

    #[test]
    fn one_eye_never_moves_the_other() {
        const COAT: &str = "#b9c47e";
        for (old, rest) in [("", COAT), ("#222222", "#222222")] {
            let (mut customs, mut s) = showing(Some("orange"), Coat3dColors { eye_color: old.into(), ..Default::default() });
            let mut set = |key: &str, v: &str| {
                save_patch(&mut customs, &mut s, &patch(json!({ "colors": { key: v } }))).unwrap();
                (colour(&customs, &s, "leftEyeColor"), colour(&customs, &s, "rightEyeColor"))
            };
            let untouched = (rest.to_string(), !old.is_empty());
            assert_eq!(set("leftEyeColor", "#111111"), (("#111111".into(), true), untouched.clone()), "set left, old {old:?}");
            assert_eq!(set("leftEyeColor", ""), ((COAT.into(), false), untouched), "clear left, old {old:?}");
            assert_eq!(set("rightEyeColor", ""), ((COAT.into(), false), (COAT.into(), false)), "clear right, old {old:?}");
        }
    }

    #[test]
    fn choosing_a_shape_sets_its_starting_opacity() {
        let (mut customs, mut s) = (Vec::new(), on_coat("white"));
        let mut opacities = |style: serde_json::Value| {
            save_patch(&mut customs, &mut s, &patch(json!({ "style": style }))).unwrap();
            let l = customs[0].coat3d_style.clone().unwrap_or_default();
            (l.marking_opacity, l.patches_opacity)
        };
        assert_eq!(opacities(json!({ "marking": "mackerel" })), (Some(0.9), None));
        assert_eq!(opacities(json!({ "chest": "light" })), (Some(0.9), Some(0.8)));
        assert_eq!(opacities(json!({ "chest": "tuxedo" })), (Some(0.9), Some(0.96)));
        assert_eq!(opacities(json!({ "chest": "none", "face": "muzzle" })), (Some(0.9), Some(0.8)));
        assert_eq!(opacities(json!({ "face": "blaze" })), (Some(0.9), Some(0.96)));
        assert_eq!(opacities(json!({ "patchesOpacity": 0.5 })), (Some(0.9), Some(0.5)));
        assert_eq!(opacities(json!({ "chest": "light" })), (Some(0.9), Some(0.5)), "a slider the user moved stays");
        assert_eq!(opacities(json!({ "chest": "van", "patchesOpacity": 0.7 })), (Some(0.9), Some(0.7)), "the patch's own value wins");
    }

    #[test]
    fn going_back_to_the_bases_marking_is_the_base() {
        let (mut customs, mut s) = (Vec::new(), on_coat("orange"));
        for marking in ["mackerel", "tabby"] {
            save_patch(&mut customs, &mut s, &patch(json!({ "style": { "marking": marking } }))).unwrap();
        }
        assert_eq!(customs[0].coat3d_style, None);
        let (mut customs, mut s) = (Vec::new(), on_coat("gray-white"));
        for chest in ["van", "cow"] {
            save_patch(&mut customs, &mut s, &patch(json!({ "style": { "chest": chest } }))).unwrap();
        }
        assert_eq!(customs[0].coat3d_style, None);
        // Blue has faint forehead marks without a marking: None there takes them off, so it is kept.
        let (mut customs, mut s) = (Vec::new(), on_coat("blue"));
        save_patch(&mut customs, &mut s, &patch(json!({ "style": { "marking": "none" } }))).unwrap();
        assert_eq!(customs[0].coat3d_style.as_ref().unwrap().marking.as_deref(), Some("none"));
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

    #[test]
    fn the_own_colours_and_layers_bring_a_look_back() {
        let colors = Coat3dColors { eye_color: "#222222".into(), tail_color: "#111111".into(), ..Default::default() };
        let (mut customs, mut s) = showing(Some("orange"), colors);
        save_patch(&mut customs, &mut s, &patch(json!({ "style": { "marking": "mackerel", "points": true } }))).unwrap();
        let before = state_of(&customs, &s);
        let random = json!({ "colors": { "bodyColor": "#8fa08a", "leftEyeColor": "#6b4f3f", "tailColor": "" }, "style": { "marking": "tortie", "chest": "van", "points": false } });
        save_patch(&mut customs, &mut s, &patch(random)).unwrap();
        // What Undo sends.
        let colors: BTreeMap<String, String> = before.colors.iter().map(|(k, c)| (k.clone(), if c.own { c.value.clone() } else { String::new() })).collect();
        let own = serde_json::to_value(&before.own_style).unwrap();
        let style = crate::cats::LAYER_FIELDS.iter().map(|k| (k.to_string(), own[*k].clone())).collect();
        save_patch(&mut customs, &mut s, &CustomizePatch { colors, style }).unwrap();
        assert_eq!(serde_json::to_value(state_of(&customs, &s)).unwrap(), serde_json::to_value(before).unwrap());
    }

    #[test]
    fn drawn_skin_edits_stay_drawn() {
        let (mut customs, mut s) = showing(None, Coat3dColors::default());
        save_patch(&mut customs, &mut s, &patch(json!({ "colors": { "tailColor": "#111111" } }))).unwrap();
        assert_eq!((customs.len(), &customs[0].coat3d, customs[0].fur_color.as_str()), (1, &None, "#f49235"));
        assert_eq!(colour(&customs, &s, "tailColor"), ("#111111".into(), true));
        assert_eq!(colour(&customs, &s, "bodyColor"), ("#f49235".into(), false));
        assert_eq!(state_of(&customs, &s).base_coat, None);
    }
}
