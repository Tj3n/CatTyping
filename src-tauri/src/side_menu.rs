use super::*;

/// Shared Chromium / WebView2 lean runtime flags.
/// Includes anti-occlusion & anti-background-throttling switches so the unfocused (`focus: false`),
/// transparent click-through overlay window does not collapse to 1-7 FPS when maximized DirectX /
/// CAD windows (e.g. AutoCAD 2020) are in the foreground on Windows 10/11 (#185), alongside
/// lean single-raster-thread, 1 MB disk-cache cap, spare-renderer/spellcheck/autofill suppression,
/// and V8 size-optimized heap switches (`--js-flags="--max-old-space-size=40 --optimize-for-size"`).
/// IMPORTANT: Must match `src-tauri/tauri.conf.json`'s `additionalBrowserArgs` byte-for-byte;
/// otherwise Windows WebView2 rejects creating the 2nd ("menu") window with HRESULT 0x8007139F.
pub(crate) const WEBVIEW_BROWSER_ARGS: &str = "--autoplay-policy=no-user-gesture-required --disable-background-networking --disable-sync --disable-extensions --disable-gpu-shader-disk-cache --disable-component-update --disable-default-apps --disable-domain-reliability --disable-speech-api --disable-print-preview --no-pings --renderer-process-limit=1 --num-raster-threads=1 --disk-cache-size=1048576 --disable-background-timer-throttling --disable-backgrounding-occluded-windows --disable-renderer-backgrounding --disable-features=Translate,BackForwardCache,MediaRouter,OptimizationHints,CalculateNativeWinOcclusion,SpareRendererForSitePerProcess,SpellCheck,AutofillServerCommunication,AudioServiceOutOfProcess,GlobalMediaControls,HardwareMediaKeyHandling,MediaSessionService,PictureInPicture,LiveCaption,HeavyAdIntervention,InterestFeedContentSuggestions,OptimizationTargetPrediction --js-flags=\"--max-old-space-size=40 --optimize-for-size\"";

pub(crate) const SIDE_MENU_IDLE_DESTROY_SECS: u64 = 10;

/// Opts a Windows WebView2 instance into Microsoft's official Low-Memory target level
/// (`ICoreWebView2_19::SetMemoryUsageTargetLevel(LOW)`), instructing Chromium/V8/Blink/Skia
/// to aggressively shed idle caches, and disables built-in browser accelerator keys
/// (`ICoreWebView2Settings3::SetAreBrowserAcceleratorKeysEnabled(false)` — e.g. F5/Ctrl+R/Ctrl+F/Ctrl+P/zoom)
/// while keeping standard editing shortcuts intact. Gracefully no-ops on older WebView2 runtimes.
#[cfg(windows)]
pub(crate) fn win_apply_webview_low_memory(win: &tauri::WebviewWindow) {
    let _ = win.with_webview(|wv| {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2Settings3, ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        };
        use windows_core::Interface;
        unsafe {
            if let Ok(core) = wv.controller().CoreWebView2() {
                if let Ok(wv19) = core.cast::<ICoreWebView2_19>() {
                    let _ = wv19.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW);
                }
                if let Ok(settings) = core.Settings() {
                    if let Ok(settings3) = settings.cast::<ICoreWebView2Settings3>() {
                        let _ = settings3.SetAreBrowserAcceleratorKeysEnabled(false);
                    }
                }
            }
        }
    });
}

pub(crate) fn schedule_side_menu_idle_destroy(app: AppHandle) {
    let gen = app
        .state::<AppState>()
        .menu_close_gen
        .fetch_add(1, Ordering::AcqRel)
        + 1;
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(SIDE_MENU_IDLE_DESTROY_SECS));
        let state = app.state::<AppState>();
        if state.menu_open.load(Ordering::Acquire)
            || state.menu_creating.load(Ordering::Acquire)
            || state.menu_close_gen.load(Ordering::Acquire) != gen
        {
            return;
        }
        let handle = app.clone();
        let (done_tx, done_rx) = std::sync::mpsc::sync_channel::<bool>(1);
        let queued = app.run_on_main_thread(move || {
            let state = handle.state::<AppState>();
            let should_destroy = !state.menu_open.load(Ordering::Acquire)
                && !state.menu_creating.load(Ordering::Acquire)
                && state.menu_close_gen.load(Ordering::Acquire) == gen;
            if should_destroy {
                if let Some(menu_win) = handle.get_webview_window("menu") {
                    // Fully destroy the hidden 2nd WebView2 renderer process on the main thread
                    // after atomically re-verifying it was not reopened.
                    let _ = menu_win.destroy();
                    let _ = done_tx.send(true);
                    return;
                }
            }
            let _ = done_tx.send(false);
        });
        if queued.is_ok() && done_rx.recv().unwrap_or(false) {
            std::thread::sleep(Duration::from_millis(250));
            trim_os_idle_memory(&app, true);
        }
    });
}

