use crate::*;

#[cfg(windows)]
pub(crate) static WIN_NATIVE_DRAG_ACTIVE: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
pub(crate) static WIN_FALLBACK_FINALIZED: AtomicBool = AtomicBool::new(false);

#[cfg(windows)]
pub(crate) struct WinDragGuard {
    pub(crate) dragging: Arc<AtomicBool>,
    pub(crate) app: Option<AppHandle>,
}

#[cfg(windows)]
impl Drop for WinDragGuard {
    fn drop(&mut self) {
        if let Some(app) = self.app.take() {
            let _ = app.emit("kuro-native-drag", false);
        }
        self.dragging.store(false, Ordering::Release);
        WIN_NATIVE_DRAG_ACTIVE.store(false, Ordering::Release);
    }
}

/// Decides what `run_windows_native_drag` should return when neither `GetAsyncKeyState` nor
/// `WH_MOUSE_LL`/Raw Input reports the primary button held on entry:
/// - Hit-test fallback (`from_fallback = true`): returns `false` (no drag started; caller ignores).
/// - Regular mouse/touchpad (`!pen_active`): returns `true` ("handled / cleanly ended") because the
///   user already released the button during JS's 320ms hold timer / IPC transit; returning `false`
///   would invoke `tao`'s `startDragging()` (`WM_NCLBUTTONDOWN(HTCAPTION)`) with no button held,
///   which can activate the window and leave `tao`'s internal `dragging` flag stuck `true`.
/// - Live stylus/pen (`pen_active = true` on Win10/11): returns `false` so pen drivers that bypass
///   `VK_LBUTTON` / `WH_MOUSE_LL` can still fall back to Tauri's native `startDragging()`.
#[cfg(any(windows, test))]
pub(crate) fn win_native_drag_handled_when_buttons_up(
    from_fallback: bool,
    pen_active: bool,
) -> bool {
    if from_fallback {
        return false;
    }
    !pen_active
}

