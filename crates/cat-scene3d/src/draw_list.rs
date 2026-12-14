//! What the renderer draws: one list per frame, plain data (serde for CATTYPING_DUMP and render_fixture).
use crate::pick::Side;
use glam::Mat4;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// How a draw blends (three's material.transparent and blending).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Blend {
    /// transparent: false.
    #[default]
    Opaque,
    /// NormalBlending: SrcAlpha, OneMinusSrcAlpha (straight alpha textures).
    Normal,
    /// CustomBlending One, OneMinusSrcAlpha (the glass paw: a premultiplied texture).
    Premultiplied,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct DrawItem {
    pub mesh: usize,
    pub world: Mat4,
    /// The material colour; with a texture or vertex colours it multiplies them, as in three.
    pub color: [f32; 3],
    pub side: Side,
    /// polygonOffset layer: depth bias factor and units -4 per layer.
    pub layer: u8,
    pub order: i32,
    /// An index into `Cat3d::textures()` (the material's map), sampled with the mesh's uvs.
    #[serde(default)]
    pub texture: Option<u16>,
    /// The mesh's colour attribute multiplies the colour (material.vertexColors).
    #[serde(default)]
    pub vertex_colors: bool,
    #[serde(default = "one")]
    pub opacity: f32,
    #[serde(default)]
    pub blend: Blend,
    #[serde(default = "yes")]
    pub depth_test: bool,
    #[serde(default = "yes")]
    pub depth_write: bool,
}

fn one() -> f32 {
    1.0
}

fn yes() -> bool {
    true
}

/// A texture the JS painted on a canvas, as the canvas calls that painted it (crates/cat-canvas); the renderer
/// rasterises it (crates/cat-raster) when `version` changes.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CanvasTexture {
    pub width: u32,
    pub height: u32,
    pub ops: Vec<cat_canvas::Op>,
    pub version: u64,
    /// Uploaded premultiplied (three's texture.premultiplyAlpha); else straight alpha.
    pub premultiplied: bool,
    /// RGBA pixels, width x height, drawn instead of `ops`: a picture (a modelled hat's texture), not a painting.
    #[serde(skip)]
    pub image: Option<Arc<[u8]>>,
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

/// One frame as data: every mesh, texture, the draw list and the target size (CATTYPING_DUMP=scene, render_fixture).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SceneDump {
    pub width_px: u32,
    pub height_px: u32,
    pub pixel_ratio: f32,
    pub meshes: Vec<crate::MeshData>,
    #[serde(default)]
    pub textures: Vec<CanvasTexture>,
    pub list: DrawList,
}
