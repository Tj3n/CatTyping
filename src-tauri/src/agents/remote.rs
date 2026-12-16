//! Reverse SSH tunnels that let AI agents on other machines (for example over Tailscale) report
//! to this CatTyping. For each configured `user@host` CatTyping runs
//! `ssh -N -R 127.0.0.1:27422:127.0.0.1:27421 user@host` with its own key and keeps it up across
//! restarts, network changes and sleep. Agents on that host POST hook JSON to
//! `127.0.0.1:27422`, which arrives at the hook-only listener in `mcp/http.rs`; `/mcp` is not
//! reachable through the tunnel. The remote side should pin the key with
//! [`authorized_keys_line`] so it can open nothing but that one forward.

use crate::config::RemoteAgentHost;
use serde::Serialize;
use std::collections::HashMap;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};
use tauri::{AppHandle, Emitter};

/// Hook-only listener on this machine (see `mcp/http.rs`).
pub const LOCAL_HOOK_PORT: u16 = 27421;
/// Loopback port the tunnel opens on each remote machine; agents there POST to it.
pub const REMOTE_HOOK_PORT: u16 = 27422;
const MAX_HOSTS: usize = 8;
/// Waits between automatic reconnects after a working tunnel dropped, in seconds; the last
/// one repeats for as long as the host stays unreachable.
const BACKOFF_SECS: [u64; 5] = [2, 5, 15, 30, 60];
/// How often an offline tunnel checks whether the network is back.
const NETWORK_POLL: Duration = Duration::from_secs(2);
/// A tunnel that stays up this long counts as connected.
const CONNECTED_AFTER: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TunnelStatus {
    pub target: String,
    /// "connecting" | "connected" | "retrying" (automatic reconnect) | "failed" (waits for
    /// [`retry`]) | "off"
    pub state: &'static str,
    pub error: Option<String>,
}

struct Tunnel {
    stop: AtomicBool,
    child: Mutex<Option<Child>>,
    status: Mutex<TunnelStatus>,
}

static TUNNELS: OnceLock<Mutex<HashMap<String, Arc<Tunnel>>>> = OnceLock::new();
static APP: OnceLock<AppHandle> = OnceLock::new();

fn tunnels() -> &'static Mutex<HashMap<String, Arc<Tunnel>>> {
    TUNNELS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// `user@host` or `user@host:port`, or a bare host / `~/.ssh/config` alias. Only characters
/// that cannot start an ssh option or a shell construct are allowed.
pub fn is_valid_target(target: &str) -> bool {
    if target.is_empty() || target.len() > 255 || target.starts_with('-') {
        return false;
    }
    if !target
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '@' | ':'))
    {
        return false;
    }
    if target.matches('@').count() > 1 {
        return false;
    }
    let (user, host_port) = target.rsplit_once('@').unwrap_or(("x", target));
    if user.is_empty() || user.starts_with('-') {
        return false;
    }
    match host_port.split_once(':') {
        Some((host, port)) => {
            !host.is_empty() && !host.starts_with('-') && port.parse::<u16>().is_ok_and(|p| p > 0)
        }
        None => !host_port.is_empty() && !host_port.starts_with('-'),
    }
}

/// Drops invalid and duplicate targets and caps the list.
pub fn normalize_hosts(hosts: &mut Vec<RemoteAgentHost>) {
    let mut seen = std::collections::HashSet::new();
    hosts.retain_mut(|h| {
        h.target = h.target.trim().to_string();
        h.name = h
            .name
            .as_deref()
            .map(|n| n.chars().filter(|c| !c.is_control()).take(24).collect::<String>())
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty());
        is_valid_target(&h.target) && seen.insert(h.target.to_ascii_lowercase())
    });
    hosts.truncate(MAX_HOSTS);
}

