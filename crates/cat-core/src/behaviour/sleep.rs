//! When the cat yawns and sleeps, and the model's own clock (catModel3d.js): what `state()` answers from the calls it
//! was given. Steps the model takes at its next frame (falling asleep, the end of a pet) happen at their exact time.
use super::{Mood, ModelCall, Opt};

const FAR: f64 = -1e9;

fn is_night(hour: u32) -> bool {
    !(5..23).contains(&hour)
}

/// Idle time before the yawn: three minutes, 30 s less late at night. The longest three scenes and their gaps end at
/// 150 s (acts.rs); late at night the third is one that fits.
pub fn yawn_delay_ms(hour: u32) -> f64 {
    if is_night(hour) {
        150_000.0
    } else {
        180_000.0
    }
}

/// Idle time before the cat falls asleep: 3.5 minutes, three late at night.
pub fn sleep_delay_ms(hour: u32) -> f64 {
    if is_night(hour) {
        180_000.0
    } else {
        210_000.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelState {
    Sleeping,
    Petting,
    Typing,
    Mouse,
    Idle,
}

#[derive(Clone, Debug)]
pub struct ModelClock {
    last_input: f64,
    /// 0: awake.
    sleep_at: f64,
    last_key: f64,
    last_mouse: f64,
    pet: bool,
    pet_until: f64,
    happy_until: f64,
    sleep_after_ms: f64,
    mouse_visible: bool,
    secure: bool,
    prev_keys: Vec<String>,
    prev_buttons: usize,
    /// Owned by the model (Cat3d): it falls asleep and ends a pet at its frames, as animateFrame does.
    framed: bool,
}

impl ModelClock {
    pub fn new(now: f64) -> ModelClock {
        ModelClock {
            last_input: now,
            sleep_at: 0.0,
            last_key: FAR,
            last_mouse: FAR,
            pet: false,
            pet_until: 0.0,
            happy_until: 0.0,
            // The adapter's initial sleepMs.
            sleep_after_ms: sleep_delay_ms(12),
            mouse_visible: true,
            secure: false,
            prev_keys: Vec::new(),
            prev_buttons: 0,
            framed: false,
        }
    }

    /// The model's own clock: `frame` moves it, calls and queries between frames do not.
    pub fn framed(now: f64) -> ModelClock {
        ModelClock { framed: true, ..ModelClock::new(now) }
    }

    /// animateFrame's first steps, at the frame's time: falling asleep, the end of a pet.
    pub fn frame(&mut self, now: f64) {
        if self.sleep_at == 0.0 && now - self.last_input > self.sleep_after_ms {
            self.sleep_at = now;
        }
        if self.pet && now > self.pet_until {
            self.pet = false;
            self.happy_until = now + 900.0;
        }
    }

    /// markInput. True when the cat was asleep (or falling asleep) and wakes.
    pub fn mark_input(&mut self, now: f64) -> bool {
        let woke = self.sleep_at != 0.0;
        self.mark(now);
        woke
    }

    pub fn asleep(&self, now: f64) -> bool {
        self.sleep_at != 0.0 && now > self.sleep_at
    }

    /// When the cat fell asleep; 0 awake.
    pub fn sleep_at(&self) -> f64 {
        self.sleep_at
    }

    pub fn petting(&self) -> bool {
        self.pet
    }

    pub fn happy_until(&self) -> f64 {
        self.happy_until
    }

    fn advance(&mut self, now: f64) {
        if self.framed {
            return;
        }
        if self.pet && now > self.pet_until {
            self.pet = false;
            self.happy_until = self.pet_until + 900.0;
        }
        if self.sleep_at == 0.0 && now - self.last_input > self.sleep_after_ms {
            self.sleep_at = self.last_input + self.sleep_after_ms;
        }
    }

    fn mark(&mut self, now: f64) {
        self.sleep_at = 0.0;
        self.last_input = now;
    }

    /// The model takes a call at `now`.
    pub fn apply(&mut self, now: f64, call: &ModelCall) {
        self.advance(now);
        match call {
            ModelCall::SetInput { keys, buttons, .. } => {
                for k in keys {
                    if !self.prev_keys.contains(k) {
                        self.mark(now);
                        self.last_key = now;
                    }
                }
                self.prev_keys = keys.clone();
                if buttons.len() != self.prev_buttons {
                    self.mark(now);
                    self.last_mouse = now;
                    self.prev_buttons = buttons.len();
                }
            }
            ModelCall::Wheel { glass, still, .. } => {
                self.mark(now);
                // A still glass swipe is not mouse use.
                self.last_mouse = if *glass != 0 && *still { FAR } else { now };
            }
            ModelCall::MouseMoved => {
                self.mark(now);
                self.last_mouse = now;
            }
            ModelCall::Pet { ms, .. } => {
                self.mark(now);
                self.pet = true;
                self.happy_until = 1e15;
                self.pet_until = now + ms;
            }
            ModelCall::ReleasePet => {
                if self.pet {
                    self.pet = false;
                    self.happy_until = now + 900.0;
                }
            }
            ModelCall::Wake => self.mark(now),
            ModelCall::FastForwardToSleep => {
                self.sleep_at = now;
                self.last_key = FAR;
                self.last_mouse = FAR;
            }
            ModelCall::SetMood { mood: Some(Mood::Boop | Mood::Dizzy | Mood::Sparkle | Mood::Stars | Mood::Idea | Mood::Drowsy), .. } => {
                self.pet = false;
                self.happy_until = 0.0;
            }
            ModelCall::SetSecure(on) => {
                if *on && !self.secure {
                    self.prev_keys.clear();
                    self.mark(now);
                }
                self.secure = *on;
            }
            ModelCall::SetOptions(opts) => {
                for o in opts {
                    match *o {
                        Opt::SleepMs(ms) => {
                            // `+sleepMs || 300000`, clamped: Infinity becomes 2 h.
                            let ms = if ms.is_nan() || ms == 0.0 { 300_000.0 } else { ms };
                            self.sleep_after_ms = ms.clamp(5_000.0, 7_200_000.0);
                        }
                        Opt::ShowMouse(on) => self.mouse_visible = on,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    pub fn state(&mut self, now: f64) -> ModelState {
        self.advance(now);
        if self.sleep_at != 0.0 && now > self.sleep_at {
            ModelState::Sleeping
        } else if self.pet || now < self.happy_until {
            ModelState::Petting
        } else if now - self.last_key < 3000.0 {
            ModelState::Typing
        } else if self.mouse_visible && now - self.last_mouse < 2200.0 {
            ModelState::Mouse
        } else {
            ModelState::Idle
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleeps_after_the_delay_and_infinity_clamps_to_two_hours() {
        let mut c = ModelClock::new(0.0);
        assert_eq!(c.state(210_000.0), ModelState::Idle);
        assert_eq!(c.state(210_001.0), ModelState::Sleeping);
        c.apply(150_001.0, &ModelCall::Wake);
        c.apply(150_001.0, &ModelCall::SetOptions(vec![Opt::SleepMs(f64::INFINITY)]));
        assert_eq!(c.state(150_001.0 + 7_200_000.0), ModelState::Idle);
        assert_eq!(c.state(150_002.0 + 7_200_000.0), ModelState::Sleeping);
    }

    #[test]
    fn a_framed_clock_sleeps_at_its_frame_and_wakes_on_input() {
        let mut c = ModelClock::framed(0.0);
        assert_eq!(c.state(260_000.0), ModelState::Idle);
        c.frame(210_016.0);
        assert!(!c.asleep(210_016.0));
        assert!(c.asleep(210_032.0));
        assert!(c.mark_input(210_040.0));
        assert!(!c.mark_input(210_050.0));
        c.apply(210_100.0, &ModelCall::Pet { ms: 1000.0, side: None });
        c.frame(211_200.0);
        assert!(!c.petting());
        assert_eq!(c.happy_until(), 212_100.0);
    }

    #[test]
    fn a_pet_ends_then_stays_happy_for_900_ms() {
        let mut c = ModelClock::new(0.0);
        c.apply(100.0, &ModelCall::Pet { ms: 1200.0, side: None });
        assert_eq!(c.state(1300.0), ModelState::Petting);
        assert_eq!(c.state(2199.0), ModelState::Petting);
        assert_eq!(c.state(2200.0), ModelState::Idle);
    }
}
