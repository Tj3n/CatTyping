use super::*;
use glam::Mat4;

pub(super) fn key(vk: u32, down: bool) -> CoreEvent {
    CoreEvent::Key { vk, down, repeat: false }
}

fn fixtures() -> serde_json::Value {
    serde_json::from_str(include_str!("../../tests/fixtures/three-r124.json")).unwrap()
}

pub(super) fn settled_cat() -> Cat3d {
    let mut c = Cat3d::new(420.0, 440.0, 0.0);
    for i in 1..=60 {
        c.animate(i as f64 * 16.0);
    }
    c
}

#[test]
fn key_at_matches_three_on_bare_keys() {
    let mut c = settled_cat();
    for p in fixtures()["key_at"].as_array().unwrap() {
        let ndc: Vec<f64> = p["ndc"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        let expected = p["code"].as_str();
        assert_eq!(c.key_at(ndc[0], ndc[1]), expected, "at {ndc:?}");
    }
}

#[test]
fn key_at_early_out_changes_nothing() {
    let mut c = settled_cat();
    // Fill the sphere cache on the settled pose, so the press below has to drop stale spheres.
    c.key_at(0.0, 0.6);
    c.handle(&key(0x46, true), 1000.0);
    for i in 1..=10 {
        c.animate(1000.0 + i as f64 * 16.0);
    }
    // The paw now rests on F: a fine grid round F, where a stale leg sphere would let a key show through.
    let k = &c.keys[c.key_index("KeyF").unwrap()];
    let f = c.camera().project_point3(c.world[c.keyboard].transform_point3(DVec3::new(k.x, k.y, k.z)));
    let mut points: Vec<(f64, f64)> = (0..=20).flat_map(|i| (0..=20).map(move |j| (i as f64 / 10.0 - 1.0, j as f64 / 10.0 - 1.0))).collect();
    points.extend((-15..=15).flat_map(|i| (-25..=10).map(move |j| (f.x + i as f64 * 0.01, -f.y + j as f64 * 0.01))));
    let mut paw = 0;
    let scene = c.pick_scene();
    for (x, y) in points {
        let fast = scene.pick(x, y, true);
        assert_eq!(fast, scene.pick(x, y, false), "at ({x}, {y})");
        paw += (fast.is_none() && (x - f.x).abs() < 0.15 && (y + f.y).abs() < 0.1) as usize;
    }
    assert!(paw > 0, "the grid round F should cross the paw");
}


enum Ev {
    Core(CoreEvent),
    Resize(u32, u32, f32),
    Cap(u32),
}

/// Draw lists, frame gaps and moved-vertex checksums over a scripted timeline (K54 trace fixture).
fn trace() -> serde_json::Value {
    use serde_json::json;
    let m4 = |m: &Mat4| m.to_cols_array().to_vec();
    let side = |s: Side| format!("{s:?}");
    let events: Vec<(f64, Ev)> = vec![
        (100.0, Ev::Core(CoreEvent::Cursor { rel_x: 0.3, rel_y: 0.4, over_cat: false })),
        (120.0, Ev::Core(CoreEvent::MouseMove { x: 500.0, y: 300.0 })),
        (140.0, Ev::Core(CoreEvent::MouseMove { x: 530.0, y: 310.0 })),
        (200.0, Ev::Core(key(0x46, true))),
        (260.0, Ev::Core(key(0x4a, true))),
        (330.0, Ev::Core(key(0x46, false))),
        (400.0, Ev::Core(CoreEvent::Button { button: Button::Left, down: true })),
        (450.0, Ev::Core(CoreEvent::Wheel { dy: -120, glass: 0, still: false })),
        (500.0, Ev::Core(CoreEvent::Button { button: Button::Left, down: false })),
        (520.0, Ev::Core(key(0x4a, false))),
        (600.0, Ev::Core(key(0x20, true))),
        (700.0, Ev::Core(key(0x20, false))),
        (800.0, Ev::Core(CoreEvent::Cursor { rel_x: -0.5, rel_y: 1.5, over_cat: false })),
        (850.0, Ev::Core(key(0x5b, true))),
        (870.0, Ev::Core(key(0x43, true))),
        (1000.0, Ev::Resize(630, 660, 1.5)),
        (1100.0, Ev::Cap(30)),
        (2200.0, Ev::Core(key(0x43, false))),
        (2300.0, Ev::Core(key(0x5b, false))),
        (2400.0, Ev::Core(CoreEvent::Cursor { rel_x: 0.5, rel_y: 0.5, over_cat: true })),
        (2450.0, Ev::Core(CoreEvent::MouseMove { x: 700.0, y: 500.0 })),
    ];
    let mut c = Cat3d::new(420.0, 440.0, 0.0);
    let mut frames = Vec::new();
    let mut next = 0;
    for f in 1..=190 {
        let t = f as f64 * 16.0;
        while next < events.len() && events[next].0 <= t {
            match &events[next].1 {
                Ev::Core(ev) => c.handle(ev, events[next].0),
                Ev::Resize(w, h, s) => c.resize(*w, *h, *s),
                Ev::Cap(cap) => c.set_fps_cap(*cap),
            }
            next += 1;
        }
        c.animate(t);
        let moved: Vec<serde_json::Value> = c.take_dirty().into_iter().map(|m| {
            let (mut sum, mut weighted) = (0.0f64, 0.0f64);
            for (i, p) in c.meshes()[m].positions.iter().enumerate() {
                for v in p {
                    sum += *v as f64;
                    weighted += (i + 1) as f64 * *v as f64;
                }
            }
            json!([m, sum, weighted])
        }).collect();
        let mut frame = json!({ "t": t, "gap": c.frame_gap_ms(t), "moved": moved });
        if f % 12 == 0 {
            let l = c.draw_list();
            frame["list"] = json!({
                "view_proj": m4(&l.view_proj), "rim": l.rim, "outline_px": l.outline_px,
                "items": l.items.iter().map(|i| json!([i.mesh, m4(&i.world), i.color, side(i.side), i.layer, i.order])).collect::<Vec<_>>(),
                "caps": l.caps.iter().map(|g| json!([g.mesh, m4(&g.world), g.instances.iter().map(|k| json!([k.offset, k.color])).collect::<Vec<_>>()])).collect::<Vec<_>>(),
            });
            frame["keys"] = json!([c.key_at(0.0, 0.6), c.key_at(0.1, 0.65), c.key_at(-0.2, 0.7)]);
        }
        frames.push(frame);
    }
    json!(frames)
}

#[test]
fn cat3d_is_deterministic() {
    // Same events at the same times: the same draw lists, gaps, vertices and picks (two models, two hash seeds).
    assert_eq!(serde_json::to_string(&trace()).unwrap(), serde_json::to_string(&trace()).unwrap());
}

#[test]
fn spike_trace_matches_fixture() {
    // Compared as text: serde_json's default float parser can be one ulp off, its printer is exact.
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/spike-trace.json");
    let got = serde_json::to_string(&trace()).unwrap();
    if std::env::var("UPDATE_TRACE").is_ok() {
        std::fs::write(&path, &got).unwrap();
    }
    assert!(got == std::fs::read_to_string(&path).unwrap(), "trace differs from {}", path.display());
}

#[test]
fn key_at_on_head_is_none() {
    let mut c = settled_cat();
    let h = c.head_ndc();
    assert!(h.x.abs() < 1.0 && h.y.abs() < 1.0);
    assert_eq!(c.key_at(h.x, h.y), None);
}

#[test]
fn frame_gap_follows_input() {
    // The model: pointer only after 2.2 s without keys, full rate right after a key.
    let mut c = Cat3d::new(420.0, 440.0, 0.0);
    c.handle(&CoreEvent::MouseMove { x: 100.0, y: 100.0 }, 10_000.0);
    assert_eq!(c.frame_gap_ms(10_000.0), 33.0);
    c.handle(&key(0x46, true), 10_000.0);
    assert_eq!(c.frame_gap_ms(10_016.0), 16.0);
    c.handle(&key(0x46, false), 10_100.0);
    assert_eq!(c.frame_gap_ms(13_000.0), 33.0);
    assert_eq!(c.frame_gap_ms(30_000.0), 66.0);
}

#[test]
fn key_press_sinks_and_glow_fades() {
    let mut c = settled_cat();
    let t0 = 2000.0;
    c.handle(&key(0x46, true), t0);
    let mut t = t0;
    while t < t0 + 120.0 {
        t += 16.0;
        c.animate(t);
    }
    let (y, glow) = c.key("KeyF");
    assert!((y - 0.1).abs() < 1e-9, "sunk cap y {y}");
    assert_eq!(glow, 1.0);
    c.handle(&key(0x46, false), t);
    while t < t0 + 420.0 {
        t += 16.0;
        c.animate(t);
    }
    let (y, glow) = c.key("KeyF");
    assert!((y - 0.145).abs() < 1e-9, "risen cap y {y}");
    assert_eq!(glow, 0.0);
}

#[test]
fn press_unknown_code_uses_fallback() {
    let mut c = settled_cat();
    let before = c.paw_pos(L);
    c.handle(&key(0x7c, true), 2000.0); // F13: not on the board
    for i in 1..=10 {
        c.animate(2000.0 + i as f64 * 16.0);
    }
    assert!(c.paw_pos(L).distance(before) > 0.05 || c.paw_pos(R).distance(PAW_REST[R]) > 0.05);
}

/// K107: privacy mode raises a paw over the eyes and lowers it again when the mode ends.
#[test]
fn privacy_raises_a_paw_over_the_eyes_and_takes_it_back() {
    let mut c = settled_cat();
    let t0 = 1000.0;
    c.call(&ModelCall::SetSecure(true), t0);
    for i in 1..=90 {
        c.animate(t0 + i as f64 * 16.0);
    }
    // The mouse's paw is the left one by default: the right paw covers, the left rests.
    assert_eq!(c.legs[R].mode, PawMode::Cover);
    assert_eq!(c.legs[L].mode, PawMode::Rest);
    // The paw sits over the right eye, a little in front of the face (paw_pos is in catGroup space).
    let eye = c.eye_point(R);
    let paw = c.paw_pos(R) + DVec3::new(0.0, 0.0, CAT_Z);
    assert!(paw.distance(eye) < 0.3, "the paw is over the eye: {paw} vs {eye}");
    assert!(paw.z > eye.z, "in front of the face: {paw} vs {eye}");
    // The mode ends: the paw goes back to rest.
    let t1 = t0 + 90.0 * 16.0;
    c.call(&ModelCall::SetSecure(false), t1);
    for i in 1..=90 {
        c.animate(t1 + i as f64 * 16.0);
    }
    assert_eq!(c.legs[R].mode, PawMode::Rest);
    assert!(c.paw_pos(R).distance(PAW_REST[R]) < 0.05, "back at rest: {}", c.paw_pos(R));
}

/// K107: the covering paw is the one away from the mouse's paw, even while the mouse is in use.
#[test]
fn privacy_covers_with_the_paw_away_from_the_mouse() {
    let mut c = settled_cat();
    // The left-handed setting moves the mouse to the right of the desk: the right paw works it.
    c.call(&ModelCall::SetOptions(vec![Opt::LeftMouse(true)]), 1000.0);
    c.handle(&CoreEvent::MouseMove { x: 100.0, y: 100.0 }, 1016.0);
    c.call(&ModelCall::SetSecure(true), 1032.0);
    for i in 1..=90 {
        c.animate(1032.0 + i as f64 * 16.0);
    }
    assert_eq!(c.legs[L].mode, PawMode::Cover);
    assert_eq!(c.legs[R].mode, PawMode::Mouse);
}

#[test]
fn look_far_pointer_is_limited() {
    let mut c = settled_cat();
    let mut t = 1000.0;
    for _ in 0..125 {
        c.handle(&CoreEvent::Cursor { rel_x: -30.0, rel_y: 5.0, over_cat: false }, t);
        t += 16.0;
        c.animate(t);
    }
    assert!(c.turn().abs() <= 0.4 + 1e-9, "turn {}", c.turn());
    assert!(c.turn() < -0.1, "turns toward the pointer: {}", c.turn());
}

/// The gaze once settled, the pointer at `at` (-1..1 over the stage) and `screen` from the middle of the monitor.
fn settled_gaze(at: (f64, f64), screen: Option<(f64, f64)>) -> DVec2 {
    let mut c = settled_cat();
    c.call(&ModelCall::ScreenLook(screen), 1000.0);
    for i in 0..125 {
        let t = 1000.0 + i as f64 * 16.0;
        c.call(&ModelCall::LookAt { x: at.0, y: at.1 }, t);
        c.animate(t + 16.0);
    }
    c.gaze
}

#[test]
fn centered_gaze_is_from_the_middle_of_the_screen_and_direct_near_the_cat() {
    // The cat in the bottom right corner, the pointer in the middle of the screen: no rolled eyes.
    let far = (-6.0, -4.0);
    assert!(settled_gaze(far, None).x < -0.4);
    assert!(settled_gaze(far, Some((0.0, 0.0))).length() < 0.02);
    // Right of the middle, still left of the cat.
    assert!(settled_gaze(far, Some((0.6, 0.0))).x > 0.3);
    // On the cat's face both modes agree.
    let near = (0.3, -0.3);
    assert!(settled_gaze(near, Some((0.9, 0.9))).distance(settled_gaze(near, None)) < 1e-9);
}

#[test]
fn pick_scene_matches_the_model_and_keeps_its_frame() {
    let mut c = settled_cat();
    let before = c.pick_scene();
    let grid: Vec<(f64, f64)> = (0..=40).flat_map(|i| (0..=40).map(move |j| (i as f64 / 20.0 - 1.0, j as f64 / 20.0 - 1.0))).collect();
    let keys_before: Vec<_> = grid.iter().map(|&(x, y)| c.key_at(x, y)).collect();
    // The F paw comes down: the model moves on, the old scene keeps answering for its own frame.
    c.handle(&key(0x46, true), 1000.0);
    for i in 1..=10 {
        c.animate(1000.0 + i as f64 * 16.0);
    }
    let after = c.pick_scene();
    let mut changed = 0;
    for (i, &(x, y)) in grid.iter().enumerate() {
        assert_eq!(before.key_at(x, y), keys_before[i], "old frame at ({x}, {y})");
        let now = c.key_at(x, y);
        assert_eq!(after.key_at(x, y), now, "new frame at ({x}, {y})");
        changed += (now != keys_before[i]) as usize;
    }
    assert!(changed > 0, "the paw should cover a key it did not cover before");
    fn send_sync<T: Send + Sync>(_: &T) {}
    send_sync(&after);
}

/// A mesh that moves while a published PickScene still holds it is copied (positions), but its indices stay shared.
#[test]
fn moving_meshes_keep_sharing_indices_with_the_pick_scene() {
    let mut c = settled_cat();
    let held = c.pick_scene();
    c.handle(&key(0x46, true), 1000.0);
    for i in 1..=10 {
        c.animate(1000.0 + i as f64 * 16.0);
    }
    let mut moved = 0;
    for (m, old) in c.meshes().iter().zip(&held.meshes) {
        if !std::sync::Arc::ptr_eq(m, old) {
            moved += 1;
            assert_eq!(m.indices.as_ptr(), old.indices.as_ptr(), "indices copied");
        }
    }
    assert!(moved > 0, "the paw should move some mesh");
}

/// Publishing a PickScene every frame must not walk the vertices of meshes that move every frame: their bounding
/// spheres are left to key_at, which needs them only when asked. A mesh that stopped moving is cached again.
#[test]
fn pick_scene_leaves_moving_spheres_to_key_at() {
    let mut c = settled_cat();
    c.handle(&key(0x46, true), 1000.0);
    c.animate(1016.0);
    let moving = c.take_dirty();
    assert!(!moving.is_empty());
    let scene = c.pick_scene();
    for &m in &moving {
        assert!(scene.spheres[m].is_none(), "mesh {m} moved this frame");
    }
    let static_mesh = (0..c.meshes().len()).find(|m| !moving.contains(m)).unwrap();
    assert!(scene.spheres[static_mesh].is_some());
    // Nothing moved since: the next scene caches them.
    let again = c.pick_scene();
    assert!(moving.iter().all(|&m| again.spheres[m].is_some()));
}

#[test]
fn a_skipped_attempt_run_late_matches_one_run_on_time() {
    // Pointer-only pacing cuts every other display frame short. One cat gets every display frame (the JS); the
    // other only the drawn ones and the calls, as the runtime drives it: it must end up in the same pose.
    use cat_core::behaviour::ModelCall;
    let (mut every, mut drawn) = (Cat3d::with_seed(630.0, 660.0, 0.0, 9), Cat3d::with_seed(630.0, 660.0, 0.0, 9));
    let mut draws = 0;
    for i in 1..400 {
        let t = i as f64 * 16.0;
        if i % 5 == 0 {
            let a = t / 700.0;
            for c in [ModelCall::PointerMoved { x: 900.0 + 150.0 * a.cos(), y: 500.0 + 150.0 * a.sin() }, ModelCall::MouseMoved] {
                every.call(&c, t - 3.0);
                drawn.call(&c, t - 3.0);
            }
        }
        if every.animate(t) {
            assert!(drawn.animate(t), "drawn at {t}");
            draws += 1;
            let (a, b) = (every.named_nodes(), drawn.named_nodes());
            assert!(a.iter().zip(&b).all(|(x, y)| x.0 == y.0 && x.1 == y.1 && x.2 == y.2), "pose differs at {t}");
        }
    }
    assert!(draws > 150 && draws < 399, "{draws} drawn: pacing never cut a frame short");
}

#[test]
fn typing_draws_every_display_frame_when_the_runtime_wakes_late() {
    // The runtime wakes a little after next_frame_at. While typing the gap is one display frame: the skipped
    // attempt draws, and that draw must reach the screen (it once came back false, halving the frame rate).
    use cat_core::behaviour::ModelCall;
    for late in [0.01, 0.5, 3.0] {
        let mut cat = Cat3d::with_seed(630.0, 660.0, 0.0, 5);
        let (mut now, mut draws, mut down) = (0.0, 0, false);
        while now < 2000.0 {
            if ((now / 50.0) as i64 % 2 == 0) != down {
                down = !down;
                let keys = if down { vec!["KeyJ".to_string()] } else { vec![] };
                cat.call(&ModelCall::SetInput { keys, buttons: vec![], tail: vec![] }, now);
            }
            if now >= 1000.0 && cat.animate(now) {
                draws += 1;
            } else if now < 1000.0 {
                cat.animate(now);
            }
            now = cat.next_frame_at().max(now) + late;
        }
        assert!(draws >= 55, "{draws} frames drawn in the second second, {late} ms late");
    }
}

#[test]
#[cfg(feature = "plus")]
fn a_paused_model_refuses_an_idle_scene() {
    use cat_core::behaviour::IdleScene;
    let mut c = settled_cat();
    c.call(&ModelCall::Pause(true), 1000.0);
    c.call(&ModelCall::IdleScene(Some((IdleScene::Butterfly, 20000.0))), 1100.0);
    assert!(c.scene.is_none());
    c.call(&ModelCall::Pause(false), 1200.0);
    c.call(&ModelCall::IdleScene(Some((IdleScene::Butterfly, 20000.0))), 1300.0);
    assert!(c.scene.is_some());
}

#[test]
fn turning_spiral_reaches_the_renderer() {
    let mut c = settled_cat();
    c.call(&ModelCall::SetMood { mood: Some(Mood::Dizzy), ms: Some(3000.0) }, 1000.0);
    let spiral = |c: &Cat3d| c.draw_list().items.iter().find(|i| i.texture == Some(textures::TEX_SPIRAL)).map(|i| i.mesh);
    for i in 1..=20 {
        c.animate(1000.0 + i as f64 * 16.0);
    }
    let mesh = spiral(&c).expect("the spiral shows");
    c.take_restyled();
    let before = c.meshes()[mesh].uvs.clone();
    c.animate(1336.0);
    assert_ne!(c.meshes()[mesh].uvs, before, "the spiral turns");
    assert!(c.take_restyled().contains(&mesh), "its new uvs are uploaded");
    // A coat switch restyles the legs' vertex colours.
    c.call(&ModelCall::SetOptions(vec![Opt::Coat("siamese".into())]), 1352.0);
    assert!(!c.take_restyled().is_empty(), "new vertex colours are uploaded");
}

#[test]
fn fixed_pacing_runs_at_the_cap_and_30_asleep() {
    let mut c = settled_cat();
    // Quiet for 10 s: the JS pacing waits 66 ms; fixed pacing keeps the cap (0 = uncapped, 30 fps = 33.3 ms).
    let quiet = 960.0 + 10_000.0;
    assert_eq!(c.frame_gap_ms(quiet), 66.0);
    c.set_fixed_pacing(true);
    assert_eq!(c.frame_gap_ms(quiet), UNCAPPED_MS);
    c.set_fps_cap(30);
    assert_eq!(c.frame_gap_ms(quiet), 1000.0 / 30.0);
    c.set_fps_cap(60);
    c.call(&ModelCall::FastForwardToSleep, quiet);
    for i in 1..=200 {
        c.animate(quiet + i as f64 * 16.0);
    }
    let later = quiet + 200.0 * 16.0;
    assert!(c.clock.asleep(later));
    assert_eq!(c.frame_gap_ms(later), 1000.0 / 30.0);
    c.set_fps_cap(0);
    assert_eq!(c.frame_gap_ms(later), 1000.0 / 30.0, "uncapped sleeps at 30");
    // Windows' Unlimited: 120 fps awake, half that asleep, also when the settings come again as options.
    c.set_uncapped_fps(120);
    c.call(&ModelCall::SetOptions(vec![Opt::FpsCap(0)]), later);
    assert_eq!(c.frame_gap_ms(later), 1000.0 / 60.0);
    c.call(&ModelCall::Wake, later);
    assert_eq!(c.frame_gap_ms(later + 16.0), 1000.0 / 120.0);
}

#[test]
fn fixed_pacing_keeps_the_cap_when_wakes_are_late() {
    // Each wake 1 ms after the frame is due: still 60 frames a second at cap 60 (the frames stay on the grid).
    let mut c = settled_cat();
    c.set_fixed_pacing(true);
    c.set_fps_cap(60);
    let (mut t, mut frames) = (2000.0, 0);
    while t < 3000.0 {
        frames += c.animate(t) as u32;
        t = c.next_frame_at() + 1.0;
    }
    assert_eq!(frames, 60);
}

#[test]
fn windows_keys_put_win_between_ctrl_and_alt() {
    let mut c = settled_cat();
    let x = |c: &Cat3d, code: &str| c.keys[c.key_index(code).unwrap()].x;
    let between = |a: f64, b: f64, c: f64| (a < b && b < c) || (a > b && b > c);
    assert!(between(x(&c, "ControlLeft"), x(&c, "AltLeft"), x(&c, "MetaLeft")), "the Mac order by default");
    let (alt, meta) = (x(&c, "AltLeft"), x(&c, "MetaLeft"));
    c.set_windows_keys(true);
    assert_eq!((x(&c, "MetaLeft"), x(&c, "AltLeft")), (alt, meta), "win and alt trade places");
    assert!(between(x(&c, "Space"), x(&c, "AltRight"), x(&c, "MetaRight")));
    // A board built after the switch has the Windows order too.
    c.set_keyboard_layout(KeyboardLayout::Tkl);
    assert!(between(x(&c, "ControlLeft"), x(&c, "MetaLeft"), x(&c, "AltLeft")));
    assert!(between(x(&c, "Space"), x(&c, "AltRight"), x(&c, "MetaRight")));
    assert!(between(x(&c, "MetaRight"), x(&c, "ContextMenu"), x(&c, "ControlRight")));
    assert_eq!([textures::key_label("ControlLeft", true), textures::key_label("MetaRight", true), textures::key_label("AltLeft", true)], ["ctrl", "win", "alt"]);
    assert_eq!(textures::key_label("MetaRight", false), "⌘");
}

#[test]
fn keyboard_layouts_switch_and_come_back() {
    let mut c = settled_cat();
    let compact = c.keys.len();
    c.set_keyboard_layout(KeyboardLayout::Full);
    // The app draws (and picks) right after a settings switch, before the next animate.
    let _ = c.draw_list();
    let _ = c.key_at(0.0, 0.6);
    assert_eq!(c.keys.len(), 104, "a full-size ANSI board");
    assert!(c.key_index("F1").is_some() && c.key_index("Numpad5").is_some());
    // F1 and a numpad key press, animate and draw with their labels painted.
    for vk in [0x70, 0x65] {
        c.handle(&key(vk, true), 1100.0);
        for i in 1..=10 {
            c.animate(1100.0 + i as f64 * 16.0);
        }
        c.handle(&key(vk, false), 1300.0);
    }
    let _ = c.draw_list();
    let meshes = c.meshes().len();

    c.set_keyboard_layout(KeyboardLayout::Tkl);
    assert_eq!(c.keys.len(), 87);
    assert!(c.key_index("F1").is_some() && c.key_index("Numpad5").is_none());

    c.set_keyboard_layout(KeyboardLayout::Compact);
    assert_eq!(c.keys.len(), compact);
    assert!(c.key_index("F1").is_none());
    // Back to Full: the cached board, no new meshes.
    c.set_keyboard_layout(KeyboardLayout::Full);
    let tkl_and_full = c.meshes().len();
    assert!(tkl_and_full >= meshes);
    c.set_keyboard_layout(KeyboardLayout::Compact);
    c.set_keyboard_layout(KeyboardLayout::Full);
    assert_eq!(c.meshes().len(), tkl_and_full);
}

#[test]
fn a_meow_opens_the_mouth_and_lifts_the_head_with_the_eyes_open() {
    let mut c = settled_cat();
    let nod_before = c.nod;
    c.call(&ModelCall::SetMood { mood: Some(Mood::Meow), ms: Some(1000.0) }, 1000.0);
    let mut t = 1000.0;
    while t < 1450.0 {
        t += 16.0;
        c.animate(t);
    }
    assert!(c.nodes[c.mouth].visible, "the mouth is open mid-meow");
    assert!(c.nod < nod_before - 0.03, "the head lifts: {} -> {}", nod_before, c.nod);
    assert!(c.lid < 0.5, "the eyes stay open");
    while t < 2300.0 {
        t += 16.0;
        c.animate(t);
    }
    assert!(!c.nodes[c.mouth].visible, "the mouth shuts when the meow ends");
}

#[test]
fn happy_eyes_arch_up_and_hold_the_arch_while_they_open() {
    let mut c = settled_cat();
    let lid_below_iris = |c: &Cat3d| {
        let e = &c.eyes[0];
        let y = |node: usize| c.decal_at[c.parts.iter().find(|p| p.node == node).unwrap().mesh].unwrap()[1];
        y(e.lid) < y(e.iris)
    };
    c.call(&ModelCall::Pet { ms: 600.0, side: None }, 1000.0);
    for i in 1..=20 {
        c.animate(1000.0 + i as f64 * 16.0);
    }
    assert!(c.happy_eyes && c.lid > 0.7, "a pet shuts the eyes happily");
    assert!(lid_below_iris(&c), "the lid sits under the arc: ^ ^");
    // The pet ends, 900 ms more of happy, then the eyes open with the arch kept until they are open.
    let mut t = 1320.0;
    while c.clock.happy_until() > t || c.lid > 0.7 {
        t += 16.0;
        c.animate(t);
    }
    assert!(c.happy_eyes, "still arched while opening");
    c.call(&ModelCall::FastForwardToSleep, t);
    for i in 1..=60 {
        c.animate(t + i as f64 * 16.0);
    }
    assert!(!c.happy_eyes && c.lid > 0.7, "asleep: the plain shut curve");
    assert!(!lid_below_iris(&c));
}

/// K112: a build without CatTyping+ has two hats, and "party" is not at its place in HAT_IDS.
#[test]
#[cfg(not(feature = "plus"))]
fn the_free_build_wears_and_sways_its_two_hats() {
    for id in FREE_HATS {
        let mut c = settled_cat();
        c.call(&ModelCall::SetOptions(vec![Opt::Hat(id.into())]), 1000.0);
        for i in 1..=30 {
            c.animate(1000.0 + i as f64 * 16.0);
        }
        c.handle(&key(0x51, true), 1500.0);
        let mut swung = false;
        for i in 1..=30 {
            c.animate(1500.0 + i as f64 * 16.0);
            swung |= c.hats.worn.is_some_and(|i| !c.hats.rigs[i].2.is_still());
        }
        assert!(swung, "{id}");
    }
}

/// K112: asked for things only CatTyping+ has, it draws the bare cat.
#[test]
#[cfg(not(feature = "plus"))]
fn a_plus_item_the_build_does_not_have_changes_nothing() {
    use cat_core::looks::{Collar, NameTagConfig};
    let mut c = settled_cat();
    let before: Vec<bool> = c.nodes.iter().map(|n| n.visible).collect();
    for scarf in [true, false] {
        let tag = NameTagConfig { enabled: false, collar_enabled: Some(false), scarf, ..Default::default() };
        c.call(&ModelCall::SetOptions(vec![Opt::Hat("witch".into()), Opt::TailRibbon(scarf), Opt::Collar(Box::new(Collar { on: false, tag }))]), 1000.0);
        c.handle(&key(0x51, true), 1000.0);
        c.animate(1016.0);
        assert_eq!(c.hats.worn, None);
        c.call(&ModelCall::SetMood { mood: Some(Mood::Stars), ms: Some(4000.0) }, 1016.0);
        c.animate(1500.0);
        assert!(c.eyes.iter().all(|e| c.nodes[e.iris].visible && !c.nodes[e.spiral].visible));
        assert!(c.hats.ears.iter().flatten().all(|&n| c.nodes[n].visible) && c.nodes[0].visible == before[0]);
    }
}

/// FNV-1a over a recorded canvas, its numbers to 1/10000 (hypot may differ in the last bit between systems).
fn ops_hash(ops: &[serde_json::Value]) -> u64 {
    fn rounded(v: &serde_json::Value) -> serde_json::Value {
        match v {
            serde_json::Value::Number(n) => ((n.as_f64().unwrap() * 1e4).round() as i64).into(),
            serde_json::Value::Array(a) => a.iter().map(rounded).collect(),
            serde_json::Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), rounded(v))).collect(),
            _ => v.clone(),
        }
    }
    ops.iter().flat_map(|o| rounded(o).to_string().into_bytes()).fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

