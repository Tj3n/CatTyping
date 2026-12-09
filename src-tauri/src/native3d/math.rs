//! Maths the model needs, in f64 like the JavaScript it is ported from.
use glam::{DMat4, DVec3};

pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    v.max(lo).min(hi)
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
