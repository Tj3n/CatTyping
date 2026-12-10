//! K54 (docs/wgpu-port.md A7): the cat thread. It owns the 3D model and the renderer; the hook and the cursor poll
//! send it messages, and the cursor poll reads the last frame's `HitSnapshot` without a lock. Opt-in through the
//! hidden setting `render_backend` (A10); the webview keeps getting its events as before.
pub mod dump;
pub mod hits;

use crate::config::AppSettings;
use crate::input::hook::InputEvent;
use crate::view::PetView;
use arc_swap::ArcSwapOption;
use cat_core::input::{Button, CoreEvent};
use cat_render::{FrameStats, Gpu, Renderer3d, WindowSurface};
use cat_scene3d::Cat3d;
use hits::HitSnapshot;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderBackend {
    Native,
    Js,
}

/// The backend for this launch: env CATTYPING_RENDER_BACKEND, else the setting; anything but `native` is JS.
pub fn backend(setting: &str) -> RenderBackend {
    backend_from(setting, std::env::var("CATTYPING_RENDER_BACKEND").ok().as_deref())
}

fn backend_from(setting: &str, env: Option<&str>) -> RenderBackend {
    if env.unwrap_or(setting).trim().eq_ignore_ascii_case("native") {
        RenderBackend::Native
    } else {
        RenderBackend::Js
    }
}

/// What the cat thread receives: core events plus window and settings changes.
pub enum Msg {
    Core(CoreEvent),
    Resize { width_px: u32, height_px: u32, scale: f32 },
    Enabled(bool),
    FpsCap(u32),
    Stop,
}

/// The app's side of the cat thread, in Tauri's managed state (present only when the native renderer came up).
pub struct RuntimeHandle {
    tx: Sender<Msg>,
    hits: Arc<ArcSwapOption<HitSnapshot>>,
    view: PetView,
    enabled: AtomicBool,
    fps_cap: AtomicU32,
    /// The window's backing scale, as f32 bits (Resized events carry no scale).
    scale: AtomicU32,
    /// key_at calls since the last stats line (the cursor poll asks on every emit inside the window).
    key_at_calls: Arc<AtomicU32>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

/// Starts the native renderer when the backend is native (main thread, in setup). On any failure the app keeps
/// the JS renderer: nothing is managed and `native3d_available` stays false.
pub fn start(app: &AppHandle, settings: &AppSettings) {
    if backend(&settings.render_backend) != RenderBackend::Native {
        return;
    }
    let Some(win) = app.get_webview_window("main") else { return };
    let Some(view) = PetView::create(&win) else {
        eprintln!("native3d: no view");
        return;
    };
    let enabled = settings.renderer == "3d";
    view.set_hidden(app, !enabled);
    let size = win.inner_size().unwrap_or(tauri::PhysicalSize::new(630, 660));
    let scale = win.scale_factor().unwrap_or(1.0) as f32;
    match spawn(view, (size.width, size.height), scale, enabled, settings.fps_cap) {
        Ok(rt) => {
            app.manage(rt);
        }
        Err(e) => {
            view.set_hidden(app, true);
            eprintln!("native3d: {e}");
        }
    }
}

/// The GPU and the view's surface (here, on the main thread), then the cat thread.
pub fn spawn(view: PetView, size_px: (u32, u32), scale: f32, renderer_on: bool, fps_cap: u16) -> Result<RuntimeHandle, String> {
    let gpu = Gpu::new()?;
    let (window, display) = view.raw_handles();
    // SAFETY: the view lives for the app's life (PetView::create leaks its retain).
    let surface = unsafe { WindowSurface::new(&gpu, window, display, size_px.0, size_px.1)? };
    let mut cat = Cat3d::new(size_px.0 as f64 / scale as f64, size_px.1 as f64 / scale as f64, 0.0);
    cat.set_fps_cap(fps_cap as u32);
    // The key letters and the name tag measure with the fonts WebKit would pick (CoreText).
    cat.set_text_measure(Box::new(cat_text::Fonts::new()));
    // Built here, not on the cat thread, so a device that rejects it still leaves the JS renderer in charge.
    let renderer = Renderer3d::new(&gpu, cat.meshes(), cat.draw_list().caps.len(), size_px.0, size_px.1)?;
    let (tx, rx) = channel();
    if std::env::var("CATTYPING_NATIVE3D_DEMO_KEYS").is_ok_and(|v| v == "1") {
        demo_keys(tx.clone());
    }
    let hits = Arc::new(ArcSwapOption::empty());
    let key_at_calls = Arc::new(AtomicU32::new(0));
    let thread = CatThread { gpu, surface, renderer, cat, rx, hits: hits.clone(), key_at_calls: key_at_calls.clone(), scale, enabled: renderer_on };
    let thread = std::thread::Builder::new().name("cat".into()).spawn(move || thread.run()).map_err(|e| e.to_string())?;
    Ok(RuntimeHandle {
        tx,
        hits,
        view,
        enabled: AtomicBool::new(renderer_on),
        fps_cap: AtomicU32::new(fps_cap as u32),
        scale: AtomicU32::new(scale.to_bits()),
        key_at_calls,
        thread: Mutex::new(Some(thread)),
    })
}

/// Debug (no synthetic typing in tests): the thread feeds itself F, J, Space every 700 ms.
fn demo_keys(tx: Sender<Msg>) {
    std::thread::spawn(move || loop {
        for vk in [0x46, 0x4a, 0x20] {
            if tx.send(Msg::Core(CoreEvent::Key { vk, down: true, repeat: false })).is_err() {
                return;
            }
            std::thread::sleep(Duration::from_millis(120));
            let _ = tx.send(Msg::Core(CoreEvent::Key { vk, down: false, repeat: false }));
            std::thread::sleep(Duration::from_millis(580));
        }
    });
}

impl RuntimeHandle {
    pub fn send(&self, msg: Msg) {
        let _ = self.tx.send(msg);
    }

