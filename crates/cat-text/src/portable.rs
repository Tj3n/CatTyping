//! Outside macOS: the system's font files, read with fontdb and ttf-parser and resolved the way Chromium (WebView2)
//! does on Windows. Also built into the macOS tests, which compare it with CoreText on fonts both systems have.
use crate::{FontSpec, Seg, TextLine};
use fontdb::{Database, Family, Query, Style, Weight, ID};
use std::cell::OnceCell;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use ttf_parser::GlyphId;

/// Where a character the listed families lack goes next, in order: Windows' UI, CJK and symbol faces.
const FALLBACK: [&str; 7] =
    ["Segoe UI", "Microsoft YaHei UI", "Microsoft YaHei", "Yu Gothic UI", "Malgun Gothic", "Segoe UI Symbol", "Segoe UI Emoji"];

/// The installed fonts, enumerated once per process on first use.
fn db() -> &'static Mutex<Database> {
    static DB: OnceLock<Mutex<Database>> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = Database::new();
        db.load_system_fonts();
        Mutex::new(db)
    })
}

/// A CSS family as Chromium on Windows takes it: generic families and system-ui as installed ones, None for the
/// ui-* families it does not support.
fn family_name(css: &str) -> Option<&str> {
    Some(match css.to_ascii_lowercase().as_str() {
        "sans-serif" => "Arial",
        "serif" => "Times New Roman",
        "monospace" => "Consolas",
        "cursive" => "Comic Sans MS",
        "fantasy" => "Impact",
        "system-ui" | "-apple-system" | "blinkmacsystemfont" => "Segoe UI",
        "ui-rounded" | "ui-serif" | "ui-sans-serif" | "ui-monospace" => return None,
        _ => css,
    })
}

/// The face CSS font matching picks from an installed family for the weight and style; None when not installed.
// shortcut: no synthetic bold or italic and variable fonts at their default instance (DirectWrite simulates
// a missing bold or italic face and Chromium sets wght); upgrade if a listed family lacks the face it asks for.
fn find(db: &Database, family: &str, spec: &FontSpec) -> Option<ID> {
    // fontdb compares family names exactly; Windows ignores case.
    let (name, _) = db.faces().flat_map(|f| &f.families).find(|(n, _)| n.eq_ignore_ascii_case(family))?;
    let style = if spec.italic { Style::Italic } else { Style::Normal };
    db.query(&Query { families: &[Family::Name(name)], weight: Weight(spec.weight), style, ..Query::default() })
}

/// A face in a memory-mapped font file (shared with the database, never copied to the heap).
struct Face {
    data: Arc<dyn AsRef<[u8]> + Send + Sync>,
    index: u32,
}

impl Face {
    fn parse(&self) -> Option<ttf_parser::Face<'_>> {
        ttf_parser::Face::parse((*self.data).as_ref(), self.index).ok()
    }
}

pub struct Font {
    size: f64,
    name: String,
    /// The primary face, then the per-character fallbacks in order; empty when the system has no fonts.
    faces: Vec<Face>,
}

impl Font {
    pub fn resolve(spec: &FontSpec) -> Font {
        let mut db = db().lock().unwrap_or_else(PoisonError::into_inner);
        let mut ids: Vec<ID> = spec.families.iter().filter_map(|f| find(&db, family_name(f)?, spec)).collect();
        if ids.is_empty() {
            // Nothing listed is installed: sans-serif.
            ids.extend(find(&db, "Arial", spec));
        }
        ids.extend(FALLBACK.iter().filter_map(|f| find(&db, f, spec)));
        let mut font = Font { size: spec.size, name: "none".into(), faces: Vec::new() };
        for (i, &id) in ids.iter().enumerate() {
            if ids[..i].contains(&id) {
                continue;
            }
            // SAFETY: the file is mapped, as DirectWrite maps it; one changed on disk while mapped could crash us.
            if let Some((data, index)) = unsafe { db.make_shared_face_data(id) } {
                if font.faces.is_empty() {
                    font.name = db.face(id).map_or_else(String::new, |f| f.post_script_name.clone());
                }
                font.faces.push(Face { data, index });
            }
        }
        font
    }

