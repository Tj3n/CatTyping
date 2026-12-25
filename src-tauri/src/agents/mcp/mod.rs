//! The MCP server (stdio and loopback HTTP) and the hook reports agents send: parsing them, the `--hook` command line
//! and the bridge plugins for DeepSeek Harness and OpenCode.

mod dsh_plugin;
mod event;
mod hook_cli;
mod hook_command;
mod hook_details;
mod hook_fields;
mod hook_payload;
mod http;
mod http_conn;
mod http_request;
mod opencode_plugin;
mod reminder_tool;
mod rpc;
mod settings_tool;
#[cfg(test)]
mod tests;
mod tgz;
mod tool_schema;
mod tools;

pub use dsh_plugin::ensure_dsh_bridge_plugin;
pub use event::AgentCompanionEvent;
pub use hook_cli::run_hook_cli;
pub use hook_fields::tool_group;
#[cfg(test)]
pub use hook_payload::parse_hook_payload;
pub use http::{set_remote_hook_wanted, start_http_mcp_server, sync_http_mcp_server};
pub use opencode_plugin::ensure_opencode_bridge_plugin;
pub use rpc::run_stdio_mcp;

const SERVER_NAME: &str = "cat";
const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");
