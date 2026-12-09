//! Whether a scroll lands on the window right behind the cat, for the glass paws. Uses only the
//! public window list (no Accessibility permission).

use tauri::AppHandle;

/// One on-screen window, listed front to back by the platform builders.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WinInfo {
    pub id: u64,
    pub pid: u32,
    pub layer: i32,
    pub alpha: f64,
    /// x, y, w, h with a top-left origin.
    pub rect: (f64, f64, f64, f64),
}

/// Speech-bubble space around the cat inside the pet window, in the list's units.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Insets {
    pub top: f64,
    pub left: f64,
    pub right: f64,
}

/// True when the topmost window under the cursor and the one under the cat's centre are the same
/// normal window of another app. The pet window, alpha-0 overlays and other apps' non-zero layers
/// are looked through (the Dock's window covers the whole screen at layer 20); our own windows
/// (menus) mean no target.
pub(crate) fn same_window_under(
    windows: &[WinInfo],
    our_pid: u32,
    pet_id: u64,
    insets: Insets,
    cursor: (f64, f64),
) -> bool {
    let Some(pet) = windows.iter().find(|w| w.id == pet_id) else {
        return false;
    };
    let (x, y, w, h) = pet.rect;
    let cat = (
        x + insets.left + (w - insets.left - insets.right) / 2.0,
        y + insets.top + (h - insets.top) / 2.0,
    );
    let target = |(px, py): (f64, f64)| {
        windows
            .iter()
            .find(|w| {
                let (x, y, ww, wh) = w.rect;
                w.id != pet_id
                    && w.alpha > 0.0
                    && (w.layer == 0 || w.pid == our_pid)
                    && px >= x
                    && px < x + ww
                    && py >= y
                    && py < y + wh
            })
            .filter(|w| w.pid != our_pid)
            .map(|w| w.id)
    };
    matches!((target(cursor), target(cat)), (Some(a), Some(b)) if a == b)
}

/// Whether the window under the pointer is the one right behind the cat. Reads only the window
/// list and managed state, so it is safe on the hook thread.
pub(crate) fn scroll_target_under_pet(app: &AppHandle) -> bool {
    #[cfg(target_os = "macos")]
    {
        let i = crate::window::bubble_headroom::insets_log(app);
        crate::window::macos::scroll_target_under_pet(Insets {
            top: i.top,
            left: i.left,
            right: i.right,
        })
    }
    #[cfg(windows)]
    {
        crate::window::windows_zorder::scroll_target_under_pet(
            crate::window::bubble_headroom::insets_phys(app),
        )
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = app;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OUR_PID: u32 = 7;
    const PET: u64 = 1;
    const CURSOR: (f64, f64) = (150.0, 150.0);

    fn win(id: u64, pid: u32, rect: (f64, f64, f64, f64)) -> WinInfo {
        WinInfo {
            id,
            pid,
            layer: 0,
            alpha: 1.0,
            rect,
        }
    }

    fn pet() -> WinInfo {
        win(PET, OUR_PID, (100.0, 100.0, 200.0, 200.0))
    }

    fn big_b() -> WinInfo {
        win(3, 9, (0.0, 0.0, 1000.0, 1000.0))
    }

    fn check(windows: &[WinInfo]) -> bool {
        same_window_under(windows, OUR_PID, PET, Insets::default(), CURSOR)
    }

    #[test]
    fn same_window() {
        assert!(check(&[pet(), big_b()]));
    }

    #[test]
    fn different_window() {
        let a = win(4, 9, (140.0, 140.0, 20.0, 20.0));
        let b = win(3, 9, (180.0, 180.0, 40.0, 40.0));
        assert!(!check(&[pet(), a, b]));
    }

    #[test]
    fn desktop_only() {
        assert!(!check(&[pet()]));
    }

    #[test]
    fn pet_missing() {
        assert!(!check(&[big_b()]));
    }

    #[test]
    fn our_menu_under_cursor() {
        let menu = WinInfo {
            layer: 3,
            ..win(2, OUR_PID, (140.0, 140.0, 20.0, 20.0))
        };
        assert!(!check(&[menu, pet(), big_b()]));
    }

    #[test]
    fn full_screen_dock_is_looked_through() {
        // The Dock's window covers the whole screen at layer 20, transparent outside the Dock.
        let dock = WinInfo {
            layer: 20,
            ..win(5, 50, (0.0, 0.0, 1000.0, 1000.0))
        };
        assert!(check(&[dock, pet(), big_b()]));
    }

    #[test]
    fn alpha_zero_overlay_skipped() {
        let overlay = WinInfo {
            alpha: 0.0,
            ..win(6, 60, (0.0, 0.0, 1000.0, 1000.0))
        };
        assert!(check(&[overlay, pet(), big_b()]));
    }

    #[test]
    fn insets_move_cat_point() {
        // Without insets the cat centre (200, 200) is in `upper`; a 100 px top inset moves it to
        // (200, 250), in `lower`, where the cursor is.
        let upper = win(5, 9, (0.0, 0.0, 1000.0, 240.0));
        let lower = win(6, 9, (0.0, 240.0, 1000.0, 760.0));
        let windows = [pet(), upper, lower];
        let cursor = (150.0, 300.0);
        let insets = Insets {
            top: 100.0,
            left: 0.0,
            right: 0.0,
        };
        assert!(same_window_under(&windows, OUR_PID, PET, insets, cursor));
        assert!(!same_window_under(&windows, OUR_PID, PET, Insets::default(), cursor));
    }
}
