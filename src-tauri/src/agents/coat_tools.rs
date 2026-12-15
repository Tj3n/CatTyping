//! What an agent can do to the 3D coat: the colours and layers of the Customize tab, as `update_settings` arguments
//! and as JSON schemas.
use crate::cats::{builtin_cats, merge_layers, save_custom, show_skin, showing_custom, CatSkinConfig};
use crate::config::{known_coat_3d, AppSettings, Coat3dColors, MODEL_COAT_IDS};
use cat_core::looks::CoatLayers;
use serde_json::{json, Map, Value};

/// The schema of a skin's `coat3dColors`.
pub(super) fn colors_schema() -> Value {
    let about = |key: &str| match key {
        "bodyColor" => "The fur.",
        "markingColor" => "The marking's stripes, spots or hairs.",
        "patchAColor" => "Tortie's and calico's first colour; the middle of a rosette.",
        "patchBColor" => "Tortie's and calico's second colour.",
        "patchesColor" => "The chest and face patches (white on most cats).",
        "pointsColor" => "The dark face, ears, lower legs and tail of coat3dStyle.points.",
        "armColor" => "The lower arms.",
        "upperArmColor" => "The upper arms; blends into armColor.",
        "eyeColor" => "Both eyes.",
        "leftEyeColor" | "rightEyeColor" => "One eye, as the viewer sees it; wins over eyeColor.",
        "earColor" => "The outer ears.",
        "accentColor" => "The accent keys, the toy mouse and the skin's highlight in the menu.",
        _ => "",
    };
    let props: Map<String, Value> = Coat3dColors::default().fields_mut().into_iter()
        .map(|(key, _)| (key.to_string(), json!({ "type": "string", "description": format!("{} '#rrggbb' (or '#rgb'); '' goes back to the coat's own colour.", about(key)).trim() })))
        .collect();
    json!({
        "type": ["object", "null"],
        "description": "Colours over the skin's coat; null removes all of them.",
        "properties": props,
        "additionalProperties": false
    })
}

/// The schema of a skin's `coat3dStyle`.
pub(super) fn style_schema() -> Value {
    let shape = |names: &[&str], about: &str| {
        let values: Vec<Value> = names.iter().map(|n| json!(n)).chain([Value::Null]).collect();
        json!({ "type": ["string", "null"], "enum": values, "description": about })
    };
    let switch = |about: &str| json!({ "type": ["boolean", "null"], "description": about });
    let opacity = |about: &str| json!({ "type": ["number", "null"], "minimum": 0.05, "maximum": 1.0, "description": about });
    json!({
        "type": ["object", "null"],
        "description": "Coat layers, which mix freely and work on every coat; a field left out or null is as the coat has it, null for the whole object removes all of them. Their colours are in coat3dColors.",
        "properties": {
            "marking": shape(&CoatLayers::MARKINGS, "The pattern: mackerel = thin stripes, classic = swirls, ticked = fine hairs, tortie and calico = blotches in patchAColor and patchBColor; the rest use markingColor."),
            "chest": shape(&CoatLayers::CHESTS, "Where patchesColor lies: locket = a small spot, light = a soft chest, tuxedo = bib and paws, cow = belly, arms, paws and tail tip, van = all but the head's top and the tail."),
            "face": shape(&CoatLayers::FACES, "patchesColor on the face: muzzle = a round patch round the mouth, blaze = a stripe up between the eyes."),
            "points": switch("Dark face, ears, lower legs and tail, as on a siamese, in pointsColor."),
            "armMarking": switch("The marking on the arms too (on by default, except for tabby and calico)."),
            "markingOpacity": opacity("1 is solid; 0.9 blends the marking into the fur."),
            "patchesOpacity": opacity("1 is solid; 0.8 to 0.96 looks natural."),
            "pointsOpacity": opacity("1 is solid.")
        },
        "additionalProperties": false
    })
}

/// `schema` once for each model coat, for `update_settings`.
pub(super) fn by_coat(schema: &Value) -> Map<String, Value> {
    MODEL_COAT_IDS.iter().map(|id| (id.to_string(), schema.clone())).collect()
}

/// One call's change to one coat: None leaves it, `Some(None)` is the null that clears it.
type Change<'a> = Option<Option<&'a Map<String, Value>>>;

fn unknown_coat(raw: &str) -> String {
    format!("Unknown 3D coat '{raw}'. Use one of: {}.", MODEL_COAT_IDS.join(", "))
}

