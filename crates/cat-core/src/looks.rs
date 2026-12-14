//! How the cat looks, as data the behaviour core sends and the scenes draw: the model's custom coat
//! (catModel3d.d.ts Cat3dCustomCoat), the colour tweaks over a coat, and the name tag and collar
//! (src/cat/catNameTag.ts CatNameTagConfig, NAME_TAG_STRAPS).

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

/// The colour tweaks over a coat (the model's `overrides`); "" gives the part back to the coat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorKey {
    Eye,
    EyeRight,
    Ear,
    InnerEar,
    Arm,
    Paw,
    Accent,
    Key,
    Mouse,
}

impl ColorKey {
    pub const ALL: [ColorKey; 9] =
        [ColorKey::Eye, ColorKey::Key, ColorKey::Mouse, ColorKey::Arm, ColorKey::Paw, ColorKey::EyeRight, ColorKey::Ear, ColorKey::InnerEar, ColorKey::Accent];

    /// The setOptions key.
    pub fn name(self) -> &'static str {
        match self {
            ColorKey::Eye => "eyeColor",
            ColorKey::EyeRight => "eyeColorRight",
            ColorKey::Ear => "earColor",
            ColorKey::InnerEar => "innerEarColor",
            ColorKey::Arm => "armColor",
            ColorKey::Paw => "pawColor",
            ColorKey::Accent => "accentColor",
            ColorKey::Key => "keyColor",
            ColorKey::Mouse => "mouseColor",
        }
    }

    pub fn from_name(n: &str) -> Option<ColorKey> {
        ColorKey::ALL.into_iter().find(|k| k.name() == n)
    }
}

/// CatNameTagConfig. The enum-like fields keep the JS's ids: material ("silver", "gold", "rose", "cobalt",
/// "obsidian", "cream", "crimson"), strap ("red", "blue", "caramel", "pink", "green", "black", "grey", "steelchain",
/// "chain"), size ("compact", "standard", "large"), font_style ("rounded", "pixel", "serif", "hand").
#[derive(Clone, Debug, PartialEq)]
pub struct NameTagConfig {
    pub enabled: bool,
    pub collar_enabled: Option<bool>,
    /// K62: the knitted scarf in the strap's colour instead of the collar (the JS sends the collar off with it).
    pub scarf: bool,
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

    /// The strap's (color, edgeColor) from NAME_TAG_STRAPS; an unknown strap is red, as setNameTag does.
    pub fn strap_colors(&self) -> (&'static str, &'static str) {
        match self.strap.as_str() {
            "blue" => ("#477cc0", "#2b548a"),
            "caramel" => ("#b56a35", "#7a421b"),
            "pink" => ("#e47c99", "#b5506d"),
            "green" => ("#458f5f", "#2a613d"),
            "black" => ("#242730", "#0f1116"),
            "grey" => ("#7d8592", "#535a66"),
            "steelchain" => ("#cfd8e4", "#7c8799"),
            "chain" => ("#e2b855", "#a87f24"),
            _ => ("#c9382e", "#8d1f18"),
        }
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
    pub fn band(&self) -> Option<(&'static str, &'static str)> {
        self.on.then(|| self.tag.strap_colors())
    }
}
