//! Body, feet and tail: breathing, lean (the body shear) and tail sway.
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

    /// Tail: posed once (asleep or a tail key press would move it), swayed by rotation.
    pub(super) fn build_tail(&mut self, cat_group: usize, fur: DVec3) {
        let tail_mesh = self.mesh(tube_mesh());
        let curve = CatmullRom {
            points: vec![DVec3::new(0.3, 0.36, -0.75), DVec3::new(0.82, 0.2, -0.64), DVec3::new(1.16, 0.3, -0.5), DVec3::new(1.3, 0.58, -0.42), DVec3::new(1.46, 0.8, -0.37), DVec3::new(1.66, 0.87, -0.35)],
            kind: CrKind::CatmullRom,
            tension: 0.5,
        };
        update_tube(&mut Arc::make_mut(&mut self.meshes[tail_mesh]).positions, &curve, &|t| TAIL_THICK * 0.16 * (1.0 + (1.0 - smoothstep(0.0, 0.16, t)).powi(2) * 0.7), DVec3::Z);
        self.tail = self.part(Some(cat_group), tail_mesh, fur, Side::Front);
        self.name("tailMesh", self.tail);
        self.part_mut(self.tail).order = 1;
    }

    /// Breathing, forward lean and side shear, tail sway. Returns (breath, shear_x, shear_z).
    pub(super) fn animate_body(&mut self, st: &Step) -> (f64, f64, f64) {
        let Step { now, dt, is_typing, paws_up, mouse_focus, .. } = *st;
        let damp = |speed: f64| 1.0 - (-dt * speed).exp();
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

        (breath, shear_x, shear_z)
    }
}
