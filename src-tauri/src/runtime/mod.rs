//! K54 (plus/docs/wgpu-port.md A7): the cat thread. It owns the behaviour core, the 3D model and the renderer; the hook,
//! the cursor poll and the webview (`native3d_events`) send it messages, and the cursor poll reads the last frame's
//! `HitSnapshot` without a lock. It is the only renderer since P6.
pub mod dump;
pub mod hits;
mod paws;
pub mod stage;
mod thread;
mod wait;
pub(crate) use thread::local_hour;

use crate::config::AppSettings;
use crate::input::hook::InputEvent;
use crate::view::PetView;
use arc_swap::ArcSwapOption;
use cat_core::behaviour::{BehaviourSettings, CatCore, IdleScene};
use cat_core::input::{Button, CoreEvent};
use cat_core::trackpad::{PadPoint, Trackpad};
use cat_render::{Gpu, Renderer3d, WindowSurface};
use cat_scene3d::Cat3d;
use hits::HitSnapshot;
use serde_json::Value;
use stage::{Insets, Stage};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

/// What the cat thread receives: core events plus window and settings changes.
pub enum Msg {
    Core(CoreEvent),
    /// The webview's events (`native3d_events`), in the JSON shape of `behaviour::json`.
    Json(Vec<Value>),
    Pad(PadMsg),
    Insets(Insets),
    Resize { width_px: u32, height_px: u32, scale: f32 },
    FpsCap(u32),
    /// A hit reader found the pointer newly over the window: publish `hits` now, not at the next frame.
    Hits,
    /// The pet window was hidden or shown: a hidden cat draws nothing.
    Visible(bool),
    /// macOS says no part of the pet window can be seen (`PetView::watch_occlusion`): like hidden, it draws nothing.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Occluded(bool),
    Stop,
}

/// The hook's trackpad side, while the webview has the trackpad on (contacts and click points: macOS only).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub enum PadMsg {
    Contacts(Vec<PadPoint>),
    Move { nx: f64, ny: f64 },
    Press(Option<PadPoint>),
    Scroll(i16),
}

/// The app's side of the cat thread, in Tauri's managed state (present only when the native renderer came up).
pub struct RuntimeHandle {
    tx: Sender<Msg>,
    hits: Arc<ArcSwapOption<HitSnapshot>>,
    /// The pointer is over the window: only then does the cat thread publish `hits` after each frame.
    hits_wanted: Arc<AtomicBool>,
    fps_cap: AtomicU32,
    /// The window's backing scale, as f32 bits (Resized events carry no scale).
    scale: AtomicU32,
    /// key_at calls since the last stats line (the cursor poll asks on every emit inside the window).
    key_at_calls: Arc<AtomicU32>,
    /// Frames drawn so far (wrapping): the menu's FPS readout.
    frames: Arc<AtomicU32>,
    /// The webview has the trackpad on: the hook's pad events go to the thread.
    pad_on: AtomicBool,
    /// The pointer is on a clickable 3D key (the webview presses it): the hook's left click is not the cat's.
    on_key: AtomicBool,
    /// A left press swallowed by `on_key`: its release goes too.
    swallowed_left: AtomicBool,
    /// The webview's privacy mode: it presses no 3D key then (main.ts hitTestClickableKey).
    privacy: AtomicBool,
    thread: Mutex<Option<JoinHandle<()>>>,
}

/// The pet window was shown or hidden (`set_pet_visible`, or a path that orders it front again).
pub fn pet_visible(app: &AppHandle, visible: bool) {
    if let Some(rt) = app.try_state::<RuntimeHandle>() {
        rt.send(Msg::Visible(visible));
    }
}

/// Music started or stopped (`input::music_detect`): the music box comes and goes (K132).
pub fn music(app: &AppHandle, playing: bool) {
    if let Some(rt) = app.try_state::<RuntimeHandle>() {
        rt.send(Msg::Core(CoreEvent::Music(playing)));
    }
}

