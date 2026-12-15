# K8: Replace the localhost MCP/hook server with CLI + local socket (deferred to the end)

Status: missing

## Notes

`start_http_mcp_server` (`src-tauri/src/mcp.rs:2472`) always binds 127.0.0.1:27420 with no token; header checks at `mcp.rs:51-135`. Since `aa0e9ed` it refuses every request until `mcpEnabled` is turned on (off by default), which also gates the agent companion, and the port is now bound only while `mcpEnabled` is on (`sync_http_mcp_server`), so a default install listens on nothing and no longer collides with another KuroCat build on 27420. Target: hooks call `<app> notify --status …`, MCP clients spawn `<app> --mcp`; both forward to the running app over a Unix socket / single-instance channel. Minimum fallback: a per-session token like the one in the deleted OBS server (`git show 00255eb:src-tauri/src/obs.rs`, lines 54-110)
