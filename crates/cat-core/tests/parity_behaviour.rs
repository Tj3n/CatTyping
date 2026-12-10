//! Behaviour parity (docs/wgpu-port.md P2.1): replays the inputs of every trace in fixtures/behaviour (written by
//! scripts/parity/behaviour.mjs from the JS adapter, cat3dEngine.ts) through CatCore and compares the model calls.
use cat_core::behaviour::{
    BehaviourSettings, CatCore, Effects, Gaze, IdleScene, ModelCall, ModelProbe, Mood, Opt, PeekEdge,
    PetCommand, Sound, TailKeyMode,
};
use cat_core::input::{Button, CoreEvent};
use cat_core::looks::CustomCoat;
use cat_core::skins::{Coat3dColors, SkinConfig};
use serde_json::{json, Value};
use std::path::PathBuf;

/// The fake hit shapes of scripts/parity/lib/env.mjs.
pub struct FakeProbe;

impl ModelProbe for FakeProbe {
    fn over_head(&self, x: f64, y: f64) -> bool {
        (x / 0.32).powi(2) + ((y + 0.3) / 0.28).powi(2) <= 1.0
    }
    fn over_body(&self, x: f64, y: f64) -> bool {
        x.abs() <= 0.3 && (0.0..=0.45).contains(&y)
    }
    fn over_pet(&self, x: f64, y: f64) -> bool {
        self.over_head(x, y) || self.over_body(x, y)
    }
    fn over_collar(&self, x: f64, y: f64) -> bool {
        x.abs() <= 0.12 && (-0.05..=0.03).contains(&y)
    }
}

fn num(v: f64) -> Value {
    if v.is_finite() {
        json!(v)
    } else {
        Value::Null
    }
}

/// A call as the harness's recording handle logs it.
fn call_json(c: &ModelCall) -> (&'static str, Value) {
    match c {
        ModelCall::SetInput { keys, buttons, tail } => {
            let buttons: Vec<_> = buttons.iter().map(|b| button_name(*b)).collect();
            ("setInput", json!([keys, buttons, tail]))
        }
        ModelCall::SetOptions(opts) => {
            let mut m = serde_json::Map::new();
            for o in opts {
                if let Opt::Collar(c) = o {
                    m.insert("collarBand".into(), c.band().map_or(json!(null), |(color, edge)| json!({ "color": color, "edge": edge })));
                }
                let (k, v) = match o {
                    Opt::ShowKeyboard(b) => ("showKeyboard", json!(b)),
                    Opt::ShowMouse(b) => ("showMouse", json!(b)),
                    Opt::ShowTail(b) => ("showTail", json!(b)),
                    Opt::KeyLabels(b) => ("keyLabels", json!(b)),
                    Opt::BoardColor(s) => ("boardColor", json!(s)),
                    Opt::FpsCap(n) => ("fpsCap", json!(n)),
                    Opt::Everywhere(b) => ("everywhere", json!(b)),
                    Opt::SleepMs(ms) => ("sleepMs", num(*ms)),
                    Opt::LeftMouse(b) => ("leftMouse", json!(b)),
                    Opt::Collar(c) => ("collarPaint", json!(c.on)),
                    Opt::Coat(id) => ("coat", json!(id)),
                    Opt::CustomCoat(c) => ("customCoat", custom_coat_json(c)),
                    Opt::Color(k, v) => (k.name(), json!(v)),
                    Opt::MouseBodyColor(v) => ("mouseBodyColor", json!(v)),
                    Opt::CapLetters(b) => ("capLetters", json!(b)),
                };
                m.insert(k.into(), v);
            }
            ("setOptions", json!([m]))
        }
        ModelCall::LookAt { x, y } => ("lookAt", json!([x, y])),
        ModelCall::PointerMoved { x, y } => ("pointerMoved", json!([x, y])),
        ModelCall::MouseMoved => ("mouseMoved", json!([])),
        ModelCall::Wheel { delta, glass, still } => ("wheel", json!([delta, glass, still])),
        ModelCall::ReleasePet => ("releasePet", json!([])),
        ModelCall::SetSecure(b) => ("setSecure", json!([b])),
        ModelCall::Pause(b) => ("pause", json!([b])),
        ModelCall::Stare => ("stare", json!([])),
        ModelCall::FastForwardToSleep => ("fastForwardToSleep", json!([])),
        ModelCall::Pet { ms, side } => ("pet", side.map_or(json!([ms]), |s| json!([ms, s]))),
        ModelCall::Wake => ("wake", json!([])),
        ModelCall::PlayAct(a) => ("playAct", json!([a.name()])),
        ModelCall::MouseChip { button, bg, fg } => ("mouseChip", json!([button_name(*button), bg, fg])),
        ModelCall::SetMood { mood, ms } => {
            let m = mood.map(Mood::name);
            ("setMood", ms.map_or(json!([m]), |ms| json!([m, ms])))
        }
        ModelCall::IdleScene(s) => (
            "idleScene",
            match s {
                None => json!([null]),
                Some((IdleScene::Butterfly, len)) => json!(["butterfly", len]),
                Some((IdleScene::Keyboard, len)) => json!(["keyboard", len]),
            },
        ),
    }
}

