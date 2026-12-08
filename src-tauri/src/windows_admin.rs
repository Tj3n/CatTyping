use super::*;

#[cfg(windows)]
pub fn win_is_elevated() -> bool {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::{BOOL, CloseHandle, HANDLE};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    #[link(name = "advapi32")]
    extern "system" {
        fn OpenProcessToken(
            process_handle: HANDLE,
            desired_access: u32,
            token_handle: *mut HANDLE,
        ) -> BOOL;
        fn GetTokenInformation(
            token_handle: HANDLE,
            token_information_class: u32,
            token_information: *mut c_void,
            token_information_length: u32,
            return_length: *mut u32,
        ) -> BOOL;
    }

    const TOKEN_QUERY: u32 = 0x0008;
    const TOKEN_ELEVATION_CLASS: u32 = 20;

    #[repr(C)]
    struct TokenElevation {
        token_is_elevated: u32,
    }

    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 || token.is_null() {
            return false;
        }
        let mut elevation = TokenElevation {
            token_is_elevated: 0,
        };
        let mut ret_len: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TOKEN_ELEVATION_CLASS,
            (&mut elevation as *mut TokenElevation).cast(),
            std::mem::size_of::<TokenElevation>() as u32,
            &mut ret_len,
        );
        let _ = CloseHandle(token);
        ok != 0 && elevation.token_is_elevated != 0
    }
}

#[cfg(windows)]
pub(crate) static WIN_ADMIN_RESTART_IN_PROGRESS: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
pub(crate) static WIN_HANDOFF_NONCE: AtomicU64 = AtomicU64::new(1);

#[cfg(windows)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct WinStartupHandoffArgs {
    pub(crate) wait_pid: Option<u32>,
    pub(crate) handoff_event: Option<String>,
    pub(crate) cleanup_old_exe: Option<String>,
}

#[cfg(windows)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct WinStartupHandoff {
    pub(crate) waited_for_prev: bool,
    pub(crate) prev_exited_cleanly: bool,
    pub(crate) had_handoff_event: bool,
}

#[cfg(windows)]
pub(crate) fn parse_win_startup_handoff_args<I, S>(args: I) -> WinStartupHandoffArgs
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut parsed = WinStartupHandoffArgs::default();
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_ref() {
            "--wait-pid" => {
                if let Some(pid_str) = iter.next() {
                    parsed.wait_pid = pid_str.as_ref().parse::<u32>().ok();
                }
            }
            "--handoff-event" => {
                if let Some(ev_name) = iter.next() {
                    let trimmed = ev_name.as_ref().trim();
                    if !trimmed.is_empty() {
                        parsed.handoff_event = Some(trimmed.to_string());
                    }
                }
            }
            "--cleanup-old-exe" => {
                if let Some(path) = iter.next() {
                    let trimmed = path.as_ref().trim();
                    if !trimmed.is_empty() {
                        parsed.cleanup_old_exe = Some(trimmed.to_string());
                    }
                }
            }
            _ => {}
        }
    }
    parsed
}

/// Creates a per-session named Win32 Event (`Local\...`) with a permissive DACL so both
/// standard-integrity and elevated (or cross-admin-credential UAC) CatTyping processes within
/// the same interactive logon session can reliably signal each other.
#[cfg(windows)]
pub(crate) fn win_create_session_event(
    name: &str,
    manual_reset: bool,
) -> windows_sys::Win32::Foundation::HANDLE {
    use windows_sys::Win32::Security::{
        InitializeSecurityDescriptor, SetSecurityDescriptorDacl, SECURITY_ATTRIBUTES,
        SECURITY_DESCRIPTOR,
    };
    use windows_sys::Win32::System::Threading::CreateEventW;

    const SECURITY_DESCRIPTOR_REVISION: u32 = 1;
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let mut sd: SECURITY_DESCRIPTOR = std::mem::zeroed();
        let sd_ok = InitializeSecurityDescriptor(
            (&mut sd as *mut SECURITY_DESCRIPTOR).cast(),
            SECURITY_DESCRIPTOR_REVISION,
        ) != 0
            && SetSecurityDescriptorDacl(
                (&mut sd as *mut SECURITY_DESCRIPTOR).cast(),
                1,
                std::ptr::null(),
                0,
            ) != 0;
        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: (&mut sd as *mut SECURITY_DESCRIPTOR).cast(),
            bInheritHandle: 0,
        };
        let sa_ptr = if sd_ok { &sa as *const _ } else { std::ptr::null() };
        CreateEventW(sa_ptr, if manual_reset { 1 } else { 0 }, 0, wide.as_ptr())
    }
}

