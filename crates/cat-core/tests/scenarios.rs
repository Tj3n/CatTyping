//! One scenario per pet command (calls and sounds), the interaction mapping, and the glass paw steps.
use cat_core::behaviour::glass_paws::{self, GlassPaw};
use cat_core::behaviour::{
    pick_scene, Act, BehaviourSettings, CatCore, Effects, Gaze, IdleScene, ModelCall, ModelProbe, Mood, MusicBox, PeekEdge, PetCommand, PetZone,
    Sound, TapZone,
};
use cat_core::input::{Button, CoreEvent};
use serde_json::json;

struct NoHit;

impl ModelProbe for NoHit {
    fn over_head(&self, _: f64, _: f64) -> bool {
        false
    }
    fn over_pet(&self, _: f64, _: f64) -> bool {
        false
    }
    fn over_body(&self, _: f64, _: f64) -> bool {
        false
    }
    fn over_collar(&self, _: f64, _: f64) -> bool {
        false
    }
}

fn core() -> CatCore {
    let mut c = CatCore::new(&BehaviourSettings::default(), 1, 12, 0.0);
    c.tick(0.0);
    c
}

fn pet(c: &mut CatCore, cmd: PetCommand, t: f64) -> Effects {
    c.handle(CoreEvent::Pet(cmd), t, &NoHit)
}

fn calls(cmd: PetCommand) -> Effects {
    pet(&mut core(), cmd, 1000.0)
}

use ModelCall::*;

fn mood(m: Option<Mood>, ms: Option<f64>) -> ModelCall {
    SetMood { mood: m, ms }
}

/// K131: no small act or scene during the break to the music, also when the pointer moves; the idle rhythm goes on after.
#[test]
fn groove_holds_the_idle_acts_until_it_ends() {
    let mut c = core();
    assert_eq!(c.handle(CoreEvent::Groove { ms: 9000.0 }, 1000.0, &NoHit).calls, [Groove { ms: 9000.0, notes: true }]);
    c.handle(CoreEvent::MouseMove { x: 5.0, y: 5.0 }, 2000.0, &NoHit);
    let idle = |fx: Effects| fx.calls.iter().any(|call| matches!(call, PlayAct(_) | IdleScene(Some(_))));
    assert!(!idle(c.tick(9_900.0)));
    assert!(idle(c.tick(18_000.0)));
    // Ended early, the acts are due from there.
    c.handle(CoreEvent::Groove { ms: 9000.0 }, 60_000.0, &NoHit);
    c.handle(CoreEvent::Groove { ms: 0.0 }, 61_000.0, &NoHit);
    assert!(idle(c.tick(77_000.0)));
    // Not in a password field.
    c.handle(CoreEvent::Privacy(true), 65_000.0, &NoHit);
    assert!(c.handle(CoreEvent::Groove { ms: 9000.0 }, 66_000.0, &NoHit).calls.is_empty());
}

/// The music box calls `ev` leads to.
fn boxes(c: &mut CatCore, ev: CoreEvent) -> Vec<Option<MusicBox>> {
    c.handle(ev, 1000.0, &NoHit).calls.into_iter().filter_map(|call| if let ModelCall::MusicBox(b) = call { Some(b) } else { None }).collect()
}

fn music_box(on: bool, kind: Option<MusicBox>) -> CoreEvent {
    CoreEvent::Settings(Box::new(BehaviourSettings { music_box: on, music_box_type: kind, ..Default::default() }))
}

/// K132: it shows with the music and the switch, whichever comes first, and once for each change.
#[test]
fn the_music_box_comes_with_the_music_and_the_switch() {
    use cat_core::behaviour::MusicBox::{Fish, Radio};
    let mut c = core();
    assert!(boxes(&mut c, CoreEvent::Music(true)).is_empty(), "off until the settings say so");
    assert_eq!(boxes(&mut c, music_box(true, Some(Radio))), [Some(Radio)]);
    assert!(boxes(&mut c, music_box(true, Some(Radio))).is_empty());
    assert_eq!(boxes(&mut c, music_box(true, Some(Fish))), [Some(Fish)]);
    assert_eq!(boxes(&mut c, CoreEvent::Music(false)), [None]);
    assert!(boxes(&mut c, music_box(true, Some(Radio))).is_empty(), "no music");
    assert_eq!(boxes(&mut c, CoreEvent::Music(true)), [Some(Radio)]);
    assert_eq!(boxes(&mut c, music_box(false, Some(Radio))), [None]);
}

