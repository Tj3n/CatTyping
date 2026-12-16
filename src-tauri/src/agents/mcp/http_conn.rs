//! One HTTP connection: who may ask, then the routes.

use super::event::{sanitize_direct_agent_event, AgentCompanionEvent};
use super::hook_payload::parse_hook_payload_with_session;
use super::http_request::{
    is_json_content_type, read_http_body, read_line_bounded, validate_mcp_request_headers, write_http_response,
    write_http_response_with_headers, MAX_HTTP_HEADER_COUNT, MAX_HTTP_LINE_BYTES,
};
use super::rpc::handle_jsonrpc;
use super::tools::count_tool;
use super::{SERVER_NAME, SERVER_VERSION};
use serde_json::{json, Value};
use std::io::BufReader;
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub(super) fn handle_http_conn(
    mut stream: TcpStream,
    bound_port: u16,
    hook_only: bool,
    enabled: &AtomicBool,
    on_change: &dyn Fn(),
    on_agent_event: &dyn Fn(AgentCompanionEvent),
) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });

    let request_line = match read_line_bounded(&mut reader, MAX_HTTP_LINE_BYTES) {
        Ok(Some(line)) if !line.trim().is_empty() => line,
        _ => return,
    };
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() < 2 {
        return;
    }
    let method = parts[0];
    let raw_target = parts[1];
    let (path, query) = raw_target.split_once('?').unwrap_or((raw_target, ""));

    let mut content_length: usize = 0;
    let mut is_chunked = false;
    let mut host: Option<String> = None;
    let mut duplicate_host = false;
    let mut origin: Option<String> = None;
    let mut sec_fetch_site: Option<String> = None;
    let mut content_type: Option<String> = None;
    let mut header_count = 0usize;
    loop {
        if header_count >= MAX_HTTP_HEADER_COUNT {
            write_http_response(
                &mut stream,
                "431 Request Header Fields Too Large",
                "application/json; charset=utf-8",
                r#"{"error":"Too many headers"}"#,
            );
            return;
        }
        let header = match read_line_bounded(&mut reader, MAX_HTTP_LINE_BYTES) {
            Ok(Some(line)) => line,
            Ok(None) => break,
            Err("line_too_long") => {
                write_http_response(
                    &mut stream,
                    "431 Request Header Fields Too Large",
                    "application/json; charset=utf-8",
                    r#"{"error":"Header line too long"}"#,
                );
                return;
            }
            Err(_) => return,
        };
        let trimmed = header.trim();
        if trimmed.is_empty() {
            break;
        }
        header_count += 1;
        if let Some((k, v)) = trimmed.split_once(':') {
            let val = v.trim();
            if k.eq_ignore_ascii_case("content-length") {
                content_length = val.parse().unwrap_or(0);
            } else if k.eq_ignore_ascii_case("transfer-encoding")
                && val.to_ascii_lowercase().contains("chunked")
            {
                is_chunked = true;
            } else if k.eq_ignore_ascii_case("host") {
                if host.is_some() {
                    duplicate_host = true;
                } else {
                    host = Some(val.to_string());
                }
            } else if k.eq_ignore_ascii_case("origin") {
                origin = Some(val.to_string());
            } else if k.eq_ignore_ascii_case("sec-fetch-site") {
                sec_fetch_site = Some(val.to_string());
            } else if k.eq_ignore_ascii_case("content-type") {
                content_type = Some(val.to_string());
            }
        }
    }

    // Block all browser-originated (CSRF / cross-origin / cross-port) and DNS-rebinding requests
    // before handling OPTIONS, enabled checks, or any route.
    if duplicate_host
        || !validate_mcp_request_headers(
            bound_port,
            host.as_deref(),
            origin.as_deref(),
            sec_fetch_site.as_deref(),
        )
    {
        write_http_response(
            &mut stream,
            "403 Forbidden",
            "application/json; charset=utf-8",
            r#"{"error":"Forbidden origin or host"}"#,
        );
        return;
    }

    if method == "OPTIONS" {
        write_http_response_with_headers(
            &mut stream,
            "405 Method Not Allowed",
            "application/json; charset=utf-8",
            "Allow: GET, POST, DELETE\r\n",
            r#"{"error":"Method not allowed"}"#,
        );
        return;
    }

    if !enabled.load(Ordering::Relaxed) {
        write_http_response(
            &mut stream,
            "403 Forbidden",
            "application/json; charset=utf-8",
            r#"{"error":"MCP server is disabled in CatTyping settings"}"#,
        );
        return;
    }

    // The remote-agent tunnel listener only takes agent reports, never MCP calls.
    if hook_only && !(method == "POST" && (path == "/hook" || path == "/agent/event")) {
        write_http_response(
            &mut stream,
            "404 Not Found",
            "application/json; charset=utf-8",
            r#"{"error":"Not found. This port only accepts POST /hook and POST /agent/event"}"#,
        );
        return;
    }

    if method == "GET" && (path == "/health" || path == "/") {
        let body = json!({
            "ok": true,
            "name": SERVER_NAME,
            "version": SERVER_VERSION,
            "mcpEndpoint": "/mcp",
            "hookEndpoint": "/hook",
            "agentEventEndpoint": "/agent/event"
        })
        .to_string();
        write_http_response(&mut stream, "200 OK", "application/json; charset=utf-8", &body);
        return;
    }

    if method == "GET" && path == "/mcp" {
        // MCP Streamable HTTP spec: return 405 when server does not open unsolicited SSE streams
        write_http_response_with_headers(
            &mut stream,
            "405 Method Not Allowed",
            "application/json; charset=utf-8",
            "Allow: POST, DELETE\r\n",
            r#"{"error":"Use POST /mcp for JSON-RPC requests"}"#,
        );
        return;
    }

    if method == "DELETE" && path == "/mcp" {
        write_http_response(&mut stream, "204 No Content", "text/plain", "");
        return;
    }

    if method == "POST" && (path == "/hook" || path == "/agent/event") {
        if !is_json_content_type(content_type.as_deref()) {
            write_http_response(
                &mut stream,
                "415 Unsupported Media Type",
                "application/json; charset=utf-8",
                r#"{"error":"Content-Type must be application/json"}"#,
            );
            return;
        }
        let buf = match read_http_body(&mut reader, content_length, is_chunked, 512 * 1024) {
            Ok(b) => b,
            Err("too_large") => {
                write_http_response(
                    &mut stream,
                    "413 Payload Too Large",
                    "application/json",
                    r#"{"error":"Payload too large"}"#,
                );
                return;
            }
            Err(_) => return,
        };
        let parsed: Value = if buf.is_empty() {
            json!({})
        } else {
            match serde_json::from_slice(&buf) {
                Ok(v) => v,
                Err(e) => {
                    let body = json!({ "ok": false, "error": format!("Invalid JSON: {}", e) }).to_string();
                    write_http_response(&mut stream, "400 Bad Request", "application/json; charset=utf-8", &body);
                    return;
                }
            }
        };

        let mut source_q: Option<String> = None;
        let mut session_q: Option<String> = None;
        let mut event_q: Option<String> = None;
        for pair in query.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                if k == "source" && !v.is_empty() {
                    source_q = Some(v.to_string());
                } else if k == "session" && !v.is_empty() {
                    session_q = Some(v.to_string());
                } else if (k == "event" || k == "status") && !v.is_empty() {
                    event_q = Some(v.to_string());
                }
            }
        }

        let dispatched = if path == "/agent/event" && !hook_only && parsed["kind"] == "mcp" {
            // A `--mcp` process reports a tool call it ran, only for the totals.
            count_tool(parsed["tool"].as_str().unwrap_or(""));
            None
        } else if path == "/agent/event" {
            if let Ok(mut ev) = serde_json::from_value::<AgentCompanionEvent>(parsed.clone()) {
                if ev.session.is_none() {
                    ev.session = session_q.clone();
                }
                sanitize_direct_agent_event(ev).map(|mut clean| {
                    clean.remote = hook_only.then_some(true);
                    on_agent_event(clean.clone());
                    clean
                })
            } else {
                parse_hook_payload_with_session(
                    &parsed,
                    source_q.as_deref(),
                    session_q.as_deref(),
                    event_q.as_deref(),
                    None,
                )
                .map(|mut ev| {
                    ev.remote = hook_only.then_some(true);
                    on_agent_event(ev.clone());
                    ev
                })
            }
        } else {
            parse_hook_payload_with_session(
                &parsed,
                source_q.as_deref(),
                session_q.as_deref(),
                event_q.as_deref(),
                None,
            )
            .map(|mut ev| {
                ev.remote = hook_only.then_some(true);
                on_agent_event(ev.clone());
                ev
            })
        };

        let body = json!({
            "ok": true,
            "dispatched": dispatched.is_some(),
            "event": dispatched
        })
        .to_string();
        write_http_response(&mut stream, "200 OK", "application/json; charset=utf-8", &body);
        return;
    }

    if method == "POST" && (path == "/mcp" || path == "/") {
        if !is_json_content_type(content_type.as_deref()) {
            write_http_response(
                &mut stream,
                "415 Unsupported Media Type",
                "application/json; charset=utf-8",
                r#"{"error":"Content-Type must be application/json"}"#,
            );
            return;
        }
        let buf = match read_http_body(&mut reader, content_length, is_chunked, 2 * 1024 * 1024) {
            Ok(b) => b,
            Err("too_large") => {
                write_http_response(
                    &mut stream,
                    "413 Payload Too Large",
                    "application/json",
                    r#"{"error":"Payload too large"}"#,
                );
                return;
            }
            Err(_) => return,
        };
        let parsed: Value = match serde_json::from_slice(&buf) {
            Ok(v) => v,
            Err(e) => {
                let err = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("Parse error: {}", e) }
                })
                .to_string();
                write_http_response(&mut stream, "400 Bad Request", "application/json; charset=utf-8", &err);
                return;
            }
        };

        if let Some(arr) = parsed.as_array() {
            let mut responses = Vec::new();
            for item in arr {
                if let Some(resp) = handle_jsonrpc(item, on_change, on_agent_event) {
                    responses.push(resp);
                }
            }
            if responses.is_empty() {
                write_http_response(&mut stream, "202 Accepted", "application/json", "");
            } else {
                let body = serde_json::to_string(&responses).unwrap_or_else(|_| "[]".to_string());
                write_http_response(&mut stream, "200 OK", "application/json; charset=utf-8", &body);
            }
        } else if let Some(resp) = handle_jsonrpc(&parsed, on_change, on_agent_event) {
            let body = resp.to_string();
            write_http_response(&mut stream, "200 OK", "application/json; charset=utf-8", &body);
        } else {
            write_http_response(&mut stream, "202 Accepted", "application/json", "");
        }
        return;
    }

    write_http_response(
        &mut stream,
        "404 Not Found",
        "application/json; charset=utf-8",
        r#"{"error":"Not found. Use POST /mcp, POST /hook, POST /agent/event, or GET /health"}"#,
    );
}