pub(crate) const SIDE_MENU_LOGICAL_W: f64 = 590.0;
/// Menu height until the menu page reports what its open tab needs (about the shortest tab).
const SIDE_MENU_DEFAULT_LOGICAL_H: f64 = 480.0;
const SIDE_MENU_MIN_LOGICAL_H: f64 = 240.0;
/// Height (f64 bits) the menu page last asked for; 0 until it reports.
static MENU_WANTED_H_BITS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The menu's logical height on a screen `avail_logical_h` tall: what the open tab needs, at most the screen.
pub(crate) fn menu_logical_h(avail_logical_h: f64) -> f64 {
    let wanted = f64::from_bits(MENU_WANTED_H_BITS.load(Ordering::Relaxed));
    fit_menu_logical_h(if wanted > 0.0 { wanted } else { SIDE_MENU_DEFAULT_LOGICAL_H }, avail_logical_h)
}

pub(crate) fn fit_menu_logical_h(wanted: f64, avail_logical_h: f64) -> f64 {
    wanted.min(avail_logical_h).max(SIDE_MENU_MIN_LOGICAL_H)
}

/// New top edge (physical) of an open menu whose height changes from `old_h` to `new_h`. A tray menu
/// sitting on the bottom of the work area (above a bottom taskbar) keeps its bottom edge; any other menu
/// keeps its top edge, so the tab bar stays under the pointer. Either way it stays inside the work area.
pub(crate) fn resized_menu_top(top: i32, old_h: i32, new_h: i32, tray: bool, wa_top: i32, wa_h: i32, pad: i32) -> i32 {
    let floor = wa_top + wa_h - pad;
    let y = if tray && top + old_h >= floor - 1 { top + old_h - new_h } else { top };
    y.min(floor - new_h).max(wa_top + pad)
}

/// The menu page reports the height its open tab needs; an open menu is resized at once.
/// `async` + `spawn_blocking`: resizing the menu inside its own WebView2 message callback can hang it on Windows.
#[tauri::command]
pub(crate) async fn set_context_menu_height(app: AppHandle, height: f64) {
    let _ = tauri::async_runtime::spawn_blocking(move || resize_open_menu(&app, height)).await;
}

fn resize_open_menu(app: &AppHandle, height: f64) {
    if !height.is_finite() {
        return;
    }
    let h = height.ceil().clamp(SIDE_MENU_MIN_LOGICAL_H, 4000.0);
    if MENU_WANTED_H_BITS.swap(h.to_bits(), Ordering::Relaxed) == h.to_bits() {
        return;
    }
    let Some(menu_win) = app.get_webview_window("menu") else {
        return;
    };
    if !menu_win.is_visible().unwrap_or(false) {
        return;
    }
    let (Ok(pos), Ok(size), Some(mon)) = (
        menu_win.outer_position(),
        menu_win.outer_size(),
        menu_win.current_monitor().ok().flatten(),
    ) else {
        return;
    };
    let sf = mon.scale_factor();
    let wa = mon.work_area();
    let pad = (10.0 * sf).round() as i32;
    let lh = menu_logical_h(wa.size.height as f64 / sf - 20.0);
    let tray = app.state::<AppState>().menu_anchor_tray.load(Ordering::Acquire);
    let y = resized_menu_top(
        pos.y,
        size.height as i32,
        (lh * sf).round() as i32,
        tray,
        wa.position.y,
        wa.size.height as i32,
        pad,
    );
    let _ = menu_win.set_size(Size::Logical(LogicalSize::new(SIDE_MENU_LOGICAL_W, lh)));
    let _ = menu_win.set_position(PhysicalPosition::new(pos.x, y));
}

