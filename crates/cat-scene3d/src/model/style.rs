//! K71: the user's layers and colours over a base coat (plus/docs/superpowers/specs/2026-12-15-customize-tab-design.html,
//! section 2). A layer nobody touched keeps the base's own colours exactly.
use super::coats::{build_custom_coat, channels, find_coat_index, hex_luminance, preset_coats, set_outline};
use crate::paint::Coat;
use cat_core::looks::{CoatLayers, CoatStyle};
use cat_core::skins::{is_model_coat, skin_to_coat, SkinConfig};

const NONE: &str = "none";
/// The markings an arm shows unless the user turns them off; Tabby and Calico had none on the arms before K71.
const NEW_MARKINGS: [&str; 6] = ["mackerel", "classic", "spotted", "rosette", "ticked", "tortie"];
const TAIL_MARKINGS: [&str; 6] = ["mackerel", "classic", "spotted", "rosette", "tortie", "calico"];
const BROW_MARKINGS: [&str; 6] = ["tabby", "mackerel", "classic", "spotted", "rosette", "ticked"];
const ARM_FADE: Option<[f64; 2]> = Some([0.38, 0.62]);

/// The coat `coat3d` names, or the one the skin (or 2D breed) draws when it is none of the model's own.
pub fn base_coat(coat3d: &str, breed_id: &str, skin: Option<&SkinConfig>) -> Coat {
    if is_model_coat(coat3d) {
        let mut coats = preset_coats();
        return coats.swap_remove(find_coat_index(&coats, coat3d));
    }
    build_custom_coat(&skin_to_coat(breed_id, skin).0)
}

/// `a` moved `t` of the way to `b`.
fn mix(a: &str, b: &str, t: f64) -> String {
    let (a, b) = (channels(a), channels(b));
    let byte = |i: usize| ((a[i] + (b[i] - a[i]) * t) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(0), byte(1), byte(2))
}

fn darker(c: &str, brightness: f64) -> String {
    mix(c, "#000000", 1.0 - brightness)
}

/// A mark that shows on `fur`: darker, or lighter when the fur is dark already.
fn contrast(fur: &str, brightness: f64) -> String {
    if hex_luminance(fur) < 0.08 { mix(fur, "#ffffff", 0.25) } else { darker(fur, brightness) }
}

fn has(c: &Coat, word: &str) -> bool {
    c.pattern.split(' ').any(|w| w == word)
}

fn set_words(c: &mut Coat, drop: &[&str], add: &[&str]) {
    let kept = c.pattern.split(' ').filter(|w| !w.is_empty() && !drop.contains(w));
    c.pattern = kept.chain(add.iter().copied().filter(|w| *w != NONE)).collect::<Vec<_>>().join(" ");
}

/// The layers on show, with the base's where the style has none.
struct Layers {
    marking: String,
    chest: String,
    face: String,
    points: bool,
    arm_marking: bool,
    /// The base's bib and blaze, as it paints them itself: the user picked no other shape.
    old_bicolor: bool,
}

fn layers(base: &Coat, s: &CoatLayers) -> Layers {
    let find = |words: &[&str]| words.iter().find(|w| has(base, w)).map_or(NONE, |w| *w).to_string();
    let bicolor = has(base, "bicolor");
    let marking = s.marking.clone().unwrap_or_else(|| find(&CoatLayers::MARKINGS));
    Layers {
        chest: s.chest.clone().unwrap_or_else(|| if bicolor { "cow".into() } else { NONE.into() }),
        face: s.face.clone().unwrap_or_else(|| if bicolor && base.blaze != Some(0.0) { "blaze".into() } else { NONE.into() }),
        points: s.points.unwrap_or_else(|| has(base, "points")),
        arm_marking: s.arm_marking.unwrap_or_else(|| s.marking.is_some() && NEW_MARKINGS.contains(&marking.as_str())),
        old_bicolor: bicolor && s.chest.is_none() && s.face.is_none(),
        marking,
    }
}

