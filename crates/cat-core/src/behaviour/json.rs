//! Timeline / webview event JSON (the shapes of the behaviour parity fixtures) as CoreEvents. Input may come from a
//! webview, so nothing here panics: a missing number is 0, a missing bool false, an unknown event nothing.
use super::{BehaviourSettings, Gaze, PeekEdge, PetCommand, TailKeyMode};
use crate::input::{Button, CoreEvent};
use crate::looks::NameTagConfig;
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
        breed_id: e["breedId"].as_str().map_or_else(|| base.breed_id.clone(), String::from),
        skin: if has("skin") {
            (!e["skin"].is_null()).then(|| Box::new(SkinConfig::from_json(&e["skin"])))
        } else {
            base.skin.clone()
        },
        coat3d: e["coat3d"].as_str().map_or_else(|| base.coat3d.clone(), String::from),
        colors3d: if has("colors3d") {
            let c = &e["colors3d"];
            let s = |k: &str| c[k].as_str().map(String::from);
            Coat3dColors {
                arm_color: s("armColor"),
                paw_color: s("pawColor"),
                eye_color: s("eyeColor"),
                right_eye_color: s("rightEyeColor"),
                ear_color: s("earColor"),
                inner_ear_color: s("innerEarColor"),
                accent_color: s("accentColor"),
            }
        } else {
            base.colors3d.clone()
        },
        reduced_motion: b("reducedMotion", base.reduced_motion),
        hat: e["hat"].as_str().map_or_else(|| base.hat.clone(), String::from),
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
            "tailKeyMode": "off", "breedId": "ragdoll", "skin": null, "coat3d": "tabby",
            "colors3d": {"eyeColor": "#00ff00"}, "reducedMotion": true});
        let s = settings_of(events_from_json(&e, &base));
        assert!(!s.key_labels && s.white_keyboard && s.reduced_motion);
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
        assert!(!s.key_labels && s.reduced_motion);
        assert_eq!((s.gaze, s.fps_cap, s.coat3d.as_str()), (Gaze::Window, 30, "tabby"));
        assert_eq!(s.colors3d.eye_color.as_deref(), Some("#00ff00"));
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
