use crate::*;

/// Edge peek: only the head and gripping paws at the window's edge (`peek_edge` "left" or "right") are interactive.
pub(crate) fn is_over_peek_silhouette(rx: f64, ry: f64, peek_edge: &str) -> (bool, bool) {
    let cx = if peek_edge == "right" { 0.84 } else { 0.16 };
    let dx = (rx - cx) / 0.28;
    let dy = (ry - 0.50) / 0.34;
    let over_head = (dx * dx + dy * dy) <= 1.0;
    (over_head, over_head)
}

/// Click-through silhouette for the 3D cat, measured on screenshots of the real window.
/// The scene is drawn at the same pixel size in every layout, centred in the pet box, so the
/// shapes are pixel offsets from the box centre (scale 1); the box size differs per layout.
pub(crate) fn is_over_cat3d_silhouette(rx: f64, ry: f64, layout: &str) -> (bool, bool) {
    let (w, h) = match layout {
        "108" => (540.0, 456.0),
        "tkl" => (480.0, 450.0),
        _ => (420.0, 440.0),
    };
    let x = rx * w - w / 2.0;
    let y = ry * h - h / 2.0;
    let in_ellipse = |cx: f64, cy: f64, rx: f64, ry: f64| {
        let dx = (x - cx) / rx;
        let dy = (y - cy) / ry;
        dx * dx + dy * dy <= 1.0
    };
    let over_body = in_ellipse(2.0, -3.0, 72.0, 125.0);
    let over_head = in_ellipse(2.0, -72.0, 68.0, 58.0);
    let over_tail = (55.0..=170.0).contains(&x) && (-35.0..=112.0).contains(&y);
    let over_cat = over_body || over_head || over_tail;
    // Symmetric so the left-hand layout (K15: keyboard mirrored to the left) stays clickable.
    let over_board = (-162.0..=162.0).contains(&x) && (112.0..=186.0).contains(&y);
    (over_cat || over_board, over_cat)
}

/// Ensures the top update/unlock toast pill (up to ~54px tall including top margin)
/// remains clickable even when the pet window is scaled down to 20%-36%.
pub(crate) fn banner_hit_ry_limit(win_log_h: f64) -> f64 {
    (54.0 / win_log_h.max(1.0)).clamp(0.19, 0.55)
}

/// K57: the reminder bubble's [x, y, width, height] in the pet window's CSS pixels; None while no bubble shows.
static REMINDER_RECT: Mutex<Option<[f64; 4]>> = Mutex::new(None);

/// A test build's scene button, the same way.
static SCENE_BUTTON_RECT: Mutex<Option<[f64; 4]>> = Mutex::new(None);

pub(crate) fn set_scene_button_rect(rect: Option<[f64; 4]>) {
    if let Ok(mut r) = SCENE_BUTTON_RECT.lock() {
        *r = usable_rect(rect);
    }
}

pub(crate) fn set_reminder_rect(rect: Option<[f64; 4]>) {
    if let Ok(mut r) = REMINDER_RECT.lock() {
        *r = usable_rect(rect);
    }
    // The macOS loop waits for pointer moves; a bubble that appears or goes must be decided now.
    wake_hit_test();
}

fn usable_rect(rect: Option<[f64; 4]>) -> Option<[f64; 4]> {
    rect.filter(|r| r.iter().all(|v| v.is_finite()) && r[2] > 0.0 && r[3] > 0.0)
}

fn reminder_rect() -> Option<[f64; 4]> {
    REMINDER_RECT.lock().ok().and_then(|r| *r)
}

/// K58: the native loop sends the head's anchor only while a reminder bubble shows.
pub(crate) fn reminder_bubble_shown() -> bool {
    reminder_rect().is_some()
}

fn rect_contains(rect: Option<[f64; 4]>, x: f64, y: f64) -> bool {
    rect.is_some_and(|[rx, ry, rw, rh]| x >= rx && x <= rx + rw && y >= ry && y <= ry + rh)
}

/// A point on a monitor (x, y, w, h), -1..1 from its middle; a point on another monitor counts as the near edge.
fn from_monitor_middle(cx: i32, cy: i32, (mx, my, mw, mh): (i32, i32, u32, u32)) -> (f64, f64) {
    let at = |c: i32, m: i32, len: u32| (f64::from(c - m) / f64::from(len.max(1)) * 2.0 - 1.0).clamp(-1.0, 1.0);
    (at(cx, mx, mw), at(cy, my, mh))
}

/// K4: the hook's pointer moves, clicks and Alt presses wake the hit-test loop. On macOS the loop waits for them
/// (up to `IDLE_WAIT`) instead of polling the cursor; Windows still polls.
static HIT_TEST_WAKE: (Mutex<bool>, std::sync::Condvar) = (Mutex::new(false), std::sync::Condvar::new());

/// The longest the macOS loop sleeps with the pointer still: banner, settings and window changes it catches late.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const IDLE_WAIT: Duration = Duration::from_millis(500);

pub(crate) fn wake_hit_test() {
    let (flag, cv) = &HIT_TEST_WAKE;
    if let Ok(mut woken) = flag.lock() {
        *woken = true;
        cv.notify_one();
    }
}

