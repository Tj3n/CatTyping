//! The cat's skins and the 3D model's coats: the part of src/cat/catSkins.ts (skin config, resolveCustomSkin, the
//! built-in cats), src/cat3d/cat3dMap.ts (skinToCoat, mouseChipColors) and src/cat3d/modelCoats.ts (MODEL_COATS)
//! that the 3D adapter's applySettings reads. Only the skin fields those functions read are kept; the 2D-only ones
//! (face contour, whiskers, spots, ...) come with the 2D port.
use crate::looks::CustomCoat;
use serde_json::Value;

/// CatSkinConfig, the fields skinToCoat and mouseChipColors read. A colour is any CSS string; None and "" both mean
/// unset, as the JS's `||` treats them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkinConfig {
    pub id: String,
    pub builtin: bool,
    pub fur_color: Option<String>,
    /// "solid", "bicolor", "tuxedo", "tabby", "calico" or "siamese"; another id passes through, as in the JS.
    pub pattern: Option<String>,
    pub mask_color: Option<String>,
    pub belly_bib_color: Option<String>,
    pub stripe_color: Option<String>,
    pub calico_patch_color: Option<String>,
    pub ear_outer_color: Option<String>,
    pub ear_tip_color: Option<String>,
    pub ear_inner_color: Option<String>,
    pub tail_color: Option<String>,
    pub tail_tip_color: Option<String>,
    pub tail_stripes: bool,
    pub tail_bands: bool,
    pub eye_color_top: Option<String>,
    pub eye_color_bottom: Option<String>,
    pub right_eye_color_top: Option<String>,
    pub right_eye_color_bottom: Option<String>,
    pub pupil_color: Option<String>,
    pub squint_color: Option<String>,
    pub arm_color: Option<String>,
    pub paw_color: Option<String>,
    pub accent_color: Option<String>,
    pub accent_side_color: Option<String>,
}

impl SkinConfig {
    /// A skin from the settings' JSON (the JS field names). Other fields are ignored; a colour that is not a
    /// string counts as unset.
    pub fn from_json(v: &Value) -> SkinConfig {
        let s = |k: &str| v[k].as_str().filter(|x| !x.is_empty()).map(String::from);
        let b = |k: &str| v[k].as_bool().unwrap_or(false);
        SkinConfig {
            id: v["id"].as_str().unwrap_or_default().into(),
            builtin: b("builtin"),
            fur_color: s("furColor"),
            pattern: s("pattern"),
            mask_color: s("maskColor"),
            belly_bib_color: s("bellyBibColor"),
            stripe_color: s("stripeColor"),
            calico_patch_color: s("calicoPatchColor"),
            ear_outer_color: s("earOuterColor"),
            ear_tip_color: s("earTipColor"),
            ear_inner_color: s("earInnerColor"),
            tail_color: s("tailColor"),
            tail_tip_color: s("tailTipColor"),
            tail_stripes: b("tailStripes"),
            tail_bands: b("tailBands"),
            eye_color_top: s("eyeColorTop"),
            eye_color_bottom: s("eyeColorBottom"),
            right_eye_color_top: s("rightEyeColorTop"),
            right_eye_color_bottom: s("rightEyeColorBottom"),
            pupil_color: s("pupilColor"),
            squint_color: s("squintColor"),
            arm_color: s("armColor"),
            paw_color: s("pawColor"),
            accent_color: s("accentColor"),
            accent_side_color: s("accentSideColor"),
        }
    }
}

/// ResolvedSkin, the fields skinToCoat and mouseChipColors read. None is the JS's null.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedSkin {
    pub is_dark_base: bool,
    pub fur_color: String,
    pub pattern: String,
    pub mask_color: Option<String>,
    pub belly_bib_color: Option<String>,
    pub stripe_color: Option<String>,
    pub calico_patch_color: Option<String>,
    pub ear_outer_color: String,
    pub ear_inner_color: Option<String>,
    pub tail_color: String,
    pub tail_tip_color: String,
    pub tail_stripes: bool,
    pub tail_bands: bool,
    pub eye_color_top: String,
    pub eye_color_bottom: String,
    pub right_eye_color_top: String,
    pub right_eye_color_bottom: String,
    pub pupil_color: String,
    pub squint_color: String,
    pub arm_color: String,
    pub paw_color: String,
    pub accent_color: String,
    pub accent_side_color: String,
}

