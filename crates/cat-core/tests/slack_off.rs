//! K133: a minute of unbroken work (the setting here) brings one big scene that input does not end.
use cat_core::behaviour::{BehaviourSettings, CatCore, IdleScene, ModelCall, ModelProbe, Mood, PeekEdge, PetCommand};
use cat_core::input::{Button, CoreEvent};

/// The pointer is over the cat's head, or nowhere on it.
struct Head(bool);

impl ModelProbe for Head {
    fn over_head(&self, _: f64, _: f64) -> bool {
        self.0
    }
    fn over_pet(&self, _: f64, _: f64) -> bool {
        self.0
    }
    fn over_body(&self, _: f64, _: f64) -> bool {
        false
    }
    fn over_collar(&self, _: f64, _: f64) -> bool {
        false
    }
}

fn settings() -> BehaviourSettings {
    BehaviourSettings { slack_off: true, slack_off_minutes: 1, ..Default::default() }
}

/// A cat and its clock; `log` has every call with its time.
struct Desk {
    core: CatCore,
    t: f64,
    log: Vec<(f64, ModelCall)>,
}

impl Desk {
    fn new(s: BehaviourSettings, seed: u64) -> Desk {
        Desk { core: CatCore::new(&s, seed.wrapping_mul(0x2545_f491_4f6c_dd1d), 12, 0.0), t: 0.0, log: Vec::new() }
    }

    fn send(&mut self, ev: CoreEvent) -> Vec<ModelCall> {
        let calls = self.core.handle(ev, self.t, &Head(true)).calls;
        self.log.extend(calls.iter().map(|c| (self.t, c.clone())));
        calls
    }

    fn wait(&mut self, ms: f64) {
        let end = self.t + ms;
        while self.t < end {
            self.t = end.min(self.t + 100.0);
            let calls = self.core.tick(self.t).calls;
            self.log.extend(calls.into_iter().map(|c| (self.t, c)));
        }
    }

    /// Keys for `ms`, five a second.
    fn work(&mut self, ms: f64) {
        let end = self.t + ms;
        while self.t < end {
            self.send(key(0x41, true));
            self.wait(60.0);
            self.send(key(0x41, false));
            self.wait(140.0);
        }
    }

    /// Works until a scene runs, at most `ms`.
    fn slack(&mut self, ms: f64) -> bool {
        let end = self.t + ms;
        while self.t < end && !self.core.slacking() {
            self.work(200.0);
        }
        self.core.slacking()
    }

    fn scenes(&self) -> Vec<(f64, IdleScene, f64)> {
        self.log.iter().filter_map(|(t, c)| if let ModelCall::IdleScene(Some((kind, ms))) = c { Some((*t, *kind, *ms)) } else { None }).collect()
    }
}

fn key(vk: u32, down: bool) -> CoreEvent {
    CoreEvent::Key { vk, down, repeat: false }
}

fn button(down: bool) -> CoreEvent {
    CoreEvent::Button { button: Button::Left, down }
}

fn held(calls: &[ModelCall]) -> Option<(Vec<String>, usize)> {
    calls.iter().rev().find_map(|c| if let ModelCall::SetInput { keys, buttons, .. } = c { Some((keys.clone(), buttons.len())) } else { None })
}

