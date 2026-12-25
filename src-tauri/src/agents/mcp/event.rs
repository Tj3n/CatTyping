//! What an agent reports to the pet, and how its values are cleaned.

use super::hook_details::{clean_details, AgentDetails};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

/// Real-time AI Coding Companion / pet interaction payload broadcast to the desktop
/// pet window (`kuro-agent-event`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AgentCompanionEvent {
    /// "status" | "action" | "bubble"
    pub kind: String,
    /// "working" | "thinking" | "waiting" | "done" | "error" | "idle"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// "happy" | "pet" | "angry" | "curious" | "sleep" | "wake" | "tail_pat"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Optional session identifier for multi-session clients (concurrent Claude/Codex/DSH tasks).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_type: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sound: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl_ms: Option<u64>,
    /// Project folder the agent works in (last part of the hook payload's `cwd`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// Set only by the remote-agent tunnel listener; never trusted from the payload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote: Option<bool>,
    /// The agent's own name for the hook that reported this (`PreToolUse`), for the totals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hook: Option<String>,
    /// K87: counts and safe names from the tool call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<AgentDetails>,
    #[serde(default)]
    pub ts: u64,
}

pub(super) fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub(super) fn clean_short_text(raw: &str, max_chars: usize) -> Option<String> {
    let collapsed: String = raw
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_string();
    if collapsed.is_empty() {
        return None;
    }
    let count = collapsed.chars().count();
    if count <= max_chars {
        Some(collapsed)
    } else {
        let mut s: String = collapsed.chars().take(max_chars.saturating_sub(1)).collect();
        s.push('…');
        Some(s)
    }
}

pub(super) fn normalize_status(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "working" | "coding" | "running" | "busy" | "typing" | "tool" => Some("working"),
        "thinking" | "planning" | "reasoning" | "prompt" => Some("thinking"),
        "waiting" | "waiting_approval" | "permission" | "approval" | "confirm" | "input" => {
            Some("waiting")
        }
        "done" | "complete" | "completed" | "finished" | "success" | "stop" => Some("done"),
        "error" | "failed" | "failure" | "fail" => Some("error"),
        "idle" | "clear" | "off" | "reset" | "cancel" | "canceled" | "cancelled" | "aborted" => {
            Some("idle")
        }
        _ => None,
    }
}

pub(super) fn normalize_action(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "happy" | "celebrate" | "cheer" | "smile" => Some("happy"),
        "pet" | "purr" | "pat" => Some("pet"),
        "angry" | "cross" | "mad" | "huff" | "grumpy" => Some("angry"),
        "boop" | "sneeze" => Some("boop"),
        "chin" | "heart" | "hearts" => Some("chin"),
        "dizzy" | "spin" => Some("dizzy"),
        "sparkle" | "shiny" => Some("sparkle"),
        "stars" | "star" | "wow" => Some("stars"),
        "idea" | "eureka" | "bulb" => Some("idea"),
        "drowsy" | "sleepy" | "tired" => Some("drowsy"),
        "curious" | "alert" | "look" => Some("curious"),
        "sleep" | "nap" | "zzz" => Some("sleep"),
        "wake" | "wakeup" => Some("wake"),
        "tail_pat" | "tail" | "slap" => Some("tail_pat"),
        _ => None,
    }
}

pub(super) fn sanitize_direct_agent_event(mut ev: AgentCompanionEvent) -> Option<AgentCompanionEvent> {
    let kind_norm = ev.kind.trim().to_ascii_lowercase();
    if !matches!(kind_norm.as_str(), "status" | "action" | "bubble") {
        return None;
    }
    ev.kind = kind_norm;
    ev.status = ev.status.as_deref().and_then(normalize_status).map(str::to_string);
    ev.action = ev.action.as_deref().and_then(normalize_action).map(str::to_string);
    ev.source = ev.source.as_deref().and_then(|s| clean_short_text(s, 28));
    ev.session = ev.session.as_deref().and_then(|s| clean_short_text(s, 48));
    ev.text = ev.text.as_deref().and_then(|s| clean_short_text(s, 72));
    ev.tool = ev.tool.as_deref().and_then(|s| clean_short_text(s, 36));
    ev.project = ev.project.as_deref().and_then(|s| clean_short_text(s, 32));
    ev.remote = None;
    ev.hook = ev.hook.as_deref().and_then(|s| clean_short_text(s, 36));
    ev.details = ev.details.take().and_then(clean_details);
    ev.ttl_ms = ev.ttl_ms.map(|v| v.clamp(1_000, 300_000));
    if ev.ts == 0 {
        ev.ts = now_epoch_ms();
    }
    Some(ev)
}