/// Native 120Hz unclamped pointer drag loop for Windows (#87, #26):
/// - Honors left-handed swapped mouse buttons (`SM_SWAPBUTTON`) via `win_async_primary_button_down()`
///   and falls back to `WH_MOUSE_LL` left-button state for precision touchpad tap-drag / virtual mice.
/// - If neither button source is down on entry, regular mouse/touchpad releases return `true` so
///   JS exits cleanly without invoking broken `startDragging()` on an already-released button, while
///   active stylus/pen drivers (or immediate `SetWindowPos` failure) still return `false` for fallback.
/// - Also callable directly from `start_hit_test_loop` (`initial_cursor = Some(...)`) as an
///   unfocused/swallowed-mousedown safety net identical to macOS (#59).
#[cfg(windows)]
pub(crate) fn run_windows_native_drag(app: AppHandle, initial_cursor: Option<(i32, i32)>) -> bool {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, GetSystemMetrics, SetWindowPos, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
        SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
    };

    let from_fallback = initial_cursor.is_some();
    if WIN_NATIVE_DRAG_ACTIVE
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        if !from_fallback {
            while WIN_NATIVE_DRAG_ACTIVE.load(Ordering::Acquire) {
                std::thread::sleep(Duration::from_millis(8));
            }
            return true;
        }
        return false;
    }

    WIN_FALLBACK_FINALIZED.store(false, Ordering::Release);
    let Some(win) = app.get_webview_window("main") else {
        WIN_NATIVE_DRAG_ACTIVE.store(false, Ordering::Release);
        return false;
    };
    let hwnd_raw: isize = match win.hwnd() {
        Ok(h) => h.0 as isize,
        Err(_) => {
            WIN_NATIVE_DRAG_ACTIVE.store(false, Ordering::Release);
            return false;
        }
    };
    let (start_wx, start_wy, win_w, win_h) = {
        let Ok(pos) = win.outer_position() else {
            WIN_NATIVE_DRAG_ACTIVE.store(false, Ordering::Release);
            return false;
        };
        let Ok(sz) = win.outer_size() else {
            WIN_NATIVE_DRAG_ACTIVE.store(false, Ordering::Release);
            return false;
        };
        (pos.x, pos.y, sz.width as i32, sz.height as i32)
    };

    let (start_cx, start_cy) = if let Some(pt) = initial_cursor {
        pt
    } else {
        let mut pt = POINT { x: 0, y: 0 };
        if unsafe { GetCursorPos(&mut pt) } == 0 {
            WIN_NATIVE_DRAG_ACTIVE.store(false, Ordering::Release);
            return false;
        }
        (pt.x, pt.y)
    };

    let async_initial = crate::input::hook::win_async_primary_button_down();
    let hook_initial = crate::input::hook::win_hook_left_button_down();
    if !async_initial && !hook_initial {
        WIN_NATIVE_DRAG_ACTIVE.store(false, Ordering::Release);
        return win_native_drag_handled_when_buttons_up(
            from_fallback,
            crate::input::hook::is_live_pen_active(),
        );
    }

    let ins = crate::window::bubble_headroom::insets_phys(&app);
    let pet_win_w = (win_w - ins.left - ins.right).max(1);
    let pet_win_h = (win_h - ins.top).max(1);
    let offset_x = start_cx - start_wx;
    let offset_y = start_cy - start_wy;

    let (dragging_flag, paused_guard, peek_edge_state, peek_preview_state) = {
        let state = app.state::<AppState>();
        (
            state.dragging.clone(),
            state.paused_guard.clone(),
            state.peek_edge.clone(),
            state.peek_preview_edge.clone(),
        )
    };
    dragging_flag.store(true, Ordering::Release);
    let mut guard = WinDragGuard {
        dragging: dragging_flag,
        app: None,
    };

    if from_fallback {
        guard.app = Some(app.clone());
        let _ = app.emit("kuro-native-drag", true);
    }

    let pulled_from_edge: &'static str = peek_edge_state
        .lock()
        .map(|mut g| {
            let prev = match g.as_str() {
                "left" => "left",
                "right" => "right",
                _ => "none",
            };
            *g = "none".to_string();
            prev
        })
        .unwrap_or("none");
    if pulled_from_edge != "none" {
        let _ = app.emit("kuro-peek-edge", "none");
    }
    if let Ok(mut g) = peek_preview_state.lock() {
        *g = "none".to_string();
    }

    let monitor_areas: Vec<((i32, i32, i32, i32), (i32, i32, i32, i32))> = win
        .available_monitors()
        .unwrap_or_default()
        .into_iter()
        .map(|m| {
            let mp = m.position();
            let ms = m.size();
            let w = m.work_area();
            (
                (mp.x, mp.y, ms.width as i32, ms.height as i32),
                (
                    w.position.x,
                    w.position.y,
                    w.size.width as i32,
                    w.size.height as i32,
                ),
            )
        })
        .collect();

    let mut last_x = start_wx;
    let mut last_y = start_wy;
    let mut moved_any = false;
    let mut set_pos_failed_immediately = false;
    let mut use_async_only = async_initial;
    let mut candidate_edge: &'static str = "none";
    let mut candidate_since = Instant::now();
    let mut emitted_preview: &'static str = "none";
    let mut suppress_edge: &'static str = pulled_from_edge;
    let hwnd = hwnd_raw as windows_sys::Win32::Foundation::HWND;

    loop {
        if paused_guard.load(Ordering::Relaxed) {
            break;
        }
        let async_down = crate::input::hook::win_async_primary_button_down();
        if async_down {
            use_async_only = true;
        }
        let btn_down = if use_async_only {
            async_down
        } else {
            async_down || crate::input::hook::win_hook_left_button_down()
        };
        if !btn_down {
            break;
        }

        let mut pt = POINT { x: 0, y: 0 };
        if unsafe { GetCursorPos(&mut pt) } != 0 {
            let (v_left, v_top, v_w, v_h) = unsafe {
                (
                    GetSystemMetrics(SM_XVIRTUALSCREEN),
                    GetSystemMetrics(SM_YVIRTUALSCREEN),
                    GetSystemMetrics(SM_CXVIRTUALSCREEN),
                    GetSystemMetrics(SM_CYVIRTUALSCREEN),
                )
            };
            let (nx_pet, ny_pet) = clamp_pet_drag_position(
                pt.x - offset_x + ins.left,
                pt.y - offset_y + ins.top,
                pet_win_w,
                pet_win_h,
                v_left,
                v_top,
                v_w,
                v_h,
            );
            let nx = nx_pet - ins.left;
            let ny = ny_pet - ins.top;
            if nx != last_x || ny != last_y {
                let mut ok = true;
                let res = unsafe {
                    SetWindowPos(
                        hwnd,
                        std::ptr::null_mut(),
                        nx,
                        ny,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                    )
                };
                if res == 0 {
                    ok = false;
                }
                if !ok && !moved_any && !from_fallback {
                    set_pos_failed_immediately = true;
                    break;
                }
                last_x = nx;
                last_y = ny;
                moved_any = true;
            }

            let active_mon = monitor_areas
                .iter()
                .copied()
                .find(|&((mx, my, mw, mh), _)| {
                    pt.x >= mx && pt.x < mx + mw && pt.y >= my && pt.y < my + mh
                })
                .map(|(_, work)| work)
                .or_else(|| monitor_areas.first().map(|(_, work)| *work))
                .unwrap_or((v_left, v_top, v_w, v_h));
            let detected_edge = detect_corner_safe_peek_edge(
                pt.x,
                pt.y,
                last_x + ins.left,
                last_y + ins.top,
                pet_win_w,
                pet_win_h,
                active_mon.0,
                active_mon.1,
                active_mon.2,
                active_mon.3,
            );
            if suppress_edge != "none" && detected_edge == "none" {
                suppress_edge = "none";
            }
            let raw_edge = if suppress_edge != "none" && detected_edge == suppress_edge {
                "none"
            } else {
                detected_edge
            };

            if raw_edge == "none" {
                candidate_edge = "none";
                if emitted_preview != "none" {
                    emitted_preview = "none";
                    if let Ok(mut g) = peek_preview_state.lock() {
                        *g = "none".to_string();
                    }
                    let _ = app.emit("kuro-peek-preview", "none");
                }
            } else {
                if raw_edge != candidate_edge {
                    candidate_edge = raw_edge;
                    candidate_since = Instant::now();
                }
                if emitted_preview != raw_edge
                    && candidate_since.elapsed() >= Duration::from_millis(200)
                {
                    emitted_preview = raw_edge;
                    if let Ok(mut g) = peek_preview_state.lock() {
                        *g = raw_edge.to_string();
                    }
                    let _ = app.emit("kuro-peek-preview", raw_edge);
                }
            }
        }
        std::thread::sleep(Duration::from_millis(8));
    }

    if set_pos_failed_immediately {
        drop(guard);
        return false;
    }

    if from_fallback {
        let _ = finalize_peek_edge_for_app(&app);
        WIN_FALLBACK_FINALIZED.store(true, Ordering::Release);
    }
    drop(guard);
    save_window_pos_inner(app.clone());
    if ins.is_active() {
        // Re-clamp top/left/right bubble aprons to the new monitor & screen edges.
        crate::window::bubble_headroom::collapse(&app);
    }
    true
}