/// Computes a non-overlapping physical position `(mx, my)` for the floating menu popover
/// beside the cat window: prefers LEFT (since the cat defaults to bottom-right), then RIGHT,
/// then ABOVE, never covering the cat when screen space allows.
pub(crate) fn compute_side_menu_pos(
    pet_rect: (i32, i32, i32, i32),
    work_area: (i32, i32, i32, i32),
    menu_size: (i32, i32),
    gap: i32,
    pad: i32,
) -> (i32, i32) {
    let (px, py, pw, ph) = pet_rect;
    let (wx, wy, ww, wh) = work_area;
    let (mw, mh) = menu_size;

    let min_x = wx + pad;
    let max_x = (wx + ww - mw - pad).max(min_x);
    let min_y = wy + pad;
    let max_y = (wy + wh - mh - pad).max(min_y);

    let space_left = (px - gap) - min_x;
    let space_right = (wx + ww - pad) - (px + pw + gap);

    if space_left >= mw {
        let mx = px - mw - gap;
        let my = (py + ph - mh).clamp(min_y, max_y);
        return (mx.clamp(min_x, max_x), my);
    }
    if space_right >= mw {
        let mx = px + pw + gap;
        let my = (py + ph - mh).clamp(min_y, max_y);
        return (mx.clamp(min_x, max_x), my);
    }

    // Tight horizontal screen fallback: try placing directly above the cat
    let space_above = (py - gap) - min_y;
    if space_above >= mh {
        let mx = (px + (pw - mw) / 2).clamp(min_x, max_x);
        let my = (py - mh - gap).clamp(min_y, max_y);
        return (mx, my);
    }

    // Last resort on very small viewports: pick side with more space, clamped on-screen
    let mx = if space_left >= space_right { min_x } else { max_x };
    let my = (py + ph - mh).clamp(min_y, max_y);
    (mx, my)
}


pub(crate) fn current_pet_rect_and_monitor(app: &AppHandle) -> Option<((i32, i32, i32, i32), (i32, i32, i32, i32), f64)> {
    let main_win = app.get_webview_window("main")?;
    let sf = main_win.scale_factor().unwrap_or(1.0);

    #[cfg(windows)]
    let pet_rect = {
        match (main_win.outer_position().ok(), main_win.outer_size().ok()) {
            (Some(p), Some(sz)) => Some((p.x, p.y, sz.width as i32, sz.height as i32)),
            _ => None,
        }
    };
    #[cfg(target_os = "macos")]
    let pet_rect = match (main_win.outer_position().ok(), main_win.outer_size().ok()) {
        (Some(p), Some(sz)) => Some((p.x, p.y, sz.width as i32, sz.height as i32)),
        _ => None,
    };

    let (px, py, pw, ph) = pet_rect?;
    let (px, py, pw, ph) = bubble_headroom::strip_headroom_rect(app, px, py, pw, ph);
    let pet_rect = (
        px,
        py,
        pw,
        ph,
    );
    let monitor = main_win
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| main_win.primary_monitor().ok().flatten());

    let work_area = if let Some(mon) = monitor {
        let mp = mon.position();
        let ms = mon.size();
        let taskbar_margin = (46.0 * sf).round() as i32;
        (mp.x, mp.y, ms.width as i32, (ms.height as i32 - taskbar_margin).max(320))
    } else {
        (0, 0, (1920.0 * sf).round() as i32, (1030.0 * sf).round() as i32)
    };

    Some((pet_rect, work_area, sf))
}

pub(crate) fn side_menu_geometry(app: &AppHandle) -> Option<(i32, i32, f64, f64, u32, u32)> {
    let (pet_rect, work_area, sf) = current_pet_rect_and_monitor(app)?;
    let mon_logical_h = work_area.3 as f64 / sf.max(0.5);
    let menu_logical_h = menu_logical_h(mon_logical_h - 24.0);
    let mw = (SIDE_MENU_LOGICAL_W * sf).round() as i32;
    let mh = (menu_logical_h * sf).round() as i32;
    let gap = (10.0 * sf).round() as i32;
    let pad = (10.0 * sf).round() as i32;
    let (mx, my) = compute_side_menu_pos(pet_rect, work_area, (mw, mh), gap, pad);
    Some((
        mx,
        my,
        SIDE_MENU_LOGICAL_W,
        menu_logical_h,
        mw.max(1) as u32,
        mh.max(1) as u32,
    ))
}

