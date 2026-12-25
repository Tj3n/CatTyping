//! K114: renders of the moods of the eyes, off screen.
//! Args: sheet <out.png> <coat> <mood>...   a row per mood, 8 moments of it at 2x, the head only
//!       clip <dir> <coat> <mood>...        30 fps frames <dir>/NNN.png, the moods one after another
use cat_core::behaviour::{ModelCall, Mood, Opt};
use cat_render::offscreen::{decode_png, encode_png, render_png};
use cat_render::Gpu;
use cat_scene3d::Cat3d;

const STEP: f64 = 1000.0 / 60.0;
const BG: [u8; 3] = [118, 124, 136];

fn mood(name: &str) -> (Mood, f64) {
    match name {
        "sparkle" => (Mood::Sparkle, 4000.0),
        "stars" => (Mood::Stars, 4000.0),
        "idea" => (Mood::Idea, 4000.0),
        "drowsy" => (Mood::Drowsy, 5200.0),
        _ => panic!("no mood {name}"),
    }
}

fn new_cat(coat: &str) -> Cat3d {
    let mut cat = Cat3d::new(420.0, 440.0, 0.0);
    cat.call(&ModelCall::SetOptions(vec![Opt::Everywhere(true), Opt::Coat(coat.into())]), 16.0);
    cat
}

fn frame(gpu: &Gpu, cat: &Cat3d, scale: u32) -> Vec<u8> {
    let png = render_png(gpu, cat.meshes(), cat.textures(), &cat.draw_list(), 420 * scale, 440 * scale, scale as f32).unwrap();
    let (_, _, mut px) = decode_png(&png).unwrap();
    for p in px.chunks_mut(4) {
        let a = p[3] as u32;
        for (c, bg) in BG.iter().enumerate() {
            p[c] = ((p[c] as u32 * a + *bg as u32 * (255 - a)) / 255) as u8;
        }
        p[3] = 255;
    }
    px
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 5 {
        eprintln!("usage: mood_preview sheet <out.png> <coat> <mood>... | clip <dir> <coat> <mood>...");
        std::process::exit(2);
    }
    let gpu = Gpu::new().unwrap();
    let (cw, ch) = (330, 330);
    let at = [100.0, 250.0, 600.0, 1400.0, 2000.0, 2400.0, 3300.0, 4150.0];
    let mut sheet = Vec::new();
    let (mut t, mut i, mut n) = (STEP, 0, 0);
    let mut cat = new_cat(&a[3]);
    for name in &a[4..] {
        let (m, ms) = mood(name);
        if a[1] == "sheet" {
            (cat, t) = (new_cat(&a[3]), STEP);
        }
        let start = t + 1500.0;
        let mut called = false;
        let mut row = Vec::new();
        while t < start + ms + 900.0 {
            if t >= start && !called {
                cat.call(&ModelCall::SetMood { mood: Some(m), ms: Some(ms) }, t);
                called = true;
            }
            cat.animate(t);
            if a[1] == "clip" && i % 2 == 0 {
                std::fs::write(format!("{}/{n:03}.png", a[2]), encode_png(&frame(&gpu, &cat, 1), 420, 440).unwrap()).unwrap();
                n += 1;
            }
            if a[1] == "sheet" && row.len() < at.len() && t >= start + at[row.len()] {
                row.push(frame(&gpu, &cat, 2));
            }
            t += STEP;
            i += 1;
        }
        for y in 60..60 + ch {
            for px in &row {
                let from = (y * 840 + 255) * 4;
                sheet.extend_from_slice(&px[from..from + cw * 4]);
            }
        }
    }
    if a[1] == "sheet" {
        let w = cw * at.len();
        std::fs::write(&a[2], encode_png(&sheet, w as u32, (sheet.len() / 4 / w) as u32).unwrap()).unwrap();
    }
}