    /// The hook's events, as cat3dEngine.ts takes them from `kuro-input`.
    pub fn tap(&self, ev: &InputEvent) {
        let button = |b: &str| match b {
            "left" => Some(Button::Left),
            "right" => Some(Button::Right),
            "middle" => Some(Button::Middle),
            _ => None,
        };
        self.send(Msg::Core(match ev {
            InputEvent::KeyDown { vk, repeat, .. } => CoreEvent::Key { vk: *vk, down: true, repeat: *repeat },
            InputEvent::KeyUp { vk, .. } => CoreEvent::Key { vk: *vk, down: false, repeat: false },
            InputEvent::MouseDown { button: b, .. } => match button(b) {
                Some(b) => CoreEvent::Button { button: b, down: true },
                None => return,
            },
            InputEvent::MouseUp { button: b } => match button(b) {
                Some(b) => CoreEvent::Button { button: b, down: false },
                None => return,
            },
            InputEvent::MouseWheel { delta, glass, still } => CoreEvent::Wheel { dy: *delta, glass: *glass, still: *still },
            InputEvent::MouseMove { x, y, .. } => CoreEvent::MouseMove { x: *x as f64, y: *y as f64 },
            _ => return,
        }));
    }

    /// The cursor poll's `kuro-cursor` payload: pointer relative to the window (0..1 inside).
    pub fn cursor(&self, rel_x: f64, rel_y: f64, over_cat: bool) {
        self.send(Msg::Core(CoreEvent::Cursor { rel_x, rel_y, over_cat }));
    }

    /// The virtual key of the 3D key under a window-relative point in the last frame drawn.
    pub fn key_at(&self, rel_x: f64, rel_y: f64) -> Option<u32> {
        if !self.enabled.load(Ordering::Relaxed) {
            return None;
        }
        self.key_at_calls.fetch_add(1, Ordering::Relaxed);
        self.hits.load().as_ref()?.key_at(rel_x, rel_y)
    }

    /// A settings change: renderer on/off (shows or hides the view) and the frame cap.
    pub fn settings(&self, app: &AppHandle, renderer: &str, fps_cap: u16) {
        let enabled = renderer == "3d";
        if self.enabled.swap(enabled, Ordering::Relaxed) != enabled {
            self.send(Msg::Enabled(enabled));
            self.view.set_hidden(app, !enabled);
        }
        if self.fps_cap.swap(fps_cap as u32, Ordering::Relaxed) != fps_cap as u32 {
            self.send(Msg::FpsCap(fps_cap as u32));
        }
    }

    pub fn window_event(&self, event: &tauri::WindowEvent) {
        let size = match event {
            tauri::WindowEvent::Resized(size) => *size,
            tauri::WindowEvent::ScaleFactorChanged { scale_factor, new_inner_size, .. } => {
                self.scale.store((*scale_factor as f32).to_bits(), Ordering::Relaxed);
                *new_inner_size
            }
            _ => return,
        };
        self.send(Msg::Resize { width_px: size.width, height_px: size.height, scale: f32::from_bits(self.scale.load(Ordering::Relaxed)) });
    }

