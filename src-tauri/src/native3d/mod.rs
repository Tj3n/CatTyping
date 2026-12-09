//! K53 spike: the 3D cat drawn natively with wgpu (Metal) in the pet window. Opt-in: cargo feature `native3d`.
//! One render thread owns the GPU side and paces frames with the model's frameGap3dMs; input comes straight from
//! the hook and the cursor poll (`tap`, `cursor`), the webview keeps getting its events as before.
mod gpu;
mod view;

use crate::input::hook::InputEvent;
use cat_core::input::{Button, CoreEvent};
use cat_core::keys::vk_for_code;
use cat_scene3d::Cat3d as Cat;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

/// What the render thread receives: core events plus window changes.
pub enum Input {
    Core(CoreEvent),
    Resize { width_px: u32, height_px: u32, scale: f32 },
    Enabled(bool),
    FpsCap(u32),
}

static TX: OnceLock<Sender<Input>> = OnceLock::new();
static CAT: OnceLock<Arc<Mutex<Cat>>> = OnceLock::new();
static VIEW: AtomicUsize = AtomicUsize::new(0);
static ENABLED: AtomicBool = AtomicBool::new(false);
static FPS_CAP: AtomicU32 = AtomicU32::new(0);
/// key_at calls since the last stats line (the cursor poll asks on every emit inside the window).
static KEY_AT_CALLS: AtomicU32 = AtomicU32::new(0);
/// The view and surface exist and the GPU came up; JS falls back to three.js otherwise.
static READY: AtomicBool = AtomicBool::new(false);
/// The window's backing scale, as f32 bits.
static SCALE: AtomicU32 = AtomicU32::new(0);

/// Creates the view and surface (main thread, in setup) and starts the render thread.
pub fn start(app: &AppHandle, renderer: &str, fps_cap: u16) {
    let enabled = renderer == "3d";
    let Some(win) = app.get_webview_window("main") else { return };
    let Ok(ns_window) = win.ns_window() else { return };
    // SAFETY: the pet window's NSWindow, on the main thread (setup).
    let Some(view) = (unsafe { view::create(ns_window) }) else {
        eprintln!("native3d: no content view");
        return;
    };
    unsafe { view::set_hidden(view, !enabled) };
    VIEW.store(view as usize, Ordering::Relaxed);
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor { backends: wgpu::Backends::METAL, ..wgpu::InstanceDescriptor::new_without_display_handle() });
    let handle = raw_window_handle::AppKitWindowHandle::new(std::ptr::NonNull::new(view as *mut std::ffi::c_void).unwrap());
    // SAFETY: the view lives for the app's life (create leaks its retain); main thread.
    let surface = match unsafe {
        instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: Some(raw_window_handle::RawDisplayHandle::AppKit(raw_window_handle::AppKitDisplayHandle::new())),
            raw_window_handle: raw_window_handle::RawWindowHandle::AppKit(handle),
        })
    } {
        Ok(s) => s,
        Err(e) => {
            eprintln!("native3d: surface: {e}");
            return;
        }
    };
    let size = win.inner_size().unwrap_or(tauri::PhysicalSize::new(630, 660));
    let scale = win.scale_factor().unwrap_or(1.0) as f32;
    SCALE.store(scale.to_bits(), Ordering::Relaxed);
    let mut model = Cat::new(size.width as f64 / scale as f64, size.height as f64 / scale as f64, 0.0);
    model.set_fps_cap(fps_cap as u32);
    let cat = Arc::new(Mutex::new(model));
    let _ = CAT.set(cat.clone());
    ENABLED.store(enabled, Ordering::Relaxed);
    FPS_CAP.store(fps_cap as u32, Ordering::Relaxed);
    let (tx, rx) = channel();
    if std::env::var("CATTYPING_NATIVE3D_DEMO_KEYS").is_ok_and(|v| v == "1") {
        let demo = tx.clone();
        std::thread::spawn(move || loop {
            for vk in [0x46, 0x4a, 0x20] {
                if demo.send(Input::Core(CoreEvent::Key { vk, down: true, repeat: false })).is_err() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(120));
                let _ = demo.send(Input::Core(CoreEvent::Key { vk, down: false, repeat: false }));
                std::thread::sleep(Duration::from_millis(580));
            }
        });
    }
    let _ = TX.set(tx);
    READY.store(true, Ordering::Relaxed);
    let _ = std::thread::Builder::new()
        .name("native3d".into())
        .spawn(move || render_loop(instance, surface, rx, cat, (size.width, size.height, scale), enabled));
}

pub fn ready() -> bool {
    READY.load(Ordering::Relaxed)
}

pub fn send(ev: Input) {
    if let Some(tx) = TX.get() {
        let _ = tx.send(ev);
    }
}

/// The hook's events, as cat3dEngine.ts takes them from `kuro-input`.
pub fn tap(ev: &InputEvent) {
    let button = |b: &str| match b {
        "left" => Some(Button::Left),
        "right" => Some(Button::Right),
        "middle" => Some(Button::Middle),
        _ => None,
    };
    send(Input::Core(match ev {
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
        InputEvent::MouseWheel { delta, .. } => CoreEvent::Wheel { dy: *delta },
        InputEvent::MouseMove { x, y, .. } => CoreEvent::MouseMove { x: *x as f64, y: *y as f64 },
        _ => return,
    }));
}

