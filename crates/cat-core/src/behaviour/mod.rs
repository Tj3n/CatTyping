//! What the cat does and when: a port of the 3D adapter (src/cat3d/cat3dEngine.ts) and the rules it shares with the
//! 2D cat (annoyance, shake, tail keys, glass paws). Events and timers in, `ModelCall`s out, one per call the JS
//! adapter makes on the model's handle (A9), so the Rust model takes the same calls. Time is always an argument;
//! randomness is the seeded `Rng`.
mod acts;
pub mod glass_paws;
pub mod json;
mod mood;
mod music_box;
mod petting;
mod pointer;
mod slack;
pub mod sleep;
mod snapshot;
mod timers;
mod typing;
mod window;

pub use acts::pick_scene;
pub use music_box::{MusicBox, MUSIC_BOX_TYPES};
pub use petting::{PetCommand, PetZone, TapZone, MEOW_MS};
pub use snapshot::{CatSnapshot, PeekPose};
pub use window::PEEK_HEAD;

use crate::input::{Button, CoreEvent};
use crate::looks::{CoatLayers, CoatStyle, ColorKey};
use crate::skins::{Coat3dColors, SkinConfig};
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
    /// "Centered": from the middle of the screen, so a cat in a corner does not roll its eyes; straight at a pointer
    /// near the cat.
    Screen,
    /// "Direct": from the cat to the pointer, wherever it is.
    Window,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TailKeyMode {
    Smart,
    Off,
}

pub use crate::skins::ChipColors;

/// The settings the behaviour reads, plus the stage size and the OS's reduced-motion flag.
#[derive(Clone, Debug, PartialEq)]
pub struct BehaviourSettings {
    pub key_labels: bool,
    pub white_keyboard: bool,
    pub gaze: Gaze,
    pub fps_cap: u32,
    pub tail_key_mode: TailKeyMode,
    /// K88: off, the cat only watches the pointer; its paws leave the mouse and the trackpad alone.
    pub use_mouse: bool,
    /// The 2D breed ("black" or "ragdoll") and the cat's skin (None: the breed's own); they decide the coat unless
    /// coat3d is one of the model's own coats.
    pub breed_id: String,
    /// Boxed: a skin is large and CoreEvent carries these settings.
    pub skin: Option<Box<SkinConfig>>,
    /// The model's preset coat; "" or an unknown id means the skin decides.
    pub coat3d: String,
    /// The user's colours (K35) and layers (K71) over the preset coat or the skin's.
    pub colors3d: Coat3dColors,
    pub style3d: CoatLayers,
    /// The pet box in CSS px (420 x 440 at scale 1).
    pub stage_w: f64,
    pub stage_h: f64,
    pub reduced_motion: bool,
    /// The hat the cat wears (cat-scene3d HAT_IDS); "" for none.
    pub hat: String,
    /// K111: the ribbon on the tail.
    pub tail_ribbon: bool,
    /// K112: plays what CatTyping+ adds, the idle scenes and the moods of the eyes (K114); off, only the small acts, the yawn and sleep.
    pub scenes: bool,
    /// K133: after `slack_off_minutes` of unbroken work the cat plays one of them over the input. One of `scenes` too.
    pub slack_off: bool,
    pub slack_off_minutes: u32,
    /// K132: a music box while music plays, and which; None is a new draw each time.
    pub music_box: bool,
    pub music_box_type: Option<MusicBox>,
}

impl Default for BehaviourSettings {
    fn default() -> Self {
        BehaviourSettings {
            key_labels: true,
            white_keyboard: false,
            gaze: Gaze::Screen,
            fps_cap: 0,
            tail_key_mode: TailKeyMode::Smart,
            use_mouse: true,
            breed_id: "black".into(),
            skin: None,
            coat3d: String::new(),
            colors3d: Coat3dColors::default(),
            style3d: CoatLayers::default(),
            stage_w: 420.0,
            stage_h: 440.0,
            reduced_motion: false,
            hat: String::new(),
            tail_ribbon: false,
            scenes: true,
            slack_off: false,
            slack_off_minutes: 3,
            music_box: false,
            music_box_type: None,
        }
    }
}

impl BehaviourSettings {
    /// coat3d is one of the model's own coats.
    fn preset_coat(&self) -> bool {
        crate::skins::is_model_coat(&self.coat3d)
    }

