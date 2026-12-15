use crate::config::{AppSettings, Coat3dColors, COAT_SKIN};
use cat_core::looks::CoatLayers;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatSpot {
    /// "head" | "body" | "leftArm" | "rightArm"
    pub part: String,
    /// Normalized offset (-1..1 for head/body; 0..1 along arm from shoulder to paw)
    pub x: f64,
    /// Normalized vertical offset (-1..1 for head/body; lateral px for arm)
    pub y: f64,
    pub rx: f64,
    pub ry: f64,
    #[serde(default)]
    pub rotation: f64,
    pub color: String,
    #[serde(default = "default_opacity")]
    pub opacity: f64,
}

fn default_opacity() -> f64 {
    0.85
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatSkinConfig {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub emoji: Option<String>,
    #[serde(default)]
    pub builtin: bool,

    // Core fur & outline
    pub fur_color: String,
    #[serde(default)]
    pub fur_secondary_color: Option<String>,
    #[serde(default)]
    pub outline_color: Option<String>,
    #[serde(default)]
    pub leg_line_color: Option<String>,

    // Pattern preset: "solid" | "bicolor" | "tuxedo" | "tabby" | "calico" | "siamese"
    #[serde(default)]
    pub pattern: Option<String>,
    #[serde(default)]
    pub mask_color: Option<String>,
    #[serde(default)]
    pub forehead_bridge_color: Option<String>,
    #[serde(default)]
    pub flank_color: Option<String>,
    #[serde(default)]
    pub belly_bib_color: Option<String>,
    #[serde(default)]
    pub stripe_color: Option<String>,
    #[serde(default)]
    pub calico_patch_color: Option<String>,

    // Ears
    #[serde(default)]
    pub ear_outer_color: Option<String>,
    #[serde(default)]
    pub ear_tip_color: Option<String>,
    #[serde(default)]
    pub ear_inner_color: Option<String>,
    #[serde(default)]
    pub ear_tuft_color: Option<String>,

    // Tail
    #[serde(default)]
    pub tail_color: Option<String>,
    #[serde(default)]
    pub tail_tip_color: Option<String>,
    #[serde(default)]
    pub tail_fluffy: Option<bool>,
    #[serde(default)]
    pub tail_stripes: Option<bool>,
    #[serde(default)]
    pub tail_bands: Option<bool>,

    // Eyes & face
    #[serde(default = "default_eye_top")]
    pub eye_color_top: String,
    #[serde(default)]
    pub eye_color_bottom: Option<String>,
    #[serde(default)]
    pub pupil_color: Option<String>,
    #[serde(default)]
    pub eye_catchlight: Option<bool>,
    #[serde(default)]
    pub eye_rim_color: Option<String>,
    #[serde(default)]
    pub squint_color: Option<String>,
    #[serde(default)]
    pub squint_glow_color: Option<String>,
    #[serde(default)]
    pub nose_color: Option<String>,
    #[serde(default)]
    pub mouth_color: Option<String>,
    #[serde(default)]
    pub blush_color: Option<String>,
    #[serde(default)]
    pub whisker_color: Option<String>,

    // Arms & paws
    #[serde(default)]
    pub arm_color: Option<String>,
    #[serde(default)]
    pub paw_color: Option<String>,
    #[serde(default)]
    pub paw_outline_color: Option<String>,
    #[serde(default)]
    pub arm_crease_color: Option<String>,

    // Keyboard & mouse accent theme
    #[serde(default)]
    pub accent_color: Option<String>,
    #[serde(default)]
    pub accent_side_color: Option<String>,

    // Optional contour & full facial sculpting overrides (v5.1.3+; omit to keep classic round cat!)
    // faceShape: "round" | "square" | "wide" | "fox" | "oval"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face_shape: Option<String>,
    // Horizontal head width multiplier (0.78..=1.32, default 1.0)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head_width: Option<f64>,
    // Cheek/jawline squareness (0.0..=1.0; e.g. 0.85-0.95 for Tibetan fox square face)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jaw_squareness: Option<f64>,
    // earShape: "cat" | "round" | "tall" | "small" | "wide" | "folded" | "floppy"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ear_shape: Option<String>,
    // Ear size scale multiplier (0.55..=1.55, default 1.0)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ear_scale: Option<f64>,
    // Horizontal ear spread multiplier (0.70..=1.35, default 1.0)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ear_spacing: Option<f64>,
    // Extra outward ear tilt in radians (-0.45..=0.65, default 0.0)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ear_tilt: Option<f64>,
    // Resting upper-eyelid droop / half-lidded cool gaze (0.0..=0.75; e.g. 0.45 for Tibetan fox)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eye_squint: Option<f64>,
    // Overall eye size multiplier (0.55..=1.45, default 1.0)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eye_scale: Option<f64>,
    // Eye height/width aspect ratio (0.60..=1.40; <1 narrow almond, >1 tall round)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eye_aspect: Option<f64>,
    // Horizontal eye spacing multiplier (0.72..=1.35, default 1.0)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eye_spacing: Option<f64>,
    // Vertical eye placement offset (-1.0 higher .. +1.0 lower, default 0.0)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eye_offset_y: Option<f64>,
    // Outer eye corner slant in radians (-0.50 droopy puppy .. +0.50 upturned fox, default 0.0)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eye_tilt: Option<f64>,
    // pupilShape: "oval" | "round" | "slit" | "dot" | "star"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pupil_shape: Option<String>,
    // Pupil size multiplier (0.40..=1.45, default 1.0)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pupil_scale: Option<f64>,
    // Heterochromia: optional viewer-right eye iris gradient override
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right_eye_color_top: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right_eye_color_bottom: Option<String>,
    // noseShape: "cat" | "round" | "wide" | "small" | "none"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nose_shape: Option<String>,
    // Nose size multiplier (0.50..=1.80, default 1.0)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nose_scale: Option<f64>,
    // Vertical nose offset (-1.0 higher .. +1.0 lower, default 0.0)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nose_offset_y: Option<f64>,
    // mouthShape: "w" | "smile" | "flat" | "open" | "blep" | "none"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mouth_shape: Option<String>,
    // Mouth width/size multiplier (0.55..=1.70, default 1.0)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mouth_scale: Option<f64>,
    // Vertical mouth offset (-1.0 higher .. +1.0 lower, default 0.0)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mouth_offset_y: Option<f64>,
    // Whisker length multiplier (0.0 hides whiskers .. 1.60 long whiskers, default 1.0)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub whisker_length: Option<f64>,
    // eyebrowStyle: "none" | "soft" | "thick" | "angry" | "worried"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eyebrow_style: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eyebrow_color: Option<String>,
    // Permanent soft rosy cheeks even when not being petted
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blush_always: Option<bool>,
    // Blush size multiplier (0.50..=1.60, default 1.0)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blush_scale: Option<f64>,
    // Torso chubbiness multiplier (0.80..=1.25, default 1.0)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_chubbiness: Option<f64>,
    // motionStyle: "classic" (default) | "lively" (deeper typing crouch, longer mouse lean,
    // paw-side key bubbles, eyes-shut typing; matches the reference clip)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motion_style: Option<String>,

    // Unique pet birthmarks / patches
    #[serde(default)]
    pub spots: Vec<CatSpot>,

    /// A model coat id: the custom skin draws that coat instead of the fields above. `coat3d_colors` and
    /// `coat3d_style` lie over either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coat3d: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coat3d_colors: Option<Coat3dColors>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coat3d_style: Option<CoatLayers>,
}

fn default_eye_top() -> String {
    "#d4f044".to_string()
}

pub fn cats_path() -> PathBuf {
    crate::config::app_data_dir().join("cats.json")
}

pub fn sanitize_cat_id(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "custom-cat".to_string()
    } else {
        trimmed.chars().take(36).collect()
    }
}

