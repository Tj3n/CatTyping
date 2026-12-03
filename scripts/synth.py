#!/usr/bin/env python3
"""Synthesize global mouse/keyboard input to test or benchmark CatTyping (macOS).

Posts CGEvents at the HID level, so every event tap sees them. The app that
launches this script needs Accessibility (PostEvent) permission.

  synth.py front                          print the frontmost app's name
  synth.py move X Y                       move the cursor to global point X,Y
  synth.py circle CX CY R SECONDS [HZ]    move in a circle (default 60 Hz)
  synth.py click X Y [left|right]         move there, wait 150 ms, click
  synth.py drag X0 Y0 X1 Y1 [STEPS]       press at X0,Y0, drag to X1,Y1, release
  synth.py hold CHAR SECONDS --front APP  press one letter/digit/space key, keep it down, release
  synth.py scroll up|down [COUNT]         pixel scroll events at the pointer, 100 ms apart
  synth.py type TEXT --front APP [--cps N] [--seconds S]
                                          type letters/digits/spaces, only while
                                          APP is frontmost (aborts otherwise);
                                          --seconds repeats TEXT until time is up
"""
import ctypes
import math
import re
import subprocess
import sys
import time

CG = ctypes.CDLL("/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics")
CF = ctypes.CDLL("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation")


class CGPoint(ctypes.Structure):
    _fields_ = [("x", ctypes.c_double), ("y", ctypes.c_double)]


CG.CGEventCreateMouseEvent.restype = ctypes.c_void_p
CG.CGEventCreateMouseEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint32, CGPoint, ctypes.c_uint32]
CG.CGEventCreateKeyboardEvent.restype = ctypes.c_void_p
CG.CGEventCreateKeyboardEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint16, ctypes.c_bool]
CG.CGEventPost.argtypes = [ctypes.c_uint32, ctypes.c_void_p]
# The non-variadic variant: ctypes can't pass variadic arguments correctly on arm64.
CG.CGEventCreateScrollWheelEvent2.restype = ctypes.c_void_p
CG.CGEventCreateScrollWheelEvent2.argtypes = [ctypes.c_void_p, ctypes.c_uint32, ctypes.c_uint32,
                                              ctypes.c_int32, ctypes.c_int32, ctypes.c_int32]
CG.CGPreflightPostEventAccess.restype = ctypes.c_bool
CF.CFRelease.argtypes = [ctypes.c_void_p]

HID_TAP = 0
MOVED, LDOWN, LUP, RDOWN, RUP, LDRAGGED = 5, 1, 2, 3, 4, 6
KEYCODES = {
    **dict(zip("asdfhgzxcv", [0, 1, 2, 3, 4, 5, 6, 7, 8, 9])),
    "b": 11, "q": 12, "w": 13, "e": 14, "r": 15, "y": 16, "t": 17,
    "1": 18, "2": 19, "3": 20, "4": 21, "6": 22, "5": 23, "9": 25, "7": 26, "8": 28, "0": 29,
    "o": 31, "u": 32, "i": 34, "p": 35, "l": 37, "j": 38, "k": 40, "n": 45, "m": 46, " ": 49,
}


def post(event):
    if not event:
        sys.exit("CGEventCreate failed")
    CG.CGEventPost(HID_TAP, event)
    CF.CFRelease(event)


def mouse(kind, x, y, button=0):
    post(CG.CGEventCreateMouseEvent(None, kind, CGPoint(x, y), button))


def key(code, down):
    post(CG.CGEventCreateKeyboardEvent(None, code, down))


def front():
    asn = subprocess.run(["lsappinfo", "front"], capture_output=True, text=True).stdout.strip()
    out = subprocess.run(["lsappinfo", "info", "-only", "name", asn], capture_output=True, text=True).stdout
    # Bundled apps print "LSDisplayName"="Name"; bundle-less ones print the full record, name first.
    m = re.search(r'"LSDisplayName"="(.*?)"', out) or re.match(r'\s*"(.*?)"', out)
    return m.group(1) if m else ""


