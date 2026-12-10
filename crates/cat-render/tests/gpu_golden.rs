//! GPU golden tests: offscreen renders compared with PNGs in tests/golden (scripts/test-gpu.sh, macOS).
//! UPDATE_GOLDEN=1 rewrites the PNGs; check a rewritten one by eye before committing it.
#![cfg(feature = "gpu-tests")]
use cat_render::offscreen::{decode_png, render_png};
use cat_render::{Gpu, Renderer3d};
use cat_core::behaviour::{ModelCall, Mood, Opt};
use cat_core::looks::{Collar, CustomCoat, NameTagConfig};
use cat_scene3d::Cat3d;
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
