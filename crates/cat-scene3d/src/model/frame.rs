//! One frame: animateFrame and its frame pacing (attempts the runtime skips run late), and the model's hold timer.
use super::*;

impl Cat3d {
    /// animateFrame. False when frame pacing cut the frame short (the mouse still eased): call again at
    /// `next_frame_at`.
    pub fn animate(&mut self, now: f64) -> bool {
        if self.fixed_pacing {
            // The native app wakes when the frame is due: no display frames to catch up on.
            return self.attempt(now);
        }
        self.catch_up(now);
        if std::mem::take(&mut self.drew_late) {
            // That attempt was a frame (the runtime woke after it): show it; the next is due a display frame on.
            return true;
        }
        self.skipped_due = None;
        let drew = self.attempt(now);
        if drew {
            self.skipped_due = Some(now + FRAME_TICK_MS);
        }
        drew
    }

    /// Runs the attempt the runtime skipped, if it was due before `now`. If it draws less than a display frame ago,
    /// it is the frame to show; an older one is superseded by the attempt at `now`.
    pub(super) fn catch_up(&mut self, now: f64) {
        if let Some(t) = self.skipped_due.filter(|t| *t < now) {
            self.skipped_due = None;
            if self.attempt(t) && now - t < FRAME_TICK_MS {
                self.skipped_due = Some(t + FRAME_TICK_MS);
                self.drew_late = true;
            }
        }
    }

    fn attempt(&mut self, now: f64) -> bool {
        self.apply_after_render();
        self.run_hold_timer(now);
        let raw_dt = ((now - self.last) / 1000.0).min(1.0);
        let dt = raw_dt.min(0.05);
        self.last = now;
        let damp = |speed: f64| 1.0 - (-dt * speed).exp();
        self.clock.frame(now);
        let asleep = self.clock.asleep(now);
        let glass_on = now < self.glass_until && !self.secure;
        let mouse_shown = self.nodes[self.mouse_group].visible;
        let mut st = Step {
            now,
            raw_dt,
            dt,
            asleep,
            is_typing: now - self.last_key < 3000.0,
            paws_up: now - self.last_key < 900.0,
            mouse_in_use: mouse_shown && now - self.last_mouse < 1600.0 && !asleep,
            mouse_focus: mouse_shown && now - self.last_mouse < 2200.0 && self.last_mouse > self.last_key && !asleep,
            glass_on,
            // Pointer at rest: the cat sits upright, lets go of the mouse and only swipes.
            glass_upright: glass_on && self.glass_still,
            ..Step::default()
        };
        self.animate_mouse(&st);
        self.rate *= (-dt * 1.2).exp();
        // The mood eases in and out; cross also drives the excitement hooks.
        st.mood_now = self.mood.filter(|_| now < self.mood_until);
        let ease = |amount: f64, mood: Mood, speed: f64| amount + (if st.mood_now == Some(mood) { 1.0 } else { 0.0 } - amount) * damp(speed);
        // A scene's crossness (K119) is last frame's, as its crouch.
        let cross = if st.mood_now == Some(Mood::Cross) { 1.0 } else { self.scene_out.cross };
        self.cross_amt += (cross - self.cross_amt) * damp(6.0);
        self.boop_amt = ease(self.boop_amt, Mood::Boop, 14.0);
        self.dizzy_amt = ease(self.dizzy_amt, Mood::Dizzy, 8.0);
        self.chin_amt = ease(self.chin_amt, Mood::Chin, 8.0);
        self.step_eye_mood(now, dt);
        st.excitement = self.cross_amt;
        self.thump *= (-dt * 13.0).exp();
        self.frame_timer_due = None;
        if self.paused {
            self.next_attempt = f64::INFINITY;
            return false;
        }
        if self.fixed_pacing {
            // Frames on the cap's grid, so late wakes don't add up (cap 60 draws 60 fps, not 62.5 or 58); after a
            // stall the grid starts again at now. Input waits for the next frame on the grid.
            let gap = self.frame_gap_ms(now);
            let due = self.last_frame_at + gap;
            if now < due {
                self.next_attempt = due;
                return false;
            }
            self.last_frame_at = if now - due < gap { due } else { now };
            self.next_attempt = self.last_frame_at + gap;
        } else {
            let wait = self.frame_gap_ms(now) - (now - self.last_frame_at);
            if wait > 4.0 {
                // The model's setTimeout(waitMs - 2), then a display frame: about the end of the gap, where the
                // runtime, with no display frames to wait for, comes back.
                self.frame_timer_due = Some(now + wait - 2.0);
                self.next_attempt = now + wait;
                return false;
            }
            self.last_frame_at = now;
            self.next_attempt = now + FRAME_TICK_MS;
        }
        self.animate_keyboard(&st);
        self.animate_body(&mut st);
        self.step_acts(&mut st);
        self.animate_head(&mut st);
        self.draw_cat_power();
        self.animate_paws(&mut st);
        // After the paws, so the scarf's end clears the arms as they are drawn this frame.
        self.pose_scarf(&st);
        // renderScene.
        update_world_matrices(&self.nodes, &mut self.world, &mut self.hidden_scratch);
        self.step_sway(&st);
        self.step_chef_mouse(&st);
        self.step_tail_ribbon(&st);
        self.step_cape(&st);
        // K59: the meow uses the yawn's mouth, a little smaller; K104: the robot scene's roar opens it far wider.
        let yawn_open = st.yawn_open.max(st.meow_open * 0.6);
        let (roar, mouth_glow) = (self.scene_out.mouth, self.scene_out.mouth_glow);
        self.after_render = Some(AfterRender { tongue: st.licking && st.paw_near_mouth, now, yawn_open, roar, mouth_glow });
        self.step_overlays(&st);
        true
    }

    /// The tongue and the yawn's (or the roar's) mouth, set after the last drawn frame's renderScene.
    fn apply_after_render(&mut self) {
        let Some(a) = self.after_render.take() else { return };
        self.nodes[self.tongue].visible = a.tongue;
        if a.tongue {
            let len = 0.075 + (-(a.now / 140.0).sin()).max(0.0) * 0.03;
            self.nodes[self.tongue].pos = DVec3::new(0.02, -0.32 - len, 0.64);
            self.nodes[self.tongue].scale = DVec3::new(0.05, len, 0.035);
        }
        self.place_mouth(a.yawn_open, a.roar, a.mouth_glow);
    }

    /// A node's world matrix from the current poses (getWorldPosition between renders).
    pub(super) fn world_now(&self, mut i: usize) -> DMat4 {
        let mut m = self.nodes[i].local();
        while let Some(p) = self.nodes[i].parent {
            m = self.nodes[p].local() * m;
            i = p;
        }
        m
    }

    /// When animateFrame wants to run next: the next display frame after drawing, the end of a pacing wait, or now
    /// when input cut the wait short.
    pub fn next_frame_at(&self) -> f64 {
        match self.skipped_due {
            // That attempt will be cut short: the next frame is drawn at the end of the gap.
            Some(t) if self.frame_gap_ms(t) - (t - self.last_frame_at) > 4.0 => self.last_frame_at + self.frame_gap_ms(t),
            Some(t) => t,
            None => self.next_attempt,
        }
    }

    /// The model's hold timer, a 200 ms interval from creation: fires every tick due by `now`, each at its own time.
    pub(super) fn run_hold_timer(&mut self, now: f64) {
        while self.hold_tick_at <= now {
            let at = self.hold_tick_at;
            self.expire_holds(at);
            self.hold_tick_at += 200.0;
        }
    }
}