#[test]
fn a_random_music_box_is_another_one_each_time() {
    let mut c = core();
    boxes(&mut c, music_box(true, None));
    let (mut seen, mut last) = (Vec::new(), None);
    for _ in 0..40 {
        let now = boxes(&mut c, CoreEvent::Music(true));
        assert!(now.len() == 1 && now[0].is_some() && now[0] != last, "{now:?} after {last:?}");
        assert!(boxes(&mut c, music_box(true, None)).is_empty(), "other settings leave it");
        boxes(&mut c, CoreEvent::Music(false));
        last = now[0];
        if !seen.contains(&last) {
            seen.push(last);
        }
    }
    assert_eq!(seen.len(), 4);
}

#[test]
fn happy_wakes_and_pets() {
    assert_eq!(calls(PetCommand::Happy { ms: 2800.0 }).calls, [Wake, Pet { ms: 2800.0, side: None }]);
}

#[test]
fn cross_sets_the_mood_and_happy_ends_it() {
    let mut c = core();
    let fx = pet(&mut c, PetCommand::Cross, 1000.0);
    assert_eq!(fx.calls, [Wake, mood(Some(Mood::Cross), None)]);
    assert!(c.snapshot().cross);
    let fx = pet(&mut c, PetCommand::Happy { ms: 1000.0 }, 1050.0);
    assert_eq!(fx.calls, [Wake, mood(None, None), Pet { ms: 1000.0, side: None }]);
    assert!(!c.snapshot().cross);
}

/// K114: the moods of the eyes need CatTyping+; without it a finished job is just happy.
#[test]
fn a_finished_job_plays_a_random_mood_only_with_plus() {
    let happy = Pet { ms: 2800.0, side: None };
    let run = |plus: bool| -> Vec<ModelCall> {
        let mut c = CatCore::new(&BehaviourSettings { scenes: plus, ..Default::default() }, 1, 12, 0.0);
        (1..=60).map(|i| pet(&mut c, PetCommand::Done, i as f64 * 6000.0).calls.pop().unwrap()).collect()
    };
    assert!(run(false).iter().all(|c| *c == happy));
    let played = run(true);
    assert!(played.windows(2).all(|w| w[0] != w[1]), "never the same twice in a row");
    assert!(played.contains(&happy));
    for m in [Mood::Sparkle, Mood::Stars, Mood::Idea, Mood::Drowsy] {
        assert!(played.iter().any(|c| matches!(c, SetMood { mood: Some(x), .. } if *x == m)), "{m:?}");
    }
    let mut free = CatCore::new(&BehaviourSettings { scenes: false, ..Default::default() }, 1, 12, 0.0);
    assert_eq!(pet(&mut free, PetCommand::Eyes(Mood::Stars), 1000.0), Effects::default());
}

#[test]
fn boop_plays_its_sound() {
    let fx = calls(PetCommand::Boop);
    assert_eq!(fx.calls, [Wake, mood(Some(Mood::Boop), Some(1650.0))]);
    assert_eq!(fx.sounds, [Sound::Boop]);
}

#[test]
fn meow_wakes_the_cat_and_opens_the_mouth_as_long_as_its_meow() {
    let fx = calls(PetCommand::Meow);
    let [Sound::Meow { n }] = fx.sounds[..] else { panic!("one meow: {:?}", fx.sounds) };
    assert_eq!(fx.calls, [Wake, mood(Some(Mood::Meow), Some(cat_core::behaviour::MEOW_MS[n]))]);
}

#[test]
fn chin_scratch_pets_with_hearts() {
    let fx = calls(PetCommand::ChinScratch { ms: 4000.0 });
    assert_eq!(fx.calls, [Wake, Pet { ms: 4000.0, side: None }, mood(Some(Mood::Chin), Some(4000.0))]);
}

