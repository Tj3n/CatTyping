//! Everything wgpu: draws what the scenes describe and decides nothing (docs/wgpu-port.md §4). Metal on macOS; on
//! Windows it compiles without a backend until P7, so `Gpu::new` fails there and the app keeps the JS renderer.
mod frame;
mod gpu;
pub mod offscreen;
mod outline;
mod r3d;
mod surface;

pub use frame::FrameStats;
pub use gpu::Gpu;
pub use r3d::textures::pixels as texture_pixels;
pub use r3d::Renderer3d;
pub use surface::WindowSurface;

/// The colour format of the window layer and of offscreen targets.
pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;

/// Plain-old-data as bytes (f32 and u32 arrays only).
pub(crate) fn bytes<T: Copy>(v: &[T]) -> &[u8] {
    // SAFETY: only called with arrays of f32/u32, which have no padding.
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) }
}
