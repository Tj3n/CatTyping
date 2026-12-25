//! CoreText: the fonts WebKit itself resolves on macOS (checked against WebKit's measureText in lib.rs's tests).
use crate::{FontSpec, Seg, TextLine};
use objc2_core_foundation::{CFAttributedString, CFDictionary, CFNumber, CFRange, CFRetained, CFString, CFType, CGFloat, CGPoint};
use objc2_core_graphics::{CGPath, CGPathElement, CGPathElementType};
use objc2_core_text::{
    kCTFontAttributeName, kCTFontFamilyNameAttribute, kCTFontTraitsAttribute, kCTFontVariationAttribute, kCTFontWeightTrait, CTFont,
    CTFontDescriptor, CTFontUIFontType, CTLine, CTRun,
};
use std::ffi::c_void;
use std::ptr::{self, NonNull};

/// 'wght' as a variation axis identifier.
const WGHT: i64 = 0x7767_6874;
/// The system font's design trait (NSFontDescriptor.SystemDesign.rounded / .monospaced in AppKit).
const DESIGN_TRAIT: &str = "NSCTFontUIFontDesignTrait";
const DESIGN_ROUNDED: &str = "NSCTFontUIFontDesignRounded";
const DESIGN_MONOSPACED: &str = "NSCTFontUIFontDesignMonospaced";

/// What `runs` calls per glyph run: its font, glyphs and positions.
pub type RunSink<'a> = dyn FnMut(&CTFont, &[u16], &[CGPoint]) + 'a;

pub struct Font {
    font: CFRetained<CTFont>,
    /// The system UI font (ui-rounded, ui-monospace, system-ui).
    system: bool,
}

// SAFETY: Apple documents CoreText's font objects (CTFont, CTFontDescriptor) as thread-safe; Fonts moves to the
// render thread with its renderer and is used there only (it is not Sync).
unsafe impl Send for Font {}

/// CSS weight to CoreText's weight trait (NSFontWeight's values).
fn weight_trait(w: u16) -> f64 {
    match w {
        0..=150 => -0.8,
        151..=250 => -0.6,
        251..=350 => -0.4,
        351..=450 => 0.0,
        451..=550 => 0.23,
        551..=650 => 0.3,
        651..=750 => 0.4,
        751..=850 => 0.56,
        _ => 0.62,
    }
}

fn dict(keys: &[&CFString], values: &[&CFType]) -> CFRetained<CFDictionary<CFString, CFType>> {
    CFDictionary::from_slices(keys, values)
}

fn traits(weight: u16, design: Option<&str>) -> CFRetained<CFDictionary<CFString, CFType>> {
    let w = CFNumber::new_f64(weight_trait(weight));
    let design_key = CFString::from_str(DESIGN_TRAIT);
    // SAFETY: CoreText's attribute keys are immutable statics.
    let weight_key = unsafe { kCTFontWeightTrait };
    match design {
        Some(design) => dict(&[weight_key, &design_key], &[&w, &CFString::from_str(design)]),
        None => dict(&[weight_key], &[&w]),
    }
}

/// The system UI font (system-ui), or one of its designs (ui-rounded, ui-monospace), at the weight.
fn system(spec: &FontSpec, design: Option<&str>) -> CFRetained<CTFont> {
    let size = spec.size as CGFloat;
    // SAFETY: plain CoreText calls on owned values; the UI font always exists.
    unsafe {
        let ui = CTFont::new_ui_font_for_language(CTFontUIFontType::System, size, None).unwrap();
        let t = traits(spec.weight, design);
        let attrs = dict(&[kCTFontTraitsAttribute], &[&t]);
        let d = ui.font_descriptor().copy_with_attributes(attrs.as_opaque());
        CTFont::with_font_descriptor(&d, size, ptr::null())
    }
}

