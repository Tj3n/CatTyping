//! The desk mouse: body, wheel, button covers; drift with pointer motion.
use super::*;

impl Cat3d {
    /// The desk mouse.
    pub(super) fn build_mouse(&mut self) {
        self.mouse_group = self.node(None, MOUSE_REST_RIGHT);
        self.name("mouseGroup", self.mouse_group);
        let mouse_mesh = self.mesh(sphere(0.3, 24, 16, 0.0, TAU, 0.0, PI));
        let mg = Some(self.mouse_group);
        self.mouse_body = self.part(mg, mouse_mesh, self.mouse_body_color, Side::Front);
        self.nodes[self.mouse_body].scale = DVec3::new(0.7, 0.42, 1.2);
        self.nodes[self.mouse_body].pos.y = 0.1;
        self.name("mouseBody", self.mouse_body);
        let outline = self.part(mg, mouse_mesh, hex("#1c1d1a"), Side::Back);
        self.nodes[outline].scale = DVec3::new(0.77, 0.47, 1.27);
        self.nodes[outline].pos.y = 0.1;
        let seam_mesh = self.mesh(boxg(0.018, 0.02, 0.16));
        let seam = self.part(mg, seam_mesh, hex("#1c1d1a"), Side::Front);
        self.nodes[seam].pos = DVec3::new(0.0, 0.215, 0.24);
        let wheel_mesh = self.mesh(boxg(0.04, 0.03, 0.09));
        self.mouse_wheel = self.part(mg, wheel_mesh, self.wheel_color, Side::Front);
        self.nodes[self.mouse_wheel].pos = DVec3::new(0.0, 0.222, 0.16);
        self.name("mouseWheel", self.mouse_wheel);
        for (i, left) in [true, false].into_iter().enumerate() {
            let m = self.mesh(sphere(0.303, 16, 8, if left { PI / 2.0 } else { 0.0 }, PI / 2.0, 0.0, 1.5));
            let cover = self.part(mg, m, self.wheel_color, Side::Front);
            self.nodes[cover].scale = DVec3::new(0.7, 0.42, 1.2);
            self.nodes[cover].pos.y = 0.1;
            self.nodes[cover].visible = false;
            self.covers[i] = cover;
            self.name(if left { "leftButtonCover" } else { "rightButtonCover" }, cover);
        }
    }

    /// Pointer wiggle, lean, wheel roll, pressed colour and button covers.
    pub(super) fn animate_mouse(&mut self, st: &Step) {
        let Step { now, dt, mouse_in_use, mouse_focus, glass_upright, .. } = *st;
        let damp = |speed: f64| 1.0 - (-dt * speed).exp();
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
        // On the glass the cat faces the screen square, not the mouse.
        self.mouse_lean += (if mouse_focus && !glass_upright { 1.0 } else { 0.0 } - self.mouse_lean) * damp(6.0);
        let wheel_active = now - self.last_wheel < 260.0 && !glass_upright;
        self.nodes[self.mouse_wheel].scale = DVec3::new(1.0, if wheel_active { 1.4 } else { 1.0 }, 1.0);
        self.nodes[self.mouse_wheel].rot.x = if wheel_active { (clamp((now - self.wheel_at) / 170.0, 0.0, 1.0) * PI).sin() * 0.4 * self.wheel_dir } else { 0.0 };
        if self.pad_on {
            self.update_pad();
        } else {
            let wig_x = if self.mouse_sign > 0.0 { self.wig.x.min(0.05) } else { self.wig.x.max(-0.05) };
            self.nodes[self.mouse_group].pos = DVec3::new(self.mouse_rest.x + wig_x, 0.0, self.mouse_rest.z + self.wig.y);
        }
        let [bl, br, bm] = self.btn;
        let pressed = self.mouse_down && mouse_in_use && (bm || (!bl && !br));
        // three's lerp by 1, which can land a hair off the wheel colour (getHex then truncates a channel).
        let body_color = self.mouse_body_color + (self.wheel_color - self.mouse_body_color) * if pressed { 1.0 } else { 0.0 };
        let mb = self.mouse_body;
        self.part_mut(mb).color = body_color;
        // The robot (or its lump) stands in for the toy mouse (K104): no covers then.
        let free = !self.pad_on && !self.robot_out();
        self.nodes[self.covers[0]].visible = free && bl && self.mouse_down && mouse_in_use;
        self.nodes[self.covers[1]].visible = free && br && self.mouse_down && mouse_in_use;
    }
}
