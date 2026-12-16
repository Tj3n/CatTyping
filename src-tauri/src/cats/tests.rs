use super::migrate::migrate;
use super::store::{read_cats, save_cats_to, unique_id, unique_name};
use super::validate::sanitize_and_validate_cat;
use super::*;
use crate::config::{AppSettings, COAT_SKIN};
use std::fs;

/// A `cats.json` that can't be read shows no skins; saving over it would lose them for good.
#[test]
fn a_broken_cats_json_is_never_overwritten() {
    let path = std::env::temp_dir().join(format!("cattyping-broken-{}.json", std::process::id()));
    let skin = builtin_cats().remove(0);
    let _ = fs::remove_file(&path);
    save_cats_to(&path, std::slice::from_ref(&skin)).unwrap();
    assert_eq!(read_cats(&path).unwrap().len(), 1, "a first save makes the file");
    for broken in ["[{\"id\": \"mine\",", r##"[{"id":"mine","name":"Mine","furColor":"#111111","coat3dStyle":{"points":"yes"}}]"##] {
        fs::write(&path, broken).unwrap();
        let err = save_cats_to(&path, std::slice::from_ref(&skin)).unwrap_err();
        assert!(err.contains("cats.json"), "{err}");
        assert_eq!(fs::read_to_string(&path).unwrap(), broken);
    }
    fs::remove_file(&path).unwrap();
}

#[test]
fn tail_bands_round_trips_as_camel_case() {
    let cat: CatSkinConfig =
        serde_json::from_value(serde_json::json!({ "id": "x", "name": "x", "furColor": "#9a9ca1", "tailBands": true })).unwrap();
    assert_eq!(cat.tail_bands, Some(true));
    assert_eq!(serde_json::to_value(&cat).unwrap()["tailBands"], serde_json::json!(true));
}

#[test]
fn validates_colors_and_clamps_contour_fields() {
    let mut cat = builtin_cats().remove(0);
    cat.id = "tibetan-fox".to_string();
    cat.face_shape = Some("SQUARE".to_string());
    cat.ear_shape = Some("Floppy".to_string());
    cat.pupil_shape = Some("SLIT".to_string());
    cat.nose_shape = Some("Wide".to_string());
    cat.mouth_shape = Some("BLEP".to_string());
    cat.eyebrow_style = Some("Bold".to_string());
    cat.right_eye_color_top = Some("#2c7be5".to_string());
    cat.eyebrow_color = Some("#fff7e8".to_string());
    cat.head_width = Some(2.5);
    cat.jaw_squareness = Some(1.4);
    cat.ear_scale = Some(0.1);
    cat.ear_spacing = Some(2.0);
    cat.ear_tilt = Some(1.5);
    cat.eye_squint = Some(0.95);
    cat.eye_scale = Some(3.0);
    cat.eye_aspect = Some(0.1);
    cat.eye_spacing = Some(2.0);
    cat.eye_offset_y = Some(-5.0);
    cat.eye_tilt = Some(2.0);
    cat.pupil_scale = Some(0.1);
    cat.nose_scale = Some(3.0);
    cat.mouth_scale = Some(0.1);
    cat.whisker_length = Some(-1.0);
    cat.blush_scale = Some(4.0);
    cat.body_chubbiness = Some(2.0);
    cat.motion_style = Some(" LIVELY ".to_string());
    sanitize_and_validate_cat(&mut cat).expect("valid custom cat should pass");
    assert_eq!(cat.face_shape.as_deref(), Some("square"));
    assert_eq!(cat.ear_shape.as_deref(), Some("floppy"));
    assert_eq!(cat.pupil_shape.as_deref(), Some("slit"));
    assert_eq!(cat.nose_shape.as_deref(), Some("wide"));
    assert_eq!(cat.mouth_shape.as_deref(), Some("blep"));
    assert_eq!(cat.eyebrow_style.as_deref(), Some("thick"));
    assert_eq!(cat.head_width, Some(1.32));
    assert_eq!(cat.jaw_squareness, Some(1.0));
    assert_eq!(cat.ear_scale, Some(0.55));
    assert_eq!(cat.ear_spacing, Some(1.35));
    assert_eq!(cat.ear_tilt, Some(0.65));
    assert_eq!(cat.eye_squint, Some(0.75));
    assert_eq!(cat.eye_scale, Some(1.45));
    assert_eq!(cat.eye_aspect, Some(0.60));
    assert_eq!(cat.eye_spacing, Some(1.35));
    assert_eq!(cat.eye_offset_y, Some(-1.0));
    assert_eq!(cat.eye_tilt, Some(0.50));
    assert_eq!(cat.pupil_scale, Some(0.40));
    assert_eq!(cat.nose_scale, Some(1.80));
    assert_eq!(cat.mouth_scale, Some(0.55));
    assert_eq!(cat.whisker_length, Some(0.0));
    assert_eq!(cat.blush_scale, Some(1.60));
    assert_eq!(cat.body_chubbiness, Some(1.25));
    assert_eq!(cat.motion_style.as_deref(), Some("lively"));
    cat.motion_style = Some("wiggly".to_string());
    sanitize_and_validate_cat(&mut cat).expect("unknown motion style is dropped, not rejected");
    assert_eq!(cat.motion_style, None);

    cat.fur_color = "not-a-color".to_string();
    assert!(sanitize_and_validate_cat(&mut cat).is_err());
}