#[cfg(target_os = "macos")]
pub(crate) static MACOS_NATIVE_DRAG_ACTIVE: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "macos")]
pub(crate) struct MacosDragGuard {
    pub(crate) dragging: Arc<AtomicBool>,
}

#[cfg(target_os = "macos")]
impl Drop for MacosDragGuard {
    fn drop(&mut self) {
        self.dragging.store(false, Ordering::Release);
        MACOS_NATIVE_DRAG_ACTIVE.store(false, Ordering::Release);
    }
}

/// Native 120Hz AppKit drag loop for macOS (#59):
/// Drives `NSWindow::setFrameOrigin:` directly from CoreGraphics cursor & left-button state
/// (`CGEventCreate`/`CGEventGetLocation` + `CGEventSourceButtonState`, requiring zero
/// Accessibility/Input Monitoring permissions). `performWindowDragWithEvent:` can't be used: JS
/// only starts the drag after its tap-vs-drag wait (6 px or 320 ms), when the mouse-down event is
/// long gone. The loop also drives the live edge-peek preview.
/// `anchor`: the mouse-down point in global top-left points (the page's `screenX`/`screenY`), used as
/// the drag's start so the cat stays under the pointer (K16); ignored when it is far from the cursor.
#[cfg(target_os = "macos")]
pub(crate) fn run_macos_native_drag(app: AppHandle, anchor: Option<(f64, f64)>) -> bool {
    if !crate::input::hook::macos_hook::is_left_mouse_down() {
        // Short click already released before JS `start_pet_drag` reached Rust: do not tear down
        // bubble headroom or clear Edge-Peek (matching Windows parity).
        return true;
    }
    if MACOS_NATIVE_DRAG_ACTIVE
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        // A drag is already running: wait for it and return `true` so JS never falls back to
        // `getCurrentWindow().startDragging()`.
        while MACOS_NATIVE_DRAG_ACTIVE.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(8));
        }
        return true;
    }

    if !crate::input::hook::macos_hook::is_left_mouse_down() {
        MACOS_NATIVE_DRAG_ACTIVE.store(false, Ordering::Release);
        return true;
    }
    crate::window::bubble_headroom::collapse(&app);
    let (dragging_flag, paused_guard, peek_edge_state, peek_preview_state) = {
        let state = app.state::<AppState>();
        (
            state.dragging.clone(),
            state.paused_guard.clone(),
            state.peek_edge.clone(),
            state.peek_preview_edge.clone(),
        )
    };
    dragging_flag.store(true, Ordering::Release);
    let guard = MacosDragGuard {
        dragging: dragging_flag,
    };

    let Some(cursor) = crate::input::hook::macos_hook::cursor_pos_points() else {
        return false;
    };
    // The JS wait is 6 px or 320 ms, so a real anchor is a few points away; anything far off
    // means the page reported screen coordinates in another space.
    let (start_cx, start_cy) = anchor
        .filter(|&(ax, ay)| (ax - cursor.0).hypot(ay - cursor.1) <= 64.0)
        .unwrap_or(cursor);
    let Some(snap) = crate::window::macos::drag_snapshot(&app) else {
        return false;
    };
    if snap.width <= 0.0 || snap.height <= 0.0 {
        return false;
    }

    // Record whether this drag is pulling the pet OUT of an existing left/right peek edge,
    // and immediately clear `peek_edge` so we never immediately re-snap back onto that same edge.
    let pulled_from_edge: &'static str = peek_edge_state
        .lock()
        .map(|mut g| {
            let prev = match g.as_str() {
                "left" => "left",
                "right" => "right",
                _ => "none",
            };
            *g = "none".to_string();
            prev
        })
        .unwrap_or("none");
    if pulled_from_edge != "none" {
        let _ = app.emit("kuro-peek-edge", "none");
    }
    if let Ok(mut g) = peek_preview_state.lock() {
        *g = "none".to_string();
    }

    let screen_pairs: Vec<((f64, f64, f64, f64), (f64, f64, f64, f64))> = snap
        .screens
        .iter()
        .map(|s| (s.frame, s.visible_frame))
        .collect();
    let fallback_vis = (
        snap.min_x,
        snap.min_y,
        (snap.max_x - snap.min_x + snap.width).max(320.0),
        (snap.max_y - snap.min_y + snap.height).max(240.0),
    );

    let bounds = (snap.min_x, snap.max_x, snap.min_y, snap.max_y);
    let mut last_x = snap.origin_x;
    let mut last_y = snap.origin_y;
    let mut none_streak: u8 = 0;
    let mut candidate_edge: &'static str = "none";
    let mut candidate_since = Instant::now();
    let mut emitted_preview: &'static str = "none";
    let mut suppress_edge: &'static str = pulled_from_edge;

    while crate::input::hook::macos_hook::is_left_mouse_down() {
        if paused_guard.load(Ordering::Relaxed) {
            break;
        }
        if let Some((cur_x, cur_y)) = crate::input::hook::macos_hook::cursor_pos_points() {
            none_streak = 0;
            let (nx, ny) = macos_drag_target_origin(
                (snap.origin_x, snap.origin_y),
                (start_cx, start_cy),
                (cur_x, cur_y),
                bounds,
            );
            if (nx - last_x).abs() >= 0.5 || (ny - last_y).abs() >= 0.5 {
                last_x = nx;
                last_y = ny;
                crate::window::macos::set_window_origin(&app, nx, ny);
            }

            // Live corner-safe edge peek preview in AppKit logical points with 200ms dwell!
            let (ak_cx, ak_cy) = macos_quartz_to_appkit_point(cur_x, cur_y, snap.primary_height);
            let active_vis =
                macos_active_visible_frame(&screen_pairs, ak_cx, ak_cy).unwrap_or(fallback_vis);
            let detected_edge = detect_corner_safe_peek_edge(
                ak_cx.round() as i32,
                ak_cy.round() as i32,
                last_x.round() as i32,
                last_y.round() as i32,
                snap.width.round() as i32,
                snap.height.round() as i32,
                active_vis.0.round() as i32,
                active_vis.1.round() as i32,
                active_vis.2.round() as i32,
                active_vis.3.round() as i32,
            );
            if suppress_edge != "none" && detected_edge == "none" {
                suppress_edge = "none";
            }
            let raw_edge = if suppress_edge != "none" && detected_edge == suppress_edge {
                "none"
            } else {
                detected_edge
            };

            if raw_edge == "none" {
                candidate_edge = "none";
                if emitted_preview != "none" {
                    emitted_preview = "none";
                    if let Ok(mut g) = peek_preview_state.lock() {
                        *g = "none".to_string();
                    }
                    let _ = app.emit("kuro-peek-preview", "none");
                }
            } else {
                if raw_edge != candidate_edge {
                    candidate_edge = raw_edge;
                    candidate_since = Instant::now();
                }
                if emitted_preview != raw_edge
                    && candidate_since.elapsed() >= Duration::from_millis(200)
                {
                    emitted_preview = raw_edge;
                    if let Ok(mut g) = peek_preview_state.lock() {
                        *g = raw_edge.to_string();
                    }
                    let _ = app.emit("kuro-peek-preview", raw_edge);
                }
            }
        } else {
            none_streak = none_streak.saturating_add(1);
            if none_streak >= 10 {
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(8));
    }

    drop(guard);
    save_window_pos_inner(app);
    true
}