    /// The mouse chip colours: the user's accent, or the skin's.
    fn chip_colors(&self) -> ChipColors {
        crate::skins::mouse_chip_colors(&self.breed_id, self.skin.as_deref(), self.colors3d.accent_color.as_deref().unwrap_or_default())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Cross,
    Boop,
    Chin,
    Dizzy,
    /// K59: a reminder is due; the mouth opens with the meow sound.
    Meow,
    /// K114 (CatTyping+), the eyes alone: big and shining, stars, light bulbs (an idea), drowsy (half shut).
    Sparkle,
    Stars,
    Idea,
    Drowsy,
}

impl Mood {
    pub fn name(self) -> &'static str {
        match self {
            Mood::Cross => "cross",
            Mood::Boop => "boop",
            Mood::Chin => "chin",
            Mood::Dizzy => "dizzy",
            Mood::Meow => "meow",
            Mood::Sparkle => "sparkle",
            Mood::Stars => "stars",
            Mood::Idea => "idea",
            Mood::Drowsy => "drowsy",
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
    /// K104: the mouse turns into a robot and the cat burns it to a lump.
    Robot,
    /// K118: party glasses, two stage lights and a light stick.
    Party,
    /// K119: a retro game on a floating screen.
    Arcade,
    /// K126: a shower (or snow) that the cat waits out under a big leaf.
    Leaf,
    /// K134: a sleepy cat builds itself a cup of coffee in a cloud of dust.
    Coffee,
    /// K139: a salmon falls from the sky; the cat cuts it into sushi with a katana and eats it.
    Sushi,
}

/// The robot scene's length (K104): its beats are fixed.
pub const ROBOT_SCENE_MS: f64 = 30_000.0;
/// The party's length (K118), fixed too.
pub const PARTY_SCENE_MS: f64 = 22_000.0;
/// The arcade's length (K119), fixed too.
pub const ARCADE_SCENE_MS: f64 = 15_000.0;
/// The leaf's length (K126), fixed too.
pub const LEAF_SCENE_MS: f64 = 15_000.0;
/// The coffee's length (K134), fixed too.
pub const COFFEE_SCENE_MS: f64 = 22_000.0;
/// The sushi's length (K139), fixed too.
pub const SUSHI_SCENE_MS: f64 = 25_000.0;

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
    /// The user's layers and colours over the coat.
    Style(Box<crate::looks::CoatStyle>),
    /// A colour tweak over the coat; "" gives the part back.
    Color(crate::looks::ColorKey, String),
    /// The toy mouse's body; "" is the model's default. The app does not send it.
    MouseBodyColor(String),
    /// Letters on the key caps. The app does not send it (its key labels are the chips).
    CapLetters(bool),
    /// The hat (cat-scene3d HAT_IDS); "" or an unknown id takes it off.
    Hat(String),
    /// K111: the ribbon wound round the tail, with its bow.
    TailRibbon(bool),
}

/// One call on the model's handle (catModel3d.js `Cat3dHandle`).
#[derive(Clone, Debug, PartialEq)]
pub enum ModelCall {
    /// Held keys, buttons and the keys the tail holds, in press order.
    SetInput { keys: Vec<String>, buttons: Vec<Button>, tail: Vec<String> },
    SetOptions(Vec<Opt>),
    LookAt { x: f64, y: f64 },
    /// The centered gaze's pointer, -1..1 from the middle of the screen; None looks straight at `LookAt`'s.
    ScreenLook(Option<(f64, f64)>),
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
    /// K131: happy and swaying to the music for `ms` (0 ends it), with the party's notes or without.
    Groove { ms: f64, notes: bool },
    /// K132: this music box comes in behind the tail, or the one there leaves.
    MusicBox(Option<MusicBox>),
    /// None ends a scene (and frees a keyboard left away).
    IdleScene(Option<(IdleScene, f64)>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Boop,
    Dizzy,
    /// K59: cat-audio's meow `n`; the mood lasts `MEOW_MS[n]`.
    Meow { n: usize },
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
    chips: ChipColors,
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
    /// The last `ScreenLook` sent.
    screen_look: Option<(f64, f64)>,
    // Petting by hovering the head.
    hover_anchor: Option<(f64, f64, f64)>,
    pet_until: f64,
    pet_start_at: f64,
    pet_last_at: f64,
    hearts_until: f64,
    boop_until: f64,
    /// K114: what the last finished agent job played, an index of petting.rs DONE_MOODS.
    last_done: Option<usize>,
    // Idle rhythm (acts.rs).
    idle_timer: Option<u64>,
    scene_timer: Option<u64>,
    scene_at: f64,
    yawn_at: f64,
    big_scenes: u32,
    small_timers: Vec<u64>,
    small_act_n: usize,
    /// The scenes since the last input: none comes twice.
    scenes_played: Vec<IdleScene>,
    /// K104: a test switch, every scene is this one.
    forced_scene: Option<IdleScene>,
    sleep_ms: f64,
    /// K131: the break to the music ends then.
    groove_until: f64,
    slack: slack::Slack,
    /// K132: the music box (music_box.rs).
    music: music_box::State,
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
            chips: settings.chip_colors(),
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
            screen_look: None,
            hover_anchor: None,
            pet_until: 0.0,
            pet_start_at: 0.0,
            pet_last_at: f64::NEG_INFINITY,
            hearts_until: 0.0,
            boop_until: 0.0,
            last_done: None,
            idle_timer: None,
            scene_timer: None,
            scene_at: 0.0,
            yawn_at: 0.0,
            big_scenes: 0,
            small_timers: Vec::new(),
            small_act_n: 0,
            scenes_played: Vec::new(),
            forced_scene: None,
            sleep_ms: sleep::sleep_delay_ms(12),
            groove_until: 0.0,
            slack: slack::Slack::default(),
            music: Default::default(),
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

    /// Every idle scene is `kind` from now on (when its rules allow it), or the draw again with `None`.
    pub fn force_scene(&mut self, kind: Option<IdleScene>) {
        self.forced_scene = kind;
    }

    /// One event at `now_ms`; timers due by then fire first (as setTimeout would have), so a late tick loses none.
    pub fn handle(&mut self, ev: CoreEvent, now_ms: f64, probe: &dyn ModelProbe) -> Effects {
        let mut fx = self.tick(now_ms);
        self.now = now_ms;
        match ev {
            _ if self.slacks_through(&ev) => {}
            CoreEvent::Key { vk, down: true, repeat } => self.on_key_down(vk, repeat),
            CoreEvent::Key { vk, down: false, .. } => self.on_key_up(vk),
            CoreEvent::Button { button, down: true } => self.on_mouse_down(button),
            CoreEvent::Button { button, down: false } => self.on_mouse_up(button),
            CoreEvent::MouseMove { x, y } => self.on_mouse_move(x, y),
            CoreEvent::Wheel { dy, glass, still } => self.on_wheel(dy, glass, still),
            CoreEvent::Cursor { rel_x, rel_y, over_cat } => self.on_cursor(rel_x, rel_y, over_cat, probe),
            CoreEvent::ScreenCursor { x, y } => self.on_screen_cursor(x, y),
            CoreEvent::CatTap { rel_x, rel_y } => self.on_cat_tap(rel_x, rel_y, probe),
            CoreEvent::Pet(cmd) => self.apply_pet(cmd),
            CoreEvent::Groove { ms } => self.groove(ms),
            CoreEvent::Music(playing) => self.set_music(playing),
            CoreEvent::PlayScene(kind) => self.play_scene(kind),
            CoreEvent::PrivacyTyping => self.wake(),
            CoreEvent::PadContact => self.on_pad_contact(),
            CoreEvent::Privacy(on) => self.set_privacy(on),
            CoreEvent::Pause(on) => self.set_paused(on),
            CoreEvent::Drag { on } => self.set_dragging(on),
            CoreEvent::DragVelocity { vx, vy } => self.update_drag_velocity(vx, vy),
            CoreEvent::PeekEdge(e) => self.set_peek_edge(e),
            CoreEvent::PeekPreview(e) => self.set_peek_preview(e),
            CoreEvent::LeftMouse(on) => self.set_left_mouse(on),
            CoreEvent::Settings(s) => self.apply_settings(*s),
            CoreEvent::NameTag(tag) => self.set_name_tag(*tag),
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
                // The model saw no input since the scene began: its sleep starts from here, as the yawn does.
                Timer::Slack => self.wake(),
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
        self.note_mood(&call);
        self.out.calls.push(call);
    }

    pub fn sleeping(&mut self) -> bool {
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
        // Without a preset the skin decides the coat, and the accent (as the 2D pressed keys do) until the user picks one.
        let skin_coat = (!s.preset_coat()).then(|| crate::skins::skin_to_coat(&s.breed_id, s.skin.as_deref()));
        let skin_accent = skin_coat.as_ref().map(|(_, accent)| accent.clone());
        // Both are sent every time, so nothing is left over from the last coat.
        let mut opts = vec![
            Opt::Color(ColorKey::Accent, s.colors3d.accent_color.clone().or(skin_accent).unwrap_or_default()),
            Opt::Style(Box::new(CoatStyle { layers: s.style3d.clone(), colors: s.colors3d.clone() })),
        ];
        match skin_coat {
            // The model applies customCoat at once only when the coat is "custom".
            Some((coat, _)) => opts.extend([Opt::Coat("custom".into()), Opt::CustomCoat(Box::new(coat))]),
            None => opts.push(Opt::Coat(s.coat3d.clone())),
        }
        opts.extend([
            Opt::KeyLabels(s.key_labels && !peeking),
            Opt::BoardColor(if s.white_keyboard { BOARD_WHITE.into() } else { String::new() }),
            Opt::FpsCap(s.fps_cap),
        ]);
        self.emit(ModelCall::SetOptions(opts));
        if s.hat != self.s.hat {
            self.emit(ModelCall::SetOptions(vec![Opt::Hat(s.hat.clone())]));
        }
        if s.tail_ribbon != self.s.tail_ribbon {
            self.emit(ModelCall::SetOptions(vec![Opt::TailRibbon(s.tail_ribbon)]));
        }
        self.chips = s.chip_colors();
        if s.gaze == Gaze::Window {
            self.set_screen_look(None);
        }
        let mouse_changed = s.use_mouse != self.s.use_mouse;
        let retyped = s.music_box_type != self.s.music_box_type;
        self.s = s;
        self.check_slacking();
        self.update_music_box(retyped);
        if mouse_changed {
            self.push_input();
        }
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

    /// Not in a slack-off scene (K133): its end sends what is held then.
    fn push_input(&mut self) {
        if self.slacking() {
            return;
        }
        let buttons = if self.s.use_mouse { self.buttons.clone() } else { Vec::new() };
        let call = ModelCall::SetInput { keys: self.keys.clone(), buttons, tail: self.tail_keys.clone() };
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
