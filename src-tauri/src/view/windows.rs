//! No view of its own on Windows: wgpu draws on a DirectComposition visual of the pet window's HWND, which sits
//! behind the window's children, so the transparent WebView2 child stays on top (cat-render's `Gpu::new`).
use raw_window_handle::{HasWindowHandle, RawDisplayHandle, RawWindowHandle, WindowsDisplayHandle};
use tauri::{AppHandle, WebviewWindow};

#[derive(Clone, Copy)]
pub struct PetView(RawWindowHandle);

// SAFETY: an HWND is a plain handle usable from any thread; the pet window lives for the app's life.
unsafe impl Send for PetView {}
unsafe impl Sync for PetView {}

impl PetView {
    pub fn create(win: &WebviewWindow) -> Option<PetView> {
        let raw = win.window_handle().ok()?.as_raw();
        matches!(raw, RawWindowHandle::Win32(_)).then_some(PetView(raw))
    }

    /// Nothing to hide: the visual shows what the cat thread last drew, and a failed start draws nothing.
    pub fn set_hidden(self, _app: &AppHandle, _hidden: bool) {}

    pub fn raw_handles(&self) -> (RawWindowHandle, RawDisplayHandle) {
        (self.0, RawDisplayHandle::Windows(WindowsDisplayHandle::new()))
    }
}