/// Computes the AppKit Y-up logical-point frame `(ox, oy, mw, mh)` for the floating menu
/// popover anchored under a macOS menu bar status item click `(ax, ay)`.
/// Handles notched MacBook menu bars (~37pt), fullscreen auto-hiding menu bars where
/// `visibleFrame == screen_frame`, multi-monitor negative-X screens, and bottom/left/right Docks.
#[cfg(any(target_os = "macos", test))]
#[allow(clippy::too_many_arguments)]
pub(crate) fn compute_macos_tray_menu_frame_appkit(
    anchor_pt: (f64, f64),
    screen_frame: (f64, f64, f64, f64),
    visible_frame: (f64, f64, f64, f64),
    logical_w: f64,
    max_logical_h: f64,
    pad: f64,
) -> (f64, f64, f64, f64) {
    let (_fx, fy, _fw, fh) = screen_frame;
    let (vx, vy, vw, vh) = visible_frame;

    let menu_bar_floor = (vy + vh).min(fy + fh - 28.0).min(anchor_pt.1);
    let avail_h = (menu_bar_floor - 6.0 - (vy + pad)).max(320.0);
    let mh = avail_h
        .clamp(360.0, max_logical_h)
        .min((menu_bar_floor - vy - pad).max(240.0));
    let mw = logical_w;
    let min_x = vx + pad;
    let max_x = (vx + vw - mw - pad).max(min_x);
    let ox = (anchor_pt.0 - mw * 0.5).clamp(min_x, max_x);
    let oy = (menu_bar_floor - 6.0 - mh).clamp(vy + pad, (menu_bar_floor - mh).max(vy + pad));
    (ox, oy, mw, mh)
}

