//! Head, ears and whiskers; gaze, turn, nod, ear twitch and blinks.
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
                self.part(Some(pivot), a, hex("#f4f4ee"), Side::Front);
                self.part(Some(pivot), b, line, Side::Front);
            }
        }
    }

    /// Head pose and gaze from typing, the mouse and the pointer; ear twitch; blinks; eyes.
    pub(super) fn animate_head(&mut self, st: &Step) {
        let Step { now, raw_dt, dt, is_typing, mouse_focus, breath, shear_x, shear_z, .. } = *st;
        let damp = |speed: f64| 1.0 - (-dt * speed).exp();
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

    }
}
