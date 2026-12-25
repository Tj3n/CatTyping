use super::*;
use std::f64::consts::FRAC_PI_2;

/// A chain of 3 bones up +y from the origin, reach 0.3; rings of radius 0.1 every 0.05 from y -0.2 to 1, and a
/// brim of 20 vertices at y -0.1, radius 0.5.
fn test_rig(feel: Feel) -> SwayRig {
    let mut positions = Vec::new();
    for k in 0..=24 {
        let y = -0.2 + k as f64 * 0.05;
        for i in 0..8 {
            let a = i as f64 / 8.0 * TAU;
            positions.push([0.1 * a.cos(), y, 0.1 * a.sin()].map(|v| v as f32));
        }
    }
    for i in 0..20 {
        let a = i as f64 / 20.0 * TAU;
        positions.push([0.5 * a.cos(), -0.1, 0.5 * a.sin()].map(|v| v as f32));
    }
    let points = vec![DVec3::ZERO, DVec3::new(0.0, 1.0 / 3.0, 0.0), DVec3::new(0.0, 2.0 / 3.0, 0.0), DVec3::Y];
    SwayRig::new(&[Chain::soft(points, 0.3)], feel, Arc::new(MeshData { positions, ..MeshData::default() }))
}

fn skinned(rig: &SwayRig) -> Vec<[f32; 3]> {
    let mut out = rig.rest().positions.clone();
    rig.skin(&mut out);
    out
}

fn moved(a: [f32; 3], b: [f32; 3]) -> f64 {
    DVec3::from(a.map(f64::from)).distance(DVec3::from(b.map(f64::from)))
}

const FRAME: f64 = 1.0 / 60.0;

#[test]
fn a_kick_swings_and_settles_to_the_exact_rest_shape() {
    let mut rig = test_rig(KNIT);
    let far = CatColliders::default();
    let top = rig.rest().positions.len() - 21;
    rig.kick(1.0);
    let (mut most, mut settled_at) = (0.0f64, None);
    for f in 1..=120 {
        let moving = rig.step(FRAME, DMat4::IDENTITY, &far);
        most = most.max(moved(skinned(&rig)[top], rig.rest().positions[top]));
        if !moving && settled_at.is_none() {
            settled_at = Some(f);
        }
    }
    assert!(most >= 0.02, "the tip swings: {most}");
    let at = settled_at.expect("settles");
    assert!(at as f64 * FRAME <= 1.5, "settled after {} s", at as f64 * FRAME);
    assert!(rig.is_still());
    assert_eq!(skinned(&rig), rig.rest().positions);
}

#[test]
fn a_sway_amount_scales_how_far_it_moves_and_nothing_else() {
    let far = CatColliders::default();
    let (mut one, mut half) = (test_rig(KNIT), test_rig(KNIT.scaled(0.5)));
    // A key, then the head swept sideways and tipped: every bend half as far, at the same moments.
    one.kick(1.0);
    half.kick(1.0);
    for f in 0..60 {
        let t = f as f64 * FRAME;
        let at = DMat4::from_translation(DVec3::new((t * 9.0).sin() * 0.4, 0.0, 0.0)) * DMat4::from_rotation_z(0.2 * t);
        one.step(FRAME, at, &far);
        half.step(FRAME, at, &far);
        for (a, b) in one.bones.iter().zip(&half.bones) {
            assert!((a.angle * 0.5 - b.angle).length() < 1e-9, "frame {f}: {} against {}", a.angle, b.angle);
        }
    }
    assert!(one.bones.iter().any(|b| b.angle.length() > 0.05), "it swung");
}

#[test]
fn only_weighted_vertices_move() {
    let mut rig = test_rig(KNIT);
    let far = CatColliders::default();
    rig.kick(1.0);
    for _ in 0..10 {
        rig.step(FRAME, DMat4::IDENTITY, &far);
    }
    let (out, rest) = (skinned(&rig), &rig.rest().positions);
    for (k, (a, b)) in out.iter().zip(rest.iter()).enumerate() {
        if b[1] < 0.0 {
            assert_eq!(a, b, "vertex {k} below the root moved");
        }
    }
    assert!(out.iter().zip(rest.iter()).any(|(a, b)| b[1] > 0.5 && moved(*a, *b) > 1e-3));
}

