//! K111: the tail ribbon off screen, to look at. STRAP: its colour (a name or "#rrggbb").
//! Args: <dir>: every tail pose as the cat comes to it (pose-N.png, 2x), asleep.png, and 30 fps frames of the way
//! between the first ones, with typing, in <dir>/NNNN.png.
use cat_core::behaviour::{Act, ModelCall, Opt};
use cat_render::offscreen::{decode_png, encode_png, render_png};
use cat_render::Gpu;
use cat_scene3d::Cat3d;

const STEP: f64 = 1000.0 / 60.0;

fn shot(gpu: &Gpu, cat: &Cat3d, scale: u32, path: String) {
    let png = render_png(gpu, cat.meshes(), cat.textures(), &cat.draw_list(), 420 * scale, 440 * scale, scale as f32).unwrap();
    let (w, h, mut px) = decode_png(&png).unwrap();
    for p in px.chunks_mut(4) {
        let a = p[3] as u32;
        for c in 0..3 {
            p[c] = ((p[c] as u32 * a + 226 * (255 - a)) / 255) as u8;
        }
        p[3] = 255;
    }
    std::fs::write(path, encode_png(&px, w, h).unwrap()).unwrap();
}

fn main() {
    let dir = std::env::args().nth(1).expect("usage: tail_ribbon <dir>");
    let gpu = Gpu::new().unwrap();
    let mut cat = Cat3d::new(420.0, 440.0, 0.0);
    cat.call(&ModelCall::SetOptions(vec![Opt::Coat("black".into()), Opt::TailRibbon(true)]), 16.0);
    if let Ok(strap) = std::env::var("STRAP") {
        let tag = cat_core::looks::NameTagConfig { strap, ..Default::default() };
        cat.call(&ModelCall::SetOptions(vec![Opt::Collar(Box::new(cat_core::looks::Collar { on: true, tag }))]), 16.0);
    }
    let (mut t, mut i, mut n) = (STEP, 0u32, 0);
    // The clip is the first 14 s: still, typing, then two changes of pose.
    let mut run = |cat: &mut Cat3d, ms: f64, typing: bool| {
        let end = t + ms;
        while t < end {
            let keys = if typing && t % 200.0 < 90.0 { vec!["KeyF".to_string()] } else { vec![] };
            cat.call(&ModelCall::SetInput { keys, buttons: vec![], tail: vec![] }, t);
            cat.animate(t);
            if i.is_multiple_of(2) && t < 14000.0 {
                shot(&gpu, cat, 1, format!("{dir}/{n:04}.png"));
                n += 1;
            }
            (t, i) = (t + STEP, i + 1);
        }
        t
    };
    run(&mut cat, 1000.0, false);
    shot(&gpu, &cat, 2, format!("{dir}/pose-0.png"));
    run(&mut cat, 1000.0, true);
    for p in 1..9 {
        let now = run(&mut cat, 16.0, false);
        // The mouse keeps the cat awake; an act only plays once it rests.
        cat.call(&ModelCall::MouseMoved, now);
        let now = run(&mut cat, 2500.0, false);
        cat.call(&ModelCall::PlayAct(Act::Ear), now);
        run(&mut cat, 3500.0, false);
        shot(&gpu, &cat, 2, format!("{dir}/pose-{p}.png"));
    }
    let now = run(&mut cat, 16.0, false);
    cat.call(&ModelCall::FastForwardToSleep, now);
    run(&mut cat, 5000.0, false);
    shot(&gpu, &cat, 2, format!("{dir}/asleep.png"));
}
