//! K114: the moods that change the eyes are part of CatTyping+; without the `plus` feature the eyes stay as they are.
use super::*;

#[derive(Default)]
pub(super) struct Kit;

impl Cat3d {
    pub(super) fn build_mood_eyes(&mut self, _hg: Option<usize>) {}
    pub(super) fn paint_mood_eyes(&mut self) {}
    pub(super) fn eye_mood_asked(&mut self, _mood: Option<Mood>, _now: f64, _until: f64) {}
    pub(super) fn eye_mood_gone(&self) -> bool {
        true
    }
    pub(super) fn eyes_now(&self, _now: f64) -> Option<Mood> {
        None
    }
    pub(super) fn eye_mood_unblinking(&self, _now: f64) -> bool {
        false
    }
    pub(super) fn step_eye_mood(&mut self, _now: f64, _dt: f64) {}
    pub(super) fn eye_mood_pose(&self, _now: f64) -> Option<(f64, f64)> {
        None
    }
    pub(super) fn eye_mood_eye(&self, _shut: bool) -> EyeMood {
        EyeMood::PLAIN
    }
    pub(super) fn place_eye_mood(&mut self, _i: usize, _shut: bool, _eye: [f64; 4]) {}
}
