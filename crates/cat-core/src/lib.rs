//! What the cat does and when, plus shared data. Pure: no IO, no clock reads, no threads; time and randomness are
//! arguments. May depend on serde, serde_json and glam only (`scripts/check-deps.sh` checks it).
pub mod behaviour;
pub mod input;
pub mod keys;
pub mod looks;
pub mod pacing;
pub mod skins;
pub mod time;
pub mod trackpad;
pub mod tune;
