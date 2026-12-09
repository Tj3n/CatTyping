//! The port of src/cat3d/catModel3d.js: the default (tuxedo) cat at its keyboard. Names follow the JavaScript so the
//! two can be read side by side; tests/parity_model.rs holds them to the JS frame for frame. animateFrame's steps run
//! in its order: typing, the pointer and the mouse, sleep and the loaf, acts (stretch, lick, yawn, tail, pounce,
//! looks, tilt, ear, stare), moods (cross, boop, dizzy, chin), petting, glass paws and keys the tail presses. Left out (branches never taken here):
//! idle scenes, the trackpad, the collar and name tag, the automatic act pool (off in
//! the app: the behaviour core plays acts), DOM overlays (zzz, vein, stars, hearts, key chips: P2.4), textures (the
//! glass paw's sprite, the spiral) and other coats (P2.3).
use crate::draw_list::{CapGroup, CapInstance, DrawItem, DrawList};
use crate::geom::*;
use crate::math::*;
use crate::pick::{bounds, PickKey, PickPart, PickScene, Side};
use cat_core::behaviour::sleep::ModelClock;
use cat_core::behaviour::glass_paws::{self, GlassPaw, GLASS_HOLD_MS, GLASS_SETTLE_MS};
use cat_core::behaviour::{Act, ModelCall, Mood};
use cat_core::input::{Button, CoreEvent};
use cat_core::keys::code_for_vk;
use cat_core::pacing::{active_ms_for_cap, frame_gap_ms};
use cat_core::time::Rng;
use glam::{DMat4, DVec2, DVec3};
use std::collections::HashMap;
use std::sync::Arc;
use std::f64::consts::{PI, TAU};

mod body;
mod face;
mod head;
mod input;
mod keyboard;
mod legs;
mod mouse;

pub const CAMERA_EYE: DVec3 = DVec3::new(0.0, 5.0, 10.2);
pub const CAMERA_TARGET: DVec3 = DVec3::new(0.0, 1.59, 0.45);
const CAMERA_FOV_WIDE: f64 = 29.4;
const CAMERA_FOV_TALL: f64 = 28.6;
const POINTER_REF_WIDTH: f64 = 730.0;
const POINTER_ONLY_AFTER_MS: f64 = 2_200.0;

const UNIT: f64 = 0.18;
const Z0: f64 = 0.92;
const KEY_TOP_Y: f64 = 0.2;
const KEYBOARD_X: f64 = 0.2825;
const HEAD_RADII: [f64; 3] = [0.86, 0.66, 0.7];
const DISC_RINGS: usize = 6;
const DISC_SEGMENTS: usize = 32;
const PAW_RISE_MS: f64 = 30.0;
const PAW_FALL_MS: f64 = 46.0;
const PAW_STROKE_MS: f64 = PAW_RISE_MS + PAW_FALL_MS;
const STARE_AFTER_MS: f64 = 9000.0;
const STARE_FOR_MS: f64 = 3500.0;
const SHORT_HOLD_MS: f64 = 1400.0;
const LONG_HOLD_MS: f64 = 60000.0;
const NEVER: f64 = -1_000_000_000.0;
/// One display frame (requestAnimationFrame at 60 Hz).
const FRAME_TICK_MS: f64 = 16.0;

// The model's SHAPE defaults (the shape editor's sliders).
const HEAD_SIZE: f64 = 0.86;
const HEAD_W: f64 = 0.94;
const HEAD_H: f64 = 1.01;
const NECK: f64 = 0.02;
const NECK_W: f64 = 1.31;
const EAR_SIZE: f64 = 1.05;
const EAR_SPREAD: f64 = 0.95;
const EYE_SIZE: f64 = 1.2;
const EYE_SPREAD: f64 = 0.9;
const EYE_Y: f64 = 0.31;
const EYE_TILT: f64 = -0.08;
const BODY_W: f64 = 0.86;
const BODY_H: f64 = 0.98;
const LEG_THICK: f64 = 0.97;
const LEG_GAP: f64 = 1.0;
const FOOT_SIZE: f64 = 0.89;
const TAIL_THICK: f64 = 0.73;
const SHOULDER_W: f64 = 1.15;
const WHISK_Y: f64 = 0.08;

