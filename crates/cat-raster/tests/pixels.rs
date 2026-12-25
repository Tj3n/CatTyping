//! The raster against WebKit: replays the op lists WebKit recorded for the JS painters
//! (crates/cat-scene3d/tests/fixtures/canvas, scripts/parity/canvas3d.sh) and compares the pixels with WebKit's
//! own PNG of the same canvas. Compared premultiplied, so the colour of nearly transparent pixels does not count.
#![cfg(target_os = "macos")]
use cat_canvas::replay;
use cat_raster::Raster;
use cat_text::Fonts;
use serde_json::Value;
use std::path::Path;

/// The threshold: per canvas, at most this share of pixels may differ by more than DIFF_LEVEL in any channel.
const DIFF_LEVEL: u8 = 24;
const MAX_SHARE: f64 = 0.01;
/// tiny-skia on the key-cap labels (case `labels`, one letter each): it fills cat_text's outlines, which match
/// CoreGraphics filling the same outlines within 1% of coverage, but WebKit draws CoreText's glyphs, which come out
/// about 8% heavier and up to a pixel to the left (W, 6). Windows' webview draws text its own way, so the gap is not
/// a Windows bug; the worst label is 5.6% (`W`).
const SKIA_LABELS_SHARE: f64 = 0.06;

fn base64(s: &str) -> Vec<u8> {
    let val = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        _ => 63,
    };
    let bytes: Vec<u8> = s.bytes().filter(|&c| c != b'=').map(val).collect();
    let mut out = Vec::new();
    for ch in bytes.chunks(4) {
        let n = ch.iter().enumerate().fold(0u32, |n, (i, &v)| n | (v as u32) << (18 - 6 * i));
        out.extend(&n.to_be_bytes()[1..ch.len()]);
    }
    out
}

fn png_rgba(data_url: &str) -> (usize, usize, Vec<u8>) {
    let bytes = base64(data_url.split_once(',').unwrap().1);
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::EXPAND);
    let mut reader = dec.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba, "WebKit writes RGBA");
    (info.width as usize, info.height as usize, buf)
}

fn premultiply(px: &[u8]) -> Vec<u8> {
    px.as_chunks::<4>().0.iter()
        .flat_map(|p| {
            let a = p[3] as u32;
            [(p[0] as u32 * a + 127) / 255, (p[1] as u32 * a + 127) / 255, (p[2] as u32 * a + 127) / 255, a].map(|c| c as u8)
        })
        .collect()
}

/// (share of pixels over DIFF_LEVEL, largest channel difference, mean channel difference).
fn diff(a: &[u8], b: &[u8]) -> (f64, u8, f64) {
    let (mut over, mut max, mut sum) = (0usize, 0u8, 0u64);
    for (p, q) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0) {
        let d = p.iter().zip(q).map(|(x, y)| x.abs_diff(*y)).max().unwrap();
        over += (d > DIFF_LEVEL) as usize;
        max = max.max(d);
        sum += p.iter().zip(q).map(|(x, y)| x.abs_diff(*y) as u64).sum::<u64>();
    }
    let n = a.len() / 4;
    (over as f64 / n as f64, max, sum as f64 / a.len() as f64)
}

/// Replays every recorded canvas through `draw` (width, height, ops -> premultiplied and straight RGBA) and checks
/// its pixels against WebKit's, with `labels_share` as MAX_SHARE for the `labels` case. RASTER_OUT=<dir> writes
/// `<prefix><case>-<i>.png`: WebKit's left, `draw`'s right.
fn check(prefix: &str, labels_share: f64, draw: impl Fn(usize, usize, &[Value], &Fonts) -> (Vec<u8>, Vec<u8>)) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cat-scene3d/tests/fixtures/canvas");
    let fonts = Fonts::new();
    let mut names: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    names.sort();
    let mut fails = Vec::new();
    let mut checked = 0;
    let out = std::env::var_os("RASTER_OUT");
    for path in names {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let Some(canvases) = v["canvases"].as_array() else { continue };
        let case = v["case"].as_str().unwrap();
        for (i, c) in canvases.iter().enumerate() {
            let png = c["png"].as_str().unwrap_or("");
            if png.is_empty() {
                continue;
            }
            let (w, h, want) = png_rgba(png);
            let (got, mine) = draw(w, h, c["ops"].as_array().unwrap(), &fonts);
            let (share, max, mean) = diff(&got, &premultiply(&want));
            let role: String = c["role"].as_str().unwrap().chars().take(40).collect();
            println!("{prefix}{case:>32} {i:>2} {role:<40} over {:>6.3}%  max {max:>3}  mean {mean:.3}", share * 100.0);
            if let Some(out) = &out {
                let mut img = vec![0u8; w * 2 * h * 4];
                for y in 0..h {
                    img[y * w * 8..y * w * 8 + w * 4].copy_from_slice(&want[y * w * 4..(y + 1) * w * 4]);
                    img[y * w * 8 + w * 4..(y + 1) * w * 8].copy_from_slice(&mine[y * w * 4..(y + 1) * w * 4]);
                }
                let f = std::fs::File::create(Path::new(out).join(format!("{prefix}{case}-{i}.png"))).unwrap();
                let mut e = png::Encoder::new(f, (w * 2) as u32, h as u32);
                e.set_color(png::ColorType::Rgba);
                e.write_header().unwrap().write_image_data(&img).unwrap();
            }
            checked += 1;
            if share > if case == "labels" { labels_share } else { MAX_SHARE } {
                fails.push(format!("{prefix}{case} {i} {role}: {:.3}% over {DIFF_LEVEL}", share * 100.0));
            }
        }
    }
    assert!(checked > 90, "only {checked} canvases");
    assert!(fails.is_empty(), "{} canvases over the threshold:\n{}", fails.len(), fails.join("\n"));
}

#[test]
fn raster_matches_webkit_pixels() {
    check("", MAX_SHARE, |w, h, ops, fonts| {
        let mut r = Raster::new(w, h, fonts);
        replay(ops, &mut r);
        (r.premultiplied().to_vec(), r.rgba())
    });
}

/// The tiny-skia backend Windows uses, against the same pixels.
#[test]
fn skia_raster_matches_webkit_pixels() {
    check("skia-", SKIA_LABELS_SHARE, |w, h, ops, fonts| {
        let mut r = cat_raster::skia::Raster::new(w, h, fonts);
        replay(ops, &mut r);
        (r.premultiplied().to_vec(), r.rgba())
    });
}
