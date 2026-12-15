# K65: Accessory DLC

Status: planned (2026-12-14)

Effort: medium

## Problem

The accessories make the app big (today the 6 modelled hats are about 10 MB of the binary)

## Work

Download accessory modules (K63's `assets/accessories/<id>/` folders) instead of shipping them in the binary: hosted as GitHub release assets, checksum or signature checked before use (a trust boundary), cached in the app's data folder, a way in the menu to get them, an offline fallback. After K63 and K64, once there are enough modules to matter
