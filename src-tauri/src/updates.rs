//! K66: what the menu's footer does about a newer release: its page, and the signed in-app update.
use std::time::Duration;
use tauri::{async_runtime::Mutex, AppHandle};
use tauri_plugin_updater::UpdaterExt;

/// The address is fixed here, so the webview cannot open any other.
#[tauri::command]
pub(crate) fn open_latest_release() {
    open_page("https://github.com/Tj3n/CatTyping/releases/latest");
}

/// `url` in the user's browser.
pub(crate) fn open_page(url: &'static str) {
    #[cfg(target_os = "macos")]
    let mut cmd = std::process::Command::new("open");
    #[cfg(windows)]
    let mut cmd = std::process::Command::new("explorer.exe");
    cmd.arg(url);
    std::thread::spawn(move || cmd.status());
}

/// Downloads the latest release, checks its signature against the key in tauri.conf.json, installs it and restarts.
#[tauri::command]
pub(crate) async fn install_update(app: AppHandle) -> Result<(), String> {
    // The menu can be closed and opened again during a download: a second click waits for the first one's end.
    static ONE_AT_A_TIME: Mutex<()> = Mutex::const_new(());
    let _guard = ONE_AT_A_TIME.lock().await;
    let handle = app.clone();
    let update = app
        .updater_builder()
        .configure_client(|c| c.connect_timeout(Duration::from_secs(15)).read_timeout(Duration::from_secs(30)))
        // Windows: the installer takes over and this process ends without RunEvent::Exit.
        .on_before_exit(move || {
            crate::agents::remote::stop_all();
            handle.cleanup_before_exit();
            #[cfg(windows)]
            crate::windows_admin::win_let_children_outlive_us();
        })
        .build()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or("the latest release has no newer update")?;
    update.download_and_install(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
    crate::shutdown_pet_windows();
    app.request_restart();
    Ok(())
}