/// The first set colour: the JS's `a || b || ...`.
fn first(xs: &[&Option<String>]) -> Option<String> {
    xs.iter().find_map(|x| x.as_deref().filter(|s| !s.is_empty())).map(String::from)
}

fn or(xs: &[&Option<String>], fallback: &str) -> String {
    first(xs).unwrap_or_else(|| fallback.into())
}

fn some(s: &str) -> Option<String> {
    Some(s.into())
}

/// The hex digits of `#rgb` / `#rrggbb` (any case, surrounding space allowed), widened to six, lower case.
fn hex_digits(c: &str) -> Option<String> {
    let h = c.trim().strip_prefix('#')?;
    if !(h.len() == 3 || h.len() == 6) || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let h = h.to_ascii_lowercase();
    Some(if h.len() == 3 { h.chars().flat_map(|c| [c, c]).collect() } else { h })
}

/// parseHexLuminance: anything that is not hex counts as mid grey.
fn luminance(c: &str) -> f64 {
    let Some(h) = hex_digits(c) else { return 0.5 };
    let ch = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap() as f64 / 255.0;
    0.299 * ch(0) + 0.587 * ch(2) + 0.114 * ch(4)
}

/// isLightColor.
pub fn is_light_color(c: &str) -> bool {
    luminance(c) > 0.48
}

/// hex6: `#rgb` / `#rrggbb` becomes lower-case `#rrggbb`; anything else (rgba(), "", None) is None.
pub fn hex6(c: Option<&str>) -> Option<String> {
    hex_digits(c?).map(|h| format!("#{h}"))
}

/// resolveCustomSkin, for the fields ResolvedSkin keeps.
pub fn resolve_custom_skin(raw: &SkinConfig) -> ResolvedSkin {
    let fur = or(&[&raw.fur_color], "#f2a452");
    let dark = !is_light_color(&fur);
    let pattern = or(&[&raw.pattern], "solid");
    let is = |p: &str| pattern == p;
    ResolvedSkin {
        is_dark_base: dark,
        paw_color: or(&[&raw.paw_color], if is("tuxedo") { "#faf9f5" } else { &fur }),
        arm_color: or(&[&raw.arm_color], &fur),
        mask_color: first(&[&raw.mask_color, &(if is("siamese") { some("#4a382c") } else if is("bicolor") { some("#9e8e7f") } else { None })]),
        belly_bib_color: first(&[&raw.belly_bib_color, &is("tuxedo").then(|| "#faf9f5".into())]),
        stripe_color: first(&[&raw.stripe_color, &is("tabby").then(|| "#9e5318".into())]),
        calico_patch_color: first(&[&raw.calico_patch_color, &is("calico").then(|| "#3a3533".into())]),
        ear_outer_color: or(&[&raw.ear_outer_color, &raw.mask_color], &fur),
        ear_inner_color: first(&[&raw.ear_inner_color, &(!dark).then(|| "#efc4c8".into())]),
        tail_color: or(&[&raw.tail_color, &raw.ear_outer_color, &raw.mask_color], &fur),
        tail_tip_color: or(&[&raw.tail_tip_color, &raw.ear_tip_color, &raw.tail_color], &fur),
        tail_stripes: raw.tail_stripes || is("tabby"),
        tail_bands: raw.tail_bands,
        eye_color_top: or(&[&raw.eye_color_top], "#5a94d6"),
        eye_color_bottom: or(&[&raw.eye_color_bottom, &raw.eye_color_top], "#a3d2f2"),
        right_eye_color_top: or(&[&raw.right_eye_color_top, &raw.eye_color_top], "#5a94d6"),
        right_eye_color_bottom: or(
            &[&raw.right_eye_color_bottom, &raw.right_eye_color_top, &raw.eye_color_bottom, &raw.eye_color_top],
            "#a3d2f2",
        ),
        pupil_color: or(&[&raw.pupil_color], "#10141e"),
        squint_color: match first(&[&raw.squint_color]) {
            Some(c) => c,
            None if dark => or(&[&raw.eye_color_top], "#d4f044"),
            None => "#2c2928".into(),
        },
        accent_color: or(&[&raw.accent_color], "#d2f244"),
        accent_side_color: or(&[&raw.accent_side_color], "#8cb014"),
        fur_color: fur,
        pattern,
    }
}

