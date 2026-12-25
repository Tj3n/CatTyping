//! K71: whole-layer opacity (beginLayer / endLayer), on both rasters.
#![cfg(target_os = "macos")]
use cat_canvas::{replay, Canvas2d, Recorder, Style};
use cat_scene3d::paint::{coat, limbs, Coat};
use cat_text::Fonts;
use serde_json::Value;

/// As tests/pixels.rs: at most this share of pixels may differ by more than DIFF_LEVEL in any channel.
const DIFF_LEVEL: u8 = 24;
const MAX_SHARE: f64 = 0.01;

/// The canvas on CoreGraphics and on tiny-skia, premultiplied.
fn both(w: usize, h: usize, ops: &[Value]) -> [Vec<u8>; 2] {
    let fonts = Fonts::new();
    let mut mac = cat_raster::Raster::new(w, h, &fonts);
    replay(ops, &mut mac);
    let mut skia = cat_raster::skia::Raster::new(w, h, &fonts);
    replay(ops, &mut skia);
    [mac.premultiplied().to_vec(), skia.premultiplied().to_vec()]
}

#[test]
fn a_half_opaque_layer_does_not_darken_where_it_overlaps() {
    let mut rec = Recorder::new(None);
    let g: &mut dyn Canvas2d = &mut rec;
    g.set_fill_style(Style::color("#ffffff"));
    g.fill_rect(0.0, 0.0, 30.0, 10.0);
    g.begin_layer(0.5);
    g.set_fill_style(Style::color("#000000"));
    g.fill_rect(0.0, 0.0, 15.0, 10.0);
    g.fill_rect(5.0, 0.0, 15.0, 10.0);
    g.end_layer();
    for (name, px) in ["mac", "skia"].iter().zip(both(30, 10, &rec.ops)) {
        let at = |x: usize| px[(5 * 30 + x) * 4];
        assert!(at(2).abs_diff(128) <= 1, "{name} one rect: {}", at(2));
        assert!(at(10).abs_diff(128) <= 1, "{name} overlap: {}", at(10));
        assert_eq!(at(25), 255, "{name} outside");
    }
}

/// As the canvas's own beginLayer: what is set inside a layer ends with it.
#[test]
fn a_layer_gives_the_state_back() {
    let mut rec = Recorder::new(None);
    let g: &mut dyn Canvas2d = &mut rec;
    g.set_fill_style(Style::color("#ff0000"));
    g.begin_layer(0.5);
    g.set_fill_style(Style::color("#0000ff"));
    g.translate(100.0, 0.0);
    g.end_layer();
    g.fill_rect(0.0, 0.0, 10.0, 10.0);
    for px in both(10, 10, &rec.ops) {
        assert_eq!(px[..4], [255, 0, 0, 255]);
    }
}

#[test]
fn both_rasters_agree_on_three_half_transparent_layers() {
    let coat = Coat {
        pattern: "mackerel tuxedo muzzle points armmarks tailmarks armpatch tailtip".into(),
        fur: "#b9a083".into(),
        stripe: "#5f4a38".into(),
        patch: "#f4eee2".into(),
        mask: Some("#3a3735".into()),
        leg: Some("#3a3735".into()),
        leg_fade: Some([0.38, 0.62]),
        marking_opacity: Some(0.5),
        patches_opacity: Some(0.5),
        points_opacity: Some(0.5),
        ..Default::default()
    };
    let [mut body, mut head, mut tail, mut left, mut right] = [(); 5].map(|_| Recorder::new(None));
    assert!(coat::paint_coat(&mut body, &mut head, &mut tail, &coat, None));
    assert!(limbs::paint_arm(&mut left, &coat, 0) && limbs::paint_arm(&mut right, &coat, 1));
    let size = coat::COAT_TEXTURE_SIZE as usize;
    for (name, rec) in [("body", body), ("head", head), ("tail", tail), ("left arm", left), ("right arm", right)] {
        let [mac, skia] = both(size, size, &rec.ops);
        let over = mac.as_chunks::<4>().0.iter().zip(skia.as_chunks::<4>().0).filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > DIFF_LEVEL)).count();
        let share = over as f64 / (size * size) as f64;
        assert!(share <= MAX_SHARE, "{name}: {:.2}% differ", share * 100.0);
    }
}
