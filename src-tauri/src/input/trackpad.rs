use crate::AppState;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};
use tauri::{AppHandle, Emitter, Listener, Manager};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct PadPoint {
    id: i32,
    x: f32,
    y: f32,
}

impl PadPoint {
    /// The point as fractions of the pad (the native 3D runtime's trackpad).
    pub(crate) fn xy(&self) -> (f64, f64) {
        (self.x as f64, self.y as f64)
    }
}

extern "C" {
    fn kc_pad_start() -> i32;
    fn kc_pad_stop();
    fn kc_pad_device_count() -> i32;
    fn kc_pad_snapshot(out: *mut PadPoint) -> i32;
    fn kc_pad_click(out: *mut PadPoint) -> bool;
    fn kc_pad_ms_since_contact() -> i64;
}

pub static UNAVAILABLE: AtomicBool = AtomicBool::new(false);

/// Auto pointer mode: show the trackpad while fingers move the cursor, the mouse otherwise.
static AUTO: AtomicBool = AtomicBool::new(false);
/// Auto mode's current verdict (true = trackpad), sent to the pet as `kuro-pointer-device`.
static AUTO_PAD: AtomicBool = AtomicBool::new(false);
/// Consecutive pointer moves that disagree with AUTO_PAD; the verdict flips at AUTO_FLIP_MOVES.
static AUTO_STREAK: AtomicU8 = AtomicU8::new(0);
static WAKE: OnceLock<Mutex<mpsc::Sender<Msg>>> = OnceLock::new();
static APP: OnceLock<AppHandle> = OnceLock::new();

/// A cursor move counts as trackpad-driven when a finger was down this recently.
const AUTO_CONTACT_MS: i64 = 150;
/// Moves (about 30 per second after coalescing) needed before the verdict flips.
const AUTO_FLIP_MOVES: u8 = 3;

enum Msg {
    Settings { enabled: bool, auto: bool },
    Wake,
}

pub fn click_point() -> Option<PadPoint> {
    let mut point = PadPoint::default();
    (!crate::input::hook::trackpad_suspended() && unsafe { kc_pad_click(&mut point) }).then_some(point)
}

/// Called by the input dispatcher for every coalesced cursor move.
pub fn on_pointer_move() {
    if !AUTO.load(Ordering::Relaxed) {
        return;
    }
    let since = unsafe { kc_pad_ms_since_contact() };
    let current = AUTO_PAD.load(Ordering::Relaxed);
    let (verdict, streak) = next_verdict(current, since, AUTO_STREAK.load(Ordering::Relaxed));
    AUTO_STREAK.store(streak, Ordering::Relaxed);
    if verdict != current {
        set_auto_pad(verdict);
    }
}

/// One cursor move's effect on the auto verdict: `since_contact_ms` is the time since a finger
/// last touched the trackpad (-1 = never). Returns the new verdict and disagreeing-move streak.
fn next_verdict(current_pad: bool, since_contact_ms: i64, streak: u8) -> (bool, u8) {
    let from_pad = (0..AUTO_CONTACT_MS).contains(&since_contact_ms);
    if from_pad == current_pad {
        return (current_pad, 0);
    }
    if streak + 1 >= AUTO_FLIP_MOVES {
        (from_pad, 0)
    } else {
        (current_pad, streak + 1)
    }
}

fn set_auto_pad(pad: bool) {
    if AUTO_PAD.swap(pad, Ordering::Relaxed) == pad {
        return;
    }
    if let Some(app) = APP.get() {
        let _ = app.emit("kuro-pointer-device", pad);
    }
    // Wake the worker so it starts (or stops) streaming finger points right away.
    if let Some(wake) = WAKE.get() {
        let _ = wake.lock().unwrap().send(Msg::Wake);
    }
}