/// K71: the new layers leave every coat from before them as it was: the same canvas calls, and no canvas on the arms.
#[test]
fn preset_coats_record_the_same_operations() {
    use cat_core::looks::CustomCoat;
    let custom = CustomCoat {
        fur: Some("#b8a48c".into()),
        pattern: Some("tabbyWhite".into()),
        bib: Some(true),
        mask: Some("#5a4636".into()),
        ring: Some("#5a4636".into()),
        ring_wide: Some(true),
        blaze: Some(0.6),
        ..Default::default()
    };
    let mut c = settled_cat();
    let mut got = Vec::new();
    for id in super::coats::preset_coats().iter().map(|c| c.id.clone()) {
        c.call(&ModelCall::SetOptions(vec![Opt::CustomCoat(Box::new(custom.clone())), Opt::Coat(id.clone())]), 2000.0);
        let hash = |t: u16| ops_hash(&c.textures()[t as usize].ops);
        let tail = c.parts.iter().find(|p| p.node == c.tail).unwrap().texture.map_or(0, hash);
        got.push(format!("{id} {:x} {:x} {tail:x}", hash(textures::TEX_BODY), hash(textures::TEX_HEAD)));
    }
    // Taken before K71's layers.
    let want = [
        "tuxedo a6d71fca5800b617 a6d71fca5800b617 0",
        "black-green 48aa15d52597298c 48aa15d52597298c 0",
        "black-blue 48aa15d52597298c 48aa15d52597298c 0",
        "black-gold 48aa15d52597298c 48aa15d52597298c 0",
        "orange f3fdfea7928fb2f0 ff7abe224f366739 0",
        "tabby e0643d2586c1d002 1d6d9891e9a49a4b 0",
        "calico ce28c0f0a673b660 7b89a45a41cb5289 0",
        "white cf9bd8224879c90c cf9bd8224879c90c 0",
        "blue 40a65ac34f819e61 40a65ac34f819e61 0",
        "gray-white 794a65f35f111530 b6a349d66b3ad685 0",
        "orange-white e6b427f3c631e63a e6b427f3c631e63a 0",
        "tortie 11d41bd45baf51b4 af5154963138802b 0",
        "cream d61e29f13cdaed78 aa01f23a2bdf2d1f 0",
        "custom c34584b45eb2090 7dda027a0983880f 4c340d067d99d7c5",
        "silver 566471db3a9c2894 566471db3a9c2894 0",
        "siamese a80b499f22020f77 602258bf4686365d 0",
        "flame-point 28fb17199cd8c8b 8f06573a75bf5c04 0",
    ];
    assert_eq!(got, want);
}

