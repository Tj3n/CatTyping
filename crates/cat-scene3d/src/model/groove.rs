//! K131: while an agent's work has the cat typing and music plays, now and then it stops to move to the music: happy
//! eyes, a sway on the beat, and with CatTyping+ the party's flying notes. It goes through `scene_out`, but it is no idle
//! scene: any key ends it.
use super::*;
use cat_core::tune::tune;

#[derive(Default)]
pub(super) struct Groove {
    at: f64,
    until: f64,
    /// How far (0..1) the cat is into it.
    amt: f64,
    /// Which of the three ways it moves, drawn for each break.
    variant: usize,
    notes: bool,
}

impl Cat3d {
    /// For `ms` from now; 0 ends it.
    pub(super) fn start_groove(&mut self, ms: f64, notes: bool, now: f64) {
        self.groove.until = now + ms;
        if ms > 0.0 {
            self.groove.at = now;
            self.groove.notes = notes;
            self.groove.variant = self.rng.range(0.0, 3.0) as usize;
            self.act = None;
            self.resume_loop(now);
        }
    }

    /// After step_scene, which cleared `scene_out`.
    pub(super) fn step_groove(&mut self, st: &Step) {
        let now = st.now;
        let blocked = self.scene.is_some() || self.secure || self.reduced_motion || st.asleep || st.mood_now.is_some();
        let goal = if now < self.groove.until && !blocked { 1.0 } else { 0.0 };
        if self.groove.amt == 0.0 && goal == 0.0 {
            return;
        }
        if self.scene.is_none() {
            // The last frame's notes.
            self.fx.clear();
        }
        self.groove.amt += (goal - self.groove.amt) * (1.0 - (-st.dt * 6.0).exp());
        if blocked || goal == 0.0 && self.groove.amt < 0.01 {
            self.groove.amt = 0.0;
            return;
        }
        let amt = self.groove.amt;
        let t = now - self.groove.at;
        let beat_ms = tune("groove.beat_ms", 550.0).max(100.0);
        let beat = t / beat_ms;
        // One way on a beat, the other way on the next.
        let side = (beat * PI).sin();
        let hop = (beat * PI).cos().abs();
        let (sway, lean, bop, nod) = match tune("groove.variant", self.groove.variant as f64) as usize {
            // The head and the body swing together.
            0 => (0.13, 0.07, 0.25, 0.0),
            // The head nods, hardly a swing.
            1 => (0.04, 0.02, 0.3, 0.16),
            // The head swings against the body, with a hop.
            _ => (0.16, -0.05, 0.7, 0.0),
        };
        let size = amt * tune("groove.size", 1.0);
        let o = &mut self.scene_out;
        o.happy = amt > 0.3;
        o.sway = -size * sway * side;
        o.lean = size * lean * side;
        o.bop = size * bop * hop;
        o.recoil = -size * nod * hop * hop;
        if self.groove.notes {
            self.push_notes(t, beat_ms, i64::MAX, amt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_to(c: &mut Cat3d, t: f64) {
        while c.next_frame_at() < t {
            c.animate(c.next_frame_at());
        }
    }

    #[test]
    fn every_way_to_move_gets_its_turn() {
        let mut c = cat();
        let mut seen = [false; 3];
        for i in 0..60 {
            c.start_groove(8000.0, false, 1000.0 + f64::from(i));
            seen[c.groove.variant] = true;
        }
        assert_eq!(seen, [true; 3]);
    }

    fn cat() -> Cat3d {
        let mut c = Cat3d::new(420.0, 440.0, 0.0);
        c.set_fixed_pacing(true);
        c.set_fps_cap(30);
        run_to(&mut c, 1000.0);
        c.call(&ModelCall::Groove { ms: 8000.0, notes: true }, 1000.0);
        c
    }

    fn still(c: &Cat3d) -> bool {
        let o = c.scene_out;
        !o.happy && o.sway == 0.0 && o.lean == 0.0 && o.bop == 0.0 && c.fx.is_empty()
    }

    #[test]
    fn it_sways_both_ways_and_ends_on_time() {
        let mut c = cat();
        let (mut lo, mut hi) = (0.0f64, 0.0f64);
        for i in 1..=70 {
            run_to(&mut c, 1000.0 + f64::from(i) * 100.0);
            (lo, hi) = (lo.min(c.scene_out.sway), hi.max(c.scene_out.sway));
        }
        // The nod hardly swings.
        assert!(lo < -0.02 && hi > 0.02 && c.scene_out.happy, "{lo} {hi}");
        assert_eq!(c.fx.is_empty(), cfg!(not(feature = "plus")), "the notes are CatTyping+'s");
        run_to(&mut c, 11_000.0);
        assert!(still(&c));
    }

    #[test]
    fn a_key_ends_it() {
        let mut c = cat();
        run_to(&mut c, 3000.0);
        assert!(c.scene_out.happy);
        c.call(&ModelCall::SetInput { keys: vec!["KeyF".into()], buttons: vec![], tail: vec![] }, 3000.0);
        run_to(&mut c, 4500.0);
        assert!(still(&c));
    }

    #[test]
    fn a_scene_takes_over() {
        let mut c = cat();
        run_to(&mut c, 3000.0);
        c.call(&ModelCall::SetSecure(true), 3000.0);
        run_to(&mut c, 3200.0);
        assert!(still(&c), "a password field ends it at once");
    }
}
