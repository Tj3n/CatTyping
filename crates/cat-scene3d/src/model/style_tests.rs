//! The rules of `styled_coat`, one test each (plus/docs/superpowers/specs/2026-12-15-customize-tab-design.html, section 2).
use super::coats::{build_custom_coat, preset_coats};
use super::style::{base_coat, look_in_effect, styled_coat};
use crate::paint::Coat;
use cat_core::behaviour::{json::settings_from_json, BehaviourSettings};
use cat_core::looks::{CoatStyle, CustomCoat};
use serde_json::{json, Value};

fn preset(id: &str) -> Coat {
    preset_coats().into_iter().find(|c| c.id == id).unwrap()
}

/// A drawn skin: black with a white bib, black arms and a ringed tail.
fn drawn() -> Coat {
    let s = |v: &str| Some(v.to_string());
    build_custom_coat(&CustomCoat { fur: s("#1b1b1b"), white: s("#f4eee2"), bib: Some(true), leg: s("#1b1b1b"), ring: s("#444444"), ..Default::default() })
}

/// A style as the settings event carries it.
fn style(colors: Value, layers: Value) -> CoatStyle {
    let s = settings_from_json(&json!({"colors3d": colors, "style3d": layers}), &BehaviourSettings::default());
    CoatStyle { layers: s.style3d, colors: s.colors3d }
}

fn on(base: &Coat, colors: Value, layers: Value) -> Coat {
    styled_coat(base, &style(colors, layers))
}

fn some(c: &str) -> Option<String> {
    Some(c.into())
}

fn has(c: &Coat, word: &str) -> bool {
    c.pattern.split(' ').any(|w| w == word)
}

fn paw(c: &Coat) -> &str {
    c.paw.as_deref().unwrap_or(&c.patch)
}

fn every_base() -> Vec<Coat> {
    preset_coats().into_iter().chain([drawn(), base_coat("", "ragdoll", None)]).collect()
}

#[test]
fn an_empty_style_is_the_base_coat() {
    for b in every_base() {
        assert_eq!(styled_coat(&b, &CoatStyle::default()), b);
    }
}

#[test]
fn changing_only_the_tail_changes_only_the_tail() {
    for b in every_base() {
        let c = on(&b, json!({"tailColor": "#8fa08a"}), json!({}));
        assert_eq!(c.tail, some("#8fa08a"), "{}", b.id);
        assert_eq!(Coat { tail: b.tail.clone(), ..c }, b);
    }
}

#[test]
fn body_colour_replaces_its_repeats() {
    let c = on(&preset("orange"), json!({"bodyColor": "#8fa08a"}), json!({}));
    assert_eq!((c.fur.as_str(), c.inner.as_str(), c.stripe.as_str()), ("#8fa08a", "#8fa08a", "#c26a1f"));
    assert_eq!((c.ear, c.tail, c.leg, c.lid), (None, None, None, None), "they fall back to the fur");
    let c = on(&preset("tabby"), json!({"bodyColor": "#8fa08a"}), json!({}));
    assert_eq!(paw(&c), "#8fa08a", "its paws were the fur's colour");
    // Spelled out on a drawn skin, and the bib and rings stay.
    let c = on(&drawn(), json!({"bodyColor": "#8fa08a"}), json!({}));
    assert_eq!((c.ear, c.tail, c.leg, c.stripe.as_str()), (some("#8fa08a"), some("#8fa08a"), some("#8fa08a"), "#8fa08a"));
    assert_eq!((c.patch.as_str(), c.ring), ("#f4eee2", some("#444444")));
}

#[test]
fn body_colour_moves_the_outline() {
    let c = on(&preset("black-green"), json!({"bodyColor": "#f8f6ef"}), json!({}));
    assert_eq!((c.pale, c.dark, c.whisker_out), (true, false, some("#b5b1a2")));
    let c = on(&preset("orange"), json!({"bodyColor": "#101010"}), json!({}));
    assert_eq!((c.pale, c.dark, c.line.as_str(), c.whisker_out), (false, true, "#8b8f86", some("#101010")));
}

#[test]
fn marking_off_takes_its_tail_along() {
    let c = on(&preset("calico"), json!({}), json!({"marking": "none"}));
    assert_eq!((c.pattern.as_str(), c.tail), ("", None));
    let ringed = Coat { pattern: "tabby".into(), ..drawn() };
    assert_eq!(on(&ringed, json!({}), json!({"marking": "none"})).ring, None);
    assert_eq!(on(&ringed, json!({}), json!({"markingOpacity": 0.5})).ring, some("#444444"));
}

