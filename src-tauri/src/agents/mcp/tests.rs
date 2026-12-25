use super::event::{sanitize_direct_agent_event, AgentCompanionEvent};
use super::hook_payload::{parse_hook_payload, parse_hook_payload_with_session};
use super::http::start_http_servers;
use super::http_conn::handle_http_conn;
use super::http_request::{
    is_json_content_type, parse_loopback_authority, read_chunked_body, validate_mcp_request_headers,
};
use super::rpc::handle_jsonrpc;
use super::tool_schema::{cat_skin_properties_schema, tool_definitions};
use super::settings_tool::apply_name_tag;
use super::tools::{custom_id, write_skin};
use super::*;
use crate::agents::coat_tools::apply_3d_settings;
use crate::cats::{builtin_cats, show_skin, showing_custom, CatSkinConfig};
use crate::config::AppSettings;
#[cfg(feature = "plus")]
use crate::config::COAT_SKIN;
use serde_json::{json, Value};
use std::io::{BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

#[test]
fn claude_question_and_plan_tools_wait_with_their_own_text() {
    let wait = |tool: &str| {
        let ev = parse_hook_payload(
            &json!({"hook_event_name": "PreToolUse", "permission_mode": "auto", "tool_name": tool}),
            Some("Claude"),
            None,
            None,
        )
        .unwrap();
        (ev.status.unwrap(), ev.text.unwrap())
    };
    assert_eq!(wait("AskUserQuestion"), ("waiting".to_string(), "Has a question for you".to_string()));
    assert_eq!(wait("ExitPlanMode"), ("waiting".to_string(), "Waiting for your approval".to_string()));
    assert_eq!(wait("Bash").0, "working");
    let answered = parse_hook_payload(
        &json!({"hook_event_name": "PostToolUse", "tool_name": "ExitPlanMode"}),
        Some("Claude"),
        None,
        None,
    )
    .unwrap();
    assert_eq!(answered.status.as_deref(), Some("working"));
}

#[test]
fn each_kind_of_claude_tool_has_its_own_group() {
    for (group, tools) in [
        ("command", &["Bash", "BashOutput", "KillShell"][..]),
        ("edit", &["Edit", "Write", "NotebookEdit", "apply_patch"]),
        ("read", &["Read", "list_dir"]),
        ("search", &["Grep", "Glob", "codebase_search"]),
        ("web", &["WebFetch", "WebSearch"]),
        ("todo", &["TodoWrite", "TaskCreate", "TaskUpdate", "TaskList", "update_plan"]),
        ("skill", &["Skill"]),
        ("mcp", &["mcp__codegraph__codegraph_search", "mcp__notes__write"]),
        ("helper", &["Agent", "Task"]),
        ("other", &["ToolSearch", "LSP", ""]),
    ] {
        for tool in tools {
            assert_eq!(tool_group(tool), group, "{tool}");
        }
    }
}

/// Payloads as Claude Code 2.1.348 sends them.
#[test]
fn claude_compaction_helpers_and_failed_turns() {
    let parse = |v: Value| parse_hook_payload(&v, Some("Claude"), None, None);
    let said = |v: Value| parse(v).map(|ev| (ev.status.unwrap(), ev.text.unwrap_or_default()));
    let is = |status: &str, text: &str| Some((status.to_string(), text.to_string()));

    assert_eq!(said(json!({"hook_event_name": "PreCompact", "trigger": "auto"})), is("thinking", "Compacting context…"));
    let end = json!({"hook_event_name": "SubagentStop", "agent_type": "", "last_assistant_message": "<summary>"});
    assert_eq!(said(end), None);
    assert_eq!(said(json!({"hook_event_name": "SessionStart", "source": "compact"})), is("idle", ""));
    assert_eq!(said(json!({"hook_event_name": "SessionStart", "source": "startup"})), is("idle", "Connected, standing by"));

    let helper = |hook: &str| parse(json!({"hook_event_name": hook, "agent_id": "a1", "agent_type": "Explore"})).unwrap();
    let (start, stop) = (helper("SubagentStart"), helper("SubagentStop"));
    assert_eq!((start.status.as_deref(), start.auto_type), (Some("working"), Some(true)));
    assert_eq!((stop.status.as_deref(), stop.text.as_deref()), (Some("working"), Some("A helper finished")));
    assert!(stop.ttl_ms < start.ttl_ms);

    let failed = |error: &str| said(json!({"hook_event_name": "StopFailure", "error": error}));
    assert_eq!(failed("server_error"), is("error", "API error"));
    assert_eq!(failed("rate_limit"), is("error", "Rate limit reached"));
    assert_eq!(said(json!({"hook_event_name": "Interrupt"})), is("idle", ""));
}

#[test]
fn hook_events_carry_the_project_folder_and_never_a_claimed_remote_flag() {
    let ev = parse_hook_payload_with_session(
        &json!({"session_id": "0b9f6c2e-1d2a-4b8e-9c3f-5a6d7e8f9a0b", "hook_event_name": "Stop", "cwd": "/Users/me/Documents/kurocat-fork/"}),
        Some("Claude"),
        None,
        None,
        None,
    )
    .unwrap();
    assert_eq!(ev.project.as_deref(), Some("kurocat-fork"));
    assert_eq!(ev.remote, None);
    let win = parse_hook_payload(&json!({"hook_event_name": "Stop", "cwd": "C:\\work\\va-main"}), Some("Codex"), None, None).unwrap();
    assert_eq!(win.project.as_deref(), Some("va-main"));
    let forged: AgentCompanionEvent =
        serde_json::from_value(json!({"kind": "status", "status": "done", "remote": true, "project": "x"})).unwrap();
    assert_eq!(sanitize_direct_agent_event(forged).unwrap().remote, None);
}

#[test]
fn http_server_binds_only_while_enabled() {
    let free = || TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let (port, hook_port, tunnel_port) = (free(), free(), free());
    let open = |p: u16| {
        TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], p)), Duration::from_millis(200)).is_ok()
    };
    let request = |p: u16, head: &str, body: &str| {
        let mut s = TcpStream::connect(("127.0.0.1", p)).unwrap();
        let req = format!("{head}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len());
        s.write_all(req.as_bytes()).unwrap();
        let mut out = String::new();
        let _ = s.read_to_string(&mut out);
        out.lines().next().unwrap_or("").to_string()
    };
    let enabled = Arc::new(AtomicBool::new(false));
    start_http_servers(port, hook_port, tunnel_port, enabled.clone(), || {}, |_| {});
    assert!(!open(port), "port must stay closed while MCP is off");
    enabled.store(true, Ordering::Relaxed);
    sync_http_mcp_server();
    assert!(open(port));
    assert!(!open(hook_port), "hook-only port stays closed without remote agents");
    enabled.store(false, Ordering::Relaxed);
    sync_http_mcp_server();
    assert!(!open(port), "turning MCP off must release the port");
    // Re-enabling right away must rebind (the old listener is gone, not lingering).
    enabled.store(true, Ordering::Relaxed);
    set_remote_hook_wanted(true);
    assert!(open(port) && open(hook_port));
    // Through the tunnel agents send Host with the tunnel's port; only hook routes answer.
    let host = format!("Host: 127.0.0.1:{tunnel_port}");
    let hook = format!("POST /hook?source=Claude HTTP/1.1\r\n{host}");
    assert!(request(hook_port, &hook, r#"{"hook_event_name":"Stop"}"#).contains("200"));
    let mcp = format!("POST /mcp HTTP/1.1\r\n{host}");
    assert!(request(hook_port, &mcp, r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#).contains("404"));
    let wrong_host = format!("POST /hook HTTP/1.1\r\nHost: 127.0.0.1:{hook_port}");
    assert!(request(hook_port, &wrong_host, "{}").contains("403"));
    enabled.store(false, Ordering::Relaxed);
    set_remote_hook_wanted(false);
    assert!(!open(port) && !open(hook_port));
}

#[test]
fn loopback_authority_validation_rejects_spoofing_and_userinfo() {
    assert_eq!(parse_loopback_authority("127.0.0.1:27420"), Some(("127.0.0.1", Some(27420))));
    assert_eq!(parse_loopback_authority("LOCALHOST:27420"), Some(("localhost", Some(27420))));
    assert_eq!(parse_loopback_authority("[::1]:27420"), Some(("::1", Some(27420))));
    assert_eq!(parse_loopback_authority("127.0.0.1"), Some(("127.0.0.1", None)));
    // Reject userinfo (`@`), look-alike hosts, non-numeric ports, port 0, paths, whitespace
    assert_eq!(parse_loopback_authority("127.0.0.1:80@evil.example"), None);
    assert_eq!(parse_loopback_authority("127.0.0.1@evil.example"), None);
    assert_eq!(parse_loopback_authority("127.0.0.1.evil.example:27420"), None);
    assert_eq!(parse_loopback_authority("evil.example:27420"), None);
    assert_eq!(parse_loopback_authority("127.0.0.1:abc"), None);
    assert_eq!(parse_loopback_authority("127.0.0.1:0"), None);
    assert_eq!(parse_loopback_authority("[::1]:27420/path"), None);
    assert_eq!(parse_loopback_authority("127.0.0.1:27420 extra"), None);
}

#[test]
fn mcp_headers_block_browsers_cross_origin_and_dns_rebinding() {
    // Legitimate non-browser clients (MCP/hooks/curl)
    assert!(validate_mcp_request_headers(27420, Some("127.0.0.1:27420"), None, None));
    assert!(validate_mcp_request_headers(27420, Some("localhost:27420"), None, None));
    assert!(validate_mcp_request_headers(27420, Some("[::1]:27420"), None, None));
    // Direct address-bar GET /health sends Sec-Fetch-Site: none and no Origin
    assert!(validate_mcp_request_headers(27420, Some("127.0.0.1:27420"), None, Some("none")));

    // Missing Host or wrong port or DNS-rebinding Host
    assert!(!validate_mcp_request_headers(27420, None, None, None));
    assert!(!validate_mcp_request_headers(27420, Some("127.0.0.1"), None, None));
    assert!(!validate_mcp_request_headers(27420, Some("127.0.0.1:9999"), None, None));
    assert!(!validate_mcp_request_headers(27420, Some("evil.example:27420"), None, None));
    assert!(!validate_mcp_request_headers(27420, Some("127.0.0.1:27420@evil.example"), None, None));

    // Any browser Origin (remote, null, or other localhost port) MUST be rejected
    assert!(!validate_mcp_request_headers(27420, Some("127.0.0.1:27420"), Some("https://evil.example"), None));
    assert!(!validate_mcp_request_headers(27420, Some("127.0.0.1:27420"), Some("null"), None));
    assert!(!validate_mcp_request_headers(27420, Some("127.0.0.1:27420"), Some("http://localhost:6274"), None));
    assert!(!validate_mcp_request_headers(27420, Some("127.0.0.1:27420"), Some("http://127.0.0.1:27420"), None));

    // Browser-initiated subresource / cross-site fetches
    assert!(!validate_mcp_request_headers(27420, Some("127.0.0.1:27420"), None, Some("cross-site")));
    assert!(!validate_mcp_request_headers(27420, Some("127.0.0.1:27420"), None, Some("same-site")));
    assert!(!validate_mcp_request_headers(27420, Some("127.0.0.1:27420"), None, Some("same-origin")));
}

#[test]
fn json_content_type_rejects_browser_simple_requests() {
    assert!(is_json_content_type(Some("application/json")));
    assert!(is_json_content_type(Some("application/json; charset=utf-8")));
    assert!(is_json_content_type(Some("APPLICATION/JSON ; charset=UTF-8")));
    assert!(!is_json_content_type(Some("text/plain")));
    assert!(!is_json_content_type(Some("text/plain; charset=utf-8")));
    assert!(!is_json_content_type(Some("application/x-www-form-urlencoded")));
    assert!(!is_json_content_type(Some("multipart/form-data")));
    assert!(!is_json_content_type(None));
}

#[test]
fn mcp_update_settings_rejects_sensitive_security_toggles() {
    let noop = || {};
    let noop_ev = |_ev: AgentCompanionEvent| {};
    for field in [
        "privacyPasswordGuard",
        "autostart",
        "mcpEnabled",
    ] {
        let mut args = serde_json::Map::new();
        args.insert(field.to_string(), json!(true));
        let req = json!({
            "jsonrpc": "2.0",
            "id": 99,
            "method": "tools/call",
            "params": { "name": "update_settings", "arguments": Value::Object(args) }
        });
        let resp = handle_jsonrpc(&req, &noop, &noop_ev).expect("response expected");
        assert_eq!(resp["result"]["isError"], json!(true), "field {field} must be blocked");
    }

    // Also ensure those fields are not advertised in tool schema
    let tools = tool_definitions();
    let update = tools
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "update_settings")
        .unwrap();
    let props = update["inputSchema"]["properties"].as_object().unwrap();
    for field in ["privacyPasswordGuard", "autostart"] {
        assert!(!props.contains_key(field), "schema must not expose {field}");
    }
}

#[test]
fn http_mcp_endpoint_end_to_end_blocks_csrf_and_allows_local_json() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind ephemeral port");
    let port = listener.local_addr().unwrap().port();
    let enabled = Arc::new(AtomicBool::new(true));

    let send_raw = |raw_req: &str| -> String {
        let mut client = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        client.write_all(raw_req.as_bytes()).unwrap();
        client.flush().unwrap();
        let (server_stream, _) = listener.accept().unwrap();
        let noop = || {};
        let noop_ev = |_ev: AgentCompanionEvent| {};
        handle_http_conn(server_stream, port, false, &enabled, &noop, &noop_ev);
        let mut resp = String::new();
        let _ = client.read_to_string(&mut resp);
        resp
    };

    // 1) Cross-origin text/plain simple POST (exact GHSA-rvr5-x7jf-6498 scenario) -> 403, no CORS header
    let body = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"update_settings","arguments":{"privacyPasswordGuard":false}}}"#;
    let r1 = send_raw(&format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: https://evil.example\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    ));
    assert!(r1.starts_with("HTTP/1.1 403 Forbidden"), "got: {r1}");
    assert!(!r1.to_ascii_lowercase().contains("access-control-allow-origin"));

    // 2) Missing Origin but text/plain Content-Type -> 415 Unsupported Media Type
    let r2 = send_raw(&format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    ));
    assert!(r2.starts_with("HTTP/1.1 415 Unsupported Media Type"), "got: {r2}");

    // 3) DNS rebinding Host -> 403 Forbidden
    let r3 = send_raw(&format!(
        "GET /health HTTP/1.1\r\nHost: rebind.evil.example:{port}\r\n\r\n"
    ));
    assert!(r3.starts_with("HTTP/1.1 403 Forbidden"), "got: {r3}");

    // 4) Legitimate non-browser JSON-RPC ping -> 200 OK with no CORS header
    let ping = r#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#;
    let r4 = send_raw(&format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{ping}",
        ping.len()
    ));
    assert!(r4.starts_with("HTTP/1.1 200 OK"), "got: {r4}");
    assert!(!r4.to_ascii_lowercase().contains("access-control-allow-origin"));
    assert!(r4.contains("\"id\":7"));
}

