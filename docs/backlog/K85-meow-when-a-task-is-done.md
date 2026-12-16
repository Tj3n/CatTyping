# K85: Meow when a task is done

Status: done (2026-12-16, shipped in 1.5.0)

Effort: small

## Problem

The user wanted the cat to meow, with its animation, when an agent reports a finished task

## Work

- Setting `agentDoneMeow` (off by default), a switch under the volume, next to the reminder's; `update_settings` takes it too
- On a `done` report the cat does its happy pose as before and K59's meow on top: the mouth opens as long as the sound lasts. The meow replaces the chime, so there are never two sounds
- Like the reminder's meow: its own switch, so switching the other sounds off does not stop it, but mute and the volume count. None during a game or in privacy mode, or when the agent asked for no sound. Sessions that finish within 1.2 s of each other share one
