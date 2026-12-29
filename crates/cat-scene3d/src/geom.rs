//! Ports of the three r124 generators and curves catModel3d.js uses (fixture_tests.rs pins them to three).
use crate::math::{clamp, smoothstep};
use glam::{DMat4, DVec2, DVec3};
use serde::{Deserialize, Serialize};
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

/// Positions (f32, ready to upload) and triangle indices. The indices never change after build, so they are shared:
/// copying a moving mesh (`Arc::make_mut` while a PickScene holds it) copies only its positions.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub indices: Arc<[u32]>,
    /// three's colour attribute, one per vertex; empty for a mesh without one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<[f32; 3]>,
    /// three's uv attribute (v up, as three has it), one per vertex; empty for a mesh that is never textured.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uvs: Vec<[f32; 2]>,
}

fn f32x3(v: DVec3) -> [f32; 3] {
    [v.x as f32, v.y as f32, v.z as f32]
}

impl MeshData {
    pub(crate) fn from(points: Vec<DVec3>, indices: Vec<u32>) -> MeshData {
        MeshData { positions: points.into_iter().map(f32x3).collect(), indices: indices.into(), colors: Vec::new(), uvs: Vec::new() }
    }

    /// three's `geometry.translate` / `rotateX` baked into the vertices.
    pub fn transformed(mut self, m: DMat4) -> MeshData {
        for p in &mut self.positions {
            *p = f32x3(m.transform_point3(DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)));
        }
        self
    }
}

pub trait Curve3 {
    fn point(&self, t: f64) -> DVec3;

    /// three's `Curve.getTangent`: a finite difference 0.0001 either side, clamped to 0..1.
    fn tangent(&self, t: f64) -> DVec3 {
        let (t1, t2) = ((t - 0.0001).max(0.0), (t + 0.0001).min(1.0));
        (self.point(t2) - self.point(t1)).normalize()
    }

