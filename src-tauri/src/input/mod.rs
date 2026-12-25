//! Global input: the keyboard and mouse hook, the trackpad reader, and the checks that
//! pause them (password fields, games), and the call check (K100).

pub(crate) mod call_detect;
pub(crate) mod game_detect;
pub(crate) mod hook;
#[cfg(any(target_os = "macos", test))]
pub(crate) mod mac_keycodes;
pub(crate) mod privacy;
pub(crate) mod scroll_glass;
#[cfg(target_os = "macos")]
pub(crate) mod trackpad;