/// Shows exactly this coat.
fn wear_coat(c: &mut Cat3d, coat: crate::paint::Coat) {
    c.looks.current = coat;
    c.apply_coat();
}

/// K71: the arms wear a canvas only while a layer is drawn on them; their own colours go into it.
#[test]
fn arms_take_a_canvas_only_for_a_layer_on_them() {
    let mut c = settled_cat();
    let plain = crate::paint::Coat { fur: "#b9a083".into(), leg: Some("#112233".into()), ..super::coats::preset_coats()[0].clone() };
    let arm = |c: &Cat3d, side: usize| {
        let p = c.parts.iter().find(|p| p.node == c.legs[side].core).unwrap();
        (p.texture, c.meshes[p.mesh].colors[0], *c.meshes[p.mesh].colors.last().unwrap())
    };
    wear_coat(&mut c, plain.clone());
    assert_eq!(arm(&c, 0), (None, f3(hex("#b9a083")), f3(hex("#112233"))));
    wear_coat(&mut c, crate::paint::Coat { pattern: "mackerel armmarks".into(), ..plain.clone() });
    assert_eq!(arm(&c, 0), (Some(textures::TEX_ARM), [1.0; 3], [1.0; 3]));
    assert_eq!(arm(&c, 1).0, Some(textures::TEX_ARM + 1));
    let ops = format!("{:?}", c.textures()[textures::TEX_ARM as usize].ops);
    assert!(ops.contains("#b9a083") && ops.contains("#112233"), "both arm colours under the bars");
    wear_coat(&mut c, plain);
    assert_eq!(arm(&c, 1).0, None, "and lets it go");
}

