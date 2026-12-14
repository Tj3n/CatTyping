//! Model parity (docs/wgpu-port.md P2.2): replays every trace in fixtures/model (written by
//! scripts/parity/model3d.mjs from the real catModel3d.js) through Cat3d, call for call and frame for frame at the
//! trace's times, and compares the world matrices, visibility, materials, moving vertices and vertex colours of the
//! model's named objects, the DOM overlays' anchors, and at a few moments the hit probes (overHead, overPet, overBody,
//! overCollar) on a grid.
use cat_core::behaviour::{Act, IdleScene, ModelCall, Mood, Opt};
use cat_core::looks::{Collar, ColorKey, CustomCoat, NameTagConfig};
use cat_core::input::Button;
use cat_canvas::TextMeasure;
use cat_scene3d::draw_list::Blend;
use cat_scene3d::{AlphaMask, Cat3d, NamedMaterial, PadClick, PadFrame, PadPoint};
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

/// Matrix entries and vertices agree to this.
const TOL: f64 = 1e-4;
/// The vertex stride of the trace (model3d.mjs VERTEX_STEP).
const VERTEX_STEP: usize = 23;

/// The harness's text widths (scripts/parity/lib/model-env.mjs MEASURE): the font's px size times 0.55 per code point.
struct FakeMeasure;

impl TextMeasure for FakeMeasure {
    fn measure_text(&self, font: &str, text: &str) -> f64 {
        let px = font.split("px").next().and_then(|a| a.rsplit(|c: char| !c.is_ascii_digit() && c != '.').next()).and_then(|n| n.parse().ok());
        px.unwrap_or(10.0) * 0.55 * text.chars().count() as f64
    }
}

/// A timeline's collarPaint: true, false or a name tag config over the default with the tag on.
fn collar_opt(v: &Value) -> Collar {
    let d = NameTagConfig::default();
    let s = |k: &str, def: &str| v.get(k).and_then(Value::as_str).unwrap_or(def).to_string();
    let b = |k: &str, def: bool| v.get(k).and_then(Value::as_bool).unwrap_or(def);
    let tag = match v.as_bool() {
        Some(on) => NameTagConfig { enabled: on, ..d },
        None => NameTagConfig {
            enabled: b("enabled", true),
            collar_enabled: v.get("collarEnabled").and_then(Value::as_bool),
            name: s("name", &d.name),
            material: s("material", &d.material),
            strap: s("strap", &d.strap),
            with_bell: b("withBell", d.with_bell),
            size: s("size", &d.size),
            font_style: s("fontStyle", &d.font_style),
            show_paw_icon: b("showPawIcon", d.show_paw_icon),
            ..d.clone()
        },
    };
    Collar { on: tag.collar_active(), tag }
}

