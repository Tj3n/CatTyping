//! The spike's port of src/cat3d/catModel3d.js: the default (tuxedo) cat at its keyboard, awake, following the
//! pointer. Names follow the JavaScript so the two can be read side by side. Left out (constants or branches never
//! taken): idle scenes, acts, moods, sleep and loaf, petting, glass paws, the trackpad, key chips, collar and name
//! tag, tongue and mouth, tail key presses, privacy mode, key labels, other coats.
use super::geom::*;
use super::math::*;
use super::pick::{bounds, hit_mesh, may_hit, ray_from_ndc, Side};
use glam::{DMat4, DVec2, DVec3, Mat4};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};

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

// The macOS key rows of KEY_ROWS: code and width in key units.
const KEY_ROWS: [&[(&str, f64)]; 5] = [
    &[("Backquote", 1.0), ("Digit1", 1.0), ("Digit2", 1.0), ("Digit3", 1.0), ("Digit4", 1.0), ("Digit5", 1.0), ("Digit6", 1.0), ("Digit7", 1.0), ("Digit8", 1.0), ("Digit9", 1.0), ("Digit0", 1.0), ("Minus", 1.0), ("Equal", 1.0), ("Backspace", 2.0)],
    &[("Tab", 1.5), ("KeyQ", 1.0), ("KeyW", 1.0), ("KeyE", 1.0), ("KeyR", 1.0), ("KeyT", 1.0), ("KeyY", 1.0), ("KeyU", 1.0), ("KeyI", 1.0), ("KeyO", 1.0), ("KeyP", 1.0), ("BracketLeft", 1.0), ("BracketRight", 1.0), ("Backslash", 1.5)],
    &[("CapsLock", 1.75), ("KeyA", 1.0), ("KeyS", 1.0), ("KeyD", 1.0), ("KeyF", 1.0), ("KeyG", 1.0), ("KeyH", 1.0), ("KeyJ", 1.0), ("KeyK", 1.0), ("KeyL", 1.0), ("Semicolon", 1.0), ("Quote", 1.0), ("Enter", 2.25)],
    &[("ShiftLeft", 2.25), ("KeyZ", 1.0), ("KeyX", 1.0), ("KeyC", 1.0), ("KeyV", 1.0), ("KeyB", 1.0), ("KeyN", 1.0), ("KeyM", 1.0), ("Comma", 1.0), ("Period", 1.0), ("Slash", 1.0), ("ShiftRight", 2.75)],
    &[("ControlLeft", 1.25), ("AltLeft", 1.25), ("MetaLeft", 1.25), ("Space", 7.5), ("MetaRight", 1.25), ("AltRight", 1.25), ("ControlRight", 1.25)],
];

