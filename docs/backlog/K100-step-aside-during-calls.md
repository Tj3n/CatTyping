# K100: Step aside during calls

Status: done (2026-12-18, shipped in 1.5.5), Windows not tried yet

Effort: small

## Problem

In a call the cat's sounds reach the microphone and the cat sits in the middle of a shared screen. The user wanted it to move to the nearest edge by itself, as a double-click on its body does, and make no sound until the call ends. It does not come back by itself: the user drags it out.

## Work

- Setting `hideInCalls` (off by default), the switch **Step Aside During Calls** in the Interact tab's Companion card; `update_settings` and the MCP settings tool take it too
- `input/call_detect.rs` polls the microphone once a second and needs no permission (no Accessibility, no microphone access, no admin). The microphone alone counts as a call, since a video call uses it too, so the camera is not checked
  - macOS 14.2+: CoreAudio's process list, any process with input running. Older: any input device running, which also counts a headset that only plays
  - Windows 10 1903+: the `CapabilityAccessManager\ConsentStore\microphone` keys under HKCU, an app with `LastUsedTimeStop` 0 (where the taskbar's microphone icon comes from)
- Three steady polls (about 3 s) either way, so a short recording does not count
- When a call starts and the cat is not at an edge, it goes to the nearest one (`window::drag::peek_to_nearest_edge`, the double-click's move). Dragged out during the call, it stays out
- When a call starts the cat thinks **Mic is active!** for 5 s: the reminders' thought cloud (K57) in a new `note` phase, stretched round the text like the speech bubble, its gloss marks in the corner lobes. Not while a reminder shows
- During a call no sound plays, as with a game (`play_sound` and the cat thread's sounds). The user's sound settings are not touched, so the sounds come back when the call ends

## Open

- Tried by the user on macOS; Windows not tried yet (only built and linted)
- Windows: an app that crashes while recording may leave `LastUsedTimeStop` at 0, and the cat stays quiet until Windows updates the key
