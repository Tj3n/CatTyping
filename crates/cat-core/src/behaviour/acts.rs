//! The idle rhythm (K36, K126): after input, 15 s of nothing, one or two small acts, then BIG_SCENES_MAX scenes with
//! four to six small acts in each gap, then one every SMALL_ACT_EVERY_MS, round the yawn, until the model falls asleep
//! on its own clock. Idle times are summed from the timer delays, as in the JS.
use super::sleep::{sleep_delay_ms, yawn_delay_ms};
use super::timers::Timer;
use super::{js_round, Act, CatCore, IdleScene, ModelCall, Opt, ARCADE_SCENE_MS, COFFEE_SCENE_MS, LEAF_SCENE_MS, PARTY_SCENE_MS, ROBOT_SCENE_MS, SUSHI_SCENE_MS};

pub const SCENE_FIRST_MS: f64 = 20_000.0;
pub const SCENE_MIN_MS: f64 = 15_000.0;
pub const SCENE_MAX_MS: f64 = 30_000.0;
pub const SCENE_GAP_MIN_MS: f64 = 10_000.0;
pub const SCENE_GAP_MAX_MS: f64 = 20_000.0;
pub const SCENE_YAWN_MARGIN_MS: f64 = 5_000.0;
pub const SMALL_ACTS_FIRST_MS: [f64; 2] = [15_000.0, 18_000.0];
/// Between the last scene and sleep.
pub const SMALL_ACT_EVERY_MS: f64 = 5_000.0;
/// No small act this close before the yawn.
const YAWN_ROOM_MS: f64 = 3_000.0;
pub const BIG_SCENES_MAX: u32 = 3;
/// The small idle acts in turn, so each one gets seen.
const SMALL_ACTS: [Act; 7] = [Act::Tilt, Act::Ear, Act::Lick, Act::LookL, Act::Stretch, Act::Tail, Act::LookR];

/// The small acts of a gap between two scenes: four to six, evenly from its start.
pub fn gap_act_times(from: f64, gap: f64) -> Vec<f64> {
    let n = js_round(gap / 3_300.0).clamp(4.0, 6.0);
    (0..n as u32).map(|i| js_round(from + gap * f64::from(i) / n)).collect()
}

/// The small acts after the last scene, until sleep; the yawn takes its turn among them.
pub fn last_act_times(from: f64, yawn: f64, sleep: f64) -> Vec<f64> {
    let every = |from: f64, to: f64| (1..).map(move |i| from + f64::from(i) * SMALL_ACT_EVERY_MS).take_while(move |t| *t < to);
    every(from, yawn - YAWN_ROOM_MS).chain(every(yawn, sleep)).collect()
}

/// Every scene, the newest last, with the least time it needs before the yawn.
pub(super) const SCENES: [(IdleScene, f64); 8] = [
    (IdleScene::Butterfly, SCENE_MIN_MS),
    (IdleScene::Keyboard, SCENE_MIN_MS),
    (IdleScene::Robot, ROBOT_SCENE_MS),
    (IdleScene::Party, PARTY_SCENE_MS),
    (IdleScene::Arcade, ARCADE_SCENE_MS),
    (IdleScene::Leaf, LEAF_SCENE_MS),
    (IdleScene::Coffee, COFFEE_SCENE_MS),
    (IdleScene::Sushi, SUSHI_SCENE_MS),
];

impl IdleScene {
    /// Its name in `CATTYPING_SCENE`, the stats and a test build's button.
    pub fn id(self) -> &'static str {
        match self {
            IdleScene::Butterfly => "butterfly",
            IdleScene::Keyboard => "keyboard",
            IdleScene::Robot => "robot",
            IdleScene::Party => "party",
            IdleScene::Arcade => "arcade",
            IdleScene::Leaf => "leaf",
            IdleScene::Coffee => "coffee",
            IdleScene::Sushi => "sushi",
        }
    }

    pub fn from_id(id: &str) -> Option<IdleScene> {
        IdleScene::newest_first().find(|s| s.id() == id)
    }

    pub fn newest_first() -> impl Iterator<Item = IdleScene> {
        SCENES.iter().rev().map(|s| s.0)
    }
}

/// The scene kind: an even draw from those that fit in `room` and have not `played` since the last input, or `forced`,
/// which may repeat. The keyboard's and the robot's scene take the keyboard and the mouse away until input: they never
/// repeat, and the arcade, played on the keyboard, is out after the first. With none left, the butterfly.
pub fn pick_scene(r_kind: f64, forced: Option<IdleScene>, played: &[IdleScene], room: f64) -> IdleScene {
    let keyboard_away = played.contains(&IdleScene::Keyboard);
    let left: Vec<IdleScene> = SCENES
        .iter()
        .filter(|(kind, needs)| {
            let again = played.contains(kind) && (forced.is_none() || matches!(kind, IdleScene::Keyboard | IdleScene::Robot));
            forced.is_none_or(|f| f == *kind) && room >= *needs && !again && !(*kind == IdleScene::Arcade && keyboard_away)
        })
        .map(|(kind, _)| *kind)
        .collect();
    left.get((r_kind * left.len() as f64) as usize).copied().unwrap_or(IdleScene::Butterfly)
}