#[test]
fn twenty_keys_at_15_per_second_stay_within_max_angle() {
    let mut rig = test_rig(KNIT);
    let far = CatColliders::default();
    for k in 0..20 {
        rig.kick(if k % 2 == 0 { 1.0 } else { -1.0 });
        for _ in 0..4 {
            rig.step(FRAME, DMat4::IDENTITY, &far);
            for b in &rig.bones {
                assert!(b.angle.x.abs() <= KNIT.max_angle + 1e-9 && b.angle.y.abs() <= KNIT.max_angle + 1e-9, "{:?}", b.angle);
            }
        }
    }
}

#[test]
fn anchor_motion_drags_and_breathing_does_not() {
    let mut rig = test_rig(EARS);
    let far = CatColliders::default();
    let (mut t, mut x, mut v) = (0.0, 0.0, 0.0);
    rig.step(FRAME, DMat4::IDENTITY, &far);
    // 0.2 s speeding up toward +x: the tip lags behind, toward -x.
    for _ in 0..12 {
        v += 20.0 * FRAME;
        x += v * FRAME;
        rig.step(FRAME, DMat4::from_translation(DVec3::new(x, 0.0, 0.0)), &far);
    }
    let anchor = DMat4::from_translation(DVec3::new(x, 0.0, 0.0));
    let tip = anchor.inverse().transform_point3(rig.bones_at(anchor).last().unwrap().1);
    assert!(tip.x < 0.0, "the tip lags: {tip}");
    // 0.2 s slowing down, then still: settled within 1.5 s of stopping.
    for _ in 0..12 {
        v -= 20.0 * FRAME;
        x += v * FRAME;
        rig.step(FRAME, DMat4::from_translation(DVec3::new(x, 0.0, 0.0)), &far);
    }
    let stop = DMat4::from_translation(DVec3::new(x, 0.0, 0.0));
    let settled = (1..=90).any(|_| !rig.step(FRAME, stop, &far));
    assert!(settled && rig.is_still(), "settles");
    // Breathing: 0.005 up and down at 0.3 Hz never wakes it.
    for _ in 0..300 {
        t += FRAME;
        let bob = DMat4::from_translation(DVec3::new(x, 0.005 * (TAU * 0.3 * t).sin(), 0.0));
        assert!(!rig.step(FRAME, bob, &far), "woken at {t}");
    }
}

#[test]
fn a_jump_of_the_anchor_stays_bounded() {
    let mut rig = test_rig(EARS);
    let far = CatColliders::default();
    rig.step(FRAME, DMat4::IDENTITY, &far);
    rig.step(FRAME, DMat4::IDENTITY, &far);
    let jumped = DMat4::from_translation(DVec3::new(1.0, 0.0, 0.0));
    let turned = jumped * DMat4::from_rotation_z(FRAC_PI_2);
    for anchor in [jumped, turned] {
        rig.step(FRAME, anchor, &far);
        for b in &rig.bones {
            assert!(b.angle.x.abs() <= EARS.max_angle + 1e-9 && b.angle.y.abs() <= EARS.max_angle + 1e-9, "{:?}", b.angle);
        }
    }
    let settled = (1..=90).any(|_| !rig.step(FRAME, turned, &far));
    assert!(settled, "settles within 1.5 s");
}

#[test]
fn bone_points_stay_out_of_colliders() {
    let mut rig = test_rig(KNIT);
    let (centre, radii) = (DVec3::new(0.45, 0.8, 0.0), DVec3::splat(0.3));
    let colliders = CatColliders {
        head: DMat4::from_scale_rotation_translation(radii, DQuat::IDENTITY, centre),
        ..CatColliders::default()
    };
    let mut pushed = 0;
    for side in [1.0, -1.0] {
        for _ in 0..10 {
            rig.kick(side);
        }
        for _ in 0..120 {
            rig.step(1.0 / 120.0, DMat4::IDENTITY, &colliders);
            for (bone, (_, tip)) in rig.bones.iter().zip(rig.bones_at(DMat4::IDENTITY)) {
                let q = (tip - centre) / (radii + bone.radius);
                assert!(q.length() >= 1.0 - 1e-3, "tip {tip} in the head");
                pushed += (q.length() < 1.05) as usize;
            }
        }
    }
    assert!(pushed > 0, "the swing should reach the colliders");
}

