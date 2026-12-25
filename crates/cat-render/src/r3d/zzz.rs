//! K102: the sleeping cat's Zzz, drawn over the frame as pet.css's `.cat3d-zzz` was laid over it: the letter painted
//! once per size (cat-raster, its shadow included), three quads that bob, fade and turn with the stage (`ZzzDraw`).
//! The app's Core Animation Zzz (macOS) paints the same letter.
use cat_canvas::{Canvas2d, Style};
use cat_scene3d::{DrawList, ZzzDraw};

/// pet.css: the body's fonts, bold.
const FONT: &str = "\"Segoe UI\", \"Microsoft YaHei UI\", system-ui, -apple-system, sans-serif";
/// Room around a letter's box for its text-shadow (0 1px 3px), CSS pixels.
pub const MARGIN: f64 = 6.0;

/// One letter as pet.css drew it, shadow included, MARGIN CSS pixels from the edges, at `scale` device pixels per
/// CSS pixel: premultiplied RGBA, its size in pixels, and the letter's step in CSS pixels (its advance plus the 0.05em
/// letter spacing).
pub fn letter(font_px: f64, scale: f64, fonts: &cat_text::Fonts) -> (Vec<u8>, (u32, u32), f64) {
    let font = format!("700 {font_px}px {FONT}");
    let text = fonts.line(&font, "Z");
    let step = text.width + 0.05 * font_px;
    let (w, h) = (((step + 2.0 * MARGIN) * scale).ceil() as u32, ((font_px + 2.0 * MARGIN) * scale).ceil() as u32);
    let mut c = cat_raster::Raster::new(w as usize, h as usize, fonts);
    c.set_shadow_color("rgba(0, 0, 0, 0.55)");
    c.set_shadow_blur(3.0 * scale);
    c.set_shadow_offset_y(scale);
    c.scale(scale, scale);
    c.set_fill_style(Style::color("#f4f6f8"));
    c.set_font(&font);
    // line-height 1: the baseline half the leading under the box's top, then the ascent, on a device pixel.
    let baseline = ((MARGIN + (font_px - text.ascent - text.descent) / 2.0 + text.ascent) * scale).round() / scale;
    c.fill_text("Z", MARGIN, baseline, None);
    (c.premultiplied().to_vec(), (w, h), step)
}