pub fn hex(c: &str) -> DVec3 {
    let n = u32::from_str_radix(c.trim_start_matches('#'), 16).unwrap_or(0);
    DVec3::new(((n >> 16) & 255) as f64, ((n >> 8) & 255) as f64, (n & 255) as f64) / 255.0
}

/// One mesh drawn with one flat colour.
#[derive(Clone, Copy, Debug)]
struct Part {
    node: usize,
    mesh: usize,
    color: DVec3,
    side: Side,
    layer: u8,
    order: i32,
}

struct Key {
    code: &'static str,
    group: usize,
    x: f64,
    y: f64,
    z: f64,
    w: f64,
    base: DVec3,
    tint: DVec3,
    down: bool,
    glow: f64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PawMode {
    Rest,
    Up,
    Key,
    Mouse,
    Lick,
    Swat,
    Glass,
}

/// The model's `state.act`: the behaviour core's acts plus the two the model starts itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ModelAct {
    LookL,
    LookR,
    Tilt,
    Ear,
    Lick,
    Stare,
    Stretch,
    Tail,
    Yawn,
    Pounce,
}

impl ModelAct {
    fn of(a: Act) -> ModelAct {
        match a {
            Act::Tilt => ModelAct::Tilt,
            Act::Ear => ModelAct::Ear,
            Act::Lick => ModelAct::Lick,
            Act::LookL => ModelAct::LookL,
            Act::Stretch => ModelAct::Stretch,
            Act::Tail => ModelAct::Tail,
            Act::LookR => ModelAct::LookR,
            Act::Yawn => ModelAct::Yawn,
        }
    }

    /// playAct's default length.
    fn ms(self) -> f64 {
        match self {
            ModelAct::Ear => 420.0,
            ModelAct::Lick => 3200.0,
            ModelAct::Stare => 4200.0,
            ModelAct::Tail => 1400.0,
            _ => 1700.0,
        }
    }
}

/// What a drawn frame changes after its renderScene (the tongue and the yawning mouth): the next frame shows it.
#[derive(Clone, Copy)]
struct AfterRender {
    tongue: bool,
    now: f64,
    yawn_open: f64,
}

struct Leg {
    sign: f64,
    rim: usize,
    core: usize,
    root: usize,
    foot: usize,
    foot_outline: usize,
    pos: DVec3,
    to: DVec3,
    from: DVec3,
    tap_at: f64,
    landed: bool,
    pending: Option<usize>,
    held: bool,
    mode: PawMode,
    glass: GlassPaw,
    glass_amt: f64,
    /// The paw drawn flat on the glass (a sprite; drawn from P2.3).
    glass_sprite: usize,
}

/// The tail's key tap, shaped like a paw's so land_paw can land it. Positions are in the cat group's space.
struct TailTap {
    to: DVec3,
    from: DVec3,
    pos: DVec3,
    tap_at: f64,
    landed: bool,
    pending: Option<usize>,
    held: bool,
    released_at: f64,
}

struct Eye {
    s: f64,
    iris: usize,
    pupil: usize,
    lid: usize,
    blush: usize,
    spiral: usize,
}

struct Hold {
    at: f64,
    command: bool,
}

/// animateFrame's locals the parts share, in the order it sets them.
#[derive(Clone, Copy, Default)]
struct Step {
    now: f64,
    raw_dt: f64,
    dt: f64,
    asleep: bool,
    is_typing: bool,
    paws_up: bool,
    mouse_in_use: bool,
    mouse_focus: bool,
    mood_now: Option<Mood>,
    excitement: f64,
    sneeze: f64,
    wobble: f64,
    breath: f64,
    bounce: f64,
    stretching: bool,
    licking: bool,
    yawning: bool,
    pouncing: bool,
    yawn_open: f64,
    crouch: bool,
    swat: bool,
    /// The loaf, 0 under 0.003.
    loaf: f64,
    height_scale: f64,
    shear_x: f64,
    shear_z: f64,
    happy: bool,
    is_idle: bool,
    paw_near_mouth: bool,
    glass_on: bool,
    glass_upright: bool,
}

