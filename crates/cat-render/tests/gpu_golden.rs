//! GPU golden tests: offscreen renders compared with PNGs in tests/golden (scripts/test-gpu.sh, macOS).
//! UPDATE_GOLDEN=1 rewrites the PNGs; check a rewritten one by eye before committing it.
#![cfg(feature = "gpu-tests")]
use cat_render::offscreen::{decode_png, render_png};
use cat_render::{Gpu, Renderer3d};
use cat_core::behaviour::{ModelCall, Mood, Opt};
use cat_core::looks::{CoatLayers, CoatStyle, Collar, CustomCoat, NameTagConfig};
use cat_core::skins::Coat3dColors;
use cat_scene3d::{Cat3d, FxDraw, FxKind, FxRamp};
use serde_json::json;
use std::path::Path;

/// Fails when more than `per_mille` / 1000 of the pixels differ by more than 16/255 in a channel.
fn compare(name: &str, png: &[u8], per_mille: usize) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden").join(name);
    if std::env::var("UPDATE_GOLDEN").is_ok() {
        std::fs::write(&path, png).unwrap();
    }
    let (w, h, want) = decode_png(&std::fs::read(&path).unwrap()).unwrap();
    let (gw, gh, got) = decode_png(png).unwrap();
    assert_eq!((gw, gh), (w, h), "size of {name}");
    let differ = want.as_chunks::<4>().0.iter().zip(got.as_chunks::<4>().0)
        .filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 16))
        .count();
    assert!(differ * 1000 <= (w * h) as usize * per_mille, "{name}: {differ} of {} pixels differ by more than 16/255", w * h);
}

#[test]
fn golden_spike_pose() {
    // The K53 window: 630 x 660 at 1x (side-B.png), the cat settled for a second.
    let mut cat = Cat3d::new(630.0, 660.0, 0.0);
    for i in 1..=60 {
        cat.animate(i as f64 * 16.0);
    }
    let gpu = Gpu::new().expect("a GPU adapter");
    let png = render_png(&gpu, cat.meshes(), cat.textures(), &cat.draw_list(), 630, 660, 1.0).unwrap();
    compare("spike-pose.png", &png, 5);
}

/// K104: every effect kind at age 0.3 round the settled cat, at 1x and 2x: puffs of smoke, dust and fire, a flame and a
/// ring down the left; a glow, a flare, sparks and motes down the right; smoke and the lock-on ring in front of the
/// cat, a puff half behind its head (the depth test and the ink edge), and the beam across the frame.
#[test]
fn golden_fx_sheet() {
    use FxKind::*;
    use FxRamp::*;
    let mut cat = Cat3d::new(630.0, 660.0, 0.0);
    for i in 1..=60 {
        cat.animate(i as f64 * 16.0);
    }
    let fx = |kind, ramp, at: [f32; 3], size, to: [f32; 3], seed| FxDraw { kind, ramp, at, to, size, spin: 0.0, age: 0.3, alpha: 1.0, seed };
    let still = [0.0; 3];
    let mut list = cat.draw_list();
    list.fx = vec![
        fx(Puff, Smoke, [-1.9, 3.7, 0.45], 0.85, still, 1.0),
        fx(Puff, Dust, [-1.9, 2.8, 0.45], 0.8, still, 2.0),
        fx(Puff, Fire, [-1.9, 1.95, 0.45], 0.8, still, 3.0),
        fx(Flame, Fire, [-1.9, 1.1, 0.45], 0.8, still, 4.0),
        fx(Ring, White, [-1.6, 0.35, 0.8], 0.7, still, 5.0),
        fx(Puff, Smoke, [0.8, 2.75, -0.4], 0.8, still, 6.0),
        fx(Puff, Smoke, [0.5, 2.0, 1.5], 0.6, still, 7.0),
        fx(Ring, Red, [-0.3, 1.7, 1.3], 0.55, still, 8.0),
        fx(Glow, Atomic, [1.9, 3.7, 0.45], 0.8, still, 9.0),
        fx(Flare, White, [1.9, 2.8, 0.45], 0.8, still, 10.0),
        fx(Spark, Fire, [1.95, 2.0, 0.45], 0.07, [4.0, 2.0, 0.0], 11.0),
        fx(Spark, Fire, [1.85, 1.9, 0.45], 0.06, [1.5, -4.0, 0.0], 12.0),
        fx(Spark, Fire, [1.8, 2.05, 0.45], 0.05, [-3.0, 3.0, 0.0], 13.0),
        fx(Mote, Ember, [1.75, 1.25, 0.45], 0.12, still, 14.0),
        fx(Mote, Atomic, [2.05, 1.15, 0.45], 0.1, still, 15.0),
        fx(Beam, Atomic, [-2.4, 0.95, 1.3], 0.32, [2.4, 0.65, 1.3], 0.0),
    ];
    let gpu = Gpu::new().expect("a GPU adapter");
    for (name, (w, h), ratio) in [("fx-sheet.png", (630, 660), 1.0), ("fx-sheet-2x.png", (1260, 1320), 2.0)] {
        let png = render_png(&gpu, cat.meshes(), cat.textures(), &list, w, h, ratio).unwrap();
        compare(name, &png, 5);
    }
}