/// The three letters' quads as chips.wgsl takes them (x, y in clip space, u, v, opacity), for the letter painted
/// `size` device pixels and `step` CSS pixels apart, on a `w` x `h` target at `scale`: each box where pet.css put it
/// (translate(0.5em, -1.3em) from the anchor, inline, one em high) on whole pixels, then risen, and turned about the
/// anchor with the stage.
pub(super) fn quads(z: &ZzzDraw, list: &DrawList, size: (u32, u32), step: f32, (w, h, scale): (f32, f32, f32), out: &mut Vec<f32>) {
    let p = list.view_proj.project_point3(z.at.into());
    let (ax, ay) = (((p.x + 1.0) / 2.0 * w).round(), ((1.0 - p.y) / 2.0 * h).round());
    let (em, m) = (z.font_px, MARGIN as f32);
    let (sin, cos) = z.turn.sin_cos();
    let bottom = -((0.3 * em - m) * scale).round();
    for i in 0..3 {
        let (lift, opacity) = z.bob(i);
        let x0 = ((0.5 * em + i as f32 * step - m) * scale).round();
        let y0 = bottom - size.1 as f32 - lift * scale;
        let (x1, y1) = (x0 + size.0 as f32, y0 + size.1 as f32);
        for (x, y, u, v) in [(x0, y0, 0.0, 0.0), (x1, y0, 1.0, 0.0), (x0, y1, 0.0, 1.0), (x0, y1, 0.0, 1.0), (x1, y0, 1.0, 0.0), (x1, y1, 1.0, 1.0)] {
            // pet.css's rotate(), y down.
            let (x, y) = (ax + x * cos - y * sin, ay + x * sin + y * cos);
            out.extend([2.0 * x / w - 1.0, 1.0 - 2.0 * y / h, u, v, opacity]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cat_scene3d::Cat3d;

    #[test]
    fn paints_the_letter_as_pet_css_did() {
        // The default 420-wide stage: 26.46 px letters.
        let (px, (w, h), step) = letter(26.46, 1.0, &cat_text::Fonts::new());
        assert!((15.0..21.0).contains(&step), "step {step}");
        assert_eq!((w, h), ((step + 12.0).ceil() as u32, 39));
        let at = |x: u32, y: u32| &px[((y * w + x) * 4) as usize..][..4];
        assert_eq!(at(0, 0)[3], 0, "past the shadow");
        let ink: Vec<(u32, u32)> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| at(x, y) == [244, 246, 248, 255]).collect();
        assert!(ink.len() > 40, "{} ink pixels", ink.len());
        // The ink inside the em box; the shadow under the bottom stroke.
        let bottom = ink.iter().map(|p| p.1).max().unwrap();
        assert!(ink.iter().all(|&(x, y)| (6..w - 6).contains(&x) && (6..h - 6).contains(&y)), "ink outside the box");
        let under = at(ink.iter().find(|p| p.1 == bottom).unwrap().0, bottom + 1);
        assert!(under[3] > 60 && under[0] < under[3], "shadow {under:?}");
    }

    /// Where pet.css put the letters: 0.5em right of the anchor and 1.3em up, a step apart, on whole pixels at rest;
    /// risen 0.28em at the top of a bob; turned about the anchor while peeking.
    #[test]
    fn places_the_letters_as_pet_css_did() {
        let list = Cat3d::new(420.0, 440.0, 0.0).draw_list();
        let mut z = ZzzDraw { at: [0.0, 0.0, 0.0], font_px: 20.0, seconds: 10.0, still: true, turn: 0.0 };
        let p = list.view_proj.project_point3(z.at.into());
        let (ax, ay) = ((p.x + 1.0) / 2.0 * 420.0, (1.0 - p.y) / 2.0 * 440.0);
        let corners = |z: &ZzzDraw| {
            let mut out = Vec::new();
            quads(z, &list, (30, 32), 16.0, (420.0, 440.0, 1.0), &mut out);
            // Each letter's top-left and bottom-right vertex, in pixels from the anchor.
            let px = |k: usize| ((out[k * 5] + 1.0) / 2.0 * 420.0 - ax.round(), (1.0 - out[k * 5 + 1]) / 2.0 * 440.0 - ay.round(), out[k * 5 + 4]);
            (0..3).map(|i| (px(i * 6), px(i * 6 + 5))).collect::<Vec<_>>()
        };
        let near = |a: (f32, f32, f32), b: (f32, f32, f32)| (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3 && (a.2 - b.2).abs() < 1e-3;
        let still = corners(&z);
        // The box: left 0.5em - 6 (+ 16 a letter); bottom 0.3em - 6 = 0 above the anchor, so the top 32 above it.
        for (i, (tl, br)) in still.iter().enumerate() {
            assert!(near(*tl, (4.0 + 16.0 * i as f32, -32.0, 1.0)) && near(*br, (34.0 + 16.0 * i as f32, 0.0, 1.0)), "{i}: {tl:?} {br:?}");
        }
        z.still = false;
        z.seconds = 1.3;
        let top = corners(&z)[0];
        assert!(near(top.0, (4.0, -32.0 - 5.6, 1.0)), "risen 0.28em, opaque: {top:?}");
        z.still = true;
        z.turn = std::f32::consts::FRAC_PI_2;
        let turned = corners(&z)[0];
        // A quarter turn clockwise (y down): (x, y) -> (-y, x).
        assert!(near(turned.0, (32.0, 4.0, 1.0)) && near(turned.1, (0.0, 34.0, 1.0)), "{turned:?}");
    }
}

#[cfg(all(test, feature = "gpu-tests"))]
mod gpu_tests {
    use super::super::Renderer3d;
    use crate::{Gpu, FORMAT};
    use cat_core::behaviour::ModelCall;
    use cat_scene3d::Cat3d;
    use wgpu::*;

    /// The target's bytes, rows packed.
    fn read(gpu: &Gpu, texture: &Texture, (w, h): (u32, u32)) -> Vec<u8> {
        let row = (w * 4).div_ceil(COPY_BYTES_PER_ROW_ALIGNMENT) * COPY_BYTES_PER_ROW_ALIGNMENT;
        let buffer = gpu.device.create_buffer(&BufferDescriptor { label: None, size: (row * h) as u64, usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            TexelCopyTextureInfo { texture, mip_level: 0, origin: Origin3d::ZERO, aspect: TextureAspect::All },
            TexelCopyBufferInfo { buffer: &buffer, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) } },
            Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        gpu.queue.submit([encoder.finish()]);
        buffer.map_async(MapMode::Read, .., |_| {});
        gpu.device.poll(PollType::wait_indefinitely()).unwrap();
        let data = buffer.get_mapped_range(..).unwrap();
        (0..h as usize).flat_map(|y| data[y * row as usize..][..w as usize * 4].to_vec()).collect()
    }

    /// The asleep cat's Zzz drawn over the scene kept from the frame before is the frame drawn whole, letters inked.
    #[test]
    fn the_zzz_over_the_kept_scene_is_the_whole_frame() {
        let gpu = Gpu::new().expect("a GPU adapter");
        let mut cat = Cat3d::with_seed(420.0, 440.0, 0.0, 3);
        let mut t = 0.0;
        while t < 4000.0 {
            t += 16.0;
            if t == 512.0 {
                cat.call(&ModelCall::FastForwardToSleep, t);
            }
            cat.animate(t);
        }
        let size = (840, 880);
        let mut r = Renderer3d::new(&gpu, cat.meshes(), cat.draw_list().caps.len(), size.0, size.1).unwrap();
        for m in cat.take_dirty() {
            r.upload(&gpu, m, &cat.meshes()[m]);
        }
        let asleep = cat.draw_list();
        assert!(asleep.zzz.is_some(), "asleep");
        let bare = cat_scene3d::DrawList { zzz: None, ..asleep.clone() };
        r.sync_textures(&gpu, &asleep, cat.textures());
        let texture = gpu.device.create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: FORMAT,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&Default::default());
        let mut frame = |list: &cat_scene3d::DrawList, scene: bool| {
            r.draw(&gpu, &view, list, 2.0, scene);
            read(&gpu, &texture, size)
        };
        let without = frame(&bare, true);
        let whole = frame(&asleep, true);
        frame(&bare, true);
        assert!(whole == frame(&asleep, false), "the Zzz over the kept scene differs from the whole frame");
        let inked = whole.chunks(4).zip(without.chunks(4)).filter(|(a, b)| a != b).count();
        assert!(inked > 500, "{inked} pixels changed by the Zzz");
    }
}