pub fn builtin_cats() -> Vec<CatSkinConfig> {
    vec![
        CatSkinConfig {
            id: "black".to_string(),
            name: "Black Cat".to_string(),
            emoji: Some("🐈‍⬛".to_string()),
            builtin: true,
            fur_color: "#141314".to_string(),
            fur_secondary_color: None,
            outline_color: None,
            leg_line_color: Some("rgba(210, 212, 216, 0.64)".to_string()),
            pattern: Some("solid".to_string()),
            mask_color: None,
            forehead_bridge_color: None,
            flank_color: None,
            belly_bib_color: None,
            stripe_color: None,
            calico_patch_color: None,
            ear_outer_color: Some("#141314".to_string()),
            ear_tip_color: None,
            ear_inner_color: None,
            ear_tuft_color: None,
            tail_color: Some("#141314".to_string()),
            tail_tip_color: None,
            tail_fluffy: Some(false),
            tail_stripes: Some(false),
            eye_color_top: "#d4f044".to_string(),
            eye_color_bottom: Some("#d4f044".to_string()),
            pupil_color: Some("#0e0e10".to_string()),
            eye_catchlight: Some(false),
            eye_rim_color: None,
            squint_color: Some("#d4f044".to_string()),
            squint_glow_color: None,
            nose_color: None,
            mouth_color: None,
            blush_color: None,
            whisker_color: Some("rgba(205, 208, 214, 0.54)".to_string()),
            arm_color: Some("#141314".to_string()),
            paw_color: Some("#141314".to_string()),
            paw_outline_color: None,
            arm_crease_color: Some("rgba(216, 218, 222, 0.64)".to_string()),
            accent_color: Some("#d2f244".to_string()),
            accent_side_color: Some("#8cb014".to_string()),
            ..Default::default()
        },
        CatSkinConfig {
            id: "ragdoll".to_string(),
            name: "Ragdoll".to_string(),
            emoji: Some("🐱".to_string()),
            builtin: true,
            fur_color: "#fbf9f3".to_string(),
            fur_secondary_color: Some("#e8e2d6".to_string()),
            outline_color: Some("#5d5148".to_string()),
            leg_line_color: Some("rgba(93, 81, 72, 0.65)".to_string()),
            pattern: Some("bicolor".to_string()),
            mask_color: Some("#9e8e7f".to_string()),
            forehead_bridge_color: Some("#d0c2b0".to_string()),
            flank_color: Some("#8a7b6c".to_string()),
            belly_bib_color: Some("#fbf9f3".to_string()),
            stripe_color: None,
            calico_patch_color: None,
            ear_outer_color: Some("#8b7c6e".to_string()),
            ear_tip_color: Some("#463b33".to_string()),
            ear_inner_color: Some("#dec4be".to_string()),
            ear_tuft_color: Some("#fcf9f2".to_string()),
            tail_color: Some("#726356".to_string()),
            tail_tip_color: Some("#584b40".to_string()),
            tail_fluffy: Some(true),
            tail_stripes: Some(false),
            eye_color_top: "#2c5594".to_string(),
            eye_color_bottom: Some("#a3d2f2".to_string()),
            pupil_color: Some("#101624".to_string()),
            eye_catchlight: Some(true),
            eye_rim_color: Some("rgba(34, 39, 54, 0.85)".to_string()),
            squint_color: Some("#212533".to_string()),
            squint_glow_color: Some("rgba(174, 224, 255, 0.72)".to_string()),
            nose_color: Some("#ee8e9e".to_string()),
            mouth_color: Some("rgba(72, 77, 92, 0.80)".to_string()),
            blush_color: Some("#f492a6".to_string()),
            whisker_color: Some("rgba(98, 86, 76, 0.52)".to_string()),
            arm_color: Some("#f9f6ef".to_string()),
            paw_color: Some("#fcfaf4".to_string()),
            paw_outline_color: Some("#5d5148".to_string()),
            arm_crease_color: None,
            accent_color: Some("#7ac7ff".to_string()),
            accent_side_color: Some("#4690d8".to_string()),
            ..Default::default()
        },
        CatSkinConfig {
            id: "orange-tabby".to_string(),
            name: "Orange Tabby".to_string(),
            emoji: Some("🍊".to_string()),
            builtin: true,
            fur_color: "#f2a452".to_string(),
            fur_secondary_color: Some("#e38c38".to_string()),
            outline_color: Some("#6b4322".to_string()),
            leg_line_color: Some("rgba(107, 67, 34, 0.60)".to_string()),
            pattern: Some("tabby".to_string()),
            mask_color: None,
            forehead_bridge_color: None,
            flank_color: None,
            belly_bib_color: Some("#fdf6e8".to_string()),
            stripe_color: Some("#b85d19".to_string()),
            calico_patch_color: None,
            ear_outer_color: Some("#e38c38".to_string()),
            ear_tip_color: None,
            ear_inner_color: Some("#f3b9b5".to_string()),
            ear_tuft_color: None,
            tail_color: Some("#eb9640".to_string()),
            tail_tip_color: Some("#b85d19".to_string()),
            tail_fluffy: Some(false),
            tail_stripes: Some(true),
            eye_color_top: "#b9c47e".to_string(),
            eye_color_bottom: Some("#b9c47e".to_string()),
            pupil_color: Some("#141210".to_string()),
            eye_catchlight: Some(true),
            eye_rim_color: Some("rgba(82, 52, 24, 0.78)".to_string()),
            squint_color: Some("#523318".to_string()),
            squint_glow_color: None,
            nose_color: Some("#ee8d98".to_string()),
            mouth_color: Some("rgba(92, 62, 36, 0.80)".to_string()),
            blush_color: Some("#f596a2".to_string()),
            whisker_color: Some("rgba(107, 67, 34, 0.56)".to_string()),
            arm_color: Some("#f2a452".to_string()),
            paw_color: Some("#fdf6e8".to_string()),
            paw_outline_color: Some("#6b4322".to_string()),
            arm_crease_color: None,
            accent_color: Some("#ffb347".to_string()),
            accent_side_color: Some("#cc7a16".to_string()),
            ..Default::default()
        },
        CatSkinConfig {
            id: "calico".to_string(),
            name: "Calico".to_string(),
            emoji: Some("🌸".to_string()),
            builtin: true,
            fur_color: "#fcfaf5".to_string(),
            fur_secondary_color: Some("#f1ece2".to_string()),
            outline_color: Some("#4f4640".to_string()),
            leg_line_color: Some("rgba(79, 70, 64, 0.60)".to_string()),
            pattern: Some("calico".to_string()),
            mask_color: Some("#ea9446".to_string()),
            forehead_bridge_color: None,
            flank_color: None,
            belly_bib_color: None,
            stripe_color: None,
            calico_patch_color: Some("#3c3634".to_string()),
            ear_outer_color: Some("#3c3634".to_string()),
            ear_tip_color: None,
            ear_inner_color: Some("#f2bfc4".to_string()),
            ear_tuft_color: None,
            tail_color: Some("#3c3634".to_string()),
            tail_tip_color: Some("#ea9446".to_string()),
            tail_fluffy: Some(false),
            tail_stripes: Some(false),
            eye_color_top: "#5a8f3d".to_string(),
            eye_color_bottom: Some("#c9e87c".to_string()),
            pupil_color: Some("#101412".to_string()),
            eye_catchlight: Some(true),
            eye_rim_color: Some("rgba(46, 44, 42, 0.80)".to_string()),
            squint_color: Some("#383230".to_string()),
            squint_glow_color: None,
            nose_color: Some("#ef95a2".to_string()),
            mouth_color: Some("rgba(76, 68, 66, 0.80)".to_string()),
            blush_color: Some("#f498a8".to_string()),
            whisker_color: Some("rgba(86, 76, 70, 0.56)".to_string()),
            arm_color: Some("#fcfaf5".to_string()),
            paw_color: Some("#fcfaf5".to_string()),
            paw_outline_color: Some("#4f4640".to_string()),
            arm_crease_color: None,
            accent_color: Some("#ffa6c1".to_string()),
            accent_side_color: Some("#cc6c8b".to_string()),
            ..Default::default()
        },
        CatSkinConfig {
            id: "tuxedo".to_string(),
            name: "Tuxedo".to_string(),
            emoji: Some("🐄".to_string()),
            builtin: true,
            fur_color: "#1d1f24".to_string(),
            fur_secondary_color: Some("#15171b".to_string()),
            outline_color: Some("#141519".to_string()),
            leg_line_color: Some("rgba(120, 126, 138, 0.58)".to_string()),
            pattern: Some("tuxedo".to_string()),
            mask_color: None,
            forehead_bridge_color: None,
            flank_color: None,
            belly_bib_color: Some("#faf9f5".to_string()),
            stripe_color: None,
            calico_patch_color: None,
            ear_outer_color: Some("#1d1f24".to_string()),
            ear_tip_color: None,
            ear_inner_color: Some("#dfb6bc".to_string()),
            ear_tuft_color: None,
            tail_color: Some("#1d1f24".to_string()),
            tail_tip_color: Some("#faf9f5".to_string()),
            tail_fluffy: Some(false),
            tail_stripes: Some(false),
            eye_color_top: "#6db840".to_string(),
            eye_color_bottom: Some("#d8f568".to_string()),
            pupil_color: Some("#0e1012".to_string()),
            eye_catchlight: Some(true),
            eye_rim_color: None,
            squint_color: Some("#c8f052".to_string()),
            squint_glow_color: None,
            nose_color: Some("#ee9aa6".to_string()),
            mouth_color: Some("rgba(56, 60, 68, 0.78)".to_string()),
            blush_color: Some("#f492a6".to_string()),
            whisker_color: Some("rgba(214, 218, 224, 0.62)".to_string()),
            arm_color: Some("#1d1f24".to_string()),
            paw_color: Some("#faf9f5".to_string()),
            paw_outline_color: Some("#2c2f38".to_string()),
            arm_crease_color: Some("rgba(216, 218, 222, 0.56)".to_string()),
            accent_color: Some("#7ee8a6".to_string()),
            accent_side_color: Some("#3aa666".to_string()),
            ..Default::default()
        },
        CatSkinConfig {
            id: "siamese".to_string(),
            name: "Siamese".to_string(),
            emoji: Some("🤎".to_string()),
            builtin: true,
            fur_color: "#f3eadb".to_string(),
            fur_secondary_color: Some("#e2d4be".to_string()),
            outline_color: Some("#4c3b30".to_string()),
            leg_line_color: Some("rgba(76, 59, 48, 0.58)".to_string()),
            pattern: Some("siamese".to_string()),
            mask_color: Some("#4a382c".to_string()),
            forehead_bridge_color: None,
            flank_color: Some("#cbb9a0".to_string()),
            belly_bib_color: None,
            stripe_color: None,
            calico_patch_color: None,
            ear_outer_color: Some("#3e2e24".to_string()),
            ear_tip_color: Some("#2c2018".to_string()),
            ear_inner_color: Some("#bfa494".to_string()),
            ear_tuft_color: None,
            tail_color: Some("#4a382c".to_string()),
            tail_tip_color: Some("#2c2018".to_string()),
            tail_fluffy: Some(false),
            tail_stripes: Some(false),
            eye_color_top: "#245ab8".to_string(),
            eye_color_bottom: Some("#8ad4ff".to_string()),
            pupil_color: Some("#0e1320".to_string()),
            eye_catchlight: Some(true),
            eye_rim_color: Some("rgba(28, 22, 18, 0.80)".to_string()),
            squint_color: Some("#8ad4ff".to_string()),
            squint_glow_color: None,
            nose_color: Some("#3c2b22".to_string()),
            mouth_color: Some("rgba(56, 42, 34, 0.78)".to_string()),
            blush_color: Some("#e89aa6".to_string()),
            whisker_color: Some("rgba(98, 82, 70, 0.58)".to_string()),
            arm_color: Some("#5a4638".to_string()),
            paw_color: Some("#3c2c22".to_string()),
            paw_outline_color: Some("#2c2018".to_string()),
            arm_crease_color: Some("rgba(220, 208, 194, 0.45)".to_string()),
            accent_color: Some("#72c4ff".to_string()),
            accent_side_color: Some("#3a84c8".to_string()),
            ..Default::default()
        },
        CatSkinConfig {
            id: "black-mittens".to_string(),
            name: "Black Mittens".to_string(),
            emoji: Some("🧤".to_string()),
            builtin: true,
            fur_color: "#151515".to_string(),
            leg_line_color: Some("rgba(140, 140, 138, 0.9)".to_string()),
            pattern: Some("solid".to_string()),
            tail_color: Some("#151515".to_string()),
            tail_fluffy: Some(false),
            tail_stripes: Some(false),
            eye_color_top: "#EEB63D".to_string(),
            eye_color_bottom: Some("#E9B235".to_string()),
            pupil_color: Some("#0B090A".to_string()),
            eye_catchlight: Some(false),
            squint_color: Some("#DEB969".to_string()),
            arm_color: Some("#151515".to_string()),
            paw_color: Some("#FAF5ED".to_string()),
            paw_outline_color: Some("#CFC8BE".to_string()),
            accent_color: Some("#F2C14E".to_string()),
            accent_side_color: Some("#B8862A".to_string()),
            head_width: Some(0.92),
            pupil_scale: Some(0.82),
            body_chubbiness: Some(0.87),
            motion_style: Some("lively".to_string()),
            ..Default::default()
        },
    ]
}