#[test]
fn a_reset_rig_does_not_take_the_anchors_speed_for_a_jolt() {
    let mut rig = test_rig(EARS);
    let at = |k: usize| DMat4::from_translation(DVec3::X * 0.5 * k as f64 * FRAME);
    for k in 0..5 {
        rig.step(FRAME, at(k), &CatColliders::default());
    }
    rig.reset();
    for k in 5..10 {
        assert!(!rig.step(FRAME, at(k), &CatColliders::default()), "woke at frame {k}: a steady move is no jolt");
    }
}

/// A chain of 2 bones hanging straight down from the origin, rings of radius 0.05 along it.
fn hanging_rig(feel: Feel) -> SwayRig {
    let positions = (0..=20).flat_map(|k| (0..6).map(move |i| {
        let a = i as f64 / 6.0 * TAU;
        [0.05 * a.cos(), -0.05 * k as f64, 0.05 * a.sin()].map(|v| v as f32)
    })).collect();
    SwayRig::new(&[Chain::soft(vec![DVec3::ZERO, DVec3::new(0.0, -0.5, 0.0), DVec3::NEG_Y], 0.2)], feel, Arc::new(MeshData { positions, ..MeshData::default() }))
}

#[test]
fn a_tilted_anchor_lets_a_hanging_part_hang_then_holds_still() {
    let far = CatColliders::default();
    let mut rig = hanging_rig(KNIT);
    let tilt = DMat4::from_rotation_z(0.4);
    let mut f = 0;
    while rig.step(FRAME, tilt, &far) {
        f += 1;
        assert!(f < 180, "never holds still");
    }
    // The chain's end hangs at least halfway back toward the ground.
    let bones = rig.bones_at(tilt);
    let hang = (bones[1].1 - bones[0].0).angle_between(DVec3::NEG_Y);
    assert!(hang < 0.2, "hangs {hang} rad off the ground's way");
    assert!(rig.is_still() && !rig.step(FRAME, tilt, &far), "held still under the tilt");
    // Upright again: back to the exact rest shape.
    let mut f = 0;
    while rig.step(FRAME, DMat4::IDENTITY, &far) {
        f += 1;
        assert!(f < 180, "never settles upright");
    }
    assert_eq!(skinned(&rig), rig.rest().positions);
}

#[test]
fn a_part_folded_against_itself_is_weighted_along_itself() {
    // Two legs of a tube 0.3 apart: the first stays, the second (folded down beside it) swings.
    let ring = |x: f64| (0..=10).flat_map(move |k| (0..6).map(move |i| {
        let a = i as f64 / 6.0 * TAU;
        DVec3::new(x + 0.12 * a.cos(), 0.1 * k as f64, 0.12 * a.sin())
    })).collect::<Vec<_>>();
    let points: Vec<DVec3> = ring(0.0).into_iter().chain(ring(0.3)).collect();
    let mesh = Arc::new(MeshData { positions: points.iter().map(|p| p.to_array().map(|v| v as f32)).collect(), ..MeshData::default() });
    let chain = [Chain::soft(vec![DVec3::new(0.3, 1.0, 0.0), DVec3::new(0.3, 0.5, 0.0), DVec3::new(0.3, 0.0, 0.0)], 0.2)];
    let weighted = |rig: &SwayRig| rig.weights.iter().map(|w| w.0 as usize).collect::<Vec<_>>();
    // By distance the still leg's near side is taken along.
    assert!(weighted(&SwayRig::new(&chain, KNIT, mesh.clone())).iter().any(|&v| v < 66));
    let along: Vec<DVec3> = points.iter().map(|p| DVec3::new(if p.x < 0.15 { 0.0 } else { 0.3 }, p.y, 0.0)).collect();
    let rig = SwayRig::new_along(&chain, KNIT, mesh, Some(&along));
    let w = weighted(&rig);
    assert!(w.iter().all(|&v| v >= 66), "the still leg is weighted: {w:?}");
    // The swinging leg, but for its first bone's fade-in from rest at the fold.
    assert!(w.len() > 50, "{} of 66", w.len());
    assert!(rig.bones[0].radius > 0.11, "the bones keep the part's real thickness");
}

