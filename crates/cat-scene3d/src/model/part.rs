//! One mesh object of the JS model as the port holds it: its node, mesh and the JS material's draw state.
use super::looks::Mat;
use crate::draw_list::Blend;
use crate::pick::Side;
use glam::DVec3;

/// A mesh drawn with one material. `color` is the JS material's colour (white under a texture, as three has it).
#[derive(Clone, Copy, Debug)]
pub(super) struct Part {
    pub(super) node: usize,
    pub(super) mesh: usize,
    pub(super) color: DVec3,
    pub(super) side: Side,
    /// polygonOffset layer.
    pub(super) layer: u8,
    /// renderOrder.
    pub(super) order: i32,
    /// The JS material this part's colour stands for, when a coat recolours it.
    pub(super) mat: Mat,
    /// The material's map: an index into the model's textures.
    pub(super) texture: Option<u16>,
    /// material.vertexColors: the mesh's colour attribute multiplies the colour.
    pub(super) vcol: bool,
    pub(super) opacity: f64,
    /// material.transparent and blending.
    pub(super) blend: Blend,
    pub(super) depth_test: bool,
    pub(super) depth_write: bool,
    /// Raycasts (keyAt and the pick scene) see it: false for the collar plane (its raycast is a no-op; only
    /// overCollar casts at it) and the cap letters.
    pub(super) raycast: bool,
}

impl Part {
    pub(super) fn new(node: usize, mesh: usize, color: DVec3, side: Side) -> Part {
        Part {
            node,
            mesh,
            color,
            side,
            layer: 0,
            order: 0,
            mat: Mat::Own,
            texture: None,
            vcol: false,
            opacity: 1.0,
            blend: Blend::Opaque,
            depth_test: true,
            depth_write: true,
            raycast: true,
        }
    }

    /// A transparent textured material that leaves the depth buffer alone (labels, collar, spiral).
    pub(super) fn decal(mut self, texture: u16) -> Part {
        self.texture = Some(texture);
        self.blend = Blend::Normal;
        self.depth_write = false;
        self
    }
}
