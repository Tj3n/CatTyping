//! Body, feet and tail: breathing, the loaf and crouch, lean (the body shear), the tail's curl and sway.
use super::*;

impl Cat3d {
    /// The cat: body shear > body, and the back feet. Returns the cat group node.
    pub(super) fn build_body(&mut self, ellipsoid: usize, fur: DVec3, line: DVec3, patch: DVec3) -> usize {
        let cat_group = self.node(None, DVec3::new(0.0, 0.0, 0.08));
        self.name("catGroup", cat_group);
        self.body_shear = self.node(Some(cat_group), DVec3::ZERO);
        self.name("bodyShearGroup", self.body_shear);
        self.nodes[self.body_shear].matrix = Some(DMat4::IDENTITY);
        self.body = self.node(Some(self.body_shear), DVec3::ZERO);
        self.name("bodyGroup", self.body);
        let shape = BodyShape::new(NECK_W, SHOULDER_W);
        let body_mesh = self.mesh(parametric(|a, h| shape.surface(a, h), 56, 44));
        let body_part = self.part(Some(self.body), body_mesh, fur, Side::Double);
        self.name("bodyMesh", body_part);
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
        cat_group
    }

    /// Tail: posed by pose_tail when it sleeps or flicks, swayed by rotation.
    pub(super) fn build_tail(&mut self, cat_group: usize, fur: DVec3) {
        let tail_mesh = self.mesh(tube_mesh());
        let curve = CatmullRom { points: TAIL_UP.to_vec(), kind: CrKind::CatmullRom, tension: 0.5 };
        update_tube(&mut Arc::make_mut(&mut self.meshes[tail_mesh]).positions, &curve, &tail_radius, DVec3::Z);
        self.tail = self.part(Some(cat_group), tail_mesh, fur, Side::Front);
        self.name("tailMesh", self.tail);
        self.part_mut(self.tail).order = 1;
    }

    /// The boop's sneeze, breathing, the wake bounce, the act flags, the loaf and crouch, the body's lean and the
    /// tail: animateFrame from the sneeze to the tail.
    pub(super) fn animate_body(&mut self, st: &mut Step) {
        let Step { now, dt, asleep, is_typing, paws_up, mouse_focus, mood_now, excitement, glass_upright, .. } = *st;
        let damp = |speed: f64| 1.0 - (-dt * speed).exp();
        // Boop: a sneeze at 900 ms jerks the head, squashes the body, shuts the eyes and twitches the ears.
        let boop_ms = if mood_now == Some(Mood::Boop) { now - self.mood_at } else { -1.0 };
        if boop_ms >= 900.0 && !self.sneezed {
            self.sneezed = true;
            self.blink_until = now + 150.0;
            if !self.reduced_motion {
                self.thump = 2.5;
                self.thump_side = 0.0;
                self.ear_tw = now + 420.0;
            }
        }
        let sneeze_t = (boop_ms - 900.0) / 280.0;
        st.sneeze = if self.reduced_motion || !(0.0..1.0).contains(&sneeze_t) { 0.0 } else { (PI * sneeze_t.sqrt()).sin() };
        st.wobble = if self.reduced_motion { 0.0 } else { self.dizzy_amt };
        self.phase += dt * if asleep { 0.9 } else { 1.7 + (self.rate * 0.14).min(1.4) };
        let breath = if self.reduced_motion { 0.0 } else { self.phase.sin() };
        let bounce_progress = (now - self.bounce_at) / 420.0;
        let bounce = if bounce_progress < 1.0 { (PI * bounce_progress).sin() } else { 0.0 };
        let paw_reach_x = [L, R].iter().map(|&s| if self.legs[s].pos.z > 0.86 { self.legs[s].pos.x - PAW_REST[s].x } else { 0.0 }).sum::<f64>();
        let act = self.act;
        let (stretching, licking, yawning) = (act == Some(ModelAct::Stretch), act == Some(ModelAct::Lick), act == Some(ModelAct::Yawn));
        let (tail_flick, pouncing) = (act == Some(ModelAct::Tail), act == Some(ModelAct::Pounce));
        let act_remaining = self.act_until - now;
        let yawn_open = if yawning { (clamp(1.0 - act_remaining / 1900.0, 0.0, 1.0) * PI).sin().powf(0.7) } else { 0.0 };
        let crouch = pouncing && act_remaining > 520.0;
        st.swat = pouncing && act_remaining <= 520.0 && act_remaining > 120.0;
        if pouncing && act_remaining <= 520.0 && !self.pounced {
            self.pounced = true;
            self.bounce_at = now;
        }
        if !pouncing {
            self.pounced = false;
        }
        // A sleeping cat settles into a loaf and gets up on waking.
        self.loaf += (if asleep && !self.reduced_motion { 1.0 } else { 0.0 } - self.loaf) * damp(if asleep { 1.5 } else { 6.0 });
        self.low += (if stretching { 1.0 } else if crouch { 0.55 } else { 0.0 } - self.low) * damp(if crouch { 9.0 } else { 5.0 });
        let loaf = if self.loaf < 0.003 { 0.0 } else { self.loaf };
        let height_scale = 1.0 - loaf * 0.4 - self.low * 0.16;
        self.nodes[self.body].scale = DVec3::new(
            BODY_W * (1.0 + loaf * 0.14 + breath * (0.012 + loaf * 0.012) - bounce * 0.03),
            BODY_H * height_scale * (1.0 + breath * 0.012 + bounce * 0.05 - self.thump * (0.012 + excitement * 0.02)),
            1.0 + loaf * 0.1 + breath * 0.02,
        );
        let mut max_tap_z: f64 = 0.0;
        for l in &self.legs {
            if l.held || now - l.tap_at < 260.0 {
                max_tap_z = max_tap_z.max(l.to.z);
            }
        }
        if max_tap_z != 0.0 {
            self.fwd_goal = clamp(0.14 + (max_tap_z - Z0) * 0.32, 0.14, 0.42);
        }
        let fwd_target = if asleep || glass_upright { 0.0 } else if mouse_focus { 0.2 } else if paws_up { self.fwd_goal } else { 0.0 };
        self.fwd += (fwd_target - self.fwd) * damp(7.0);
        self.sx += (clamp(paw_reach_x * 0.13, -0.2, 0.2) - MOUSE_SIGN * self.mouse_lean * 0.24 - self.sx) * damp(9.0);
        let shear_x = self.sx + self.thump * self.thump_side * 0.012 + if crouch { (now / 55.0).sin() * 0.02 } else { 0.0 };
        let shear_z = self.fwd;
        self.nodes[self.body_shear].matrix = Some(DMat4::from_cols_array(&[
            1.0, 0.0, 0.0, 0.0,
            shear_x, 1.0 - shear_z * shear_z * 0.35, shear_z, 0.0,
            0.0, 0.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 1.0,
        ]));
        self.tail_down += (if asleep { 1.0 } else { 0.0 } - self.tail_down) * damp(2.6);
        let down = if self.tail_down < 0.003 { 0.0 } else if self.tail_down > 0.997 { 1.0 } else { self.tail_down };
        let sway = if tail_flick {
            (now / 85.0).sin() * (clamp(1.0 - act_remaining / 1400.0, 0.0, 1.0) * PI).sin()
        } else if crouch {
            (now / 60.0).sin() * 0.5
        } else if !is_typing {
            (now / 120.0).sin() * 0.6 * excitement
        } else {
            0.0
        };
        self.pose_tail(down, sway);
        self.nodes[self.tail].rot.z = (now / 900.0).sin() * 0.05 * (1.0 - self.tail_down)
            + if is_typing { (now / (160.0 - excitement * 70.0)).sin() * (0.02 + excitement * 0.07) } else { 0.0 };
        st.breath = breath;
        st.bounce = bounce;
        (st.stretching, st.licking, st.yawning, st.pouncing) = (stretching, licking, yawning, pouncing);
        st.yawn_open = yawn_open;
        st.crouch = crouch;
        st.loaf = loaf;
        st.height_scale = height_scale;
        st.shear_x = shear_x;
        st.shear_z = shear_z;
    }

