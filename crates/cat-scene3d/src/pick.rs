//! Ray casting for keyAt: three's Raycaster against triangles, honouring each material's side.
use crate::geom::MeshData;
use glam::{DMat4, DVec3, DVec4};
use std::sync::Arc;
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

/// One shown part as picking sees it.
#[derive(Clone, Debug)]
pub(crate) struct PickPart {
    pub mesh: usize,
    pub world: DMat4,
    pub side: Side,
    /// The keyboard base: a hit on it falls back to the key whose footprint holds the point.
    pub board: bool,
}

/// One key cap placed in the world.
#[derive(Clone, Debug)]
pub(crate) struct PickKey {
    pub code: &'static str,
    pub mesh: usize,
    pub world: DMat4,
    pub x: f64,
    pub z: f64,
    pub w: f64,
}

/// What keyAt needs from one frame, detached from the model so another thread can ask while the model moves on:
/// meshes shared with the model (`Arc`), their bounding spheres, the shown parts and the key caps.
#[derive(Clone, Debug)]
pub struct PickScene {
    pub(crate) view_proj: DMat4,
    pub(crate) eye: DVec3,
    pub(crate) meshes: Vec<Arc<MeshData>>,
    /// None for a mesh that moved this frame: key_at measures it when it needs it.
    pub(crate) spheres: Vec<Option<(DVec3, f64)>>,
    pub(crate) parts: Vec<PickPart>,
    pub(crate) keys: Vec<PickKey>,
    /// The key pitch (UNIT): a board hit counts for a key within half of it front to back.
    pub(crate) unit: f64,
}

impl PickScene {
    /// keyAt: the code of the key under a model NDC point (y down), when nothing shown is in front of it.
    pub fn key_at(&self, x: f64, y: f64) -> Option<&'static str> {
        self.pick(x, y, true)
    }

    /// key_at; `early_out` skips meshes whose bounding sphere the ray misses or reaches beyond the nearest hit.
    pub(crate) fn pick(&self, x: f64, y: f64, early_out: bool) -> Option<&'static str> {
        if !x.is_finite() || !y.is_finite() || x.abs() > 1.0 || y.abs() > 1.0 {
            return None;
        }
        let ray = ray_from_ndc(self.view_proj, self.eye, x, -y);
        enum Hit {
            Key(usize),
            Board(DVec3),
            Other,
        }
        let mut best: Option<(f64, Hit)> = None;
        let consider = |best: &mut Option<(f64, Hit)>, d: f64, h: Hit| {
            if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                *best = Some((d, h));
            }
        };
        let skip = |best: &Option<(f64, Hit)>, mesh: usize, world: &DMat4| {
            early_out && {
                let sphere = self.spheres[mesh].unwrap_or_else(|| bounds(&self.meshes[mesh]));
                !may_hit(&ray, world, sphere, best.as_ref().map_or(f64::INFINITY, |b| b.0))
            }
        };
        for p in &self.parts {
            if skip(&best, p.mesh, &p.world) {
                continue;
            }
            if let Some((d, point)) = hit_mesh(&ray, &self.meshes[p.mesh], &p.world, p.side) {
                consider(&mut best, d, if p.board { Hit::Board(point) } else { Hit::Other });
            }
        }
        for (i, k) in self.keys.iter().enumerate() {
            if skip(&best, k.mesh, &k.world) {
                continue;
            }
            if let Some((d, _)) = hit_mesh(&ray, &self.meshes[k.mesh], &k.world, Side::Front) {
                consider(&mut best, d, Hit::Key(i));
            }
        }
        match best?.1 {
            Hit::Key(i) => Some(self.keys[i].code),
            Hit::Other => None,
            Hit::Board(point) => self.keys.iter()
                .find(|k| (point.x - k.x).abs() <= k.w / 2.0 + 0.02 && (point.z - k.z).abs() <= self.unit / 2.0)
                .map(|k| k.code),
        }
    }
}