/// Splits `user@host:port` into the ssh destination and an optional `-p` port.
fn destination(target: &str) -> (String, Option<u16>) {
    let (user, host_port) = match target.rsplit_once('@') {
        Some((u, hp)) => (Some(u), hp),
        None => (None, target),
    };
    let (host, port) = match host_port.split_once(':') {
        Some((h, p)) => (h, p.parse().ok()),
        None => (host_port, None),
    };
    let dest = match user {
        Some(u) => format!("{u}@{host}"),
        None => host.to_string(),
    };
    (dest, port)
}

/// Short machine name for bubble labels: `me@mac-mini.tail1234.ts.net` -> `mac-mini`;
/// an IP address is kept whole.
pub fn machine_label(target: &str) -> String {
    let (dest, _) = destination(target);
    let host = dest.rsplit_once('@').map(|(_, h)| h).unwrap_or(&dest);
    if host.parse::<std::net::IpAddr>().is_ok() {
        return host.to_string();
    }
    host.split('.').next().unwrap_or(host).chars().take(20).collect()
}

fn backoff(attempt: usize) -> Duration {
    Duration::from_secs(BACKOFF_SECS[attempt.min(BACKOFF_SECS.len() - 1)])
}

fn remote_dir() -> PathBuf {
    crate::config::app_data_dir().join("remote")
}

fn key_path() -> PathBuf {
    remote_dir().join("tunnel_ed25519")
}

fn ssh_program(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        format!("/usr/bin/{name}")
    }
}

