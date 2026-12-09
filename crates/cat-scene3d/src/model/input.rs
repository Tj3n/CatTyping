//! Input, as the adapter (cat3dEngine.ts) feeds the model: keys, buttons, pointer, wheel, holds, pacing.
use super::*;

impl Cat3d {
    /// One input event, as the adapter (cat3dEngine.ts) passes it to the model.
    pub fn handle(&mut self, ev: &CoreEvent, now: f64) {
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
                    self.last_input(now);
                    return;
                }
                self.pointer_moved(x, y, now);
                self.mouse_moved(now);
            }
            CoreEvent::Wheel { dy, .. } => self.scroll_wheel(if dy < 0 { -1.0 } else { 1.0 }, now),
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
        self.run_hold_timer(now);
        self.clock.apply(now, call);
        match call {
            ModelCall::SetInput { keys, buttons, .. } => {
                self.adapter_keys = keys.clone();
                self.adapter_buttons = buttons.clone();
                self.set_input(now);
            }
            ModelCall::LookAt { x, y } => {
                if x.is_finite() && y.is_finite() {
                    self.pointer = Some(DVec2::new(clamp(*x, -40.0, 40.0), clamp(*y, -40.0, 40.0)));
                    self.last_look_at = now;
                }
            }
            ModelCall::PointerMoved { x, y } => {
                if x.is_finite() && y.is_finite() {
                    self.pointer_moved(*x, *y, now);
                }
            }
            ModelCall::MouseMoved => self.mouse_moved(now),
            ModelCall::Wheel { delta, .. } => self.scroll_wheel(if *delta < 0 { -1.0 } else { 1.0 }, now),
            _ => {}
        }
    }

    pub(super) fn scroll_wheel(&mut self, dir: f64, now: f64) {
        self.last_input(now);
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

    /// The fps cap setting (0 = uncapped).
    pub fn set_fps_cap(&mut self, cap: u32) {
        self.active_ms = active_ms_for_cap(cap);
    }

    /// markInput: resumeLoop (input ends a frame-pacing wait), then the clock.
    pub(super) fn last_input(&mut self, now: f64) {
        if self.frame_timer_due.is_some_and(|due| now < due) {
            self.frame_timer_due = None;
            self.last_frame_at = NEVER;
            self.next_attempt = now;
        }
    }

    pub(super) fn mouse_moved(&mut self, now: f64) {
        self.last_input(now);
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
                self.release_key(&code);
                self.hold.remove(&code);
            }
        }
        let modifier = |c: &str| ["MetaLeft", "MetaRight", "ControlLeft", "ControlRight", "AltLeft", "AltRight"].contains(&c);
        let modifier_held = self.adapter_keys.iter().any(|k| modifier(k));
        for code in self.adapter_keys.clone() {
            if !self.prev_keys.contains(&code) {
                self.press_key(&code, now);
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
            self.last_input(now);
            self.last_mouse = now;
            self.last_click = now;
            self.mouse_down = count > 0;
            self.prev_buttons = count;
            self.button_down_since = if count > 0 { now } else { 0.0 };
        }
        self.btn = [Button::Left, Button::Right, Button::Middle].map(|b| self.adapter_buttons.contains(&b));
    }

    /// frameGap3dMs with this model's inputs: no scenes, never asleep, always calm.
    pub fn frame_gap_ms(&self, now: f64) -> f64 {
        let quiet = now - self.last_key.max(self.last_mouse).max(self.woke_at).max(self.last_look_at) > 8000.0;
        let pointer_only = !self.mouse_down && self.down.is_empty() && now - self.last_key.max(self.last_click).max(self.last_wheel).max(self.woke_at) > POINTER_ONLY_AFTER_MS;
        frame_gap_ms(self.active_ms, false, quiet, None, pointer_only)
    }

    /// The hold timer (a 200 ms interval in the model) and the long mouse-down timeout.
    pub(super) fn expire_holds(&mut self, now: f64) {
        // The hold timer (a 200 ms interval in the model).
        let expired: Vec<String> = self.hold.iter()
            .filter(|(code, h)| now - h.at > if code.as_str() == "CapsLock" { 300.0 } else if h.command { SHORT_HOLD_MS } else { LONG_HOLD_MS })
            .map(|(c, _)| c.clone()).collect();
        for code in expired {
            self.release_key(&code);
            self.hold.remove(&code);
        }
        if self.mouse_down && self.button_down_since > 0.0 && now - self.button_down_since > LONG_HOLD_MS {
            self.mouse_down = false;
        }
    }
}
