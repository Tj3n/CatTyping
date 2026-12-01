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
        crate::macos_window::extract_tray_click_anchor_points(rect)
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
pub fn refresh_tray_tooltip(app: &AppHandle) {
    let state = app.state::<AppState>();
    let settings = state.settings.lock().unwrap().clone();
    let paused = state.paused_guard.load(std::sync::atomic::Ordering::SeqCst);
    let tip = if paused {
        format!("KuroCat ({})", t(&settings.language, "tray.pause_guard"))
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
    crate::input_hook::set_hooks_paused(paused);
    let (lang, should_hide) = {
        let s = state.settings.lock().unwrap();
        (s.language.clone(), crate::should_hide_desktop_pet(&s))
    };
    if let Some(tray) = app.tray_by_id("kuro-tray") {
        let tip = if paused {
            format!("KuroCat ({})", t(&lang, "tray.pause_guard"))
        } else {
            default_tray_tooltip(&lang)
        };
        let _ = tray.set_tooltip(Some(tip));
    }
    set_pet_visible(app, !paused && !should_hide);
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
    crate::windows_display::ensure_topology_watcher(app);
    #[cfg(target_os = "macos")]
    crate::macos_window::ensure_display_watcher(app);

    let icon = Image::from_bytes(include_bytes!("../icons/tray-icon.png"))?;

    TrayIconBuilder::with_id("kuro-tray")
        .icon(icon)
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
                    crate::macos_window::clear_status_item_highlight();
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
                        let next_vis = !is_pet_visible(app);
                        if next_vis {
                            let updated = {
                                let mut s = state.settings.lock().unwrap();
                                if s.obs_hide_pet || s.live_hide_pet {
                                    s.obs_hide_pet = false;
                                    s.live_hide_pet = false;
                                    Some(s.clone())
                                } else {
                                    None
                                }
                            };
                            if let Some(updated) = updated {
                                crate::config::save_settings(&updated);
                                let _ = app.emit("kuro-settings", updated);
                            }
                        }
                        set_pet_visible(app, next_vis);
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