#[test]
fn a_minute_of_work_by_turns_brings_a_scene_that_plays_to_its_end() {
    for seed in 0..60 {
        let mut d = Desk::new(settings(), seed);
        // The agent types, then the user moves, scrolls and clicks, then a while of nothing.
        while d.t < 200_000.0 {
            d.work(4_000.0);
            for i in 0..10 {
                d.send(CoreEvent::MouseMove { x: f64::from(i) * 9.0, y: 5.0 });
                d.send(CoreEvent::Wheel { dy: 1, glass: 1, still: false });
                d.send(CoreEvent::PadContact);
                d.send(button(i % 2 == 0));
                d.wait(100.0);
            }
            d.wait(3_000.0);
        }
        let scenes = d.scenes();
        assert!(scenes.len() >= 2, "seed {seed}: {scenes:?}");
        assert!((60_000.0..64_000.0).contains(&scenes[0].0), "seed {seed}: {scenes:?}");
        for w in scenes.windows(2) {
            let ((t, kind, ms), (next, other, _)) = (w[0], w[1]);
            assert!(kind != other, "seed {seed}: twice in a row, {scenes:?}");
            assert!((60_000.0..64_000.0).contains(&(next - t - ms)), "seed {seed}: a minute after the last one, {scenes:?}");
        }
        for (t, _, ms) in scenes {
            // Nothing reaches the model in it, and it is ended for the model once it is over.
            let inside: Vec<_> = d.log.iter().filter(|(at, _)| *at > t && *at < t + ms).collect();
            assert!(inside.is_empty(), "seed {seed}: {inside:?}");
            let after = d.log.iter().find(|(at, _)| *at >= t + ms);
            assert!(after.is_none_or(|(at, c)| *c == ModelCall::IdleScene(None) && *at < t + ms + 200.0), "seed {seed}: {after:?}");
        }
    }
}

#[test]
fn every_scene_gets_its_turn_in_its_least_time() {
    let mut seen: Vec<(IdleScene, f64)> = Vec::new();
    for seed in 0..100 {
        let mut d = Desk::new(settings(), seed);
        assert!(d.slack(61_000.0));
        let (_, kind, ms) = d.scenes()[0];
        if !seen.iter().any(|s| s.0 == kind) {
            seen.push((kind, ms));
        }
    }
    use IdleScene::*;
    for want in [(Butterfly, 15_000.0), (Keyboard, 15_000.0), (Robot, 30_000.0), (Party, 22_000.0), (Arcade, 15_000.0), (Leaf, 15_000.0), (Coffee, 22_000.0), (Sushi, 25_000.0)] {
        assert!(seen.contains(&want), "{want:?} in {seen:?}");
    }
}

#[test]
fn a_forced_scene_comes_every_time() {
    let mut d = Desk::new(settings(), 1);
    d.core.force_scene(Some(IdleScene::Keyboard));
    d.work(200_000.0);
    let kinds: Vec<_> = d.scenes().iter().map(|s| s.1).collect();
    assert_eq!(kinds, [IdleScene::Keyboard; 2]);
}

#[test]
fn off_or_without_the_scenes_the_cat_works_on() {
    for s in [BehaviourSettings::default(), BehaviourSettings { scenes: false, ..settings() }] {
        let mut d = Desk::new(s, 1);
        d.work(200_000.0);
        assert_eq!(d.scenes(), []);
    }
}

#[test]
fn only_a_whole_idle_scene_breaks_the_work() {
    for seed in 0..20 {
        let start = || {
            let mut d = Desk::new(BehaviourSettings { slack_off_minutes: 2, ..settings() }, seed);
            d.work(20_000.0);
            d
        };
        // The idle cat's first scene, 20 s into the pause.
        let mut d = start();
        d.wait(21_000.0);
        let (at, _, ms) = d.scenes()[0];
        assert!((39_000.0..41_000.0).contains(&at), "{at}");
        // Back just before its end the count goes on, just after it starts again.
        for (back, from) in [(at + ms - 200.0, 0.0), (at + ms + 200.0, at + ms + 200.0)] {
            let mut d = start();
            d.wait(back - d.t);
            assert!(!d.slack(from + 118_000.0 - back) && d.slack(5_000.0), "seed {seed}, a scene of {ms}, back at {back}");
        }
    }
    // Scenes cut short do not add up to a rest.
    let mut d = Desk::new(BehaviourSettings { slack_off_minutes: 2, ..settings() }, 1);
    for _ in 0..2 {
        d.work(5_000.0);
        d.wait(30_000.0);
    }
    assert!(!d.slack(48_000.0) && d.slack(5_000.0));
}