fn quiet(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

/// Creates the dedicated tunnel key on first use; returns the public key line.
fn ensure_key() -> Result<String, String> {
    let key = key_path();
    let public = key.with_extension("pub");
    if !public.is_file() {
        std::fs::create_dir_all(remote_dir()).map_err(|e| e.to_string())?;
        let out = quiet(
            Command::new(ssh_program("ssh-keygen"))
                .args(["-q", "-t", "ed25519", "-N", "", "-C", "cat-tunnel", "-f"])
                .arg(&key),
        )
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("ssh-keygen: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
    }
    std::fs::read_to_string(&public)
        .map(|s| s.trim().to_string())
        .map_err(|e| e.to_string())
}

fn restricted_key_line(public_key: &str) -> String {
    format!(
        "restrict,port-forwarding,permitlisten=\"127.0.0.1:{REMOTE_HOOK_PORT}\",permitopen=\"127.0.0.1:1\",command=\"/usr/bin/false\" {public_key}"
    )
}

/// The line to append to `~/.ssh/authorized_keys` on each agent machine: the key may open
/// only the `127.0.0.1:27422` reverse forward, with no shell or command. OpenSSH has no
/// "remote forwards only" key option, so local forwards are pinned to `127.0.0.1:1`, where
/// nothing listens (`permitopen="none"` is rejected as a bad key option).
pub fn authorized_keys_line() -> Result<String, String> {
    ensure_key().map(|k| restricted_key_line(&k))
}

/// Shell command that adds the restricted key line on an agent machine (run there, e.g. after
/// `ssh user@host`). `printf '\n%s\n'` keeps it off the end of a last line without a newline;
/// the line has no single quote, so single-quoting it is safe.
pub fn install_command() -> Result<String, String> {
    install_command_for(&authorized_keys_line()?)
}

fn install_command_for(line: &str) -> Result<String, String> {
    if line.contains('\'') {
        return Err("unexpected quote in key line".to_string());
    }
    Ok(format!(
        "mkdir -p ~/.ssh && chmod 700 ~/.ssh && printf '\\n%s\\n' '{line}' >> ~/.ssh/authorized_keys && chmod 600 ~/.ssh/authorized_keys"
    ))
}

/// Claude Code hook settings (pure JSON, to merge into `~/.claude/settings.json`) for an agent
/// machine: every event is POSTed through the tunnel. `|| true` and the 2 s limit keep the
/// agent unaffected while the tunnel is down.
pub fn hook_setup_snippet(target: &str) -> String {
    // The pet maps this machine label to the name set in the menu, so renaming needs no re-paste.
    let source = machine_label(target);
    let command = format!(
        "curl -s -m 2 -X POST -H 'Content-Type: application/json' --data-binary @- 'http://127.0.0.1:{REMOTE_HOOK_PORT}/hook?source={source}' >/dev/null || true"
    );
    let handler = serde_json::json!([{ "hooks": [{ "type": "command", "command": command, "timeout": 3 }] }]);
    let with_matcher =
        serde_json::json!([{ "matcher": ".*", "hooks": [{ "type": "command", "command": command, "timeout": 3 }] }]);
    let hooks = serde_json::json!({
        "hooks": {
            "UserPromptSubmit": handler,
            "PreToolUse": with_matcher,
            "PostToolUse": with_matcher,
            "PostToolUseFailure": with_matcher,
            "PermissionRequest": handler,
            "Stop": handler,
            "SessionEnd": handler,
        }
    });
    serde_json::to_string_pretty(&hooks).unwrap_or_default()
}

/// Online Tailscale peers (MagicDNS names), for the menu's suggestions. Empty without Tailscale.
pub fn tailscale_peers() -> Vec<String> {
    let candidates: &[&str] = if cfg!(windows) {
        &[r"C:\Program Files\Tailscale\tailscale.exe", "tailscale.exe"]
    } else {
        &[
            "/opt/homebrew/bin/tailscale",
            "/usr/local/bin/tailscale",
            "/Applications/Tailscale.app/Contents/MacOS/Tailscale",
        ]
    };
    for bin in candidates {
        let Ok(out) = quiet(Command::new(bin).args(["status", "--json"]))
            .stdin(Stdio::null())
            .output()
        else {
            continue;
        };
        if !out.status.success() {
            continue;
        }
        let Ok(json) = serde_json::from_slice::<serde_json::Value>(&out.stdout) else {
            continue;
        };
        let mut peers: Vec<String> = json
            .get("Peer")
            .and_then(|p| p.as_object())
            .map(|m| {
                m.values()
                    .filter(|p| p.get("Online").and_then(|o| o.as_bool()).unwrap_or(false))
                    .filter_map(|p| p.get("DNSName").and_then(|d| d.as_str()))
                    .map(|d| d.trim_end_matches('.').to_string())
                    .filter(|d| !d.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        peers.sort();
        return peers;
    }
    Vec::new()
}

pub fn init(app: AppHandle) {
    let _ = APP.set(app);
    reap_orphaned_tunnels();
}

/// PIDs in `ps -axo pid=,ppid=,command=` output that are tunnel ssh processes left behind by a
/// CatTyping that died without cleanup (force quit, crash): orphans (parent 1) using our key.
#[cfg(any(unix, test))]
fn orphan_tunnel_pids(ps_output: &str, key: &str) -> Vec<u32> {
    ps_output
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let pid = fields.next()?.parse().ok()?;
            let ppid = fields.next()?;
            let command = fields.collect::<Vec<_>>().join(" ");
            (ppid == "1" && command.starts_with("/usr/bin/ssh ") && command.contains(key)).then_some(pid)
        })
        .collect()
}

/// An orphaned tunnel keeps the remote port, so the new tunnel would fail with "Address
/// already in use" until it dies; clear them at startup.
fn reap_orphaned_tunnels() {
    #[cfg(unix)]
    {
        let Ok(out) = Command::new("/bin/ps").args(["-axo", "pid=,ppid=,command="]).output() else {
            return;
        };
        let key = key_path().display().to_string();
        for pid in orphan_tunnel_pids(&String::from_utf8_lossy(&out.stdout), &key) {
            let _ = Command::new("/bin/kill").arg(pid.to_string()).status();
        }
    }
}

pub fn statuses() -> Vec<TunnelStatus> {
    let map = tunnels().lock().unwrap();
    let mut out: Vec<TunnelStatus> = map.values().map(|t| t.status.lock().unwrap().clone()).collect();
    out.sort_by(|a, b| a.target.cmp(&b.target));
    out
}

fn publish() {
    if let Some(app) = APP.get() {
        let _ = app.emit("kuro-remote-status", statuses());
    }
}

fn set_status(tunnel: &Tunnel, state: &'static str, error: Option<String>) {
    {
        let mut st = tunnel.status.lock().unwrap();
        if st.state == state && st.error == error {
            return;
        }
        st.state = state;
        st.error = error;
    }
    publish();
}

/// Starts tunnels for the enabled hosts and stops the rest. Tunnels run only while the
/// MCP/hook server is on; the hook-only listener follows the same rule.
pub fn sync(hosts: &[RemoteAgentHost], mcp_enabled: bool) {
    let wanted: Vec<String> = if mcp_enabled {
        hosts
            .iter()
            .filter(|h| h.enabled && is_valid_target(&h.target))
            .map(|h| h.target.clone())
            .collect()
    } else {
        Vec::new()
    };
    crate::agents::mcp::set_remote_hook_wanted(!wanted.is_empty());
    {
        let mut map = tunnels().lock().unwrap();
        map.retain(|target, tunnel| {
            let keep = wanted.contains(target);
            if !keep {
                stop_tunnel(tunnel);
            }
            keep
        });
        for target in wanted {
            map.entry(target.clone()).or_insert_with(|| {
                let tunnel = Arc::new(Tunnel {
                    stop: AtomicBool::new(false),
                    child: Mutex::new(None),
                    status: Mutex::new(TunnelStatus {
                        target: target.clone(),
                        state: "connecting",
                        error: None,
                    }),
                });
                let worker = tunnel.clone();
                std::thread::spawn(move || run_tunnel(&target, &worker));
                tunnel
            });
        }
    }
    publish();
}

fn stop_tunnel(tunnel: &Tunnel) {
    tunnel.stop.store(true, Ordering::Release);
    if let Some(mut child) = tunnel.child.lock().unwrap().take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Restarts a tunnel that stopped with "failed" (the menu's Retry button).
pub fn retry(target: &str) {
    let map = tunnels().lock().unwrap();
    let Some(tunnel) = map.get(target) else {
        return;
    };
    if tunnel.status.lock().unwrap().state != "failed" {
        return;
    }
    tunnel.stop.store(false, Ordering::Release);
    {
        let mut st = tunnel.status.lock().unwrap();
        st.state = "connecting";
        st.error = None;
    }
    let worker = tunnel.clone();
    let target = target.to_string();
    std::thread::spawn(move || run_tunnel(&target, &worker));
    drop(map);
    publish();
}

/// Kills every ssh child; called when the app exits so no tunnel outlives it.
pub fn stop_all() {
    let mut map = tunnels().lock().unwrap();
    for tunnel in map.values() {
        stop_tunnel(tunnel);
    }
    map.clear();
}

fn spawn_ssh(target: &str) -> std::io::Result<Child> {
    let (dest, port) = destination(target);
    let dir = remote_dir();
    let mut cmd = Command::new(ssh_program("ssh"));
    cmd.args(["-N", "-T", "-F", "none"]);
    for opt in [
        "BatchMode=yes",
        "ExitOnForwardFailure=yes",
        "ServerAliveInterval=15",
        "ServerAliveCountMax=3",
        "ConnectTimeout=10",
        "IdentitiesOnly=yes",
        "StrictHostKeyChecking=accept-new",
    ] {
        cmd.args(["-o", opt]);
    }
    // Quoted: ssh splits this option on spaces, and the app data dir is "Application Support".
    cmd.arg("-o")
        .arg(format!("UserKnownHostsFile=\"{}\"", dir.join("known_hosts").display()));
    cmd.arg("-i").arg(key_path());
    if let Some(p) = port {
        cmd.args(["-p", &p.to_string()]);
    }
    cmd.arg("-R")
        .arg(format!("127.0.0.1:{REMOTE_HOOK_PORT}:127.0.0.1:{LOCAL_HOOK_PORT}"));
    cmd.arg("--").arg(dest);
    quiet(&mut cmd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
}

fn last_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .rfind(|l| !l.is_empty())
        .map(|l| l.chars().take(140).collect())
}

/// Sleeps in short steps; returns false when the tunnel was stopped meanwhile.
fn wait_unless_stopped(tunnel: &Tunnel, total: Duration) -> bool {
    let until = Instant::now() + total;
    while Instant::now() < until {
        if tunnel.stop.load(Ordering::Acquire) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    !tunnel.stop.load(Ordering::Acquire)
}

/// Errors that retrying cannot fix: the user has to act (add the key, free the port on the
/// remote), then press Retry. A name that does not resolve is left out: offline it is the
/// network, and a typo never connects, which fails anyway. Not "ssh: " either: ssh starts
/// every connect error with it.
fn is_fatal(error: &str) -> bool {
    [
        "Permission denied",
        "Host key verification failed",
        "REMOTE HOST IDENTIFICATION HAS CHANGED",
        "remote port forwarding failed",
        "Bad configuration",
    ]
    .iter()
    .any(|p| error.contains(p))
}

/// True when this machine has a route out. Connecting a UDP socket only looks up the route;
/// it sends nothing.
fn network_up() -> bool {
    let route = |bind: &str, to: &str| {
        std::net::UdpSocket::bind(bind).and_then(|s| s.connect(to)).is_ok()
    };
    route("0.0.0.0:0", "1.1.1.1:53") || route("[::]:0", "[2606:4700:4700::1111]:53")
}

/// Polls until the network is back; returns false when the tunnel was stopped meanwhile.
fn wait_for_network(tunnel: &Tunnel) -> bool {
    while !network_up() {
        if !wait_unless_stopped(tunnel, NETWORK_POLL) {
            return false;
        }
    }
    !tunnel.stop.load(Ordering::Acquire)
}

#[derive(Debug, PartialEq)]
enum NextStep {
    /// Reconnect after this wait.
    Retry(Duration),
    /// Reconnect as soon as the network is back.
    WaitForNetwork,
    /// Stop and show Retry to the user.
    Fail,
}

/// What to do after the ssh process ended. Offline, wait for the network and reconnect when it
/// is back. Online, a tunnel that was up and then dropped (network change, remote restart)
/// keeps reconnecting with backoff; a failure before it ever came up, or one that retrying
/// cannot fix, waits for the user. Waking from sleep reconnects at once.
fn next_step(error: &str, woke: bool, ever_connected: bool, online: bool, attempt: usize) -> NextStep {
    if !online {
        return NextStep::WaitForNetwork;
    }
    if woke {
        return NextStep::Retry(Duration::ZERO);
    }
    if is_fatal(error) || !ever_connected {
        return NextStep::Fail;
    }
    NextStep::Retry(backoff(attempt))
}

fn run_tunnel(target: &str, tunnel: &Tunnel) {
    // Reconnects since the tunnel was last up; reset when it comes up again.
    let mut attempt = 0usize;
    let mut ever_connected = false;
    while !tunnel.stop.load(Ordering::Acquire) {
        if let Err(e) = ensure_key() {
            set_status(tunnel, "failed", Some(format!("key: {e}")));
            return;
        }
        set_status(tunnel, if ever_connected { "retrying" } else { "connecting" }, None);
        let child = match spawn_ssh(target) {
            Ok(c) => c,
            Err(e) => {
                set_status(tunnel, "failed", Some(format!("ssh: {e}")));
                return;
            }
        };
        *tunnel.child.lock().unwrap() = Some(child);
        let started = Instant::now();
        let mut last_wall = SystemTime::now();
        let mut connected = false;
        let mut woke = false;
        let error = loop {
            std::thread::sleep(Duration::from_millis(500));
            if tunnel.stop.load(Ordering::Acquire) {
                break String::new();
            }
            // A wall-clock jump means the Mac slept: the old connection is dead, start over now.
            let wall = SystemTime::now();
            if wall
                .duration_since(last_wall)
                .is_ok_and(|d| d > Duration::from_secs(10))
            {
                woke = true;
                if let Some(mut c) = tunnel.child.lock().unwrap().take() {
                    let _ = c.kill();
                    let _ = c.wait();
                }
                break "woke from sleep".to_string();
            }
            last_wall = wall;
            let mut guard = tunnel.child.lock().unwrap();
            let Some(child) = guard.as_mut() else {
                break String::new();
            };
            match child.try_wait() {
                Ok(Some(status)) => {
                    let mut stderr = String::new();
                    if let Some(mut pipe) = child.stderr.take() {
                        let _ = pipe.read_to_string(&mut stderr);
                    }
                    guard.take();
                    break last_line(&stderr).unwrap_or_else(|| format!("ssh exited ({status})"));
                }
                Ok(None) => {
                    if !connected && started.elapsed() >= CONNECTED_AFTER {
                        connected = true;
                        ever_connected = true;
                        attempt = 0;
                        drop(guard);
                        set_status(tunnel, "connected", None);
                    }
                }
                Err(e) => break e.to_string(),
            }
        };
        if tunnel.stop.load(Ordering::Acquire) {
            break;
        }
        match next_step(&error, woke, ever_connected, network_up(), attempt) {
            NextStep::Fail => {
                set_status(tunnel, "failed", Some(error));
                return;
            }
            NextStep::WaitForNetwork => {
                set_status(tunnel, "retrying", Some(error));
                if !wait_for_network(tunnel) {
                    break;
                }
                attempt = 0;
            }
            NextStep::Retry(wait) => {
                set_status(tunnel, "retrying", Some(error));
                if !wait_unless_stopped(tunnel, wait) {
                    break;
                }
                if !woke {
                    attempt += 1;
                }
            }
        }
    }
    set_status(tunnel, "off", None);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_reject_option_and_shell_injection() {
        for ok in ["me@mac-mini", "me@mac-mini.tail1234.ts.net", "me@100.64.0.7:2222", "mini"] {
            assert!(is_valid_target(ok), "{ok}");
        }
        for bad in [
            "",
            "-oProxyCommand=evil",
            "me@-oProxyCommand=evil",
            "me@host;rm",
            "me@host foo",
            "a@b@c",
            "me@host:0",
            "me@host:99999",
            "@host",
            "me@",
            "me@host:",
        ] {
            assert!(!is_valid_target(bad), "{bad}");
        }
    }

    #[test]
    fn destination_splits_port_and_label_uses_short_host() {
        assert_eq!(destination("me@host.ts.net:2222"), ("me@host.ts.net".to_string(), Some(2222)));
        assert_eq!(destination("mini"), ("mini".to_string(), None));
        assert_eq!(machine_label("me@mac-mini.tail1234.ts.net"), "mac-mini");
        assert_eq!(machine_label("me@100.64.0.7:2222"), "100.64.0.7");
        assert!(serde_json::from_str::<serde_json::Value>(&hook_setup_snippet("me@mini")).is_ok());
    }

    #[test]
    fn normalize_drops_invalid_and_duplicates() {
        let host = |t: &str| RemoteAgentHost { target: t.to_string(), enabled: true, name: Some("  Mini\n ".to_string()) };
        let mut hosts = vec![host(" me@a "), host("ME@A"), host("-x"), host("me@b")];
        normalize_hosts(&mut hosts);
        let targets: Vec<&str> = hosts.iter().map(|h| h.target.as_str()).collect();
        assert_eq!(targets, ["me@a", "me@b"]);
        assert_eq!(hosts[0].name.as_deref(), Some("Mini"));
    }

    #[test]
    fn only_orphaned_tunnels_with_our_key_are_reaped() {
        let key = "/Users/me/Library/Application Support/kuro-cat-pet/remote/tunnel_ed25519";
        let ps = format!(
            "  101     1 /usr/bin/ssh -N -T -F none -i {key} -R 127.0.0.1:27422:127.0.0.1:27421 -- me@mini\n\
               102   500 /usr/bin/ssh -N -T -F none -i {key} -- me@mini\n\
               103     1 /usr/bin/ssh -N me@mini\n\
               104     1 /usr/sbin/sshd -D\n"
        );
        assert_eq!(orphan_tunnel_pids(&ps, key), vec![101]);
    }

    #[test]
    fn install_command_appends_the_quoted_key_line() {
        let line = restricted_key_line("ssh-ed25519 AAAA cat-tunnel");
        let cmd = install_command_for(&line).unwrap();
        assert_eq!(
            cmd,
            format!("mkdir -p ~/.ssh && chmod 700 ~/.ssh && printf '\\n%s\\n' '{line}' >> ~/.ssh/authorized_keys && chmod 600 ~/.ssh/authorized_keys")
        );
        assert!(install_command_for("evil' ; rm -rf ~ ; '").is_err());
    }

    #[test]
    fn only_a_dropped_working_tunnel_reconnects_by_itself() {
        let denied = "me@mini: Permission denied (publickey,password,keyboard-interactive).";
        // ssh prefixes its own connect errors with "ssh: "; they are not fatal.
        let timed_out = "ssh: connect to host mini port 22: Operation timed out";
        let unresolved = "ssh: Could not resolve hostname mini: nodename nor servname provided, or not known";
        // Never came up while online: wait for the user, whatever the error.
        assert_eq!(next_step(timed_out, false, false, true, 0), NextStep::Fail);
        assert_eq!(next_step(unresolved, false, false, true, 0), NextStep::Fail);
        // Fatal errors never auto-retry, even after it worked before.
        assert_eq!(next_step(denied, false, true, true, 0), NextStep::Fail);
        // A working tunnel that dropped keeps reconnecting with backoff; a name that resolved
        // before is a network problem, not a typo.
        assert_eq!(next_step(timed_out, false, true, true, 0), NextStep::Retry(Duration::from_secs(2)));
        assert_eq!(next_step(unresolved, false, true, true, 1), NextStep::Retry(Duration::from_secs(5)));
        assert_eq!(next_step(timed_out, false, true, true, 50), NextStep::Retry(Duration::from_secs(60)));
        // Offline: wait for the network, even before the first connect.
        assert_eq!(next_step(unresolved, false, false, false, 0), NextStep::WaitForNetwork);
        assert_eq!(next_step(timed_out, false, true, false, 7), NextStep::WaitForNetwork);
        // Waking from sleep reconnects at once.
        assert_eq!(next_step("woke from sleep", true, true, true, 3), NextStep::Retry(Duration::ZERO));
        assert_eq!(next_step("woke from sleep", true, false, true, 0), NextStep::Retry(Duration::ZERO));
    }

    #[test]
    fn backoff_grows_then_holds() {
        assert_eq!(backoff(0), Duration::from_secs(2));
        assert_eq!(backoff(4), Duration::from_secs(60));
        assert_eq!(backoff(50), Duration::from_secs(60));
    }

    #[test]
    fn key_line_allows_only_the_hook_forward() {
        let line = restricted_key_line("ssh-ed25519 AAAA cat-tunnel");
        assert!(line.starts_with("restrict,port-forwarding,permitlisten=\"127.0.0.1:27422\","));
        assert!(line.contains("permitopen=\"127.0.0.1:1\"") && line.contains("command=\"/usr/bin/false\""));
    }
}
