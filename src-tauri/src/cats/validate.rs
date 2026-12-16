//! Checks a skin's values and brings them into range.

use super::{default_eye_top, sanitize_cat_id, CatSkinConfig};
use crate::config::Coat3dColors;
use cat_core::looks::CoatLayers;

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
