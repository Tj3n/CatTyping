use crate::config::AppSettings;
use crate::i18n::t;
#[cfg(windows)]
use crate::is_pet_visible;
use crate::{set_pet_visible, AppState};
use tauri::image::Image;
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

fn default_tray_tooltip(lang: &str) -> String {
    #[cfg(windows)]
    {
        if crate::win_is_elevated() {
            return t(lang, "tray.tooltip_admin");
        }
    }
    t(lang, "tray.tooltip")
}

fn extract_tray_click_anchor(
    #[cfg_attr(target_os = "macos", allow(unused_variables))]
    position: tauri::PhysicalPosition<f64>,
    rect: &tauri::Rect,
) -> Option<(i32, i32)> {
    #[cfg(target_os = "macos")]
    {
        crate::window::macos::extract_tray_click_anchor_points(rect)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let cursor_pt = if position.x.is_finite()
            && position.y.is_finite()
            && (position.x.abs() > 0.5 || position.y.abs() > 0.5)
        {
            Some((position.x.round() as i32, position.y.round() as i32))
        } else {
            None
        };

        if let (tauri::Position::Physical(pos), tauri::Size::Physical(sz)) = (rect.position, rect.size) {
            if sz.width > 0 && sz.height > 0 {
                let rcx = pos.x + (sz.width as i32) / 2;
                let rcy = pos.y + (sz.height as i32) / 2;
                // On Win11 hidden-icons overflow drawer, `Shell_NotifyIconGetRect` can occasionally
                // report an outdated rect far from the actual cursor; prefer cursor when they diverge.
                if let Some((cx, cy)) = cursor_pt {
                    if (rcx - cx).abs() <= 96 && (rcy - cy).abs() <= 96 {
                        return Some((rcx, rcy));
                    }
                    return Some((cx, cy));
                }
                return Some((rcx, rcy));
            }
        }

        if let Some(pt) = cursor_pt {
            return Some(pt);
        }

        #[cfg(windows)]
        {
            let mut pt = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 };
            if unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut pt) } != 0 {
                return Some((pt.x, pt.y));
            }
        }
        None
    }
}

/// K96: `dot` draws a red dot in the top right corner, with a clear ring that keeps it apart from the cat.
fn tray_icon(dot: bool) -> tauri::Result<Image<'static>> {
    let icon = Image::from_bytes(include_bytes!("../icons/tray-icon.png"))?;
    if !dot {
        return Ok(icon);
    }
    let (width, height) = (icon.width(), icon.height());
    let mut rgba = icon.rgba().to_vec();
    let size = width as f32;
    let (radius, ring) = (size * 0.19, size * 0.05);
    for (i, px) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = ((i as u32 % width) as f32 + 0.5, (i as u32 / width) as f32 + 0.5);
        let from_centre = (x - (size - radius)).hypot(y - radius);
        let dot = (radius + 0.5 - from_centre).clamp(0.0, 1.0);
        if dot > 0.0 {
            *px = [255, 59, 48, (dot * 255.0) as u8];
        } else {
            let keep = (from_centre - radius - ring + 0.5).clamp(0.0, 1.0);
            px[3] = (px[3] as f32 * keep) as u8;
        }
    }
    Ok(Image::new_owned(rgba, width, height))
}

/// K96: the dot that says a newer release is out. The pet's window and the menu's check button decide when.
#[tauri::command]
pub(crate) fn set_update_badge(app: AppHandle, on: bool) -> Result<(), String> {
    let Some(tray) = app.tray_by_id("kuro-tray") else { return Ok(()) };
    let icon = tray_icon(on).map_err(|e| e.to_string())?;
    tray.set_icon(Some(icon)).map_err(|e| e.to_string())
}