pub fn load_custom_cats() -> Vec<CatSkinConfig> {
    read_cats(&cats_path()).unwrap_or_default()
}

/// The skins in `path`; none when there is no such file yet.
fn read_cats(path: &Path) -> Result<Vec<CatSkinConfig>, String> {
    let content = match fs::read_to_string(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        read => read.map_err(|e| format!("cats.json can't be read: {e}"))?,
    };
    let mut cats: Vec<CatSkinConfig> = serde_json::from_str(&content).map_err(|e| format!("cats.json can't be read: {e}"))?;
    for c in &mut cats {
        c.id = sanitize_cat_id(&c.id);
        c.builtin = false;
    }
    Ok(cats)
}

pub fn save_custom_cats(cats: &[CatSkinConfig]) -> Result<(), String> {
    save_cats_to(&cats_path(), cats)
}

/// Fails when the file there can't be read: it was loaded as no skins, and saving would lose them all.
fn save_cats_to(path: &Path, cats: &[CatSkinConfig]) -> Result<(), String> {
    static NEXT_WRITE: AtomicUsize = AtomicUsize::new(0);
    read_cats(path)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(cats).map_err(|e| e.to_string())?;
    let write_id = NEXT_WRITE.fetch_add(1, Ordering::Relaxed);
    let tmp_path = path.with_extension(format!("json.{}.{write_id}.tmp", std::process::id()));
    let res = fs::write(&tmp_path, json).and_then(|()| fs::rename(&tmp_path, path));
    if res.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }
    res.map_err(|e| e.to_string())
}

/// Built-in skins, then the custom skins. Custom skins never use a built-in's id (see `migrate`).
pub fn all_cats() -> Vec<CatSkinConfig> {
    let mut list = builtin_cats();
    list.extend(load_custom_cats());
    list
}

/// A custom skin (an entry of `cats.json`) has this id.
pub fn is_custom(id: &str) -> bool {
    let clean = sanitize_cat_id(id);
    load_custom_cats().iter().any(|c| c.id == clean)
}

/// `base` (trimmed) if no custom skin but `except_id` has that name (case-insensitive), else
/// the first free `"base (1)"`, `"base (2)"`, ...
pub fn unique_name(base: &str, customs: &[CatSkinConfig], except_id: Option<&str>) -> String {
    let base = base.trim();
    let taken = |name: &str| {
        let name = name.to_lowercase();
        customs
            .iter()
            .any(|c| Some(c.id.as_str()) != except_id && c.name.trim().to_lowercase() == name)
    };
    if !taken(base) {
        return base.to_string();
    }
    (1..).map(|n| format!("{base} ({n})")).find(|n| !taken(n)).unwrap()
}

/// An id for a new custom skin: `sanitize_cat_id(name)`, then `-2`, `-3`... while it clashes with a
/// built-in skin, a model coat, `"skin"` or another custom skin.
pub fn unique_id(name: &str, customs: &[CatSkinConfig]) -> String {
    // "Custom (1)" gives "custom-1"; room for the suffix within sanitize_cat_id's 36 characters, so a reload keeps the id.
    let clean = sanitize_cat_id(name);
    let joined = clean.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    let base = sanitize_cat_id(&joined.chars().take(32).collect::<String>());
    let builtins = builtin_cats();
    let taken = |id: &str| {
        id == COAT_SKIN
            || crate::config::MODEL_COAT_IDS.contains(&id)
            || builtins.iter().any(|c| c.id == id)
            || customs.iter().any(|c| c.id == id)
    };
    if !taken(&base) {
        return base;
    }
    (2..).map(|n| format!("{base}-{n}")).find(|id| !taken(id)).unwrap()
}

/// Validates `cat` and saves it into `customs`. With `existing_id` naming a custom skin it replaces
/// that entry in place: the id stays, and the name too when `cat.name` is empty. Otherwise it is
/// appended as a new skin: named `cat.name` or "Custom", made unique; its id comes from `cat.id`
/// when that is set and not a built-in's, else from the name, made unique.
pub fn save_custom(
    customs: &mut Vec<CatSkinConfig>,
    mut cat: CatSkinConfig,
    existing_id: Option<&str>,
) -> Result<CatSkinConfig, String> {
    let wanted_id = cat.id.trim().to_string();
    let named = !cat.name.trim().is_empty();
    sanitize_and_validate_cat(&mut cat)?;
    let existing = existing_id.and_then(|id| customs.iter().position(|c| c.id == id));
    if let Some(i) = existing {
        cat.id = customs[i].id.clone();
        cat.name = if named {
            unique_name(&cat.name, customs, Some(&cat.id))
        } else {
            customs[i].name.clone()
        };
        customs[i] = cat.clone();
    } else {
        cat.name = unique_name(if named { &cat.name } else { "Custom" }, customs, None);
        let builtin_id = builtin_cats().iter().any(|b| b.id == sanitize_cat_id(&wanted_id));
        let id_base = if wanted_id.is_empty() || builtin_id { cat.name.clone() } else { wanted_id };
        cat.id = unique_id(&id_base, customs);
        customs.push(cat.clone());
    }
    Ok(cat)
}

/// Renames the custom skin `id`: the name is trimmed, 1 to 24 characters, and gets a `" (n)"`
/// suffix when another custom skin has it. The id stays.
pub fn rename_custom(
    customs: &mut [CatSkinConfig],
    id: &str,
    name: &str,
) -> Result<CatSkinConfig, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 24 {
        return Err("A skin name has 1 to 24 characters.".to_string());
    }
    let id = sanitize_cat_id(id);
    let name = unique_name(name, customs, Some(&id));
    let cat = customs
        .iter_mut()
        .find(|c| c.id == id)
        .ok_or_else(|| format!("No custom skin '{id}'."))?;
    cat.name = name;
    Ok(cat.clone())
}

/// Deletes the custom skin `id`. If `settings` named it, the cat goes back to the tuxedo coat.
pub fn delete_custom(
    customs: &mut Vec<CatSkinConfig>,
    settings: &mut AppSettings,
    id: &str,
) -> Result<(), String> {
    let id = sanitize_cat_id(id);
    let before = customs.len();
    customs.retain(|c| c.id != id);
    if customs.len() == before {
        return Err(format!("No custom skin '{id}'. Built-in skins and coats cannot be deleted."));
    }
    if settings.cat_breed == id {
        settings.cat_breed = "black".to_string();
        if settings.coat_3d == COAT_SKIN {
            settings.coat_3d = crate::config::default_coat_3d();
        }
    }
    Ok(())
}

/// The built-in cats' names until 2026-12-11, when they were in Chinese, and their English names.
const OLD_BUILTIN_NAMES: [(&str, &str); 7] = [
    ("小黑猫", "Black Cat"),
    ("布偶猫", "Ragdoll"),
    ("大橘猫", "Orange Tabby"),
    ("三花猫", "Calico"),
    ("奶牛猫", "Tuxedo"),
    ("暹罗猫", "Siamese"),
    ("白手套黑猫", "Black Mittens"),
];

/// Turns what older builds saved into custom skins; true when anything changed. Built-in overrides
/// (a `cats.json` entry with a built-in's id) get the id `<id>-custom`, and every coat in
/// `settings.coat_3d_colors` becomes a skin "<coat name> (custom)" based on that coat. A skin still
/// named with a built-in's old Chinese name becomes "<English name> (custom)". What showed keeps
/// showing. Running it again changes nothing.
pub fn migrate(customs: &mut Vec<CatSkinConfig>, settings: &mut AppSettings) -> bool {
    let mut renamed = false;
    for i in 0..customs.len() {
        if let Some((_, en)) = OLD_BUILTIN_NAMES.iter().find(|(zh, _)| customs[i].name.trim() == *zh) {
            let name = unique_name(&format!("{en} (custom)"), customs, Some(&customs[i].id));
            customs[i].name = name;
            renamed = true;
        }
    }
    let builtin_ids: Vec<String> = builtin_cats().into_iter().map(|c| c.id).collect();
    let overrides: Vec<usize> =
        (0..customs.len()).filter(|&i| builtin_ids.contains(&customs[i].id)).collect();
    if overrides.is_empty() && settings.coat_3d_colors.is_empty() {
        return renamed;
    }
    // The name tag moves to NAME_TAG_KEY on the TS side by looking up catBreed, which may change below.
    let tags = &mut settings.cat_name_tags;
    if !tags.contains_key(crate::config::NAME_TAG_KEY) {
        if let Some(tag) = tags.get(&settings.cat_breed).cloned() {
            tags.insert(crate::config::NAME_TAG_KEY.to_string(), tag);
        }
    }
    for i in overrides {
        let old = customs[i].id.clone();
        let new_id = unique_id(&format!("{old}-custom"), customs);
        customs[i].id = new_id.clone();
        if settings.cat_breed == old {
            settings.cat_breed = new_id;
        }
    }
    for (coat, colors) in std::mem::take(&mut settings.coat_3d_colors) {
        let name = format!("{} (custom)", crate::config::coat_3d_english_name(&coat));
        let mut cat = builtin_cats().remove(0);
        cat.name = unique_name(&name, customs, None);
        cat.id = unique_id(&cat.name, customs);
        cat.emoji = None;
        cat.builtin = false;
        cat.coat3d = Some(coat.clone());
        cat.coat3d_colors = Some(colors);
        if settings.coat_3d == coat {
            settings.coat_3d = COAT_SKIN.to_string();
            settings.cat_breed = cat.id.clone();
        }
        customs.push(cat);
    }
    true
}

