//! The pet window: size and placement, dragging, hit testing, the side menu, speech-bubble headroom,
//! and the per-OS window code.

pub(crate) mod bubble_headroom;
pub(crate) mod drag;
pub(crate) mod geometry;
pub(crate) mod hit_test;
#[cfg(target_os = "macos")]
pub(crate) mod macos;
pub(crate) mod scroll_target;
pub(crate) mod side_menu;
#[cfg(windows)]
pub(crate) mod windows_display;
#[cfg(any(windows, test))]
pub(crate) mod windows_zorder;