#[cfg(windows)]
pub(crate) fn win_signal_named_event(name: &str) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenEventW, SetEvent};

    const EVENT_MODIFY_STATE: u32 = 0x0002;
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let ev = OpenEventW(EVENT_MODIFY_STATE, 0, wide.as_ptr());
        if ev.is_null() {
            return false;
        }
        let ok = SetEvent(ev) != 0;
        let _ = CloseHandle(ev);
        ok
    }
}

/// If `child_process` unexpectedly ended up inside our kill-on-close Job Object (e.g. when UAC
/// is disabled and `ShellExecuteExW("runas")` spawns a direct child instead of going through
/// `AppInfo`), clear `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` before exiting so the OS kernel does
/// not terminate the newly restarted CatTyping instance when the old process exits.
#[cfg(windows)]
pub(crate) fn win_disarm_job_kill_if_child_in_job(
    child_process: windows_sys::Win32::Foundation::HANDLE,
) -> bool {
    use windows_sys::Win32::Foundation::{BOOL, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        IsProcessInJob, JobObjectExtendedLimitInformation, SetInformationJobObject,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_BREAKAWAY_OK,
    };

    if child_process.is_null() {
        return false;
    }
    let raw_job = WINDOWS_JOB_HANDLE.load(Ordering::Relaxed);
    if raw_job == 0 {
        return false;
    }
    let job = raw_job as HANDLE;
    unsafe {
        let mut in_job: BOOL = 0;
        if IsProcessInJob(child_process, job, &mut in_job) == 0 || in_job == 0 {
            return false;
        }
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_BREAKAWAY_OK;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &limits as *const _ as *const core::ffi::c_void,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        ) != 0
    }
}

#[cfg(windows)]
pub(crate) fn win_show_message_box(title: &str, body: &str, is_error: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, MB_ICONERROR, MB_ICONWARNING, MB_OK, MB_TOPMOST,
    };

    let title_w: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let body_w: Vec<u16> = body.encode_utf16().chain(std::iter::once(0)).collect();
    let style = MB_OK | MB_TOPMOST | if is_error { MB_ICONERROR } else { MB_ICONWARNING };
    unsafe {
        MessageBoxW(std::ptr::null_mut(), body_w.as_ptr(), title_w.as_ptr(), style);
    }
}

#[cfg(windows)]
pub(crate) fn win_admin_restart_alert_text(lang: &str, kind: &str, detail: Option<&str>) -> (String, String) {
    let suffix = detail
        .filter(|s| !s.trim().is_empty())
        .map(|s| format!("\n\n({})", s.trim()))
        .unwrap_or_default();
    match (lang, kind) {
        ("zh-TW", "handoff_timeout") => (
            "CatTyping 無法切換為管理員模式".to_string(),
            format!(
                "新的管理員實例未能順利啟動，已保留目前執行中的 CatTyping。\n如需管理員權限，請先完全退出 CatTyping，再右鍵以管理員身分執行。{}",
                suffix
            ),
        ),
        ("zh-TW", "lock_busy") => (
            "CatTyping 重新啟動交接逾時".to_string(),
            format!(
                "舊的 CatTyping 實例仍佔用單實例鎖，新的實例無法接管並已取消啟動。\n請先完全退出原本的 CatTyping 後再試一次。{}",
                suffix
            ),
        ),
        ("zh-TW", "startup_error") => (
            "CatTyping 啟動失敗".to_string(),
            format!("CatTyping 初始化視窗或 WebView2 時發生錯誤。{}", suffix),
        ),
        ("ja-JP", "handoff_timeout") => (
            "CatTyping 管理者モードへの切り替えに失敗".to_string(),
            format!(
                "管理者権限の新しいインスタンスが起動しなかったため、現在の CatTyping を維持しました。\n完全に終了してから右クリックで「管理者として実行」をお試しください。{}",
                suffix
            ),
        ),
        ("ja-JP", "lock_busy") => (
            "CatTyping 再起動の引き継ぎがタイムアウト".to_string(),
            format!(
                "以前の CatTyping がまだ終了していないため、新しいインスタンスを起動できませんでした。\n一度終了してから再度起動してください。{}",
                suffix
            ),
        ),
        ("ja-JP", "startup_error") => (
            "CatTyping の起動に失敗".to_string(),
            format!("ウィンドウまたは WebView2 の初期化中にエラーが発生しました。{}", suffix),
        ),
        ("ko-KR", "handoff_timeout") => (
            "CatTyping 관리자 모드 전환 실패".to_string(),
            format!(
                "새 관리자 인스턴스가 정상적으로 시작되지 않아 현재 CatTyping을 계속 유지했습니다.\n완전히 종료한 뒤 마우스 오른쪽 버튼으로 '관리자 권한으로 실행'을 시도해 주세요.{}",
                suffix
            ),
        ),
        ("ko-KR", "lock_busy") => (
            "CatTyping 재시작 인수 시간 초과".to_string(),
            format!(
                "이전 CatTyping 인스턴스가 아직 종료되지 않아 새 인스턴스를 시작하지 못했습니다.\n기존 CatTyping을 완전히 종료한 뒤 다시 실행해 주세요.{}",
                suffix
            ),
        ),
        ("ko-KR", "startup_error") => (
            "CatTyping 시작 실패".to_string(),
            format!("창 또는 WebView2 초기화 중 오류가 발생했습니다.{}", suffix),
        ),
        ("en-US", "handoff_timeout") => (
            "CatTyping Admin Restart Failed".to_string(),
            format!(
                "The elevated CatTyping instance did not finish starting, so the current instance was kept running.\nTo run as administrator, fully quit CatTyping first and then choose \"Run as administrator\".{}",
                suffix
            ),
        ),
        ("en-US", "lock_busy") => (
            "CatTyping Restart Handoff Timed Out".to_string(),
            format!(
                "The previous CatTyping instance is still holding the single-instance lock, so the new instance could not take over.\nPlease fully quit CatTyping and launch it again.{}",
                suffix
            ),
        ),
        ("en-US", "startup_error") => (
            "CatTyping Failed to Start".to_string(),
            format!("CatTyping failed to initialize its window or WebView2 runtime.{}", suffix),
        ),
        (_, "handoff_timeout") => (
            "CatTyping 管理员重启未完成".to_string(),
            format!(
                "新的管理员实例未能顺利启动，已为你保留当前运行中的 CatTyping。\n如需管理员权限，请先完全退出 CatTyping，再右键选择「以管理员身份运行」。{}",
                suffix
            ),
        ),
        (_, "lock_busy") => (
            "CatTyping 重启交接超时".to_string(),
            format!(
                "旧的 CatTyping 实例尚未完全退出并释放单实例锁，新实例未能接管。\n请先完全退出旧实例后重新启动。{}",
                suffix
            ),
        ),
        _ => (
            "CatTyping 启动失败".to_string(),
            format!("CatTyping 初始化窗口或 WebView2 时发生错误。{}", suffix),
        ),
    }
}

