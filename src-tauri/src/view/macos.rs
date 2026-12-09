//! A plain layer-backed NSView filling the content view, below the WKWebView.
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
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

    pub fn raw_handles(&self) -> (RawWindowHandle, RawDisplayHandle) {
        (RawWindowHandle::AppKit(AppKitWindowHandle::new(self.0.cast())), RawDisplayHandle::AppKit(AppKitDisplayHandle::new()))
    }
}
