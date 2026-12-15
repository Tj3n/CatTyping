# Security Policy

## Where to get CatTyping

Only these are official:

- Releases of this repository: https://github.com/Tj3n/CatTyping/releases
- The Homebrew tap `tj3n/tap`: https://github.com/Tj3n/homebrew-tap

CatTyping is a fork of [KuroCat](https://github.com/qianyiai/KuroCat). KuroCat's own releases and sites are a separate project.

## What the app can see

CatTyping reads keyboard and mouse events to animate the cat; they never leave your computer. The Password Privacy Guard stops key forwarding while a password field has focus. The MCP server is off by default and listens on `127.0.0.1` only. The in-app update installs only a package signed with the project's update key, whose public half is built into the app; the private half is not on GitHub. The SSH tunnels for remote agents use their own key, which the app asks you to restrict to a single reverse port forward.

## Reporting a vulnerability

Please report it privately with **Report a vulnerability** on this repository's Security tab, rather than in a public issue.
