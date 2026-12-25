//! Debug builds: watches `tune.json` in the app's data folder and hands it to `cat_core::tune` on every save, so
//! the knobs of a new animation change without a rebuild. No file, no knobs.

use std::time::{Duration, SystemTime};

pub fn watch() {
    let path = crate::config::app_data_dir().join("tune.json");
    std::thread::spawn(move || {
        let mut seen: Option<SystemTime> = None;
        loop {
            let stamp = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
            if stamp != seen {
                seen = stamp;
                let text = stamp.and_then(|_| std::fs::read_to_string(&path).ok());
                match cat_core::tune::load(text.as_deref()) {
                    Ok(n) => eprintln!("[tune] {n} values from {}", path.display()),
                    Err(e) => eprintln!("[tune] {} not loaded: {e}", path.display()),
                }
            }
            std::thread::sleep(Duration::from_millis(300));
        }
    });
}