pub struct Cat3d {
    nodes: Vec<Node>,
    /// The JavaScript's names for nodes (`headGroup`, `legs.L.rim`), for the parity tests.
    names: Vec<(String, usize)>,
    /// The model's 200 ms hold timer: the next time it fires.
    hold_tick_at: f64,
    meshes: Vec<Arc<MeshData>>,
    dirty: Vec<bool>,
    /// Bounding spheres for key_at, dropped when a mesh's vertices change.
    spheres: Vec<Option<(DVec3, f64)>>,
    /// Meshes moved since the last pick_scene: their spheres are left to key_at (they move again next frame).
    moved_since_pick: Vec<bool>,
    parts: Vec<Part>,
    world: Vec<DMat4>,
    keys: Vec<Key>,
    cap_meshes: Vec<usize>,
    stage: DVec2,
    // Nodes the frame moves.
    keyboard: usize,
    mouse_group: usize,
    mouse_body: usize,
    mouse_wheel: usize,
    covers: [usize; 2],
    body_shear: usize,
    body: usize,
    head_shear: usize,
    head: usize,
    ear_pivots: [usize; 2],
    tail: usize,
    eyes: [Eye; 2],
    legs: [Leg; 2],
    // Colours.
    mouse_body_color: DVec3,
    wheel_color: DVec3,
    key_glow: DVec3,
    leg_color: DVec3,
    eye_color: DVec3,
    shut_color: DVec3,
    // Input state (the adapter's sets and the model's `state`).
    adapter_keys: Vec<String>,
    adapter_buttons: Vec<Button>,
    prev_keys: Vec<String>,
    prev_buttons: usize,
    button_down_since: f64,
    btn: [bool; 3],
    down: HashMap<String, usize>,
    hold: HashMap<String, Hold>,
    over_cat: bool,
    active_ms: f64,
    last: f64,
    last_key: f64,
    last_mouse: f64,
    last_click: f64,
    last_wheel: f64,
    wheel_at: f64,
    wheel_dir: f64,
    last_look_at: f64,
    jolt: f64,
    thump: f64,
    thump_side: f64,
    rate: f64,
    turn: f64,
    nod: f64,
    tilt: f64,
    lid: f64,
    blink_at: f64,
    blink_until: f64,
    gaze: DVec2,
    pointer: Option<DVec2>,
    /// The `everywhere` option: lookAt follows the pointer outside the window.
    follow_everywhere: bool,
    phase: f64,
    last_side: usize,
    mouse_down: bool,
    wig: DVec2,
    mouse_lean: f64,
    sx: f64,
    fwd: f64,
    fwd_goal: f64,
    pupil: f64,
    ear_tw: f64,
    ear_at: f64,
    motion_px: Option<DVec2>,
    motion_at: f64,
    motion_v: DVec2,
    rng: Rng,
    /// The model's sleep, pet and typing clock, shared with the behaviour core (one set of rules).
    clock: ModelClock,
    // Frame pacing (animateFrame's lastFrameAt and frameTimer).
    last_frame_at: f64,
    frame_timer_due: Option<f64>,
    next_attempt: f64,
    /// The attempt a display frame after a drawn one, when pacing will cut it short: the runtime does not wake for
    /// it, the model runs it when next touched (it still eases the mouse and sets the next frame's dt).
    skipped_due: Option<f64>,
    /// `catch_up` ran that attempt and it drew (a one-frame gap, typing): the next `animate` shows it.
    drew_late: bool,
    woke_at: f64,
    // Sleep, acts, moods and petting (the rest of the model's `state`).
    bounce_at: f64,
    stretch_by: f64,
    act: Option<ModelAct>,
    act_until: f64,
    pounce_at: f64,
    pounced: bool,
    low: f64,
    loaf: f64,
    tail_down: f64,
    /// poseTail's last (down, sway, reach, target): it skips smaller changes.
    tail_last: (f64, f64, f64, DVec3),
    tail_reach: f64,
    tail_tap: TailTap,
    /// The keys the adapter gave the tail (its setInput third set).
    adapter_tail: Vec<String>,
    shake: f64,
    pet_side: Option<f64>,
    mood: Option<Mood>,
    mood_at: f64,
    mood_until: f64,
    cross_amt: f64,
    boop_amt: f64,
    dizzy_amt: f64,
    chin_amt: f64,
    cross_side: f64,
    dizzy_phase: f64,
    sneezed: bool,
    next_heart_at: f64,
    secure: bool,
    paused: bool,
    /// prefers-reduced-motion (P2.4 reads the OS setting).
    reduced_motion: bool,
    after_render: Option<AfterRender>,
    tongue: usize,
    mouth: usize,
    // A glass run (scrolling behind the cat).
    glass_at: f64,
    glass_until: f64,
    glass_dir: i8,
    glass_still: bool,
}

