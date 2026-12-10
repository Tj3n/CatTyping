//! A coat switch end to end on the cat thread (scripts/test-gpu.sh; timed with
//! `cargo test --release -p cat-render --features gpu-tests coat_switch -- --nocapture`): the option, the model's
//! frame (coat textures recorded), the draw list, the textures rasterised and uploaded, the frame drawn and waited
//! for, at 630 x 660 and 2x as the app on Retina.
use super::Renderer3d;
use crate::Gpu;
use cat_core::behaviour::{ModelCall, Opt};
use cat_scene3d::Cat3d;
use std::time::Instant;
use wgpu::*;

#[test]
fn coat_switch_frame_time() {
    let gpu = Gpu::new().expect("a GPU adapter");
    let (w, h) = (1260, 1320);
    let mut cat = Cat3d::new(630.0, 660.0, 0.0);
    cat.set_text_measure(Box::new(cat_text::Fonts::new()));
    let mut r = Renderer3d::new(&gpu, cat.meshes(), cat.draw_list().caps.len(), w, h).unwrap();
    let target = gpu.device.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Bgra8Unorm,
        usage: TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&Default::default());
    let mut t = 0.0;
    let mut frame = |cat: &mut Cat3d, r: &mut Renderer3d, call: Option<ModelCall>| -> [f64; 4] {
        t += 16.0;
        let s = Instant::now();
        if let Some(c) = call {
            cat.call(&c, t);
        }
        cat.animate(t);
        for m in cat.take_dirty() {
            r.upload(&gpu, m, &cat.meshes()[m]);
        }
        for m in cat.take_restyled() {
            r.restyle(&gpu, m, &cat.meshes()[m]);
        }
        let list = cat.draw_list();
        let a = s.elapsed().as_secs_f64() * 1e3;
        r.sync_textures(&gpu, &list, cat.textures());
        let b = s.elapsed().as_secs_f64() * 1e3;
        r.draw(&gpu, &view, &list, 2.0);
        let c = s.elapsed().as_secs_f64() * 1e3;
        gpu.device.poll(PollType::wait_indefinitely()).unwrap();
        [a, b - a, c - b, s.elapsed().as_secs_f64() * 1e3]
    };
    for _ in 0..30 {
        frame(&mut cat, &mut r, None);
    }
    println!("{:<14} {:>7} {:>9} {:>6} {:>8}", "coat", "model", "textures", "draw", "total ms");
    let mut worst = 0.0f64;
    let coats = ["black-green", "black-blue", "black-gold", "orange", "tabby", "calico", "white", "blue", "gray-white", "orange-white", "tortie", "cream", "silver", "siamese", "flame-point", "tuxedo", "black-green"];
    for coat in coats {
        let m = frame(&mut cat, &mut r, Some(ModelCall::SetOptions(vec![Opt::Coat(coat.into())])));
        worst = worst.max(m[3]);
        println!("{coat:<14} {:>7.2} {:>9.2} {:>6.2} {:>8.2}", m[0], m[1], m[2], m[3]);
        for _ in 0..5 {
            frame(&mut cat, &mut r, None);
        }
    }
    let steady: Vec<f64> = (0..60).map(|_| frame(&mut cat, &mut r, None)[3]).collect();
    println!("worst switch {worst:.2} ms; steady frame mean {:.2} ms", steady.iter().sum::<f64>() / 60.0);
    // P2.3 acceptance: no coat switch costs a frame over 50 ms. Debug builds are several times slower: report only.
    if !cfg!(debug_assertions) {
        assert!(worst < 50.0, "a coat switch took {worst:.2} ms");
    }
}
