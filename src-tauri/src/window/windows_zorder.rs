use crate::*;

#[cfg(windows)]
#[inline]
pub(crate) unsafe fn win_get_window_long_ptr_w(
    hwnd: windows_sys::Win32::Foundation::HWND,
    index: windows_sys::Win32::UI::WindowsAndMessaging::WINDOW_LONG_PTR_INDEX,
) -> isize {
    #[cfg(target_pointer_width = "64")]
    {
        windows_sys::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(hwnd, index)
    }
    #[cfg(target_pointer_width = "32")]
    {
        windows_sys::Win32::UI::WindowsAndMessaging::GetWindowLongW(hwnd, index) as isize
    }
}

#[cfg(windows)]
#[inline]
pub(crate) unsafe fn win_set_window_long_ptr_w(
    hwnd: windows_sys::Win32::Foundation::HWND,
    index: windows_sys::Win32::UI::WindowsAndMessaging::WINDOW_LONG_PTR_INDEX,
    new_long: isize,
) -> isize {
    #[cfg(target_pointer_width = "64")]
    {
        windows_sys::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW(hwnd, index, new_long)
    }
    #[cfg(target_pointer_width = "32")]
    {
        windows_sys::Win32::UI::WindowsAndMessaging::SetWindowLongW(hwnd, index, new_long as i32)
            as isize
    }
}

#[cfg(windows)]
pub(crate) fn win_is_click_through_hwnd(hwnd: windows_sys::Win32::Foundation::HWND) -> Option<bool> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GWL_EXSTYLE, WS_EX_TRANSPARENT};
    if hwnd.is_null() {
        return None;
    }
    let ex = unsafe { win_get_window_long_ptr_w(hwnd, GWL_EXSTYLE) };
    Some((ex & (WS_EX_TRANSPARENT as isize)) != 0)
}

/// Fast per-monitor DPI query directly from user32 (`GetDpiForWindow`, Win10 1607+) without
/// marshaling onto Tauri's main UI thread. Returns `None` if the API is missing so callers fall
/// back cleanly to a cached `win.scale_factor()`.
#[cfg(windows)]
pub(crate) fn win_window_scale_factor_fast(hwnd: windows_sys::Win32::Foundation::HWND) -> Option<f64> {
    use std::sync::OnceLock;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};

    if hwnd.is_null() {
        return None;
    }

    type GetDpiForWindowFn = unsafe extern "system" fn(HWND) -> u32;
    static GET_DPI_FOR_WINDOW: OnceLock<Option<GetDpiForWindowFn>> = OnceLock::new();
    let f = *GET_DPI_FOR_WINDOW.get_or_init(|| unsafe {
        let user32: [u16; 11] = [
            b'u' as u16,
            b's' as u16,
            b'e' as u16,
            b'r' as u16,
            b'3' as u16,
            b'2' as u16,
            b'.' as u16,
            b'd' as u16,
            b'l' as u16,
            b'l' as u16,
            0,
        ];
        let hmod = GetModuleHandleW(user32.as_ptr());
        if hmod.is_null() {
            return None;
        }
        let proc = GetProcAddress(hmod, b"GetDpiForWindow\0".as_ptr())?;
        Some(std::mem::transmute::<*const std::ffi::c_void, GetDpiForWindowFn>(
            proc as *const std::ffi::c_void,
        ))
    });

    let dpi = unsafe { f?(hwnd) };
    if dpi >= 48 {
        Some((dpi as f64) / 96.0)
    } else {
        None
    }
}

#[cfg(windows)]
pub(crate) fn win_force_click_through(win: &tauri::WebviewWindow, ignore: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, GWL_EXSTYLE, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SWP_NOZORDER, WS_EX_LAYERED, WS_EX_TRANSPARENT,
    };
    let Ok(raw_hwnd) = win.hwnd() else {
        return;
    };
    let hwnd = raw_hwnd.0 as windows_sys::Win32::Foundation::HWND;
    unsafe {
        let ex = win_get_window_long_ptr_w(hwnd, GWL_EXSTYLE);
        let new_ex = if ignore {
            ex | (WS_EX_TRANSPARENT as isize) | (WS_EX_LAYERED as isize)
        } else {
            ex & !(WS_EX_TRANSPARENT as isize)
        };
        if new_ex != ex {
            win_set_window_long_ptr_w(hwnd, GWL_EXSTYLE, new_ex);
            let _ = SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

#[cfg(windows)]
pub(crate) fn win_foreground_hwnd() -> windows_sys::Win32::Foundation::HWND {
    use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    unsafe { GetForegroundWindow() }
}

#[cfg(windows)]
pub(crate) fn win_is_topmost(hwnd: windows_sys::Win32::Foundation::HWND) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GWL_EXSTYLE, WS_EX_TOPMOST};
    if hwnd.is_null() {
        return false;
    }
    let ex = unsafe { win_get_window_long_ptr_w(hwnd, GWL_EXSTYLE) };
    (ex & (WS_EX_TOPMOST as isize)) != 0
}

#[cfg(windows)]
pub(crate) fn win_is_iconic(hwnd: windows_sys::Win32::Foundation::HWND) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::IsIconic;
    if hwnd.is_null() {
        return false;
    }
    unsafe { IsIconic(hwnd) != 0 }
}

/// Returns true for Windows remote-desktop / VM console windows that should NEVER be covered by
/// CatTyping when running fullscreen on the same monitor (#40).
#[cfg(any(windows, test))]
pub(crate) fn is_remote_desktop_window(class_name: &str, exe_name: &str) -> bool {
    if class_name.eq_ignore_ascii_case("TscShellContainerClass") {
        return true;
    }
    let lower_exe = exe_name.to_ascii_lowercase();
    matches!(
        lower_exe.as_str(),
        "mstsc.exe"
            | "msrdc.exe"
            | "windowsapp.exe"
            | "rdclient.exe"
            | "wfica32.exe"
            | "vmware-view.exe"
            | "vmplayer.exe"
            | "vmware.exe"
            | "virtualboxvm.exe"
            | "rustdesk.exe"
            | "todesk.exe"
            | "sunloginclient.exe"
            | "parsec.exe"
    )
}

/// Returns true for Windows system flyouts / notification surfaces (Win11 Calendar, Notification
/// Center, Quick Settings, Start/Search, Tray Overflow, Alt-Tab) that have higher user priority
/// than a desktop pet and should NEVER be occluded when visible & overlapping (#40).
#[cfg(any(windows, test))]
pub(crate) fn is_system_shell_flyout_class(class_name: &str) -> bool {
    matches!(
        class_name,
        "Windows.UI.Core.CoreWindow"
            | "XamlExplorerHostIslandWindow"
            | "ControlCenterWindow"
            | "TopLevelWindowForOverflowXamlIsland"
            | "NotifyIconOverflowWindow"
            | "MultitaskingViewFrame"
            | "TaskListThumbnailWnd"
            | "PopupHost"
    )
}

