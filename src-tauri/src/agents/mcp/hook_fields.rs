//! What a hook payload says about its tool, session, approval mode and source.

use super::event::clean_short_text;
use serde_json::Value;

/// What kind of tool it is: a fixed name for the totals and the bubble's icon (src/agents/agentText.ts),
/// and what the bubble says. Goes by parts of the name, so the first match wins.
pub(super) fn tool_kind(tool_name: &str) -> (&'static str, &'static str) {
    let lower = tool_name.trim().to_ascii_lowercase();
    let has = |parts: &[&str]| parts.iter().any(|p| lower.contains(p));
    if lower.is_empty() {
        ("other", "Working on it…")
    } else if lower.starts_with("mcp__") {
        ("mcp", "Using an MCP tool…")
    } else if has(&["todo", "taskcreate", "taskupdate", "tasklist", "taskget", "update_plan"]) {
        ("todo", "Updating the to-do list…")
    } else if has(&["skill"]) {
        ("skill", "Using a skill…")
    } else if has(&["edit", "write", "patch", "replace", "notebook"]) {
        ("edit", "Writing code…")
    } else if has(&["command", "bash", "shell", "exec", "terminal"]) {
        ("command", "Running a command…")
    } else if has(&["browser", "web", "fetch"]) {
        ("web", "Looking things up…")
    } else if lower == "toolsearch" {
        ("other", "Using a tool…")
    } else if has(&["grep", "search", "find", "glob"]) {
        ("search", "Searching the project…")
    } else if has(&["read", "list", "view"]) {
        ("read", "Reading code…")
    } else if has(&["agent", "task"]) {
        ("helper", "Working with helpers…")
    } else {
        ("other", "Using a tool…")
    }
}

pub fn tool_group(tool_name: &str) -> &'static str {
    tool_kind(tool_name).0
}

pub(super) fn extract_hook_session(raw: &Value, session_hint: Option<&str>) -> Option<String> {
    if let Some(s) = session_hint.and_then(|v| clean_short_text(v, 48)) {
        return Some(s);
    }
    raw.get("session")
        .or_else(|| raw.get("sessionName"))
        .or_else(|| raw.get("session_name"))
        .or_else(|| raw.get("session_id"))
        .or_else(|| raw.get("sessionId"))
        .or_else(|| raw.get("thread_id"))
        .or_else(|| raw.get("threadId"))
        .or_else(|| raw.get("thread-id"))
        .or_else(|| raw.get("conversation_id"))
        .or_else(|| raw.get("conversationId"))
        .or_else(|| raw.get("trajectory_id"))
        .or_else(|| raw.get("trajectoryId"))
        .and_then(|v| v.as_str())
        .and_then(|v| clean_short_text(v, 48))
}

pub(super) fn is_auto_approval_mode(raw: &Value) -> bool {
    let mode = raw
        .get("permission_mode")
        .or_else(|| raw.get("permissionMode"))
        .or_else(|| raw.get("approval_policy"))
        .or_else(|| raw.get("approvalPolicy"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    matches!(
        mode.as_str(),
        "bypasspermissions"
            | "bypass_permissions"
            | "dontask"
            | "dont_ask"
            | "never"
            | "full-auto"
            | "full_auto"
            | "auto"
            | "on-failure"
    )
}

pub(super) fn is_user_question_tool(tool_name: &str) -> bool {
    let lower = tool_name.trim().to_ascii_lowercase();
    lower.contains("ask_user")
        || lower.contains("askuser")
        || lower.contains("user_question")
        || lower.contains("request_user_input")
        || lower.contains("exit_plan_mode")
        || lower.contains("exitplanmode")
        || lower == "ask_question"
}

pub(super) fn detect_hook_source(raw: &Value, source_hint: Option<&str>) -> String {
    if let Some(s) = source_hint.and_then(|v| clean_short_text(v, 28)) {
        return s;
    }
    if let Some(s) = raw
        .get("source")
        .and_then(|v| v.as_str())
        .and_then(|v| clean_short_text(v, 28))
    {
        return s;
    }
    let tp = raw
        .get("transcriptPath")
        .or_else(|| raw.get("transcript_path"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if tp.contains("doubao") {
        return "Doubao".to_string();
    }
    if tp.contains("workbuddy") || tp.contains("codebuddy") {
        return "WorkBuddy".to_string();
    }
    if tp.contains("deepseek") || tp.contains("/.dsh/") || tp.contains("\\.dsh\\") {
        return "DeepSeek".to_string();
    }
    if tp.contains("codex")
        || raw
            .get("type")
            .and_then(|v| v.as_str())
            .is_some_and(|t| {
                t.eq_ignore_ascii_case("agent-turn-complete")
                    || t.eq_ignore_ascii_case("approval-requested")
                    || t.eq_ignore_ascii_case("approval-required")
                    || t.eq_ignore_ascii_case("turn-aborted")
                    || t.eq_ignore_ascii_case("agent-turn-aborted")
            })
    {
        return "Codex".to_string();
    }
    if tp.contains("qwen") {
        return "Qwen".to_string();
    }
    if tp.contains("copilot") {
        return "Copilot".to_string();
    }
    if tp.contains("antigravity") || raw.get("hookEventName").is_some() {
        return "Antigravity".to_string();
    }
    if tp.contains("gemini") {
        return "Gemini".to_string();
    }
    if tp.contains("windsurf") || tp.contains("codeium") || raw.get("agent_action_name").is_some() {
        return "Windsurf".to_string();
    }
    if tp.contains("cursor") {
        return "Cursor".to_string();
    }
    if tp.contains("claude") || raw.get("hook_event_name").is_some() {
        return "Claude".to_string();
    }
    "AI".to_string()
}
