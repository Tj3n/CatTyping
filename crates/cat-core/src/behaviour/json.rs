//! Timeline / webview event JSON as CoreEvents. Input may come from a
//! webview, so nothing here panics: a missing number is 0, a missing bool false, an unknown event nothing.
use super::{BehaviourSettings, Gaze, IdleScene, MusicBox, PeekEdge, PetCommand, TailKeyMode};
use crate::input::{Button, CoreEvent};
use crate::looks::{CoatLayers, NameTagConfig};
use crate::skins::{Coat3dColors, SkinConfig};
use serde_json::Value;

fn button(v: &Value) -> Button {
    match v.as_str() {
        Some("left") => Button::Left,
        Some("right") => Button::Right,
        Some("middle") => Button::Middle,
        _ => Button::Other,
    }
}

fn edge(v: &Value) -> PeekEdge {
    match v.as_str() {
        Some("left") => PeekEdge::Left,
        Some("right") => PeekEdge::Right,
        _ => PeekEdge::None,
    }
}

/// A settings event (Cat3dSettings plus optional reducedMotion) over `base`: a missing field keeps base's value.
pub fn settings_from_json(e: &Value, base: &BehaviourSettings) -> BehaviourSettings {
    let b = |k: &str, d: bool| e[k].as_bool().unwrap_or(d);
    let has = |k: &str| e.get(k).is_some();
    BehaviourSettings {
        key_labels: b("keyLabels", base.key_labels),
        white_keyboard: b("whiteKeyboard", base.white_keyboard),
        gaze: match e["gaze"].as_str() {
            Some("window") => Gaze::Window,
            Some(_) => Gaze::Screen,
            None => base.gaze,
        },
        fps_cap: e["fpsCap"].as_f64().map_or(base.fps_cap, |n| n as u32),
        tail_key_mode: match e["tailKeyMode"].as_str() {
            Some("off") => TailKeyMode::Off,
            Some(_) => TailKeyMode::Smart,
            None => base.tail_key_mode,
        },
        use_mouse: b("useMouse", base.use_mouse),
        breed_id: e["breedId"].as_str().map_or_else(|| base.breed_id.clone(), String::from),
        skin: if has("skin") {
            (!e["skin"].is_null()).then(|| Box::new(SkinConfig::from_json(&e["skin"])))
        } else {
            base.skin.clone()
        },
        coat3d: e["coat3d"].as_str().map_or_else(|| base.coat3d.clone(), String::from),
        colors3d: if has("colors3d") { Coat3dColors::from_json(&e["colors3d"]) } else { base.colors3d.clone() },
        style3d: if has("style3d") { CoatLayers::from_json(&e["style3d"]) } else { base.style3d.clone() },
        reduced_motion: b("reducedMotion", base.reduced_motion),
        hat: e["hat"].as_str().map_or_else(|| base.hat.clone(), String::from),
        tail_ribbon: b("tailRibbon", base.tail_ribbon),
        slack_off: b("slackOff", base.slack_off),
        slack_off_minutes: e["slackOffMinutes"].as_u64().map_or(base.slack_off_minutes, |m| m as u32),
        music_box: b("musicBox", base.music_box),
        music_box_type: if has("musicBoxType") { e["musicBoxType"].as_str().and_then(MusicBox::from_id) } else { base.music_box_type },
        ..base.clone()
    }
}

