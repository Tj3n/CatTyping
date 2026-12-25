#!/usr/bin/env python3
"""The text edits of scripts/release.sh (K0.6), each runnable on its own from the repo root:

  bump VERSION PREV_PLUS  (PREV_PLUS empty: no release yet, the version only) the app's version in src-tauri/Cargo.toml, src-tauri/tauri.conf.json and Cargo.lock (npm
                          does package.json), and "shipped in VERSION" on the items of plus/docs/backlog.md whose line
                          became done after PREV_PLUS (the last release's plus/ commit); prints those items as "K1, K2 and K3"
  notes VERSION SHA FILE  prints the release notes: FILE's "What's new" bullets, then the update, install and
                          download text, ending with SHA, the DMG's SHA-256
  cask PATH VERSION SHA   the Homebrew cask's version and sha256
"""
import re
import subprocess
import sys
import textwrap
from pathlib import Path


def sub(path, pattern, repl):
    """Replaces the first match of pattern in the file; fails when there is none."""
    p = Path(path)
    text, n = re.subn(pattern, repl, p.read_text(), count=1, flags=re.M)
    assert n == 1, f"{path}: nothing matches {pattern!r}"
    p.write_text(text)


def bump(version, prev):
    sub("src-tauri/Cargo.toml", r'^version = "[^"]*"', f'version = "{version}"')
    sub("src-tauri/tauri.conf.json", r'^  "version": "[^"]*"', f'  "version": "{version}"')
    sub("Cargo.lock", r'^(name = "kuro-cat-pet"\nversion = )"[^"]*"', rf'\g<1>"{version}"')
    if not prev:
        return
    diff = subprocess.run(["git", "-C", "plus", "diff", "-U0", prev, "--", "docs/backlog.md"],
                          capture_output=True, text=True, check=True).stdout
    ids = []
    for line in diff.splitlines():
        m = re.match(r"\+\| (K[\d.]+) \| \[[^\]]*\]\((backlog/[^)]+)\) \| done \(", line)
        if not m or "shipped in" in line:
            continue
        item, path = m.groups()
        ids.append(item)
        sub("plus/docs/backlog.md", rf"^(\| {re.escape(item)} \|.*?\| done \([^)]*)\)", rf"\1, shipped in {version})")
        # The item's Status paragraph, wrapped again at 120 columns.
        p = Path("plus/docs", path)
        text = p.read_text()
        para = re.search(r"^Status: done \(.*?(?=\n\n)", text, re.M | re.S)
        assert para, f"{p}: no 'Status: done (' paragraph"
        new = re.sub(r"^(Status: done \([^)]*)\)", rf"\1, shipped in {version})", para.group(0))
        new = textwrap.fill(" ".join(new.split()), width=120, break_long_words=False, break_on_hyphens=False)
        p.write_text(text[:para.start()] + new + text[para.end():])
    print(", ".join(ids[:-1]) + " and " + ids[-1] if len(ids) > 1 else "".join(ids))


def notes(version, sha, path):
    whats_new = Path(path).read_text().strip()
    # 1.0.0 is the first release of the new repo (K112): nobody has a version that updates to it.
    update = "" if version == "1.0.0" else """
Already have CatTyping? Open the menu and click **Update**, or **Check for updates** if it does not show yet.
"""
    return f"""## What's new

{whats_new}
{update}
## Install

**Homebrew (macOS):**

```sh
brew tap tj3n/tap
brew trust tj3n/tap
brew install --cask cattyping
```

## Downloads

- **macOS (Apple Silicon):** `CatTyping-{version}-macos-arm64.dmg`. The app is not notarized: on first launch open System Settings → Privacy & Security and click **Open Anyway**, or install with Homebrew, which skips this step. Then grant Input Monitoring and Accessibility.
- **Windows 10/11 (x64):** `CatTyping-{version}-x64-setup.exe`. The installer is not code-signed, so SmartScreen may ask you to click **More info → Run anyway**.

`latest.json` and the `.app.tar.gz` are for the in-app update; you don't need to download them.

SHA-256 of the macOS DMG: `{sha}`
"""


def cask(path, version, sha):
    sub(path, r'^  version "[^"]*"', f'  version "{version}"')
    sub(path, r'^  sha256 "[^"]*"', f'  sha256 "{sha}"')


if __name__ == "__main__":
    cmd, args = (sys.argv[1], sys.argv[2:]) if len(sys.argv) > 1 else ("", [])
    if cmd == "bump" and len(args) == 2:
        bump(*args)
    elif cmd == "notes" and len(args) == 3:
        sys.stdout.write(notes(*args))
    elif cmd == "cask" and len(args) == 3:
        cask(*args)
    else:
        sys.exit(__doc__)
