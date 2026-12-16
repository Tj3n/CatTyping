//! K89: a look as a code of a few letters and digits, to share it. The code is one large number in base 62, made of the
//! fields below; the last ones cost nothing while they are unset.
//!
//! Codes people have shared must keep working: the order of the fields, of `COLORS`, `PALETTE`, `MODEL_COAT_IDS` and
//! `CoatLayers`' shapes, and the starting opacities, are all part of the format. To change one (a new coat too), keep
//! this reader for the old codes and give the new format another `CHECK_SEED`.

use super::{coat_of, settle, skin_on, MARKING_START, PATCHES_START, SOFT_PATCHES_START};
use crate::cats::CatSkinConfig;
use crate::config::{Coat3dColors, MODEL_COAT_IDS};
use cat_core::looks::{CoatLayers, CoatStyle};
use cat_scene3d::styled_coat;

const ALPHABET: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
const CHECK_SEED: u32 = 1;
/// Longer than any code there is.
const MAX_LEN: usize = 100;

/// src/menu/palette.ts: these cost one character and stay exact.
const PALETTE: [&str; 10] = ["#efe6d6", "#cdb393", "#b9824f", "#b8694a", "#6b4f3f", "#3a3735", "#7f8b99", "#8fa08a", "#c99a98", "#9a8aa5"];
/// Those people change most come first. No `eyeColor`: it goes as the two eyes.
const COLORS: [&str; 15] = [
    "bodyColor", "leftEyeColor", "rightEyeColor", "markingColor", "patchesColor", "patchAColor", "patchBColor", "pawColor",
    "innerEarColor", "earColor", "tailColor", "accentColor", "pointsColor", "armColor", "upperArmColor",
];
/// Any other colour has 5 bits a channel: at most 4 of 255 off.
const RAW_COLORS: u32 = 1 << 15;
/// 0 is the opacity the shape starts with, then 5 % to 100 %.
const OPACITIES: u32 = 21;

/// Base-62 digits, the lowest first, without zeros at the top.
struct Number(Vec<u8>);

impl Number {
    /// Puts `digit` (0 to `radix` - 1) under what is there.
    fn push(&mut self, digit: u32, radix: u32) {
        let mut carry = digit;
        for d in &mut self.0 {
            let v = u32::from(*d) * radix + carry;
            (*d, carry) = ((v % 62) as u8, v / 62);
        }
        while carry > 0 {
            self.0.push((carry % 62) as u8);
            carry /= 62;
        }
    }

    /// Takes the digit the last `push` put in.
    fn take(&mut self, radix: u32) -> u32 {
        let mut rest = 0;
        for d in self.0.iter_mut().rev() {
            let v = rest * 62 + u32::from(*d);
            (*d, rest) = ((v / radix) as u8, v % radix);
        }
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
        rest
    }

    fn check(&self) -> u32 {
        self.0.iter().fold(CHECK_SEED, |h, d| (h ^ u32::from(*d)).wrapping_mul(0x0100_0193)) % 62
    }
}

fn pack(hex: &str) -> u32 {
    let byte = |i: usize| u32::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0);
    [1, 3, 5].into_iter().fold(0, |n, i| n * 32 + (byte(i) * 31 + 127) / 255)
}

fn unpack(raw: u32) -> String {
    let byte = |shift: u32| ((raw >> shift & 31) * 255 + 15) / 31;
    format!("#{:02x}{:02x}{:02x}", byte(10), byte(5), byte(0))
}

/// The opacities the shapes of `l` start with.
fn starts(cat: &CatSkinConfig, l: &CoatLayers) -> [Option<f64>; 3] {
    let mut l = CoatLayers { marking_opacity: None, patches_opacity: None, points_opacity: None, ..l.clone() };
    let chosen = ["marking", "chest", "face"].map(|k| (k.to_string(), serde_json::Value::Null));
    settle(cat, &mut l, &chosen.into_iter().collect());
    [l.marking_opacity, l.patches_opacity, None]
}