/// The cursor poll's `kuro-cursor` payload: pointer relative to the window (0..1 inside).
pub fn cursor(rel_x: f64, rel_y: f64, over_cat: bool) {
    send(Input::Core(CoreEvent::Cursor { rel_x, rel_y, over_cat }));
}

/// The virtual key of the 3D key under a window-relative point, for the webview's hover cursor and key clicks.
pub fn key_at(rel_x: f64, rel_y: f64) -> Option<u32> {
    if !ENABLED.load(Ordering::Relaxed) {
        return None;
    }
    KEY_AT_CALLS.fetch_add(1, Ordering::Relaxed);
    let mut cat = CAT.get()?.lock().ok()?;
    cat.key_at(rel_x * 2.0 - 1.0, rel_y * 2.0 - 1.0).and_then(vk_for_code)
}

/// A settings change: renderer on/off (shows or hides the view) and the frame cap.
pub fn settings(app: &AppHandle, renderer: &str, fps_cap: u16) {
    let enabled = renderer == "3d";
    if ENABLED.swap(enabled, Ordering::Relaxed) != enabled {
        send(Input::Enabled(enabled));
        let view = VIEW.load(Ordering::Relaxed);
        if view != 0 {
            // SAFETY: the view from `start`, on the main thread.
            let _ = app.run_on_main_thread(move || unsafe { view::set_hidden(view as *mut _, !enabled) });
        }
    }
    if FPS_CAP.swap(fps_cap as u32, Ordering::Relaxed) != fps_cap as u32 {
        send(Input::FpsCap(fps_cap as u32));
    }
}

pub fn window_event(event: &tauri::WindowEvent) {
    let size = match event {
        tauri::WindowEvent::Resized(size) => *size,
        tauri::WindowEvent::ScaleFactorChanged { scale_factor, new_inner_size, .. } => {
            SCALE.store((*scale_factor as f32).to_bits(), Ordering::Relaxed);
            *new_inner_size
        }
        _ => return,
    };
    send(Input::Resize { width_px: size.width, height_px: size.height, scale: f32::from_bits(SCALE.load(Ordering::Relaxed)) });
}

fn render_loop(instance: wgpu::Instance, surface: wgpu::Surface<'static>, rx: Receiver<Input>, cat: Arc<Mutex<Cat>>, (width, height, mut scale): (u32, u32, f32), mut enabled: bool) {
    let caps = cat.lock().unwrap().draw_list().caps.len();
    let mut gpu = match gpu::Gpu::new(&instance, surface, width, height, cat.lock().unwrap().meshes(), caps) {
        Ok(g) => g,
        Err(e) => {
            // shortcut: a webview that already asked keeps its empty native branch until the next launch.
            READY.store(false, Ordering::Relaxed);
            eprintln!("native3d: gpu: {e}");
            return;
        }
    };
    let t0 = Instant::now();
    let now = || t0.elapsed().as_secs_f64() * 1000.0;
    let (mut last_frame, mut next_due) = (f64::NEG_INFINITY, 0.0);
    let mut times: Vec<f64> = Vec::new();
    let mut last_report = now();
    loop {
        let first = if enabled {
            match rx.recv_timeout(Duration::from_secs_f64((next_due - now()).max(0.0) / 1000.0)) {
                Ok(ev) => Some(ev),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        } else {
            // Renderer off: no frames until it is switched back on.
            match rx.recv() {
                Ok(ev) => Some(ev),
                Err(_) => return,
            }
        };
        for ev in first.into_iter().chain(rx.try_iter()) {
            match ev {
                Input::Enabled(on) => {
                    enabled = on;
                    next_due = 0.0;
                }
                Input::Resize { width_px, height_px, scale: s } => {
                    scale = s;
                    gpu.resize(width_px, height_px);
                    cat.lock().unwrap().resize(width_px, height_px, s);
                    next_due = 0.0;
                }
                Input::FpsCap(cap) => cat.lock().unwrap().set_fps_cap(cap),
                Input::Core(ev) => cat.lock().unwrap().handle(&ev, now()),
            }
        }
        if !enabled {
            continue;
        }
        let t = now();
        if t >= next_due {
            let started = Instant::now();
            let list = {
                let mut c = cat.lock().unwrap();
                c.animate(t);
                for mesh in c.take_dirty() {
                    gpu.upload(mesh, &c.meshes()[mesh]);
                }
                c.draw_list()
            };
            if gpu.render(&list, scale.min(2.0)) {
                times.push(started.elapsed().as_secs_f64() * 1000.0);
            }
            last_frame = t;
        }
        next_due = last_frame + cat.lock().unwrap().frame_gap_ms(now());
        if t - last_report >= 10_000.0 {
            let calls = KEY_AT_CALLS.swap(0, Ordering::Relaxed);
            if !times.is_empty() {
                times.sort_by(f64::total_cmp);
                let avg = times.iter().sum::<f64>() / times.len() as f64;
                let p95 = times[(times.len() * 95 / 100).min(times.len() - 1)];
                eprintln!("native3d: frames={} avg_ms={avg:.3} p95_ms={p95:.3} key_at={calls}", times.len());
            }
            times.clear();
            last_report = t;
        }
    }
}