/// The shoulder has no canvas: under Cow and Van it takes the patches' colour itself, as see-through as they are.
#[test]
fn the_shoulder_matches_a_covered_arm() {
    let mut c = settled_cat();
    let cow = |opacity| crate::paint::Coat {
        fur: "#000000".into(), patch: "#ffffff".into(), pattern: "cow armpatch".into(), patches_opacity: opacity, leg: None, leg_top: None,
        ..super::coats::preset_coats()[0].clone()
    };
    for (opacity, want) in [(None, "#ffffff"), (Some(0.5), "#808080")] {
        wear_coat(&mut c, cow(opacity));
        let shoulder = c.parts.iter().find(|p| p.mat == looks::Mat::LegTop).unwrap().color;
        assert!((shoulder - hex(want)).length() < 0.01, "{opacity:?}: {shoulder:?}");
    }
}

#[test]
fn collar_repaint_keeps_the_layers() {
    use cat_core::looks::{Collar, NameTagConfig};
    let mut c = settled_cat();
    let coat = crate::paint::Coat {
        pattern: "tortie cow armmarks armpatch".into(),
        patch_a: Some("#c07a45".into()),
        patch_b: Some("#3a302b".into()),
        patches_opacity: Some(0.5),
        ..super::coats::preset_coats()[0].clone()
    };
    wear_coat(&mut c, coat);
    let before = c.textures()[textures::TEX_BODY as usize].ops.len();
    c.call(&ModelCall::SetOptions(vec![Opt::Collar(Box::new(Collar { on: true, tag: NameTagConfig::default() }))]), 2000.0);
    let body = &c.textures()[textures::TEX_BODY as usize].ops;
    assert!(body.len() > before, "the strap is painted");
    assert!(format!("{body:?}").contains("beginLayer") && format!("{body:?}").contains("#c07a45"));
    for side in [L, R] {
        let p = c.parts.iter().find(|p| p.node == c.legs[side].core).unwrap();
        assert_eq!(p.texture, Some(textures::TEX_ARM + side as u16));
    }
}

