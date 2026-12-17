//! K63: renders for tuning an accessory's sway (`scripts/hats/sway-preview.sh`), off screen.
//! Args: sheet <out.png> <id>          two rows of 10 frames at 2x: after one key, after a head turn
//!       poses <out.png> <id>          5 frames at 2x: the head straight, then as far left, right, up and down as it goes
//!       clip <dir> <id> <scale 1|2>   30 fps frames <dir>/NNN.png: typing, a fast burst, a mouse reach, a head turn
//! The id "scarf" wears the scarf (red) instead of a hat, in a bigger window.
use cat_core::behaviour::{ModelCall, Opt};
use cat_core::looks::{Collar, NameTagConfig};
use cat_render::offscreen::{decode_png, encode_png, render_png};
use cat_render::Gpu;
use cat_scene3d::Cat3d;

const BG: [u8; 3] = [118, 124, 136];
const STEP: f64 = 1000.0 / 60.0;

fn size(id: &str) -> (u32, u32) {
    if id == "scarf" { (630, 660) } else { (420, 440) }
}

/// The head of a 2x frame (x, y, w, h); the head and chest for the scarf.
fn crop(id: &str) -> (u32, u32, u32, u32) {
    if id == "scarf" { (290, 260, 680, 900) } else { (180, 0, 480, 420) }
}

fn new_cat(id: &str) -> Cat3d {
    let (w, h) = size(id);
    let mut cat = Cat3d::new(w as f64, h as f64, 0.0);
    let opts = if id == "scarf" {
        let tag = NameTagConfig { enabled: false, collar_enabled: Some(false), scarf: true, strap: "#d7263d".into(), ..Default::default() };
        vec![Opt::Collar(Box::new(Collar { on: false, tag })), Opt::Everywhere(true)]
    } else {
        vec![Opt::Everywhere(true), Opt::Hat(id.into())]
    };
    cat.call(&ModelCall::SetOptions(opts), 16.0);
    cat
}

fn keys(cat: &mut Cat3d, k: &[&str], t: f64) {
    cat.call(&ModelCall::SetInput { keys: k.iter().map(|s| s.to_string()).collect(), buttons: vec![], tail: vec![] }, t);
}

/// The frame at `scale`, flattened over the background.
fn frame(gpu: &Gpu, cat: &Cat3d, scale: u32, id: &str) -> (u32, u32, Vec<u8>) {
    let (w, h) = (size(id).0 * scale, size(id).1 * scale);
    let png = render_png(gpu, cat.meshes(), cat.textures(), &cat.draw_list(), w, h, scale as f32).unwrap();
    let (w, h, mut px) = decode_png(&png).unwrap();
    for p in px.chunks_mut(4) {
        let a = p[3] as u32;
        for (c, bg) in BG.iter().enumerate() {
            p[c] = ((p[c] as u32 * a + *bg as u32 * (255 - a)) / 255) as u8;
        }
        p[3] = 255;
    }
    (w, h, px)
}

fn sheet(gpu: &Gpu, out: &str, id: &str) {
    let at = [0.0, 33.0, 66.0, 100.0, 150.0, 200.0, 300.0, 500.0, 800.0, 1200.0];
    let (cx, cy, cw, ch) = crop(id);
    let mut sheet = vec![0u8; (cw * 10 * ch * 2 * 4) as usize];
    for row in 0..2 {
        let mut cat = new_cat(id);
        let start = 1500.0;
        let mut t = STEP;
        // Settle first; row 1 looks far left before the turn.
        while t < start {
            if row == 1 {
                cat.call(&ModelCall::LookAt { x: -3.0, y: 0.3 }, t);
            }
            cat.animate(t);
            t += STEP;
        }
        for (col, ms) in at.iter().enumerate() {
            while t <= start + ms {
                match row {
                    0 => keys(&mut cat, if t < start + 80.0 { &["KeyF"] } else { &[] }, t),
                    _ => cat.call(&ModelCall::LookAt { x: 4.0, y: 0.3 }, t),
                }
                cat.animate(t);
                t += STEP;
            }
            let (w, _, px) = frame(gpu, &cat, 2, id);
            for y in 0..ch {
                let src = (((cy + y) * w + cx) * 4) as usize;
                let dst = (((row * ch + y) * cw * 10 + col as u32 * cw) * 4) as usize;
                sheet[dst..dst + (cw * 4) as usize].copy_from_slice(&px[src..src + (cw * 4) as usize]);
            }
        }
    }
    std::fs::write(out, encode_png(&sheet, cw * 10, ch * 2).unwrap()).unwrap();
}