const L: usize = 0;
const R: usize = 1;
/// The tail, as a key-pressing side.
const T: usize = 2;
const TAIL_TIP_Y: f64 = KEY_TOP_Y + 0.06;
const TAIL_LIFT: f64 = 0.4;
const TAIL_LINGER_MS: f64 = 250.0;
const CAT_Z: f64 = 0.08;
const PAW_REST: [DVec3; 2] = [DVec3::new(-0.23 * LEG_GAP, 0.11, 0.76), DVec3::new(0.23 * LEG_GAP, 0.11, 0.76)];
const PAW_RAISED: [DVec3; 2] = [DVec3::new(-0.46 * LEG_GAP, BODY_H * 1.1, 0.9), DVec3::new(0.46 * LEG_GAP, BODY_H * 1.1, 0.9)];
const MOUSE_REST: DVec3 = DVec3::new(-1.795 + KEYBOARD_X, 0.0, 1.08);
// mousePawSide with the toy mouse on the right hand side setting (setLeftMouse(false)).
const MOUSE_PAW: usize = L;
const GLASS_X: f64 = 0.52;
const GLASS_Y_HIGH: f64 = 2.6;
const GLASS_Y_LOW: f64 = 1.6;
const GLASS_Z: f64 = 1.7;
const GLASS_LIFT_Z: f64 = 0.14;
const GLASS_PAW_SIZE: f64 = 0.6;
const GLASS_PAW_LOW_SCALE: f64 = 0.85;
const GLASS_PAW_RAISE: f64 = 0.14;
const GLASS_SHOULDER_DROP: f64 = 0.4;
const MOUSE_SIGN: f64 = 1.0;

fn shoulder_anchor(side: usize) -> DVec3 {
    let sign = if side == L { -1.0 } else { 1.0 };
    DVec3::new(sign * (LEG_GAP * 0.25).min(BODY_W * 0.42), BODY_H * 1.5, 0.19)
}

fn leg_radius_at(p: f64) -> f64 {
    LEG_THICK * 0.16 * lerp(1.6, 0.8, smoothstep(0.0, 0.8, p))
}

fn f3(v: DVec3) -> [f32; 3] {
    [v.x as f32, v.y as f32, v.z as f32]
}

impl Cat3d {
    /// The tuxedo cat after applyCoat + applyShape, for a stage of `width` x `height` CSS pixels.
    pub fn new(width: f64, height: f64, now: f64) -> Cat3d {
        Cat3d::with_seed(width, height, now, now as u64)
    }

