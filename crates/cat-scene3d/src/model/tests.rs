use super::*;
use glam::Mat4;

fn key(vk: u32, down: bool) -> CoreEvent {
    CoreEvent::Key { vk, down, repeat: false }
}

fn fixtures() -> serde_json::Value {
    serde_json::from_str(include_str!("../../tests/fixtures/three-r124.json")).unwrap()
}

fn settled_cat() -> Cat3d {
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

#[test]
fn hats_show_one_at_a_time_and_hoods_hide_the_ears() {
    let hat = |c: &mut Cat3d, id: &str| {
        c.call(&ModelCall::SetOptions(vec![Opt::Hat(id.into())]), 1000.0);
        c.animate(1016.0);
        c.draw_list().items.len()
    };
    let mut c = settled_cat();
    let bare = c.draw_list().items.len();
    let ears = [c.hats.ears[0][0], c.hats.ears[1][0]];
    for id in HAT_IDS {
        let alone = hat(&mut settled_cat(), id);
        // Switching from another hat leaves only this one on.
        hat(&mut c, "frog");
        assert_eq!(hat(&mut c, id), alone, "{id}");
        assert_ne!(alone, bare, "{id} draws nothing");
        // The witch's cone and the party hat sit between the ears; the Christmas hat leans over the right one; the bow hides neither.
        let out = [matches!(id, "party" | "witch" | "xmas" | "bow"), matches!(id, "party" | "witch" | "bow")];
        assert_eq!(ears.map(|e| c.nodes[e].visible), out, "{id}");
    }
    // A modelled hat's picture is decoded while it is worn and let go after.
    hat(&mut c, "shark");
    let pictures = |c: &Cat3d| c.textures().iter().filter(|t| t.image.is_some()).map(|t| (t.width, t.height)).collect::<Vec<_>>();
    assert_eq!(pictures(&c), [(1024, 1024)]);
    assert!(c.draw_list().items.iter().any(|i| i.texture.is_some_and(|t| c.textures()[t as usize].image.is_some())));
    // The witch hat rises well above the ears and lifts the bubbles over the head; no hat lifts nothing.
    hat(&mut c, "witch");
    assert!(c.hat_lift() > 0.05, "{}", c.hat_lift());
    assert_eq!(hat(&mut c, "tophat"), bare);
    assert!(pictures(&c).is_empty());
    assert_eq!(c.hat_lift(), 0.0);
    assert!(ears.iter().all(|&e| c.nodes[e].visible));
}

/// K62: the scarf shows instead of the collar, in the strap's colour, and settles onto the sleeping cat.
#[test]
fn k62_scarf_replaces_the_collar() {
    use cat_core::looks::{Collar, NameTagConfig};
    let mut c = settled_cat();
    let mesh = |c: &Cat3d, node: usize| c.parts.iter().find(|p| p.node == node).unwrap().mesh;
    let drawn = |c: &Cat3d, node: usize| c.draw_list().items.iter().any(|i| i.mesh == mesh(c, node));
    let wear = |c: &mut Cat3d, scarf: bool, strap: &str, now: f64| {
        let tag = NameTagConfig { enabled: !scarf, collar_enabled: Some(!scarf), scarf, strap: strap.into(), ..Default::default() };
        c.call(&ModelCall::SetOptions(vec![Opt::Collar(Box::new(Collar { on: !scarf, tag }))]), now);
        c.animate(now + 16.0);
    };
    assert!(!drawn(&c, c.scarf.node), "hidden until chosen");
    wear(&mut c, false, "red", 1000.0);
    assert!(drawn(&c, c.collar) && !drawn(&c, c.scarf.node));
    wear(&mut c, true, "grey", 1100.0);
    assert!(drawn(&c, c.scarf.node) && !drawn(&c, c.collar), "the scarf, not the collar");
    // Awake, the wrap holds the sitting shape in the body group's own space (the body's scale not applied twice).
    let sit: Vec<[f32; 3]> = c.scarf.sit.iter().map(|p| f3(*p)).collect();
    let rigid: Vec<usize> = (0..sit.len()).filter(|&i| c.scarf.along[i] == 0.0).collect();
    assert!(rigid.iter().all(|&i| c.meshes[mesh(&c, c.scarf.node)].positions[i] == sit[i]));
    // The wrap is thick round the neck, about as wide as the head and up behind the cheeks.
    let (wide, high) = rigid.iter().fold((0.0f32, 0.0f32), |(w, h), &i| (w.max(sit[i][0] * BODY_W as f32), h.max(sit[i][1] * BODY_H as f32)));
    assert!((0.72..0.78).contains(&wide) && (2.2..2.3).contains(&high), "wrap reach {wide} {high}");
    // Painted in the grey through the baked light; where the model is white, white.
    let (_, packed) = super::hats::model(include_bytes!("../../assets/accessories/scarf/model.hat"));
    let (baked, ..) = super::hats::picture(packed);
    let image = |c: &Cat3d| c.parts.iter().find(|p| p.node == c.scarf.node).unwrap().texture.and_then(|t| c.textures()[t as usize].image.clone());
    let painted = image(&c).expect("painted when worn");
    let texels = |white: bool| baked.chunks(4).zip(painted.chunks(4)).filter(move |(b, _)| b[0] > 0 && if white { b[1] > 200 } else { b[1] < 30 }).map(|(_, p)| p);
    assert!(texels(false).all(|p| p[2] > p[0]), "the grey");
    assert!(texels(true).count() > 1000 && texels(true).all(|p| p[0] > 140 && p[0].abs_diff(p[2]) < 20), "the fringe, white");
    wear(&mut c, true, "black", 1200.0);
    assert_ne!(image(&c).unwrap(), painted, "recoloured");
    let painted = image(&c).unwrap();
    assert!(baked.chunks(4).zip(painted.chunks(4)).filter(|(b, _)| b[0] > 0 && b[1] > 200).all(|(_, p)| p[0] > 140), "white in black too");
    // Asleep the end draws up into the wrap.
    let low = |c: &Cat3d| c.meshes[mesh(c, c.scarf.node)].positions.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
    let sitting = low(&c);
    c.call(&ModelCall::FastForwardToSleep, 1300.0);
    for i in 0..400 {
        c.animate(1300.0 + i as f64 * 16.0);
    }
    assert!(low(&c) > sitting + 0.3, "{} vs {sitting}", low(&c));
    // Back to the collar: its red strap is painted on the body again.
    wear(&mut c, false, "red", 8000.0);
    let body = format!("{:?}", c.textures()[textures::TEX_BODY as usize].ops);
    assert!(drawn(&c, c.collar) && !drawn(&c, c.scarf.node) && body.contains("#8d1f18"));
    assert!(image(&c).is_none(), "its pixels let go while it is off");
}

fn dv3(p: &[f32; 3]) -> DVec3 {
    DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)
}

