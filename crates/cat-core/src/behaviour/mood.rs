//! Moods: annoyance and the cross mood from typing (src/cat/annoyance.ts), dizzy from shaking the window
//! (src/cat/shakeDetector.ts), and the adapter's calm, annoyance timer and dizzy sound.
use super::timers::Timer;
use super::{CatCore, ModelCall, Mood, Sound};

/// Key-mash annoyance: MASH_MIN_KEYS presses within MASH_WINDOW_MS, or a sustained rate above ANNOY_TYPING_CPS.
const MASH_WINDOW_MS: f64 = 200.0;
const MASH_MIN_KEYS: usize = 8;
const ANNOY_TYPING_CPS: f64 = 12.0;
const ANNOY_STEP_MS: f64 = 100.0;
pub(super) const DIZZY_MS: f64 = 3800.0;
/// 2D plays the dizzy sound at most this often.
const DIZZY_SOUND_GAP_MS: f64 = 2400.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Flip {
    Cross,
    Calm,
}

#[derive(Clone, Debug)]
pub(super) struct Annoyance {
    pub level: f64,
    pub cross: bool,
    cross_since: f64,
    last_poke_at: f64,
}

impl Default for Annoyance {
    fn default() -> Self {
        Annoyance { level: 0.0, cross: false, cross_since: -10_000.0, last_poke_at: -10_000.0 }
    }
}

impl Annoyance {
    fn poke(&mut self, amount: f64, now: f64) {
        self.level = (self.level + amount).clamp(0.0, 1.0);
        self.last_poke_at = now;
    }

    /// On every key press; `key_times` are press times, newest last, this press included.
    pub fn on_key_down(&mut self, now: f64, key_times: &[f64]) {
        // Fast typing rolls over 4-6 keys within ~180 ms, so only a palm-slap sized burst counts.
        let burst = key_times.iter().rev().take_while(|&&t| now - t <= MASH_WINDOW_MS).count();
        if burst >= MASH_MIN_KEYS {
            self.poke(0.32, now);
        }
    }

    /// Advances `dt` seconds. `suppressed` (asleep, privacy, paused) leaves the cross mood and cools faster.
    pub fn step(&mut self, now: f64, dt: f64, key_times: &[f64], ms_since_key: f64, suppressed: bool) -> Option<Flip> {
        if suppressed {
            let was_cross = self.cross;
            self.cross = false;
            self.level = (self.level - 0.35 * dt).max(0.0);
            return was_cross.then_some(Flip::Calm);
        }
        let keys = key_times.iter().rev().take_while(|&&t| now - t <= 950.0).count();
        let cps = keys as f64 / 0.95;
        if cps > ANNOY_TYPING_CPS {
            self.poke((cps - ANNOY_TYPING_CPS) * 0.055 * dt, now);
        } else if self.cross && ms_since_key < 900.0 && keys >= 4 {
            // Typing on keeps the cross mood alive.
            self.last_poke_at = now;
        }
        if now - self.last_poke_at > 2200.0 {
            self.level = (self.level - 0.15 * dt).max(0.0);
        }
        if !self.cross && self.level >= 0.62 {
            self.cross = true;
            self.cross_since = now;
            return Some(Flip::Cross);
        }
        if self.cross && self.level < 0.26 && now - self.cross_since > 3200.0 {
            self.cross = false;
            return Some(Flip::Calm);
        }
        None
    }

    /// The cross demo: level 1, cross now.
    pub fn force(&mut self, now: f64) {
        self.level = 1.0;
        self.cross = true;
        self.cross_since = now;
        self.last_poke_at = now;
    }

    pub fn reset(&mut self) {
        self.level = 0.0;
        self.cross = false;
    }
}

#[derive(Clone, Debug, Default)]
struct Axis {
    dir: i8,
    opp: f64,
    times: Vec<f64>,
}

impl Axis {
    /// One velocity sample on this axis; true when it completes a shake.
    fn check(&mut self, vel: f64, now: f64) -> bool {
        let mag = vel.abs();
        if mag < 0.08 {
            return false;
        }
        let sign: i8 = if vel > 0.0 { 1 } else { -1 };
        if self.dir == 0 {
            let next = self.opp + mag;
            if next >= 0.80 {
                self.dir = sign;
                self.opp = 0.0;
            } else {
                self.opp = next;
            }
            return false;
        }
        if sign == self.dir {
            self.opp = (self.opp - mag * 0.5).max(0.0);
            return false;
        }
        let next = self.opp + mag;
        if next < 1.15 {
            self.opp = next;
            return false;
        }
        let last = self.times.last().copied().unwrap_or(-10_000.0);
        let mut recent: Vec<f64> = self.times.iter().copied().filter(|&t| now - t <= 2400.0).collect();
        if now - last >= 90.0 {
            recent.push(now);
        }
        let triggered = recent.len() >= 3;
        if triggered {
            recent.drain(..recent.len() - 2);
        }
        self.dir = sign;
        self.opp = 0.0;
        self.times = recent;
        triggered
    }
}