/// `args[key]`, an object with exactly one coat, as that coat's id and its change.
fn one_coat<'a>(args: &'a Value, key: &str) -> Result<Option<(String, Option<&'a Map<String, Value>>)>, String> {
    let Some(value) = args.get(key) else { return Ok(None) };
    let by_coat = value.as_object().ok_or_else(|| format!("{key} must be an object keyed by coat id."))?;
    let mut entries = by_coat.iter();
    let (Some((coat, change)), None) = (entries.next(), entries.next()) else {
        return Err(format!("{key} takes exactly one coat per call."));
    };
    let id = coat.trim().to_ascii_lowercase();
    if !MODEL_COAT_IDS.contains(&id.as_str()) {
        return Err(unknown_coat(coat));
    }
    match change {
        Value::Object(fields) => Ok(Some((id, Some(fields)))),
        Value::Null => Ok(Some((id, None))),
        _ => Err(format!("{key}.{coat} must be an object or null.")),
    }
}

/// Applies `coat3d`, `coat3dColors` and `coat3dStyle` from an `update_settings` call. Built-in coats stay read-only:
/// the last two (one coat per call) save over the custom skin showing, or create a custom skin based on that coat and
/// show it. The whole call is checked first, so on `Err` nothing changed. Returns true when `customs` changed.
pub(super) fn apply_3d_settings(customs: &mut Vec<CatSkinConfig>, s: &mut AppSettings, args: &Value) -> Result<bool, String> {
    let coat = match args.get("coat3d") {
        None => None,
        Some(Value::String(raw)) => Some(known_coat_3d(raw).ok_or_else(|| unknown_coat(raw))?),
        Some(v) => return Err(format!("Invalid coat3d {v}. Expected a coat id.")),
    };
    let (colors, style) = (one_coat(args, "coat3dColors")?, one_coat(args, "coat3dStyle")?);
    if let (Some((a, _)), Some((b, _))) = (&colors, &style) {
        if a != b {
            return Err(format!("coat3dColors names '{a}' and coat3dStyle '{b}'; one call changes one coat."));
        }
    }
    let Some(id) = colors.as_ref().or(style.as_ref()).map(|(id, _)| id.clone()) else {
        if let Some(c) = coat {
            s.coat_3d = c;
        }
        return Ok(false);
    };
    change_coat(customs, s, coat, id, colors.map(|c| c.1), style.map(|c| c.1))
}