#[test]
fn patches_off_takes_white_arms_along() {
    let c = on(&preset("gray-white"), json!({}), json!({"chest": "none", "face": "none"}));
    assert_eq!((c.pattern.as_str(), c.leg.as_ref(), c.leg_top.as_ref(), paw(&c)), ("tabby", None, None, "#bdb4a9"));
    // White paws on a coat without a bib stay, and so do a drawn skin's black arms.
    assert_eq!(paw(&on(&preset("tuxedo"), json!({}), json!({"chest": "none"}))), "#f8f6ef");
    assert_eq!(on(&drawn(), json!({}), json!({"chest": "none", "face": "none"})).leg, some("#1b1b1b"));
}

#[test]
fn a_new_patches_colour_reaches_the_old_bib_and_white_arms() {
    let c = on(&preset("gray-white"), json!({"patchesColor": "#c99a98"}), json!({}));
    assert_eq!(c.pattern, "tabby bicolor", "the coat's own shape stays");
    assert_eq!((c.patch.as_str(), c.leg.as_deref(), c.leg_top.as_deref(), paw(&c)), ("#c99a98", Some("#c99a98"), Some("#c99a98"), "#c99a98"));
}

#[test]
fn points_off_is_a_plain_cat() {
    let c = on(&preset("siamese"), json!({}), json!({"points": false}));
    assert_eq!((&c.ear, &c.tail, &c.leg, &c.lid, &c.mask), (&None, &None, &None, &None, &None));
    assert_eq!((c.pattern.as_str(), paw(&c)), ("", "#e2d6c0"));
}

#[test]
fn points_colour_every_dark_part() {
    let c = on(&preset("white"), json!({"pointsColor": "#3a3735"}), json!({"points": true}));
    let p = some("#3a3735");
    assert_eq!((&c.mask, &c.ear, &c.leg, &c.tail, &c.lid, &c.paw), (&p, &p, &p, &p, &p, &p));
    assert!(has(&c, "points") && c.leg_top.is_none() && c.leg_fade == Some([0.38, 0.62]));
}

#[test]
fn flat_parts_follow_the_opacity() {
    let c = on(&preset("white"), json!({"pointsColor": "#383838"}), json!({"points": true, "pointsOpacity": 0.5}));
    // Halfway from #f8f6ef.
    assert_eq!((c.ear.as_deref(), c.mask.as_deref()), (Some("#989793"), Some("#383838")));
    assert_eq!((c.leg.as_deref(), c.lid.as_deref(), paw(&c)), (Some("#989793"), Some("#989793"), "#989793"));
    assert_eq!(c.points_opacity, Some(0.5));
    // Over the fur, not over the coat's own dark parts.
    let c = on(&preset("siamese"), json!({}), json!({"pointsOpacity": 0.5}));
    assert_ne!(c.ear, some("#2e2521"));
}

#[test]
fn cow_covers_arms_paws_and_tail_tip() {
    let c = on(&preset("tabby"), json!({"patchesColor": "#f4eee2"}), json!({"chest": "cow"}));
    assert!(has(&c, "cow") && has(&c, "armpatch") && has(&c, "tailtip"));
    assert_eq!(paw(&c), "#f4eee2");
    for chest in ["light", "tuxedo"] {
        let c = on(&preset("tabby"), json!({"patchesColor": "#f4eee2"}), json!({"chest": chest}));
        assert!(has(&c, chest) && !has(&c, "armpatch") && !has(&c, "tailtip"));
        assert_eq!(paw(&c), "#f4eee2");
    }
    for layers in [json!({"chest": "locket"}), json!({"face": "muzzle"}), json!({"face": "blaze"})] {
        assert_eq!(paw(&on(&preset("tabby"), json!({}), layers)), "#a08a6c");
    }
}

#[test]
fn points_win_over_patches_on_limbs() {
    let c = on(&preset("tabby"), json!({"pointsColor": "#3a3735"}), json!({"chest": "cow", "points": true}));
    assert!(has(&c, "armpatch"), "the painter keeps it to the upper arm");
    assert!(!has(&c, "tailtip"));
    assert_eq!((paw(&c), c.leg.as_deref(), c.tail.as_deref()), ("#3a3735", Some("#3a3735"), Some("#3a3735")));
}