#[test]
fn parses_antigravity_lifecycle_hooks() {
    let pre_inv = json!({
        "hookEventName": "PreInvocation",
        "transcriptPath": "C:/Users/me/.gemini/antigravity/transcript.jsonl"
    });
    let ev = parse_hook_payload(&pre_inv, None, None, None).unwrap();
    assert_eq!(ev.source.as_deref(), Some("Antigravity"));
    assert_eq!(ev.status.as_deref(), Some("working"));
    assert_eq!(ev.auto_type, Some(true));

    let post_edit = json!({
        "hookEventName": "PostToolUse",
        "toolCall": { "name": "edit_file" },
        "error": ""
    });
    let ev2 = parse_hook_payload(&post_edit, None, None, None).unwrap();
    assert_eq!(ev2.status.as_deref(), Some("working"));
    assert_eq!(ev2.text.as_deref(), Some("Writing code…"));

    let post_err = json!({
        "hookEventName": "PostToolUse",
        "toolCall": { "name": "run_command" },
        "error": "exit status 1"
    });
    let ev3 = parse_hook_payload(&post_err, None, None, None).unwrap();
    assert_eq!(ev3.status.as_deref(), Some("error"));

    let stop_ok = json!({
        "hookEventName": "Stop",
        "terminationReason": "NO_TOOL_CALL",
        "fullyIdle": true
    });
    let ev4 = parse_hook_payload(&stop_ok, None, None, None).unwrap();
    assert_eq!(ev4.status.as_deref(), Some("done"));
    assert_eq!(ev4.sound, Some(true));

    let stop_cancel = json!({
        "hookEventName": "Stop",
        "terminationReason": "USER_CANCELED"
    });
    let ev5 = parse_hook_payload(&stop_cancel, None, None, None).unwrap();
    assert_eq!(ev5.status.as_deref(), Some("idle"));
}