/// `style` without what `base` has already, so picking a built-in coat's own shape or colour changes nothing.
fn changes(base: &Coat, style: &CoatStyle) -> CoatStyle {
    let own = layers(base, &CoatLayers::default());
    let mut s = style.clone();
    let (l, k) = (&mut s.layers, &mut s.colors);
    // Blue's faint marks and a drawn tail's rings belong to no marking, so there None does take something off.
    let loose_marks = own.marking == NONE && (base.ring.is_some() || faint_marks(base));
    if l.marking.as_ref() == Some(&own.marking) && !loose_marks {
        l.marking = None;
    }
    if l.marking.is_none() && l.arm_marking == Some(false) {
        l.arm_marking = None;
    }
    // A bib and its blaze are one drawing: both stay the base's, or both take the new shapes.
    if l.chest.as_ref().is_none_or(|c| *c == own.chest) && l.face.as_ref().is_none_or(|f| *f == own.face) {
        (l.chest, l.face) = (None, None);
    }
    if l.points == Some(own.points) {
        l.points = None;
    }
    for o in [&mut l.marking_opacity, &mut l.patches_opacity, &mut l.points_opacity] {
        *o = o.filter(|o| *o < 1.0);
    }
    let forget = |color: &mut Option<String>, of_base: Option<&String>| {
        if color.as_ref() == of_base {
            *color = None;
        }
    };
    forget(&mut k.body_color, Some(&base.fur));
    forget(&mut k.marking_color, Some(&base.stripe).filter(|s| **s != base.fur));
    forget(&mut k.patches_color, has(base, "bicolor").then_some(&base.patch));
    forget(&mut k.points_color, base.mask.as_ref());
    if l.marking.is_none() {
        forget(&mut k.patch_a_color, base.patch_a.as_ref());
        forget(&mut k.patch_b_color, base.patch_b.as_ref());
    }
    s
}

/// Forehead marks in a colour of their own on a coat without a marking (Blue).
fn faint_marks(base: &Coat) -> bool {
    !CoatLayers::MARKINGS.iter().any(|m| has(base, m)) && base.stripe != base.fur && base.mask.as_ref() != Some(&base.stripe)
}

/// `base` with the user's layers and colours; an empty style gives it back unchanged.
pub fn styled_coat(base: &Coat, style: &CoatStyle) -> Coat {
    let mut c = base.clone();
    let style = &changes(base, style);
    let on = layers(base, &style.layers);
    if let Some(body) = &style.colors.body_color {
        recolor_body(&mut c, base, body);
    }
    let (l, k) = (&style.layers, &style.colors);
    let marking = l.marking.is_some() || l.marking_opacity.is_some() || l.arm_marking.is_some() || k.marking_color.is_some() || k.patch_a_color.is_some() || k.patch_b_color.is_some();
    let patches = l.chest.is_some() || l.face.is_some() || l.patches_opacity.is_some() || k.patches_color.is_some();
    let points = l.points.is_some() || l.points_opacity.is_some() || k.points_color.is_some();
    // First every touched layer gives back what the base coloured for it, then each colours its own parts.
    if patches {
        drop_patches(&mut c, base, &on);
    }
    if points {
        drop_points(&mut c, base, &on);
    }
    if marking && on.marking != NONE {
        add_marking(&mut c, base, style, &on);
    } else if l.marking.is_some() {
        drop_marking(&mut c, base);
        c.stripe = c.fur.clone();
        c.forehead_hidden = [true; 3];
    }
    if patches {
        add_patches(&mut c, base, style, &on);
    }
    if points && on.points {
        add_points(&mut c, base, style);
    }
    own_parts(&mut c, style);
    c
}

/// The new body colour, also on every part that only repeated the old one.
fn recolor_body(c: &mut Coat, base: &Coat, body: &str) {
    let old = base.fur.as_str();
    c.fur = body.to_string();
    for part in [&mut c.ear, &mut c.tail, &mut c.leg, &mut c.leg_top, &mut c.lid, &mut c.paw].into_iter().flatten() {
        if part == old {
            *part = body.to_string();
        }
    }
    for part in [&mut c.inner, &mut c.stripe, &mut c.patch] {
        if part == old {
            *part = body.to_string();
        }
    }
    if faint_marks(base) {
        c.stripe = darker(body, 0.8);
    }
    set_outline(c);
}

/// Takes off the base's marking, calico's dark tail and any tail rings.
fn drop_marking(c: &mut Coat, base: &Coat) {
    set_words(c, &CoatLayers::MARKINGS, &[]);
    c.ring = None;
    if calico_tail(base) {
        c.tail = None;
    }
}

fn calico_tail(base: &Coat) -> bool {
    has(base, "calico") && base.tail.is_some() && base.tail == base.patch_b
}

/// Takes off a bib's white arms and paws; white paws on a coat without a bib stay.
fn drop_patches(c: &mut Coat, base: &Coat, on: &Layers) {
    let bib = has(base, "bicolor");
    let white = |part: &Option<String>| bib && part.as_ref() == Some(&base.patch);
    if white(&base.leg) {
        c.leg = None;
    }
    if white(&base.leg_top) {
        c.leg_top = None;
    }
    if base.paw.is_none() || white(&base.paw) {
        c.paw = Some(if bib { c.fur.clone() } else { c.patch.clone() });
    }
    if !on.old_bicolor {
        set_words(c, &["bicolor"], &[]);
    }
}

