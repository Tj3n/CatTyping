# CatTyping

A desktop cat that sits on your screen and types along with you. It mirrors your keyboard and mouse in real time, reacts to your AI coding agents, and can be reshaped by an AI through its built-in MCP server.

Runs on **macOS** (Apple Silicon) and **Windows 10/11**. Built with Rust and Tauri v2.

## Features

**The cat**
- 2D canvas cat (default) or an opt-in 3D cat.
- 7 built-in 2D cats (black, ragdoll, orange tabby, calico, tuxedo, siamese, black with white mittens) and 16 3D coats. Make your own through MCP.
- Collar with a bell and a name tag, gaming headset (automatic while you play), eye gaze that follows the cursor.
- Expressions: pet its head for a purr, boop, hearts, happy, angry, sleep, and dizzy when you shake it while dragging. Optional hotkeys.
- Idle scenes: a butterfly visits, or the cat pushes the keyboard away.

**Input mirroring**
- Keyboard layouts: 65% compact, 98, 108 full size and MacBook (black or white finish), seen from the cat's side or yours.
- Floating key bubbles, typing and click sounds, smart tail patting on a third key.
- Mouse or trackpad (picked automatically on macOS), left or right mouse hand, gamepad.

**On your desktop**
- Transparent, always on top, click-through lock (hold Option / Alt to grab it), scale and opacity.
- Can step aside for full-screen apps.
- 30 or 60 FPS cap; drawing sleeps while nothing moves.
- Pause hotkey that hides the cat and stops input capture.
- Password Privacy Guard: the cat closes its eyes and key bubbles stop while you type in a password field.
- 9 languages: English, German, Spanish, Japanese, Korean, Portuguese (Brazil), Russian, Simplified and Traditional Chinese.

**AI companion**
- Shows what your coding agents are doing (thinking, editing, running a command, waiting for you, done) in bubbles above the cat.
- Hooks for Claude Code, OpenAI Codex CLI, Cursor, Windsurf, OpenCode and DeepSeek Harness; any MCP client can report through `set_agent_status`.
- Remote agents: agents on other machines (for example over Tailscale) report through an SSH tunnel that CatTyping opens to each machine.

## Install

### macOS

```sh
brew tap tj3n/tap
brew trust tj3n/tap        # Homebrew asks you to trust third-party taps once
brew install --cask cattyping
```

Or download `CatTyping-<version>-macos-arm64.dmg` from [Releases](https://github.com/Tj3n/CatTyping/releases) and drag the app to Applications.

The app is not notarized by Apple. If macOS says it cannot verify the app, open **System Settings → Privacy & Security** and click **Open Anyway**. (The Homebrew cask skips this step.)

On first launch, grant **Input Monitoring** and **Accessibility** in System Settings → Privacy & Security, so the cat can see your keys and mouse. The menu has an *Input Monitoring Diagnostics* item if keys do not show up.

### Windows

Download `CatTyping-<version>-x64-setup.exe` from [Releases](https://github.com/Tj3n/CatTyping/releases). The installer is not code-signed, so SmartScreen may warn you: click **More info → Run anyway**. Games running as administrator only pass keys through when CatTyping also runs as administrator (menu → System).

The Windows build is newer and less tested than the macOS one. Bug reports are welcome.

## Usage

Right-click the cat (or click the tray icon) to open the menu. Drag the cat to move it.

Settings and custom cats live in `~/Library/Application Support/com.tienvu.cat` on macOS and `%APPDATA%\com.tienvu.cat` on Windows.

## AI and MCP

The MCP server is off by default. Turn it on in the menu under **AI & MCP Server**, then:

- **Copy MCP Config** gives a config to paste into your MCP client (Claude Desktop, Claude Code, Cursor, Codex, Windsurf, and others). It runs the app's own binary with `--mcp` over stdio; while the app runs, the same server is also at `http://127.0.0.1:27420/mcp`.
- **AI Setup Prompt** copies a prompt that asks your agent to install the status hooks for its own client.

Then ask your agent things like *"Make a CatTyping cat that looks like the cat in this photo and switch to it."*

| Tool | What it does |
| --- | --- |
| `list_cats` | List the built-in and custom cats and the active one |
| `get_cat_schema` | Describe the skin fields a cat can set |
| `upsert_cat` | Create or replace a custom cat |
| `patch_cat` | Change some fields of a cat |
| `switch_cat` | Switch to a cat by id |
| `delete_cat` | Delete a custom cat, or reset a changed built-in one |
| `get_settings` / `update_settings` | Read or change scale, opacity, layout, bubbles, sounds and more |
| `set_agent_status` | Report what an agent is doing |
| `trigger_action` | Play an animation (`pet`, `happy`, `angry`, `curious`, `sleep`, `wake`, `tail_pat`) |

### Remote agents

Under **Remote agents (SSH)**, add `user@machine` for each machine whose agents should report here. CatTyping makes its own SSH key and gives you a restricted `authorized_keys` line (it can only open the one reverse port forward) plus the hook setup for that machine. Agents there post to `127.0.0.1:27422`, which the tunnel brings back to this computer. Tunnels reconnect by themselves after sleep and network changes.

## Privacy

Keys and mouse events stay on your computer: they only drive the animation. CatTyping has no telemetry. At most once a day, when you open the menu, it asks GitHub for the latest release number to show "New version" next to Quit. An update is downloaded from this repository's releases and installed only when you click **Update**, and only if its signature matches the key built into the app. The MCP server is off by default and listens on `127.0.0.1` only. The only other outgoing connections are the SSH tunnels you add yourself.

## Build from source

Needs Node.js 22 and stable Rust.

```sh
npm ci
npx tauri build --bundles app      # macOS: target/release/bundle/macos/CatTyping.app
npx tauri dev                      # development build with hot reload
```

On Windows, `npx tauri build --bundles nsis` builds the installer.

## Credits

CatTyping started as a fork of [KuroCat](https://github.com/qianyiai/KuroCat) by qianyiai (MIT), cut down to macOS and Windows and reworked since. Thanks to its authors and contributors. KuroCat's MIT notice and the licenses of the libraries the app is built from are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) (`python3 scripts/notices.py` regenerates it); the app shows them under System → About → Licenses.

## License

Copyright (C) 2026 Tien Vu.

CatTyping is free software: you can redistribute it and/or modify it under the terms of the [GNU General Public License](LICENSE) as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. It is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.