def type_text(text, app, cps, seconds):
    bad = sorted({c for c in text.lower() if c not in KEYCODES})
    if bad:
        sys.exit(f"unsupported characters: {bad!r} (letters, digits, space only)")
    end = time.monotonic() + seconds
    sent = 0
    while True:
        for c in text.lower():
            # Checked before every key so nothing ever lands in a terminal or editor.
            if front() != app:
                sys.exit(f"abort after {sent} keys: frontmost app is {front()!r}, not {app!r}")
            key(KEYCODES[c], True)
            key(KEYCODES[c], False)
            sent += 1
            time.sleep(1 / cps)
        if time.monotonic() >= end:
            break
    print(f"typed {sent} keys into {app}")


def main(argv):
    if not CG.CGPreflightPostEventAccess():
        sys.exit("no PostEvent/Accessibility permission for the launching app")
    cmd, args = argv[0], argv[1:]
    if cmd == "front":
        print(front())
    elif cmd == "move":
        mouse(MOVED, float(args[0]), float(args[1]))
    elif cmd == "circle":
        cx, cy, r, secs = map(float, args[:4])
        hz = float(args[4]) if len(args) > 4 else 60.0
        n = int(secs * hz)
        for i in range(n):
            a = 2 * math.pi * i / hz  # one lap per second
            mouse(MOVED, cx + r * math.cos(a), cy + r * math.sin(a))
            time.sleep(1 / hz)
        print(f"moved {n} times")
    elif cmd == "click":
        x, y = float(args[0]), float(args[1])
        right = len(args) > 2 and args[2] == "right"
        mouse(MOVED, x, y)
        time.sleep(0.15)  # lets the app turn click-through off before the press
        mouse(RDOWN if right else LDOWN, x, y, 1 if right else 0)
        mouse(RUP if right else LUP, x, y, 1 if right else 0)
    elif cmd == "drag":
        x0, y0, x1, y1 = map(float, args[:4])
        steps = int(args[4]) if len(args) > 4 else 30
        mouse(MOVED, x0, y0)
        time.sleep(0.15)
        mouse(LDOWN, x0, y0)
        time.sleep(0.15)  # the app starts the window drag over IPC; let it land first
        for i in range(1, steps + 1):
            t = i / steps
            mouse(LDRAGGED, x0 + (x1 - x0) * t, y0 + (y1 - y0) * t)
            time.sleep(1 / 60)
        mouse(LUP, x1, y1)
    elif cmd == "hold":
        ch, secs = args[0].lower(), float(args[1])
        opts = dict(zip(args[2::2], args[3::2]))
        if "--front" not in opts or ch not in KEYCODES:
            sys.exit("hold needs one letter/digit/space and --front APP")
        if front() != opts["--front"]:
            sys.exit(f"abort: frontmost app is {front()!r}, not {opts['--front']!r}")
        key(KEYCODES[ch], True)
        time.sleep(secs)
        key(KEYCODES[ch], False)  # always released, even if the front app changed meanwhile
        print(f"held {ch!r} for {secs:g}s")
    elif cmd == "scroll":
        step = 20 if args[0] == "up" else -20  # pixels; positive scrolls up
        n = int(args[1]) if len(args) > 1 else 5
        for _ in range(n):
            post(CG.CGEventCreateScrollWheelEvent2(None, 0, 1, step, 0, 0))
            time.sleep(0.1)
        print(f"scrolled {args[0]} {n} times")
    elif cmd == "type":
        opts = dict(zip(args[1::2], args[2::2]))
        if "--front" not in opts:
            sys.exit("type needs --front APP")
        type_text(args[0], opts["--front"], float(opts.get("--cps", 8)), float(opts.get("--seconds", 0)))
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:] or ["help"])
