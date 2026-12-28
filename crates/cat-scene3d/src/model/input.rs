//! Input, as the adapter (cat3dEngine.ts) feeds the model: keys, buttons, pointer, wheel, holds, pacing.
use super::*;

impl Cat3d {
    /// One input event, as the adapter (cat3dEngine.ts) passes it to the model.
    pub fn handle(&mut self, ev: &CoreEvent, now: f64) {
        self.catch_up(now);
        match *ev {
            CoreEvent::Key { vk, down: true, .. } => {
                let code = code_for_vk(vk);
                if self.adapter_keys.contains(&code) {
                    return;
                }
                self.adapter_keys.push(code);
                self.set_input(now);
            }
            CoreEvent::Key { vk, down: false, .. } => {
                let code = code_for_vk(vk);
                self.adapter_keys.retain(|k| *k != code);
                self.set_input(now);
            }
            CoreEvent::Button { button: Button::Other, .. } => {}
            CoreEvent::Button { button: b, down: true } => {
                if !self.adapter_buttons.contains(&b) {
                    self.adapter_buttons.push(b);
                    self.set_input(now);
                }
            }
            CoreEvent::Button { button: b, down: false } => {
                if self.adapter_buttons.contains(&b) {
                    self.adapter_buttons.retain(|x| *x != b);
                    self.set_input(now);
                }
            }
            CoreEvent::MouseMove { x, y } => {
                if self.over_cat {
                    self.mark_input(now);
                    return;
                }
                self.pointer_moved(x, y, now);
                self.mouse_moved(now);
            }
            CoreEvent::Wheel { dy, glass, still } => self.wheel(dy as f64, glass, still, now),
            CoreEvent::Cursor { rel_x, rel_y, over_cat } => {
                self.over_cat = over_cat;
                let (x, y) = (rel_x * 2.0 - 1.0, rel_y * 2.0 - 1.0);
                if x.is_finite() && y.is_finite() {
                    self.pointer = Some(DVec2::new(clamp(x, -40.0, 40.0), clamp(y, -40.0, 40.0)));
                    self.last_look_at = now;
                }
            }
            // The behaviour core's events; it turns them into the calls above.
            _ => {}
        }
    }