/// DEFAULT_BUILTIN_CATS[id], else the first (black). The JS keeps only black and ragdoll there.
pub fn builtin_cat(id: &str) -> SkinConfig {
    if id == "ragdoll" {
        SkinConfig {
            id: "ragdoll".into(),
            builtin: true,
            fur_color: some("#fbf9f3"),
            eye_color_top: some("#2c5594"),
            accent_color: some("#7ac7ff"),
            accent_side_color: some("#4690d8"),
            ..SkinConfig::default()
        }
    } else {
        SkinConfig {
            id: "black".into(),
            builtin: true,
            fur_color: some("#141314"),
            eye_color_top: some("#d4f044"),
            accent_color: some("#d2f244"),
            accent_side_color: some("#8cb014"),
            ..SkinConfig::default()
        }
    }
}

/// RAGDOLL_SKIN: the built-in ragdoll breed as a full skin (the Rust built-in `ragdoll` entry in cats/builtin.rs); the 2D
/// engine draws it by hand, so builtin_cat holds only its eyes.
pub fn ragdoll_skin() -> SkinConfig {
    SkinConfig {
        id: "ragdoll".into(),
        builtin: true,
        pattern: some("bicolor"),
        fur_color: some("#fbf9f3"),
        mask_color: some("#9e8e7f"),
        ear_outer_color: some("#8b7c6e"),
        ear_inner_color: some("#dec4be"),
        tail_color: some("#726356"),
        eye_color_top: some("#2c5594"),
        eye_color_bottom: some("#a3d2f2"),
        squint_color: some("#212533"),
        pupil_color: some("#101624"),
        arm_color: some("#f9f6ef"),
        paw_color: some("#fcfaf4"),
        belly_bib_color: some("#fbf9f3"),
        accent_color: some("#7ac7ff"),
        accent_side_color: some("#4690d8"),
        ..SkinConfig::default()
    }
}

/// isBreed: black or ragdoll with no skin or a built-in one are breeds (the 2D engine's resolveAppearance rule).
pub fn is_breed(breed_id: &str, skin: Option<&SkinConfig>) -> bool {
    skin.is_none_or(|s| (breed_id == "black" || breed_id == "ragdoll") && s.builtin)
}

/// skinToCoat: the model's custom coat for a breed or skin, and the accent tweak that goes with it ("" when the
/// skin's accent is not hex). The JS also sends eyeColor "" (the model keeps an old one otherwise) and coat "custom".
pub fn skin_to_coat(breed_id: &str, skin: Option<&SkinConfig>) -> (CustomCoat, String) {
    let raw = match skin {
        Some(s) if !is_breed(breed_id, skin) => s.clone(),
        _ if breed_id == "ragdoll" => ragdoll_skin(),
        _ => builtin_cat("black"),
    };
    let r = resolve_custom_skin(&raw);
    let p = r.pattern.as_str();
    let h = |c: &str| hex6(Some(c));
    let ho = |c: &Option<String>| hex6(c.as_deref());
    let pointed = p == "siamese" || p == "bicolor";
    let belly = ho(&r.belly_bib_color);
    let bib = p == "tuxedo" || p == "bicolor" || (p != "siamese" && belly.is_some() && belly != h(&r.fur_color));
    let mut coat = CustomCoat {
        fur: h(&r.fur_color),
        pattern: Some(if p == "tabby" || p == "calico" { p } else { "solid" }.into()),
        white: h(if bib { r.belly_bib_color.as_deref().unwrap_or(&r.paw_color) } else { &r.paw_color }),
        stripe: ho(&r.stripe_color),
        spot_a: ho(&r.mask_color),
        spot_b: ho(&r.calico_patch_color),
        ear: h(&r.ear_outer_color),
        tail: h(&r.tail_color),
        inner: ho(&r.ear_inner_color),
        leg: h(&r.arm_color),
        paw: h(&r.paw_color),
        eye_left: h(&r.eye_color_top),
        eye_left_bottom: h(&r.eye_color_bottom),
        eye_right: h(&r.right_eye_color_top),
        eye_right_bottom: h(&r.right_eye_color_bottom),
        pupil_left: h(&r.pupil_color),
        pupil_right: h(&r.pupil_color),
        shut: h(&r.squint_color),
        ..CustomCoat::default()
    };
    if bib {
        coat.bib = Some(true);
        // 2D paints a white face only for tuxedo (wide) and bicolor (a narrow blaze inside the mask); other bibs
        // stay on the belly.
        if p != "tuxedo" {
            coat.blaze = Some(if p == "bicolor" { 0.4 } else { 0.0 });
        }
    }
    if pointed {
        coat.mask = ho(&r.mask_color);
    }
    // The 2D tail's bands or thin rings, in the 2D ring colour.
    if r.tail_bands || r.tail_stripes {
        coat.ring = h(r.stripe_color.as_deref().unwrap_or(&r.tail_tip_color));
    }
    if r.tail_bands {
        coat.ring_wide = Some(true);
    }
    (coat, h(&r.accent_color).unwrap_or_default())
}

