# K55: Custom skins

Status: done (2026-12-11, PR #8; built-in names in English, PR #10)

Effort: medium

## Problem

Built-in coats and skins became read-only with the 2D removal (P3); a colour change from an AI agent had nowhere to live, and the menu could not show or manage saved skins

## Work

An MCP colour change (`upsert_cat`, `patch_cat`, `update_settings` `coat3dColors`) saves itself as a custom skin in `cats.json`: over the custom skin on show, else a new "Custom", "Custom (1)", ... Custom pills after the 14 coats in both menus; the main menu has rename (24 chars, unique) and two-step delete. Settings `coat3d: "skin"` draws the custom skin `catBreed` names (`resolveLook` in `cat3dMap.ts`); one name tag for the cat (`catNameTags["cat"]`). Startup migration: built-in overrides in `cats.json` become `<id>-custom`, old `coat3dColors` tweaks become "<coat> (custom)" skins. Spec `docs/superpowers/specs/2026-12-11-custom-skin-design.html`. Windows and the inline menu untested