#[test]
fn a_steady_anchor_wakes_nothing_on_uneven_frame_gaps() {
    // Moving at a steady 0.5 units/s, with frames 8 ms and 25 ms apart in turn (a wake, a hitch, a fast display).
    let mut rig = test_rig(KNIT);
    let (mut t, far) = (0.0, CatColliders::default());
    for f in 0..60 {
        let dt = if f % 2 == 0 { 0.008 } else { 0.025 };
        t += dt;
        assert!(!rig.step(dt, DMat4::from_translation(DVec3::X * 0.5 * t), &far), "woke at frame {f}");
    }
}

#[test]
fn a_swing_moves_on_every_frame_of_a_144_hz_display() {
    let mut rig = test_rig(KNIT);
    let far = CatColliders::default();
    rig.kick(1.0);
    let mut was = skinned(&rig);
    for f in 0..30 {
        assert!(rig.step(1.0 / 144.0, DMat4::IDENTITY, &far));
        let now = skinned(&rig);
        assert_ne!(now, was, "frame {f} did not move");
        was = now;
    }
}

#[test]
fn a_long_hanging_chain_hangs_no_further_than_the_ground() {
    let positions = (0..=30).map(|k| [0.0, -k as f32 / 30.0, 0.0]).collect();
    let points = (0..=4).map(|k| DVec3::new(0.0, -k as f64 / 4.0, 0.0)).collect();
    let mut rig = SwayRig::new(&[Chain::soft(points, 0.2)], KNIT, Arc::new(MeshData { positions, ..MeshData::default() }));
    let tilt = DMat4::from_rotation_z(0.5);
    let far = CatColliders::default();
    for _ in 0..240 {
        rig.step(FRAME, tilt, &far);
    }
    let bones = rig.bones_at(tilt);
    let way = bones[3].1 - bones[0].0;
    // The tilt turns the rest shape's way to +x of straight down; hanging carries it back toward down, never past.
    assert!(way.x >= -1e-3, "hangs past the ground: {way:?}");
}

#[test]
fn a_slight_tilt_wakes_nothing() {
    let mut rig = hanging_rig(KNIT);
    for _ in 0..30 {
        assert!(!rig.step(FRAME, DMat4::from_rotation_z(0.04), &CatColliders::default()));
    }
}

#[test]
fn a_kicked_rig_settles_while_the_anchor_sways_below_the_wake_threshold() {
    // A slow sway, half the wake threshold at most: breathing, an idle look round.
    let w = TAU * 0.25;
    let amp = 0.5 * WAKE / (w * w);
    let mut rig = test_rig(KNIT);
    rig.kick(1.0);
    let mut f = 0;
    while rig.step(FRAME, DMat4::from_translation(DVec3::X * amp * (w * f as f64 * FRAME).sin()), &CatColliders::default()) {
        f += 1;
        assert!(f as f64 * FRAME <= 1.5, "still moving after 1.5 s");
    }
}

#[test]
fn a_rest_shape_touching_a_collider_still_settles() {
    // The tip (0, 1, 0), radius about 0.1: a head 0.15 above it reaches it once grown by that radius; a head
    // round the tip holds it at any radius.
    for (at, size) in [(1.15, 0.1), (1.0, 0.05)] {
        let mut rig = test_rig(EARS);
        let c = CatColliders { head: DMat4::from_translation(DVec3::Y * at) * DMat4::from_scale(DVec3::splat(size)), ..CatColliders::default() };
        rig.kick(1.0);
        let mut frames = 0;
        while rig.step(FRAME, DMat4::IDENTITY, &c) {
            frames += 1;
            assert!(frames < 180, "head at {at}: never settles");
        }
    }
}