#[test]
fn what_is_held_at_the_end_goes_to_the_paws() {
    let mut d = Desk::new(settings(), 1);
    d.work(50_000.0);
    // Shift and the left button are down as it starts, and it lets go of both.
    d.send(key(0xa0, true));
    d.send(button(true));
    assert!(d.slack(15_000.0));
    let start: Vec<ModelCall> = d.log.iter().rev().take(2).map(|(_, c)| c.clone()).collect();
    assert_eq!(held(&start), Some((vec![], 0)));
    // Released in it; another key and the button again are still down after it.
    d.send(key(0xa0, false));
    d.send(button(false));
    d.send(button(true));
    d.send(key(0x5a, true));
    d.send(CoreEvent::Key { vk: 0x5a, down: true, repeat: true });
    // Caps Lock is down as long as its light is on; the paw does not tap it again.
    d.send(key(0x14, true));
    d.log.clear();
    d.wait(31_000.0);
    let calls: Vec<ModelCall> = d.log.iter().map(|(_, c)| c.clone()).collect();
    assert_eq!(calls[0], ModelCall::IdleScene(None));
    assert!(calls.contains(&ModelCall::Wake), "sleep is counted from the scene's end, as the yawn is");
    assert_eq!(held(&calls), Some((vec!["KeyZ".into()], 1)));
    assert_eq!(held(&d.send(key(0x5a, false))), Some((vec![], 1)));
}

#[test]
fn the_cat_is_called_back_at_once() {
    let quiet = BehaviourSettings { reduced_motion: true, ..settings() };
    let enders = [
        CoreEvent::Privacy(true),
        CoreEvent::Pause(true),
        CoreEvent::PeekEdge(PeekEdge::Left),
        CoreEvent::PeekPreview(PeekEdge::Right),
        CoreEvent::Drag { on: true },
        CoreEvent::CatTap { rel_x: 0.5, rel_y: 0.4 },
        CoreEvent::Settings(Box::new(quiet)),
        CoreEvent::Settings(Box::default()),
        CoreEvent::Pet(PetCommand::Happy { ms: 1000.0 }),
        CoreEvent::Pet(PetCommand::Done),
        CoreEvent::Pet(PetCommand::Cross),
        CoreEvent::Pet(PetCommand::Sleep),
    ];
    for ev in enders {
        let mut d = Desk::new(settings(), 1);
        assert!(d.slack(61_000.0));
        d.wait(2_000.0);
        assert!(d.send(ev.clone()).contains(&ModelCall::IdleScene(None)), "{ev:?}");
        assert!(!d.core.slacking() && !d.slack(55_000.0), "{ev:?}: the minute starts again");
    }
    // Stroking the head.
    let mut d = Desk::new(settings(), 1);
    assert!(d.slack(61_000.0));
    d.send(CoreEvent::Cursor { rel_x: 0.4, rel_y: 0.3, over_cat: true });
    d.wait(100.0);
    let calls = d.send(CoreEvent::Cursor { rel_x: 0.5, rel_y: 0.3, over_cat: true });
    assert!(calls.contains(&ModelCall::IdleScene(None)) && calls.iter().any(|c| matches!(c, ModelCall::Pet { .. })), "{calls:?}");
}

#[test]
fn it_does_not_start_while_the_cat_cannot_play() {
    let quiet = BehaviourSettings { reduced_motion: true, ..settings() };
    for (on, off) in [
        (CoreEvent::Privacy(true), CoreEvent::Privacy(false)),
        (CoreEvent::Pause(true), CoreEvent::Pause(false)),
        (CoreEvent::PeekEdge(PeekEdge::Left), CoreEvent::PeekEdge(PeekEdge::None)),
        (CoreEvent::Settings(Box::new(quiet)), CoreEvent::Settings(Box::new(settings()))),
    ] {
        let mut d = Desk::new(settings(), 1);
        d.work(50_000.0);
        d.send(on.clone());
        assert!(!d.slack(90_000.0), "{on:?}");
        d.send(off);
        assert!(!d.slack(58_000.0) && d.slack(5_000.0), "{on:?}: a whole minute after it");
    }
    // A password field sends no keys, and may be short.
    let mut d = Desk::new(settings(), 1);
    d.work(55_000.0);
    d.send(CoreEvent::Privacy(true));
    for _ in 0..5 {
        d.send(CoreEvent::PrivacyTyping);
        d.wait(500.0);
    }
    d.send(CoreEvent::Privacy(false));
    assert!(!d.slack(58_000.0) && d.slack(5_000.0));
    // A drag only puts it off.
    let mut d = Desk::new(settings(), 1);
    d.work(50_000.0);
    d.send(CoreEvent::Drag { on: true });
    assert!(!d.slack(20_000.0));
    d.send(CoreEvent::Drag { on: false });
    assert!(d.slack(500.0));
}