#[test]
fn the_users_own_part_colour_wins() {
    let own = json!({"armColor": "#111111", "pawColor": "#222222", "earColor": "#333333", "tailColor": "#444444", "innerEarColor": "#555555"});
    for layers in [json!({"chest": "cow"}), json!({"chest": "van", "points": true})] {
        let c = on(&preset("tabby"), own.clone(), layers);
        assert_eq!((c.leg.as_deref(), paw(&c), c.ear.as_deref(), c.tail.as_deref(), c.inner.as_str()), (Some("#111111"), "#222222", Some("#333333"), Some("#444444"), "#555555"));
        assert!(!has(&c, "armpatch") && !has(&c, "tailtip"));
    }
}

#[test]
fn coloured_arms_keep_the_marking() {
    let c = on(&preset("white"), json!({"armColor": "#111111"}), json!({"marking": "mackerel"}));
    assert!(has(&c, "armmarks"));
    let c = on(&preset("white"), json!({"armColor": "#111111"}), json!({"marking": "mackerel", "armMarking": false}));
    assert!(!has(&c, "armmarks"));
    // Off on the two old markings until asked for.
    for (id, marking) in [("orange", "tabby"), ("calico", "calico"), ("white", "tabby")] {
        assert!(!has(&on(&preset(id), json!({}), json!({"marking": marking})), "armmarks"), "{marking}");
        assert!(has(&on(&preset(id), json!({}), json!({"marking": marking, "armMarking": true})), "armmarks"), "{marking}");
    }
}

#[test]
fn upper_and_lower_arm_blend() {
    let c = on(&preset("orange"), json!({"upperArmColor": "#111111", "armColor": "#eeeeee"}), json!({}));
    assert_eq!((c.leg_top.as_deref(), c.leg.as_deref(), c.leg_fade), (Some("#111111"), Some("#eeeeee"), Some([0.38, 0.62])));
    let c = on(&preset("orange"), json!({"upperArmColor": "#111111"}), json!({}));
    assert_eq!((c.leg_top.as_deref(), c.leg, c.leg_fade), (Some("#111111"), None, Some([0.38, 0.62])));
}

#[test]
fn markings_reach_the_tail_unless_points_do() {
    for m in ["mackerel", "classic", "spotted", "rosette", "tortie", "calico"] {
        assert!(has(&on(&preset("white"), json!({}), json!({"marking": m})), "tailmarks"), "{m}");
        assert!(!has(&on(&preset("white"), json!({}), json!({"marking": m, "points": true})), "tailmarks"), "{m}");
    }
    for (id, layers) in [("white", json!({"marking": "tabby"})), ("white", json!({"marking": "ticked"})), ("orange", json!({"markingOpacity": 0.5})), ("calico", json!({"markingOpacity": 0.5}))] {
        assert!(!has(&on(&preset(id), json!({}), layers.clone()), "tailmarks"), "{id} {layers}");
    }
    let c = on(&preset("calico"), json!({"patchBColor": "#6b4f3f"}), json!({}));
    assert_eq!(c.tail, some("#6b4f3f"), "calico's tail is its colour B");
}

#[test]
fn forehead_marks_fade_and_hide() {
    let c = on(&preset("white"), json!({"bodyColor": "#808080", "markingColor": "#000000"}), json!({"marking": "mackerel", "markingOpacity": 0.5}));
    assert_eq!((c.stripe.as_str(), c.forehead.as_deref(), c.forehead_hidden), ("#000000", Some("#404040"), [false; 3]));
    let hidden = |layers: Value| on(&preset("white"), json!({}), layers).forehead_hidden;
    assert_eq!(hidden(json!({"marking": "mackerel", "face": "blaze"})), [false, true, false]);
    assert_eq!(hidden(json!({"marking": "mackerel", "chest": "van"})), [true; 3]);
    assert_eq!(on(&preset("white"), json!({}), json!({"marking": "tortie"})).forehead_hidden, [true; 3]);
}

#[test]
fn blue_keeps_its_faint_marks() {
    let c = on(&preset("blue"), json!({"bodyColor": "#c8b464"}), json!({}));
    assert_eq!((c.stripe.as_str(), c.forehead_hidden), ("#a09050", [false; 3]));
    let c = on(&preset("blue"), json!({}), json!({"marking": "none"}));
    assert_eq!((c.stripe.as_str(), c.forehead_hidden), ("#8090a0", [true; 3]));
    // "Pattern on arms" alone has no marking to draw, and removes nothing.
    assert_eq!(on(&preset("blue"), json!({}), json!({"armMarking": true})).stripe, "#667686");
}