    /// One call of the model's handle (catModel3d.js), as the behaviour core makes them. Calls whose feature is not
    /// ported yet only move the clock.
    pub fn call(&mut self, call: &ModelCall, now: f64) {
        self.catch_up(now);
        self.run_hold_timer(now);
        match call {
            ModelCall::SetInput { keys, buttons, tail } => {
                self.adapter_keys = keys.clone();
                self.adapter_buttons = buttons.clone();
                self.adapter_tail = tail.clone();
                self.set_input(now);
            }
            ModelCall::SetOptions(opts) => {
                for opt in opts {
                    match opt {
                        Opt::ShowKeyboard(on) => {
                            self.show_keyboard = *on;
                            self.nodes[self.keyboard].visible = *on;
                        }
                        // The adapter hides the tail while the cat peeks from a screen edge.
                        Opt::ShowTail(on) => self.nodes[self.tail].visible = *on,
                        Opt::ShowMouse(on) => self.nodes[self.mouse_group].visible = *on,
                        Opt::LeftMouse(on) => self.set_left_mouse(*on),
                        Opt::Collar(c) => {
                            self.set_collar(c);
                            self.set_scarf(&c.tag);
                            self.color_tail_ribbon(&c.tag);
                            self.set_cape(&c.tag);
                        }
                        Opt::Hat(id) => self.set_hat(id),
                        Opt::TailRibbon(on) => self.set_tail_ribbon(*on),
                        Opt::BoardColor(c) => {
                            self.board_color = c.clone();
                            self.apply_board_color();
                        }
                        Opt::FpsCap(cap) => self.set_fps_cap(*cap),
                        Opt::Everywhere(on) => {
                            self.follow_everywhere = *on;
                            if !on {
                                self.pointer = None;
                            }
                        }
                        Opt::KeyLabels(on) => self.overlay.key_labels = *on,
                        // The clock's.
                        Opt::SleepMs(_) => {}
                        // set_looks below, in the JS's order.
                        Opt::Coat(_) | Opt::CustomCoat(_) | Opt::Style(_) | Opt::Color(..) | Opt::MouseBodyColor(_) | Opt::CapLetters(_) => {}
                    }
                }
                self.set_looks(opts);
            }
            ModelCall::LookAt { x, y } => {
                if self.follow_everywhere && x.is_finite() && y.is_finite() {
                    self.pointer = Some(DVec2::new(clamp(*x, -40.0, 40.0), clamp(*y, -40.0, 40.0)));
                    self.last_look_at = now;
                }
            }
            ModelCall::ScreenLook(at) => self.screen_look = at.map(DVec2::from),
            ModelCall::PointerMoved { x, y } => {
                if x.is_finite() && y.is_finite() {
                    self.pointer_moved(*x, *y, now);
                }
            }
            ModelCall::MouseMoved => self.mouse_moved(now),
            ModelCall::Wheel { delta, glass, still } => self.wheel(*delta as f64, *glass, *still, now),
            ModelCall::Stare => {
                self.act = Some(ModelAct::Stare);
                self.act_until = now + ModelAct::Stare.ms();
            }
            // No markInput: a yawn must not postpone sleep.
            ModelCall::PlayAct(a) => {
                self.act = Some(ModelAct::of(*a));
                self.act_until = now + ModelAct::of(*a).ms();
            }
            ModelCall::FastForwardToSleep => {
                self.last_key = NEVER;
                self.last_mouse = NEVER;
            }
            ModelCall::Wake => self.mark_input(now),
            ModelCall::Pet { side, .. } => {
                self.mark_input(now);
                self.pet_side = side.map(f64::from).or(self.pet_side).or(Some(1.0));
            }
            ModelCall::SetMood { mood, ms } => {
                // As in 2D, the cross glance locks to the side away from the pointer when cross begins.
                if *mood == Some(Mood::Cross) && self.mood != Some(Mood::Cross) {
                    self.cross_side = if self.pointer.is_some_and(|p| p.x < 0.0) { 1.0 } else { -1.0 };
                }
                self.mood = *mood;
                self.mood_at = now;
                self.mood_until = ms.map_or(f64::INFINITY, |ms| now + ms);
                self.eye_mood_asked(*mood, now, self.mood_until);
                self.sneezed = false;
                if *mood == Some(Mood::Boop) && !self.reduced_motion {
                    self.ear_tw = now + 420.0;
                }
                self.resume_loop(now);
            }
            ModelCall::SetSecure(on) => {
                if *on && !self.secure {
                    for code in self.down.keys().cloned().collect::<Vec<_>>() {
                        self.release_key(&code, now);
                    }
                    self.prev_keys.clear();
                    self.hold.clear();
                    self.mark_input(now);
                }
                self.secure = *on;
            }
            ModelCall::Groove { ms, notes } => self.start_groove(*ms, *notes, now),
            ModelCall::IdleScene(scene) => self.idle_scene(*scene, now),
            ModelCall::MusicBox(kind) => self.set_music_box(*kind, now),
            ModelCall::MouseChip { button, bg, fg } => self.mouse_chip(*button, bg, fg, now),
            ModelCall::Pause(on) => {
                self.paused = *on;
                if !on && self.next_attempt == f64::INFINITY && self.frame_timer_due.is_none() {
                    self.next_attempt = now;
                }
            }
            _ => {}
        }
        // The clock after the handler: markInput above needs to see whether the cat was asleep. Pets, moods,
        // sleepMs and the end of a pet are the clock's.
        self.clock.apply(now, call);
    }

    /// The wheel; `glass` != 0 scrolls behind the cat (a glass run), `still` with the pointer at rest.
    fn wheel(&mut self, delta: f64, glass: i8, still: bool, now: f64) {
        if glass != 0 && still {
            // Upright on the glass the cat has let go of the mouse: no wheel flick, and when the run ends the paw
            // does not go back to the mouse.
            self.mark_input(now);
            self.last_mouse = NEVER;
        } else {
            self.scroll_wheel(if delta < 0.0 { -1.0 } else { 1.0 }, now);
        }
        if glass != 0 {
            if now > self.glass_until {
                self.paint_glass_paw();
                self.glass_at = now;
                for l in &mut self.legs {
                    l.glass = GlassPaw { u: -1.0, dir: glass };
                }
            }
            self.glass_until = now + GLASS_HOLD_MS;
            self.glass_dir = glass;
            self.glass_still = still;
        } else {
            self.glass_until = 0.0;
        }
    }

