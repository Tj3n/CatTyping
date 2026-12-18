# CatTyping

<p align="center">
  <img src="docs/images/cats.png" width="520" alt="Nine CatTyping cats in different coats, hats and scarves, typing, using the mouse, swiping and getting petted">
</p>

A desktop cat that sits on your screen and types along with you. It mirrors your keyboard and mouse in real time, reacts to your AI coding agents, reminds you to drink water, and can be recoloured by an AI through its built-in MCP server.

Runs on **macOS** (Apple Silicon) and **Windows 10/11**. Built with Rust and Tauri v2.

## Features

**The cat**
- A 3D cat with 14 coats: tuxedo, black, orange tabby, brown tabby, calico, white, blue, grey and white, orange and white, tortoiseshell, cream tabby, silver, siamese and flame point.
- *Customize*: start from any coat and change its markings, its patches and the colour of every part, from the ears and each eye to the keyboard. It is saved as your own skin, and its short cat code lets someone else add the same look.
- 13 hats: Christmas, witch, bear, capybara, frog, shark, crab, bat, pig, watermelon, bow, bunny and party. *Random Hat Daily* picks another one each day.
- A collar with a bell or a knitted scarf, in any colour, and a fish tag with your cat's name in seven finishes.
- Eyes that follow the pointer, and expressions: pet its head for a purr, boop its nose, stroke its face for hearts, shake it while dragging to make it dizzy. Happy, angry and sleepy too, from the menu or with hotkeys.
- Left alone, it hunts a butterfly or pushes the keyboard off the desk, then falls asleep.

**Input mirroring**
- Keyboards: 65%, TKL and 108 keys, in black, white or the coat's colour.
- Mouse or trackpad (picked automatically on macOS), on the right, the left or the side facing the middle of the screen. Or let the cat only watch the pointer.
- Floating key bubbles, typing and click sounds, and a tail that presses a key when both paws are busy.
- Scroll, and a paw presses against your screen and swipes along.

**On your desktop**
- Transparent, always on top, with a click-through lock (hold Option / Alt to grab the cat), scale and opacity.
- Drag it to the left or right edge, or double-click its body, and it peeks in from there.
- Can step aside for full-screen apps, and makes no sound while a game runs. Optionally moves to the screen edge and stays quiet while an app uses the microphone, such as during a call.
- Drawn by a native GPU renderer, at up to 30 or 60 FPS or your display's own rate.
- Pause hotkey that hides the cat and stops input capture.
- Password Privacy Guard: the cat closes its eyes and stops typing while you are in a password field.
- 10 languages: English, German, Spanish, Japanese, Korean, Portuguese (Brazil), Russian, Vietnamese, Simplified and Traditional Chinese.

**Reminders**
- Drink water, rest your eyes, or your own, once or repeating. The cat meows and shows a bubble above its head; click it when you are done. One missed by a few minutes, while the app was closed or the computer slept, still shows.

**AI companion**
- Shows what your coding agents are doing (thinking, editing, running a command, searching, waiting for you, done) in bubbles above the cat, each with its own icon. The cat types along while they work, and can meow when one is done.
- **Detailed Agent Status** (off by default) adds the current task's name, the code file or command name, tasks done, test results, changed lines and time, such as `Write the test · 2/5 · 3m` and `Done! · 📄 3 +42 −7 · 🧪 128 ✓ · 12m`. It uses no extra tokens and adds no command arguments, paths or messages.
- Hooks for Claude Code, OpenAI Codex CLI, Cursor, Windsurf, GitHub Copilot, Gemini CLI, Antigravity, OpenCode, Qwen Code, WorkBuddy and DeepSeek Harness; any MCP client can report through `set_agent_status`.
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

On first launch, grant **Input Monitoring** in System Settings → Privacy & Security, so the cat can see your keys and mouse. **Accessibility** is only needed if you turn on *Password Privacy Guard +*, which also spots password fields that macOS does not mark as secure, such as those on some web pages. The menu has an *Input Monitoring Diagnostics* item if keys do not show up.

### Windows

Download `CatTyping-<version>-x64-setup.exe` from [Releases](https://github.com/Tj3n/CatTyping/releases). The installer is not code-signed, so SmartScreen may warn you: click **More info → Run anyway**. Games running as administrator only pass keys through when CatTyping also runs as administrator (menu → System).

The Windows build is newer and less tested than the macOS one. Bug reports are welcome.

### Updates

When a new version is out, the tray icon gets a red dot and the menu shows the version at the bottom: click it to read what changed, or **Update** to install it. CatTyping looks once a day; **Check for updates** looks right away. Versions before 1.3.0 have no updater: install the new one once by hand.

## Usage

Right-click the cat (or click the tray icon) to open the menu. Drag the cat to move it.

Settings and custom skins live in `~/Library/Application Support/com.tienvu.cat` on macOS and `%APPDATA%\com.tienvu.cat` on Windows.

## AI and MCP

The MCP server is off by default. Turn it on in the menu under **AI & MCP Server**, then:

- **Copy MCP Config** gives a config to paste into your MCP client (Claude Desktop, Claude Code, Cursor, Codex, Windsurf, and others). It runs the app's own binary with `--mcp` over stdio; while the app runs, the same server is also at `http://127.0.0.1:27420/mcp`.
- **AI Setup Prompt** copies a prompt that asks your agent to install the status hooks for its own client.

Claude Code takes the server with `claude mcp add --scope user cat -- "<path to CatTyping>" --mcp` (the setup prompt has the full command).

Then ask your agent things like *"Give my CatTyping cat blue eyes and white paws"* or *"Remind me to stretch every two hours."*

| Tool | What it does |
| --- | --- |
| `list_cats` | List the custom skins, the built-in coats and what is showing |
| `get_cat_schema` | Describe the fields a skin can set |
| `upsert_cat` | Create or replace a custom skin |
| `patch_cat` | Change some fields of a skin; a built-in one is saved as a new custom skin |
| `switch_cat` | Show a custom skin |
| `delete_cat` | Delete a custom skin |
| `get_settings` / `update_settings` | Read or change the coat with its pattern and colours, hat, collar or scarf, name tag, size, keyboard, bubbles, sounds and more |
| `set_reminder` / `delete_reminder` | Add, change or delete a reminder |
| `set_agent_status` | Report what an agent is doing |
| `trigger_action` | Play an animation (`happy`, `pet`, `angry`, `boop`, `chin`, `dizzy`, `curious`, `sleep`, `wake`, `tail_pat`) |

### Remote agents

Under **Remote agents (SSH)**, add `user@machine` for each machine whose agents should report here. CatTyping makes its own SSH key and gives you a restricted `authorized_keys` line (it can only open the one reverse port forward) plus the hook setup for that machine. Agents there post to `127.0.0.1:27422`, which the tunnel brings back to this computer. Tunnels reconnect by themselves after sleep and network changes.

## Privacy

Keys and mouse events stay on your computer: they only drive the animation. CatTyping has no telemetry. It keeps running totals for you (keys, clicks, agent reports, reminders and so on) in `stats.json`, next to its settings, and never sends them: only how many, never which keys or any text, and typing in password fields is not counted. At most once a day while it runs, and when you click **Check for updates**, it asks GitHub for the latest release number, to show the red dot and "New version" in the menu. An update is downloaded from this repository's releases and installed only when you click **Update**, and only if its signature matches the key built into the app. The MCP server is off by default and listens on `127.0.0.1` only. The only other outgoing connections are the SSH tunnels you add yourself.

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