    fn points(&self, divisions: u32) -> Vec<DVec3> {
        (0..=divisions).map(|d| self.point(d as f64 / divisions as f64)).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CrKind {
    Centripetal,
    CatmullRom,
}

/// three's `CatmullRomCurve3`, open.
#[derive(Clone, Debug)]
pub struct CatmullRom {
    pub points: Vec<DVec3>,
    pub kind: CrKind,
    pub tension: f64,
}

/// Coefficients of three's `CubicPoly`.
fn cubic(x0: f64, x1: f64, t0: f64, t1: f64, s: f64) -> f64 {
    let (c0, c1) = (x0, t0);
    let c2 = -3.0 * x0 + 3.0 * x1 - 2.0 * t0 - t1;
    let c3 = 2.0 * x0 - 2.0 * x1 + t0 + t1;
    c0 + c1 * s + c2 * s * s + c3 * s * s * s
}

impl Curve3 for CatmullRom {
    fn point(&self, t: f64) -> DVec3 {
        let pts = &self.points;
        let l = pts.len();
        let p = (l - 1) as f64 * t;
        let mut int = p.floor() as usize;
        let mut weight = p - int as f64;
        if weight == 0.0 && int == l - 1 {
            int = l - 2;
            weight = 1.0;
        }
        let p0 = if int > 0 { pts[int - 1] } else { pts[0] - pts[1] + pts[0] };
        let (p1, p2) = (pts[int], pts[int + 1]);
        let p3 = if int + 2 < l { pts[int + 2] } else { pts[l - 1] - pts[l - 2] + pts[l - 1] };
        // Once for the three axes: the powers are the dearest part of a point.
        let mut dt = [1.0; 3];
        if self.kind == CrKind::Centripetal {
            dt = [(p0, p1), (p1, p2), (p2, p3)].map(|(a, b): (DVec3, DVec3)| a.distance_squared(b).powf(0.25));
            if dt[1] < 1e-4 {
                dt[1] = 1.0;
            }
            for k in [0, 2] {
                if dt[k] < 1e-4 {
                    dt[k] = dt[1];
                }
            }
        }
        let [dt0, dt1, dt2] = dt;
        let axis = |k: usize| -> f64 {
            let (x0, x1, x2, x3) = (p0[k], p1[k], p2[k], p3[k]);
            match self.kind {
                CrKind::CatmullRom => cubic(x1, x2, self.tension * (x2 - x0), self.tension * (x3 - x1), weight),
                CrKind::Centripetal => {
                    let t1 = ((x1 - x0) / dt0 - (x2 - x0) / (dt0 + dt1) + (x2 - x1) / dt1) * dt1;
                    let t2 = ((x2 - x1) / dt1 - (x3 - x1) / (dt1 + dt2) + (x3 - x2) / dt2) * dt1;
                    cubic(x1, x2, t1, t2, weight)
                }
            }
        };
        DVec3::new(axis(0), axis(1), axis(2))
    }
}

/// three's `QuadraticBezierCurve3`.
#[derive(Clone, Copy, Debug)]
pub struct QuadBezier3(pub DVec3, pub DVec3, pub DVec3);

impl Curve3 for QuadBezier3 {
    fn point(&self, t: f64) -> DVec3 {
        let k = 1.0 - t;
        self.0 * (k * k) + self.1 * (2.0 * k * t) + self.2 * (t * t)
    }
}

/// Arc-length table of three's `Curve.getLengths` (200 divisions) and `getUtoTmapping`.
fn u_to_t(lengths: &[f64], u: f64) -> f64 {
    let il = lengths.len();
    let target = u * lengths[il - 1];
    let (mut low, mut high) = (0i64, il as i64 - 1);
    while low <= high {
        let i = low + (high - low) / 2;
        let c = lengths[i as usize] - target;
        if c < 0.0 {
            low = i + 1;
        } else if c > 0.0 {
            high = i - 1;
        } else {
            high = i;
            break;
        }
    }
    let i = high.max(0) as usize;
    if lengths[i] == target {
        return i as f64 / (il - 1) as f64;
    }
    let (before, after) = (lengths[i], lengths[i + 1]);
    (i as f64 + (target - before) / (after - before)) / (il - 1) as f64
}

fn arc_lengths(c: &dyn Curve3) -> Vec<f64> {
    let mut out = vec![0.0];
    let mut last = c.point(0.0);
    let mut sum = 0.0;
    for p in 1..=200 {
        let cur = c.point(p as f64 / 200.0);
        sum += cur.distance(last);
        out.push(sum);
        last = cur;
    }
    out
}

/// A body or ear outline: three's `SplineCurve.getPoints(120)` looked up linearly (`makeProfile` in the model).
#[derive(Clone, Debug)]
pub struct Profile {
    samples: Vec<DVec2>,
}

fn catmull_1d(t: f64, p0: f64, p1: f64, p2: f64, p3: f64) -> f64 {
    let (v0, v1) = ((p2 - p0) * 0.5, (p3 - p1) * 0.5);
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * p1 - 2.0 * p2 + v0 + v1) * t3 + (-3.0 * p1 + 3.0 * p2 - 2.0 * v0 - v1) * t2 + v0 * t + p1
}

impl Profile {
    pub fn new(points: &[[f64; 2]]) -> Profile {
        let pts: Vec<DVec2> = points.iter().map(|p| DVec2::new(p[0], p[1])).collect();
        let n = pts.len();
        let samples = (0..=120)
            .map(|d| {
                let p = (n - 1) as f64 * (d as f64 / 120.0);
                let i = p.floor() as usize;
                let w = p - i as f64;
                let p0 = pts[if i == 0 { 0 } else { i - 1 }];
                let p1 = pts[i];
                let p2 = pts[if i > n - 2 { n - 1 } else { i + 1 }];
                let p3 = pts[if i + 3 > n { n - 1 } else { i + 2 }];
                DVec2::new(catmull_1d(w, p0.x, p1.x, p2.x, p3.x), catmull_1d(w, p0.y, p1.y, p2.y, p3.y))
            })
            .collect();
        Profile { samples }
    }

