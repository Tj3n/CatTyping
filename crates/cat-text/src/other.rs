//! Outside macOS: no system font backend yet.
// shortcut: a fixed 0.55 em advance and no glyphs; Windows needs DirectWrite (what WebView2 uses) before its
// labels and name tag can match the JS.
use crate::{FontSpec, TextLine};

pub struct Font {
    size: f64,
}

impl Font {
    pub fn resolve(spec: &FontSpec) -> Font {
        Font { size: spec.size }
    }

    pub fn name(&self) -> String {
        "none".into()
    }

    pub fn measure(&self, text: &str) -> f64 {
        self.size * 0.55 * text.chars().count() as f64
    }

    pub fn line(&self, text: &str) -> TextLine {
        let (ascent, descent) = (self.size * 0.8, self.size * 0.2);
        TextLine { width: self.measure(text), ascent, descent, middle: (ascent - descent) / 2.0, outline: Vec::new() }
    }
}