/// K62: a cat wearing the scarf, settled.
fn scarf_cat() -> Cat3d {
    use cat_core::looks::{Collar, NameTagConfig};
    let mut c = settled_cat();
    let tag = NameTagConfig { enabled: false, collar_enabled: Some(false), scarf: true, strap: "red".into(), ..Default::default() };
    c.call(&ModelCall::SetOptions(vec![Opt::Collar(Box::new(Collar { on: false, tag }))]), 1000.0);
    for i in 1..=60 {
        c.animate(1000.0 + i as f64 * 16.0);
    }
    c
}

/// K62: the scarf's mesh as drawn now.
fn scarf_mesh(c: &Cat3d) -> &[[f32; 3]] {
    let m = c.parts.iter().find(|p| p.node == c.scarf.node).unwrap().mesh;
    &c.meshes[m].positions
}

/// K63: no part of the end stays stuck to the body: after a key press every vertex of it has moved, from its top edge
/// over the wrap to the fringe; only the wrap stays.
#[test]
fn k63_every_vertex_of_the_scarf_end_moves() {
    let mut c = scarf_cat();
    let rest = scarf_mesh(&c).to_vec();
    let mut moved = vec![false; rest.len()];
    let mut t = 2000.0;
    for i in 0..60 {
        let keys = if i < 5 { vec!["KeyF".to_string()] } else { vec![] };
        c.call(&ModelCall::SetInput { keys, buttons: vec![], tail: vec![] }, t);
        c.animate(t);
        for &v in &c.scarf.end {
            moved[v] |= scarf_mesh(&c)[v] != rest[v];
        }
        t += 16.0;
    }
    let s = &c.scarf;
    let stuck: Vec<usize> = s.end.iter().copied().filter(|&v| !moved[v]).collect();
    assert!(stuck.is_empty(), "{} of {} end vertices never moved, as {:.3?}", stuck.len(), s.end.len(), stuck.first().map(|&v| s.sit[v] * DVec3::new(BODY_W, BODY_H, 1.0)));
    // Every vertex of the pieces that hang below the wrap is in the end.
    let hanging = (0..s.sit.len()).filter(|&v| s.sit[v].y * BODY_H < s.free - 0.02 && s.along[v] == 0.0).count();
    assert_eq!(hanging, 0, "vertices below the wrap left out of the end");
}

/// K62: a key press swings the whole end, the wrap stays put, and it settles within a couple of seconds.
#[test]
fn k62_scarf_end_swings_and_settles() {
    let mut c = scarf_cat();
    let rest = scarf_mesh(&c).to_vec();
    let rigid: Vec<usize> = (0..rest.len()).filter(|&i| c.scarf.along[i] == 0.0).collect();
    let pick = |m: &[[f32; 3]], ix: &[usize]| ix.iter().map(|&i| m[i]).collect::<Vec<_>>();
    let at_rest = pick(&c.scarf.sit.iter().map(|p| f3(*p)).collect::<Vec<_>>(), &rigid);
    assert_eq!(pick(&rest, &rigid), at_rest, "the wrap at rest is the sitting wrap");
    let (mut most, mut moved) = (0.0f64, false);
    let mut t = 2000.0;
    for i in 0..200 {
        let keys = if i < 5 { vec!["KeyF".to_string()] } else { vec![] };
        c.call(&ModelCall::SetInput { keys, buttons: vec![], tail: vec![] }, t);
        c.animate(t);
        most = most.max(c.scarf.most);
        moved |= pick(scarf_mesh(&c), &c.scarf.end) != pick(&rest, &c.scarf.end);
        assert_eq!(pick(scarf_mesh(&c), &rigid), at_rest, "the wrap never swings");
        // Where it lies on the wrap, it stays in front of it.
        let s = &c.scarf;
        let gap = |p: DVec3| p.z - s.front(p.x, p.y);
        for &i in s.end.iter().filter(|&&i| s.sit[i].y * BODY_H > s.free + 0.02) {
            let (was, now) = (dv3(&rest[i]) * DVec3::new(BODY_W, BODY_H, 1.0), dv3(&scarf_mesh(&c)[i]) * DVec3::new(BODY_W, BODY_H, 1.0));
            if gap(was) > 0.01 && gap(now).is_finite() {
                assert!(gap(now) > 0.0 && (gap(now) - gap(was)).abs() < 0.03, "over the wrap {i}: {} then {}", gap(was), gap(now));
            }
        }
        t += 16.0;
    }
    assert!(moved && (0.1..=1.0).contains(&most), "swung {most}");
    // Settled: 3.2 s after the press, still, and the mesh no longer rebuilt as the cat breathes within 1.5 s more
    // (the head turning back after typing swings it once more).
    assert!(c.scarf.rig.as_ref().unwrap().is_still(), "settled");
    let m = c.parts.iter().find(|p| p.node == c.scarf.node).unwrap().mesh;
    let mut last = 0;
    for i in 0..400 {
        c.animate(t + i as f64 * 16.0);
        if c.take_dirty().contains(&m) {
            last = i;
        }
    }
    assert!(last * 16 < 1500, "still rebuilt {} ms after 3.2 s", last * 16);
}