    /// As `new`, with the seed of the model's Math.random.
    pub fn with_seed(width: f64, height: f64, now: f64, seed: u64) -> Cat3d {
        let fur = hex("#151515");
        let line = hex("#8b8f86");
        let patch = hex("#f8f6ef");
        let eye_color = hex("#e2b93b");
        let mut c = Cat3d {
            nodes: Vec::new(),
            names: Vec::new(),
            hold_tick_at: now + 200.0,
            meshes: Vec::new(),
            dirty: Vec::new(),
            spheres: Vec::new(),
            moved_since_pick: Vec::new(),
            parts: Vec::new(),
            world: Vec::new(),
            keys: Vec::new(),
            cap_meshes: Vec::new(),
            stage: DVec2::new(width, height),
            keyboard: 0,
            mouse_group: 0,
            mouse_body: 0,
            mouse_wheel: 0,
            covers: [0; 2],
            body_shear: 0,
            body: 0,
            head_shear: 0,
            head: 0,
            ear_pivots: [0; 2],
            tail: 0,
            eyes: [-1.0, 1.0].map(|s| Eye { s, iris: 0, pupil: 0, lid: 0, blush: 0, spiral: 0 }),
            legs: std::array::from_fn(|side| Leg {
                sign: if side == L { -1.0 } else { 1.0 },
                rim: 0,
                core: 0,
                root: 0,
                foot: 0,
                foot_outline: 0,
                pos: PAW_REST[side],
                to: PAW_REST[side],
                from: DVec3::ZERO,
                tap_at: NEVER,
                landed: true,
                pending: None,
                held: false,
                mode: PawMode::Rest,
                glass: GlassPaw::default(),
                glass_amt: 0.0,
                glass_sprite: 0,
            }),
            mouse_body_color: hex("#fbfbf3"),
            wheel_color: hex("#f2b25c"),
            key_glow: eye_color,
            leg_color: fur,
            eye_color,
            shut_color: eye_color,
            adapter_keys: Vec::new(),
            adapter_buttons: Vec::new(),
            prev_keys: Vec::new(),
            prev_buttons: 0,
            button_down_since: 0.0,
            btn: [false; 3],
            down: HashMap::new(),
            hold: HashMap::new(),
            over_cat: false,
            active_ms: 16.0,
            last: now,
            last_key: NEVER,
            last_mouse: NEVER,
            last_click: NEVER,
            last_wheel: NEVER,
            wheel_at: NEVER,
            wheel_dir: 1.0,
            last_look_at: NEVER,
            jolt: NEVER,
            thump: 0.0,
            thump_side: 0.0,
            rate: 0.0,
            turn: 0.0,
            nod: 0.0,
            tilt: 0.0,
            lid: 0.0,
            blink_at: now + 2500.0,
            blink_until: 0.0,
            gaze: DVec2::ZERO,
            pointer: None,
            follow_everywhere: true,
            phase: 0.0,
            last_side: L,
            mouse_down: false,
            wig: DVec2::ZERO,
            mouse_lean: 0.0,
            sx: 0.0,
            fwd: 0.0,
            fwd_goal: 0.0,
            pupil: 1.0,
            ear_tw: 0.0,
            ear_at: 0.0,
            motion_px: None,
            motion_at: NEVER,
            motion_v: DVec2::ZERO,
            rng: Rng::new(seed),
            clock: ModelClock::framed(now),
            last_frame_at: NEVER,
            frame_timer_due: None,
            next_attempt: now,
            skipped_due: None,
            drew_late: false,
            woke_at: 0.0,
            bounce_at: NEVER,
            stretch_by: 0.0,
            act: None,
            act_until: 0.0,
            pounce_at: 0.0,
            pounced: false,
            low: 0.0,
            loaf: 0.0,
            tail_down: 0.0,
            tail_last: (0.0, 0.0, 0.0, DVec3::ZERO),
            tail_reach: 0.0,
            tail_tap: TailTap { to: DVec3::ZERO, from: DVec3::ZERO, pos: DVec3::ZERO, tap_at: NEVER, landed: true, pending: None, held: false, released_at: NEVER },
            adapter_tail: Vec::new(),
            shake: 0.0,
            pet_side: None,
            mood: None,
            mood_at: 0.0,
            mood_until: 0.0,
            cross_amt: 0.0,
            boop_amt: 0.0,
            dizzy_amt: 0.0,
            chin_amt: 0.0,
            cross_side: -1.0,
            dizzy_phase: 0.0,
            sneezed: false,
            next_heart_at: 0.0,
            secure: false,
            paused: false,
            reduced_motion: false,
            after_render: None,
            tongue: 0,
            mouth: 0,
            glass_at: 0.0,
            glass_until: 0.0,
            glass_dir: -1,
            glass_still: false,
        };
        c.build(fur, line, patch);
        c.world = world_matrices(&c.nodes);
        c
    }

    /// Gives `node` the JavaScript's name for it.
    fn name(&mut self, name: impl Into<String>, node: usize) -> usize {
        self.names.push((name.into(), node));
        node
    }

    /// Every named node: its name, world matrix and own visibility (the parity tests compare them with the JS).
    pub fn named_nodes(&self) -> Vec<(&str, DMat4, bool)> {
        self.names.iter().map(|(n, i)| (n.as_str(), self.world[*i], self.nodes[*i].visible)).collect()
    }

    /// Every `step`-th vertex of each named part's mesh, as the parity traces sample them.
    pub fn named_vertices(&self, step: usize) -> Vec<(&str, Vec<[f32; 3]>)> {
        self.names.iter().filter_map(|(n, i)| {
            let p = self.parts.iter().find(|p| p.node == *i)?;
            Some((n.as_str(), self.meshes[p.mesh].positions.iter().step_by(step).copied().collect()))
        }).collect()
    }

    /// The keys down or still glowing: code, cap height, glow.
    pub fn lit_keys(&self) -> Vec<(&'static str, f64, f64)> {
        self.keys.iter().filter(|k| k.down || k.glow > 0.0).map(|k| (k.code, k.y, k.glow)).collect()
    }