fn custom(id: &str, name: &str) -> CatSkinConfig {
    let mut cat = builtin_cats().remove(0);
    cat.id = id.to_string();
    cat.name = name.to_string();
    cat.builtin = false;
    cat
}

#[test]
fn unique_name_suffixes() {
    let customs = [custom("custom", "Custom"), custom("custom-1", "custom (1)")];
    assert_eq!(unique_name("Custom", &customs, None), "Custom (2)");
    assert_eq!(unique_name(" Tiger ", &customs, None), "Tiger");
    assert_eq!(unique_name("CUSTOM", &customs, Some("custom")), "CUSTOM");
}

#[test]
fn rename_to_own_name_keeps_it() {
    let mut customs = vec![custom("custom", "custom"), custom("tiger", "Tiger")];
    let renamed = rename_custom(&mut customs, "custom", " Custom ").unwrap();
    assert_eq!((renamed.id.as_str(), renamed.name.as_str()), ("custom", "Custom"));
    let renamed = rename_custom(&mut customs, "custom", "tiger").unwrap();
    assert_eq!((renamed.id.as_str(), renamed.name.as_str()), ("custom", "tiger (1)"));
    assert!(rename_custom(&mut customs, "custom", "  ").is_err());
    assert!(rename_custom(&mut customs, "custom", &"x".repeat(25)).is_err());
    assert!(rename_custom(&mut customs, "black", "Kuro").is_err());
}

#[test]
fn unique_id_avoids_builtins_and_coats() {
    assert_eq!(unique_id("Black", &[]), "black-2");
    assert_eq!(unique_id("Tuxedo", &[]), "tuxedo-2");
    assert_eq!(unique_id("Skin", &[]), "skin-2");
    assert_eq!(unique_id("Orange", &[]), "orange-2");
    assert_eq!(unique_id("Tiger", &[custom("tiger", "x"), custom("tiger-2", "y")]), "tiger-3");
    let long = unique_id(&"a".repeat(50), &[custom(&"a".repeat(32), "x")]);
    assert_eq!(sanitize_cat_id(&long), long, "a reload keeps the id");
}

#[test]
fn save_custom_names_new_skins_and_saves_over_in_place() {
    let mut customs = Vec::new();
    let mut cat = custom("", "");
    cat.fur_color = "#123456".to_string();
    let first = save_custom(&mut customs, cat.clone(), None).unwrap();
    let second = save_custom(&mut customs, cat.clone(), None).unwrap();
    assert_eq!((first.id.as_str(), first.name.as_str()), ("custom", "Custom"));
    assert_eq!((second.id.as_str(), second.name.as_str()), ("custom-1", "Custom (1)"));
    let mut named = cat.clone();
    named.id = "bengal-tiger".to_string();
    named.name = "Tiger".to_string();
    assert_eq!(save_custom(&mut customs, named, None).unwrap().id, "bengal-tiger");

    cat.fur_color = "#abcdef".to_string();
    let over = save_custom(&mut customs, cat, Some("custom")).unwrap();
    assert_eq!((over.id.as_str(), over.name.as_str()), ("custom", "Custom"));
    assert_eq!(customs.len(), 3);
    assert_eq!(customs[0].fur_color, "#abcdef");
}

#[test]
fn delete_showing_custom_falls_back_to_tuxedo() {
    let mut customs = vec![custom("tiger", "Tiger")];
    let mut s = AppSettings { cat_breed: "tiger".to_string(), coat_3d: COAT_SKIN.to_string(), ..Default::default() };
    assert!(delete_custom(&mut customs, &mut s, "black").is_err());
    delete_custom(&mut customs, &mut s, "tiger").unwrap();
    assert!(customs.is_empty());
    assert_eq!((s.coat_3d.as_str(), s.cat_breed.as_str()), ("tuxedo", "black"));
}