#[test]
fn only_the_textures_an_edit_changes_are_painted_again() {
    use cat_core::looks::{Collar, CoatStyle, NameTagConfig};
    let mut c = settled_cat();
    c.set_swing_on_gpu(true);
    let mut now = 2000.0;
    let mut send = |c: &mut Cat3d, opt: Opt| {
        for call in [Some(ModelCall::SetOptions(vec![opt])), None, None] {
            now += 20.0;
            call.iter().for_each(|call| c.call(call, now));
            c.animate(now);
        }
    };
    let versions = |c: &Cat3d| [textures::TEX_BODY, textures::TEX_HEAD, textures::TEX_BELL, textures::TEX_TAG].map(|i| c.textures()[i as usize].version);
    let mut tag = NameTagConfig { enabled: true, ..Default::default() };
    let collar = |tag: &NameTagConfig| Opt::Collar(Box::new(Collar { on: true, tag: tag.clone() }));
    let style = |f: fn(&mut CoatStyle)| {
        let mut s = CoatStyle::default();
        f(&mut s);
        Opt::Style(Box::new(s))
    };
    send(&mut c, Opt::Coat("orange".into()));
    send(&mut c, collar(&tag));
    // Until the new tag's glint ends.
    for _ in 0..200 {
        send(&mut c, Opt::FpsCap(0));
    }
    let before = versions(&c);
    send(&mut c, collar(&tag));
    send(&mut c, style(|s| s.colors.left_eye_color = Some("#123456".into())));
    assert_eq!(versions(&c), before, "the same tag and an eye paint nothing");
    send(&mut c, style(|s| s.colors.body_color = Some("#123456".into())));
    let fur = versions(&c);
    assert_eq!(fur, [before[0] + 1, before[1] + 1, before[2], before[3]], "the fur paints the body and the head");
    tag.strap = "blue".into();
    send(&mut c, collar(&tag));
    assert_eq!(versions(&c)[..2], [fur[0] + 1, fur[1]], "a strap paints the body");
}