/// Returns true for Windows IME candidate / composition / status windows (Sogou, Microsoft Pinyin,
/// WeType, Baidu IME, iFlytek, TSF) that must NEVER trigger Z-order toast-yield churn while typing.
#[cfg(any(windows, test))]
pub(crate) fn is_ime_overlay_class(class_name: &str) -> bool {
    if class_name.is_empty() {
        return false;
    }
    let lower = class_name.to_ascii_lowercase();
    lower == "ime"
        || lower == "default ime"
        || lower == "msctfime ui"
        || lower == "cicerouiwndframe"
        || lower.starts_with("sopy_")
        || lower.starts_with("microsoft.ime.")
        || lower.starts_with("ime_")
        || lower.contains("sogou")
        || lower.contains("baiduime")
        || lower.contains("wetype")
        || lower.contains("qqpinyin")
        || lower.contains("iflyime")
        || lower.contains("candidatewindow")
        || lower.contains("imecandidate")
}

/// Pure, unit-testable classifier distinguishing TRUE fullscreen windows (HTML5 fullscreen video,
/// media players, F11 browsers, borderless fullscreen games) from normal maximized desktop windows.
///
/// - `win_rect`: `(left, top, right, bottom)` from DWM extended frame bounds (or `GetWindowRect`).
/// - `mon_rect`: full `MONITORINFO.rcMonitor` `(left, top, right, bottom)`.
/// - `work_rect`: `MONITORINFO.rcWork` (excludes taskbar).
/// - `is_maximized_with_caption`: true when `IsZoomed(hwnd)` AND `(GWL_STYLE & WS_CAPTION) == WS_CAPTION`.
#[cfg(any(windows, test))]
pub(crate) fn is_true_fullscreen_rect(
    win_rect: (i32, i32, i32, i32),
    mon_rect: (i32, i32, i32, i32),
    work_rect: (i32, i32, i32, i32),
    is_maximized_with_caption: bool,
) -> bool {
    let (wl, wt, wr, wb) = win_rect;
    let (ml, mt, mr, mb) = mon_rect;
    let (kl, kt, kr, kb) = work_rect;
    let mw = mr - ml;
    let mh = mb - mt;
    if mw <= 0 || mh <= 0 {
        return false;
    }
    // Must cover the entire monitor edge-to-edge (within 2px DWM rounding tolerance)
    let covers_monitor = wl <= ml + 2 && wt <= mt + 2 && wr >= mr - 2 && wb >= mb - 2;
    if !covers_monitor {
        return false;
    }
    // When a visible taskbar shrinks work_rect relative to mon_rect, any normal maximized window
    // stops at work_rect and fails `covers_monitor` above; covering mon_rect proves true fullscreen!
    let has_visible_taskbar_strip =
        (kl - ml) > 4 || (kt - mt) > 4 || (mr - kr) > 4 || (mb - kb) > 4;
    if has_visible_taskbar_strip {
        return true;
    }
    // With an auto-hidden taskbar (work_rect == mon_rect), normal maximized apps still carry
    // `IsZoomed && WS_CAPTION`, whereas fullscreen videos/games drop WS_CAPTION or aren't zoomed.
    !is_maximized_with_caption
}

/// Returns true for dedicated Windows screenshot / pin-image utilities (Snipaste, PixPin,
/// Windows Snipping Tool, ShareX, FastStone, Flameshot, etc.) whose visible `WS_EX_TOPMOST`
/// overlays (capture canvas, magnifier, toolbar, or `F3` pinned images of ANY size) must NEVER
/// be covered or fought by CatTyping's topmost guard.
#[cfg(any(windows, test))]
pub(crate) fn is_dedicated_screenshot_exe(exe_name: &str) -> bool {
    let lower = exe_name.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "snipaste.exe"
            | "pixpin.exe"
            | "screenclippinghost.exe"
            | "snippingtool.exe"
            | "sharex.exe"
            | "fscapture.exe"
            | "flameshot.exe"
            | "greenshot.exe"
            | "lightshot.exe"
            | "picpick.exe"
            | "snip.exe"
            | "iscreenshot.exe"
    )
}

/// Returns true when a visible, non-click-through window from another process is an active
/// screenshot capture overlay or pinned reference image that CatTyping should smoothly yield below:
/// - Any visible `WS_EX_TOPMOST` window from a dedicated screenshot/pin utility (covers both `F1`
///   fullscreen capture overlays AND `F3` pinned images of any size, while ignoring non-topmost
///   settings dialogs).
/// - Fullscreen `WS_EX_TOPMOST` capture overlays created by IM suites (WeChat, QQ, TIM, DingTalk,
///   Feishu/Lark, WeCom) while NOT yielding to normal chat windows or non-fullscreen pinned chats.
#[cfg(any(windows, test))]
pub(crate) fn is_screenshot_overlay_window(
    exe_name: &str,
    is_topmost: bool,
    is_fullscreen: bool,
) -> bool {
    if !is_topmost || exe_name.is_empty() {
        return false;
    }
    if is_dedicated_screenshot_exe(exe_name) {
        return true;
    }
    if !is_fullscreen {
        return false;
    }
    let lower = exe_name.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "wechat.exe"
            | "weixin.exe"
            | "wechatappex.exe"
            | "qq.exe"
            | "tim.exe"
            | "dingtalk.exe"
            | "feishu.exe"
            | "lark.exe"
            | "wxwork.exe"
    )
}

/// Returns true if a non-activating / tool topmost popup from another process has plausible
/// notification-toast dimensions (e.g. Telegram, WeChat, QQ, Slack, or OS corner toast popups)
/// across 100%–250% DPI (#40).
#[cfg(any(windows, test))]
pub(crate) fn is_plausible_toast_popup_size(width: i32, height: i32) -> bool {
    (100..=960).contains(&width) && (44..=640).contains(&height)
}

#[cfg(windows)]
pub(crate) fn win_window_class_name(hwnd: windows_sys::Win32::Foundation::HWND) -> String {
    use windows_sys::Win32::UI::WindowsAndMessaging::GetClassNameW;
    let mut buf = [0u16; 96];
    let len = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..len as usize])
}

