# K22: Agent bubbles named by project and machine

Status: done (local)

Effort: small

## Problem

Claude's session ids are opaque, so every bubble showed the hook `source` (e.g. "Claude-tiens-mac-mini") and sessions could not be told apart

## Work

Hook events carry `project` (last folder of the payload's `cwd`) and `remote` (set only by the tunnel listener; stripped from incoming JSON). Labels: readable session, else `project` for local agents and `project@Name` for remote ones, else the source. Each remote machine has an optional short name in the menu; the pet maps the hook `source` (machine label, or the older `Claude-<machine>`) to it, so renaming needs no re-paste of the hook config. Checked with a local CLI hook (`kurocat-fork`) and a tunnel-port event (`va-main@Mini`)
