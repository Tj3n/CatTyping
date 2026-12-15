use super::*;

#[cfg(windows)]
pub(crate) fn win_elevated_webview2_user_data_folder(
    local_app_data: Option<&std::path::Path>,
    exe_dir: &std::path::Path,
) -> std::path::PathBuf {
    local_app_data
        .map(|base| base.join("com.tienvu.cat").join("EBWebView-Admin"))
        .unwrap_or_else(|| exe_dir.join("WebView2Data-Admin"))
}

#[cfg(windows)]
pub(crate) fn win_configure_local_webview2_runtime() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let Some(dir) = exe.parent() else {
        return;
    };
    if win_is_elevated() && std::env::var_os("WEBVIEW2_USER_DATA_FOLDER").is_none() {
        // Isolate elevated (High-integrity) WebView2 from the standard (Medium-integrity)
        // `EBWebView` profile so "Restart as Administrator" can never hit WebView2's cross-
        // integrity `E_ACCESSDENIED` / `ERROR_INVALID_STATE` lock conflict while the previous
        // non-elevated `msedgewebview2.exe` is still flushing disk (#98).
        let local_app_data = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from);
        let udf = win_elevated_webview2_user_data_folder(local_app_data.as_deref(), dir);
        let _ = std::fs::create_dir_all(&udf);
        std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &udf);
    }
}

/// Keeps the kill-on-close job object handle alive for the whole process lifetime.
/// The handle must never be closed: closing it is what triggers the kill, so it is the
/// job's only owner and dies with us (the kernel closes it on exit, which is the point).
#[cfg(windows)]
pub(crate) static WINDOWS_JOB_HANDLE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[cfg(windows)]
pub(crate) const WIN_JOB_LIMIT_FLAGS: u32 = {
    use windows_sys::Win32::System::JobObjects::{
        JOB_OBJECT_LIMIT_BREAKAWAY_OK, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_BREAKAWAY_OK
};

/// WebView2 spawns its `msedgewebview2.exe` browser/GPU/renderer helpers as ordinary
/// child processes. When CatTyping dies hard (crash or Task Manager "End task"), nothing
/// gets to run our exit code and the whole helper tree can survive as orphans.
///
/// Assigning ourselves to a `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` Job Object before Tauri
/// starts moves cleanup into the kernel (matching Electron/Chromium). We also set
/// `JOB_OBJECT_LIMIT_BREAKAWAY_OK` so children spawned with `CREATE_BREAKAWAY_FROM_JOB`
/// survive `app.exit(0)`.
#[cfg(windows)]
pub(crate) fn win_kill_webview2_children_on_exit() {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return;
        }
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        limits.BasicLimitInformation.LimitFlags = WIN_JOB_LIMIT_FLAGS;
        let configured = SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &limits as *const _ as *const core::ffi::c_void,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        if configured == 0 || AssignProcessToJobObject(job, GetCurrentProcess()) == 0 {
            // Best effort only: Windows 7 cannot nest job objects, so being launched from
            // a process that already owns a job (some terminals / installers) makes the
            // assignment fail. Leave the old behaviour untouched in that case.
            let _ = CloseHandle(job);
            return;
        }
        // Deliberately never closed: the handle must outlive everything else, because
        // closing it is precisely what fires the kill.
        WINDOWS_JOB_HANDLE.store(job as usize, Ordering::Relaxed);
    }
}

/// Process-lifetime single-instance guard (Fixes #74 duplicate tray icons/processes).
/// Note: `--mcp` stdio mode exits in `main.rs` before `run()`, so AI MCP clients are never blocked.
#[cfg(windows)]
pub(crate) static WINDOWS_SINGLE_INSTANCE_MUTEX: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

#[cfg(windows)]
pub(crate) const WIN_SINGLE_INSTANCE_MUTEX_NAME: &str = "Local\\CatTyping.SingleInstance.Mutex";
#[cfg(windows)]
pub(crate) const WIN_SINGLE_INSTANCE_WAKE_EVENT: &str = "Local\\CatTyping.ShowExisting.Event";

#[cfg(windows)]
pub(crate) fn win_try_acquire_named_mutex(name: &str) -> Result<usize, bool> {
    use windows_sys::Win32::Foundation::{
        CloseHandle, GetLastError, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS,
    };
    use windows_sys::Win32::System::Threading::CreateMutexW;

    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let handle = CreateMutexW(std::ptr::null(), 0, wide.as_ptr());
        let err = GetLastError();
        if handle.is_null() {
            if err == ERROR_ACCESS_DENIED {
                // Another (e.g. elevated admin) instance owns the mutex in this session.
                return Err(true);
            }
            // Unexpected OS error: fail open so we never prevent startup.
            return Err(false);
        }
        if err == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(handle);
            return Err(true);
        }
        Ok(handle as usize)
    }
}