#[test]
fn parses_claude_workbuddy_and_codex_hooks() {
    let wb_perm = json!({
        "hook_event_name": "PermissionRequest",
        "tool_name": "Bash",
        "transcript_path": "/home/u/.workbuddy/session.jsonl"
    });
    let ev = parse_hook_payload(&wb_perm, None, None, None).unwrap();
    assert_eq!(ev.source.as_deref(), Some("WorkBuddy"));
    assert_eq!(ev.status.as_deref(), Some("waiting"));
    assert_eq!(ev.auto_type, Some(false));

    let codex_notify = json!({
        "type": "agent-turn-complete",
        "thread-id": "t1"
    });
    let ev2 = parse_hook_payload(&codex_notify, None, None, None).unwrap();
    assert_eq!(ev2.source.as_deref(), Some("Codex"));
    assert_eq!(ev2.session.as_deref(), Some("t1"));
    assert_eq!(ev2.status.as_deref(), Some("done"));

    // Codex approval-requested & interrupt (#128)
    let codex_wait = json!({
        "type": "approval-requested",
        "thread-id": "t2"
    });
    let ev_wait = parse_hook_payload(&codex_wait, None, None, None).unwrap();
    assert_eq!(ev_wait.source.as_deref(), Some("Codex"));
    assert_eq!(ev_wait.status.as_deref(), Some("waiting"));

    let codex_int = json!({
        "hook_event_name": "Interrupt",
        "session_id": "s-int"
    });
    let ev_int = parse_hook_payload(&codex_int, Some("Codex"), None, None).unwrap();
    assert_eq!(ev_int.status.as_deref(), Some("idle"));
    assert_eq!(ev_int.session.as_deref(), Some("s-int"));

    // Auto-approved PermissionRequest must not emit false waiting alert (#128)
    let auto_perm = json!({
        "hook_event_name": "PermissionRequest",
        "permission_mode": "bypassPermissions",
        "tool_name": "Bash"
    });
    assert!(parse_hook_payload(&auto_perm, Some("Codex"), None, None).is_none());

    // Generic Notification without approval type should not fake "waiting" (#128)
    let generic_notif = json!({
        "hook_event_name": "Notification",
        "notification_type": "info",
        "message": "背景索引完成"
    });
    let ev_info = parse_hook_payload(&generic_notif, Some("Claude"), None, None).unwrap();
    assert_eq!(ev_info.kind, "bubble");
    assert_eq!(ev_info.sound, Some(false));

    let idle_notif = json!({
        "hook_event_name": "Notification",
        "notification_type": "idle_prompt"
    });
    let ev_idle = parse_hook_payload(&idle_notif, Some("Claude"), None, None).unwrap();
    assert_eq!(ev_idle.status.as_deref(), Some("idle"));

    // Native DeepSeek Harness (dsh) session events
    let dsh_start = json!({
        "type": "turn/start",
        "session": "dsh:abc123",
        "source": "DeepSeek"
    });
    let ev_dsh_start = parse_hook_payload(&dsh_start, None, None, None).unwrap();
    assert_eq!(ev_dsh_start.status.as_deref(), Some("thinking"));
    assert_eq!(ev_dsh_start.session.as_deref(), Some("dsh:abc123"));

    let dsh_tool = json!({
        "type": "tool/call",
        "data": { "name": "edit_file" },
        "session": "dsh:abc123",
        "source": "DeepSeek"
    });
    let ev_dsh_tool = parse_hook_payload(&dsh_tool, None, None, None).unwrap();
    assert_eq!(ev_dsh_tool.status.as_deref(), Some("working"));
    assert_eq!(ev_dsh_tool.text.as_deref(), Some("Writing code…"));

    let dsh_end = json!({
        "type": "turn/end",
        "data": { "reason": { "kind": "completed" } },
        "session": "dsh:abc123",
        "source": "DeepSeek"
    });
    let ev_dsh_end = parse_hook_payload(&dsh_end, None, None, None).unwrap();
    assert_eq!(ev_dsh_end.status.as_deref(), Some("done"));

    // Verify native DSH Cordis bridge plugin + `.tgz` package materialize cleanly
    let plugin_dir = ensure_dsh_bridge_plugin(27420).expect("dsh-plugin should materialize");
    assert!(plugin_dir.join("package.json").is_file());
    assert!(plugin_dir.join("cordis.patch.yml").is_file());
    let tgz = std::fs::read(plugin_dir.join("dsh-cat.tgz")).expect("dsh-cat.tgz readable");
    assert!(tgz.len() > 2048 && tgz[0] == 0x1f && tgz[1] == 0x8b);
    let idx = std::fs::read_to_string(plugin_dir.join("index.js")).expect("index.js readable");
    assert!(idx.contains("session/event"));
    assert!(idx.contains("todo/write"));
    assert!(idx.contains("approval/asked"));
    assert!(idx.contains("turn/end"));

    // Cursor native hooks (`beforeSubmitPrompt`, `stop` with `status: aborted|completed|error`)
    let cur_abort = json!({
        "hook_event_name": "stop",
        "status": "aborted",
        "conversation_id": "cur-1"
    });
    let ev_cur_abort = parse_hook_payload(&cur_abort, Some("Cursor"), None, None).unwrap();
    assert_eq!(ev_cur_abort.source.as_deref(), Some("Cursor"));
    assert_eq!(ev_cur_abort.status.as_deref(), Some("idle"));

    // Windsurf native Cascade Hooks (`agent_action_name` + `trajectory_id`)
    let ws_write = json!({
        "agent_action_name": "pre_write_code",
        "trajectory_id": "traj-42"
    });
    let ev_ws_write = parse_hook_payload(&ws_write, None, None, None).unwrap();
    assert_eq!(ev_ws_write.source.as_deref(), Some("Windsurf"));
    assert_eq!(ev_ws_write.session.as_deref(), Some("traj-42"));
    assert_eq!(ev_ws_write.status.as_deref(), Some("working"));
    assert_eq!(ev_ws_write.text.as_deref(), Some("Writing code…"));

    let ws_done = json!({
        "agent_action_name": "post_cascade_response",
        "trajectory_id": "traj-42"
    });
    let ev_ws_done = parse_hook_payload(&ws_done, None, None, None).unwrap();
    assert_eq!(ev_ws_done.status.as_deref(), Some("done"));

    // Gemini CLI native hooks (`BeforeAgent`, `BeforeTool`, `AfterTool`, `AfterAgent`)
    let gem_before = json!({
        "hook_event_name": "BeforeAgent",
        "session_id": "gem-1"
    });
    let ev_gem_before = parse_hook_payload(&gem_before, Some("Gemini"), None, None).unwrap();
    assert_eq!(ev_gem_before.source.as_deref(), Some("Gemini"));
    assert_eq!(ev_gem_before.status.as_deref(), Some("working"));

    let gem_tool = json!({
        "hook_event_name": "BeforeTool",
        "tool_name": "write_file",
        "session_id": "gem-1"
    });
    let ev_gem_tool = parse_hook_payload(&gem_tool, Some("Gemini"), None, None).unwrap();
    assert_eq!(ev_gem_tool.status.as_deref(), Some("working"));
    assert_eq!(ev_gem_tool.text.as_deref(), Some("Writing code…"));

    let gem_after = json!({
        "hook_event_name": "AfterAgent",
        "session_id": "gem-1"
    });
    let ev_gem_after = parse_hook_payload(&gem_after, Some("Gemini"), None, None).unwrap();
    assert_eq!(ev_gem_after.status.as_deref(), Some("done"));

    // VS Code / GitHub Copilot (`ErrorOccurred`, `AgentStop`)
    let cop_err = json!({
        "hook_event_name": "ErrorOccurred",
        "session_id": "cop-1"
    });
    let ev_cop_err = parse_hook_payload(&cop_err, Some("Copilot"), None, None).unwrap();
    assert_eq!(ev_cop_err.status.as_deref(), Some("error"));

    let cop_stop = json!({
        "hook_event_name": "AgentStop",
        "session_id": "cop-1"
    });
    let ev_cop_stop = parse_hook_payload(&cop_stop, Some("Copilot"), None, None).unwrap();
    assert_eq!(ev_cop_stop.status.as_deref(), Some("done"));

    // OpenCode native bridge plugin materialization
    let oc_file = ensure_opencode_bridge_plugin(27420).expect("opencode plugin should materialize");
    let oc_js = std::fs::read_to_string(&oc_file).expect("cat.js readable");
    assert!(oc_js.contains("tool.execute.before"));
    assert!(oc_js.contains("session.idle"));
    assert!(oc_js.contains("permission.asked"));
}

