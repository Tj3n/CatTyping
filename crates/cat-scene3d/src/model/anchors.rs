//! The DOM overlays the JS model places itself (the cross vein, dizzy stars, chin hearts), as anchors for the
//! webview, and the key chips and the Zzz, drawn by the renderer since K102: the frame step runs their lifecycle
//! (animateFrame's tail), take_anchors, chip_draws and zzz_draw read them out.
use super::*;
use crate::{ChipDraw, ZzzDraw};
use serde::Serialize;

/// Where this frame's overlays go, in stage fractions (0..1, y down).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Anchors {
    /// The overlays' font size: stageWidth * 0.063, CSS px.
    pub font_px: f64,
    /// x, y, opacity; None when the amount is 0.02 or less, asleep or in privacy mode.
    pub vein: Option<[f64; 3]>,
    pub stars: Option<[f64; 3]>,
    /// Hearts spawned since the last take: x, y, side (-1 | 1).
    pub hearts: Vec<[f64; 3]>,
    /// The cat fell asleep or went private with hearts shown: remove them.
    pub clear_hearts: bool,
}

/// One of `state.chips`.
struct Chip {
    label: String,
    code: String,
    /// A key chip follows its key's x (the board moves with leftMouse); a mouse chip stays at (x, z).
    key: Option<usize>,
    x: f64,
    z: f64,
    born: f64,
    /// 0 until the chip starts fading out.
    gone: f64,
    /// landPaw's 160 ms setTimeout for a key already released when the paw lands.
    gone_timer: Option<f64>,
    colors: Option<(String, String)>,
}

/// The overlays' state, as the last drawn frame left it.
pub(super) struct Overlay {
    now: f64,
    asleep: bool,
    /// When the cat fell asleep: the zzz's clock starts there.
    zzz_from: f64,
    /// The vein's and stars' amounts (0 without moodFx).
    vein: f64,
    stars: f64,
    chips: Vec<Chip>,
    hearts: Vec<[f64; 3]>,
    hearts_shown: bool,
    clear_hearts: bool,
    /// The keyLabels option: chips are kept either way, shown only with it.
    pub(super) key_labels: bool,
}

impl Overlay {
    pub(super) fn new() -> Overlay {
        Overlay { now: 0.0, asleep: false, zzz_from: 0.0, vein: 0.0, stars: 0.0, chips: Vec::new(), hearts: Vec::new(), hearts_shown: false, clear_hearts: false, key_labels: true }
    }

    /// The keyboard changed board: key chips stay where they are.
    pub(super) fn forget_keys(&mut self) {
        for c in &mut self.chips {
            c.key = None;
        }
    }
}

fn r4(v: f64) -> f64 {
    (v * 1e4).round() / 1e4
}

impl Cat3d {
    /// A world point on the stage, as the JS places a DOM overlay: project with the camera, (x+1)/2, (1-y)/2.
    pub(super) fn stage_at(&self, p: DVec3) -> [f64; 2] {
        let ndc = self.camera().project_point3(p);
        [r4((ndc.x + 1.0) / 2.0), r4((1.0 - ndc.y) / 2.0)]
    }

    /// The head's world position moved by (dx, dy), on the stage.
    fn head_at(&self, dx: f64, dy: f64) -> [f64; 2] {
        self.stage_at(self.world_now(self.head).w_axis.truncate() + DVec3::new(dx, dy, 0.0))
    }

    /// K58: the head on the stage for the reminder bubble's tail to point at, rounded to whole stage pixels so a
    /// breathing head does not send anchors every frame.
    pub fn head_anchor(&self) -> [f64; 2] {
        let [x, y] = self.head_at(0.0, 0.0);
        [(x * self.stage.x).round() / self.stage.x, (y * self.stage.y).round() / self.stage.y]
    }

    /// K61: how far the worn hat rises above the ears on the stage, a fraction of its height in whole stage pixels.
    /// Measured at the camera's target, so it holds still while the head moves; the bubbles over the head go up by it.
    pub fn hat_lift(&self) -> f64 {
        let ([_, y0], [_, y1]) = (self.stage_at(CAMERA_TARGET), self.stage_at(CAMERA_TARGET + DVec3::Y * self.hats.lift));
        ((y0 - y1) * self.stage.y).round() / self.stage.y
    }

    /// landPaw's addChip for the key a paw (or the tail) landed on.
    pub(super) fn add_key_chip(&mut self, k: usize, now: f64) {
        let key = &self.keys[k];
        let chip = Chip {
            label: textures::key_label(key.code, self.windows_keys).to_string(),
            code: key.code.to_string(),
            key: Some(k),
            x: key.x,
            z: key.z,
            born: now,
            gone: 0.0,
            gone_timer: (!key.down).then_some(now + 160.0),
            colors: None,
        };
        self.overlay.chips.push(chip);
    }

    /// releaseKey: the key's chips start fading.
    pub(super) fn release_chips(&mut self, code: &str, now: f64) {
        for c in self.overlay.chips.iter_mut().filter(|c| c.code == code && c.gone == 0.0) {
            c.gone = now;
        }
    }