/// Waits up to `timeout` (zero: just looks) for a wake and takes it: true when one came.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn take_hit_test_wake(timeout: Duration) -> bool {
    let (flag, cv) = &HIT_TEST_WAKE;
    let Ok(woken) = flag.lock() else { return false };
    let Ok((mut woken, _)) = cv.wait_timeout_while(woken, timeout, |w| !*w) else { return false };
    std::mem::take(&mut *woken)
}

/// Whether the hook's moves reach the loop: any wake says yes; an idle wait that ran out while the pointer moved
/// says no (no Input Monitoring, a stopped event tap), and the loop polls until a wake comes again.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn hook_moves_arrive(was: bool, woken: bool, waited: bool, pointer_moved: bool) -> bool {
    woken || (was && !(waited && pointer_moved))
}

/// Shared Remote Desktop app detector for macOS (#40 parity with Windows RDP yield).
#[cfg_attr(all(not(target_os = "macos"), not(test)), allow(dead_code))]
pub(crate) fn macos_is_remote_desktop_app(bundle_id: &str, localized_name: &str) -> bool {
    let bid = bundle_id.trim().to_ascii_lowercase();
    let name = localized_name.trim().to_ascii_lowercase();
    const RDP_BUNDLES: &[&str] = &[
        "com.microsoft.rdc.macos",
        "com.microsoft.rdc.osx",
        "com.microsoft.rdc.mac",
        "com.apple.screensharing",
        "com.carriez.rustdesk",
        "com.youqu.todesk.mac",
        "tv.parsec.www",
        "com.teamviewer.teamviewer",
        "com.philandro.anydesk",
        "com.realvnc.vncviewer",
        "com.moonlight-stream.moonlight",
        "com.sunlogin.client",
        "com.oray.sunlogin",
        "com.vmware.horizon",
        "com.citrix.receiver",
        "com.citrix.icaclient",
        "com.parallels.desktop.console",
    ];
    if RDP_BUNDLES.iter().any(|p| bid == *p || bid.starts_with(p)) {
        return true;
    }
    matches!(
        name.as_str(),
        "windows app"
            | "microsoft remote desktop"
            | "screen sharing"
            | "屏幕共享"
            | "rustdesk"
            | "todesk"
            | "parsec"
            | "anydesk"
            | "teamviewer"
            | "vnc viewer"
            | "moonlight"
    )
}

