//! Ray casting for keyAt and the hit probes (overHead, overPet, overBody, overCollar): three r124's Raycaster
//! against triangles, honouring each material's side.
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
    nearest_triangle(ray, mesh, world, side).map(|(d, _)| (d, ray.origin + ray.dir * d))
}

/// Nearest hit and three's uv there (barycentric over the triangle's vertex uvs, v up): (distance, uv).
pub fn hit_mesh_uv(ray: &Ray, mesh: &MeshData, world: &DMat4, side: Side) -> Option<(f64, [f64; 2])> {
    let (d, t) = nearest_triangle(ray, mesh, world, side)?;
    let tri = &mesh.indices[t * 3..t * 3 + 3];
    let p = |i: u32| world.transform_point3(DVec3::from_array(mesh.positions[i as usize].map(f64::from)));
    let (a, b, c) = (p(tri[0]), p(tri[1]), p(tri[2]));
    // three's Triangle.getBarycoord.
    let (v0, v1, v2) = (c - a, b - a, ray.origin + ray.dir * d - a);
    let (d00, d01, d02, d11, d12) = (v0.dot(v0), v0.dot(v1), v0.dot(v2), v1.dot(v1), v1.dot(v2));
    let denom = d00 * d11 - d01 * d01;
    if denom == 0.0 || mesh.uvs.is_empty() {
        return None;
    }
    let (u, v) = ((d11 * d02 - d01 * d12) / denom, (d00 * d12 - d01 * d02) / denom);
    let w = [1.0 - u - v, v, u];
    let uv = |k: usize| mesh.uvs[tri[k] as usize].map(f64::from);
    Some((d, [0, 1].map(|j| (0..3).map(|k| uv(k)[j] * w[k]).sum())))
}

/// The nearest triangle the ray hits: (distance, triangle index).
fn nearest_triangle(ray: &Ray, mesh: &MeshData, world: &DMat4, side: Side) -> Option<(f64, usize)> {
    // Each vertex once, not once per triangle corner.
    let pts: Vec<DVec3> = mesh.positions.iter().map(|p| world.transform_point3(DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64))).collect();
    let mut best: Option<(f64, usize)> = None;
    for (i, t) in mesh.indices.as_chunks::<3>().0.iter().enumerate() {
        let (a, b, c) = (pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]);
        let d = match side {
            Side::Front => triangle(ray, a, b, c, true),
            Side::Back => triangle(ray, c, b, a, true),
            Side::Double => triangle(ray, a, b, c, false),
        };
        if let Some(d) = d {
            if best.is_none_or(|b| d < b.0) {
                best = Some((d, i));
            }
        }
    }
    best
}

/// One part as picking sees it.
#[derive(Clone, Debug)]
pub(crate) struct PickPart {
    pub mesh: usize,
    pub world: DMat4,
    pub side: Side,
    /// The keyboard base: a hit on it falls back to the key whose footprint holds the point.
    pub board: bool,
    /// Under bodyGroup (overBody).
    pub body: bool,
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

/// A canvas's alpha channel, row-major, top row first (the app rasterises the collar's canvas into one).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlphaMask {
    pub width: u32,
    pub height: u32,
    pub alpha: Vec<u8>,
}

/// What keyAt and the hit probes need from one frame, detached from the model so another thread can ask while the
/// model moves on: meshes shared with the model (`Arc`), their bounding spheres, the shown parts and the key caps.
#[derive(Clone, Debug)]
pub struct PickScene {
    pub(crate) view_proj: DMat4,
    pub(crate) eye: DVec3,
    pub(crate) meshes: Vec<Arc<MeshData>>,
    /// None for a mesh that moved this frame: key_at measures it when it needs it.
    pub(crate) spheres: Vec<Option<(DVec3, f64)>>,
    /// The shown parts three's raycast sees.
    pub(crate) parts: Vec<PickPart>,
    pub(crate) keys: Vec<PickKey>,
    /// The key pitch (UNIT): a board hit counts for a key within half of it front to back.
    pub(crate) unit: f64,
    /// Every part under headGroup, shown or not (overHead does not check visibility).
    pub(crate) head: Vec<PickPart>,
    /// The collar plane while a collar painter is set, and the painted canvas's alpha.
    pub(crate) collar: Option<PickPart>,
    pub(crate) collar_mask: Option<Arc<AlphaMask>>,
}

/// The nearest shown thing under a point.
enum Hit {
    Key(usize),
    Part(usize, DVec3),
}

/// NDC inside -lim..lim on both axes.
fn inside(x: f64, y: f64, lim: f64) -> bool {
    x.is_finite() && y.is_finite() && x.abs() <= lim && y.abs() <= lim
}

