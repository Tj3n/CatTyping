//! Reading an HTTP request within limits, checking its headers, and writing the answer.

use std::io::{BufRead, Read, Write};
use std::net::TcpStream;

pub(super) const MAX_HTTP_HEADER_COUNT: usize = 64;
pub(super) const MAX_HTTP_LINE_BYTES: usize = 8 * 1024;

/// Reads a single `\n`-terminated HTTP line capped at `max_bytes` to prevent unbounded
/// header-line memory exhaustion from malformed or malicious local requests.
pub(crate) fn read_line_bounded<R: BufRead>(
    reader: &mut R,
    max_bytes: usize,
) -> Result<Option<String>, &'static str> {
    let mut raw = Vec::new();
    let mut limited = reader.take((max_bytes as u64).saturating_add(1));
    let n = limited.read_until(b'\n', &mut raw).map_err(|_| "io")?;
    if n == 0 {
        return Ok(None);
    }
    if raw.len() > max_bytes {
        return Err("line_too_long");
    }
    Ok(Some(String::from_utf8_lossy(&raw).into_owned()))
}

/// Strictly parses a loopback `Host` / URL authority (`127.0.0.1`, `localhost`, or `[::1]`)
/// with an optional numeric port (`1..=65535`). Rejects userinfo (`@`), whitespace, paths,
/// control characters, look-alike hosts, and non-numeric port suffixes.
pub(crate) fn parse_loopback_authority(authority: &str) -> Option<(&str, Option<u16>)> {
    let s = authority.trim();
    if s.is_empty()
        || s.bytes().any(|b| {
            b.is_ascii_control()
                || b.is_ascii_whitespace()
                || matches!(b, b'@' | b'/' | b'\\' | b'?' | b'#')
        })
    {
        return None;
    }

    let (host, port_str_opt) = if let Some(rest) = s.strip_prefix('[') {
        let (h, after) = rest.split_once(']')?;
        if after.is_empty() {
            (h, None)
        } else {
            let p = after.strip_prefix(':')?;
            (h, Some(p))
        }
    } else if let Some((h, p)) = s.split_once(':') {
        // Reject multiple colons on non-bracketed hosts.
        if p.contains(':') {
            return None;
        }
        (h, Some(p))
    } else {
        (s, None)
    };

    let canonical_host = match host.to_ascii_lowercase().as_str() {
        "127.0.0.1" => "127.0.0.1",
        "localhost" => "localhost",
        "::1" => "::1",
        _ => return None,
    };

    let port = match port_str_opt {
        None => None,
        Some(p) => {
            if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let parsed = p.parse::<u16>().ok()?;
            if parsed == 0 {
                return None;
            }
            Some(parsed)
        }
    };

    Some((canonical_host, port))
}

/// Validates an incoming loopback MCP/Hook HTTP request:
/// - `Host` MUST be present and strictly match a loopback authority on `bound_port` (blocks DNS rebinding).
/// - `Origin` MUST be absent (non-browser MCP/Hook clients do not send browser `Origin`; blocks all browser CSRF/cross-origin & cross-port localhost web calls).
/// - `Sec-Fetch-Site`, if present, MUST be `"none"` (direct user address-bar visit to `/health`; rejects `cross-site`, `same-site`, and webpage `same-origin` subresource calls).
pub(crate) fn validate_mcp_request_headers(
    bound_port: u16,
    host: Option<&str>,
    origin: Option<&str>,
    sec_fetch_site: Option<&str>,
) -> bool {
    let Some(h) = host else {
        return false;
    };
    let Some((_, Some(host_port))) = parse_loopback_authority(h) else {
        return false;
    };
    if host_port != bound_port {
        return false;
    }
    if origin.is_some() {
        return false;
    }
    if let Some(sfs) = sec_fetch_site {
        if !sfs.trim().eq_ignore_ascii_case("none") {
            return false;
        }
    }
    true
}

pub(crate) fn is_json_content_type(content_type: Option<&str>) -> bool {
    let Some(raw) = content_type else {
        return false;
    };
    let media_type = raw.split(';').next().unwrap_or("").trim();
    media_type.eq_ignore_ascii_case("application/json")
}

pub(super) fn write_http_response_with_headers(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    extra_headers: &str,
    body: &str,
) {
    let resp = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n{}Connection: close\r\n\r\n{}",
        status,
        content_type,
        body.len(),
        extra_headers,
        body
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

pub(super) fn write_http_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &str) {
    write_http_response_with_headers(stream, status, content_type, "", body);
}

pub(super) fn read_chunked_body<R: BufRead>(reader: &mut R, max_bytes: usize) -> Result<Vec<u8>, &'static str> {
    let mut out = Vec::new();
    loop {
        let Some(size_line) = read_line_bounded(reader, 1024)? else {
            return Err("eof");
        };
        let hex_part = size_line.split(';').next().unwrap_or("").trim();
        let chunk_len = usize::from_str_radix(hex_part, 16).map_err(|_| "bad_chunk")?;
        if chunk_len == 0 {
            // Drain trailing CRLF / optional trailer headers (bounded)
            for _ in 0..32 {
                match read_line_bounded(reader, 1024) {
                    Ok(Some(trailer)) if !trailer.trim().is_empty() => continue,
                    _ => break,
                }
            }
            return Ok(out);
        }
        if out.len().saturating_add(chunk_len) > max_bytes {
            return Err("too_large");
        }
        let start = out.len();
        out.resize(start + chunk_len, 0);
        reader
            .read_exact(&mut out[start..])
            .map_err(|_| "io")?;
        let mut crlf = [0u8; 2];
        let _ = reader.read_exact(&mut crlf);
    }
}

pub(super) fn read_http_body<R: BufRead>(
    reader: &mut R,
    content_length: usize,
    is_chunked: bool,
    max_bytes: usize,
) -> Result<Vec<u8>, &'static str> {
    if is_chunked {
        return read_chunked_body(reader, max_bytes);
    }
    if content_length > max_bytes {
        return Err("too_large");
    }
    let mut buf = vec![0u8; content_length];
    if content_length > 0 {
        reader.read_exact(&mut buf).map_err(|_| "io")?;
    }
    Ok(buf)
}
