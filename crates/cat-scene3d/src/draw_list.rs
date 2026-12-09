//! What the renderer draws: one list per frame, plain data (serde for CATTYPING_DUMP and render_fixture).
use crate::pick::Side;
use glam::Mat4;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct DrawItem {
    pub mesh: usize,
    pub world: Mat4,
    pub color: [f32; 3],
    pub side: Side,
    /// polygonOffset layer: depth bias factor and units -4 per layer.
    pub layer: u8,
    pub order: i32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct CapInstance {
    pub offset: [f32; 3],
    pub color: [f32; 3],
}

/// All caps of one key width: one instanced draw (K52).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CapGroup {
    pub mesh: usize,
    pub world: Mat4,
    pub instances: Vec<CapInstance>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DrawList {
    pub view_proj: Mat4,
    pub rim: [f32; 3],
    /// Outline radius in CSS pixels (outlineScale); the renderer multiplies it by the pixel ratio.
    pub outline_px: f32,
    pub items: Vec<DrawItem>,
    pub caps: Vec<CapGroup>,
}

/// One frame as data: every mesh, the draw list and the target size (CATTYPING_DUMP=scene, render_fixture).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SceneDump {
    pub width_px: u32,
    pub height_px: u32,
    pub pixel_ratio: f32,
    pub meshes: Vec<crate::MeshData>,
    pub list: DrawList,
}