/// Takes off a pointed coat's ears, tail, lower arms, paws, eyelids and mask.
fn drop_points(c: &mut Coat, base: &Coat, on: &Layers) {
    if base.mask.is_none() {
        return;
    }
    let bib = has(base, "bicolor");
    if !(bib && base.leg.as_ref() == Some(&base.patch)) {
        c.leg = None;
    }
    if !(bib && base.paw.as_ref().unwrap_or(&base.patch) == &base.patch) {
        c.paw = Some(c.fur.clone());
    }
    (c.ear, c.tail, c.lid, c.mask) = (None, None, None, None);
    set_words(c, &["points"], &[]);
    // A drawn coat hides its forehead marks in the mask.
    if !on.points && base.mask.as_ref() == Some(&base.stripe) {
        c.stripe = c.fur.clone();
    }
}

fn add_marking(c: &mut Coat, base: &Coat, style: &CoatStyle, on: &Layers) {
    let (k, m) = (&style.colors, on.marking.as_str());
    let opacity = style.layers.marking_opacity;
    let alpha = opacity.unwrap_or(1.0);
    c.marking_opacity = opacity;
    let picked = style.layers.marking.is_some();
    if picked {
        drop_marking(c, base);
        set_words(c, &[], &[m]);
    }
    if on.arm_marking {
        set_words(c, &[], &["armmarks"]);
    }
    if picked && TAIL_MARKINGS.contains(&m) && !on.points {
        set_words(c, &[], &["tailmarks"]);
    }
    if m == "calico" || m == "tortie" {
        c.patch_a = Some(k.patch_a_color.clone().or_else(|| base.patch_a.clone()).unwrap_or_else(|| "#c07a45".into()));
        c.patch_b = Some(k.patch_b_color.clone().or_else(|| base.patch_b.clone()).unwrap_or_else(|| "#3a302b".into()));
        if !picked && calico_tail(base) && !on.points {
            c.tail = c.patch_b.as_ref().map(|b| mix(&c.fur, b, alpha));
        }
        if picked {
            c.forehead_hidden = [true; 3];
        }
        return;
    }
    if m == "rosette" {
        c.patch_a = Some(k.patch_a_color.clone().unwrap_or_else(|| darker(&c.fur, 0.85)));
    }
    let ring_is_stripe = base.ring.as_ref() == Some(&base.stripe);
    c.stripe = match &k.marking_color {
        Some(color) => color.clone(),
        None if base.stripe == base.fur || c.stripe == c.fur => contrast(&c.fur, 0.55),
        None => c.stripe.clone(),
    };
    if ring_is_stripe && c.ring.is_some() {
        c.ring = Some(c.stripe.clone());
    }
    if BROW_MARKINGS.contains(&m) && alpha < 1.0 {
        c.forehead = Some(mix(&c.fur, &c.stripe, alpha));
    }
}

fn add_patches(c: &mut Coat, base: &Coat, style: &CoatStyle, on: &Layers) {
    let (chest, face) = (on.chest.as_str(), on.face.as_str());
    if chest == NONE && face == NONE {
        return;
    }
    let opacity = style.layers.patches_opacity;
    c.patches_opacity = opacity;
    c.patch = style.colors.patches_color.clone().unwrap_or_else(|| {
        if has(base, "bicolor") {
            base.patch.clone()
        } else if chest == "light" || (chest == NONE && face == "muzzle") {
            mix(&c.fur, "#fff0d8", 0.45)
        } else {
            "#f4eee2".into()
        }
    });
    let patch = c.patch.clone();
    let cover = |under: &str| mix(under, &patch, opacity.unwrap_or(1.0));
    if on.old_bicolor {
        // The base's own bib and blaze, with the arms and paws it coloured like them.
        if base.leg.as_ref() == Some(&base.patch) {
            c.leg = Some(cover(&c.fur));
        }
        if base.leg_top.as_ref() == Some(&base.patch) {
            c.leg_top = Some(cover(&c.fur));
        }
        if base.paw.as_ref().is_none_or(|p| *p == base.patch) {
            c.paw = Some(cover(&c.fur));
        }
        return;
    }
    set_words(c, &[], &[chest, face]);
    if ["cow", "van", "light", "tuxedo"].contains(&chest) {
        c.paw = c.paw.as_deref().map(cover);
    }
    if chest == "cow" || chest == "van" {
        if style.colors.arm_color.is_none() && style.colors.upper_arm_color.is_none() {
            set_words(c, &[], &["armpatch"]);
        }
        if style.colors.tail_color.is_none() && !on.points {
            set_words(c, &[], &["tailtip"]);
        }
    }
    if chest == "van" {
        c.forehead_hidden = [true; 3];
    } else if face == "blaze" {
        c.forehead_hidden[1] = true;
    }
}

