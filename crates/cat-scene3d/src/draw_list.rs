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
    /// Sampled over and over past its edges (the cape's patterns), not held at them. Fixed for a texture's life.
    #[serde(default)]
    pub repeat: bool,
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

/// K102: a key or mouse chip, the label tag over a pressed key or button, drawn flat over the scene as the DOM tag
/// it replaces (`.cat3d-chip`): the renderer paints the tag and places it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChipDraw {
    pub label: String,
    /// Background and text colours (CSS) instead of the light tag's: a mouse chip's.
    pub colors: Option<(String, String)>,
    /// The tag's bottom centre: a point of the model's world, placed by `DrawList::view_proj`.
    pub at: [f32; 3],
    /// How far the tag has risen above `at` while it fades out, in CSS pixels.
    pub lift: f32,
    pub opacity: f32,
}

/// K102: the sleeping cat's Zzz (`.cat3d-zzz`), drawn flat over the scene where no compositor bobs it (macOS's Core
/// Animation does, the app's `view::zzz`): the renderer paints the letter and places the three.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ZzzDraw {
    /// `.cat3d-zzz`'s left and top: a point of the model's world, placed by `DrawList::view_proj`.
    pub at: [f32; 3],
    /// The letters' font size, CSS pixels.
    pub font_px: f32,
    /// Seconds since the cat fell asleep: the letters' clock.
    pub seconds: f64,
    /// Reduced motion: the letters hold still.
    pub still: bool,
    /// The stage's turn while peeking (pet.css `rotate`, radians): the letters turn with it, as inside the stage.
    pub turn: f32,
}

impl ZzzDraw {
    /// pet.css's former cat3d-zzz-float: every 2.6 s each letter rises 0.28em and goes from 0.55 to full opacity and
    /// back, eased in and out; the second and third start 0.45 s and 0.9 s late. Letter `i`'s rise (0..1), None at
    /// rest: before its first rise, or holding still.
    pub fn rise(&self, i: usize) -> Option<f32> {
        let t = self.seconds - 0.45 * i as f64;
        (!self.still && t >= 0.0).then(|| ease_in_out(1.0 - (2.0 * (t / 2.6).fract() - 1.0).abs()) as f32)
    }

    /// Letter `i`'s lift (CSS pixels, up) and opacity.
    pub fn bob(&self, i: usize) -> (f32, f32) {
        self.rise(i).map_or((0.0, 1.0), |r| (0.28 * self.font_px * r, 0.55 + 0.45 * r))
    }
}

/// CSS ease-in-out.
fn ease_in_out(x: f64) -> f64 {
    crate::marks::css_ease(0.42, 0.0, 0.58, 1.0, x)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DrawList {
    pub view_proj: Mat4,
    pub rim: [f32; 3],
    /// Outline radius in CSS pixels (outlineScale); the renderer multiplies it by the pixel ratio.
    pub outline_px: f32,
    pub items: Vec<DrawItem>,
    pub caps: Vec<CapGroup>,
    /// Drawn over everything else; empty while key labels are off.
    #[serde(default)]
    pub chips: Vec<ChipDraw>,
    /// Drawn over everything else, while asleep.
    #[serde(default)]
    pub zzz: Option<ZzzDraw>,
    /// K103: the vein, stars, hearts and peek paws, drawn over the scene under the Zzz and chips.
    #[serde(default)]
    pub marks: Vec<crate::MarkDraw>,
    /// K104: smoke, fire, glow and the beam; the toon ones drawn with the scene, the glow ones over its outline.
    #[serde(default)]
    pub fx: Vec<crate::FxDraw>,
    /// K119: the picture on `FxKind::Screen`, SCREEN_W x SCREEN_H palette numbers from the top left; empty without one.
    #[serde(default)]
    pub screen: Vec<u8>,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-4, "{a} vs {b}");
    }

    #[test]
    fn ease_in_out_is_css_ease_in_out() {
        near(ease_in_out(0.0), 0.0);
        near(ease_in_out(1.0), 1.0);
        near(ease_in_out(0.5), 0.5);
        // Newton on the same curve (independent of the bisection), as browsers give it.
        near(ease_in_out(0.1), 0.019722);
        near(ease_in_out(0.25), 0.129162);
        near(ease_in_out(0.4), 0.331884);
        near(ease_in_out(0.75), 1.0 - 0.129162);
    }

    #[test]
    fn zzz_bobs_every_2_6_s_the_later_letters_0_45_s_apart() {
        let at = |seconds: f64, i: usize| ZzzDraw { at: [0.0; 3], font_px: 25.0, seconds, still: false, turn: 0.0 }.rise(i).map(f64::from);
        let rise = |seconds, i| at(seconds, i).expect("rising");
        near(rise(0.0, 0), 0.0);
        near(rise(1.3, 0), 1.0);
        near(rise(2.6, 0), 0.0);
        near(rise(2.6 + 0.65, 0), 0.5);
        assert_eq!(at(0.44, 1), None);
        near(rise(0.45 + 1.3, 1), 1.0);
        assert_eq!(at(0.89, 2), None);
        near(rise(0.9 + 0.325, 2), ease_in_out(0.25));
        let z = ZzzDraw { at: [0.0; 3], font_px: 25.0, seconds: 1.3, still: false, turn: 0.0 };
        assert_eq!(z.bob(0), (7.0, 1.0), "0.28em up, opaque at the top");
        assert_eq!(ZzzDraw { seconds: 0.5, ..z }.bob(2), (0.0, 1.0), "at rest before its start");
        assert_eq!(ZzzDraw { still: true, ..z }.bob(0), (0.0, 1.0), "reduced motion");
    }
}
