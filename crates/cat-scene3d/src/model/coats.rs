//! The model's coats: the `coats` table of catModel3d.js, findCoatIndex and buildCustomCoat (with its colour helpers
//! pickHex, shadeHex and hexLuminance, which follow three r124's Color maths).
use crate::paint::Coat;
use cat_core::looks::CustomCoat;

fn s(c: &str) -> String {
    c.to_string()
}

fn o(c: &str) -> Option<String> {
    Some(c.to_string())
}

/// One plain coat: the fields every entry has.
#[allow(clippy::too_many_arguments)]
fn coat(id: &str, fur: &str, patch: &str, line: &str, eye: &str, whisker: &str, stripe: &str, inner: &str) -> Coat {
    Coat { id: s(id), fur: s(fur), patch: s(patch), line: s(line), eye: s(eye), whisker: s(whisker), stripe: s(stripe), inner: s(inner), ..Default::default() }
}

/// The `coats` array, in its order (the index is the model's coatIndex).
pub(super) fn preset_coats() -> Vec<Coat> {
    let black = |id: &str, eye: &str| Coat {
        dark: true,
        whisker_out: o("#101010"),
        ..coat(id, "#101010", "#101010", "#8b8f86", eye, "#a4a79e", "#101010", "#101010")
    };
    vec![
        coat("tuxedo", "#151515", "#f8f6ef", "#8b8f86", "#e2b93b", "#f4f4ee", "#151515", "#e6aca0"),
        black("black-green", "#b9d36b"),
        black("black-blue", "#74b9ec"),
        black("black-gold", "#eab03c"),
        Coat { pattern: s("tabby"), ..coat("orange", "#e9973f", "#fbe8c9", "#7a4312", "#b9c47e", "#fffaf0", "#c26a1f", "#e9973f") },
        Coat { pattern: s("tabby"), ..coat("tabby", "#a08a6c", "#a08a6c", "#3f3324", "#8fae4a", "#f4f0e4", "#4d3d2b", "#d9a79a") },
        Coat {
            pattern: s("calico"),
            patch_a: o("#e9973f"),
            patch_b: o("#1d1c1a"),
            tail: o("#1d1c1a"),
            whisker_out: o("#b5b1a2"),
            ..coat("calico", "#f8f6ef", "#f8f6ef", "#8a8676", "#c79a2e", "#b5b1a2", "#f8f6ef", "#f2b9b0")
        },
        Coat { whisker_out: o("#b5b1a2"), ..coat("white", "#f8f6ef", "#f8f6ef", "#8a8676", "#5aa9c9", "#b5b1a2", "#f8f6ef", "#f2b9b0") },
        coat("blue", "#8090a0", "#8090a0", "#3c4650", "#e0a63a", "#f4f4ee", "#667686", "#c59aa0"),
        Coat {
            pattern: s("tabby bicolor"),
            brow: true,
            blaze: Some(0.7),
            leg_top: o("#f8f6ef"),
            leg: o("#f8f6ef"),
            whisker_out: o("#8f8579"),
            ..coat("gray-white", "#bdb4a9", "#f8f6ef", "#4c443c", "#e0a63a", "#8f8579", "#7f7366", "#e6aca0")
        },
        coat("orange-white", "#e9973f", "#fbf3e4", "#7a4312", "#5c9a3a", "#fffaf0", "#e9973f", "#efb0a0"),
        Coat {
            pattern: s("calico"),
            dark: true,
            patch_a: o("#c8692c"),
            patch_b: o("#8c4d22"),
            tail: o("#24201d"),
            whisker_out: o("#24201d"),
            ..coat("tortie", "#24201d", "#24201d", "#8b8f86", "#e2a83a", "#e8e4da", "#24201d", "#b98a80")
        },
        Coat {
            pattern: s("tabby"),
            pale: true,
            whisker_out: o("#b5a688"),
            ..coat("cream", "#f2dcb3", "#faf0dc", "#9a7b52", "#c4722a", "#b5a688", "#e2bf8a", "#eeaaa0")
        },
        coat("custom", "#151515", "#f8f6ef", "#8b8f86", "#e2b93b", "#f4f4ee", "#151515", "#151515"),
        Coat { pale: true, whisker_out: o("#9ea6ac"), ..coat("silver", "#d6dadd", "#f1f2f2", "#6e767c", "#4aa868", "#9ea6ac", "#d6dadd", "#e6b6b6") },
        Coat {
            pattern: s("points"),
            mask: o("#2e2521"),
            lid: o("#2e2521"),
            shut: o("#16110f"),
            leg: o("#2e2521"),
            leg_fade: Some([0.38, 0.62]),
            whisker_out: o("#8a7b66"),
            ear: o("#2e2521"),
            tail: o("#2e2521"),
            ..coat("siamese", "#e2d6c0", "#2e2521", "#4a3c30", "#8fbde8", "#efe8dc", "#e2d6c0", "#3a2f28")
        },
        Coat {
            pattern: s("points"),
            mask: o("#d98a4a"),
            lid: o("#c77a3e"),
            shut: o("#7a4a26"),
            leg: o("#d98a4a"),
            leg_fade: Some([0.38, 0.62]),
            whisker_out: o("#b08a66"),
            ear: o("#d98a4a"),
            tail: o("#d98a4a"),
            ..coat("flame-point", "#f1e6d4", "#d98a4a", "#b86e38", "#8fbde8", "#f6f0e6", "#f1e6d4", "#c9875a")
        },
    ]
}