/// Cat3dCustomCoat as the JS object: an absent colour is an absent key.
fn custom_coat_json(c: &CustomCoat) -> Value {
    let mut m = serde_json::Map::new();
    let mut put = |k: &str, v: Option<Value>| {
        if let Some(v) = v {
            m.insert(k.into(), v);
        }
    };
    let s = |v: &Option<String>| v.as_ref().map(|v| json!(v));
    put("fur", s(&c.fur));
    put("pattern", s(&c.pattern));
    put("white", s(&c.white));
    put("stripe", s(&c.stripe));
    put("spotA", s(&c.spot_a));
    put("spotB", s(&c.spot_b));
    put("ear", s(&c.ear));
    put("tail", s(&c.tail));
    put("inner", s(&c.inner));
    put("leg", s(&c.leg));
    put("paw", s(&c.paw));
    put("eyeLeft", s(&c.eye_left));
    put("eyeLeftBottom", s(&c.eye_left_bottom));
    put("eyeRight", s(&c.eye_right));
    put("eyeRightBottom", s(&c.eye_right_bottom));
    put("pupilLeft", s(&c.pupil_left));
    put("pupilRight", s(&c.pupil_right));
    put("shut", s(&c.shut));
    put("bib", c.bib.map(|b| json!(b)));
    put("blaze", c.blaze.map(|b| json!(b)));
    put("mask", s(&c.mask));
    put("ring", s(&c.ring));
    put("ringWide", c.ring_wide.map(|b| json!(b)));
    Value::Object(m)
}

fn button_name(b: Button) -> &'static str {
    match b {
        Button::Left => "left",
        Button::Right => "right",
        Button::Middle => "middle",
        Button::Other => "other",
    }
}