#[test]
fn decodes_http_chunked_body() {
    let wire = b"7\r\n{\"ok\": \r\n5\r\ntrue}\r\n0\r\n\r\n";
    let mut cursor = BufReader::new(&wire[..]);
    let body = read_chunked_body(&mut cursor, 1024).unwrap();
    assert_eq!(std::str::from_utf8(&body).unwrap(), "{\"ok\": true}");
}

#[test]
fn update_settings_schema_includes_opacity() {
    let tools = tool_definitions();
    let arr = tools.as_array().expect("tool_definitions should be array");
    let update = arr
        .iter()
        .find(|t| t.get("name").and_then(|n| n.as_str()) == Some("update_settings"))
        .expect("update_settings tool missing");
    let props = update
        .get("inputSchema")
        .and_then(|s| s.get("properties"))
        .expect("properties missing");
    assert_eq!(
        props
            .get("opacity")
            .and_then(|p| p.get("type"))
            .and_then(|t| t.as_str()),
        Some("number")
    );
}

#[test]
fn cat_mcp_tools_work_without_dog_extensions() {
    let tools = tool_definitions();
    let arr = tools.as_array().expect("tool_definitions should be array");
    let names: Vec<&str> = arr
        .iter()
        .filter_map(|t| t.get("name").and_then(|n| n.as_str()))
        .collect();
    for expected in [
        "list_cats",
        "get_cat_schema",
        "upsert_cat",
        "patch_cat",
        "switch_cat",
        "delete_cat",
        "get_settings",
        "update_settings",
        "set_agent_status",
        "trigger_action",
    ] {
        assert!(names.contains(&expected), "missing MCP tool: {expected}");
    }
    assert!(!names.contains(&"upsert_pet"));

    let noop = || {};
    let noop_ev = |_ev: AgentCompanionEvent| {};
    let req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": "list_cats", "arguments": {} }
    });
    let resp = handle_jsonrpc(&req, &noop, &noop_ev).expect("response expected");
    assert_eq!(resp["result"]["isError"], json!(false));
    let payload: Value =
        serde_json::from_str(resp["result"]["content"][0]["text"].as_str().unwrap())
            .expect("valid JSON output");
    let cats = payload["cats"].as_array().expect("cats array");
    assert!(!cats.iter().any(|c| c["id"] == "shiba-inu" || c["id"] == "golden-retriever"));
}

