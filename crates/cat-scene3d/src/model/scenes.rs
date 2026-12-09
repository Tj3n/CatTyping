//! The idle scenes (K36) the adapter starts: the keyboard push and the butterfly. A running scene's stepper fills
//! `scene_out` each frame (where to look, a stare, a crouch, crossed eyes, the pupils, a paw's target); the frame reads it.
use super::butterfly::{BfBox, Flight, FlightMode};
use super::*;
use cat_core::behaviour::push::{push_beats, PushStroke};
use cat_core::behaviour::IdleScene;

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
}

impl Default for SceneOut {
    fn default() -> SceneOut {
        SceneOut { look: None, stare: false, crouch: 0.0, cross_eyes: 0.0, pupil: 1.0, paw: None }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum KbPhase {
    /// Before the hard push ends.
    #[default]
    Beats,
    Slide,
    Tip,
    Fall,
    Gone,
}

/// The keyboard push's run data (the JS `scene.data`), set up on its first frame.
#[derive(Clone, Debug, Default)]
struct KbData {
    started: bool,
    nudges: usize,
    pause: f64,
    first_at: f64,
    strokes: Vec<PushStroke>,
    base: f64,
    paw_x: f64,
    phase: KbPhase,
    travel: f64,
    v: f64,
    pivot: f64,
    angle: f64,
    spin: f64,
    cx: f64,
    cy: f64,
    vx: f64,
    vy: f64,
    gone_at: f64,
    look_x: f64,
    blinked: bool,
}

/// The butterfly's run data, set up on its first frame.
#[derive(Clone, Debug, Default)]
struct BfData {
    flight: Option<Flight>,
    head_x: f64,
    next_swat: f64,
    land_at: f64,
    spot: usize,
    perch_ms: f64,
    left: bool,
    landed: bool,
    swat_at: f64,
    perched_at: f64,
    dodged: bool,
    done_at: f64,
}

#[derive(Clone, Debug)]
enum SceneData {
    Keyboard(KbData),
    Butterfly(Box<BfData>),
}

#[derive(Clone, Debug)]
pub(super) struct Scene {
    t0: f64,
    until: f64,
    data: SceneData,
}

/// The keyboard's scene transform: slid along x, dropped in y, tilted round z.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct KbScene {
    pub x: f64,
    pub y: f64,
    pub tilt: f64,
}

// Keyboard push: nudges away from the mouse with stares at the viewer between them, then a harder push slides it over
// the desk edge and out of the bottom of the frame. It stays away until the scene is ended with the keyboard back.
const KB_LOOK_MS: f64 = 1500.0;
const KB_LAND_MS: f64 = 350.0;
const KB_SLIDE_MS: f64 = 1000.0;
const KB_LIFT_MS: f64 = 400.0;
const KB_PUSH_MS: f64 = 700.0;
const KB_NUDGE: f64 = 0.18;
const KB_PUSH: f64 = 0.25;
const KB_FRICTION: f64 = 0.5;
const KB_CREEP: f64 = 0.3;
const KB_LAND_X: f64 = 0.55;
const KB_LAND_Y: f64 = KEY_TOP_Y + 0.06;
const KB_LAND_Z: f64 = Z0 + 0.2;
const KB_HOVER_Y: f64 = 0.3;
const KB_REACH: f64 = 1.3;
const KB_TIP_X: f64 = 2.85;
const KB_PIVOT_IN: f64 = 1.6;
const KB_TIP_ACCEL: f64 = 6.0;
const KB_TIP_FREE: f64 = 0.5;
const KB_GRAVITY: f64 = 14.0;
const KB_PEER_MS: f64 = 2000.0;
const KB_PEER_CROUCH: f64 = 0.3;
const KB_BACK_MS: f64 = 1200.0;
const KB_MID_Y: f64 = KEY_TOP_Y / 2.0;

// Butterfly: flies in from a side and around the head, dodges the swats, perches once on the nose or an ear tip until
// an ear flick sends it off, and flies out of the frame before the scene ends.
const BF_BOX_X: f64 = 1.9;
const BF_BOX_Y0: f64 = -0.5;
const BF_BOX_Y1: f64 = 1.4;
const BF_BOX_Z0: f64 = 1.0;
const BF_BOX_Z1: f64 = 2.2;
const BF_EDGE_IN: f64 = 0.4;
const BF_OUT: f64 = 0.3;
const BF_SWAT_MIN_MS: f64 = 2500.0;
const BF_SWAT_MAX_MS: f64 = 4500.0;
const BF_CROUCH_MS: f64 = 400.0;
const BF_CROUCH: f64 = 0.55;
const BF_SWAT_MS: f64 = 350.0;
const BF_IN_REACH: f64 = 0.3;
const BF_DODGE_NEAR: f64 = 0.35;
const BF_REACH_X: f64 = 0.9;
const BF_REACH_Y0: f64 = 1.2;
const BF_REACH_Y1: f64 = 2.5;
const BF_REACH_Z0: f64 = 0.8;
const BF_REACH_Z1: f64 = 1.5;
const BF_LAND_FROM: f64 = 0.4;
const BF_LAND_TO: f64 = 0.6;
const BF_PERCH_MIN_MS: f64 = 2000.0;
const BF_PERCH_MAX_MS: f64 = 3000.0;
const BF_LEAVE_MS: f64 = 3000.0;
const BF_EXIT_LOOK_MS: f64 = 1000.0;
const BF_PUPIL: f64 = 1.5;
const BF_NOSE: DVec3 = DVec3::new(0.0, -0.12, 0.73);
const BF_EAR_TIP_Y: f64 = 0.588 + 0.02;

fn bf_reach(pos: DVec3) -> DVec3 {
    DVec3::new(clamp(pos.x, -BF_REACH_X, BF_REACH_X), clamp(pos.y, BF_REACH_Y0, BF_REACH_Y1), clamp(pos.z, BF_REACH_Z0, BF_REACH_Z1))
}

impl Cat3d {
    /// idleScene: start a scene for `ms`, or end one (and bring the keyboard back) with None.
    pub(super) fn idle_scene(&mut self, scene: Option<(IdleScene, f64)>, now: f64) {
        let Some((kind, ms)) = scene else {
            if self.scene.is_some() || self.kb_away {
                self.end_scene(true, now);
            }
            return;
        };
        if self.reduced_motion || self.secure || self.paused || self.clock.asleep(now) {
            return;
        }
        if self.scene.is_some() {
            self.end_scene(false, now);
        }
        self.act = None;
        let data = match kind {
            IdleScene::Keyboard => SceneData::Keyboard(KbData::default()),
            IdleScene::Butterfly => SceneData::Butterfly(Box::default()),
        };
        self.scene = Some(Scene { t0: now, until: now + ms, data });
        self.resume_loop(now);
    }

