# K12c: Split `src/main.ts` Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Move four self-contained feature groups (about 870 of 2,770 lines) out of `src/main.ts`, with no behaviour change.

**Architecture:** Each group moves verbatim into its own module together with the module-level `let`s that only it writes (computed at `fbb882f`). Names a group reads from `main.ts` (other `let`s, element `const`s, helper functions) become `export`ed in `main.ts` and are imported by the group: ES live bindings give the current value at call time. Moved code touches those names only inside functions, so the import cycle with the entry module is safe at load time. A moved function that assigns a `main.ts` variable would be a TypeScript error ("Cannot assign to '…' because it is an import"); the three such writes go through setters. `bootstrap` (1,382 lines of closures) stays; splitting it needs its closures turned into functions, which is a separate refactor.

**Tech Stack:** TypeScript 5.9 (`strict`, ES modules, `isolatedModules`), Vite; `main.ts` is the page's entry module (`index.html`).

**Spec:** `docs/backlog.md`, row K12 ("`src/main.ts` (2.8k lines) into parts").

## Global Constraints

- No behaviour change. Allowed edits: the cut; `export` on `main.ts` declarations a group reads; `import` lines; in moved code, `settings = <expr>` → `setSettings(<expr>)` and `lastPadPoints = <expr>` → `setLastPadPoints(<expr>)`; the two setters in `main.ts`.
- `src/main.ts` is CRLF; new files are CRLF. No formatter.
- New modules never touch an imported name at module top level (only inside functions), and declare no top-level code besides their own `let`s and functions.
- Identify functions by name; line numbers drift.
- Checks after every move: `npm run build` (tsc + vite) with no error; `node --test scripts/test-cat2d-math.mjs` → `pass 5`; the move check (run right after the cut, before any other edit).
- Commit messages `K12: <subject>`, bullets, `Co-Authored-By` trailer; one commit per new module.

### The groups

| File | Functions (all of them, moved in their current order) | `let`s it takes along (only it writes them) |
|---|---|---|
| `src/updateToast.ts` | `formatLockedToastText`, `formatAdminGameToastText`, `isAdminHintDismissed`, `saveAdminHintDismissed`, `hideUpdateToast`, `showUpdateToast` | `currentToastKind`, `toastAutoHideTimer` |
| `src/agentBubbleLayout.ts` | `resetBubbleHeadroomCss`, `getPetStageHeight`, `getPetStageWidth`, `applyAgentBubbleStackPosition`, `flushBubbleHeadroomRequest`, `syncAgentBubbleLayout`, `scheduleAgentBubbleLayout` | `appliedBubbleHeadroomLog`, `appliedBubbleLeftLog`, `appliedBubbleRightLog`, `bubbleHeadroomEpoch`, `lastBubbleReqTop`, `lastBubbleReqHoriz`, `bubbleHeadroomInFlight`, `bubbleHeadroomQueuedReq`, `bubbleHeadroomShrinkTimer`, `bubbleLayoutRafId` |
| `src/tailPicker.ts` | `syncTailPickerBounds`, `syncTailPickerSelection`, `openTailPicker`, `closeTailPicker`, `toggleTailKeyId`, `getTailPresetKeys`, `isTailPresetSelected`, `applyTailPreset`, `confirmTailPicker` | `tailPickerOpen`, `tailPickerLoading`, `tailPickerSaving`, `tailPickerSelection`, `tailPickerStatusOverride` |
| `src/inlineMenu.ts` | `ensureInlineContextMenuMounted`, `formatBreedPillLabel`, `formatHeaderCatName`, `renderBreedPills`, `updateScaleSliderVisual`, `normalizeOpacity`, `updateOpacitySliderVisual`, `normalizeVolume`, `updateVolumeSliderVisual`, `syncMenuUI`, `closeContextMenu`, `openContextMenu` | `menuEl`, `breedPillsEl`, `scaleSliderEl`, `scaleValueEl`, `opacitySliderEl`, `opacityValueEl`, `volumeSliderEl`, `volumeValueEl`, `btnVolumeMuteEl`, `tailModeBadgeEl`, `tailKeysCountEl`, `nameTagSwitch`, `nameTagRowEl`, `nameTagInputEl`, `nameTagClearBtnEl`, `nameTagMatRowEl`, `inlineMenuListenersBound`, `inlineMenuMountPromise`, `lastSyncedTagBreed` |

A group's functions may be spread over the file; cut each (with the doc comments directly above it) and paste them into the new file in their original order, after the group's `let` declarations (also cut verbatim, in their original order).

### The move recipe (every module)

1. Cut the group's `let` declarations, then its functions, from `main.ts`; paste them into `src/<file>.ts` in that order. Add `export` to each moved function and `let` (an `export ` prefix on the moved line).
2. Run the move check.
3. `npm run build`: for every "Cannot find name" in the new file, add `export` to that declaration in `main.ts` (or, for a name `main.ts` imports, import it from its own module) and import it in the new file. For every "Cannot find name" in `main.ts`, import it from the new file.
4. For each "Cannot assign to '<x>' because it is an import": `x` must be `settings` or `lastPadPoints` (anything else means the group table is wrong; stop and fix the table); replace the assignment with the setter (Task 2 adds the setters).
5. Checks.

**Move check:** save as `/tmp/k12c_move_check.py`; run `python3 /tmp/k12c_move_check.py <file>` (e.g. `updateToast`) from the repo root.

