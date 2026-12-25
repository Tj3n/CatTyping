//! What is drawn over the cat: the key chips and the Zzz (since K102), the cross vein, dizzy stars and chin hearts
//! (K103), all by the renderer. The frame step runs their lifecycle (animateFrame's tail); chip_draws, zzz_draw and
//! mark_draws read them out. The head's and hat's anchors still go to the webview for its bubbles.
use super::*;
use crate::marks::{heart_pose, star_offset, vein_scale, HEART_S};
use crate::{ChipDraw, MarkAt, MarkDraw, MarkKind, ZzzDraw};

/// A chin scratch's heart: where it spawned (a world point), the side it drifts to (-1 | 1), when.
struct Heart {
    at: [f32; 3],
    side: f64,
    born: f64,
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
    /// The vein's and stars' amounts (0 without moodFx), and when each last appeared: their keyframes start there.
    vein: f64,
    stars: f64,
    vein_from: f64,
    stars_from: f64,
    chips: Vec<Chip>,
    hearts: Vec<Heart>,
    /// The keyLabels option: chips are kept either way, shown only with it.
    pub(super) key_labels: bool,
}

impl Overlay {
    pub(super) fn new() -> Overlay {
        Overlay { now: 0.0, asleep: false, zzz_from: 0.0, vein: 0.0, stars: 0.0, vein_from: 0.0, stars_from: 0.0, chips: Vec::new(), hearts: Vec::new(), key_labels: true }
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

    /// animateFrame's overlays, after renderScene: the zzz and mood amounts, a chin scratch's hearts (gone after their
    /// float, or at once asleep or private), the chips' fade and removal.
    pub(super) fn step_overlays(&mut self, st: &Step) {
        let now = st.now;
        let mood_fx = !st.asleep && !self.secure;
        let o = &mut self.overlay;
        o.now = now;
        if st.asleep && !o.asleep {
            o.zzz_from = now;
        }
        o.asleep = st.asleep;
        let (vein, stars) = if mood_fx { (st.excitement, self.dizzy_amt) } else { (0.0, 0.0) };
        // display: none to block restarts an element's animation.
        if vein > 0.02 && o.vein <= 0.02 {
            o.vein_from = now;
        }
        if stars > 0.02 && o.stars <= 0.02 {
            o.stars_from = now;
        }
        (o.vein, o.stars) = (vein, stars);
        // K104: the robot scene's happy end sends a few too.
        let hearts = (st.mood_now == Some(Mood::Chin) && self.chin_amt > 0.42) || self.scene_out.hearts;
        if mood_fx && hearts && now >= self.next_heart_at {
            self.next_heart_at = now + self.rand(440.0, 680.0);
            let side = if self.rand(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
            let dx = side * self.rand(0.62, 0.8);
            let dy = self.rand(-0.2, 0.0);
            let at = f3(self.world_now(self.head).w_axis.truncate() + DVec3::new(dx, dy, 0.0));
            self.overlay.hearts.push(Heart { at, side, born: now });
        }
        let o = &mut self.overlay;
        o.hearts.retain(|h| mood_fx && now - h.born < HEART_S * 1000.0);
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

impl Cat3d {
    /// K103: the vein, the dizzy stars on their orbit and the hearts, where pet.css put them (`.cat3d-vein` at the head
    /// moved by (-0.85, 0.45), `.cat3d-stars` by (0, 0.78)), each faded by its amount and moved by its keyframes.
    pub(super) fn mark_draws(&self) -> Vec<MarkDraw> {
        let o = &self.overlay;
        let em = r4(self.stage.x * 0.063) as f32;
        let still = self.reduced_motion;
        let head = self.world_now(self.head).w_axis.truncate();
        let at = |dx: f64, dy: f64| MarkAt::World(f3(head + DVec3::new(dx, dy, 0.0)));
        let mut out = Vec::new();
        if o.vein > 0.02 {
            let scale = vein_scale((o.now - o.vein_from) / 1000.0, still);
            out.push(MarkDraw { scale, opacity: o.vein.min(1.0) as f32, ..MarkDraw::new(MarkKind::Vein, at(-0.85, 0.45), em) });
        }
        if o.stars > 0.02 {
            let (centre, opacity, seconds) = (at(0.0, 0.78), o.stars.min(1.0) as f32, (o.now - o.stars_from) / 1000.0);
            out.push(MarkDraw { opacity, ..MarkDraw::new(MarkKind::Orbit, centre, em) });
            for i in 0..3 {
                let [x, y] = star_offset(seconds, i, still);
                out.push(MarkDraw { offset: [x * em, y * em], opacity, ..MarkDraw::new(MarkKind::Star, centre, em) });
            }
        }
        for h in &o.hearts {
            let ([x, y], scale, opacity) = heart_pose((o.now - h.born) / 1000.0, h.side, still);
            out.push(MarkDraw { offset: [x * em, y * em], scale, opacity, ..MarkDraw::new(MarkKind::Heart, MarkAt::World(h.at), em) });
        }
        out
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
        assert!(c.draw_list().marks.is_empty(), "no mood marks asleep");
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
        run(&mut c, 516.0, 3000.0);
        let hearts: Vec<MarkDraw> = c.draw_list().marks.into_iter().filter(|m| m.kind == MarkKind::Heart).collect();
        // One every 440 to 680 ms, each floating 1.45 s.
        assert!((2..=4).contains(&hearts.len()), "{hearts:?}");
        assert!(hearts.iter().all(|h| h.size_px == r4(420.0 * 0.063) as f32 && h.offset[1] < 0.0), "{hearts:?}");
        c.call(&ModelCall::SetSecure(true), 3000.0);
        run(&mut c, 3016.0, 3100.0);
        assert!(c.draw_list().marks.is_empty(), "private: the hearts go at once");
    }

    #[test]
    fn dizzy_shows_three_stars_on_their_orbit_at_the_head() {
        let mut c = Cat3d::with_seed(420.0, 440.0, 0.0, 3);
        run(&mut c, 16.0, 500.0);
        c.call(&ModelCall::SetMood { mood: Some(Mood::Dizzy), ms: Some(3000.0) }, 500.0);
        run(&mut c, 516.0, 1500.0);
        let marks = c.draw_list().marks;
        let kinds: Vec<&MarkKind> = marks.iter().map(|m| &m.kind).collect();
        assert_eq!(kinds, [&MarkKind::Orbit, &MarkKind::Star, &MarkKind::Star, &MarkKind::Star]);
        assert!(marks.iter().all(|m| m.at == marks[0].at && m.opacity > 0.9), "{marks:?}");
        let MarkAt::World(p) = marks[0].at else { panic!("a world point") };
        let p = c.draw_list().view_proj.project_point3(p.into());
        let [x, y] = c.head_at(0.0, 0.78);
        assert!(((p.x as f64 + 1.0) / 2.0 - x).abs() < 1e-4 && ((1.0 - p.y as f64) / 2.0 - y).abs() < 1e-4, "{p} vs {x} {y}");
    }
}
