//! GPU golden tests: offscreen renders compared with PNGs in tests/golden (scripts/test-gpu.sh, macOS).
//! UPDATE_GOLDEN=1 rewrites the PNGs; check a rewritten one by eye before committing it.
#![cfg(feature = "gpu-tests")]
use cat_render::offscreen::{decode_png, render_png};
use cat_render::Gpu;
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
    let png = render_png(&gpu, cat.meshes(), &cat.draw_list(), 630, 660, 1.0).unwrap();
    compare("spike-pose.png", &png, 5);
}
