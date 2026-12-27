//! Body, feet and tail: breathing, the loaf and crouch, lean (the body shear), the tail's curl and sway.
use super::tail::{TailPoints, TAIL_POSES};
use super::*;

impl Cat3d {
    /// The cat: body shear > body, and the back feet. Returns the cat group node.
    pub(super) fn build_body(&mut self, ellipsoid: usize, fur: DVec3, line: DVec3, patch: DVec3) -> usize {
        let cat_group = self.node(None, DVec3::new(0.0, 0.0, CAT_Z));
        self.name("catGroup", cat_group);
        self.body_shear = self.node(Some(cat_group), DVec3::ZERO);
        self.name("bodyShearGroup", self.body_shear);
        self.nodes[self.body_shear].matrix = Some(DMat4::IDENTITY);
        self.body = self.node(Some(self.body_shear), DVec3::ZERO);
        self.name("bodyGroup", self.body);
        let shape = BodyShape::new(NECK_W, SHOULDER_W);
        let mut body_geometry = parametric(|a, h| shape.surface(a, h), 56, 44);
        body_geometry.uvs = uv::parametric_uvs(56, 44);
        // K63: the chest collider: the box round the body's vertices from 0.55 of its height up, as an ellipsoid.
        let top = body_geometry.positions.iter().map(|p| p[1] as f64).fold(f64::MIN, f64::max);
        let (lo, hi) = body_geometry.positions.iter().map(|p| DVec3::from(p.map(f64::from))).filter(|p| p.y >= 0.55 * top)
            .fold((DVec3::MAX, DVec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
        self.chest_fit = DMat4::from_translation((lo + hi) / 2.0) * DMat4::from_scale((hi - lo) / 2.0);
        // K104: the hips, the box round the vertices below that, as an ellipsoid centred on the box's floor and 0.8 of
        // the body's height tall, so it covers the wide bottom: with the chest, what hides effects behind the body.
        let (lo, hi) = body_geometry.positions.iter().map(|p| DVec3::from(p.map(f64::from))).filter(|p| p.y <= 0.55 * top)
            .fold((DVec3::MAX, DVec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
        let half = (hi - lo) / 2.0;
        self.hips_fit = DMat4::from_translation(DVec3::new(lo.x + half.x, lo.y, lo.z + half.z)) * DMat4::from_scale(DVec3::new(half.x, 0.8 * (top - lo.y), half.z));
        let body_mesh = self.mesh(body_geometry);
        let body_part = self.part(Some(self.body), body_mesh, fur, Side::Double);
        self.looks.body_mesh = self.name("bodyMesh", body_part);
        // The chest patch: no coat shows it (apply_coat hides it).
        let chest = self.part(Some(self.body), ellipsoid, patch, Side::Front);
        self.nodes[chest].pos = DVec3::new(0.0, 1.22, 0.4);
        self.nodes[chest].scale = DVec3::new(0.3, 0.5, 0.16);
        self.part_mut(chest).mat = looks::Mat::Patch;
        self.looks.patches[0] = self.name("chestPatch", chest);
        for (i, sign) in [-1.0, 1.0].into_iter().enumerate() {
            let foot = self.node(Some(cat_group), DVec3::new(sign * 0.6 * BODY_W, 0.1, 0.25));
            self.nodes[foot].scale = DVec3::splat(FOOT_SIZE);
            let o = self.part(Some(foot), ellipsoid, line, Side::Back);
            self.nodes[o].pos = DVec3::new(0.0, -0.012, 0.022);
            self.nodes[o].scale = DVec3::new(0.216, 0.118, 0.325);
            let f = self.part(Some(foot), ellipsoid, patch, Side::Front);
            self.nodes[f].scale = DVec3::new(0.2, 0.11, 0.31);
            self.part_mut(f).order = 1;
            self.part_mut(o).mat = looks::Mat::Line;
            self.part_mut(f).mat = looks::Mat::Paw;
            if i == 0 {
                self.name("looks.feet[0]", o);
                self.name("looks.feet[1]", f);
            }
        }
        // The collar plane (PlaneGeometry translated so its origin is the strap centre), mapped with the collar canvas;
        // hidden until a collar is set. Its raycast is a no-op.
        let collar_mesh = self.mesh(uv::plane(160.0 * COLLAR_UNIT, 90.0 * COLLAR_UNIT, (14.0 - 45.0) * COLLAR_UNIT));
        self.collar = self.part(Some(cat_group), collar_mesh, DVec3::ONE, Side::Front);
        self.nodes[self.collar].visible = false;
        let p = self.part_mut(self.collar);
        *p = p.decal(textures::TEX_COLLAR);
        p.raycast = false;
        self.name("collarMesh", self.collar);
        cat_group
    }

    /// Tail: posed by pose_tail when it sleeps or flicks, swayed by rotation.
    pub(super) fn build_tail(&mut self, cat_group: usize, fur: DVec3) {
        let tail_mesh = self.mesh(MeshData { uvs: uv::tube_uvs(), ..tube_mesh() });
        let curve = CatmullRom { points: self.tail_points(0.0).to_vec(), kind: CrKind::CatmullRom, tension: 0.5 };
        self.tail_ribbon.points.clone_from(&curve.points);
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
        // The party's hop (K118) is last frame's, as the scene's crouch below.
        let bounce = if bounce_progress < 1.0 { (PI * bounce_progress).sin() } else { self.scene_out.bop };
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
        // The scene's crouch is last frame's: scene_out is filled further down.
        self.low += (if stretching { 1.0 } else if crouch { 0.55 } else { self.scene_out.crouch } - self.low) * damp(if crouch { 9.0 } else { 5.0 });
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
        let fwd_target = if asleep || glass_upright { 0.0 } else if mouse_focus { 0.2 } else if paws_up { self.fwd_goal } else { self.scene_out.forward };
        self.fwd += (fwd_target - self.fwd) * damp(7.0);
        self.sx += (clamp(paw_reach_x * 0.13, -0.2, 0.2) - self.mouse_sign * self.mouse_lean * 0.24 - self.sx) * damp(9.0);
        let shear_x = self.sx + self.scene_out.lean + self.thump * self.thump_side * 0.012 + if crouch { (now / 55.0).sin() * 0.02 } else { 0.0 };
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
        let reach_goal = if self.tail_tap.held || now - self.tail_tap.released_at < TAIL_LINGER_MS { 1.0 } else { 0.0 };
        self.tail_reach += (reach_goal - self.tail_reach) * damp(if reach_goal > 0.0 { 24.0 } else { 6.0 });
        let reach = if self.tail_reach < 0.003 { 0.0 } else if self.tail_reach > 0.997 { 1.0 } else { self.tail_reach };
        let since_tap = now - self.tail_tap.tap_at;
        if since_tap < PAW_STROKE_MS {
            let tap = &mut self.tail_tap;
            tap.pos = tap.from.lerp(tap.to, 1.0 - (1.0 - (since_tap / 60.0).min(1.0)).powi(3));
            tap.pos.y += TAIL_LIFT * if since_tap < PAW_RISE_MS { since_tap / PAW_RISE_MS } else { 1.0 - ((since_tap - PAW_RISE_MS) / PAW_FALL_MS).powi(2) };
        } else {
            if !self.tail_tap.landed {
                self.land_paw(T, now);
            }
            self.tail_tap.pos = self.tail_tap.to;
        }
        let base = self.tail_points(now);
        self.pose_tail(base, down, sway, reach, self.tail_tap.pos);
        self.nodes[self.tail].rot.z = ((now / 900.0).sin() * 0.05 * (1.0 - self.tail_down)
            + if is_typing { (now / (160.0 - excitement * 70.0)).sin() * (0.02 + excitement * 0.07) } else { 0.0 })
            * (1.0 - reach);
        st.breath = breath;
        st.bounce = bounce;
        (st.stretching, st.licking, st.yawning, st.pouncing) = (stretching, licking, yawning, pouncing);
        st.yawn_open = yawn_open;
        // K59: the meow opens the mouth quickly, holds it, and shuts it as the mood (and the sound) ends.
        st.meow_open = if mood_now == Some(Mood::Meow) {
            let p = clamp((now - self.mood_at) / (self.mood_until - self.mood_at).max(1.0), 0.0, 1.0);
            smoothstep(0.0, 0.15, p) * (1.0 - smoothstep(0.65, 1.0, p))
        } else {
            0.0
        };
        st.crouch = crouch;
        st.loaf = loaf;
        st.height_scale = height_scale;
        st.shear_x = shear_x;
        st.shear_z = shear_z;
    }

    /// poseTail: from the awake pose `base` to the sleeping curl by `down`, the tip swung by `sway`, and by `reach` over the board's front
    /// edge onto the key at `target`.
    fn pose_tail(&mut self, base: TailPoints, down: f64, sway: f64, reach: f64, target: DVec3) {
        let (last_base, last_down, last_sway, last_reach, last_target) = self.tail_last;
        if base == last_base && (down - last_down).abs() < 0.002 && (sway - last_sway).abs() < 0.002 && (reach - last_reach).abs() < 0.002 && target.distance_squared(last_target) < 0.000001 {
            return;
        }
        self.tail_last = (base, down, sway, reach, target);
        // Hip (fixed), out past the +x flank, along it, up over the board's front edge, onto the key.
        let flank = DVec3::new(lerp(1.34, target.x, 0.3), 0.38, 0.45);
        let arch = DVec3::new(lerp(flank.x, target.x, 0.5), (target.y + 0.1).max(0.55), lerp(flank.z, target.z, 0.5));
        let swing = TAIL_POSES[self.tail_move.pose].swing;
        let reach_points = [base[0], DVec3::new(0.84, 0.2, -0.62), DVec3::new(1.28, 0.26, -0.36), flank, arch, target];
        let down_ease = down * down * (3.0 - down * 2.0);
        let reach_ease = reach * reach * (3.0 - reach * 2.0);
        let points = (0..6).map(|i| {
            let mut p = base[i].lerp(TAIL_DOWN[i], down_ease);
            let tip = ((i as f64 - 3.0) / 2.0).max(0.0);
            p += swing * (sway * 0.22 * tip * tip);
            p.y = (p.y + sway.abs() * 0.05 * tip).max(0.12);
            if reach_ease > 0.0 {
                p = p.lerp(reach_points[i], reach_ease);
            }
            p
        }).collect();
        let curve = CatmullRom { points, kind: CrKind::CatmullRom, tension: 0.5 };
        let mesh = self.part_mut(self.tail).mesh;
        update_tube(&mut Arc::make_mut(&mut self.meshes[mesh]).positions, &curve, &tail_radius, DVec3::Z);
        self.moved(mesh);
        self.tail_ribbon.points = curve.points;
        self.tail_ribbon.stale = true;
    }
}

const TAIL_DOWN: [DVec3; 6] = [DVec3::new(0.3, 0.36, -0.75), DVec3::new(0.84, 0.15, -0.62), DVec3::new(1.22, 0.12, -0.42), DVec3::new(1.44, 0.12, -0.1), DVec3::new(1.46, 0.12, 0.26), DVec3::new(1.3, 0.12, 0.52)];

pub(super) fn tail_radius(t: f64) -> f64 {
    TAIL_THICK * 0.16 * (1.0 + (1.0 - smoothstep(0.0, 0.16, t)).powi(2) * 0.7)
}