impl CatCore {
    /// Input: ends a scene and restarts the idle clocks (one or two small acts, first scene, yawn); the model's sleep delay
    /// follows the hour.
    pub(super) fn touch(&mut self) {
        self.end_scene();
        self.cut_rest();
        self.clear(self.idle_timer);
        self.clear(self.scene_timer);
        self.clear_small_acts();
        self.yawn_at = yawn_delay_ms(self.hour);
        let peeking = self.peeking();
        // As in 2D, a peeking cat does not yawn, sleep or play.
        if !peeking {
            self.idle_timer = Some(self.arm(self.yawn_at, Timer::Yawn));
        }
        let sleep_ms = if peeking { f64::INFINITY } else { sleep_delay_ms(self.hour) };
        if sleep_ms != self.sleep_ms {
            self.sleep_ms = sleep_ms;
            self.emit(ModelCall::SetOptions(vec![Opt::SleepMs(sleep_ms)]));
        }
        if self.paused || self.privacy || peeking {
            return;
        }
        self.big_scenes = 0;
        self.scene_at = SCENE_FIRST_MS;
        self.scene_timer = Some(self.arm(SCENE_FIRST_MS, Timer::Scene));
        // The lick is 3.2 s long: it has the time before the scene to itself.
        let lick = (0..2).any(|i| self.small_act(i) == Act::Lick);
        self.arm_small_acts(&SMALL_ACTS_FIRST_MS[..if lick { 1 } else { 2 }], 0.0);
    }

    pub(super) fn wake(&mut self) {
        self.touch();
        self.emit(ModelCall::Wake);
    }

    fn end_scene(&mut self) {
        if !self.scenes_played.is_empty() {
            self.emit(ModelCall::IdleScene(None));
        }
        self.scenes_played.clear();
        self.end_slacking();
    }

    pub(super) fn stop_scenes(&mut self) {
        self.end_scene();
        self.clear(self.scene_timer);
        self.clear_small_acts();
    }

    /// Plays one scene, then the gap's small acts and the next scene. After BIG_SCENES_MAX scenes, or when the next
    /// would not end 5 s before the yawn, the scenes stop and only small acts come. Without `scenes` they come at once.
    pub(super) fn start_scene(&mut self) {
        if self.paused || self.privacy || self.s.reduced_motion || self.sleeping() {
            return;
        }
        // Always three draws, in this order, so the seeded sequence stays in step.
        let r_kind = self.rng.range(0.0, 1.0);
        let r_len = self.rng.range(0.0, 1.0);
        let r_gap = self.rng.range(0.0, 1.0);
        let start = self.scene_at;
        let room = self.yawn_at - SCENE_YAWN_MARGIN_MS - start;
        if room < SCENE_MIN_MS || !self.s.scenes {
            self.arm_small_acts(&last_act_times(start, self.yawn_at, self.sleep_ms), start);
            return;
        }
        let kind = pick_scene(r_kind, self.forced_scene, &self.scenes_played, room);
        let len = match kind {
            IdleScene::Robot => ROBOT_SCENE_MS,
            IdleScene::Party => PARTY_SCENE_MS,
            IdleScene::Arcade => ARCADE_SCENE_MS,
            IdleScene::Leaf => LEAF_SCENE_MS,
            IdleScene::Coffee => COFFEE_SCENE_MS,
            IdleScene::Sushi => SUSHI_SCENE_MS,
            _ => js_round(SCENE_MIN_MS + r_len * (SCENE_MAX_MS.min(room) - SCENE_MIN_MS)),
        };
        let gap = js_round(SCENE_GAP_MIN_MS + r_gap * (SCENE_GAP_MAX_MS - SCENE_GAP_MIN_MS));
        self.emit(ModelCall::IdleScene(Some((kind, len))));
        self.note_idle_scene(len);
        self.scenes_played.push(kind);
        let end = start + len;
        self.big_scenes += 1;
        if self.big_scenes >= BIG_SCENES_MAX {
            self.arm_small_acts(&last_act_times(end, self.yawn_at, self.sleep_ms), start);
            return;
        }
        self.arm_small_acts(&gap_act_times(end, gap), start);
        self.scene_at = end + gap;
        self.scene_timer = Some(self.arm(len + gap, Timer::Scene));
    }

    /// Arms a small act at each idle time in `at`; `now_at` is the idle time now.
    fn arm_small_acts(&mut self, at: &[f64], now_at: f64) {
        self.small_timers = at.iter().map(|t| self.timers.arm(self.now, t - now_at, Timer::SmallAct)).collect();
    }

    fn clear_small_acts(&mut self) {
        for id in std::mem::take(&mut self.small_timers) {
            self.timers.clear(id);
        }
    }

    /// The small act `i` after the next.
    fn small_act(&self, i: usize) -> Act {
        SMALL_ACTS[(self.small_act_n + i) % SMALL_ACTS.len()]
    }

    /// The next small act, unless a scene could not start now either.
    pub(super) fn play_small_act(&mut self) {
        if self.now < self.groove_until || self.paused || self.privacy || self.s.reduced_motion || self.sleeping() {
            return;
        }
        let act = self.small_act(0);
        self.small_act_n += 1;
        self.emit(ModelCall::PlayAct(act));
    }

    /// K131: a break to the music in an agent's work. It starts the idle wait again, and no small act comes
    /// in it (the first scene is later than any break). Moving the pointer does not end it.
    pub(super) fn groove(&mut self, ms: f64) {
        if ms > 0.0 && (self.paused || self.privacy || self.s.reduced_motion || self.dragging || self.peeking() || self.sleeping()) {
            return;
        }
        self.touch();
        self.groove_until = self.now + ms;
        self.emit(ModelCall::Groove { ms, notes: self.s.scenes });
    }

    pub(super) fn trigger_sleep(&mut self) {
        // No yawn or scene timer: a sleeping cat must not yawn or play later.
        self.clear(self.idle_timer);
        self.stop_scenes();
        self.calm();
        self.emit(ModelCall::FastForwardToSleep);
    }
}
