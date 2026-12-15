# K21: Remote agents over SSH tunnels

Status: done (local)

Effort: medium

## Problem

Agents on other machines (e.g. Orca workers on the Mac mini over Tailscale) could not report: the server listens on 127.0.0.1 and rejects non-loopback `Host`

## Work

`remote_agents.rs`: per `user@host` in the menu (AI & MCP card, Tailscale peers suggested), KuroCat runs `/usr/bin/ssh -N -R 127.0.0.1:27422:127.0.0.1:27421` with its own key (`remote/tunnel_ed25519`, own `known_hosts`, `-F none`, `BatchMode`). Agents there POST hook JSON to 127.0.0.1:27422; it lands on a hook-only listener (27421, only while a tunnel is wanted; `/mcp` gives 404). The menu copies a restricted `authorized_keys` line (`restrict,port-forwarding,permitlisten`, `permitopen="127.0.0.1:1"`, `command="/usr/bin/false"`), the full install command and Claude Code hook JSON (curl, `|| true`). A first failure or an unfixable error (permission, host key, name, port in use) stops at Failed with Retry; only a working tunnel that dropped reconnects by itself (since K46 it keeps trying, and waits for the network while offline); wake reconnects at once. ssh children die with the app, and orphans from a crash are reaped at start. Checked end to end against a private sshd and MacBook → Mac mini for real. Not checked: Windows (`ssh.exe`, no orphan reaping), a drop-and-reconnect with the final retry rules (covered by unit tests)