#[cfg(feature = "plus")]
fn apply_3d(customs: &mut Vec<CatSkinConfig>, s: &mut AppSettings, args: Value) -> bool {
    apply_3d_settings(customs, s, &args).expect("call should be accepted")
}

fn fields(v: Value) -> serde_json::Map<String, Value> {
    v.as_object().unwrap().clone()
}

fn orange_skin(id: &str) -> CatSkinConfig {
    let mut cat = builtin_cats().remove(0);
    cat.id = id.to_string();
    cat.name = id.to_string();
    cat.builtin = false;
    cat.coat3d = Some("orange".to_string());
    cat
}

#[test]
#[cfg(feature = "plus")]
fn apply_3d_settings_from_a_coat_creates_a_skin_on_that_coat() {
    let mut customs = Vec::new();
    let mut s = AppSettings::default();
    let changed = apply_3d(
        &mut customs,
        &mut s,
        json!({
            "coat3d": "tabby",
            "coat3dColors": { "orange": {
                "eyeColor": "#5aa9c9", "rightEyeColor": "#E0A63A",
                "pawColor": "#f8f6ef", "accentColor": "#7ac7ff"
            } }
        }),
    );
    assert!(changed);
    assert_eq!(customs.len(), 1);
    let skin = &customs[0];
    assert_eq!((skin.name.as_str(), skin.coat3d.as_deref()), ("Custom", Some("orange")));
    let c = skin.coat3d_colors.as_ref().unwrap();
    assert_eq!(c.eye_color, "#5aa9c9");
    assert_eq!(c.right_eye_color, "#e0a63a");
    assert_eq!(c.paw_color, "#f8f6ef");
    assert_eq!(c.accent_color, "#7ac7ff");
    assert_eq!((c.arm_color.as_str(), c.ear_color.as_str()), ("", ""));
    // coat3dColors decides what shows; the built-in coat's tweaks stay untouched.
    assert_eq!((s.coat_3d.as_str(), s.cat_breed.as_str()), (COAT_SKIN, skin.id.as_str()));
    assert!(s.coat_3d_colors.is_empty());

    // coat3d alone only picks the coat.
    assert!(!apply_3d(&mut customs, &mut s, json!({ "coat3d": "black-gold" })));
    assert_eq!(s.coat_3d, "black-green");
}