/// K62: the end's sideways offset on screen from its top, at 25%, 50%, 75% and 100% (the fringe's tips) down it, and
/// its width where it hangs clear.
fn scarf_points(c: &Cat3d) -> ([f64; 4], f64) {
    let (m, s) = (c.world_now(c.scarf.node), &c.scarf);
    let at = |lo: f64, hi: f64| s.end.iter().filter(|&&i| (lo..=hi).contains(&s.along[i])).map(|&i| m.transform_point3(dv3(&scarf_mesh(c)[i])).x).collect::<Vec<_>>();
    let top = m.transform_point3(s.rig.as_ref().unwrap().bones[0].root / DVec3::new(BODY_W, BODY_H, 1.0)).x;
    let mid = at(0.72, 0.78);
    let wide = mid.iter().copied().fold(f64::MIN, f64::max) - mid.iter().copied().fold(f64::MAX, f64::min);
    let points = [(0.22, 0.28), (0.47, 0.53), (0.72, 0.78), (0.95, 1.0)].map(|(lo, hi)| {
        let x = at(lo, hi);
        x.iter().sum::<f64>() / x.len() as f64 - top
    });
    (points, wide)
}

/// K62: the end's motion reads at the app's size, the whole end from its top. Each key shivers the fringe tip by at
/// least 0.15 of the end's width; a key's nudge, a reach for the mouse and a head turn swing the tip at least 0.4 of
/// its width, once past and settled within about 1.2 s, and a quarter of the way down at least a quarter of that, its
/// peak first and the tip's last; nothing moves under reduced motion.
#[test]
fn k62_scarf_moves_visibly() {
    // In end widths, at 25%, 50%, 75% and 100% down the end: the peak offset from rest and when (ms); at the tip, the
    // shiver (its quick shake about its swing, an 8 Hz ripple over the swing's average across one shake, in the 200 ms
    // after a paw lands), and how long from when it first moves 0.05 until it stays within 0.05 of rest for 160 ms (a
    // later move, such as the head turning back, swings it again).
    // Against a twin cat under reduced motion given the same input, whose end hangs where the swing would come to rest
    // (the body's lean shears the part over the wrap with it).
    let run = |from: f64, ms: f64, input: &dyn Fn(&mut Cat3d, f64)| {
        let (mut c, mut twin) = (scarf_cat(), scarf_cat());
        twin.set_reduced_motion(true);
        let wide = scarf_points(&c).1;
        let (mut most, mut when, mut seen, mut landed) = ([0.0f64; 4], [0.0; 4], Vec::new(), None);
        let mut t = from;
        while t < from + ms {
            for c in [&mut c, &mut twin] {
                input(c, t);
                c.animate(t);
            }
            let (now, rest) = (scarf_points(&c).0, scarf_points(&twin).0);
            for k in 0..4 {
                let d = (now[k] - rest[k]) / wide;
                if d.abs() > most[k] {
                    (most[k], when[k]) = (d.abs(), t - from);
                }
            }
            if c.jolt >= from && landed.is_none() {
                landed = Some(seen.len());
            }
            seen.push((t, (now[3] - rest[3]) / wide));
            t += 16.0;
        }
        let quick = landed.map_or(0.0, |k| {
            (k.max(4)..(k + 13).min(seen.len() - 4)).map(|i| (seen[i].1 - seen[i - 4..i + 4].iter().map(|s| s.1).sum::<f64>() / 8.0).abs()).fold(0.0, f64::max)
        });
        let start = seen.iter().position(|(_, d)| d.abs() > 0.05).unwrap_or(0);
        let still = (start..seen.len()).find(|&k| seen[k..(k + 10).min(seen.len())].iter().all(|(_, d)| d.abs() < 0.05)).unwrap_or(seen.len() - 1);
        (quick, most, when, seen[still].0 - seen[start].0)
    };
    let key = |c: &mut Cat3d, t: f64| c.call(&ModelCall::SetInput { keys: if t < 2080.0 { vec!["KeyF".into()] } else { vec![] }, buttons: vec![], tail: vec![] }, t);
    let mouse = |c: &mut Cat3d, t: f64| {
        if t < 2300.0 {
            c.call(&ModelCall::PointerMoved { x: 900.0 + (t - 2000.0) * 0.3, y: 500.0 }, t);
            c.call(&ModelCall::MouseMoved, t);
        }
    };
    // A look to the side: the head turns.
    let look = |c: &mut Cat3d, t: f64| {
        if t == 2000.0 {
            c.call(&ModelCall::PlayAct(Act::LookL), t);
        }
    };
    let cases = [("key", &key as &dyn Fn(&mut Cat3d, f64)), ("mouse", &mouse), ("head turn", &look)];
    let seen: Vec<_> = cases.map(|(name, input)| {
        let (quick, most, when, settle) = run(2000.0, 2500.0, input);
        eprintln!("{name}: shiver {quick:.3}, swing {most:.3?} at {when:?} ms, settled {settle} ms");
        (name, quick, most, when, settle)
    }).into();
    for (name, quick, most, when, settle) in seen {
        assert!(name != "key" || quick >= 0.15, "{name}: shiver {quick}");
        // The model's own long end (its full length since round 7) swings slower.
        assert!(most[3] >= 0.4 && settle <= 1800.0, "{name}: swung {most:?}, settled in {settle} ms");
        assert!(most[0] >= most[3] / 4.0 && when[0] < when[3], "{name}: the top {most:?} at {when:?} ms");
    }
    // Fast typing, about eight keys a second: more, but no more than a key's swing and a half.
    let fast = |c: &mut Cat3d, t: f64| {
        let i = ((t - 2000.0) / 16.0) as i64;
        let keys = if t < 3600.0 && (i / 2) % 2 == 0 { vec![if (i / 4) % 2 == 0 { "KeyF" } else { "KeyJ" }.into()] } else { vec![] };
        c.call(&ModelCall::SetInput { keys, buttons: vec![], tail: vec![] }, t);
    };
    let (quick, most, ..) = run(2000.0, 2500.0, &fast);
    eprintln!("fast typing: shiver {quick:.3}, swing {most:.3?}");
    assert!(most[3] < 0.85, "fast typing swung {most:?}");
    // Reduced motion: the rig still, hanging where it would settle, no shiver.
    let mut c = scarf_cat();
    c.set_reduced_motion(true);
    for i in 0..90 {
        key(&mut c, 2000.0 + i as f64 * 16.0);
        c.animate(2000.0 + i as f64 * 16.0);
        let rig = c.scarf.rig.as_ref().unwrap();
        assert!(rig.is_still() && rig.shiver() == 0.0 && rig.bones.iter().all(|b| b.angle.y == 0.0 && (b.parent.is_none() || b.angle.x == 0.0)), "reduced motion swung it");
    }
}

