//! Global input: the keyboard and mouse hook, the trackpad reader, and the checks that
//! pause them (password fields, games), the call check (K100) and the music check (K131).

pub(crate) mod call_detect;
#[cfg(target_os = "macos")]
mod core_audio;
pub(crate) mod game_detect;
pub(crate) mod hook;
#[cfg(any(target_os = "macos", test))]
pub(crate) mod mac_keycodes;
pub(crate) mod music_detect;
pub(crate) mod privacy;
pub(crate) mod scroll_glass;
mod steady;
#[cfg(target_os = "macos")]
pub(crate) mod trackpad;