pub(crate) fn start_hit_test_loop(
    app: AppHandle,
    settings: Arc<Mutex<AppSettings>>,
    menu_open: Arc<AtomicBool>,
    dragging: Arc<AtomicBool>,
    update_banner_open: Arc<AtomicBool>,
    paused_guard: Arc<AtomicBool>,
) {
    let peek_edge_state = app.state::<AppState>().peek_edge.clone();
    std::thread::spawn(move || {
        let mut last_ignore: Option<bool> = None;
        let mut last_cursor: (i32, i32) = (i32::MIN, i32::MIN);
        let mut last_over_cat = false;
        let mut last_inside_pet = false;
        let mut last_alt_override = false;
        let mut last_effective_locked = false;
        let mut last_key_vk: Option<u32> = None;
        let mut last_cursor_emit = instant_ago(Duration::from_secs(1));
        let mut monitor: Option<(i32, i32, u32, u32)> = None;
        let mut last_monitor_check = instant_ago(Duration::from_secs(10));
        let mut sleep_ms: u64 = 25;
        let mut main_win: Option<tauri::WebviewWindow> = None;
        #[cfg(windows)]
        let mut drift_ticks: u8 = 0;
        #[cfg(windows)]
        let mut last_drift_check = instant_ago(Duration::from_secs(1));
        #[cfg(windows)]
        let mut zorder_guard = WinZOrderGuardState::default();
        #[cfg(windows)]
        let mut last_topmost_check = instant_ago(Duration::from_secs(1));
        #[cfg(windows)]
        let mut last_enum_check = instant_ago(Duration::from_secs(4));
        #[cfg(windows)]
        let mut last_topmost_reassert = instant_ago(Duration::from_secs(35));
        #[cfg(windows)]
        let mut last_demote_at = instant_ago(Duration::from_secs(5));
        #[cfg(windows)]
        let mut win_lbtn_was_down = false;
        #[cfg(windows)]
        let mut win_press_start: Option<(i32, i32, Instant)> = None;
        #[cfg(windows)]
        let mut win_cached_hwnd: isize = 0;
        #[cfg(windows)]
        let mut win_cached_sf: f64 = 1.0;
        #[cfg(windows)]
        let mut win_last_sf_refresh = instant_ago(Duration::from_secs(10));
        #[cfg(windows)]
        let mut win_last_size: (i32, i32) = (0, 0);
        #[cfg(target_os = "macos")]
        let mut unix_last_rdp_check = instant_ago(Duration::from_secs(5));
        #[cfg(target_os = "macos")]
        let mut unix_yielded_rdp = false;
        // K4: wait for the hook's moves once they are known to arrive (the first pass polls).
        #[cfg(target_os = "macos")]
        let (mut moves_arrive, mut wait_for_moves, mut seen_cursor) = (true, false, (i32::MIN, i32::MIN));

        loop {
            std::thread::sleep(Duration::from_millis(sleep_ms));
            #[cfg(target_os = "macos")]
            let waited = wait_for_moves;
            #[cfg(target_os = "macos")]
            let woken = take_hit_test_wake(if waited { IDLE_WAIT } else { Duration::ZERO });

            if paused_guard.load(Ordering::Relaxed) {
                #[cfg(windows)]
                {
                    win_press_start = None;
                    win_lbtn_was_down = true;
                }
                sleep_ms = 120;
                continue;
            }
            // Looked up once: each lookup clones the webview, and with it an event loop proxy that adds and
            // removes a run loop source (most of this thread's time at idle). The main window lives as long as the app.
            if main_win.is_none() {
                main_win = app.get_webview_window("main");
            }
            let Some(win) = main_win.as_ref() else {
                #[cfg(windows)]
                {
                    win_press_start = None;
                    win_lbtn_was_down = true;
                    win_cached_hwnd = 0;
                }
                sleep_ms = 120;
                continue;
            };
            // Resolve our HWND once and validate via user32 `IsWindow` on the hit-test thread
            // so we avoid 4+ synchronous Tauri main-UI-thread round-trips on every 25-80ms tick (#152).
            #[cfg(windows)]
            let win_our_hwnd_opt: Option<windows_sys::Win32::Foundation::HWND> = {
                let cached = win_cached_hwnd as windows_sys::Win32::Foundation::HWND;
                if !cached.is_null()
                    && unsafe { windows_sys::Win32::UI::WindowsAndMessaging::IsWindow(cached) } != 0
                {
                    Some(cached)
                } else if let Ok(raw) = win.hwnd() {
                    win_cached_hwnd = raw.0 as isize;
                    Some(raw.0 as windows_sys::Win32::Foundation::HWND)
                } else {
                    win_cached_hwnd = 0;
                    None
                }
            };

            #[cfg(target_os = "macos")]
            let cached_mac_geom = if !dragging.load(Ordering::Acquire)
                && !MACOS_NATIVE_DRAG_ACTIVE.load(Ordering::Acquire)
            {
                macos_window_geom_cache()
                    .lock()
                    .ok()
                    .and_then(|g| g.get_fresh(Instant::now(), Duration::from_millis(400)))
            } else {
                None
            };

            let (sf, cached_win_rect) = {
                #[cfg(target_os = "macos")]
                if let Some(snap) = cached_mac_geom {
                    if !snap.visible {
                        sleep_ms = 120;
                        continue;
                    }
                    (
                        snap.scale_factor,
                        Some((snap.x, snap.y, snap.w.max(1) as f64, snap.h.max(1) as f64)),
                    )
                } else {
                    if !win.is_visible().unwrap_or(false) {
                        if let Ok(mut g) = macos_window_geom_cache().lock() {
                            g.store_full(false, 1.0, 0, 0, 1, 1, Instant::now());
                        }
                        sleep_ms = 120;
                        continue;
                    }
                    let sf = win.scale_factor().unwrap_or(1.0);
                    let Ok(pos) = win.outer_position() else {
                        continue;
                    };
                    let Ok(size) = win.outer_size() else {
                        continue;
                    };
                    if let Ok(mut g) = macos_window_geom_cache().lock() {
                        g.store_full(
                            true,
                            sf,
                            pos.x,
                            pos.y,
                            size.width,
                            size.height,
                            Instant::now(),
                        );
                    }
                    (
                        sf,
                        Some((
                            pos.x,
                            pos.y,
                            size.width.max(1) as f64,
                            size.height.max(1) as f64,
                        )),
                    )
                }
                #[cfg(windows)]
                {
                    let Some(our_hwnd) = win_our_hwnd_opt else {
                        win_press_start = None;
                        win_lbtn_was_down = true;
                        sleep_ms = 50;
                        continue;
                    };
                    if unsafe {
                        windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible(our_hwnd)
                    } == 0
                    {
                        win_press_start = None;
                        win_lbtn_was_down = true;
                        sleep_ms = 120;
                        continue;
                    }
                    let mut rc = windows_sys::Win32::Foundation::RECT {
                        left: 0,
                        top: 0,
                        right: 0,
                        bottom: 0,
                    };
                    if unsafe {
                        windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect(
                            our_hwnd, &mut rc,
                        )
                    } == 0
                    {
                        continue;
                    }
                    let rw = (rc.right - rc.left).max(1);
                    let rh = (rc.bottom - rc.top).max(1);
                    let sf = if let Some(fast_sf) = win_window_scale_factor_fast(our_hwnd) {
                        win_cached_sf = fast_sf;
                        win_last_size = (rw, rh);
                        fast_sf
                    } else {
                        if (rw, rh) != win_last_size
                            || win_last_sf_refresh.elapsed() >= Duration::from_secs(2)
                        {
                            if let Ok(queried_sf) = win.scale_factor() {
                                win_cached_sf = queried_sf;
                            }
                            win_last_size = (rw, rh);
                            win_last_sf_refresh = Instant::now();
                        }
                        win_cached_sf
                    };
                    (sf, Some((rc.left, rc.top, rw as f64, rh as f64)))
                }
            };

            let Some((cx, cy)) = get_cursor_pos(sf) else {
                continue;
            };

            let (win_x, win_y, w, h) = if let Some(rect) = cached_win_rect {
                rect
            } else {
                {
                    let Ok(pos) = win.outer_position() else {
                        continue;
                    };
                    let Ok(size) = win.outer_size() else {
                        continue;
                    };
                    (pos.x, pos.y, size.width.max(1) as f64, size.height.max(1) as f64)
                }
            };
            // The transparent top/left/right bubble headroom aprons must not stretch the original
            // hit silhouettes or capture desktop clicks above/beside the cat.
            let ins = crate::window::bubble_headroom::sanitize_insets_for_window(
                crate::window::bubble_headroom::insets_phys(&app),
                w,
                h,
            );
            let pet_x = win_x + ins.left;
            let pet_y = win_y + ins.top;
            let w = (w - f64::from(ins.left + ins.right)).max(1.0);
            let h = (h - f64::from(ins.top)).max(1.0);
            let rx = (cx - pet_x) as f64 / w;
            let ry = (cy - pet_y) as f64 / h;
            let inside = (0.0..=1.0).contains(&rx) && (0.0..=1.0).contains(&ry);
            let (locked, always_on_top, yield_on_fullscreen, layout_str, cur_scale) = {
                let s = settings.lock().unwrap();
                let layout = match s.keyboard_layout.as_str() {
                    "108" => "108",
                    "tkl" => "tkl",
                    _ => "65",
                };
                (
                    s.click_through_locked,
                    s.always_on_top,
                    s.yield_on_fullscreen,
                    layout,
                    s.scale.clamp(0.20, 1.50),
                )
            };
            #[cfg(target_os = "macos")]
            let _ = yield_on_fullscreen;

            let is_menu = menu_open.load(Ordering::Relaxed);
            #[cfg(windows)]
            let is_drag =
                dragging.load(Ordering::Acquire) || WIN_NATIVE_DRAG_ACTIVE.load(Ordering::Acquire);
            #[cfg(target_os = "macos")]
            let is_drag =
                dragging.load(Ordering::Acquire) || MACOS_NATIVE_DRAG_ACTIVE.load(Ordering::Acquire);
            let is_banner = update_banner_open.load(Ordering::Relaxed);

            // Continuous ADR-0096-style Windows Z-order guard with #40 yield & D3D exclusive safety:
            // - Always yields safely below true Direct3D/Vulkan exclusive-fullscreen games
            //   (`QUNS_RUNNING_D3D_FULL_SCREEN`) on the same monitor so repeated `HWND_TOPMOST`
            //   battles never break exclusive swapchains or trigger stutter / DXGI device-lost crashes.
            // - Yields below fullscreen Remote Desktop (`mstsc.exe`, etc.), fullscreen apps (when
            //   `yield_on_fullscreen` is enabled), visible Windows 10/11 system flyouts, and
            //   overlapping topmost notification toasts without hiding the pet.
            // - Restores `HWND_TOPMOST` promptly once the exclusive game / Remote Desktop / flyout closes.
            // - Throttles `EnumWindows` and strictly caps per-HWND `SetWindowPos(HWND_TOPMOST)`
            //   retries during active borderless games / heavy GPU apps to prevent Z-order fighting.
            #[cfg(windows)]
            if always_on_top && !is_menu && !is_drag {
                let fg_raw = win_foreground_hwnd();
                let fg_id = fg_raw as isize;
                zorder_guard.on_foreground_observed(fg_id);
                let heavy_gpu_now = crate::input::game_detect::is_heavy_gpu_app_active();
                let need_check = zorder_guard
                    .should_run_guard_tick(last_topmost_check.elapsed(), heavy_gpu_now);
                if need_check {
                    last_topmost_check = Instant::now();
                    if let Some(our_hwnd) = win_our_hwnd_opt {
                        if !win_is_iconic(our_hwnd) {
                            let fg_check =
                                win_detect_fg_yield_action(our_hwnd, fg_raw, yield_on_fullscreen);
                            let fg_yield_active = fg_check.decision != WinFgYieldDecision::None;
                            let our_is_topmost = win_is_topmost(our_hwnd);
                            let lost_topmost = !zorder_guard.yielded_notopmost && !our_is_topmost;
                            let run_enum = zorder_guard.should_run_enum_scan(
                                heavy_gpu_now,
                                fg_yield_active,
                                lost_topmost,
                                last_enum_check.elapsed(),
                                last_topmost_reassert.elapsed(),
                            );
                            zorder_guard.fg_just_changed = false;

                            let yield_res = match fg_check.decision {
                                WinFgYieldDecision::DemoteD3dExclusive => WinYieldScanResult {
                                    action: WinYieldAction::DemoteBehind {
                                        target: fg_id,
                                        from_fg: true,
                                        is_d3d_exclusive: true,
                                    },
                                    fg_above_our: false,
                                },
                                WinFgYieldDecision::DemoteFullscreenOrRdp => WinYieldScanResult {
                                    action: WinYieldAction::DemoteBehind {
                                        target: fg_id,
                                        from_fg: true,
                                        is_d3d_exclusive: false,
                                    },
                                    fg_above_our: false,
                                },
                                WinFgYieldDecision::None => {
                                    if run_enum {
                                        last_enum_check = Instant::now();
                                        win_scan_yield_windows(
                                            our_hwnd,
                                            fg_raw,
                                            &fg_check,
                                            heavy_gpu_now,
                                        )
                                    } else {
                                        WinYieldScanResult {
                                            action: WinYieldAction::None,
                                            fg_above_our: false,
                                        }
                                    }
                                }
                            };

                            match yield_res.action {
                                WinYieldAction::DemoteBehind {
                                    target: target_raw,
                                    from_fg,
                                    is_d3d_exclusive,
                                } => {
                                    zorder_guard.reassert_attempts = 0;
                                    zorder_guard.pending_verify = false;
                                    let needs_demote = should_issue_demote(
                                        zorder_guard.yielded_notopmost,
                                        zorder_guard.yielded_target_hwnd,
                                        target_raw,
                                        our_is_topmost,
                                        is_d3d_exclusive,
                                        last_demote_at.elapsed(),
                                    );
                                    zorder_guard.yielded_notopmost = true;
                                    zorder_guard.yielded_by_fg = from_fg;
                                    zorder_guard.yielded_d3d_exclusive = is_d3d_exclusive;
                                    zorder_guard.yielded_target_hwnd = target_raw;
                                    if needs_demote {
                                        last_demote_at = Instant::now();
                                        let app_for_yield = app.clone();
                                        let _ = app.run_on_main_thread(move || {
                                            if let Some(w) =
                                                app_for_yield.get_webview_window("main")
                                            {
                                                if let Ok(h) = w.hwnd() {
                                                    win_place_below_hwnd(
                                                        h.0 as windows_sys::Win32::Foundation::HWND,
                                                        target_raw
                                                            as windows_sys::Win32::Foundation::HWND,
                                                        true,
                                                    );
                                                }
                                            }
                                        });
                                    }
                                }
                                WinYieldAction::PlaceBelowTopmost(target_raw) => {
                                    zorder_guard.pending_verify = false;
                                    if !heavy_gpu_now {
                                        zorder_guard.reassert_attempts = 0;
                                    }
                                    let app_for_yield = app.clone();
                                    let _ = app.run_on_main_thread(move || {
                                        if let Some(w) =
                                            app_for_yield.get_webview_window("main")
                                        {
                                            if let Ok(h) = w.hwnd() {
                                                win_place_below_hwnd(
                                                    h.0 as windows_sys::Win32::Foundation::HWND,
                                                    target_raw
                                                        as windows_sys::Win32::Foundation::HWND,
                                                    false,
                                                );
                                            }
                                        }
                                    });
                                }
                                WinYieldAction::HoldBelow => {
                                    zorder_guard.pending_verify = false;
                                    if !heavy_gpu_now {
                                        zorder_guard.reassert_attempts = 0;
                                    }
                                }
                                WinYieldAction::None => {
                                    if zorder_guard.yielded_notopmost && run_enum {
                                        zorder_guard.clear_yield();
                                        zorder_guard.reassert_attempts = 0;
                                        let app_for_top = app.clone();
                                        let _ = app.run_on_main_thread(move || {
                                            if let Some(w) =
                                                app_for_top.get_webview_window("main")
                                            {
                                                if w.is_visible().unwrap_or(false) {
                                                    win_gentle_reassert_topmost(&w);
                                                }
                                            }
                                        });
                                        last_topmost_reassert = Instant::now();
                                    } else if !zorder_guard.yielded_notopmost {
                                        let fg_above =
                                            !lost_topmost && run_enum && yield_res.fg_above_our;

                                        if !lost_topmost && !fg_above {
                                            if run_enum {
                                                zorder_guard.on_enum_clean_topmost(
                                                    heavy_gpu_now,
                                                    last_topmost_reassert.elapsed(),
                                                );
                                            }
                                        } else if run_enum
                                            && zorder_guard.can_reassert_now(
                                                lost_topmost,
                                                heavy_gpu_now,
                                                last_topmost_reassert.elapsed(),
                                            )
                                        {
                                            let app_for_top = app.clone();
                                            let _ = app.run_on_main_thread(move || {
                                                if let Some(w) =
                                                    app_for_top.get_webview_window("main")
                                                {
                                                    if w.is_visible().unwrap_or(false) {
                                                        win_gentle_reassert_topmost(&w);
                                                    }
                                                }
                                            });
                                            last_topmost_reassert = Instant::now();
                                            zorder_guard.record_reassert(heavy_gpu_now);
                                        } else if run_enum
                                            && zorder_guard.reassert_attempts
                                                >= WinZOrderGuardState::max_reassert_attempts(
                                                    heavy_gpu_now,
                                                )
                                        {
                                            zorder_guard.pending_verify = false;
                                        }
                                    }
                                }
                            }
                        } else {
                            zorder_guard.fg_just_changed = false;
                        }
                    } else {
                        zorder_guard.fg_just_changed = false;
                    }
                }
            } else {
                zorder_guard.on_guard_suspended(always_on_top);
            }
            // Cross-platform #40 Remote Desktop & exclusive/fullscreen Metal game yield for macOS:
            // temporarily drop from `NSStatusWindowLevel` to `NSNormalWindowLevel` while a Remote
            // Desktop client or fullscreen game is frontmost, then restore promptly.
            #[cfg(target_os = "macos")]
            if always_on_top && !is_menu && !is_drag {
                if unix_last_rdp_check.elapsed() >= Duration::from_millis(450) {
                    unix_last_rdp_check = Instant::now();
                    let should_yield = crate::window::macos::frontmost_is_remote_desktop()
                        || crate::window::macos::frontmost_is_fullscreen_game();
                    if should_yield != unix_yielded_rdp {
                        unix_yielded_rdp = should_yield;
                        crate::window::macos::set_yielded_below_remote_desktop(win, should_yield);
                    }
                }
            } else if !always_on_top && unix_yielded_rdp {
                unix_yielded_rdp = false;
                crate::window::macos::set_yielded_below_remote_desktop(win, false);
            }
            let alt_override = crate::input::hook::is_alt_pressed();
            let effective_locked = locked && !alt_override;

            // Map window-relative (rx, ry) into exact pet-local (pet_rx, pet_ry): when the window hits
            // a min floor larger than `base * scale`, `catEngine.ts` anchors the pet bottom-right
            // (`offsetX = cw - drawW`, `offsetY = ch - drawH`).
            let (bw, bh) = base_dimensions(layout_str);
            let win_log_w = (w / sf).max(1.0);
            let win_log_h = (h / sf).max(1.0);
            let pet_w_frac = ((bw * cur_scale) / win_log_w).clamp(0.05, 1.0);
            let pet_h_frac = ((bh * cur_scale) / win_log_h).clamp(0.05, 1.0);
            let (pet_rx, pet_ry) = (
                (rx - (1.0 - pet_w_frac)) / pet_w_frac,
                (ry - (1.0 - pet_h_frac)) / pet_h_frac,
            );
            let inside_pet = (0.0..=1.0).contains(&pet_rx) && (0.0..=1.0).contains(&pet_ry);

            let cur_peek = peek_edge_state
                .lock()
                .map(|g| g.clone())
                .unwrap_or_else(|_| "none".to_string());
            let (over_interactive, raw_over_cat) = if cur_peek == "left" || cur_peek == "right" {
                if inside {
                    is_over_peek_silhouette(rx, ry, &cur_peek)
                } else {
                    (false, false)
                }
            } else if inside_pet {
                is_over_cat3d_silhouette(pet_rx, pet_ry, layout_str)
            } else {
                (false, false)
            };
            // While click-through is locked (and Alt is not held), suppress petting hover so users
            // aren't misled by squinting eyes when the cat is intentionally click-through.
            let over_cat = if effective_locked { false } else { raw_over_cat };

            let over_banner = is_banner && inside && ry <= banner_hit_ry_limit(win_log_h);
            // The bubble sits in the headroom above the pet, so measure from the window's own corner.
            // The scene button counts as one.
            let over_reminder = !effective_locked
                && [reminder_rect(), SCENE_BUTTON_RECT.lock().ok().and_then(|r| *r)].into_iter().any(|rect| {
                    rect_contains(rect, (cx - win_x) as f64 / sf.max(0.1), (cy - win_y) as f64 / sf.max(0.1))
                });
            // Windows unfocused / swallowed-mousedown drag fallback (#87, #26):
            // 1. Keep `WS_EX_TRANSPARENT` cleared while the user is holding the primary button
            //    after pressing over the interactive pet silhouette (eliminates fast-drag edge
            //    cutoff before JS reaches the 4px threshold).
            // 2. If WebView2 drops/delays `mousedown` (e.g. unfocused `focus:false` borderless
            //    window on Win11 25H2/26H2), launch the native 120Hz Windows drag loop directly
            //    once the pointer moves >= 6px while still confirming via `WindowFromPoint` that
            //    the initial press landed on our own pet window (never hijacking overlapping apps).
            #[cfg(windows)]
            let win_drag_armed = {
                let lbtn = crate::input::hook::win_async_primary_button_down()
                    || crate::input::hook::win_hook_left_button_down();
                if is_drag
                    || effective_locked
                    || is_menu
                    || is_banner
                {
                    win_press_start = None;
                } else if !win_lbtn_was_down && lbtn {
                    let hit_pet = if over_interactive || over_reminder {
                        win_our_hwnd_opt
                            .map(|h| win_point_belongs_to_pet(cx, cy, h))
                            .unwrap_or(false)
                    } else {
                        false
                    };
                    win_press_start = if hit_pet {
                        Some((cx, cy, Instant::now()))
                    } else {
                        None
                    };
                } else if lbtn {
                    if let Some((px, py, pressed_at)) = win_press_start {
                        if !dragging.load(Ordering::Acquire)
                            && !WIN_NATIVE_DRAG_ACTIVE.load(Ordering::Acquire)
                        {
                            let dist = ((cx - px) as f64).hypot((cy - py) as f64);
                            if (dist >= 6.0 && pressed_at.elapsed() >= Duration::from_millis(45))
                                || dist >= 10.0
                            {
                                win_press_start = None;
                                let app_for_drag = app.clone();
                                std::thread::spawn(move || {
                                    let _ = run_windows_native_drag(app_for_drag, Some((px, py)));
                                });
                            }
                        } else {
                            win_press_start = None;
                        }
                    }
                } else {
                    // Unfocused WebView2 quick-tap fallback: if the user pressed & released quickly
                    // (< 6px, <= 320ms) over our pet window without starting a drag, notify JS so
                    // nose boop & tail poke NEVER get swallowed by an unfocused focus:false window!
                    if let Some((px, py, pressed_at)) = win_press_start.take() {
                        if !dragging.load(Ordering::Acquire)
                            && !WIN_NATIVE_DRAG_ACTIVE.load(Ordering::Acquire)
                            && pressed_at.elapsed() <= Duration::from_millis(320)
                        {
                            let dist = ((cx - px) as f64).hypot((cy - py) as f64);
                            if dist < 6.0 {
                                let client_x = (px - win_x) as f64 / sf.max(0.1);
                                let client_y = (py - win_y) as f64 / sf.max(0.1);
                                let _ = app.emit(
                                    "kuro-native-tap",
                                    serde_json::json!({
                                        "clientX": client_x,
                                        "clientY": client_y,
                                    }),
                                );
                            }
                        }
                    }
                }
                win_lbtn_was_down = lbtn;
                win_press_start.is_some()
            };
            #[cfg(not(windows))]
            let win_drag_armed = false;

            let should_ignore = if is_drag || win_drag_armed || over_banner || over_reminder {
                false
            } else if effective_locked {
                true
            } else {
                !over_interactive
            };

            if last_ignore != Some(should_ignore) {
                #[cfg(windows)]
                let _ = win.set_ignore_cursor_events(should_ignore);
                #[cfg(not(windows))]
                {
                    let _ = win.set_ignore_cursor_events(should_ignore);
                }
                last_ignore = Some(should_ignore);
                #[cfg(windows)]
                {
                    drift_ticks = 0;
                }
            } else {
                // Self-heal Windows WS_EX_TRANSPARENT if DWM / Wallpaper Engine / Show-Desktop drifted it
                #[cfg(windows)]
                if inside || last_drift_check.elapsed() >= Duration::from_millis(250) {
                    last_drift_check = Instant::now();
                    let actual_opt = win_our_hwnd_opt.and_then(win_is_click_through_hwnd);
                    if let Some(actual_transparent) = actual_opt {
                        if actual_transparent != should_ignore {
                            drift_ticks = drift_ticks.saturating_add(1);
                            if drift_ticks >= 3 {
                                win_force_click_through(win, should_ignore);
                                let _ = win.set_ignore_cursor_events(should_ignore);
                                drift_ticks = 0;
                            }
                        } else {
                            drift_ticks = 0;
                        }
                    }
                }
            }

            let state_changed = over_cat != last_over_cat
                || inside_pet != last_inside_pet
                || alt_override != last_alt_override
                || effective_locked != last_effective_locked;
            let cursor_moved = last_cursor.0 == i32::MIN
                || (cx - last_cursor.0).abs() > 1
                || (cy - last_cursor.1).abs() > 1;
            let game_now = crate::input::game_detect::is_heavy_gpu_app_active();
            let min_emit_gap = if inside_pet {
                Duration::from_millis(30)
            } else if game_now {
                Duration::from_millis(90)
            } else {
                Duration::from_millis(45)
            };

            if state_changed || (cursor_moved && last_cursor_emit.elapsed() >= min_emit_gap) {
                last_cursor = (cx, cy);
                last_over_cat = over_cat;
                last_inside_pet = inside_pet;
                last_alt_override = alt_override;
                last_effective_locked = effective_locked;
                last_cursor_emit = Instant::now();
                // The native view fills the window: it takes window-relative points and maps them to its stage.
                let runtime = app.try_state::<crate::runtime::RuntimeHandle>();
                if let Some(rt) = &runtime {
                    if last_monitor_check.elapsed() >= Duration::from_secs(2) {
                        last_monitor_check = Instant::now();
                        if let Ok(Some(m)) = win.current_monitor() {
                            monitor = Some((m.position().x, m.position().y, m.size().width, m.size().height));
                        }
                    }
                    if let Some(m) = monitor {
                        rt.screen_cursor(from_monitor_middle(cx, cy, m));
                    }
                    rt.cursor(rx, ry, over_cat);
                }
                let native3d = runtime.is_some();
                let key_vk = match runtime {
                    // main.ts hitTestClickableKey presses no key while a drag runs.
                    Some(rt) if inside => rt.key_at(rx, ry, !effective_locked && !is_drag),
                    Some(rt) => {
                        rt.off_keys();
                        None
                    }
                    None => None,
                };
                // K54 (Tien, round 9): the native cat takes every move from `rt.cursor`; the webview only needs
                // the hover state (pet hover, key cursor, Alt) when it changes.
                let key_changed = std::mem::replace(&mut last_key_vk, key_vk) != key_vk;
                if !native3d || state_changed || key_changed {
                    let _ = app.emit(
                        "kuro-cursor",
                        WindowCursorInfo {
                            rel_x: pet_rx,
                            rel_y: pet_ry,
                            inside_window: inside_pet,
                            over_cat,
                            alt_override,
                            key_vk,
                        },
                    );
                }
            }

            // Adaptive polling interval: fast 25ms near/over pet window, low-overhead 50-80ms elsewhere! On macOS,
            // once the hook's moves arrive, the least gap between passes that wait for them (K4).
            let near_window = (-0.15..=1.15).contains(&rx) && (-0.15..=1.15).contains(&ry);
            sleep_ms = if win_drag_armed {
                12
            } else if near_window
                || is_drag
                || is_menu
                || alt_override
            {
                25
            } else if game_now {
                80
            } else {
                50
            };
            #[cfg(target_os = "macos")]
            {
                let pointer_moved = cx.abs_diff(seen_cursor.0) > 2 || cy.abs_diff(seen_cursor.1) > 2;
                seen_cursor = (cx, cy);
                moves_arrive = hook_moves_arrive(moves_arrive, woken, waited, pointer_moved);
                // A drag or the menu keeps the poll: their state changes without a move or a key.
                wait_for_moves = moves_arrive && !is_drag && !is_menu;
            }
        }
    });
}