#[tauri::command]
pub async fn set_dragging(app: AppHandle, dragging: bool) {
    let _ = tauri::async_runtime::spawn_blocking(move || {
        #[cfg(windows)]
        if !dragging && WIN_NATIVE_DRAG_ACTIVE.load(Ordering::Acquire) {
            return;
        }
        #[cfg(target_os = "macos")]
        if !dragging && MACOS_NATIVE_DRAG_ACTIVE.load(Ordering::Acquire) {
            return;
        }
        app.state::<AppState>()
            .dragging
            .store(dragging, Ordering::Release);
    })
    .await;
}

pub(crate) fn clear_peek_state(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Ok(mut guard) = state.peek_preview_edge.lock() {
        *guard = "none".to_string();
    }
    if let Ok(mut guard) = state.peek_edge.lock() {
        *guard = "none".to_string();
    }
    let _ = app.emit("kuro-peek-preview", "none");
    let _ = app.emit("kuro-peek-edge", "none");
}

#[tauri::command]
pub async fn set_peek_edge(app: AppHandle, edge: String) {
    let _ = tauri::async_runtime::spawn_blocking(move || {
        let clean = match edge.as_str() {
            "left" | "right" => edge,
            _ => "none".to_string(),
        };
        let state = app.state::<AppState>();
        if let Ok(mut guard) = state.peek_preview_edge.lock() {
            *guard = "none".to_string();
        }
        if let Ok(mut guard) = state.peek_edge.lock() {
            *guard = clean.clone();
        }
        let _ = app.emit("kuro-peek-preview", "none");
        let _ = app.emit("kuro-peek-edge", clean);
    })
    .await;
}

