//! Model parity (docs/wgpu-port.md P2.2): replays every trace in fixtures/model (written by
//! scripts/parity/model3d.mjs from the real catModel3d.js) through Cat3d, call for call and frame for frame at the
//! trace's times, and compares the world matrices, visibility, materials, moving vertices and vertex colours of the
//! model's named objects.
use cat_core::behaviour::{Act, IdleScene, ModelCall, Mood, Opt};
use cat_core::looks::{ColorKey, CustomCoat};
use cat_core::input::Button;
use cat_scene3d::{Cat3d, PadClick, PadFrame, PadPoint};
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;

/// Matrix entries and vertices agree to this.
const TOL: f64 = 1e-4;
/// The vertex stride of the trace (model3d.mjs VERTEX_STEP).
const VERTEX_STEP: usize = 23;

/// Textured meshes the port keeps as nodes only until their textures are drawn: no material to compare.
const NO_PART: &[&str] = &["collarMesh", "looks.labels."];

fn fixture(name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/model").join(format!("{name}.json"));
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).unwrap()
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_string()).collect()
}

fn button(name: &str) -> Button {
    match name {
        "left" => Button::Left,
        "right" => Button::Right,
        "middle" => Button::Middle,
        _ => Button::Other,
    }
}

/// A trace call as the model's handle got it.
fn parse_call(call: &str, a: &[Value]) -> ModelCall {
    let f = |i: usize| a[i].as_f64().unwrap();
    match call {
        "setInput" => ModelCall::SetInput {
            keys: strings(&a[0]),
            buttons: a[1].as_array().unwrap().iter().map(|b| button(b.as_str().unwrap())).collect(),
            tail: strings(&a[2]),
        },
        "lookAt" => ModelCall::LookAt { x: f(0), y: f(1) },
        "pointerMoved" => ModelCall::PointerMoved { x: f(0), y: f(1) },
        "mouseMoved" => ModelCall::MouseMoved,
        "wheel" => ModelCall::Wheel { delta: f(0) as i16, glass: f(1) as i8, still: a[2].as_bool().unwrap() },
        "setOptions" => ModelCall::SetOptions(a[0].as_object().unwrap().iter().map(|(k, v)| match k.as_str() {
            "sleepMs" => Opt::SleepMs(v.as_f64().unwrap()),
            "everywhere" => Opt::Everywhere(v.as_bool().unwrap()),
            "showKeyboard" => Opt::ShowKeyboard(v.as_bool().unwrap()),
            "showMouse" => Opt::ShowMouse(v.as_bool().unwrap()),
            "showTail" => Opt::ShowTail(v.as_bool().unwrap()),
            "leftMouse" => Opt::LeftMouse(v.as_bool().unwrap()),
            "keyLabels" => Opt::KeyLabels(v.as_bool().unwrap()),
            "boardColor" => Opt::BoardColor(v.as_str().unwrap().to_string()),
            "fpsCap" => Opt::FpsCap(v.as_u64().unwrap() as u32),
            "collarPaint" => Opt::Collar(Box::new(cat_core::looks::Collar { tag: Default::default(), on: v.as_bool().unwrap() })),
            "coat" => Opt::Coat(v.as_str().unwrap().to_string()),
            "customCoat" => Opt::CustomCoat(Box::new(custom_coat(v))),
            "mouseBodyColor" => Opt::MouseBodyColor(v.as_str().unwrap().to_string()),
            "capLetters" => Opt::CapLetters(v.as_bool().unwrap()),
            key if ColorKey::from_name(key).is_some() => Opt::Color(ColorKey::from_name(key).unwrap(), v.as_str().unwrap().to_string()),
            other => panic!("model parity: no parser for the option {other}"),
        }).collect()),
        "playAct" => ModelCall::PlayAct(match a[0].as_str().unwrap() {
            "tilt" => Act::Tilt,
            "ear" => Act::Ear,
            "lick" => Act::Lick,
            "lookL" => Act::LookL,
            "stretch" => Act::Stretch,
            "tail" => Act::Tail,
            "lookR" => Act::LookR,
            "yawn" => Act::Yawn,
            other => panic!("model parity: no act {other}"),
        }),
        "idleScene" => ModelCall::IdleScene(a[0].as_str().map(|k| (match k {
            "keyboard" => IdleScene::Keyboard,
            "butterfly" => IdleScene::Butterfly,
            other => panic!("model parity: no scene {other}"),
        }, f(1)))),
        "stare" => ModelCall::Stare,
        "fastForwardToSleep" => ModelCall::FastForwardToSleep,
        "wake" => ModelCall::Wake,
        "pet" => ModelCall::Pet { ms: f(0), side: a.get(1).map(|s| s.as_f64().unwrap() as i8) },
        "releasePet" => ModelCall::ReleasePet,
        "setMood" => ModelCall::SetMood {
            mood: a[0].as_str().map(|m| match m {
                "cross" => Mood::Cross,
                "boop" => Mood::Boop,
                "chin" => Mood::Chin,
                "dizzy" => Mood::Dizzy,
                other => panic!("model parity: no mood {other}"),
            }),
            ms: a.get(1).and_then(Value::as_f64),
        },
        "setSecure" => ModelCall::SetSecure(a[0].as_bool().unwrap()),
        "pause" => ModelCall::Pause(a[0].as_bool().unwrap()),
        other => panic!("model parity: no parser for the call {other}"),
    }
}