/// Hard back-and-forth drag reversals: three within 2.4 s make the cat dizzy.
#[derive(Clone, Debug)]
pub(super) struct ShakeDetector {
    x: Axis,
    y: Axis,
    last_at: f64,
}

impl Default for ShakeDetector {
    fn default() -> Self {
        ShakeDetector { x: Axis::default(), y: Axis::default(), last_at: -10_000.0 }
    }
}

impl ShakeDetector {
    pub fn reset(&mut self) {
        *self = ShakeDetector::default();
    }

    /// One drag velocity sample (clamped to ±2.8); true when it completes a shake.
    pub fn record(&mut self, vx: f64, vy: f64, now: f64) -> bool {
        if now - self.last_at > 700.0 {
            for a in [&mut self.x, &mut self.y] {
                a.dir = 0;
                a.opp = 0.0;
            }
        }
        self.last_at = now;
        let tx = self.x.check(vx, now);
        let ty = self.y.check(vy, now);
        tx || ty
    }
}

impl CatCore {
    /// Advances the annoyance to `now` and reports a mood flip; keeps stepping while there is anything to cool.
    pub(super) fn step_annoy(&mut self, now: f64) {
        let dt = ((now - self.annoy_step_at) / 1000.0).min(0.25);
        self.annoy_step_at = now;
        let ms_since_key = now - self.key_times.last().copied().unwrap_or(f64::NEG_INFINITY);
        let suppressed = self.paused || self.privacy || self.sleeping();
        match self.annoyance.step(now, dt, &self.key_times, ms_since_key, suppressed) {
            Some(Flip::Cross) => self.emit(ModelCall::SetMood { mood: Some(Mood::Cross), ms: None }),
            Some(Flip::Calm) => self.emit(ModelCall::SetMood { mood: None, ms: None }),
            None => {}
        }
        let a = &self.annoyance;
        if a.level > 0.0 || a.cross || ms_since_key < 1000.0 {
            self.arm_annoy();
        } else {
            self.clear(self.annoy_timer);
        }
    }

    pub(super) fn arm_annoy(&mut self) {
        self.clear(self.annoy_timer);
        self.annoy_timer = Some(self.arm(ANNOY_STEP_MS, Timer::Annoy));
    }

    /// The happy and other demos end a cross mood at once, as in 2D.
    pub(super) fn calm(&mut self) {
        let was_cross = self.annoyance.cross;
        self.annoyance.reset();
        if was_cross {
            self.emit(ModelCall::SetMood { mood: None, ms: None });
        }
    }

    pub(super) fn trigger_cross(&mut self) {
        self.wake();
        let now = self.now;
        self.annoyance.force(now);
        self.emit(ModelCall::SetMood { mood: Some(Mood::Cross), ms: None });
        // It cools down from here like typed annoyance.
        self.annoy_step_at = now;
        self.arm_annoy();
    }

    pub(super) fn trigger_dizzy(&mut self, ms: f64) {
        if self.privacy {
            return;
        }
        self.wake();
        self.calm();
        self.emit(ModelCall::SetMood { mood: Some(Mood::Dizzy), ms: Some(ms) });
        if self.now - self.dizzy_sound_at > DIZZY_SOUND_GAP_MS {
            self.dizzy_sound_at = self.now;
            self.out.sounds.push(Sound::Dizzy);
        }
    }

    pub(super) fn set_dragging(&mut self, on: bool) {
        if on != self.dragging {
            self.shake.reset();
        }
        self.dragging = on;
        self.check_slacking();
    }

    pub(super) fn update_drag_velocity(&mut self, vx: f64, vy: f64) {
        if !self.dragging || self.privacy {
            return;
        }
        let c = |v: f64| v.clamp(-2.8, 2.8);
        if self.shake.record(c(vx), c(vy), self.now) {
            self.trigger_dizzy(DIZZY_MS);
        }
    }
}
