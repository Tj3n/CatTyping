<div align="center">

<img src="src-tauri/icons/icon.png" width="200" alt="The CatTyping icon: a keyboard key with a calico cat's face">

# CatTyping

**A little 3D cat that lives on your desktop and types along with you.**

[![Latest release](https://img.shields.io/github/v/release/Tj3n/CatTyping?label=release&color=e9973f)](https://github.com/Tj3n/CatTyping/releases/latest)
[![CI](https://github.com/Tj3n/CatTyping/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Tj3n/CatTyping/actions/workflows/ci.yml)
[![macOS, Apple silicon](https://img.shields.io/badge/macOS-Apple%20silicon-151515?logo=apple&logoColor=white)](#install)
[![Windows 10 and 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4)](#install)
[![Written in Rust with Tauri 2](https://img.shields.io/badge/Rust-Tauri%202-ce422b?logo=rust&logoColor=white)](https://tauri.app)
[![License: GPL-3.0](https://img.shields.io/github/license/Tj3n/CatTyping?color=8090a0)](LICENSE)

**[Download](https://github.com/Tj3n/CatTyping/releases/latest)** · [Website](https://cattyping.pages.dev) · [Install](#install) · [CatTyping+](#cattyping-1) · [AI and MCP](#ai-and-mcp) · [Privacy](#privacy)

</div>

<table>
  <tr>
    <td width="33%"><img src="docs/images/typing.gif" alt="A calico cat pressing the keys of its small keyboard, each letter floating up"></td>
    <td width="33%"><img src="docs/images/agent.gif" alt="A Siamese cat under a bubble: Claude, Thinking, Writing code, Done"></td>
    <td width="33%"><img src="docs/images/reminder-peek-privacy.gif" alt="An orange cat says Drink water, peeks in from the edge of the screen, then shuts its eyes at a password"></td>
  </tr>
  <tr>
    <td align="center"><b>Types when you type</b></td>
    <td align="center"><b>Watches your AI agents</b></td>
    <td align="center"><b>Reminds you, peeks in, never looks at passwords</b></td>
  </tr>
</table>

Free and open source, for **macOS** (Apple Silicon) and **Windows 10/11**. Written in Rust, with its own GPU renderer.

## What it does

**It copies you.** Every key, click and scroll, on a 65%, TKL or 108-key board, with a mouse or a trackpad on either side. When both paws are busy, the tail presses a key. Key bubbles and typing sounds are there if you want them.

**It is a cat.** Its eyes follow the pointer. Pet its head and it purrs, boop its nose, stroke its face for hearts, shake it and it gets dizzy. Leave it alone and it stretches, licks a paw, yawns and falls asleep.

**It keeps an eye on your coding agents.** Bubbles above its head show when an agent is thinking, editing, running a command, waiting for you or done. Works with Claude Code, Codex, Cursor, Copilot, Gemini CLI and more, also on other machines over SSH.

**It hears the music.** When a song starts, or now and then while an agent works, it stops to sway to it. It only asks the system whether a music app or a browser plays, never what, and one switch turns that off. On a Mac this needs macOS 14.2 or newer.

**It reminds you.** Drink water, rest your eyes, or anything you add, once or repeating. Click the bubble when you are done.

**It stays out of the way.** Transparent and always on top, with a click-through lock. It can step aside for full-screen apps, is silent while a game runs, peeks in from the edge of the screen, and closes its eyes while you are in a password field. One hotkey hides it and stops the input capture.

**It is yours.** 14 coats, from tuxedo to flame point. A Christmas hat and a party hat, a collar with a bell in six colours, and a fish tag with your cat's name. The menu speaks 10 languages.

## CatTyping+

<p align="center">
  <img src="docs/images/hats.gif" height="300" alt="Cats changing between a Christmas hat, a witch hat, a frog hat, a shark hood, a crab hood and a capybara hood, with scarves and collars">
  <img src="docs/images/cats.png" height="300" alt="Nine cats in different coats, hats and scarves, typing, using the mouse, swiping and getting petted">
</p>

The cat is free. A one-time purchase, made from the menu, unlocks the rest of its wardrobe:

- **14 more hats:** witch, bear, capybara, frog, shark, crab, bat, pig, watermelon, bow, bunny, dino, fish and chef.
- **A short cape** that swings as the cat moves: five cuts and nine patterns to mix, or plain in the colour you pick.
- **A knitted scarf**, a ribbon round the tail with a bow that swings, and a collar in any colour.
- **Customize:** change the markings, the patches and the colour of every part, from the ears and each eye to the keyboard. A short cat code lets someone else with CatTyping+ add the same look.
- **Four more moods:** big shining eyes, stars, light bulbs and half asleep. The cat plays one at random when an AI agent finishes a job.
- **Idle scenes:** left alone, the cat hunts a butterfly, pushes the keyboard off the desk, fights a robot, throws a party, plays an old game on a floating screen, waits out the rain under a big leaf, builds itself a cup of coffee or cuts a salmon into sushi with a katana. Allowed to slack off, it also plays one after every few minutes of unbroken work (you set how many), yours or an agent's, whatever you type meanwhile.
- **A music box** beside the cat while music plays: a wooden box with brass gears and a gold fish, a gramophone, a radio or a boombox.

It is already inside the official app: paste the license key under **System → CatTyping+** and it is on.

## Install

### macOS

```sh
brew tap tj3n/tap
brew trust tj3n/tap        # Homebrew asks you to trust third-party taps once
brew install --cask cattyping
```

Or download `CatTyping-<version>-macos-arm64.dmg` from [Releases](https://github.com/Tj3n/CatTyping/releases) and drag the app to Applications.

The app is not notarized by Apple. If macOS says it cannot verify the app, open **System Settings → Privacy & Security** and click **Open Anyway**. (The Homebrew cask skips this step.)

On first launch, grant **Input Monitoring** in System Settings → Privacy & Security, so the cat can see your keys and mouse. **Accessibility** is only needed if you turn on *Password Privacy Guard +*, which also spots password fields that macOS does not mark as secure, such as those on some web pages. The menu has an *Input Monitoring Diagnostics* item if keys do not show up.

### Windows

Download `CatTyping-<version>-x64-setup.exe` from [Releases](https://github.com/Tj3n/CatTyping/releases). The installer is not code-signed, so SmartScreen may warn you: click **More info → Run anyway**. Games running as administrator only pass keys through when CatTyping also runs as administrator (menu → System).

The Windows build is newer and less tested than the macOS one. Bug reports are welcome.

### Updates

When a new version is out, the tray icon gets a red dot and the menu shows the version at the bottom: click it to read what changed, or **Update** to install it. CatTyping looks once a day; **Check for updates** looks right away.

## Usage

Click the tray icon or right-click the cat to open the menu. Drag the cat to move it; drag it to the left or right edge, or double-click its body, and it peeks in from there. With the click-through lock on, hold Option / Alt to grab it.

Settings and custom skins live in `~/Library/Application Support/com.tienvu.cat` on macOS and `%APPDATA%\com.tienvu.cat` on Windows.

## AI and MCP

The MCP server is off by default. Turn it on in the menu under **AI & MCP Server**, then:

- **Copy MCP Config** gives a config to paste into your MCP client (Claude Desktop, Claude Code, Cursor, Codex, Windsurf, and others). It runs the app's own binary with `--mcp` over stdio; while the app runs, the same server is also at `http://127.0.0.1:27420/mcp`.
- **AI Setup Prompt** copies a prompt that asks your agent to install the status hooks for its own client.

Claude Code takes the server with `claude mcp add --scope user cat -- "<path to CatTyping>" --mcp` (the setup prompt has the full command).

Then ask your agent things like *"Give my CatTyping cat the siamese coat and a party hat"*, *"Give it blue eyes and white paws"* (its own colours on the 3D cat need CatTyping+) or *"Remind me to stretch every two hours."*

| Tool | What it does |
| --- | --- |
| `list_cats` | List the custom skins, the built-in coats and what is showing |
| `get_cat_schema` | Describe the fields a skin can set |
| `upsert_cat` | Create or replace a custom skin |
| `patch_cat` | Change some fields of a skin; a built-in one is saved as a new custom skin |
| `switch_cat` | Show a custom skin |
| `delete_cat` | Delete a custom skin |
| `get_settings` / `update_settings` | Read or change the coat with its pattern and colours, hat, collar, scarf or cape, name tag, size, keyboard, bubbles, sounds and more; the coat's own pattern and colours, the scarf, the cape, most hats and a collar colour of your own need CatTyping+ |
| `set_reminder` / `delete_reminder` | Add, change or delete a reminder |
| `set_agent_status` | Report what an agent is doing |
| `trigger_action` | Play an animation (`happy`, `pet`, `angry`, `boop`, `chin`, `dizzy`, `sparkle`, `stars`, `idea`, `drowsy`, `curious`, `sleep`, `wake`, `tail_pat`); `sparkle`, `stars`, `idea` and `drowsy` need CatTyping+ |

### What the agent bubbles show

By default only the state (thinking, editing, running a command, searching, waiting for you, done). **Detailed Agent Status** (off by default) adds the current task's name, the code file or command name, tasks done, test results, changed lines and time, such as `Write the test · 2/5 · 3m` and `Done! · 📄 3 +42 −7 · 🧪 128 ✓ · 12m`. It uses no extra tokens and adds no command arguments, paths or messages.

There are hooks for Claude Code, OpenAI Codex CLI, Cursor, Windsurf, GitHub Copilot, Gemini CLI, Antigravity, OpenCode, Qwen Code, WorkBuddy and DeepSeek Harness; any MCP client can report through `set_agent_status`.

### Remote agents

Under **Remote agents (SSH)**, add `user@machine` for each machine whose agents should report here. CatTyping makes its own SSH key and gives you a restricted `authorized_keys` line (it can only open the one reverse port forward) plus the hook setup for that machine. Agents there post to `127.0.0.1:27422`, which the tunnel brings back to this computer. Tunnels reconnect by themselves after sleep and network changes.

## Privacy

Keys and mouse events stay on your computer: they only drive the animation. CatTyping has no telemetry.

**On your computer**

- **Running totals:** `stats.json`, next to the settings, counts keys, clicks, agent reports, reminders and so on, for you only. It holds how many, never which keys or any text, and typing in password fields is not counted. It is never sent.
- **MCP server:** off by default, and it listens on `127.0.0.1` only.

**What goes out**

- **Update check:** at most once a day while the app runs, and when you click **Check for updates**, it asks GitHub for the latest release number, to show the red dot and "New version" in the menu.
- **Updates:** downloaded from this repository's releases and installed only when you click **Update**, and only if the signature matches the key built into the app.
- **CatTyping+ license:** only with a license key. The app asks [Polar](https://polar.sh), which sells it, every 12 hours whether the key is valid. Without a key it never contacts Polar.
  - It sends the key and an ID of this activation and, when you activate it, which system the computer runs. It never sends the computer's name.
  - After 30 days without an answer the paid parts wait until Polar can be reached, and the app asks every minute until then.
- **Remote agents:** the SSH tunnels you add yourself.

There are no other outgoing connections.

## Build from source

Needs Node.js 22 and stable Rust. This gives the free cat. CatTyping+ is in a private repository, the submodule `plus/`; leave it empty and clone without `--recurse-submodules`.

```sh
npm ci
npx tauri build --bundles app      # macOS: target/release/bundle/macos/CatTyping.app
npx tauri dev                      # development build with hot reload
```

On Windows, `npx tauri build --bundles nsis` builds the installer. `scripts/test-rust.sh` runs the Rust tests and `node --test scripts/test-*.mjs` the menu's.

The app is in `src-tauri/` (Rust) and `src/` (the menu and the bubbles, TypeScript); the cat itself, its behaviour, its 3D model and the renderer, is in `crates/`.

## Contributing

Bug reports and ideas are welcome as issues. The official app ships this code together with CatTyping+, so before a pull request can be merged, its author has to agree that their change may be used there too.

## Credits

CatTyping started as a fork of [KuroCat](https://github.com/qianyiai/KuroCat) by qianyiai (MIT), cut down to macOS and Windows and reworked since. Thanks to its authors and contributors. KuroCat's MIT notice and the licenses of the libraries the app is built from are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) (`python3 scripts/notices.py` regenerates it); the app shows them under System → About → Licenses.

## License

Copyright (C) 2026 Tien Vu.

CatTyping is free software: you can redistribute it and/or modify it under the terms of the [GNU General Public License](LICENSE) as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. It is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.

The official app also contains CatTyping+, which is not under the GPL; its terms are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