/// Computes a physical `(mx, my)` position for the floating menu popover anchored directly
/// to a system tray icon click `(ax, ay)` on any taskbar edge (bottom, top, left, right)
/// as well as the Windows 11 hidden-icons overflow drawer, always clamped inside `work_area`.
#[cfg(any(not(target_os = "macos"), test))]
pub(crate) fn compute_tray_menu_pos(
    anchor: (i32, i32),
    full_mon: (i32, i32, i32, i32),
    work_area: (i32, i32, i32, i32),
    menu_size: (i32, i32),
    pad: i32,
) -> (i32, i32) {
    let (ax, ay) = anchor;
    let (mx0, my0, mw0, _mh0) = full_mon;
    let (wx, wy, ww, wh) = work_area;
    let (mw, mh) = menu_size;

    let min_x = wx + pad;
    let max_x = (wx + ww - mw - pad).max(min_x);
    let min_y = wy + pad;
    let max_y = (wy + wh - mh - pad).max(min_y);

    // Left vertical taskbar
    if wx > mx0 && ax < wx {
        let my = (ay - mh / 2).clamp(min_y, max_y);
        return (min_x, my);
    }
    // Right vertical taskbar
    if wx + ww < mx0 + mw0 && ax >= wx + ww {
        let my = (ay - mh / 2).clamp(min_y, max_y);
        return (max_x, my);
    }
    // Top taskbar / macOS menu bar
    if (wy > my0 && ay < wy) || ay < wy + wh / 3 {
        let mx = (ax - mw / 2).clamp(min_x, max_x);
        return (mx, min_y);
    }
    // Bottom taskbar (default on Windows, including Win11 overflow flyout in bottom half)
    let mx = (ax - mw / 2).clamp(min_x, max_x);
    (mx, max_y)
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn tray_menu_geometry(
    app: &AppHandle,
    anchor: (i32, i32),
) -> Option<(i32, i32, f64, f64, u32, u32)> {
    let main_win = app.get_webview_window("main")?;
    let monitors = main_win.available_monitors().unwrap_or_default();
    let (ax, ay) = anchor;

    let matched = monitors
        .iter()
        .find(|m| {
            let p = m.position();
            let s = m.size();
            ax >= p.x
                && ax < p.x + s.width as i32
                && ay >= p.y
                && ay < p.y + s.height as i32
        })
        .cloned()
        .or_else(|| {
            monitors
                .into_iter()
                .min_by_key(|m| {
                    let p = m.position();
                    let s = m.size();
                    let cx = p.x + (s.width as i32) / 2;
                    let cy = p.y + (s.height as i32) / 2;
                    let dx = i64::from(ax - cx);
                    let dy = i64::from(ay - cy);
                    dx * dx + dy * dy
                })
        })
        .or_else(|| main_win.primary_monitor().ok().flatten());

    let (sf, full_mon, work_area) = if let Some(mon) = matched {
        let sf = mon.scale_factor().max(0.5);
        let mp = mon.position();
        let ms = mon.size();
        let full = (mp.x, mp.y, ms.width as i32, ms.height as i32);
        let wa = mon.work_area();
        let work = if wa.size.width > 0 && wa.size.height > 0 {
            (
                wa.position.x,
                wa.position.y,
                wa.size.width as i32,
                wa.size.height as i32,
            )
        } else {
            let taskbar_margin = (48.0 * sf).round() as i32;
            (
                mp.x,
                mp.y,
                ms.width as i32,
                (ms.height as i32 - taskbar_margin).max(320),
            )
        };
        (sf, full, work)
    } else {
        let sf = main_win.scale_factor().unwrap_or(1.0).max(0.5);
        let full = (0, 0, (1920.0 * sf).round() as i32, (1080.0 * sf).round() as i32);
        let work = (0, 0, (1920.0 * sf).round() as i32, (1032.0 * sf).round() as i32);
        (sf, full, work)
    };

    let mon_logical_h = work_area.3 as f64 / sf;
    let menu_logical_h = menu_logical_h(mon_logical_h - 24.0);
    let mw = (SIDE_MENU_LOGICAL_W * sf).round() as i32;
    let mh = (menu_logical_h * sf).round() as i32;
    let pad = (10.0 * sf).round() as i32;
    let (mx, my) = compute_tray_menu_pos(anchor, full_mon, work_area, (mw, mh), pad);
    Some((
        mx,
        my,
        SIDE_MENU_LOGICAL_W,
        menu_logical_h,
        mw.max(1) as u32,
        mh.max(1) as u32,
    ))
}

pub(crate) fn reposition_context_menu_if_open(app: &AppHandle) {
    if app.state::<AppState>().menu_anchor_tray.load(Ordering::Acquire) {
        return;
    }
    let Some(menu_win) = app.get_webview_window("menu") else {
        return;
    };
    if !menu_win.is_visible().unwrap_or(false) {
        return;
    }
    if let Some((mx, my, lw, lh, _pw, _ph)) = side_menu_geometry(app) {
        let _ = menu_win.set_size(Size::Logical(LogicalSize::new(lw, lh)));
        let _ = menu_win.set_position(PhysicalPosition::new(mx, my));
    }
}

#[cfg(windows)]
pub(crate) fn win_is_menu_still_focused(menu_win: &tauri::WebviewWindow) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, IsChild};
    let Ok(raw_hwnd) = menu_win.hwnd() else {
        return false;
    };
    let menu_hwnd = raw_hwnd.0 as windows_sys::Win32::Foundation::HWND;
    if menu_hwnd.is_null() {
        return false;
    }
    let fg = unsafe { GetForegroundWindow() };
    if fg.is_null() {
        return false;
    }
    fg == menu_hwnd
        || unsafe { IsChild(menu_hwnd, fg) != 0 }
        || is_ime_overlay_class(&win_window_class_name(fg))
}

#[cfg(windows)]
pub(crate) fn win_activate_menu_window(menu_win: &tauri::WebviewWindow) {
    use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId, SetForegroundWindow,
        SetWindowPos, HWND_TOPMOST, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
    };
    let Ok(raw_hwnd) = menu_win.hwnd() else {
        return;
    };
    let hwnd = raw_hwnd.0 as windows_sys::Win32::Foundation::HWND;
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
        );
        let _ = BringWindowToTop(hwnd);
        if SetForegroundWindow(hwnd) == 0 {
            let fg = GetForegroundWindow();
            if !fg.is_null() && fg != hwnd {
                let cur_tid = GetCurrentThreadId();
                let fg_tid = GetWindowThreadProcessId(fg, std::ptr::null_mut());
                if fg_tid != 0 && fg_tid != cur_tid {
                    let attached = AttachThreadInput(cur_tid, fg_tid, 1) != 0;
                    let _ = BringWindowToTop(hwnd);
                    let _ = SetForegroundWindow(hwnd);
                    if attached {
                        let _ = AttachThreadInput(cur_tid, fg_tid, 0);
                    }
                }
            }
        }
    }
}