#[test]
fn dizzy_sound_at_most_every_2400_ms() {
    let mut c = core();
    let a = pet(&mut c, PetCommand::Dizzy { ms: 3800.0 }, 1000.0);
    assert_eq!(a.calls, [Wake, mood(Some(Mood::Dizzy), Some(3800.0))]);
    assert_eq!(a.sounds, [Sound::Dizzy]);
    assert!(pet(&mut c, PetCommand::Dizzy { ms: 3800.0 }, 3000.0).sounds.is_empty());
    assert_eq!(pet(&mut c, PetCommand::Dizzy { ms: 3800.0 }, 3401.0).sounds, [Sound::Dizzy]);
}

#[test]
fn sleep_stops_every_idle_timer() {
    let mut c = core();
    assert_eq!(pet(&mut c, PetCommand::Sleep, 1000.0).calls, [FastForwardToSleep]);
    assert_eq!(c.next_timer_ms(), None);
    assert!(c.tick(1_000_000.0).calls.is_empty());
}

#[test]
fn curious_and_call_name_stare() {
    assert_eq!(calls(PetCommand::Curious).calls, [Wake, Stare]);
    assert_eq!(calls(PetCommand::CallName).calls, [Wake, Stare]);
}

#[test]
fn wake_only_wakes() {
    assert_eq!(calls(PetCommand::Wake).calls, [Wake]);
}

#[test]
fn tail_pat_flicks_the_tail() {
    assert_eq!(calls(PetCommand::TailPat).calls, [Wake, PlayAct(Act::Tail)]);
}

#[test]
fn remote_pet_takes_the_side_from_x() {
    let left = calls(PetCommand::RemotePet { zone: PetZone::Head, x: 0.3 });
    assert_eq!(left.calls, [Pet { ms: 1500.0, side: Some(-1) }]);
    let right = calls(PetCommand::RemotePet { zone: PetZone::Chin, x: 0.8 });
    assert_eq!(right.calls, [Pet { ms: 1500.0, side: Some(1) }]);
}

#[test]
fn remote_tap_pets_the_head_and_twitches_an_ear_elsewhere() {
    assert_eq!(calls(PetCommand::RemoteTap { zone: TapZone::Head }).calls, [Wake, Pet { ms: 1200.0, side: None }]);
    for zone in [TapZone::Nose, TapZone::Tail, TapZone::Chin, TapZone::Body] {
        assert_eq!(calls(PetCommand::RemoteTap { zone }).calls, [Wake, PlayAct(Act::Ear)], "{zone:?}");
    }
}

#[test]
fn privacy_blocks_boop_chin_dizzy_and_meow() {
    let mut c = core();
    c.handle(CoreEvent::Privacy(true), 500.0, &NoHit);
    for cmd in [PetCommand::Boop, PetCommand::ChinScratch { ms: 2800.0 }, PetCommand::Dizzy { ms: 3800.0 }, PetCommand::Meow] {
        assert_eq!(pet(&mut c, cmd, 1000.0), Effects::default(), "{cmd:?}");
    }
}

#[test]
fn interactions_map_to_commands_and_drag_events() {
    let map = |v| PetCommand::from_interaction(&v);
    assert_eq!(map(json!({"kind": "emotion", "emotion": "Hearts"})), [CoreEvent::Pet(PetCommand::ChinScratch { ms: 2800.0 })]);
    assert_eq!(map(json!({"kind": "emotion", "emotion": "dizzy", "durationMs": 100})), [CoreEvent::Pet(PetCommand::Dizzy { ms: 3800.0 })]);
    assert_eq!(map(json!({"kind": "emotion", "emotion": "Meow"})), [CoreEvent::Pet(PetCommand::Meow)]);
    assert_eq!(map(json!({"kind": "emotion", "emotion": "Idea"})), [CoreEvent::Pet(PetCommand::Eyes(Mood::Idea))]);
    assert_eq!(map(json!({"kind": "emotion", "emotion": "drowsy"})), [CoreEvent::Pet(PetCommand::Eyes(Mood::Drowsy))]);
    assert_eq!(map(json!({"kind": "emotion", "emotion": "nope"})), []);
    assert_eq!(map(json!({"kind": "pet", "zone": "head"})), [CoreEvent::Pet(PetCommand::RemotePet { zone: PetZone::Head, x: 0.0 })]);
    assert_eq!(map(json!({"kind": "tap", "zone": "paw"})), []);
    assert_eq!(
        map(json!({"kind": "drag", "vx": 2})),
        [CoreEvent::Drag { on: true }, CoreEvent::DragVelocity { vx: 2.0, vy: 0.0 }]
    );
    assert_eq!(map(json!({"kind": "drag", "active": 1})), [CoreEvent::Drag { on: true }]);
    assert_eq!(map(json!({"kind": "callName"})), [CoreEvent::Pet(PetCommand::CallName)]);
    assert_eq!(map(json!(null)), []);
}