    fn reset_keyboard(&mut self) {
        self.kb_scene = KbScene::default();
        // Also now, so a scene ended inside the frame loop has the keyboard home before this frame's paws aim at its keys.
        let kb = &mut self.nodes[self.keyboard];
        kb.pos.x = 0.0;
        kb.pos.y = 0.0;
        kb.rot.z = 0.0;
        kb.visible = self.show_keyboard;
        self.kb_away = false;
    }

    pub(super) fn end_scene(&mut self, return_keyboard: bool, now: f64) {
        if let Some(Scene { data: SceneData::Butterfly(_), .. }) = self.scene {
            self.nodes[self.bf_mesh.group].visible = false;
        }
        self.scene = None;
        self.scene_end_at = now;
        if return_keyboard || !self.kb_away {
            self.reset_keyboard();
        }
    }

    /// The running scene, between the tail and the acts: it ends past its time or when the cat is not idle (keeping
    /// a pushed-off keyboard away only in the first case), else it steps.
    pub(super) fn step_scene(&mut self, st: &Step) {
        self.scene_out = SceneOut::default();
        let Some(until) = self.scene.as_ref().map(|s| s.until) else { return };
        let now = st.now;
        if now > until {
            self.end_scene(false, now);
        } else if !st.is_idle || self.secure || self.reduced_motion {
            self.end_scene(true, now);
        } else {
            let mut scene = self.scene.take().unwrap();
            match &mut scene.data {
                SceneData::Keyboard(d) => self.step_keyboard_scene(scene.t0, scene.until, d, now, st.dt),
                SceneData::Butterfly(d) => self.step_butterfly(scene.t0, scene.until, d, now, st.dt),
            }
            self.scene = Some(scene);
        }
    }

    fn kb_half(&self) -> f64 {
        self.meshes[self.part_of(self.keyboard_base).mesh].positions.iter().map(|p| p[0] as f64).fold(f64::MIN, f64::max)
    }

    fn part_of(&self, node: usize) -> &Part {
        self.parts.iter().find(|p| p.node == node).unwrap()
    }

    /// kbMiddle: the keyboard's middle in world space.
    fn kb_middle(&self) -> DVec3 {
        let (c, s, x) = (self.kb_scene.tilt.cos(), self.kb_scene.tilt.sin(), KEYBOARD_X * self.mouse_sign);
        DVec3::new(self.kb_scene.x + c * x - s * KB_MID_Y, self.kb_scene.y + s * x + c * KB_MID_Y, self.nodes[self.keyboard_base].pos.z)
    }