#[cfg(windows)]
pub fn win_restart_as_admin(app: AppHandle) {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::System::Com::{
        CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
    };
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE};
    use windows_sys::Win32::System::Threading::{WaitForMultipleObjects, WaitForSingleObject};
    use windows_sys::Win32::UI::Shell::{
        ShellExecuteExW, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    const ERROR_CANCELLED: u32 = 1223;
    const WAIT_OBJECT_0: u32 = 0;

    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    if WIN_ADMIN_RESTART_IN_PROGRESS
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }

    let current_pid = std::process::id();
    let lang = i18n::effective_locale(&load_settings().language);

    std::thread::spawn(move || {
        struct ResetRestartFlag;
        impl Drop for ResetRestartFlag {
            fn drop(&mut self) {
                WIN_ADMIN_RESTART_IN_PROGRESS.store(false, Ordering::Release);
            }
        }
        struct ComStaGuard(bool);
        impl Drop for ComStaGuard {
            fn drop(&mut self) {
                if self.0 {
                    unsafe {
                        CoUninitialize();
                    }
                }
            }
        }

        let reset_guard = ResetRestartFlag;
        let com_init_ok = unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).is_ok()
        };
        let _com_guard = ComStaGuard(com_init_ok);

        let to_wide = |s: &std::ffi::OsStr| -> Vec<u16> {
            s.encode_wide().chain(std::iter::once(0)).collect()
        };

        let nonce = WIN_HANDOFF_NONCE.fetch_add(1, Ordering::Relaxed);
        let event_name = format!("Local\\CatTyping.AdminHandoff.{}.{}", current_pid, nonce);
        let handoff_ev = win_create_session_event(&event_name, true);

        let verb = to_wide(std::ffi::OsStr::new("runas"));
        let file = to_wide(exe.as_os_str());
        let params_str = if !handoff_ev.is_null() {
            format!("--wait-pid {} --handoff-event {}", current_pid, event_name)
        } else {
            format!("--wait-pid {}", current_pid)
        };
        let params = to_wide(std::ffi::OsStr::new(&params_str));
        let dir = exe.parent().map(|p| to_wide(p.as_os_str()));
        let dir_ptr = dir.as_ref().map_or(std::ptr::null(), |v| v.as_ptr());

        let mut sei: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
        sei.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        sei.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC;
        sei.lpVerb = verb.as_ptr();
        sei.lpFile = file.as_ptr();
        sei.lpParameters = params.as_ptr();
        sei.lpDirectory = dir_ptr;
        sei.nShow = SW_SHOWNORMAL;

        let launched = unsafe { ShellExecuteExW(&mut sei) != 0 };
        if !launched {
            let err = unsafe { GetLastError() };
            if !handoff_ev.is_null() {
                unsafe {
                    let _ = CloseHandle(handoff_ev);
                }
            }
            if err != ERROR_CANCELLED {
                let detail = format!("ShellExecuteExW error {}", err);
                let (title, body) = win_admin_restart_alert_text(lang, "handoff_timeout", Some(&detail));
                win_show_message_box(&title, &body, false);
            }
            return;
        }

        // Wait for the elevated child to prove it actually launched and reached `run()` before
        // tearing down the current instance (#98). If the child dies early or never checks in,
        // keep the current instance alive instead of disappearing.
        let child_proc: HANDLE = sei.hProcess;
        let handoff_confirmed = if !handoff_ev.is_null() {
            unsafe {
                if !child_proc.is_null() {
                    let handles = [handoff_ev, child_proc];
                    WaitForMultipleObjects(2, handles.as_ptr(), 0, 15_000) == WAIT_OBJECT_0
                } else {
                    WaitForSingleObject(handoff_ev, 15_000) == WAIT_OBJECT_0
                }
            }
        } else if !child_proc.is_null() {
            // Fallback when creating the named event failed: ensure child stays alive briefly.
            unsafe { WaitForSingleObject(child_proc, 300) != WAIT_OBJECT_0 }
        } else {
            true
        };

        if !handoff_ev.is_null() {
            unsafe {
                let _ = CloseHandle(handoff_ev);
            }
        }

        if !handoff_confirmed {
            if !child_proc.is_null() {
                unsafe {
                    let _ = CloseHandle(child_proc);
                }
            }
            let (title, body) = win_admin_restart_alert_text(lang, "handoff_timeout", None);
            win_show_message_box(&title, &body, false);
            return;
        }

        // Protect against UAC-disabled direct-child spawns inheriting our kill-on-close job.
        let _ = win_disarm_job_kill_if_child_in_job(child_proc);
        if !child_proc.is_null() {
            unsafe {
                let _ = CloseHandle(child_proc);
            }
        }

        // Handoff confirmed: prevent re-entry and tear down cleanly.
        // Deliberately keep the single-instance mutex held until our process actually exits so
        // the elevated child wakes up from `WaitForSingleObject(old_pid)` only once our windows
        // and Job-Object WebView2 helpers are being reaped. A hard-exit watchdog guarantees the
        // old instance cannot stall `app.exit(0)` and starve the elevated child.
        std::mem::forget(reset_guard);
        APP_SHUTTING_DOWN.store(true, Ordering::SeqCst);
        crate::input::hook::set_hooks_paused(true);

        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(3500));
            release_single_instance_lock();
            std::process::exit(0);
        });

        let app_exit = app.clone();
        if app
            .run_on_main_thread(move || {
                app_exit.exit(0);
            })
            .is_err()
        {
            app.exit(0);
        }
    });
}

