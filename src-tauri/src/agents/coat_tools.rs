//! What an agent can do to the 3D coat: the colours and layers of the Customize tab, as `update_settings` arguments
//! and as JSON schemas.
use crate::cats::CatSkinConfig;
use crate::config::{known_coat_3d, AppSettings, Coat3dColors, MODEL_COAT_IDS};
use cat_core::looks::CoatLayers;
use serde_json::{json, Map, Value};

#[cfg(feature = "plus")]
#[path = "../../../plus/app/coat_change.rs"]
mod coat_change;
#[cfg(not(feature = "plus"))]
#[path = "coat_change_stub.rs"]
mod coat_change;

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

/// One call's fields for one coat; None is the null that clears it.
type Fields<'a> = Option<&'a Map<String, Value>>;

fn unknown_coat(raw: &str) -> String {
    format!("Unknown 3D coat '{raw}'. Use one of: {}.", MODEL_COAT_IDS.join(", "))
}

/// `args[key]`, an object with exactly one coat, as that coat's id and its change.
fn one_coat<'a>(args: &'a Value, key: &str) -> Result<Option<(String, Fields<'a>)>, String> {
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
    coat_change::change_coat(customs, s, coat, id, colors.map(|c| c.1), style.map(|c| c.1))
}