    /// kbBelowFrame: the edge nearest the cat is the last to leave the bottom of the frame.
    fn kb_below_frame(&self) -> bool {
        let (c, s) = (self.kb_scene.tilt.cos(), self.kb_scene.tilt.sin());
        let half = self.kb_half();
        let base = self.part_of(self.keyboard_base).mesh;
        let back_z = self.nodes[self.keyboard_base].pos.z + self.meshes[base].positions.iter().map(|p| p[2] as f64).fold(f64::MAX, f64::min);
        let cam = self.camera();
        for x in [KEYBOARD_X * self.mouse_sign - half, KEYBOARD_X * self.mouse_sign + half] {
            for y in [0.0, KEY_TOP_Y] {
                let p = DVec3::new(self.kb_scene.x + c * x - s * y, self.kb_scene.y + s * x + c * y, back_z);
                if cam.project_point3(p).y > -1.0 {
                    return false;
                }
            }
        }
        true
    }

    fn step_keyboard_scene(&mut self, t0: f64, until: f64, d: &mut KbData, now: f64, dt: f64) {
        if !self.show_keyboard {
            return;
        }
        let dir = self.mouse_sign;
        self.kb_paw.side = 1 - self.mouse_paw;
        let kb_out = KB_TIP_X - KEYBOARD_X - self.kb_half() - 0.1;
        if !d.started {
            d.started = true;
            let beats = push_beats(until - t0);
            (d.nudges, d.pause, d.first_at, d.strokes) = (beats.nudges, beats.pause_ms, beats.first_at, beats.strokes);
            // Where the pull back leaves it.
            d.base = d.strokes.last().map_or(0.0, |s| kb_out * s.to);
        }
        let since_start = now - t0;
        let cycle = KB_SLIDE_MS + KB_LIFT_MS + d.pause;
        let last_at = d.first_at + (d.nudges as f64 - 1.0) * cycle;
        let in_strokes = d.strokes.last().is_some_and(|s| since_start < s.at + s.ms + KB_LIFT_MS);
        if in_strokes || since_start < last_at + KB_PUSH_MS {
            let (at, slide_ms, travel);
            if in_strokes {
                // A long scene's stroke (partial push or pull back), landed, slid and lifted like a nudge. The paw lands
                // where the whole stroke stays in reach and moves with the keyboard.
                let mut k = 0;
                while k < d.strokes.len() - 1 && since_start >= d.strokes[k + 1].at - KB_LAND_MS {
                    k += 1;
                }
                let s = d.strokes[k];
                at = since_start - s.at;
                slide_ms = s.ms;
                let u = clamp(at / slide_ms, 0.0, 1.0);
                let from = kb_out * s.from;
                travel = from + kb_out * (s.to - s.from) * u * u * (3.0 - 2.0 * u);
                let reach = KB_REACH - (kb_out * (s.to - s.from)).max(0.0);
                d.paw_x = dir * (reach.min(KB_LAND_X + from) + travel - from);
            } else {
                // Nudge i: hover and land in the KB_LAND_MS before its start, slide (or push, the last one), lift, pause.
                let i = clamp(((since_start - d.first_at + KB_LAND_MS) / cycle).floor(), 0.0, d.nudges as f64 - 1.0);
                at = since_start - d.first_at - i * cycle;
                let is_last = i == d.nudges as f64 - 1.0;
                slide_ms = if is_last { KB_PUSH_MS } else { KB_SLIDE_MS };
                let u = clamp(at / slide_ms, 0.0, 1.0);
                travel = d.base + KB_NUDGE * i + if is_last { KB_PUSH * u * u } else { KB_NUDGE * u * u * (3.0 - 2.0 * u) };
                d.paw_x = dir * KB_REACH.min(KB_LAND_X + travel);
            }
            self.kb_scene.x = dir * travel;
            let hover = at < -KB_LAND_MS / 2.0 || at >= slide_ms;
            self.kb_paw.target = DVec3::new(d.paw_x, KB_LAND_Y + if hover { KB_HOVER_Y } else { 0.0 }, KB_LAND_Z - if hover { 0.1 } else { 0.0 });
            if at < -KB_LAND_MS {
                if since_start < KB_LOOK_MS {
                    self.scene_out.look = Some(self.kb_middle());
                } else {
                    self.scene_out.stare = true;
                }
            } else if at < slide_ms {
                self.kb_paw.speed = if at < 0.0 { 16.0 } else { 30.0 };
                self.scene_out.paw = Some(self.kb_paw);
                self.scene_out.look = Some(self.kb_paw.target);
            } else {
                if at < slide_ms + KB_LIFT_MS {
                    self.kb_paw.speed = 10.0;
                    self.scene_out.paw = Some(self.kb_paw);
                }
                self.scene_out.stare = true;
            }
            return;
        }
        let half = self.kb_half();
        if d.phase == KbPhase::Beats {
            d.phase = KbPhase::Slide;
            d.travel = d.base + KB_NUDGE * (d.nudges as f64 - 1.0) + KB_PUSH;
            d.v = 2.0 * KB_PUSH / (KB_PUSH_MS / 1000.0);
        }
        if since_start < last_at + KB_PUSH_MS + KB_LIFT_MS {
            self.kb_paw.target = DVec3::new(d.paw_x, KB_LAND_Y + KB_HOVER_Y, KB_LAND_Z - 0.1);
            self.kb_paw.speed = 10.0;
            self.scene_out.paw = Some(self.kb_paw);
        }
        match d.phase {
            KbPhase::Slide => {
                d.v = KB_CREEP.max(d.v - KB_FRICTION * dt);
                d.travel += d.v * dt;
                self.kb_scene.x = dir * d.travel;
                if KEYBOARD_X + half + d.travel >= KB_TIP_X {
                    d.phase = KbPhase::Tip;
                    d.pivot = KEYBOARD_X + half + d.travel - KB_PIVOT_IN;
                    d.angle = 0.0;
                    d.spin = 0.0;
                }
            }
            KbPhase::Tip => {
                // Rolls over the desk edge (world x = dir * pivot, y = 0) while it keeps sliding across it.
                let from = self.kb_middle();
                d.travel += d.v * dt;
                d.spin += KB_TIP_ACCEL * dt;
                d.angle += d.spin * dt;
                self.kb_scene.tilt = -dir * d.angle;
                let on_edge = dir * (d.pivot - d.travel);
                self.kb_scene.x = dir * d.pivot - self.kb_scene.tilt.cos() * on_edge;
                self.kb_scene.y = -self.kb_scene.tilt.sin() * on_edge;
                if d.angle >= KB_TIP_FREE {
                    let m = self.kb_middle();
                    d.phase = KbPhase::Fall;
                    d.cx = m.x;
                    d.cy = m.y;
                    d.vx = (m.x - from.x) / dt.max(0.001);
                    d.vy = (m.y - from.y) / dt.max(0.001);
                }
            }
            KbPhase::Fall => {
                d.vy -= KB_GRAVITY * dt;
                d.cx += d.vx * dt;
                d.cy += d.vy * dt;
                d.angle += d.spin * dt;
                self.kb_scene.tilt = -dir * d.angle;
                let (c, s, x) = (self.kb_scene.tilt.cos(), self.kb_scene.tilt.sin(), KEYBOARD_X * dir);
                self.kb_scene.x = d.cx - (c * x - s * KB_MID_Y);
                self.kb_scene.y = d.cy - (s * x + c * KB_MID_Y);
                if self.kb_below_frame() {
                    self.nodes[self.keyboard].visible = false;
                    self.kb_away = true;
                    d.phase = KbPhase::Gone;
                    d.gone_at = now;
                    d.look_x = clamp(d.cx, -2.0, 2.0);
                }
            }
            KbPhase::Beats | KbPhase::Gone => {}
        }
        if d.phase != KbPhase::Gone {
            self.scene_out.look = Some(self.kb_middle());
        } else if now - d.gone_at < KB_PEER_MS {
            self.scene_out.look = Some(DVec3::new(d.look_x, -0.8, self.nodes[self.keyboard_base].pos.z));
            self.scene_out.crouch = KB_PEER_CROUCH;
        } else if now - d.gone_at < KB_PEER_MS + KB_BACK_MS {
            if !d.blinked {
                d.blinked = true;
                self.blink_until = now + 500.0;
                self.blink_at = self.blink_at.max(now + 600.0);
            }
            self.scene_out.stare = true;
        }
    }

