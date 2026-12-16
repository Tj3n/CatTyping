//! Turns an agent's hook payload into a pet event.

use super::event::{clean_short_text, normalize_action, normalize_status, now_epoch_ms, AgentCompanionEvent};
use super::hook_fields::{
    detect_hook_source, extract_hook_session, is_auto_approval_mode, is_user_question_tool, tool_kind,
};
use serde_json::Value;

/// Parses native hook JSON payloads from Antigravity, Claude Code, Tencent WorkBuddy/CodeBuddy,
/// OpenAI Codex CLI (`hooks.json` & `notify`), DeepSeek Harness (`dsh`), Cursor, or direct HTTP/CLI payloads.
pub fn parse_hook_payload(
    raw: &Value,
    source_hint: Option<&str>,
    event_hint: Option<&str>,
    text_hint: Option<&str>,
) -> Option<AgentCompanionEvent> {
    parse_hook_payload_with_session(raw, source_hint, None, event_hint, text_hint)
}

pub fn parse_hook_payload_with_session(
    raw: &Value,
    source_hint: Option<&str>,
    session_hint: Option<&str>,
    event_hint: Option<&str>,
    text_hint: Option<&str>,
) -> Option<AgentCompanionEvent> {
    parse_hook_payload_inner(raw, source_hint, session_hint, event_hint, text_hint).map(|mut ev| {
        if ev.project.is_none() {
            ev.project = project_from_payload(raw);
        }
        ev.hook = clean_short_text(hook_event_name(raw), 36);
        ev
    })
}

/// Last folder of the agent's working directory (`cwd`, as Claude Code, Codex, Gemini CLI and
/// Copilot send it), used as the bubble label.
fn project_from_payload(raw: &Value) -> Option<String> {
    let cwd = raw
        .get("cwd")
        .or_else(|| raw.get("workspace_root"))
        .and_then(|v| v.as_str())?;
    let name = cwd.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next()?;
    clean_short_text(name, 32)
}

