//! CoreAudio's properties as numbers, lists and strings, for the call check (K100) and the music check (K131). They
//! need no permission.
use super::steady::Changed;
use objc2_core_foundation::{CFRetained, CFString};
use std::ffi::c_void;
use std::ptr::NonNull;
use std::sync::mpsc::Sender;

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
    fn AudioObjectAddPropertyListener(id: u32, addr: *const Address, listener: Listener, client: *mut c_void) -> i32;
}

type Listener = extern "C" fn(id: u32, count: u32, addrs: *const Address, client: *mut c_void) -> i32;

/// kAudioObjectSystemObject.
pub const SYSTEM: u32 = 1;
pub const GLOBAL: u32 = cc(b"glob");
pub const INPUT: u32 = cc(b"inpt");

pub const fn cc(s: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*s)
}

fn addr(selector: u32, scope: u32) -> Address {
    Address { selector, scope, element: 0 }
}

/// The property's size in bytes; None when the object does not have it.
pub fn size_of(id: u32, selector: u32, scope: u32) -> Option<u32> {
    let mut size = 0u32;
    // SAFETY: CoreAudio writes one u32 into `size`.
    (unsafe { AudioObjectGetPropertyDataSize(id, &addr(selector, scope), 0, std::ptr::null(), &mut size) } == 0).then_some(size)
}

pub fn ids(id: u32, selector: u32) -> Option<Vec<u32>> {
    let mut size = size_of(id, selector, GLOBAL)?;
    let mut out = vec![0u32; size as usize / 4];
    // SAFETY: `out` holds `size` bytes.
    let st = unsafe { AudioObjectGetPropertyData(id, &addr(selector, GLOBAL), 0, std::ptr::null(), &mut size, out.as_mut_ptr().cast()) };
    out.truncate(size as usize / 4);
    (st == 0).then_some(out)
}

pub fn flag(id: u32, selector: u32) -> bool {
    let (mut v, mut size) = (0u32, 4u32);
    // SAFETY: a u32 property into a u32.
    let st = unsafe { AudioObjectGetPropertyData(id, &addr(selector, GLOBAL), 0, std::ptr::null(), &mut size, (&mut v as *mut u32).cast()) };
    st == 0 && v != 0
}

pub fn string(id: u32, selector: u32) -> Option<String> {
    let mut v: *mut CFString = std::ptr::null_mut();
    let mut size = std::mem::size_of::<*mut CFString>() as u32;
    // SAFETY: a CFString property into a pointer; the caller owns the string it gets.
    let st = unsafe { AudioObjectGetPropertyData(id, &addr(selector, GLOBAL), 0, std::ptr::null(), &mut size, (&mut v as *mut *mut CFString).cast()) };
    let v = NonNull::new(v).filter(|_| st == 0)?;
    // SAFETY: as above, one reference that is ours.
    Some(unsafe { CFRetained::from_raw(v) }.to_string())
}

pub type OnChange = &'static (dyn Fn() + Send + Sync);

/// A callback that tells `tx`; it stays for the app's life, as the watchers do.
pub fn telling(tx: &Sender<Changed>, what: fn() -> Changed) -> OnChange {
    let tx = tx.clone();
    Box::leak(Box::new(move || drop(tx.send(what()))))
}

/// Calls `changed` on CoreAudio's own thread at each change of the property, for as long as the object lives.
pub fn listen(id: u32, selector: u32, scope: u32, changed: OnChange) {
    extern "C" fn call(_: u32, _: u32, _: *const Address, client: *mut c_void) -> i32 {
        // SAFETY: the box leaked below, never freed.
        unsafe { (*client.cast::<OnChange>())() };
        0
    }
    let client = Box::into_raw(Box::new(changed)).cast();
    // SAFETY: `client` lives for good, and what it points to may be called from any thread.
    if unsafe { AudioObjectAddPropertyListener(id, &addr(selector, scope), call, client) } != 0 {
        // SAFETY: the listener was not taken, so the box is still ours.
        drop(unsafe { Box::from_raw(client.cast::<OnChange>()) });
    }
}

/// Every process with audio; None before macOS 14.2 (kAudioHardwarePropertyProcessObjectList).
pub fn processes() -> Option<Vec<u32>> {
    ids(SYSTEM, cc(b"prs#"))
}

/// The processes with audio, each listened to for its start and stop.
pub struct Processes {
    pub known: Vec<u32>,
    state: OnChange,
}

impl Processes {
    /// None before macOS 14.2.
    pub fn new(tx: Sender<Changed>) -> Option<Processes> {
        processes()?;
        listen(SYSTEM, cc(b"prs#"), GLOBAL, telling(&tx, || Changed::List));
        Some(Processes { known: Vec::new(), state: telling(&tx, || Changed::State) })
    }

    pub fn watch_new(&mut self) {
        let now = processes().unwrap_or_default();
        for p in now.iter().filter(|p| !self.known.contains(p)) {
            // kAudioProcessPropertyIsRunning: IsRunningOutput tells of no change (macOS 27). An app that plays and then
            // opens the microphone keeps running: IsRunningInput and its input devices (kAudioProcessPropertyDevices).
            for (selector, scope) in [(cc(b"pir?"), GLOBAL), (cc(b"piri"), GLOBAL), (cc(b"pdv#"), INPUT)] {
                listen(*p, selector, scope, self.state);
            }
        }
        self.known = now;
    }
}