/// Where a hat shows a gap or lets the head through: straight, full left, right, up, down.
fn poses(gpu: &Gpu, out: &str, id: &str) {
    let at = [None, Some((-4.0, 0.0)), Some((4.0, 0.0)), Some((0.0, -4.0)), Some((0.0, 4.0))];
    let mut strip = Vec::new();
    let (mut w, mut h) = (0, 0);
    for look in at {
        let mut cat = new_cat(id);
        let mut t = STEP;
        while t < 2000.0 {
            if let Some((x, y)) = look {
                // The head goes all the way only while the cat follows a moving mouse.
                cat.call(&ModelCall::LookAt { x, y }, t);
                cat.call(&ModelCall::MouseMoved, t);
            }
            cat.animate(t);
            t += STEP;
        }
        let (fw, fh, px) = frame(gpu, &cat, 2, id);
        (w, h) = (fw, fh);
        strip.push(px);
    }
    let row = (w * 4) as usize;
    let sheet: Vec<u8> = (0..h as usize).flat_map(|y| strip.iter().flat_map(move |px| px[y * row..][..row].iter().copied())).collect();
    std::fs::write(out, encode_png(&sheet, w * 5, h).unwrap()).unwrap();
}

/// Typing at 5 keys a second (0.8-2 s), a fast burst at 8 (3.2-4.4 s), a mouse reach (5.6-6.6 s), the head turned far
/// left (7.4 s) then far right (9 s), still to 11 s; 30 fps from 0.6 s.
fn clip(gpu: &Gpu, dir: &str, id: &str, scale: u32) {
    let mut cat = new_cat(id);
    let ks = ["KeyF", "KeyJ", "KeyD", "KeyK"];
    let (mut t, mut i, mut n) = (STEP, 1, 0);
    while t <= 11000.0 {
        let k: &[&str] = if (800.0..2000.0).contains(&t) && (t - 800.0) % 200.0 < 90.0 {
            &ks[((t - 800.0) / 200.0) as usize % 4..][..1]
        } else if (3200.0..4400.0).contains(&t) && (t - 3200.0) % 125.0 < 60.0 {
            &ks[((t - 3200.0) / 125.0) as usize % 4..][..1]
        } else {
            &[]
        };
        keys(&mut cat, k, t);
        if (5600.0..6600.0).contains(&t) {
            cat.call(&ModelCall::PointerMoved { x: 900.0 + (t - 5600.0) * 0.4, y: 500.0 }, t);
            cat.call(&ModelCall::MouseMoved, t);
        }
        if (7400.0..9000.0).contains(&t) {
            cat.call(&ModelCall::LookAt { x: -3.0, y: 0.3 }, t);
        } else if (9000.0..10000.0).contains(&t) {
            cat.call(&ModelCall::LookAt { x: 4.0, y: 0.3 }, t);
        }
        cat.animate(t);
        if t >= 600.0 && i % 2 == 0 {
            let (w, h, px) = frame(gpu, &cat, scale, id);
            std::fs::write(format!("{dir}/{n:03}.png"), encode_png(&px, w, h).unwrap()).unwrap();
            n += 1;
        }
        t += STEP;
        i += 1;
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let gpu = Gpu::new().unwrap();
    match (a.get(1).map(String::as_str), a.len()) {
        (Some("sheet"), 4) => sheet(&gpu, &a[2], &a[3]),
        (Some("poses"), 4) => poses(&gpu, &a[2], &a[3]),
        (Some("clip"), 5) => clip(&gpu, &a[2], &a[3], a[4].parse().unwrap()),
        _ => {
            eprintln!("usage: sway_preview sheet <out.png> <id> | poses <out.png> <id> | clip <dir> <id> <scale>");
            std::process::exit(2);
        }
    }
}
