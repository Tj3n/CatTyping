//! K82: lifetime activity totals in `stats.json`, next to the settings. They stay on this computer.
//! Only how often things happened: never which key, a text, a project, a session or a machine name.

use crate::agents::mcp::AgentCompanionEvent;
use crate::input::hook::InputEvent;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const SAVE_EVERY: Duration = Duration::from_secs(60);
/// Wheel events closer together than this are one scroll: a trackpad swipe sends dozens.
const SCROLL_GAP: Duration = Duration::from_millis(300);
/// Agent and hook names come from outside; past this many counters no new one is made.
const MAX_COUNTERS: usize = 500;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Totals {
    /// Epoch ms of the first count.
    since: u64,
    counts: BTreeMap<String, u64>,
}

struct Stats {
    totals: Totals,
    /// Read from disk. Before that nothing is written, so a `--mcp` process never saves.
    loaded: bool,
    dirty: bool,
    last_scroll: Option<Instant>,
    last_active_minute: u64,
    /// Agents that report a tool before its call: their report after it is not another call.
    tells_before: BTreeSet<String>,
}

static STATS: Mutex<Stats> = Mutex::new(Stats::new());

fn stats() -> MutexGuard<'static, Stats> {
    STATS.lock().unwrap_or_else(|e| e.into_inner())
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

impl Stats {
    const fn new() -> Stats {
        Stats {
            totals: Totals { since: 0, counts: BTreeMap::new() },
            loaded: false,
            dirty: false,
            last_scroll: None,
            last_active_minute: 0,
            tells_before: BTreeSet::new(),
        }
    }

    fn add(&mut self, key: &str) {
        let counts = &mut self.totals.counts;
        if let Some(n) = counts.get_mut(key) {
            *n += 1;
        } else if counts.len() < MAX_COUNTERS {
            counts.insert(key.to_string(), 1);
        } else {
            return;
        }
        self.dirty = true;
    }

    fn input(&mut self, ev: &InputEvent, now: Instant, minute: u64) {
        match ev {
            InputEvent::KeyDown { repeat: false, .. } => {
                self.add("user.keys.total");
                self.add(&format!("user.keys.hour.{:02}", crate::runtime::local_hour()));
            }
            InputEvent::MouseDown { button, .. } => {
                self.add("user.clicks.total");
                self.add(&format!("user.clicks.{button}"));
            }
            InputEvent::MouseWheel { .. } => {
                if self.last_scroll.replace(now).is_none_or(|t| now.duration_since(t) >= SCROLL_GAP) {
                    self.add("user.scrolls");
                }
            }
            InputEvent::MouseMove { .. } => {}
            _ => return,
        }
        if minute != self.last_active_minute {
            self.last_active_minute = minute;
            self.add("user.active_minutes");
        }
    }

    fn agent(&mut self, ev: &AgentCompanionEvent) {
        self.add("agent.total");
        let hook = ev.hook.as_deref().unwrap_or("direct").to_lowercase();
        self.add(&format!("agent.hook.{hook}"));
        match (&ev.status, &ev.action) {
            (Some(status), _) => self.add(&format!("agent.status.{status}")),
            (_, Some(action)) => self.add(&format!("agent.action.{action}")),
            _ => self.add("agent.bubble"),
        }
        // A remote agent's source is its machine's name.
        match &ev.source {
            _ if ev.remote == Some(true) => self.add("agent.source.remote"),
            Some(source) => self.add(&format!("agent.source.{}", source.to_lowercase())),
            None => {}
        }
        if let Some(tool) = ev.tool.as_deref().filter(|_| self.is_new_call(ev, &hook)) {
            self.add(&format!("agent.tool.{}", crate::agents::mcp::tool_group(tool)));
        }
    }

