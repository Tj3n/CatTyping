#!/usr/bin/env python3
"""CPU and memory of the CatTyping app plus the WebKit processes serving it (macOS).

  bench.py PID [SECONDS] [LABEL]

Samples cumulative CPU time (ps) at start and end, wakeups and physical
footprint (proc_pid_rusage, what Activity Monitor calls Memory). Prints one
markdown row per process, then TOTAL.
"""
import ctypes
import subprocess
import sys
import time

LIBC = ctypes.CDLL(None)
# Private but stable libSystem call (Activity Monitor groups processes with it).
LIBC.responsibility_get_pid_responsible_for_pid.restype = ctypes.c_int
LIBC.responsibility_get_pid_responsible_for_pid.argtypes = [ctypes.c_int]


class RUsage(ctypes.Structure):  # rusage_info_v0
    _fields_ = [("uuid", ctypes.c_uint8 * 16)] + [
        (n, ctypes.c_uint64)
        for n in ("user", "system", "idle_wkups", "intr_wkups", "pageins", "wired",
                  "resident", "footprint", "start", "exit")
    ]


def rusage(pid):
    ru = RUsage()
    return ru if LIBC.proc_pid_rusage(pid, 0, ctypes.byref(ru)) == 0 else None


def cpu_seconds(pids):
    out = subprocess.run(["ps", "-o", "pid=,time=", "-p", ",".join(map(str, pids))],
                         capture_output=True, text=True).stdout
    secs = {}
    for line in out.splitlines():
        pid, t = line.split()
        total = 0.0
        for part in t.replace("-", ":").split(":"):
            total = total * 60 + float(part)
        secs[int(pid)] = total
    return secs


def webkit_helpers(app_pid):
    """WebKit XPC processes started for this app (same responsible process, started after it)."""
    app = rusage(app_pid)
    owners = {app_pid, LIBC.responsibility_get_pid_responsible_for_pid(app_pid)}
    out = subprocess.run(["ps", "-axo", "pid=,comm="], capture_output=True, text=True).stdout
    found = {}
    for line in out.splitlines():
        pid, comm = line.strip().split(None, 1)
        pid = int(pid)
        if "com.apple.WebKit" not in comm:
            continue
        ru = rusage(pid)
        if ru and ru.start >= app.start and LIBC.responsibility_get_pid_responsible_for_pid(pid) in owners:
            found[pid] = comm.rsplit(".", 1)[-1]
    return found


def main():
    app_pid = int(sys.argv[1])
    seconds = float(sys.argv[2]) if len(sys.argv) > 2 else 20
    label = sys.argv[3] if len(sys.argv) > 3 else "run"
    procs = {app_pid: "app", **webkit_helpers(app_pid)}
    pids = list(procs)

    cpu0, ru0, t0 = cpu_seconds(pids), {p: rusage(p) for p in pids}, time.monotonic()
    time.sleep(seconds)
    cpu1, ru1, t1 = cpu_seconds(pids), {p: rusage(p) for p in pids}, time.monotonic()
    elapsed = t1 - t0

    print("| label | process | pid | cpu % | wakeups/s | footprint MB |")
    print("|---|---|---|---|---|---|")
    tot_cpu = tot_wk = tot_mb = 0.0
    for p in pids:
        if p not in cpu1 or not ru1[p]:
            print(f"| {label} | {procs[p]} | {p} | exited | | |")
            continue
        cpu = (cpu1[p] - cpu0[p]) / elapsed * 100
        wk = ((ru1[p].idle_wkups + ru1[p].intr_wkups) - (ru0[p].idle_wkups + ru0[p].intr_wkups)) / elapsed
        mb = ru1[p].footprint / 2**20
        tot_cpu, tot_wk, tot_mb = tot_cpu + cpu, tot_wk + wk, tot_mb + mb
        print(f"| {label} | {procs[p]} | {p} | {cpu:.1f} | {wk:.0f} | {mb:.1f} |")
    print(f"| {label} | TOTAL | | {tot_cpu:.1f} | {tot_wk:.0f} | {tot_mb:.1f} |")


if __name__ == "__main__":
    main()
