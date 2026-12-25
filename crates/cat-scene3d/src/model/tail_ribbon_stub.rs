//! K111, K112: the tail ribbon is part of CatTyping+; without the `plus` feature nothing is drawn.
use super::*;
use cat_core::looks::NameTagConfig;

#[derive(Default)]
pub(super) struct TailRibbon {
    /// The tail's points as pose_tail last drew it, for the real ribbon.
    pub(super) points: Vec<DVec3>,
    pub(super) stale: bool,
}

impl Cat3d {
    pub(super) fn build_tail_ribbon(&mut self) {}
    pub(super) fn set_tail_ribbon(&mut self, _on: bool) {}
    pub(super) fn color_tail_ribbon(&mut self, _tag: &NameTagConfig) {}
    pub(super) fn step_tail_ribbon(&mut self, _st: &Step) {}
}
