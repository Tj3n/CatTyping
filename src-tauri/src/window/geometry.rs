use crate::*;

pub const BASE_WIDTH: f64 = 420.0;
pub const BASE_HEIGHT: f64 = 440.0;
pub const BASE_WIDTH_98: f64 = 480.0;
pub const BASE_HEIGHT_98: f64 = 450.0;
pub const BASE_WIDTH_108: f64 = 540.0;
pub const BASE_HEIGHT_108: f64 = 456.0;
pub const MIN_WINDOW_WIDTH: f64 = 100.0;
pub const MIN_WINDOW_HEIGHT: f64 = 100.0;

pub fn base_dimensions(layout: &str) -> (f64, f64) {
    match layout {
        "108" => (BASE_WIDTH_108, BASE_HEIGHT_108),
        // TKL: as wide as the 98 (both drop the 108's outer columns).
        "98" | "tkl" => (BASE_WIDTH_98, BASE_HEIGHT_98),
        _ => (BASE_WIDTH, BASE_HEIGHT),
    }
}

pub fn window_dimensions(layout: &str, scale: f64) -> (f64, f64) {
    let (bw, bh) = base_dimensions(layout);
    let s = scale.clamp(0.20, 1.50);
    #[cfg(windows)]
    let (min_w, min_h) = (MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT);
    #[cfg(not(windows))]
    let (min_w, min_h) = (MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT);
    (
        (bw * s).round().max(min_w),
        (bh * s).round().max(min_h),
    )
}

/// Clamps a dragged pet window's top-left physical position against the virtual desktop bounds
/// while explicitly allowing the transparent headspace above the cat's ears (~17% of window height)
/// to slide above the screen top edge (`y < v_top`), so the cat itself can reach the very top bezel
/// without ever getting lost off-screen.
#[cfg(any(windows, test))]
pub(crate) fn clamp_pet_drag_position(
    x: i32,
    y: i32,
    win_w: i32,
    win_h: i32,
    v_left: i32,
    v_top: i32,
    v_width: i32,
    v_height: i32,
) -> (i32, i32) {
    let v_right = v_left + v_width.max(320);
    let v_bottom = v_top + v_height.max(240);

    // Transparent visual padding around the cat/keyboard inside the window:
    // ~17% empty air above the ears/headset; 28% side margin allows intentional deep edge-peek push (>=24%)
    // while always keeping >=72% of the pet window safely on-screen and grabbable on primary/secondary monitors.
    let top_headroom = ((win_h as f64) * 0.17).round() as i32;
    let side_margin = ((win_w as f64) * 0.28).round() as i32;
    let min_visible_h = ((win_h as f64) * 0.56).round() as i32;

    let min_x = v_left - side_margin;
    let max_x = (v_right - win_w + side_margin).max(min_x);
    let min_y = v_top - top_headroom;
    let max_y = (v_bottom - min_visible_h).max(min_y);

    (x.clamp(min_x, max_x), y.clamp(min_y, max_y))
}

/// Computes the union bounding box `(min_x, min_y, max_x, max_y)` in AppKit Y-up points
/// across all connected `NSScreen` frames `(origin_x, origin_y, width, height)`.
#[cfg(any(target_os = "macos", test))]
pub(crate) fn macos_screens_union(frames: &[(f64, f64, f64, f64)]) -> Option<(f64, f64, f64, f64)> {
    let mut iter = frames.iter().copied();
    let (x0, y0, w0, h0) = iter.next()?;
    let mut min_x = x0;
    let mut min_y = y0;
    let mut max_x = x0 + w0.max(0.0);
    let mut max_y = y0 + h0.max(0.0);
    for (x, y, w, h) in iter {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x + w.max(0.0));
        max_y = max_y.max(y + h.max(0.0));
    }
    Some((min_x, min_y, max_x, max_y))
}

