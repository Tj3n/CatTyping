# K12b: Split `src/catEngine.ts` Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Move the 2D drawing code (about 4,650 of the 8,972 lines) out of the `KuroCatEngine` class into four files, with no behaviour change.

**Architecture:** Every method from `drawCatAliveFx` to the end of the class becomes a top-level `export function <name>(this: KuroCatEngine, ...)` with its body unchanged, in one of four files. The class keeps one line per moved method, `declare <name>: typeof <ns>.<name>;`, and after the class `Object.assign(KuroCatEngine.prototype, <ns>)` puts the functions on the prototype, where the methods were before. `declare` (not a plain field) is required: with `useDefineForClassFields: true` a plain field would create an `undefined` instance property that hides the prototype method. Class members the moved code reads lose the `private` keyword (compile-time only). The draw files import `KuroCatEngine` with `import type` only, so there is no runtime import cycle; other names they need come from their original modules or from a new `catEngineShared.ts`.

**Tech Stack:** TypeScript 5.9 (`strict`, `target ES2022`, `useDefineForClassFields: true`, `isolatedModules`), Vite, 2D canvas.

**Spec:** `docs/backlog.md`, row K12 ("`src/catEngine.ts` (8.9k-line class) and `src/main.ts` (2.8k lines) into parts"). `src/main.ts` is a separate plan (K12c).

## Global Constraints

- No behaviour change. Allowed edits: the cut; each moved method's first line (`private name(` → `export function name(this: KuroCatEngine, `); a 2-space dedent of moved bodies; `declare` lines and the four `Object.assign` lines in `catEngine.ts`; removing `private` from members the moved code uses; `import` / `export` lines.
- `src/catEngine.ts` is CRLF; new files are CRLF too. No formatter runs.
- `catEngine.ts` keeps every export it has today (`KuroCatEngine`, `LOGICAL_W`, `LOGICAL_H`, `CatBreed`, `CatHitZone`, `PeekEdge`, `DEFAULT_TAIL_KEY_IDS`, `TAIL_KEY_PRESETS`, `KeyboardOrientation`, `TailKeyMode`, and the rest found by `rg '^export' src/catEngine.ts` at `437a0f8`).
- Draw files import from `./catEngine` with `import type` only. Draw files export only the moved methods (the namespace object is what `Object.assign` copies).
- Identify methods by name; line numbers drift.
- Checks after every move: `npm run build` (tsc + vite) with no error, `node --test scripts/test-cat2d-math.mjs` → `pass 5`, and the move check below. Rust is untouched.
- Commit messages `K12: <subject>`, bullets, `Co-Authored-By` trailer; one commit per new file.

### The groups (contiguous in the class at `437a0f8`, in this order)

| File | Namespace in catEngine.ts | Methods (first … last, all between them) |
|---|---|---|
| `src/catDrawCat.ts` | `drawCat` | `drawCatAliveFx` … `drawEyes` (tail, body, headphones, mouth, eyes) |
| `src/catDrawDesk.ts` | `drawDesk` | `getTablet2DMetrics` … `drawKeyboard` (tablet, gamepad, stylus, mini mouse, keyboard) |
| `src/catDrawPaws.ts` | `drawPaws` | `drawPlumpCatArm` … `drawMouseBadges` (arms, paws, peek paws, key bubbles, mouse badges) |
| `src/catDrawCustom.ts` | `drawCustom` | `drawCustomCatBody` … `trapezoidPath` (custom-skin body, eyes, arms, leg details, path helpers) |

### The move recipe (every file)

1. Cut the methods (from the doc comment above the first through the closing brace of the last) out of the class.
2. Paste into the new file under a header: `import type { KuroCatEngine } from './catEngine';` and a blank line. Dedent every pasted line by 2 spaces. On each method's first line replace the leading `private ` (or nothing) and the name with `export function <name>(this: KuroCatEngine, ` (`(this: KuroCatEngine)` when it had no parameters; when the `(` ends the line, insert a line `  this: KuroCatEngine,` after it).
3. Run the move check now (before any other edit).
4. In `catEngine.ts`: `import * as <ns> from './<file>';` with the other imports; at the cut position in the class, one `declare <name>: typeof <ns>.<name>;` per moved method, in the same order; after the class's closing brace, `Object.assign(KuroCatEngine.prototype, <ns>);`.
5. Add the imports the new file needs: `npm run build` lists every missing name. Take each from the module `catEngine.ts` imports it from; for a name defined at the top of `catEngine.ts` (types, constants, `Spring`), move that definition into `src/catEngineShared.ts` (create it on first need), `export` it there, and `import` it in both files (`catEngine.ts` re-exports it if it was exported before).
6. For each `Property '<x>' is private` error, remove `private` from `<x>`'s declaration in the class (keep `readonly`).
7. Checks.

**Move check:** save as `/tmp/k12b_move_check.py`, run `python3 /tmp/k12b_move_check.py <file>` (e.g. `catDrawCat`) from the repo root.

