//! What the cat does and when: a port of the 3D adapter (src/cat3d/cat3dEngine.ts) and the rules it shares with the
//! 2D cat (annoyance, shake, tail keys, glass paws). Events and timers in, `ModelCall`s out, one per call the JS
//! adapter makes on the model's handle (A9), so the Rust model takes the same calls. Time is always an argument;
//! randomness is the seeded `Rng`. tests/parity_behaviour.rs replays the JS adapter's traces through it.
mod acts;
pub mod glass_paws;
mod mood;
mod petting;
pub mod push;
mod pointer;
pub mod sleep;
mod snapshot;
mod timers;
mod typing;
mod window;

pub use petting::{PetCommand, PetZone, TapZone};
pub use snapshot::{CatSnapshot, PeekPose};

use crate::input::{Button, CoreEvent};
use crate::time::Rng;
use mood::{Annoyance, ShakeDetector};
use sleep::ModelClock;
use timers::{Timer, Timers};

/// The model's hit tests, in its -1..1 stage coordinates (y down).
pub trait ModelProbe {
    fn over_head(&self, x: f64, y: f64) -> bool;
    fn over_pet(&self, x: f64, y: f64) -> bool;
    fn over_body(&self, x: f64, y: f64) -> bool;
    fn over_collar(&self, x: f64, y: f64) -> bool;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeekEdge {
    None,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gaze {
    Screen,
    Window,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TailKeyMode {
    Smart,
    Off,
}

/// The mouse chip colours (cat3dMap.ts mouseChipColors; P2.3 derives them from the skin).
#[derive(Clone, Debug, PartialEq)]
pub struct ChipColors {
    pub left: String,
    pub right: String,
    pub middle: String,
}

/// The settings the behaviour reads, plus the stage size and the OS's reduced-motion flag.
#[derive(Clone, Debug, PartialEq)]
pub struct BehaviourSettings {
    pub key_labels: bool,
    pub white_keyboard: bool,
    pub gaze: Gaze,
    pub fps_cap: u32,
    pub tail_key_mode: TailKeyMode,
    pub chip_colors: ChipColors,
    /// The pet box in CSS px (420 x 440 at scale 1).
    pub stage_w: f64,
    pub stage_h: f64,
    pub reduced_motion: bool,
}

impl Default for BehaviourSettings {
    fn default() -> Self {
        BehaviourSettings {
            key_labels: true,
            white_keyboard: false,
            gaze: Gaze::Screen,
            fps_cap: 0,
            tail_key_mode: TailKeyMode::Smart,
            // The black cat's.
            chip_colors: ChipColors { left: "#d4f044".into(), right: "#ff7b3b".into(), middle: "#92ba12".into() },
            stage_w: 420.0,
            stage_h: 440.0,
            reduced_motion: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Cross,
    Boop,
    Chin,
    Dizzy,
}

impl Mood {
    pub fn name(self) -> &'static str {
        match self {
            Mood::Cross => "cross",
            Mood::Boop => "boop",
            Mood::Chin => "chin",
            Mood::Dizzy => "dizzy",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Tilt,
    Ear,
    Lick,
    LookL,
    Stretch,
    Tail,
    LookR,
    Yawn,
}

impl Act {
    pub fn name(self) -> &'static str {
        match self {
            Act::Tilt => "tilt",
            Act::Ear => "ear",
            Act::Lick => "lick",
            Act::LookL => "lookL",
            Act::Stretch => "stretch",
            Act::Tail => "tail",
            Act::LookR => "lookR",
            Act::Yawn => "yawn",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdleScene {
    Butterfly,
    Keyboard,
}

/// One `setOptions` key.
#[derive(Clone, Debug, PartialEq)]
pub enum Opt {
    ShowKeyboard(bool),
    ShowMouse(bool),
    ShowTail(bool),
    KeyLabels(bool),
    /// '' is the model's default.
    BoardColor(String),
    FpsCap(u32),
    Everywhere(bool),
    /// Infinity while peeking (the model clamps it to 2 h).
    SleepMs(f64),
    LeftMouse(bool),
    /// collarPaint and collarBand (setNameTag): the name tag painted on the collar plane and the strap round the neck.
    Collar(Box<crate::looks::Collar>),
    /// A preset coat id, or "custom" for the last CustomCoat.
    Coat(String),
    CustomCoat(Box<crate::looks::CustomCoat>),
    /// A colour tweak over the coat; "" gives the part back.
    Color(crate::looks::ColorKey, String),
    /// The toy mouse's body; "" is the model's default. The app does not send it.
    MouseBodyColor(String),
    /// Letters on the key caps. The app does not send it (its key labels are the chips).
    CapLetters(bool),
}

/// One call on the model's handle (catModel3d.js `Cat3dHandle`).
#[derive(Clone, Debug, PartialEq)]
pub enum ModelCall {
    /// Held keys, buttons and the keys the tail holds, in press order.
    SetInput { keys: Vec<String>, buttons: Vec<Button>, tail: Vec<String> },
    SetOptions(Vec<Opt>),
    LookAt { x: f64, y: f64 },
    PointerMoved { x: f64, y: f64 },
    MouseMoved,
    Wheel { delta: i16, glass: i8, still: bool },
    ReleasePet,
    SetSecure(bool),
    Pause(bool),
    Stare,
    FastForwardToSleep,
    /// `side`: the cursor right of the head is -1.
    Pet { ms: f64, side: Option<i8> },
    Wake,
    PlayAct(Act),
    MouseChip { button: Button, bg: String, fg: String },
    /// None ends a mood.
    SetMood { mood: Option<Mood>, ms: Option<f64> },
    /// None ends a scene (and frees a keyboard left away).
    IdleScene(Option<(IdleScene, f64)>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Boop,
    Dizzy,
}

/// What one event or tick asks of the model and the speakers. Sounds come after the calls of the same step.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Effects {
    pub calls: Vec<ModelCall>,
    pub sounds: Vec<Sound>,
}

pub(crate) const EMOTION_MS: f64 = 2800.0;
const BOARD_WHITE: &str = "#e9e6dc";

/// The behaviour of one cat. Construction's own calls come out of the first `handle` or `tick`.
pub struct CatCore {
    s: BehaviourSettings,
    rng: Rng,
    hour: u32,
    now: f64,
    out: Effects,
    clock: ModelClock,
    timers: Timers,
    // Held input, in press order; tail keys are a subset of keys.
    keys: Vec<String>,
    buttons: Vec<Button>,
    tail_keys: Vec<String>,
    key_times: Vec<f64>,
    right_tap_at: f64,
    last_mouse_at: f64,
    left_mouse: bool,
    everywhere_on: bool,
    // Petting by hovering the head.
    hover_anchor: Option<(f64, f64, f64)>,
    pet_until: f64,
    pet_start_at: f64,
    pet_last_at: f64,
    hearts_until: f64,
    boop_until: f64,
    // Idle rhythm (acts.rs).
    idle_timer: Option<u64>,
    scene_timer: Option<u64>,
    scene_at: f64,
    yawn_at: f64,
    big_scenes: u32,
    small_timers: Vec<u64>,
    small_act_n: usize,
    scene_since_touch: bool,
    keyboard_away: bool,
    sleep_ms: f64,
    // Moods (mood.rs).
    annoyance: Annoyance,
    annoy_timer: Option<u64>,
    annoy_step_at: f64,
    shake: ShakeDetector,
    dizzy_sound_at: f64,
    dragging: bool,
    // Window state (window.rs).
    privacy: bool,
    paused: bool,
    over_cat: bool,
    collar: bool,
    peek_edge: PeekEdge,
    peek_preview: PeekEdge,
}

impl CatCore {
    pub fn new(settings: &BehaviourSettings, seed: u64, hour: u32, now_ms: f64) -> CatCore {
        let mut c = CatCore {
            s: settings.clone(),
            rng: Rng::new(seed),
            hour,
            now: now_ms,
            out: Effects::default(),
            clock: ModelClock::new(now_ms),
            timers: Timers::default(),
            keys: Vec::new(),
            buttons: Vec::new(),
            tail_keys: Vec::new(),
            key_times: Vec::new(),
            right_tap_at: f64::NEG_INFINITY,
            last_mouse_at: f64::NEG_INFINITY,
            left_mouse: false,
            everywhere_on: true,
            hover_anchor: None,
            pet_until: 0.0,
            pet_start_at: 0.0,
            pet_last_at: f64::NEG_INFINITY,
            hearts_until: 0.0,
            boop_until: 0.0,
            idle_timer: None,
            scene_timer: None,
            scene_at: 0.0,
            yawn_at: 0.0,
            big_scenes: 0,
            small_timers: Vec::new(),
            small_act_n: 0,
            scene_since_touch: false,
            keyboard_away: false,
            sleep_ms: sleep::sleep_delay_ms(12),
            annoyance: Annoyance::default(),
            annoy_timer: None,
            annoy_step_at: f64::NEG_INFINITY,
            shake: ShakeDetector::default(),
            dizzy_sound_at: f64::NEG_INFINITY,
            dragging: false,
            privacy: false,
            paused: false,
            over_cat: false,
            collar: false,
            peek_edge: PeekEdge::None,
            peek_preview: PeekEdge::None,
        };
        c.touch();
        c
    }

    /// One event at `now_ms`; timers due by then fire first (as setTimeout would have), so a late tick loses none.
    pub fn handle(&mut self, ev: CoreEvent, now_ms: f64, probe: &dyn ModelProbe) -> Effects {
        let mut fx = self.tick(now_ms);
        self.now = now_ms;
        match ev {
            CoreEvent::Key { vk, down: true, repeat } => self.on_key_down(vk, repeat),
            CoreEvent::Key { vk, down: false, .. } => self.on_key_up(vk),
            CoreEvent::Button { button, down: true } => self.on_mouse_down(button),
            CoreEvent::Button { button, down: false } => self.on_mouse_up(button),
            CoreEvent::MouseMove { x, y } => self.on_mouse_move(x, y),
            CoreEvent::Wheel { dy, glass, still } => self.on_wheel(dy, glass, still),
            CoreEvent::Cursor { rel_x, rel_y, over_cat } => self.on_cursor(rel_x, rel_y, over_cat, probe),
            CoreEvent::CatTap { rel_x, rel_y } => self.on_cat_tap(rel_x, rel_y, probe),
            CoreEvent::Pet(cmd) => self.apply_pet(cmd),
            CoreEvent::PrivacyTyping => self.wake(),
            CoreEvent::Privacy(on) => self.set_privacy(on),
            CoreEvent::Pause(on) => self.set_paused(on),
            CoreEvent::Drag { on } => self.set_dragging(on),
            CoreEvent::DragVelocity { vx, vy } => self.update_drag_velocity(vx, vy),
            CoreEvent::PeekEdge(e) => self.set_peek_edge(e),
            CoreEvent::PeekPreview(e) => self.set_peek_preview(e),
            CoreEvent::LeftMouse(on) => self.set_left_mouse(on),
            CoreEvent::Settings(s) => self.apply_settings(s),
            CoreEvent::NameTag(tag) => self.set_name_tag(tag),
        }
        let out = std::mem::take(&mut self.out);
        fx.calls.extend(out.calls);
        fx.sounds.extend(out.sounds);
        fx
    }

    /// Fires every timer due by `now_ms` in (due, seq) order, each at its own due time.
    pub fn tick(&mut self, now_ms: f64) -> Effects {
        while let Some((due, timer)) = self.timers.pop_due(now_ms) {
            self.now = due;
            match timer {
                Timer::Yawn => self.emit(ModelCall::PlayAct(Act::Yawn)),
                Timer::Scene => self.start_scene(),
                Timer::SmallAct => self.play_small_act(),
                Timer::Annoy => self.step_annoy(due),
            }
        }
        self.now = now_ms;
        std::mem::take(&mut self.out)
    }

    /// When the next timer is due, if any.
    pub fn next_timer_ms(&self) -> Option<f64> {
        self.timers.next_due()
    }

    pub fn snapshot(&self) -> CatSnapshot {
        CatSnapshot {
            keys: self.keys.clone(),
            buttons: self.buttons.clone(),
            tail_keys: self.tail_keys.clone(),
            peek_pose: self.peek_pose(),
            cross: self.annoyance.cross,
            privacy: self.privacy,
            paused: self.paused,
        }
    }

    /// The local hour (0..23): the yawn and sleep delays follow it from the next input.
    pub fn set_hour(&mut self, hour: u32) {
        self.hour = hour;
    }

    /// A point on the pet window (fractions) in the model's -1..1 stage coordinates, undoing the peek turn.
    pub fn model_point(&self, rel_x: f64, rel_y: f64) -> (f64, f64) {
        let (x, y) = self.unpeek(rel_x, rel_y);
        (x * 2.0 - 1.0, y * 2.0 - 1.0)
    }

    /// The model sees every call: its clock answers `state()`.
    fn emit(&mut self, call: ModelCall) {
        self.clock.apply(self.now, &call);
        self.out.calls.push(call);
    }

    fn sleeping(&mut self) -> bool {
        self.clock.state(self.now) == sleep::ModelState::Sleeping
    }

    fn arm(&mut self, delay_ms: f64, timer: Timer) -> u64 {
        self.timers.arm(self.now, delay_ms, timer)
    }

    fn clear(&mut self, id: Option<u64>) {
        if let Some(id) = id {
            self.timers.clear(id);
        }
    }

    fn apply_settings(&mut self, s: BehaviourSettings) {
        let peeking = self.peeking();
        self.emit(ModelCall::SetOptions(vec![
            Opt::KeyLabels(s.key_labels && !peeking),
            Opt::BoardColor(if s.white_keyboard { BOARD_WHITE.into() } else { String::new() }),
            Opt::FpsCap(s.fps_cap),
        ]));
        if s.gaze == Gaze::Screen {
            self.emit(ModelCall::SetOptions(vec![Opt::Everywhere(true)]));
            self.everywhere_on = true;
        }
        self.s = s;
    }

    /// True when `code` was not held yet.
    fn press_key(&mut self, code: String) -> bool {
        if self.keys.contains(&code) {
            return false;
        }
        self.keys.push(code);
        self.push_input();
        true
    }

    fn push_input(&mut self) {
        let call = ModelCall::SetInput { keys: self.keys.clone(), buttons: self.buttons.clone(), tail: self.tail_keys.clone() };
        self.emit(call);
    }
}

/// JS Math.round: halves round up.
pub(crate) fn js_round(x: f64) -> f64 {
    let f = x.floor();
    if x - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}