#[cfg(windows)]
pub(crate) fn win_process_exe_name_by_pid(pid: u32) -> String {
    use std::sync::OnceLock;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    if pid == 0 {
        return String::new();
    }

    const CACHE_MAX: usize = 64;
    const CACHE_TTL: Duration = Duration::from_secs(30);
    static EXE_CACHE: OnceLock<Mutex<Vec<(u32, String, Instant)>>> = OnceLock::new();
    let cache = EXE_CACHE.get_or_init(|| Mutex::new(Vec::with_capacity(CACHE_MAX)));
    let now = Instant::now();

    if let Ok(mut guard) = cache.lock() {
        if let Some(idx) = guard.iter().position(|(cached_pid, _, _)| *cached_pid == pid) {
            if now.saturating_duration_since(guard[idx].2) < CACHE_TTL {
                return guard[idx].1.clone();
            }
            guard.swap_remove(idx);
        }
    }

    let resolved = unsafe {
        let handle: HANDLE = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return String::new();
        }
        let mut buf = [0u16; 520];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut size);
        let _ = CloseHandle(handle);
        if ok == 0 || size == 0 {
            return String::new();
        }
        let full = String::from_utf16_lossy(&buf[..size as usize]);
        std::path::Path::new(&full)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
    };

    // Never permanently cache empty strings (e.g. transient access denied or exiting PID).
    if !resolved.is_empty() {
        if let Ok(mut guard) = cache.lock() {
            guard.retain(|(cached_pid, _, ts)| {
                *cached_pid != pid && now.saturating_duration_since(*ts) < CACHE_TTL
            });
            if guard.len() >= CACHE_MAX {
                if let Some((oldest_idx, _)) = guard
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, (_, _, ts))| *ts)
                {
                    guard.swap_remove(oldest_idx);
                }
            }
            guard.push((pid, resolved.clone(), now));
        }
    }

    resolved
}

#[cfg(windows)]
pub(crate) fn win_is_window_cloaked(hwnd: windows_sys::Win32::Foundation::HWND) -> bool {
    use windows_sys::Win32::Foundation::HWND;
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmGetWindowAttribute(
            hwnd: HWND,
            dwattribute: u32,
            pvattribute: *mut std::ffi::c_void,
            cbattribute: u32,
        ) -> i32;
    }
    const DWMWA_CLOAKED: u32 = 14;
    let mut cloaked: u32 = 0;
    let hr = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&mut cloaked as *mut u32).cast(),
            std::mem::size_of::<u32>() as u32,
        )
    };
    hr == 0 && cloaked != 0
}

#[cfg(windows)]
pub(crate) fn win_is_fullscreen_on_monitor(hwnd: windows_sys::Win32::Foundation::HWND) -> bool {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;

    let mut rc = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe {
        if GetWindowRect(hwnd, &mut rc) == 0 {
            return false;
        }
        let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if mon.is_null() {
            return false;
        }
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(mon, &mut mi) == 0 {
            return false;
        }
        let mw = (mi.rcMonitor.right - mi.rcMonitor.left).max(1);
        let mh = (mi.rcMonitor.bottom - mi.rcMonitor.top).max(1);
        let rw = rc.right - rc.left;
        let rh = rc.bottom - rc.top;
        rw * 100 >= mw * 96
            && rh * 100 >= mh * 96
            && rc.left <= mi.rcMonitor.left + 8
            && rc.top <= mi.rcMonitor.top + 8
    }
}

#[cfg(windows)]
pub(crate) fn win_point_belongs_to_pet(
    x: i32,
    y: i32,
    our_hwnd: windows_sys::Win32::Foundation::HWND,
) -> bool {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetAncestor, WindowFromPoint, GA_ROOT};
    if our_hwnd.is_null() {
        return false;
    }
    unsafe {
        let hit = WindowFromPoint(POINT { x, y });
        if hit.is_null() {
            return false;
        }
        if hit == our_hwnd {
            return true;
        }
        GetAncestor(hit, GA_ROOT) == our_hwnd
    }
}

#[cfg(windows)]
pub(crate) fn is_ignored_shell_window_class(class_name: &str) -> bool {
    matches!(
        class_name,
        "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "Progman"
            | "WorkerW"
            | "Windows.UI.Core.CoreWindow"
            | "XamlExplorerHostIslandWindow"
            | "ControlCenterWindow"
            | "TopLevelWindowForOverflowXamlIsland"
            | "NotifyIconOverflowWindow"
            | "MultitaskingViewFrame"
            | "TaskListThumbnailWnd"
            | "PopupHost"
    )
}

#[cfg(windows)]
static PET_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

/// Remembers the pet's HWND, so the hook thread can find it in the window list.
#[cfg(windows)]
pub(crate) fn cache_pet_hwnd(win: &tauri::WebviewWindow) {
    if let Ok(h) = win.hwnd() {
        PET_HWND.store(h.0 as isize, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Whether the window under the pointer is the one right behind the cat, from `EnumWindows`
/// (top to bottom, physical pixels).
#[cfg(windows)]
pub(crate) fn scroll_target_under_pet(
    insets: crate::window::bubble_headroom::BubbleInsetsPhys,
) -> bool {
    use crate::window::scroll_target::{same_window_under, Insets, WinInfo};
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, POINT, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetCursorPos, GetWindowRect, GetWindowThreadProcessId, IsIconic,
        IsWindowVisible, GWL_EXSTYLE, WS_EX_TRANSPARENT,
    };

    struct Ctx {
        pet: isize,
        list: Vec<WinInfo>,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam as *mut Ctx);
        if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
            return 1;
        }
        // The pet is click-through (WS_EX_TRANSPARENT) whenever the pointer is off the cat, so
        // only the visibility checks apply to it.
        let is_pet = hwnd as isize == ctx.pet;
        if !is_pet
            && (win_get_window_long_ptr_w(hwnd, GWL_EXSTYLE) & (WS_EX_TRANSPARENT as isize)) != 0
        {
            return 1;
        }
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hwnd, &mut rc) == 0 {
            return 1;
        }
        if !is_pet && is_ignored_shell_window_class(&win_window_class_name(hwnd)) {
            return 1;
        }
        if win_is_window_cloaked(hwnd) {
            return 1;
        }
        let mut pid: u32 = 0;
        let _ = GetWindowThreadProcessId(hwnd, &mut pid);
        ctx.list.push(WinInfo {
            id: hwnd as usize as u64,
            pid,
            layer: 0,
            alpha: 1.0,
            rect: (
                f64::from(rc.left),
                f64::from(rc.top),
                f64::from(rc.right - rc.left),
                f64::from(rc.bottom - rc.top),
            ),
        });
        1
    }

    let pet = PET_HWND.load(std::sync::atomic::Ordering::Relaxed);
    if pet == 0 {
        return false;
    }
    let mut cursor = POINT { x: 0, y: 0 };
    if unsafe { GetCursorPos(&mut cursor) } == 0 {
        return false;
    }
    let mut ctx = Ctx {
        pet,
        list: Vec::new(),
    };
    unsafe {
        let _ = EnumWindows(Some(enum_proc), (&mut ctx as *mut Ctx) as LPARAM);
    }
    let pet_id = pet as usize as u64;
    let Some(&WinInfo { rect: (_, _, w, h), .. }) = ctx.list.iter().find(|w| w.id == pet_id) else {
        return false;
    };
    let ins = crate::window::bubble_headroom::sanitize_insets_for_window(insets, w, h);
    let insets = Insets {
        top: f64::from(ins.top),
        left: f64::from(ins.left),
        right: f64::from(ins.right),
    };
    same_window_under(
        &ctx.list,
        std::process::id(),
        pet_id,
        insets,
        (f64::from(cursor.x), f64::from(cursor.y)),
    )
}

