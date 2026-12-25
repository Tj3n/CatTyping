//! `CatTyping --hook`: reads an agent's hook payload and hands it to the running app.

use super::hook_payload::parse_hook_payload_with_session;
use crate::config::load_settings;
use serde_json::{json, Value};
use std::io::{IsTerminal, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

pub(super) fn post_loopback_json(port: u16, path: &str, payload: &Value) -> bool {
    let actual_port = if port == 0 { 27420 } else { port };
    let addr = SocketAddr::from(([127, 0, 0, 1], actual_port));
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(200)) else {
        return false;
    };
    let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));
    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
    let body = payload.to_string();
    let req = format!(
        "POST {} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        path,
        actual_port,
        body.len(),
        body
    );
    if stream.write_all(req.as_bytes()).is_err() {
        return false;
    }
    let _ = stream.flush();
    let mut drain = [0u8; 256];
    let _ = stream.read(&mut drain);
    true
}

/// CLI entrypoint for `CatTyping --hook` used by Antigravity, Claude Code, WorkBuddy, and Codex hooks.
/// Never blocks, never slows down the AI host (<=250ms timeout), and always outputs `{}` on stdout.
pub fn run_hook_cli(args: &[String]) {
    let mut source_hint: Option<String> = None;
    let mut session_hint: Option<String> = None;
    let mut event_hint: Option<String> = None;
    let mut text_hint: Option<String> = None;
    let mut port_override: Option<u16> = None;
    let mut positional_json: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--hook" => {}
            "--source" if i + 1 < args.len() => {
                i += 1;
                source_hint = Some(args[i].clone());
            }
            "--session" if i + 1 < args.len() => {
                i += 1;
                session_hint = Some(args[i].clone());
            }
            "--event" | "--status" if i + 1 < args.len() => {
                i += 1;
                event_hint = Some(args[i].clone());
            }
            "--text" | "--message" if i + 1 < args.len() => {
                i += 1;
                text_hint = Some(args[i].clone());
            }
            "--port" if i + 1 < args.len() => {
                i += 1;
                port_override = args[i].parse::<u16>().ok();
            }
            other if other.trim_start().starts_with('{') => {
                positional_json = Some(other.to_string());
            }
            _ => {}
        }
        i += 1;
    }

    let raw_payload: Value = if let Some(pos) = positional_json {
        serde_json::from_str(&pos).unwrap_or_else(|_| json!({}))
    } else if event_hint.is_none() && !std::io::stdin().is_terminal() {
        let mut buf = Vec::new();
        let _ = std::io::stdin().take(512 * 1024).read_to_end(&mut buf);
        serde_json::from_slice(&buf).unwrap_or_else(|_| json!({}))
    } else {
        json!({})
    };

    let settings = load_settings();
    if settings.mcp_enabled {
        let port = port_override.unwrap_or(settings.mcp_port);
        if let Some(ev) = parse_hook_payload_with_session(
            &raw_payload,
            source_hint.as_deref(),
            session_hint.as_deref(),
            event_hint.as_deref(),
            text_hint.as_deref(),
        ) {
            if let Ok(val) = serde_json::to_value(&ev) {
                let _ = post_loopback_json(port, "/agent/event", &val);
            }
        }
    }

    let reply = crate::agents::companion_hooks::hook_cli_stdout_reply(source_hint.as_deref(), &raw_payload);
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{reply}");
    let _ = out.flush();
}