/// Computes valid AppKit bottom-left `frame.origin` bounds `(min_x, max_x, min_y, max_y)` for a
/// dragged pet window across the multi-screen union box, allowing ~17% transparent headspace
/// above the cat's ears to slide past the screen top edge while keeping >=68% visible above the
/// bottom edge and 28% side margins so users can deliberately push >=24% to enter Edge-Peek.
#[cfg(any(target_os = "macos", test))]
pub(crate) fn macos_drag_bounds(
    win_w: f64,
    win_h: f64,
    union_min_x: f64,
    union_min_y: f64,
    union_max_x: f64,
    union_max_y: f64,
) -> (f64, f64, f64, f64) {
    let win_w = win_w.max(1.0);
    let win_h = win_h.max(1.0);
    let v_width = (union_max_x - union_min_x).max(320.0);
    let v_height = (union_max_y - union_min_y).max(240.0);
    let v_right = union_min_x + v_width;
    let v_top = union_min_y + v_height;

    let top_headroom = (win_h * 0.17).round();
    let side_margin = (win_w * 0.28).round();
    let min_visible_h = (win_h * 0.68).round();

    let min_x = union_min_x - side_margin;
    let max_x = (v_right - win_w + side_margin).max(min_x);
    // AppKit Y-up: `origin.y` is the window bottom edge; `origin.y + win_h` is the top edge.
    let min_y = union_min_y + min_visible_h - win_h;
    let max_y = (v_top - win_h + top_headroom).max(min_y);

    (min_x, max_x, min_y, max_y)
}

/// Pure macOS NSWindow level coordinator for `"main"` and `"menu"` (#168):
/// - `"menu"` uses `NSModalPanelWindowLevel` (`8`): strictly above normal apps (`0`) and
///   floating palettes (`3`), yet strictly below macOS built-in SCIM IME candidate windows
///   (`~20`), menu bar (`24`), third-party IMK IMEs (`25`), and native `<select>` popups (`101`).
/// - `"main"` stays at `NSStatusWindowLevel` (`25`) when `always_on_top && !menu_open && !yielded_rdp`,
///   smoothly yields to `NSFloatingWindowLevel` (`3`) while `"menu"` is open (so `"menu"` always
///   renders above `"main"`), and drops to `NSNormalWindowLevel` (`0`) when unpinned or yielded to RDP.
#[cfg(any(target_os = "macos", test))]
pub(crate) fn macos_window_levels(
    always_on_top: bool,
    menu_open: bool,
    yielded_rdp: bool,
) -> (isize, isize) {
    const NORMAL_LEVEL: isize = 0;
    const FLOATING_LEVEL: isize = 3;
    const MODAL_PANEL_LEVEL: isize = 8;
    const STATUS_LEVEL: isize = 25;

    let main_level = if !always_on_top || yielded_rdp {
        NORMAL_LEVEL
    } else if menu_open {
        FLOATING_LEVEL
    } else {
        STATUS_LEVEL
    };
    (main_level, MODAL_PANEL_LEVEL)
}

/// Returns `true` when at least one connected macOS `NSScreen` (full `frame`, AppKit Y-up
/// logical points) overlaps `frame` by a meaningful visible region (`>= min(48pt, 45%)` in
/// both axes). Preserves valid Edge-Peek push (up to 28% off-edge) and 17% top ear headroom
/// while rejecting corrupted, NaN, DPI-mismatched, or disconnected-monitor coordinates (#169, #104).
#[cfg(any(target_os = "macos", test))]
pub(crate) fn macos_frame_is_on_screens(
    frame: (f64, f64, f64, f64),
    screens: &[(f64, f64, f64, f64)],
) -> bool {
    let (fx, fy, fw, fh) = frame;
    if !(fx.is_finite() && fy.is_finite() && fw.is_finite() && fh.is_finite())
        || fw < 1.0
        || fh < 1.0
        || screens.is_empty()
    {
        return false;
    }
    let min_w = (fw * 0.45).max(48.0).min(fw);
    let min_h = (fh * 0.45).max(48.0).min(fh);
    screens.iter().any(|&(sx, sy, sw, sh)| {
        if !(sx.is_finite() && sy.is_finite() && sw.is_finite() && sh.is_finite())
            || sw <= 0.0
            || sh <= 0.0
        {
            return false;
        }
        let ix = (fx + fw).min(sx + sw) - fx.max(sx);
        let iy = (fy + fh).min(sy + sh) - fy.max(sy);
        ix >= min_w && iy >= min_h
    })
}

