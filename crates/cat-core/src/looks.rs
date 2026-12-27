//! How the cat looks, as data the behaviour core sends and the scenes draw: the model's custom coat
//! (catModel3d.d.ts Cat3dCustomCoat), the colour tweaks over a coat, and the name tag and collar
//! (src/cat/catNameTag.ts CatNameTagConfig, NAME_TAG_STRAPS).

use serde::{Deserialize, Serialize};

/// Cat3dCustomCoat: every colour "#rrggbb"; None leaves the model's default.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomCoat {
    pub fur: Option<String>,
    /// "solid", "bicolor", "tabby", "tabbyWhite" or "calico".
    pub pattern: Option<String>,
    pub white: Option<String>,
    pub stripe: Option<String>,
    pub spot_a: Option<String>,
    pub spot_b: Option<String>,
    pub ear: Option<String>,
    pub tail: Option<String>,
    pub inner: Option<String>,
    pub eye_left: Option<String>,
    pub eye_right: Option<String>,
    pub eye_left_bottom: Option<String>,
    pub eye_right_bottom: Option<String>,
    pub pupil_left: Option<String>,
    pub pupil_right: Option<String>,
    pub bib: Option<bool>,
    pub mask: Option<String>,
    pub leg: Option<String>,
    pub shut: Option<String>,
    pub paw: Option<String>,
    pub blaze: Option<f64>,
    pub ring: Option<String>,
    pub ring_wide: Option<bool>,
}

/// coat3dStyle (K71): the layers the user put on a coat; None leaves the coat's own.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CoatLayers {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marking: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chest: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arm_marking: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marking_opacity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub patches_opacity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points_opacity: Option<f64>,
}

impl CoatLayers {
    pub const MARKINGS: [&str; 9] = ["none", "tabby", "mackerel", "classic", "spotted", "rosette", "ticked", "tortie", "calico"];
    pub const CHESTS: [&str; 6] = ["none", "locket", "light", "tuxedo", "cow", "van"];
    pub const FACES: [&str; 3] = ["none", "muzzle", "blaze"];

    /// Refuses a shape the painter does not know and holds the opacities within 0.05 to 1.
    pub fn normalize(&mut self) -> Result<(), String> {
        for (name, value, known) in [("marking", &self.marking, &Self::MARKINGS[..]), ("chest", &self.chest, &Self::CHESTS), ("face", &self.face, &Self::FACES)] {
            if let Some(v) = value.as_deref().filter(|v| !known.contains(v)) {
                return Err(format!("unknown {name} \"{v}\": use one of {}", known.join(", ")));
            }
        }
        for o in [&mut self.marking_opacity, &mut self.patches_opacity, &mut self.points_opacity] {
            *o = o.filter(|v| v.is_finite()).map(|v| v.clamp(0.05, 1.0));
        }
        Ok(())
    }

    /// From a file or event anyone may have edited: a field of the wrong kind or an unknown shape counts as unset.
    pub fn from_json(v: &serde_json::Value) -> CoatLayers {
        let shape = |k: &str, known: &[&str]| v[k].as_str().filter(|s| known.contains(s)).map(String::from);
        let mut layers = CoatLayers {
            marking: shape("marking", &Self::MARKINGS),
            chest: shape("chest", &Self::CHESTS),
            face: shape("face", &Self::FACES),
            points: v["points"].as_bool(),
            arm_marking: v["armMarking"].as_bool(),
            marking_opacity: v["markingOpacity"].as_f64(),
            patches_opacity: v["patchesOpacity"].as_f64(),
            points_opacity: v["pointsOpacity"].as_f64(),
        };
        // Only the opacities are left to fix.
        let _ = layers.normalize();
        layers
    }
}

/// The user's layers and colours over a base coat.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CoatStyle {
    pub layers: CoatLayers,
    pub colors: crate::skins::Coat3dColors,
}

/// The colour tweaks over a coat (the model's `overrides`); "" gives the part back to the coat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorKey {
    Accent,
    Key,
    Mouse,
}

/// K116: the cape's patterns, the plain cloth first.
pub const CAPE_PATTERNS: [&str; 10] = ["plain", "strawberry", "stars", "lemon", "daisy", "paws", "hearts", "orange", "watermelon", "mushroom"];

/// K116: the cuts of the cape's lower edge.
pub const CAPE_HEMS: [&str; 5] = ["round", "scallop", "fringe", "zigzag", "point"];

/// CatNameTagConfig. The enum-like fields keep the JS's ids: material ("silver", "gold", "rose", "cobalt",
/// "obsidian", "cream", "crimson"), strap ("red", "blue", "caramel", "pink", "green", "black", "grey", "steelchain",
/// "chain", or "#rrggbb"), size ("compact", "standard", "large"), font_style ("rounded", "pixel", "serif", "hand").
#[derive(Clone, Debug, PartialEq)]
pub struct NameTagConfig {
    pub enabled: bool,
    pub collar_enabled: Option<bool>,
    /// K62: the knitted scarf in the strap's colour instead of the collar (the JS sends the collar off with it).
    pub scarf: bool,
    /// K116: the short cape, worn the same way as the scarf.
    pub cape: bool,
    /// Its pattern: one of `CAPE_PATTERNS`; "plain" (the strap's colour) for any other.
    pub cape_pattern: String,
    /// How its lower edge is cut: one of `CAPE_HEMS`; "round" for any other.
    pub cape_hem: String,
    pub name: String,
    pub material: String,
    pub strap: String,
    pub with_bell: bool,
    pub size: String,
    pub font_style: String,
    pub show_paw_icon: bool,
}

