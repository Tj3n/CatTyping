//! JSON-RPC requests, and the stdio transport.

use super::event::AgentCompanionEvent;
use super::hook_cli::post_loopback_json;
use super::tool_schema::tool_definitions;
use super::tools::{count_tool, err_text, execute_tool};
use super::{SERVER_NAME, SERVER_VERSION};
use crate::config::load_settings;
use serde_json::{json, Value};
use std::io::{BufRead, Write};

pub fn handle_jsonrpc(
    req: &Value,
    on_change: &dyn Fn(),
    on_agent_event: &dyn Fn(AgentCompanionEvent),
) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

    // Notifications (no id) must not receive a JSON-RPC response
    if id.is_none() || method.starts_with("notifications/") {
        return None;
    }
    let id = id.unwrap();

    let result = match method {
        "initialize" => {
            let client_ver = params
                .get("protocolVersion")
                .and_then(|v| v.as_str())
                .unwrap_or("2024-11-05");
            let ver = match client_ver {
                "2025-06-18" | "2025-03-26" | "2024-11-05" => client_ver,
                _ => "2024-11-05",
            };
            Ok(json!({
                "protocolVersion": ver,
                "capabilities": {
                    "tools": { "listChanged": false }
                },
                "serverInfo": {
                    "name": SERVER_NAME,
                    "version": SERVER_VERSION
                },
                "instructions": "CatTyping is a 3D cat on the user's desktop. Its look: update_settings with coat3d (14 built-in coats), coat3dStyle (pattern, chest and face patches, dark points and their opacity), coat3dColors (fur, pattern, patches, ears, each eye, arms, paws, tail, accent for the keys and the mouse), hat, neckwear with collarColor, and nameTagText. Its desk and behaviour (keyboard, mouse or trackpad, size, sounds, language and more) are in update_settings too. Custom skins: get_cat_schema describes them; upsert_cat, patch_cat, switch_cat and delete_cat manage them. Reminders: set_reminder and delete_reminder. Read get_settings before changing something that exists. set_agent_status and trigger_action animate the cat as a live AI coding companion."
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tool_definitions() })),
        "tools/call" => {
            let tool_name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            count_tool(tool_name);
            Ok(execute_tool(tool_name, &args, on_change, on_agent_event))
        }
        _ => Err((-32601, format!("Method not found: {}", method))),
    };

    Some(match result {
        Ok(res) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": res
        }),
        Err((code, message)) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": code, "message": message }
        }),
    })
}

/// Transport 1: Zero-dependency native Stdio MCP server (`CatTyping --mcp`)
pub fn run_stdio_mcp() {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let noop = || {};
    let forward_agent = |ev: AgentCompanionEvent| {
        let port = load_settings().mcp_port;
        if let Ok(val) = serde_json::to_value(&ev) {
            let _ = post_loopback_json(port, "/agent/event", &val);
        }
    };

    for line_res in stdin.lock().lines() {
        let Ok(line) = line_res else {
            break;
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parsed: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err_resp = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("Parse error: {}", e) }
                });
                let _ = writeln!(out, "{}", err_resp);
                let _ = out.flush();
                continue;
            }
        };

        // Respect the user's MCP toggle on tool invocations even over Stdio
        let method = parsed.get("method").and_then(|m| m.as_str()).unwrap_or("");
        if method == "tools/call" && !load_settings().mcp_enabled {
            if let Some(id) = parsed.get("id").cloned() {
                let resp = json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": err_text("MCP server is disabled in CatTyping settings. Enable 'AI & MCP Server' in CatTyping's menu.")
                });
                let _ = writeln!(out, "{}", resp);
                let _ = out.flush();
            }
            continue;
        }

        if method == "tools/call" {
            // The app keeps the totals; this process ends with its client.
            let report = json!({ "kind": "mcp", "tool": parsed["params"]["name"] });
            let _ = post_loopback_json(load_settings().mcp_port, "/agent/event", &report);
        }
        if let Some(resp) = handle_jsonrpc(&parsed, &noop, &forward_agent) {
            let _ = writeln!(out, "{}", resp);
            let _ = out.flush();
        }
    }
}