/// Ensures a macOS window frame `(x, y, w, h)` in AppKit Y-up logical points lies visibly on
/// at least one connected screen (`screens` = `(full_frame, visible_frame)` pairs, primary first).
/// - Valid on-screen positions (including Edge-Peek & ear headroom) are returned untouched.
/// - Frames that partially drifted off an edge (e.g. scaling up near top-left) clamp gently onto
///   the nearest screen's `visibleFrame`.
/// - Wildly off-screen / NaN / disconnected-monitor coordinates snap cleanly to the primary
///   screen's bottom-right home corner (#169, #104).
#[cfg(any(target_os = "macos", test))]
pub(crate) fn macos_clamp_frame_to_screens(
    frame: (f64, f64, f64, f64),
    screens: &[((f64, f64, f64, f64), (f64, f64, f64, f64))],
) -> (f64, f64, f64, f64) {
    let (fx, fy, raw_w, raw_h) = frame;
    let fw = if raw_w.is_finite() && raw_w >= 1.0 {
        raw_w
    } else {
        420.0
    };
    let fh = if raw_h.is_finite() && raw_h >= 1.0 {
        raw_h
    } else {
        440.0
    };
    let Some(&(_, primary_vis)) = screens.first() else {
        return (
            if fx.is_finite() { fx } else { 0.0 },
            if fy.is_finite() { fy } else { 0.0 },
            fw,
            fh,
        );
    };
    let home_frame = |vis: (f64, f64, f64, f64)| -> (f64, f64, f64, f64) {
        let (vx, vy, vw, _vh) = vis;
        let hx = (vx + vw - fw - 28.0).max(vx);
        let hy = vy + 16.0;
        (hx, hy, fw, fh)
    };
    if !fx.is_finite() || !fy.is_finite() {
        return home_frame(primary_vis);
    }

    let fulls: Vec<(f64, f64, f64, f64)> = screens.iter().map(|s| s.0).collect();
    if macos_frame_is_on_screens((fx, fy, fw, fh), &fulls) {
        return (fx, fy, fw, fh);
    }

    // Measure proximity & overlap against every connected screen to distinguish edge-overflow
    // from corrupted / disconnected-monitor coordinates.
    let cx = fx + fw * 0.5;
    let cy = fy + fh * 0.5;
    let mut best_idx = 0usize;
    let mut best_dist = f64::INFINITY;
    let mut best_edge_dist = f64::INFINITY;
    for (idx, &(full, _)) in screens.iter().enumerate() {
        let (sx, sy, sw, sh) = full;
        if !(sx.is_finite() && sy.is_finite() && sw.is_finite() && sh.is_finite())
            || sw <= 0.0
            || sh <= 0.0
        {
            continue;
        }
        let dx = if cx < sx {
            sx - cx
        } else if cx > sx + sw {
            cx - (sx + sw)
        } else {
            0.0
        };
        let dy = if cy < sy {
            sy - cy
        } else if cy > sy + sh {
            cy - (sy + sh)
        } else {
            0.0
        };
        let edge_dist = dx.hypot(dy);
        let center_dist = (cx - (sx + sw * 0.5)).hypot(cy - (sy + sh * 0.5));
        if edge_dist < best_edge_dist
            || ((edge_dist - best_edge_dist).abs() < 1e-6 && center_dist < best_dist)
        {
            best_edge_dist = edge_dist;
            best_dist = center_dist;
            best_idx = idx;
        }
    }

    // Far away from every connected display (e.g. disconnected external monitor or DPI-corrupted
    // PhysicalPosition from <=v5.1.7) -> recover cleanly to primary bottom-right home corner.
    let edge_threshold = fw.max(fh);
    if best_edge_dist > edge_threshold {
        return home_frame(primary_vis);
    }

    let (_, vis) = screens[best_idx];
    let (vx, vy, vw, vh) = vis;
    let max_x = (vx + vw - fw).max(vx);
    let max_y = (vy + vh - fh).max(vy);
    (fx.clamp(vx, max_x), fy.clamp(vy, max_y), fw, fh)
}