/// findCoatIndex: an unknown id is the first coat.
pub(super) fn find_coat_index(coats: &[Coat], id: &str) -> usize {
    coats.iter().position(|c| c.id == id).unwrap_or(0)
}

/// three's Color.set("#rrggbb"): each channel n / 255.
pub(super) fn channels(c: &str) -> [f64; 3] {
    let n = u32::from_str_radix(c.trim_start_matches('#'), 16).unwrap_or(0);
    [(n >> 16) & 255, (n >> 8) & 255, n & 255].map(|v| v as f64 / 255.0)
}

/// three's getHex: each channel * 255 truncated (ToInt32 in `<<`), not rounded.
pub(super) fn color_hex(rgb: [f64; 3]) -> u32 {
    let b = |c: f64| (c * 255.0) as i32 as u32 & 255;
    b(rgb[0]) << 16 ^ b(rgb[1]) << 8 ^ b(rgb[2])
}

/// shadeHex: the colour times `factor`, as getHexString writes it.
pub(super) fn shade_hex(c: &str, factor: f64) -> String {
    format!("#{:06x}", color_hex(channels(c).map(|v| v * factor)))
}

/// hexLuminance: Rec. 709 weights on three's (linear-as-is) channels.
pub(super) fn hex_luminance(c: &str) -> f64 {
    let [r, g, b] = channels(c);
    r * 0.2126 + g * 0.7152 + b * 0.0722
}

/// pickHex: the value when it is "#" and six hex digits (kept as written), else the fallback.
fn pick_hex(value: &Option<String>, fallback: Option<&str>) -> Option<String> {
    match value {
        Some(v) if v.len() == 7 && v.starts_with('#') && v[1..].chars().all(|c| c.is_ascii_hexdigit()) => Some(v.clone()),
        _ => fallback.map(str::to_string),
    }
}

/// pickHex with a fallback that is always there.
fn pick(value: &Option<String>, fallback: &str) -> String {
    pick_hex(value, Some(fallback)).unwrap()
}

/// The outline, whiskers and light or dark flags that suit the coat's fur.
pub(super) fn set_outline(c: &mut Coat) {
    let luma = hex_luminance(&c.fur);
    (c.dark, c.pale) = (luma < 0.08, luma > 0.7);
    c.line = if c.pale { s("#8a8676") } else if c.dark { s("#8b8f86") } else { shade_hex(&c.fur, 0.4) };
    c.whisker = s(if c.pale { "#b5b1a2" } else { "#f4f4ee" });
    c.whisker_out = if c.pale { o("#b5b1a2") } else if c.dark { Some(c.fur.clone()) } else { None };
}

