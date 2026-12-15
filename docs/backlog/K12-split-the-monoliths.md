# K12: Split the monoliths

Status: done (local)

Effort: large

## Problem

`src-tauri/src/lib.rs` was 8.4k lines with 41 commands

## Work

Plan `docs/superpowers/plans/2026-12-01-k12-split-lib-rs.md`: seven blocks moved verbatim into `geometry.rs`, `drag.rs`, `hit_test.rs`, `side_menu.rs`, `windows_zorder.rs`, `windows_admin.rs` and `startup.rs`, glob-imported back into `lib.rs` (now 2.9k lines, about 1.25k of them tests). K12b (plan `docs/superpowers/plans/2026-12-01-k12b-split-catengine.md`): the 33 drawing methods moved into `catDrawCat.ts`, `catDrawDesk.ts`, `catDrawPaws.ts` and `catDrawCustom.ts` as functions with `this: KuroCatEngine`, declared in the class and attached with `Object.assign`; shared types and color helpers in `catEngineShared.ts`; `catEngine.ts` 8,972 → 4,258 lines. K12c (plan `docs/superpowers/plans/2026-12-01-k12c-split-main-ts.md`): `updateToast.ts`, `agentBubbleLayout.ts`, `tailPicker.ts` and `inlineMenu.ts` moved out with the state only they write; other `main.ts` state is read through live ES imports and written through `setSettings` / `setLastPadPoints`; `main.ts` 2,769 → 1,869 lines. Left: `bootstrap` in `main.ts` (about 1,380 lines of closures) needs its closures turned into functions before it can be split
