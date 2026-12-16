//! The loopback HTTP listeners: bound only while MCP is on.

use super::event::AgentCompanionEvent;
use super::http_conn::handle_http_conn;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

const MAX_CONCURRENT_MCP_CONNS: usize = 64;

static ACTIVE_MCP_CONNS: AtomicUsize = AtomicUsize::new(0);

struct McpConnGuard;

impl Drop for McpConnGuard {
    fn drop(&mut self) {
        ACTIVE_MCP_CONNS.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Transport 2: Lightweight loopback-only Streamable HTTP MCP + Agent Hook endpoint
/// (`http://127.0.0.1:<port>/mcp`, `/hook`, `/agent/event`, `/health`).
///
/// The port is bound only while MCP is enabled; call [`sync_http_mcp_server`] whenever the
/// `enabled` flag changes. A second, hook-only listener serves remote agents' SSH tunnels
/// (`remote.rs`) while any tunnel is wanted.
pub fn start_http_mcp_server<F, G>(
    port: u16,
    enabled: Arc<AtomicBool>,
    on_change: F,
    on_agent_event: G,
) where
    F: Fn() + Send + Sync + 'static,
    G: Fn(AgentCompanionEvent) + Send + Sync + 'static,
{
    start_http_servers(
        port,
        crate::agents::remote::LOCAL_HOOK_PORT,
        crate::agents::remote::REMOTE_HOOK_PORT,
        enabled,
        on_change,
        on_agent_event,
    );
}

pub(super) fn start_http_servers<F, G>(
    port: u16,
    hook_port: u16,
    hook_host_port: u16,
    enabled: Arc<AtomicBool>,
    on_change: F,
    on_agent_event: G,
) where
    F: Fn() + Send + Sync + 'static,
    G: Fn(AgentCompanionEvent) + Send + Sync + 'static,
{
    let _ = HTTP_SERVER.set(HttpServerCtx {
        port: if port == 0 { 27420 } else { port },
        hook_port,
        hook_host_port,
        enabled,
        on_change: Arc::new(on_change),
        on_agent_event: Arc::new(on_agent_event),
    });
    sync_http_mcp_server();
}

struct HttpServerCtx {
    port: u16,
    /// Hook-only listener for remote agents' tunnels.
    hook_port: u16,
    /// Port remote agents put in `Host`: the tunnel's end on their machine.
    hook_host_port: u16,
    enabled: Arc<AtomicBool>,
    on_change: Arc<dyn Fn() + Send + Sync>,
    on_agent_event: Arc<dyn Fn(AgentCompanionEvent) + Send + Sync>,
}

/// One bound listener: its accept-loop thread (`None` while closed) and the flag that loop checks.
struct ListenerSlot {
    accept: Mutex<Option<std::thread::JoinHandle<()>>>,
    listening: AtomicBool,
}

static HTTP_SERVER: OnceLock<HttpServerCtx> = OnceLock::new();
static MAIN_LISTENER: ListenerSlot = ListenerSlot {
    accept: Mutex::new(None),
    listening: AtomicBool::new(false),
};
static HOOK_LISTENER: ListenerSlot = ListenerSlot {
    accept: Mutex::new(None),
    listening: AtomicBool::new(false),
};
static REMOTE_HOOK_WANTED: AtomicBool = AtomicBool::new(false);

/// Binds the loopback ports while MCP is enabled and releases them when disabled.
pub fn sync_http_mcp_server() {
    let Some(ctx) = HTTP_SERVER.get() else {
        return;
    };
    let on = ctx.enabled.load(Ordering::Relaxed);
    sync_listener(&MAIN_LISTENER, on, ctx.port, ctx.port, false, ctx);
    let hook_on = on && REMOTE_HOOK_WANTED.load(Ordering::Relaxed);
    sync_listener(&HOOK_LISTENER, hook_on, ctx.hook_port, ctx.hook_host_port, true, ctx);
}

/// Opens the hook-only listener while at least one remote-agent tunnel is configured.
pub fn set_remote_hook_wanted(wanted: bool) {
    REMOTE_HOOK_WANTED.store(wanted, Ordering::Relaxed);
    sync_http_mcp_server();
}

fn sync_listener(
    slot: &'static ListenerSlot,
    want: bool,
    bind_port: u16,
    host_port: u16,
    hook_only: bool,
    ctx: &'static HttpServerCtx,
) {
    let mut accept = slot.accept.lock().unwrap();
    let addr = SocketAddr::from(([127, 0, 0, 1], bind_port));
    if want && accept.is_none() {
        // Port taken (e.g. another CatTyping build): stay off until the next toggle.
        let Ok(listener) = TcpListener::bind(addr) else {
            return;
        };
        slot.listening.store(true, Ordering::Release);
        *accept = Some(std::thread::spawn(move || {
            accept_http_conns(listener, slot, host_port, hook_only, ctx)
        }));
    } else if !want {
        if let Some(handle) = accept.take() {
            slot.listening.store(false, Ordering::Release);
            // Wake the blocking accept() so the loop sees the flag and drops the listener.
            let _ = TcpStream::connect_timeout(&addr, Duration::from_millis(200));
            let _ = handle.join();
        }
    }
}

fn accept_http_conns(
    listener: TcpListener,
    slot: &'static ListenerSlot,
    host_port: u16,
    hook_only: bool,
    ctx: &'static HttpServerCtx,
) {
    for stream_res in listener.incoming() {
        if !slot.listening.load(Ordering::Acquire) {
            break;
        }
        let Ok(stream) = stream_res else {
            continue;
        };
        if ACTIVE_MCP_CONNS.fetch_add(1, Ordering::Relaxed) >= MAX_CONCURRENT_MCP_CONNS {
            ACTIVE_MCP_CONNS.fetch_sub(1, Ordering::Relaxed);
            continue;
        }
        let flag = ctx.enabled.clone();
        let notify = ctx.on_change.clone();
        let agent_cb = ctx.on_agent_event.clone();
        std::thread::spawn(move || {
            let _guard = McpConnGuard;
            handle_http_conn(stream, host_port, hook_only, &flag, &*notify, &*agent_cb);
        });
    }
}
