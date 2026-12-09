//! The port against three r124: tests/fixtures/three-r124.json is written by scripts/cat3d/native3d-fixtures.mjs.
use cat_scene3d::geom::*;
use cat_scene3d::math::*;
use glam::{DVec2, DVec3};
use serde_json::Value;

fn fixtures() -> Value {
    serde_json::from_str(include_str!("fixtures/three-r124.json")).unwrap()
}

fn nums(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

fn v3(v: &Value) -> DVec3 {
    let n = nums(v);
    DVec3::new(n[0], n[1], n[2])
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 2e-5, "{what}: {a} vs {b}");
}

fn same_positions(m: &MeshData, expected: &Value, what: &str) {
    let e = nums(expected);
    assert_eq!(m.positions.len() * 3, e.len(), "{what}: vertex count");
    for (i, p) in m.positions.iter().enumerate() {
        for k in 0..3 {
            close(p[k] as f64, e[i * 3 + k], &format!("{what} v{i}.{k}"));
        }
    }
}

fn same_mesh(m: &MeshData, expected: &Value, what: &str) {
    same_positions(m, &expected["positions"], what);
    let idx: Vec<u32> = expected["indices"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u32).collect();
    assert_eq!(&m.indices[..], &idx[..], "{what}: indices");
}

fn tail_points(f: &Value) -> Vec<DVec3> {
    f["tail_points"].as_array().unwrap().iter().map(v3).collect()
}

fn same_curve(c: &dyn Curve3, expected: &Value, what: &str) {
    for s in expected.as_array().unwrap() {
        let t = s["t"].as_f64().unwrap();
        let (p, d) = (c.point(t), c.tangent(t));
        let (ep, ed) = (v3(&s["point"]), v3(&s["tangent"]));
        for k in 0..3 {
            close(p[k], ep[k], &format!("{what} point t={t}"));
            close(d[k], ed[k], &format!("{what} tangent t={t}"));
        }
    }
}

#[test]
fn euler_matches_three() {
    let f = fixtures();
    let m = euler_xyz(0.3, -0.7, 1.1).to_cols_array();
    for (a, b) in m.iter().zip(nums(&f["euler"])) {
        close(*a, b, "euler");
    }
}

#[test]
fn catmull_tension_matches_three() {
    let f = fixtures();
    let c = CatmullRom { points: tail_points(&f), kind: CrKind::CatmullRom, tension: 0.5 };
    same_curve(&c, &f["catmull_tension"], "catmullrom");
}

#[test]
fn catmull_centripetal_matches_three() {
    let f = fixtures();
    let c = CatmullRom { points: tail_points(&f), kind: CrKind::Centripetal, tension: 0.5 };
    same_curve(&c, &f["catmull_centripetal"], "centripetal");
}

#[test]
fn quad_bezier_matches_three() {
    let f = fixtures();
    let c = QuadBezier3(DVec3::ZERO, DVec3::new(0.24, 0.005, 0.0), DVec3::new(0.44, -0.075, 0.0));
    let e = f["quad_bezier"].as_array().unwrap();
    for (i, p) in c.points(14).iter().enumerate() {
        let ep = v3(&e[i]);
        for k in 0..3 {
            close(p[k], ep[k], "quad bezier");
        }
    }
}

#[test]
fn profile_matches_three() {
    let f = fixtures();
    let pts: Vec<[f64; 2]> = f["profile_points"].as_array().unwrap().iter().map(|p| {
        let n = nums(p);
        [n[0], n[1]]
    }).collect();
    let prof = Profile::new(&pts);
    for s in f["profile"].as_array().unwrap() {
        let n = nums(s);
        close(prof.at(n[0]), n[1], "profile");
    }
}

fn ear_profile() -> Profile {
    Profile::new(&[[0.0, 0.3], [0.12, 0.285], [0.32, 0.22], [0.48, 0.13], [0.56, 0.062], [0.588, 0.0]])
}

#[test]
fn lathe_matches_three() {
    let f = fixtures();
    let ear = ear_profile();
    let pts: Vec<DVec2> = (0..29).map(|s| {
        let y = s as f64 / 28.0 * 0.588;
        DVec2::new(ear.at(y).max(0.0), y)
    }).collect();
    same_mesh(&lathe(&pts, 32), &f["ear_lathe"], "ear lathe");
}

#[test]
fn parametric_inner_ear_matches_three() {
    let f = fixtures();
    let ear = ear_profile();
    let m = parametric(|across, t| {
        let y = lerp(0.1, 0.47, t);
        let r = ear.at(y);
        let sweep = (across - 0.5) * 2.0 * 0.72 * (1.0 - t.powi(5)).max(0.0).sqrt() * (0.72 + (t * 6.0).min(1.0) * 0.28);
        DVec3::new(r * sweep.sin(), y, r * sweep.cos() * 0.5 + 0.007)
    }, 20, 28);
    same_mesh(&m, &f["inner_ear"], "inner ear");
}