    /// The handle's mouseChip: a chip over the button (or the wheel), at most two mouse chips at once.
    pub(super) fn mouse_chip(&mut self, button: Button, bg: &str, fg: &str, now: f64) {
        let chips = &mut self.overlay.chips;
        if chips.iter().filter(|c| c.code.starts_with("Mouse")).count() > 1 {
            let first = chips.iter().position(|c| c.code.starts_with("Mouse")).unwrap();
            chips.remove(first);
        }
        let (part, name, label) = match button {
            Button::Left => (self.covers[0], "left", "LMB"),
            Button::Right => (self.covers[1], "right", "RMB"),
            _ => (self.mouse_wheel, "middle", "MMB"),
        };
        let mesh = self.parts.iter().find(|p| p.node == part).unwrap().mesh;
        let at = self.world_now(part).transform_point3(bounds(&self.meshes[mesh]).0);
        // Never in `down`, so the frame step fades it like a released key's chip.
        let chip = Chip {
            label: label.into(),
            code: format!("Mouse{name}"),
            key: None,
            x: at.x,
            z: at.z,
            born: now,
            gone: 0.0,
            gone_timer: None,
            colors: Some((bg.into(), fg.into())),
        };
        self.overlay.chips.push(chip);
    }

    /// animateFrame's overlays, after renderScene: the zzz and mood amounts, a chin scratch's hearts, the chips'
    /// fade and removal.
    pub(super) fn step_overlays(&mut self, st: &Step) {
        let now = st.now;
        let mood_fx = !st.asleep && !self.secure;
        let o = &mut self.overlay;
        o.now = now;
        if st.asleep && !o.asleep {
            o.zzz_from = now;
        }
        o.asleep = st.asleep;
        o.vein = if mood_fx { st.excitement } else { 0.0 };
        o.stars = if mood_fx { self.dizzy_amt } else { 0.0 };
        if mood_fx && st.mood_now == Some(Mood::Chin) && self.chin_amt > 0.42 && now >= self.next_heart_at {
            self.next_heart_at = now + self.rand(440.0, 680.0);
            let side = if self.rand(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
            let dx = side * self.rand(0.62, 0.8);
            let dy = self.rand(-0.2, 0.0);
            let [x, y] = self.head_at(dx, dy);
            self.overlay.hearts.push([x, y, side]);
            self.overlay.hearts_shown = true;
        }
        let o = &mut self.overlay;
        if !mood_fx && o.hearts_shown {
            o.hearts.clear();
            o.hearts_shown = false;
            o.clear_hearts = true;
        }
        let down = &self.down;
        o.chips.retain_mut(|c| {
            if let Some(t) = c.gone_timer.filter(|t| *t <= now) {
                c.gone = t;
                c.gone_timer = None;
            }
            if c.gone == 0.0 && !down.contains_key(&c.code) && now - c.born > 300.0 {
                c.gone = now;
            }
            c.gone == 0.0 || now - c.gone < 240.0
        });
    }

    /// This frame's overlay anchors; hearts and clearHearts are handed out once.
    pub fn take_anchors(&mut self) -> Anchors {
        let o = &self.overlay;
        let amount = |a: f64, dx: f64, dy: f64| {
            (a > 0.02).then(|| {
                let [x, y] = self.head_at(dx, dy);
                [x, y, r4(a.min(1.0))]
            })
        };
        let mut a = Anchors {
            font_px: r4(self.stage.x * 0.063),
            vein: amount(o.vein, -0.85, 0.45),
            stars: amount(o.stars, 0.0, 0.78),
            hearts: Vec::new(),
            clear_hearts: false,
        };
        a.hearts = std::mem::take(&mut self.overlay.hearts);
        a.clear_hearts = std::mem::take(&mut self.overlay.clear_hearts);
        a
    }

    /// The Zzz while asleep: `.cat3d-zzz` at the head moved by (0.5, 0.5), on the clock since the cat fell asleep.
    pub(super) fn zzz_draw(&self) -> Option<ZzzDraw> {
        let o = &self.overlay;
        o.asleep.then(|| ZzzDraw {
            at: f3(self.world_now(self.head).w_axis.truncate() + DVec3::new(0.5, 0.5, 0.0)),
            font_px: r4(self.stage.x * 0.063) as f32,
            seconds: (o.now - o.zzz_from) / 1000.0,
            still: self.reduced_motion,
            turn: 0.0,
        })
    }

    /// The chips to draw: none while key labels are off. Each fades in over 80 ms; once let go it rises 8 px and
    /// fades out over 240 ms.
    pub(super) fn chip_draws(&self) -> Vec<ChipDraw> {
        let o = &self.overlay;
        if !o.key_labels {
            return Vec::new();
        }
        o.chips.iter().map(|c| {
            let x = c.key.map_or(c.x, |k| self.keys[k].x);
            let appear = ((o.now - c.born) / 80.0).min(1.0);
            let fade = if c.gone == 0.0 { 0.0 } else { (o.now - c.gone) / 240.0 };
            ChipDraw {
                label: c.label.clone(),
                colors: c.colors.clone(),
                at: [x as f32, 0.75, c.z as f32],
                lift: (fade * 8.0) as f32,
                opacity: (appear * (1.0 - fade)) as f32,
            }
        }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(c: &mut Cat3d, from: f64, to: f64) {
        let mut t = from;
        while t <= to {
            c.animate(t);
            t += 16.0;
        }
    }

    #[test]
    fn asleep_draws_zzz() {
        let mut c = Cat3d::with_seed(420.0, 440.0, 0.0, 3);
        run(&mut c, 16.0, 500.0);
        assert_eq!(c.draw_list().zzz, None);
        c.call(&ModelCall::FastForwardToSleep, 500.0);
        run(&mut c, 516.0, 4000.0);
        let z = c.draw_list().zzz.expect("zzz while asleep");
        // Where the webview put it: the head moved by (0.5, 0.5), on the stage.
        let p = c.draw_list().view_proj.project_point3(z.at.into());
        let [x, y] = c.head_at(0.5, 0.5);
        assert!(((p.x as f64 + 1.0) / 2.0 - x).abs() < 1e-4 && ((1.0 - p.y as f64) / 2.0 - y).abs() < 1e-4, "{p} vs {x} {y}");
        assert!(z.seconds > 0.0 && z.seconds <= 3.5, "seconds asleep {}", z.seconds);
        assert!(!z.still && z.turn == 0.0 && (z.font_px - 420.0 * 0.063).abs() < 1e-4);
        run(&mut c, 4016.0, 4100.0);
        assert!(c.draw_list().zzz.expect("still asleep").seconds > z.seconds, "the zzz clock runs");
        let a = c.take_anchors();
        assert_eq!((a.vein, a.stars), (None, None));
        assert!((a.font_px - 420.0 * 0.063).abs() < 1e-9);
    }

    #[test]
    fn head_anchor_follows_the_mouse_lean_in_whole_pixels() {
        let mut c = Cat3d::with_seed(420.0, 440.0, 0.0, 3);
        run(&mut c, 16.0, 1000.0);
        let rest = c.head_anchor();
        let mut t = 1016.0;
        while t < 2000.0 {
            c.call(&ModelCall::MouseMoved, t);
            c.animate(t);
            t += 16.0;
        }
        let lean = c.head_anchor();
        assert!((lean[0] - rest[0]).abs() * 420.0 >= 3.0, "{rest:?} -> {lean:?}");
        for px in [lean[0] * 420.0, lean[1] * 440.0] {
            assert!((px - px.round()).abs() < 1e-6, "{lean:?}");
        }
    }

    #[test]
    fn key_chip_lives_until_release_and_fade() {
        let mut c = Cat3d::with_seed(420.0, 440.0, 0.0, 3);
        run(&mut c, 16.0, 500.0);
        c.handle(&CoreEvent::Key { vk: 0x46, down: true, repeat: false }, 500.0);
        run(&mut c, 516.0, 900.0);
        let chips = c.draw_list().chips;
        assert_eq!(chips.len(), 1, "{chips:?}");
        assert_eq!((chips[0].label.as_str(), chips[0].opacity, chips[0].lift), ("F", 1.0, 0.0));
        let a = c.draw_list().view_proj.project_point3(chips[0].at.into());
        assert!(a.x.abs() < 1.0 && a.y.abs() < 1.0, "on the stage: {a}");
        c.handle(&CoreEvent::Key { vk: 0x46, down: false, repeat: false }, 900.0);
        run(&mut c, 916.0, 1030.0);
        let chip = &c.draw_list().chips[0];
        assert!(chip.opacity > 0.0 && chip.opacity < 1.0 && chip.lift > 0.0 && chip.lift < 8.0, "{chip:?}");
        run(&mut c, 1046.0, 1200.0);
        assert!(c.draw_list().chips.is_empty());
        // Labels off: the chip is kept but not shown.
        c.call(&ModelCall::SetOptions(vec![Opt::KeyLabels(false)]), 1200.0);
        c.handle(&CoreEvent::Key { vk: 0x46, down: true, repeat: false }, 1200.0);
        run(&mut c, 1216.0, 1400.0);
        assert!(c.draw_list().chips.is_empty());
        assert_eq!(c.overlay.chips.len(), 1);
    }

    #[test]
    fn chin_scratch_spawns_hearts() {
        let mut c = Cat3d::with_seed(420.0, 440.0, 0.0, 3);
        run(&mut c, 16.0, 500.0);
        c.call(&ModelCall::SetMood { mood: Some(Mood::Chin), ms: Some(5000.0) }, 500.0);
        let mut hearts = Vec::new();
        let mut t = 516.0;
        while t < 3000.0 {
            c.animate(t);
            hearts.extend(c.take_anchors().hearts);
            t += 16.0;
        }
        assert!(hearts.len() >= 3, "{hearts:?}");
        assert!(hearts.iter().all(|h| h[2] == 1.0 || h[2] == -1.0));
        c.call(&ModelCall::SetSecure(true), 3000.0);
        run(&mut c, 3016.0, 3100.0);
        assert!(c.take_anchors().clear_hearts);
    }
}