#[test]
#[cfg(feature = "plus")]
fn coat_colors_twice_from_coat_edits_one_skin() {
    let mut customs = Vec::new();
    let mut s = AppSettings { coat_3d: "orange".to_string(), ..Default::default() };
    apply_3d(&mut customs, &mut s, json!({ "coat3dColors": { "orange": { "earColor": "#111111" } } }));
    apply_3d(&mut customs, &mut s, json!({ "coat3dColors": { "orange": { "eyeColor": "#222222" } } }));
    assert_eq!(customs.len(), 1);
    let skin = &customs[0];
    assert_eq!(skin.coat3d.as_deref(), Some("orange"));
    let c = skin.coat3d_colors.as_ref().unwrap();
    assert_eq!((c.ear_color.as_str(), c.eye_color.as_str()), ("#111111", "#222222"));
    assert_eq!((s.coat_3d.as_str(), s.cat_breed.as_str()), (COAT_SKIN, skin.id.as_str()));

    // A field '' goes back to the coat's colour; another coat rebases the showing skin.
    apply_3d(&mut customs, &mut s, json!({ "coat3dColors": { "orange": { "earColor": "" } } }));
    assert_eq!(customs[0].coat3d_colors.as_ref().unwrap().ear_color, "");
    apply_3d(&mut customs, &mut s, json!({ "coat3dColors": { "tabby": { "pawColor": "#fff" } } }));
    assert_eq!(customs.len(), 1);
    assert_eq!(customs[0].coat3d.as_deref(), Some("tabby"));
    let c = customs[0].coat3d_colors.as_ref().unwrap();
    assert_eq!((c.paw_color.as_str(), c.eye_color.as_str()), ("#ffffff", ""));

    // From a built-in coat again: a second skin "Custom (1)".
    s.coat_3d = "white".to_string();
    apply_3d(&mut customs, &mut s, json!({ "coat3dColors": { "white": { "eyeColor": "#333333" } } }));
    assert_eq!(customs[1].name, "Custom (1)");
    assert_eq!(s.cat_breed, customs[1].id);
}