#[test]
fn parametric_body_matches_three() {
    let f = fixtures();
    let body = BodyShape::new(1.31, 1.15);
    same_mesh(&parametric(|a, h| body.surface(a, h), 56, 44), &f["body"], "body");
}

#[test]
fn sphere_partial_matches_three() {
    let f = fixtures();
    let h = std::f64::consts::FRAC_PI_2;
    same_mesh(&sphere(0.303, 16, 8, h, h, 0.0, 1.5), &f["sphere_partial"], "sphere partial");
    same_mesh(&sphere(1.0, 40, 28, 0.0, std::f64::consts::TAU, 0.0, std::f64::consts::PI), &f["sphere_full"], "sphere");
}

#[test]
fn box_matches_three() {
    let f = fixtures();
    same_mesh(&boxg(0.04, 0.03, 0.09), &f["box"], "box");
}

#[test]
fn whisker_tube_matches_three() {
    let f = fixtures();
    let pts = QuadBezier3(DVec3::ZERO, DVec3::new(0.24, 0.005, 0.0), DVec3::new(0.44, -0.075, 0.0)).points(14);
    let c = CatmullRom { points: pts[..7].to_vec(), kind: CrKind::Centripetal, tension: 0.5 };
    same_mesh(&tube_static(&c, 8, 0.008, 5), &f["whisker_tube"], "whisker tube");
}

#[test]
fn update_tube_matches_three() {
    let f = fixtures();
    let c = CatmullRom { points: tail_points(&f), kind: CrKind::CatmullRom, tension: 0.5 };
    let mut m = tube_mesh();
    update_tube(&mut m.positions, &c, &|t| 0.73 * 0.16 * (1.0 + (1.0 - smoothstep(0.0, 0.16, t)).powi(2) * 0.7), DVec3::Z);
    same_positions(&m, &f["update_tube"], "update tube");
    assert_eq!(m.indices.len(), (TUBE_ROWS - 1) * TUBE_SIDES * 6);
}

fn slab_summary(m: &MeshData) -> (usize, Vec<[f64; 3]>, f64, f64) {
    let r6 = |x: f32| (x as f64 * 1e6).round() / 1e6;
    let mut set: Vec<[f64; 3]> = m.positions.iter().map(|p| [r6(p[0]), r6(p[1]), r6(p[2])]).collect();
    set.sort_by(|a, b| a.partial_cmp(b).unwrap());
    set.dedup();
    let (mut cap, mut side) = (0.0, 0.0);
    for t in m.indices.chunks(3) {
        let p = |i: u32| DVec3::from_array(m.positions[i as usize].map(|x| x as f64));
        let n = (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0]));
        if n.y.abs() > 0.999 * n.length() { cap += n.length() / 2.0 } else { side += n.length() / 2.0 }
    }
    (m.indices.len() / 3, set, cap, side)
}

fn same_slab(m: &MeshData, e: &Value, what: &str) {
    let (tris, set, cap, side) = slab_summary(m);
    assert_eq!(tris as u64, e["triangles"].as_u64().unwrap(), "{what} triangles");
    let ev: Vec<Vec<f64>> = e["vertices"].as_array().unwrap().iter().map(nums).collect();
    assert_eq!(set.len(), ev.len(), "{what} vertex set size");
    for (a, b) in set.iter().zip(ev.iter()) {
        for k in 0..3 {
            close(a[k], b[k], what);
        }
    }
    close(cap, e["cap_area"].as_f64().unwrap(), "cap area");
    close(side, e["side_area"].as_f64().unwrap(), "side area");
}

#[test]
fn rounded_slab_matches_three() {
    let f = fixtures();
    same_slab(&rounded_slab(0.15, 0.15, 0.035, 0.09), &f["slab_1u"], "slab 1u");
    same_slab(&rounded_slab(0.18 * 15.0 + 0.2, 0.18 * 5.0 + 0.2, 0.11, 0.1), &f["board"], "board");
}

#[test]
fn rounded_slab_faces_point_outward() {
    // Caps: top normal +y, bottom -y (three's FrontSide keycaps would vanish otherwise).
    let m = rounded_slab(0.15, 0.15, 0.035, 0.09);
    for t in m.indices.chunks(3) {
        let p = |i: u32| DVec3::from_array(m.positions[i as usize].map(|x| x as f64));
        let c = (p(t[0]) + p(t[1]) + p(t[2])) / 3.0;
        let n = (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0]));
        let out = c - DVec3::new(0.0, 0.045, 0.0);
        assert!(n.dot(out) > 0.0, "inward face at {c:?}");
    }
}