/// Computes the post-resize macOS AppKit Y-up logical frame keeping bottom-right (or Edge-Peek
/// flush edge & vertical midpoint) anchored, then clamps cleanly onto connected screens (#169).
#[cfg(any(target_os = "macos", test))]
pub(crate) fn macos_anchored_resize_frame(
    old_frame: (f64, f64, f64, f64),
    new_w: f64,
    new_h: f64,
    peek_edge: &str,
    screens: &[((f64, f64, f64, f64), (f64, f64, f64, f64))],
) -> (f64, f64, f64, f64) {
    let (ox, oy, ow, oh) = old_frame;
    let nw = new_w.max(1.0);
    let nh = new_h.max(1.0);
    let (cand_x, cand_y) = match peek_edge {
        "left" => (ox, (oy + (oh - nh) * 0.5).round()),
        "right" => ((ox + ow - nw).round(), (oy + (oh - nh) * 0.5).round()),
        // AppKit Y-up: `origin.y` IS the bottom edge! Keeping `oy` fixed anchors the bottom edge
        // without any fragile `CGDisplay::main().pixels_high()` Y-flip!
        _ => ((ox + ow - nw).round(), oy),
    };
    if peek_edge == "none" {
        if let Some((vx, vy, vw, vh)) =
            macos_active_visible_frame(screens, ox + ow * 0.5, oy + oh * 0.5)
        {
            let max_x = (vx + vw - nw).max(vx);
            let max_y = (vy + vh - nh).max(vy);
            // If scaling up pushes past the active display's visible bounds, clamp cleanly inside
            // visibleFrame while preserving normal on-screen bottom-right anchored positions.
            if cand_x < vx || cand_x > max_x || cand_y < vy || cand_y > max_y {
                return (cand_x.clamp(vx, max_x), cand_y.clamp(vy, max_y), nw, nh);
            }
        }
    }
    macos_clamp_frame_to_screens((cand_x, cand_y, nw, nh), screens)
}

/// Converts a Quartz Y-down point (logical pts) into AppKit Y-up global coordinates (logical pts).
#[cfg(any(target_os = "macos", test))]
pub(crate) fn macos_quartz_to_appkit_point(
    cg_x: f64,
    cg_y: f64,
    primary_height: f64,
) -> (f64, f64) {
    (cg_x, primary_height - cg_y)
}