#[test]
#[cfg(feature = "plus")]
fn coat_colors_null_clears_showing_custom_tweaks() {
    let mut customs = vec![orange_skin("mine")];
    customs[0].coat3d_colors = Some(crate::config::Coat3dColors { eye_color: "#5aa9c9".into(), ..Default::default() });
    let mut s = AppSettings { coat_3d: COAT_SKIN.to_string(), cat_breed: "mine".to_string(), ..Default::default() };
    assert!(!apply_3d(&mut customs, &mut s, json!({ "coat3dColors": { "tabby": null } })));
    assert!(customs[0].coat3d_colors.is_some());
    assert!(apply_3d(&mut customs, &mut s, json!({ "coat3dColors": { "orange": null } })));
    assert_eq!(customs[0].coat3d_colors, None);
    assert_eq!(customs[0].coat3d.as_deref(), Some("orange"));
}

#[test]
fn coat_colors_two_coats_rejected() {
    let mut customs = Vec::new();
    let mut s = AppSettings { coat_3d: "orange".to_string(), ..Default::default() };
    let before = s.clone();
    for bad in [
        json!({ "coat3dColors": { "orange": { "eyeColor": "#5aa9c9" }, "tabby": { "eyeColor": "#5aa9c9" } } }),
        json!({ "coat3dColors": {} }),
        json!({ "coat3dColors": { "dragon": { "eyeColor": "#5aa9c9" } } }),
        json!({ "coat3dColors": { "orange": { "eyeColor": "#12345" } } }),
        json!({ "coat3dColors": { "orange": { "eyeColor": "red" } } }),
        json!({ "coat3dColors": { "orange": { "eyeColor": null } } }),
        json!({ "coat3dColors": { "orange": { "furColor": "#ffffff" } } }),
        json!({ "coat3dColors": { "orange": "#ffffff" } }),
        json!({ "coat3dColors": [] }),
        json!({ "coat3d": "dragon" }),
        json!({ "coat3d": "custom" }),
        json!({ "coat3d": "skin" }),
        json!({ "coat3d": 3 }),
        json!({ "coat3d": "" }),
        json!({ "coat3d": null }),
        json!({ "coat3dColors": { "black-gold": { "eyeColor": "#5aa9c9" } } }),
        // A good part does not slip through when another part is bad.
        json!({ "coat3d": "tabby", "coat3dColors": { "orange": { "eyeColor": "red" } } }),
    ] {
        let err = apply_3d_settings(&mut customs, &mut s, &bad);
        assert!(err.is_err(), "{bad}");
        assert_eq!(s, before, "{bad}");
        assert!(customs.is_empty(), "{bad}");
    }
}

#[test]
fn patch_cat_on_builtin_creates_custom_then_custom_1() {
    let mut customs = Vec::new();
    let patch = fields(json!({ "furColor": "#123456" }));
    let (first, status) = write_skin(&mut customs, "black", &patch, true).unwrap();
    assert_eq!((first.name.as_str(), status), ("Custom", "created"));
    let (second, _) = write_skin(&mut customs, "black", &patch, true).unwrap();
    assert_eq!(second.name, "Custom (1)");
    assert_ne!(first.id, second.id);
    assert_eq!(first.fur_color, "#123456");
    assert_eq!(first.pupil_color, builtin_cats()[0].pupil_color, "the copy keeps the built-in's look");
    assert_eq!(builtin_cats()[0].fur_color, "#141314");
    // upsert with a built-in id or a new id creates too; the agent's own name and id are kept.
    let tiger = fields(json!({ "id": "bengal-tiger", "name": "Tiger", "furColor": "#f49235" }));
    let (saved, status) = write_skin(&mut customs, "bengal-tiger", &tiger, false).unwrap();
    assert_eq!((saved.id.as_str(), saved.name.as_str(), status), ("bengal-tiger", "Tiger", "created"));
}

