//! The pet window's native drawing view (docs/wgpu-port.md): on macOS a layer-backed NSView under the transparent
//! webview; on Windows none yet (P7), so the app keeps the JS renderer there.
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
pub use macos::PetView;
#[cfg(windows)]
pub use windows::PetView;
