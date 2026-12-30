//! K140, K112: the chef hat and its mouse are part of CatTyping+; without the `plus` feature nothing is drawn.
use super::*;

#[derive(Default)]
pub(super) struct ChefMouse;

impl Cat3d {
    pub(super) fn build_chef_mouse(&mut self, _hat: usize) {}
    pub(super) fn wear_chef_mouse(&mut self) {}
    pub(super) fn tug_chef_mouse(&mut self, _key_x: f64) {}
    pub(super) fn step_chef_mouse(&mut self, _st: &Step) {}
}