    pub fn at(&self, along: f64) -> f64 {
        let s = &self.samples;
        let mut i = 0;
        while i < s.len() - 2 && s[i + 1].x < along {
            i += 1;
        }
        let (lo, hi) = (s[i], s[i + 1]);
        let f = clamp((along - lo.x) / (hi.x - lo.x).max(0.000001), 0.0, 1.0);
        lo.y + (hi.y - lo.y) * f
    }
}

pub const BODY_HEIGHT: f64 = 2.5;

/// The model's `bodySurface` with its three profiles; neck and shoulder widths come from SHAPE.
pub struct BodyShape {
    radius_x: Profile,
    front_z: Profile,
    back_z: Profile,
    neck: f64,
    shoulder: f64,
}

impl BodyShape {
    pub fn new(neck: f64, shoulder: f64) -> BodyShape {
        BodyShape {
            radius_x: Profile::new(&[[0.0, 0.86], [0.07, 0.9], [0.3, 1.0], [0.62, 1.03], [0.95, 0.93], [1.3, 0.75], [1.6, 0.58], [1.85, 0.47], [2.02, 0.41], [BODY_HEIGHT, 0.37]]),
            front_z: Profile::new(&[[0.0, 0.4], [0.07, 0.43], [0.3, 0.5], [0.6, 0.54], [0.95, 0.52], [1.3, 0.48], [1.6, 0.46], [1.9, 0.42], [2.02, 0.4], [BODY_HEIGHT, 0.36]]),
            back_z: Profile::new(&[[0.0, -1.14], [0.07, -1.19], [0.3, -1.32], [0.6, -1.38], [0.95, -1.24], [1.3, -1.0], [1.6, -0.76], [1.9, -0.56], [2.02, -0.5], [BODY_HEIGHT, -0.44]]),
            neck,
            shoulder,
        }
    }