/// `migrate` on `cats.json`, run once at startup; true when `settings` changed (the caller saves them).
pub fn migrate_custom_skins(settings: &mut AppSettings) -> bool {
    let mut customs = load_custom_cats();
    let mut migrated = settings.clone();
    if !migrate(&mut customs, &mut migrated) {
        return false;
    }
    if let Err(e) = save_custom_cats(&customs) {
        eprintln!("[cats] custom skin migration not saved: {e}");
        return false;
    }
    *settings = migrated;
    true
}

fn is_valid_css_color(raw: &str) -> bool {
    let s = raw.trim();
    if let Some(hex) = s.strip_prefix('#') {
        return matches!(hex.len(), 3 | 6) && hex.chars().all(|c| c.is_ascii_hexdigit());
    }
    let lower = s.to_ascii_lowercase();
    if (lower.starts_with("rgb(") || lower.starts_with("rgba(")) && lower.ends_with(')') {
        return s.len() <= 48;
    }
    false
}

fn validate_opt_color(field: &str, val: &mut Option<String>) -> Result<(), String> {
    if let Some(raw) = val.as_mut() {
        let trimmed = raw.trim().to_string();
        if trimmed.is_empty() {
            *val = None;
            return Ok(());
        }
        if !is_valid_css_color(&trimmed) {
            return Err(format!(
                "Invalid color '{}' for '{}'. Expected #RGB, #RRGGBB, rgb(...), or rgba(...).",
                trimmed, field
            ));
        }
        *raw = trimmed;
    }
    Ok(())
}

pub fn normalize_face_shape(raw: &str) -> Option<String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "round" | "default" | "cat" => Some("round".to_string()),
        "square" | "box" | "tibetan-fox" | "fox-square" => Some("square".to_string()),
        "wide" | "tiger" | "broad" | "bear" => Some("wide".to_string()),
        "fox" | "pointed" | "slim" | "v" => Some("fox".to_string()),
        "oval" | "tall" | "long" => Some("oval".to_string()),
        _ => None,
    }
}

pub fn normalize_ear_shape(raw: &str) -> Option<String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "cat" | "default" | "pointed" => Some("cat".to_string()),
        "round" | "bear" | "tiger" | "panda" => Some("round".to_string()),
        "tall" | "fox" | "rabbit" | "bunny" | "long" | "corgi" => Some("tall".to_string()),
        "small" | "short" | "tiny" => Some("small".to_string()),
        "wide" | "fennec" | "flare" => Some("wide".to_string()),
        "folded" | "fold" | "scottish-fold" | "scottish" => Some("folded".to_string()),
        "floppy" | "droopy" | "lop" | "dog" | "puppy" => Some("floppy".to_string()),
        _ => None,
    }
}

pub fn normalize_pupil_shape(raw: &str) -> Option<String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "oval" | "default" | "cat" => Some("oval".to_string()),
        "round" | "circle" | "big" | "anime" => Some("round".to_string()),
        "slit" | "narrow" | "vertical" | "sharp" => Some("slit".to_string()),
        "dot" | "bead" | "button" | "small" => Some("dot".to_string()),
        "star" | "sparkle" | "diamond" => Some("star".to_string()),
        _ => None,
    }
}

pub fn normalize_nose_shape(raw: &str) -> Option<String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "cat" | "default" | "triangle" => Some("cat".to_string()),
        "round" | "button" | "dot" | "dog" | "puppy" => Some("round".to_string()),
        "wide" | "broad" | "bear" | "tiger" | "snout" => Some("wide".to_string()),
        "small" | "tiny" | "mini" => Some("small".to_string()),
        "none" | "hidden" | "off" => Some("none".to_string()),
        _ => None,
    }
}

pub fn normalize_mouth_shape(raw: &str) -> Option<String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "w" | "default" | "cat" | "omega" => Some("w".to_string()),
        "smile" | "happy" | "u" => Some("smile".to_string()),
        "flat" | "straight" | "neutral" | "serious" | "line" => Some("flat".to_string()),
        "open" | "o" | "surprised" => Some("open".to_string()),
        "blep" | "tongue" | "derp" => Some("blep".to_string()),
        "none" | "hidden" | "off" => Some("none".to_string()),
        _ => None,
    }
}

pub fn normalize_eyebrow_style(raw: &str) -> Option<String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "none" | "default" | "off" => Some("none".to_string()),
        "soft" | "arched" | "gentle" | "thin" => Some("soft".to_string()),
        "thick" | "dot" | "shiba" | "bold" | "oval" => Some("thick".to_string()),
        "angry" | "fierce" | "sharp" | "grumpy" => Some("angry".to_string()),
        "worried" | "sad" | "droopy" | "innocent" => Some("worried".to_string()),
        _ => None,
    }
}