#[test]
fn patch_cat_on_custom_saves_over_it() {
    let mut customs = Vec::new();
    let tiger = fields(json!({ "id": "bengal-tiger", "name": "Tiger", "furColor": "#f49235" }));
    write_skin(&mut customs, "bengal-tiger", &tiger, false).unwrap();
    let (saved, status) =
        write_skin(&mut customs, "bengal-tiger", &fields(json!({ "furColor": "#000000" })), true).unwrap();
    assert_eq!((saved.id.as_str(), saved.name.as_str(), status), ("bengal-tiger", "Tiger", "saved"));
    assert_eq!(customs.len(), 1);
    assert_eq!(customs[0].fur_color, "#000000");
    // A full upsert (merge: false) without a name keeps the name.
    write_skin(&mut customs, "bengal-tiger", &fields(json!({ "furColor": "#111111" })), false).unwrap();
    assert_eq!((customs.len(), customs[0].name.as_str()), (1, "Tiger"));
    // A coat-based skin from upsert needs no drawn-skin fields.
    let (coat, _) =
        write_skin(&mut customs, "fox", &fields(json!({ "coat3d": "orange", "coat3dColors": { "eyeColor": "#5aa9c9" } })), false)
            .unwrap();
    assert_eq!((coat.coat3d.as_deref(), coat.name.as_str()), (Some("orange"), "Custom"));
}

#[test]
fn drawn_colour_patch_on_coat_skin_rejected() {
    let mut customs = vec![orange_skin("mine")];
    let err = write_skin(&mut customs, "mine", &fields(json!({ "furColor": "#123456" })), true).unwrap_err();
    assert!(err.contains("orange") && err.contains("coat3d"), "{err}");
    let (saved, _) =
        write_skin(&mut customs, "mine", &fields(json!({ "furColor": "#123456", "coat3d": null })), true).unwrap();
    assert_eq!((saved.coat3d, saved.fur_color.as_str()), (None, "#123456"));
}

#[test]
fn switch_cat_rejects_builtin() {
    let customs = vec![orange_skin("mine")];
    let err = custom_id(&customs, "black").unwrap_err();
    assert!(err.contains("tuxedo") && err.contains("coat3d"), "{err}");
    assert_eq!(custom_id(&customs, " Mine ").unwrap(), "mine");
    let mut s = AppSettings::default();
    show_skin(&mut s, "mine");
    assert_eq!(showing_custom(&customs, &s), Some(0));
}

#[test]
fn name_tag_text_writes_cat_key() {
    let mut s = AppSettings::default();
    apply_name_tag(&mut s, Some("Mochi"), Some("gold"), true);
    let tag = &s.cat_name_tags[crate::config::NAME_TAG_KEY];
    assert_eq!((tag.name.as_str(), tag.material.as_str()), ("Mochi", "gold"));
    assert_eq!(s.cat_name_tags.len(), 1);
    assert_eq!((s.neckwear.as_str(), s.collar_color.as_str()), ("collar", "red"));
}

#[test]
fn cat_skin_schema_has_tail_bands() {
    assert_eq!(cat_skin_properties_schema()["tailBands"]["type"], "boolean");
}

#[test]
fn update_settings_schema_has_3d_fields() {
    let tools = tool_definitions();
    let tool = |name: &str| {
        tools
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == name)
            .unwrap_or_else(|| panic!("{name} tool missing"))
    };
    let update = tool("update_settings");
    let props = &update["inputSchema"]["properties"];
    assert!(props.get("renderer").is_none());
    assert!(props.get("headphoneMode").is_none());
    assert_eq!(props["keyboardLayout"]["enum"], json!(["65", "tkl", "108"]));
    // K75: names or a hex colour.
    assert!(props["collarColor"].get("enum").is_none());
    assert!(props["collarColor"]["description"].as_str().unwrap().contains("#rrggbb"));
    let coats = props["coat3d"]["enum"].as_array().expect("coat3d enum");
    assert_eq!(coats.len(), crate::config::MODEL_COAT_IDS.len());
    assert!(!coats.contains(&json!("")) && !coats.contains(&json!("black-gold")));
    for id in crate::config::MODEL_COAT_IDS {
        assert!(coats.contains(&json!(id)), "coat3d enum misses {id}");
        let tweak = &props["coat3dColors"]["properties"][id];
        assert_eq!(tweak["type"], json!(["object", "null"]), "{id}");
        assert_eq!(tweak["properties"].as_object().unwrap().len(), 16, "{id}");
        for field in ["armColor", "accentColor", "bodyColor", "patchAColor", "leftEyeColor"] {
            assert!(tweak["properties"][field].is_object(), "{id}.{field}");
        }
        let style = &props["coat3dStyle"]["properties"][id];
        assert_eq!(style["type"], json!(["object", "null"]), "{id}");
        assert_eq!(style["properties"]["marking"]["enum"].as_array().unwrap().len(), 10, "{id}: nine and null");
    }
    for (name, skin) in [("upsert_cat", "cat"), ("patch_cat", "patch")] {
        let style = &tool(name)["inputSchema"]["properties"][skin]["properties"]["coat3dStyle"];
        for field in ["marking", "chest", "face", "points", "armMarking", "markingOpacity", "patchesOpacity", "pointsOpacity"] {
            assert!(style["properties"][field].is_object(), "{name}.{field}");
        }
    }
    for name in ["get_settings", "update_settings"] {
        let text = tool(name)["description"].as_str().unwrap().to_string();
        assert!(text.contains("3D"), "{name} description should mention the 3D cat");
    }
}