```python
import re, subprocess, sys
f = sys.argv[1]
diff = subprocess.run(["git", "diff", "-U0", "--", "src/catEngine.ts"], capture_output=True, text=True).stdout.splitlines()
removed = [l[1:].rstrip("\r") for l in diff if l.startswith("-") and not l.startswith("---")]
raw = open(f"src/{f}.ts", encoding="utf-8", newline="").read()
new = [l.rstrip("\r") for l in raw.split("\n")][2:]          # skip the import line and the blank line
def norm_old(l):
    l = l[2:] if l.startswith("  ") else l                     # class-body indent
    return re.sub(r"^(private |public |protected )?(\w+)(<[^>]*>)?\(", r"\2\3(", l)
def norm_new(l):
    l = re.sub(r"^export (async )?function (\w+)(<[^>]*>)?\((this: KuroCatEngine(, )?)?", r"\2\3(", l)
    return l
old_n = [norm_old(l) for l in removed if l.strip()]
new_n = [norm_new(l) for l in new if l.strip() and l.strip() != "this: KuroCatEngine,"]
print("removed", len(old_n), "moved", len(new_n))
for i, (a, b) in enumerate(zip(old_n, new_n)):
    assert a == b, f"line {i}: {a!r} != {b!r}"
assert len(old_n) == len(new_n), "line counts differ"
assert "\r\n" in raw and "\n" not in raw.replace("\r\n", ""), "not pure CRLF"
print("verbatim move OK")
```

## Review Focus

- **A moved method left undeclared or declared without an implementation:** `declare x: typeof ns.x` fails `tsc` when `ns.x` does not exist, and a call to an undeclared method fails `tsc` too. After the last move, `rg -c '^  declare ' src/catEngine.ts` equals the number of moved functions (`rg -c '^export function' src/catDraw*.ts` summed).
- **A plain field instead of `declare`:** it would shadow the prototype method with `undefined` and crash the first render. `rg -n '^  (draw|get|compute|trace|round|trapezoid)\w+: typeof' src/catEngine.ts` must print nothing (every such line starts with `declare`).
- **A moved method used unbound** (passed as a callback, so `this` is lost): `rg -n 'this\.(<moved names>)\b[^(]' src/` prints nothing (checked empty at `437a0f8`).
- **A runtime import cycle:** `rg -n "from './catEngine'" src/catDraw*.ts` shows only `import type` lines.
- **Visual regressions in code the build cannot see:** Task 3's smoke run draws the default skin and a custom skin, typing, the mouse and sleep; tablet and gamepad drawing are compile-checked only (they need that hardware).

---

### Task 1: Shared module and the cat drawing (`catEngineShared.ts`, `catDrawCat.ts`)

**Files:** Create `src/catDrawCat.ts`, `src/catEngineShared.ts` (only if step 5 of the recipe needs it); modify `src/catEngine.ts`.

**Interfaces:**
- Produces: `src/catDrawCat.ts` exporting `drawCatAliveFx`, `drawTail`, `drawCatBody`, `getHeadphoneLedColors`, `drawHeadphonesBack`, `drawHeadphonesFront`, `drawYawnOrLickMouth`, `drawDizzySpiralEye`, `drawEyes`, each `(this: KuroCatEngine, ...)` with the original parameters and return type; `import * as drawCat from './catDrawCat'` in `catEngine.ts`. `catEngineShared.ts` exports whatever top-of-file definitions the draw files need.

- [ ] **Step 1: RED.** `python3 /tmp/k12b_move_check.py catDrawCat` fails (file missing).
- [ ] **Step 2: Move** the `drawCat` group with the recipe (steps 1–6).
- [ ] **Step 3: Checks.** Move check "verbatim move OK"; `npm run build` passes; math tests `pass 5`.
- [ ] **Step 4: Commit** `K12: Move the cat body, tail and eye drawing out of the engine class`.

### Task 2: Desk, paws and custom-skin drawing (`catDrawDesk.ts`, `catDrawPaws.ts`, `catDrawCustom.ts`)

**Files:** Create the three files; modify `src/catEngine.ts` (and `src/catEngineShared.ts` if names are needed).

**Interfaces:**
- Consumes: Task 1's pattern and `catEngineShared.ts`.
- Produces: namespaces `drawDesk`, `drawPaws`, `drawCustom` with the methods listed in the groups table.

- [ ] **Step 1: Move `catDrawDesk.ts`** (RED move check, recipe, checks, commit `K12: Move the desk device drawing out of the engine class`).
- [ ] **Step 2: Move `catDrawPaws.ts`** (same; commit `K12: Move the paw, bubble and badge drawing out of the engine class`).
- [ ] **Step 3: Move `catDrawCustom.ts`** (same; commit `K12: Move the custom-skin drawing out of the engine class`).
- [ ] **Step 4: Review Focus greps.** All four greps from the Review Focus section give the expected result; `wc -l src/catEngine.ts` is about 4,300.

### Task 3: Smoke run and docs

**Files:** Modify `docs/backlog.md`.

- [ ] **Step 1: Release build and run** (`npx tauri build --bundles app`, launch with `HOME=/tmp/kurocat-run-home`, see `CLAUDE.md`), TextEdit frontmost. With `scripts/synth.py` and `screencapture -x -R <window bounds from swift scripts/windows.swift KuroCat>`: the cat, keyboard and mouse are drawn; `type "hello" --front TextEdit` shows paws moving and key bubbles; a pointer circle moves the eyes; after 30 s idle the cat sleeps and a Zzz appears.
- [ ] **Step 2: Custom skin.** Quit the app, set `"catBreed": "calico"` in `/tmp/kurocat-run-home/Library/Application Support/kuro-cat-pet/settings.json` (find the file with `ls` first; keep the rest of the JSON), relaunch, capture a frame: the calico cat is drawn (custom-skin path), typing still animates. Restore `"black"` afterwards.
- [ ] **Step 3: Docs.** `docs/backlog.md` K12 row: catEngine.ts part done (four draw files, catEngine.ts line count), K12c next.
- [ ] **Step 4: Commit** `K12: Record the catEngine.ts split in the backlog`.
