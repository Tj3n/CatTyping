//! Ray casting for keyAt: three's Raycaster against triangles, honouring each material's side.
use crate::geom::MeshData;
use glam::{DMat4, DVec3, DVec4};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Side {
    Front,
    Back,
    Double,
}

#[derive(Clone, Copy, Debug)]
pub struct Ray {
    pub origin: DVec3,
    pub dir: DVec3,
}

/// The ray through a point in three's NDC (y up), for a camera at `eye` with this view-projection.
pub fn ray_from_ndc(view_proj: DMat4, eye: DVec3, x: f64, y: f64) -> Ray {
    let p = view_proj.inverse() * DVec4::new(x, y, 0.5, 1.0);
    let p = p.truncate() / p.w;
    Ray { origin: eye, dir: (p - eye).normalize() }
}

/// three's `Ray.intersectTriangle`: distance along the ray, or None. `cull` drops triangles facing away.
fn triangle(ray: &Ray, a: DVec3, b: DVec3, c: DVec3, cull: bool) -> Option<f64> {
    let (e1, e2) = (b - a, c - a);
    let n = e1.cross(e2);
    let mut ddn = ray.dir.dot(n);
    let sign;
    if ddn > 0.0 {
        if cull {
            return None;
        }
        sign = 1.0;
    } else if ddn < 0.0 {
        sign = -1.0;
        ddn = -ddn;
    } else {
        return None;
    }
    let diff = ray.origin - a;
    let dq_e2 = sign * ray.dir.dot(diff.cross(e2));
    if dq_e2 < 0.0 {
        return None;
    }
    let de1_q = sign * ray.dir.dot(e1.cross(diff));
    if de1_q < 0.0 || dq_e2 + de1_q > ddn {
        return None;
    }
    let qdn = -sign * diff.dot(n);
    if qdn < 0.0 {
        return None;
    }
    Some(qdn / ddn)
}

/// A mesh's bounding sphere in its own space: (centre, radius).
pub fn bounds(mesh: &MeshData) -> (DVec3, f64) {
    let p = |q: &[f32; 3]| DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64);
    let (lo, hi) = mesh.positions.iter().fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(lo, hi), q| (lo.min(p(q)), hi.max(p(q))));
    let centre = (lo + hi) * 0.5;
    (centre, mesh.positions.iter().map(|q| p(q).distance(centre)).fold(0.0, f64::max))
}

/// False only when the ray cannot reach the sphere of a mesh placed by `world` at a distance up to `limit`.
/// The test runs in the mesh's own space, so shear and non-uniform scale are exact; t is the world distance.
pub fn may_hit(ray: &Ray, world: &DMat4, (centre, radius): (DVec3, f64), limit: f64) -> bool {
    let inv = world.inverse();
    if !inv.is_finite() {
        return true;
    }
    let (o, d) = (inv.transform_point3(ray.origin) - centre, inv.transform_vector3(ray.dir));
    let r = radius * (1.0 + 1e-6) + 1e-9;
    let (a, b, c) = (d.dot(d), o.dot(d), o.dot(o) - r * r);
    let disc = b * b - a * c;
    if disc < 0.0 {
        return false;
    }
    let root = disc.sqrt();
    (-b + root) / a >= 0.0 && (-b - root) / a <= limit
}

/// Nearest hit of the ray on a mesh placed by `world`: (distance, world point).
pub fn hit_mesh(ray: &Ray, mesh: &MeshData, world: &DMat4, side: Side) -> Option<(f64, DVec3)> {
    // Each vertex once, not once per triangle corner.
    let pts: Vec<DVec3> = mesh.positions.iter().map(|p| world.transform_point3(DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64))).collect();
    let mut best: Option<f64> = None;
    for t in mesh.indices.as_chunks::<3>().0 {
        let (a, b, c) = (pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]);
        let d = match side {
            Side::Front => triangle(ray, a, b, c, true),
            Side::Back => triangle(ray, c, b, a, true),
            Side::Double => triangle(ray, a, b, c, false),
        };
        if let Some(d) = d {
            if best.is_none_or(|b| d < b) {
                best = Some(d);
            }
        }
    }
    best.map(|d| (d, ray.origin + ray.dir * d))
}