pub fn refresh_tray_tooltip(app: &AppHandle) {
    let state = app.state::<AppState>();
    let settings = state.settings.lock().unwrap().clone();
    let paused = state.paused_guard.load(std::sync::atomic::Ordering::SeqCst);
    let tip = if paused {
        format!("CatTyping ({})", t(&settings.language, "tray.pause_guard"))
    } else {
        default_tray_tooltip(&settings.language)
    };
    if let Some(tray) = app.tray_by_id("kuro-tray") {
        let _ = tray.set_tooltip(Some(tip));
    }
}

pub fn set_pause_guard(app: &AppHandle, paused: bool) -> bool {
    let state = app.state::<AppState>();
    state
        .paused_guard
        .store(paused, std::sync::atomic::Ordering::SeqCst);
    crate::input::hook::set_hooks_paused(paused);
    let lang = state.settings.lock().unwrap().language.clone();
    if let Some(tray) = app.tray_by_id("kuro-tray") {
        let tip = if paused {
            format!("CatTyping ({})", t(&lang, "tray.pause_guard"))
        } else {
            default_tray_tooltip(&lang)
        };
        let _ = tray.set_tooltip(Some(tip));
    }
    set_pet_visible(app, !paused);
    let _ = app.emit("kuro-pause-guard", paused);
    paused
}

pub fn toggle_pause_guard(app: &AppHandle) -> bool {
    let state = app.state::<AppState>();
    let next = !state
        .paused_guard
        .load(std::sync::atomic::Ordering::SeqCst);
    set_pause_guard(app, next)
}

pub fn setup_tray(app: &AppHandle, initial: &AppSettings) -> tauri::Result<()> {
    #[cfg(windows)]
    crate::window::windows_display::ensure_topology_watcher(app);
    #[cfg(target_os = "macos")]
    crate::window::macos::ensure_display_watcher(app);

    TrayIconBuilder::with_id("kuro-tray")
        .icon(tray_icon(false)?)
        .tooltip(default_tray_tooltip(&initial.language))
        .on_tray_icon_event(move |tray, event| {
            #[cfg(target_os = "macos")]
            if let TrayIconEvent::Click {
                button: button @ (MouseButton::Left | MouseButton::Right),
                button_state: MouseButtonState::Up,
                position,
                rect,
                ..
            } = event
            {
                if button == MouseButton::Right {
                    crate::window::macos::clear_status_item_highlight();
                }
                let anchor = extract_tray_click_anchor(position, &rect);
                let handle = tray.app_handle().clone();
                tauri::async_runtime::spawn(async move {
                    let _ = crate::toggle_context_menu_from_tray(handle, anchor).await;
                });
            }
            #[cfg(not(target_os = "macos"))]
            match event {
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } => {
                    let app = tray.app_handle();
                    let state = app.state::<AppState>();
                    if state.paused_guard.load(std::sync::atomic::Ordering::SeqCst) {
                        set_pause_guard(app, false);
                        set_pet_visible(app, true);
                    } else {
                        set_pet_visible(app, !is_pet_visible(app));
                    }
                }
                TrayIconEvent::Click {
                    button: MouseButton::Right,
                    button_state: MouseButtonState::Up,
                    position,
                    rect,
                    ..
                } => {
                    let anchor = extract_tray_click_anchor(position, &rect);
                    let handle = tray.app_handle().clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = crate::toggle_context_menu_from_tray(handle, anchor).await;
                    });
                }
                _ => {}
            }
        })
        .build(app)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::tray_icon;

    #[test]
    fn the_update_dot_is_red_in_the_top_right_corner_only() {
        let (plain, dotted) = (tray_icon(false).unwrap(), tray_icon(true).unwrap());
        assert_eq!((plain.width(), plain.height()), (dotted.width(), dotted.height()));
        let w = plain.width() as usize;
        let at = |x: usize, y: usize| &dotted.rgba()[(y * w + x) * 4..][..4];
        assert_eq!(at(w * 81 / 100, w * 19 / 100), [255, 59, 48, 255]);
        let lower_half = plain.rgba().len() / 2;
        assert_eq!(plain.rgba()[lower_half..], dotted.rgba()[lower_half..]);
    }
}