#[cfg(windows)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn win_is_ignored_shell_window(hwnd: windows_sys::Win32::Foundation::HWND) -> bool {
    let class_name = win_window_class_name(hwnd);
    !class_name.is_empty() && is_ignored_shell_window_class(&class_name)
}

#[cfg(windows)]
pub(crate) fn win_rect_overlaps_hwnd(
    our_rc: &windows_sys::Win32::Foundation::RECT,
    other: windows_sys::Win32::Foundation::HWND,
) -> bool {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if unsafe { GetWindowRect(other, &mut rc) } == 0 {
        return true;
    }
    our_rc.left < rc.right
        && our_rc.right > rc.left
        && our_rc.top < rc.bottom
        && our_rc.bottom > rc.top
}

/// Pure foreground yield classification for Windows Z-order guard:
/// distinguishes true Direct3D/Vulkan exclusive fullscreen (`QUNS_RUNNING_D3D_FULL_SCREEN`,
/// which MUST yield unconditionally when overlapping/same-monitor because fighting `HWND_TOPMOST`
/// breaks exclusive swapchains and triggers stutter/DXGI device-lost crashes) from borderless
/// fullscreen games (which stay visible unless the user enables `yield_on_fullscreen`) and
/// fullscreen Remote Desktop / screenshot utilities.
#[cfg(any(windows, test))]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum WinFgYieldDecision {
    None,
    DemoteD3dExclusive,
    DemoteFullscreenOrRdp,
}

#[cfg(any(windows, test))]
pub(crate) fn classify_fg_yield_decision(
    fg_is_other_visible_app: bool,
    fg_overlaps_or_same_monitor: bool,
    fg_overlaps: bool,
    is_d3d_exclusive_fullscreen: bool,
    yield_on_fullscreen: bool,
    is_true_fullscreen_app: bool,
    is_rdp_or_fullscreen_screenshot: bool,
) -> WinFgYieldDecision {
    if !fg_is_other_visible_app {
        return WinFgYieldDecision::None;
    }
    if is_d3d_exclusive_fullscreen && fg_overlaps_or_same_monitor {
        return WinFgYieldDecision::DemoteD3dExclusive;
    }
    if fg_overlaps
        && ((yield_on_fullscreen && is_true_fullscreen_app) || is_rdp_or_fullscreen_screenshot)
    {
        return WinFgYieldDecision::DemoteFullscreenOrRdp;
    }
    WinFgYieldDecision::None
}

/// Pure deduplication guard for `DemoteBehind` so yielded fullscreen/D3D sessions never spam
/// repeated `SetWindowPos` or `EnumWindows` calls while staying behind the same foreground HWND.
#[cfg(any(windows, test))]
pub(crate) fn should_issue_demote(
    already_yielded: bool,
    yielded_target_hwnd: isize,
    new_target_hwnd: isize,
    our_is_topmost: bool,
    is_d3d_exclusive: bool,
    since_last_demote: Duration,
) -> bool {
    // If D3D exclusive fullscreen is active and DWM/DXGI already dropped our WS_EX_TOPMOST bit,
    // avoid issuing SetWindowPos at all so we never disturb the exclusive swapchain.
    if is_d3d_exclusive && !our_is_topmost {
        return false;
    }
    if !already_yielded || yielded_target_hwnd != new_target_hwnd {
        return true;
    }
    // Re-demote the same target only if WS_EX_TOPMOST somehow reappeared after our previous
    // async main-thread SetWindowPos had time to settle.
    our_is_topmost && since_last_demote >= Duration::from_millis(450)
}

/// Pure timing and retry-budget state machine for the Windows Z-order guard loop.
/// Minimizes `EnumWindows` and `SetWindowPos(HWND_TOPMOST)` churn during active PC games and
/// heavy GPU/CAD apps, and prevents infinite Z-order wars when a game repeatedly promotes itself
/// or strips `WS_EX_TOPMOST`.
#[cfg(any(windows, test))]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct WinZOrderGuardState {
    pub(crate) last_fg_hwnd: isize,
    pub(crate) fg_just_changed: bool,
    pub(crate) reassert_attempts: u8,
    pub(crate) pending_verify: bool,
    pub(crate) yielded_notopmost: bool,
    pub(crate) yielded_by_fg: bool,
    pub(crate) yielded_d3d_exclusive: bool,
    pub(crate) yielded_target_hwnd: isize,
}

#[cfg(any(windows, test))]
impl WinZOrderGuardState {
    pub(crate) fn on_foreground_observed(&mut self, fg_hwnd: isize) {
        if fg_hwnd != self.last_fg_hwnd {
            self.last_fg_hwnd = fg_hwnd;
            self.reassert_attempts = 0;
            self.pending_verify = false;
            self.fg_just_changed = true;
        }
    }

    pub(crate) fn max_reassert_attempts(heavy_gpu_active: bool) -> u8 {
        if heavy_gpu_active { 2 } else { 3 }
    }

    pub(crate) fn reassert_cooldown(
        attempt: u8,
        lost_topmost: bool,
        heavy_gpu_active: bool,
    ) -> Duration {
        if lost_topmost {
            match (heavy_gpu_active, attempt) {
                (true, 0) => Duration::from_millis(350),
                (true, _) => Duration::from_millis(1000),
                (false, 0) => Duration::from_millis(250),
                (false, 1) => Duration::from_millis(600),
                (false, _) => Duration::from_millis(1200),
            }
        } else {
            match (heavy_gpu_active, attempt) {
                (true, 0) => Duration::from_millis(0),
                (true, _) => Duration::from_millis(700),
                (false, 0) => Duration::from_millis(0),
                (false, 1) => Duration::from_millis(350),
                (false, _) => Duration::from_millis(900),
            }
        }
    }

    pub(crate) fn check_interval(&self, heavy_gpu_active: bool) -> Duration {
        if self.yielded_notopmost && self.yielded_by_fg {
            if self.yielded_d3d_exclusive || heavy_gpu_active {
                Duration::from_millis(800)
            } else {
                Duration::from_millis(450)
            }
        } else if heavy_gpu_active {
            Duration::from_millis(450)
        } else {
            Duration::from_millis(200)
        }
    }