#[test]
fn glass_paw_presses_slides_and_turns_only_on_a_new_press() {
    let near = |(p, s): (bool, f64), (wp, ws): (bool, f64)| p == wp && (s - ws).abs() < 1e-12;
    let mut st = GlassPaw::default();
    assert!(near(glass_paws::step(&mut st, 0.0, 1, false), (true, 0.0)));
    assert_eq!(st.dir, 1);
    assert!(near(glass_paws::step(&mut st, 300.0, 1, false), (true, 0.5)));
    assert!(near(glass_paws::step(&mut st, 600.0, 1, false), (false, 0.0)));
    // Mid-stroke flip waits for the next press.
    assert!(near(glass_paws::step(&mut st, 800.0, -1, false), (false, 0.5)));
    assert_eq!(st.dir, 1);
    assert!(near(glass_paws::step(&mut st, 1150.0, -1, false), (true, 0.25)));
    assert_eq!(st.dir, -1);
    let mut still = GlassPaw::default();
    assert!(near(glass_paws::step(&mut still, 12_345.0, 1, true), (true, 0.5)));
}

#[test]
fn an_event_fires_the_timers_due_before_it() {
    // The yawn is due at 180 s; a key read off the channel just after it, before any tick, still gets the yawn first.
    let mut c = core();
    let fx = c.handle(CoreEvent::Key { vk: 0x41, down: true, repeat: false }, 180_000.4, &NoHit);
    assert!(fx.calls.contains(&PlayAct(Act::Yawn)), "{:?}", fx.calls);
    let yawn = fx.calls.iter().position(|c| *c == PlayAct(Act::Yawn)).unwrap();
    let input = fx.calls.iter().position(|c| matches!(c, SetInput { .. })).unwrap();
    assert!(yawn < input);
}

/// Every call the core makes from `from` to `to`, ticking each 100 ms.
fn run_calls(c: &mut CatCore, from: f64, to: f64) -> Vec<ModelCall> {
    let mut out = Vec::new();
    let mut t = from;
    while t <= to {
        out.extend(c.tick(t).calls);
        t += 100.0;
    }
    out
}

fn starts_scene(calls: &[ModelCall]) -> bool {
    calls.iter().any(|c| matches!(c, IdleScene(Some(_))))
}

#[test]
fn a_paused_cat_starts_no_idle_scene() {
    // Left alone, the core starts an idle scene within the first few minutes.
    assert!(starts_scene(&run_calls(&mut core(), 100.0, 300_000.0)));
    let mut c = core();
    c.handle(CoreEvent::Pause(true), 50.0, &NoHit);
    assert!(!starts_scene(&run_calls(&mut c, 100.0, 300_000.0)));
}

#[test]
fn trackpad_contacts_count_as_activity() {
    // cat3dEngine.onTrackpad: touch() restarts the idle clocks (the yawn due at 180 s moves out), then the mouse's rule.
    let mut c = core();
    let fx = c.handle(CoreEvent::PadContact, 160_000.0, &NoHit);
    assert_eq!(fx.calls.last(), Some(&MouseMoved)); // after the timers due before it
    assert!(!run_calls(&mut c, 160_100.0, 190_000.0).contains(&PlayAct(Act::Yawn)));
    let mut idle = core();
    assert!(run_calls(&mut idle, 100.0, 190_000.0).contains(&PlayAct(Act::Yawn)));
}

