//! K131: is music playing, and when does it start? The system tells of each change, so nothing polls; no permission is
//! needed.
//! - macOS 14.2+: a music app or a browser that puts out sound (CoreAudio's process list); older: never. A video in a
//!   browser counts, and so does sound at volume 0.
//! - Windows 10 1809+: a media session that is playing, the ones in the taskbar's media controls.

use super::steady::{follow, Changed, Watched};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

static PLAYING: AtomicBool = AtomicBool::new(false);

/// Not during a call: a browser on a call puts out sound too.
#[tauri::command(async)]
pub fn music_playing() -> bool {
    PLAYING.load(Ordering::Relaxed) && !super::call_detect::mic_in_use()
}

/// Sound counts after this long, so an app's notification does not; silence after the other, so the gap between two songs
/// is no new start.
const ON_AFTER: Duration = Duration::from_secs(3);
const OFF_AFTER: Duration = Duration::from_secs(5);

/// Emits `kuro-music-started`. Music that plays as the app opens is no start.
pub fn start_music_watcher(app: AppHandle) {
    std::thread::spawn(move || {
        let (tx, rx) = channel();
        let Some(mut source) = Source::new(tx) else { return };
        source.watch_new();
        let on = source.on();
        PLAYING.store(on, Ordering::Relaxed);
        follow(on, ON_AFTER, OFF_AFTER, &rx, &mut source, |on| {
            PLAYING.store(on, Ordering::Relaxed);
            if on && !super::call_detect::mic_in_use() {
                let _ = app.emit("kuro-music-started", ());
            }
        });
    });
}

/// Bundle ids start with one of these, in lower case: music apps, then browsers, whose sound comes from a helper process
/// (Safari's from WebKit's).
#[cfg(any(target_os = "macos", test))]
const PLAYERS: [&str; 19] = [
    "com.apple.music", "com.spotify.client", "com.tidal.desktop", "com.deezer.", "com.github.th-ch.youtube-music", "org.videolan.vlc",
    "com.apple.webkit.gpu", "com.apple.safari", "com.google.chrome", "org.chromium.chromium", "org.mozilla.", "com.microsoft.edgemac",
    "com.brave.browser", "company.thebrowser.", "com.vivaldi.vivaldi", "com.operasoftware.", "app.zen-browser.", "com.duckduckgo.macos.browser",
    "com.kagi.kagimacos",
];

#[cfg(any(target_os = "macos", test))]
fn is_player(bundle_id: &str) -> bool {
    let id = bundle_id.to_ascii_lowercase();
    PLAYERS.iter().any(|p| id.starts_with(p))
}

#[cfg(target_os = "macos")]
struct Source(super::core_audio::Processes);

#[cfg(target_os = "macos")]
impl Source {
    /// None before macOS 14.2.
    fn new(tx: Sender<Changed>) -> Option<Source> {
        super::core_audio::Processes::new(tx).map(Source)
    }
}

#[cfg(target_os = "macos")]
impl Watched for Source {
    fn watch_new(&mut self) {
        self.0.watch_new();
    }

    fn on(&self) -> bool {
        use super::core_audio::{cc, flag, string};
        // kAudioProcessPropertyIsRunningOutput, kAudioProcessPropertyBundleID.
        self.0.known.iter().any(|&p| flag(p, cc(b"piro")) && string(p, cc(b"pbid")).is_some_and(|id| is_player(&id)))
    }
}

#[cfg(windows)]
use windows::{
    Foundation::{EventRegistrationToken, TypedEventHandler},
    Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    },
};

#[cfg(windows)]
struct Source {
    tx: Sender<Changed>,
    manager: Manager,
    /// Listened to; a session's events stop when it is dropped.
    sessions: Vec<(Session, EventRegistrationToken)>,
}

#[cfg(windows)]
impl Source {
    fn new(tx: Sender<Changed>) -> Option<Source> {
        let manager = Manager::RequestAsync().and_then(|r| r.get()).ok()?;
        let apps = tx.clone();
        let changed = TypedEventHandler::new(move |_, _| {
            let _ = apps.send(Changed::List);
            Ok(())
        });
        manager.SessionsChanged(&changed).ok()?;
        Some(Source { tx, manager, sessions: Vec::new() })
    }
}

#[cfg(windows)]
impl Watched for Source {
    fn watch_new(&mut self) {
        for (s, token) in self.sessions.drain(..) {
            let _ = s.RemovePlaybackInfoChanged(token);
        }
        let Ok(sessions) = self.manager.GetSessions() else { return };
        for s in sessions {
            let state = self.tx.clone();
            let changed = TypedEventHandler::new(move |_, _| {
                let _ = state.send(Changed::State);
                Ok(())
            });
            if let Ok(token) = s.PlaybackInfoChanged(&changed) {
                self.sessions.push((s, token));
            }
        }
    }

    fn on(&self) -> bool {
        self.sessions.iter().any(|(s, _)| s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|p| p == Status::Playing))
    }
}

#[cfg(test)]
mod tests {
    use super::is_player;

    #[test]
    fn music_apps_and_browsers_are_players() {
        for id in ["com.apple.Music", "com.spotify.client", "com.google.Chrome.helper", "com.apple.WebKit.GPU", "company.thebrowser.Browser.helper"] {
            assert!(is_player(id), "{id}");
        }
        for id in ["", "com.tienvu.cat", "us.zoom.xos", "com.apple.controlcenter", "systemsoundserverd"] {
            assert!(!is_player(id), "{id}");
        }
    }
}