/// K104: the robot battle's power effects at age 0.3 round the settled cat: two flame wisps, a full ring of light and a
/// turned crescent down the left; a starburst, soot chunks and dark smoke down the right; the beam as a cone across the
/// frame, narrow at the left end and wide at the right.
#[test]
fn golden_fx_power() {
    use FxKind::*;
    use FxRamp::*;
    let mut cat = Cat3d::new(630.0, 660.0, 0.0);
    for i in 1..=60 {
        cat.animate(i as f64 * 16.0);
    }
    let fx = |kind, ramp, at: [f32; 3], size, to: [f32; 3], spin, seed| FxDraw { kind, ramp, at, to, size, spin, age: 0.3, alpha: 1.0, seed };
    let still = [0.0; 3];
    let mut list = cat.draw_list();
    list.fx = vec![
        fx(Wisp, Atomic, [-2.0, 3.6, 0.45], 0.6, still, 0.4, 1.0),
        fx(Wisp, Atomic, [-1.7, 3.6, 0.45], 0.5, still, -0.3, 2.0),
        fx(Arc, Atomic, [-1.85, 2.6, 0.45], 0.8, still, 0.0, 3.0),
        fx(Arc, Atomic, [-1.85, 1.7, 0.45], 0.8, [2.0, 0.0, 0.0], 0.6, 4.0),
        fx(Burst, Atomic, [1.85, 3.4, 0.45], 1.0, still, 0.0, 5.0),
        fx(Chunk, Soot, [1.7, 2.45, 0.45], 0.16, still, 0.3, 6.0),
        fx(Chunk, Soot, [2.0, 2.35, 0.45], 0.12, still, 1.1, 7.0),
        fx(Puff, Soot, [1.85, 1.6, 0.45], 0.7, still, 0.0, 8.0),
        fx(Beam, Atomic, [-2.4, 0.95, 1.3], 0.2, [2.4, 0.65, 1.3], 1.0, 0.0),
    ];
    let gpu = Gpu::new().expect("a GPU adapter");
    compare("fx-power.png", &render_png(&gpu, cat.meshes(), cat.textures(), &list, 630, 660, 1.0).unwrap(), 5);
}

/// A cat after `calls` (time, call), animated in 16 ms frames to `end` ms, rendered at 1x with CoreText measures.
fn render_after(calls: Vec<(f64, ModelCall)>, end: f64) -> Vec<u8> {
    let mut cat = Cat3d::new(630.0, 660.0, 0.0);
    cat.set_text_measure(Box::new(cat_text::Fonts::new()));
    let mut calls = calls.into_iter().peekable();
    let mut t = 16.0;
    while t <= end {
        while let Some((_, call)) = calls.next_if(|(at, _)| *at <= t) {
            cat.call(&call, t);
        }
        cat.animate(t);
        t += 16.0;
    }
    let gpu = Gpu::new().expect("a GPU adapter");
    render_png(&gpu, cat.meshes(), cat.textures(), &cat.draw_list(), 630, 660, 1.0).unwrap()
}