/// The hook's name as the agent sends it; empty for a direct `status` or `action` payload.
fn hook_event_name(raw: &Value) -> &str {
    raw.get("hookEventName")
        .or_else(|| raw.get("hook_event_name"))
        .or_else(|| raw.get("agent_action_name"))
        .or_else(|| raw.get("event"))
        .or_else(|| raw.get("type"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
}

fn parse_hook_payload_inner(
    raw: &Value,
    source_hint: Option<&str>,
    session_hint: Option<&str>,
    event_hint: Option<&str>,
    text_hint: Option<&str>,
) -> Option<AgentCompanionEvent> {
    let ts = now_epoch_ms();
    let source = detect_hook_source(raw, source_hint);
    let session = extract_hook_session(raw, session_hint);
    let override_text = text_hint
        .or_else(|| raw.get("text").and_then(|v| v.as_str()))
        .or_else(|| raw.get("message").and_then(|v| v.as_str()))
        .and_then(|s| clean_short_text(s, 72));
    let explicit_sound = raw.get("sound").and_then(|v| v.as_bool());
    let explicit_auto_type = raw.get("autoType").and_then(|v| v.as_bool());
    let explicit_ttl = raw
        .get("ttlMs")
        .and_then(|v| v.as_u64())
        .map(|v| v.clamp(1_000, 300_000));

    // 1) Simplified / direct payload: explicit `action`, `status` (when NOT a lifecycle hook payload), or CLI `--event`
    let has_lifecycle_hook_key = raw.get("hookEventName").is_some()
        || raw.get("hook_event_name").is_some()
        || raw.get("agent_action_name").is_some();
    if let Some(act_raw) = raw.get("action").and_then(|v| v.as_str()) {
        if let Some(action) = normalize_action(act_raw) {
            return Some(AgentCompanionEvent {
                kind: "action".to_string(),
                status: None,
                action: Some(action.to_string()),
                source: Some(source),
                session,
                text: override_text,
                tool: None,
                auto_type: Some(false),
                sound: explicit_sound,
                ttl_ms: Some(explicit_ttl.unwrap_or(5_000)),
                project: None,
                remote: None,
                hook: None,
                ts,
            });
        }
    }

    if let Some(st_raw) = event_hint.or_else(|| {
        if has_lifecycle_hook_key {
            None
        } else {
            raw.get("status").and_then(|v| v.as_str())
        }
    }) {
        if let Some(status) = normalize_status(st_raw) {
            let (default_text, default_auto_type, default_ttl, default_sound) = match status {
                "working" => (Some("Writing code…".to_string()), true, 180_000, false),
                "thinking" => (Some("Thinking…".to_string()), false, 180_000, false),
                "waiting" => (Some("Waiting for your OK".to_string()), false, 180_000, true),
                "done" => (Some("Done!".to_string()), false, 6_500, true),
                "error" => (Some("Something went wrong".to_string()), false, 8_500, true),
                _ => (None, false, 1_500, false),
            };
            return Some(AgentCompanionEvent {
                kind: "status".to_string(),
                status: Some(status.to_string()),
                action: None,
                source: Some(source),
                session,
                text: override_text.or(default_text),
                tool: raw
                    .get("tool")
                    .and_then(|v| v.as_str())
                    .and_then(|s| clean_short_text(s, 36)),
                auto_type: Some(explicit_auto_type.unwrap_or(default_auto_type)),
                sound: Some(explicit_sound.unwrap_or(default_sound)),
                ttl_ms: Some(explicit_ttl.unwrap_or(default_ttl)),
                project: None,
                remote: None,
                hook: None,
                ts,
            });
        }
    }

    // 2) OpenAI Codex `notify` payload (`agent-turn-complete`, `approval-requested`, `turn-aborted`)
    if let Some(codex_type) = raw.get("type").and_then(|v| v.as_str()) {
        match codex_type.trim().to_ascii_lowercase().as_str() {
            "agent-turn-complete" => {
                return Some(AgentCompanionEvent {
                    kind: "status".to_string(),
                    status: Some("done".to_string()),
                    action: None,
                    source: Some(source),
                    session,
                    text: override_text.or_else(|| Some("Done!".to_string())),
                    tool: None,
                    auto_type: Some(false),
                    sound: Some(explicit_sound.unwrap_or(true)),
                    ttl_ms: Some(explicit_ttl.unwrap_or(6_500)),
                    project: None,
                    remote: None,
                    hook: None,
                    ts,
                });
            }
            "approval-requested" | "approval-required" => {
                return Some(AgentCompanionEvent {
                    kind: "status".to_string(),
                    status: Some("waiting".to_string()),
                    action: None,
                    source: Some(source),
                    session,
                    text: override_text.or_else(|| Some("Waiting for your OK".to_string())),
                    tool: None,
                    auto_type: Some(false),
                    sound: Some(explicit_sound.unwrap_or(true)),
                    ttl_ms: Some(explicit_ttl.unwrap_or(180_000)),
                    project: None,
                    remote: None,
                    hook: None,
                    ts,
                });
            }
            "turn-aborted" | "agent-turn-aborted" | "interrupt" => {
                return Some(AgentCompanionEvent {
                    kind: "status".to_string(),
                    status: Some("idle".to_string()),
                    action: None,
                    source: Some(source),
                    session,
                    text: None,
                    tool: None,
                    auto_type: Some(false),
                    sound: Some(false),
                    ttl_ms: Some(1_000),
                    project: None,
                    remote: None,
                    hook: None,
                    ts,
                });
            }
            _ => {}
        }
    }

    // 3) Native Lifecycle Hooks:
    //    - Antigravity: `hookEventName`, `toolCall.name`, `error`, `terminationReason`
    //    - Claude Code / WorkBuddy / Codex `hooks.json` / Cursor: `hook_event_name`, `tool_name`
    //    - Windsurf Cascade Hooks: `agent_action_name` (`pre_user_prompt`, `pre_write_code`, `post_cascade_response`, ...)
    //    - DeepSeek Harness (`dsh` / `dsh-hooks`): `event` or `type` (`turn/start`, `tool/call`, `approval/asked`, `turn/end`)
    let hook_event = hook_event_name(raw);
    if hook_event.is_empty() {
        // Text-only bubble fallback
        if let Some(txt) = override_text {
            return Some(AgentCompanionEvent {
                kind: "bubble".to_string(),
                status: None,
                action: None,
                source: Some(source),
                session,
                text: Some(txt),
                tool: None,
                auto_type: Some(false),
                sound: Some(explicit_sound.unwrap_or(false)),
                ttl_ms: Some(explicit_ttl.unwrap_or(5_000)),
                project: None,
                remote: None,
                hook: None,
                ts,
            });
        }
        return None;
    }

    let tool_name = raw
        .get("toolCall")
        .and_then(|tc| tc.get("name"))
        .or_else(|| raw.get("tool_name"))
        .or_else(|| raw.get("toolName"))
        .or_else(|| raw.get("tool"))
        .or_else(|| {
            raw.get("tool_info")
                .and_then(|ti| ti.get("mcp_tool_name").or_else(|| ti.get("tool_name")))
        })
        .or_else(|| raw.get("data").and_then(|d| d.get("name").or_else(|| d.get("toolName"))))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let err_str = raw
        .get("error")
        .and_then(|v| v.as_str())
        .or_else(|| {
            raw.get("data")
                .and_then(|d| d.get("error"))
                .and_then(|e| e.as_str().or_else(|| e.get("message").and_then(|m| m.as_str())))
        })
        .unwrap_or("")
        .trim();
    let term_reason = raw
        .get("terminationReason")
        .or_else(|| raw.get("termination_reason"))
        .or_else(|| raw.get("reason"))
        .or_else(|| raw.get("status"))
        .or_else(|| raw.get("data").and_then(|d| d.get("reason")).and_then(|r| r.get("kind").or(Some(r))))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();

    let ev_lower = hook_event.trim().to_ascii_lowercase();
    match ev_lower.as_str() {
        // Claude Code: compacting ends with this, and one asked for by hand has no Stop.
        "sessionstart" if raw.get("source").and_then(|v| v.as_str()) == Some("compact") => Some(AgentCompanionEvent {
            kind: "status".to_string(),
            status: Some("idle".to_string()),
            source: Some(source),
            session,
            auto_type: Some(false),
            sound: Some(false),
            ttl_ms: Some(1_000),
            ts,
            ..Default::default()
        }),
        "precompact" => Some(AgentCompanionEvent {
            kind: "status".to_string(),
            status: Some("thinking".to_string()),
            source: Some(source),
            session,
            text: override_text.or_else(|| Some("Compacting context…".to_string())),
            auto_type: Some(false),
            sound: Some(false),
            ttl_ms: Some(explicit_ttl.unwrap_or(180_000)),
            ts,
            ..Default::default()
        }),
        "subagentstart" | "subagentstop" => {
            // Claude Code's own helpers (the one that compacts) have an empty type.
            if raw.get("agent_type").and_then(|v| v.as_str()) == Some("") {
                return None;
            }
            let started = ev_lower == "subagentstart";
            let text = if started { "A helper started" } else { "A helper finished" };
            Some(AgentCompanionEvent {
                kind: "status".to_string(),
                status: Some("working".to_string()),
                source: Some(source),
                session,
                text: override_text.or_else(|| Some(text.to_string())),
                // Named so the pet drops one that arrives just behind the turn's Stop.
                tool: Some("Agent".to_string()),
                auto_type: Some(explicit_auto_type.unwrap_or(started)),
                sound: Some(false),
                // The turn may be over when a background helper ends, and then nothing else clears the bubble.
                ttl_ms: Some(explicit_ttl.unwrap_or(if started { 180_000 } else { 8_000 })),
                ts,
                ..Default::default()
            })
        }
        "stopfailure" => {
            let text = if err_str == "rate_limit" { "Rate limit reached" } else { "API error" };
            Some(AgentCompanionEvent {
                kind: "status".to_string(),
                status: Some("error".to_string()),
                source: Some(source),
                session,
                text: override_text.or_else(|| Some(text.to_string())),
                auto_type: Some(false),
                sound: Some(explicit_sound.unwrap_or(true)),
                ttl_ms: Some(explicit_ttl.unwrap_or(9_000)),
                ts,
                ..Default::default()
            })
        }
        "sessionstart" | "session_start" => Some(AgentCompanionEvent {
            kind: "status".to_string(),
            status: Some("idle".to_string()),
            action: None,
            source: Some(source),
            session,
            text: override_text.or_else(|| Some("Connected, standing by".to_string())),
            tool: None,
            auto_type: Some(false),
            sound: Some(false),
            ttl_ms: Some(explicit_ttl.unwrap_or(3_200)),
            project: None,
            remote: None,
            hook: None,
            ts,
        }),
        "sessionend" | "session_end" | "interrupt" | "turn_aborted" | "turnaborted" => {
            Some(AgentCompanionEvent {
                kind: "status".to_string(),
                status: Some("idle".to_string()),
                action: None,
                source: Some(source),
                session,
                text: None,
                tool: None,
                auto_type: Some(false),
                sound: Some(false),
                ttl_ms: Some(1_000),
                project: None,
                remote: None,
                hook: None,
                ts,
            })
        }
        "turn/start" | "step/start" => Some(AgentCompanionEvent {
            kind: "status".to_string(),
            status: Some("thinking".to_string()),
            action: None,
            source: Some(source),
            session,
            text: override_text.or_else(|| Some("Thinking…".to_string())),
            tool: None,
            auto_type: Some(explicit_auto_type.unwrap_or(false)),
            sound: Some(false),
            ttl_ms: Some(explicit_ttl.unwrap_or(180_000)),
            project: None,
            remote: None,
            hook: None,
            ts,
        }),
        "preinvocation"
        | "userpromptsubmit"
        | "beforesubmitprompt"
        | "pre_user_prompt"
        | "beforeagent" => {
            Some(AgentCompanionEvent {
                kind: "status".to_string(),
                status: Some("working".to_string()),
                action: None,
                source: Some(source),
                session,
                text: override_text.or_else(|| Some("Planning the code…".to_string())),
                tool: None,
                auto_type: Some(explicit_auto_type.unwrap_or(true)),
                sound: Some(false),
                ttl_ms: Some(explicit_ttl.unwrap_or(180_000)),
                project: None,
                remote: None,
                hook: None,
                ts,
            })
        }
        "pre_write_code" | "post_write_code" => Some(AgentCompanionEvent {
            kind: "status".to_string(),
            status: Some("working".to_string()),
            action: None,
            source: Some(source),
            session,
            text: override_text.or_else(|| Some("Writing code…".to_string())),
            tool: Some("write_code".to_string()),
            auto_type: Some(explicit_auto_type.unwrap_or(true)),
            sound: Some(false),
            ttl_ms: Some(explicit_ttl.unwrap_or(180_000)),
            project: None,
            remote: None,
            hook: None,
            ts,
        }),
        "pre_run_command" | "post_run_command" => Some(AgentCompanionEvent {
            kind: "status".to_string(),
            status: Some("working".to_string()),
            action: None,
            source: Some(source),
            session,
            text: override_text.or_else(|| Some("Running a command…".to_string())),
            tool: Some("run_command".to_string()),
            auto_type: Some(explicit_auto_type.unwrap_or(true)),
            sound: Some(false),
            ttl_ms: Some(explicit_ttl.unwrap_or(180_000)),
            project: None,
            remote: None,
            hook: None,
            ts,
        }),
        "pre_read_code" | "post_read_code" => Some(AgentCompanionEvent {
            kind: "status".to_string(),
            status: Some("working".to_string()),
            action: None,
            source: Some(source),
            session,
            text: override_text.or_else(|| Some("Reading code…".to_string())),
            tool: Some("read_code".to_string()),
            auto_type: Some(explicit_auto_type.unwrap_or(true)),
            sound: Some(false),
            ttl_ms: Some(explicit_ttl.unwrap_or(180_000)),
            project: None,
            remote: None,
            hook: None,
            ts,
        }),
        "pretooluse" | "posttooluse" | "postinvocation" | "beforeshellexecution"
        | "afterfileedit" | "tool/call" | "pre_mcp_tool_use"
        | "post_mcp_tool_use" | "beforetool" | "aftertool" => {
            if !err_str.is_empty() {
                return Some(AgentCompanionEvent {
                    kind: "status".to_string(),
                    status: Some("error".to_string()),
                    action: None,
                    source: Some(source),
                    session,
                    text: override_text.or_else(|| Some("A tool failed".to_string())),
                    tool: clean_short_text(tool_name, 36),
                    auto_type: Some(false),
                    sound: Some(explicit_sound.unwrap_or(true)),
                    ttl_ms: Some(explicit_ttl.unwrap_or(8_000)),
                    project: None,
                    remote: None,
                    hook: None,
                    ts,
                });
            }
            // Only the call asks; its PostToolUse arrives after the user answered.
            if is_user_question_tool(tool_name) && !ev_lower.starts_with("post") {
                let lower = tool_name.to_ascii_lowercase();
                let text = if lower.contains("plan") { "Waiting for your approval" } else { "Has a question for you" };
                return Some(AgentCompanionEvent {
                    kind: "status".to_string(),
                    status: Some("waiting".to_string()),
                    action: None,
                    source: Some(source),
                    session,
                    text: override_text.or_else(|| Some(text.to_string())),
                    tool: clean_short_text(tool_name, 36),
                    auto_type: Some(false),
                    sound: Some(explicit_sound.unwrap_or(true)),
                    ttl_ms: Some(explicit_ttl.unwrap_or(180_000)),
                    project: None,
                    remote: None,
                    hook: None,
                    ts,
                });
            }
            let label = tool_kind(tool_name).1;
            Some(AgentCompanionEvent {
                kind: "status".to_string(),
                status: Some("working".to_string()),
                action: None,
                source: Some(source),
                session,
                text: override_text.or_else(|| Some(label.to_string())),
                tool: clean_short_text(tool_name, 36),
                auto_type: Some(explicit_auto_type.unwrap_or(true)),
                sound: Some(false),
                ttl_ms: Some(explicit_ttl.unwrap_or(180_000)),
                project: None,
                remote: None,
                hook: None,
                ts,
            })
        }
        "tool/result" => {
            if !err_str.is_empty() {
                return Some(AgentCompanionEvent {
                    kind: "status".to_string(),
                    status: Some("error".to_string()),
                    action: None,
                    source: Some(source),
                    session,
                    text: override_text.or_else(|| Some("A tool failed".to_string())),
                    tool: clean_short_text(tool_name, 36),
                    auto_type: Some(false),
                    sound: Some(explicit_sound.unwrap_or(true)),
                    ttl_ms: Some(explicit_ttl.unwrap_or(8_000)),
                    project: None,
                    remote: None,
                    hook: None,
                    ts,
                });
            }
            Some(AgentCompanionEvent {
                kind: "status".to_string(),
                status: Some("thinking".to_string()),
                action: None,
                source: Some(source),
                session,
                text: override_text.or_else(|| Some("Wrapping up…".to_string())),
                tool: clean_short_text(tool_name, 36),
                auto_type: Some(explicit_auto_type.unwrap_or(false)),
                sound: Some(false),
                ttl_ms: Some(explicit_ttl.unwrap_or(180_000)),
                project: None,
                remote: None,
                hook: None,
                ts,
            })
        }
        "posttoolusefailure" | "erroroccurred" => Some(AgentCompanionEvent {
            kind: "status".to_string(),
            status: Some("error".to_string()),
            action: None,
            source: Some(source),
            session,
            text: override_text.or_else(|| Some("A tool failed".to_string())),
            tool: clean_short_text(tool_name, 36),
            auto_type: Some(false),
            sound: Some(explicit_sound.unwrap_or(true)),
            ttl_ms: Some(explicit_ttl.unwrap_or(8_500)),
            project: None,
            remote: None,
            hook: None,
            ts,
        }),
        "permissionrequest" | "approval/asked" | "approval/request" => {
            // Suppress false waiting alerts when the client is running in auto-approval / bypass mode (#128)
            if is_auto_approval_mode(raw) {
                return None;
            }
            Some(AgentCompanionEvent {
                kind: "status".to_string(),
                status: Some("waiting".to_string()),
                action: None,
                source: Some(source),
                session,
                text: override_text.or_else(|| Some("Waiting for your OK".to_string())),
                tool: clean_short_text(tool_name, 36),
                auto_type: Some(false),
                sound: Some(explicit_sound.unwrap_or(true)),
                ttl_ms: Some(explicit_ttl.unwrap_or(180_000)),
                project: None,
                remote: None,
                hook: None,
                ts,
            })
        }
        "notification" => {
            // Distinguish real approval/elicitation prompts from idle or generic informational notifications (#128)
            let ntype = raw
                .get("notification_type")
                .or_else(|| raw.get("notificationType"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            if matches!(
                ntype.as_str(),
                "permission_prompt" | "elicitation_dialog" | "approval" | "approval_prompt"
            ) {
                if is_auto_approval_mode(raw) {
                    return None;
                }
                Some(AgentCompanionEvent {
                    kind: "status".to_string(),
                    status: Some("waiting".to_string()),
                    action: None,
                    source: Some(source),
                    session,
                    text: override_text.or_else(|| Some("Waiting for your OK".to_string())),
                    tool: clean_short_text(tool_name, 36),
                    auto_type: Some(false),
                    sound: Some(explicit_sound.unwrap_or(true)),
                    ttl_ms: Some(explicit_ttl.unwrap_or(180_000)),
                    project: None,
                    remote: None,
                    hook: None,
                    ts,
                })
            } else if ntype == "idle_prompt" {
                Some(AgentCompanionEvent {
                    kind: "status".to_string(),
                    status: Some("idle".to_string()),
                    action: None,
                    source: Some(source),
                    session,
                    text: None,
                    tool: None,
                    auto_type: Some(false),
                    sound: Some(false),
                    ttl_ms: Some(1_000),
                    project: None,
                    remote: None,
                    hook: None,
                    ts,
                })
            } else {
                override_text.map(|txt| AgentCompanionEvent {
                    kind: "bubble".to_string(),
                    status: None,
                    action: None,
                    source: Some(source),
                    session,
                    text: Some(txt),
                    tool: None,
                    auto_type: Some(false),
                    sound: Some(explicit_sound.unwrap_or(false)),
                    ttl_ms: Some(explicit_ttl.unwrap_or(5_000)),
                    project: None,
                    remote: None,
                    hook: None,
                    ts,
                })
            }
        }
        "stop"
        | "agentstop"
        | "afteragent"
        | "taskcompleted"
        | "turn_complete"
        | "turn/end"
        | "post_cascade_response" => {
            if term_reason.eq_ignore_ascii_case("USER_CANCELED")
                || term_reason.eq_ignore_ascii_case("aborted")
                || term_reason.eq_ignore_ascii_case("canceled")
                || term_reason.eq_ignore_ascii_case("cancelled")
            {
                return Some(AgentCompanionEvent {
                    kind: "status".to_string(),
                    status: Some("idle".to_string()),
                    action: None,
                    source: Some(source),
                    session,
                    text: None,
                    tool: None,
                    auto_type: Some(false),
                    sound: Some(false),
                    ttl_ms: Some(1_000),
                    project: None,
                    remote: None,
                    hook: None,
                    ts,
                });
            }
            if term_reason.eq_ignore_ascii_case("blocked") {
                return Some(AgentCompanionEvent {
                    kind: "status".to_string(),
                    status: Some("waiting".to_string()),
                    action: None,
                    source: Some(source),
                    session,
                    text: override_text.or_else(|| Some("Waiting for your OK".to_string())),
                    tool: None,
                    auto_type: Some(false),
                    sound: Some(explicit_sound.unwrap_or(true)),
                    ttl_ms: Some(explicit_ttl.unwrap_or(180_000)),
                    project: None,
                    remote: None,
                    hook: None,
                    ts,
                });
            }
            if term_reason.eq_ignore_ascii_case("ERROR")
                || term_reason.eq_ignore_ascii_case("failed")
                || term_reason.eq_ignore_ascii_case("max-tokens")
                || !err_str.is_empty()
            {
                return Some(AgentCompanionEvent {
                    kind: "status".to_string(),
                    status: Some("error".to_string()),
                    action: None,
                    source: Some(source),
                    session,
                    text: override_text.or_else(|| Some("Something went wrong".to_string())),
                    tool: None,
                    auto_type: Some(false),
                    sound: Some(explicit_sound.unwrap_or(true)),
                    ttl_ms: Some(explicit_ttl.unwrap_or(9_000)),
                    project: None,
                    remote: None,
                    hook: None,
                    ts,
                });
            }
            Some(AgentCompanionEvent {
                kind: "status".to_string(),
                status: Some("done".to_string()),
                action: None,
                source: Some(source),
                session,
                text: override_text.or_else(|| Some("Done!".to_string())),
                tool: None,
                auto_type: Some(false),
                sound: Some(explicit_sound.unwrap_or(true)),
                ttl_ms: Some(explicit_ttl.unwrap_or(6_500)),
                project: None,
                remote: None,
                hook: None,
                ts,
            })
        }
        _ => None,
    }
}
