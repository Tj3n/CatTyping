#!/usr/bin/env python3
"""bench2.py PID SECONDS LABEL: instructions, cycles, P-core share and energy of PID plus its WebKit helpers."""
import ctypes, os, subprocess, sys, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from bench import webkit_helpers
LIBC = ctypes.CDLL(None)
F = ["user", "system", "idle_wk", "intr_wk", "pageins", "wired", "resident", "footprint", "start", "exit",
     "c_user", "c_sys", "c_idle", "c_intr", "c_pageins", "c_elapsed", "dr", "dw",
     "q_def", "q_maint", "q_bg", "q_util", "q_legacy", "q_ui", "q_uint", "billed", "serviced",
     "lwrites", "maxfp", "instr", "cycles", "billed_e", "serviced_e", "imaxfp", "runnable",
     "flags", "user_p", "sys_p", "pinstr", "pcycles", "energy_nj", "penergy_nj"]
class RU6(ctypes.Structure):
    _fields_ = [("uuid", ctypes.c_uint8 * 16)] + [(n, ctypes.c_uint64) for n in F] + [("rest", ctypes.c_uint64 * 20)]
def ru(pid):
    r = RU6()
    return r if LIBC.proc_pid_rusage(pid, 6, ctypes.byref(r)) == 0 else None
pid, secs, label = int(sys.argv[1]), float(sys.argv[2]), sys.argv[3]
pids = [pid, *webkit_helpers(pid)]
a = {p: ru(p) for p in pids}; t0 = time.monotonic(); time.sleep(secs); b = {p: ru(p) for p in pids}; dt = time.monotonic() - t0
d = lambda k: sum(getattr(b[p], k) - getattr(a[p], k) for p in pids if a[p] and b[p])
# user/system times are in mach absolute units (ns on Apple silicon via timebase 125/3); use ratio only
cpu = d("user") + d("system"); pcpu = d("user_p") + d("sys_p")
print(f"{label:28s} Ginstr/s {d('instr')/dt/1e9:6.3f}  Gcycles/s {d('cycles')/dt/1e9:6.3f}  Pcore {100*pcpu/max(cpu,1):4.0f}%  mW {d('energy_nj')/dt/1e6:6.1f}")
names = {p: subprocess.run(['ps', '-o', 'comm=', '-p', str(p)], capture_output=True, text=True).stdout.strip().split('/')[-1][:26] for p in pids}
for p in pids:
    if a[p] and b[p]:
        g = lambda k: getattr(b[p], k) - getattr(a[p], k)
        print(f"   {names[p]:26s} Ginstr/s {g('instr')/dt/1e9:6.3f}  mW {g('energy_nj')/dt/1e6:6.1f}")