fn button(s: &str) -> Button {
    match s {
        "left" => Button::Left,
        "right" => Button::Right,
        "middle" => Button::Middle,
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

fn settings(e: &Value, base: &BehaviourSettings) -> BehaviourSettings {
    BehaviourSettings {
        key_labels: e["keyLabels"].as_bool().unwrap(),
        white_keyboard: e["whiteKeyboard"].as_bool().unwrap(),
        gaze: if e["gaze"] == "window" { Gaze::Window } else { Gaze::Screen },
        fps_cap: e["fpsCap"].as_u64().unwrap() as u32,
        tail_key_mode: if e["tailKeyMode"] == "off" { TailKeyMode::Off } else { TailKeyMode::Smart },
        // behaviour.mjs's defaults when the event leaves them out: the black cat, no skin, no model coat.
        breed_id: e["breedId"].as_str().unwrap_or("black").into(),
        skin: (!e["skin"].is_null()).then(|| Box::new(SkinConfig::from_json(&e["skin"]))),
        coat3d: e["coat3d"].as_str().unwrap_or_default().into(),
        colors3d: {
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
        },
        ..base.clone()
    }
}

/// One timeline event as CoreEvents (an interaction may be two), or an hour change.
fn events(e: &Value, base: &BehaviourSettings) -> Vec<CoreEvent> {
    let f = |k: &str| e[k].as_f64().unwrap();
    let b = |k: &str| e[k].as_bool().unwrap();
    match e["ev"].as_str().unwrap() {
        "keyDown" => vec![CoreEvent::Key { vk: f("vk") as u32, down: true, repeat: b("repeat") }],
        "keyUp" => vec![CoreEvent::Key { vk: f("vk") as u32, down: false, repeat: false }],
        "mouseMove" => vec![CoreEvent::MouseMove { x: f("x"), y: f("y") }],
        "mouseDown" => vec![CoreEvent::Button { button: button(e["button"].as_str().unwrap()), down: true }],
        "mouseUp" => vec![CoreEvent::Button { button: button(e["button"].as_str().unwrap()), down: false }],
        "wheel" => vec![CoreEvent::Wheel { dy: f("delta") as i16, glass: f("glass") as i8, still: b("still") }],
        "cursor" => vec![CoreEvent::Cursor { rel_x: f("relX"), rel_y: f("relY"), over_cat: b("overCat") }],
        "catTap" => vec![CoreEvent::CatTap { rel_x: f("relX"), rel_y: f("relY") }],
        "interaction" => PetCommand::from_interaction(&e["event"]),
        "tailPat" => vec![CoreEvent::Pet(PetCommand::TailPat)],
        "privacyTyping" => vec![CoreEvent::PrivacyTyping],
        "privacy" => vec![CoreEvent::Privacy(b("on"))],
        "pause" => vec![CoreEvent::Pause(b("on"))],
        "drag" => vec![CoreEvent::Drag { on: b("on") }],
        "dragVelocity" => vec![CoreEvent::DragVelocity { vx: f("vx"), vy: f("vy") }],
        "peekEdge" => vec![CoreEvent::PeekEdge(edge(&e["edge"]))],
        "peekPreview" => vec![CoreEvent::PeekPreview(edge(&e["edge"]))],
        "leftMouse" => vec![CoreEvent::LeftMouse(b("on"))],
        "collar" => vec![CoreEvent::NameTag(Box::new(cat_core::looks::NameTagConfig { enabled: b("on"), ..Default::default() }))],
        "settings" => vec![CoreEvent::Settings(Box::new(settings(e, base)))],
        other => panic!("unknown event {other}"),
    }
}

struct Log {
    calls: Vec<Value>,
    pose: Value,
}

impl Log {
    fn push(&mut self, t: f64, fx: Effects, core: &CatCore) {
        for c in &fx.calls {
            let (name, args) = call_json(c);
            self.calls.push(json!({"t": t, "call": name, "args": args}));
        }
        for s in &fx.sounds {
            let name = match s {
                Sound::Boop => "boop",
                Sound::Dizzy => "dizzy",
            };
            self.calls.push(json!({"t": t, "call": "sound", "args": [name]}));
        }
        let pose = core.snapshot().peek_pose.map_or(Value::Null, |p| {
            let e = if p.edge == PeekEdge::Left { "left" } else { "right" };
            json!({"edge": e, "dx": p.dx, "dy": p.dy, "rot": p.rot})
        });
        if pose != self.pose {
            self.calls.push(json!({"t": t, "call": "peekPose", "args": [pose]}));
            self.pose = pose;
        }
    }
}

/// Fires the timers due by `t`, one due time at a time, so each call carries its own time.
fn run_until(core: &mut CatCore, log: &mut Log, t: f64) {
    while let Some(due) = core.next_timer_ms().filter(|d| *d <= t) {
        let fx = core.tick(due);
        log.push(due, fx, core);
    }
}

fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => (x.as_f64().unwrap() - y.as_f64().unwrap()).abs() <= 1e-9,
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(a, b)| same(a, b)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w))),
        _ => a == b,
    }
}

fn replay(fixture: &Value) -> Vec<Value> {
    let base = BehaviourSettings {
        stage_w: fixture["stage"]["w"].as_f64().unwrap(),
        stage_h: fixture["stage"]["h"].as_f64().unwrap(),
        reduced_motion: fixture["reducedMotion"].as_bool().unwrap(),
        ..BehaviourSettings::default()
    };
    let mut core = CatCore::new(&base, fixture["seed"].as_u64().unwrap(), fixture["hour"].as_u64().unwrap() as u32, 0.0);
    let mut log = Log { calls: Vec::new(), pose: Value::Null };
    let fx = core.tick(0.0);
    log.push(0.0, fx, &core);
    for e in fixture["events"].as_array().unwrap() {
        let t = e["t"].as_f64().unwrap();
        run_until(&mut core, &mut log, t);
        if e["ev"] == "hour" {
            core.set_hour(e["hour"].as_u64().unwrap() as u32);
            continue;
        }
        for ev in events(e, &base) {
            let fx = core.handle(ev, t, &FakeProbe);
            log.push(t, fx, &core);
        }
    }
    run_until(&mut core, &mut log, fixture["end"].as_f64().unwrap());
    log.calls
}

#[test]
fn behaviour_matches_the_js_adapter() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/behaviour");
    let mut names: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    names.sort();
    assert!(names.len() >= 7, "{names:?}");
    for path in names {
        let fixture: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let name = fixture["name"].as_str().unwrap();
        let want = fixture["calls"].as_array().unwrap();
        let got = replay(&fixture);
        for (i, (g, w)) in got.iter().zip(want).enumerate() {
            assert!(same(g, w), "{name}: call {i} differs\n  rust {g}\n  js   {w}");
        }
        assert_eq!(got.len(), want.len(), "{name}: call count");
    }
}