/// Corner-safe screen-edge peek intent detector (left/right vertical edges only):
/// - Parking the cat neatly in any of the 4 monitor corners (120px/pt corner safe zone) or along
///   the top/bottom edges NEVER triggers peek.
/// - Entering peek along the middle vertical band requires deliberately pushing the cat deep past
///   the LEFT or RIGHT edge (>=24%) OR pinning the cursor itself flush against that outer side edge
///   (<=8px/pt) with a mild push (>=8%).
/// - Axis-symmetric in Y, so it works identically in Windows Y-down physical pixels and
///   macOS AppKit Y-up logical points when all arguments share the same coordinate space.
#[allow(clippy::too_many_arguments)]
pub(crate) fn detect_corner_safe_peek_edge(
    cursor_x: i32,
    cursor_y: i32,
    win_x: i32,
    _win_y: i32,
    win_w: i32,
    _win_h: i32,
    wx: i32,
    wy: i32,
    ww: i32,
    wh: i32,
) -> &'static str {
    let wr = wx + ww;
    let wb = wy + wh;

    let left_push = wx - win_x;
    let right_push = (win_x + win_w) - wr;

    let deep_side = ((win_w as f64) * 0.24).round() as i32;
    let mild_side = ((win_w as f64) * 0.08).round() as i32;

    let cursor_at_left = cursor_x <= wx + 8;
    let cursor_at_right = cursor_x >= wr - 8;

    // 120px/pt Corner Safe Zone: any of the four monitor corners is reserved for normal parking
    // and never triggers side-edge peek.
    let corner_guard = 120;
    let near_left = cursor_x - wx < corner_guard;
    let near_right = wr - cursor_x < corner_guard;
    let near_top = cursor_y - wy < corner_guard;
    let near_bottom = wb - cursor_y < corner_guard;
    let in_corner_zone = (near_left || near_right) && (near_top || near_bottom);

    if in_corner_zone {
        return "none";
    }

    if (cursor_at_left && left_push >= mild_side) || left_push >= deep_side {
        return "left";
    }
    if (cursor_at_right && right_push >= mild_side) || right_push >= deep_side {
        return "right";
    }
    "none"
}