/// cat3dMap.ts RIGHT_PAW_CODES: keys the screen-right paw types.
const RIGHT_PAW_CODES: [&str; 33] = ["Escape", "F1", "F2", "F3", "F4", "F5", "Backquote", "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Tab", "KeyQ", "KeyW", "KeyE", "KeyR", "KeyT", "CapsLock", "KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "ShiftLeft", "KeyZ", "KeyX", "KeyC", "KeyV", "KeyB", "ControlLeft", "AltLeft", "MetaLeft"];

/// cat3dMap.ts CODE_TO_VK.
const CODE_TO_VK: [(&str, u32); 104] = [
    ("Escape", 0x1b), ("Backquote", 0xc0), ("Digit1", 0x31), ("Digit2", 0x32), ("Digit3", 0x33), ("Digit4", 0x34), ("Digit5", 0x35),
    ("Digit6", 0x36), ("Digit7", 0x37), ("Digit8", 0x38), ("Digit9", 0x39), ("Digit0", 0x30), ("Minus", 0xbd), ("Equal", 0xbb),
    ("Backspace", 0x08), ("Tab", 0x09), ("KeyQ", 0x51), ("KeyW", 0x57), ("KeyE", 0x45), ("KeyR", 0x52), ("KeyT", 0x54), ("KeyY", 0x59),
    ("KeyU", 0x55), ("KeyI", 0x49), ("KeyO", 0x4f), ("KeyP", 0x50), ("BracketLeft", 0xdb), ("BracketRight", 0xdd), ("Backslash", 0xdc),
    ("CapsLock", 0x14), ("KeyA", 0x41), ("KeyS", 0x53), ("KeyD", 0x44), ("KeyF", 0x46), ("KeyG", 0x47), ("KeyH", 0x48), ("KeyJ", 0x4a),
    ("KeyK", 0x4b), ("KeyL", 0x4c), ("Semicolon", 0xba), ("Quote", 0xde), ("Enter", 0x0d), ("ShiftLeft", 0xa0), ("KeyZ", 0x5a),
    ("KeyX", 0x58), ("KeyC", 0x43), ("KeyV", 0x56), ("KeyB", 0x42), ("KeyN", 0x4e), ("KeyM", 0x4d), ("Comma", 0xbc), ("Period", 0xbe),
    ("Slash", 0xbf), ("ShiftRight", 0xa1), ("ControlLeft", 0xa2), ("MetaLeft", 0x5b), ("AltLeft", 0xa4), ("Space", 0x20),
    ("AltRight", 0xa5), ("MetaRight", 0x5c), ("ContextMenu", 0x5d), ("ControlRight", 0xa3), ("ArrowLeft", 0x25),
    ("ArrowDown", 0x28), ("ArrowUp", 0x26), ("ArrowRight", 0x27), ("F1", 0x70), ("F2", 0x71), ("F3", 0x72), ("F4", 0x73), ("F5", 0x74),
    ("F6", 0x75), ("F7", 0x76), ("F8", 0x77), ("F9", 0x78), ("F10", 0x79), ("F11", 0x7a), ("F12", 0x7b), ("PrintScreen", 0x2c),
    ("ScrollLock", 0x91), ("Pause", 0x13), ("Insert", 0x2d), ("Home", 0x24), ("PageUp", 0x21), ("Delete", 0x2e), ("End", 0x23),
    ("PageDown", 0x22), ("NumLock", 0x90), ("NumpadDivide", 0x6f), ("NumpadMultiply", 0x6a), ("NumpadSubtract", 0x6d),
    ("Numpad7", 0x67), ("Numpad8", 0x68), ("Numpad9", 0x69), ("NumpadAdd", 0x6b), ("Numpad4", 0x64), ("Numpad5", 0x65),
    ("Numpad6", 0x66), ("Numpad1", 0x61), ("Numpad2", 0x62), ("Numpad3", 0x63), ("Numpad0", 0x60), ("NumpadDecimal", 0x6e),
    ("NumpadEnter", 0x10d),
];

/// vkToCode: the KeyboardEvent code of a Windows virtual key, as the hook reports them; unknown keys get `Vk<hex>`.
pub fn code_for_vk(vk: u32) -> String {
    let generic = match vk {
        0x10 => Some("ShiftLeft"),
        0x11 => Some("ControlLeft"),
        0x12 => Some("AltLeft"),
        _ => None,
    };
    generic
        .or_else(|| CODE_TO_VK.iter().find(|(_, v)| *v == vk).map(|(c, _)| *c))
        .map(str::to_string)
        .unwrap_or_else(|| format!("Vk{vk:x}"))
}

pub fn vk_for_code(code: &str) -> Option<u32> {
    CODE_TO_VK.iter().find(|(c, _)| *c == code).map(|(_, v)| *v)
}

pub fn hex(c: &str) -> DVec3 {
    let n = u32::from_str_radix(c.trim_start_matches('#'), 16).unwrap_or(0);
    DVec3::new(((n >> 16) & 255) as f64, ((n >> 8) & 255) as f64, (n & 255) as f64) / 255.0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    Middle,
}

/// What the render thread receives: the hook's and the cursor poll's events plus window changes.
#[derive(Clone, Debug)]
pub enum Input {
    KeyDown(u32),
    KeyUp(u32),
    MouseDown(Button),
    MouseUp(Button),
    MouseMove { x: f64, y: f64 },
    Wheel(i16),
    Cursor { rel_x: f64, rel_y: f64, over_cat: bool },
    Resize { width_px: u32, height_px: u32, scale: f32 },
    Enabled(bool),
    FpsCap(u32),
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

#[derive(Clone, Copy, Debug)]
pub struct DrawItem {
    pub mesh: usize,
    pub world: Mat4,
    pub color: [f32; 3],
    pub side: Side,
    /// polygonOffset layer: depth bias factor and units -4 per layer.
    pub layer: u8,
    pub order: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct CapInstance {
    pub offset: [f32; 3],
    pub color: [f32; 3],
}

/// All caps of one key width: one instanced draw (K52).
#[derive(Clone, Debug)]
pub struct CapGroup {
    pub mesh: usize,
    pub world: Mat4,
    pub instances: Vec<CapInstance>,
}

#[derive(Clone, Debug)]
pub struct DrawList {
    pub view_proj: Mat4,
    pub rim: [f32; 3],
    /// Outline radius in CSS pixels (outlineScale); the renderer multiplies it by the pixel ratio.
    pub outline_px: f32,
    pub items: Vec<DrawItem>,
    pub caps: Vec<CapGroup>,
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
}

struct Eye {
    s: f64,
    iris: usize,
    pupil: usize,
    lid: usize,
}

struct Hold {
    at: f64,
    command: bool,
}

pub struct Cat {
    nodes: Vec<Node>,
    meshes: Vec<MeshData>,
    dirty: Vec<bool>,
    /// Bounding spheres for key_at, dropped when a mesh's vertices change.
    spheres: Vec<Option<(DVec3, f64)>>,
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
    rng: u64,
}

const L: usize = 0;
const R: usize = 1;
const PAW_REST: [DVec3; 2] = [DVec3::new(-0.23 * LEG_GAP, 0.11, 0.76), DVec3::new(0.23 * LEG_GAP, 0.11, 0.76)];
const PAW_RAISED: [DVec3; 2] = [DVec3::new(-0.46 * LEG_GAP, BODY_H * 1.1, 0.9), DVec3::new(0.46 * LEG_GAP, BODY_H * 1.1, 0.9)];
const MOUSE_REST: DVec3 = DVec3::new(-1.795 + KEYBOARD_X, 0.0, 1.08);
// mousePawSide with the toy mouse on the right hand side setting (setLeftMouse(false)).
const MOUSE_PAW: usize = L;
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

impl Cat {
    /// The tuxedo cat after applyCoat + applyShape, for a stage of `width` x `height` CSS pixels.
    pub fn new(width: f64, height: f64, now: f64) -> Cat {
        let fur = hex("#151515");
        let line = hex("#8b8f86");
        let patch = hex("#f8f6ef");
        let eye_color = hex("#e2b93b");
        let mut c = Cat {
            nodes: Vec::new(),
            meshes: Vec::new(),
            dirty: Vec::new(),
            spheres: Vec::new(),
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
            eyes: [Eye { s: -1.0, iris: 0, pupil: 0, lid: 0 }, Eye { s: 1.0, iris: 0, pupil: 0, lid: 0 }],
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
            rng: (now as u64) ^ 0x9e37_79b9_7f4a_7c15,
        };
        c.build(fur, line, patch);
        c.world = world_matrices(&c.nodes);
        c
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
    }

    fn mesh(&mut self, m: MeshData) -> usize {
        self.meshes.push(m);
        self.dirty.push(false);
        self.spheres.push(None);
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
        // Keyboard: base and one instanced cap mesh per key width.
        self.keyboard = self.node(None, DVec3::ZERO);
        let base_mesh = self.mesh(rounded_slab(UNIT * 15.0 + 0.2, UNIT * 5.0 + 0.2, 0.11, 0.1));
        let base = self.part(Some(self.keyboard), base_mesh, hex("#22231f"), Side::Front);
        self.nodes[base].pos = DVec3::new(KEYBOARD_X, 0.0, Z0 + UNIT * 2.5);
        let mut widths: Vec<f64> = Vec::new();
        for (r, row) in KEY_ROWS.iter().enumerate() {
            let mut cursor = 0.0;
            for &(code, w) in row.iter() {
                let group = match widths.iter().position(|x| *x == w) {
                    Some(g) => g,
                    None => {
                        widths.push(w);
                        let m = rounded_slab(w * UNIT - 0.03, UNIT - 0.03, 0.035, 0.09)
                            .transformed(DMat4::from_translation(DVec3::new(0.0, -0.045, 0.0)));
                        let id = self.mesh(m);
                        self.cap_meshes.push(id);
                        widths.len() - 1
                    }
                };
                let accent = code == "Enter" || code == "Backquote";
                let modifier = (w > 1.0 && code != "Space") || code.starts_with("Alt") || code.starts_with("Meta") || code.starts_with("Control");
                let base = hex(if accent { "#f2b25c" } else if modifier { "#e3dfce" } else { "#fbfbf3" });
                self.keys.push(Key {
                    code,
                    group,
                    x: KEYBOARD_X + (7.5 - (cursor + w / 2.0)) * UNIT,
                    y: 0.145,
                    z: Z0 + (4.0 - r as f64 + 0.5) * UNIT,
                    w: w * UNIT,
                    base,
                    tint: base,
                    down: false,
                    glow: 0.0,
                });
                cursor += w;
            }
        }
        // The desk mouse.
        self.mouse_group = self.node(None, MOUSE_REST);
        let mouse_mesh = self.mesh(sphere(0.3, 24, 16, 0.0, TAU, 0.0, PI));
        let mg = Some(self.mouse_group);
        self.mouse_body = self.part(mg, mouse_mesh, self.mouse_body_color, Side::Front);
        self.nodes[self.mouse_body].scale = DVec3::new(0.7, 0.42, 1.2);
        self.nodes[self.mouse_body].pos.y = 0.1;
        let outline = self.part(mg, mouse_mesh, hex("#1c1d1a"), Side::Back);
        self.nodes[outline].scale = DVec3::new(0.77, 0.47, 1.27);
        self.nodes[outline].pos.y = 0.1;
        let seam_mesh = self.mesh(boxg(0.018, 0.02, 0.16));
        let seam = self.part(mg, seam_mesh, hex("#1c1d1a"), Side::Front);
        self.nodes[seam].pos = DVec3::new(0.0, 0.215, 0.24);
        let wheel_mesh = self.mesh(boxg(0.04, 0.03, 0.09));
        self.mouse_wheel = self.part(mg, wheel_mesh, self.wheel_color, Side::Front);
        self.nodes[self.mouse_wheel].pos = DVec3::new(0.0, 0.222, 0.16);
        for (i, left) in [true, false].into_iter().enumerate() {
            let m = self.mesh(sphere(0.303, 16, 8, if left { PI / 2.0 } else { 0.0 }, PI / 2.0, 0.0, 1.5));
            let cover = self.part(mg, m, self.wheel_color, Side::Front);
            self.nodes[cover].scale = DVec3::new(0.7, 0.42, 1.2);
            self.nodes[cover].pos.y = 0.1;
            self.nodes[cover].visible = false;
            self.covers[i] = cover;
        }
        // The cat: body shear > body, head shear > head.
        let cat_group = self.node(None, DVec3::new(0.0, 0.0, 0.08));
        self.body_shear = self.node(Some(cat_group), DVec3::ZERO);
        self.nodes[self.body_shear].matrix = Some(DMat4::IDENTITY);
        self.body = self.node(Some(self.body_shear), DVec3::ZERO);
        let shape = BodyShape::new(NECK_W, SHOULDER_W);
        let body_mesh = self.mesh(parametric(|a, h| shape.surface(a, h), 56, 44));
        self.part(Some(self.body), body_mesh, fur, Side::Double);
        for sign in [-1.0, 1.0] {
            let foot = self.node(Some(cat_group), DVec3::new(sign * 0.6 * BODY_W, 0.1, 0.25));
            self.nodes[foot].scale = DVec3::splat(FOOT_SIZE);
            let o = self.part(Some(foot), ellipsoid, line, Side::Back);
            self.nodes[o].pos = DVec3::new(0.0, -0.012, 0.022);
            self.nodes[o].scale = DVec3::new(0.216, 0.118, 0.325);
            let f = self.part(Some(foot), ellipsoid, patch, Side::Front);
            self.nodes[f].scale = DVec3::new(0.2, 0.11, 0.31);
            self.part_mut(f).order = 1;
        }
        self.head_shear = self.node(Some(self.body_shear), DVec3::ZERO);
        self.nodes[self.head_shear].matrix = Some(DMat4::IDENTITY);
        self.head = self.node(Some(self.head_shear), DVec3::new(0.0, 2.3, 0.1));
        self.nodes[self.head].scale = DVec3::new(HEAD_SIZE * HEAD_W, HEAD_SIZE * HEAD_H, HEAD_SIZE);
        let hg = Some(self.head);
        let skull = self.part(hg, ellipsoid, fur, Side::Front);
        self.nodes[skull].scale = DVec3::from_array(HEAD_RADII);
        // Ears.
        let ear = Profile::new(&[[0.0, 0.3], [0.12, 0.285], [0.32, 0.22], [0.48, 0.13], [0.56, 0.062], [0.588, 0.0]]);
        let pts: Vec<DVec2> = (0..29).map(|s| {
            let y = s as f64 / 28.0 * 0.588;
            DVec2::new(ear.at(y).max(0.0), y)
        }).collect();
        let outer = self.mesh(lathe(&pts, 32));
        let inner = self.mesh(parametric(|across, t| {
            let y = lerp(0.1, 0.47, t);
            let r = ear.at(y);
            let sweep = (across - 0.5) * 2.0 * 0.72 * (1.0 - t.powi(5)).max(0.0).sqrt() * (0.72 + (t * 6.0).min(1.0) * 0.28);
            DVec3::new(r * sweep.sin(), y, r * sweep.cos() * 0.5 + 0.007)
        }, 20, 28));
        for (i, sign) in [-1.0, 1.0].into_iter().enumerate() {
            let pivot = self.node(hg, DVec3::new(sign * 0.46 * EAR_SPREAD, 0.3, -0.04));
            self.nodes[pivot].rot.z = -sign * 0.24;
            self.nodes[pivot].scale = DVec3::splat(EAR_SIZE);
            let o = self.part(Some(pivot), outer, fur, Side::Double);
            self.nodes[o].scale.z = 0.5;
            let n = self.part(Some(pivot), inner, hex("#e6aca0"), Side::Double);
            self.part_mut(n).order = 3;
            self.ear_pivots[i] = pivot;
        }
        // Face decals, layered as offsetMaterial(layer) + renderOrder.
        for i in 0..2 {
            let iris = self.disc(hg, self.eye_color, Side::Double, 1, 3);
            let pupil = self.disc(hg, hex("#0b0b0b"), Side::Double, 2, 4);
            let lid = self.disc(hg, fur, Side::Front, 3, 5);
            self.eyes[i].iris = iris;
            self.eyes[i].pupil = pupil;
            self.eyes[i].lid = lid;
        }
        let mark_y = clamp(EYE_Y + 0.3, 0.34, 0.5);
        for x in [-0.2, 0.0, 0.2] {
            let stripe = self.disc(hg, fur, Side::Double, 1, 2);
            self.place_decal(stripe, x * 0.8, mark_y - f64::abs(x) * 0.25, 0.04, 0.09, 0.0, 0.006);
        }
        // Whiskers: two tubes each, inner and outer colour.
        for s in [-1.0, 1.0] {
            let pts = QuadBezier3(DVec3::ZERO, DVec3::new(s * 0.24, 0.005, 0.0), DVec3::new(s * 0.44, -0.075, 0.0)).points(14);
            let a = self.mesh(tube_static(&CatmullRom { points: pts[..7].to_vec(), kind: CrKind::Centripetal, tension: 0.5 }, 8, 0.008, 5));
            let b = self.mesh(tube_static(&CatmullRom { points: pts[6..].to_vec(), kind: CrKind::Centripetal, tension: 0.5 }, 10, 0.008, 5));
            for i in 0..3 {
                let x = s * 0.4;
                let y = EYE_Y * 0.35 - 0.2 + WHISK_Y - i as f64 * 0.085;
                let z = HEAD_RADII[2] * (1.0 - (x / HEAD_RADII[0]).powi(2) - (y / HEAD_RADII[1]).powi(2)).max(0.03).sqrt();
                let pivot = self.node(hg, DVec3::new(x, y, z + 0.008));
                self.nodes[pivot].rot = DVec3::new(0.0, -s * 0.52, s * (0.2 - i as f64 * 0.2));
                self.nodes[pivot].scale = DVec3::splat(0.78);
                self.part(Some(pivot), a, hex("#f4f4ee"), Side::Front);
                self.part(Some(pivot), b, line, Side::Front);
            }
        }
        // Tail: posed once (asleep or a tail key press would move it), swayed by rotation.
        let tail_mesh = self.mesh(tube_mesh());
        let curve = CatmullRom {
            points: vec![DVec3::new(0.3, 0.36, -0.75), DVec3::new(0.82, 0.2, -0.64), DVec3::new(1.16, 0.3, -0.5), DVec3::new(1.3, 0.58, -0.42), DVec3::new(1.46, 0.8, -0.37), DVec3::new(1.66, 0.87, -0.35)],
            kind: CrKind::CatmullRom,
            tension: 0.5,
        };
        update_tube(&mut self.meshes[tail_mesh].positions, &curve, &|t| TAIL_THICK * 0.16 * (1.0 + (1.0 - smoothstep(0.0, 0.16, t)).powi(2) * 0.7), DVec3::Z);
        self.tail = self.part(Some(cat_group), tail_mesh, fur, Side::Front);
        self.part_mut(self.tail).order = 1;
        // Front legs: in the scene root, posed every frame.
        for side in [L, R] {
            let rim_mesh = self.mesh(tube_mesh());
            let core_mesh = self.mesh(tube_mesh());
            let rim = self.part(None, rim_mesh, line, Side::Back);
            self.part_mut(rim).order = 1;
            let core = self.part(None, core_mesh, self.leg_color, Side::Front);
            self.part_mut(core).order = 2;
            let root = self.part(None, ellipsoid, fur, Side::Front);
            let foot = self.node(None, DVec3::ZERO);
            self.nodes[foot].scale = DVec3::splat(FOOT_SIZE);
            let fo = self.part(Some(foot), ellipsoid, line, Side::Back);
            self.nodes[fo].pos = DVec3::new(0.0, -0.012, 0.022);
            self.nodes[fo].scale = DVec3::new(0.216, 0.118, 0.325);
            self.part_mut(fo).order = 2;
            let ff = self.part(Some(foot), ellipsoid, patch, Side::Front);
            self.nodes[ff].scale = DVec3::new(0.2, 0.11, 0.31);
            self.part_mut(ff).order = 3;
            let leg = &mut self.legs[side];
            leg.rim = rim;
            leg.core = core;
            leg.root = root;
            leg.foot = foot;
            leg.foot_outline = fo;
        }
        for side in [L, R] {
            self.pose_leg(side, shoulder_anchor(side));
        }
    }

    /// makeFaceDisc: a disc of DISC_RINGS x DISC_SEGMENTS under the head, placed by place_decal.
    fn disc(&mut self, parent: Option<usize>, color: DVec3, side: Side, layer: u8, order: i32) -> usize {
        let mut idx = Vec::new();
        let seg = DISC_SEGMENTS as u32;
        for i in 0..seg {
            idx.extend([0, 1 + i, 1 + (i + 1) % seg]);
        }
        for j in 0..DISC_RINGS as u32 - 1 {
            for k in 0..seg {
                let cur = 1 + j * seg + k;
                let next = 1 + j * seg + (k + 1) % seg;
                idx.extend([cur, cur + seg, next, next, cur + seg, next + seg]);
            }
        }
        let m = self.mesh(MeshData { positions: vec![[0.0; 3]; 1 + DISC_RINGS * DISC_SEGMENTS], indices: idx });
        let node = self.node(parent, DVec3::ZERO);
        self.parts.push(Part { node, mesh: m, color, side, layer, order });
        node
    }

    /// placeDecal: an ellipse laid on the head ellipsoid, lifted `lift` along its normal.
    #[allow(clippy::too_many_arguments)]
    fn place_decal(&mut self, node: usize, cx: f64, cy: f64, rx: f64, ry: f64, rotation: f64, lift: f64) {
        let mesh = self.part_mut(node).mesh;
        let [a, b, c] = HEAD_RADII;
        let (cx, cy) = (clamp(cx, -0.78, 0.78), clamp(cy, -0.58, 0.58));
        let cz = c * (1.0 - (cx / a).powi(2) - (cy / b).powi(2)).max(0.03).sqrt();
        let tu = DVec2::new(1.0, -(cx / (a * a)) / (cz / (c * c))).normalize();
        let tv = DVec2::new(1.0, -(cy / (b * b)) / (cz / (c * c))).normalize();
        let on_head = |x: f64, y: f64, z: f64| -> [f32; 3] {
            let fit = 1.0 / ((x / a).powi(2) + (y / b).powi(2) + (z / c).powi(2)).sqrt();
            let p = DVec3::new(x, y, z) * fit;
            let n = DVec3::new(p.x / (a * a), p.y / (b * b), p.z / (c * c)).normalize();
            f3(p + n * lift)
        };
        let (cos, sin) = (rotation.cos(), rotation.sin());
        let pos = &mut self.meshes[mesh].positions;
        pos[0] = on_head(cx, cy, cz);
        for ring in 1..=DISC_RINGS {
            for seg in 0..DISC_SEGMENTS {
                let ang = seg as f64 / DISC_SEGMENTS as f64 * TAU;
                let ex = ang.cos() * rx * ring as f64 / DISC_RINGS as f64;
                let ey = ang.sin() * ry * ring as f64 / DISC_RINGS as f64;
                let (u, v) = (ex * cos - ey * sin, ex * sin + ey * cos);
                pos[1 + (ring - 1) * DISC_SEGMENTS + seg] = on_head(cx + tu.x * u, cy + tv.x * v, cz + tu.y * u + tv.y * v);
            }
        }
        self.moved(mesh);
    }

    fn pose_leg(&mut self, side: usize, shoulder: DVec3) {
        let leg = &self.legs[side];
        let pos = leg.pos;
        let mut paw_end = pos;
        paw_end.y += FOOT_SIZE * 0.05;
        paw_end.z -= FOOT_SIZE * 0.1;
        let (dx, dz) = (paw_end.x - shoulder.x, paw_end.z - shoulder.z);
        let drop = shoulder.y - paw_end.y;
        let elbow = clamp(1.0 - drop / 1.25, 0.0, 1.0);
        let reach = dx.hypot(dz);
        let mut v1 = DVec3::new(
            shoulder.x + dx * 0.5 + leg.sign * (elbow * 0.1 + reach * 0.04),
            paw_end.y + drop * (0.5 - elbow * 0.35) + reach * 0.16,
            shoulder.z + dz * 0.5 + 0.08 + elbow * 0.45 + reach * 0.1,
        );
        let far = smoothstep(0.6, 1.0, reach);
        let lift = smoothstep(0.25, 0.7, pos.y);
        let (foot, fo, rim, core, root) = (leg.foot, leg.foot_outline, leg.rim, leg.core, leg.root);
        self.nodes[foot].pos = pos;
        self.nodes[fo].pos = DVec3::new(0.0, -0.012 - lift * 0.024, (1.0 - lift) * 0.022);
        self.nodes[fo].scale = DVec3::new(0.216 - lift * 0.01, 0.118, 0.325 - lift * 0.01);
        v1.z = lerp(v1.z.max(paw_end.z + 0.32), v1.z, far.max(lift));
        let outline_extra = lerp(0.03, 0.013, far.max(lift));
        let curve = QuadBezier3(shoulder, v1, paw_end);
        let (core_mesh, rim_mesh) = (self.part_mut(core).mesh, self.part_mut(rim).mesh);
        update_tube(&mut self.meshes[core_mesh].positions, &curve, &leg_radius_at, DVec3::X);
        update_tube(&mut self.meshes[rim_mesh].positions, &curve, &|p| leg_radius_at(p) + outline_extra * smoothstep(0.3, 0.6, p), DVec3::X);
        self.moved(core_mesh);
        self.moved(rim_mesh);
        self.nodes[root].pos = shoulder;
        self.nodes[root].scale = DVec3::splat(leg_radius_at(0.0) * 1.02);
    }

    fn rand(&mut self, lo: f64, hi: f64) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        lo + (self.rng >> 11) as f64 / (1u64 << 53) as f64 * (hi - lo)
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

    pub fn input(&mut self, ev: &Input, now: f64) {
        match *ev {
            Input::KeyDown(vk) => {
                let code = code_for_vk(vk);
                if self.adapter_keys.contains(&code) {
                    return;
                }
                self.adapter_keys.push(code);
                self.set_input(now);
            }
            Input::KeyUp(vk) => {
                let code = code_for_vk(vk);
                self.adapter_keys.retain(|k| *k != code);
                self.set_input(now);
            }
            Input::MouseDown(b) => {
                if !self.adapter_buttons.contains(&b) {
                    self.adapter_buttons.push(b);
                    self.set_input(now);
                }
            }
            Input::MouseUp(b) => {
                if self.adapter_buttons.contains(&b) {
                    self.adapter_buttons.retain(|x| *x != b);
                    self.set_input(now);
                }
            }
            Input::MouseMove { x, y } => {
                if self.over_cat {
                    self.last_input(now);
                    return;
                }
                self.pointer_moved(x, y, now);
                self.mouse_moved(now);
            }
            Input::Wheel(delta) => {
                self.last_input(now);
                self.last_mouse = now;
                self.last_wheel = now;
                let dir = if delta < 0 { -1.0 } else { 1.0 };
                if now - self.wheel_at > 170.0 || dir != self.wheel_dir {
                    self.wheel_at = now;
                    self.wheel_dir = dir;
                }
            }
            Input::Cursor { rel_x, rel_y, over_cat } => {
                self.over_cat = over_cat;
                let (x, y) = (rel_x * 2.0 - 1.0, rel_y * 2.0 - 1.0);
                if x.is_finite() && y.is_finite() {
                    self.pointer = Some(DVec2::new(clamp(x, -40.0, 40.0), clamp(y, -40.0, 40.0)));
                    self.last_look_at = now;
                }
            }
            Input::Resize { width_px, height_px, scale } => {
                let s = scale.max(0.1) as f64;
                self.stage = DVec2::new((width_px as f64 / s).max(1.0), (height_px as f64 / s).max(1.0));
            }
            Input::FpsCap(cap) => self.active_ms = if cap > 0 { (1000.0 / cap as f64).max(16.0) } else { 16.0 },
            Input::Enabled(_) => {}
        }
    }

    /// markInput without the sleep and wake parts (sleep is out of scope).
    fn last_input(&mut self, _now: f64) {}

    fn mouse_moved(&mut self, now: f64) {
        self.last_input(now);
        self.last_mouse = now;
        if now - self.motion_at > 2000.0 {
            self.wig.x = clamp(self.wig.x + self.rand(-0.07, 0.07), -0.16, 0.16);
            self.wig.y = clamp(self.wig.y + self.rand(-0.06, 0.06), -0.12, 0.12);
        }
    }

    fn pointer_moved(&mut self, x: f64, y: f64, now: f64) {
        let scale = self.stage.x / POINTER_REF_WIDTH;
        if let Some(p) = self.motion_px {
            if now - self.motion_at < 300.0 {
                let elapsed = ((now - self.motion_at) / 1000.0).max(0.016);
                let v = (DVec2::new(x, y) - p) * scale / elapsed;
                self.motion_v += (v - self.motion_v) * 0.5;
            }
        }
        self.motion_px = Some(DVec2::new(x, y));
        self.motion_at = now;
    }

    fn set_input(&mut self, now: f64) {
        for code in self.prev_keys.clone() {
            if !self.adapter_keys.contains(&code) {
                self.release_key(&code);
                self.hold.remove(&code);
            }
        }
        let modifier = |c: &str| ["MetaLeft", "MetaRight", "ControlLeft", "ControlRight", "AltLeft", "AltRight"].contains(&c);
        let modifier_held = self.adapter_keys.iter().any(|k| modifier(k));
        for code in self.adapter_keys.clone() {
            if !self.prev_keys.contains(&code) {
                self.press_key(&code, now);
                self.hold.insert(code.clone(), Hold { at: now, command: modifier_held && !modifier(&code) });
            } else if modifier_held && !modifier(&code) {
                if let Some(h) = self.hold.get_mut(&code) {
                    h.command = true;
                }
            }
        }
        self.prev_keys = self.adapter_keys.clone();
        let count = self.adapter_buttons.len();
        if count != self.prev_buttons {
            self.last_input(now);
            self.last_mouse = now;
            self.last_click = now;
            self.mouse_down = count > 0;
            self.prev_buttons = count;
            self.button_down_since = if count > 0 { now } else { 0.0 };
        }
        self.btn = [Button::Left, Button::Right, Button::Middle].map(|b| self.adapter_buttons.contains(&b));
    }

    fn press_key(&mut self, code: &str, now: f64) {
        if self.down.contains_key(code) {
            return;
        }
        self.last_input(now);
        let key = self.key_index(code);
        let side = if code == "Space" && now - self.last_mouse < 1600.0 {
            1 - MOUSE_PAW
        } else if RIGHT_PAW_CODES.contains(&code) {
            R
        } else {
            L
        };
        let (mut tx, tz) = match key {
            Some(k) => (self.keys[k].x, self.keys[k].z),
            None => (if side == L { -0.8 } else { 0.8 }, Z0 + 0.55),
        };
        if key.is_some() && code == "Space" {
            tx += if side == L { -0.3 } else { 0.3 };
        }
        self.down.insert(code.to_string(), side);
        self.reach_for_key(side, tx, tz, now, key);
        self.legs[side].held = true;
    }

    fn reach_for_key(&mut self, side: usize, x: f64, z: f64, now: f64, key: Option<usize>) {
        if !self.legs[side].landed {
            self.land_paw(side, now);
        }
        let leg = &mut self.legs[side];
        if leg.mode == PawMode::Up {
            leg.pos = PAW_RAISED[side];
        }
        leg.from = leg.pos;
        leg.to = DVec3::new(x, KEY_TOP_Y + 0.09, z);
        leg.tap_at = if leg.mode == PawMode::Up { now - PAW_RISE_MS } else { now };
        leg.landed = false;
        leg.pending = key;
        leg.mode = PawMode::Key;
        self.last_key = now;
        self.rate = (self.rate + 1.0).min(12.0);
        self.last_side = side;
    }

    fn land_paw(&mut self, side: usize, now: f64) {
        self.legs[side].landed = true;
        self.thump = 1.0;
        self.thump_side = if side == L { -1.0 } else { 1.0 };
        self.jolt = now;
        if let Some(k) = self.legs[side].pending.take() {
            self.keys[k].glow = 1.0;
            self.keys[k].down = self.down.contains_key(self.keys[k].code);
        }
    }

    fn release_key(&mut self, code: &str) {
        let Some(side) = self.down.remove(code) else { return };
        if let Some(k) = self.key_index(code) {
            self.keys[k].down = false;
        }
        if !self.down.values().any(|s| *s == side) {
            self.legs[side].held = false;
        }
    }

    /// frameGap3dMs with this model's inputs: no scenes, never asleep, always calm.
    pub fn frame_gap_ms(&self, now: f64) -> f64 {
        let quiet = now - self.last_key.max(self.last_mouse).max(self.last_look_at) > 8000.0;
        let pointer_only = !self.mouse_down && self.down.is_empty() && now - self.last_key.max(self.last_click).max(self.last_wheel) > POINTER_ONLY_AFTER_MS;
        frame_gap_3d_ms(self.active_ms, false, quiet, None, pointer_only)
    }

    /// The part of animateFrame the spike scene uses.
    pub fn animate(&mut self, now: f64) {
        let raw_dt = ((now - self.last) / 1000.0).min(1.0);
        let dt = raw_dt.min(0.05);
        self.last = now;
        let damp = |speed: f64| 1.0 - (-dt * speed).exp();
        // The hold timer (a 200 ms interval in the model).
        let expired: Vec<String> = self.hold.iter()
            .filter(|(code, h)| now - h.at > if code.as_str() == "CapsLock" { 300.0 } else if h.command { SHORT_HOLD_MS } else { LONG_HOLD_MS })
            .map(|(c, _)| c.clone()).collect();
        for code in expired {
            self.release_key(&code);
            self.hold.remove(&code);
        }
        if self.mouse_down && self.button_down_since > 0.0 && now - self.button_down_since > LONG_HOLD_MS {
            self.mouse_down = false;
        }
        let is_typing = now - self.last_key < 3000.0;
        let paws_up = now - self.last_key < 900.0;
        let mouse_in_use = now - self.last_mouse < 1600.0;
        let mouse_focus = now - self.last_mouse < 2200.0 && self.last_mouse > self.last_key;
        if now - self.motion_at < 2000.0 {
            if now - self.motion_at > 90.0 {
                self.motion_v *= (-dt * 10.0).exp();
            }
            let blend = 1.0 - (-dt * 10.0).exp();
            let goal = DVec2::new(clamp(self.motion_v.x * 0.05, -0.16, 0.16), clamp(self.motion_v.y * 0.05, -0.12, 0.12));
            self.wig += (goal - self.wig) * blend;
        } else {
            self.wig *= (-dt * 5.0).exp();
        }
        self.mouse_lean += (if mouse_focus { 1.0 } else { 0.0 } - self.mouse_lean) * damp(6.0);
        let wheel_active = now - self.last_wheel < 260.0;
        self.nodes[self.mouse_wheel].scale = DVec3::new(1.0, if wheel_active { 1.4 } else { 1.0 }, 1.0);
        self.nodes[self.mouse_wheel].rot.x = if wheel_active { (clamp((now - self.wheel_at) / 170.0, 0.0, 1.0) * PI).sin() * 0.4 * self.wheel_dir } else { 0.0 };
        self.nodes[self.mouse_group].pos = DVec3::new(MOUSE_REST.x + self.wig.x.min(0.05), 0.0, MOUSE_REST.z + self.wig.y);
        let [bl, br, bm] = self.btn;
        let pressed = self.mouse_down && mouse_in_use && (bm || (!bl && !br));
        let body_color = if pressed { self.wheel_color } else { self.mouse_body_color };
        let mb = self.mouse_body;
        self.part_mut(mb).color = body_color;
        self.nodes[self.covers[0]].visible = bl && self.mouse_down && mouse_in_use;
        self.nodes[self.covers[1]].visible = br && self.mouse_down && mouse_in_use;
        self.rate *= (-dt * 1.2).exp();
        self.thump *= (-dt * 13.0).exp();

        let dip = (-(now - self.jolt) / 55.0).exp() * 0.03;
        self.nodes[self.keyboard].pos.y = -dip;
        for k in &mut self.keys {
            if !k.down && k.glow > 0.0 {
                k.glow = (k.glow - dt * 5.0).max(0.0);
            }
            k.y = 0.145 - if k.down { 0.045 } else { 0.0 };
            k.tint = k.base.lerp(self.key_glow, k.glow);
        }
        self.phase += dt * (1.7 + (self.rate * 0.14).min(1.4));
        let breath = self.phase.sin();
        let paw_reach_x = [L, R].iter().map(|&s| if self.legs[s].pos.z > 0.86 { self.legs[s].pos.x - PAW_REST[s].x } else { 0.0 }).sum::<f64>();
        self.nodes[self.body].scale = DVec3::new(BODY_W * (1.0 + breath * 0.012), BODY_H * (1.0 + breath * 0.012 - self.thump * 0.012), 1.0 + breath * 0.02);
        let mut max_tap_z: f64 = 0.0;
        for l in &self.legs {
            if l.held || now - l.tap_at < 260.0 {
                max_tap_z = max_tap_z.max(l.to.z);
            }
        }
        if max_tap_z != 0.0 {
            self.fwd_goal = clamp(0.14 + (max_tap_z - Z0) * 0.32, 0.14, 0.42);
        }
        let fwd_target = if mouse_focus { 0.2 } else if paws_up { self.fwd_goal } else { 0.0 };
        self.fwd += (fwd_target - self.fwd) * damp(7.0);
        self.sx += (clamp(paw_reach_x * 0.13, -0.2, 0.2) - MOUSE_SIGN * self.mouse_lean * 0.24 - self.sx) * damp(9.0);
        let shear_x = self.sx + self.thump * self.thump_side * 0.012;
        let shear_z = self.fwd;
        self.nodes[self.body_shear].matrix = Some(DMat4::from_cols_array(&[
            1.0, 0.0, 0.0, 0.0,
            shear_x, 1.0 - shear_z * shear_z * 0.35, shear_z, 0.0,
            0.0, 0.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 1.0,
        ]));
        self.nodes[self.tail].rot.z = (now / 900.0).sin() * 0.05 + if is_typing { (now / 160.0).sin() * 0.02 } else { 0.0 };

        // Head and gaze.
        let typing_hot = is_typing && now - self.last_key < 1000.0;
        let tracking = mouse_focus && self.pointer.is_some();
        let cam = self.camera();
        let head_screen = cam.project_point3(self.world[self.head].w_axis.truncate());
        let soft_limit = |x: f64, y: f64, limit: f64| -> DVec2 {
            let len = x.hypot(y);
            if len <= limit {
                return DVec2::new(x, y);
            }
            let s = (limit + (1.0 - limit) * (1.0 - (-(len - limit) / 4.0).exp())) / len;
            DVec2::new(x * s, y * s)
        };
        let look = match self.pointer {
            Some(p) if tracking => soft_limit((p.x - head_screen.x) * 2.2, (p.y + head_screen.y) * 2.2, 0.8),
            Some(p) => soft_limit(p.x * 1.2, p.y * 1.3, 0.8),
            None => DVec2::ZERO,
        };
        let pointer_near = self.pointer.map_or(0.0, |p| 1.0 - smoothstep(0.25, 1.6, (p.x - head_screen.x).hypot(p.y + head_screen.y)));
        let quiet_ms = now - self.last_mouse.max(self.last_key).max(self.last_look_at);
        let staring = !is_typing && !mouse_focus && (STARE_AFTER_MS..STARE_AFTER_MS + STARE_FOR_MS).contains(&quiet_ms);
        self.pupil += (if staring { 1.5 } else { 0.85 + pointer_near * 0.6 } - self.pupil) * damp(4.0);
        let pointer_idle = self.pointer.is_some() && !is_typing;
        let turn_goal = if staring {
            0.0
        } else if tracking {
            look.x * 0.4
        } else if mouse_focus {
            MOUSE_SIGN * -0.36
        } else if typing_hot {
            if self.last_side == L { -0.3 } else { 0.3 }
        } else if pointer_idle {
            look.x * 0.22
        } else {
            0.0
        };
        let nod_goal = if staring {
            -0.03
        } else if typing_hot {
            0.3
        } else if tracking {
            clamp(look.y * 0.4, -0.28, 0.4)
        } else if mouse_focus {
            0.22
        } else if pointer_idle {
            clamp(look.y * 0.2, -0.16, 0.2)
        } else {
            0.0
        };
        self.turn += (turn_goal - self.turn) * damp(7.0);
        self.nod += (nod_goal - self.nod) * damp(6.0);
        self.tilt += (0.0 - self.tilt) * damp(5.0);
        let head = &mut self.nodes[self.head];
        head.rot = DVec3::new(self.nod + self.thump * 0.05, self.turn, self.tilt);
        head.pos.z = 0.1 - shear_z * 0.5;
        head.pos.y = BODY_H * 2.3 + NECK + breath * 0.018 - self.thump * 0.02;
        let head_y = head.pos.y;
        self.nodes[self.head_shear].matrix = Some(DMat4::from_cols_array(&[
            1.0, 0.0, 0.0, 0.0,
            -shear_x, 1.0, -shear_z, 0.0,
            0.0, 0.0, 1.0, 0.0,
            shear_x * head_y, 0.0, shear_z * head_y, 1.0,
        ]));
        if pointer_near > 0.55 && now > self.ear_at {
            self.ear_tw = now + 420.0;
            self.ear_at = now + self.rand(2500.0, 6000.0);
        }
        let twitch = if now < self.ear_tw { ((self.ear_tw - now) / 420.0 * TAU).sin() * 0.28 } else { 0.0 };
        self.nodes[self.ear_pivots[0]].rot.z = 0.24 + twitch;
        self.nodes[self.ear_pivots[1]].rot.z = -0.24 - twitch * 0.5;
        if raw_dt > 0.4 {
            self.blink_until = 0.0;
            self.blink_at = now + self.rand(1500.0, 3000.0);
            self.lid = 0.0;
        }
        if now > self.blink_at {
            self.blink_until = now + 130.0;
            self.blink_at = now + self.rand(2600.0, 5600.0);
        }
        let lid_goal = if now < self.blink_until { 1.0 } else { 0.0 };
        self.lid += (lid_goal - self.lid) * (1.0 - (-raw_dt * if lid_goal > self.lid { 34.0 } else { 16.0 }).exp());
        let gaze_goal = if staring {
            DVec2::ZERO
        } else if tracking {
            look
        } else if mouse_focus {
            DVec2::new(MOUSE_SIGN * -0.8, 1.0)
        } else if typing_hot {
            DVec2::new(if self.last_side == L { -0.5 } else { 0.5 }, 1.0)
        } else if self.pointer.is_some() {
            look
        } else {
            DVec2::ZERO
        };
        self.gaze += (gaze_goal - self.gaze) * damp(9.0);
        let pupil_boost = if typing_hot { 1.25 } else { 1.0 };
        self.place_eyes(pupil_boost);

        // Paws.
        let wheel_t = clamp((now - self.wheel_at) / 170.0, 0.0, 1.0);
        let mouse_pos = self.nodes[self.mouse_group].pos;
        for side in [L, R] {
            let since = now - self.legs[side].tap_at;
            if since < PAW_STROKE_MS {
                let l = &mut self.legs[side];
                let ease = 1.0 - (1.0 - (since / 60.0).min(1.0)).powi(3);
                l.pos = l.from.lerp(l.to, ease);
                let top = l.from.y.max(l.to.y + 0.7);
                l.pos.y = if since < PAW_RISE_MS {
                    lerp(l.from.y, top, since / PAW_RISE_MS)
                } else {
                    lerp(top, l.to.y - 0.03, ((since - PAW_RISE_MS) / PAW_FALL_MS).powi(2))
                };
            } else {
                if !self.legs[side].landed {
                    self.land_paw(side, now);
                }
                let mouse_down = self.mouse_down;
                let (last_wheel, wheel_dir) = (self.last_wheel, self.wheel_dir);
                let l = &mut self.legs[side];
                let settled = since > PAW_STROKE_MS + 110.0;
                if l.held {
                    l.pos.x += (l.to.x - l.pos.x) * damp(30.0);
                    l.pos.z += (l.to.z - l.pos.z) * damp(30.0);
                    l.pos.y += (l.to.y - 0.04 - l.pos.y) * damp(30.0);
                } else if side == MOUSE_PAW && mouse_in_use && settled {
                    l.mode = PawMode::Mouse;
                    let mut target = mouse_pos;
                    target.y = 0.3 - if mouse_down { 0.05 } else { 0.0 };
                    target.z += 0.02;
                    if now - last_wheel < 420.0 {
                        target.y = 0.34 - (PI * wheel_t).sin() * 0.045;
                        target.z += 0.04 + wheel_dir * lerp(0.015, -0.015, wheel_t);
                        l.pos = l.pos.lerp(target, damp(30.0));
                    } else {
                        l.pos = l.pos.lerp(target, damp(16.0));
                    }
                } else if settled {
                    l.mode = if paws_up { PawMode::Up } else { PawMode::Rest };
                    let mut target = if paws_up { PAW_RAISED[side] } else { PAW_REST[side] };
                    if paws_up {
                        target.z += shear_z * 0.6;
                    }
                    l.pos = l.pos.lerp(target, damp(if paws_up { 20.0 } else { 9.0 }));
                    if paws_up {
                        l.pos.y += (now / 240.0 + if side == L { 0.0 } else { 1.8 }).sin() * 0.004;
                    }
                }
            }
            let mut shoulder = shoulder_anchor(side);
            shoulder.x += shear_x * shoulder.y;
            shoulder.z += shear_z * shoulder.y;
            shoulder.y = shoulder.y * (1.0 - shear_z * shear_z * 0.35) + breath * 0.02;
            self.pose_leg(side, shoulder);
        }
        self.world = world_matrices(&self.nodes);
    }

    fn place_eyes(&mut self, pupil_boost: f64) {
        let eye_x = EYE_SPREAD * 0.37;
        let eye_w = EYE_SIZE * 0.205;
        let base_h = eye_w * 0.74;
        let lid = self.lid;
        let shut = lid > 0.7;
        for i in 0..2 {
            let (s, iris, pupil, lid_node) = (self.eyes[i].s, self.eyes[i].iris, self.eyes[i].pupil, self.eyes[i].lid);
            let iris_h = base_h * lerp(1.0, 0.3, smoothstep(0.0, 0.8, lid));
            let iris_y = EYE_Y + (iris_h * 0.7 - base_h) * smoothstep(0.35, 0.7, lid);
            // The shut material: offset layer 1, front side, colour coat.shut || coat.eye.
            let color = if shut { self.shut_color } else { self.eye_color };
            let p = self.part_mut(iris);
            p.side = if shut { Side::Front } else { Side::Double };
            p.color = color;
            self.place_decal(iris, s * eye_x, iris_y, eye_w * if shut { 0.92 } else { 1.0 }, iris_h, s * EYE_TILT, 0.008);
            let pupil_w = eye_w * 0.3 * pupil_boost * self.pupil;
            let dx = clamp(self.gaze.x * eye_w * 0.42, -(eye_w * 0.9 - pupil_w), eye_w * 0.9 - pupil_w);
            let reach = iris_h * (1.0 - ((dx.abs() + pupil_w * 0.7) / eye_w).powi(2)).max(0.0).sqrt();
            let pupil_h = (eye_w * 0.62).min(reach * 0.68);
            let dy = clamp(-self.gaze.y * base_h * 0.34, -(reach - pupil_h), reach - pupil_h);
            self.place_decal(pupil, s * eye_x + dx, iris_y + dy, pupil_w, pupil_h, s * EYE_TILT * 0.5, 0.013);
            self.nodes[pupil].visible = lid < 0.45;
            self.nodes[lid_node].visible = shut;
            if shut {
                self.place_decal(lid_node, s * eye_x, iris_y + iris_h * 0.6, eye_w * 1.08, iris_h, s * EYE_TILT, 0.018);
            }
        }
    }

    pub fn meshes(&self) -> &[MeshData] {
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
        self.pick(x, y, true)
    }

    /// key_at; `early_out` skips meshes whose bounding sphere the ray misses or reaches beyond the nearest hit.
    fn pick(&mut self, x: f64, y: f64, early_out: bool) -> Option<&'static str> {
        if !x.is_finite() || !y.is_finite() || x.abs() > 1.0 || y.abs() > 1.0 {
            return None;
        }
        let ray = ray_from_ndc(self.camera(), CAMERA_EYE, x, -y);
        enum Hit {
            Key(usize),
            Board(DVec3),
            Other,
        }
        if early_out {
            for (m, s) in self.spheres.iter_mut().enumerate() {
                if s.is_none() {
                    *s = Some(bounds(&self.meshes[m]));
                }
            }
        }
        let mut best: Option<(f64, Hit)> = None;
        let consider = |best: &mut Option<(f64, Hit)>, d: f64, h: Hit| {
            if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                *best = Some((d, h));
            }
        };
        let skip = |best: &Option<(f64, Hit)>, mesh: usize, world: &DMat4| {
            early_out && !may_hit(&ray, world, self.spheres[mesh].unwrap(), best.as_ref().map_or(f64::INFINITY, |b| b.0))
        };
        let board_node = self.parts.iter().find(|p| self.nodes[p.node].parent == Some(self.keyboard)).map(|p| p.node);
        for p in self.parts.iter().filter(|p| shown(&self.nodes, p.node)) {
            if skip(&best, p.mesh, &self.world[p.node]) {
                continue;
            }
            if let Some((d, point)) = hit_mesh(&ray, &self.meshes[p.mesh], &self.world[p.node], p.side) {
                consider(&mut best, d, if Some(p.node) == board_node { Hit::Board(point) } else { Hit::Other });
            }
        }
        let kb = self.world[self.keyboard];
        for (i, k) in self.keys.iter().enumerate() {
            let w = kb * DMat4::from_translation(DVec3::new(k.x, k.y, k.z));
            let mesh = self.cap_meshes[k.group];
            if skip(&best, mesh, &w) {
                continue;
            }
            if let Some((d, _)) = hit_mesh(&ray, &self.meshes[mesh], &w, Side::Front) {
                consider(&mut best, d, Hit::Key(i));
            }
        }
        match best?.1 {
            Hit::Key(i) => Some(self.keys[i].code),
            Hit::Other => None,
            Hit::Board(point) => self.keys.iter()
                .find(|k| (point.x - k.x).abs() <= k.w / 2.0 + 0.02 && (point.z - k.z).abs() <= UNIT / 2.0)
                .map(|k| k.code),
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

/// cat3dMap.ts frameGap3dMs.
pub fn frame_gap_3d_ms(active_ms: f64, scene: bool, quiet: bool, asleep_for_ms: Option<f64>, pointer_only: bool) -> f64 {
    if scene {
        return active_ms.max(33.0);
    }
    if quiet {
        return match asleep_for_ms {
            None => 66.0,
            Some(ms) if ms < 3000.0 => 125.0,
            Some(_) => 250.0,
        };
    }
    if pointer_only { active_ms.max(33.0) } else { active_ms }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixtures() -> serde_json::Value {
        serde_json::from_str(include_str!("fixtures.json")).unwrap()
    }

    fn settled_cat() -> Cat {
        let mut c = Cat::new(420.0, 440.0, 0.0);
        for i in 1..=60 {
            c.animate(i as f64 * 16.0);
        }
        c
    }

    #[test]
    fn key_at_matches_three_on_bare_keys() {
        let mut c = settled_cat();
        for p in fixtures()["key_at"].as_array().unwrap() {
            let ndc: Vec<f64> = p["ndc"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
            let expected = p["code"].as_str();
            assert_eq!(c.key_at(ndc[0], ndc[1]), expected, "at {ndc:?}");
        }
    }

    #[test]
    fn key_at_early_out_changes_nothing() {
        let mut c = settled_cat();
        // Fill the sphere cache on the settled pose, so the press below has to drop stale spheres.
        c.key_at(0.0, 0.6);
        c.input(&Input::KeyDown(0x46), 1000.0);
        for i in 1..=10 {
            c.animate(1000.0 + i as f64 * 16.0);
        }
        // The paw now rests on F: a fine grid round F, where a stale leg sphere would let a key show through.
        let k = &c.keys[c.key_index("KeyF").unwrap()];
        let f = c.camera().project_point3(c.world[c.keyboard].transform_point3(DVec3::new(k.x, k.y, k.z)));
        let mut points: Vec<(f64, f64)> = (0..=20).flat_map(|i| (0..=20).map(move |j| (i as f64 / 10.0 - 1.0, j as f64 / 10.0 - 1.0))).collect();
        points.extend((-15..=15).flat_map(|i| (-25..=10).map(move |j| (f.x + i as f64 * 0.01, -f.y + j as f64 * 0.01))));
        let mut paw = 0;
        for (x, y) in points {
            let fast = c.pick(x, y, true);
            assert_eq!(fast, c.pick(x, y, false), "at ({x}, {y})");
            paw += (fast.is_none() && (x - f.x).abs() < 0.15 && (y + f.y).abs() < 0.1) as usize;
        }
        assert!(paw > 0, "the grid round F should cross the paw");
    }


    /// Draw lists, frame gaps and moved-vertex checksums over a scripted timeline (K54 trace fixture).
    fn trace() -> serde_json::Value {
        use serde_json::json;
        let m4 = |m: &Mat4| m.to_cols_array().to_vec();
        let side = |s: Side| format!("{s:?}");
        let events: Vec<(f64, Input)> = vec![
            (100.0, Input::Cursor { rel_x: 0.3, rel_y: 0.4, over_cat: false }),
            (120.0, Input::MouseMove { x: 500.0, y: 300.0 }),
            (140.0, Input::MouseMove { x: 530.0, y: 310.0 }),
            (200.0, Input::KeyDown(0x46)),
            (260.0, Input::KeyDown(0x4a)),
            (330.0, Input::KeyUp(0x46)),
            (400.0, Input::MouseDown(Button::Left)),
            (450.0, Input::Wheel(-120)),
            (500.0, Input::MouseUp(Button::Left)),
            (520.0, Input::KeyUp(0x4a)),
            (600.0, Input::KeyDown(0x20)),
            (700.0, Input::KeyUp(0x20)),
            (800.0, Input::Cursor { rel_x: -0.5, rel_y: 1.5, over_cat: false }),
            (850.0, Input::KeyDown(0x5b)),
            (870.0, Input::KeyDown(0x43)),
            (1000.0, Input::Resize { width_px: 630, height_px: 660, scale: 1.5 }),
            (1100.0, Input::FpsCap(30)),
            (2200.0, Input::KeyUp(0x43)),
            (2300.0, Input::KeyUp(0x5b)),
            (2400.0, Input::Cursor { rel_x: 0.5, rel_y: 0.5, over_cat: true }),
            (2450.0, Input::MouseMove { x: 700.0, y: 500.0 }),
        ];
        let mut c = Cat::new(420.0, 440.0, 0.0);
        let mut frames = Vec::new();
        let mut next = 0;
        for f in 1..=190 {
            let t = f as f64 * 16.0;
            while next < events.len() && events[next].0 <= t {
                c.input(&events[next].1, events[next].0);
                next += 1;
            }
            c.animate(t);
            let moved: Vec<serde_json::Value> = c.take_dirty().into_iter().map(|m| {
                let (mut sum, mut weighted) = (0.0f64, 0.0f64);
                for (i, p) in c.meshes()[m].positions.iter().enumerate() {
                    for v in p {
                        sum += *v as f64;
                        weighted += (i + 1) as f64 * *v as f64;
                    }
                }
                json!([m, sum, weighted])
            }).collect();
            let mut frame = json!({ "t": t, "gap": c.frame_gap_ms(t), "moved": moved });
            if f % 12 == 0 {
                let l = c.draw_list();
                frame["list"] = json!({
                    "view_proj": m4(&l.view_proj), "rim": l.rim, "outline_px": l.outline_px,
                    "items": l.items.iter().map(|i| json!([i.mesh, m4(&i.world), i.color, side(i.side), i.layer, i.order])).collect::<Vec<_>>(),
                    "caps": l.caps.iter().map(|g| json!([g.mesh, m4(&g.world), g.instances.iter().map(|k| json!([k.offset, k.color])).collect::<Vec<_>>()])).collect::<Vec<_>>(),
                });
                frame["keys"] = json!([c.key_at(0.0, 0.6), c.key_at(0.1, 0.65), c.key_at(-0.2, 0.7)]);
            }
            frames.push(frame);
        }
        json!(frames)
    }

    #[test]
    fn spike_trace_matches_fixture() {
        // Compared as text: serde_json's default float parser can be one ulp off, its printer is exact.
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/native3d/spike-trace.json");
        let got = serde_json::to_string(&trace()).unwrap();
        if std::env::var("UPDATE_TRACE").is_ok() {
            std::fs::write(&path, &got).unwrap();
        }
        assert!(got == std::fs::read_to_string(&path).unwrap(), "trace differs from {}", path.display());
    }

    #[test]
    fn key_at_on_head_is_none() {
        let mut c = settled_cat();
        let h = c.head_ndc();
        assert!(h.x.abs() < 1.0 && h.y.abs() < 1.0);
        assert_eq!(c.key_at(h.x, h.y), None);
    }

    #[test]
    fn frame_gap_matches_ts() {
        assert_eq!(frame_gap_3d_ms(16.0, false, false, None, true), 33.0);
        assert_eq!(frame_gap_3d_ms(16.0, false, false, None, false), 16.0);
        assert_eq!(frame_gap_3d_ms(33.0, false, false, None, false), 33.0);
        assert_eq!(frame_gap_3d_ms(16.0, false, true, None, false), 66.0);
        assert_eq!(frame_gap_3d_ms(16.0, true, false, None, false), 33.0);
        assert_eq!(frame_gap_3d_ms(16.0, false, true, Some(1000.0), false), 125.0);
        assert_eq!(frame_gap_3d_ms(16.0, false, true, Some(5000.0), false), 250.0);
        // The model: pointer only after 2.2 s without keys, full rate right after a key.
        let mut c = Cat::new(420.0, 440.0, 0.0);
        c.input(&Input::MouseMove { x: 100.0, y: 100.0 }, 10_000.0);
        assert_eq!(c.frame_gap_ms(10_000.0), 33.0);
        c.input(&Input::KeyDown(0x46), 10_000.0);
        assert_eq!(c.frame_gap_ms(10_016.0), 16.0);
        c.input(&Input::KeyUp(0x46), 10_100.0);
        assert_eq!(c.frame_gap_ms(13_000.0), 33.0);
        assert_eq!(c.frame_gap_ms(30_000.0), 66.0);
    }

    #[test]
    fn key_press_sinks_and_glow_fades() {
        let mut c = settled_cat();
        let t0 = 2000.0;
        c.input(&Input::KeyDown(0x46), t0);
        let mut t = t0;
        while t < t0 + 120.0 {
            t += 16.0;
            c.animate(t);
        }
        let (y, glow) = c.key("KeyF");
        assert!((y - 0.1).abs() < 1e-9, "sunk cap y {y}");
        assert_eq!(glow, 1.0);
        c.input(&Input::KeyUp(0x46), t);
        while t < t0 + 420.0 {
            t += 16.0;
            c.animate(t);
        }
        let (y, glow) = c.key("KeyF");
        assert!((y - 0.145).abs() < 1e-9, "risen cap y {y}");
        assert_eq!(glow, 0.0);
    }

    #[test]
    fn press_unknown_code_uses_fallback() {
        let mut c = settled_cat();
        let before = c.paw_pos(L);
        c.input(&Input::KeyDown(0x7c), 2000.0); // F13: not on the board
        for i in 1..=10 {
            c.animate(2000.0 + i as f64 * 16.0);
        }
        assert!(c.paw_pos(L).distance(before) > 0.05 || c.paw_pos(R).distance(PAW_REST[R]) > 0.05);
    }

    #[test]
    fn look_far_pointer_is_limited() {
        let mut c = settled_cat();
        let mut t = 1000.0;
        for _ in 0..125 {
            c.input(&Input::Cursor { rel_x: -30.0, rel_y: 5.0, over_cat: false }, t);
            t += 16.0;
            c.animate(t);
        }
        assert!(c.turn().abs() <= 0.4 + 1e-9, "turn {}", c.turn());
        assert!(c.turn() < -0.1, "turns toward the pointer: {}", c.turn());
    }
}