#[cfg(test)]
mod cat3d_silhouette_tests {
    use super::is_over_cat3d_silhouette;

    const LAYOUTS: [&str; 3] = ["65", "tkl", "108"];

    #[test]
    fn cat3d_silhouette_covers_cat_board_and_mouse() {
        for layout in LAYOUTS {
            assert_eq!(is_over_cat3d_silhouette(0.50, 0.40, layout), (true, true), "{layout}");
            assert_eq!(is_over_cat3d_silhouette(0.50, 0.85, layout), (true, false), "{layout}");
        }
    }

    #[test]
    fn cat3d_silhouette_lets_the_sides_of_the_head_click_through() {
        for (layout, w, h) in [("65", 420.0, 440.0), ("tkl", 480.0, 450.0), ("108", 540.0, 456.0)] {
            let at = |x: f64, y: f64| is_over_cat3d_silhouette((w / 2.0 + x) / w, (h / 2.0 + y) / h, layout);
            assert_eq!(at(0.0, -100.0), (true, true), "head {layout}");
            assert_eq!(at(-120.0, -100.0), (false, false), "left of head {layout}");
            assert_eq!(at(120.0, -100.0), (false, false), "right of head {layout}");
            // K108: the hip curve, the arc's tip, the tip out to the side, the tip round the feet.
            for (x, y) in [(100.0, 60.0), (112.0, -28.0), (160.0, 106.0), (80.0, 108.0)] {
                assert_eq!(at(x, y), (true, true), "tail {x} {y} {layout}");
            }
            assert_eq!(at(-128.0, 135.0), (true, false), "mouse {layout}");
            assert_eq!(at(128.0, 135.0), (true, false), "left-hand mouse {layout}");
            assert_eq!(at(-155.0, 150.0), (true, false), "left-hand keyboard edge {layout}");
            assert_eq!(at(0.0, 200.0), (false, false), "below the board {layout}");
        }
    }