/// The skin's colours and layers as the code can hold them, without those that change nothing on the cat.
fn needed(cat: &CatSkinConfig) -> (CoatLayers, Coat3dColors) {
    let mut colors = cat.coat3d_colors.clone().unwrap_or_default();
    let both_eyes = std::mem::take(&mut colors.eye_color);
    for eye in [&mut colors.left_eye_color, &mut colors.right_eye_color] {
        if eye.is_empty() {
            eye.clone_from(&both_eyes);
        }
    }
    for (_, c) in colors.fields_mut() {
        // A cats.json someone edited: what is no colour does not show.
        *c = crate::config::normalize_hex_color(c).unwrap_or_default();
        if !c.is_empty() && !PALETTE.contains(&c.as_str()) {
            *c = unpack(pack(c));
        }
    }
    let mut layers = CoatLayers::from_json(&serde_json::to_value(&cat.coat3d_style).unwrap_or_default());
    for o in [&mut layers.marking_opacity, &mut layers.patches_opacity, &mut layers.points_opacity] {
        *o = o.map(|o| if [MARKING_START, SOFT_PATCHES_START, PATCHES_START].contains(&o) { o } else { (o * 20.0).round() / 20.0 });
    }

    let base = coat_of(cat);
    let draw = |l: &CoatLayers, c: &Coat3dColors| {
        let colors = cat_core::skins::Coat3dColors::from_json(&serde_json::to_value(c).unwrap_or_default());
        styled_coat(&base, &CoatStyle { layers: l.clone(), colors })
    };
    let look = draw(&layers, &colors);
    let without: [fn(&mut CoatLayers); 8] = [
        |l| l.marking_opacity = None,
        |l| l.patches_opacity = None,
        |l| l.points_opacity = None,
        |l| l.marking = None,
        |l| l.chest = None,
        |l| l.face = None,
        |l| l.points = None,
        |l| l.arm_marking = None,
    ];
    for drop in without {
        let mut fewer = layers.clone();
        drop(&mut fewer);
        if draw(&fewer, &colors) == look {
            layers = fewer;
        }
    }
    for key in COLORS.into_iter().filter(|k| *k != "accentColor") {
        let mut fewer = colors.clone();
        let _ = fewer.set(key, "");
        if draw(&layers, &fewer) == look {
            colors = fewer;
        }
    }
    (layers, colors)
}

/// The code of the look `cat` has; None for a drawn skin, which has far more to it than a coat with layers.
pub fn encode(cat: &CatSkinConfig) -> Option<String> {
    let coat = MODEL_COAT_IDS.iter().position(|id| Some(*id) == cat.coat3d.as_deref())?;
    let (layers, mut colors) = needed(cat);
    let mut fields = vec![(coat as u32, MODEL_COAT_IDS.len() as u32)];

    let palette = PALETTE.len() as u32;
    let mut own = colors.fields_mut().map(|(k, v)| (k, std::mem::take(v)));
    let mut used = Vec::new();
    for key in COLORS {
        let color = own.iter_mut().find(|(k, _)| *k == key).map(|(_, v)| std::mem::take(v)).unwrap_or_default();
        fields.push((u32::from(!color.is_empty()), 2));
        if color.is_empty() {
            continue;
        }
        let kinds = palette + used.len() as u32 + 1;
        if let Some(i) = PALETTE.iter().position(|p| *p == color) {
            fields.push((i as u32, kinds));
        } else if let Some(i) = used.iter().position(|u| *u == color) {
            fields.push((palette + i as u32, kinds));
        } else {
            fields.extend([(kinds - 1, kinds), (pack(&color), RAW_COLORS)]);
            used.push(color);
        }
    }

    for (shape, known) in [(&layers.marking, &CoatLayers::MARKINGS[..]), (&layers.chest, &CoatLayers::CHESTS), (&layers.face, &CoatLayers::FACES)] {
        let at = shape.as_ref().and_then(|s| known.iter().position(|k| k == s));
        fields.push((at.map_or(0, |i| i as u32 + 1), known.len() as u32 + 1));
    }
    fields.extend([layers.points, layers.arm_marking].map(|on| (on.map_or(0, |on| u32::from(on) + 1), 3)));
    let own = [layers.marking_opacity, layers.patches_opacity, layers.points_opacity];
    for (own, start) in own.into_iter().zip(starts(cat, &layers)) {
        let percent = (own.unwrap_or(1.0) * 20.0).round() as u32;
        fields.push((if own == start { 0 } else { percent }, OPACITIES));
    }

    let mut number = Number(Vec::new());
    for (digit, radix) in fields.into_iter().rev() {
        number.push(digit, radix);
    }
    let check = number.check();
    number.push(check, 62);
    Some(number.0.iter().rev().map(|d| ALPHABET[*d as usize] as char).collect())
}