fn add_points(c: &mut Coat, base: &Coat, style: &CoatStyle) {
    let opacity = style.layers.points_opacity;
    c.points_opacity = opacity;
    let color = style.colors.points_color.clone().or_else(|| base.mask.clone()).unwrap_or_else(|| contrast(&c.fur, 0.35));
    let fur = c.fur.clone();
    let over = |part: &Option<String>| Some(mix(part.as_ref().unwrap_or(&fur), &color, opacity.unwrap_or(1.0)));
    // A paw without a colour of its own takes the patches' one.
    let paw = Some(c.paw.clone().unwrap_or_else(|| c.patch.clone()));
    (c.ear, c.leg, c.tail, c.lid, c.paw) = (over(&c.ear), over(&c.leg), over(&c.tail), over(&c.lid), over(&paw));
    if base.mask.as_ref() == Some(&base.stripe) && c.forehead.is_none() {
        c.stripe = color.clone();
    }
    c.leg_fade = ARM_FADE;
    c.ring = None;
    c.mask = Some(color);
    set_words(c, &["points"], &["points"]);
}

/// The colours the user gave single parts, over every layer's.
fn own_parts(c: &mut Coat, style: &CoatStyle) {
    let k = &style.colors;
    let left = k.left_eye_color.as_ref().or(k.eye_color.as_ref());
    let right = k.right_eye_color.as_ref().or(k.eye_color.as_ref());
    if let Some(left) = left {
        // The right eye falls back to the left one's colours: hold it at what it shows.
        let eye2 = c.eye2.clone().unwrap_or_else(|| c.eye.clone());
        c.eye2_bottom = c.eye2_bottom.take().or_else(|| c.eye_bottom.clone()).or_else(|| Some(eye2.clone()));
        c.shut2 = c.shut2.take().or_else(|| c.shut.clone()).or_else(|| Some(eye2.clone()));
        c.eye2 = Some(eye2);
        (c.eye, c.eye_bottom, c.shut) = (left.clone(), Some(left.clone()), Some(left.clone()));
    }
    if let Some(right) = right {
        (c.eye2, c.eye2_bottom, c.shut2) = (Some(right.clone()), Some(right.clone()), Some(right.clone()));
    }
    for (part, own) in [(&mut c.ear, &k.ear_color), (&mut c.paw, &k.paw_color), (&mut c.tail, &k.tail_color), (&mut c.leg, &k.arm_color), (&mut c.leg_top, &k.upper_arm_color)] {
        if own.is_some() {
            part.clone_from(own);
        }
    }
    if let Some(inner) = &k.inner_ear_color {
        c.inner.clone_from(inner);
    }
    if k.arm_color.is_some() || k.upper_arm_color.is_some() {
        c.leg_fade = ARM_FADE;
    }
}

/// What the tab shows: every layer, and the colour on every part by its JSON key. The accent is not the coat's, and
/// `eyeColor` (both eyes) shows as the two single ones.
pub fn look_in_effect(base: &Coat, style: &CoatStyle) -> (CoatLayers, Vec<(&'static str, String)>) {
    let on = layers(base, &changes(base, style).layers);
    let c = styled_coat(base, style);
    let opacity = |o: Option<f64>| Some(o.unwrap_or(1.0));
    let l = &style.layers;
    let shown = CoatLayers {
        marking: Some(on.marking),
        chest: Some(on.chest),
        face: Some(on.face),
        points: Some(on.points),
        arm_marking: Some(on.arm_marking),
        marking_opacity: opacity(l.marking_opacity),
        patches_opacity: opacity(l.patches_opacity),
        points_opacity: opacity(l.points_opacity),
    };
    let or = |part: &Option<String>, fallback: &str| part.clone().unwrap_or_else(|| fallback.to_string());
    let cover = |arm: String| if has(&c, "armpatch") { mix(&arm, &c.patch, c.patches_opacity.unwrap_or(1.0)) } else { arm };
    let low = or(&c.leg, &c.fur);
    let eye2 = or(&c.eye2, &c.eye);
    let colors = vec![
        ("bodyColor", c.fur.clone()),
        ("markingColor", c.stripe.clone()),
        ("patchAColor", or(&c.patch_a, "#c07a45")),
        ("patchBColor", or(&c.patch_b, "#3a302b")),
        ("patchesColor", c.patch.clone()),
        ("pointsColor", or(&c.mask, &contrast(&c.fur, 0.35))),
        ("earColor", or(&c.ear, &c.fur)),
        ("innerEarColor", c.inner.clone()),
        ("leftEyeColor", c.eye.clone()),
        ("rightEyeColor", eye2),
        ("upperArmColor", cover(or(&c.leg_top, &c.fur))),
        ("armColor", if has(&c, "points") { low } else { cover(low) }),
        ("pawColor", or(&c.paw, &c.patch)),
        ("tailColor", or(&c.tail, &c.fur)),
    ];
    (shown, colors)
}