#[test]
fn migration_renames_builtin_override() {
    let mut customs = vec![custom("black", "My black"), custom("tiger", "Tiger")];
    let mut s = AppSettings { cat_breed: "black".to_string(), ..Default::default() };
    assert!(migrate(&mut customs, &mut s));
    assert_eq!((customs[0].id.as_str(), customs[0].name.as_str()), ("black-custom", "My black"));
    assert_eq!(s.cat_breed, "black-custom");
    assert!(!migrate(&mut customs, &mut s), "a second run changes nothing");
}

#[test]
fn migration_gives_skins_with_old_chinese_names_english_ones() {
    let mut customs = vec![custom("black-custom", "小黑猫"), custom("black", "奶牛猫"), custom("mine", "Mine")];
    let mut s = AppSettings::default();
    assert!(migrate(&mut customs, &mut s));
    let names: Vec<(&str, &str)> = customs.iter().map(|c| (c.id.as_str(), c.name.as_str())).collect();
    assert_eq!(names, [("black-custom", "Black Cat (custom)"), ("black-custom-2", "Tuxedo (custom)"), ("mine", "Mine")]);
    assert!(!migrate(&mut customs, &mut s), "a second run changes nothing");
}

#[test]
fn migration_keeps_the_name_tag_of_a_renamed_override() {
    let mut customs = vec![custom("black", "My black")];
    let mut s = AppSettings { cat_breed: "black".to_string(), ..Default::default() };
    let tag = crate::config::CatNameTagEntry { hidden: false, name: "Mochi".to_string(), material: "gold".to_string() };
    s.cat_name_tags.insert("black".to_string(), tag);
    assert!(migrate(&mut customs, &mut s));
    assert_eq!(s.cat_name_tags[crate::config::NAME_TAG_KEY].name, "Mochi");
    assert!(s.cat_name_tags.contains_key("black"), "other keys stay for the TS side");
}

#[test]
fn migration_turns_coat_tweaks_into_skins() {
    let tweak = |ear: &str, eye: &str| Coat3dColors {
        ear_color: ear.to_string(),
        eye_color: eye.to_string(),
        ..Default::default()
    };
    let mut customs = Vec::new();
    let mut s = AppSettings { coat_3d: "orange".to_string(), ..Default::default() };
    s.coat_3d_colors.insert("orange".to_string(), tweak("#111111", ""));
    s.coat_3d_colors.insert("tabby".to_string(), tweak("", "#222222"));
    assert!(migrate(&mut customs, &mut s));
    let names: Vec<&str> = customs.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["Orange tabby (custom)", "Brown tabby (custom)"]);
    let orange = &customs[0];
    assert_eq!(orange.coat3d.as_deref(), Some("orange"));
    assert_eq!(orange.coat3d_colors, Some(tweak("#111111", "")));
    assert_eq!(customs[1].coat3d_colors, Some(tweak("", "#222222")));
    assert!(customs.iter().all(|c| !c.builtin && c.emoji.is_none()));
    assert_eq!((s.coat_3d.as_str(), s.cat_breed.as_str()), (COAT_SKIN, orange.id.as_str()));
    assert!(s.coat_3d_colors.is_empty());
    let mut again = customs.clone();
    sanitize_and_validate_cat(&mut again[0]).expect("a migrated skin is valid");
    assert!(!migrate(&mut customs, &mut s), "a second run changes nothing");
}

#[test]
fn old_cats_json_without_new_fields_loads() {
    let old = r##"[{ "id": "tiger", "name": "Tiger", "furColor": "#f49235" }]"##;
    let cats: Vec<CatSkinConfig> = serde_json::from_str(old).unwrap();
    assert_eq!((cats[0].coat3d.as_ref(), cats[0].coat3d_colors.as_ref()), (None, None));
    let saved = serde_json::to_value(&cats[0]).unwrap();
    assert!(saved.get("coat3d").is_none() && saved.get("coat3dColors").is_none());

    let mut cat = cats[0].clone();
    cat.coat3d = Some("Black-Gold".to_string());
    cat.coat3d_colors = Some(Coat3dColors { eye_color: "#ABC".to_string(), ..Default::default() });
    sanitize_and_validate_cat(&mut cat).unwrap();
    assert_eq!(cat.coat3d.as_deref(), Some("black-green"));
    let saved = serde_json::to_value(&cat).unwrap();
    assert_eq!(saved["coat3d"], "black-green");
    assert_eq!(saved["coat3dColors"]["eyeColor"], "#aabbcc");
    cat.coat3d = Some("dragon".to_string());
    assert!(sanitize_and_validate_cat(&mut cat).is_err());
    cat.coat3d = None;
    sanitize_and_validate_cat(&mut cat).unwrap();
    assert!(cat.coat3d_colors.is_some(), "a drawn skin keeps its tweaks");
}

fn layers(v: serde_json::Value) -> CoatLayers {
    serde_json::from_value(v).unwrap()
}