#[test]
fn default_colours() {
    let m = |id: &str, colors: Value, layers: Value| on(&preset(id), colors, layers);
    let mackerel = || json!({"marking": "mackerel"});
    assert_eq!(m("orange", json!({}), mackerel()).stripe, "#c26a1f", "the base's own stripes");
    assert_eq!(m("white", json!({"bodyColor": "#c8c8c8"}), mackerel()).stripe, "#6e6e6e", "the body at 55 %");
    assert_eq!(m("white", json!({"bodyColor": "#101010"}), mackerel()).stripe, "#4c4c4c", "a dark body, 25 % to white");
    let r = m("calico", json!({"bodyColor": "#c8c8c8"}), json!({"marking": "rosette"}));
    assert_eq!(r.patch_a, some("#aaaaaa"), "the rosette's centre: the body at 85 %");
    let t = m("calico", json!({}), json!({"marking": "tortie"}));
    assert_eq!((t.patch_a, t.patch_b), (some("#e9973f"), some("#1d1c1a")));
    let t = m("white", json!({}), json!({"marking": "tortie"}));
    assert_eq!((t.patch_a, t.patch_b), (some("#c07a45"), some("#3a302b")));
    assert_eq!(m("gray-white", json!({}), json!({"chest": "locket"})).patch, "#f8f6ef", "the base's bib");
    for layers in [json!({"chest": "light"}), json!({"face": "muzzle"})] {
        assert_eq!(m("white", json!({"bodyColor": "#645028"}), layers).patch, "#aa9877", "45 % to #fff0d8");
    }
    assert_eq!(m("white", json!({}), json!({"chest": "tuxedo", "face": "muzzle"})).patch, "#f4eee2");
    let points = || json!({"points": true});
    assert_eq!(m("siamese", json!({}), points()).mask, some("#2e2521"));
    assert_eq!(m("white", json!({"bodyColor": "#c8c8c8"}), points()).mask, some("#464646"), "the body at 35 %");
    assert_eq!(m("white", json!({"bodyColor": "#101010"}), points()).mask, some("#4c4c4c"));
}

#[test]
fn single_eyes_win_over_both() {
    let c = on(&preset("orange"), json!({"eyeColor": "#aaaaaa", "leftEyeColor": "#bbbbbb"}), json!({}));
    assert_eq!((c.eye.as_str(), c.eye2.as_deref()), ("#bbbbbb", Some("#aaaaaa")));
    assert_eq!((c.shut.as_deref(), c.shut2.as_deref()), (Some("#bbbbbb"), Some("#aaaaaa")));
    let odd = Coat { eye_bottom: some("#101010"), shut: some("#202020"), ..preset("orange") };
    let c = on(&odd, json!({"rightEyeColor": "#bbbbbb"}), json!({}));
    assert_eq!((&c.eye, &c.eye_bottom, &c.shut), (&odd.eye, &odd.eye_bottom, &odd.shut), "the left eye as it was");
    assert_eq!((c.eye2.as_deref(), c.eye2_bottom.as_deref(), c.shut2.as_deref()), (Some("#bbbbbb"), Some("#bbbbbb"), Some("#bbbbbb")));
    let c = on(&odd, json!({"leftEyeColor": "#bbbbbb"}), json!({}));
    assert_eq!((c.eye.as_str(), c.eye_bottom.as_deref(), c.shut.as_deref()), ("#bbbbbb", Some("#bbbbbb"), Some("#bbbbbb")));
    assert_eq!((c.eye2.as_deref(), c.eye2_bottom.as_deref(), c.shut2.as_deref()), (Some("#b9c47e"), Some("#101010"), Some("#202020")), "the right eye as it was");
}

#[test]
fn every_layer_combination_keeps_six_digit_colours() {
    use cat_core::looks::CoatLayers;
    for base in every_base() {
        for marking in CoatLayers::MARKINGS {
            for chest in CoatLayers::CHESTS {
                for face in CoatLayers::FACES {
                    let c = on(&base, json!({}), json!({"marking": marking, "chest": chest, "face": face, "points": true, "markingOpacity": 0.3, "patchesOpacity": 0.6, "pointsOpacity": 0.05}));
                    let colors = [Some(c.fur.clone()), Some(c.patch), Some(c.stripe), c.patch_a, c.patch_b, c.mask, c.ear, c.leg, c.leg_top, c.paw, c.tail, c.lid, c.forehead];
                    for v in colors.into_iter().flatten() {
                        assert!(v.len() == 7 && v.starts_with('#') && u32::from_str_radix(&v[1..], 16).is_ok(), "{v} on {} {}", base.id, c.pattern);
                    }
                }
            }
        }
    }
}