/// A customCoat option (Cat3dCustomCoat): absent fields are None.
fn custom_coat(v: &Value) -> CustomCoat {
    let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    CustomCoat {
        fur: s("fur"),
        pattern: s("pattern"),
        white: s("white"),
        stripe: s("stripe"),
        spot_a: s("spotA"),
        spot_b: s("spotB"),
        ear: s("ear"),
        tail: s("tail"),
        inner: s("inner"),
        eye_left: s("eyeLeft"),
        eye_right: s("eyeRight"),
        eye_left_bottom: s("eyeLeftBottom"),
        eye_right_bottom: s("eyeRightBottom"),
        pupil_left: s("pupilLeft"),
        pupil_right: s("pupilRight"),
        bib: v.get("bib").and_then(Value::as_bool),
        mask: s("mask"),
        leg: s("leg"),
        shut: s("shut"),
        paw: s("paw"),
        blaze: v.get("blaze").and_then(Value::as_f64),
        ring: s("ring"),
        ring_wide: v.get("ringWide").and_then(Value::as_bool),
    }
}

/// A padFrame call's frame; null for none.
fn pad_frame(v: &Value) -> Option<PadFrame> {
    let f = |v: &Value, k: &str| v[k].as_f64().unwrap();
    if v.is_null() {
        return None;
    }
    Some(PadFrame {
        x: f(v, "x"),
        y: f(v, "y"),
        pressed: v["pressed"].as_bool().unwrap(),
        contacts: v["contacts"].as_array().unwrap().iter().map(|c| PadPoint { x: f(c, "x"), y: f(c, "y") }).collect(),
        click: v["click"].as_object().map(|_| PadClick { x: f(&v["click"], "x"), y: f(&v["click"], "y"), scale: f(&v["click"], "scale"), opacity: f(&v["click"], "opacity") }),
    })
}

/// Every difference of one sampled frame, as "name: what".
fn compare(cat: &Cat3d, sample: &Value, out: &mut Vec<String>, worst: &mut f64) {
    let ours: HashMap<&str, _> = cat.named_nodes().into_iter().map(|(n, m, v)| (n, (m, v))).collect();
    let colors: HashMap<&str, (u32, bool, bool, f64)> = cat.named_colors().into_iter().map(|(n, c, m, v, o)| (n, (c, m, v, o))).collect();
    for (name, js) in sample["objs"].as_object().unwrap() {
        let Some((m, visible)) = ours.get(name.as_str()) else {
            out.push(format!("{name}: not in the port"));
            continue;
        };
        let js: Vec<f64> = js.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        if (js[16] != 0.0) != *visible {
            out.push(format!("{name}: visible {visible}, JS {}", js[16]));
        }
        if js[17] >= 0.0 {
            match colors.get(name.as_str()) {
                Some(c) if c.0 as f64 == js[17] => {}
                c => out.push(format!("{name}: flat colour {:06x?}, JS {:06x}", c.map(|c| c.0), js[17] as u32)),
            }
        }
        // The material whatever it draws with: [colour, textured, vertex-coloured, opacity].
        if js[18] >= 0.0 && !NO_PART.iter().any(|p| name.starts_with(p)) {
            let want = (js[18] as u32, js[19] != 0.0, js[20] != 0.0);
            match colors.get(name.as_str()) {
                Some(&(c, m, v, o)) if (c, m, v) == want && (o - js[21]).abs() <= TOL => {}
                c => out.push(format!("{name}: material {:x?}, JS ({:06x}, {}, {}, {})", c, want.0, want.1, want.2, js[21])),
            }
        }
        let err = m.to_cols_array().iter().zip(&js[..16]).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        *worst = worst.max(err);
        if err > TOL {
            out.push(format!("{name}: matrix off by {err:.6}\n  ours {:?}\n  js   {:?}", m.to_cols_array().map(|x| (x * 1e6).round() / 1e6), &js[..16]));
        }
    }
    let verts: HashMap<&str, Vec<[f32; 3]>> = cat.named_vertices(VERTEX_STEP).into_iter().collect();
    for (name, js) in sample["verts"].as_object().unwrap() {
        let js: Vec<f64> = js.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        let Some(v) = verts.get(name.as_str()) else {
            out.push(format!("{name}: no vertices in the port"));
            continue;
        };
        let ours: Vec<f64> = v.iter().flatten().map(|x| *x as f64).collect();
        let err = ours.iter().zip(&js).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        *worst = worst.max(err);
        if ours.len() != js.len() || err > TOL {
            out.push(format!("{name}: vertices off by {err:.6} ({} vs {} values)", ours.len(), js.len()));
        }
    }
    let vcolors: HashMap<&str, Vec<[f32; 3]>> = cat.named_vertex_colors(VERTEX_STEP).into_iter().collect();
    let js_vcolors = sample["vcolors"].as_object().unwrap();
    for name in vcolors.keys().filter(|n| !js_vcolors.contains_key(**n)) {
        out.push(format!("{name}: vertex colours in the port only"));
    }
    for (name, js) in js_vcolors {
        let js: Vec<f64> = js.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        let ours: Vec<f64> = vcolors.get(name.as_str()).map_or(vec![], |v| v.iter().flatten().map(|x| *x as f64).collect());
        let err = ours.iter().zip(&js).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        if ours.len() != js.len() || err > TOL {
            out.push(format!("{name}: vertex colours off by {err:.6} ({} vs {} values)", ours.len(), js.len()));
        }
    }
    let keys: Vec<(String, f64, f64)> = cat.lit_keys().into_iter().map(|(c, y, g)| (c.to_string(), y, g)).collect();
    let js_keys: Vec<(String, f64, f64)> = sample["keys"].as_array().unwrap().iter()
        .map(|k| (k[0].as_str().unwrap().to_string(), k[1].as_f64().unwrap(), k[2].as_f64().unwrap())).collect();
    let same = keys.len() == js_keys.len()
        && keys.iter().zip(&js_keys).all(|(a, b)| a.0 == b.0 && (a.1 - b.1).abs() <= TOL && (a.2 - b.2).abs() <= TOL);
    if !same {
        out.push(format!("keys: ours {keys:?}, JS {js_keys:?}"));
    }
}

