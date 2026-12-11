//! The model's canvas textures on the GPU: rasterised from their op lists (cat-raster) when their version changes,
//! with a mip chain, as three uploads a CanvasTexture (mipmaps on, LinearMipmapLinear, clamp, flipY).
use crate::Gpu;
use cat_scene3d::CanvasTexture;
use wgpu::*;

pub struct GpuTexture {
    version: u64,
    size: (u32, u32),
    texture: Texture,
    pub group: BindGroup,
}

/// The pixels a canvas texture uploads: RGBA top row first, premultiplied or straight as the texture asks.
pub fn pixels(t: &CanvasTexture, fonts: &cat_text::Fonts) -> Vec<u8> {
    #[cfg(target_os = "macos")]
    {
        let mut r = cat_raster::Raster::new(t.width as usize, t.height as usize, fonts);
        cat_canvas::replay(&t.ops, &mut r);
        if t.premultiplied { r.premultiplied().to_vec() } else { r.rgba() }
    }
    #[cfg(not(target_os = "macos"))]
    {
        // shortcut: no raster outside macOS yet (cat-raster); textures upload transparent.
        let _ = fonts;
        vec![0; (t.width * t.height * 4) as usize]
    }
}

/// The next mip level: each texel the mean of the (up to) 2 x 2 texels above it, as GL's generateMipmap boxes.
fn halve(px: &[u8], w: u32, h: u32) -> (Vec<u8>, u32, u32) {
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let mut out = vec![0u8; (nw * nh * 4) as usize];
    for y in 0..nh {
        for x in 0..nw {
            for c in 0..4 {
                let mut sum = 0u32;
                let mut n = 0u32;
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (sx, sy) = ((x * 2 + dx).min(w - 1), (y * 2 + dy).min(h - 1));
                    sum += px[((sy * w + sx) * 4 + c) as usize] as u32;
                    n += 1;
                }
                out[((y * nw + x) * 4 + c) as usize] = ((sum + n / 2) / n) as u8;
            }
        }
    }
    (out, nw, nh)
}

fn mip_count(w: u32, h: u32) -> u32 {
    32 - w.max(h).max(1).leading_zeros()
}

/// Creates or refreshes `slot` for `t`; the bind group (texture + sampler) is rebuilt only when the size changes.
/// True when the texture (and its bind group) was made anew.
pub fn sync(gpu: &Gpu, slot: &mut Option<GpuTexture>, t: &CanvasTexture, layout: &BindGroupLayout, sampler: &Sampler, fonts: &cat_text::Fonts) -> bool {
    if slot.as_ref().is_some_and(|g| g.version == t.version && g.size == (t.width, t.height)) {
        return false;
    }
    let mut made = false;
    let (w, h) = (t.width.max(1), t.height.max(1));
    if slot.as_ref().is_none_or(|g| g.size != (w, h)) {
        let texture = gpu.device.create_texture(&TextureDescriptor {
            label: Some("canvas texture"),
            size: Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: mip_count(w, h),
            sample_count: 1,
            dimension: TextureDimension::D2,
            // three r124 leaves canvas textures and output in linear encoding: no sRGB conversion either way.
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&Default::default());
        let group = gpu.device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout,
            entries: &[BindGroupEntry { binding: 0, resource: BindingResource::TextureView(&view) }, BindGroupEntry { binding: 1, resource: BindingResource::Sampler(sampler) }],
        });
        *slot = Some(GpuTexture { version: 0, size: (w, h), texture, group });
        made = true;
    }
    let g = slot.as_mut().unwrap();
    let (mut px, mut lw, mut lh) = (pixels(t, fonts), w, h);
    for level in 0..mip_count(w, h) {
        gpu.queue.write_texture(
            TexelCopyTextureInfo { texture: &g.texture, mip_level: level, origin: Origin3d::ZERO, aspect: TextureAspect::All },
            &px,
            TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(lw * 4), rows_per_image: Some(lh) },
            Extent3d { width: lw, height: lh, depth_or_array_layers: 1 },
        );
        (px, lw, lh) = halve(&px, lw, lh);
    }
    g.version = t.version;
    made
}

/// A 1 x 1 white texture for draws without a map.
pub fn white(gpu: &Gpu, layout: &BindGroupLayout, sampler: &Sampler) -> BindGroup {
    let texture = gpu.device.create_texture(&TextureDescriptor {
        label: Some("white"),
        size: Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8Unorm,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    gpu.queue.write_texture(
        TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: Origin3d::ZERO, aspect: TextureAspect::All },
        &[255; 4],
        TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4), rows_per_image: Some(1) },
        Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
    );
    let view = texture.create_view(&Default::default());
    gpu.device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout,
        entries: &[BindGroupEntry { binding: 0, resource: BindingResource::TextureView(&view) }, BindGroupEntry { binding: 1, resource: BindingResource::Sampler(sampler) }],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mips_box_down_to_one_texel() {
        assert_eq!(mip_count(256, 256), 9);
        assert_eq!(mip_count(480, 270), 9);
        let (px, w, h) = halve(&[0, 0, 0, 0, 255, 255, 255, 255, 0, 0, 0, 0, 255, 255, 255, 255], 2, 2);
        assert_eq!((w, h), (1, 1));
        assert_eq!(px, vec![128; 4]);
        let (_, w, h) = halve(&[0; 12], 3, 1);
        assert_eq!((w, h), (1, 1));
    }
}
