//! One scenario per pet command (calls and sounds), the interaction mapping, and the glass paw steps.
use cat_core::behaviour::glass_paws::{self, GlassPaw};
use cat_core::behaviour::{
    Act, BehaviourSettings, CatCore, Effects, Gaze, ModelCall, ModelProbe, Mood, PeekEdge, PetCommand, PetZone, Sound, TapZone,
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
    // The yawn is due at 120 s; a key read off the channel just after it, before any tick, still gets the yawn first.
    let mut c = core();
    let fx = c.handle(CoreEvent::Key { vk: 0x41, down: true, repeat: false }, 120_000.4, &NoHit);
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
    // cat3dEngine.onTrackpad: touch() restarts the idle clocks (the yawn due at 120 s moves out), then the mouse's rule.
    let mut c = core();
    let fx = c.handle(CoreEvent::PadContact, 100_000.0, &NoHit);
    assert_eq!(fx.calls.last(), Some(&MouseMoved)); // after the timers due before it
    assert!(!run_calls(&mut c, 100_100.0, 130_000.0).contains(&PlayAct(Act::Yawn)));
    let mut idle = core();
    assert!(run_calls(&mut idle, 100.0, 130_000.0).contains(&PlayAct(Act::Yawn)));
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