    pub(crate) fn should_run_guard_tick(
        &self,
        since_last_check: Duration,
        heavy_gpu_active: bool,
    ) -> bool {
        self.fg_just_changed || since_last_check >= self.check_interval(heavy_gpu_active)
    }

    pub(crate) fn enum_scan_interval(&self, heavy_gpu_active: bool) -> Duration {
        if self.yielded_notopmost && !self.yielded_by_fg {
            Duration::from_millis(400)
        } else if heavy_gpu_active {
            Duration::from_millis(3000)
        } else {
            Duration::from_millis(900)
        }
    }

    pub(crate) fn should_run_enum_scan(
        &self,
        heavy_gpu_active: bool,
        fg_yield_active: bool,
        lost_topmost: bool,
        since_last_enum: Duration,
        since_last_reassert: Duration,
    ) -> bool {
        if fg_yield_active {
            return false;
        }
        if self.fg_just_changed {
            return true;
        }
        if self.yielded_notopmost {
            // Foreground D3D/fullscreen/RDP yield just ended: scan once immediately to confirm
            // no shell flyout/toast overlaps before restoring HWND_TOPMOST.
            if self.yielded_by_fg {
                return true;
            }
            return since_last_enum >= self.enum_scan_interval(heavy_gpu_active);
        }
        let max_attempts = Self::max_reassert_attempts(heavy_gpu_active);
        if lost_topmost && self.reassert_attempts < max_attempts {
            let cd = Self::reassert_cooldown(self.reassert_attempts, true, heavy_gpu_active);
            if since_last_reassert >= cd {
                return true;
            }
        }
        if self.pending_verify && self.reassert_attempts < max_attempts {
            let cd = Self::reassert_cooldown(self.reassert_attempts, false, heavy_gpu_active);
            if since_last_reassert >= cd {
                return true;
            }
        }
        since_last_enum >= self.enum_scan_interval(heavy_gpu_active)
    }

    pub(crate) fn can_reassert_now(
        &self,
        lost_topmost: bool,
        heavy_gpu_active: bool,
        since_last_reassert: Duration,
    ) -> bool {
        let max_attempts = Self::max_reassert_attempts(heavy_gpu_active);
        if self.reassert_attempts >= max_attempts {
            return false;
        }
        let cd = Self::reassert_cooldown(self.reassert_attempts, lost_topmost, heavy_gpu_active);
        since_last_reassert >= cd
    }

    pub(crate) fn record_reassert(&mut self, heavy_gpu_active: bool) {
        self.reassert_attempts = self.reassert_attempts.saturating_add(1);
        let max_attempts = Self::max_reassert_attempts(heavy_gpu_active);
        self.pending_verify = self.reassert_attempts < max_attempts;
    }

    pub(crate) fn on_enum_clean_topmost(
        &mut self,
        heavy_gpu_active: bool,
        since_last_reassert: Duration,
    ) {
        self.pending_verify = false;
        // On normal desktop windows, recover the retry budget after 30s of zero Z-order conflict.
        // During active PC games / heavy GPU apps, keep the per-HWND cap strict so a game that
        // re-promotes itself every few seconds can NEVER trigger an infinite ping-pong war.
        if !heavy_gpu_active && since_last_reassert >= Duration::from_secs(30) {
            self.reassert_attempts = 0;
        }
    }

    pub(crate) fn clear_yield(&mut self) {
        self.yielded_notopmost = false;
        self.yielded_by_fg = false;
        self.yielded_d3d_exclusive = false;
        self.yielded_target_hwnd = 0;
        self.pending_verify = false;
    }

    pub(crate) fn on_guard_suspended(&mut self, always_on_top: bool) {
        self.fg_just_changed = false;
        self.pending_verify = false;
        if !always_on_top {
            self.clear_yield();
            self.reassert_attempts = 0;
        }
    }
}

#[cfg(windows)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum WinYieldAction {
    None,
    /// An overlapping shell flyout or toast popup is already above CatTyping; suppress topmost fight.
    HoldBelow,
    /// Place CatTyping directly beneath a topmost flyout/toast while staying above normal windows.
    PlaceBelowTopmost(isize),
    /// Temporarily drop HWND_TOPMOST behind a D3D exclusive fullscreen game, fullscreen Remote
    /// Desktop, fullscreen video/game (`yield_on_fullscreen`), or non-topmost shell flyout.
    DemoteBehind {
        target: isize,
        from_fg: bool,
        is_d3d_exclusive: bool,
    },
}

#[cfg(windows)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) struct WinYieldScanResult {
    pub(crate) action: WinYieldAction,
    pub(crate) fg_above_our: bool,
}

#[cfg(windows)]
#[derive(Copy, Clone)]
pub(crate) struct WinFgYieldCheck {
    pub(crate) decision: WinFgYieldDecision,
    pub(crate) fg_pid: u32,
    pub(crate) track_fg_above: bool,
    pub(crate) our_rc: windows_sys::Win32::Foundation::RECT,
    pub(crate) our_rc_valid: bool,
}

#[cfg(windows)]
pub(crate) fn win_is_d3d_exclusive_fullscreen() -> bool {
    use windows_sys::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUNS_RUNNING_D3D_FULL_SCREEN,
    };
    let mut quns: i32 = 0;
    unsafe { SHQueryUserNotificationState(&mut quns) == 0 && quns == QUNS_RUNNING_D3D_FULL_SCREEN }
}

#[cfg(windows)]
pub(crate) fn win_same_monitor(
    a: windows_sys::Win32::Foundation::HWND,
    b: windows_sys::Win32::Foundation::HWND,
) -> bool {
    use windows_sys::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONEAREST};
    if a.is_null() || b.is_null() {
        return false;
    }
    unsafe {
        let ma = MonitorFromWindow(a, MONITOR_DEFAULTTONEAREST);
        let mb = MonitorFromWindow(b, MONITOR_DEFAULTTONEAREST);
        !ma.is_null() && ma == mb
    }
}

