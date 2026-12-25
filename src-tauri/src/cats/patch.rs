//! Edits of a skin, and which skin shows.

use super::CatSkinConfig;
use crate::config::{AppSettings, COAT_SKIN};
use cat_core::looks::CoatLayers;

/// The fields of `coat3dStyle`.
pub const LAYER_FIELDS: [&str; 8] = ["marking", "chest", "face", "points", "armMarking", "markingOpacity", "patchesOpacity", "pointsOpacity"];

/// `base` with the layer fields of `changes` set (null takes one off); an unknown field or value is refused.
pub fn merge_layers(base: &CoatLayers, changes: &serde_json::Map<String, serde_json::Value>) -> Result<CoatLayers, String> {
    let mut value = serde_json::to_value(base).map_err(|e| e.to_string())?;
    for (key, v) in changes {
        if !LAYER_FIELDS.contains(&key.as_str()) {
            return Err(format!("Unknown field '{key}' in coat3dStyle. Use {}.", LAYER_FIELDS.join(", ")));
        }
        value[key] = v.clone();
    }
    let mut layers: CoatLayers = serde_json::from_value(value).map_err(|e| format!("coat3dStyle: {e}"))?;
    layers.normalize().map_err(|e| format!("coat3dStyle: {e}"))?;
    Ok(layers)
}

/// Shows the custom skin `id`: `catBreed` names it and `coat3d` is "skin".
pub fn show_skin(s: &mut AppSettings, id: &str) {
    s.cat_breed = id.to_string();
    s.coat_3d = COAT_SKIN.to_string();
}

/// Index of the custom skin on screen: `coat3d` "skin" and `catBreed` a custom skin.
pub fn showing_custom(customs: &[CatSkinConfig], s: &AppSettings) -> Option<usize> {
    (s.coat_3d == COAT_SKIN).then(|| customs.iter().position(|c| c.id == s.cat_breed))?
}

/// `base` with the JSON fields of `patch` merged on (`id` and `builtin` ignored), not yet validated.
/// On a coat-based skin, drawn-skin colours are refused unless the patch also sends `coat3d: null`; on a drawn skin
/// with colours or layers over it, its own colours and pattern are refused unless the patch drops those. Another base
/// coat drops them too.
pub fn apply_patch(
    base: &CatSkinConfig,
    patch: &serde_json::Map<String, serde_json::Value>,
) -> Result<CatSkinConfig, String> {
    if let Some(coat) = &base.coat3d {
        let stays_coat = !patch.get("coat3d").is_some_and(|v| v.is_null());
        if let Some(key) = patch.keys().find(|k| k.contains("Color") && k.as_str() != "coat3dColors") {
            if stays_coat {
                return Err(format!(
                    "Skin '{}' is based on the 3D coat '{coat}', so '{key}' would not show. Change its colours with coat3dColors, or send coat3d: null to make it a drawn skin.",
                    base.id
                ));
            }
        }
    }
    let moves = patch.get("coat3d").is_some_and(|v| {
        let to = v.as_str().map(|raw| crate::config::known_coat_3d(raw).unwrap_or_else(|| raw.to_string()));
        to != base.coat3d
    });
    let stays = |key: &str, set: bool| set && !moves && !patch.get(key).is_some_and(|v| v.is_null());
    if base.coat3d.is_none() && (stays("coat3dColors", base.coat3d_colors.is_some()) || stays("coat3dStyle", base.coat3d_style.is_some())) {
        if let Some(key) = patch.keys().find(|k| k.as_str() == "pattern" || (k.contains("Color") && k.as_str() != "coat3dColors")) {
            return Err(format!(
                "Skin '{}' has colours and layers over its drawing (coat3dColors, coat3dStyle), so '{key}' might not show. Change those instead, or send coat3dColors: null and coat3dStyle: null with it to drop them.",
                base.id
            ));
        }
    }
    if let Some(style) = patch.get("coat3dStyle").and_then(|v| v.as_object()) {
        merge_layers(&CoatLayers::default(), style)?;
    }
    let mut value = serde_json::to_value(base).map_err(|e| e.to_string())?;
    let Some(obj) = value.as_object_mut() else {
        return Err("Internal serialization error".to_string());
    };
    if moves {
        obj.remove("coat3dColors");
        obj.remove("coat3dStyle");
    }
    for (k, v) in patch {
        if k == "id" || k == "builtin" {
            continue;
        }
        obj.insert(k.clone(), v.clone());
    }
    serde_json::from_value(value).map_err(|e| format!("Invalid cat field: {}", e))
}
