//! Head, ears and whiskers; acts, gaze, turn, nod, tilt, the pounce, ear twitch and blinks.
use super::*;

impl Cat3d {
    /// Head shear > head, skull and ears. Returns the head node, the parent of the face.
    pub(super) fn build_head(&mut self, ellipsoid: usize, fur: DVec3) -> Option<usize> {
        self.head_shear = self.node(Some(self.body_shear), DVec3::ZERO);
        self.nodes[self.head_shear].matrix = Some(DMat4::IDENTITY);
        self.name("headShearGroup", self.head_shear);
        self.head = self.node(Some(self.head_shear), DVec3::new(0.0, 2.3, 0.1));
        self.name("headGroup", self.head);
        self.nodes[self.head].scale = DVec3::new(HEAD_SIZE * HEAD_W, HEAD_SIZE * HEAD_H, HEAD_SIZE);
        let hg = Some(self.head);
        let skull = self.part(hg, ellipsoid, fur, Side::Front);
        self.nodes[skull].scale = DVec3::from_array(HEAD_RADII);
        self.looks.skull = self.name("looks.head", skull);
        self.tongue = self.part(hg, ellipsoid, hex("#f08a98"), Side::Front);
        self.nodes[self.tongue].pos = DVec3::new(0.02, -0.36, 0.6);
        self.nodes[self.tongue].scale = DVec3::new(0.06, 0.085, 0.04);
        self.nodes[self.tongue].visible = false;
        self.name("tongue", self.tongue);
        // The chin patch: no coat shows it (apply_coat hides it).
        let chin = self.part(hg, ellipsoid, fur, Side::Front);
        self.nodes[chin].pos = DVec3::new(0.0, -0.4, 0.5);
        self.nodes[chin].scale = DVec3::new(0.13, 0.08, 0.1);
        self.part_mut(chin).mat = looks::Mat::Patch;
        self.looks.patches[1] = self.name("chinPatch", chin);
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
            self.part_mut(o).mat = looks::Mat::Ear;
            let n = self.part(Some(pivot), inner, hex("#e6aca0"), Side::Double);
            self.part_mut(n).order = 3;
            self.part_mut(n).mat = looks::Mat::Inner;
            self.name(format!("looks.ears[{i}]"), o);
            self.name(format!("looks.inner[{i}]"), n);
            self.ear_pivots[i] = pivot;
            self.name(format!("earPivots[{i}]"), pivot);
        }
        hg
    }

    /// Whiskers: two tubes each, inner and outer colour.
    pub(super) fn build_whiskers(&mut self, hg: Option<usize>, line: DVec3) {
        for (k, s) in [-1.0, 1.0].into_iter().enumerate() {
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
                self.name(format!("whiskers[{}].pivot", k * 3 + i), pivot);
                let inner = self.part(Some(pivot), a, hex("#f4f4ee"), Side::Front);
                self.part_mut(inner).mat = looks::Mat::Whisker;
                let outer = self.part(Some(pivot), b, line, Side::Front);
                self.part_mut(outer).mat = looks::Mat::WhiskerOut;
                if k * 3 + i == 0 {
                    self.name("looks.whisker[0]", inner);
                    self.name("looks.whisker[1]", outer);
                }
            }
        }
    }

    /// Happy and idle, the stretch after waking, the end of an act.
    pub(super) fn step_acts(&mut self, st: &mut Step) {
        let Step { now, asleep, is_typing, mouse_focus, mood_now, .. } = *st;
        st.happy = now < self.clock.happy_until();
        // As in 2D, a mood (cross, boop, dizzy, chin) ends a running idle act and starts none.
        st.is_idle = !is_typing && !asleep && !st.happy && !mouse_focus && mood_now.is_none() && self.eyes_now(now).is_none();
        // K104: the robot scene's open mouth shuts at once as the scene ends (input finds it shut, not a frame late).
        let scene_mouth = self.scene_out.mouth.max(self.scene_out.yawn);
        self.step_scene(st);
        self.step_groove(st);
        self.step_music_box(st);
        if scene_mouth > 0.04 && self.scene_out.mouth.max(self.scene_out.yawn) <= 0.04 && st.yawn_open.max(st.meow_open * 0.6) <= 0.04 {
            self.nodes[self.mouth].visible = false;
            self.hide_roar();
        }
        // K134: a scene's yawn is the act's.
        st.yawning |= self.scene_out.yawn > 0.0;
        st.yawn_open = st.yawn_open.max(self.scene_out.yawn);
        let no_scene = self.scene.is_none();
        // A stretch once after waking, at the first idle moment within 10 s.
        if self.stretch_by != 0.0 && now >= self.stretch_by {
            self.stretch_by = 0.0;
        } else if self.stretch_by != 0.0 && st.is_idle && self.act.is_none() && no_scene && !self.secure && !self.reduced_motion {
            self.stretch_by = 0.0;
            self.act = Some(ModelAct::Stretch);
            self.act_until = now + 1700.0;
            self.next_act = now + self.rand(6000.0, 12000.0);
        }
        if self.auto_acts && st.is_idle && no_scene && !self.reduced_motion && now > self.next_act {
            // Stretch and tail stay last: privacy mode leaves them out.
            const IDLE_ACTS: [ModelAct; 11] = [
                ModelAct::LookL, ModelAct::LookR, ModelAct::Tilt, ModelAct::Ear, ModelAct::Ear, ModelAct::Lick,
                ModelAct::Lick, ModelAct::Stare, ModelAct::Stare, ModelAct::Stretch, ModelAct::Tail,
            ];
            let n = IDLE_ACTS.len() - if self.secure { 2 } else { 0 };
            let act = IDLE_ACTS[(self.rand(0.0, 1.0) * n as f64).floor() as usize];
            self.act = Some(act);
            self.act_until = now + act.ms();
            self.next_act = now + self.rand(6000.0, 14000.0);
        }
        if self.act.is_some() && (now > self.act_until || !st.is_idle) {
            self.act = None;
        }
        self.step_tail(st);
    }

    /// Head pose and gaze from typing, the mouse, the pointer, sleep, acts and moods; the pounce; ears; blinks; eyes.
    pub(super) fn animate_head(&mut self, st: &mut Step) {
        let Step { now, raw_dt, dt, asleep, is_typing, mouse_focus, mood_now, excitement, breath, bounce, loaf, shear_x, shear_z, .. } = *st;
        // K104: the robot scene's happy end looks happy without the happy state, which would end the scene.
        let happy = st.happy || self.scene_out.happy;
        let damp = |speed: f64| 1.0 - (-dt * speed).exp();
        let typing_hot = is_typing && now - self.last_key < 1000.0;
        let tracking = mouse_focus && self.pointer.is_some();
        let cam = self.camera();
        let head_world = if std::mem::take(&mut self.head_fresh) { self.world_now(self.head) } else { self.world[self.head] };
        let head_screen = cam.project_point3(head_world.w_axis.truncate());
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
        // The centered gaze, as the 2D cat had it: from the middle of the screen, straight at the pointer near the face.
        let look = match (self.screen_look, self.pointer) {
            (Some(s), Some(p)) => {
                let far = smoothstep(0.76, 1.64, (p.x - head_screen.x).hypot(p.y + head_screen.y));
                let y_gain = if s.y < 0.0 { 0.85 } else { 1.05 };
                look.lerp(soft_limit((s.x * 1.15).tanh(), (s.y * y_gain).tanh(), 0.8), far)
            }
            _ => look,
        };
        let pointer_near = match self.pointer {
            Some(p) if !asleep => 1.0 - smoothstep(0.25, 1.6, (p.x - head_screen.x).hypot(p.y + head_screen.y)),
            _ => 0.0,
        };
        let scene_look = self.scene_out.look.filter(|_| !asleep).map(|l| {
            let at = cam.project_point3(l);
            soft_limit((at.x - head_screen.x) * 2.2, (head_screen.y - at.y) * 2.2, 0.8)
        });
        // lastLookAt || 0 and sceneEndAt || 0: never before the model's start.
        let quiet_ms = now - self.last_mouse.max(self.last_key).max(self.last_look_at).max(self.scene_end_at).max(0.0);
        let act = self.act;
        let staring = !asleep && !is_typing && !happy && !self.clock.petting() && !mouse_focus
            && (act == Some(ModelAct::Stare) || self.scene_out.stare
                || self.scene.is_none() && (STARE_AFTER_MS..STARE_AFTER_MS + STARE_FOR_MS).contains(&quiet_ms));
        self.pupil += (if asleep { 1.0 } else if staring { 1.5 } else { 0.85 + pointer_near * 0.6 } - self.pupil) * damp(4.0);
        let pointer_idle = self.pointer.is_some() && !is_typing;
        let turn_goal = if asleep || staring {
            0.0
        } else if let Some(sl) = scene_look {
            sl.x * 0.4
        } else if tracking {
            look.x * 0.4
        } else if mouse_focus {
            self.mouse_sign * -0.36
        } else if typing_hot {
            if self.last_side == L { -0.3 } else { 0.3 }
        } else if act == Some(ModelAct::LookL) {
            -0.45
        } else if act == Some(ModelAct::LookR) {
            0.45
        } else if pointer_idle {
            look.x * 0.22
        } else {
            0.0
        };
        let eye_mood = self.eye_mood_pose(now);
        let nod_goal = if asleep {
            0.5
        } else if let Some((nod, _)) = eye_mood {
            nod
        } else if mood_now == Some(Mood::Chin) {
            -0.22
        } else if st.meow_open > 0.0 {
            st.meow_open * -0.2
        } else if staring {
            -0.03
        } else if st.yawning {
            st.yawn_open * -0.3
        } else if st.crouch {
            0.16
        } else if happy {
            -0.12
        } else if st.licking {
            0.34 + (now / 140.0).sin() * 0.09
        } else if st.stretching {
            -0.18
        } else if typing_hot {
            0.3
        } else if let Some(sl) = scene_look {
            clamp(sl.y * 0.4, -0.28, 0.4)
        } else if tracking {
            clamp(look.y * 0.4, -0.28, 0.4)
        } else if mouse_focus {
            0.22
        } else if pointer_idle {
            clamp(look.y * 0.2, -0.16, 0.2)
        } else {
            0.0
        };
        let tilt_goal = if asleep {
            0.16
        } else if let Some((_, tilt)) = eye_mood {
            tilt
        } else if st.licking {
            -0.12
        } else if act == Some(ModelAct::Tilt) {
            0.2
        } else if happy {
            self.pet_side.unwrap_or(-1.0) * 0.1 + (now / 330.0).sin() * 0.06
        } else {
            0.0
        };
        self.turn += (turn_goal - self.turn) * damp(7.0);
        self.nod += (nod_goal - self.nod) * damp(6.0);
        self.tilt += (tilt_goal - self.tilt) * damp(5.0);
        let wake = (now - if self.woke_at != 0.0 { self.woke_at } else { NEVER }) / 750.0;
        self.shake = if wake > 0.15 && wake < 1.0 { (wake * 26.0).sin() * 0.16 * (1.0 - wake) } else { 0.0 };
        let (thump, wobble) = (self.thump, st.wobble);
        let head = &mut self.nodes[self.head];
        head.rot = DVec3::new(
            self.nod - self.scene_out.recoil + excitement * 0.12 + thump * (0.05 + excitement * 0.05) + st.sneeze * 0.3,
            self.turn + self.shake + self.scene_out.shake + (now / 330.0).sin() * 0.12 * wobble,
            self.tilt + self.scene_out.sway + (now / 227.0).sin() * 0.2 * wobble,
        );
        head.pos.z = 0.1 - shear_z * 0.5 + loaf * 0.3;
        head.pos.y = (BODY_H * 2.3 + NECK) * (1.0 - loaf * 0.43 - self.low * 0.16) + breath * 0.018 + bounce * 0.09
            - if asleep { 0.14 } else { 0.0 }
            - thump * 0.02;
        head.pos.x = self.scene_out.reach.x;
        head.pos.y += self.scene_out.reach.y;
        head.pos.z += self.scene_out.reach.z;
        let head_y = head.pos.y;
        self.nodes[self.head_shear].matrix = Some(DMat4::from_cols_array(&[
            1.0, 0.0, 0.0, 0.0,
            -shear_x, 1.0, -shear_z, 0.0,
            0.0, 0.0, 1.0, 0.0,
            shear_x * head_y, 0.0, shear_z * head_y, 1.0,
        ]));
        if self.nodes[self.collar].visible {
            // At the strap's front on the body, leaning back to face the camera; in catGroup, so it takes the body
            // shear's move but not its skew. Lifted 10 canvas px so the bell and tag hang from the painted strap.
            // The strap's front on the body surface never moves; building its profiles each frame cost about 0.15 ms.
            static STRAP: std::sync::OnceLock<DVec3> = std::sync::OnceLock::new();
            let strap = *STRAP.get_or_init(|| BodyShape::new(NECK_W, SHOULDER_W).surface(0.25, COLLAR_BAND_T));
            let p = strap * self.nodes[self.body].scale;
            let p = self.nodes[self.body_shear].matrix.unwrap().transform_point3(p);
            let c = &mut self.nodes[self.collar];
            c.pos = DVec3::new(p.x, p.y + 10.0 * COLLAR_UNIT, p.z + 0.015);
            c.rot = DVec3::new(-0.34, 0.0, 0.0);
            // The sway is the neck's sideways position in canvas units: the tag lags behind when the neck moves.
            let sway = self.world_now(self.collar).w_axis.x / COLLAR_UNIT;
            self.paint_collar(dt, sway);
        }
        if pointer_near > 0.55 && !asleep && !self.reduced_motion && now > self.ear_at {
            self.ear_tw = now + 420.0;
            self.ear_at = now + self.rand(2500.0, 6000.0);
        }
        // A cursor near the head of an idle cat sets off a pounce, at most every 10 to 15 s.
        if pointer_near > 0.55 && st.is_idle && self.act.is_none() && self.scene.is_none() && !self.secure && !self.reduced_motion && now > self.pounce_at {
            self.act = Some(ModelAct::Pounce);
            self.act_until = now + 1400.0;
            self.pounce_at = now + self.rand(10000.0, 15000.0);
            self.next_act = self.next_act.max(self.act_until);
        }
        let twitch = if self.act == Some(ModelAct::Ear) {
            ((self.act_until - now) / 420.0 * TAU).sin() * 0.28
        } else if now < self.ear_tw {
            ((self.ear_tw - now) / 420.0 * TAU).sin() * 0.28
        } else {
            0.0
        };
        // Cross: airplane ears, each tipped outward.
        let ears = self.ear_pivots;
        self.nodes[ears[0]].rot.z = 0.24 + twitch + excitement * 0.35;
        self.nodes[ears[1]].rot.z = -0.24 - twitch * 0.5 - excitement * 0.35;
        self.nodes[ears[0]].rot.x = excitement * -0.32;
        self.nodes[ears[1]].rot.x = excitement * -0.32;
        if raw_dt > 0.4 {
            self.blink_until = 0.0;
            self.blink_at = now + self.rand(1500.0, 3000.0);
            if !asleep && !happy && !st.licking && !st.stretching {
                self.lid = 0.0;
            }
        }
        if now > self.blink_at {
            self.blink_until = now + 130.0;
            self.blink_at = now + self.rand(2600.0, 5600.0);
        }
        let shut = asleep || self.secure || (now < self.blink_until && mood_now != Some(Mood::Dizzy) && !self.eye_mood_unblinking(now)) || happy || st.licking || st.stretching || st.yawn_open > 0.25;
        // Happy arches the shut eyes (^ ^) and keeps the arch through a blink and while they open again; any other
        // reason to shut them (sleep, privacy, a lick, a stretch, a yawn) takes the plain curve.
        let plain_shut = asleep || self.secure || st.licking || st.stretching || st.yawn_open > 0.25;
        if happy && !plain_shut {
            self.happy_eyes = true;
        } else if plain_shut || self.lid < 0.02 {
            self.happy_eyes = false;
        }
        // K104: the robot scene lowers the lids (half down) or shuts them (a slow blink).
        let lid_goal = if shut { 1.0 } else { self.scene_out.lids };
        self.lid += (lid_goal - self.lid) * (1.0 - (-raw_dt * if lid_goal > self.lid { 34.0 } else { 16.0 }).exp());
        let gaze_goal = DVec2::new(
            lerp(if staring {
                0.0
            } else if let Some(sl) = scene_look {
                sl.x
            } else if tracking {
                look.x
            } else if mouse_focus {
                self.mouse_sign * -0.8
            } else if typing_hot {
                if self.last_side == L { -0.5 } else { 0.5 }
            } else if self.pointer.is_some() {
                look.x
            } else {
                0.0
            }, self.cross_side * 0.8, if self.scene.is_some() { 0.0 } else { excitement }),
            if staring {
                0.0
            } else if let Some(sl) = scene_look {
                sl.y
            } else if tracking {
                look.y
            } else if typing_hot || mouse_focus {
                1.0
            } else if self.pointer.is_some() {
                look.y
            } else {
                0.0
            },
        );
        self.gaze += (gaze_goal - self.gaze) * damp(9.0);
        let pupil_boost = (if typing_hot { 1.25 } else if st.pouncing { 1.9 } else { 1.0 }) * (1.0 - excitement * 0.3) * self.scene_out.pupil;
        if !self.reduced_motion && self.dizzy_amt > 0.004 {
            self.dizzy_phase = (self.dizzy_phase + dt * (7.2 + self.dizzy_amt * 3.6)) % TAU;
        }
        self.place_eyes(pupil_boost, excitement);
    }
}
