//! Render to a texture and read it back as PNG: GPU golden tests and the render_fixture example.
use crate::{Gpu, Renderer3d, FORMAT};
use cat_scene3d::{CanvasTexture, DrawList, MeshData};
use std::sync::Arc;
use wgpu::*;

/// One frame of `list` at `width` x `height` device pixels, as PNG bytes (straight alpha).
pub fn render_png(
    gpu: &Gpu,
    meshes: &[Arc<MeshData>],
    textures: &[CanvasTexture],
    list: &DrawList,
    width: u32,
    height: u32,
    pixel_ratio: f32,
) -> Result<Vec<u8>, String> {
    let (width, height) = (width.max(1), height.max(1));
    let mut renderer = Renderer3d::new(gpu, meshes, list.caps.len(), width, height)?;
    renderer.sync_textures(gpu, list, textures);
    let texture = gpu.device.create_texture(&TextureDescriptor {
        label: Some("offscreen"),
        size: Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: FORMAT,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    renderer.draw(gpu, &texture.create_view(&Default::default()), list, pixel_ratio, true);
    let row = (width * 4).div_ceil(COPY_BYTES_PER_ROW_ALIGNMENT) * COPY_BYTES_PER_ROW_ALIGNMENT;
    let buffer = gpu.device.create_buffer(&BufferDescriptor { label: Some("readback"), size: (row * height) as u64, usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false });
    let mut encoder = gpu.device.create_command_encoder(&CommandEncoderDescriptor { label: Some("readback") });
    encoder.copy_texture_to_buffer(
        TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: Origin3d::ZERO, aspect: TextureAspect::All },
        TexelCopyBufferInfo { buffer: &buffer, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(height) } },
        Extent3d { width, height, depth_or_array_layers: 1 },
    );
    gpu.queue.submit([encoder.finish()]);
    buffer.map_async(MapMode::Read, .., |_| {});
    gpu.device.poll(PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    {
        let data = buffer.get_mapped_range(..).map_err(|e| e.to_string())?;
        for y in 0..height as usize {
            for px in data[y * row as usize..][..width as usize * 4].as_chunks::<4>().0 {
                // BGRA, premultiplied -> RGBA, straight.
                let a = px[3] as u32;
                let straight = |c: u8| (c as u32 * 255 + a / 2).checked_div(a).map_or(0, |v| v.min(255) as u8);
                rgba.extend([straight(px[2]), straight(px[1]), straight(px[0]), px[3]]);
            }
        }
    }
    buffer.unmap();
    encode_png(&rgba, width, height)
}

/// RGBA8 pixels as PNG bytes.
pub fn encode_png(rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgba).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(out)
}

/// PNG bytes as (width, height, RGBA8 pixels).
pub fn decode_png(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or("png too large")?];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return Err(format!("expected RGBA8, got {:?} {:?}", info.color_type, info.bit_depth));
    }
    buf.truncate(info.buffer_size());
    Ok((info.width, info.height, buf))
}