/// K62: fast typing builds the swing up a little but never past its limit, so the end never flips over the wrap.
#[test]
fn k62_scarf_fast_typing_swings_gently() {
    let mut c = scarf_cat();
    let mut most = 0.0f64;
    for i in 0..300 {
        let t = 2000.0 + i as f64 * 16.0;
        let keys = if (i / 2) % 2 == 0 { vec![if (i / 4) % 2 == 0 { "KeyF" } else { "KeyJ" }.to_string()] } else { vec![] };
        c.call(&ModelCall::SetInput { keys, buttons: vec![], tail: vec![] }, t);
        c.animate(t);
        most = most.max(c.scarf.most);
    }
    assert!((0.1..=1.0).contains(&most), "swung {most}");
}

/// K62: sitting, at a single key, typing, in the typing lean, paws up and at the mouse no arm or paw point is in front
/// of the end where they overlap on screen, on any frame, and the end moves out no further than that needs.
#[test]
fn k62_scarf_end_stays_over_the_arms() {
    let world = |c: &Cat3d, node: usize, p: &[f32; 3]| c.world_now(node).transform_point3(DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
    for pose in ["sit", "press", "type", "far", "raised", "mouse"] {
        let mut c = scarf_cat();
        let rest = c.scarf.end.iter().map(|&i| world(&c, c.scarf.node, &scarf_mesh(&c)[i]).z).fold(f64::MIN, f64::max);
        let mut t = 2000.0;
        let end_at = if pose == "raised" { 3200.0 } else { 3000.0 };
        while t <= end_at {
            let tick = ((t / 120.0) as i64) % 2 == 0;
            match pose {
                "type" => c.call(&ModelCall::SetInput { keys: vec![if tick { "KeyF" } else { "KeyJ" }.into()], buttons: vec![], tail: vec![] }, t),
                "far" => c.call(&ModelCall::SetInput { keys: vec![if tick { "Digit5" } else { "F8" }.into()], buttons: vec![], tail: vec![] }, t),
                "sit" => {}
                "press" => c.call(&ModelCall::SetInput { keys: if ((t / 50.0) as i64) % 2 == 0 { vec!["KeyF".into()] } else { vec![] }, buttons: vec![], tail: vec![] }, t),
                "raised" => {
                    let keys = if t < 2700.0 { vec![if tick { "KeyF" } else { "KeyJ" }.into()] } else { vec![] };
                    c.call(&ModelCall::SetInput { keys, buttons: vec![], tail: vec![] }, t);
                }
                _ => {
                    let a = t / 700.0;
                    c.call(&ModelCall::PointerMoved { x: 900.0 + 150.0 * a.cos(), y: 500.0 + 150.0 * a.sin() }, t);
                    c.call(&ModelCall::MouseMoved, t);
                }
            }
            c.animate(t);
            t += 16.0;
            // The end where it hangs (the wrap's front dips just under where it leaves it).
            let m = c.world_now(c.scarf.node);
            let end: Vec<DVec3> = c.scarf.end.iter().filter(|&&i| c.scarf.sit[i].y * BODY_H < c.scarf.free - 0.02).map(|&i| m.transform_point3(dv3(&scarf_mesh(&c)[i]))).collect();
            let mut worst = f64::MIN;
            for leg in &c.legs {
                for node in [leg.rim, leg.foot_outline] {
                    let p = c.parts.iter().find(|p| p.node == node).unwrap();
                    if !shown(&c.nodes, node) {
                        continue;
                    }
                    let m = c.world_now(p.node);
                    for v in &c.meshes[p.mesh].positions {
                        let q = m.transform_point3(dv3(v));
                        let front = end.iter().filter(|e| (e.x - q.x).abs() < 0.015 && (e.y - q.y).abs() < 0.015).map(|e| e.z).fold(f64::MIN, f64::max);
                        if front > f64::MIN {
                            worst = worst.max(q.z - front);
                        }
                    }
                }
            }
            assert!(worst < 0.0, "{pose} at {t}: an arm point {worst} in front of the end (tilt {})", c.scarf.tilt);
            // Out no further than the arms need: it doesn't reach for the keys.
            let reach = end.iter().map(|e| e.z).fold(f64::MIN, f64::max) - rest;
            assert!(reach < 0.9, "{pose} at {t}: the end {reach} out");
        }
    }
}

/// K62: the user's scarf round the neck: the wrap out past the neck all round at its middle's height, the end left of
/// the middle (turned as in the user's picture) in front of the chest down to mid-chest; in every strap colour the end
/// and wrap are that colour through the baked light, its shadows kept, and the fringe white.
#[test]
fn k62_scarf_model_sits_on_the_neck() {
    use cat_core::looks::{Collar, NameTagConfig};
    let mut c = scarf_cat();
    let (_, packed) = super::hats::model(include_bytes!("../../assets/accessories/scarf/model.hat"));
    let (baked, ..) = super::hats::picture(packed);
    // The light down the scarf (red): smooth and close to flat, a little shade underneath, full colour on top.
    let mut light: Vec<u8> = baked.chunks(4).filter(|b| b[0] > 0 && b[1] < 30).map(|b| b[0]).collect();
    light.sort();
    let pct = |k: usize| light[light.len() * k / 100] as f64 / 255.0;
    assert!((0.55..0.8).contains(&pct(5)) && pct(95) > 0.85, "the shadows soft: {} .. {}", pct(5), pct(95));
    for (i, strap) in ["red", "blue", "caramel", "pink", "green", "black", "grey", "steelchain", "chain", "#8fa08a"].into_iter().enumerate() {
        let tag = NameTagConfig { enabled: false, collar_enabled: Some(false), scarf: true, strap: strap.into(), ..Default::default() };
        let (main, dark) = tag.strap_colors();
        c.call(&ModelCall::SetOptions(vec![Opt::Collar(Box::new(Collar { on: false, tag }))]), 3000.0 + i as f64 * 50.0);
        let t = c.parts.iter().find(|p| p.node == c.scarf.node).unwrap().texture.unwrap();
        let painted = c.textures()[t as usize].image.clone().unwrap();
        for (b, p) in baked.chunks(4).zip(painted.chunks(4)).filter(|(b, _)| b[0] > 0 && b[1] < 30) {
            let want = hex(&dark).lerp(hex(&main), b[0] as f64 / 255.0) * 255.0;
            assert!((0..3).all(|k| (p[k] as f64 - want[k]).abs() < 1.0), "{strap}: {p:?} for light {}", b[0]);
        }
    }
    // In the cat group's space, sitting.
    let cat = |p: &DVec3| DVec3::new(p.x * BODY_W, p.y * BODY_H, p.z);
    let s = &c.scarf;
    let end: Vec<DVec3> = s.end.iter().map(|&i| cat(&s.sit[i])).filter(|p| p.y < s.free - 0.04).collect();
    let (l, r, low) = end.iter().fold((f64::MAX, f64::MIN, f64::MAX), |(l, r, y), p| (l.min(p.x), r.max(p.x), y.min(p.y)));
    assert!((-0.55..-0.45).contains(&((l + r) / 2.0)) && (0.45..0.55).contains(&(r - l)), "the end {l}..{r}, left of the middle");
    assert!((0.68..0.8).contains(&low), "down to the model's own length: {low}");
    for p in &end {
        assert!(p.z > super::scarf::chest_z(p.x, p.y) + 0.05, "in the chest at {p}");
    }
    let wrap: Vec<DVec3> = (0..s.sit.len()).filter(|&i| s.along[i] == 0.0).map(|i| cat(&s.sit[i])).filter(|p| (p.y - 1.93).abs() < 0.05).collect();
    let neck = |a: f64| super::scarf::body_at(a, 1.93);
    let reach = |f: &dyn Fn(&DVec3) -> f64| wrap.iter().map(f).fold(f64::MIN, f64::max);
    // At its middle's height, out past the neck's sides to about the head's width (the neck is narrower than the head).
    let sides = [reach(&|p| p.x) - neck(0.0).x, reach(&|p| -p.x) + neck(0.5).x];
    assert!(sides.iter().all(|d| (0.05..0.15).contains(d)), "past the neck's sides: {sides:?}");
    assert!(reach(&|p| p.z) > neck(0.25).z + 0.1 && reach(&|p| -p.z) > -neck(0.75).z + 0.05, "past its front and back");
}

/// K62: each landing paw gives the end a quick shiver on top of its swing, gone in well under a second, and
/// bounded however fast the keys come.
#[test]
fn k62_scarf_shivers_on_each_key() {
    let mut c = scarf_cat();
    // Its turn at the tip: every bone's share of it.
    let shiver = |c: &Cat3d| c.scarf.rig.as_ref().map_or(0.0, |r| r.shiver() * r.bones.len() as f64);
    let (mut most, mut t) = (0.0f64, 2000.0);
    while (c.jolt < 2000.0 || t < c.jolt + 160.0) && t < 3000.0 {
        let keys = if t < 2080.0 { vec!["KeyF".to_string()] } else { vec![] };
        c.call(&ModelCall::SetInput { keys, buttons: vec![], tail: vec![] }, t);
        c.animate(t);
        if c.jolt >= 2000.0 {
            most = most.max(shiver(&c).abs());
        }
        t += 16.0;
    }
    assert!(c.jolt >= 2000.0 && (0.15..=0.341).contains(&most), "one key's shiver {most}");
    let landed = c.jolt;
    while t < landed + 800.0 {
        c.animate(t);
        t += 16.0;
    }
    assert!(shiver(&c).abs() < 0.002, "gone after 800 ms: {}", shiver(&c));
    // A fast burst: the shiver never grows past one key's.
    for i in 0..200 {
        let keys = if (i / 2) % 2 == 0 { vec![if (i / 4) % 2 == 0 { "KeyF" } else { "KeyJ" }.to_string()] } else { vec![] };
        c.call(&ModelCall::SetInput { keys, buttons: vec![], tail: vec![] }, t);
        c.animate(t);
        assert!(shiver(&c).abs() <= 0.341, "burst shiver {}", shiver(&c));
        t += 16.0;
    }
}

/// K63: a paw landing soon after the last one kicks the end less (`KEY_GAP`): typing at 15 keys a second swings it no
/// further than at 4 and shivers it less, past the first key.
#[test]
fn k63_scarf_fast_keys_kick_less_than_spaced_ones() {
    // Keys every `gap` frames (16 ms), F and J in turn, for 1.6 s: the end's furthest swing and its largest shiver after
    // the first 300 ms.
    let run = |gap: usize| {
        let mut c = scarf_cat();
        let (mut most, mut shake) = (0.0f64, 0.0f64);
        for i in 0..100 {
            let t = 2000.0 + i as f64 * 16.0;
            let keys = if i % gap < 2 { vec![if (i / gap).is_multiple_of(2) { "KeyF" } else { "KeyJ" }.to_string()] } else { vec![] };
            c.call(&ModelCall::SetInput { keys, buttons: vec![], tail: vec![] }, t);
            c.animate(t);
            most = most.max(c.scarf.most);
            if i > 18 {
                shake = shake.max(c.scarf.rig.as_ref().unwrap().shiver().abs());
            }
        }
        (most, shake)
    };
    let (fast, spaced) = (run(4), run(16));
    assert!(fast.0 <= spaced.0 && fast.1 < 0.5 * spaced.1, "fast {fast:?}, spaced {spaced:?}");
}

/// K63: a cat wearing hat `id`, 30 frames after it went on (until 1480 ms).
fn worn(id: &str) -> Cat3d {
    let mut c = settled_cat();
    c.call(&ModelCall::SetOptions(vec![Opt::Hat(id.into())]), 1000.0);
    for i in 1..=30 {
        c.animate(1000.0 + i as f64 * 16.0);
    }
    c
}

/// Which of the rig's rest vertices a bend of every bone moves; the rig is left at rest.
fn bent(rig: &mut sway::SwayRig) -> Vec<bool> {
    let rest = rig.rest().positions.clone();
    for b in &mut rig.bones {
        b.angle = DVec2::splat(0.3);
    }
    let mut out = rest.clone();
    rig.skin(&mut out);
    rig.reset();
    out.iter().zip(&rest).map(|(a, b)| a != b).collect()
}

fn far(a: [f32; 3], b: [f32; 3]) -> f64 {
    DVec3::from(a.map(f64::from)).distance(DVec3::from(b.map(f64::from)))
}

/// The bat mask and the watermelon are one stiff piece each: no bones, nothing on them moves.
fn swaying_hats() -> impl Iterator<Item = (usize, &'static str)> {
    HAT_IDS.into_iter().enumerate().filter(|(_, id)| !matches!(*id, "bat" | "watermelon"))
}

#[test]
fn every_hat_has_bones() {
    let c = settled_cat();
    assert_eq!(c.hats.rigs.len(), HAT_IDS.len());
    for (i, id) in swaying_hats() {
        let rig = &c.hats.rigs[i].2;
        assert!(rig.bone_count() >= 1 && rig.weighted() >= 50, "{id}: {} bones, {} weighted", rig.bone_count(), rig.weighted());
    }
}

#[test]
fn a_key_moves_only_the_hats_moving_parts() {
    for (i, id) in swaying_hats() {
        let mut c = worn(id);
        let mesh = c.hats.rigs[i].1;
        let moving = bent(&mut c.hats.rigs[i].2);
        let rest = c.hats.rigs[i].2.rest().clone();
        assert!(moving.iter().any(|m| !m), "{id}: the whole hat bends");
        c.handle(&key(0x46, true), 1500.0);
        for f in 1..=8 {
            c.animate(1500.0 + f as f64 * 16.0);
        }
        let mut moved = 0;
        for (v, (p, r)) in c.meshes[mesh].positions.iter().zip(&rest.positions).enumerate() {
            if moving[v] {
                moved += (p != r) as usize;
            } else {
                assert_eq!(p, r, "{id}: vertex {v} has no bone but moved");
            }
        }
        assert!(moved > 0, "{id}: nothing moved");
    }
}

#[test]
fn one_key_swings_then_settles_with_no_uploads_after() {
    let mut wrong = Vec::new();
    for (i, id) in swaying_hats() {
        let mut c = worn(id);
        let mesh = c.hats.rigs[i].1;
        let rest = c.hats.rigs[i].2.rest().clone();
        let t0 = 1500.0;
        c.handle(&key(0x46, true), t0);
        // The kick alone settles within 1.5 s (sway's tests); here the cat's own moves after the key (it leans back
        // about 0.9 s later) drag the hat again, so it has 4 s.
        let (mut most, mut back) = (0.0f64, None);
        let mut t = t0;
        for f in 1..=250 {
            t = t0 + f as f64 * 16.0;
            if f == 6 {
                c.handle(&key(0x46, false), t);
            }
            c.animate(t);
            let now = &c.meshes[mesh].positions;
            most = now.iter().zip(&rest.positions).map(|(a, b)| far(*a, *b)).fold(most, f64::max);
            let home = Arc::ptr_eq(&c.meshes[mesh], c.hats.rigs[i].2.rest());
            back = if home { back.or(Some(t - t0)) } else { None };
        }
        if most < 0.02 || !back.is_some_and(|b| b <= 4000.0) {
            wrong.push(format!("{id}: swung {most:.4}, back at rest {back:?} ms after the key"));
            continue;
        }
        c.take_dirty();
        for _ in 0..312 {
            t += 16.0;
            c.animate(t);
            if c.take_dirty().contains(&mesh) {
                wrong.push(format!("{id}: uploaded while idle at {t} ms"));
                break;
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn reduced_motion_keeps_the_hat_at_rest() {
    let i = HAT_IDS.iter().position(|h| *h == "frog").unwrap();
    let mut c = worn("frog");
    let mesh = c.hats.rigs[i].1;
    c.set_reduced_motion(true);
    c.take_dirty();
    c.handle(&key(0x46, true), 1500.0);
    for f in 1..=63 {
        c.animate(1500.0 + f as f64 * 16.0);
        assert!(!c.take_dirty().contains(&mesh), "uploaded under reduced motion");
    }
    // Turned on mid-swing: one upload puts it back at rest.
    let mut c = worn("frog");
    c.handle(&key(0x46, true), 1500.0);
    for f in 1..=4 {
        c.animate(1500.0 + f as f64 * 16.0);
    }
    assert!(!Arc::ptr_eq(&c.meshes[mesh], c.hats.rigs[i].2.rest()), "the frog swings");
    c.set_reduced_motion(true);
    c.take_dirty();
    let mut uploads = 0;
    for f in 5..=65 {
        c.animate(1500.0 + f as f64 * 16.0);
        uploads += c.take_dirty().contains(&mesh) as usize;
    }
    assert_eq!(uploads, 1);
    assert!(Arc::ptr_eq(&c.meshes[mesh], c.hats.rigs[i].2.rest()));
}

#[test]
fn switching_hats_mid_swing_leaves_the_old_one_at_rest() {
    let at = |id: &str| HAT_IDS.iter().position(|h| *h == id).unwrap();
    let (xmas, bear) = (at("xmas"), at("bear"));
    let mut c = worn("xmas");
    c.handle(&key(0x46, true), 1500.0);
    c.handle(&key(0x46, false), 1596.0);
    // Switched 720 ms after the key: the soft cone still swings, and the head has calmed down from the press.
    for f in 1..=45 {
        c.animate(1500.0 + f as f64 * 16.0);
    }
    let xmas_mesh = c.hats.rigs[xmas].1;
    assert!(!Arc::ptr_eq(&c.meshes[xmas_mesh], c.hats.rigs[xmas].2.rest()), "the Christmas hat swings");
    c.call(&ModelCall::SetOptions(vec![Opt::Hat("bear".into())]), 2220.0);
    assert!(Arc::ptr_eq(&c.meshes[xmas_mesh], c.hats.rigs[xmas].2.rest()));
    // The bear starts from its rest shape and moves on smoothly from there: it may sag under the tilted head, but no
    // tip leaps (the old hat's speed, or the anchor's, read as a jolt).
    let tips = |c: &Cat3d| {
        let (node, _, rig) = &c.hats.rigs[bear];
        let bent = rig.bones_at(c.world[*node]);
        rig.ends().into_iter().map(|(b, len)| (bent[b].1, len)).collect::<Vec<_>>()
    };
    let mut was: Vec<DVec3> = {
        let (node, _, rig) = &c.hats.rigs[bear];
        rig.ends().into_iter().map(|(b, _)| rig.rest_tip(b, c.world[*node])).collect()
    };
    for f in 46..=50 {
        let anchor = c.world[c.hats.rigs[bear].0];
        c.animate(1500.0 + f as f64 * 16.0);
        let moved = c.world[c.hats.rigs[bear].0] * anchor.inverse();
        for (k, (tip, len)) in tips(&c).into_iter().enumerate() {
            let step = tip.distance(moved.transform_point3(was[k])) / len;
            assert!(step < 0.05, "the bear's tip {k} leaps {step} of its length at frame {f}");
            was[k] = tip;
        }
    }
}


/// How far a hat's chain tips move off the rigid hat (the largest, as a fraction of the chain's length, and in stage px at
/// the default 1x window) in one move of the cat, how many times they swing past rest, and when they come within 0.05 of
/// rest (ms after the move starts) and after the head last turned.
#[derive(Debug, Clone, Copy)]
struct Swing {
    most: f64,
    px: f64,
    overshoots: usize,
    calm_after: f64,
    head_after: f64,
}

/// The K63 motion of one hat: one key, at most over 2 s of fast typing (12 keys/s), a head turn (the cursor far left,
/// then far right) and a reach for the mouse (it moves for 300 ms).
fn motion(id: &str) -> (Swing, f64, Swing, Swing) {
    let i = HAT_IDS.iter().position(|h| *h == id).unwrap();
    // Each chain's end tip off its rigid place: (fraction of length, px, sideways px).
    let off = |c: &Cat3d| -> Vec<(f64, f64, f64)> {
        let (node, _, rig) = &c.hats.rigs[i];
        let anchor = c.world[*node];
        let bent = rig.bones_at(anchor);
        rig.ends().into_iter().map(|(b, len)| {
            let (now, rest) = (bent[b].1, rig.rest_tip(b, anchor));
            let px = |p: DVec3| { let [x, y] = c.stage_at(p); DVec2::new(x * c.stage.x, y * c.stage.y) };
            let d = px(now) - px(rest);
            (now.distance(rest) / len, d.length(), d.x)
        }).collect()
    };
    let max = |o: &[(f64, f64, f64)]| o.iter().fold((0.0f64, 0.0f64), |(k, p), x| (k.max(x.0), p.max(x.1)));
    let t0 = 1500.0;
    let mut c = worn(id);
    let mut typing = 0.0f64;
    for f in 1..=125 {
        let t = t0 + f as f64 * 16.0;
        if f % 5 == 1 && f < 125 {
            let vk = [0x46, 0x4A][(f / 5) % 2];
            c.handle(&key(vk, true), t);
            c.handle(&key(vk, false), t + 40.0);
        }
        c.animate(t);
        typing = typing.max(max(&off(&c)).0);
    }
    let mut swings = Vec::new();
    for kind in 0..3 {
        let mut c = worn(id);
        let mut t = t0;
        match kind {
            0 => c.handle(&key(0x46, true), t),
            1 => {
                c.handle(&CoreEvent::Cursor { rel_x: -3.0, rel_y: 0.3, over_cat: false }, t);
                for _ in 0..120 {
                    t += 16.0;
                    c.animate(t);
                }
                c.handle(&CoreEvent::Cursor { rel_x: 4.0, rel_y: 0.3, over_cat: false }, t);
            }
            _ => {}
        }
        let start = t;
        let (mut most, mut px, mut calm_after, mut head_after) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        let mut last_head = c.world[c.head];
        let mut trace = Vec::new();
        // The reach is watched until the cat lowers its paw by itself (about 1.8 s after the mouse stops).
        for f in 0..if kind == 2 { 112 } else { 250 } {
            t += 16.0;
            match kind {
                0 if f == 5 => c.handle(&key(0x46, false), t),
                2 if f < 19 => c.handle(&CoreEvent::MouseMove { x: 900.0 + f as f64 * 12.0, y: 600.0 }, t),
                _ => {}
            }
            c.animate(t);
            if c.world[c.head].z_axis.truncate().angle_between(last_head.z_axis.truncate()) > 2e-3 {
                head_after = t - start;
            }
            last_head = c.world[c.head];
            let o = off(&c);
            let (k, p) = max(&o);
            (most, px) = (most.max(k), px.max(p));
            if k > 0.05 {
                calm_after = t - start;
            }
            trace.push(o);
        }
        // Per chain: swings past rest that reach a quarter of the largest sideways move.
        let mut sides = vec![(0.0f64, 0usize); trace[0].len()];
        for o in &trace {
            for (k, &(_, _, sx)) in o.iter().enumerate() {
                if sx.abs() > 0.25 * px && sx.signum() != sides[k].0 {
                    sides[k].1 += (sides[k].0 != 0.0) as usize;
                    sides[k].0 = sx.signum();
                }
            }
        }
        let overshoots = sides.iter().map(|s| s.1).max().unwrap_or(0);
        swings.push(Swing { most, px, overshoots, calm_after, head_after });
    }
    (swings[0], typing, swings[1], swings[2])
}

#[test]
fn every_hat_swings_like_a_spring_bone_and_settles() {
    let mut wrong = Vec::new();
    for (_, id) in swaying_hats() {
        let (mut on_key, typing, mut turn, mut reach) = motion(id);
        eprintln!("{id:9} key {:.2} ({:4.1} px) typing {typing:.2} | turn {:.2} ({:4.1} px) x{} calm {} ms after the head | reach {:.2} ({:4.1} px) x{}",
            on_key.most, on_key.px, turn.most, turn.px, turn.overshoots, turn.calm_after - turn.head_after, reach.most, reach.px, reach.overshoots);
        // The feel at its own size: a module's sway is how far the user wants it to move.
        let sway = super::accessory::MODULES.iter().find(|m| m.0 == id).map_or(super::hats::SWAY, |m| super::accessory::load(m.1, m.2).manifest.sway);
        let typing = typing / sway;
        for s in [&mut on_key, &mut turn, &mut reach] {
            s.most /= sway;
        }
        // A visible bounce on every key; typing fast builds only a little on it.
        if on_key.most < 0.15 || typing > on_key.most * 1.25 {
            wrong.push(format!("{id}: key {:.2}, typing {typing:.2}", on_key.most));
        }
        // A turn swings the part with clear follow-through and settles about a second after the head; the party cone and
        // the capybara's mandarin stand on the turn's axis, so a pure turn leaves them be.
        let on_axis = matches!(id, "party" | "capybara");
        if (!on_axis && !(0.2..=0.6).contains(&turn.most)) || turn.overshoots > 2 || turn.calm_after > turn.head_after + 1000.0 {
            wrong.push(format!("{id}: turn {turn:?}"));
        }
        if reach.most < 0.3 || reach.overshoots > 2 {
            wrong.push(format!("{id}: reach {reach:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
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
