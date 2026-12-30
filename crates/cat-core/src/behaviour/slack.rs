//! K133, slacking off: after some minutes of unbroken work (a setting) the cat goes off to play one big scene, drawn
//! at random, and goes back to work at its end. Work is any input, the user's or an agent's keys. A pause (reading,
//! an agent between bursts, a break to the music) does not break it until the idle cat has played a whole big scene.
//! The core keeps the input of a running scene to itself, so the model plays it as when idle. What touches the cat
//! (a pet, a tap, a drag, a mood, sleep) or hides its desk (privacy, pause, a peek) ends the scene as any other.
use super::acts::{pick_scene, SCENES};
use super::timers::Timer;
use super::{CatCore, IdleScene, ModelCall, PetCommand};
use crate::input::{Button, CoreEvent};
use crate::keys::code_for_vk;

/// After a pet or a mood: the happy eyes last 900 ms more, and the model ends both at its next frame.
const MOOD_FADE_MS: f64 = 1_200.0;

pub(super) struct Slack {
    /// The start of the unbroken work.
    since: f64,
    /// The end of the idle cat's first scene: then it has rested and the count starts again. Infinite before the scene.
    rested_at: f64,
    /// The scene's end; set only while it runs.
    timer: Option<u64>,
    /// The running one was asked for (`play_scene`), so it needs no setting.
    asked: bool,
    /// The last one, which does not come twice in a row.
    played: Option<IdleScene>,
    mood_until: f64,
}

impl Default for Slack {
    fn default() -> Self {
        Slack { since: 0.0, rested_at: f64::INFINITY, timer: None, asked: false, played: None, mood_until: 0.0 }
    }
}

impl CatCore {
    /// A scene runs that input does not end.
    pub fn slacking(&self) -> bool {
        self.slack.timer.is_some()
    }

    /// True when a slack-off scene runs, or starts with this event, and keeps the event from the cat. An agent that
    /// starts to think makes the cat look up, often: that waits too, as does the music.
    pub(super) fn slacks_through(&mut self, ev: &CoreEvent) -> bool {
        match ev {
            CoreEvent::Key { .. } | CoreEvent::Button { .. } | CoreEvent::MouseMove { .. } | CoreEvent::Wheel { .. } | CoreEvent::PadContact => {}
            CoreEvent::Groove { .. } | CoreEvent::Pet(PetCommand::Curious) => return self.slacking(),
            _ => return false,
        }
        if !self.slacking() {
            if !self.slack_due() {
                return false;
            }
            self.start_slacking();
        }
        // What is held at the end goes to the paws then.
        match *ev {
            CoreEvent::Key { vk, down: true, repeat: false } => {
                self.press_key(code_for_vk(vk));
            }
            CoreEvent::Key { vk, down: false, .. } => {
                let code = code_for_vk(vk);
                self.keys.retain(|k| *k != code);
                self.tail_keys.retain(|k| *k != code);
            }
            CoreEvent::Button { button, down } if button != Button::Other => {
                self.buttons.retain(|b| *b != button);
                if down {
                    self.buttons.push(button);
                }
            }
            _ => {}
        }
        true
    }

    fn may_slack(&self) -> bool {
        (self.s.slack_off || self.slack.asked) && self.can_play()
    }

    fn can_play(&self) -> bool {
        self.s.scenes && !self.s.reduced_motion && !self.paused && !self.privacy && !self.peeking()
    }

    /// Counts an input as work; true when the cat has worked long enough and nothing else goes on.
    fn slack_due(&mut self) -> bool {
        let now = self.now;
        if now >= self.slack.rested_at || !self.may_slack() || self.sleeping() {
            self.restart_work();
        }
        now - self.slack.since >= f64::from(self.s.slack_off_minutes) * 60_000.0 && now >= self.groove_until.max(self.slack.mood_until) && !self.dragging
    }

    fn start_slacking(&mut self) {
        let kind = loop {
            let r = self.rng.range(0.0, 1.0);
            let kind = pick_scene(r, self.forced_scene, &[], f64::INFINITY);
            if self.forced_scene.is_some() || self.slack.played != Some(kind) {
                break kind;
            }
        };
        self.slack_with(kind);
    }

    /// A test build's button: `kind` now, in place of any other, and input does not end it.
    pub(super) fn play_scene(&mut self, kind: IdleScene) {
        if !self.can_play() {
            return;
        }
        if self.sleeping() {
            self.wake();
        }
        self.slack_with(kind);
        self.slack.asked = true;
    }

    fn slack_with(&mut self, kind: IdleScene) {
        self.slack.played = Some(kind);
        // The least time each needs: there is work waiting.
        let ms = SCENES.iter().find(|s| s.0 == kind).map_or(0.0, |s| s.1);
        self.stop_scenes();
        self.clear(self.idle_timer);
        // A cat cross from the typing gets over it, and the last keys do not make it cross again.
        self.calm();
        self.key_times.clear();
        self.emit(ModelCall::SetInput { keys: Vec::new(), buttons: Vec::new(), tail: Vec::new() });
        self.emit(ModelCall::IdleScene(Some((kind, ms))));
        self.scenes_played.push(kind);
        self.slack.timer = Some(self.arm(ms, Timer::Slack));
    }

    /// `end_scene`'s part: the paws take what is held now, and the count starts again.
    pub(super) fn end_slacking(&mut self) {
        if let Some(id) = self.slack.timer.take() {
            self.timers.clear(id);
            self.slack.asked = false;
            self.restart_work();
            // macOS holds Caps Lock down as long as its light is on: the paw would tap it after every scene.
            self.keys.retain(|k| k != "CapsLock");
            self.push_input();
        }
    }

    /// The count starts again; also at a password field, whose keys do not come here.
    pub(super) fn restart_work(&mut self) {
        (self.slack.since, self.slack.rested_at) = (self.now, f64::INFINITY);
    }

    /// The idle cat plays a scene of `ms`: once the first one is over it has rested.
    pub(super) fn note_idle_scene(&mut self, ms: f64) {
        self.slack.rested_at = self.slack.rested_at.min(self.now + ms);
    }

    /// A scene cut short is no rest.
    pub(super) fn cut_rest(&mut self) {
        if self.now < self.slack.rested_at {
            self.slack.rested_at = f64::INFINITY;
        }
    }

    /// The settings or a drag may end the scene.
    pub(super) fn check_slacking(&mut self) {
        if self.slacking() && (self.dragging || !self.may_slack()) {
            self.touch();
        }
    }

    /// The model is asked for a pet or a mood of `ms`: a scene would not start in it.
    pub(super) fn note_mood(&mut self, call: &ModelCall) {
        if let ModelCall::Pet { ms, .. } | ModelCall::SetMood { mood: Some(_), ms: Some(ms) } = call {
            self.slack.mood_until = self.now + ms + MOOD_FADE_MS;
        }
    }
}
