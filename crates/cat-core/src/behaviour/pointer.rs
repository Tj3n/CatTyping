//! The mouse: moves, buttons and chips, the wheel, the cursor over the window (gaze, petting the head) and clicks on
//! the cat.
use super::{Act, CatCore, Gaze, ModelCall, ModelProbe, Mood, EMOTION_MS};
use crate::input::Button;

const PET_MS: f64 = 1200.0;
const HOVER_MIN_PX: f64 = 6.0;
const HOVER_WINDOW_MS: f64 = 400.0;
/// Petting the face this long brings the hearts (the chin mood), again each time they end while it goes on.
const PET_HEARTS_AFTER_MS: f64 = 2000.0;

impl CatCore {
    pub(super) fn on_mouse_move(&mut self, x: f64, y: f64) {
        self.touch();
        self.last_mouse_at = self.now;
        // Mouse mode would pull the head off the cursor, so hovering the pet only counts as activity.
        if self.over_cat || !self.s.use_mouse {
            self.emit(ModelCall::Wake);
            return;
        }
        self.emit(ModelCall::PointerMoved { x, y });
        self.emit(ModelCall::MouseMoved);
    }

    /// cat3dEngine.onTrackpad with contacts: activity, and the mouse's rule (over the pet it only wakes).
    pub(super) fn on_pad_contact(&mut self) {
        self.touch();
        self.emit(if self.over_cat || !self.s.use_mouse { ModelCall::Wake } else { ModelCall::MouseMoved });
    }

    pub(super) fn on_mouse_down(&mut self, button: Button) {
        self.touch();
        if button == Button::Other || self.buttons.contains(&button) {
            return;
        }
        self.buttons.push(button);
        if !self.s.use_mouse {
            self.emit(ModelCall::Wake);
            return;
        }
        self.push_input();
        if !self.s.key_labels || self.paused || self.peeking() {
            return;
        }
        let c = &self.chips;
        let bg = match button {
            Button::Left => &c.left,
            Button::Right => &c.right,
            _ => &c.middle,
        }
        .clone();
        let fg = if button == Button::Right && bg == "#ff7b3b" { "#ffffff" } else { "#14161a" };
        self.emit(ModelCall::MouseChip { button, bg, fg: fg.into() });
    }

    pub(super) fn on_mouse_up(&mut self, button: Button) {
        self.touch();
        if let Some(i) = self.buttons.iter().position(|b| *b == button) {
            self.buttons.remove(i);
            self.push_input();
        }
    }

    pub(super) fn on_wheel(&mut self, delta: i16, glass: i8, still: bool) {
        self.touch();
        let glass = if self.paused || self.peeking() { 0 } else { glass };
        self.emit(match (self.s.use_mouse, glass) {
            (true, _) => ModelCall::Wheel { delta, glass, still },
            (false, 0) => ModelCall::Wake,
            // `still` is a swipe with no paw on the mouse.
            (false, _) => ModelCall::Wheel { delta, glass, still: true },
        });
    }

    /// The cursor over the window, as fractions of the pet box: gaze and head petting. Not activity (the poll never
    /// stops).
    pub(super) fn on_cursor(&mut self, win_x: f64, win_y: f64, over_cat: bool, probe: &dyn ModelProbe) {
        let (rel_x, rel_y) = self.unpeek(win_x, win_y);
        let (x, y) = (rel_x * 2.0 - 1.0, rel_y * 2.0 - 1.0);
        // The peek pose pops out while the cursor is on the cat (peek_pose reads over_cat).
        self.over_cat = over_cat;
        self.emit(ModelCall::LookAt { x, y });
        self.stroke(rel_x * self.s.stage_w, rel_y * self.s.stage_h, x, y, over_cat, probe);
    }

    /// A docked cat lies turned at the edge, so it looks straight at the pointer in either mode.
    pub(super) fn on_screen_cursor(&mut self, x: f64, y: f64) {
        self.set_screen_look((self.s.gaze == Gaze::Screen && !self.peeking()).then_some((x, y)));
    }

    pub(super) fn set_screen_look(&mut self, look: Option<(f64, f64)>) {
        if look != self.screen_look {
            self.screen_look = look;
            self.emit(ModelCall::ScreenLook(look));
        }
    }

    /// Moving at least HOVER_MIN_PX over the head within HOVER_WINDOW_MS pets; leaving the head releases.
    fn stroke(&mut self, px: f64, py: f64, x: f64, y: f64, over_cat: bool, probe: &dyn ModelProbe) {
        let now = self.now;
        // As in 2D: no petting while booped or while the left button is held.
        if over_cat && now >= self.boop_until && !self.buttons.contains(&Button::Left) && probe.over_head(x, y) {
            if let Some((ax, ay, at)) = self.hover_anchor {
                if now - at <= HOVER_WINDOW_MS {
                    if (px - ax).hypot(py - ay) < HOVER_MIN_PX {
                        return;
                    }
                    self.touch();
                    // The cursor right of the head is -1.
                    self.emit(ModelCall::Pet { ms: PET_MS, side: Some(if x > 0.0 { -1 } else { 1 }) });
                    if now - self.pet_last_at > PET_MS {
                        self.pet_start_at = now;
                    }
                    self.pet_last_at = now;
                    self.pet_until = now + PET_MS;
                    if !self.privacy && now - self.pet_start_at >= PET_HEARTS_AFTER_MS && now >= self.hearts_until {
                        self.calm();
                        self.emit(ModelCall::SetMood { mood: Some(Mood::Chin), ms: Some(EMOTION_MS) });
                        self.hearts_until = now + EMOTION_MS;
                    }
                }
            }
            self.hover_anchor = Some((px, py, now));
            return;
        }
        self.hover_anchor = None;
        // Only while the model is still petting; it ends the pet itself after PET_MS.
        if now < self.pet_until {
            self.pet_until = 0.0;
            self.emit(ModelCall::ReleasePet);
        }
    }

    /// A click on the cat: the collar calls it, the face boops it, the rest twitches an ear.
    pub(super) fn on_cat_tap(&mut self, rel_x: f64, rel_y: f64, probe: &dyn ModelProbe) {
        let (x, y) = self.model_point(rel_x, rel_y);
        if self.collar && probe.over_collar(x, y) {
            self.wake();
            self.emit(ModelCall::PlayAct(Act::Ear));
            return;
        }
        if probe.over_head(x, y) {
            return self.trigger_boop();
        }
        self.wake();
        if probe.over_pet(x, y) {
            self.emit(ModelCall::PlayAct(Act::Ear));
        }
    }
}
