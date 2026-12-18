//! K100: while an app records from the microphone (a call), the cat goes to the nearest screen edge and makes no
//! sound. Only the device state is read: no microphone, Accessibility or admin permission is needed.
//! - macOS 14.2+: CoreAudio's process list, any process with input running; older: any input device running.
//! - Windows 10 1903+: the per-app "last used" keys the taskbar's microphone icon comes from.

use crate::config::AppSettings;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

static CALL_ACTIVE: AtomicBool = AtomicBool::new(false);

/// A call is on (and the switch is on): no sound plays.
pub fn is_call_active() -> bool {
    CALL_ACTIVE.load(Ordering::Relaxed)
}

/// Polls in a row the microphone must hold a new state: a short recording or a quick check does not count.
const STEADY_POLLS: u8 = 3;

#[derive(Default)]
struct Debounce {
    on: bool,
    streak: u8,
}

impl Debounce {
    /// One poll; `Some(state)` when the call state flips.
    fn step(&mut self, mic: bool) -> Option<bool> {
        if mic == self.on {
            self.streak = 0;
            return None;
        }
        self.streak += 1;
        if self.streak < STEADY_POLLS {
            return None;
        }
        self.on = mic;
        self.streak = 0;
        Some(mic)
    }
}

pub fn start_call_watcher(app: AppHandle, settings: Arc<Mutex<AppSettings>>) {
    std::thread::spawn(move || {
        let mut call = Debounce::default();
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let enabled = settings.lock().map(|s| s.hide_in_calls).unwrap_or(false);
            let change = call.step(enabled && mic_in_use());
            if let Some(on) = change {
                let _ = app.emit("kuro-call-active", on);
            }
            match change {
                Some(true) => {
                    CALL_ACTIVE.store(true, Ordering::Relaxed);
                    // Not back when the call ends, and not again if the user drags it out mid-call.
                    let peeking = app.state::<crate::AppState>().peek_edge.lock().map(|e| *e != "none").unwrap_or(true);
                    if !peeking {
                        crate::window::drag::peek_to_nearest_edge(&app);
                    }
                }
                Some(false) => CALL_ACTIVE.store(false, Ordering::Relaxed),
                None => {}
            }
        }
    });
}

#[cfg(target_os = "macos")]
fn mic_in_use() -> bool {
    use std::ffi::c_void;

    #[repr(C)]
    struct Address {
        selector: u32,
        scope: u32,
        element: u32,
    }
    #[link(name = "CoreAudio", kind = "framework")]
    extern "C" {
        fn AudioObjectGetPropertyDataSize(id: u32, addr: *const Address, qual_size: u32, qual: *const c_void, size: *mut u32) -> i32;
        fn AudioObjectGetPropertyData(id: u32, addr: *const Address, qual_size: u32, qual: *const c_void, size: *mut u32, data: *mut c_void) -> i32;
    }
    const fn cc(s: &[u8; 4]) -> u32 {
        u32::from_be_bytes(*s)
    }
    const SYSTEM: u32 = 1;
    const GLOBAL: u32 = cc(b"glob");
    let addr = |selector, scope| Address { selector, scope, element: 0 };
    let size_of = |id, a: &Address| {
        let mut size = 0u32;
        // SAFETY: CoreAudio writes one u32 into `size`.
        (unsafe { AudioObjectGetPropertyDataSize(id, a, 0, std::ptr::null(), &mut size) } == 0).then_some(size)
    };
    let ids = |id, selector| -> Option<Vec<u32>> {
        let a = addr(selector, GLOBAL);
        let mut size = size_of(id, &a)?;
        let mut out = vec![0u32; size as usize / 4];
        // SAFETY: `out` holds `size` bytes.
        let st = unsafe { AudioObjectGetPropertyData(id, &a, 0, std::ptr::null(), &mut size, out.as_mut_ptr().cast()) };
        out.truncate(size as usize / 4);
        (st == 0).then_some(out)
    };
    let flag = |id, selector| {
        let (mut v, mut size) = (0u32, 4u32);
        // SAFETY: a u32 property into a u32.
        let st = unsafe { AudioObjectGetPropertyData(id, &addr(selector, GLOBAL), 0, std::ptr::null(), &mut size, (&mut v as *mut u32).cast()) };
        st == 0 && v != 0
    };
    // macOS 14.2+ (kAudioHardwarePropertyProcessObjectList, kAudioProcessPropertyIsRunningInput).
    if let Some(procs) = ids(SYSTEM, cc(b"prs#")) {
        return procs.into_iter().any(|p| flag(p, cc(b"piri")));
    }
    // shortcut: a headset with mic and speaker in one device counts while it only plays, until macOS 14.2.
    ids(SYSTEM, cc(b"dev#")).unwrap_or_default().into_iter().any(|d| {
        size_of(d, &addr(cc(b"stm#"), cc(b"inpt"))).is_some_and(|n| n > 0) && flag(d, cc(b"gone"))
    })
}

#[cfg(windows)]
fn mic_in_use() -> bool {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, REG_QWORD,
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
    fn qword(key: HKEY, name: &str) -> Option<u64> {
        let (mut v, mut size, mut ty) = (0u64, 8u32, 0u32);
        let name = wide(name);
        // SAFETY: a QWORD into a u64; the type is checked below.
        let st = unsafe { RegQueryValueExW(key, name.as_ptr(), std::ptr::null(), &mut ty, (&mut v as *mut u64).cast(), &mut size) };
        (st == ERROR_SUCCESS && ty == REG_QWORD).then_some(v)
    }
    /// An app key (or one under `NonPackaged`) started using the microphone and has not stopped.
    fn in_use(parent: HKEY, path: &[u16], depth: u8) -> bool {
        let mut key: HKEY = std::ptr::null_mut();
        // SAFETY: `path` ends in a NUL; the key is closed below.
        if unsafe { RegOpenKeyExW(parent, path.as_ptr(), 0, KEY_READ, &mut key) } != ERROR_SUCCESS {
            return false;
        }
        let mut found = qword(key, "LastUsedTimeStop") == Some(0) && qword(key, "LastUsedTimeStart").is_some_and(|t| t > 0);
        let mut i = 0;
        while !found && depth < 2 {
            let mut name = [0u16; 512];
            let mut len = name.len() as u32;
            // SAFETY: `name` holds `len` characters.
            let st = unsafe {
                RegEnumKeyExW(key, i, name.as_mut_ptr(), &mut len, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())
            };
            if st != ERROR_SUCCESS {
                break;
            }
            let mut sub = name[..len as usize].to_vec();
            sub.push(0);
            found = in_use(key, &sub, depth + 1);
            i += 1;
        }
        // SAFETY: opened above.
        unsafe { RegCloseKey(key) };
        found
    }
    in_use(
        HKEY_CURRENT_USER,
        &wide(r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone"),
        0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_needs_the_mic_steady_both_ways() {
        let mut d = Debounce::default();
        assert_eq!(d.step(true), None);
        assert_eq!(d.step(false), None, "a blip resets");
        assert_eq!(d.step(true), None);
        assert_eq!(d.step(true), None);
        assert_eq!(d.step(true), Some(true));
        assert_eq!(d.step(true), None);
        assert_eq!(d.step(false), None);
        assert_eq!(d.step(false), None);
        assert_eq!(d.step(false), Some(false));
    }
}