#[cfg(windows)]
pub(crate) fn win_signal_existing_instance() {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenEventW, SetEvent};

    const EVENT_MODIFY_STATE: u32 = 0x0002;
    let wide: Vec<u16> = WIN_SINGLE_INSTANCE_WAKE_EVENT
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let ev = OpenEventW(EVENT_MODIFY_STATE, 0, wide.as_ptr());
        if !ev.is_null() {
            let _ = SetEvent(ev);
            let _ = CloseHandle(ev);
        }
    }
}

#[cfg(windows)]
pub(crate) fn win_start_single_instance_wake_listener(app: AppHandle) {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::WaitForSingleObject;

    const INFINITE: u32 = 0xFFFF_FFFF;
    const WAIT_OBJECT_0: u32 = 0;

    std::thread::spawn(move || {
        let ev = win_create_session_event(WIN_SINGLE_INSTANCE_WAKE_EVENT, false);
        if ev.is_null() {
            return;
        }
        loop {
            let wait_res = unsafe { WaitForSingleObject(ev, INFINITE) };
            if wait_res != WAIT_OBJECT_0 {
                break;
            }
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                wake_and_recover_pet_window(&handle);
            });
        }
        unsafe {
            let _ = CloseHandle(ev);
        }
    });
}

#[cfg(unix)]
pub(crate) fn unix_wait_for_previous_pid_if_requested() -> bool {
    extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    const ESRCH: i32 = 3;

    let mut wait_pid: Option<u32> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--wait-pid" {
            if let Some(pid_str) = args.next() {
                wait_pid = pid_str.parse::<u32>().ok();
            }
        }
    }

    let waited = wait_pid.is_some();
    if let Some(pid) = wait_pid {
        if pid != 0 && pid != std::process::id() && pid <= i32::MAX as u32 {
            let started = Instant::now();
            while started.elapsed() < Duration::from_secs(15) {
                let rc = unsafe { kill(pid as i32, 0) };
                if rc != 0 && std::io::Error::last_os_error().raw_os_error() == Some(ESRCH) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }
    waited
}

#[cfg(unix)]
pub(crate) fn unix_single_instance_slot() -> &'static Mutex<Option<std::fs::File>> {
    use std::sync::OnceLock;
    static SLOT: OnceLock<Mutex<Option<std::fs::File>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

pub(crate) fn acquire_single_instance_lock(wait_briefly: bool) -> bool {
    #[cfg(windows)]
    {
        let attempts = if wait_briefly { 80 } else { 1 };
        for i in 0..attempts {
            match win_try_acquire_named_mutex(WIN_SINGLE_INSTANCE_MUTEX_NAME) {
                Ok(handle) => {
                    WINDOWS_SINGLE_INSTANCE_MUTEX.store(handle, Ordering::Relaxed);
                    return true;
                }
                Err(true) => {
                    if i + 1 < attempts {
                        std::thread::sleep(Duration::from_millis(100));
                        continue;
                    }
                    win_signal_existing_instance();
                    return false;
                }
                Err(false) => return true,
            }
        }
        win_signal_existing_instance();
        false
    }
    #[cfg(unix)]
    {
        use std::fs::OpenOptions;
        use std::os::unix::io::AsRawFd;

        extern "C" {
            fn flock(fd: i32, operation: i32) -> i32;
        }
        const LOCK_EX: i32 = 2;
        const LOCK_NB: i32 = 4;

        let dir = config::app_data_dir();
        let _ = std::fs::create_dir_all(&dir);
        let lock_path = dir.join("kurocat.lock");
        let (attempts, delay_ms) = if wait_briefly { (80, 100) } else { (6, 60) };
        for i in 0..attempts {
            let Ok(file) = OpenOptions::new()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(&lock_path)
            else {
                return true;
            };
            let rc = unsafe { flock(file.as_raw_fd(), LOCK_EX | LOCK_NB) };
            if rc == 0 {
                if let Ok(mut guard) = unix_single_instance_slot().lock() {
                    *guard = Some(file);
                }
                return true;
            }
            if i + 1 < attempts {
                std::thread::sleep(Duration::from_millis(delay_ms));
            }
        }
        // Signal the already-running Unix/macOS instance to unhide and self-heal on screen (#104).
        let wake_path = dir.join("kurocat.wake");
        let _ = std::fs::write(
            &wake_path,
            format!("{}", std::process::id()),
        );
        false
    }
}

pub(crate) fn release_single_instance_lock() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
        let raw = WINDOWS_SINGLE_INSTANCE_MUTEX.swap(0, Ordering::AcqRel);
        if raw != 0 {
            unsafe {
                let _ = CloseHandle(raw as HANDLE);
            }
        }
    }
    #[cfg(unix)]
    {
        if let Ok(mut guard) = unix_single_instance_slot().lock() {
            *guard = None;
        }
    }
}