/// Shared post-drag Edge-Peek finalizer:
/// - On Windows & macOS, honors the exact live WYSIWYG preview state shown right before mouse-up
///   and snaps flush to the active monitor's work-area edge (physical px on Windows; AppKit logical
///   points via `crate::window::macos::set_window_origin` on macOS — zero Retina 2x mixup).
pub(crate) fn finalize_peek_edge_for_app(app: &AppHandle) -> String {
    let state = app.state::<AppState>();
    let previewed = state
        .peek_preview_edge
        .lock()
        .map(|mut g| {
            let v = g.clone();
            *g = "none".to_string();
            v
        })
        .unwrap_or_else(|_| "none".to_string());
    let _ = app.emit("kuro-peek-preview", "none");

    #[cfg(target_os = "macos")]
    let detected = {
        let detected = previewed;
        if detected == "left" || detected == "right" {
            if let Some(snap) = crate::window::macos::drag_snapshot(app) {
                let screen_pairs: Vec<((f64, f64, f64, f64), (f64, f64, f64, f64))> = snap
                    .screens
                    .iter()
                    .map(|s| (s.frame, s.visible_frame))
                    .collect();
                let win_cx = snap.origin_x + snap.width * 0.5;
                let win_cy = snap.origin_y + snap.height * 0.5;
                if let Some(vis) = macos_active_visible_frame(&screen_pairs, win_cx, win_cy) {
                    if let Some((sx, sy)) = macos_peek_snap_origin(
                        &detected,
                        snap.origin_y,
                        snap.width,
                        snap.height,
                        vis,
                    ) {
                        crate::window::macos::set_window_origin(app, sx, sy);
                    }
                }
            }
        }
        detected
    };

    #[cfg(not(target_os = "macos"))]
    let detected = {
        #[cfg_attr(windows, allow(unused_mut))]
        let mut detected = previewed;
        if let Some(win) = app.get_webview_window("main") {
            #[cfg(windows)]
            let pet_rect = {
                match (win.outer_position().ok(), win.outer_size().ok()) {
                    (Some(p), Some(s)) => Some((p.x, p.y, s.width as i32, s.height as i32)),
                    _ => None,
                }
            };
            #[cfg(target_os = "macos")]
            let pet_rect = match (win.outer_position().ok(), win.outer_size().ok()) {
                (Some(p), Some(s)) => Some((p.x, p.y, s.width as i32, s.height as i32)),
                _ => None,
            };

            if let Some((raw_x, raw_y, raw_w, raw_h)) = pet_rect {
                let ins = crate::window::bubble_headroom::insets_phys(app);
                let (pos_x, pos_y, win_w, win_h) = (
                    raw_x + ins.left,
                    raw_y + ins.top,
                    (raw_w - ins.left - ins.right).max(1),
                    (raw_h - ins.top).max(1),
                );
                let cx = pos_x + win_w / 2;
                let cy = pos_y + win_h / 2;
                let sf = win.scale_factor().unwrap_or(1.0);
                let (probe_x, probe_y) = get_cursor_pos(sf).unwrap_or((cx, cy));
                let monitors = win.available_monitors().ok().unwrap_or_default();
                let find_mon = |px: i32, py: i32| {
                    monitors
                        .iter()
                        .find(|m| {
                            let mp = m.position();
                            let ms = m.size();
                            px >= mp.x
                                && px < mp.x + ms.width as i32
                                && py >= mp.y
                                && py < mp.y + ms.height as i32
                        })
                        .cloned()
                };
                let monitor = find_mon(probe_x, probe_y)
                    .or_else(|| find_mon(cx, cy))
                    .or_else(|| win.current_monitor().ok().flatten())
                    .or_else(|| win.primary_monitor().ok().flatten());

                if let Some(mon) = monitor {
                    let work = mon.work_area();
                    let (wx, wy, ww, wh) = if work.size.width > 0 && work.size.height > 0 {
                        (
                            work.position.x,
                            work.position.y,
                            work.size.width as i32,
                            work.size.height as i32,
                        )
                    } else {
                        let mp = mon.position();
                        let ms = mon.size();
                        (mp.x, mp.y, ms.width as i32, ms.height as i32)
                    };

                    // Without a live preview, evaluate post-drag edge peek here.
                    #[cfg(target_os = "macos")]
                    if detected == "none" {
                        detected = detect_corner_safe_peek_edge(
                            cx, cy, pos_x, pos_y, win_w, win_h, wx, wy, ww, wh,
                        )
                        .to_string();
                    }

                    let snap_pos = compute_edge_peek_snap_pos(
                        detected.as_str(),
                        pos_y,
                        win_w,
                        win_h,
                        wx,
                        wy,
                        ww,
                        wh,
                    );

                    if let Some((sx_pet, sy_pet)) = snap_pos {
                        let sx = sx_pet - ins.left;
                        let sy = sy_pet - ins.top;
                        #[cfg(windows)]
                        let _ = win.set_position(PhysicalPosition::new(sx, sy));
                        #[cfg(not(windows))]
                        {
                            let _ = win.set_position(PhysicalPosition::new(sx, sy));
                        }
                    }
                }
            }
        }
        detected
    };

    if let Ok(mut guard) = state.peek_edge.lock() {
        *guard = detected.clone();
    }
    let _ = app.emit("kuro-peek-edge", detected.clone());
    detected
}