/// An installed family at the weight, or None when the family is not installed.
fn named(family: &str, spec: &FontSpec) -> Option<CFRetained<CTFont>> {
    let size = spec.size as CGFloat;
    let name = CFString::from_str(family);
    // SAFETY: plain CoreText calls on owned values.
    unsafe {
        let attrs = dict(&[kCTFontFamilyNameAttribute], &[&name]);
        let regular = CTFont::with_font_descriptor(&CTFontDescriptor::with_attributes(attrs.as_opaque()), size, ptr::null());
        // CoreText substitutes a font for a family it lacks.
        if !regular.family_name().to_string().eq_ignore_ascii_case(family) {
            return None;
        }
        let variable = regular.variation_axes().is_some_and(|axes| {
            (0..axes.count()).any(|i| {
                let axis = &*(axes.value_at_index(i) as *const CFDictionary);
                let id = axis.value(objc2_core_text::kCTFontVariationAxisIdentifierKey as *const CFString as *const c_void);
                !id.is_null() && (*(id as *const CFNumber)).as_i64() == Some(WGHT)
            })
        });
        if variable {
            // WebKit keeps the regular face and sets the weight on the wght axis (PingFang SC).
            let axis = CFNumber::new_i64(WGHT);
            let value = CFNumber::new_f64(spec.weight as f64);
            let variation: CFRetained<CFDictionary<CFNumber, CFNumber>> = CFDictionary::from_slices(&[&*axis], &[&*value]);
            let attrs = dict(&[kCTFontVariationAttribute], &[&variation]);
            let d = CTFontDescriptor::with_attributes(attrs.as_opaque());
            Some(regular.copy_with_attributes(size, ptr::null(), Some(&d)))
        } else {
            let t = traits(spec.weight, None);
            let attrs = dict(&[kCTFontFamilyNameAttribute, kCTFontTraitsAttribute], &[&name, &t]);
            Some(CTFont::with_font_descriptor(&CTFontDescriptor::with_attributes(attrs.as_opaque()), size, ptr::null()))
        }
    }
}

impl Font {
    pub fn resolve(spec: &FontSpec) -> Font {
        for family in &spec.families {
            let lower = family.to_ascii_lowercase();
            let is_system = matches!(lower.as_str(), "ui-rounded" | "ui-monospace" | "system-ui" | "-apple-system" | "blinkmacsystemfont");
            let font = match lower.as_str() {
                "ui-rounded" => Some(system(spec, Some(DESIGN_ROUNDED))),
                // K102: the key chips' font, as WebKit takes it (the system font's monospaced design, SF Mono).
                "ui-monospace" => Some(system(spec, Some(DESIGN_MONOSPACED))),
                "system-ui" | "-apple-system" | "blinkmacsystemfont" => Some(system(spec, None)),
                // WebKit's generic families on macOS.
                "sans-serif" => named("Helvetica", spec),
                "serif" => named("Times", spec),
                "monospace" => named("Courier", spec),
                _ => named(family, spec),
            };
            if let Some(font) = font {
                return Font { font, system: is_system };
            }
        }
        // The CSS initial family.
        Font { font: named("Times", spec).unwrap_or_else(|| system(spec, None)), system: false }
    }

    pub fn name(&self) -> String {
        // SAFETY: a plain getter.
        unsafe { self.font.post_script_name().to_string() }
    }

    fn ctline(&self, text: &str) -> CFRetained<CTLine> {
        let s = CFString::from_str(text);
        // SAFETY: plain CoreText calls on owned values.
        unsafe {
            let attrs = dict(&[kCTFontAttributeName], &[&self.font]);
            let a = CFAttributedString::new(None, Some(&s), Some(attrs.as_opaque())).unwrap();
            CTLine::with_attributed_string(&a)
        }
    }

    pub fn measure(&self, text: &str) -> f64 {
        // SAFETY: null out-pointers are allowed.
        unsafe { self.ctline(text).typographic_bounds(ptr::null_mut(), ptr::null_mut(), ptr::null_mut()) }
    }