#[cfg(windows)]
pub(crate) fn win_wait_for_previous_pid_if_requested() -> WinStartupHandoff {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, WaitForSingleObject};

    const PROCESS_SYNCHRONIZE: u32 = 0x0010_0000;
    const WAIT_OBJECT_0: u32 = 0;

    let parsed = parse_win_startup_handoff_args(std::env::args().skip(1));
    let mut result = WinStartupHandoff {
        waited_for_prev: parsed.wait_pid.is_some(),
        prev_exited_cleanly: false,
        had_handoff_event: parsed.handoff_event.is_some(),
    };

    // Signal the outgoing instance FIRST so it begins its clean shutdown right away while we
    // wait on its PID to finish exiting (#98).
    if let Some(ref ev_name) = parsed.handoff_event {
        let _ = win_signal_named_event(ev_name);
    }

    if let Some(pid) = parsed.wait_pid {
        if pid != 0 && pid != std::process::id() {
            unsafe {
                let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
                if !handle.is_null() {
                    let wait_rc = WaitForSingleObject(handle, 15_000);
                    result.prev_exited_cleanly = wait_rc == WAIT_OBJECT_0;
                    let _ = CloseHandle(handle);
                } else {
                    // Process already exited before we could open it.
                    result.prev_exited_cleanly = true;
                }
            }
            // Give the kernel a short moment to finalize Job-Object WebView2 child teardown.
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    if let Some(old_path) = parsed.cleanup_old_exe {
        let path = std::path::PathBuf::from(old_path);
        for _ in 0..10 {
            if !path.exists() || std::fs::remove_file(&path).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    // Opportunistically remove any leftover `.exe.old` renamed aside by NSIS_HOOK_PREINSTALL (#73).
    if let Ok(exe) = std::env::current_exe() {
        let stale_old = exe.with_extension("exe.old");
        if stale_old.exists() {
            let _ = std::fs::remove_file(&stale_old);
        }
    }

    result
}