/// Canvas ops agree: the same calls and strings, numbers to TOL.
fn same_ops(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => (x.as_f64().unwrap() - y.as_f64().unwrap()).abs() <= TOL,
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(a, b)| same_ops(a, b)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, a)| y.get(k).is_some_and(|b| same_ops(a, b))),
        _ => a == b,
    }
}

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
            "collarPaint" => Opt::Collar(Box::new(collar_opt(v))),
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
        "mouseChip" => ModelCall::MouseChip { button: button(a[0].as_str().unwrap()), bg: a[1].as_str().unwrap().into(), fg: a[2].as_str().unwrap().into() },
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
    let colors: HashMap<&str, NamedMaterial> = cat.named_materials().into_iter().collect();
    for (name, js_all) in sample["objs"].as_object().unwrap() {
        let Some((m, visible)) = ours.get(name.as_str()) else {
            out.push(format!("{name}: not in the port"));
            continue;
        };
        let js_all = js_all.as_array().unwrap();
        let js: Vec<f64> = js_all.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect();
        if (js[16] != 0.0) != *visible {
            out.push(format!("{name}: visible {visible}, JS {}", js[16]));
        }
        if js[17] >= 0.0 {
            match colors.get(name.as_str()) {
                Some(c) if c.color as f64 == js[17] => {}
                c => out.push(format!("{name}: flat colour {:06x?}, JS {:06x}", c.map(|c| c.color), js[17] as u32)),
            }
        }
        // The material whatever it draws with: colour, map (its role), vertex colours, opacity, transparent and
        // blending, depthTest, depthWrite.
        if js[18] >= 0.0 {
            let blend = match (js[23] != 0.0, js[24] as u32) {
                (false, _) => Blend::Opaque,
                (true, 1) => Blend::Normal,
                (true, 5) => Blend::Premultiplied,
                other => panic!("{name}: no Blend for transparent, blending {other:?}"),
            };
            let want = NamedMaterial {
                color: js[18] as u32,
                texture: js_all[22].as_str().map(str::to_string),
                vertex_colors: js[20] != 0.0,
                opacity: js[21],
                blend,
                depth_test: js[25] != 0.0,
                depth_write: js[26] != 0.0,
            };
            match colors.get(name.as_str()) {
                Some(c) if NamedMaterial { opacity: want.opacity, ..c.clone() } == want && (c.opacity - want.opacity).abs() <= TOL => {}
                c => out.push(format!("{name}: material {c:x?}, JS {want:x?}")),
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
    for (role, js) in sample["tex"].as_object().unwrap() {
        let i = (0..cat.textures().len() as u16).find(|&i| cat.texture_role(i) == *role).unwrap();
        let ours = &cat.textures()[i as usize].ops;
        if !same_ops(&Value::Array(ours.clone()), js) {
            let at = ours.iter().zip(js.as_array().unwrap()).position(|(a, b)| !same_ops(a, b));
            out.push(format!("texture {role}: {} ops, JS {}; first difference at {at:?}: {:?} vs {:?}", ours.len(), js.as_array().unwrap().len(),
                at.map(|k| &ours[k]), at.map(|k| &js[k])));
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

/// The probe grid of model3d.mjs: GRID x GRID over -1.05..1.05, and the collar's grid size.
const GRID: usize = 21;
/// A probe may differ on this share of its grid points (float noise on silhouette edges).
const PROBE_SLACK: f64 = 0.01;

/// model3d.mjs COLLAR_ALPHA: the stand-in for the painted collar canvas (480 x 270).
fn collar_mask() -> AlphaMask {
    let (width, height) = (480u32, 270u32);
    let alpha = (0..height).flat_map(|y| (0..width).map(move |x| if ((x >> 4) + (y >> 4)) & 1 == 1 { 255 } else { 0 })).collect();
    AlphaMask { width, height, alpha }
}

fn r6(v: f64) -> f64 {
    (v * 1e6).round() / 1e6
}

/// model3d.mjs `axis`: n points from lo to hi.
fn axis(lo: f64, hi: f64, n: usize) -> Vec<f64> {
    (0..n).map(|i| r6(lo + (hi - lo) * i as f64 / (n - 1) as f64)).collect()
}

/// Grid points compared and differing, per probe.
#[derive(Default)]
struct ProbeStats {
    points: [usize; 4],
    diffs: [usize; 4],
    first: Vec<String>,
}

const PROBES: [&str; 4] = ["head", "pet", "body", "collar"];

/// The probes of one sample against the JS's grids.
fn compare_probes(cat: &mut Cat3d, js: &Value, t: f64, stats: &mut ProbeStats) {
    let scene = cat.pick_scene();
    let g = axis(-1.05, 1.05, GRID);
    let c = js["collar"]["grid"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
    let n = c[4] as usize;
    let (cx, cy) = (axis(c[0], c[1], n), axis(c[2], c[3], n));
    for (k, name) in PROBES.iter().enumerate() {
        let (xs, ys, bits) = if k == 3 { (&cx, &cy, js["collar"]["hits"].as_str().unwrap()) } else { (&g, &g, js[*name].as_str().unwrap()) };
        let mut bits = bits.bytes();
        for &y in ys {
            for &x in xs {
                let want = bits.next().unwrap() == b'1';
                let got = match k {
                    0 => scene.over_head(x, y),
                    1 => scene.over_pet(x, y),
                    2 => scene.over_body(x, y),
                    _ => scene.over_collar(x, y),
                };
                stats.points[k] += 1;
                if got != want {
                    stats.diffs[k] += 1;
                    if stats.first.len() < 12 {
                        stats.first.push(format!("at {t} ms: {name} at ({x}, {y}): ours {got}, JS {want}"));
                    }
                }
            }
        }
    }
}

/// The overlays' anchors against the JS's DOM; `hearts` collects the hearts spawned so far (the JS keeps them all,
/// their CSS animation never ends here).
fn compare_anchors(cat: &mut Cat3d, js: &Value, stage: (f64, f64), hearts: &mut Vec<[f64; 3]>, out: &mut Vec<String>) {
    const A: f64 = 1.5e-4;
    let a = cat.take_anchors();
    if a.clear_hearts {
        hearts.clear();
    }
    hearts.extend(a.hearts.iter().copied());
    let near = |ours: &[f64], js: &Value| {
        let js: Vec<f64> = js.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        ours.len() == js.len() && ours.iter().zip(&js).all(|(a, b)| (a - b).abs() <= A)
    };
    let same = |ours: Option<&[f64]>, js: &Value| match ours {
        None => js.is_null(),
        Some(o) => !js.is_null() && near(o, js),
    };
    for (name, ours, js) in [("zzz", a.zzz.as_ref().map(|v| &v[..]), &js["zzz"]), ("vein", a.vein.as_ref().map(|v| &v[..]), &js["vein"]),
        ("stars", a.stars.as_ref().map(|v| &v[..]), &js["stars"])] {
        if !same(ours, js) {
            out.push(format!("{name}: ours {ours:?}, JS {js}"));
        }
    }
    let js_hearts = js["hearts"].as_array().unwrap();
    if hearts.len() != js_hearts.len() || !hearts.iter().zip(js_hearts).all(|(h, j)| near(h, j)) {
        out.push(format!("hearts: ours {hearts:?}, JS {}", js["hearts"]));
    }
    let js_chips = js["chips"].as_array().unwrap();
    let chips_same = a.chips.len() == js_chips.len() && a.chips.iter().zip(js_chips).all(|(c, j)| {
        c.label == j[0].as_str().unwrap()
            && (c.x - j[1].as_f64().unwrap()).abs() <= A
            && (c.y * stage.1 - j[2].as_f64().unwrap()).abs() <= A * stage.1
            && (c.fade - j[3].as_f64().unwrap()).abs() <= A
            && c.bg.as_deref() == j[4].as_str()
    });
    if !chips_same {
        out.push(format!("chips: ours {:?}, JS {}", a.chips, js["chips"]));
    }
}

fn check(name: &str) {
    let f = fixture(name);
    let stage = &f["stage"];
    let mut cat = Cat3d::with_seed(stage["w"].as_f64().unwrap(), stage["h"].as_f64().unwrap(), 0.0, f["seed"].as_u64().unwrap());
    cat.set_text_measure(Box::new(FakeMeasure));
    cat.set_reduced_motion(f["reducedMotion"].as_bool().unwrap());
    cat.set_auto_acts(f["options"]["autoActs"].as_bool().unwrap());
    cat.set_collar_mask(Some(Arc::new(collar_mask())));
    let size = (stage["w"].as_f64().unwrap(), stage["h"].as_f64().unwrap());
    let mut hearts = Vec::new();
    let mut probes = ProbeStats::default();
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
            let sample = samples[&(t as i64)];
            compare(&cat, sample, &mut out, &mut worst);
            // K57 arches happy shut eyes (^ ^); the JS traces have the old sleepy curve there. A lid hidden after that
            // keeps the arch's vertices until it shuts again, which nobody sees.
            let hidden: Vec<&str> = cat.named_nodes().into_iter().filter(|n| !n.2).map(|n| n.0).collect();
            out.retain(|l| {
                let part = l.split(':').next().unwrap_or("");
                !(part.starts_with("eyes[") && (cat.happy_eyes() || (part.ends_with("].lid") && hidden.contains(&part))))
            });
            if !sample["probes"].is_null() {
                compare_probes(&mut cat, &sample["probes"], t, &mut probes);
            }
            if !sample["anchors"].is_null() {
                compare_anchors(&mut cat, &sample["anchors"], size, &mut hearts, &mut out);
            }
            if !out.is_empty() {
                fails.push(format!("at {t} ms:\n{}", out.join("\n")));
            }
        }
    }
    eprintln!("{name}: {} frames, {} samples, worst difference {worst:.2e}", f["frames"].as_array().unwrap().len(), drawn_count / every);
    if probes.points[0] > 0 {
        let line: Vec<String> = PROBES.iter().enumerate().map(|(k, p)| format!("{p} {}/{}", probes.diffs[k], probes.points[k])).collect();
        eprintln!("{name}: probes differing {}", line.join(", "));
        for l in &probes.first {
            eprintln!("  {l}");
        }
    }
    for (k, p) in PROBES.iter().enumerate() {
        assert!(probes.diffs[k] as f64 <= probes.points[k] as f64 * PROBE_SLACK, "{name}: {p} differs on {} of {} points", probes.diffs[k], probes.points[k]);
    }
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

/// three's uvs (scripts/parity/model3d.mjs writes fixtures/model/uvs.json from a new model) on every textured mesh.
#[test]
fn uvs() {
    let f = fixture("uvs");
    let step = f["step"].as_u64().unwrap() as usize;
    let cat = Cat3d::with_seed(420.0, 440.0, 0.0, 1);
    let ours: HashMap<&str, Vec<[f32; 2]>> = cat.named_uvs(step).into_iter().collect();
    let mut fails = Vec::new();
    for (name, js) in f.as_object().unwrap().iter().filter(|(k, _)| *k != "step") {
        let js: Vec<f64> = js.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        let ours: Vec<f64> = ours.get(name.as_str()).map_or(vec![], |v| v.iter().flatten().map(|x| *x as f64).collect());
        let err = ours.iter().zip(&js).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        if ours.len() != js.len() || err > TOL {
            fails.push(format!("{name}: uvs off by {err:.6} ({} vs {} values)", ours.len(), js.len()));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}
