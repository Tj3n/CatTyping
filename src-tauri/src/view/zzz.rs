//! K102: the asleep cat's Zzz as Core Animation layers over the pet view (macOS 12+), the letter the renderer would
//! draw (`cat_render::zzz_letter`), placed where pet.css put `.cat3d-zzz`. WindowServer bobs the letters at the cat's
//! asleep frame rate with no work in the app; as DOM letters the webview laid them out and composited them in two
//! processes 30 times a second, ~6% of a core all night. Elsewhere, and during a peek, the renderer draws them.
use cat_render::{zzz_letter, ZZZ_MARGIN as MARGIN};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{sel, ClassType};
use objc2_app_kit::NSWorkspace;
use objc2_core_foundation::{CFData, CFRetained, CFType, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
    kCGColorSpaceSRGB, CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo,
};
use objc2_foundation::{NSNumber, NSString};
use objc2_quartz_core::{
    CAAnimation, CABasicAnimation, CACurrentMediaTime, CAFrameRateRange, CALayer, CAMediaTiming, CAMediaTimingFunction,
    CATransaction,
};
use std::cell::RefCell;
use std::sync::OnceLock;

/// The former cat3d-zzz-float: in 1.3 s, eased, a letter rises 0.28em and goes from 0.55 to full opacity, then back;
/// each letter 0.45 s after the one before.
const HALF: f64 = 1.3;
const RISE: f64 = 0.28;
const STAGGER: f64 = 0.45;

/// Where the Zzz goes and how it is drawn, from the cat thread.
#[derive(Clone, Copy, Debug)]
pub struct ZzzPlace {
    /// Where pet.css put `.cat3d-zzz` (`left`, `top`), in view points from the bottom left.
    pub x: f64,
    pub y: f64,
    pub font_px: f64,
    /// Device pixels per point.
    pub scale: f64,
    /// The frame rate the cat sleeps at: the letters bob at it.
    pub fps: f32,
    /// Seconds since the cat fell asleep: the letters' clock.
    pub asleep_for: f64,
}

impl ZzzPlace {
    /// The same picture, whatever the clock says.
    pub fn same(&self, o: &ZzzPlace) -> bool {
        (self.x, self.y, self.font_px, self.scale, self.fps) == (o.x, o.y, o.font_px, o.scale, o.fps)
    }
}

/// Whether the layers can bob at the cat's rate (macOS 12): without it they would make WindowServer composite at the
/// display's rate, so the renderer draws the letters.
pub fn native() -> bool {
    static OK: OnceLock<bool> = OnceLock::new();
    *OK.get_or_init(|| CAAnimation::class().responds_to(sel!(setPreferredFrameRateRange:)))
}

/// The letters on screen (main thread only).
struct Shown {
    root: Retained<CALayer>,
    letters: [Retained<CALayer>; 3],
    /// What they were last drawn for.
    drawn: Option<ZzzPlace>,
    /// The media time the cat fell asleep at.
    start: f64,
}

thread_local! {
    static SHOWN: RefCell<Option<Shown>> = const { RefCell::new(None) };
}

/// Shows, moves or hides the Zzz over `layer`, the pet view's. Main thread.
pub fn apply(layer: &CALayer, place: Option<ZzzPlace>) {
    SHOWN.with_borrow_mut(|shown| {
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        match place {
            None => {
                if let Some(s) = shown.take() {
                    s.root.removeFromSuperlayer();
                }
            }
            Some(p) => {
                let s = shown.get_or_insert_with(|| {
                    let (root, letters) = (CALayer::new(), [CALayer::new(), CALayer::new(), CALayer::new()]);
                    letters.iter().for_each(|l| root.addSublayer(l));
                    layer.addSublayer(&root);
                    Shown { root, letters, drawn: None, start: CACurrentMediaTime() - p.asleep_for }
                });
                s.show(p);
            }
        }
        CATransaction::commit();
    });
}

