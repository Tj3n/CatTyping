//! Maths the model needs, in f64 like the JavaScript it is ported from.
use glam::{DMat4, DVec3};

/// JavaScript's `Math.max(lo, Math.min(hi, v))`, also when lo > hi.
pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    lo.max(hi.min(v))
}

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

pub fn smoothstep(e0: f64, e1: f64, v: f64) -> f64 {
    let r = clamp((v - e0) / (e1 - e0), 0.0, 1.0);
    r * r * (3.0 - r * 2.0)
}

/// three's `Matrix4.makeRotationFromEuler` with the default order XYZ: Rx * Ry * Rz.
pub fn euler_xyz(x: f64, y: f64, z: f64) -> DMat4 {
    DMat4::from_rotation_x(x) * DMat4::from_rotation_y(y) * DMat4::from_rotation_z(z)
}

/// An Object3D: position, Euler XYZ rotation and scale, or a whole local matrix (three's matrixAutoUpdate = false).
#[derive(Clone, Debug)]
pub struct Node {
    pub parent: Option<usize>,
    pub pos: DVec3,
    pub rot: DVec3,
    pub scale: DVec3,
    pub matrix: Option<DMat4>,
    pub visible: bool,
}

impl Node {
    pub fn new(parent: Option<usize>) -> Node {
        Node { parent, pos: DVec3::ZERO, rot: DVec3::ZERO, scale: DVec3::ONE, matrix: None, visible: true }
    }

    pub fn local(&self) -> DMat4 {
        self.matrix.unwrap_or_else(|| {
            DMat4::from_translation(self.pos) * euler_xyz(self.rot.x, self.rot.y, self.rot.z) * DMat4::from_scale(self.scale)
        })
    }
}

/// World matrices; a parent always comes before its children.
pub fn world_matrices(nodes: &[Node]) -> Vec<DMat4> {
    let mut out: Vec<DMat4> = Vec::with_capacity(nodes.len());
    for n in nodes {
        let local = n.local();
        out.push(match n.parent {
            Some(p) => out[p] * local,
            None => local,
        });
    }
    out
}

/// World matrices of the shown nodes, in place. A hidden node and everything under it keep their last matrices: no
/// frame reads them (draws, picking and the caps take shown nodes only), and `Cat3d::named_nodes` computes them
/// afresh. Spares the hidden key letters and decals their matrices each frame.
pub fn update_world_matrices(nodes: &[Node], out: &mut Vec<DMat4>, hidden: &mut Vec<bool>) {
    out.resize(nodes.len(), DMat4::IDENTITY);
    hidden.resize(nodes.len(), false);
    for (i, n) in nodes.iter().enumerate() {
        hidden[i] = !n.visible || n.parent.is_some_and(|p| hidden[p]);
        if !hidden[i] {
            let local = n.local();
            out[i] = match n.parent {
                Some(p) => out[p] * local,
                None => local,
            };
        }
    }
}

/// The node and all its parents are visible.
pub fn shown(nodes: &[Node], mut i: usize) -> bool {
    loop {
        if !nodes[i].visible {
            return false;
        }
        match nodes[i].parent {
            Some(p) => i = p,
            None => return true,
        }
    }
}

/// A right-handed view matrix (three's `camera.lookAt`, up +y).
pub fn look_at(eye: DVec3, center: DVec3, up: DVec3) -> DMat4 {
    let f = (center - eye).normalize();
    let s = f.cross(up).normalize();
    let u = s.cross(f);
    DMat4::from_cols(
        glam::DVec4::new(s.x, u.x, -f.x, 0.0),
        glam::DVec4::new(s.y, u.y, -f.y, 0.0),
        glam::DVec4::new(s.z, u.z, -f.z, 0.0),
        glam::DVec4::new(-s.dot(eye), -u.dot(eye), f.dot(eye), 1.0),
    )
}

/// A right-handed perspective projection to wgpu's clip space (depth 0..1); `fov_y` in radians.
pub fn perspective(fov_y: f64, aspect: f64, near: f64, far: f64) -> DMat4 {
    let f = 1.0 / (fov_y / 2.0).tan();
    DMat4::from_cols(
        glam::DVec4::new(f / aspect, 0.0, 0.0, 0.0),
        glam::DVec4::new(0.0, f, 0.0, 0.0),
        glam::DVec4::new(0.0, 0.0, far / (near - far), -1.0),
        glam::DVec4::new(0.0, 0.0, near * far / (near - far), 0.0),
    )
}
