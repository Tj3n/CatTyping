//! Canvas painter parity: runs the ported painters (cat_scene3d::paint) on cat-canvas's Recorder with the inputs each
//! case of fixtures/canvas/*.json had in WebKit (scripts/parity/canvas3d.sh), and compares the op lists with the
//! ones WebKit recorded for the JS. The pixels (`png`) are tested elsewhere. The coat objects come from
//! fixtures/canvas/coats.json (scripts/parity/canvas/coats.mjs reads the painted coat out of the real model).
use cat_canvas::{Canvas2d, Recorder, TextMeasure};
use cat_scene3d::paint::coat::{paint_coat, COAT_TEXTURE_SIZE};
use cat_scene3d::paint::glass::{draw_glass_paw, GLASS_PAD_COLOR};
use cat_scene3d::paint::labels::{key_label_width, paint_key_label, KEY_LABEL_HEIGHT};
use cat_scene3d::paint::spiral::{paint_spiral, SPIRAL_SIZE};
use cat_scene3d::paint::Coat;
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;

fn fixture(name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/canvas").join(format!("{name}.json"));
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).unwrap()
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

/// Compares one canvas's ops with the fixture's and its size; the first difference, op by op, then the length.
fn check(case: &str, canvas: &Value, w: f64, h: f64, ops: &[Value]) -> Result<(), String> {
    let role = canvas["role"].as_str().unwrap();
    if (canvas["w"].as_f64(), canvas["h"].as_f64()) != (Some(w), Some(h)) {
        return Err(format!("{case}/{role}: canvas {w} x {h}, want {} x {}", canvas["w"], canvas["h"]));
    }
    let want = canvas["ops"].as_array().unwrap();
    if let Some(d) = ops.iter().zip(want).enumerate().find_map(|(i, (g, w))| diff(g, w, &format!("{case}/{role} op {i}"))) {
        return Err(d);
    }
    if ops.len() != want.len() {
        let i = ops.len().min(want.len());
        return Err(format!("{case}/{role}: {} ops, want {}; first extra op {i}: got {:?}, want {:?}", ops.len(), want.len(), ops.get(i), want.get(i)));
    }
    Ok(())
}

/// Every failure, then one panic, so a run shows every case that drifted.
fn report(errors: Vec<String>) {
    assert!(errors.is_empty(), "{} canvas(es) differ:\n{}", errors.len(), errors.join("\n"));
}

/// The painted coat as JSON (coats.mjs) -> Coat. Every key must be a Coat field, so a coat field the port does not
/// carry fails here instead of being dropped.
fn coat(v: &Value) -> Coat {
    let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    let b = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
    let known = [
        "id", "dark", "pale", "pattern", "fur", "patch", "line", "eye", "eye2", "eyeBottom", "eye2Bottom", "pupil", "pupil2",
        "whisker", "whiskerOut", "stripe", "inner", "brow", "ear", "tail", "mask", "lid", "leg", "legTop", "legFade", "blaze",
        "shut", "paw", "patchA", "patchB", "ring", "ringWide",
    ];
    for k in v.as_object().unwrap().keys() {
        assert!(known.contains(&k.as_str()), "coat field {k} has no Coat field");
    }
    Coat {
        id: s("id").unwrap(),
        dark: b("dark"),
        pale: b("pale"),
        pattern: s("pattern").unwrap_or_default(),
        fur: s("fur").unwrap(),
        patch: s("patch").unwrap(),
        line: s("line").unwrap(),
        eye: s("eye").unwrap(),
        eye2: s("eye2"),
        eye_bottom: s("eyeBottom"),
        eye2_bottom: s("eye2Bottom"),
        pupil: s("pupil"),
        pupil2: s("pupil2"),
        whisker: s("whisker").unwrap(),
        whisker_out: s("whiskerOut"),
        stripe: s("stripe").unwrap(),
        inner: s("inner").unwrap(),
        brow: b("brow"),
        ear: s("ear"),
        tail: s("tail"),
        mask: s("mask"),
        lid: s("lid"),
        leg: s("leg"),
        leg_top: s("legTop"),
        leg_fade: v.get("legFade").map(|f| [f[0].as_f64().unwrap(), f[1].as_f64().unwrap()]),
        blaze: v.get("blaze").and_then(Value::as_f64),
        shut: s("shut"),
        paw: s("paw"),
        patch_a: s("patchA"),
        patch_b: s("patchB"),
        ring: s("ring"),
        ring_wide: b("ringWide"),
    }
}