impl Shown {
    fn show(&mut self, p: ZzzPlace) {
        self.root.setFrame(CGRect::new(CGPoint::new(p.x, p.y), CGSize::ZERO));
        if self.drawn.is_some_and(|d| (d.font_px, d.scale, d.fps) == (p.font_px, p.scale, p.fps)) {
            return;
        }
        self.drawn = Some(p);
        let (px, (w, h), step) = zzz_letter(p.font_px, p.scale, &cat_text::Fonts::new());
        let Some(image) = image(&px, w as usize, h as usize) else { return };
        let image: &CFType = &image;
        let size = CGSize::new(w as f64 / p.scale, h as f64 / p.scale);
        let em = p.font_px;
        let snap = |v: f64| (v * p.scale).round() / p.scale;
        // NSWorkspace's accessibility state, which `prefers-reduced-motion` follows.
        // shortcut: read when the letters are drawn, so a change shows from the next sleep; watch
        // NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification if that ever matters.
        // SAFETY: a BOOL getter on the shared workspace.
        let still: bool = unsafe { objc2::msg_send![&*NSWorkspace::sharedWorkspace(), accessibilityDisplayShouldReduceMotion] };
        for (i, l) in self.letters.iter().enumerate() {
            // translate(0.5em, -1.3em) from the anchor, inline boxes one em high (y up here).
            let at = CGPoint::new(snap(0.5 * em + i as f64 * step - MARGIN), snap(0.3 * em - MARGIN));
            l.setFrame(CGRect::new(at, size));
            // SAFETY: a CGImage is valid layer contents.
            unsafe { l.setContents(Some(AsRef::<AnyObject>::as_ref(image))) };
            l.setContentsScale(p.scale);
            l.removeAllAnimations();
            if !still {
                bob(l, self.start + STAGGER * i as f64, RISE * em, p.fps);
            }
        }
    }
}

/// `px` (w x h premultiplied RGBA) as layer contents.
fn image(px: &[u8], w: usize, h: usize) -> Option<CFRetained<CGImage>> {
    let provider = CGDataProvider::with_cf_data(Some(&CFData::from_bytes(px)))?;
    // SAFETY: an extern constant; then w x h pixels in rows of w * 4 bytes, as the provider holds them.
    unsafe {
        let space = CGColorSpace::with_name(Some(kCGColorSpaceSRGB))?;
        let info = CGBitmapInfo(CGImageAlphaInfo::PremultipliedLast.0);
        CGImage::new(w, h, 8, 32, w * 4, Some(&space), info, Some(&provider), std::ptr::null(), false, CGColorRenderingIntent::RenderingIntentDefault)
    }
}

/// cat3d-zzz-float on `letter` from `begin` (media time): `rise` points up and to full opacity, eased, then back,
/// forever, at `fps`.
fn bob(letter: &CALayer, begin: f64, rise: f64, fps: f32) {
    let ease = CAMediaTimingFunction::functionWithControlPoints(0.42, 0.0, 0.58, 1.0);
    for (key, from, to) in [("transform.translation.y", 0.0, rise), ("opacity", 0.55, 1.0)] {
        let key = NSString::from_str(key);
        let a = CABasicAnimation::animationWithKeyPath(Some(&key));
        let (from, to) = (NSNumber::numberWithDouble(from), NSNumber::numberWithDouble(to));
        // SAFETY: numbers for a numeric key path.
        unsafe {
            a.setFromValue(Some(&from));
            a.setToValue(Some(&to));
        }
        a.setBeginTime(begin);
        a.setDuration(HALF);
        a.setAutoreverses(true);
        a.setRepeatCount(f32::INFINITY);
        a.setTimingFunction(Some(&ease));
        a.setPreferredFrameRateRange(CAFrameRateRange::new(fps, fps, fps));
        letter.addAnimation_forKey(&a, Some(&key));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_layer_contents_of_the_letter() {
        let (px, (w, h), _) = zzz_letter(26.46, 2.0, &cat_text::Fonts::new());
        let (w, h) = (w as usize, h as usize);
        assert!(image(&px, w, h).is_some_and(|i| CGImage::width(Some(&i)) == w && CGImage::height(Some(&i)) == h));
    }
}