#[test]
fn the_look_in_effect_is_the_coat_drawn() {
    let look = |id: &str, colors: Value, layers: Value| {
        let (layers, colors) = look_in_effect(&preset(id), &style(colors, layers));
        (layers, colors.into_iter().collect::<std::collections::HashMap<_, _>>())
    };
    let (l, c) = look("siamese", json!({}), json!({}));
    assert_eq!((l.marking.as_deref(), l.chest.as_deref(), l.face.as_deref(), l.points), (Some("none"), Some("none"), Some("none"), Some(true)));
    assert_eq!((c["pointsColor"].as_str(), c["earColor"].as_str(), c["upperArmColor"].as_str(), c["armColor"].as_str()), ("#2e2521", "#2e2521", "#e2d6c0", "#2e2521"));
    let (l, c) = look("gray-white", json!({}), json!({}));
    assert_eq!((l.marking.as_deref(), l.chest.as_deref(), l.face.as_deref(), l.arm_marking), (Some("tabby"), Some("cow"), Some("blaze"), Some(false)));
    assert_eq!((l.marking_opacity, l.patches_opacity, l.points_opacity), (Some(1.0), Some(1.0), Some(1.0)));
    assert_eq!((c["patchesColor"].as_str(), c["pawColor"].as_str()), ("#f8f6ef", "#f8f6ef"));
    let (l, c) = look("white", json!({"leftEyeColor": "#112233"}), json!({"marking": "rosette", "chest": "cow"}));
    assert_eq!(l.arm_marking, Some(true));
    assert_eq!((c["leftEyeColor"].as_str(), c["rightEyeColor"].as_str()), ("#112233", "#5aa9c9"));
    assert_eq!((c["upperArmColor"].as_str(), c["armColor"].as_str(), c["pawColor"].as_str()), ("#f4eee2", "#f4eee2", "#f4eee2"), "covered by the patches");
    assert_eq!(c.len(), 14, "every colour but the accent and the old both-eyes one");
}

/// Every built-in coat opens in the tab as options: picking what it already has draws the same cat. (The eyes are left
/// out: a colour of one's own also colours the closed lid's line, as it always did.)
#[test]
fn every_built_in_coat_opens_as_options() {
    let drawn = |c: &Coat| {
        let or = |part: &Option<String>, fallback: &str| part.clone().unwrap_or_else(|| fallback.to_string());
        let (leg, leg_top) = (or(&c.leg, &c.fur), or(&c.leg_top, &c.fur));
        Coat {
            ear: Some(or(&c.ear, &c.fur)),
            tail: Some(or(&c.tail, &c.fur)),
            lid: Some(or(&c.lid, &c.fur)),
            paw: Some(or(&c.paw, &c.patch)),
            leg_fade: c.leg_fade.filter(|_| leg != leg_top),
            leg: Some(leg),
            leg_top: Some(leg_top),
            // Only the layer that reads them shows these.
            patch_a: c.patch_a.clone().filter(|_| has(c, "calico")),
            patch_b: c.patch_b.clone().filter(|_| has(c, "calico")),
            ..c.clone()
        }
    };
    for base in preset_coats() {
        let (mut layers, colors) = look_in_effect(&base, &CoatStyle::default());
        if base.id == "blue" {
            // Markings: None is the one way to take its faint forehead marks off.
            layers.marking = None;
        }
        let parts: serde_json::Map<String, Value> = colors.iter().filter(|(k, _)| !k.ends_with("EyeColor")).map(|(k, v)| (k.to_string(), json!(v))).collect();
        let all = CoatStyle { layers: layers.clone(), ..Default::default() };
        assert_eq!(styled_coat(&base, &all), base, "{}: its layers", base.id);
        let all = CoatStyle { layers, ..style(Value::Object(parts), json!({})) };
        assert_eq!(drawn(&styled_coat(&base, &all)), drawn(&base), "{}: its layers and colours", base.id);
    }
}

#[test]
fn a_picked_marking_shows_on_every_base() {
    for b in every_base() {
        for marking in ["tabby", "mackerel", "classic", "spotted", "ticked"] {
            for layers in [json!({"marking": marking}), json!({"marking": marking, "points": false})] {
                let c = on(&b, json!({}), layers);
                assert_ne!(c.stripe, c.fur, "{marking} on {}", b.id);
            }
        }
    }
}
