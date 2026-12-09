//! Ray casting for keyAt: three's Raycaster against triangles, honouring each material's side.
use super::geom::MeshData;
use glam::{DMat4, DVec3, DVec4};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

/// Nearest hit of the ray on a mesh placed by `world`: (distance, world point).
pub fn hit_mesh(ray: &Ray, mesh: &MeshData, world: &DMat4, side: Side) -> Option<(f64, DVec3)> {
    let pt = |i: u32| {
        let p = mesh.positions[i as usize];
        world.transform_point3(DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64))
    };
    let mut best: Option<f64> = None;
    for t in mesh.indices.as_chunks::<3>().0 {
        let (a, b, c) = (pt(t[0]), pt(t[1]), pt(t[2]));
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