    /// Ends the cat thread (app exit) and waits for it, so the GPU is let go before the process ends.
    pub fn stop(&self) {
        self.send(Msg::Stop);
        if let Some(t) = self.thread.lock().ok().and_then(|mut t| t.take()) {
            let _ = t.join();
        }
    }
}

struct CatThread {
    gpu: Gpu,
    surface: WindowSurface,
    renderer: Renderer3d,
    cat: Cat3d,
    rx: Receiver<Msg>,
    hits: Arc<ArcSwapOption<HitSnapshot>>,
    key_at_calls: Arc<AtomicU32>,
    scale: f32,
    enabled: bool,
}

impl CatThread {
    fn run(mut self) {
        let mut dumper = dump::SceneDumper::from_env();
        let t0 = Instant::now();
        let now = || t0.elapsed().as_secs_f64() * 1000.0;
        let mut next_due = 0.0;
        // Resize and re-enable show the current pose at once, even when pacing would cut the next attempt short.
        let mut redraw = false;
        let mut stats = FrameStats::new(now());
        loop {
            let first = if self.enabled {
                // Paused, the model asks for no frame (next_due infinite): wait for a message.
                let wait = Duration::try_from_secs_f64((next_due - now()).max(0.0) / 1000.0).unwrap_or(Duration::MAX);
                match self.rx.recv_timeout(wait) {
                    Ok(msg) => Some(msg),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            } else {
                // Renderer off: no frames until it is switched back on.
                match self.rx.recv() {
                    Ok(msg) => Some(msg),
                    Err(_) => return,
                }
            };
            for msg in first.into_iter().chain(self.rx.try_iter()) {
                match msg {
                    Msg::Enabled(on) => {
                        self.enabled = on;
                        next_due = 0.0;
                        redraw = true;
                    }
                    Msg::Resize { width_px, height_px, scale } => {
                        self.scale = scale;
                        self.surface.resize(&self.gpu, width_px, height_px);
                        self.renderer.resize(&self.gpu, width_px, height_px);
                        self.cat.resize(width_px, height_px, scale);
                        next_due = 0.0;
                        redraw = true;
                    }
                    Msg::FpsCap(cap) => self.cat.set_fps_cap(cap),
                    Msg::Core(ev) => self.cat.handle(&ev, now()),
                    Msg::Stop => return,
                }
            }
            if !self.enabled {
                continue;
            }
            let t = now();
            let started = Instant::now();
            // A frame the model's pacing cuts short only eases the mouse; it draws nothing.
            if (t >= next_due && self.cat.animate(t)) | std::mem::take(&mut redraw) {
                for mesh in self.cat.take_dirty() {
                    self.renderer.upload(&self.gpu, mesh, &self.cat.meshes()[mesh]);
                }
                for mesh in self.cat.take_restyled() {
                    self.renderer.restyle(&self.gpu, mesh, &self.cat.meshes()[mesh]);
                }
                let list = self.cat.draw_list();
                self.renderer.sync_textures(&self.gpu, &list, self.cat.textures());
                let pixel_ratio = self.scale.min(2.0);
                if self.surface.render(&self.gpu, &mut self.renderer, &list, pixel_ratio) {
                    stats.push(started.elapsed().as_secs_f64() * 1000.0);
                }
                self.hits.store(Some(Arc::new(HitSnapshot::new(self.cat.pick_scene()))));
                if let Some(d) = dumper.as_mut() {
                    d.frame(t, &self.cat, &list, self.surface.size(), pixel_ratio);
                }
            }
            next_due = self.cat.next_frame_at();
            if let Some(line) = stats.report(t) {
                eprintln!("native3d: {line} key_at={}", self.key_at_calls.swap(0, Ordering::Relaxed));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_env_overrides_setting() {
        assert_eq!(backend_from("js", Some("native")), RenderBackend::Native);
        assert_eq!(backend_from("native", Some("js")), RenderBackend::Js);
        assert_eq!(backend_from("native", Some("metal")), RenderBackend::Js);
        assert_eq!(backend_from("native", None), RenderBackend::Native);
    }

    #[test]
    fn backend_default_is_js() {
        assert_eq!(backend_from(&AppSettings::default().render_backend, None), RenderBackend::Js);
        assert_eq!(backend_from("", None), RenderBackend::Js);
    }
}
