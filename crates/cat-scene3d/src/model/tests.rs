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
        // The witch's cone and the party hat sit between the ears; the Christmas hat leans over the right one.
        let out = [matches!(id, "party" | "witch" | "xmas"), matches!(id, "party" | "witch")];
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