#[test]
fn a_cat_that_leaves_the_mouse_alone_only_watches() {
    let press = CoreEvent::Button { button: Button::Left, down: true };
    let buttons = |fx: &Effects| fx.calls.iter().rev().find_map(|c| match c {
        SetInput { buttons, .. } => Some(buttons.len()),
        _ => None,
    });
    let mut c = core();
    assert_eq!(buttons(&c.handle(press.clone(), 400.0, &NoHit)), Some(1));
    // Switched off with a button down: the paw lets go.
    let off = BehaviourSettings { use_mouse: false, ..BehaviourSettings::default() };
    assert_eq!(buttons(&c.handle(CoreEvent::Settings(Box::new(off)), 500.0, &NoHit)), Some(0));
    c.handle(CoreEvent::Button { button: Button::Left, down: false }, 550.0, &NoHit);
    for ev in [CoreEvent::MouseMove { x: 5.0, y: 5.0 }, CoreEvent::PadContact, press, CoreEvent::Wheel { dy: 1, glass: 0, still: false }] {
        assert_eq!(c.handle(ev, 600.0, &NoHit).calls, [Wake]);
    }
    // Scrolling still swipes on the glass, without the mouse even while the pointer moves.
    let swipe = c.handle(CoreEvent::Wheel { dy: 1, glass: 1, still: false }, 650.0, &NoHit);
    assert_eq!(swipe.calls, [Wheel { delta: 1, glass: 1, still: true }]);
    let looks = c.handle(CoreEvent::Cursor { rel_x: 1.0, rel_y: 0.5, over_cat: false }, 700.0, &NoHit);
    assert_eq!(looks.calls, [LookAt { x: 1.0, y: 0.0 }]);
}

fn with_gaze(gaze: Gaze) -> CatCore {
    let mut c = core();
    c.handle(CoreEvent::Settings(Box::new(BehaviourSettings { gaze, ..BehaviourSettings::default() })), 500.0, &NoHit);
    c
}

#[test]
fn direct_gaze_follows_the_pointer_outside_the_window() {
    let mut c = with_gaze(Gaze::Window);
    assert_eq!(c.handle(CoreEvent::ScreenCursor { x: 0.5, y: 0.0 }, 1000.0, &NoHit).calls, []);
    let fx = c.handle(CoreEvent::Cursor { rel_x: 4.0, rel_y: 0.5, over_cat: false }, 1000.0, &NoHit);
    assert_eq!(fx.calls, [LookAt { x: 7.0, y: 0.0 }]);
}

#[test]
fn centered_gaze_hands_the_screen_position_to_the_model_until_switched_off() {
    let mut c = with_gaze(Gaze::Screen);
    let ev = CoreEvent::ScreenCursor { x: 0.5, y: -0.2 };
    assert_eq!(c.handle(ev.clone(), 1000.0, &NoHit).calls, [ScreenLook(Some((0.5, -0.2)))]);
    let direct = BehaviourSettings { gaze: Gaze::Window, ..BehaviourSettings::default() };
    let fx = c.handle(CoreEvent::Settings(Box::new(direct)), 1100.0, &NoHit);
    assert!(fx.calls.contains(&ScreenLook(None)), "{:?}", fx.calls);
    assert_eq!(c.handle(ev, 1200.0, &NoHit).calls, []);
}

#[test]
fn a_docked_cat_looks_straight_at_the_pointer() {
    let mut c = with_gaze(Gaze::Screen);
    c.handle(CoreEvent::PeekEdge(PeekEdge::Right), 1000.0, &NoHit);
    assert_eq!(c.handle(CoreEvent::ScreenCursor { x: 0.5, y: 0.0 }, 3000.0, &NoHit).calls, []);
}

#[test]
fn pick_scene_splits_the_draws_in_eighths() {
    assert_eq!(pick_scene(0.0, None, &[], 60_000.0), IdleScene::Butterfly);
    assert_eq!(pick_scene(0.13, None, &[], 60_000.0), IdleScene::Keyboard);
    assert_eq!(pick_scene(0.26, None, &[], 60_000.0), IdleScene::Robot);
    assert_eq!(pick_scene(0.38, None, &[], 60_000.0), IdleScene::Party);
    assert_eq!(pick_scene(0.51, None, &[], 60_000.0), IdleScene::Arcade);
    assert_eq!(pick_scene(0.63, None, &[], 60_000.0), IdleScene::Leaf);
    assert_eq!(pick_scene(0.76, None, &[], 60_000.0), IdleScene::Coffee);
    assert_eq!(pick_scene(0.88, None, &[], 60_000.0), IdleScene::Sushi);
}

