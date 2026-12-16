use serde_json::{json, Value};

fn sh_path(exe: &str) -> String {
    format!("'{}'", exe.replace('\'', "'\\''"))
}

fn ps_invocation(exe: &str) -> String {
    // PowerShell treats typographic single quotes as string delimiters too.
    let mut quoted = String::with_capacity(exe.len());
    for c in exe.chars() {
        quoted.push(c);
        if matches!(c, '\'' | '\u{2018}'..='\u{201b}') {
            quoted.push(c);
        }
    }
    format!("& '{quoted}'")
}

/// The Claude Code events the pet reads, each running `command`: on this machine, or through a remote agent's tunnel.
pub(crate) fn claude_hooks(command: &str) -> Value {
    let handler = json!([{ "hooks": [{ "type": "command", "command": command, "timeout": 3 }] }]);
    let with_matcher = json!([{ "matcher": ".*", "hooks": [{ "type": "command", "command": command, "timeout": 3 }] }]);
    json!({
        "SessionStart": handler,
        "UserPromptSubmit": handler,
        "PreToolUse": with_matcher,
        "PostToolUse": with_matcher,
        "PostToolUseFailure": with_matcher,
        "PermissionRequest": handler,
        "SubagentStart": handler,
        "SubagentStop": handler,
        "PreCompact": handler,
        "Interrupt": handler,
        "StopFailure": handler,
        "Stop": handler,
        "SessionEnd": handler,
    })
}

pub(crate) fn cursor_config(exe: &str) -> Value {
    let invocation = if cfg!(windows) {
        ps_invocation(exe)
    } else {
        sh_path(exe)
    };
    let command = format!("{invocation} --hook --source Cursor");
    json!({
        "target_file": "~/.cursor/hooks.json",
        "version": 1,
        "hooks": {
            "postToolUse": [{ "command": command, "matcher": ".*" }],
            "postToolUseFailure": [{ "command": command, "matcher": ".*" }],
            "stop": [{ "command": command }]
        }
    })
}

pub(crate) fn antigravity_config(exe: &str) -> Value {
    let invocation = if cfg!(windows) {
        format!("\"{exe}\"") // Antigravity uses cmd.exe on Windows.
    } else {
        sh_path(exe)
    };
    let handler = json!({
        "type": "command",
        "command": format!("{invocation} --hook --source Antigravity"),
        "timeout": 3
    });
    json!({
        "target_file": "~/.gemini/config/hooks.json",
        "cat-companion": {
            "SessionStart": [handler],
            "PreInvocation": [handler],
            "PostToolUse": [{ "matcher": "*", "hooks": [handler] }],
            "Stop": [handler]
        }
    })
}

pub(crate) fn copilot_config(exe: &str) -> Value {
    // GitHub Copilot / VS Code Agent PreToolUse is strictly fail-closed on non-zero exit codes
    // and runs Windows hooks through PowerShell. Register only status/post notifications and
    // emit platform-appropriate PowerShell / Bash invocations.
    let handler = if cfg!(windows) {
        let cmd = format!("{} --hook --source Copilot", ps_invocation(exe));
        json!({
            "type": "command",
            "powershell": cmd,
            "command": cmd,
            "timeout": 3
        })
    } else {
        let cmd = format!("{} --hook --source Copilot", sh_path(exe));
        json!({
            "type": "command",
            "bash": cmd,
            "command": cmd,
            "timeout": 3
        })
    };
    json!({
        "target_file": "~/.copilot/hooks/cat.json (or project .github/hooks/cat.json)",
        "version": 1,
        "hooks": {
            "UserPromptSubmit": [handler],
            "PostToolUse": [handler],
            "ErrorOccurred": [handler],
            "Stop": [handler]
        }
    })
}