    pub(super) fn scroll_wheel(&mut self, dir: f64, now: f64) {
        self.mark_input(now);
        self.last_mouse = now;
        self.last_wheel = now;
        if now - self.wheel_at > 170.0 || dir != self.wheel_dir {
            self.wheel_at = now;
            self.wheel_dir = dir;
        }
    }

    /// The window's size in device pixels and its backing scale.
    pub fn resize(&mut self, width_px: u32, height_px: u32, scale: f32) {
        let s = scale.max(0.1) as f64;
        self.stage = DVec2::new((width_px as f64 / s).max(1.0), (height_px as f64 / s).max(1.0));
    }

    /// prefers-reduced-motion, which the model reads once at creation (P2.4 passes the OS setting).
    pub fn set_reduced_motion(&mut self, on: bool) {
        self.reduced_motion = on;
    }

    /// The autoActs option (off in the app: the behaviour core plays the acts).
    pub fn set_auto_acts(&mut self, on: bool) {
        self.auto_acts = on;
    }

    /// The fps cap setting (0 = uncapped). Asleep the cat draws at 30 fps at most, or at half a cap above 60
    /// (Tien, 2026-12-19: Windows' Unlimited is a 120 cap, 60 asleep).
    pub fn set_fps_cap(&mut self, cap: u32) {
        let cap = if cap == 0 { self.uncapped_fps } else { cap };
        self.active_ms = active_ms_for_cap(cap);
        self.fixed_ms = if cap > 0 { 1000.0 / cap as f64 } else { UNCAPPED_MS };
        self.asleep_ms = if cap > 60 { 2.0 * self.fixed_ms } else { self.fixed_ms.max(1000.0 / 30.0) };
    }

    /// The cap that stands for uncapped (0) from now on, both from `set_fps_cap` and the settings' `Opt::FpsCap`:
    /// Windows' Unlimited is 120 (Tien, 2026-12-19); 0 keeps the display's rate.
    pub fn set_uncapped_fps(&mut self, fps: u32) {
        self.uncapped_fps = fps;
    }

    /// markInput: resumeLoop, then the clock; waking blinks, bounces and plans a stretch.
    pub(super) fn mark_input(&mut self, now: f64) {
        self.resume_loop(now);
        if self.clock.mark_input(now) {
            self.blink_until = now + 320.0;
            self.blink_at = now + 620.0;
            self.woke_at = now;
            self.bounce_at = now + 150.0;
            self.stretch_by = now + 10000.0;
        }
    }

    /// Input ends a frame-pacing wait.
    pub(super) fn resume_loop(&mut self, now: f64) {
        if self.frame_timer_due.is_some_and(|due| now < due) && !self.paused {
            self.frame_timer_due = None;
            self.last_frame_at = NEVER;
            self.next_attempt = now;
        }
    }

    pub(super) fn mouse_moved(&mut self, now: f64) {
        self.mark_input(now);
        self.last_mouse = now;
        if now - self.motion_at > 2000.0 {
            self.wig.x = clamp(self.wig.x + self.rand(-0.07, 0.07), -0.16, 0.16);
            self.wig.y = clamp(self.wig.y + self.rand(-0.06, 0.06), -0.12, 0.12);
        }
    }

    pub(super) fn pointer_moved(&mut self, x: f64, y: f64, now: f64) {
        let scale = self.stage.x / POINTER_REF_WIDTH;
        if let Some(p) = self.motion_px {
            if now - self.motion_at < 300.0 {
                let elapsed = ((now - self.motion_at) / 1000.0).max(0.016);
                let v = (DVec2::new(x, y) - p) * scale / elapsed;
                self.motion_v += (v - self.motion_v) * 0.5;
            }
        }
        self.motion_px = Some(DVec2::new(x, y));
        self.motion_at = now;
    }