impl PickScene {
    /// keyAt: the code of the key under a model NDC point (y down), when nothing shown is in front of it.
    pub fn key_at(&self, x: f64, y: f64) -> Option<&'static str> {
        self.pick(x, y, true)
    }

    /// key_at; `early_out` skips meshes whose bounding sphere the ray misses or reaches beyond the nearest hit.
    pub(crate) fn pick(&self, x: f64, y: f64, early_out: bool) -> Option<&'static str> {
        if !inside(x, y, 1.0) {
            return None;
        }
        match self.nearest(&self.ray(x, y), early_out)?.1 {
            Hit::Key(i) => Some(self.keys[i].code),
            Hit::Part(i, point) if self.parts[i].board => self.keys.iter()
                .find(|k| (point.x - k.x).abs() <= k.w / 2.0 + 0.02 && (point.z - k.z).abs() <= self.unit / 2.0)
                .map(|k| k.code),
            Hit::Part(..) => None,
        }
    }

    /// overHead: any part under headGroup is under the point, shown or not.
    pub fn over_head(&self, x: f64, y: f64) -> bool {
        inside(x, y, 1.0) && {
            let ray = self.ray(x, y);
            self.head.iter().any(|p| self.hits(&ray, p.mesh, &p.world, p.side))
        }
    }

    /// overPet: anything shown under the point or 0.035 to either side of it.
    pub fn over_pet(&self, x: f64, y: f64) -> bool {
        inside(x, y, 1.05) && [(0.0, 0.0), (0.035, 0.0), (-0.035, 0.0), (0.0, 0.035), (0.0, -0.035)].iter().any(|(dx, dy)| {
            let ray = self.ray(x + dx, y + dy);
            self.parts.iter().any(|p| self.hits(&ray, p.mesh, &p.world, p.side))
                || self.keys.iter().any(|k| self.hits(&ray, k.mesh, &k.world, Side::Front))
        })
    }

    /// overBody: the nearest shown thing under the point is under bodyGroup (not the head, legs, tail, keys, mouse).
    pub fn over_body(&self, x: f64, y: f64) -> bool {
        inside(x, y, 1.0) && matches!(self.nearest(&self.ray(x, y), true), Some((_, Hit::Part(i, _))) if self.parts[i].body)
    }

    /// overCollar: a painted pixel of the collar (alpha over 24) is under the point, with nothing shown in front.
    pub fn over_collar(&self, x: f64, y: f64) -> bool {
        let (Some(c), Some(mask)) = (&self.collar, &self.collar_mask) else { return false };
        if !inside(x, y, 1.0) || mask.width == 0 || mask.height == 0 {
            return false;
        }
        let ray = self.ray(x, y);
        let Some((d, uv)) = hit_mesh_uv(&ray, &self.meshes[c.mesh], &c.world, c.side) else { return false };
        if self.nearest(&ray, true).is_some_and(|(n, _)| n < d) {
            return false;
        }
        // three's uv has v up; the canvas's rows run down.
        let (w, h) = (mask.width as f64, mask.height as f64);
        let (px, py) = ((uv[0] * w).floor().min(w - 1.0), ((1.0 - uv[1]) * h).floor().min(h - 1.0));
        // getImageData outside the canvas reads transparent.
        px >= 0.0 && py >= 0.0 && mask.alpha.get(py as usize * mask.width as usize + px as usize).is_some_and(|a| *a > 24)
    }

    /// The ray through a model NDC point (y down).
    fn ray(&self, x: f64, y: f64) -> Ray {
        ray_from_ndc(self.view_proj, self.eye, x, -y)
    }

    /// The ray hits the mesh (checked against its bounding sphere first).
    fn hits(&self, ray: &Ray, mesh: usize, world: &DMat4, side: Side) -> bool {
        let sphere = self.spheres[mesh].unwrap_or_else(|| bounds(&self.meshes[mesh]));
        may_hit(ray, world, sphere, f64::INFINITY) && hit_mesh(ray, &self.meshes[mesh], world, side).is_some()
    }

    /// three's nearestShownHit over the shown parts and key caps; `early_out` skips meshes whose bounding sphere the
    /// ray misses or reaches beyond the nearest hit.
    fn nearest(&self, ray: &Ray, early_out: bool) -> Option<(f64, Hit)> {
        let mut best: Option<(f64, Hit)> = None;
        let skip = |best: &Option<(f64, Hit)>, mesh: usize, world: &DMat4| {
            early_out && {
                let sphere = self.spheres[mesh].unwrap_or_else(|| bounds(&self.meshes[mesh]));
                !may_hit(ray, world, sphere, best.as_ref().map_or(f64::INFINITY, |b| b.0))
            }
        };
        for (i, p) in self.parts.iter().enumerate() {
            if skip(&best, p.mesh, &p.world) {
                continue;
            }
            if let Some((d, point)) = hit_mesh(ray, &self.meshes[p.mesh], &p.world, p.side) {
                if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                    best = Some((d, Hit::Part(i, point)));
                }
            }
        }
        for (i, k) in self.keys.iter().enumerate() {
            if skip(&best, k.mesh, &k.world) {
                continue;
            }
            if let Some((d, _)) = hit_mesh(ray, &self.meshes[k.mesh], &k.world, Side::Front) {
                if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                    best = Some((d, Hit::Key(i)));
                }
            }
        }
        best
    }
}

impl cat_core::behaviour::ModelProbe for PickScene {
    fn over_head(&self, x: f64, y: f64) -> bool {
        PickScene::over_head(self, x, y)
    }

    fn over_pet(&self, x: f64, y: f64) -> bool {
        PickScene::over_pet(self, x, y)
    }

    fn over_body(&self, x: f64, y: f64) -> bool {
        PickScene::over_body(self, x, y)
    }

    fn over_collar(&self, x: f64, y: f64) -> bool {
        PickScene::over_collar(self, x, y)
    }
}