/// Finds the active macOS screen's `visibleFrame` `(vx, vy, vw, vh)` in AppKit logical points
/// containing the query point `(px, py)` (in AppKit logical points), matching against full
/// `frame` bounds so points over the Dock or menu bar still resolve to the right display.
#[cfg(any(target_os = "macos", test))]
pub(crate) fn macos_active_visible_frame(
    screens: &[((f64, f64, f64, f64), (f64, f64, f64, f64))],
    px: f64,
    py: f64,
) -> Option<(f64, f64, f64, f64)> {
    screens
        .iter()
        .copied()
        .find(|&((fx, fy, fw, fh), _)| px >= fx && px < fx + fw && py >= fy && py < fy + fh)
        .map(|(_, vis)| vis)
        .or_else(|| {
            screens
                .iter()
                .copied()
                .min_by(|((ax, ay, aw, ah), _), ((bx, by, bw, bh), _)| {
                    let da = (px - (ax + aw * 0.5)).hypot(py - (ay + ah * 0.5));
                    let db = (px - (bx + bw * 0.5)).hypot(py - (by + bh * 0.5));
                    da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(_, vis)| vis)
        })
}

/// Computes the flush AppKit logical-point `frame.origin` `(sx, sy)` when snapping into
/// left/right Edge-Peek against a screen's `visibleFrame` `(vx, vy, vw, vh)`.
#[cfg(any(target_os = "macos", test))]
pub(crate) fn macos_peek_snap_origin(
    edge: &str,
    win_y: f64,
    win_w: f64,
    win_h: f64,
    visible_frame: (f64, f64, f64, f64),
) -> Option<(f64, f64)> {
    let (vx, vy, vw, vh) = visible_frame;
    let clamped_y = win_y.clamp(vy, (vy + vh - win_h).max(vy));
    match edge {
        "left" => Some((vx, clamped_y)),
        "right" => Some((vx + vw - win_w, clamped_y)),
        _ => None,
    }
}

/// Converts a Quartz Y-down cursor delta `(cur_cursor - start_cursor)` into a clamped AppKit
/// Y-up window `frame.origin`.
#[cfg(any(target_os = "macos", test))]
pub(crate) fn macos_drag_target_origin(
    start_origin: (f64, f64),
    start_cursor: (f64, f64),
    cur_cursor: (f64, f64),
    bounds: (f64, f64, f64, f64),
) -> (f64, f64) {
    let dx = cur_cursor.0 - start_cursor.0;
    let dy = cur_cursor.1 - start_cursor.1;
    let raw_x = start_origin.0 + dx;
    let raw_y = start_origin.1 - dy;
    let (min_x, max_x, min_y, max_y) = bounds;
    (raw_x.clamp(min_x, max_x), raw_y.clamp(min_y, max_y))
}

/// Computes the flush physical-pixel top-left origin `(sx, sy)` when snapping into left/right
/// Edge-Peek against a monitor work area `(wx, wy, ww, wh)`.
#[cfg(any(not(target_os = "macos"), test))]
#[allow(clippy::too_many_arguments)]
pub(crate) fn compute_edge_peek_snap_pos(
    edge: &str,
    pos_y: i32,
    win_w: i32,
    win_h: i32,
    wx: i32,
    wy: i32,
    ww: i32,
    wh: i32,
) -> Option<(i32, i32)> {
    let clamped_y = pos_y.clamp(wy, (wy + wh - win_h).max(wy));
    match edge {
        "left" => Some((wx, clamped_y)),
        "right" => Some((wx + ww - win_w, clamped_y)),
        _ => None,
    }
}

/// Computes the anchored window top-left `(new_x, new_y)` after changing scale or keyboard layout:
/// - In `"left"` Edge-Peek, keeps the LEFT edge flush against the bezel and preserves vertical midpoint.
/// - In `"right"` Edge-Peek, keeps the RIGHT edge flush against the bezel and preserves vertical midpoint.
/// - Otherwise preserves the classic bottom-right anchor.
#[cfg(any(not(target_os = "macos"), test))]
pub(crate) fn compute_anchored_resize_pos(
    peek_edge: &str,
    old_x: i32,
    old_y: i32,
    old_w: i32,
    old_h: i32,
    new_w: i32,
    new_h: i32,
) -> (i32, i32) {
    match peek_edge {
        "left" => (old_x, old_y + (old_h - new_h) / 2),
        "right" => (old_x + old_w - new_w, old_y + (old_h - new_h) / 2),
        _ => (old_x + old_w - new_w, old_y + old_h - new_h),
    }
}

pub(crate) fn resize_window_anchored_bottom_right(
    win: &tauri::WebviewWindow,
    layout: &str,
    scale: f64,
) -> Option<(i32, i32)> {
    crate::window::bubble_headroom::collapse_for_resize(win.app_handle());
    let (new_w, new_h) = window_dimensions(layout, scale);
    let active_peek_edge = win
        .state::<AppState>()
        .peek_edge
        .lock()
        .map(|g| g.clone())
        .unwrap_or_else(|_| "none".to_string());
    #[cfg(target_os = "macos")]
    {
        // Route ALL macOS resizes (both pinned display and free placement) through atomic native
        // AppKit logical-point `setFrame:display:YES` with screen clamping and `orderFrontRegardless`
        // so scale/layout changes can never mix 1x/2x DPI coordinates or hide the pet (#169).
        if let Some((px, py, mx, my)) =
            crate::window::macos::resize_anchored(win, new_w, new_h, &active_peek_edge)
        {
            let state = win.state::<AppState>();
            let mut s = state.settings.lock().unwrap();
            s.mac_origin_x = Some(mx);
            s.mac_origin_y = Some(my);
            return Some((px, py));
        }
        crate::window::bubble_headroom::notify_resize_settled(win.app_handle());
        return None;
    }
    #[cfg(not(target_os = "macos"))]
    {
        #[cfg(windows)]
        {
            let preferred = win
                .state::<AppState>()
                .settings
                .lock()
                .unwrap()
                .windows_display_id
                .clone();
            if let Some(id) = preferred.as_deref() {
                if active_peek_edge == "none" {
                    let res = crate::window::windows_display::resize_pinned(win, id, new_w, new_h);
                    if res.is_none() {
                        crate::window::bubble_headroom::notify_resize_settled(win.app_handle());
                    }
                    return res;
                }
            }
        }
        let sf = win.scale_factor().unwrap_or(1.0);


        let old_pos = win.outer_position().ok();
        let old_size = win.outer_size().ok();
        let _ = win.set_size(Size::Logical(LogicalSize::new(new_w, new_h)));

        let result = if let (Some(pos), Some(sz)) = (old_pos, old_size) {
            // Read actual post-resize physical outer_size when available so fractional DPI (125%/150%)
            // never introduces a 1px right-edge rounding seam during Edge-Peek.
            let actual_sz = win.outer_size().ok();
            let new_pw = actual_sz
                .map(|s| s.width as i32)
                .unwrap_or_else(|| (new_w * sf).round() as i32);
            let new_ph = actual_sz
                .map(|s| s.height as i32)
                .unwrap_or_else(|| (new_h * sf).round() as i32);
            let (new_x, new_y) = compute_anchored_resize_pos(
                &active_peek_edge,
                pos.x,
                pos.y,
                sz.width as i32,
                sz.height as i32,
                new_pw,
                new_ph,
            );
            #[cfg(not(windows))]
            let (new_x, new_y) = (new_x.max(0), new_y.max(0));
            if new_x != pos.x || new_y != pos.y {
                let _ = win.set_position(PhysicalPosition::new(new_x, new_y));
            }
            Some((new_x, new_y))
        } else {
            None
        };
        crate::window::bubble_headroom::notify_resize_settled(win.app_handle());
        result
    }
}

#[cfg(any(target_os = "macos", test))]
#[derive(Clone, Copy, Debug)]
pub(crate) struct MacWindowGeomSnapshot {
    pub visible: bool,
    pub scale_factor: f64,
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub refreshed_at: Instant,
}

#[cfg(any(target_os = "macos", test))]
impl MacWindowGeomSnapshot {
    pub(crate) fn is_fresh(&self, now: Instant, max_age: Duration) -> bool {
        now.saturating_duration_since(self.refreshed_at) < max_age
    }
}

#[cfg(any(target_os = "macos", test))]
#[derive(Default)]
pub(crate) struct MacWindowGeomCache {
    pub(crate) snap: Option<MacWindowGeomSnapshot>,
}

#[cfg(any(target_os = "macos", test))]
impl MacWindowGeomCache {
    pub(crate) fn get_fresh(&self, now: Instant, max_age: Duration) -> Option<MacWindowGeomSnapshot> {
        self.snap.filter(|s| s.is_fresh(now, max_age))
    }

    pub(crate) fn store_full(
        &mut self,
        visible: bool,
        scale_factor: f64,
        x: i32,
        y: i32,
        w: u32,
        h: u32,
        now: Instant,
    ) {
        self.snap = Some(MacWindowGeomSnapshot {
            visible,
            scale_factor,
            x,
            y,
            w,
            h,
            refreshed_at: now,
        });
    }

    pub(crate) fn update_visible(&mut self, visible: bool) {
        if let Some(ref mut s) = self.snap {
            s.visible = visible;
        }
    }

    pub(crate) fn update_moved(&mut self, x: i32, y: i32) {
        if let Some(ref mut s) = self.snap {
            s.x = x;
            s.y = y;
        }
    }

    pub(crate) fn update_resized(&mut self, w: u32, h: u32) {
        if let Some(ref mut s) = self.snap {
            s.w = w;
            s.h = h;
        }
    }

    pub(crate) fn update_scale_factor(&mut self, sf: f64) {
        if let Some(ref mut s) = self.snap {
            s.scale_factor = sf;
        }
    }

    pub(crate) fn invalidate(&mut self) {
        self.snap = None;
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn macos_window_geom_cache() -> &'static Mutex<MacWindowGeomCache> {
    static CACHE: std::sync::OnceLock<Mutex<MacWindowGeomCache>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(MacWindowGeomCache::default()))
}

#[cfg(target_os = "macos")]
pub(crate) fn invalidate_macos_window_geom_cache() {
    if let Ok(mut g) = macos_window_geom_cache().lock() {
        g.invalidate();
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn update_macos_window_visible_cache(visible: bool) {
    if let Ok(mut g) = macos_window_geom_cache().lock() {
        g.update_visible(visible);
    }
}