    pub(super) fn set_input(&mut self, now: f64) {
        for code in self.prev_keys.clone() {
            if !self.adapter_keys.contains(&code) {
                self.release_key(&code, now);
                self.hold.remove(&code);
            }
        }
        let modifier = |c: &str| ["MetaLeft", "MetaRight", "ControlLeft", "ControlRight", "AltLeft", "AltRight"].contains(&c);
        let modifier_held = self.adapter_keys.iter().any(|k| modifier(k));
        for code in self.adapter_keys.clone() {
            if !self.prev_keys.contains(&code) {
                self.start_groove(0.0, false, now);
                match self.key_index(&code).filter(|_| self.adapter_tail.contains(&code)) {
                    Some(k) => self.press_tail(&code, k, now),
                    None => self.press_key(&code, now),
                }
                self.hold.insert(code.clone(), Hold { at: now, command: modifier_held && !modifier(&code) });
            } else if modifier_held && !modifier(&code) {
                if let Some(h) = self.hold.get_mut(&code) {
                    h.command = true;
                }
            }
        }
        self.prev_keys = self.adapter_keys.clone();
        let count = self.adapter_buttons.len();
        if count != self.prev_buttons {
            self.mark_input(now);
            self.last_mouse = now;
            self.last_click = now;
            self.mouse_down = count > 0;
            self.prev_buttons = count;
            self.button_down_since = if count > 0 { now } else { 0.0 };
        }
        self.btn = [Button::Left, Button::Right, Button::Middle].map(|b| self.adapter_buttons.contains(&b));
    }

    /// The native app's pacing (Tien, round 9): every frame at the fps cap (uncapped: the display's rate, as the
    /// swap chain lets frames through), min(cap, 30) fps asleep (half a cap above 60). Off (the
    /// default), the model paces as cat3dMap.ts's frameGap3dMs.
    pub fn set_fixed_pacing(&mut self, on: bool) {
        self.fixed_pacing = on;
    }

    /// frameGap3dMs with this model's inputs.
    pub fn frame_gap_ms(&self, now: f64) -> f64 {
        if self.fixed_pacing {
            return if self.clock.asleep(now) { self.asleep_ms } else { self.fixed_ms };
        }
        let mood_now = self.mood.filter(|_| now < self.mood_until);
        let calm = !self.clock.petting() && now >= self.clock.happy_until() && mood_now.is_none()
            && self.cross_amt + self.boop_amt + self.dizzy_amt + self.chin_amt <= 0.01 && self.eye_mood_gone();
        let quiet = self.scene.is_none() && now - self.last_key.max(self.last_mouse).max(self.woke_at).max(self.last_look_at).max(self.glass_until) > 8000.0 && calm;
        let pointer_only = calm && !self.mouse_down && self.down.is_empty() && self.act != Some(ModelAct::Pounce)
            && now - self.last_key.max(self.last_click).max(self.last_wheel).max(self.woke_at).max(self.glass_until) > POINTER_ONLY_AFTER_MS;
        let asleep_for = self.clock.asleep(now).then(|| now - self.clock.sleep_at());
        frame_gap_ms(self.active_ms, self.scene.is_some(), quiet, asleep_for, pointer_only)
    }

    /// The hold timer (a 200 ms interval in the model) and the long mouse-down timeout.
    pub(super) fn expire_holds(&mut self, now: f64) {
        // The hold timer (a 200 ms interval in the model).
        let expired: Vec<String> = self.hold.iter()
            .filter(|(code, h)| now - h.at > if code.as_str() == "CapsLock" { 300.0 } else if h.command { SHORT_HOLD_MS } else { LONG_HOLD_MS })
            .map(|(c, _)| c.clone()).collect();
        for code in expired {
            self.release_key(&code, now);
            self.hold.remove(&code);
        }
        if self.mouse_down && self.button_down_since > 0.0 && now - self.button_down_since > LONG_HOLD_MS {
            self.mouse_down = false;
        }
    }
}