#[test]
fn a_grown_ellipsoid_keeps_the_bodys_shear() {
    let sheared = DMat4::from_cols_array(&[1.0, 0.0, 0.0, 0.0, 0.3, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
    let m = sheared * DMat4::from_scale(DVec3::new(0.5, 0.8, 0.4));
    assert!(grown(m, 0.0).abs_diff_eq(m, 1e-9), "{:?}", grown(m, 0.0));
    let turned = DMat4::from_rotation_y(0.4) * DMat4::from_scale(DVec3::new(0.5, 0.8, 0.4));
    let want = DMat4::from_rotation_y(0.4) * DMat4::from_scale(DVec3::new(0.6, 0.9, 0.5));
    assert!(grown(turned, 0.1).abs_diff_eq(want, 1e-9));
}

#[test]
fn a_following_chain_swings_from_its_top_down_to_its_tip() {
    // Three bones hanging straight down; a push at the top.
    let positions = (0..=30).map(|k| [0.0, -k as f32 / 30.0, 0.0]).collect();
    let points = (0..=3).map(|k| DVec3::new(0.0, -k as f64 / 3.0, 0.0)).collect();
    let feel = Feel { follow: 1.0, ..KNIT };
    let mut rig = SwayRig::new(&[Chain::soft(points, 0.2)], feel, Arc::new(MeshData { positions, ..MeshData::default() }));
    let far = CatColliders::default();
    rig.push(2.0);
    // The bones below are left behind at first, keeping their own momentum.
    rig.step(FRAME, DMat4::IDENTITY, &far);
    let turned: Vec<f64> = rig.bones.iter().scan(0.0, |sum, b| { *sum += b.angle.x; Some(*sum) }).collect();
    assert!(turned[2].abs() < 0.5 * turned[0].abs(), "turned at first {turned:?}");
    let (mut most, mut when) = ([0.0f64; 3], [0usize; 3]);
    for f in 0..90 {
        rig.step(FRAME, DMat4::IDENTITY, &far);
        for (k, (_, tip)) in rig.bones_at(DMat4::IDENTITY).into_iter().enumerate() {
            if tip.x.abs() > most[k] {
                (most[k], when[k]) = (tip.x.abs(), f);
            }
        }
    }
    assert!(when[0] < when[1] && when[1] < when[2], "peaks at frames {when:?}");
    assert!(most[2] > most[0], "the tip swings furthest: {most:?}");
}

#[test]
fn a_flat_part_swings_only_sideways() {
    let mut rig = hanging_rig(Feel { flat: true, ..KNIT });
    let far = CatColliders::default();
    // The anchor speeds up toward the viewer and tips forward.
    let (mut z, mut v) = (0.0, 0.0);
    for f in 0..30 {
        v += 20.0 * FRAME;
        z += v * FRAME;
        rig.step(FRAME, DMat4::from_translation(DVec3::Z * z) * DMat4::from_rotation_x(0.01 * f as f64), &far);
    }
    rig.kick(1.0);
    for _ in 0..10 {
        rig.step(FRAME, DMat4::from_translation(DVec3::Z * z) * DMat4::from_rotation_x(0.3), &far);
    }
    assert!(rig.bones.iter().all(|b| b.angle.y == 0.0) && rig.bones[0].angle.x != 0.0, "{:?}", rig.bones.iter().map(|b| b.angle).collect::<Vec<_>>());
}

#[test]
fn a_held_rig_hangs_still_where_gravity_settles_it() {
    let far = CatColliders::default();
    let tilt = DMat4::from_rotation_z(0.4);
    let mut swung = hanging_rig(KNIT);
    while swung.step(FRAME, tilt, &far) {}
    let mut held = hanging_rig(KNIT);
    held.kick(1.0);
    held.hold(tilt);
    assert!(held.is_still() && held.shiver() == 0.0);
    for (a, b) in held.bones.iter().zip(&swung.bones) {
        assert!(a.angle.distance(b.angle) < 0.01, "held {} where it settles at {}", a.angle, b.angle);
    }
    assert!(!held.step(FRAME, tilt, &far), "still once held");
    held.hold(DMat4::IDENTITY);
    assert_eq!(skinned(&held), held.rest().positions);
}

#[test]
fn a_chain_stiffer_down_its_length_bends_less_below() {
    // The most the last of three hanging bones bends from the one above after a push at the top.
    let bend = |stiffen: f64| {
        let positions = (0..=30).map(|k| [0.0, -k as f32 / 30.0, 0.0]).collect();
        let points = (0..=3).map(|k| DVec3::new(0.0, -k as f64 / 3.0, 0.0)).collect();
        let mut rig = SwayRig::new(&[Chain::soft(points, 0.2)], Feel { stiffness: 110.0, damping: 10.0, follow: 1.0, stiffen, ..KNIT }, Arc::new(MeshData { positions, ..MeshData::default() }));
        rig.push(2.0);
        (0..90).map(|_| { rig.step(FRAME, DMat4::IDENTITY, &CatColliders::default()); rig.bones[2].angle.x.abs() }).fold(0.0, f64::max)
    };
    let (even, stiffer) = (bend(1.0), bend(2.0));
    assert!(stiffer < 0.7 * even, "bends {stiffer} vs {even}");
}

#[cfg(feature = "plus")]
/// What of a chain's part it leaves rigid: the farthest vertex its bones move at least half way, if that lies past
/// its reach from the last tip, and the unweighted vertices past its end if more than a stray few: reached over the
/// surface from the last bone's vertices through unweighted ones, each farther over the surface from the chain's
/// root than its last tip by half a reach to two, nearer the tip than the root and within two reaches of the tip
/// (so not the rigid body a short chain stands on, nor a neighbouring part reached the long way round).
pub(in super::super) fn left_rigid(rig: &SwayRig, chains: &[Chain]) -> Vec<String> {
    let pos: Vec<DVec3> = rig.rest.positions.iter().map(|p| DVec3::from(p.map(f64::from))).collect();
    // The surface, its seams welded.
    let mut key = std::collections::HashMap::new();
    let weld: Vec<usize> = pos.iter().map(|p| { let k = (p * 1e4).round().as_ivec3(); let n = key.len(); *key.entry(k).or_insert(n) }).collect();
    let mut near = vec![Vec::new(); key.len()];
    for t in rig.rest.indices.chunks(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (a, b) = (weld[a as usize], weld[b as usize]);
            near[a].push(b);
            near[b].push(a);
        }
    }
    let mut at = vec![DVec3::ZERO; key.len()];
    weld.iter().zip(&pos).for_each(|(w, p)| at[*w] = *p);
    // Each vertex's main bone, and whether it follows it at least half way.
    let mut bone = vec![None; key.len()];
    let mut firm = vec![false; key.len()];
    for (v, [(b, w), _]) in &rig.weights {
        bone[weld[*v as usize]] = Some(*b as usize);
        firm[weld[*v as usize]] = *w >= 0.5;
    }
    // The vertices round a point inside a hollow part (a chain runs down its middle): the nearest and any as near
    // within 0.1, on every side.
    let round = |p: DVec3| -> Vec<usize> { let d = at.iter().map(|q| q.distance(p)).fold(f64::INFINITY, f64::min) + 0.1; (0..at.len()).filter(|v| at[*v].distance(p) < d).collect() };
    let mut wrong = Vec::new();
    let mut first = 0;
    for (c, Chain { points, reach, firm: whole, .. }) in chains.iter().enumerate() {
        let range = first..first + points.len() - 1;
        first = range.end;
        // A firm part ends at its seam, the hat beyond it still (`firm_and_still` checks those).
        if *whole {
            continue;
        }
        let (root, tip) = (points[0], *points.last().unwrap());
        let mine: Vec<usize> = (0..at.len()).filter(|v| firm[*v] && bone[*v].is_some_and(|b| range.contains(&b))).collect();
        let far = mine.iter().copied().max_by(|a, b| at[*a].distance(root).total_cmp(&at[*b].distance(root))).unwrap();
        if at[far].distance(tip) > *reach {
            wrong.push(format!("chain {c}: its farthest vertex {:.2?} is {:.2} from its tip", at[far], at[far].distance(tip)));
        }
        // Over the surface from the root.
        let mut g = vec![f64::INFINITY; at.len()];
        let mut todo = std::collections::BinaryHeap::new();
        for v in round(root) {
            g[v] = 0.0;
            todo.push((std::cmp::Reverse(0u64), v));
        }
        while let Some((std::cmp::Reverse(d), u)) = todo.pop() {
            let d = f64::from_bits(d);
            if d > g[u] { continue }
            for &v in &near[u] {
                let e = d + at[u].distance(at[v]);
                if e < g[v] { g[v] = e; todo.push((std::cmp::Reverse(e.to_bits()), v)); }
            }
        }
        let end = round(tip).into_iter().map(|v| g[v]).fold(f64::INFINITY, f64::min);
        let mut seen: Vec<bool> = vec![false; at.len()];
        let mut stack: Vec<usize> = (0..at.len()).filter(|v| bone[*v] == Some(range.end - 1)).collect();
        let mut past = 0;
        while let Some(u) = stack.pop() {
            for &v in &near[u] {
                let beyond = (end + 0.5 * reach..end + 2.0 * reach).contains(&g[v]) && at[v].distance(tip) < at[v].distance(root) && at[v].distance(tip) < 2.0 * reach;
                if bone[v].is_none() && beyond && !seen[v] {
                    seen[v] = true;
                    past += 1;
                    stack.push(v);
                }
            }
        }
        // A stray vertex or two where a neighbouring rigid part touches the end is fine; a cut-off end is many.
        if past * 50 > mine.len() {
            wrong.push(format!("chain {c}: {past} vertices past its end follow no bone"));
        }
    }
    wrong
}

#[cfg(feature = "plus")]
/// A built-in module's rig, as a hat builds it, and its chains.
fn module_rig(id: &str) -> (SwayRig, Vec<Chain>) {
    let (manifest, hat) = super::super::accessory::module(id).unwrap();
    let m = super::super::accessory::load(manifest, hat);
    (SwayRig::new(&m.chains, m.manifest.feel(), Arc::new(m.mesh)), m.chains)
}

#[cfg(feature = "plus")]
/// The vertices in `part` that do not follow one bone fully, and those in `still` that follow any.
fn firm_and_still(rig: &SwayRig, part: &dyn Fn(DVec3) -> bool, still: &dyn Fn(DVec3) -> bool) -> (usize, usize, usize) {
    let pos = |v: usize| DVec3::from(rig.rest.positions[v].map(f64::from));
    let full: Vec<bool> = {
        let mut f = vec![false; rig.rest.positions.len()];
        for (v, [(_, w), _]) in &rig.weights { f[*v as usize] = *w > 0.999; }
        f
    };
    let moved: Vec<u32> = rig.weights.iter().map(|w| w.0).collect();
    let n = (0..full.len()).filter(|&v| part(pos(v))).count();
    let loose = (0..full.len()).filter(|&v| part(pos(v)) && !full[v]).count();
    let stirred = moved.iter().filter(|&&v| still(pos(v as usize))).count();
    (n, loose, stirred)
}

#[cfg(feature = "plus")]
#[test]
fn every_chain_runs_to_the_end_of_its_part() {
    for id in ["witch", "frog", "shark", "crab", "bear", "capybara"] {
        let (rig, chains) = module_rig(id);
        let wrong = left_rigid(&rig, &chains);
        assert!(wrong.is_empty(), "{id}: {wrong:#?}");
    }
}

#[cfg(feature = "plus")]
#[test]
fn all_three_of_the_sharks_fins_follow_their_bones_to_the_tip() {
    let (rig, chains) = module_rig("shark");
    assert_eq!(chains.len(), 3, "the top fin and the two side fins");
    let mut on = vec![false; rig.rest.positions.len()];
    for (v, _) in &rig.weights { on[*v as usize] = true; }
    let pos = |v: usize| DVec3::from(rig.rest.positions[v].map(f64::from));
    let fin = |p: DVec3| p.x.abs() > 1.2 || (p.y > 1.55 && p.z < -0.6);
    let left: Vec<DVec3> = (0..on.len()).filter(|&v| fin(pos(v)) && !on[v]).map(pos).collect();
    assert!(left.is_empty(), "{} fin vertices follow no bone, as {:.2?}", left.len(), left.first());
    // The tail and the body stay: the side fins grow out of the body's wall at |x| 0.75.
    let (_, _, stirred) = firm_and_still(&rig, &|_| false, &|p| p.z < -2.0 || p.y < 0.9 && p.x.abs() < 0.7);
    assert_eq!(stirred, 0, "the tail or the body moves");
}

#[cfg(feature = "plus")]
#[test]
fn the_frogs_eyes_and_the_bears_ears_move_whole_and_nothing_else() {
    for id in ["frog", "bear"] {
        let (rig, chains) = module_rig(id);
        // One bone per chain: only painted vertices, each on its own chain's bone alone, most of them fully (all
        // but the blend inside the painted edge).
        let n: usize = chains.iter().map(|c| c.vertices.len()).sum();
        let wrong = rig.weights.iter().filter(|(v, [(b, _), (_, w2)])| *w2 != 0.0 || !chains[*b as usize].vertices.contains(&(*v as usize))).count();
        let full = rig.weights.iter().filter(|(_, [(_, w), _])| *w == 1.0).count();
        assert!(n > 1000 && wrong == 0 && full * 2 > n, "{id}: {wrong} weighted off their own painted part, {full} of {n} painted fully on it");
    }
}
