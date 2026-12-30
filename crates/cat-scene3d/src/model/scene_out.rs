//! What an idle scene (K36, K104) asks of a frame; the frame's parts read it. The scenes are in CatTyping+ (K112), so
//! without the `plus` feature it stays at its defaults.
#![cfg_attr(not(feature = "plus"), allow(dead_code))]
use super::*;

const BF_REACH_X: f64 = 0.9;
const BF_REACH_Y0: f64 = 1.2;
const BF_REACH_Y1: f64 = 2.5;
const BF_REACH_Z0: f64 = 0.8;
const BF_REACH_Z1: f64 = 1.5;

/// A paw a scene moves: which, its mode, where to and how fast.
#[derive(Clone, Copy, Debug)]
pub(super) struct ScenePaw {
    pub side: usize,
    pub mode: PawMode,
    pub target: DVec3,
    pub speed: f64,
}

/// sceneOut: what the running scene asks of this frame.
#[derive(Clone, Copy, Debug)]
pub(super) struct SceneOut {
    pub look: Option<DVec3>,
    pub stare: bool,
    pub crouch: f64,
    pub cross_eyes: f64,
    pub pupil: f64,
    pub paw: Option<ScenePaw>,
    // K104, the robot battle's cat: the mouth open (0..1) without a yawn's shut eyes, far wider (the roar), and lit
    // inside (0..1); the lids lowered (0..1, shut over 0.7); the eyes' power (0..1); happy eyes and hearts without the
    // happy state (which would end the scene); the head pushed back (+) or tipped forward (-), radians.
    pub mouth: f64,
    pub mouth_glow: f64,
    pub lids: f64,
    pub eye_glow: f64,
    pub happy: bool,
    pub hearts: bool,
    pub recoil: f64,
    // K118, the party: the head rolled from side to side, radians, and the body's hop on the beat (0..1).
    pub sway: f64,
    pub bop: f64,
    // K119, the arcade: the other paw, the body's lean sideways and toward the keyboard (shears).
    pub paw2: Option<ScenePaw>,
    pub lean: f64,
    pub forward: f64,
    /// K126, the leaf: a paw in the Cover mode holds something up: its elbow this far (x outward, y) from the paw,
    /// and how far (0..1) the arm has bent into that pose.
    pub hold: Option<(DVec2, f64)>,
    /// The cross mood's look (0..1) without the mood, which would end the scene.
    pub cross: f64,
    /// K134, the coffee: the drowsy mood's look and the yawn's (its mouth open 0..1), and the head shaken, radians.
    pub drowsy: bool,
    pub yawn: f64,
    pub shake: f64,
    /// K139, the sushi: a front leg so fast that it is a see-through blur, and the head moved off its place (cat
    /// space).
    pub blur: Option<usize>,
    /// How high the open mouth's upper lip is (head space) while its jaw moves; None: where the roar's is.
    pub lip: Option<f64>,
    pub reach: DVec3,
}

impl Default for SceneOut {
    fn default() -> SceneOut {
        SceneOut { look: None, stare: false, crouch: 0.0, cross_eyes: 0.0, pupil: 1.0, paw: None, mouth: 0.0, mouth_glow: 0.0, lids: 0.0, eye_glow: 0.0, happy: false, hearts: false, recoil: 0.0, sway: 0.0, bop: 0.0, paw2: None, lean: 0.0, forward: 0.0, hold: None, cross: 0.0, drowsy: false, yawn: 0.0, shake: 0.0, blur: None, lip: None, reach: DVec3::ZERO }
    }
}

/// The keyboard's scene transform: slid along x, dropped in y, tilted round z; pushed toward the viewer along z and
/// tipped over that way round x (K139).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct KbScene {
    pub x: f64,
    pub y: f64,
    pub tilt: f64,
    pub z: f64,
    pub pitch: f64,
}

/// Keeps a raised paw out in front of the face, where the arm reads.
pub(super) fn bf_reach(pos: DVec3) -> DVec3 {
    DVec3::new(clamp(pos.x, -BF_REACH_X, BF_REACH_X), clamp(pos.y, BF_REACH_Y0, BF_REACH_Y1), clamp(pos.z, BF_REACH_Z0, BF_REACH_Z1))
}