#[test]
fn forehead_marks_take_their_own_colour_and_hide_one_by_one() {
    let mut c = settled_cat();
    let base = super::coats::preset_coats()[5].clone();
    let marks = |c: &Cat3d| c.looks.stripes.map(|n| (c.nodes[n].visible, c.parts.iter().find(|p| p.node == n).unwrap().color));
    wear_coat(&mut c, base.clone());
    assert_eq!(marks(&c), [(true, hex("#4d3d2b")); 3]);
    wear_coat(&mut c, crate::paint::Coat { forehead: Some("#808080".into()), forehead_hidden: [false, true, false], ..base.clone() });
    assert_eq!(marks(&c), [true, false, true].map(|on| (on, hex("#808080"))));
    wear_coat(&mut c, base);
    assert_eq!(marks(&c), [(true, hex("#4d3d2b")); 3]);
}

/// A calico's shut eyes had white lids on its orange and black patches.
#[test]
fn a_patterned_coats_lids_wear_the_head_under_them() {
    let mut c = settled_cat();
    let lids = |c: &Cat3d| c.eyes.each_ref().map(|e| c.parts.iter().find(|p| p.node == e.lid).unwrap()).map(|p| (p.texture, p.color));
    for (id, want) in [("calico", (Some(textures::TEX_HEAD), DVec3::ONE)), ("white", (None, hex("#f8f6ef"))), ("siamese", (None, hex("#2e2521")))] {
        c.call(&ModelCall::SetOptions(vec![Opt::Coat(id.into())]), 2000.0);
        assert_eq!(lids(&c), [want; 2], "{id}");
    }
    // The uvs agree with the head's own at each of its front vertices.
    let head = sphere(1.0, 40, 28, 0.0, TAU, 0.0, PI);
    for (p, want) in head.positions.iter().zip(uv::sphere_uvs(40, 28)).filter(|(p, _)| p[2] > 0.1) {
        let got = uv::head_uv(DVec3::from(p.map(f64::from)));
        assert!((got[0] - want[0]).abs() < 1e-4 && (got[1] - want[1]).abs() < 1e-4, "{p:?}: {got:?}, not {want:?}");
    }
}

