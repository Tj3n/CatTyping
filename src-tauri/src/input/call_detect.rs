//! K100: while an app records from the microphone (a call), the cat goes to the nearest screen edge and makes no
//! sound. Only the device state is read: no microphone, Accessibility or admin permission is needed. The system tells
//! of each change (K131), so nothing polls.
//! - macOS 14.2+: CoreAudio's process list, any process with input running; older: any input device running.
//! - Windows 10 1903+: the per-app "last used" keys the taskbar's microphone icon comes from.

use super::steady::{follow, Changed, Watched};
use crate::config::AppSettings;
#[cfg(target_os = "macos")]
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Listener, Manager};

static CALL_ACTIVE: AtomicBool = AtomicBool::new(false);
/// The switch, `hide_in_calls`.
static ENABLED: AtomicBool = AtomicBool::new(false);

/// A call is on (and the switch is on): no sound plays.
pub fn is_call_active() -> bool {
    CALL_ACTIVE.load(Ordering::Relaxed)
}

/// How long the microphone must hold a new state: a short recording or a quick check does not count.
const STEADY: Duration = Duration::from_secs(3);

pub fn start_call_watcher(app: AppHandle, settings: Arc<Mutex<AppSettings>>) {
    let (tx, rx) = channel();
    let switched = tx.clone();
    app.listen("kuro-settings", move |event| {
        if let Ok(s) = serde_json::from_str::<AppSettings>(event.payload()) {
            if ENABLED.swap(s.hide_in_calls, Ordering::Relaxed) != s.hide_in_calls {
                let _ = switched.send(Changed::State);
            }
        }
    });
    ENABLED.store(settings.lock().map(|s| s.hide_in_calls).unwrap_or(false), Ordering::Relaxed);
    std::thread::spawn(move || {
        let mut mic = Mic::new(tx);
        mic.watch_new();
        follow(false, STEADY, STEADY, &rx, &mut mic, || true, |on| {
            CALL_ACTIVE.store(on, Ordering::Relaxed);
            let _ = app.emit("kuro-call-active", on);
            // Not back when the call ends, and not again if the user drags it out mid-call.
            if on && app.state::<crate::AppState>().peek_edge.lock().is_ok_and(|e| *e == "none") {
                crate::window::drag::peek_to_nearest_edge(&app);
            }
        });
    });
}

#[cfg(target_os = "macos")]
struct Mic {
    /// None before macOS 14.2.
    processes: Option<super::core_audio::Processes>,
    /// The input devices that are listened to.
    devices: HashMap<u32, Option<super::core_audio::Listening>>,
    _list: Option<super::core_audio::Listening>,
    tx: Sender<Changed>,
}

#[cfg(target_os = "macos")]
impl Mic {
    fn new(tx: Sender<Changed>) -> Mic {
        use super::core_audio::{cc, listen, Processes, GLOBAL, SYSTEM};
        let list = listen(SYSTEM, cc(b"dev#"), GLOBAL, &tx, Changed::List);
        Mic { processes: Processes::new(tx.clone()), devices: HashMap::new(), _list: list, tx }
    }
}

#[cfg(target_os = "macos")]
impl Watched for Mic {
    fn watch_new(&mut self) {
        use super::core_audio::{cc, listen, GLOBAL};
        if let Some(p) = &mut self.processes {
            p.watch_new();
        }
        let Some(now) = input_devices() else { return };
        self.devices.retain(|d, _| now.contains(d));
        for d in now {
            self.devices.entry(d).or_insert_with(|| listen(d, cc(b"gone"), GLOBAL, &self.tx, Changed::State));
        }
    }

    fn on(&self) -> bool {
        ENABLED.load(Ordering::Relaxed) && mic_in_use()
    }
}

#[cfg(target_os = "macos")]
fn input_devices() -> Option<Vec<u32>> {
    use super::core_audio::{cc, ids, size_of, INPUT, SYSTEM};
    let mut devices = ids(SYSTEM, cc(b"dev#"))?;
    devices.retain(|&d| size_of(d, cc(b"stm#"), INPUT).is_some_and(|n| n > 0));
    Some(devices)
}

#[cfg(target_os = "macos")]
pub(super) fn mic_in_use() -> bool {
    use super::core_audio::{cc, flag, processes};
    // macOS 14.2+ (kAudioProcessPropertyIsRunningInput).
    if let Some(procs) = processes() {
        return procs.into_iter().any(|p| flag(p, cc(b"piri")));
    }
    // shortcut: a headset with mic and speaker in one device counts while it only plays, until macOS 14.2.
    input_devices().unwrap_or_default().into_iter().any(|d| flag(d, cc(b"gone")))
}

#[cfg(windows)]
const MIC_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone";

#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
struct Mic;

#[cfg(windows)]
impl Mic {
    /// A thread sleeps in Windows until something under the microphone's keys changes.
    fn new(tx: Sender<Changed>) -> Mic {
        use windows_sys::Win32::Foundation::ERROR_SUCCESS;
        use windows_sys::Win32::System::Registry::{
            RegCloseKey, RegNotifyChangeKeyValue, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, KEY_NOTIFY, REG_NOTIFY_CHANGE_LAST_SET,
            REG_NOTIFY_CHANGE_NAME,
        };
        std::thread::spawn(move || {
            let mut key: HKEY = std::ptr::null_mut();
            // SAFETY: the path ends in a NUL; the key is closed below.
            if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, wide(MIC_KEY).as_ptr(), 0, KEY_NOTIFY, &mut key) } != ERROR_SUCCESS {
                return;
            }
            let what = REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET;
            // SAFETY: an open key; without an event the call returns at the next change under it.
            while unsafe { RegNotifyChangeKeyValue(key, 1, what, std::ptr::null_mut(), 0) } == ERROR_SUCCESS {
                if tx.send(Changed::State).is_err() {
                    break;
                }
            }
            // SAFETY: opened above.
            unsafe { RegCloseKey(key) };
        });
        Mic
    }
}

#[cfg(windows)]
impl Watched for Mic {
    fn watch_new(&mut self) {}

    fn on(&self) -> bool {
        ENABLED.load(Ordering::Relaxed) && mic_in_use()
    }
}

#[cfg(windows)]
pub(super) fn mic_in_use() -> bool {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, REG_QWORD,
    };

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
    in_use(HKEY_CURRENT_USER, &wide(MIC_KEY), 0)
}
