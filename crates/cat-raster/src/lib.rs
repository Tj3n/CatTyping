//! A cat_canvas::Canvas2d that draws pixels (docs/wgpu-port.md P2.3: the textures the JS painted on canvases).
//! macOS draws with CoreGraphics, the engine under WebKit's canvas, following WebKit's mapping of each call, so the
//! pixels match the JS's within a few levels (tests/pixels.rs). Text comes from cat_text.
// shortcut: macOS only; Windows needs a backend (Direct2D, as WebView2's canvas uses) before textures show there.
#![cfg(target_os = "macos")]

mod color;
mod mac;

pub use color::parse_color;
pub use mac::Raster;