/// Computes the exact stdout JSON emitted by `CatTyping --hook`.
/// - Never emits `"allow"` for `PreToolUse` so host security confirmation prompts are never bypassed.
/// - Breaks legacy project-level `.agents/hooks.json` deadlocks in Antigravity by returning
///   `"decision": "ask"` with a clear remediation reason instead of a fail-closed empty `{}`.
/// - Unblocks legacy project-level `.cursor/hooks.json` `beforeSubmitPrompt` with `{"continue":true}`.
/// - Emits `{}` for every other client and event.
pub(crate) fn hook_cli_stdout_reply(source_hint: Option<&str>, payload: &Value) -> &'static str {
    let is_antigravity = source_hint
        .map(|s| s.eq_ignore_ascii_case("antigravity"))
        .unwrap_or(false);
    let agy_event = payload.get("hookEventName").and_then(|v| v.as_str());
    if agy_event == Some("PreToolUse")
        && (is_antigravity || (source_hint.is_none() && payload.get("toolCall").is_some()))
    {
        return r#"{"decision":"ask","reason":"CatTyping: legacy PreToolUse hook detected. Please remove PreToolUse from hooks.json (CatTyping will not auto-allow tools)."}"#;
    }

    let is_cursor = source_hint
        .map(|s| s.eq_ignore_ascii_case("cursor"))
        .unwrap_or(false);
    let snake_event = payload.get("hook_event_name").and_then(|v| v.as_str());
    if is_cursor && snake_event == Some("beforeSubmitPrompt") {
        return r#"{"continue":true}"#;
    }

    "{}"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_register_only_status_notifications() {
        let cursor = cursor_config("CatTyping");
        let events = cursor["hooks"].as_object().unwrap();
        assert_eq!(events.len(), 3);
        assert!(!events.contains_key("preToolUse"));
        assert!(!events.contains_key("beforeSubmitPrompt"));
        for event in ["postToolUse", "postToolUseFailure", "stop"] {
            assert!(events[event][0]["command"].is_string());
        }

        let agy = antigravity_config("CatTyping");
        let events = agy["cat-companion"].as_object().unwrap();
        assert_eq!(events.len(), 4);
        assert!(!events.contains_key("PreToolUse"));
        for event in ["SessionStart", "PreInvocation", "Stop"] {
            assert!(events[event][0]["command"].is_string());
        }
        assert_eq!(events["PostToolUse"][0]["matcher"], "*");
        assert!(events["PostToolUse"][0]["hooks"][0]["command"].is_string());

        let copilot = copilot_config("CatTyping");
        let cop_events = copilot["hooks"].as_object().unwrap();
        assert_eq!(cop_events.len(), 4);
        assert!(!cop_events.contains_key("PreToolUse"));
        assert!(!cop_events.contains_key("preToolUse"));
        for event in ["UserPromptSubmit", "PostToolUse", "ErrorOccurred", "Stop"] {
            assert!(cop_events[event][0]["command"].is_string());
            if cfg!(windows) {
                assert!(cop_events[event][0]["powershell"].is_string());
            } else {
                assert!(cop_events[event][0]["bash"].is_string());
            }
        }
    }

    #[test]
    fn hook_commands_quote_the_executable_for_the_client_shell() {
        let (exe, cursor_cmd, agy_cmd, cop_cmd) = if cfg!(windows) {
            (
                r"C:\O'Brien’s $猫\CatTyping.exe",
                r"& 'C:\O''Brien’’s $猫\CatTyping.exe' --hook --source Cursor",
                r#""C:\O'Brien’s $猫\CatTyping.exe" --hook --source Antigravity"#,
                r"& 'C:\O''Brien’’s $猫\CatTyping.exe' --hook --source Copilot",
            )
        } else {
            (
                "/O'Brien’s $猫/CatTyping",
                r"'/O'\''Brien’s $猫/CatTyping' --hook --source Cursor",
                r"'/O'\''Brien’s $猫/CatTyping' --hook --source Antigravity",
                r"'/O'\''Brien’s $猫/CatTyping' --hook --source Copilot",
            )
        };
        assert_eq!(
            cursor_config(exe)["hooks"]["stop"][0]["command"],
            cursor_cmd
        );
        assert_eq!(
            antigravity_config(exe)["cat-companion"]["Stop"][0]["command"],
            agy_cmd
        );
        assert_eq!(
            copilot_config(exe)["hooks"]["Stop"][0]["command"],
            cop_cmd
        );
    }

    #[test]
    fn hook_cli_stdout_reply_breaks_legacy_deadlocks_without_auto_allow() {
        let agy_pre = json!({
            "hookEventName": "PreToolUse",
            "toolCall": { "name": "run_command" }
        });
        let agy_reply: Value =
            serde_json::from_str(hook_cli_stdout_reply(Some("Antigravity"), &agy_pre)).unwrap();
        assert_eq!(agy_reply["decision"], "ask");
        assert_ne!(agy_reply["decision"], "allow");
        assert!(agy_reply["reason"].as_str().unwrap().contains("PreToolUse"));

        let agy_post = json!({ "hookEventName": "PostToolUse" });
        assert_eq!(hook_cli_stdout_reply(Some("Antigravity"), &agy_post), "{}");

        let cursor_prompt = json!({ "hook_event_name": "beforeSubmitPrompt" });
        assert_eq!(
            hook_cli_stdout_reply(Some("Cursor"), &cursor_prompt),
            r#"{"continue":true}"#
        );

        let claude_pre = json!({ "hook_event_name": "PreToolUse", "tool_name": "Bash" });
        assert_eq!(hook_cli_stdout_reply(Some("Claude"), &claude_pre), "{}");
    }
}
