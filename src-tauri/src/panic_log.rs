//! Release builds use `panic = "abort"`, so a panic ends the process before anything is shown or
//! saved. This hook appends what panicked, and where, to `crash.log` in the app data folder first.

use std::path::{Path, PathBuf};

/// The log starts over once it would grow past this, so repeated crashes cannot fill the disk.
const MAX_LOG_BYTES: u64 = 64 * 1024;

pub fn crash_log_path() -> PathBuf {
    crate::config::app_data_dir().join("crash.log")
}

/// Installs the hook for the whole process; the previous hook (stderr message) still runs after it.
pub fn install_panic_hook() {
    install_panic_hook_at(crash_log_path());
}

fn install_panic_hook_at(path: PathBuf) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        let message = info.payload_as_str().unwrap_or("(non-string panic payload)");
        let location = info.location().map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()));
        let unix_secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let report = format_panic_report(thread.name().unwrap_or("unnamed"), message, location.as_deref(), unix_secs);
        let _ = append_bounded(&path, &report, MAX_LOG_BYTES);
        previous(info);
    }));
}

fn format_panic_report(thread: &str, message: &str, location: Option<&str>, unix_secs: u64) -> String {
    format!(
        "[{unix_secs}] v{} panic in thread '{thread}' at {}: {message}\n",
        env!("CARGO_PKG_VERSION"),
        location.unwrap_or("unknown location"),
    )
}

fn append_bounded(path: &Path, text: &str, max_bytes: u64) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let len = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let start_over = len + text.len() as u64 > max_bytes;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(!start_over)
        .truncate(start_over)
        .open(path)?;
    file.write_all(text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_log(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kurocat-panic-log-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("crash.log")
    }

    #[test]
    fn panic_report_names_thread_message_and_location() {
        let r = format_panic_report("input-hook", "index out of bounds", Some("src/gamepad.rs:10:5"), 1700000000);
        assert_eq!(
            r,
            format!(
                "[1700000000] v{} panic in thread 'input-hook' at src/gamepad.rs:10:5: index out of bounds\n",
                env!("CARGO_PKG_VERSION")
            )
        );
    }

    #[test]
    fn append_bounded_appends_until_full_then_starts_over() {
        let path = temp_log("bounded");
        append_bounded(&path, "first\n", 16).unwrap();
        append_bounded(&path, "second\n", 16).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "first\nsecond\n");
        append_bounded(&path, "third\n", 16).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "third\n");
    }

    #[test]
    fn installed_hook_writes_the_panic_to_the_log() {
        let path = temp_log("hook");
        install_panic_hook_at(path.clone());
        let result = std::thread::Builder::new()
            .name("panicky".into())
            .spawn(|| panic!("boom {}", 42))
            .unwrap()
            .join();
        let _ = std::panic::take_hook();
        assert!(result.is_err());
        let log = std::fs::read_to_string(&path).unwrap();
        // The path is relative to the workspace root (src-tauri/src/... since K54), with backslashes on Windows.
        assert!(log.contains("panic in thread 'panicky' at ") && log.replace('\\', "/").contains("src/panic_log.rs:"), "{log}");
        assert!(log.ends_with(": boom 42\n"), "{log}");
    }
}
