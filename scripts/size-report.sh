#!/bin/sh
# size-report.sh [BASE]: source files over 500 and 800 lines (plus/docs/wgpu-port.md §9). With BASE (a commit),
# files changed since it are marked "changed": over 800 and changed means a P<n>c split.
cd "$(dirname "$0")/.."
changed=$( [ -n "${1:-}" ] && git diff --name-only "$1" -- crates src-tauri/src src )
find crates src-tauri/src src -type f \( -name '*.rs' -o -name '*.ts' -o -name '*.js' -o -name '*.wgsl' \) 2>/dev/null \
  | xargs wc -l | grep -v ' total$' | sort -rn \
  | while read -r n f; do
      [ "$n" -gt 500 ] || continue
      mark=""
      printf '%s\n' "$changed" | grep -qx "$f" && mark=" changed"
      if [ "$n" -gt 800 ]; then echo "over 800: $f ($n)$mark"; else echo "over 500: $f ($n)$mark"; fi
    done