/// The mouse chip colours (the background of each button's chip).
#[derive(Clone, Debug, PartialEq)]
pub struct ChipColors {
    pub left: String,
    pub right: String,
    pub middle: String,
}

/// mouseChipColors, a copy of KuroCatEngine.getMouseButtonColors. `accent` (a model coat's accent tweak; "" is
/// none) replaces the skin's left and middle colours.
pub fn mouse_chip_colors(breed_id: &str, skin: Option<&SkinConfig>, accent: &str) -> ChipColors {
    let custom = skin.filter(|_| !is_breed(breed_id, skin)).map(resolve_custom_skin);
    let ragdoll = custom.is_none() && breed_id == "ragdoll";
    let pick = |own: fn(&ResolvedSkin) -> &String, rag: &str, black: &str| -> String {
        if !accent.is_empty() {
            accent.into()
        } else if let Some(c) = &custom {
            own(c).clone()
        } else if ragdoll {
            rag.into()
        } else {
            black.into()
        }
    };
    let left = pick(|c| &c.accent_color, "#7ac7ff", "#d4f044");
    let middle = pick(|c| &c.accent_side_color, "#4690d8", "#92ba12");
    // A high-contrast complementary RMB colour, so left and right clicks are unmistakable on every skin.
    let right = if is_warm_accent(&left) { "#58c7ff" } else { "#ff7b3b" };
    ChipColors { left, right: right.into(), middle }
}

/// `/^#(f[a-f0-9][89a-c]|ff[789a-c]|e[89a-f][789a])/i`.
fn is_warm_accent(c: &str) -> bool {
    let b = c.as_bytes();
    if b.len() < 4 || b[0] != b'#' {
        return false;
    }
    let (x, y, z) = (b[1].to_ascii_lowercase(), b[2].to_ascii_lowercase(), b[3].to_ascii_lowercase());
    let hex = |c: u8| c.is_ascii_digit() || (b'a'..=b'f').contains(&c);
    (x == b'f' && hex(y) && matches!(z, b'8' | b'9' | b'a'..=b'c'))
        || (x == b'f' && y == b'f' && matches!(z, b'7'..=b'9' | b'a'..=b'c'))
        || (x == b'e' && matches!(y, b'8' | b'9' | b'a'..=b'f') && matches!(z, b'7'..=b'9' | b'a'))
}

/// MODEL_COATS: the 3D model's 16 built-in coats, in the model's order.
pub const MODEL_COATS: [&str; 16] = [
    "tuxedo", "black-green", "black-blue", "black-gold", "orange", "tabby", "calico", "white", "blue", "gray-white",
    "orange-white", "tortie", "cream", "silver", "siamese", "flame-point",
];

pub fn is_model_coat(id: &str) -> bool {
    MODEL_COATS.contains(&id)
}

