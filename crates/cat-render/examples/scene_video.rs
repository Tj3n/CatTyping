//! K104: films an idle scene with the real renderer, off screen (`scripts/scene-video.sh`).
//! Args: <butterfly|keyboard|robot|party|arcade|leaf|coffee|groove> <dir> [--trackpad] [--left] [--coat <id>] [--hat <id>] [--collar <strap>] [--tune <json>] [--from <ms>] [--to <ms>]
//! --tune sets `tune` knobs; it needs a build with debug assertions.
//! Writes <dir>/frames/00000.png and on (60 fps, 2520 x 880: the frame at 2x over white, grey and near black side by
//! side) and <dir>/sheet.png (a 1x thumbnail every second over grey, 6 wide). --from / --to (ms of scene time) limit the
//! frames written; the model always steps from the start of the scene. --trackpad also films the half second before
//! the scene, where the pad shows turning into the robot.
use cat_core::behaviour::{IdleScene, ModelCall, Opt, ARCADE_SCENE_MS, COFFEE_SCENE_MS, LEAF_SCENE_MS, PARTY_SCENE_MS, ROBOT_SCENE_MS};
use cat_core::looks::{Collar, NameTagConfig};
use cat_render::offscreen::{encode_png, Offscreen};
use cat_render::Gpu;
use cat_scene3d::Cat3d;
use std::time::Instant;

const STEP: f64 = 1000.0 / 60.0;
const SIZE: (u32, u32) = (420, 440);
/// One frame at 2x.
const FRAME: (u32, u32) = (SIZE.0 * 2, SIZE.1 * 2);
const BACKGROUNDS: [u8; 3] = [255, 128, 17];
const SETTLE_FRAMES: u32 = 60;
/// Settling frames filmed before the scene with --trackpad.
const LEAD_FRAMES: u32 = 30;
const SHEET_COLUMNS: u32 = 6;

struct Args {
    /// None: K131's break to the music, no idle scene.
    kind: Option<IdleScene>,
    len: f64,
    dir: String,
    trackpad: bool,
    left: bool,
    coat: Option<String>,
    hat: Option<String>,
    collar: Option<String>,
    from: f64,
    to: Option<f64>,
}

fn usage() -> ! {
    eprintln!("usage: scene_video <butterfly|keyboard|robot|party|arcade|leaf|coffee|groove> <dir> [--trackpad] [--left] [--coat <id>] [--hat <id>] [--collar <strap>] [--tune <json>] [--from <ms>] [--to <ms>]");
    std::process::exit(2);
}

fn args() -> Args {
    let mut it = std::env::args().skip(1);
    let (kind, len) = match it.next().as_deref() {
        Some("butterfly") => (Some(IdleScene::Butterfly), 20_000.0),
        Some("keyboard") => (Some(IdleScene::Keyboard), 20_000.0),
        Some("robot") => (Some(IdleScene::Robot), ROBOT_SCENE_MS),
        Some("party") => (Some(IdleScene::Party), PARTY_SCENE_MS),
        Some("arcade") => (Some(IdleScene::Arcade), ARCADE_SCENE_MS),
        Some("leaf") => (Some(IdleScene::Leaf), LEAF_SCENE_MS),
        Some("coffee") => (Some(IdleScene::Coffee), COFFEE_SCENE_MS),
        Some("groove") => (None, 9_000.0),
        _ => usage(),
    };
    let mut a = Args { kind, len, dir: it.next().unwrap_or_else(|| usage()), trackpad: false, left: false, coat: None, hat: None, collar: None, from: 0.0, to: None };
    while let Some(flag) = it.next() {
        let mut value = || it.next().unwrap_or_else(|| usage());
        match flag.as_str() {
            "--trackpad" => a.trackpad = true,
            "--left" => a.left = true,
            "--coat" => a.coat = Some(value()),
            "--hat" => a.hat = Some(value()),
            "--collar" => a.collar = Some(value()),
            #[cfg(debug_assertions)]
            "--tune" => drop(cat_core::tune::load(Some(&value())).unwrap_or_else(|_| usage())),
            "--from" => a.from = value().parse().unwrap_or_else(|_| usage()),
            "--to" => a.to = Some(value().parse().unwrap_or_else(|_| usage())),
            _ => usage(),
        }
    }
    a
}

/// Runs the frame the model asked to be woken for, as the app's thread does. Steps on a grid of our own could land a
/// rounding error before the frame is due, and the model would drop it. False when it did not draw.
fn step(cat: &mut Cat3d, now: &mut f64) -> bool {
    *now = cat.next_frame_at().max(*now + 1.0);
    cat.animate(*now)
}

/// `rgba` (premultiplied) over a grey of `bg`, opaque, as the desktop composites the window: glow adds light.
fn flatten(rgba: &[u8], bg: u8) -> Vec<u8> {
    let mut out = rgba.to_vec();
    for p in out.as_chunks_mut::<4>().0 {
        let a = p[3] as u32;
        for c in &mut p[..3] {
            *c = (*c as u32 + (bg as u32 * (255 - a) + 127) / 255).min(255) as u8;
        }
        p[3] = 255;
    }
    out
}