    pub fn name(&self) -> String {
        self.name.clone()
    }

    /// Calls `f` with each character's face, glyph, pen x and scale (px per font unit), and returns the advance
    /// width. A character goes to the first face that has it, else to the primary's .notdef.
    // shortcut: no kerning or shaping (HarfBuzz in Chromium); upgrade if name tags look off
    fn glyphs(&self, text: &str, mut f: impl FnMut(&ttf_parser::Face, GlyphId, f64, f64)) -> f64 {
        if self.faces.is_empty() {
            // No fonts at all: a fixed 0.55 em advance and no glyphs.
            return self.size * 0.55 * text.chars().count() as f64;
        }
        let parsed: Vec<OnceCell<Option<ttf_parser::Face>>> = self.faces.iter().map(|_| OnceCell::new()).collect();
        let face = |i: usize| parsed[i].get_or_init(|| self.faces[i].parse()).as_ref();
        let mut x = 0.0;
        for c in text.chars() {
            let hit = (0..self.faces.len()).find_map(|i| face(i).and_then(|fc| Some((fc, fc.glyph_index(c)?))));
            if let Some((fc, g)) = hit.or_else(|| Some((face(0)?, GlyphId(0)))) {
                let scale = self.size / fc.units_per_em() as f64;
                f(fc, g, x, scale);
                x += fc.glyph_hor_advance(g).unwrap_or(0) as f64 * scale;
            }
        }
        x
    }

    pub fn measure(&self, text: &str) -> f64 {
        self.glyphs(text, |_, _, _, _| {})
    }

    pub fn line(&self, text: &str) -> TextLine {
        let mut outline = Vec::new();
        let width = self.glyphs(text, |face, g, x, scale| {
            face.outline_glyph(g, &mut Pen { segs: &mut outline, x, scale });
        });
        let (ascent, descent, middle) = match self.faces.first().and_then(Face::parse) {
            Some(face) => metrics(&face, self.size),
            None => (self.size * 0.8, self.size * 0.2, self.size * 0.3),
        };
        TextLine { width, ascent, descent, middle, outline }
    }
}

/// Ascent, descent and the "middle" baseline in px. Ascent and descent as Skia's DirectWrite typeface reports
/// them: OS/2's Windows metrics, its typographic ones when USE_TYPO_METRICS is set, hhea without an OS/2 table.
/// Middle as Blink puts it on any OS (unlike WebKit's (ascent - descent) / 2): the em box's middle, from OS/2's
/// typographic ascender and descender scaled to sum to the font size, in LayoutUnits (1/64 px).
fn metrics(face: &ttf_parser::Face, size: f64) -> (f64, f64, f64) {
    let (os2, hhea) = (face.tables().os2, face.tables().hhea);
    let (a, d) = match os2 {
        Some(t) if t.use_typographic_metrics() => (t.typographic_ascender(), t.typographic_descender()),
        Some(t) => (t.windows_ascender(), t.windows_descender()),
        None => (hhea.ascender, hhea.descender),
    };
    let scale = size / face.units_per_em() as f64;
    let (ascent, descent) = (a as f64 * scale, -(d as f64) * scale);
    let unit = |v: f64| (v * 64.0).round() / 64.0;
    let em = |a: f64, d: f64| {
        (a >= 0.0 && a + d > 0.0 && a <= a + d).then(|| {
            let up = unit(a * size / (a + d));
            (up - (unit(size) - up)) / 2.0
        })
    };
    let typo = os2.and_then(|t| em(t.typographic_ascender() as f64, -(t.typographic_descender() as f64)));
    let middle = typo.or_else(|| em(ascent, descent)).unwrap_or((ascent - descent) / 2.0);
    (ascent, descent, middle)
}