/// macOS says whether any part of the pet window can be seen (`PetView::watch_occlusion`).
#[cfg(target_os = "macos")]
pub fn pet_occluded(app: &AppHandle, occluded: bool) {
    if let Some(rt) = app.try_state::<RuntimeHandle>() {
        rt.send(Msg::Occluded(occluded));
    }
}

/// Starts the native renderer (main thread, in setup). On any failure nothing is managed, `native3d_available`
/// stays false and the pet shows "3D can't run on this computer."
pub fn start(app: &AppHandle, settings: &AppSettings) {
    let Some(win) = app.get_webview_window("main") else { return };
    let Some(view) = PetView::create(&win) else {
        eprintln!("native3d: no view");
        return;
    };
    view.set_hidden(app, false);
    let size = win.inner_size().unwrap_or(tauri::PhysicalSize::new(630, 660));
    let scale = win.scale_factor().unwrap_or(1.0) as f32;
    match spawn(app.clone(), view, (size.width, size.height), scale, settings.fps_cap) {
        Ok(rt) => {
            app.manage(rt);
            #[cfg(target_os = "macos")]
            view.watch_occlusion(app);
        }
        Err(e) => {
            view.set_hidden(app, true);
            eprintln!("native3d: {e}");
        }
    }
}

/// The GPU and the view's surface (here, on the main thread), then the cat thread.
pub fn spawn(app: AppHandle, view: PetView, size_px: (u32, u32), scale: f32, fps_cap: u16) -> Result<RuntimeHandle, String> {
    let gpu = Gpu::new()?;
    let (window, display) = view.raw_handles();
    // SAFETY: the view lives for the app's life (PetView::create leaks its retain).
    let surface = unsafe { WindowSurface::new(&gpu, window, display, size_px.0, size_px.1)? };
    #[cfg(target_os = "macos")]
    {
        view.pin_contents_to_bottom();
        view.sync_contents_scale(&app);
    }
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
    let mut cat = Cat3d::with_seed(size_px.0 as f64 / scale as f64, size_px.1 as f64 / scale as f64, 0.0, seed);
    // A Windows keyboard: ctrl, win, alt. Unlimited is 120 fps there, 60 asleep (Tien, 2026-12-19); macOS's draws at
    // the display's rate.
    #[cfg(windows)]
    {
        cat.set_windows_keys(true);
        cat.set_uncapped_fps(120);
    }
    cat.set_fps_cap(fps_cap as u32);
    // Tien (round 9): the native cat draws at the cap, min(cap, 30) asleep (half the cap above 60).
    cat.set_fixed_pacing(true);
    cat.set_swing_on_gpu(true);
    // The key letters and the name tag measure with the fonts WebKit would pick (CoreText).
    cat.set_text_measure(Box::new(cat_text::Fonts::new()));
    // Built here, not on the cat thread, so a device that rejects it fails `start` (the pet shows the error).
    let renderer = Renderer3d::new(&gpu, cat.meshes(), cat.draw_list().caps.len(), size_px.0, size_px.1)?;
    let (tx, rx) = channel();
    if std::env::var("CATTYPING_NATIVE3D_DEMO_KEYS").is_ok_and(|v| v == "1") {
        demo_keys(tx.clone());
    }
    let hits = Arc::new(ArcSwapOption::empty());
    let hits_wanted = Arc::new(AtomicBool::new(false));
    let key_at_calls = Arc::new(AtomicU32::new(0));
    let frames = Arc::new(AtomicU32::new(0));
    let t0 = Instant::now();
    let settings = BehaviourSettings { fps_cap: fps_cap as u32, ..BehaviourSettings::default() };
    let mut core = CatCore::new(&settings, seed, local_hour(), 0.0);
    // A test switch: every idle scene is this one.
    match std::env::var("CATTYPING_SCENE").as_deref() {
        Ok("butterfly") => core.force_scene(Some(IdleScene::Butterfly)),
        Ok("keyboard") => core.force_scene(Some(IdleScene::Keyboard)),
        Ok("robot") => core.force_scene(Some(IdleScene::Robot)),
        Ok("party") => core.force_scene(Some(IdleScene::Party)),
        Ok("arcade") => core.force_scene(Some(IdleScene::Arcade)),
        Ok("leaf") => core.force_scene(Some(IdleScene::Leaf)),
        Ok("coffee") => core.force_scene(Some(IdleScene::Coffee)),
        _ => {}
    }
    let stage = Stage::window(size_px.0 as f64 / scale as f64, size_px.1 as f64 / scale as f64);
    let thread = thread::CatThread {
        gpu, surface, renderer, cat, core, settings, pad: Trackpad::new(), rx, hits: hits.clone(), hits_wanted: hits_wanted.clone(),
        key_at_calls: key_at_calls.clone(), frames: frames.clone(), scale, app, stage, t0,
        #[cfg(target_os = "macos")]
        view,
    };
    let thread = std::thread::Builder::new().name("cat".into()).spawn(move || thread.run()).map_err(|e| e.to_string())?;
    Ok(RuntimeHandle {
        tx,
        hits,
        hits_wanted,
        fps_cap: AtomicU32::new(fps_cap as u32),
        scale: AtomicU32::new(scale.to_bits()),
        key_at_calls,
        frames,
        pad_on: AtomicBool::new(false),
        on_key: AtomicBool::new(false),
        swallowed_left: AtomicBool::new(false),
        privacy: AtomicBool::new(false),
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

    /// The webview's events (`native3d_events`).
    pub fn events(&self, events: Vec<Value>) {
        for v in &events {
            match v["ev"].as_str() {
                Some("trackpad") => self.pad_on.store(v["on"].as_bool().unwrap_or(false), Ordering::Relaxed),
                Some("privacy") => self.privacy.store(v["on"].as_bool().unwrap_or(false), Ordering::Relaxed),
                _ => {}
            }
        }
        self.send(Msg::Json(events));
    }

    /// The bubble insets, after `bubble_headroom` set them: the cat is drawn in the window less these.
    pub fn insets(&self, ins: Insets) {
        self.send(Msg::Insets(ins));
    }

    /// overBody at a stage-relative point in the last frame (the webview's double click).
    /// Frames drawn so far (wrapping).
    pub fn frames(&self) -> u32 {
        self.frames.load(Ordering::Relaxed)
    }

    pub fn body_at(&self, rel_x: f64, rel_y: f64) -> bool {
        self.want_hits();
        self.hits.load().as_ref().is_some_and(|h| h.body_at(rel_x, rel_y))
    }

    /// The hook's events, as cat3dEngine.ts takes them from `kuro-input`.
    pub fn tap(&self, ev: &InputEvent) {
        let pad = self.pad_on.load(Ordering::Relaxed);
        match ev {
            // main.ts: a left click on the cat's own keyboard presses that key, not the toy mouse.
            InputEvent::MouseDown { button, .. } if button == "left" && self.on_key.load(Ordering::Relaxed) => {
                self.swallowed_left.store(true, Ordering::Relaxed);
                return;
            }
            InputEvent::MouseUp { button } if button == "left" && self.swallowed_left.swap(false, Ordering::Relaxed) => return,
            #[cfg(target_os = "macos")]
            InputEvent::Trackpad { points } => {
                if pad {
                    self.send(Msg::Pad(PadMsg::Contacts(points.iter().map(|p| { let (x, y) = p.xy(); PadPoint { x, y } }).collect())));
                }
                return;
            }
            #[cfg(target_os = "macos")]
            InputEvent::MouseDown { point, .. } if pad => {
                self.send(Msg::Pad(PadMsg::Press(point.map(|p| { let (x, y) = p.xy(); PadPoint { x, y } }))));
            }
            InputEvent::MouseMove { nx, ny, .. } if pad => self.send(Msg::Pad(PadMsg::Move { nx: *nx, ny: *ny })),
            InputEvent::MouseWheel { delta, .. } if pad => self.send(Msg::Pad(PadMsg::Scroll(*delta))),
            _ => {}
        }
        if let Some(ev) = core_event(ev) {
            self.send(Msg::Core(ev));
        }
    }

    /// The cursor poll's pointer, relative to the window (0..1 inside); the cat thread maps it to the stage.
    pub fn cursor(&self, rel_x: f64, rel_y: f64, over_cat: bool) {
        self.send(Msg::Core(CoreEvent::Cursor { rel_x, rel_y, over_cat }));
    }

    /// The pointer on the pet's monitor, -1..1 from its middle: the centered gaze. Sent before `cursor`.
    pub fn screen_cursor(&self, (x, y): (f64, f64)) {
        self.send(Msg::Core(CoreEvent::ScreenCursor { x, y }));
    }

    /// The virtual key of the 3D key under a window-relative point in the last frame drawn. `clickable`: the
    /// webview would press it on a click (not click-through locked, or Alt held).
    pub fn key_at(&self, rel_x: f64, rel_y: f64, clickable: bool) -> Option<u32> {
        let clickable = clickable && !self.privacy.load(Ordering::Relaxed);
        self.key_at_calls.fetch_add(1, Ordering::Relaxed);
        self.want_hits();
        let vk = self.hits.load().as_ref()?.key_at(rel_x, rel_y);
        self.on_key.store(clickable && vk.is_some(), Ordering::Relaxed);
        vk
    }

    /// The pointer left the window: no key under it.
    pub fn off_keys(&self) {
        self.on_key.store(false, Ordering::Relaxed);
        self.hits_wanted.store(false, Ordering::Relaxed);
    }

    /// The pointer is over the window: keep `hits` published, and ask for it now when it was off.
    fn want_hits(&self) {
        if !self.hits_wanted.swap(true, Ordering::Relaxed) {
            self.send(Msg::Hits);
        }
    }

    /// A settings change: the frame cap.
    pub fn settings(&self, fps_cap: u16) {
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

/// The core's side of a hook event (cat3dEngine.ts's `kuro-input` handler); the trackpad's side is `tap`'s.
fn core_event(ev: &InputEvent) -> Option<CoreEvent> {
    let button = |b: &str| match b {
        "left" => Some(Button::Left),
        "right" => Some(Button::Right),
        "middle" => Some(Button::Middle),
        _ => None,
    };
    Some(match ev {
        InputEvent::KeyDown { vk, repeat, .. } => CoreEvent::Key { vk: *vk, down: true, repeat: *repeat },
        InputEvent::KeyUp { vk, .. } => CoreEvent::Key { vk: *vk, down: false, repeat: false },
        InputEvent::MouseDown { button: b, .. } => CoreEvent::Button { button: button(b)?, down: true },
        InputEvent::MouseUp { button: b } => CoreEvent::Button { button: button(b)?, down: false },
        InputEvent::MouseWheel { delta, glass, still } => CoreEvent::Wheel { dy: *delta, glass: *glass, still: *still },
        InputEvent::MouseMove { x, y, .. } => CoreEvent::MouseMove { x: *x as f64, y: *y as f64 },
        // The hook no longer sends it to the webview in native mode (hook.rs native3d_webview_wants): it wakes the cat.
        InputEvent::PrivacyTyping => CoreEvent::PrivacyTyping,
        #[cfg(target_os = "macos")]
        InputEvent::Trackpad { .. } => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn privacy_typing_reaches_the_core() {
        assert!(matches!(core_event(&InputEvent::PrivacyTyping), Some(CoreEvent::PrivacyTyping)));
        assert!(matches!(core_event(&InputEvent::KeyUp { vk: 65, scan: 0 }), Some(CoreEvent::Key { vk: 65, down: false, .. })));
    }
}
