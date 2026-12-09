//! The pet window's native drawing view: a plain layer-backed NSView under the (transparent) webview.
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSAutoresizingMaskOptions, NSView, NSWindow, NSWindowOrderingMode};
use std::ffi::c_void;

/// Adds a view filling the content view, below the WKWebView, and returns it (retained for the app's life).
///
/// # Safety
/// `ns_window` must be the pet window's NSWindow; call on the main thread.
pub unsafe fn create(ns_window: *mut c_void) -> Option<*mut NSView> {
    let mtm = MainThreadMarker::new()?;
    let window = unsafe { (ns_window as *const NSWindow).as_ref()? };
    let content = window.contentView()?;
    let view = NSView::initWithFrame(NSView::alloc(mtm), content.bounds());
    view.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable);
    content.addSubview_positioned_relativeTo(&view, NSWindowOrderingMode::Below, None);
    Some(Retained::into_raw(view))
}

/// # Safety
/// `view` from `create`; call on the main thread.
pub unsafe fn set_hidden(view: *mut NSView, hidden: bool) {
    if let Some(v) = unsafe { view.as_ref() } {
        v.setHidden(hidden);
    }
}