pub fn watch(app: AppHandle) {
    let settings = app.state::<AppState>().settings.clone();
    let (send, recv) = mpsc::channel();
    let _ = WAKE.set(Mutex::new(send.clone()));
    let _ = APP.set(app.clone());
    app.listen("kuro-settings", move |event| {
        if let Ok(value) = serde_json::from_str::<crate::config::AppSettings>(event.payload()) {
            let _ = send.send(Msg::Settings {
                enabled: value.trackpad_enabled,
                auto: value.pointer_auto,
            });
        }
    });
    std::thread::spawn(move || {
        let (mut enabled, mut auto) = {
            let s = settings.lock().unwrap();
            (s.trackpad_enabled, s.pointer_auto)
        };
        AUTO.store(auto, Ordering::Relaxed);
        let mut active = false;
        let mut bound_devices: i32 = -1;
        let mut last_wall = SystemTime::now();
        let mut last_hotplug_check = Instant::now();
        let mut previous = Vec::new();
        let mut sample = [PadPoint::default(); 16];
        loop {
            let now = Instant::now();
            let wall_now = SystemTime::now();
            // Recover seamlessly after macOS sleep/wake (Instant pauses during sleep, SystemTime advances).
            if active
                && wall_now
                    .duration_since(last_wall)
                    .map(|d| d > Duration::from_secs(3))
                    .unwrap_or(false)
            {
                unsafe { kc_pad_stop() };
                active = false;
                bound_devices = -1;
            }
            last_wall = wall_now;

            // Auto mode keeps the sensor bound (to see fingers) but streams points only while
            // the trackpad is the detected pointer.
            let wanted = (enabled || auto) && !crate::input::hook::trackpad_suspended();
            let show_pad = if auto { AUTO_PAD.load(Ordering::Relaxed) } else { enabled };
            // Periodically detect Bluetooth/USB Magic Trackpad connect/disconnect while idle.
            if wanted
                && active
                && previous.is_empty()
                && now.saturating_duration_since(last_hotplug_check) >= Duration::from_secs(4)
            {
                last_hotplug_check = now;
                let current_devices = unsafe { kc_pad_device_count() };
                if current_devices >= 0 && current_devices != bound_devices {
                    unsafe { kc_pad_stop() };
                    active = false;
                    bound_devices = -1;
                }
            }

            if wanted && !active {
                active = unsafe { kc_pad_start() } == 0;
                bound_devices = if active {
                    unsafe { kc_pad_device_count() }
                } else {
                    -1
                };
                last_hotplug_check = now;
            } else if !wanted && active {
                unsafe { kc_pad_stop() };
                active = false;
                bound_devices = -1;
            }
            if !active || !auto {
                set_auto_pad(false);
            }
            // Only an explicit Trackpad choice reports a missing trackpad; Auto just stays on the mouse.
            let unavailable = enabled && !auto && wanted && !active;
            if UNAVAILABLE.swap(unavailable, Ordering::Relaxed) != unavailable {
                let _ = app.emit("kuro-trackpad-unavailable", unavailable);
            }
            let streaming = active && show_pad;
            let count = if streaming {
                (unsafe { kc_pad_snapshot(sample.as_mut_ptr()) }) as usize
            } else {
                0
            };
            let frame = &sample[..count.min(sample.len())];
            if previous.as_slice() != frame {
                previous.clear();
                previous.extend_from_slice(frame);
                let event = crate::input::hook::InputEvent::Trackpad {
                    points: previous.clone(),
                };
                let rt = app.try_state::<crate::runtime::RuntimeHandle>();
                if let Some(rt) = &rt {
                    rt.tap(&event);
                }
                // K54 (Tien, round 9): with the native 3D cat only Rust reads the contacts.
                if !rt.is_some_and(|rt| rt.active()) {
                    let _ = app.emit("kuro-input", event);
                }
            }
            let msg = if wanted {
                let delay = if streaming {
                    16
                } else if active {
                    4000
                } else if auto {
                    10_000
                } else if unavailable {
                    3000
                } else {
                    200
                };
                match recv.recv_timeout(Duration::from_millis(delay)) {
                    Ok(msg) => Some(msg),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            } else if let Ok(msg) = recv.recv() {
                Some(msg)
            } else {
                break;
            };
            if let Some(Msg::Settings { enabled: e, auto: a }) = msg {
                enabled = e;
                auto = a;
                AUTO.store(a, Ordering::Relaxed);
            }
        }
        if active {
            unsafe { kc_pad_stop() };
        }
    });
}

#[cfg(test)]
mod tests {
    use super::next_verdict;

    #[test]
    fn auto_verdict_flips_after_three_agreeing_moves() {
        // Mouse verdict, fingers on the trackpad: two moves keep the mouse, the third flips.
        assert_eq!(next_verdict(false, 20, 0), (false, 1));
        assert_eq!(next_verdict(false, 20, 1), (false, 2));
        assert_eq!(next_verdict(false, 20, 2), (true, 0));
        // A move that agrees with the verdict resets the streak.
        assert_eq!(next_verdict(true, 5, 2), (true, 0));
        // No recent contact (or none ever) counts as the mouse.
        assert_eq!(next_verdict(true, 150, 2), (false, 0));
        assert_eq!(next_verdict(true, -1, 0), (true, 1));
    }
}
