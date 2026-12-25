//! The pet window's native drawing view (plus/docs/wgpu-port.md): on macOS a layer-backed NSView under the transparent
//! webview; on Windows the pet window itself (P7).
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub mod zzz;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
pub use macos::PetView;
#[cfg(windows)]
pub use windows::PetView;