    #[test]
    fn cat3d_silhouette_lets_corners_click_through() {
        for layout in LAYOUTS {
            assert_eq!(is_over_cat3d_silhouette(0.02, 0.02, layout), (false, false), "{layout}");
            assert_eq!(is_over_cat3d_silhouette(0.98, 0.30, layout), (false, false), "{layout}");
        }
    }
}

#[cfg(test)]
mod wake_tests {
    use super::*;

    #[test]
    fn a_wake_ends_the_wait_and_is_taken_once() {
        wake_hit_test();
        let t = Instant::now();
        assert!(take_hit_test_wake(Duration::from_secs(5)));
        assert!(t.elapsed() < Duration::from_secs(1));
        assert!(!take_hit_test_wake(Duration::from_millis(20)), "taken");
        let waker = std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(30));
            wake_hit_test();
        });
        assert!(take_hit_test_wake(Duration::from_secs(5)), "a wake from another thread");
        waker.join().unwrap();
    }

    #[test]
    fn the_loop_polls_when_the_hook_sends_no_moves() {
        // An idle wait ran out but the pointer moved: no moves from the hook.
        assert!(!hook_moves_arrive(true, false, true, true));
        // It ran out with the pointer still, or the loop was polling anyway: no news.
        assert!(hook_moves_arrive(true, false, true, false));
        assert!(hook_moves_arrive(true, false, false, true));
        assert!(!hook_moves_arrive(false, false, false, true));
        // Any wake: the moves arrive again.
        assert!(hook_moves_arrive(false, true, false, true));
    }
}