fn opts(o: Vec<Opt>) -> ModelCall {
    ModelCall::SetOptions(o)
}

/// The coat textures (P2.3): a patched preset, a pointed one, a custom coat with tail rings and a bib.
#[test]
fn golden_coats() {
    for (name, coat) in [("coat-calico.png", "calico"), ("coat-siamese.png", "siamese"), ("coat-tabby.png", "tabby")] {
        compare(name, &render_after(vec![(16.0, opts(vec![Opt::Coat(coat.into())]))], 1000.0), 5);
    }
    let s = |v: &str| Some(v.to_string());
    let custom = CustomCoat { fur: s("#a08a6c"), pattern: s("tabbyWhite"), ring: s("#4d3d2b"), ring_wide: Some(true), bib: Some(true), ..Default::default() };
    let calls = vec![(16.0, opts(vec![Opt::CustomCoat(Box::new(custom)), Opt::Coat("custom".into())]))];
    compare("coat-custom-rings.png", &render_after(calls, 1000.0), 5);
}

/// K71: layers and colours over a base coat, with opacity, and the painted arms in the glass swipe.
#[test]
fn golden_custom_coats() {
    let styled = |base: &str, colors: serde_json::Value, layers: serde_json::Value| {
        let style = CoatStyle { layers: CoatLayers::from_json(&layers), colors: Coat3dColors::from_json(&colors) };
        (16.0, opts(vec![Opt::Style(Box::new(style)), Opt::Coat(base.into())]))
    };
    let mackerel = styled("tabby", json!({"bodyColor": "#b9824f", "markingColor": "#5a3a24"}), json!({"marking": "mackerel", "markingOpacity": 0.9, "chest": "tuxedo", "face": "muzzle", "patchesOpacity": 0.96}));
    compare("custom-mackerel-tuxedo.png", &render_after(vec![mackerel], 1000.0), 5);
    let tortie = styled("white", json!({"bodyColor": "#6b4f3f", "pointsColor": "#3a3735"}), json!({"marking": "tortie", "markingOpacity": 0.6, "chest": "cow", "face": "blaze", "patchesOpacity": 0.8, "points": true, "pointsOpacity": 0.5}));
    compare("custom-tortie-mix.png", &render_after(vec![tortie], 1000.0), 5);
    let rosette = styled("orange", json!({"bodyColor": "#cdb393"}), json!({"marking": "rosette", "chest": "light", "patchesOpacity": 0.8}));
    let wheel = (0..20).map(|i| (100.0 + i as f64 * 48.0, ModelCall::Wheel { delta: -120, glass: -1, still: false }));
    compare("custom-rosette-glass.png", &render_after(std::iter::once(rosette).chain(wheel.clone()).collect(), 1100.0), 5);
    let cow = styled("tabby", json!({}), json!({"chest": "cow", "patchesOpacity": 0.96}));
    compare("custom-cow-glass.png", &render_after(std::iter::once(cow).chain(wheel).collect(), 1100.0), 5);
}

/// K77: the arm is far narrower than its texture, and the marking on it stays as crisp as the body's at the pet's size.
#[test]
fn arm_markings_stay_crisp_at_the_pets_size() {
    let (w, h) = (440u32, 460u32);
    let mut cat = Cat3d::new(w as f64, h as f64, 0.0);
    let style = CoatStyle {
        layers: CoatLayers::from_json(&json!({"marking": "rosette", "armMarking": true, "markingOpacity": 1.0})),
        colors: Coat3dColors::from_json(&json!({"bodyColor": "#ffffff", "markingColor": "#ff0000"})),
    };
    cat.call(&opts(vec![Opt::Style(Box::new(style)), Opt::Coat("white".into())]), 16.0);
    for i in 1..=60 {
        cat.animate(i as f64 * 16.0);
    }
    let gpu = Gpu::new().expect("a GPU adapter");
    let px = decode_png(&render_png(&gpu, cat.meshes(), cat.textures(), &cat.draw_list(), w, h, 1.0).unwrap()).unwrap().2;
    // The lower arms. A crisp ring has pixels of the marking's own red; a blurred one is pink all over.
    let (mut marked, mut solid) = (0, 0);
    for y in 285..340 {
        for x in (185..208).chain(225..250) {
            let p = &px[((y * w + x) * 4) as usize..][..3];
            marked += (p[0] > 230 && p[1] < 215) as u32;
            solid += (p[0] > 230 && p[1] < 60) as u32;
        }
    }
    assert!(marked > 300 && solid * 3 > marked, "{solid} of {marked} marked pixels have the marking's full colour");
}

