//! A cat_canvas::Canvas2d that draws pixels (plus/docs/wgpu-port.md P2.3: the textures the JS painted on canvases).
//! macOS draws with CoreGraphics, the engine under WebKit's canvas, following WebKit's mapping of each call, so the
//! pixels match the JS's within a few levels (tests/pixels.rs). Windows draws with tiny-skia (`skia`), mapping each
//! call the same way; macOS builds it too, so tests/pixels.rs checks it against WebKit as well. Text comes from
//! cat_text.

mod color;
mod common;
#[cfg(target_os = "macos")]
mod mac;
pub mod skia;

pub use color::parse_color;
#[cfg(target_os = "macos")]
pub use mac::Raster;
#[cfg(not(target_os = "macos"))]
pub use skia::Raster;