    /// Whether a report that names a tool is a new call of it. Claude and Codex report before and after the call;
    /// Cursor, Copilot and Antigravity only after; the OpenCode and DeepSeek plugins send a plain status.
    fn is_new_call(&mut self, ev: &AgentCompanionEvent, hook: &str) -> bool {
        let source = ev.source.as_deref().unwrap_or("");
        let starts = |names: &[&str]| names.iter().any(|p| hook.starts_with(p));
        if starts(&["pre", "before", "tool/call"]) {
            if self.tells_before.len() < MAX_COUNTERS {
                self.tells_before.insert(source.to_string());
            }
            return true;
        }
        match hook {
            "direct" => matches!(ev.status.as_deref(), Some("working" | "waiting")),
            _ => starts(&["post", "after"]) && !self.tells_before.contains(source),
        }
    }

    /// Puts the saved totals under what was counted since the app started.
    fn merge(&mut self, saved: Totals) {
        for (key, n) in saved.counts {
            *self.totals.counts.entry(key).or_default() += n;
        }
        self.totals.since = if saved.since == 0 { now_ms() } else { saved.since };
        self.loaded = true;
    }
}

fn path() -> PathBuf {
    crate::config::app_data_dir().join("stats.json")
}

/// The saved totals, none for a first run. A file that does not parse is kept as `stats.json.bad`.
fn read(path: &Path) -> std::io::Result<Totals> {
    let text = match std::fs::read(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Totals::default()),
        Err(e) => return Err(e),
    };
    serde_json::from_slice(&text).or_else(|_| {
        std::fs::rename(path, path.with_extension("json.bad"))?;
        Ok(Totals::default())
    })
}

fn write(path: &Path, totals: &Totals) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(totals)?)?;
    std::fs::rename(&tmp, path)
}

/// Adds one to a counter.
pub fn add(key: &str) {
    stats().add(key);
}

pub fn input(ev: &InputEvent) {
    stats().input(ev, Instant::now(), now_ms() / 60_000);
}

pub fn agent(ev: &AgentCompanionEvent) {
    stats().agent(ev);
}

/// A reminder's bubble closed: clicked, or missed. `id` only tells the ready-made ones apart.
pub fn reminder(id: &str, missed: bool) {
    let mut s = stats();
    s.add("reminder.total");
    s.add(if missed { "reminder.missed" } else { "reminder.clicked" });
    s.add(match id {
        "water" => "reminder.kind.water",
        "eyes" => "reminder.kind.eyes",
        _ => "reminder.kind.own",
    });
}

/// Loads the totals and saves them every minute while something changes.
pub fn start() {
    match read(&path()) {
        Ok(saved) => stats().merge(saved),
        Err(e) => {
            eprintln!("stats: cannot read {}: {e}; not counting into it", path().display());
            return;
        }
    }
    add("app.launches");
    std::thread::spawn(|| loop {
        std::thread::sleep(SAVE_EVERY);
        save();
    });
}

