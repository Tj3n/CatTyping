//! The idle rhythm (K36): after input, two small acts, then up to BIG_SCENES_MAX scenes with two small acts in each
//! gap, the last two before the yawn; the model falls asleep on its own clock. Idle times are summed from the timer
//! delays, as in the JS.
use super::sleep::{sleep_delay_ms, yawn_delay_ms};
use super::timers::Timer;
use super::{js_round, Act, CatCore, IdleScene, ModelCall, Opt, ARCADE_SCENE_MS, PARTY_SCENE_MS, ROBOT_SCENE_MS};

pub const SCENE_FIRST_MS: f64 = 10_000.0;
pub const SCENE_MIN_MS: f64 = 15_000.0;
pub const SCENE_MAX_MS: f64 = 30_000.0;
pub const SCENE_GAP_MIN_MS: f64 = 20_000.0;
pub const SCENE_GAP_MAX_MS: f64 = 40_000.0;
pub const SCENE_YAWN_MARGIN_MS: f64 = 5_000.0;
pub const SMALL_ACTS_FIRST_MS: [f64; 2] = [3_000.0, 6_500.0];
pub const BIG_SCENES_MAX: u32 = 2;
/// The small idle acts in turn, so each one gets seen.
const SMALL_ACTS: [Act; 7] = [Act::Tilt, Act::Ear, Act::Lick, Act::LookL, Act::Stretch, Act::Tail, Act::LookR];

/// The two small acts between `from` and `to`, at the thirds.
pub fn small_act_times(from: f64, to: f64) -> [f64; 2] {
    [js_round(from + (to - from) / 3.0), js_round(from + (2.0 * (to - from)) / 3.0)]
}

/// The scene kind: `forced`, or fifths of the draw (butterfly, keyboard, robot, party, arcade). The keyboard and the mouse are
/// used by one scene at a time (the arcade is played on the keyboard), and the robot, the party and the arcade need their whole length before the yawn: otherwise the
/// butterfly.
pub fn pick_scene(r_kind: f64, forced: Option<IdleScene>, keyboard_away: bool, mouse_away: bool, room: f64) -> IdleScene {
    let kind = forced.unwrap_or(if r_kind < 0.2 {
        IdleScene::Butterfly
    } else if r_kind < 0.4 {
        IdleScene::Keyboard
    } else if r_kind < 0.6 {
        IdleScene::Robot
    } else if r_kind < 0.8 {
        IdleScene::Party
    } else {
        IdleScene::Arcade
    });
    match kind {
        IdleScene::Keyboard if keyboard_away => IdleScene::Butterfly,
        IdleScene::Robot if mouse_away || room < ROBOT_SCENE_MS => IdleScene::Butterfly,
        IdleScene::Party if room < PARTY_SCENE_MS => IdleScene::Butterfly,
        IdleScene::Arcade if keyboard_away || room < ARCADE_SCENE_MS => IdleScene::Butterfly,
        _ => kind,
    }
}

impl CatCore {
    /// Input: ends a scene and restarts the idle clocks (two small acts, first scene, yawn); the model's sleep delay
    /// follows the hour.
    pub(super) fn touch(&mut self) {
        self.end_scene();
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
        self.arm_small_acts(SMALL_ACTS_FIRST_MS, 0.0);
    }

    pub(super) fn wake(&mut self) {
        self.touch();
        self.emit(ModelCall::Wake);
    }

    fn end_scene(&mut self) {
        if self.scene_since_touch {
            self.emit(ModelCall::IdleScene(None));
        }
        self.scene_since_touch = false;
        self.keyboard_away = false;
        self.mouse_away = false;
    }

    pub(super) fn stop_scenes(&mut self) {
        self.end_scene();
        self.clear(self.scene_timer);
        self.clear_small_acts();
    }

    /// Plays one scene, then two small acts in the gap and the next scene. After BIG_SCENES_MAX scenes, or when the
    /// next would not end 5 s before the yawn, the last two small acts come before the yawn and the scenes stop. Without `scenes` they come at once.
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
            self.arm_small_acts(small_act_times(start, self.yawn_at), start);
            return;
        }
        let kind = pick_scene(r_kind, self.forced_scene, self.keyboard_away, self.mouse_away, room);
        let len = match kind {
            IdleScene::Robot => ROBOT_SCENE_MS,
            IdleScene::Party => PARTY_SCENE_MS,
            IdleScene::Arcade => ARCADE_SCENE_MS,
            _ => js_round(SCENE_MIN_MS + r_len * (SCENE_MAX_MS.min(room) - SCENE_MIN_MS)),
        };
        let gap = js_round(SCENE_GAP_MIN_MS + r_gap * (SCENE_GAP_MAX_MS - SCENE_GAP_MIN_MS));
        self.emit(ModelCall::IdleScene(Some((kind, len))));
        self.scene_since_touch = true;
        match kind {
            IdleScene::Keyboard => self.keyboard_away = true,
            IdleScene::Robot => self.mouse_away = true,
            IdleScene::Butterfly | IdleScene::Party | IdleScene::Arcade => {}
        }
        let end = start + len;
        self.big_scenes += 1;
        if self.big_scenes >= BIG_SCENES_MAX {
            self.arm_small_acts(small_act_times(end, self.yawn_at), start);
            return;
        }
        self.arm_small_acts(small_act_times(end, end + gap), start);
        self.scene_at = end + gap;
        self.scene_timer = Some(self.arm(len + gap, Timer::Scene));
    }

    /// Arms a small act at each idle time in `at`; `now_at` is the idle time now.
    fn arm_small_acts(&mut self, at: [f64; 2], now_at: f64) {
        self.small_timers = at.iter().map(|t| self.timers.arm(self.now, t - now_at, Timer::SmallAct)).collect();
    }

    fn clear_small_acts(&mut self) {
        for id in std::mem::take(&mut self.small_timers) {
            self.timers.clear(id);
        }
    }

    /// The next small act, unless a scene could not start now either.
    pub(super) fn play_small_act(&mut self) {
        if self.paused || self.privacy || self.s.reduced_motion || self.sleeping() {
            return;
        }
        let act = SMALL_ACTS[self.small_act_n % SMALL_ACTS.len()];
        self.small_act_n += 1;
        self.emit(ModelCall::PlayAct(act));
    }

    pub(super) fn trigger_sleep(&mut self) {
        // No yawn or scene timer: a sleeping cat must not yawn or play later.
        self.clear(self.idle_timer);
        self.stop_scenes();
        self.calm();
        self.emit(ModelCall::FastForwardToSleep);
    }
}
