//! What both backends share: the canvas's transform maths and WebKit's rules for arc angles and text placement.
use std::f64::consts::TAU;

/// A canvas transform [a, b, c, d, e, f], as setTransform takes it.
pub(crate) type M = [f64; 6];
pub(crate) const ID: M = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

pub(crate) fn mul(m: &M, n: &M) -> M {
    [
        m[0] * n[0] + m[2] * n[1],
        m[1] * n[0] + m[3] * n[1],
        m[0] * n[2] + m[2] * n[3],
        m[1] * n[2] + m[3] * n[3],
        m[0] * n[4] + m[2] * n[5] + m[4],
        m[1] * n[4] + m[3] * n[5] + m[5],
    ]
}

pub(crate) fn invert(m: &M) -> Option<M> {
    let det = m[0] * m[3] - m[1] * m[2];
    if det == 0.0 || !det.is_finite() {
        return None;
    }
    let (a, b, c, d) = (m[3] / det, -m[1] / det, -m[2] / det, m[0] / det);
    Some([a, b, c, d, -(a * m[4] + c * m[5]), -(b * m[4] + d * m[5])])
}

/// WebKit's adjustEndAngle: a sweep of a full turn or more draws one full circle, else the end wraps to the side
/// the direction asks for.
pub(crate) fn end_angle(start: f64, end: f64, ccw: bool) -> f64 {
    if !ccw && end - start >= TAU {
        start + TAU
    } else if ccw && start - end >= TAU {
        start - TAU
    } else if !ccw && start > end {
        start + (TAU - (start - end) % TAU)
    } else if ccw && start < end {
        start - (TAU - (end - start) % TAU)
    } else {
        end
    }
}

/// textAlign and textBaseline as offsets from the anchor, from the primary font's ascent and descent as WebKit
/// takes them.
pub(crate) fn align(align: &str, baseline: &str, l: &cat_text::TextLine) -> (f64, f64) {
    let (width, ascent, descent) = (l.width, l.ascent, l.descent);
    let dx = match align {
        "center" => -width / 2.0,
        "right" | "end" => -width,
        _ => 0.0,
    };
    let dy = match baseline {
        "top" | "hanging" => ascent,
        "middle" => l.middle,
        "bottom" | "ideographic" => -descent,
        _ => 0.0,
    };
    (dx, dy)
}

/// Premultiplied RGBA as getImageData / toDataURL give it: straight RGBA.
pub(crate) fn straight(premultiplied: &[u8]) -> Vec<u8> {
    let mut out = premultiplied.to_vec();
    for p in out.as_chunks_mut::<4>().0 {
        let a = p[3] as u32;
        if a != 0 && a != 255 {
            for c in &mut p[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sweep_past_a_full_turn_draws_one_circle() {
        assert_eq!(end_angle(0.0, 7.0, false), TAU);
    }
}
