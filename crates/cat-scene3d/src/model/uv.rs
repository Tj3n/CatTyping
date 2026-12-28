//! three r124's uv attributes for the meshes the JS model textures, and the two geometries only textured meshes use
//! (PlaneGeometry, the Sprite quad). uvs are three's: v runs up; three flips the canvas on upload (flipY).
use super::*;

/// SphereBufferGeometry's uvs: (u, 1 - v), the poles' row shifted half a segment (theta from 0 to PI).
pub(super) fn sphere_uvs(w_seg: u32, h_seg: u32) -> Vec<[f32; 2]> {
    let mut out = Vec::new();
    for iy in 0..=h_seg {
        let v = iy as f64 / h_seg as f64;
        let offset = if iy == 0 { 0.5 / w_seg as f64 } else if iy == h_seg { -0.5 / w_seg as f64 } else { 0.0 };
        for ix in 0..=w_seg {
            out.push([(ix as f64 / w_seg as f64 + offset) as f32, (1.0 - v) as f32]);
        }
    }
    out
}

/// Where `sphere_uvs` puts the direction `p` from the sphere's middle (its front half, away from the seam).
pub(super) fn head_uv(p: DVec3) -> [f32; 2] {
    let p = p.normalize();
    [(p.z.atan2(-p.x) / TAU) as f32, (1.0 - p.y.acos() / PI) as f32]
}

/// ParametricBufferGeometry's uvs: (u, v) as the function got them.
pub(super) fn parametric_uvs(slices: u32, stacks: u32) -> Vec<[f32; 2]> {
    (0..=stacks).flat_map(|i| (0..=slices).map(move |j| [(j as f64 / slices as f64) as f32, (i as f64 / stacks as f64) as f32])).collect()
}

/// A tube's static uvs, seen from the front: u runs left to right across it, the back mirroring the front so there is
/// no seam; v is the curve's t, base 0 to tip 1, and the tip cap's rows stay at 1.
pub(super) fn tube_uvs() -> Vec<[f32; 2]> {
    let u = |col: usize| (0.5 + 0.5 * (col as f64 / TUBE_SIDES as f64 * PI * 2.0).cos()) as f32;
    (0..TUBE_ROWS).flat_map(|row| (0..TUBE_SIDES).map(move |col| [u(col), (row as f64 / TUBE_STEPS as f64).min(1.0) as f32])).collect()
}

/// The dizzy spiral's disc uvs (mirrored on the left eye, `s` -1), turned by the spiral texture's rotation about its
/// centre as three's uvTransform (setUvTransform with center 0.5) turns them.
pub(super) fn spiral_uvs(s: f64, rotation: f64) -> Vec<[f32; 2]> {
    let (c, sn) = (rotation.cos(), rotation.sin());
    let turn = |u: f64, v: f64| [(c * u + sn * v - (c * 0.5 + sn * 0.5) + 0.5) as f32, (-sn * u + c * v - (-sn * 0.5 + c * 0.5) + 0.5) as f32];
    let mut out = vec![turn(0.5, 0.5); 1 + DISC_RINGS * DISC_SEGMENTS];
    for ring in 1..=DISC_RINGS {
        for seg in 0..DISC_SEGMENTS {
            let a = seg as f64 / DISC_SEGMENTS as f64 * PI * 2.0;
            let r = ring as f64 / DISC_RINGS as f64 / 2.0;
            out[1 + (ring - 1) * DISC_SEGMENTS + seg] = turn(0.5 + s * a.cos() * r, 0.5 + a.sin() * r);
        }
    }
    out
}

/// PlaneBufferGeometry(width, height), one segment each way, moved up by `lift` (geometry.translate).
pub(super) fn plane(width: f64, height: f64, lift: f64) -> MeshData {
    let (w, h) = (width / 2.0, height / 2.0);
    let pts = vec![DVec3::new(-w, h + lift, 0.0), DVec3::new(w, h + lift, 0.0), DVec3::new(-w, -h + lift, 0.0), DVec3::new(w, -h + lift, 0.0)];
    let mut m = MeshData::from(pts, vec![0, 2, 1, 2, 3, 1]);
    m.uvs = vec![[0.0, 1.0], [1.0, 1.0], [0.0, 0.0], [1.0, 0.0]];
    m
}

/// The Sprite's shared quad: centred, 1 x 1, facing +z.
pub(super) fn sprite_quad() -> MeshData {
    let pts = vec![DVec3::new(-0.5, -0.5, 0.0), DVec3::new(0.5, -0.5, 0.0), DVec3::new(0.5, 0.5, 0.0), DVec3::new(-0.5, 0.5, 0.0)];
    let mut m = MeshData::from(pts, vec![0, 1, 2, 0, 2, 3]);
    m.uvs = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    m
}