    /// Calls `f` with each run's font, glyphs and positions (glyph space: y up from the baseline), and returns the
    /// line's metrics.
    pub fn runs(&self, text: &str, f: &mut RunSink) -> TextLine {
        let line = self.ctline(text);
        // SAFETY: the runs and fonts come from the line, which outlives the loop; buffers are sized to the counts.
        unsafe {
            let runs = line.glyph_runs();
            for i in 0..runs.count() {
                let run = &*(runs.value_at_index(i) as *const CTRun);
                let n = run.glyph_count() as usize;
                let mut glyphs = vec![0u16; n];
                let mut pos = vec![CGPoint::new(0.0, 0.0); n];
                let all = CFRange::new(0, 0);
                if n == 0 {
                    continue;
                }
                run.glyphs(all, NonNull::new(glyphs.as_mut_ptr()).unwrap());
                run.positions(all, NonNull::new(pos.as_mut_ptr()).unwrap());
                // A fallback run (a glyph the font lacks) carries its own font.
                let font = &*(run.attributes().value(kCTFontAttributeName as *const CFString as *const c_void) as *const CTFont);
                f(font, &glyphs, &pos);
            }
            let (ascent, descent) = (self.font.ascent(), self.font.descent());
            // WebKit sets the system font's middle baseline one pixel higher than (ascent - descent) / 2: measured
            // on the key labels at 30 and 62 px (scripts/parity/canvas), where it then matches to the pixel.
            let middle = (ascent - descent) / 2.0 - if self.system { 1.0 } else { 0.0 };
            let width = line.typographic_bounds(ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
            TextLine { width, ascent, descent, middle, outline: Vec::new() }
        }
    }

    pub fn line(&self, text: &str) -> TextLine {
        let mut outline = Vec::new();
        let line = self.runs(text, &mut |font, glyphs, pos| {
            for (g, p) in glyphs.iter().zip(pos) {
                // SAFETY: a plain CoreText call; the sink outlives CGPathApply.
                unsafe {
                    if let Some(path) = font.path_for_glyph(*g, ptr::null()) {
                        let mut sink = Sink { segs: &mut outline, dx: p.x, dy: p.y };
                        CGPath::apply(Some(&path), &mut sink as *mut Sink as *mut c_void, Some(element));
                    }
                }
            }
        });
        TextLine { outline, ..line }
    }
}

struct Sink<'a> {
    segs: &'a mut Vec<Seg>,
    dx: f64,
    dy: f64,
}

/// CGPathApply's callback: glyph space is y up from the baseline; the canvas is y down.
unsafe extern "C-unwind" fn element(info: *mut c_void, el: NonNull<CGPathElement>) {
    // SAFETY: info is the Sink handed to CGPathApply; points holds as many points as the element type uses.
    let (sink, el) = unsafe { (&mut *(info as *mut Sink), el.as_ref()) };
    let pt = |k: usize| {
        // SAFETY: as above.
        let p = unsafe { *el.points.as_ptr().add(k) };
        (sink.dx + p.x, -(sink.dy + p.y))
    };
    let seg = match el.r#type {
        CGPathElementType::MoveToPoint => {
            let (x, y) = pt(0);
            Seg::Move(x, y)
        }
        CGPathElementType::AddLineToPoint => {
            let (x, y) = pt(0);
            Seg::Line(x, y)
        }
        CGPathElementType::AddQuadCurveToPoint => {
            let ((a, b), (x, y)) = (pt(0), pt(1));
            Seg::Quad(a, b, x, y)
        }
        CGPathElementType::AddCurveToPoint => {
            let ((a, b), (c, d), (x, y)) = (pt(0), pt(1), pt(2));
            Seg::Cubic(a, b, c, d, x, y)
        }
        _ => Seg::Close,
    };
    sink.segs.push(seg);
}