    /// The model's hold timer, a 200 ms interval from creation: fires every tick due by `now`, each at its own time.
    fn run_hold_timer(&mut self, now: f64) {
        while self.hold_tick_at <= now {
            let at = self.hold_tick_at;
            self.expire_holds(at);
            self.hold_tick_at += 200.0;
        }
    }

    fn node(&mut self, parent: Option<usize>, pos: DVec3) -> usize {
        let mut n = Node::new(parent);
        n.pos = pos;
        self.nodes.push(n);
        self.nodes.len() - 1
    }

    /// A mesh's vertices changed: upload it, and drop its key_at bounding sphere.
    fn moved(&mut self, mesh: usize) {
        self.dirty[mesh] = true;
        self.spheres[mesh] = None;
        self.moved_since_pick[mesh] = true;
    }

    fn mesh(&mut self, m: MeshData) -> usize {
        self.meshes.push(Arc::new(m));
        self.dirty.push(false);
        self.spheres.push(None);
        self.moved_since_pick.push(false);
        self.meshes.len() - 1
    }

    /// A mesh object: its own node under `parent`, drawn with `color`.
    fn part(&mut self, parent: Option<usize>, mesh: usize, color: DVec3, side: Side) -> usize {
        let node = self.node(parent, DVec3::ZERO);
        self.parts.push(Part { node, mesh, color, side, layer: 0, order: 0 });
        node
    }

    fn part_mut(&mut self, node: usize) -> &mut Part {
        self.parts.iter_mut().find(|p| p.node == node).unwrap()
    }

    fn build(&mut self, fur: DVec3, line: DVec3, patch: DVec3) {
        let ellipsoid = self.mesh(sphere(1.0, 40, 28, 0.0, TAU, 0.0, PI));
        self.build_keyboard();
        self.build_mouse();
        let cat_group = self.build_body(ellipsoid, fur, line, patch);
        let hg = self.build_head(ellipsoid, fur);
        self.build_face(hg, fur);
        self.build_whiskers(hg, line);
        self.build_tail(cat_group, fur);
        self.build_legs(ellipsoid, fur, line, patch);
    }

    fn rand(&mut self, lo: f64, hi: f64) -> f64 {
        self.rng.range(lo, hi)
    }

    fn camera(&self) -> DMat4 {
        let aspect = self.stage.x / self.stage.y;
        let fov = if aspect < 1.0 { CAMERA_FOV_TALL } else { CAMERA_FOV_WIDE };
        perspective(fov.to_radians(), aspect, 0.1, 100.0) * look_at(CAMERA_EYE, CAMERA_TARGET, DVec3::Y)
    }

    fn key_index(&self, code: &str) -> Option<usize> {
        self.keys.iter().position(|k| k.code == code)
    }

    // Input: the adapter (cat3dEngine.ts) and the model's handlers.

    /// animateFrame. False when frame pacing cut the frame short (the mouse still eased): call again at
    /// `next_frame_at`.
    pub fn animate(&mut self, now: f64) -> bool {
        self.catch_up(now);
        if std::mem::take(&mut self.drew_late) {
            // That attempt was a frame (the runtime woke after it): show it; the next is due a display frame on.
            return true;
        }
        self.skipped_due = None;
        let drew = self.attempt(now);
        if drew {
            self.skipped_due = Some(now + FRAME_TICK_MS);
        }
        drew
    }

    /// Runs the attempt the runtime skipped, if it was due before `now`. If it draws less than a display frame ago,
    /// it is the frame to show; an older one is superseded by the attempt at `now`.
    pub(super) fn catch_up(&mut self, now: f64) {
        if let Some(t) = self.skipped_due.filter(|t| *t < now) {
            self.skipped_due = None;
            if self.attempt(t) && now - t < FRAME_TICK_MS {
                self.skipped_due = Some(t + FRAME_TICK_MS);
                self.drew_late = true;
            }
        }
    }