```python
import re, subprocess, sys
f = sys.argv[1]
diff = subprocess.run(["git", "diff", "-U0", "--", "src/main.ts"], capture_output=True, text=True).stdout.splitlines()
removed = [l[1:].rstrip("\r") for l in diff if l.startswith("-") and not l.startswith("---")]
raw = open(f"src/{f}.ts", encoding="utf-8", newline="").read()
new = [re.sub(r"^export ", "", l.rstrip("\r")) for l in raw.split("\n")]
a, b = [re.sub(r"^export ", "", l) for l in removed if l.strip()], [l for l in new if l.strip()]
print("removed", len(a), "moved", len(b))
assert sorted(a) == sorted(b), "moved text differs"        # order may change: groups are gathered
assert "\r\n" in raw and "\n" not in raw.replace("\r\n", ""), "not pure CRLF"
print("verbatim move OK")
```

(Sorted comparison, because gathering a spread-out group changes the order; every line still has to come across exactly once. With a module already staged, `git add` it first so the check only sees the new cut.)

## Review Focus

- **A write to `main.ts` state from moved code that is not a plain assignment** (e.g. `settings.x = …`, mutating the object, is fine and unchanged; `++` / `+=` on an imported binding is a compile error and must not be silenced): `npm run build` passing proves none remain.
- **Top-level code in a new module reading an import before `main.ts` has run** (TDZ "Cannot access before initialization" at page load): the new files contain only `import`, `export let`, `export function` and comments at top level: `rg -n '^[^ /}e i]' src/updateToast.ts src/agentBubbleLayout.ts src/tailPicker.ts src/inlineMenu.ts` prints nothing beyond closing braces. The release smoke run in Task 3 loads the page.
- **A group `let` that something outside the group still writes** (state would split): the table was computed from all writers at `fbb882f`; tsc rejects any remaining outside write as an assignment to an import.
- **Tail picker, toast and inline menu behaviour at runtime**: Task 3 opens the context menu, opens and cancels the tail picker, and toggles click-through lock to show a toast.
- **Agent bubble layout**: needs an AI agent companion event (MCP is off by default): compile-checked only.

---

### Task 1: Update toast and agent bubble layout (`updateToast.ts`, `agentBubbleLayout.ts`)

**Files:** Create `src/updateToast.ts`, `src/agentBubbleLayout.ts`; modify `src/main.ts`.

**Interfaces:**
- Produces: the functions and `let`s in the table's first two rows, exported from their files. `main.ts` exports what they read (at `fbb882f`: `settings`, `engine`, `currentPeekEdge`, `petStageEl`, `agentBubbleEl`, `isTauriRuntime`, `MIN_BUBBLE_STAGE_W_LOG`, `agentCompanion`, `ADMIN_HINT_DISMISSED_KEY`, `updateToastEl`, `updateToastTextEl`, `btnToastUnlockEl`, `btnToastAdminEl`, `clearTransientStageLocks`, `shouldWearHeadphonesNow`; tsc confirms the exact list).

- [ ] **Step 1: RED.** `python3 /tmp/k12c_move_check.py updateToast` fails (file missing).
- [ ] **Step 2: Move `updateToast.ts`** with the recipe; checks; commit `K12: Move the update toast out of main.ts`.
- [ ] **Step 3: Move `agentBubbleLayout.ts`** with the recipe; checks; commit `K12: Move the agent bubble layout out of main.ts`.

### Task 2: Tail picker and inline menu (`tailPicker.ts`, `inlineMenu.ts`)

**Files:** Create `src/tailPicker.ts`, `src/inlineMenu.ts`; modify `src/main.ts`.

**Interfaces:**
- Consumes: Task 1's modules (imported where called).
- Produces: in `main.ts`, `export function setSettings(next: AppSettings): void` (`settings = next;`) and `export function setLastPadPoints(next: <type of lastPadPoints>): void` (`lastPadPoints = next;`), placed right after the `let` they set. The table's last two rows, exported from their files.

- [ ] **Step 1: Add the two setters** to `main.ts` (no call sites yet); `npm run build` passes.
- [ ] **Step 2: Move `tailPicker.ts`** with the recipe; recipe step 4 turns `settings = await invoke<AppSettings>('get_settings');` (in `openTailPicker`) and `settings = await invoke<AppSettings>('save_tail_picker_selection', {…});` (in `confirmTailPicker`) into `setSettings(…)` calls with the same argument; checks; commit `K12: Move the tail picker out of main.ts`.
- [ ] **Step 3: Move `inlineMenu.ts`** with the recipe; `if (!settings.trackpadEnabled) lastPadPoints = [];` in `syncMenuUI` becomes `if (!settings.trackpadEnabled) setLastPadPoints([]);`; checks; commit `K12: Move the inline menu out of main.ts`.
- [ ] **Step 4: Review Focus greps** (top-level-code grep prints nothing); `wc -l src/main.ts` is about 1,900.

### Task 3: Smoke run and docs

**Files:** Modify `docs/backlog.md`.

- [ ] **Step 1: Release build and run** as in `CLAUDE.md`, TextEdit frontmost; the page loads (cat drawn: no load-time error), typing shows key bubbles.
- [ ] **Step 2: Menu and tail picker.** Right-click the cat: the menu window appears (`swift scripts/windows.swift KuroCat` shows the layer-8 window). Close it (activate TextEdit). If the tail picker can be opened from the menu by a click on its row, open it and press Cancel, and capture a frame of each state; otherwise record that it was compile-checked only.
- [ ] **Step 3: Toast.** Toggle click-through lock (menu item or `Lock` hotkey, whichever the menu shows) and capture the locked toast; unlock again (launching with `--unlock` also clears it).
- [ ] **Step 4: Docs.** `docs/backlog.md` K12 row: main.ts part done (four modules, line count), `bootstrap` left as the remaining large function.
- [ ] **Step 5: Commit** `K12: Record the main.ts split in the backlog`.
