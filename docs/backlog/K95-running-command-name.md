# K95: "Running" before the command's name

Status: done (2026-12-17, shipped in 1.5.4)

Effort: small

## Problem

With Detailed Agent Status on (K87), a command showed as its bare name: `💻 git commit`. The user wanted it to say that it is running.

## Work

- `💻 Running git commit… · 1/2 · 3m`, also for tests and builds with a name. The name of the task in progress still comes first, and without the option nothing changes
- One string with a place for the name (`agent.running_name`), because some languages put the verb after it: `git commit を実行中…`

**Checked.** A hook report sent to the macOS app showed "Running git commit…", without the command's arguments.