impl Default for NameTagConfig {
    /// DEFAULT_CAT_NAME_TAG.
    fn default() -> NameTagConfig {
        NameTagConfig {
            enabled: false,
            collar_enabled: None,
            scarf: false,
            cape: false,
            cape_pattern: CAPE_PATTERNS[0].into(),
            cape_hem: CAPE_HEMS[0].into(),
            name: "Kuro".into(),
            material: "silver".into(),
            strap: "red".into(),
            with_bell: true,
            size: "standard".into(),
            font_style: "rounded".into(),
            show_paw_icon: false,
        }
    }
}

impl NameTagConfig {
    /// A CatNameTagConfig object (camelCase); a missing field takes DEFAULT_CAT_NAME_TAG's value.
    pub fn from_json(v: &serde_json::Value) -> NameTagConfig {
        let d = NameTagConfig::default();
        let s = |k: &str, d: String| v[k].as_str().map_or(d, String::from);
        let b = |k: &str, d: bool| v[k].as_bool().unwrap_or(d);
        NameTagConfig {
            enabled: b("enabled", d.enabled),
            collar_enabled: v["collarEnabled"].as_bool(),
            scarf: b("scarf", d.scarf),
            cape: b("cape", d.cape),
            cape_pattern: s("capePattern", d.cape_pattern),
            cape_hem: s("capeHem", d.cape_hem),
            name: s("name", d.name),
            material: s("material", d.material),
            strap: s("strap", d.strap),
            with_bell: b("withBell", d.with_bell),
            size: s("size", d.size),
            font_style: s("fontStyle", d.font_style),
            show_paw_icon: b("showPawIcon", d.show_paw_icon),
        }
    }

    /// isCollarActive: the collar shows when it is on, or (unset) when the tag is.
    pub fn collar_active(&self) -> bool {
        self.collar_enabled.unwrap_or(self.enabled)
    }

    /// The colour of what the cat wears round its neck, or None when it wears nothing.
    pub fn neck_color(&self) -> Option<String> {
        (self.collar_active() || self.scarf || self.cape).then(|| self.strap_colors().0)
    }

    /// The strap's (color, edgeColor) from NAME_TAG_STRAPS, or (K75) a hex colour with an edge as much darker as
    /// theirs; an unknown strap is red, as setNameTag does.
    pub fn strap_colors(&self) -> (String, String) {
        if let Some(color) = crate::skins::hex6(Some(&self.strap)) {
            let dark = |i: usize| (u8::from_str_radix(&color[i..i + 2], 16).unwrap_or(0) as f64 * 0.66).round() as u8;
            let edge = format!("#{:02x}{:02x}{:02x}", dark(1), dark(3), dark(5));
            return (color, edge);
        }
        let (color, edge) = match self.strap.as_str() {
            "blue" => ("#477cc0", "#2b548a"),
            "caramel" => ("#b56a35", "#7a421b"),
            "pink" => ("#e47c99", "#b5506d"),
            "green" => ("#458f5f", "#2a613d"),
            "black" => ("#242730", "#0f1116"),
            "grey" => ("#7d8592", "#535a66"),
            "steelchain" => ("#cfd8e4", "#7c8799"),
            "chain" => ("#e2b855", "#a87f24"),
            _ => ("#c9382e", "#8d1f18"),
        };
        (color.into(), edge.into())
    }
}

/// What setNameTag sends. The engine's tag takes every config (setConfig); while `on`, the model paints it on the
/// collar plane (collarPaint) and the strap round the neck on the body texture (collarBand: `band`).
#[derive(Clone, Debug, PartialEq)]
pub struct Collar {
    pub tag: NameTagConfig,
    pub on: bool,
}

impl Collar {
    /// collarBand: (color, edge), or None while off.
    pub fn band(&self) -> Option<(String, String)> {
        self.on.then(|| self.tag.strap_colors())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k75_a_strap_takes_a_hex_colour_and_darkens_its_edge() {
        let of = |strap: &str| NameTagConfig { strap: strap.into(), ..Default::default() }.strap_colors();
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(of("grey"), pair("#7d8592", "#535a66"));
        assert_eq!(of("#8fa08a"), pair("#8fa08a", "#5e6a5b"));
        assert_eq!(of("#FFF"), pair("#ffffff", "#a8a8a8"));
        assert_eq!(of("#000000"), pair("#000000", "#000000"));
        assert_eq!(of("nonsense"), of("red"));
    }
}