#[test]
fn coats_match_webkit() {
    let coats = fixture("coats");
    let coats = coats.as_object().unwrap();
    // coats.json must cover every coat case WebKit recorded.
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/canvas");
    let mut cases: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.unwrap().file_name().to_str().and_then(|n| n.strip_suffix(".json")).map(str::to_string))
        .filter(|n| n.starts_with("coat-"))
        .collect();
    cases.sort();
    assert_eq!(cases.len(), coats.len(), "coats.json has {:?}, fixtures {cases:?}", coats.keys().collect::<Vec<_>>());
    let mut errors = Vec::new();
    for case in &cases {
        let entry = coats.get(case).unwrap_or_else(|| panic!("coats.json: no {case}"));
        let c = coat(&entry["coat"]);
        let band = entry["collarBand"].as_object().map(|b| (b["color"].as_str().unwrap(), b["edge"].as_str().unwrap()));
        let (mut body, mut head, mut tail) = (Recorder::new(None), Recorder::new(None), Recorder::new(None));
        let ringed = paint_coat(&mut body, &mut head, &mut tail, &c, band);
        assert_eq!(ringed, !tail.ops.is_empty(), "{case}: paint_coat's return and the tail canvas disagree");
        let fx = fixture(case);
        let roles: HashMap<&str, &Vec<Value>> = [("body", &body.ops), ("head", &head.ops), ("tail", &tail.ops)].into();
        let canvases = fx["canvases"].as_array().unwrap();
        assert_eq!(canvases.len(), 3, "{case}: body, head and tail");
        for canvas in canvases {
            let ops = roles[canvas["role"].as_str().unwrap()];
            if let Err(e) = check(case, canvas, COAT_TEXTURE_SIZE, COAT_TEXTURE_SIZE, ops) {
                errors.push(e);
            }
        }
    }
    report(errors);
}

/// The widths WebKit measured, by (font, text), from the fixture's measureText ops.
struct Measured(HashMap<(String, String), f64>);
impl TextMeasure for Measured {
    fn measure_text(&self, font: &str, text: &str) -> f64 {
        *self.0.get(&(font.to_string(), text.to_string())).unwrap_or_else(|| panic!("no WebKit width for {text:?} in {font:?}"))
    }
}

/// KEY_ROWS (catModel3d.js) on macOS, row by row: each key's label and width in key units.
const KEYS: [(&str, f64); 60] = [
    ("`", 1.0), ("1", 1.0), ("2", 1.0), ("3", 1.0), ("4", 1.0), ("5", 1.0), ("6", 1.0), ("7", 1.0), ("8", 1.0), ("9", 1.0),
    ("0", 1.0), ("-", 1.0), ("=", 1.0), ("⌫", 2.0),
    ("⇥", 1.5), ("Q", 1.0), ("W", 1.0), ("E", 1.0), ("R", 1.0), ("T", 1.0), ("Y", 1.0), ("U", 1.0), ("I", 1.0), ("O", 1.0),
    ("P", 1.0), ("[", 1.0), ("]", 1.0), ("\\", 1.5),
    ("⇪", 1.75), ("A", 1.0), ("S", 1.0), ("D", 1.0), ("F", 1.0), ("G", 1.0), ("H", 1.0), ("J", 1.0), ("K", 1.0), ("L", 1.0),
    (";", 1.0), ("'", 1.0), ("⏎", 2.25),
    ("⇧", 2.25), ("Z", 1.0), ("X", 1.0), ("C", 1.0), ("V", 1.0), ("B", 1.0), ("N", 1.0), ("M", 1.0), (",", 1.0), (".", 1.0),
    ("/", 1.0), ("⇧", 2.75),
    ("⌃", 1.25), ("⌥", 1.25), ("⌘", 1.25), ("space", 7.5), ("⌘", 1.25), ("⌥", 1.25), ("⌃", 1.25),
];

#[test]
fn key_labels_match_webkit() {
    let fx = fixture("labels");
    let canvases = fx["canvases"].as_array().unwrap();
    let mut widths = HashMap::new();
    for canvas in canvases {
        let mut font = String::new();
        for op in canvas["ops"].as_array().unwrap() {
            match op[0].as_str().unwrap() {
                "font" => font = op[1].as_str().unwrap().to_string(),
                "measureText" => {
                    widths.insert((font.clone(), op[1].as_str().unwrap().to_string()), op[2].as_f64().unwrap());
                }
                _ => {}
            }
        }
    }
    let measured = Measured(widths);
    assert_eq!(canvases.len(), KEYS.len(), "one label canvas per key");
    let mut errors = Vec::new();
    for (canvas, &(label, key_width)) in canvases.iter().zip(&KEYS) {
        let mut r = Recorder::new(Some(&measured));
        paint_key_label(&mut r, label, key_width);
        if let Err(e) = check(&format!("labels {label:?}"), canvas, key_label_width(key_width), KEY_LABEL_HEIGHT, &r.ops) {
            errors.push(e);
        }
    }
    report(errors);
}

#[test]
fn spiral_matches_webkit() {
    let fx = fixture("spiral");
    let mut r = Recorder::new(None);
    paint_spiral(&mut r);
    report(check("spiral", &fx["canvases"][0], SPIRAL_SIZE, SPIRAL_SIZE, &r.ops).err().into_iter().collect());
}

#[test]
fn glass_paws_match_webkit() {
    // cases.mjs: the fill and outline each case painted with.
    let mut errors = Vec::new();
    for (case, fill, line) in [("glass-paw-tuxedo", "#f8f6ef", "#f1eee2"), ("glass-paw-pale", "#e9973f", "#b5b1a2")] {
        let fx = fixture(case);
        let mut r = Recorder::new(None);
        r.clear_rect(0.0, 0.0, 256.0, 256.0);
        draw_glass_paw(&mut r, 128.0, 128.0, 232.0, fill, line, GLASS_PAD_COLOR);
        errors.extend(check(case, &fx["canvases"][0], 256.0, 256.0, &r.ops).err());
    }
    report(errors);
}