#[tauri::command]
pub async fn sync_peek_edge_after_drag(app: AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(windows)]
        if WIN_FALLBACK_FINALIZED.swap(false, Ordering::AcqRel) {
            return app
                .state::<AppState>()
                .peek_edge
                .lock()
                .map(|g| g.clone())
                .unwrap_or_else(|_| "none".to_string());
        }
        finalize_peek_edge_for_app(&app)
    })
    .await
    .map_err(|e| e.to_string())
}

/// The left or right edge of the screen the cat is on, whichever its middle is nearer; "none" when
/// the window or screen can't be read.
fn nearest_peek_edge(app: &AppHandle) -> &'static str {
    #[cfg(target_os = "macos")]
    {
        let Some(snap) = crate::window::macos::drag_snapshot(app) else {
            return "none";
        };
        let screens: Vec<_> = snap.screens.iter().map(|s| (s.frame, s.visible_frame)).collect();
        let cx = snap.origin_x + snap.width * 0.5;
        let cy = snap.origin_y + snap.height * 0.5;
        match macos_active_visible_frame(&screens, cx, cy) {
            Some((vx, _, vw, _)) if cx < vx + vw * 0.5 => "left",
            Some(_) => "right",
            None => "none",
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let Some(win) = app.get_webview_window("main") else {
            return "none";
        };
        let (Ok(p), Ok(s)) = (win.outer_position(), win.outer_size()) else {
            return "none";
        };
        let ins = crate::window::bubble_headroom::insets_phys(app);
        let cx = p.x + ins.left + (s.width as i32 - ins.left - ins.right) / 2;
        match win.current_monitor().ok().flatten() {
            Some(m) if cx < m.work_area().position.x + m.work_area().size.width as i32 / 2 => "left",
            Some(_) => "right",
            None => "none",
        }
    }
}

