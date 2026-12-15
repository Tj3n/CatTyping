# K46: Remote tunnels come back after a network drop

Status: done (local, 2026-12-08)

Effort: small

## Problem

After a network change or an outage a remote-agent tunnel stayed at Failed until the user pressed Retry: `is_fatal` matched `"ssh: "`, and ssh starts every connect error with it (`ssh: connect to host … Network is unreachable`), so the first reconnect made while still offline counted as unfixable; `Could not resolve hostname` did the same; a tunnel that kept failing gave up after 5 tries (~2 min); one that never came up (the app started before the network) failed at once

## Work

`remote_agents.rs`: `is_fatal` drops `ssh: `, `key: ` (both only ever set Failed directly) and the unresolved name (a typo never connects, which still fails). `network_up()` connects a UDP socket to 1.1.1.1 (then the IPv6 one) to see whether there is a route out; it sends nothing. Offline, `next_step` returns `WaitForNetwork`: the tunnel shows Reconnecting, polls every 2 s and reconnects as soon as the route is back, before or after its first connect. Online, a tunnel that worked keeps reconnecting with the backoff (2, 5, 15, 30, then every 60 s) instead of giving up; waking from sleep reconnects at once even before a first connect. Checked: unit test (`next_step`), and a private sshd on 127.0.0.1:2299 with the remote port moved to 27423 for the test build (this Mac already holds 27422): stopped sshd at 0 s, back at 10 s, forward up again at 25 s. Not checked: a real Wi-Fi drop (the session runs over SSH), Windows