/// The seven colour tweaks a saved skin could already hold colour the same parts as before K71.
#[test]
fn old_tweaks_colour_the_same_parts() {
    use cat_core::{looks::CoatStyle, skins::Coat3dColors};
    for (id, fur, lid) in [("tuxedo", "#151515", "#151515"), ("siamese", "#e2d6c0", "#2e2521")] {
        let mut c = settled_cat();
        let s = |c: &str| Some(c.to_string());
        let colors = Coat3dColors {
            eye_color: s("#112233"), right_eye_color: s("#223344"), ear_color: s("#334455"), inner_ear_color: s("#445566"),
            arm_color: s("#556677"), paw_color: s("#667788"), ..Default::default()
        };
        c.call(&ModelCall::SetOptions(vec![Opt::Style(Box::new(CoatStyle { colors, ..Default::default() })), Opt::Coat(id.into())]), 2000.0);
        let colors = |node: usize| c.meshes[c.parts.iter().find(|p| p.node == node).unwrap().mesh].colors.clone();
        for (i, want) in ["#112233", "#223344"].into_iter().enumerate() {
            assert!(colors(c.eyes[i].iris).iter().all(|v| *v == f3(hex(want))), "{id} iris {i}");
            assert_eq!(c.looks.shut[i], hex(want), "{id} shut {i}");
        }
        assert_eq!(c.key_glow, hex("#112233"), "{id} key glow");
        let mats = [(looks::Mat::Ear, "#334455"), (looks::Mat::Inner, "#445566"), (looks::Mat::Paw, "#667788"), (looks::Mat::LegTop, fur), (looks::Mat::Lid, lid)];
        for (mat, want) in mats {
            assert!(c.parts.iter().filter(|p| p.mat == mat).all(|p| p.color == hex(want)), "{id} {mat:?}");
        }
        for side in [L, R] {
            let arm = colors(c.legs[side].core);
            assert_eq!((arm[0], *arm.last().unwrap()), (f3(hex(fur)), f3(hex("#556677"))), "{id} arm");
        }
    }
}

/// The Auto keyboard is the fur a shade darker: it follows the user's body colour.
#[test]
fn the_auto_keyboard_takes_the_body_colour() {
    use cat_core::{looks::CoatStyle, skins::Coat3dColors};
    let mut c = settled_cat();
    c.set_board_tone(Some(BoardTone::Fur));
    let colors = Coat3dColors { body_color: Some("#8fa08a".into()), ..Default::default() };
    c.call(&ModelCall::SetOptions(vec![Opt::Style(Box::new(CoatStyle { colors, ..Default::default() })), Opt::Coat("orange".into())]), 2000.0);
    let board = c.keyboard_base;
    assert_eq!(c.part_mut(board).color, hex("#8fa08a") * 0.88);
}

