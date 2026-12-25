//! Text for the canvas painters (plus/docs/wgpu-port.md P2.3). A CSS font string (ctx.font) resolves to a system font
//! the way the app's webview does, so measureText widths and glyphs match the JS painters' (no bundled fonts).
//! macOS asks CoreText, which WebKit uses: the first installed family of the list, `ui-rounded` / `system-ui` as
//! the system font, a variable font at its regular face with `wght` set, any other at the face its weight picks.
//! Windows (any other OS) reads the font files with fontdb and ttf-parser as Chromium in WebView2 resolves them:
//! the first installed family, generic families and `system-ui` as Windows' (Arial, Segoe UI, ...), `ui-rounded`
//! skipped, a character the face lacks from the next listed family or Windows' fallback faces.
use cat_canvas::TextMeasure;
use std::cell::RefCell;
use std::collections::HashMap;

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
use mac as os;
#[cfg(any(not(target_os = "macos"), test))]
mod portable;
#[cfg(not(target_os = "macos"))]
use portable as os;

/// ctx.font parsed: "[italic] [weight] <size>px <family>, <family>, ...".
#[derive(Clone, Debug, PartialEq)]
pub struct FontSpec {
    pub italic: bool,
    pub weight: u16,
    pub size: f64,
    pub families: Vec<String>,
}

impl FontSpec {
    pub fn parse(css: &str) -> Option<FontSpec> {
        let (mut italic, mut weight) = (false, 400);
        let mut rest = css.trim();
        loop {
            let (word, tail) = rest.split_once(char::is_whitespace)?;
            if let Some(px) = word.strip_suffix("px") {
                let families = tail.split(',').map(|f| f.trim().trim_matches(|c| c == '"' || c == '\'').to_string());
                return Some(FontSpec { italic, weight, size: px.parse().ok()?, families: families.filter(|f| !f.is_empty()).collect() });
            }
            match word {
                "italic" | "oblique" => italic = true,
                "bold" => weight = 700,
                "normal" => {}
                w => weight = w.parse().ok()?,
            }
            rest = tail.trim_start();
        }
    }
}

/// One path segment in CSS px, y down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Move(f64, f64),
    Line(f64, f64),
    Quad(f64, f64, f64, f64),
    Cubic(f64, f64, f64, f64, f64, f64),
    Close,
}

/// A laid-out line of text: its advance width, the primary font's ascent and descent, and the glyph outlines with
/// the pen starting at (0, 0) on the alphabetic baseline.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextLine {
    pub width: f64,
    pub ascent: f64,
    pub descent: f64,
    /// textBaseline "middle": how far below the anchor the baseline sits.
    pub middle: f64,
    pub outline: Vec<Seg>,
}

/// The system's fonts, resolved once per CSS font string.
#[derive(Default)]
pub struct Fonts {
    cache: RefCell<HashMap<String, os::Font>>,
}

impl Fonts {
    pub fn new() -> Fonts {
        Fonts::default()
    }

    fn with<R>(&self, css: &str, f: impl FnOnce(&os::Font) -> R) -> R {
        let mut cache = self.cache.borrow_mut();
        let font = cache.entry(css.to_string()).or_insert_with(|| {
            // An unparsable font string leaves ctx.font as it was; the painters never set one, so fall back to the default.
            let spec = FontSpec::parse(css).or_else(|| FontSpec::parse("10px sans-serif")).unwrap();
            os::Font::resolve(&spec)
        });
        f(font)
    }

    /// measureText(text).width.
    pub fn measure(&self, css: &str, text: &str) -> f64 {
        self.with(css, |f| f.measure(text))
    }

    pub fn line(&self, css: &str, text: &str) -> TextLine {
        self.with(css, |f| f.line(text))
    }

    /// macOS: the line's glyph runs (font, glyphs, positions with y up from the baseline) for drawing them with
    /// CoreText; returns the line's metrics (no outline).
    #[cfg(target_os = "macos")]
    pub fn glyph_runs(&self, css: &str, text: &str, f: &mut mac::RunSink) -> TextLine {
        self.with(css, |font| font.runs(text, f))
    }

    /// The face the string resolved to (PostScript name), for reports and tests.
    pub fn face_name(&self, css: &str) -> String {
        self.with(css, |f| f.name())
    }
}

impl TextMeasure for Fonts {
    fn measure_text(&self, font: &str, text: &str) -> f64 {
        self.measure(font, text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_painters_font_strings() {
        let s = FontSpec::parse("700 62px ui-rounded, 'SF Pro Rounded', system-ui, sans-serif").unwrap();
        assert_eq!((s.weight, s.size, s.families.len()), (700, 62.0, 4));
        assert_eq!(s.families[1], "SF Pro Rounded");
        let s = FontSpec::parse("italic bold 10.5px \"PingFang SC\", serif").unwrap();
        assert_eq!((s.italic, s.weight, s.size), (true, 700, 10.5));
        assert_eq!(s.families, ["PingFang SC", "serif"]);
    }

    /// Widths WebKit gave for the same strings (scripts/parity/canvas, case metrics).
    #[cfg(target_os = "macos")]
    #[test]
    fn measures_as_webkit_does() {
        let f = Fonts::new();
        let cases = [
            ("700 62px ui-rounded, 'SF Pro Rounded', system-ui, sans-serif", "AVATAR To", 306.0341796875),
            ("700 40px ui-rounded, system-ui, sans-serif", "⌫", 41.455078125),
            ("700 12px \"PingFang SC\", \"Microsoft YaHei UI\", system-ui, sans-serif", "奥利奥", 36.75600051879883),
            ("700 12px \"PingFang SC\", system-ui, sans-serif", "Kuro", 28.761428833007812),
            ("700 12px \"Consolas\", \"JetBrains Mono\", \"Courier New\", monospace", "space", 36.005859375),
            ("700 12px \"Noto Serif SC\", \"Songti SC\", Georgia, serif", "Kuro", 25.607999801635742),
        ];
        for (font, text, want) in cases {
            let got = f.measure(font, text);
            assert!((got - want).abs() < 1e-3, "{font} {text:?}: {got} vs WebKit {want} ({})", f.face_name(font));
        }
        let line = f.line(cases[0].0, "A");
        assert!(line.ascent > 50.0 && line.descent > 5.0 && line.outline.len() > 5, "{line:?}");
    }

    /// K102: the key chips' font is the system font's monospaced design at its semibold weight, as WebKit takes
    /// ui-monospace: every glyph as wide as the next.
    #[cfg(target_os = "macos")]
    #[test]
    fn ui_monospace_is_the_system_mono() {
        let f = Fonts::new();
        let font = "600 11px ui-monospace, SFMono-Regular, Menlo, Consolas, monospace";
        let name = f.face_name(font);
        assert!(name.contains("Mono") && name.contains("Semibold"), "{name}");
        assert!((f.measure(font, "W") - f.measure(font, "i")).abs() < 1e-9, "{name}");
    }
}
