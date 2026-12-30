//! Front legs: tube legs and paws, key presses, paw strokes and rest/raised/mouse poses.
use super::*;

/// cat3dMap.ts RIGHT_PAW_CODES: keys the screen-right paw types.
const RIGHT_PAW_CODES: [&str; 33] = ["Escape", "F1", "F2", "F3", "F4", "F5", "Backquote", "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Tab", "KeyQ", "KeyW", "KeyE", "KeyR", "KeyT", "CapsLock", "KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "ShiftLeft", "KeyZ", "KeyX", "KeyC", "KeyV", "KeyB", "ControlLeft", "AltLeft", "MetaLeft"];

/// How solid a leg is in a blur (`SceneOut::blur`).
const BLUR: f64 = 0.5;

impl Cat3d {
    /// Front legs: in the scene root, posed every frame.
    pub(super) fn build_legs(&mut self, ellipsoid: usize, fur: DVec3, line: DVec3, patch: DVec3) {
        let quad = self.mesh(uv::sprite_quad());
        for side in [L, R] {
            let rim_mesh = self.mesh(tube_mesh());
            let core_mesh = self.mesh(MeshData { uvs: uv::tube_uvs(), ..tube_mesh() });
            let rim = self.part(None, rim_mesh, line, Side::Back);
            self.part_mut(rim).order = 1;
            // materials.leg: white, its colours in the vertices (applyLegColors).
            let core = self.part(None, core_mesh, DVec3::ONE, Side::Front);
            self.part_mut(core).order = 2;
            self.part_mut(core).vcol = true;
            let root = self.part(None, ellipsoid, fur, Side::Front);
            self.part_mut(root).mat = looks::Mat::LegTop;
            let foot = self.node(None, DVec3::ZERO);
            self.nodes[foot].scale = DVec3::splat(FOOT_SIZE);
            let fo = self.part(Some(foot), ellipsoid, line, Side::Back);
            self.nodes[fo].pos = DVec3::new(0.0, -0.012, 0.022);
            self.nodes[fo].scale = DVec3::new(0.216, 0.118, 0.325);
            self.part_mut(fo).order = 2;
            let ff = self.part(Some(foot), ellipsoid, patch, Side::Front);
            self.nodes[ff].scale = DVec3::new(0.2, 0.11, 0.31);
            self.part_mut(ff).order = 3;
            self.part_mut(fo).mat = looks::Mat::Line;
            self.part_mut(ff).mat = looks::Mat::Paw;
            if side == L {
                self.name("looks.paws[0]", fo);
                self.name("looks.paws[1]", ff);
            }
            let s = if side == L { "L" } else { "R" };
            // The paw pressed on the glass: a Sprite (always facing the camera) drawn over everything, premultiplied.
            let sprite = self.part(None, quad, DVec3::ONE, Side::Front);
            self.nodes[sprite].visible = false;
            let p = self.part_mut(sprite);
            (p.texture, p.blend, p.depth_test, p.depth_write, p.order) = (Some(textures::TEX_GLASS), Blend::Premultiplied, false, false, 10);
            for (part, node) in [("rim", rim), ("core", core), ("root", root), ("foot", foot), ("glassSprite", sprite)] {
                self.name(format!("legs.{s}.{part}"), node);
            }
            let leg = &mut self.legs[side];
            leg.rim = rim;
            leg.glass_sprite = sprite;
            leg.core = core;
            leg.root = root;
            leg.foot = foot;
            leg.foot_outline = fo;
            leg.foot_fill = ff;
        }
        for side in [L, R] {
            self.pose_leg(side, shoulder_anchor(side));
        }
    }

    /// Paw strokes to keys, holds, the mouse paw, the lick, the pounce's swat, the privacy cover, rest and raised
    /// poses; then the legs.
    pub(super) fn animate_paws(&mut self, st: &mut Step) {
        let Step { now, paws_up, dt, mouse_in_use, breath, bounce, loaf, height_scale, shear_x, shear_z, glass_on, glass_upright, .. } = *st;
        let damp = |speed: f64| 1.0 - (-dt * speed).exp();
        let wheel_t = clamp((now - self.wheel_at) / 170.0, 0.0, 1.0);
        let mouse_pos = self.nodes[self.mouse_group].pos;
        let pad_on = self.pad_on;
        let scene_paws = [self.scene_out.paw, self.scene_out.paw2];
        // The pounce swats with the paw on the cursor's side, or the other one if that paw is on the mouse.
        let cursor_side = if self.pointer.is_some_and(|p| p.x > 0.0) { R } else { L };
        let swat_side = if cursor_side == self.mouse_paw && mouse_in_use { 1 - cursor_side } else { cursor_side };
        // K107: in privacy the paw that covers the eyes is the one away from the mouse's paw, so it
        // never pulls that paw off the mouse; mouse_paw is stable while the mode runs, so the side
        // does not swap mid-pose.
        let cover_side = 1 - self.mouse_paw;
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
                let (glass_t, glass_dir, reduced) = (now - self.glass_at, self.glass_dir, self.reduced_motion);
                let settling = side != self.mouse_paw && self.glass_until > 0.0 && now < self.glass_until + GLASS_SETTLE_MS && !self.secure;
                let settled = since > PAW_STROKE_MS + 110.0;
                // The lick's target: under the chin, from the head's pose this frame.
                let lick_target = (st.licking && side == R && settled).then(|| {
                    let mut t = self.world_now(self.head).w_axis.truncate();
                    t.x += 0.06;
                    t.y += HEAD_SIZE * -0.56 - (now / 140.0).sin() * 0.05;
                    t.z += HEAD_SIZE * 0.66;
                    t
                });
                // K107: the cover's target: over the eye of the paw's side, a little in front of the
                // face, along the head's own axes so the paw stays on the face when the head turns.
                // The eye shuts with privacy and its curve sits low on the skull, hence the low y; a
                // small breath keeps it alive.
                let cover_target = (self.secure && !st.asleep && side == cover_side && settled).then(|| {
                    let hw = self.world_now(self.head);
                    hw.w_axis.truncate()
                        + hw.x_axis.truncate().normalize() * (self.legs[side].sign * 0.27)
                        + hw.y_axis.truncate().normalize() * (HEAD_SIZE * 0.17 + (now / 340.0).sin() * 0.008)
                        + hw.z_axis.truncate().normalize() * HEAD_SIZE * 0.62
                })
                .map(bf_reach);
                let l = &mut self.legs[side];
                if l.held {
                    l.pos.x += (l.to.x - l.pos.x) * damp(30.0);
                    l.pos.z += (l.to.z - l.pos.z) * damp(30.0);
                    l.pos.y += (l.to.y - 0.04 - l.pos.y) * damp(30.0);
                } else if glass_on && side != self.mouse_paw && settled {
                    l.mode = PawMode::Glass;
                    let (pressed, s) = glass_paws::step(&mut l.glass, glass_t, glass_dir, reduced);
                    let (start_y, end_y) = if l.glass.dir < 0 { (GLASS_Y_HIGH, GLASS_Y_LOW) } else { (GLASS_Y_LOW, GLASS_Y_HIGH) };
                    let ease = smoothstep(0.0, 1.0, s);
                    // Pressed: slide from start to end; lifted: back to the start, pulled off the glass.
                    let y = if pressed { lerp(start_y, end_y, ease) } else { lerp(end_y, start_y, ease) };
                    let target = DVec3::new(l.sign * GLASS_X, y, if pressed { GLASS_Z } else { GLASS_Z - GLASS_LIFT_Z * (PI * s).sin() });
                    l.pos = l.pos.lerp(target, damp(22.0));
                } else if settling && settled {
                    // Scrolling stopped: the swiping paw comes to the chest, as after typing, then lowers.
                    l.mode = PawMode::Up;
                    let mut target = PAW_RAISED[side];
                    target.z += shear_z * 0.6;
                    l.pos = l.pos.lerp(target, damp(20.0));
                } else if let Some(target) = cover_target {
                    // K107: a password field is up: the paw rises over the eye (the lids already
                    // shut with the mode); it takes the paw back down when the field goes away.
                    l.mode = PawMode::Cover;
                    l.pos = l.pos.lerp(target, damp(26.0));
                } else if side == self.mouse_paw && mouse_in_use && !glass_upright && settled {
                    l.mode = PawMode::Mouse;
                    let mut target = mouse_pos;
                    // On the pad the paw rests on the glass (a resting foot sits 0.11 above its surface).
                    target.y = if pad_on { pad::PAD_TOP_Y + if mouse_down { 0.11 } else { 0.13 } } else { 0.3 - if mouse_down { 0.05 } else { 0.0 } };
                    target.z += 0.02;
                    if !pad_on && now - last_wheel < 420.0 {
                        target.y = 0.34 - (PI * wheel_t).sin() * 0.045;
                        target.z += 0.04 + wheel_dir * lerp(0.015, -0.015, wheel_t);
                        l.pos = l.pos.lerp(target, damp(30.0));
                    } else {
                        l.pos = l.pos.lerp(target, damp(16.0));
                    }
                } else if let Some(paw) = scene_paws.into_iter().flatten().find(|p| p.side == side && settled) {
                    l.mode = paw.mode;
                    l.pos = l.pos.lerp(paw.target, damp(paw.speed));
                } else if let Some(target) = lick_target {
                    l.mode = PawMode::Lick;
                    l.pos = l.pos.lerp(target, damp(12.0));
                    st.paw_near_mouth = l.pos.distance(target) < 0.12;
                } else if st.swat && side == swat_side && settled {
                    l.mode = PawMode::Swat;
                    l.pos = l.pos.lerp(DVec3::new(l.sign * 0.62, 1.25, 1.05), damp(26.0));
                } else if (st.stretching || loaf > 0.05) && settled {
                    l.mode = PawMode::Rest;
                    let mut target = PAW_REST[side];
                    target.z += if st.stretching { 0.85 } else { loaf * 0.2 };
                    l.pos = l.pos.lerp(target, damp(8.0));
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
            shoulder.y = shoulder.y * (1.0 - shear_z * shear_z * 0.35) * height_scale + breath * 0.02 + bounce * 0.06;
            shoulder.y -= GLASS_SHOULDER_DROP * self.legs[side].glass_amt;
            self.pose_leg(side, shoulder);
            let l = &mut self.legs[side];
            l.glass_amt += (if l.mode == PawMode::Glass { 1.0 } else { 0.0 } - l.glass_amt) * damp(12.0);
            // K107: the covering arm's draw pass eases with the pose, not the mode flag: the mode ends the
            // moment privacy does, while the paw is still at the face.
            // K126: a scene that holds something up bends the arm at its own pace.
            let cover_goal = if l.mode == PawMode::Cover { self.scene_out.hold.map_or(1.0, |h| h.1) } else { 0.0 };
            l.cover_amt += (cover_goal - l.cover_amt) * damp(if self.scene_out.hold.is_some() { 30.0 } else { 12.0 });
            let on_glass = l.glass_amt > 0.5;
            let cover = l.cover_amt > 0.5;
            let (foot, sprite, pos, rim, core, fo, ff) = (l.foot, l.glass_sprite, l.pos, l.rim, l.core, l.foot_outline, l.foot_fill);
            // On the glass the arm (glassArmLine, glassArmCore) draws over the body without the depth test, so its
            // outline shows on the chest and face.
            // K107: the covering arm takes the same pass in its own line colour, and its paw draws over the arm.
            let over = on_glass || cover;
            let line = if on_glass { self.looks.glass_line } else { self.looks.line };
            let rim_part = self.part_mut(rim);
            rim_part.color = line;
            rim_part.order = if over { 8 } else { 1 };
            (rim_part.depth_test, rim_part.depth_write) = (!over, !over);
            let core_part = self.part_mut(core);
            core_part.order = if over { 9 } else { 2 };
            (core_part.depth_test, core_part.depth_write) = (!over, !over);
            // The covering paw sits just in front of the cheek; without the depth test the cheek can't notch it.
            let fo_part = self.part_mut(fo);
            // Order 10 is for what it holds (K126), over the arm and under the paw.
            fo_part.order = if cover { 11 } else { 2 };
            (fo_part.depth_test, fo_part.depth_write) = (!cover, !cover);
            let ff_part = self.part_mut(ff);
            ff_part.order = if cover { 12 } else { 3 };
            (ff_part.depth_test, ff_part.depth_write) = (!cover, !cover);
            let (blend, opacity) = if self.scene_out.blur == Some(side) { (Blend::Normal, BLUR) } else { (Blend::Opaque, 1.0) };
            for node in [core, ff] {
                let p = self.part_mut(node);
                (p.blend, p.opacity) = (blend, opacity);
            }
            self.nodes[foot].visible = !on_glass;
            // Its rims would show through it.
            for node in [rim, fo] {
                self.nodes[node].visible = self.scene_out.blur != Some(side);
            }
            self.nodes[sprite].visible = on_glass;
            if on_glass {
                let size = GLASS_PAW_SIZE * lerp(GLASS_PAW_LOW_SCALE, 1.0, clamp((pos.y - GLASS_Y_LOW) / (GLASS_Y_HIGH - GLASS_Y_LOW), 0.0, 1.0));
                self.nodes[sprite].pos = pos + DVec3::new(0.0, GLASS_PAW_RAISE, 0.0);
                self.nodes[sprite].scale = DVec3::new(size, size, 1.0);
            }
        }
    }

    pub(super) fn pose_leg(&mut self, side: usize, shoulder: DVec3) {
        let leg = &self.legs[side];
        let pos = leg.pos;
        let mut paw_end = pos;
        // K107: the covering arm ends below the paw's centre, so its cap tucks under the paw drawn over it.
        paw_end.y += lerp(FOOT_SIZE * 0.05, -0.08, leg.cover_amt);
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
        // K107: the covering paw's outline sits centred on it, an even ring round the pad.
        self.nodes[fo].pos = DVec3::new(0.0, -0.012 - lift * 0.024, (1.0 - lift) * 0.022).lerp(DVec3::ZERO, self.legs[side].cover_amt);
        self.nodes[fo].scale = DVec3::new(0.216 - lift * 0.01, 0.118, 0.325 - lift * 0.01);
        v1.z = lerp(v1.z.max(paw_end.z + 0.32), v1.z, far.max(lift));
        // Glass paws: keep the elbow behind the raised sole, or the arm bulges out in front of it.
        v1.z = lerp(v1.z, v1.z.min(paw_end.z - 0.15), leg.glass_amt);
        // K107: the covering arm bends out and down to an elbow beside the chest, so from the front it reads as a
        // limb rising to the paw rather than a tube pointing at the camera.
        let cover_elbow = DVec3::new(shoulder.x + leg.sign * 0.35, lerp(shoulder.y, paw_end.y, 0.35), paw_end.z);
        // K126: an arm that holds something up comes from outside and below.
        let cover_elbow = self.scene_out.hold.map_or(cover_elbow, |(h, _)| DVec3::new(paw_end.x + leg.sign * h.x, paw_end.y + h.y, paw_end.z));
        v1 = v1.lerp(cover_elbow, leg.cover_amt);
        // K107: the covering paw turns partway toward the arm's last stretch, so it sits along the arm without
        // standing up as a tall oval over the face. One that holds something (K126) faces the viewer, round.
        let d = (paw_end - v1).normalize_or_zero();
        self.nodes[foot].rot = DVec3::new((-d.y).atan2(d.z), d.x.clamp(-1.0, 1.0).asin(), 0.0) * (if self.scene_out.hold.is_some() { 0.0 } else { 0.5 * leg.cover_amt });
        // K107: the covering arm keeps the resting arm's outline width, not the raised poses' thin one.
        let outline_extra = lerp(lerp(0.03, 0.013, far.max(lift)), 0.03, leg.cover_amt);
        let curve = QuadBezier3(shoulder, v1, paw_end);
        self.legs[side].curve = curve;
        let (core_mesh, rim_mesh) = (self.part_mut(core).mesh, self.part_mut(rim).mesh);
        update_tube(&mut Arc::make_mut(&mut self.meshes[core_mesh]).positions, &curve, &leg_radius_at, DVec3::X);
        update_tube(&mut Arc::make_mut(&mut self.meshes[rim_mesh]).positions, &curve, &|p| leg_radius_at(p) + outline_extra * smoothstep(0.3, 0.6, p), DVec3::X);
        self.moved(core_mesh);
        self.moved(rim_mesh);
        self.nodes[root].pos = shoulder;
        self.nodes[root].scale = DVec3::splat(leg_radius_at(0.0) * 1.02);
    }

    pub(super) fn press_key(&mut self, code: &str, now: f64) {
        if self.down.contains_key(code) {
            return;
        }
        self.mark_input(now);
        let key = self.key_index(code);
        let side = if code == "Space" && now - self.last_mouse < 1600.0 {
            1 - self.mouse_paw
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
        self.kick_hat(tx);
        self.reach_for_key(side, tx, tz, now, key);
        self.legs[side].held = true;
    }

    /// pressTail: the tail takes a key the adapter gave it.
    pub(super) fn press_tail(&mut self, code: &str, k: usize, now: f64) {
        if self.down.contains_key(code) {
            return;
        }
        self.mark_input(now);
        if !self.tail_tap.landed {
            self.land_paw(T, now);
        }
        self.down.insert(code.to_string(), T);
        let key = &self.keys[k];
        let to = DVec3::new(key.x + if code == "Space" { 0.45 } else { 0.0 }, TAIL_TIP_Y, key.z - CAT_Z);
        self.kick_hat(to.x);
        let tap = &mut self.tail_tap;
        tap.to = to;
        // From the key the tip is on; a tail at rest swings in through the reach blend instead.
        tap.from = if self.tail_reach > 0.01 { tap.pos } else { to };
        tap.tap_at = now;
        tap.landed = false;
        tap.pending = Some(k);
        tap.held = true;
        self.last_key = now;
        self.rate = (self.rate + 1.0).min(12.0);
    }

    pub(super) fn reach_for_key(&mut self, side: usize, x: f64, z: f64, now: f64, key: Option<usize>) {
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

    /// landPaw for a paw or the tail (`T`).
    pub(super) fn land_paw(&mut self, side: usize, now: f64) {
        let pending = if side == T {
            self.tail_tap.landed = true;
            self.tail_tap.pending.take()
        } else {
            self.legs[side].landed = true;
            self.legs[side].pending.take()
        };
        self.thump = 1.0;
        self.thump_side = if side == L { -1.0 } else { 1.0 };
        self.nudge_scarf(self.thump_side);
        self.jolt = now;
        if let Some(k) = pending {
            self.keys[k].glow = 1.0;
            self.keys[k].down = self.down.contains_key(self.keys[k].code);
            self.add_key_chip(k, now);
        }
    }

    pub(super) fn release_key(&mut self, code: &str, now: f64) {
        let Some(side) = self.down.remove(code) else { return };
        if let Some(k) = self.key_index(code) {
            self.keys[k].down = false;
        }
        if !self.down.values().any(|s| *s == side) {
            if side == T {
                self.tail_tap.held = false;
                self.tail_tap.released_at = now;
            } else {
                self.legs[side].held = false;
            }
        }
        self.release_chips(code, now);
    }
}