/// Toggles the floating `menu.html` panel anchored directly at the taskbar/tray icon click
/// coordinates `(ax, ay)`. Includes an anti-flicker guard so right-clicking the tray icon while
/// the tray-anchored menu is open cleanly closes it instead of blur-closing on MouseDown and
/// immediately reopening on MouseUp.
pub(crate) async fn toggle_context_menu_from_tray(
    app: AppHandle,
    anchor: Option<(i32, i32)>,
) -> Result<(), String> {
    {
        let state = app.state::<AppState>();
        if state.menu_open.load(Ordering::Acquire) {
            close_context_menu_inner(&app);
            return Ok(());
        }
        if state.menu_anchor_tray.load(Ordering::Acquire)
            && state.menu_last_hidden_at.lock().unwrap().elapsed() < Duration::from_millis(320)
        {
            return Ok(());
        }
    }
    open_context_menu_with_anchor(app, anchor).await
}

#[tauri::command]
pub async fn open_context_menu(app: AppHandle) -> Result<(), String> {
    open_context_menu_with_anchor(app, None).await
}

pub(crate) async fn open_context_menu_with_anchor(
    app: AppHandle,
    tray_anchor: Option<(i32, i32)>,
) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let geom = match tray_anchor {
        Some(_) => Some((0, 0, SIDE_MENU_LOGICAL_W, menu_logical_h(f64::INFINITY), 0u32, 0u32)),
        None => side_menu_geometry(&app),
    };
    #[cfg(not(target_os = "macos"))]
    let geom = match tray_anchor {
        Some(anchor) => tray_menu_geometry(&app, anchor).or_else(|| side_menu_geometry(&app)),
        None => side_menu_geometry(&app),
    };
    #[cfg_attr(target_os = "macos", allow(unused_variables))]
    let Some((mx, my, lw, lh, phys_w, phys_h)) = geom else {
        return Err("menu_geometry returned None".into());
    };

    struct ResetFlag(Arc<AtomicBool>);
    impl Drop for ResetFlag {
        fn drop(&mut self) {
            self.0.store(false, Ordering::Release);
        }
    }

    // Cancel any pending idle destroy before reusing or building the side menu.
    app.state::<AppState>()
        .menu_close_gen
        .fetch_add(1, Ordering::AcqRel);

    let menu_win = if let Some(existing) = app.get_webview_window("menu") {
        existing
    } else {
        let creating_flag = app.state::<AppState>().menu_creating.clone();
        if creating_flag
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return Ok(());
        }
        let _reset_guard = ResetFlag(creating_flag);

        // Re-check after acquiring creation guard in case a concurrent call just finished.
        if let Some(existing) = app.get_webview_window("menu") {
            existing
        } else {
            let created = match tauri::WebviewWindowBuilder::new(
                &app,
                "menu",
                tauri::WebviewUrl::App("menu.html".into()),
            )
            .title("CatTyping Menu")
            .inner_size(lw, lh)
            .decorations(false)
            .resizable(false)
            .transparent(true)
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .visible(false)
            // MUST match `tauri.conf.json` main window's `additionalBrowserArgs` identically;
            // otherwise Windows WebView2 rejects creating a 2nd window in the same userDataFolder
            // with HRESULT 0x8007139F (ERROR_INVALID_STATE)!
            .additional_browser_args(WEBVIEW_BROWSER_ARGS)
            .build()
            {
                Ok(w) => {
                    #[cfg(windows)]
                    win_apply_webview_low_memory(&w);
                    w
                }
                Err(err) => {
                    eprintln!("[kurocat] open_context_menu: failed to build menu window: {err}");
                    return Err(err.to_string());
                }
            };

            let app_ev = app.clone();
            created.on_window_event(move |event| match event {
                tauri::WindowEvent::Focused(false) => {
                    let state = app_ev.state::<AppState>();
                    let elapsed = state.menu_opened_at.lock().unwrap().elapsed();
                    if elapsed >= Duration::from_millis(360) {
                        // Defer hiding to the next message-loop turn so we never call `w.hide()`
                        // re-entrantly inside Win32 `WM_KILLFOCUS` / `WM_ACTIVATE` / IME transitions.
                        let handle = app_ev.clone();
                        let _ = app_ev.run_on_main_thread(move || {
                            let state = handle.state::<AppState>();
                            if !state.menu_open.load(Ordering::Acquire) {
                                return;
                            }
                            if state.menu_opened_at.lock().unwrap().elapsed()
                                < Duration::from_millis(360)
                            {
                                return;
                            }
                            if let Some(w) = handle.get_webview_window("menu") {
                                #[cfg(windows)]
                                if win_is_menu_still_focused(&w) {
                                    return;
                                }
                                #[cfg(target_os = "macos")]
                                if macos_window::is_menu_still_focused(&w) {
                                    return;
                                }
                                let _ = w.hide();
                            }
                            *state.menu_last_hidden_at.lock().unwrap() = Instant::now();
                            state.menu_open.store(false, Ordering::Relaxed);
                            #[cfg(target_os = "macos")]
                            macos_window::on_menu_closed(&handle);
                            schedule_side_menu_idle_destroy(handle.clone());
                        });
                    }
                }
                tauri::WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    let handle = app_ev.clone();
                    let _ = app_ev.run_on_main_thread(move || {
                        if let Some(w) = handle.get_webview_window("menu") {
                            let _ = w.hide();
                        }
                        let state = handle.state::<AppState>();
                        *state.menu_last_hidden_at.lock().unwrap() = Instant::now();
                        state.menu_open.store(false, Ordering::Relaxed);
                        #[cfg(target_os = "macos")]
                        macos_window::on_menu_closed(&handle);
                        schedule_side_menu_idle_destroy(handle.clone());
                    });
                }
                _ => {}
            });
            created
        }
    };

    let state = app.state::<AppState>();
    *state.menu_opened_at.lock().unwrap() = Instant::now();
    state
        .menu_anchor_tray
        .store(tray_anchor.is_some(), Ordering::Release);
    state.menu_open.store(true, Ordering::Release);

    #[cfg(target_os = "macos")]
    {
        if tray_anchor.is_none() {
            let _ = menu_win.set_size(Size::Logical(LogicalSize::new(lw, lh)));
            let _ = menu_win.set_position(PhysicalPosition::new(mx, my));
        }
        macos_window::present_menu_window(&app, &menu_win, tray_anchor);
    }
    #[cfg(not(target_os = "macos"))]
    {
        if tray_anchor.is_some() {
            // Move to target monitor first so mixed-DPI monitors apply the right scale factor,
            // then apply exact physical size and re-pin position cleanly above the taskbar.
            let _ = menu_win.set_position(PhysicalPosition::new(mx, my));
            let _ = menu_win.set_size(Size::Physical(tauri::PhysicalSize::new(phys_w, phys_h)));
            let _ = menu_win.set_position(PhysicalPosition::new(mx, my));
        } else {
            let _ = menu_win.set_size(Size::Logical(LogicalSize::new(lw, lh)));
            let _ = menu_win.set_position(PhysicalPosition::new(mx, my));
        }
        let _ = menu_win.set_always_on_top(true);
        let _ = menu_win.show();
        let _ = menu_win.set_focus();
        #[cfg(windows)]
        if tray_anchor.is_some() {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                if let Some(w) = handle.get_webview_window("menu") {
                    win_activate_menu_window(&w);
                }
            });
        }
    }
    let _ = app.emit("kuro-menu-opened", ());
    Ok(())
}