#[cfg(windows)]
pub(crate) fn win_is_true_fullscreen_geometry(fg_hwnd: windows_sys::Win32::Foundation::HWND) -> bool {
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowRect, IsZoomed, GWL_STYLE, WS_CAPTION,
    };

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmGetWindowAttribute(
            hwnd: HWND,
            dwattribute: u32,
            pvattribute: *mut std::ffi::c_void,
            cbattribute: u32,
        ) -> i32;
    }
    const DWMWA_EXTENDED_FRAME_BOUNDS: u32 = 9;

    unsafe {
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let hr = DwmGetWindowAttribute(
            fg_hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&mut rc as *mut RECT).cast(),
            std::mem::size_of::<RECT>() as u32,
        );
        if hr != 0 && GetWindowRect(fg_hwnd, &mut rc) == 0 {
            return false;
        }

        let mon = MonitorFromWindow(fg_hwnd, MONITOR_DEFAULTTONEAREST);
        if mon.is_null() {
            return false;
        }
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(mon, &mut mi) == 0 {
            return false;
        }

        let style = win_get_window_long_ptr_w(fg_hwnd, GWL_STYLE);
        let has_caption = (style & (WS_CAPTION as isize)) == (WS_CAPTION as isize);
        let is_maximized_with_caption = IsZoomed(fg_hwnd) != 0 && has_caption;

        is_true_fullscreen_rect(
            (rc.left, rc.top, rc.right, rc.bottom),
            (
                mi.rcMonitor.left,
                mi.rcMonitor.top,
                mi.rcMonitor.right,
                mi.rcMonitor.bottom,
            ),
            (
                mi.rcWork.left,
                mi.rcWork.top,
                mi.rcWork.right,
                mi.rcWork.bottom,
            ),
            is_maximized_with_caption,
        )
    }
}

/// Fast O(1) foreground-only Windows yield check (zero `EnumWindows`):
/// 1. True D3D/Vulkan exclusive fullscreen (`QUNS_RUNNING_D3D_FULL_SCREEN`) overlapping or on the
///    same monitor as CatTyping -> always yields safely regardless of `yield_on_fullscreen`.
/// 2. True fullscreen video/game overlapping CatTyping when `yield_on_fullscreen` is enabled.
/// 3. Fullscreen Remote Desktop (`mstsc.exe` / `TscShellContainerClass`, etc.) or non-topmost
///    fullscreen dedicated screenshot utility overlapping CatTyping.
#[cfg(windows)]
pub(crate) fn win_detect_fg_yield_action(
    our_hwnd: windows_sys::Win32::Foundation::HWND,
    fg_hwnd: windows_sys::Win32::Foundation::HWND,
    yield_on_fullscreen: bool,
) -> WinFgYieldCheck {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowRect, GetWindowThreadProcessId};

    let empty_rc = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut check = WinFgYieldCheck {
        decision: WinFgYieldDecision::None,
        fg_pid: 0,
        track_fg_above: false,
        our_rc: empty_rc,
        our_rc_valid: false,
    };
    if our_hwnd.is_null() {
        return check;
    }
    if unsafe { GetWindowRect(our_hwnd, &mut check.our_rc) } == 0 {
        return check;
    }
    check.our_rc_valid = true;

    if fg_hwnd.is_null() || fg_hwnd == our_hwnd {
        return check;
    }

    let mut fg_pid: u32 = 0;
    unsafe {
        let _ = GetWindowThreadProcessId(fg_hwnd, &mut fg_pid);
    }
    check.fg_pid = fg_pid;
    if fg_pid == 0 || fg_pid == std::process::id() {
        return check;
    }

    let fg_cls = win_window_class_name(fg_hwnd);
    let fg_ignored_shell = !fg_cls.is_empty() && is_ignored_shell_window_class(&fg_cls);
    let fg_overlaps = win_rect_overlaps_hwnd(&check.our_rc, fg_hwnd);
    check.track_fg_above = !fg_ignored_shell && fg_overlaps;

    let fg_is_other_visible_app = !fg_ignored_shell && !win_is_iconic(fg_hwnd);
    if !fg_is_other_visible_app {
        return check;
    }

    let is_d3d_exclusive = win_is_d3d_exclusive_fullscreen();
    let fg_overlaps_or_same_monitor =
        fg_overlaps || (is_d3d_exclusive && win_same_monitor(fg_hwnd, our_hwnd));
    if is_d3d_exclusive && fg_overlaps_or_same_monitor {
        check.decision = classify_fg_yield_decision(
            true,
            true,
            fg_overlaps,
            true,
            yield_on_fullscreen,
            false,
            false,
        );
        return check;
    }

    let mut is_true_fs = false;
    let mut is_rdp_or_ss = false;
    if fg_overlaps {
        if yield_on_fullscreen && win_is_true_fullscreen_geometry(fg_hwnd) {
            is_true_fs = true;
        } else {
            let fg_exe = win_process_exe_name_by_pid(fg_pid);
            if (is_remote_desktop_window(&fg_cls, &fg_exe)
                || (!win_is_topmost(fg_hwnd) && is_dedicated_screenshot_exe(&fg_exe)))
                && win_is_fullscreen_on_monitor(fg_hwnd)
            {
                is_rdp_or_ss = true;
            }
        }
    }

    check.decision = classify_fg_yield_decision(
        fg_is_other_visible_app,
        fg_overlaps_or_same_monitor,
        fg_overlaps,
        is_d3d_exclusive,
        yield_on_fullscreen,
        is_true_fs,
        is_rdp_or_ss,
    );
    check
}