/// The collar's name tag canvas (PingFang SC) and the cap letters (SF Pro Rounded).
#[test]
fn golden_collar_and_letters() {
    let tag = NameTagConfig { name: "Mochi".into(), ..NameTagConfig::default() };
    let calls = vec![(16.0, opts(vec![Opt::Collar(Box::new(Collar { tag, on: true })), Opt::CapLetters(true)]))];
    compare("collar-letters.png", &render_after(calls, 1500.0), 5);
}

/// The glass paw sprite (premultiplied, no depth) mid-scroll, and the dizzy spiral eyes.
#[test]
fn golden_glass_and_spiral() {
    let wheel: Vec<_> = (0..20).map(|i| (100.0 + i as f64 * 48.0, ModelCall::Wheel { delta: -120, glass: -1, still: false })).collect();
    compare("glass-paw.png", &render_after(wheel, 1100.0), 5);
    let dizzy = vec![(16.0, ModelCall::SetMood { mood: Some(Mood::Dizzy), ms: Some(3000.0) })];
    compare("spiral.png", &render_after(dizzy, 800.0), 5);
}

/// A renderer the device rejects is an Err (the app keeps the JS renderer), not a panic that aborts the app.
#[test]
fn rejected_renderer_is_an_error() {
    let cat = Cat3d::new(630.0, 660.0, 0.0);
    let gpu = Gpu::new().expect("a GPU adapter");
    let caps = cat.draw_list().caps.len();
    assert!(Renderer3d::new(&gpu, cat.meshes(), caps, 100_000, 64).is_err());
    // Errors later on are logged, not fatal: a resize past the device limit leaves the app running.
    let mut ok = Renderer3d::new(&gpu, cat.meshes(), caps, 64, 64).expect("a small renderer");
    ok.resize(&gpu, 100_000, 64);
}

/// The native app's collar (bell and fish painted once, swung by the GPU) draws as the canvas repainted at the
/// swing's angles: the tag mid-swing after the kick of a new name.
#[test]
fn collar_swung_on_the_gpu_matches_the_canvas() {
    let render = |on_gpu: bool| {
        let mut cat = Cat3d::new(630.0, 660.0, 0.0);
        cat.set_text_measure(Box::new(cat_text::Fonts::new()));
        cat.set_swing_on_gpu(on_gpu);
        let tag = NameTagConfig { name: "Mochi".into(), enabled: true, ..NameTagConfig::default() };
        cat.call(&opts(vec![Opt::Collar(Box::new(Collar { tag, on: true }))]), 16.0);
        for i in 2..=8 {
            cat.animate(i as f64 * 16.0);
        }
        let gpu = Gpu::new().expect("a GPU adapter");
        decode_png(&render_png(&gpu, cat.meshes(), cat.textures(), &cat.draw_list(), 630, 660, 1.0).unwrap()).unwrap().2
    };
    let (canvas, swung) = (render(false), render(true));
    let differ = canvas.as_chunks::<4>().0.iter().zip(swung.as_chunks::<4>().0)
        .filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 16))
        .count();
    // Sampling the turned bitmap blurs edges a little (151 pixels, most within 48/255); the wrong turn gives ~1000.
    assert!(differ <= 200, "{differ} pixels differ by more than 16/255");
}
