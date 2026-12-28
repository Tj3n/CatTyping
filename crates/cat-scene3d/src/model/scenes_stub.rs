//! K112: the idle scenes are part of CatTyping+; without the `plus` feature none starts and nothing of theirs is built.
use super::*;
use cat_core::behaviour::IdleScene;

/// No scene runs here.
pub(super) enum Scene {}

#[derive(Default)]
pub(super) struct Kit;

impl Cat3d {
    pub(super) fn build_butterfly(&mut self) {}
    pub(super) fn build_robot(&mut self) {}
    pub(super) fn build_party_props(&mut self, _hg: Option<usize>) {}
    pub(super) fn build_leaf(&mut self) {}
    pub(super) fn build_coffee(&mut self) {}
    pub(super) fn build_power(&mut self, _hg: Option<usize>) {}
    pub(super) fn idle_scene(&mut self, _scene: Option<(IdleScene, f64)>, _now: f64) {}
    pub(super) fn step_scene(&mut self, _st: &Step) {
        self.scene_out = SceneOut::default();
    }
    pub(super) fn push_notes(&mut self, _t: f64, _beat: f64, _beats: i64, _alpha: f64) {}
    pub(super) fn draw_cat_power(&mut self) {}
    pub(super) fn robot_out(&self) -> bool {
        false
    }
    pub(super) fn place_eye_power(&mut self, _i: usize, _power: f64, _decal: [f64; 5]) {}
    pub(super) fn place_roar(&mut self, _roar: f64, _glow: f64) {}
    pub(super) fn hide_roar(&mut self) {}
}
