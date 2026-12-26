//! K116: the cape is part of CatTyping+; without the `plus` feature nothing is drawn.
use super::*;
use cat_core::looks::NameTagConfig;

#[derive(Default)]
pub(super) struct Cape;

impl Cat3d {
    pub(super) fn build_cape(&mut self) {}
    pub(super) fn set_cape(&mut self, _tag: &NameTagConfig) {}
    pub(super) fn step_cape(&mut self, _st: &Step) {}
}
