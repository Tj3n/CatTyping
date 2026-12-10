//! CSS colours as the painters write them: #rgb, #rrggbb, #rrggbbaa, rgb()/rgba() and a few names.

/// sRGB red, green, blue, alpha in 0..1, or None for a string the canvas would ignore.
pub fn parse_color(s: &str) -> Option<[f64; 4]> {
    let s = s.trim().to_ascii_lowercase();
    if let Some(hex) = s.strip_prefix('#') {
        let v: Vec<u8> = hex.chars().map(|c| c.to_digit(16).map(|d| d as u8)).collect::<Option<_>>()?;
        let pair = |i: usize| (v[i] * 16 + v[i + 1]) as f64 / 255.0;
        let one = |i: usize| (v[i] * 17) as f64 / 255.0;
        return match v.len() {
            3 => Some([one(0), one(1), one(2), 1.0]),
            4 => Some([one(0), one(1), one(2), one(3)]),
            6 => Some([pair(0), pair(2), pair(4), 1.0]),
            8 => Some([pair(0), pair(2), pair(4), pair(6)]),
            _ => None,
        };
    }
    if let Some(body) = s.strip_prefix("rgba(").or_else(|| s.strip_prefix("rgb(")) {
        let parts: Vec<f64> = body.strip_suffix(')')?.split(',').map(|p| p.trim().parse().ok()).collect::<Option<_>>()?;
        let c = |i: usize| (parts[i].clamp(0.0, 255.0)).round() / 255.0;
        return match parts.len() {
            3 => Some([c(0), c(1), c(2), 1.0]),
            4 => Some([c(0), c(1), c(2), parts[3].clamp(0.0, 1.0)]),
            _ => None,
        };
    }
    match s.as_str() {
        "transparent" => Some([0.0; 4]),
        "black" => Some([0.0, 0.0, 0.0, 1.0]),
        "white" => Some([1.0; 4]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::parse_color;

    #[test]
    fn parses_the_painters_colours() {
        assert_eq!(parse_color("#ff0000"), Some([1.0, 0.0, 0.0, 1.0]));
        assert_eq!(parse_color("#f00"), Some([1.0, 0.0, 0.0, 1.0]));
        assert_eq!(parse_color("rgba(0,0,0,0.26)"), Some([0.0, 0.0, 0.0, 0.26]));
        assert_eq!(parse_color("rgba(255, 255, 255, 0.84)"), Some([1.0, 1.0, 1.0, 0.84]));
        assert_eq!(parse_color(""), None);
    }
}
