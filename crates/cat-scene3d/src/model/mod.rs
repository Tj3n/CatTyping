//! The port of src/cat3d/catModel3d.js: the default (tuxedo) cat at its keyboard. Names follow the JavaScript so the
//! two can be read side by side; tests/parity_model.rs holds them to the JS frame for frame. animateFrame's steps run
//! in its order: typing, the pointer and the mouse, sleep and the loaf, acts (stretch, lick, yawn, tail, pounce,
//! looks, tilt, ear, stare), moods (cross, boop, dizzy, chin), petting, glass paws and keys the tail presses, the
//! idle scenes, the trackpad and the collar plane. Left out: DOM overlays (zzz, vein, stars, hearts, key chips: P2.4),
//! textures (the coats' paint, the glass paw's sprite, the spiral, the cap letters, the collar's paint and name tag:
//! P2.3's texture wiring). Coats and colour tweaks are in looks.rs and coats.rs.
use crate::draw_list::{CapGroup, CapInstance, DrawItem, DrawList};
use crate::geom::*;
use crate::math::*;
use crate::pick::{bounds, PickKey, PickPart, PickScene, Side};
use cat_core::behaviour::sleep::ModelClock;
use cat_core::behaviour::glass_paws::{self, GlassPaw, GLASS_HOLD_MS, GLASS_SETTLE_MS};
use cat_core::behaviour::{Act, ModelCall, Mood, Opt};
use cat_core::input::{Button, CoreEvent};
use cat_core::keys::code_for_vk;
use cat_core::pacing::{active_ms_for_cap, frame_gap_ms};
use cat_core::time::Rng;
use glam::{DMat4, DVec2, DVec3};
use std::collections::HashMap;
use std::sync::Arc;
use std::f64::consts::{PI, TAU};

mod body;
mod butterfly;
mod build;
mod coats;
mod face;
mod frame;
mod head;
mod input;
mod keyboard;
mod legs;
mod looks;
mod mouse;
mod pad;
mod scenes;

pub use pad::{PadClick, PadFrame, PadPoint};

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
    /// The JS material this part's colour stands for, when a coat recolours it.
    mat: looks::Mat,
    /// The JS material draws a texture: what the flat renderer draws instead (its ground colour).
    map: Option<DVec3>,
    /// The JS material multiplies by the mesh's vertex colours.
    vcol: bool,
    opacity: f64,
}

struct Key {
    code: &'static str,
    group: usize,
    /// The key's x on the board (the JS `ox`): `x` is the board's x (it moves with leftMouse) plus this.
    ox: f64,
    x: f64,
    y: f64,
    z: f64,
    w: f64,
    base: DVec3,
    tint: DVec3,
    down: bool,
    glow: f64,
    /// The key's letter plane (capLetters): a node until its texture is drawn.
    label: usize,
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
    /// A scene's paw: pushing the keyboard.
    Push,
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
    keyboard_base: usize,
    /// KB_HALF and KB_BACK_Z: the base's half width and the world z of its back edge.
    kb_half: f64,
    kb_back_z: f64,
    /// The showKeyboard option (an idle scene can still take the keyboard away).
    show_keyboard: bool,
    /// setLeftMouse: 1 with the toy mouse on the right of the desk, -1 on the left.
    mouse_sign: f64,
    /// mousePawSide: the paw that works the mouse.
    mouse_paw: usize,
    mouse_rest: DVec3,
    mouse_group: usize,
    mouse_body: usize,
    mouse_wheel: usize,
    covers: [usize; 2],
    pad: pad::Pad,
    /// The running idle scene, what it asks of this frame, when the last one ended, a keyboard left off the frame.
    scene: Option<scenes::Scene>,
    scene_out: scenes::SceneOut,
    scene_end_at: f64,
    kb_away: bool,
    kb_scene: scenes::KbScene,
    kb_paw: scenes::ScenePaw,
    /// A scene read the head's world position this frame (getWorldPosition / updateWorldMatrix in the JS), so
    /// headGroup.matrixWorld is this frame's for the rest of it, not the last render's.
    head_fresh: bool,
    bf_paw: scenes::ScenePaw,
    bf_mesh: butterfly::BfMesh,
    /// A pad source is set: the trackpad is shown in the mouse's place.
    pad_on: bool,
    pad_frame: Option<PadFrame>,
    body_shear: usize,
    body: usize,
    head_shear: usize,
    head: usize,
    /// collarMesh: the plane at the strap's front the caller paints the bell and name tag into (a node only until
    /// P2.3 gives it its texture).
    collar: usize,
    ear_pivots: [usize; 2],
    tail: usize,
    eyes: [Eye; 2],
    legs: [Leg; 2],
    // Colours.
    mouse_body_color: DVec3,
    wheel_color: DVec3,
    key_glow: DVec3,
    looks: looks::Looks,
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
    /// The autoActs option: the model picks idle acts itself (the app's adapter turns it off and plays them).
    auto_acts: bool,
    /// state.nextAct: when the automatic act pool may start the next act.
    next_act: f64,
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
const COLLAR_UNIT: f64 = 0.0102;
/// heightT of the strap on the body.
const COLLAR_BAND_T: f64 = 0.72;
const CAT_Z: f64 = 0.08;
const PAW_REST: [DVec3; 2] = [DVec3::new(-0.23 * LEG_GAP, 0.11, 0.76), DVec3::new(0.23 * LEG_GAP, 0.11, 0.76)];
const PAW_RAISED: [DVec3; 2] = [DVec3::new(-0.46 * LEG_GAP, BODY_H * 1.1, 0.9), DVec3::new(0.46 * LEG_GAP, BODY_H * 1.1, 0.9)];
const MOUSE_REST_RIGHT: DVec3 = DVec3::new(-1.795 + KEYBOARD_X, 0.0, 1.08);
const GLASS_X: f64 = 0.52;
const GLASS_Y_HIGH: f64 = 2.6;
const GLASS_Y_LOW: f64 = 1.6;
const GLASS_Z: f64 = 1.7;
const GLASS_LIFT_Z: f64 = 0.14;
const GLASS_PAW_SIZE: f64 = 0.6;
const GLASS_PAW_LOW_SCALE: f64 = 0.85;
const GLASS_PAW_RAISE: f64 = 0.14;
const GLASS_SHOULDER_DROP: f64 = 0.4;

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