#[test]
fn a_scene_that_played_or_does_not_fit_is_not_drawn() {
    let drawn = |played: &[IdleScene], room: f64| {
        let mut kinds: Vec<IdleScene> = (0..700).map(|i| pick_scene(f64::from(i) / 700.0, None, played, room)).collect();
        kinds.dedup();
        kinds
    };
    use IdleScene::*;
    assert_eq!(drawn(&[], 60_000.0), [Butterfly, Keyboard, Robot, Party, Arcade, Leaf, Coffee, Sushi]);
    assert_eq!(drawn(&[], 29_999.0), [Butterfly, Keyboard, Party, Arcade, Leaf, Coffee, Sushi]);
    assert_eq!(drawn(&[], 24_999.0), [Butterfly, Keyboard, Party, Arcade, Leaf, Coffee]);
    assert_eq!(drawn(&[], 21_999.0), [Butterfly, Keyboard, Arcade, Leaf]);
    assert_eq!(drawn(&[Leaf, Butterfly], 60_000.0), [Keyboard, Robot, Party, Arcade, Coffee, Sushi]);
    assert_eq!(drawn(&[Arcade], 60_000.0), [Butterfly, Keyboard, Robot, Party, Leaf, Coffee, Sushi]);
    // The arcade is played on the keyboard, which is gone after its own scene.
    assert_eq!(drawn(&[Keyboard, Robot], 60_000.0), [Butterfly, Party, Leaf, Coffee, Sushi]);
}

#[test]
fn a_forced_scene_replaces_the_draw() {
    assert_eq!(pick_scene(0.1, Some(IdleScene::Robot), &[], 60_000.0), IdleScene::Robot);
    assert_eq!(pick_scene(0.9, Some(IdleScene::Leaf), &[IdleScene::Leaf], 60_000.0), IdleScene::Leaf);
    assert_eq!(pick_scene(0.9, Some(IdleScene::Keyboard), &[IdleScene::Keyboard], 60_000.0), IdleScene::Butterfly);
}

/// The scenes started in `calls`, with their lengths.
fn scenes(calls: &[ModelCall]) -> Vec<(IdleScene, f64)> {
    calls.iter().filter_map(|c| if let IdleScene(Some(s)) = c { Some(*s) } else { None }).collect()
}

#[test]
fn a_forced_robot_plays_30_s_then_not_again_until_input() {
    let mut c = core();
    c.force_scene(Some(IdleScene::Robot));
    let spell = scenes(&run_calls(&mut c, 100.0, 300_000.0));
    assert_eq!(spell[0], (IdleScene::Robot, 30_000.0));
    assert!(spell[1..].iter().all(|(kind, _)| *kind != IdleScene::Robot), "{spell:?}");
    let fx = c.handle(CoreEvent::Key { vk: 0x41, down: true, repeat: false }, 300_050.0, &NoHit);
    assert!(fx.calls.contains(&IdleScene(None)), "{:?}", fx.calls);
    assert_eq!(scenes(&run_calls(&mut c, 300_100.0, 600_000.0))[0], (IdleScene::Robot, 30_000.0));
}

#[test]
fn robot_scenes_come_up_about_a_sixth_of_the_time() {
    // Seeds 0..300 differ in their low bits only and the first draw reads the top ones: spread them first.
    let robots = (0..300u64)
        .filter(|&seed| {
            let mut c = CatCore::new(&BehaviourSettings::default(), seed.wrapping_mul(0x2545_f491_4f6c_dd1d), 12, 0.0);
            c.tick(0.0);
            scenes(&run_calls(&mut c, 100.0, 21_000.0))[0].0 == IdleScene::Robot
        })
        .count();
    assert!((30..=70).contains(&robots), "{robots} of 300");
}