#[cfg(test)]
mod reminder_rect_tests {
    use super::{from_monitor_middle, rect_contains, usable_rect};

    #[test]
    fn from_monitor_middle_covers_the_monitor_and_stops_at_its_edges() {
        let left_of_primary = (-1920, 0, 1920, 1080);
        assert_eq!(from_monitor_middle(-960, 540, left_of_primary), (0.0, 0.0));
        assert_eq!(from_monitor_middle(-1920, 1080, left_of_primary), (-1.0, 1.0));
        assert_eq!(from_monitor_middle(800, -50, left_of_primary), (1.0, -1.0));
    }

    #[test]
    fn rect_contains_inside_edges_and_outside() {
        let r = Some([10.0, 20.0, 100.0, 40.0]);
        assert!(rect_contains(r, 50.0, 30.0), "inside");
        assert!(rect_contains(r, 10.0, 20.0), "top-left edge");
        assert!(rect_contains(r, 110.0, 60.0), "bottom-right edge");
        assert!(!rect_contains(r, 9.9, 30.0), "left");
        assert!(!rect_contains(r, 50.0, 60.1), "below");
        assert!(!rect_contains(None, 50.0, 30.0), "no bubble");
    }

    // set_reminder_rect stores usable_rect(rect); tested here because its wake would race the wake tests.
    #[test]
    fn set_reminder_rect_keeps_only_finite_non_empty_rects() {
        assert_eq!(usable_rect(Some([1.0, 2.0, 3.0, 4.0])), Some([1.0, 2.0, 3.0, 4.0]));
        assert_eq!(usable_rect(Some([f64::NAN, 2.0, 3.0, 4.0])), None);
        assert_eq!(usable_rect(Some([1.0, 2.0, f64::INFINITY, 4.0])), None);
        assert_eq!(usable_rect(Some([1.0, 2.0, 0.0, 4.0])), None);
        assert_eq!(usable_rect(Some([1.0, 2.0, 3.0, -1.0])), None);
        assert_eq!(usable_rect(None), None);
    }
}
