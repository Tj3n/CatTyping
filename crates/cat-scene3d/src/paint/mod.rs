//! The JS model's canvas painters, ported line for line onto cat_canvas::Canvas2d, and the coat they paint.
pub mod coat;
pub mod glass;
pub mod labels;
pub mod spiral;

/// One coat as the JS model holds it: an entry of `coats` (catModel3d.js) or buildCustomCoat's result. Colours are
/// "#rrggbb"; None is the JS's undefined (the field is absent).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Coat {
    pub id: String,
    pub dark: bool,
    pub pale: bool,
    /// paintCoat's layers, space separated: "tabby", "calico", "points", "bicolor" (or "").
    pub pattern: String,
    pub fur: String,
    pub patch: String,
    pub line: String,
    pub eye: String,
    pub eye2: Option<String>,
    pub eye_bottom: Option<String>,
    pub eye2_bottom: Option<String>,
    pub pupil: Option<String>,
    pub pupil2: Option<String>,
    pub whisker: String,
    pub whisker_out: Option<String>,
    pub stripe: String,
    pub inner: String,
    /// K45: the forehead marks run up over the crown as long stripes (a flag in the JS, not a colour).
    pub brow: bool,
    pub ear: Option<String>,
    pub tail: Option<String>,
    pub mask: Option<String>,
    pub lid: Option<String>,
    pub leg: Option<String>,
    pub leg_top: Option<String>,
    pub leg_fade: Option<[f64; 2]>,
    /// The bicolor blaze's width, 0..1 (coat.blaze ?? 1).
    pub blaze: Option<f64>,
    pub shut: Option<String>,
    pub paw: Option<String>,
    pub patch_a: Option<String>,
    pub patch_b: Option<String>,
    pub ring: Option<String>,
    pub ring_wide: bool,
}
