//! The behaviour's state for the renderer and tests: held input, the peek pose, mood flags.
use super::PeekEdge;
use crate::input::Button;

/// The turn of the stage while peeking: fractions of the pet box and radians about the head (2D's
/// `computePeekTransform2D`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PeekPose {
    pub edge: PeekEdge,
    pub dx: f64,
    pub dy: f64,
    pub rot: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatSnapshot {
    pub keys: Vec<String>,
    pub buttons: Vec<Button>,
    pub tail_keys: Vec<String>,
    pub peek_pose: Option<PeekPose>,
    pub cross: bool,
    pub privacy: bool,
    pub paused: bool,
}