    /// Every named node: its name, world matrix and own visibility (the parity tests compare them with the JS).
    pub fn named_nodes(&self) -> Vec<(&str, DMat4, bool)> {
        self.names.iter().map(|(n, i)| (n.as_str(), self.world[*i], self.nodes[*i].visible)).collect()
    }

    /// Each named part's material: colour as 0xRRGGBB (three's getHex), textured, vertex-coloured, opacity.
    pub fn named_colors(&self) -> Vec<(&str, u32, bool, bool, f64)> {
        self.names.iter().filter_map(|(n, i)| {
            let p = self.parts.iter().find(|p| p.node == *i)?;
            Some((n.as_str(), coats::color_hex(p.color.to_array()), p.map.is_some(), p.vcol, p.opacity))
        }).collect()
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

    /// A mesh's vertices changed: upload it, and drop its key_at bounding sphere.
    fn moved(&mut self, mesh: usize) {
        self.dirty[mesh] = true;
        self.spheres[mesh] = None;
        self.moved_since_pick[mesh] = true;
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
                // shortcut: textures and vertex colours draw as one flat colour (the texture's ground, the first
                // vertex's colour) until the renderer takes them (P2.3 texture wiring).
                let color = match (p.map, self.meshes[p.mesh].colors.first()) {
                    (Some(c), _) => c,
                    (None, Some(v)) if p.vcol => p.color * DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64),
                    _ => p.color,
                };
                (depth, DrawItem { mesh: p.mesh, world: w.as_mat4(), color: f3(color), side: p.side, layer: p.layer, order: p.order, texture: None, vertex_colors: false, opacity: 1.0, blend: Default::default(), depth_test: true, depth_write: true })
            })
            .collect();
        // three's opaque list: renderOrder, then nearest first.
        items.sort_by(|a, b| a.1.order.cmp(&b.1.order).then(a.0.total_cmp(&b.0)));
        let kb = self.world[self.keyboard].as_mat4();
        // The caps are instanced meshes under the keyboard group: hidden with it.
        let board_shown = shown(&self.nodes, self.keyboard);
        let caps = self.cap_meshes.iter().enumerate().filter(|_| board_shown).map(|(g, &mesh)| CapGroup {
            mesh,
            world: kb,
            instances: self.keys.iter().filter(|k| k.group == g).map(|k| CapInstance { offset: f3(DVec3::new(k.x, k.y, k.z)), color: f3(k.tint) }).collect(),
        }).collect();
        DrawList { view_proj: cam.as_mat4(), rim: f3(self.looks.rim), outline_px: self.looks.outline_scale as f32, items: items.into_iter().map(|(_, i)| i).collect(), caps }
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
            keys: self.keys.iter().filter(|_| shown(&self.nodes, self.keyboard)).map(|k| PickKey {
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