/// A new skin, not saved and without a name, with the look of `text`; None when that is no code. Spaces and line breaks
/// a chat put into it do not matter.
pub fn decode(text: &str) -> Option<CatSkinConfig> {
    let mut digits = Vec::new();
    for c in text.chars().filter(|c| !c.is_whitespace()) {
        digits.push(ALPHABET.iter().position(|a| *a as char == c)? as u8);
        if digits.len() > MAX_LEN {
            return None;
        }
    }
    if digits.is_empty() || (digits.len() > 1 && digits[0] == 0) {
        return None;
    }
    digits.reverse();
    let mut number = Number(digits);
    let check = number.take(62);
    if check != number.check() {
        return None;
    }

    let mut cat = skin_on(MODEL_COAT_IDS[number.take(MODEL_COAT_IDS.len() as u32) as usize]);
    let palette = PALETTE.len();
    let (mut colors, mut used) = (Coat3dColors::default(), Vec::new());
    for key in COLORS {
        if number.take(2) == 0 {
            continue;
        }
        let kind = number.take((palette + used.len() + 1) as u32) as usize;
        let color = if kind < palette {
            PALETTE[kind].to_string()
        } else {
            if kind == palette + used.len() {
                used.push(unpack(number.take(RAW_COLORS)));
            }
            used[kind - palette].clone()
        };
        colors.set(key, &color).ok()?;
    }

    let mut shape = |known: &[&str]| (number.take(known.len() as u32 + 1) as usize).checked_sub(1).map(|i| known[i].to_string());
    let mut layers = CoatLayers {
        marking: shape(&CoatLayers::MARKINGS),
        chest: shape(&CoatLayers::CHESTS),
        face: shape(&CoatLayers::FACES),
        ..Default::default()
    };
    let mut switch = || number.take(3).checked_sub(1).map(|on| on == 1);
    (layers.points, layers.arm_marking) = (switch(), switch());
    let [marking, patches, points] = starts(&cat, &layers).map(|start| match number.take(OPACITIES) {
        0 => start,
        n => Some(f64::from(n) / 20.0),
    });
    (layers.marking_opacity, layers.patches_opacity, layers.points_opacity) = (marking, patches, points);
    // Something is left: not a code, or one of a later format.
    if !number.0.is_empty() {
        return None;
    }
    (cat.coat3d_colors, cat.coat3d_style) = (Some(colors), Some(layers));
    Some(cat)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn skin(coat: &str, colors: serde_json::Value, style: serde_json::Value) -> CatSkinConfig {
        let mut cat = skin_on(coat);
        cat.coat3d_colors = Some(serde_json::from_value(colors).unwrap());
        cat.coat3d_style = Some(serde_json::from_value(style).unwrap());
        cat
    }

    fn drawn(cat: &CatSkinConfig) -> cat_scene3d::paint::Coat {
        let colors = cat_core::skins::Coat3dColors::from_json(&json!(cat.coat3d_colors));
        styled_coat(&coat_of(cat), &CoatStyle { layers: cat.coat3d_style.clone().unwrap_or_default(), colors })
    }

    /// Codes out in the world. A failure here means the format changed under them: see the top of this file.
    #[test]
    fn shared_codes_keep_their_look() {
        let four = json!({ "bodyColor": "#8c6b4a", "leftEyeColor": "#42a5f7", "rightEyeColor": "#42a5f7", "pawColor": "#efe6d6" });
        for (code, cat) in [
            ("1", skin("tuxedo", json!({}), json!({}))),
            ("D6", skin("flame-point", json!({}), json!({}))),
            ("3Qm", skin("orange", json!({ "bodyColor": "#8fa08a" }), json!({}))),
            ("T6SQ8ukA6H5z7np", skin("white", four, json!({ "marking": "rosette", "markingOpacity": 0.9, "chest": "light", "patchesOpacity": 0.5, "points": true }))),
        ] {
            assert_eq!(encode(&cat).as_deref(), Some(code));
            assert_eq!(drawn(&decode(code).unwrap()), drawn(&cat), "{code}");
        }
    }

    /// Every field takes every kind of value; the code gives the same cat, and that cat the same code.
    #[test]
    fn a_look_survives_its_code() {
        let mut seed = 7u32;
        let mut next = move |n: usize| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345) % (1 << 31);
            (seed >> 8) as usize % n
        };
        let mut longest = 0;
        for round in 0..600 {
            let mut cat = skin_on(MODEL_COAT_IDS[round % MODEL_COAT_IDS.len()]);
            let mut colors = Coat3dColors::default();
            for key in COLORS.into_iter().chain(["eyeColor"]) {
                let color = match next(4) {
                    0 => String::new(),
                    1 => PALETTE[next(10)].to_string(),
                    2 => unpack(pack("#123456")),
                    _ => unpack(next(1 << 15) as u32),
                };
                colors.set(key, &color).unwrap();
            }
            let mut shape = |known: &[&str]| next(known.len() + 1).checked_sub(1).map(|i| known[i].to_string());
            let (marking, chest, face) = (shape(&CoatLayers::MARKINGS), shape(&CoatLayers::CHESTS), shape(&CoatLayers::FACES));
            let mut switch = || [None, Some(false), Some(true)][next(3)];
            let (points, arm_marking) = (switch(), switch());
            let mut opacity = || [None, Some(MARKING_START), Some(SOFT_PATCHES_START), Some((next(20) + 1) as f64 / 20.0)][next(4)];
            let (marking_opacity, patches_opacity, points_opacity) = (opacity(), opacity(), opacity());
            let layers = CoatLayers { marking, chest, face, points, arm_marking, marking_opacity, patches_opacity, points_opacity };
            (cat.coat3d_colors, cat.coat3d_style) = (Some(colors.clone()), Some(layers));

            let code = encode(&cat).unwrap();
            let back = decode(&code).unwrap_or_else(|| panic!("{code}"));
            assert_eq!(drawn(&back), drawn(&cat), "{code}");
            assert_eq!(back.coat3d_colors.as_ref().unwrap().accent_color, colors.accent_color, "{code}");
            assert_eq!(encode(&back).unwrap(), code);
            longest = longest.max(code.len());
        }
        assert!(longest < MAX_LEN, "{longest}");
    }

    #[test]
    fn any_colour_comes_back_within_4_of_255() {
        for v in 0..=255u32 {
            let back = u32::from_str_radix(&unpack(pack(&format!("#{v:02x}0000")))[1..3], 16).unwrap();
            assert!(back.abs_diff(v) <= 4, "{v} {back}");
        }
    }

    #[test]
    fn what_does_not_show_costs_nothing() {
        let plain = encode(&skin("orange", json!({}), json!({}))).unwrap();
        // No marking with two patches and no dark points on this coat, so neither colour shows.
        let hidden = skin("orange", json!({ "patchBColor": "#123456", "pointsColor": "#654321" }), json!({}));
        assert_eq!(encode(&hidden).unwrap(), plain);
    }

    #[test]
    fn drawn_skins_have_no_code() {
        let mut cat = skin("orange", json!({}), json!({}));
        cat.coat3d = None;
        assert_eq!(encode(&cat), None);
    }

    #[test]
    fn other_text_is_no_code() {
        let code = encode(&skin("orange", json!({ "bodyColor": "#8c6b4a", "tailColor": "#42a5f7" }), json!({ "chest": "van" }))).unwrap();
        let spaced = format!(" {}\n{} ", &code[..3], &code[3..]);
        assert!(decode(&spaced).is_some());
        for bad in ["", "  ", "mèo", "#8c6b4a", &"z".repeat(5000), &format!("0{code}")] {
            assert!(decode(bad).is_none(), "{bad}");
        }
        // One check character: nearly every slip is caught, and no text crashes it.
        let slips = (0..code.len()).flat_map(|i| ALPHABET.iter().map(move |a| (i, *a as char)));
        let wrong: Vec<String> = slips.map(|(i, a)| format!("{}{a}{}", &code[..i], &code[i + 1..])).filter(|c| *c != code).collect();
        let passed = wrong.iter().filter(|c| decode(c).is_some()).count();
        assert!(passed * 20 < wrong.len(), "{passed} of {}", wrong.len());
    }
}
