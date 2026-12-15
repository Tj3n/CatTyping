# K33: 3D expressions

Status: done (local, 2026-12-03)

Effort: medium

## Problem

3D mapped emotions onto stock acts: angry = ear + tail, boop = ear, chin = happy, dizzy = camera spin

## Work

`setMood` on the model: cross (half-shut flat lids, locked gaze, `.cat3d-vein`), boop 1650 ms (pupils converge, sneeze at ~900 ms), dizzy 3800 ms (spiral irises, `.cat3d-stars`, head wobble; the camera spin is gone), chin (lifted head, blush, `.cat3d-heart` every 440–680 ms). Privacy blocks boop, dizzy and chin; reduced motion stops wobble, orbit, float and the spiral turn. Any mood ends a running idle act and starts none, as in 2D (a lick no longer hides the boop eyes). The vein sits beside the upper head, outside the left ear, like the 2D vein. Seen in the app over MCP `trigger_action`, real clicks on the menu's emotion buttons and the ⌥⇧1–6 hotkeys; an agent-desktop click (AXPress) on those WebView buttons does not fire them, which is the tool, not the app. Numbers to tune are in the K33 report