    /// poseTail without a key to reach: up to the sleeping curl by `down`, the tip swung by `sway`.
    fn pose_tail(&mut self, down: f64, sway: f64) {
        if (down - self.tail_last.0).abs() < 0.002 && (sway - self.tail_last.1).abs() < 0.002 {
            return;
        }
        self.tail_last = (down, sway);
        let down_ease = down * down * (3.0 - down * 2.0);
        let points = (0..6).map(|i| {
            let mut p = TAIL_UP[i].lerp(TAIL_DOWN[i], down_ease);
            let tip = ((i as f64 - 3.0) / 2.0).max(0.0);
            p.x += sway * 0.22 * tip * tip;
            p.y += sway.abs() * 0.05 * tip;
            p
        }).collect();
        let curve = CatmullRom { points, kind: CrKind::CatmullRom, tension: 0.5 };
        let mesh = self.part_mut(self.tail).mesh;
        update_tube(&mut Arc::make_mut(&mut self.meshes[mesh]).positions, &curve, &tail_radius, DVec3::Z);
        self.moved(mesh);
    }
}

const TAIL_UP: [DVec3; 6] = [DVec3::new(0.3, 0.36, -0.75), DVec3::new(0.82, 0.2, -0.64), DVec3::new(1.16, 0.3, -0.5), DVec3::new(1.3, 0.58, -0.42), DVec3::new(1.46, 0.8, -0.37), DVec3::new(1.66, 0.87, -0.35)];
const TAIL_DOWN: [DVec3; 6] = [DVec3::new(0.3, 0.36, -0.75), DVec3::new(0.84, 0.15, -0.62), DVec3::new(1.22, 0.12, -0.42), DVec3::new(1.44, 0.12, -0.1), DVec3::new(1.46, 0.12, 0.26), DVec3::new(1.3, 0.12, 0.52)];

fn tail_radius(t: f64) -> f64 {
    TAIL_THICK * 0.16 * (1.0 + (1.0 - smoothstep(0.0, 0.16, t)).powi(2) * 0.7)
}