#[test]
fn unknown_layers_are_refused() {
    let mut cat = custom("mine", "Mine");
    cat.coat3d_style = Some(layers(serde_json::json!({ "marking": "zebra" })));
    let err = sanitize_and_validate_cat(&mut cat).unwrap_err();
    assert!(err.contains("zebra") && err.contains("mackerel") && err.contains("calico"), "{err}");
    cat.coat3d_style = Some(layers(serde_json::json!({ "marking": "ticked", "markingOpacity": 7.0 })));
    sanitize_and_validate_cat(&mut cat).unwrap();
    assert_eq!(serde_json::to_value(&cat).unwrap()["coat3dStyle"], serde_json::json!({ "marking": "ticked", "markingOpacity": 1.0 }));
    cat.coat3d_style = Some(CoatLayers::default());
    sanitize_and_validate_cat(&mut cat).unwrap();
    assert!(serde_json::to_value(&cat).unwrap().get("coat3dStyle").is_none(), "an empty style is not saved");
}

#[test]
fn layer_changes_merge_onto_the_old_ones() {
    let old = layers(serde_json::json!({ "marking": "classic", "chest": "cow" }));
    let change = |v: serde_json::Value| merge_layers(&old, v.as_object().unwrap());
    assert_eq!(change(serde_json::json!({ "chest": null, "points": true })).unwrap(), layers(serde_json::json!({ "marking": "classic", "points": true })));
    for bad in [serde_json::json!({ "stripes": true }), serde_json::json!({ "face": "mask" }), serde_json::json!({ "points": "yes" }), serde_json::json!({ "markingOpacity": "half" })] {
        assert!(change(bad.clone()).is_err(), "{bad}");
    }
}

#[test]
fn an_old_cats_json_loads_unchanged() {
    let mut old = custom("mine", "Mine");
    old.coat3d = Some("orange".to_string());
    old.coat3d_colors = Some(Coat3dColors { eye_color: "#aabbcc".to_string(), ..Default::default() });
    let saved = serde_json::to_value(&old).unwrap();
    assert!(saved.get("coat3dStyle").is_none());
    assert_eq!(saved["coat3dColors"], serde_json::json!({ "eyeColor": "#aabbcc" }));
    let mut cat: CatSkinConfig = serde_json::from_value(saved.clone()).unwrap();
    sanitize_and_validate_cat(&mut cat).unwrap();
    assert_eq!(serde_json::to_value(&cat).unwrap(), saved);
}

#[test]
fn a_new_base_coat_clears_tweaks() {
    let mut cat = custom("mine", "Mine");
    cat.coat3d = Some("orange".to_string());
    cat.coat3d_colors = Some(Coat3dColors { tail_color: "#111111".to_string(), ..Default::default() });
    cat.coat3d_style = Some(layers(serde_json::json!({ "chest": "cow" })));
    let patch = |v: serde_json::Value| apply_patch(&cat, v.as_object().unwrap()).unwrap();
    for moved in [patch(serde_json::json!({ "coat3d": "white" })), patch(serde_json::json!({ "coat3d": null }))] {
        assert_eq!((moved.coat3d_colors, moved.coat3d_style), (None, None));
    }
    let moved = patch(serde_json::json!({ "coat3d": "white", "coat3dColors": { "eyeColor": "#222222" } }));
    assert_eq!(moved.coat3d_colors.unwrap().eye_color, "#222222");
    assert_eq!(moved.coat3d_style, None);
    let same = patch(serde_json::json!({ "coat3d": "Orange", "name": "Other" }));
    assert_eq!((same.coat3d_colors, same.coat3d_style), (cat.coat3d_colors.clone(), cat.coat3d_style.clone()));
    assert!(apply_patch(&cat, serde_json::json!({ "coat3dStyle": { "stripes": 1 } }).as_object().unwrap()).is_err());
}

#[test]
fn drawn_colours_under_tweaks_are_refused() {
    let mut cat = custom("mine", "Mine");
    cat.coat3d_colors = Some(Coat3dColors { body_color: "#111111".to_string(), ..Default::default() });
    for patch in [serde_json::json!({ "furColor": "#222222" }), serde_json::json!({ "pattern": "tabby" })] {
        let err = apply_patch(&cat, patch.as_object().unwrap()).unwrap_err();
        assert!(err.contains("coat3dColors") && err.contains("coat3dStyle") && err.contains("null"), "{err}");
    }
    let clear = serde_json::json!({ "furColor": "#222222", "coat3dColors": null, "coat3dStyle": null });
    assert_eq!(apply_patch(&cat, clear.as_object().unwrap()).unwrap().fur_color, "#222222");
    cat.coat3d_colors = None;
    assert!(apply_patch(&cat, serde_json::json!({ "furColor": "#222222" }).as_object().unwrap()).is_ok());
}
