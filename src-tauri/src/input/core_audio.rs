//! CoreAudio's properties as numbers, lists and strings, for the call check (K100) and the music check (K131). They
//! need no permission.
use super::steady::Changed;
use objc2_core_foundation::{CFRetained, CFString};
use std::collections::HashMap;
use std::ffi::c_void;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{LazyLock, Mutex, PoisonError};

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
    fn AudioObjectAddPropertyListener(id: u32, addr: *const Address, listener: Callback, client: *mut c_void) -> i32;
    fn AudioObjectRemovePropertyListener(id: u32, addr: *const Address, listener: Callback, client: *mut c_void) -> i32;
}

type Callback = extern "C" fn(id: u32, count: u32, addrs: *const Address, client: *mut c_void) -> i32;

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

type Tell = (Sender<Changed>, Changed);

/// Whom each listener tells, and what. CoreAudio gets the key and not a pointer: a call that is under way while its
/// listener is removed finds nothing here.
static TELLS: LazyLock<Mutex<HashMap<usize, Tell>>> = LazyLock::new(Mutex::default);

/// A property that is listened to, until this is dropped.
pub struct Listening {
    id: u32,
    addr: Address,
    key: usize,
}

extern "C" fn call(_: u32, _: u32, _: *const Address, client: *mut c_void) -> i32 {
    if let Some((tx, what)) = TELLS.lock().unwrap_or_else(PoisonError::into_inner).get(&(client as usize)) {
        let _ = tx.send(*what);
    }
    0
}

/// Tells `tx` of each change of the property, from CoreAudio's own thread; None when the object does not have it.
pub fn listen(id: u32, selector: u32, scope: u32, tx: &Sender<Changed>, what: Changed) -> Option<Listening> {
    static NEXT: AtomicUsize = AtomicUsize::new(1);
    let key = NEXT.fetch_add(1, Ordering::Relaxed);
    TELLS.lock().unwrap_or_else(PoisonError::into_inner).insert(key, (tx.clone(), what));
    let listening = Listening { id, addr: addr(selector, scope), key };
    // SAFETY: `call` may run on any thread and takes `client` for a number.
    (unsafe { AudioObjectAddPropertyListener(id, &listening.addr, call, key as *mut c_void) } == 0).then_some(listening)
}

impl Drop for Listening {
    fn drop(&mut self) {
        // Without the lock on TELLS: CoreAudio may wait here for a call that wants it.
        // SAFETY: as in `listen`; an object that is gone or a listener that was not taken is only an error code.
        unsafe { AudioObjectRemovePropertyListener(self.id, &self.addr, call, self.key as *mut c_void) };
        TELLS.lock().unwrap_or_else(PoisonError::into_inner).remove(&self.key);
    }
}

/// Every process with audio; None before macOS 14.2 (kAudioHardwarePropertyProcessObjectList).
pub fn processes() -> Option<Vec<u32>> {
    ids(SYSTEM, cc(b"prs#"))
}

/// The processes with audio, each listened to for its start and stop, until this is dropped.
pub struct Processes {
    pub known: HashMap<u32, Vec<Listening>>,
    tx: Sender<Changed>,
    _list: Option<Listening>,
}

impl Processes {
    /// None before macOS 14.2.
    pub fn new(tx: Sender<Changed>) -> Option<Processes> {
        processes()?;
        let list = listen(SYSTEM, cc(b"prs#"), GLOBAL, &tx, Changed::List);
        Some(Processes { known: HashMap::new(), tx, _list: list })
    }

    pub fn watch_new(&mut self) {
        // A read that failed is no empty list: what is listened to stays.
        let Some(now) = processes() else { return };
        self.known.retain(|p, _| now.contains(p));
        for p in now {
            // kAudioProcessPropertyIsRunning: IsRunningOutput tells of no change (macOS 27). An app that plays and then
            // opens the microphone keeps running: IsRunningInput and its input devices (kAudioProcessPropertyDevices).
            self.known.entry(p).or_insert_with(|| {
                [(cc(b"pir?"), GLOBAL), (cc(b"piri"), GLOBAL), (cc(b"pdv#"), INPUT)]
                    .into_iter()
                    .filter_map(|(selector, scope)| listen(p, selector, scope, &self.tx, Changed::State))
                    .collect()
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    extern "C" {
        fn AudioObjectSetPropertyData(id: u32, addr: *const Address, qual_size: u32, qual: *const c_void, size: u32, data: *const c_void) -> i32;
    }

    fn listeners() -> usize {
        TELLS.lock().unwrap().len()
    }

    /// The music check's listeners come and go with its switch; the call check's stay, and still tell.
    #[test]
    fn dropped_listeners_leave_nothing_and_touch_no_others() {
        // kAudioHardwarePropertyUnloadingIsAllowed: this process's own, and nothing that can be heard.
        let own = cc(b"unld");
        let set = |v: u32| {
            // SAFETY: a u32 property from a u32.
            assert_eq!(unsafe { AudioObjectSetPropertyData(SYSTEM, &addr(own, GLOBAL), 0, std::ptr::null(), 4, (&v as *const u32).cast()) }, 0);
        };
        let ((call_tx, call_rx), (music_tx, music_rx)) = (channel(), channel());
        let mut calls = Processes::new(call_tx.clone());
        calls.iter_mut().for_each(Processes::watch_new);
        let _call = listen(SYSTEM, own, GLOBAL, &call_tx, Changed::State).unwrap();
        let before = listeners();
        for round in 0..3 {
            let mut music = Processes::new(music_tx.clone());
            music.iter_mut().for_each(Processes::watch_new);
            let one = listen(SYSTEM, own, GLOBAL, &music_tx, Changed::State).unwrap();
            assert!(listeners() > before);
            set(round % 2);
            assert!(music_rx.recv_timeout(Duration::from_secs(5)).is_ok(), "on");
            drop((music, one));
            assert_eq!(listeners(), before);
            while music_rx.try_recv().is_ok() {}
            while call_rx.try_recv().is_ok() {}
            set((round + 1) % 2);
            assert!(call_rx.recv_timeout(Duration::from_secs(5)).is_ok(), "the call check still hears");
            assert!(music_rx.try_recv().is_err(), "off");
        }
    }
}