pub fn sanitize_and_validate_cat(cat: &mut CatSkinConfig) -> Result<(), String> {
    cat.id = sanitize_cat_id(&cat.id);
    if cat.name.trim().is_empty() {
        cat.name = cat.id.clone();
    } else {
        cat.name = cat.name.trim().chars().take(40).collect();
    }
    cat.builtin = false;

    cat.fur_color = cat.fur_color.trim().to_string();
    if !is_valid_css_color(&cat.fur_color) {
        return Err(format!(
            "Invalid color '{}' for 'furColor'. Expected #RGB, #RRGGBB, rgb(...), or rgba(...).",
            cat.fur_color
        ));
    }
    cat.eye_color_top = cat.eye_color_top.trim().to_string();
    if cat.eye_color_top.is_empty() {
        cat.eye_color_top = default_eye_top();
    } else if !is_valid_css_color(&cat.eye_color_top) {
        return Err(format!(
            "Invalid color '{}' for 'eyeColorTop'. Expected #RGB, #RRGGBB, rgb(...), or rgba(...).",
            cat.eye_color_top
        ));
    }

    validate_opt_color("furSecondaryColor", &mut cat.fur_secondary_color)?;
    validate_opt_color("outlineColor", &mut cat.outline_color)?;
    validate_opt_color("legLineColor", &mut cat.leg_line_color)?;
    validate_opt_color("maskColor", &mut cat.mask_color)?;
    validate_opt_color("foreheadBridgeColor", &mut cat.forehead_bridge_color)?;
    validate_opt_color("flankColor", &mut cat.flank_color)?;
    validate_opt_color("bellyBibColor", &mut cat.belly_bib_color)?;
    validate_opt_color("stripeColor", &mut cat.stripe_color)?;
    validate_opt_color("calicoPatchColor", &mut cat.calico_patch_color)?;
    validate_opt_color("earOuterColor", &mut cat.ear_outer_color)?;
    validate_opt_color("earTipColor", &mut cat.ear_tip_color)?;
    validate_opt_color("earInnerColor", &mut cat.ear_inner_color)?;
    validate_opt_color("earTuftColor", &mut cat.ear_tuft_color)?;
    validate_opt_color("tailColor", &mut cat.tail_color)?;
    validate_opt_color("tailTipColor", &mut cat.tail_tip_color)?;
    validate_opt_color("eyeColorBottom", &mut cat.eye_color_bottom)?;
    validate_opt_color("rightEyeColorTop", &mut cat.right_eye_color_top)?;
    validate_opt_color("rightEyeColorBottom", &mut cat.right_eye_color_bottom)?;
    validate_opt_color("pupilColor", &mut cat.pupil_color)?;
    validate_opt_color("eyeRimColor", &mut cat.eye_rim_color)?;
    validate_opt_color("squintColor", &mut cat.squint_color)?;
    validate_opt_color("squintGlowColor", &mut cat.squint_glow_color)?;
    validate_opt_color("noseColor", &mut cat.nose_color)?;
    validate_opt_color("mouthColor", &mut cat.mouth_color)?;
    validate_opt_color("blushColor", &mut cat.blush_color)?;
    validate_opt_color("whiskerColor", &mut cat.whisker_color)?;
    validate_opt_color("eyebrowColor", &mut cat.eyebrow_color)?;
    validate_opt_color("armColor", &mut cat.arm_color)?;
    validate_opt_color("pawColor", &mut cat.paw_color)?;
    validate_opt_color("pawOutlineColor", &mut cat.paw_outline_color)?;
    validate_opt_color("armCreaseColor", &mut cat.arm_crease_color)?;
    validate_opt_color("accentColor", &mut cat.accent_color)?;
    validate_opt_color("accentSideColor", &mut cat.accent_side_color)?;

    if let Some(pat) = cat.pattern.as_deref() {
        let clean = pat.trim().to_ascii_lowercase();
        cat.pattern = match clean.as_str() {
            "solid" | "bicolor" | "tuxedo" | "tabby" | "calico" | "siamese" => Some(clean),
            "" => None,
            _ => {
                return Err(format!(
                    "Invalid pattern '{}'. Expected one of: solid, bicolor, tuxedo, tabby, calico, siamese.",
                    pat
                ));
            }
        };
    }

    if let Some(fs_raw) = cat.face_shape.as_deref() {
        if fs_raw.trim().is_empty() {
            cat.face_shape = None;
        } else if let Some(norm) = normalize_face_shape(fs_raw) {
            cat.face_shape = Some(norm);
        } else {
            return Err(format!(
                "Invalid faceShape '{}'. Expected one of: round, square, wide, fox, oval.",
                fs_raw
            ));
        }
    }
    if let Some(es_raw) = cat.ear_shape.as_deref() {
        if es_raw.trim().is_empty() {
            cat.ear_shape = None;
        } else if let Some(norm) = normalize_ear_shape(es_raw) {
            cat.ear_shape = Some(norm);
        } else {
            return Err(format!(
                "Invalid earShape '{}'. Expected one of: cat, round, tall, small, wide, folded, floppy.",
                es_raw
            ));
        }
    }
    if let Some(ps_raw) = cat.pupil_shape.as_deref() {
        if ps_raw.trim().is_empty() {
            cat.pupil_shape = None;
        } else if let Some(norm) = normalize_pupil_shape(ps_raw) {
            cat.pupil_shape = Some(norm);
        } else {
            return Err(format!(
                "Invalid pupilShape '{}'. Expected one of: oval, round, slit, dot, star.",
                ps_raw
            ));
        }
    }
    if let Some(ns_raw) = cat.nose_shape.as_deref() {
        if ns_raw.trim().is_empty() {
            cat.nose_shape = None;
        } else if let Some(norm) = normalize_nose_shape(ns_raw) {
            cat.nose_shape = Some(norm);
        } else {
            return Err(format!(
                "Invalid noseShape '{}'. Expected one of: cat, round, wide, small, none.",
                ns_raw
            ));
        }
    }
    if let Some(ms_raw) = cat.mouth_shape.as_deref() {
        if ms_raw.trim().is_empty() {
            cat.mouth_shape = None;
        } else if let Some(norm) = normalize_mouth_shape(ms_raw) {
            cat.mouth_shape = Some(norm);
        } else {
            return Err(format!(
                "Invalid mouthShape '{}'. Expected one of: w, smile, flat, open, blep, none.",
                ms_raw
            ));
        }
    }
    if let Some(eb_raw) = cat.eyebrow_style.as_deref() {
        if eb_raw.trim().is_empty() {
            cat.eyebrow_style = None;
        } else if let Some(norm) = normalize_eyebrow_style(eb_raw) {
            cat.eyebrow_style = Some(norm);
        } else {
            return Err(format!(
                "Invalid eyebrowStyle '{}'. Expected one of: none, soft, thick, angry, worried.",
                eb_raw
            ));
        }
    }

    cat.head_width = cat.head_width.map(|v| v.clamp(0.78, 1.32));
    cat.jaw_squareness = cat.jaw_squareness.map(|v| v.clamp(0.0, 1.0));
    cat.ear_scale = cat.ear_scale.map(|v| v.clamp(0.55, 1.55));
    cat.ear_spacing = cat.ear_spacing.map(|v| v.clamp(0.70, 1.35));
    cat.ear_tilt = cat.ear_tilt.map(|v| v.clamp(-0.45, 0.65));
    cat.eye_squint = cat.eye_squint.map(|v| v.clamp(0.0, 0.75));
    cat.eye_scale = cat.eye_scale.map(|v| v.clamp(0.55, 1.45));
    cat.eye_aspect = cat.eye_aspect.map(|v| v.clamp(0.60, 1.40));
    cat.eye_spacing = cat.eye_spacing.map(|v| v.clamp(0.72, 1.35));
    cat.eye_offset_y = cat.eye_offset_y.map(|v| v.clamp(-1.0, 1.0));
    cat.eye_tilt = cat.eye_tilt.map(|v| v.clamp(-0.50, 0.50));
    cat.pupil_scale = cat.pupil_scale.map(|v| v.clamp(0.40, 1.45));
    cat.nose_scale = cat.nose_scale.map(|v| v.clamp(0.50, 1.80));
    cat.nose_offset_y = cat.nose_offset_y.map(|v| v.clamp(-1.0, 1.0));
    cat.mouth_scale = cat.mouth_scale.map(|v| v.clamp(0.55, 1.70));
    cat.mouth_offset_y = cat.mouth_offset_y.map(|v| v.clamp(-1.0, 1.0));
    cat.whisker_length = cat.whisker_length.map(|v| v.clamp(0.0, 1.60));
    cat.blush_scale = cat.blush_scale.map(|v| v.clamp(0.50, 1.60));
    cat.body_chubbiness = cat.body_chubbiness.map(|v| v.clamp(0.80, 1.25));
    cat.motion_style = match cat.motion_style.as_deref().map(|m| m.trim().to_ascii_lowercase()) {
        Some(m) if m == "lively" || m == "classic" => Some(m),
        _ => None,
    };

    for (idx, spot) in cat.spots.iter_mut().enumerate() {
        spot.color = spot.color.trim().to_string();
        if !is_valid_css_color(&spot.color) {
            return Err(format!(
                "Invalid color '{}' for 'spots[{}].color'.",
                spot.color, idx
            ));
        }
        if !matches!(spot.part.as_str(), "head" | "body" | "leftArm" | "rightArm") {
            return Err(format!(
                "Invalid part '{}' for 'spots[{}].part'. Expected head, body, leftArm, or rightArm.",
                spot.part, idx
            ));
        }
        spot.rx = spot.rx.clamp(1.5, 90.0);
        spot.ry = spot.ry.clamp(1.5, 90.0);
        spot.opacity = spot.opacity.clamp(0.05, 1.0);
    }

    let coat = cat.coat3d.as_deref().map(str::trim).filter(|c| !c.is_empty());
    cat.coat3d = match coat {
        None => None,
        Some(raw) => Some(crate::config::known_coat_3d(raw).ok_or_else(|| {
            format!(
                "Unknown coat3d '{raw}'. Use one of: {}.",
                crate::config::MODEL_COAT_IDS.join(", ")
            )
        })?),
    };
    if let Some(colors) = cat.coat3d_colors.as_mut() {
        for (key, field) in colors.fields_mut() {
            if field.is_empty() {
                continue;
            }
            let norm = crate::config::normalize_hex_color(field)
                .ok_or_else(|| format!("coat3dColors.{key} '{field}' is not a '#rrggbb' colour."))?;
            *field = norm;
        }
    }
    if let Some(style) = cat.coat3d_style.as_mut() {
        style.normalize().map_err(|e| format!("coat3dStyle: {e}"))?;
    }
    // None left is none.
    cat.coat3d_colors.take_if(|c| *c == Coat3dColors::default());
    cat.coat3d_style.take_if(|s| *s == CoatLayers::default());
    Ok(())
}

/// The fields of `coat3dStyle`.
pub const LAYER_FIELDS: [&str; 8] = ["marking", "chest", "face", "points", "armMarking", "markingOpacity", "patchesOpacity", "pointsOpacity"];

/// `base` with the layer fields of `changes` set (null takes one off); an unknown field or value is refused.
pub fn merge_layers(base: &CoatLayers, changes: &serde_json::Map<String, serde_json::Value>) -> Result<CoatLayers, String> {
    let mut value = serde_json::to_value(base).map_err(|e| e.to_string())?;
    for (key, v) in changes {
        if !LAYER_FIELDS.contains(&key.as_str()) {
            return Err(format!("Unknown field '{key}' in coat3dStyle. Use {}.", LAYER_FIELDS.join(", ")));
        }
        value[key] = v.clone();
    }
    let mut layers: CoatLayers = serde_json::from_value(value).map_err(|e| format!("coat3dStyle: {e}"))?;
    layers.normalize().map_err(|e| format!("coat3dStyle: {e}"))?;
    Ok(layers)
}

/// Shows the custom skin `id`: `catBreed` names it and `coat3d` is "skin".
pub fn show_skin(s: &mut AppSettings, id: &str) {
    s.cat_breed = id.to_string();
    s.coat_3d = COAT_SKIN.to_string();
}

/// Index of the custom skin on screen: `coat3d` "skin" and `catBreed` a custom skin.
pub fn showing_custom(customs: &[CatSkinConfig], s: &AppSettings) -> Option<usize> {
    (s.coat_3d == COAT_SKIN).then(|| customs.iter().position(|c| c.id == s.cat_breed))?
}

/// `base` with the JSON fields of `patch` merged on (`id` and `builtin` ignored), not yet validated.
/// On a coat-based skin, drawn-skin colours are refused unless the patch also sends `coat3d: null`; on a drawn skin
/// with colours or layers over it, its own colours and pattern are refused unless the patch drops those. Another base
/// coat drops them too.
pub fn apply_patch(
    base: &CatSkinConfig,
    patch: &serde_json::Map<String, serde_json::Value>,
) -> Result<CatSkinConfig, String> {
    if let Some(coat) = &base.coat3d {
        let stays_coat = !patch.get("coat3d").is_some_and(|v| v.is_null());
        if let Some(key) = patch.keys().find(|k| k.contains("Color") && k.as_str() != "coat3dColors") {
            if stays_coat {
                return Err(format!(
                    "Skin '{}' is based on the 3D coat '{coat}', so '{key}' would not show. Change its colours with coat3dColors, or send coat3d: null to make it a drawn skin.",
                    base.id
                ));
            }
        }
    }
    let moves = patch.get("coat3d").is_some_and(|v| {
        let to = v.as_str().map(|raw| crate::config::known_coat_3d(raw).unwrap_or_else(|| raw.to_string()));
        to != base.coat3d
    });
    let stays = |key: &str, set: bool| set && !moves && !patch.get(key).is_some_and(|v| v.is_null());
    if base.coat3d.is_none() && (stays("coat3dColors", base.coat3d_colors.is_some()) || stays("coat3dStyle", base.coat3d_style.is_some())) {
        if let Some(key) = patch.keys().find(|k| k.as_str() == "pattern" || (k.contains("Color") && k.as_str() != "coat3dColors")) {
            return Err(format!(
                "Skin '{}' has colours and layers over its drawing (coat3dColors, coat3dStyle), so '{key}' might not show. Change those instead, or send coat3dColors: null and coat3dStyle: null with it to drop them.",
                base.id
            ));
        }
    }
    if let Some(style) = patch.get("coat3dStyle").and_then(|v| v.as_object()) {
        merge_layers(&CoatLayers::default(), style)?;
    }
    let mut value = serde_json::to_value(base).map_err(|e| e.to_string())?;
    let Some(obj) = value.as_object_mut() else {
        return Err("Internal serialization error".to_string());
    };
    if moves {
        obj.remove("coat3dColors");
        obj.remove("coat3dStyle");
    }
    for (k, v) in patch {
        if k == "id" || k == "builtin" {
            continue;
        }
        obj.insert(k.clone(), v.clone());
    }
    serde_json::from_value(value).map_err(|e| format!("Invalid cat field: {}", e))
}

pub fn cat_exists(id: &str) -> bool {
    let clean = sanitize_cat_id(id);
    all_cats().iter().any(|c| c.id == clean)
}

