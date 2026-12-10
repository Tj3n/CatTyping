//! Name tag parity: runs every case of fixtures/canvas/nametag-node.json (written by scripts/parity/nametag.mjs from
//! the real CatNameTag2D) through NameTag on cat-canvas's Recorder, action for action, and compares the op lists.
use cat_canvas::{Canvas2d, Recorder, TextMeasure};
use cat_core::looks::NameTagConfig;
use cat_core::time::Rng;
use cat_scene3d::name_tag::NameTag;
use serde_json::Value;
use std::path::PathBuf;

/// nametag.mjs's fake text width: the font's px size (the second word of ctx.font) times 0.55 per code point.
struct FakeMeasure;
impl TextMeasure for FakeMeasure {
    fn measure_text(&self, font: &str, text: &str) -> f64 {
        let px: f64 = font.split(' ').nth(1).unwrap().trim_end_matches("px").parse().unwrap();
        px * 0.55 * text.chars().count() as f64
    }
}

fn config(v: &Value) -> NameTagConfig {
    let s = |k: &str| v[k].as_str().unwrap().to_string();
    let b = |k: &str| v[k].as_bool().unwrap();
    NameTagConfig {
        enabled: b("enabled"),
        collar_enabled: v.get("collarEnabled").and_then(Value::as_bool),
        name: s("name"),
        material: s("material"),
        strap: s("strap"),
        with_bell: b("withBell"),
        size: s("size"),
        font_style: s("fontStyle"),
        show_paw_icon: b("showPawIcon"),
    }
}

/// The first place `got` and `want` differ, as a path and both values; numbers agree within 1e-9 absolute or 1e-12
/// relative.
fn diff(got: &Value, want: &Value, path: &str) -> Option<String> {
    match (got, want) {
        (Value::Number(g), Value::Number(w)) => {
            let (g, w) = (g.as_f64().unwrap(), w.as_f64().unwrap());
            let close = (g - w).abs() <= 1e-9 || (g - w).abs() <= 1e-12 * g.abs().max(w.abs());
            (!close).then(|| format!("{path}: got {g}, want {w}"))
        }
        (Value::Array(g), Value::Array(w)) => {
            if g.len() != w.len() {
                return Some(format!("{path}: got {} items {got}, want {} items {want}", g.len(), w.len()));
            }
            g.iter().zip(w).enumerate().find_map(|(i, (g, w))| diff(g, w, &format!("{path}[{i}]")))
        }
        (Value::Object(g), Value::Object(w)) => {
            if g.len() != w.len() {
                return Some(format!("{path}: got {got}, want {want}"));
            }
            w.iter().find_map(|(k, wv)| match g.get(k) {
                Some(gv) => diff(gv, wv, &format!("{path}.{k}")),
                None => Some(format!("{path}: no field {k} in {got}")),
            })
        }
        _ => (got != want).then(|| format!("{path}: got {got}, want {want}")),
    }
}

#[test]
fn name_tag_records_the_js_op_lists() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/canvas/nametag-node.json");
    let fixture: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    assert!(cases.len() >= 38, "the fixture has every case");
    let (mut actions, mut ops) = (0, 0);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let mut rng = Rng::new(case["seed"].as_u64().unwrap());
        let mut tag = NameTag::new();
        // paintCollar's (src/cat3d/cat3dEngine.ts) one-more-drawing-after-it-stops flag.
        let mut collar_dirty = false;
        for (i, item) in case["script"].as_array().unwrap().iter().enumerate() {
            let a = &item["act"];
            let f = |k: &str| a[k].as_f64().unwrap();
            let arg = |j: usize| a["args"][j].as_f64().unwrap();
            let mut rec = Recorder::new(Some(&FakeMeasure));
            match a["do"].as_str().unwrap() {
                "config" => tag.set_config(&config(&a["config"]), &mut rng),
                "draw" => tag.draw_collar_tag(&mut rec, arg(0), arg(1), arg(2), arg(3), a["args"][4].as_bool().unwrap()),
                "step" => tag.step(arg(0), arg(1), arg(2), arg(3)),
                "glint" => tag.trigger_glint(),
                "kick" => tag.kick(f("strength"), &mut rng),
                "impulse" => tag.on_typing_impulse(f("side")),
                "paint" => {
                    tag.step(f("dt"), f("sway"), 0.0, 0.0);
                    let moving = tag.is_animating();
                    if moving || collar_dirty {
                        collar_dirty = moving;
                        rec.clear_rect(0.0, 0.0, 160.0, 90.0);
                        tag.draw_collar_tag(&mut rec, 80.0, 14.0, 58.0, 0.0, false);
                    }
                }
                other => panic!("{name}: unknown action {other}"),
            }
            let want = item["ops"].as_array().unwrap();
            let got = &rec.ops;
            let at = format!("case {name}, action {i} {a}");
            if let Some((j, (g, w))) = got.iter().zip(want).enumerate().find_map(|(j, (g, w))| diff(g, w, "").map(|_| (j, (g, w)))) {
                panic!("{at}: op {j} differs ({})\n  got  {g}\n  want {w}", diff(g, w, "op").unwrap());
            }
            assert_eq!(got.len(), want.len(), "{at}: {} ops, the JS drew {}; first extra: {:?}", got.len(), want.len(), got.get(want.len()).or(want.get(got.len())));
            actions += 1;
            ops += got.len();
        }
    }
    println!("{} cases, {actions} actions, {ops} ops agree", cases.len());
}