/// K126: three different scenes at any hour, 10 to 20 s apart with four to six small acts between, then one every 5 s, a yawn, sleep.
#[test]
fn an_idle_spell_has_three_scenes_then_small_acts_until_sleep() {
    for seed in 0..200u64 {
        for (hour, yawn, sleep) in [(12, 180_000.0, 210_000.0), (2, 150_000.0, 180_000.0)] {
            let mut c = CatCore::new(&BehaviourSettings::default(), seed.wrapping_mul(0x2545_f491_4f6c_dd1d), hour, 0.0);
            c.tick(0.0);
            let (mut kinds, mut spans, mut acts, mut yawns, mut t) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), 0.0);
            while t < 400_000.0 {
                t += 100.0;
                for call in c.tick(t).calls {
                    match call {
                        IdleScene(Some((kind, len))) => {
                            assert!(!kinds.contains(&kind), "{kind:?} twice, seed {seed}, hour {hour}");
                            kinds.push(kind);
                            spans.push((t, t + len));
                        }
                        PlayAct(Act::Yawn) => yawns.push(t),
                        PlayAct(_) => acts.push(t),
                        _ => {}
                    }
                }
            }
            let at = format!("seed {seed}, hour {hour}: {spans:?} {acts:?}");
            assert_eq!((spans.len(), &yawns[..]), (3, &[yawn][..]), "{at}");
            assert_eq!(spans[0].0, 20_000.0, "{at}");
            assert_eq!(acts[..2], [15_000.0, 18_000.0], "{at}");
            for w in spans.windows(2) {
                let (end, next) = (w[0].1, w[1].0);
                assert!((9_800.0..=20_200.0).contains(&(next - end)), "{at}");
                assert!((4..=6).contains(&acts.iter().filter(|a| (end - 100.0..next).contains(*a)).count()), "{at}");
            }
            assert!(!acts.iter().any(|a| spans.iter().any(|s| (s.0..s.1 - 100.0).contains(a))), "an act in a scene, {at}");
            let mut last: Vec<f64> = acts.iter().chain(&yawns).copied().filter(|a| *a > spans[2].1).collect();
            last.sort_by(f64::total_cmp);
            assert!(last.windows(2).all(|w| (2_900.0..=8_100.0).contains(&(w[1] - w[0]))), "{at}");
            assert!((sleep - 5_100.0..=sleep).contains(last.last().unwrap()), "{at}");
        }
    }
}

/// Nothing in the first 15 s after input, then one or two acts, each over before the first scene.
#[test]
fn one_or_two_small_acts_come_before_the_first_scene() {
    let (mut c, mut spells) = (core(), Vec::new());
    for i in 0..7 {
        let t0 = f64::from(i) * 25_000.0;
        c.handle(CoreEvent::MouseMove { x: f64::from(i), y: 5.0 }, t0, &NoHit);
        assert!(!run_calls(&mut c, t0 + 100.0, t0 + 14_900.0).iter().any(|c| matches!(c, PlayAct(_) | IdleScene(Some(_)))));
        let acts: Vec<Act> = run_calls(&mut c, t0 + 15_000.0, t0 + 19_900.0).iter().filter_map(|c| if let PlayAct(a) = c { Some(*a) } else { None }).collect();
        assert!(matches!(acts.len(), 1 | 2) && (acts.len() == 1 || !acts.contains(&Act::Lick)), "{acts:?}");
        spells.push(acts.len());
    }
    assert!(spells.contains(&1) && spells.contains(&2), "{spells:?}");
}

/// K112: a cat without CatTyping+ keeps its small acts and its yawn, and plays no scene.
#[test]
fn without_scenes_the_cat_only_acts_and_yawns() {
    let yawn = |calls: &[ModelCall]| calls.iter().position(|c| *c == PlayAct(Act::Yawn));
    for seed in 0..50u64 {
        let settings = BehaviourSettings { scenes: false, ..BehaviourSettings::default() };
        let mut c = CatCore::new(&settings, seed.wrapping_mul(0x2545_f491_4f6c_dd1d), 12, 0.0);
        c.tick(0.0);
        let calls = run_calls(&mut c, 100.0, 600_000.0);
        assert_eq!(scenes(&calls), [], "seed {seed}");
        assert!(calls[..yawn(&calls).expect("it yawns")].iter().filter(|c| matches!(c, PlayAct(_))).count() >= 4, "seed {seed}: {calls:?}");
    }
}