/// K131: the two never run at once, and a break to the music is no pause in the work.
#[test]
fn the_break_to_the_music_and_the_scene_wait_for_each_other() {
    let mut d = Desk::new(settings(), 1);
    d.work(55_000.0);
    d.send(CoreEvent::Groove { ms: 10_000.0 });
    for _ in 0..99 {
        d.wait(100.0);
        d.send(CoreEvent::MouseMove { x: 1.0, y: 1.0 });
        assert!(!d.core.slacking());
    }
    d.wait(5_000.0);
    assert!(d.slack(500.0), "after the break, and a pause");
    for ev in [CoreEvent::Groove { ms: 8_000.0 }, CoreEvent::Groove { ms: 0.0 }, CoreEvent::Pet(PetCommand::Curious)] {
        assert_eq!(d.send(ev), []);
        assert!(d.core.slacking());
    }
}

#[test]
fn it_waits_for_a_mood_to_end_and_a_cross_cat_gets_over_it() {
    let mut d = Desk::new(settings(), 1);
    d.work(59_000.0);
    d.send(CoreEvent::Pet(PetCommand::Eyes(Mood::Stars)));
    assert!(!d.slack(5_000.0));
    assert!(d.slack(1_000.0));
    let mut d = Desk::new(settings(), 1);
    d.work(59_500.0);
    d.send(CoreEvent::Pet(PetCommand::Cross));
    assert!(d.slack(1_000.0) && !d.core.snapshot().cross);
    assert!(d.log.contains(&(d.scenes()[0].0, ModelCall::SetMood { mood: None, ms: None })));
}

#[test]
fn the_setting_says_after_how_many_minutes() {
    let with = |slack_off_minutes| BehaviourSettings { slack_off_minutes, ..settings() };
    assert_eq!(BehaviourSettings::default().slack_off_minutes, 3);
    let mut d = Desk::new(with(3), 5);
    assert!(!d.slack(179_000.0) && d.slack(3_000.0));
    // A change counts at once, from when the work began.
    let mut d = Desk::new(with(10), 5);
    d.work(130_000.0);
    d.send(CoreEvent::Settings(Box::new(with(2))));
    assert!(d.slack(500.0));
}

/// A test build's button, with the setting off: each click plays its scene in place of the last, to the end, over input.
#[test]
fn a_scene_asked_for_plays_over_the_input() {
    let scenes: Vec<_> = IdleScene::newest_first().collect();
    assert_eq!((scenes[0], scenes.len()), (IdleScene::Sushi, 8));
    assert!(scenes.iter().all(|s| IdleScene::from_id(s.id()) == Some(*s)));
    let mut d = Desk::new(BehaviourSettings::default(), 1);
    for kind in scenes {
        let calls = d.send(CoreEvent::PlayScene(kind));
        assert!(matches!(calls.last(), Some(ModelCall::IdleScene(Some((k, _)))) if *k == kind), "{kind:?}: {calls:?}");
        d.work(2_000.0);
        // The settings come again on every save.
        d.send(CoreEvent::Settings(Box::default()));
        assert!(d.core.slacking(), "{kind:?}");
    }
    d.wait(60_000.0);
    assert!(!d.core.slacking());
    // Locked, or behind privacy, nothing plays.
    d.send(CoreEvent::Settings(Box::new(BehaviourSettings { scenes: false, ..Default::default() })));
    assert!(d.send(CoreEvent::PlayScene(IdleScene::Sushi)).is_empty() && !d.core.slacking());
}
