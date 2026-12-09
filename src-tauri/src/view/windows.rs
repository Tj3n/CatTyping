//! No native view on Windows until P7: `create` returns None and the app keeps the JS renderer.
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
use std::convert::Infallible;
use tauri::{AppHandle, WebviewWindow};

#[derive(Clone, Copy)]
pub struct PetView(Infallible);

impl PetView {
    pub fn create(_win: &WebviewWindow) -> Option<PetView> {
        None
    }

    pub fn set_hidden(self, _app: &AppHandle, _hidden: bool) {
        match self.0 {}
    }

    pub fn raw_handles(&self) -> (RawWindowHandle, RawDisplayHandle) {
        match self.0 {}
    }
}