/// Tier-2 single-pass `EnumWindows` scan covering (#40, #152):
/// - whether `fg_hwnd` sits above `our_hwnd` in Z-order (eliminating a 2nd `EnumWindows`),
/// - visible, uncloaked Windows 10/11 Shell flyouts overlapping CatTyping (Clock Calendar,
///   Notification Center, Quick Settings, Tray Overflow, Windows Toast Notifications),
/// - small/medium `WS_EX_TOPMOST` + (`WS_EX_TOOLWINDOW` | `WS_EX_NOACTIVATE`) notification toast
///   popups from other apps (e.g. Telegram, WeChat, QQ, Slack) overlapping CatTyping (excluding IME),
/// - gentle `HoldBelow` for heavy GPU/CAD foreground popups (e.g. AutoCAD Dynamic Input / palettes).
#[cfg(windows)]
pub(crate) fn win_scan_yield_windows(
    our_hwnd: windows_sys::Win32::Foundation::HWND,
    fg_hwnd: windows_sys::Win32::Foundation::HWND,
    fg_check: &WinFgYieldCheck,
    heavy_gpu_active: bool,
) -> WinYieldScanResult {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
        GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
    };

    if our_hwnd.is_null() || !fg_check.our_rc_valid {
        return WinYieldScanResult {
            action: WinYieldAction::None,
            fg_above_our: false,
        };
    }

    #[repr(C)]
    struct YieldScanCtx {
        our_hwnd: HWND,
        our_pid: u32,
        our_rc: RECT,
        fg_hwnd: HWND,
        fg_pid: u32,
        heavy_gpu_active: bool,
        track_fg_above: bool,
        seen_our_hwnd: bool,
        fg_is_above_our: bool,
        any_blocker_above: bool,
        lowest_topmost_below: isize,
        lowest_non_topmost_flyout_below: isize,
    }

    unsafe extern "system" fn scan_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam as *mut YieldScanCtx);
        if hwnd == ctx.our_hwnd {
            ctx.seen_our_hwnd = true;
            return 1;
        }
        if ctx.track_fg_above && !ctx.seen_our_hwnd && hwnd == ctx.fg_hwnd {
            ctx.fg_is_above_our = true;
        }
        if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
            return 1;
        }
        let mut pid: u32 = 0;
        let _ = GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == ctx.our_pid {
            return 1;
        }

        let mut rc = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hwnd, &mut rc) == 0 {
            return 1;
        }
        let w = rc.right - rc.left;
        let h = rc.bottom - rc.top;
        let is_fg_heavy_pid = ctx.heavy_gpu_active && ctx.fg_pid != 0 && pid == ctx.fg_pid;
        if is_fg_heavy_pid {
            if w < 16 || h < 16 {
                return 1;
            }
        } else if w < 40 || h < 40 {
            return 1;
        }
        if !(rc.left < ctx.our_rc.right
            && rc.right > ctx.our_rc.left
            && rc.top < ctx.our_rc.bottom
            && rc.bottom > ctx.our_rc.top)
        {
            return 1;
        }

        let ex = win_get_window_long_ptr_w(hwnd, GWL_EXSTYLE);
        // Never yield to click-through transparent overlays (e.g. HUDs / crosshair / other pets).
        if (ex & (WS_EX_TRANSPARENT as isize)) != 0 {
            return 1;
        }

        let is_topmost = (ex & (WS_EX_TOPMOST as isize)) != 0;
        let cls = win_window_class_name(hwnd);
        if is_ime_overlay_class(&cls) {
            return 1;
        }
        let is_flyout = is_system_shell_flyout_class(&cls);
        let is_tool_or_noactivate = (ex & (WS_EX_TOOLWINDOW as isize)) != 0
            || (ex & (WS_EX_NOACTIVATE as isize)) != 0;

        // While a heavy GPU/CAD app is foreground, treat its overlapping WS_EX_TOPMOST tool or
        // non-activating popups gently: HoldBelow if already above us, and avoid SetWindowPos
        // Z-order churn if they sit below us (#152).
        if !is_flyout && is_fg_heavy_pid && is_topmost && is_tool_or_noactivate {
            if !ctx.seen_our_hwnd && !win_is_window_cloaked(hwnd) {
                ctx.any_blocker_above = true;
            }
            return 1;
        }

        if w < 40 || h < 40 {
            return 1;
        }

        let is_toast = !is_flyout
            && is_topmost
            && is_tool_or_noactivate
            && is_plausible_toast_popup_size(w, h);
        let is_screenshot_overlay = if !is_flyout && !is_toast && is_topmost {
            let exe = win_process_exe_name_by_pid(pid);
            is_screenshot_overlay_window(&exe, true, win_is_fullscreen_on_monitor(hwnd))
        } else {
            false
        };

        if !is_flyout && !is_toast && !is_screenshot_overlay {
            return 1;
        }
        if win_is_window_cloaked(hwnd) {
            return 1;
        }

        if !ctx.seen_our_hwnd {
            ctx.any_blocker_above = true;
        } else if is_topmost {
            ctx.lowest_topmost_below = hwnd as isize;
        } else if is_flyout {
            ctx.lowest_non_topmost_flyout_below = hwnd as isize;
        }
        1
    }

    let mut ctx = YieldScanCtx {
        our_hwnd,
        our_pid: std::process::id(),
        our_rc: fg_check.our_rc,
        fg_hwnd,
        fg_pid: fg_check.fg_pid,
        heavy_gpu_active,
        track_fg_above: fg_check.track_fg_above,
        seen_our_hwnd: false,
        fg_is_above_our: false,
        any_blocker_above: false,
        lowest_topmost_below: 0,
        lowest_non_topmost_flyout_below: 0,
    };
    unsafe {
        let _ = EnumWindows(Some(scan_proc), (&mut ctx as *mut YieldScanCtx) as LPARAM);
    }

    let action = if ctx.lowest_non_topmost_flyout_below != 0 {
        WinYieldAction::DemoteBehind {
            target: ctx.lowest_non_topmost_flyout_below,
            from_fg: false,
            is_d3d_exclusive: false,
        }
    } else if ctx.lowest_topmost_below != 0 {
        WinYieldAction::PlaceBelowTopmost(ctx.lowest_topmost_below)
    } else if ctx.any_blocker_above {
        WinYieldAction::HoldBelow
    } else {
        WinYieldAction::None
    };
    WinYieldScanResult {
        action,
        fg_above_our: ctx.fg_is_above_our,
    }
}