/// Opaque `px` (w x h) at half the size: the mean of each 2 x 2.
fn halve(px: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(w / 2 * (h / 2) * 4);
    for y in 0..h / 2 {
        for x in 0..w / 2 {
            for c in 0..4 {
                let at = |dx: usize, dy: usize| px[((2 * y + dy) * w + 2 * x + dx) * 4 + c] as u32;
                out.push(((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8);
            }
        }
    }
    out
}

/// Renders the frame, writes it to `{frames}/{written:05}.png` (over the three backgrounds side by side) and counts
/// it. Returns the three flattened frames.
fn shoot(gpu: &Gpu, offscreen: &mut Offscreen, cat: &mut Cat3d, frames: &str, written: &mut u32) -> [Vec<u8>; 3] {
    let (w, h) = FRAME;
    let rgba = offscreen.frame(gpu, cat, 2.0).unwrap();
    let flat = BACKGROUNDS.map(|bg| flatten(&rgba, bg));
    let row = (w * 4) as usize;
    let strip: Vec<u8> = (0..h as usize).flat_map(|y| flat.iter().flat_map(move |f| f[y * row..][..row].iter().copied())).collect();
    std::fs::write(format!("{frames}/{written:05}.png"), encode_png(&strip, w * 3, h).unwrap()).unwrap();
    *written += 1;
    flat
}

fn main() {
    let a = args();
    let (w, h) = FRAME;
    let frames = format!("{}/frames", a.dir);
    std::fs::create_dir_all(&frames).unwrap();
    let gpu = Gpu::new().unwrap();
    let mut cat = Cat3d::new(SIZE.0 as f64, SIZE.1 as f64, 0.0);
    cat.set_text_measure(Box::new(cat_text::Fonts::new()));
    cat.set_fps_cap(60);
    cat.set_fixed_pacing(true);
    let mut now = 0.0;
    let mut opts = vec![];
    if a.left {
        opts.push(Opt::LeftMouse(true));
    }
    if let Some(id) = &a.coat {
        opts.push(Opt::Coat(id.clone()));
    }
    if let Some(id) = &a.hat {
        opts.push(Opt::Hat(id.clone()));
    }
    if let Some(strap) = &a.collar {
        let tag = NameTagConfig { collar_enabled: Some(true), strap: strap.clone(), ..Default::default() };
        opts.push(Opt::Collar(Box::new(Collar { tag, on: true })));
    }
    cat.call(&ModelCall::SetOptions(opts), now);
    if a.trackpad {
        cat.set_pad_source(true, now);
    }
    let mut offscreen = Offscreen::new(&gpu, &cat, w, h).unwrap();
    let lead = if a.trackpad && a.from <= 0.0 { LEAD_FRAMES } else { 0 };
    let (mut written, mut skipped, mut thumbs) = (0, 0, vec![]);
    let started = Instant::now();
    for i in 0..SETTLE_FRAMES {
        step(&mut cat, &mut now);
        if i >= SETTLE_FRAMES - lead {
            shoot(&gpu, &mut offscreen, &mut cat, &frames, &mut written);
        }
    }
    cat.call(&a.kind.map_or(ModelCall::Groove { ms: a.len, notes: true }, |k| ModelCall::IdleScene(Some((k, a.len)))), now);
    let steps = (a.len / STEP).round() as u32;
    for n in 1..=steps {
        let ms = n as f64 * STEP;
        skipped += !step(&mut cat, &mut now) as u32;
        if ms < a.from - 0.5 || ms > a.to.unwrap_or(a.len) + 0.5 {
            continue;
        }
        let flat = shoot(&gpu, &mut offscreen, &mut cat, &frames, &mut written);
        if n % 60 == 0 {
            thumbs.push(halve(&flat[1], w as usize, h as usize));
        }
        if written % 60 == 0 {
            eprintln!("{written} frames, {:.0} ms each", started.elapsed().as_secs_f64() * 1000.0 / written as f64);
        }
    }
    let rows = (thumbs.len() as u32).div_ceil(SHEET_COLUMNS).max(1);
    let (tw, th) = (SIZE.0 as usize, SIZE.1 as usize);
    let mut sheet = [128, 128, 128, 255].repeat(tw * SHEET_COLUMNS as usize * th * rows as usize);
    for (i, t) in thumbs.iter().enumerate() {
        let (col, row) = (i % SHEET_COLUMNS as usize, i / SHEET_COLUMNS as usize);
        for y in 0..th {
            let dst = ((row * th + y) * tw * SHEET_COLUMNS as usize + col * tw) * 4;
            sheet[dst..][..tw * 4].copy_from_slice(&t[y * tw * 4..][..tw * 4]);
        }
    }
    std::fs::write(format!("{}/sheet.png", a.dir), encode_png(&sheet, SIZE.0 * SHEET_COLUMNS, SIZE.1 * rows).unwrap()).unwrap();
    eprintln!("{written} frames, {} thumbnails, {skipped} steps the model skipped, {:.0} ms a frame", thumbs.len(), started.elapsed().as_secs_f64() * 1000.0 / written.max(1) as f64);
}