/// A glyph's outline (font units, y up) as Segs in px, y down, at the pen.
struct Pen<'a> {
    segs: &'a mut Vec<Seg>,
    x: f64,
    scale: f64,
}

impl Pen<'_> {
    fn pt(&self, x: f32, y: f32) -> (f64, f64) {
        (self.x + x as f64 * self.scale, -(y as f64) * self.scale)
    }
}

impl ttf_parser::OutlineBuilder for Pen<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.pt(x, y);
        self.segs.push(Seg::Move(x, y));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.pt(x, y);
        self.segs.push(Seg::Line(x, y));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let ((a, b), (x, y)) = (self.pt(x1, y1), self.pt(x, y));
        self.segs.push(Seg::Quad(a, b, x, y));
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let ((a, b), (c, d), (x, y)) = (self.pt(x1, y1), self.pt(x2, y2), self.pt(x, y));
        self.segs.push(Seg::Cubic(a, b, c, d, x, y));
    }
    fn close(&mut self) {
        self.segs.push(Seg::Close);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn font(css: &str) -> Font {
        Font::resolve(&FontSpec::parse(css).unwrap())
    }

    /// Strings without kerning pairs in Arial, so CoreText's kerned widths are plain advance sums too.
    #[cfg(target_os = "macos")]
    #[test]
    fn portable_measures_as_coretext_without_kerning() {
        for css in ["16px Arial", "700 23.5px Arial", "12px arial"] {
            let (portable, mac) = (font(css), crate::mac::Font::resolve(&FontSpec::parse(css).unwrap()));
            assert_eq!(portable.name(), mac.name(), "{css}");
            for text in ["Hello", "minimum", "12345", "cat dog"] {
                let (got, want) = (portable.measure(text), mac.measure(text));
                println!("{css} {text:?}: {got} vs CoreText {want}");
                assert!((got - want).abs() < 0.01, "{css} {text:?}: {got} vs CoreText {want}");
            }
        }
    }

    #[test]
    fn portable_falls_back_per_character() {
        // Arial lacks CJK; the next listed family has it (Windows' own fallback faces are not on macOS).
        let f = font("700 12px Arial, 'Hiragino Sans', 'Microsoft YaHei UI', sans-serif");
        let line = f.line("奥利奥");
        println!("{} {:?} width {} segs {}", f.name(), "奥利奥", line.width, line.outline.len());
        assert!(line.width > 0.0 && !line.outline.is_empty(), "{line:?}");
        // The fallback face's full-width advances, not the primary's .notdef.
        assert!((line.width - 36.0).abs() < 0.5, "{}", line.width);
        assert_eq!(f.measure("奥利奥"), line.width);
    }

    #[test]
    fn portable_unknown_families_take_sans_serif() {
        let f = font("14px 'No Such Font', ui-rounded");
        assert_eq!(f.name(), font("14px sans-serif").name());
        assert_ne!(f.name(), "none");
        assert!(!f.line("Kuro").outline.is_empty());
    }

    #[test]
    fn portable_line_has_metrics_and_an_outline_above_the_baseline() {
        let line = font("62px sans-serif").line("A");
        println!("ascent {} descent {} middle {} segs {}", line.ascent, line.descent, line.middle, line.outline.len());
        assert!(line.ascent > 0.0 && line.descent > 0.0 && line.outline.len() > 5, "{line:?}");
        let ys: Vec<f64> = line.outline.iter().filter_map(|s| match *s {
            Seg::Move(_, y) | Seg::Line(_, y) | Seg::Quad(_, _, _, y) | Seg::Cubic(_, _, _, _, _, y) => Some(y),
            Seg::Close => None,
        }).collect();
        assert!(ys.iter().all(|&y| y <= 1e-9) && ys.iter().any(|&y| y < -40.0), "{ys:?}");
        // Chrome's measureText (textBaseline "middle", alphabeticBaseline) for Arial at 62 and 12 px.
        assert_eq!(line.middle, 17.09375);
        assert_eq!(font("700 12px Arial").line("A").middle, 3.3125);
    }
}