    /// aroundT 0.25 is the front; heightT runs up to BODY_HEIGHT.
    pub fn surface(&self, around: f64, height: f64) -> DVec3 {
        let y = height * BODY_HEIGHT;
        let angle = around * TAU;
        let base_round = (1.0 - (1.0 - (y / 0.12).min(1.0)).powi(2)).sqrt();
        let flare = 1.0 + smoothstep(1.72, 2.2, y) * 0.34;
        let width = (1.0 + (self.neck - 1.0) * smoothstep(1.15, 1.95, y))
            * (1.0 + (self.shoulder - 1.0) * smoothstep(0.55, 1.4, y) * (1.0 - smoothstep(1.6, 2.25, y)))
            * flare;
        let depth = 1.0 + (width / flare - 1.0) * 0.3;
        let taper = 1.0 - smoothstep(2.17, 2.46, y) * 0.8;
        let (front, back) = (self.front_z.at(y), self.back_z.at(y));
        DVec3::new(
            angle.cos() * self.radius_x.at(y) * width * base_round * taper,
            y,
            (front + back) / 2.0 + (1.0 - taper) * 0.1 + angle.sin() * (front - back) / 2.0 * depth * base_round * taper,
        )
    }
}

/// three's `SphereBufferGeometry`.
pub fn sphere(radius: f64, w_seg: u32, h_seg: u32, phi_start: f64, phi_len: f64, theta_start: f64, theta_len: f64) -> MeshData {
    let theta_end = (theta_start + theta_len).min(PI);
    let mut pts = Vec::new();
    let row = w_seg + 1;
    for iy in 0..=h_seg {
        let v = iy as f64 / h_seg as f64;
        for ix in 0..=w_seg {
            let u = ix as f64 / w_seg as f64;
            let (phi, theta) = (phi_start + u * phi_len, theta_start + v * theta_len);
            pts.push(DVec3::new(-radius * phi.cos() * theta.sin(), radius * theta.cos(), radius * phi.sin() * theta.sin()));
        }
    }
    let mut idx = Vec::new();
    for iy in 0..h_seg {
        for ix in 0..w_seg {
            let (a, b) = (iy * row + ix + 1, iy * row + ix);
            let (c, d) = ((iy + 1) * row + ix, (iy + 1) * row + ix + 1);
            if iy != 0 || theta_start > 0.0 {
                idx.extend([a, b, d]);
            }
            if iy != h_seg - 1 || theta_end < PI {
                idx.extend([b, c, d]);
            }
        }
    }
    MeshData::from(pts, idx)
}

/// three's `BoxBufferGeometry` with one segment per side.
pub fn boxg(w: f64, h: f64, d: f64) -> MeshData {
    let mut pts = Vec::new();
    let mut idx = Vec::new();
    // (u axis, v axis, w axis, udir, vdir, width, height, depth) in three's order: px nx py ny pz nz.
    type Plane = (usize, usize, usize, f64, f64, f64, f64, f64);
    let planes: [Plane; 6] = [
        (2, 1, 0, -1.0, -1.0, d, h, w),
        (2, 1, 0, 1.0, -1.0, d, h, -w),
        (0, 2, 1, 1.0, 1.0, w, d, h),
        (0, 2, 1, 1.0, -1.0, w, d, -h),
        (0, 1, 2, 1.0, -1.0, w, h, d),
        (0, 1, 2, -1.0, -1.0, w, h, -d),
    ];
    for (u, v, wa, udir, vdir, pw, ph, pd) in planes {
        let base = pts.len() as u32;
        for iy in 0..2 {
            for ix in 0..2 {
                let mut p = [0.0; 3];
                p[u] = (ix as f64 * pw - pw / 2.0) * udir;
                p[v] = (iy as f64 * ph - ph / 2.0) * vdir;
                p[wa] = pd / 2.0;
                pts.push(DVec3::from_array(p));
            }
        }
        let (a, b, c, d2) = (base, base + 2, base + 3, base + 1);
        idx.extend([a, b, d2, b, c, d2]);
    }
    MeshData::from(pts, idx)
}

/// three's `CircleBufferGeometry`, full turn, in the xy plane.
pub fn circle(radius: f64, segments: u32) -> MeshData {
    let mut pts = vec![DVec3::ZERO];
    for s in 0..=segments {
        let a = s as f64 / segments as f64 * TAU;
        pts.push(DVec3::new(radius * a.cos(), radius * a.sin(), 0.0));
    }
    let idx = (1..=segments).flat_map(|i| [i, i + 1, 0]).collect();
    MeshData::from(pts, idx)
}

/// three's `RingBufferGeometry` with one ring of segments, full turn, in the xy plane.
pub fn ring(inner: f64, outer: f64, segments: u32) -> MeshData {
    let mut pts = Vec::new();
    for r in [inner, outer] {
        for i in 0..=segments {
            let a = i as f64 / segments as f64 * TAU;
            pts.push(DVec3::new(r * a.cos(), r * a.sin(), 0.0));
        }
    }
    let idx = (0..segments).flat_map(|i| {
        let (a, b, c, d) = (i, i + segments + 1, i + segments + 2, i + 1);
        [a, b, d, b, c, d]
    }).collect();
    MeshData::from(pts, idx)
}

/// three's `LatheBufferGeometry` round the y axis, full turn.
pub fn lathe(points: &[DVec2], segments: u32) -> MeshData {
    let n = points.len() as u32;
    let mut pts = Vec::new();
    for i in 0..=segments {
        let phi = i as f64 * (1.0 / segments as f64) * TAU;
        for p in points {
            pts.push(DVec3::new(p.x * phi.sin(), p.y, p.x * phi.cos()));
        }
    }
    let mut idx = Vec::new();
    for i in 0..segments {
        for j in 0..n - 1 {
            let base = j + i * n;
            idx.extend([base, base + n, base + 1, base + n, base + n + 1, base + 1]);
        }
    }
    MeshData::from(pts, idx)
}

/// three's `ParametricBufferGeometry`: u across `slices`, v across `stacks`.
pub fn parametric(f: impl Fn(f64, f64) -> DVec3, slices: u32, stacks: u32) -> MeshData {
    let mut pts = Vec::new();
    for i in 0..=stacks {
        for j in 0..=slices {
            pts.push(f(j as f64 / slices as f64, i as f64 / stacks as f64));
        }
    }
    let row = slices + 1;
    let mut idx = Vec::new();
    for i in 0..stacks {
        for j in 0..slices {
            let (a, b, c, d) = (i * row + j, i * row + j + 1, (i + 1) * row + j + 1, (i + 1) * row + j);
            idx.extend([a, b, d, b, c, d]);
        }
    }
    MeshData::from(pts, idx)
}

/// The model's `makeRoundedSlab`: a rounded rectangle (quadratic corners, 6 segments) extruded `height` up y.
/// Caps are fans, not three's earcut order: same outline, same surface, different (equally valid) triangles.
pub fn rounded_slab(width: f64, length: f64, radius: f64, height: f64) -> MeshData {
    let (hw, hl) = (width / 2.0, length / 2.0);
    let mut outline = vec![DVec2::new(-hw + radius, -hl)];
    let line = |o: &mut Vec<DVec2>, to: DVec2| o.push(to);
    let quad = |o: &mut Vec<DVec2>, c: DVec2, to: DVec2| {
        let from = *o.last().unwrap();
        for s in 1..=6 {
            let t = s as f64 / 6.0;
            let k = 1.0 - t;
            o.push(from * (k * k) + c * (2.0 * k * t) + to * (t * t));
        }
    };
    line(&mut outline, DVec2::new(hw - radius, -hl));
    quad(&mut outline, DVec2::new(hw, -hl), DVec2::new(hw, -hl + radius));
    line(&mut outline, DVec2::new(hw, hl - radius));
    quad(&mut outline, DVec2::new(hw, hl), DVec2::new(hw - radius, hl));
    line(&mut outline, DVec2::new(-hw + radius, hl));
    quad(&mut outline, DVec2::new(-hw, hl), DVec2::new(-hw, hl - radius));
    line(&mut outline, DVec2::new(-hw, -hl + radius));
    quad(&mut outline, DVec2::new(-hw, -hl), DVec2::new(-hw + radius, -hl));
    outline.pop(); // the last point closes onto the first
    // Extruded along +z, then the model's rotateX(-PI/2): (x, y, z) -> (x, z, -y).
    let at = |p: DVec2, z: f64| DVec3::new(p.x, z, -p.y);
    let n = outline.len() as u32;
    let mut pts = Vec::new();
    let mut idx = Vec::new();
    for (z, top) in [(0.0, false), (height, true)] {
        let base = pts.len() as u32;
        pts.extend(outline.iter().map(|p| at(*p, z)));
        for i in 1..n - 1 {
            idx.extend(if top { [base, base + i, base + i + 1] } else { [base, base + i + 1, base + i] });
        }
    }
    for i in 0..n {
        let (a, b) = (outline[i as usize], outline[((i + 1) % n) as usize]);
        let base = pts.len() as u32;
        pts.extend([at(a, 0.0), at(b, 0.0), at(b, height), at(a, height)]);
        idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    MeshData::from(pts, idx)
}

/// three's `TubeBufferGeometry` (open): arc-length spaced rings on Frenet frames.
pub fn tube_static(curve: &dyn Curve3, segments: u32, radius: f64, radial: u32) -> MeshData {
    let lengths = arc_lengths(curve);
    let tangents: Vec<DVec3> = (0..=segments)
        .map(|i| curve.tangent(u_to_t(&lengths, i as f64 / segments as f64)).normalize())
        .collect();
    let t0 = tangents[0];
    let (tx, ty, tz) = (t0.x.abs(), t0.y.abs(), t0.z.abs());
    let mut min = f64::MAX;
    let mut normal = DVec3::ZERO;
    if tx <= min {
        min = tx;
        normal = DVec3::X;
    }
    if ty <= min {
        min = ty;
        normal = DVec3::Y;
    }
    if tz <= min {
        normal = DVec3::Z;
    }
    let vec = t0.cross(normal).normalize();
    let mut normals = vec![t0.cross(vec)];
    let mut binormals = vec![t0.cross(normals[0])];
    for i in 1..=segments as usize {
        let mut n = normals[i - 1];
        let axis = tangents[i - 1].cross(tangents[i]);
        if axis.length() > f64::EPSILON {
            let theta = clamp(tangents[i - 1].dot(tangents[i]), -1.0, 1.0).acos();
            n = DMat4::from_axis_angle(axis.normalize(), theta).transform_point3(n);
        }
        normals.push(n);
        binormals.push(tangents[i].cross(n));
    }
    let mut pts = Vec::new();
    for i in 0..=segments {
        let p = curve.point(u_to_t(&lengths, i as f64 / segments as f64));
        let (n, b) = (normals[i as usize], binormals[i as usize]);
        for j in 0..=radial {
            let v = j as f64 / radial as f64 * TAU;
            let dir = (n * -v.cos() + b * v.sin()).normalize();
            pts.push(p + dir * radius);
        }
    }
    let mut idx = Vec::new();
    for j in 1..=segments {
        for i in 1..=radial {
            let a = (radial + 1) * (j - 1) + (i - 1);
            let b = (radial + 1) * j + (i - 1);
            let c = (radial + 1) * j + i;
            let d = (radial + 1) * (j - 1) + i;
            idx.extend([a, b, d, b, c, d]);
        }
    }
    MeshData::from(pts, idx)
}

pub const TUBE_STEPS: usize = 48;
pub const TUBE_SIDES: usize = 14;
pub const TUBE_CAP_STEPS: usize = 5;
pub const TUBE_ROWS: usize = TUBE_STEPS + 1 + TUBE_CAP_STEPS;

/// The model's `makeTubeMesh`: rows of TUBE_SIDES vertices (zeros until `update_tube`) and their triangles.
pub fn tube_mesh() -> MeshData {
    let mut idx = Vec::new();
    for row in 0..TUBE_ROWS - 1 {
        for col in 0..TUBE_SIDES {
            let v = (row * TUBE_SIDES + col) as u32;
            let nc = (row * TUBE_SIDES + (col + 1) % TUBE_SIDES) as u32;
            let s = TUBE_SIDES as u32;
            idx.extend([v, nc, v + s, nc, nc + s, v + s]);
        }
    }
    MeshData { positions: vec![[0.0; 3]; TUBE_ROWS * TUBE_SIDES], indices: idx.into(), colors: Vec::new(), uvs: Vec::new() }
}

/// The model's `updateTube`: rings along the curve, then a rounded cap past the end.
pub fn update_tube(out: &mut [[f32; 3]], curve: &dyn Curve3, radius_at: &dyn Fn(f64) -> f64, up: DVec3) {
    let mut w = 0;
    let mut end_radius = 0.0;
    // The column angles' cosines and sines, once per tube instead of once per row (the same values).
    let around: [(f64, f64); TUBE_SIDES] = std::array::from_fn(|col| {
        let a = col as f64 / TUBE_SIDES as f64 * TAU;
        (a.cos(), a.sin())
    });
    for row in 0..TUBE_ROWS {
        let (mut p, tan, radius);
        if row <= TUBE_STEPS {
            let t = row as f64 / TUBE_STEPS as f64;
            p = curve.point(t);
            tan = curve.tangent(t);
            radius = radius_at(t);
            if row == TUBE_STEPS {
                end_radius = radius;
            }
        } else {
            let cap = (row - TUBE_STEPS) as f64 / TUBE_CAP_STEPS as f64 * FRAC_PI_2;
            p = curve.point(1.0);
            tan = curve.tangent(1.0);
            p += tan * (end_radius * cap.sin());
            radius = end_radius * cap.cos();
        }
        let n = (up - tan * up.dot(tan)).normalize();
        let b = tan.cross(n);
        for &(cos, sin) in &around {
            out[w] = f32x3(p + n * (cos * radius) + b * (sin * radius));
            w += 1;
        }
    }
}