#[cfg(windows)]
pub(crate) fn win_place_below_hwnd(
    our_hwnd: windows_sys::Win32::Foundation::HWND,
    target_hwnd: windows_sys::Win32::Foundation::HWND,
    drop_topmost: bool,
) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_NOTOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };
    if our_hwnd.is_null() {
        return;
    }
    unsafe {
        if drop_topmost {
            let _ = SetWindowPos(
                our_hwnd,
                HWND_NOTOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            // If `target_hwnd` is itself WS_EX_TOPMOST, HWND_NOTOPMOST already placed `our_hwnd`
            // strictly beneath it — calling SetWindowPos(our_hwnd, target_hwnd) would re-promote
            // `our_hwnd` back into the topmost band! Only insert below non-topmost targets.
            if !target_hwnd.is_null() && target_hwnd != our_hwnd && !win_is_topmost(target_hwnd) {
                let _ = SetWindowPos(
                    our_hwnd,
                    target_hwnd,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        } else if !target_hwnd.is_null() && target_hwnd != our_hwnd {
            let _ = SetWindowPos(
                our_hwnd,
                target_hwnd,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
}

#[cfg(windows)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn win_rects_overlap(
    a: windows_sys::Win32::Foundation::HWND,
    b: windows_sys::Win32::Foundation::HWND,
) -> bool {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;
    let mut ra = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut rb = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe {
        if GetWindowRect(a, &mut ra) == 0 || GetWindowRect(b, &mut rb) == 0 {
            return true;
        }
    }
    ra.left < rb.right && ra.right > rb.left && ra.top < rb.bottom && ra.bottom > rb.top
}

/// Inspired by BongoCat ADR-0096: determine whether the foreground window is
/// currently stacked above our pet window in Windows Z-order using early-exit
/// synchronous EnumWindows (covering both WS_EX_TOPMOST fullscreen windows and
/// Shell-elevated borderless / FSO fullscreen windows on any monitor).
#[cfg(windows)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn win_window_is_above(
    candidate: windows_sys::Win32::Foundation::HWND,
    model: windows_sys::Win32::Foundation::HWND,
) -> bool {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::EnumWindows;

    if candidate.is_null() || model.is_null() || candidate == model {
        return false;
    }
    if win_is_ignored_shell_window(candidate) || !win_rects_overlap(candidate, model) {
        return false;
    }

    #[repr(C)]
    struct OrderCtx {
        candidate: HWND,
        model: HWND,
        candidate_above: bool,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam as *mut OrderCtx);
        if hwnd == ctx.candidate {
            ctx.candidate_above = true;
            0
        } else if hwnd == ctx.model {
            0
        } else {
            1
        }
    }

    let mut ctx = OrderCtx {
        candidate,
        model,
        candidate_above: false,
    };
    unsafe {
        let _ = EnumWindows(Some(enum_proc), (&mut ctx as *mut OrderCtx) as LPARAM);
    }
    ctx.candidate_above
}

#[cfg(windows)]
pub fn win_gentle_reassert_topmost(win: &tauri::WebviewWindow) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };
    let Ok(raw_hwnd) = win.hwnd() else {
        return;
    };
    let hwnd = raw_hwnd.0 as windows_sys::Win32::Foundation::HWND;
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

#[cfg(all(test, windows))]
mod windows_zorder_tests {
    use super::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOSIZE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };

    static ZORDER_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn detects_and_recovers_topmost_zorder_without_stealing_focus() {
        let _guard = ZORDER_TEST_LOCK.lock().unwrap();
        let class_name: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let title: Vec<u16> = "KuroCatZOrderTest\0".encode_utf16().collect();
        unsafe {
            let hinst = GetModuleHandleW(std::ptr::null());
            let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            let model = CreateWindowExW(
                ex,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                100,
                100,
                200,
                200,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinst,
                std::ptr::null(),
            );
            let fg = CreateWindowExW(
                ex,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                120,
                120,
                200,
                200,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinst,
                std::ptr::null(),
            );
            assert!(!model.is_null() && !fg.is_null());
            assert!(win_is_topmost(model));
            assert!(win_is_topmost(fg));

            // Place simulated foreground topmost window above model
            SetWindowPos(
                fg,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            assert!(
                win_window_is_above(fg, model),
                "expected fg topmost window to be detected above model"
            );

            // Reassert model to HWND_TOPMOST (same call as win_gentle_reassert_topmost)
            SetWindowPos(
                model,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            assert!(
                !win_window_is_above(fg, model),
                "expected model to sit above fg after HWND_TOPMOST reassert"
            );

            // Move fg away so rectangles no longer overlap (e.g. another monitor)
            SetWindowPos(fg, HWND_TOPMOST, 2000, 2000, 200, 200, SWP_NOACTIVATE);
            assert!(
                !win_window_is_above(fg, model),
                "non-overlapping fg window should never trigger topmost reorder"
            );

            // Verify SetWindowPos allows borderless pet window top headroom above y=0 (no Aero top-edge lock!)
            SetWindowPos(
                model,
                std::ptr::null_mut(),
                300,
                -70,
                0,
                0,
                SWP_NOSIZE
                    | windows_sys::Win32::UI::WindowsAndMessaging::SWP_NOZORDER
                    | SWP_NOACTIVATE,
            );
            let mut rc = windows_sys::Win32::Foundation::RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            assert_ne!(
                windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect(model, &mut rc),
                0
            );
            assert_eq!(rc.top, -70, "SetWindowPos should place pet window cleanly at y=-70 without top-edge clamp");

            let _ = DestroyWindow(fg);
            let _ = DestroyWindow(model);
        }

        // Verify elevation query runs safely without panicking
        let _ = win_is_elevated();
    }

    #[test]
    fn yields_below_topmost_toast_and_classifies_rdp_and_shell_flyouts() {
        let _guard = ZORDER_TEST_LOCK.lock().unwrap();
        assert!(is_remote_desktop_window("TscShellContainerClass", "mstsc.exe"));
        assert!(is_remote_desktop_window("AnyClass", "MSTSC.EXE"));
        assert!(is_remote_desktop_window("AnyClass", "msrdc.exe"));
        assert!(is_remote_desktop_window("AnyClass", "RustDesk.exe"));
        assert!(!is_remote_desktop_window("Chrome_WidgetWin_1", "chrome.exe"));
        assert!(!is_remote_desktop_window("UnrealWindow", "Game.exe"));

        assert!(is_system_shell_flyout_class("Windows.UI.Core.CoreWindow"));
        assert!(is_system_shell_flyout_class("XamlExplorerHostIslandWindow"));
        assert!(is_system_shell_flyout_class("ControlCenterWindow"));
        assert!(is_system_shell_flyout_class("NotifyIconOverflowWindow"));
        assert!(!is_system_shell_flyout_class("Shell_TrayWnd"));
        assert!(!is_system_shell_flyout_class("Progman"));

        assert!(is_plausible_toast_popup_size(360, 120)); // Telegram / Windows toast at 100% DPI
        assert!(is_plausible_toast_popup_size(720, 240)); // Toast at 200% DPI
        assert!(!is_plausible_toast_popup_size(20, 20));  // tiny hidden helper window
        assert!(!is_plausible_toast_popup_size(1920, 1080)); // fullscreen game/app

        // Verify win_place_below_hwnd cleanly slips model beneath a topmost notification popup
        // while keeping model topmost (drop_topmost = false) AND demotes when drop_topmost = true.
        let class_name: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let title: Vec<u16> = "KuroCatYieldTest\0".encode_utf16().collect();
        unsafe {
            let hinst = GetModuleHandleW(std::ptr::null());
            let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            let toast = CreateWindowExW(
                ex,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                200,
                200,
                340,
                110,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinst,
                std::ptr::null(),
            );
            let model = CreateWindowExW(
                ex,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                220,
                210,
                260,
                260,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinst,
                std::ptr::null(),
            );
            assert!(!toast.is_null() && !model.is_null());

            // Put model above toast first, then yield directly below toast.
            SetWindowPos(
                model,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            assert!(win_window_is_above(model, toast));

            win_place_below_hwnd(model, toast, false);
            assert!(
                win_window_is_above(toast, model),
                "toast popup must sit above model after yielding"
            );
            assert!(
                win_is_topmost(model),
                "model must retain WS_EX_TOPMOST when yielding below a topmost toast"
            );

            // Simulate fullscreen Remote Desktop demotion (drop_topmost = true)
            win_place_below_hwnd(model, toast, true);
            assert!(
                !win_is_topmost(model),
                "model must drop WS_EX_TOPMOST when demoting behind fullscreen RDP"
            );

            let _ = DestroyWindow(model);
            let _ = DestroyWindow(toast);
        }
    }
}