/// buildCustomCoat: the "custom" entry from the user's custom coat.
pub(super) fn build_custom_coat(custom: &CustomCoat) -> Coat {
    let fur = pick(&custom.fur, "#a08a6c");
    let pattern = custom.pattern.as_deref().unwrap_or("solid");
    let pattern = if pattern.is_empty() { "solid" } else { pattern };
    let patch = pick(&custom.white, if pattern == "bicolor" || pattern == "tabbyWhite" { "#f8f6ef" } else { &fur });
    let mask = pick_hex(&custom.mask, None);
    let leg = pick_hex(&custom.leg, mask.as_deref());
    let eye = pick(&custom.eye_left, "#e2b93b");
    let eye2 = pick(&custom.eye_right, &eye);
    let bib = custom.bib == Some(true);
    let tabby = pattern.starts_with("tabby");
    // paintCoat composes layers with pattern.includes(...), so a tabby can also carry points and a bib.
    let layers = [if tabby { "tabby" } else if pattern == "calico" { "calico" } else { "" }, if mask.is_some() { "points" } else { "" }, if bib { "bicolor" } else { "" }];
    let eye_bottom = pick(&custom.eye_left_bottom, &eye);
    let pupil = pick(&custom.pupil_left, "#0b0b0b");
    let mut c = Coat {
        id: s("custom"),
        pattern: layers.into_iter().filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" "),
        lid: mask.clone(),
        leg_fade: leg.as_ref().filter(|l| **l != fur).map(|_| [0.38, 0.62]),
        leg,
        blaze: Some(custom.blaze.filter(|b| b.is_finite()).map_or(1.0, |b| b.clamp(0.0, 1.0))),
        shut: pick_hex(&custom.shut, None),
        paw: Some(pick(&custom.paw, &patch)),
        // Off a tabby the forehead marks hide in the coat: the fur, or the bicolor cap they sit on.
        stripe: if tabby {
            pick(&custom.stripe, &shade_hex(&fur, 0.55))
        } else {
            match &mask {
                Some(m) if bib => m.clone(),
                _ => fur.clone(),
            }
        },
        mask,
        ring: pick_hex(&custom.ring, None),
        ring_wide: custom.ring_wide == Some(true),
        patch_a: Some(pick(&custom.spot_a, "#e9973f")),
        patch_b: Some(pick(&custom.spot_b, "#1d1c1a")),
        ear: Some(pick(&custom.ear, &fur)),
        tail: Some(pick(&custom.tail, &fur)),
        inner: pick(&custom.inner, "#e6a6a0"),
        eye2_bottom: Some(pick(&custom.eye_right_bottom, &pick(&custom.eye_left_bottom, &eye2))),
        eye_bottom: Some(eye_bottom),
        eye: eye.clone(),
        eye2: Some(eye2),
        pupil2: Some(pick(&custom.pupil_right, &pupil)),
        pupil: Some(pupil),
        patch,
        fur,
        ..Default::default()
    };
    set_outline(&mut c);
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_and_helpers() {
        let coats = preset_coats();
        assert_eq!(coats.len(), 17);
        assert_eq!(find_coat_index(&coats, "flame-point"), 16);
        assert_eq!(find_coat_index(&coats, "nope"), 0);
        // three truncates: 0xff * 0.5 = 127.5 -> 0x7f.
        assert_eq!(shade_hex("#ff9f1c", 0.5), "#7f4f0e");
        let c = build_custom_coat(&CustomCoat { fur: Some("#ABCDEF".into()), pattern: Some("tabbyWhite".into()), mask: Some("#112233".into()), bib: Some(true), ..Default::default() });
        assert_eq!((c.fur.as_str(), c.patch.as_str(), c.pattern.as_str()), ("#ABCDEF", "#f8f6ef", "tabby points bicolor"));
        assert_eq!(c.leg_fade, Some([0.38, 0.62]));
        assert!(c.pale && c.whisker_out.as_deref() == Some("#b5b1a2"));
    }
}