    fn attempt(&mut self, now: f64) -> bool {
        self.apply_after_render();
        self.run_hold_timer(now);
        let raw_dt = ((now - self.last) / 1000.0).min(1.0);
        let dt = raw_dt.min(0.05);
        self.last = now;
        let damp = |speed: f64| 1.0 - (-dt * speed).exp();
        self.clock.frame(now);
        let asleep = self.clock.asleep(now);
        let glass_on = now < self.glass_until && !self.secure;
        let mut st = Step {
            now,
            raw_dt,
            dt,
            asleep,
            is_typing: now - self.last_key < 3000.0,
            paws_up: now - self.last_key < 900.0,
            mouse_in_use: now - self.last_mouse < 1600.0 && !asleep,
            mouse_focus: now - self.last_mouse < 2200.0 && self.last_mouse > self.last_key && !asleep,
            glass_on,
            // Pointer at rest: the cat sits upright, lets go of the mouse and only swipes.
            glass_upright: glass_on && self.glass_still,
            ..Step::default()
        };
        self.animate_mouse(&st);
        self.rate *= (-dt * 1.2).exp();
        // The mood eases in and out; cross also drives the excitement hooks.
        st.mood_now = self.mood.filter(|_| now < self.mood_until);
        let ease = |amount: f64, mood: Mood, speed: f64| amount + (if st.mood_now == Some(mood) { 1.0 } else { 0.0 } - amount) * damp(speed);
        self.cross_amt = ease(self.cross_amt, Mood::Cross, 6.0);
        self.boop_amt = ease(self.boop_amt, Mood::Boop, 14.0);
        self.dizzy_amt = ease(self.dizzy_amt, Mood::Dizzy, 8.0);
        self.chin_amt = ease(self.chin_amt, Mood::Chin, 8.0);
        st.excitement = self.cross_amt;
        self.thump *= (-dt * 13.0).exp();
        self.frame_timer_due = None;
        if self.paused {
            self.next_attempt = f64::INFINITY;
            return false;
        }
        let wait = self.frame_gap_ms(now) - (now - self.last_frame_at);
        if wait > 4.0 {
            // The model's setTimeout(waitMs - 2), then a display frame: about the end of the gap, where the
            // runtime, with no display frames to wait for, comes back.
            self.frame_timer_due = Some(now + wait - 2.0);
            self.next_attempt = now + wait;
            return false;
        }
        self.last_frame_at = now;
        self.next_attempt = now + FRAME_TICK_MS;
        self.animate_keyboard(&st);
        self.animate_body(&mut st);
        self.step_acts(&mut st);
        self.animate_head(&mut st);
        self.animate_paws(&mut st);
        // renderScene.
        self.world = world_matrices(&self.nodes);
        self.after_render = Some(AfterRender { tongue: st.licking && st.paw_near_mouth, now, yawn_open: st.yawn_open });
        // A chin scratch's hearts (drawn by P2.4) take their random numbers here.
        if !asleep && !self.secure && st.mood_now == Some(Mood::Chin) && self.chin_amt > 0.42 && now >= self.next_heart_at {
            self.next_heart_at = now + self.rand(440.0, 680.0);
            self.rand(0.0, 1.0);
            self.rand(0.62, 0.8);
            self.rand(-0.2, 0.0);
        }
        true
    }

    /// The tongue and the yawn's mouth, set after the last drawn frame's renderScene.
    fn apply_after_render(&mut self) {
        let Some(a) = self.after_render.take() else { return };
        self.nodes[self.tongue].visible = a.tongue;
        if a.tongue {
            let len = 0.075 + (-(a.now / 140.0).sin()).max(0.0) * 0.03;
            self.nodes[self.tongue].pos = DVec3::new(0.02, -0.32 - len, 0.64);
            self.nodes[self.tongue].scale = DVec3::new(0.05, len, 0.035);
        }
        self.nodes[self.mouth].visible = a.yawn_open > 0.04;
        if a.yawn_open > 0.04 {
            self.place_decal(self.mouth, 0.0, -0.29 - a.yawn_open * 0.05, 0.03 + a.yawn_open * 0.085, 0.01 + a.yawn_open * 0.14, 0.0, 0.012);
        }
    }

    /// A node's world matrix from the current poses (getWorldPosition between renders).
    fn world_now(&self, mut i: usize) -> DMat4 {
        let mut m = self.nodes[i].local();
        while let Some(p) = self.nodes[i].parent {
            m = self.nodes[p].local() * m;
            i = p;
        }
        m
    }

