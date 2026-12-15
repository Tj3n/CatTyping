# K48: Dead code

Status: done (local, 2026-12-08)

Effort: small

## Problem

`tsconfig` had `noUnusedLocals` off, tsc never flags unused exports or public methods, and `#[allow(dead_code)]` hid unused Rust

## Work

`noUnusedLocals` and `noUnusedParameters` on. Removed: unused locals and imports, exports nothing imported, public methods nothing called (the 2D demo triggers, `getStateSummary`, `setChromaKeyBg`, `setMouseVisible`, `logicalToCssPoint`, `AgentCompanionController.getStatus`, `onSystemResume`, …), the Windows raw-keyboard mapper, `win_process_exe_name`, macOS `clamp_drag_origin` and `resize_pinned`, `default_cat_tag_name`. New warning baselines in CLAUDE.md. Left: fields only those methods set (`chromaKeyBg`, `mouseVisible`, `scruffDemoUntil`) and the code that reads them; Windows code that macOS also compiles still warns on macOS