    /// bfPerchPoint: spot 0 and 1 are the left and right ear tips, 2 the nose.
    fn bf_perch_point(&self, spot: usize) -> DVec3 {
        if spot < 2 {
            self.world_now(self.ear_pivots[spot]).transform_point3(DVec3::new(0.0, BF_EAR_TIP_Y, 0.0))
        } else {
            self.world_now(self.head).transform_point3(BF_NOSE)
        }
    }

    fn step_butterfly(&mut self, t0: f64, until: f64, d: &mut BfData, now: f64, dt: f64) {
        if d.flight.is_none() {
            let head = self.world_now(self.head).w_axis.truncate();
            let size = HEAD_SIZE;
            let (y0, y1) = (head.y + BF_BOX_Y0 * size, head.y + BF_BOX_Y1 * size);
            let (z0, z1) = (head.z + BF_BOX_Z0 * size, head.z + BF_BOX_Z1 * size);
            // The frame edge at the box's far side, where the frame is widest; the camera sits on x = 0.
            let cam = self.camera();
            let edge = cam.project_point3(DVec3::new(0.0, (y0 + y1) / 2.0, z0));
            let edge_x = cam.inverse().project_point3(DVec3::new(1.0, edge.y, edge.z)).x.abs();
            let bx = BfBox {
                x0: (head.x - BF_BOX_X * size).max(BF_EDGE_IN - edge_x),
                x1: (head.x + BF_BOX_X * size).min(edge_x - BF_EDGE_IN),
                y0,
                y1,
                z0,
                z1,
            };
            self.nodes[self.bf_mesh.group].visible = true;
            let side = if self.rng.range(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
            d.flight = Some(Flight::new(&mut self.rng, bx, side, edge_x + BF_OUT));
            d.head_x = head.x;
            d.next_swat = now + self.rand(BF_SWAT_MIN_MS, BF_SWAT_MAX_MS);
            d.land_at = t0 + (until - t0) * self.rand(BF_LAND_FROM, BF_LAND_TO);
            d.spot = (self.rand(0.0, 1.0) * 3.0).floor() as usize;
            d.perch_ms = self.rand(BF_PERCH_MIN_MS, BF_PERCH_MAX_MS);
        }
        let mut f = d.flight.take().unwrap();
        if !d.left && now >= until - BF_LEAVE_MS {
            d.left = true;
            f.leave();
        } else if !d.landed && d.swat_at == 0.0 && f.mode == FlightMode::Wander && now >= d.land_at {
            d.landed = true;
            f.land(self.bf_perch_point(d.spot));
        }
        if f.mode == FlightMode::Land || f.mode == FlightMode::Perch {
            f.target = Some(self.bf_perch_point(d.spot));
        }
        f.step(dt, &mut self.rng);
        if f.mode == FlightMode::Perch {
            if d.perched_at == 0.0 {
                d.perched_at = now;
            }
            if d.spot == 2 {
                self.scene_out.cross_eyes = 1.0;
            }
            if now - d.perched_at >= d.perch_ms {
                self.ear_tw = now + 420.0;
                f.dodge(d.head_x, &mut self.rng);
                // No swat the moment it takes off: the overdue timer would fire at once.
                d.next_swat = now + self.rand(BF_SWAT_MIN_MS, BF_SWAT_MAX_MS);
            }
        }
        if d.swat_at != 0.0 {
            let since_swat = now - d.swat_at;
            if since_swat < BF_CROUCH_MS {
                self.scene_out.crouch = BF_CROUCH;
            } else if since_swat < BF_CROUCH_MS + BF_SWAT_MS {
                // The paw follows it until it dodges, then swipes through the spot it left.
                let paw_pos = self.legs[self.bf_paw.side].pos;
                if !d.dodged {
                    self.bf_paw.target = bf_reach(f.pos);
                    if f.mode == FlightMode::Wander && paw_pos.distance(f.pos) < BF_DODGE_NEAR {
                        d.dodged = true;
                        f.dodge(paw_pos.x, &mut self.rng);
                    }
                }
                self.scene_out.paw = Some(self.bf_paw);
            } else {
                d.swat_at = 0.0;
                d.next_swat = now + self.rand(BF_SWAT_MIN_MS, BF_SWAT_MAX_MS);
            }
        } else if f.mode == FlightMode::Wander && now >= d.next_swat && {
            self.bf_paw.target = bf_reach(f.pos);
            self.bf_paw.target.distance(f.pos) < BF_IN_REACH
        } {
            d.swat_at = now;
            d.dodged = false;
            self.bf_paw.side = if f.pos.x > 0.0 { R } else { L };
        }
        let group = &mut self.nodes[self.bf_mesh.group];
        group.pos = f.pos;
        if f.vel.x != 0.0 || f.vel.z != 0.0 {
            group.rot.y = f.vel.x.atan2(f.vel.z);
        }
        self.flap(now, f.mode == FlightMode::Perch);
        if f.done && d.done_at == 0.0 {
            d.done_at = now;
        }
        if !f.done || now - d.done_at < BF_EXIT_LOOK_MS {
            self.scene_out.look = Some(f.pos);
            self.scene_out.pupil = BF_PUPIL;
        }
        d.flight = Some(f);
    }
}