pub(crate) fn close_context_menu_inner(app: &AppHandle) {
    if let Some(menu_win) = app.get_webview_window("menu") {
        let _ = menu_win.hide();
    }
    let state = app.state::<AppState>();
    *state.menu_last_hidden_at.lock().unwrap() = Instant::now();
    state.menu_open.store(false, Ordering::Relaxed);
    #[cfg(target_os = "macos")]
    macos_window::on_menu_closed(app);
    schedule_side_menu_idle_destroy(app.clone());
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PetRuntimeStatus {
    pub(crate) visible: bool,
    pub(crate) paused_guard: bool,
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayOption {
    pub id: String,
    pub name: String,
    pub index: usize,
    pub primary: bool,
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplaySelectorState {
    pub supported: bool,
    pub selected_id: Option<String>,
    pub displays: Vec<DisplayOption>,
}

pub(crate) fn current_pet_runtime_status(app: &AppHandle) -> PetRuntimeStatus {
    PetRuntimeStatus {
        visible: is_pet_visible(app),
        paused_guard: app.state::<AppState>().paused_guard.load(Ordering::SeqCst),
    }
}

#[tauri::command]
pub fn get_pet_runtime_status(app: AppHandle) -> PetRuntimeStatus {
    current_pet_runtime_status(&app)
}

#[tauri::command]
pub fn set_pet_visible_from_menu(app: AppHandle, visible: bool) -> PetRuntimeStatus {
    let state = app.state::<AppState>();
    if visible {
        if state.paused_guard.load(Ordering::SeqCst) {
            tray::set_pause_guard(&app, false);
        }
        set_pet_visible(&app, true);
    } else {
        set_pet_visible(&app, false);
    }
    current_pet_runtime_status(&app)
}

#[tauri::command]
pub fn toggle_pause_guard_from_menu(app: AppHandle) -> PetRuntimeStatus {
    let _ = tray::toggle_pause_guard(&app);
    current_pet_runtime_status(&app)
}

#[tauri::command]
pub fn get_display_selector_state(app: AppHandle) -> DisplaySelectorState {
    #[cfg(windows)]
    {
        windows_display::selector_state(&app)
    }
    #[cfg(target_os = "macos")]
    {
        macos_window::selector_state(&app)
    }
}

#[tauri::command]
pub fn select_display_from_menu(
    app: AppHandle,
    display_id: Option<String>,
) -> DisplaySelectorState {
    let clean = display_id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    #[cfg(windows)]
    {
        windows_display::select_display(&app, clean)
    }
    #[cfg(target_os = "macos")]
    {
        macos_window::select_display(&app, clean)
    }
}

#[tauri::command]
pub async fn close_context_menu(app: AppHandle) {
    let _ = tauri::async_runtime::spawn_blocking(move || {
        close_context_menu_inner(&app);
    })
    .await;
}

#[tauri::command]
pub async fn open_tail_picker_from_menu(app: AppHandle) {
    let _ = tauri::async_runtime::spawn_blocking(move || {
        close_context_menu_inner(&app);
        set_pet_visible(&app, true);
        let _ = app.emit("kuro-open-tail-picker", ());
    })
    .await;
}

#[tauri::command]
pub async fn preview_scale(app: AppHandle, scale: f64) {
    let clamped = scale.clamp(0.20, 1.50);
    let _ = app.emit("kuro-scale-preview", clamped);
}

#[tauri::command]
pub async fn preview_opacity(app: AppHandle, opacity: f64) {
    let clamped = config::normalize_opacity(opacity);
    let _ = app.emit("kuro-opacity-preview", clamped);
}

#[tauri::command]
pub async fn preview_sound_volume(app: AppHandle, volume: f64, muted: bool) {
    let clamped = config::normalize_sound_volume(volume);
    let _ = app.emit(
        "kuro-volume-preview",
        serde_json::json!({ "volume": clamped, "muted": muted }),
    );
}

#[tauri::command]
pub async fn trigger_pet_emotion(app: AppHandle, emotion: String) {
    let clean = match emotion.trim().to_ascii_lowercase().as_str() {
        "happy" | "pet" => "happy",
        "angry" | "cross" => "angry",
        "boop" | "sneeze" => "boop",
        "chin" | "heart" | "hearts" => "chin",
        "dizzy" => "dizzy",
        "sleep" | "nap" => "sleep",
        "curious" => "curious",
        "wake" | "reset" => "wake",
        _ => return,
    };
    let payload = serde_json::json!({
        "kind": "emotion",
        "emotion": clean,
        "source": "menu",
    });
    let _ = app.emit("kuro-pet-interaction", payload);
}

#[tauri::command]
pub fn set_menu_open(state: State<'_, AppState>, open: bool) {
    state.menu_open.store(open, Ordering::Relaxed);
}

#[tauri::command]
pub fn set_tail_picker_bounds(state: State<'_, AppState>, bounds: Option<TailPickerBounds>) {
    *state.tail_picker_bounds.lock().unwrap() = bounds;
}

#[tauri::command]
pub async fn save_tail_picker_selection(
    app: AppHandle,
    key_ids: Vec<String>,
) -> Result<AppSettings, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let mut updated = {
            let settings = state.settings.lock().unwrap();
            settings.clone()
        };
        updated.tail_key_mode = "custom".to_string();
        updated.tail_key_ids = normalize_tail_key_ids(&key_ids);
        try_save_settings(&updated)
            .map_err(|error| format!("保存自定义尾巴按键失败: {error}"))?;
        {
            let mut settings = state.settings.lock().unwrap();
            settings.tail_key_mode = updated.tail_key_mode.clone();
            settings.tail_key_ids = updated.tail_key_ids.clone();
            updated = settings.clone();
        }
        let _ = app.emit("kuro-settings", updated.clone());
        Ok(updated)
    })
    .await
    .map_err(|e| e.to_string())?
}