fn check(name: &str) {
    let f = fixture(name);
    let stage = &f["stage"];
    let mut cat = Cat3d::with_seed(stage["w"].as_f64().unwrap(), stage["h"].as_f64().unwrap(), 0.0, f["seed"].as_u64().unwrap());
    cat.set_reduced_motion(f["reducedMotion"].as_bool().unwrap());
    cat.set_auto_acts(f["options"]["autoActs"].as_bool().unwrap());
    let calls = f["calls"].as_array().unwrap();
    let samples: HashMap<i64, &Value> = f["samples"].as_array().unwrap().iter().map(|s| (s["t"].as_f64().unwrap() as i64, s)).collect();
    let every = f["sample"].as_u64().unwrap() as usize;
    let (mut next_call, mut drawn_count) = (0, 0);
    let mut fails = Vec::new();
    let mut worst = 0.0;
    for frame in f["frames"].as_array().unwrap() {
        let t = frame[0].as_f64().unwrap();
        // The harness fires everything due by a call's time before making the call.
        while next_call < calls.len() && calls[next_call]["t"].as_f64().unwrap() < t {
            let c = &calls[next_call];
            let (name, args, at) = (c["call"].as_str().unwrap(), c["args"].as_array().unwrap(), c["t"].as_f64().unwrap());
            match name {
                "setPadSource" => cat.set_pad_source(args[0].as_bool().unwrap(), at),
                "padFrame" => cat.set_pad_frame(pad_frame(&args[0]), at),
                _ => cat.call(&parse_call(name, args), at),
            }
            next_call += 1;
        }
        let drawn = cat.animate(t);
        if drawn != (frame[1].as_u64().unwrap() == 1) {
            fails.push(format!("at {t} ms: drawn {drawn}, JS {}", frame[1]));
            break;
        }
        if !drawn {
            continue;
        }
        drawn_count += 1;
        if drawn_count % every == 0 {
            let mut out = Vec::new();
            compare(&cat, samples[&(t as i64)], &mut out, &mut worst);
            if !out.is_empty() {
                fails.push(format!("at {t} ms:\n{}", out.join("\n")));
            }
        }
    }
    eprintln!("{name}: {} frames, {} samples, worst difference {worst:.2e}", f["frames"].as_array().unwrap().len(), drawn_count / every);
    assert!(fails.is_empty(), "{name}: {} of {} samples differ; first:\n{}", fails.len(), drawn_count / every, fails[0]);
    assert!(drawn_count > 0 && f["samples"].as_array().unwrap().len() == drawn_count / every, "{name}: sample count");
}

#[test]
fn awake() {
    check("awake");
}

#[test]
fn sleep() {
    check("sleep");
}

#[test]
fn acts() {
    check("acts");
}

#[test]
fn glass() {
    check("glass");
}

#[test]
fn tail() {
    check("tail");
}

#[test]
fn moods() {
    check("moods");
}

#[test]
fn options() {
    check("options");
}

#[test]
fn privacy() {
    check("privacy");
}

#[test]
fn reduced() {
    check("reduced");
}

#[test]
fn collar() {
    check("collar");
}

#[test]
fn pad() {
    check("pad");
}

#[test]
fn autoacts() {
    check("autoacts");
}

#[test]
fn scene_keyboard() {
    check("scene-kb");
}

#[test]
fn scene_keyboard_long() {
    check("scene-kb-long");
}

#[test]
fn butterfly() {
    check("butterfly");
}

#[test]
fn butterfly_nose() {
    check("butterfly-nose");
}

#[test]
fn coats() {
    check("coats");
}

#[test]
fn butterfly_coat() {
    check("butterfly-coat");
}