/// The change for `coat_id`; `coat` is the call's `coat3d`, used only when the change does not decide what shows (a
/// null that clears nothing).
fn change_coat(customs: &mut Vec<CatSkinConfig>, s: &mut AppSettings, coat: Option<String>, coat_id: String, colors: Change, style: Change) -> Result<bool, String> {
    let showing = showing_custom(customs, s);
    let same_coat = showing.filter(|&i| customs[i].coat3d.as_deref() == Some(coat_id.as_str()));
    let only_clears = !matches!(colors, Some(Some(_))) && !matches!(style, Some(Some(_)));
    if only_clears && same_coat.is_none() {
        if let Some(c) = coat {
            s.coat_3d = c;
        }
        return Ok(false);
    }
    let mut cat = match showing {
        Some(i) => customs[i].clone(),
        None => {
            let mut black = builtin_cats().remove(0);
            (black.id, black.name, black.emoji) = (String::new(), String::new(), None);
            black
        }
    };
    // Another coat starts clean, and clearing the colours gives the plain coat back.
    if same_coat.is_none() || matches!(colors, Some(None)) {
        (cat.coat3d_colors, cat.coat3d_style) = (None, None);
    }
    if matches!(style, Some(None)) {
        cat.coat3d_style = None;
    }
    if let Some(Some(fields)) = colors {
        let mut merged = cat.coat3d_colors.take().unwrap_or_default();
        for (name, value) in fields {
            let text = value.as_str().ok_or_else(|| format!("coat3dColors.{coat_id}.{name} must be a string."))?;
            merged.set(name, text).map_err(|e| format!("coat3dColors.{coat_id}: {e}"))?;
        }
        cat.coat3d_colors = Some(merged);
    }
    if let Some(Some(fields)) = style {
        cat.coat3d_style = Some(merge_layers(&cat.coat3d_style.take().unwrap_or_default(), fields)?);
    }
    cat.coat3d = Some(coat_id);
    let existing = showing.map(|i| customs[i].id.clone());
    let saved = save_custom(customs, cat, existing.as_deref())?;
    show_skin(s, &saved.id);
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cats::builtin_cats;
    use serde_json::json;

    /// The skin "mine" on the orange coat with a chest and a tail colour, showing.
    fn cow_skin() -> (Vec<CatSkinConfig>, AppSettings) {
        let mut cat = builtin_cats().remove(0);
        (cat.id, cat.name, cat.builtin) = ("mine".into(), "Mine".into(), false);
        cat.coat3d = Some("orange".into());
        cat.coat3d_colors = Some(Coat3dColors { tail_color: "#111111".into(), ..Default::default() });
        cat.coat3d_style = Some(CoatLayers { chest: Some("cow".into()), ..Default::default() });
        (vec![cat], AppSettings { coat_3d: crate::config::COAT_SKIN.into(), cat_breed: "mine".into(), ..Default::default() })
    }

    #[test]
    fn update_settings_sets_layers() {
        let (mut customs, mut s) = (Vec::new(), AppSettings { coat_3d: "orange".into(), ..Default::default() });
        let args = json!({ "coat3dStyle": { "orange": { "marking": "mackerel", "chest": "cow" } }, "coat3dColors": { "orange": { "bodyColor": "#8FA08A" } } });
        assert!(apply_3d_settings(&mut customs, &mut s, &args).unwrap());
        assert_eq!((customs.len(), s.coat_3d.as_str(), &s.cat_breed), (1, "skin", &customs[0].id));
        assert_eq!(customs[0].coat3d_colors.as_ref().unwrap().body_color, "#8fa08a");
        // Another call merges onto it.
        apply_3d_settings(&mut customs, &mut s, &json!({ "coat3dStyle": { "orange": { "chest": null, "points": true } } })).unwrap();
        let style = customs[0].coat3d_style.clone().unwrap();
        assert_eq!((customs.len(), style.marking.as_deref(), style.chest, style.points), (1, Some("mackerel"), None, Some(true)));
        assert!(customs[0].coat3d_colors.is_some());
    }

    #[test]
    fn null_clears_colours_and_style() {
        let (mut customs, mut s) = cow_skin();
        assert!(apply_3d_settings(&mut customs, &mut s, &json!({ "coat3dStyle": { "orange": null } })).unwrap());
        assert!(customs[0].coat3d_style.is_none() && customs[0].coat3d_colors.is_some(), "only the layers");
        let (mut customs, mut s) = cow_skin();
        assert!(apply_3d_settings(&mut customs, &mut s, &json!({ "coat3dColors": { "orange": null } })).unwrap());
        assert_eq!((&customs[0].coat3d_style, &customs[0].coat3d_colors), (&None, &None), "the plain coat again");
        let (mut customs, mut s) = cow_skin();
        let args = json!({ "coat3dColors": { "orange": null }, "coat3dStyle": { "orange": { "face": "blaze" } } });
        assert!(apply_3d_settings(&mut customs, &mut s, &args).unwrap());
        assert_eq!(customs[0].coat3d_style, Some(CoatLayers { face: Some("blaze".into()), ..Default::default() }));
    }

    #[test]
    fn moving_coats_by_colour_drops_style() {
        let (mut customs, mut s) = cow_skin();
        apply_3d_settings(&mut customs, &mut s, &json!({ "coat3dColors": { "tabby": { "eyeColor": "#222222" } } })).unwrap();
        assert_eq!((customs.len(), customs[0].coat3d.as_deref(), &customs[0].coat3d_style), (1, Some("tabby"), &None));
        assert_eq!(customs[0].coat3d_colors, Some(Coat3dColors { eye_color: "#222222".into(), ..Default::default() }));
    }

    #[test]
    fn a_bad_layer_changes_nothing() {
        for bad in [
            json!({ "coat3dStyle": { "orange": { "marking": "zebra" } } }),
            json!({ "coat3dStyle": { "orange": { "stripes": true } } }),
            json!({ "coat3dStyle": { "dragon": { "chest": "cow" } } }),
            json!({ "coat3dStyle": { "orange": { "chest": "van" }, "tabby": { "chest": "van" } } }),
            json!({ "coat3dStyle": { "orange": "cow" } }),
            json!({ "coat3dStyle": [] }),
            json!({ "coat3dStyle": { "orange": { "chest": "van" } }, "coat3dColors": { "tabby": { "eyeColor": "#222222" } } }),
            json!({ "coat3dStyle": { "orange": { "points": 1 } }, "coat3dColors": { "orange": { "eyeColor": "#222222" } } }),
        ] {
            let (mut customs, mut s) = cow_skin();
            let before = (serde_json::to_value(&customs).unwrap(), s.clone());
            assert!(apply_3d_settings(&mut customs, &mut s, &bad).is_err(), "{bad}");
            assert_eq!((serde_json::to_value(&customs).unwrap(), s), before, "{bad}");
        }
    }
}