/// Double-click on the cat: dock it at the nearer side edge, as dropping it there would.
#[tauri::command]
pub async fn peek_nearest_edge(app: AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || peek_to_nearest_edge(&app))
        .await
        .map_err(|e| e.to_string())
}

/// The double-click's move, also made by K100 when a call starts.
pub(crate) fn peek_to_nearest_edge(app: &AppHandle) -> String {
    let edge = nearest_peek_edge(app);
    if let Ok(mut guard) = app.state::<AppState>().peek_preview_edge.lock() {
        *guard = edge.to_string();
    }
    finalize_peek_edge_for_app(app)
}

/// Native 120Hz unclamped pointer drag on Windows and macOS:
/// - Windows: bypasses `WM_NCLBUTTONDOWN(HTCAPTION)` so Aero Snap never fights the user and
///   transparent headspace above the cat's ears can slide cleanly above `y = 0`. Honors
///   `SM_SWAPBUTTON` + `WH_MOUSE_LL`, and returns `false` if native button polling cannot engage
///   so the frontend falls back to `startDragging()`.
/// - macOS: bypasses `performWindowDragWithEvent:` (broken under Accessory + unfocused borderless
///   windows / async WebKit IPC on modern macOS, #59) via CoreGraphics + `NSWindow::setFrameOrigin:`.
/// Returns `true` when handled natively; `false` on other platforms so the frontend falls back
/// to Tauri's `startDragging()`.
#[tauri::command]
#[cfg_attr(windows, allow(unused_variables))]
pub async fn start_pet_drag(app: AppHandle, anchor_x: Option<f64>, anchor_y: Option<f64>) -> bool {
    #[cfg(windows)]
    {
        tauri::async_runtime::spawn_blocking(move || run_windows_native_drag(app, None))
            .await
            .unwrap_or(false)
    }
    #[cfg(target_os = "macos")]
    {
        let anchor = anchor_x.zip(anchor_y).filter(|(x, y)| x.is_finite() && y.is_finite());
        tauri::async_runtime::spawn_blocking(move || run_macos_native_drag(app, anchor))
            .await
            .unwrap_or(false)
    }
}