    /// When animateFrame wants to run next: the next display frame after drawing, the end of a pacing wait, or now
    /// when input cut the wait short.
    pub fn next_frame_at(&self) -> f64 {
        match self.skipped_due {
            // That attempt will be cut short: the next frame is drawn at the end of the gap.
            Some(t) if self.frame_gap_ms(t) - (t - self.last_frame_at) > 4.0 => self.last_frame_at + self.frame_gap_ms(t),
            Some(t) => t,
            None => self.next_attempt,
        }
    }

    pub fn meshes(&self) -> &[Arc<MeshData>] {
        &self.meshes
    }

    /// Meshes whose vertices changed since the last call (legs, eye decals).
    pub fn take_dirty(&mut self) -> Vec<usize> {
        let out: Vec<usize> = (0..self.dirty.len()).filter(|&i| self.dirty[i]).collect();
        self.dirty.iter_mut().for_each(|d| *d = false);
        out
    }

    pub fn draw_list(&self) -> DrawList {
        let cam = self.camera();
        let view = look_at(CAMERA_EYE, CAMERA_TARGET, DVec3::Y);
        let mut items: Vec<(f64, DrawItem)> = self.parts.iter().enumerate()
            .filter(|(_, p)| shown(&self.nodes, p.node))
            .map(|(_, p)| {
                let w = self.world[p.node];
                let depth = -(view * w.w_axis).z;
                (depth, DrawItem { mesh: p.mesh, world: w.as_mat4(), color: f3(p.color), side: p.side, layer: p.layer, order: p.order })
            })
            .collect();
        // three's opaque list: renderOrder, then nearest first.
        items.sort_by(|a, b| a.1.order.cmp(&b.1.order).then(a.0.total_cmp(&b.0)));
        let kb = self.world[self.keyboard].as_mat4();
        let caps = self.cap_meshes.iter().enumerate().map(|(g, &mesh)| CapGroup {
            mesh,
            world: kb,
            instances: self.keys.iter().filter(|k| k.group == g).map(|k| CapInstance { offset: f3(DVec3::new(k.x, k.y, k.z)), color: f3(k.tint) }).collect(),
        }).collect();
        DrawList { view_proj: cam.as_mat4(), rim: f3(hex("#f1eee2")), outline_px: 1.0, items: items.into_iter().map(|(_, i)| i).collect(), caps }
    }

    /// keyAt: the code of the key under a model NDC point (y down), when nothing shown is in front of it.
    pub fn key_at(&mut self, x: f64, y: f64) -> Option<&'static str> {
        self.pick_scene().key_at(x, y)
    }

    /// This frame's picking data, detached from the model (meshes shared, not copied, until they next move).
    pub fn pick_scene(&mut self) -> PickScene {
        for (m, s) in self.spheres.iter_mut().enumerate() {
            if s.is_none() && !std::mem::take(&mut self.moved_since_pick[m]) {
                *s = Some(bounds(&self.meshes[m]));
            }
        }
        let board_node = self.parts.iter().find(|p| self.nodes[p.node].parent == Some(self.keyboard)).map(|p| p.node);
        let kb = self.world[self.keyboard];
        PickScene {
            view_proj: self.camera(),
            eye: CAMERA_EYE,
            meshes: self.meshes.clone(),
            spheres: self.spheres.clone(),
            parts: self.parts.iter().filter(|p| shown(&self.nodes, p.node))
                .map(|p| PickPart { mesh: p.mesh, world: self.world[p.node], side: p.side, board: Some(p.node) == board_node })
                .collect(),
            keys: self.keys.iter().map(|k| PickKey {
                code: k.code,
                mesh: self.cap_meshes[k.group],
                world: kb * DMat4::from_translation(DVec3::new(k.x, k.y, k.z)),
                x: k.x,
                z: k.z,
                w: k.w,
            }).collect(),
            unit: UNIT,
        }
    }

    /// The head centre in model NDC (y down), for tests.
    #[cfg(test)]
    pub fn head_ndc(&self) -> DVec2 {
        let p = self.camera().project_point3(self.world[self.head].w_axis.truncate());
        DVec2::new(p.x, -p.y)
    }

    #[cfg(test)]
    fn key(&self, code: &str) -> (f64, f64) {
        let k = &self.keys[self.key_index(code).unwrap()];
        (k.y, k.glow)
    }

    #[cfg(test)]
    fn turn(&self) -> f64 {
        self.turn
    }

    #[cfg(test)]
    fn paw_pos(&self, side: usize) -> DVec3 {
        self.legs[side].pos
    }
}

#[cfg(test)]
mod tests;