pub fn cat_schema_guide() -> serde_json::Value {
    serde_json::json!({
        "description": "CatTyping Custom Cat Skin Schema. Pass any JSON to upsert_cat (with activate: true) or partially modify an existing custom skin with patch_cat — hot-reloads live!",
        "coat3d": "Optional: a 3D model coat id (one of the update_settings coat3d values). The skin then draws that coat instead of the drawn-skin fields; coat3d: null makes it a drawn skin again. Another coat3d drops the skin's coat3dColors and coat3dStyle unless the same call sends them.",
        "coat3dColors": "Colours over any skin, '#rrggbb' each: bodyColor (the fur), markingColor, patchAColor and patchBColor (tortie, calico; A is also a rosette's middle), patchesColor (chest and face patches), pointsColor (dark parts), earColor, innerEarColor, leftEyeColor, rightEyeColor, eyeColor (both), upperArmColor, armColor (lower arm), pawColor, tailColor, accentColor (keys and mouse).",
        "coat3dStyle": {
            "about": "Layers over any skin, which mix freely; a field left out is as the coat has it.",
            "marking": CoatLayers::MARKINGS,
            "chest": CoatLayers::CHESTS,
            "face": CoatLayers::FACES,
            "points": "true = dark face, ears, lower legs and tail, as on a siamese",
            "armMarking": "true = the marking on the arms too",
            "markingOpacity, patchesOpacity, pointsOpacity": "0.05..1, default 1; 0.8 to 0.96 blends a layer into the fur"
        },
        "patterns": {
            "solid": "Single coat color (e.g., British Shorthair blue, white Persian, golden chinchilla, black cat, capybara)",
            "bicolor": "Ragdoll / bicolor inverted-V face mask (uses maskColor, foreheadBridgeColor, flankColor)",
            "tuxedo": "Dark hood & back with clean light chin/chest bib and mittens (uses furColor + bellyBibColor + pawColor)",
            "tabby": "Forehead M stripes, cheek stripes, back/flank stripes, and ringed tail (uses furColor + stripeColor + bellyBibColor + tailStripes: true)",
            "calico": "Creamy white base with asymmetric warm orange & dark espresso patches (uses furColor + maskColor + calicoPatchColor)",
            "siamese": "Creamy body with dark seal/chocolate face mask, dark ears, dark paws, dark tail, sapphire eyes"
        },
        "contourOptions": {
            "faceShape": {
                "values": ["round", "square", "wide", "fox", "oval"],
                "guide": "round = classic chubby cat; square = boxy Tibetan fox; wide = bold broad tiger/bear/lion cheeks; fox = sleek tapered fox chin; oval = taller bunny/capybara face"
            },
            "headWidth": "Horizontal head width multiplier (0.78..1.32, default 1.0)",
            "jawSquareness": "Jaw/cheek angularity (0.0..1.0; 0.85..0.95 creates a crisp square face)",
            "earShape": {
                "values": ["cat", "round", "tall", "small", "wide", "folded", "floppy"],
                "guide": "cat = pointed cat ears; round = tiger/panda/bear round ears; tall = fox/bunny tall ears; small = Tibetan fox compact ears; wide = fennec flared ears; folded = Scottish Fold bent ears; floppy = lop-bunny hanging ears"
            },
            "earScale": "Ear size multiplier (0.55..1.55, default 1.0)",
            "earSpacing": "Horizontal ear spread multiplier (0.70..1.35, default 1.0)",
            "earTilt": "Extra outward ear tilt in radians (-0.45 upright .. +0.65 outward/droopy, default 0.0)",
            "bodyChubbiness": "Torso fullness multiplier (0.80..1.25, default 1.0)"
        },
        "facialFeatureOptions": {
            "eyeScale": "Overall eye size multiplier (0.55..1.45, default 1.0)",
            "eyeAspect": "Eye height/width ratio (0.60 sleek narrow almond .. 1.40 big tall round eyes, default 1.0)",
            "eyeSpacing": "Horizontal eye distance multiplier (0.72 close-set .. 1.35 wide-set, default 1.0)",
            "eyeOffsetY": "Vertical eye placement (-1.0 higher on forehead .. +1.0 lower cute baby face, default 0.0)",
            "eyeTilt": "Outer eye corner slant in radians (-0.50 droopy gentle eyes .. +0.50 upturned fox eyes, default 0.0)",
            "eyeSquint": "Resting upper-eyelid droop (0.0..0.75; e.g. 0.50 for Tibetan fox deadpan gaze)",
            "pupilShape": {
                "values": ["oval", "round", "slit", "dot", "star"],
                "guide": "oval = classic cat oval; round = big anime pupil; slit = sharp vertical cat slit; dot = tiny kawaii bead/button eyes (hamster/minimalist); star = sparkling 4-point star pupil"
            },
            "pupilScale": "Pupil size multiplier (0.40..1.45, default 1.0)",
            "heterochromia": "Set rightEyeColorTop (and optional rightEyeColorBottom) differently from eyeColorTop/eyeColorBottom for odd-eyed cats!",
            "noseShape": {
                "values": ["cat", "round", "wide", "small", "none"],
                "guide": "cat = inverted triangle; round = bear button nose; wide = tiger/capybara snout; small = tiny cute dot; none = hide nose"
            },
            "noseScale": "Nose size multiplier (0.50..1.80, default 1.0)",
            "noseOffsetY": "Vertical nose placement (-1.0 higher .. +1.0 lower, default 0.0)",
            "mouthShape": {
                "values": ["w", "smile", "flat", "open", "blep", "none"],
                "guide": "w = classic :3 cat mouth; smile = cheerful curved U smile; flat = deadpan straight line; open = tiny surprised o; blep = :3 with tiny sticking-out pink tongue; none = hide mouth"
            },
            "mouthScale": "Mouth size/width multiplier (0.55..1.70, default 1.0)",
            "mouthOffsetY": "Vertical mouth placement (-1.0 higher .. +1.0 lower, default 0.0)",
            "whiskerLength": "Whisker length multiplier (0.0 hides whiskers .. 1.60 long whiskers, default 1.0)",
            "eyebrowStyle": {
                "values": ["none", "soft", "thick", "angry", "worried"],
                "guide": "none = hidden; soft = thin arched brows; thick = adorable bold oval brows; angry = fierce slanted brows; worried = sympathetic upturned-inner brows"
            },
            "eyebrowColor": "Optional eyebrow CSS color",
            "blushAlways": "true keeps soft rosy cheeks permanently visible even when not being petted",
            "blushScale": "Blush size multiplier (0.50..1.60, default 1.0)"
        },
        "spotsGuide": {
            "units": "For 'head' and 'body': x and y are normalized (-1.0..1.0; +x right, +y down). For 'leftArm'/'rightArm': x is 0.0..1.0 shoulder-to-paw. IMPORTANT: rx and ry are in 2D canvas pixels (recommended 6..42; e.g. 14 is a medium spot, 28 is a big patch).",
            "tip": "Every skin you write is saved as a custom skin; built-in skins never change (upsert_cat or patch_cat with a built-in ID saves a new custom copy named 'Custom', 'Custom (1)'...). Use your own IDs (e.g. 'bengal-tiger'); a custom ID that already exists is saved over."
        },
        "examples": {
            "bengalTiger": {
                "id": "bengal-tiger",
                "name": "Little Tiger",
                "emoji": "🐯",
                "pattern": "tabby",
                "faceShape": "wide",
                "headWidth": 1.16,
                "jawSquareness": 0.42,
                "earShape": "round",
                "earScale": 0.92,
                "eyeSquint": 0.16,
                "bodyChubbiness": 1.12,
                "furColor": "#f49235",
                "furSecondaryColor": "#df7820",
                "outlineColor": "#4c2c12",
                "bellyBibColor": "#fff7ea",
                "stripeColor": "#231a16",
                "earOuterColor": "#231a16",
                "earInnerColor": "#f4c8b4",
                "tailColor": "#eb882c",
                "tailTipColor": "#231a16",
                "tailStripes": true,
                "eyeColorTop": "#c97a10",
                "eyeColorBottom": "#ffdf6b",
                "eyeCatchlight": true,
                "noseColor": "#e87884",
                "blushColor": "#f596a2",
                "armColor": "#f49235",
                "pawColor": "#fff7ea",
                "accentColor": "#ff9e2c",
                "accentSideColor": "#c4620a",
                "spots": [
                    { "part": "head", "x": 0.0, "y": -0.58, "rx": 18, "ry": 5, "color": "#231a16", "opacity": 0.9 },
                    { "part": "head", "x": -0.68, "y": 0.12, "rx": 14, "ry": 12, "color": "#fff7ea", "opacity": 0.95 },
                    { "part": "head", "x": 0.68, "y": 0.12, "rx": 14, "ry": 12, "color": "#fff7ea", "opacity": 0.95 }
                ]
            },
            "tibetanFox": {
                "id": "tibetan-fox",
                "name": "Calm Tibetan Fox",
                "emoji": "🦊",
                "pattern": "solid",
                "faceShape": "square",
                "headWidth": 1.22,
                "jawSquareness": 0.94,
                "earShape": "small",
                "earScale": 0.76,
                "eyeSquint": 0.50,
                "bodyChubbiness": 1.04,
                "furColor": "#c9a67d",
                "furSecondaryColor": "#a88966",
                "outlineColor": "#4e4032",
                "bellyBibColor": "#efe9de",
                "earOuterColor": "#a3825c",
                "earTipColor": "#63503b",
                "earInnerColor": "#dfd3c3",
                "tailColor": "#b89670",
                "tailTipColor": "#f4f1ea",
                "tailFluffy": true,
                "eyeColorTop": "#7c6742",
                "eyeColorBottom": "#cdb278",
                "eyeCatchlight": false,
                "noseColor": "#2c2420",
                "mouthColor": "#4d3e34",
                "whiskerColor": "rgba(78, 64, 50, 0.5)",
                "armColor": "#b8956e",
                "pawColor": "#ede6da",
                "accentColor": "#d9a86c",
                "accentSideColor": "#9a6d38",
                "spots": [
                    { "part": "head", "x": 0.0, "y": 0.44, "rx": 34, "ry": 15, "color": "#f2ece2", "opacity": 0.94 },
                    { "part": "head", "x": -0.74, "y": 0.20, "rx": 16, "ry": 18, "color": "#ded3c4", "opacity": 0.72 },
                    { "part": "head", "x": 0.74, "y": 0.20, "rx": 16, "ry": 18, "color": "#ded3c4", "opacity": 0.72 }
                ]
            },
            "myCalico": {
                "id": "my-calico",
                "name": "Custom Calico",
                "emoji": "🌸",
                "pattern": "calico",
                "furColor": "#fcfaf5",
                "outlineColor": "#4f4640",
                "maskColor": "#ea9446",
                "calicoPatchColor": "#3c3634",
                "earOuterColor": "#3c3634",
                "earInnerColor": "#f2bfc4",
                "tailColor": "#3c3634",
                "tailTipColor": "#ea9446",
                "eyeColorTop": "#5a8f3d",
                "eyeColorBottom": "#c9e87c",
                "eyeCatchlight": true,
                "noseColor": "#ef95a2",
                "blushColor": "#f498a8",
                "pawColor": "#fcfaf5",
                "accentColor": "#ffa6c1",
                "accentSideColor": "#cc6c8b"
            },
            "scottishFoldOddEye": {
                "id": "scottish-fold-odd-eye",
                "name": "Odd-eyed Fold",
                "emoji": "🤍",
                "pattern": "solid",
                "faceShape": "round",
                "headWidth": 1.10,
                "earShape": "folded",
                "earScale": 0.92,
                "eyeScale": 1.20,
                "eyeAspect": 1.08,
                "eyeOffsetY": 0.16,
                "pupilShape": "round",
                "pupilScale": 1.08,
                "furColor": "#fcfaf5",
                "outlineColor": "#5c544e",
                "earInnerColor": "#f4c8d0",
                "eyeColorTop": "#2c7be5",
                "eyeColorBottom": "#8ad4ff",
                "rightEyeColorTop": "#d9921c",
                "rightEyeColorBottom": "#ffe066",
                "eyeCatchlight": true,
                "noseShape": "small",
                "noseColor": "#f498a8",
                "mouthShape": "blep",
                "mouthColor": "#5c4d4a",
                "blushColor": "#f7a0b2",
                "blushAlways": true,
                "blushScale": 1.15,
                "accentColor": "#8ad4ff",
                "accentSideColor": "#4690d8"
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `cats.json` that can't be read shows no skins; saving over it would lose them for good.
    #[test]
    fn a_broken_cats_json_is_never_overwritten() {
        let path = std::env::temp_dir().join(format!("cattyping-broken-{}.json", std::process::id()));
        let skin = builtin_cats().remove(0);
        let _ = fs::remove_file(&path);
        save_cats_to(&path, std::slice::from_ref(&skin)).unwrap();
        assert_eq!(read_cats(&path).unwrap().len(), 1, "a first save makes the file");
        for broken in ["[{\"id\": \"mine\",", r##"[{"id":"mine","name":"Mine","furColor":"#111111","coat3dStyle":{"points":"yes"}}]"##] {
            fs::write(&path, broken).unwrap();
            let err = save_cats_to(&path, std::slice::from_ref(&skin)).unwrap_err();
            assert!(err.contains("cats.json"), "{err}");
            assert_eq!(fs::read_to_string(&path).unwrap(), broken);
        }
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn tail_bands_round_trips_as_camel_case() {
        let cat: CatSkinConfig =
            serde_json::from_value(serde_json::json!({ "id": "x", "name": "x", "furColor": "#9a9ca1", "tailBands": true })).unwrap();
        assert_eq!(cat.tail_bands, Some(true));
        assert_eq!(serde_json::to_value(&cat).unwrap()["tailBands"], serde_json::json!(true));
    }

    #[test]
    fn validates_colors_and_clamps_contour_fields() {
        let mut cat = builtin_cats().remove(0);
        cat.id = "tibetan-fox".to_string();
        cat.face_shape = Some("SQUARE".to_string());
        cat.ear_shape = Some("Floppy".to_string());
        cat.pupil_shape = Some("SLIT".to_string());
        cat.nose_shape = Some("Wide".to_string());
        cat.mouth_shape = Some("BLEP".to_string());
        cat.eyebrow_style = Some("Bold".to_string());
        cat.right_eye_color_top = Some("#2c7be5".to_string());
        cat.eyebrow_color = Some("#fff7e8".to_string());
        cat.head_width = Some(2.5);
        cat.jaw_squareness = Some(1.4);
        cat.ear_scale = Some(0.1);
        cat.ear_spacing = Some(2.0);
        cat.ear_tilt = Some(1.5);
        cat.eye_squint = Some(0.95);
        cat.eye_scale = Some(3.0);
        cat.eye_aspect = Some(0.1);
        cat.eye_spacing = Some(2.0);
        cat.eye_offset_y = Some(-5.0);
        cat.eye_tilt = Some(2.0);
        cat.pupil_scale = Some(0.1);
        cat.nose_scale = Some(3.0);
        cat.mouth_scale = Some(0.1);
        cat.whisker_length = Some(-1.0);
        cat.blush_scale = Some(4.0);
        cat.body_chubbiness = Some(2.0);
        cat.motion_style = Some(" LIVELY ".to_string());
        sanitize_and_validate_cat(&mut cat).expect("valid custom cat should pass");
        assert_eq!(cat.face_shape.as_deref(), Some("square"));
        assert_eq!(cat.ear_shape.as_deref(), Some("floppy"));
        assert_eq!(cat.pupil_shape.as_deref(), Some("slit"));
        assert_eq!(cat.nose_shape.as_deref(), Some("wide"));
        assert_eq!(cat.mouth_shape.as_deref(), Some("blep"));
        assert_eq!(cat.eyebrow_style.as_deref(), Some("thick"));
        assert_eq!(cat.head_width, Some(1.32));
        assert_eq!(cat.jaw_squareness, Some(1.0));
        assert_eq!(cat.ear_scale, Some(0.55));
        assert_eq!(cat.ear_spacing, Some(1.35));
        assert_eq!(cat.ear_tilt, Some(0.65));
        assert_eq!(cat.eye_squint, Some(0.75));
        assert_eq!(cat.eye_scale, Some(1.45));
        assert_eq!(cat.eye_aspect, Some(0.60));
        assert_eq!(cat.eye_spacing, Some(1.35));
        assert_eq!(cat.eye_offset_y, Some(-1.0));
        assert_eq!(cat.eye_tilt, Some(0.50));
        assert_eq!(cat.pupil_scale, Some(0.40));
        assert_eq!(cat.nose_scale, Some(1.80));
        assert_eq!(cat.mouth_scale, Some(0.55));
        assert_eq!(cat.whisker_length, Some(0.0));
        assert_eq!(cat.blush_scale, Some(1.60));
        assert_eq!(cat.body_chubbiness, Some(1.25));
        assert_eq!(cat.motion_style.as_deref(), Some("lively"));
        cat.motion_style = Some("wiggly".to_string());
        sanitize_and_validate_cat(&mut cat).expect("unknown motion style is dropped, not rejected");
        assert_eq!(cat.motion_style, None);

        cat.fur_color = "not-a-color".to_string();
        assert!(sanitize_and_validate_cat(&mut cat).is_err());
    }

    fn custom(id: &str, name: &str) -> CatSkinConfig {
        let mut cat = builtin_cats().remove(0);
        cat.id = id.to_string();
        cat.name = name.to_string();
        cat.builtin = false;
        cat
    }

    #[test]
    fn unique_name_suffixes() {
        let customs = [custom("custom", "Custom"), custom("custom-1", "custom (1)")];
        assert_eq!(unique_name("Custom", &customs, None), "Custom (2)");
        assert_eq!(unique_name(" Tiger ", &customs, None), "Tiger");
        assert_eq!(unique_name("CUSTOM", &customs, Some("custom")), "CUSTOM");
    }

    #[test]
    fn rename_to_own_name_keeps_it() {
        let mut customs = vec![custom("custom", "custom"), custom("tiger", "Tiger")];
        let renamed = rename_custom(&mut customs, "custom", " Custom ").unwrap();
        assert_eq!((renamed.id.as_str(), renamed.name.as_str()), ("custom", "Custom"));
        let renamed = rename_custom(&mut customs, "custom", "tiger").unwrap();
        assert_eq!((renamed.id.as_str(), renamed.name.as_str()), ("custom", "tiger (1)"));
        assert!(rename_custom(&mut customs, "custom", "  ").is_err());
        assert!(rename_custom(&mut customs, "custom", &"x".repeat(25)).is_err());
        assert!(rename_custom(&mut customs, "black", "Kuro").is_err());
    }

    #[test]
    fn unique_id_avoids_builtins_and_coats() {
        assert_eq!(unique_id("Black", &[]), "black-2");
        assert_eq!(unique_id("Tuxedo", &[]), "tuxedo-2");
        assert_eq!(unique_id("Skin", &[]), "skin-2");
        assert_eq!(unique_id("Orange", &[]), "orange-2");
        assert_eq!(unique_id("Tiger", &[custom("tiger", "x"), custom("tiger-2", "y")]), "tiger-3");
        let long = unique_id(&"a".repeat(50), &[custom(&"a".repeat(32), "x")]);
        assert_eq!(sanitize_cat_id(&long), long, "a reload keeps the id");
    }

    #[test]
    fn save_custom_names_new_skins_and_saves_over_in_place() {
        let mut customs = Vec::new();
        let mut cat = custom("", "");
        cat.fur_color = "#123456".to_string();
        let first = save_custom(&mut customs, cat.clone(), None).unwrap();
        let second = save_custom(&mut customs, cat.clone(), None).unwrap();
        assert_eq!((first.id.as_str(), first.name.as_str()), ("custom", "Custom"));
        assert_eq!((second.id.as_str(), second.name.as_str()), ("custom-1", "Custom (1)"));
        let mut named = cat.clone();
        named.id = "bengal-tiger".to_string();
        named.name = "Tiger".to_string();
        assert_eq!(save_custom(&mut customs, named, None).unwrap().id, "bengal-tiger");

        cat.fur_color = "#abcdef".to_string();
        let over = save_custom(&mut customs, cat, Some("custom")).unwrap();
        assert_eq!((over.id.as_str(), over.name.as_str()), ("custom", "Custom"));
        assert_eq!(customs.len(), 3);
        assert_eq!(customs[0].fur_color, "#abcdef");
    }

    #[test]
    fn delete_showing_custom_falls_back_to_tuxedo() {
        let mut customs = vec![custom("tiger", "Tiger")];
        let mut s = AppSettings { cat_breed: "tiger".to_string(), coat_3d: COAT_SKIN.to_string(), ..Default::default() };
        assert!(delete_custom(&mut customs, &mut s, "black").is_err());
        delete_custom(&mut customs, &mut s, "tiger").unwrap();
        assert!(customs.is_empty());
        assert_eq!((s.coat_3d.as_str(), s.cat_breed.as_str()), ("tuxedo", "black"));
    }

    #[test]
    fn migration_renames_builtin_override() {
        let mut customs = vec![custom("black", "My black"), custom("tiger", "Tiger")];
        let mut s = AppSettings { cat_breed: "black".to_string(), ..Default::default() };
        assert!(migrate(&mut customs, &mut s));
        assert_eq!((customs[0].id.as_str(), customs[0].name.as_str()), ("black-custom", "My black"));
        assert_eq!(s.cat_breed, "black-custom");
        assert!(!migrate(&mut customs, &mut s), "a second run changes nothing");
    }

    #[test]
    fn migration_gives_skins_with_old_chinese_names_english_ones() {
        let mut customs = vec![custom("black-custom", "小黑猫"), custom("black", "奶牛猫"), custom("mine", "Mine")];
        let mut s = AppSettings::default();
        assert!(migrate(&mut customs, &mut s));
        let names: Vec<(&str, &str)> = customs.iter().map(|c| (c.id.as_str(), c.name.as_str())).collect();
        assert_eq!(names, [("black-custom", "Black Cat (custom)"), ("black-custom-2", "Tuxedo (custom)"), ("mine", "Mine")]);
        assert!(!migrate(&mut customs, &mut s), "a second run changes nothing");
    }

    #[test]
    fn migration_keeps_the_name_tag_of_a_renamed_override() {
        let mut customs = vec![custom("black", "My black")];
        let mut s = AppSettings { cat_breed: "black".to_string(), ..Default::default() };
        let tag = crate::config::CatNameTagEntry { hidden: false, name: "Mochi".to_string(), material: "gold".to_string() };
        s.cat_name_tags.insert("black".to_string(), tag);
        assert!(migrate(&mut customs, &mut s));
        assert_eq!(s.cat_name_tags[crate::config::NAME_TAG_KEY].name, "Mochi");
        assert!(s.cat_name_tags.contains_key("black"), "other keys stay for the TS side");
    }

    #[test]
    fn migration_turns_coat_tweaks_into_skins() {
        let tweak = |ear: &str, eye: &str| Coat3dColors {
            ear_color: ear.to_string(),
            eye_color: eye.to_string(),
            ..Default::default()
        };
        let mut customs = Vec::new();
        let mut s = AppSettings { coat_3d: "orange".to_string(), ..Default::default() };
        s.coat_3d_colors.insert("orange".to_string(), tweak("#111111", ""));
        s.coat_3d_colors.insert("tabby".to_string(), tweak("", "#222222"));
        assert!(migrate(&mut customs, &mut s));
        let names: Vec<&str> = customs.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Orange tabby (custom)", "Brown tabby (custom)"]);
        let orange = &customs[0];
        assert_eq!(orange.coat3d.as_deref(), Some("orange"));
        assert_eq!(orange.coat3d_colors, Some(tweak("#111111", "")));
        assert_eq!(customs[1].coat3d_colors, Some(tweak("", "#222222")));
        assert!(customs.iter().all(|c| !c.builtin && c.emoji.is_none()));
        assert_eq!((s.coat_3d.as_str(), s.cat_breed.as_str()), (COAT_SKIN, orange.id.as_str()));
        assert!(s.coat_3d_colors.is_empty());
        let mut again = customs.clone();
        sanitize_and_validate_cat(&mut again[0]).expect("a migrated skin is valid");
        assert!(!migrate(&mut customs, &mut s), "a second run changes nothing");
    }

    #[test]
    fn old_cats_json_without_new_fields_loads() {
        let old = r##"[{ "id": "tiger", "name": "Tiger", "furColor": "#f49235" }]"##;
        let cats: Vec<CatSkinConfig> = serde_json::from_str(old).unwrap();
        assert_eq!((cats[0].coat3d.as_ref(), cats[0].coat3d_colors.as_ref()), (None, None));
        let saved = serde_json::to_value(&cats[0]).unwrap();
        assert!(saved.get("coat3d").is_none() && saved.get("coat3dColors").is_none());

        let mut cat = cats[0].clone();
        cat.coat3d = Some("Black-Gold".to_string());
        cat.coat3d_colors = Some(Coat3dColors { eye_color: "#ABC".to_string(), ..Default::default() });
        sanitize_and_validate_cat(&mut cat).unwrap();
        assert_eq!(cat.coat3d.as_deref(), Some("black-green"));
        let saved = serde_json::to_value(&cat).unwrap();
        assert_eq!(saved["coat3d"], "black-green");
        assert_eq!(saved["coat3dColors"]["eyeColor"], "#aabbcc");
        cat.coat3d = Some("dragon".to_string());
        assert!(sanitize_and_validate_cat(&mut cat).is_err());
        cat.coat3d = None;
        sanitize_and_validate_cat(&mut cat).unwrap();
        assert!(cat.coat3d_colors.is_some(), "a drawn skin keeps its tweaks");
    }

    fn layers(v: serde_json::Value) -> CoatLayers {
        serde_json::from_value(v).unwrap()
    }

    #[test]
    fn unknown_layers_are_refused() {
        let mut cat = custom("mine", "Mine");
        cat.coat3d_style = Some(layers(serde_json::json!({ "marking": "zebra" })));
        let err = sanitize_and_validate_cat(&mut cat).unwrap_err();
        assert!(err.contains("zebra") && err.contains("mackerel") && err.contains("calico"), "{err}");
        cat.coat3d_style = Some(layers(serde_json::json!({ "marking": "ticked", "markingOpacity": 7.0 })));
        sanitize_and_validate_cat(&mut cat).unwrap();
        assert_eq!(serde_json::to_value(&cat).unwrap()["coat3dStyle"], serde_json::json!({ "marking": "ticked", "markingOpacity": 1.0 }));
        cat.coat3d_style = Some(CoatLayers::default());
        sanitize_and_validate_cat(&mut cat).unwrap();
        assert!(serde_json::to_value(&cat).unwrap().get("coat3dStyle").is_none(), "an empty style is not saved");
    }

    #[test]
    fn layer_changes_merge_onto_the_old_ones() {
        let old = layers(serde_json::json!({ "marking": "classic", "chest": "cow" }));
        let change = |v: serde_json::Value| merge_layers(&old, v.as_object().unwrap());
        assert_eq!(change(serde_json::json!({ "chest": null, "points": true })).unwrap(), layers(serde_json::json!({ "marking": "classic", "points": true })));
        for bad in [serde_json::json!({ "stripes": true }), serde_json::json!({ "face": "mask" }), serde_json::json!({ "points": "yes" }), serde_json::json!({ "markingOpacity": "half" })] {
            assert!(change(bad.clone()).is_err(), "{bad}");
        }
    }

    #[test]
    fn an_old_cats_json_loads_unchanged() {
        let mut old = custom("mine", "Mine");
        old.coat3d = Some("orange".to_string());
        old.coat3d_colors = Some(Coat3dColors { eye_color: "#aabbcc".to_string(), ..Default::default() });
        let saved = serde_json::to_value(&old).unwrap();
        assert!(saved.get("coat3dStyle").is_none());
        assert_eq!(saved["coat3dColors"], serde_json::json!({ "eyeColor": "#aabbcc" }));
        let mut cat: CatSkinConfig = serde_json::from_value(saved.clone()).unwrap();
        sanitize_and_validate_cat(&mut cat).unwrap();
        assert_eq!(serde_json::to_value(&cat).unwrap(), saved);
    }

    #[test]
    fn a_new_base_coat_clears_tweaks() {
        let mut cat = custom("mine", "Mine");
        cat.coat3d = Some("orange".to_string());
        cat.coat3d_colors = Some(Coat3dColors { tail_color: "#111111".to_string(), ..Default::default() });
        cat.coat3d_style = Some(layers(serde_json::json!({ "chest": "cow" })));
        let patch = |v: serde_json::Value| apply_patch(&cat, v.as_object().unwrap()).unwrap();
        for moved in [patch(serde_json::json!({ "coat3d": "white" })), patch(serde_json::json!({ "coat3d": null }))] {
            assert_eq!((moved.coat3d_colors, moved.coat3d_style), (None, None));
        }
        let moved = patch(serde_json::json!({ "coat3d": "white", "coat3dColors": { "eyeColor": "#222222" } }));
        assert_eq!(moved.coat3d_colors.unwrap().eye_color, "#222222");
        assert_eq!(moved.coat3d_style, None);
        let same = patch(serde_json::json!({ "coat3d": "Orange", "name": "Other" }));
        assert_eq!((same.coat3d_colors, same.coat3d_style), (cat.coat3d_colors.clone(), cat.coat3d_style.clone()));
        assert!(apply_patch(&cat, serde_json::json!({ "coat3dStyle": { "stripes": 1 } }).as_object().unwrap()).is_err());
    }

    #[test]
    fn drawn_colours_under_tweaks_are_refused() {
        let mut cat = custom("mine", "Mine");
        cat.coat3d_colors = Some(Coat3dColors { body_color: "#111111".to_string(), ..Default::default() });
        for patch in [serde_json::json!({ "furColor": "#222222" }), serde_json::json!({ "pattern": "tabby" })] {
            let err = apply_patch(&cat, patch.as_object().unwrap()).unwrap_err();
            assert!(err.contains("coat3dColors") && err.contains("coat3dStyle") && err.contains("null"), "{err}");
        }
        let clear = serde_json::json!({ "furColor": "#222222", "coat3dColors": null, "coat3dStyle": null });
        assert_eq!(apply_patch(&cat, clear.as_object().unwrap()).unwrap().fur_color, "#222222");
        cat.coat3d_colors = None;
        assert!(apply_patch(&cat, serde_json::json!({ "furColor": "#222222" }).as_object().unwrap()).is_ok());
    }
}
