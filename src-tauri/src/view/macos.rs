//! A plain layer-backed NSView filling the content view, below the WKWebView.
use objc2::rc::Retained;
use objc2::{msg_send, MainThreadMarker, MainThreadOnly};
use objc2_foundation::{NSArray, NSObject, NSString};
use objc2_app_kit::{NSAutoresizingMaskOptions, NSView, NSWindow, NSWindowOrderingMode};
use raw_window_handle::{AppKitDisplayHandle, AppKitWindowHandle, RawDisplayHandle, RawWindowHandle};
use std::ptr::NonNull;
use tauri::{AppHandle, WebviewWindow};

#[derive(Clone, Copy)]
pub struct PetView(NonNull<NSView>);

// SAFETY: the view is only touched on the main thread (create, set_hidden); other threads hold it as a raw handle.
unsafe impl Send for PetView {}
unsafe impl Sync for PetView {}

impl PetView {
    /// Adds the view (retained for the app's life). Main thread only, as in setup.
    pub fn create(win: &WebviewWindow) -> Option<PetView> {
        let mtm = MainThreadMarker::new()?;
        let ns_window = win.ns_window().ok()?;
        // SAFETY: the pet window's NSWindow, on the main thread.
        let window = unsafe { (ns_window as *const NSWindow).as_ref()? };
        let content = window.contentView()?;
        let view = NSView::initWithFrame(NSView::alloc(mtm), content.bounds());
        view.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable);
        content.addSubview_positioned_relativeTo(&view, NSWindowOrderingMode::Below, None);
        NonNull::new(Retained::into_raw(view)).map(PetView)
    }

    /// Shows or hides the view, on the main thread.
    pub fn set_hidden(self, app: &AppHandle, hidden: bool) {
        let _ = app.run_on_main_thread(move || {
            let view = self; // the whole PetView (Send), not its NonNull field
            // SAFETY: the view from `create` (never released), on the main thread.
            unsafe { view.0.as_ref() }.setHidden(hidden);
        });
    }

    /// The drawing layer (the CAMetalLayer wgpu added) shows its last frame unscaled at the bottom edge until the
    /// cat thread draws at a new size. The default, resize, stretched the cat for a frame each time bubble headroom
    /// grew the window, whose bottom edge stays put (`set_window_bubble_insets`). Main thread, after the surface.
    pub fn pin_contents_to_bottom(&self) {
        let gravity = NSString::from_str("bottom"); // kCAGravityBottom
        // SAFETY: the view from `create`, on the main thread; `layer` and `sublayers` may be nil.
        unsafe {
            let layer: Option<Retained<NSObject>> = msg_send![self.0.as_ref(), layer];
            let Some(layer) = layer else { return };
            let subs: Option<Retained<NSArray<NSObject>>> = msg_send![&*layer, sublayers];
            for sub in subs.iter().flat_map(|s| s.to_vec()) {
                let _: () = msg_send![&*sub, setContentsGravity: &*gravity];
            }
        }
    }

    pub fn raw_handles(&self) -> (RawWindowHandle, RawDisplayHandle) {
        (RawWindowHandle::AppKit(AppKitWindowHandle::new(self.0.cast())), RawDisplayHandle::AppKit(AppKitDisplayHandle::new()))
    }
}