/// Writes the totals if they changed; also on quit.
pub fn save() {
    // One writer at a time: the timer and quitting share the temporary file.
    static WRITING: Mutex<()> = Mutex::new(());
    let _writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let totals = {
        let mut s = stats();
        if !s.loaded || !s.dirty {
            return;
        }
        s.dirty = false;
        s.totals.clone()
    };
    if let Err(e) = write(&path(), &totals) {
        eprintln!("stats: cannot save: {e}");
        stats().dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::mcp::parse_hook_payload;
    use serde_json::json;

    fn n(s: &Stats, key: &str) -> u64 {
        s.totals.counts.get(key).copied().unwrap_or(0)
    }

    #[test]
    fn counts_presses_scrolls_and_active_minutes_but_no_password_typing() {
        let mut s = Stats::new();
        let t = Instant::now();
        let key = |repeat| InputEvent::KeyDown { vk: 65, scan: 0, repeat };
        let wheel = InputEvent::MouseWheel { delta: 1, glass: 0, still: false };
        s.input(&InputEvent::PrivacyTyping, t, 7);
        assert!(s.totals.counts.is_empty());
        s.input(&key(false), t, 7);
        s.input(&key(true), t, 7);
        s.input(&InputEvent::KeyUp { vk: 65, scan: 0 }, t, 7);
        for ms in [0, 100, 200, 900] {
            s.input(&wheel, t + Duration::from_millis(ms), 8);
        }
        assert_eq!((n(&s, "user.keys.total"), n(&s, "user.scrolls"), n(&s, "user.active_minutes")), (1, 2, 2));
        let hours: u64 = s.totals.counts.iter().filter(|(k, _)| k.starts_with("user.keys.hour.")).map(|(_, n)| n).sum();
        assert_eq!(hours, 1);
        assert!(!s.totals.counts.keys().any(|k| k.contains("65")), "no key code in a counter's name");
    }

    #[test]
    fn counts_agent_reports_by_hook_status_source_and_tool_without_names() {
        let mut s = Stats::new();
        let hook = |v| parse_hook_payload(&v, Some("Claude"), None, None).unwrap();
        s.agent(&hook(json!({"hook_event_name": "PreToolUse", "tool_name": "Bash", "cwd": "/secret/project", "session_id": "secret"})));
        s.agent(&hook(json!({"hook_event_name": "PostToolUse", "tool_name": "Bash"})));
        s.agent(&hook(json!({"action": "happy"})));
        let mut remote = hook(json!({"hook_event_name": "Stop"}));
        (remote.remote, remote.source) = (Some(true), Some("secret-mac".into()));
        s.agent(&remote);
        for (key, want) in [
            ("agent.total", 4), ("agent.hook.pretooluse", 1), ("agent.hook.posttooluse", 1), ("agent.hook.stop", 1),
            ("agent.hook.direct", 1), ("agent.status.working", 2), ("agent.status.done", 1), ("agent.action.happy", 1),
            ("agent.source.claude", 3), ("agent.source.remote", 1), ("agent.tool.command", 1),
        ] {
            assert_eq!(n(&s, key), want, "{key}");
        }
        assert!(!s.totals.counts.keys().any(|k| k.contains("secret")));
    }

    #[test]
    fn counts_each_tool_call_once_whenever_the_agent_reports_it() {
        let mut s = Stats::new();
        let mut send = |source: &str, v| s.agent(&parse_hook_payload(&v, Some(source), None, None).unwrap());
        for tool in ["Bash", "Edit", "Read"] {
            send("Claude", json!({"hook_event_name": "PreToolUse", "tool_name": tool}));
            send("Claude", json!({"hook_event_name": "PostToolUse", "tool_name": tool}));
        }
        // Antigravity's PreInvocation names no tool, so its PostToolUse is still the only report of one.
        send("Antigravity", json!({"hookEventName": "PreInvocation"}));
        send("Antigravity", json!({"hookEventName": "PostToolUse", "toolCall": {"name": "run_command"}}));
        send("Cursor", json!({"hook_event_name": "postToolUse", "tool_name": "Read"}));
        send("OpenCode", json!({"status": "working", "tool": "edit"}));
        send("OpenCode", json!({"status": "thinking", "tool": "edit"}));
        let tool = |group: &str| n(&s, &format!("agent.tool.{group}"));
        assert_eq!((tool("command"), tool("edit"), tool("read")), (2, 2, 2));
    }

    #[test]
    fn totals_survive_a_restart_and_a_broken_file_is_kept() {
        let dir = std::env::temp_dir().join(format!("cat-stats-{}", std::process::id()));
        let file = dir.join("stats.json");
        let mut s = Stats::new();
        s.add("app.launches");
        s.merge(read(&file).unwrap());
        assert!(s.totals.since > 0);
        write(&file, &s.totals).unwrap();

        let mut again = Stats::new();
        again.add("app.launches");
        again.merge(read(&file).unwrap());
        assert_eq!(n(&again, "app.launches"), 2);
        assert_eq!(again.totals.since, s.totals.since);

        std::fs::write(&file, "{broken").unwrap();
        assert_eq!(read(&file).unwrap(), Totals::default());
        assert_eq!(std::fs::read_to_string(dir.join("stats.json.bad")).unwrap(), "{broken");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn names_from_outside_cannot_grow_the_file_without_end() {
        let mut s = Stats::new();
        for i in 0..MAX_COUNTERS + 50 {
            s.add(&format!("agent.source.{i}"));
        }
        s.add("agent.source.0");
        assert_eq!((s.totals.counts.len(), n(&s, "agent.source.0")), (MAX_COUNTERS, 2));
    }
}