/// One event as CoreEvents (an interaction may be two); an unknown or missing `ev` gives none.
pub fn events_from_json(e: &Value, base: &BehaviourSettings) -> Vec<CoreEvent> {
    let f = |k: &str| e[k].as_f64().unwrap_or(0.0);
    let b = |k: &str| e[k].as_bool().unwrap_or(false);
    let one = |ev: CoreEvent| vec![ev];
    match e["ev"].as_str().unwrap_or("") {
        "keyDown" => one(CoreEvent::Key { vk: f("vk") as u32, down: true, repeat: b("repeat") }),
        "keyUp" => one(CoreEvent::Key { vk: f("vk") as u32, down: false, repeat: false }),
        "mouseMove" => one(CoreEvent::MouseMove { x: f("x"), y: f("y") }),
        "mouseDown" => one(CoreEvent::Button { button: button(&e["button"]), down: true }),
        "mouseUp" => one(CoreEvent::Button { button: button(&e["button"]), down: false }),
        "wheel" => one(CoreEvent::Wheel { dy: f("delta") as i16, glass: f("glass") as i8, still: b("still") }),
        "cursor" => one(CoreEvent::Cursor { rel_x: f("relX"), rel_y: f("relY"), over_cat: b("overCat") }),
        "catTap" => one(CoreEvent::CatTap { rel_x: f("relX"), rel_y: f("relY") }),
        "interaction" => PetCommand::from_interaction(&e["event"]),
        "tailPat" => one(CoreEvent::Pet(PetCommand::TailPat)),
        "groove" => one(CoreEvent::Groove { ms: f("ms") }),
        "music" => one(CoreEvent::Music(b("on"))),
        "playScene" => e["scene"].as_str().and_then(IdleScene::from_id).map(CoreEvent::PlayScene).into_iter().collect(),
        "privacyTyping" => one(CoreEvent::PrivacyTyping),
        "privacy" => one(CoreEvent::Privacy(b("on"))),
        "pause" => one(CoreEvent::Pause(b("on"))),
        "drag" => one(CoreEvent::Drag { on: b("on") }),
        "dragVelocity" => one(CoreEvent::DragVelocity { vx: f("vx"), vy: f("vy") }),
        "peekEdge" => one(CoreEvent::PeekEdge(edge(&e["edge"]))),
        "peekPreview" => one(CoreEvent::PeekPreview(edge(&e["edge"]))),
        "leftMouse" => one(CoreEvent::LeftMouse(b("on"))),
        "collar" => one(CoreEvent::NameTag(Box::new(NameTagConfig { enabled: b("on"), ..Default::default() }))),
        "nameTag" => one(CoreEvent::NameTag(Box::new(NameTagConfig::from_json(&e["config"])))),
        "settings" => one(CoreEvent::Settings(Box::new(settings_from_json(e, base)))),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn settings_of(ev: Vec<CoreEvent>) -> BehaviourSettings {
        match ev.as_slice() {
            [CoreEvent::Settings(s)] => (**s).clone(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn webview_settings_with_and_without_a_skin() {
        let base = BehaviourSettings { stage_w: 500.0, ..Default::default() };
        let e = json!({"ev": "settings", "keyLabels": false, "whiteKeyboard": true, "gaze": "window", "fpsCap": 30,
            "tailKeyMode": "off", "useMouse": false, "breedId": "ragdoll", "skin": null, "coat3d": "tabby",
            "colors3d": {"eyeColor": "#00ff00"}, "slackOff": true, "slackOffMinutes": 10, "reducedMotion": true});
        let s = settings_of(events_from_json(&e, &base));
        assert!(!s.key_labels && !s.use_mouse && s.white_keyboard && s.slack_off && s.reduced_motion);
        assert_eq!(s.slack_off_minutes, 10);
        assert_eq!((s.gaze, s.fps_cap, s.tail_key_mode), (Gaze::Window, 30, TailKeyMode::Off));
        assert_eq!((s.breed_id.as_str(), s.coat3d.as_str()), ("ragdoll", "tabby"));
        assert_eq!(s.skin, None);
        assert_eq!(s.colors3d.eye_color.as_deref(), Some("#00ff00"));
        assert_eq!(s.stage_w, 500.0, "the stage comes from base");

        let e = json!({"ev": "settings", "skin": {"id": "mine", "furColor": "#123456"}});
        let s = settings_of(events_from_json(&e, &s));
        let skin = s.skin.as_deref().unwrap();
        assert_eq!((skin.id.as_str(), skin.fur_color.as_deref()), ("mine", Some("#123456")));
        // Everything the event leaves out keeps the previous settings.
        assert!(!s.key_labels && s.slack_off && s.slack_off_minutes == 10 && s.reduced_motion);
        assert_eq!((s.gaze, s.fps_cap, s.coat3d.as_str()), (Gaze::Window, 30, "tabby"));
        assert_eq!(s.colors3d.eye_color.as_deref(), Some("#00ff00"));
    }

    #[test]
    fn style_and_new_colours_are_read() {
        let e = json!({"ev": "settings", "coat3d": "orange", "colors3d": {"bodyColor": "#ABCDEF", "leftEyeColor": "#abc"},
            "style3d": {"marking": "classic", "points": true, "markingOpacity": 0.4}});
        let s = settings_of(events_from_json(&e, &BehaviourSettings::default()));
        assert_eq!((s.colors3d.body_color.as_deref(), s.colors3d.left_eye_color.as_deref()), (Some("#abcdef"), Some("#aabbcc")));
        assert_eq!((s.style3d.marking.as_deref(), s.style3d.points, s.style3d.marking_opacity), (Some("classic"), Some(true), Some(0.4)));
        // An event without them keeps them; an empty one clears them.
        let kept = settings_of(events_from_json(&json!({"ev": "settings"}), &s));
        assert_eq!((&kept.colors3d, &kept.style3d), (&s.colors3d, &s.style3d));
        let cleared = settings_of(events_from_json(&json!({"ev": "settings", "colors3d": {}, "style3d": {}}), &s));
        assert_eq!((cleared.colors3d, cleared.style3d), Default::default());
    }

    /// cats.json can be edited by hand: what the painter cannot draw counts as unset.
    #[test]
    fn bad_saved_values_are_ignored() {
        let e = json!({"ev": "settings", "colors3d": {"bodyColor": "red", "tailColor": 7, "pawColor": "#12"},
            "style3d": {"marking": "zebra", "chest": 3, "points": "yes", "markingOpacity": 7, "patchesOpacity": -1, "pointsOpacity": "half"}});
        let s = settings_of(events_from_json(&e, &BehaviourSettings::default()));
        assert_eq!(s.colors3d, Coat3dColors::default());
        assert_eq!(s.style3d, CoatLayers { marking_opacity: Some(1.0), patches_opacity: Some(0.05), ..Default::default() });
    }

    /// A skin drawn from scratch wears the user's colours too; without an accent it keeps its own.
    #[test]
    fn a_drawn_skin_takes_tweaks_and_accent() {
        use crate::behaviour::{CatCore, ModelCall, ModelProbe, Opt};
        use crate::looks::{CoatStyle, ColorKey};
        struct NoHit;
        impl ModelProbe for NoHit {
            fn over_head(&self, _: f64, _: f64) -> bool { false }
            fn over_pet(&self, _: f64, _: f64) -> bool { false }
            fn over_body(&self, _: f64, _: f64) -> bool { false }
            fn over_collar(&self, _: f64, _: f64) -> bool { false }
        }
        let opts = |e: Value| -> Vec<Opt> {
            let base = BehaviourSettings::default();
            let mut core = CatCore::new(&base, 1, 12, 0.0);
            let ev = events_from_json(&e, &base).remove(0);
            core.handle(ev, 16.0, &NoHit).calls.into_iter().flat_map(|c| if let ModelCall::SetOptions(o) = c { o } else { vec![] }).collect()
        };
        let skin = json!({"id": "mine", "furColor": "#123456", "accentColor": "#445566"});
        let sent = opts(json!({"ev": "settings", "skin": skin, "coat3d": "", "colors3d": {"accentColor": "#8fa08a", "tailColor": "#010203"}, "style3d": {"chest": "van"}}));
        assert!(sent.contains(&Opt::Color(ColorKey::Accent, "#8fa08a".into())));
        let layers = CoatLayers { chest: Some("van".into()), ..Default::default() };
        let colors = Coat3dColors { accent_color: Some("#8fa08a".into()), tail_color: Some("#010203".into()), ..Default::default() };
        assert!(sent.contains(&Opt::Style(Box::new(CoatStyle { layers, colors: colors.clone() }))));
        assert!(opts(json!({"ev": "settings", "skin": skin})).contains(&Opt::Color(ColorKey::Accent, "#445566".into())));
        // The mouse chips follow.
        let s = BehaviourSettings { skin: Some(Box::new(SkinConfig::from_json(&skin))), colors3d: colors, ..Default::default() };
        assert_eq!(s.chip_colors().left, "#8fa08a");
        assert_eq!(BehaviourSettings { colors3d: Default::default(), ..s }.chip_colors().left, "#445566");
    }

    #[test]
    fn name_tag_event() {
        let e = json!({"ev": "nameTag", "config": {"enabled": true, "name": "Mochi", "strap": "blue", "withBell": false}});
        match events_from_json(&e, &BehaviourSettings::default()).as_slice() {
            [CoreEvent::NameTag(c)] => {
                assert!(c.enabled && !c.with_bell);
                assert_eq!((c.name.as_str(), c.strap.as_str(), c.material.as_str()), ("Mochi", "blue", "silver"));
                assert_eq!(c.collar_enabled, None);
                assert!(!c.scarf);
            }
            other => panic!("{other:?}"),
        }
        // K62: the scarf, in the Siamese grey.
        let e = json!({"ev": "nameTag", "config": {"enabled": false, "collarEnabled": false, "scarf": true, "strap": "grey"}});
        match events_from_json(&e, &BehaviourSettings::default()).as_slice() {
            [CoreEvent::NameTag(c)] => {
                assert!(c.scarf && !c.collar_active());
                assert_eq!(c.strap_colors().0, "#7d8592");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn unknown_and_malformed_events_do_not_panic() {
        let base = BehaviourSettings::default();
        assert!(events_from_json(&json!({"ev": "nope"}), &base).is_empty());
        assert!(events_from_json(&json!({}), &base).is_empty());
        assert!(events_from_json(&json!(42), &base).is_empty());
        match events_from_json(&json!({"ev": "keyDown"}), &base).as_slice() {
            [CoreEvent::Key { vk: 0, down: true, repeat: false }] => {}
            other => panic!("{other:?}"),
        }
        for ev in ["mouseDown", "wheel", "cursor", "interaction", "peekEdge", "nameTag", "settings"] {
            events_from_json(&json!({"ev": ev, "delta": "x", "event": 3, "config": [], "skin": 1}), &base);
        }
    }
}