/// Coat3dColors (K35, K71): the user's colours over a coat, each "#rrggbb"; None keeps the coat's own. `eye_color` is
/// both eyes, `arm_color` the lower arm.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Coat3dColors {
    pub arm_color: Option<String>,
    pub paw_color: Option<String>,
    pub eye_color: Option<String>,
    pub right_eye_color: Option<String>,
    pub ear_color: Option<String>,
    pub inner_ear_color: Option<String>,
    pub accent_color: Option<String>,
    pub body_color: Option<String>,
    pub marking_color: Option<String>,
    /// Tortie's and Calico's two colours; A is also the middle of a rosette.
    pub patch_a_color: Option<String>,
    pub patch_b_color: Option<String>,
    pub patches_color: Option<String>,
    pub points_color: Option<String>,
    pub upper_arm_color: Option<String>,
    pub tail_color: Option<String>,
    /// These win over `eye_color`; `right_eye_color` always did.
    pub left_eye_color: Option<String>,
}

impl Coat3dColors {
    /// From the settings' JSON; what is not a hex colour counts as unset.
    pub fn from_json(v: &Value) -> Coat3dColors {
        let s = |k: &str| hex6(v[k].as_str());
        Coat3dColors {
            arm_color: s("armColor"),
            paw_color: s("pawColor"),
            eye_color: s("eyeColor"),
            right_eye_color: s("rightEyeColor"),
            ear_color: s("earColor"),
            inner_ear_color: s("innerEarColor"),
            accent_color: s("accentColor"),
            body_color: s("bodyColor"),
            marking_color: s("markingColor"),
            patch_a_color: s("patchAColor"),
            patch_b_color: s("patchBColor"),
            patches_color: s("patchesColor"),
            points_color: s("pointsColor"),
            upper_arm_color: s("upperArmColor"),
            tail_color: s("tailColor"),
            left_eye_color: s("leftEyeColor"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_a_tabby_like_the_js() {
        // resolveCustomSkin({ id: 't', furColor: '#E9973F', pattern: 'tabby', tailBands: true }) in node.
        let raw = SkinConfig {
            id: "t".into(),
            fur_color: some("#E9973F"),
            pattern: some("tabby"),
            tail_bands: true,
            ..SkinConfig::default()
        };
        let r = resolve_custom_skin(&raw);
        assert!(!r.is_dark_base);
        assert_eq!(r.stripe_color.as_deref(), Some("#9e5318"));
        assert_eq!(r.ear_inner_color.as_deref(), Some("#efc4c8"));
        assert_eq!(r.squint_color, "#2c2928");
        assert_eq!(r.tail_tip_color, "#E9973F");
        let (coat, accent) = skin_to_coat("black", Some(&raw));
        assert_eq!(coat.fur.as_deref(), Some("#e9973f"));
        assert_eq!(coat.pattern.as_deref(), Some("tabby"));
        assert_eq!(coat.ring.as_deref(), Some("#9e5318"));
        assert_eq!(coat.ring_wide, Some(true));
        assert_eq!((coat.bib, coat.mask, coat.spot_a), (None, None, None));
        assert_eq!(accent, "#d2f244");
    }

    #[test]
    fn the_ragdoll_breed_is_a_bicolor_with_a_blaze() {
        // skinToCoat('ragdoll', null) in node.
        let (coat, accent) = skin_to_coat("ragdoll", None);
        assert_eq!(coat.pattern.as_deref(), Some("solid"));
        assert_eq!((coat.bib, coat.blaze), (Some(true), Some(0.4)));
        assert_eq!(coat.white.as_deref(), Some("#fbf9f3"));
        assert_eq!(coat.mask.as_deref(), Some("#9e8e7f"));
        assert_eq!(coat.inner.as_deref(), Some("#dec4be"));
        assert_eq!(coat.shut.as_deref(), Some("#212533"));
        assert_eq!(accent, "#7ac7ff");
        let chips = mouse_chip_colors("ragdoll", None, "");
        assert_eq!((chips.left.as_str(), chips.right.as_str(), chips.middle.as_str()), ("#7ac7ff", "#ff7b3b", "#4690d8"));
        assert_eq!(mouse_chip_colors("black", None, "#FF8800").right, "#58c7ff");
    }
}
