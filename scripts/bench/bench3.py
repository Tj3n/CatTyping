#!/usr/bin/env python3
"""bench3.py PID SECONDS LABEL: CPU %, instructions, energy, wakeups and GPU % of PID plus its WebKit helpers, and
WindowServer's CPU % and GPU % over the same interval (its share includes compositing every other window)."""
import ctypes, os, re, subprocess, sys, time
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
def gpu_ns():
    out = subprocess.run(['ioreg', '-r', '-c', 'AGXDeviceUserClient', '-l', '-w0'], capture_output=True, text=True).stdout
    per = {}
    usage = None
    for line in out.splitlines():
        m = re.search(r'"AppUsage" = \((.*)\)', line)
        if m:
            usage = sum(int(x) for x in re.findall(r'"accumulatedGPUTime"=(\d+)', m.group(1)))
            continue
        m = re.search(r'"IOUserClientCreator" = "pid (\d+),', line)
        if m and usage is not None:
            p = int(m.group(1)); per[p] = per.get(p, 0) + usage; usage = None
    return per
def ps_cpu(pid):
    t = subprocess.run(['ps', '-o', 'time=', '-p', str(pid)], capture_output=True, text=True).stdout.strip()
    total = 0.0
    for part in t.replace('-', ':').split(':'):
        total = total * 60 + float(part)
    return total
pid, secs, label = int(sys.argv[1]), float(sys.argv[2]), sys.argv[3]
ws = int(subprocess.run(['pgrep', '-x', 'WindowServer'], capture_output=True, text=True).stdout.split()[0])
helpers = webkit_helpers(pid)
pids = [pid, *helpers]
a = {p: ru(p) for p in pids}; ga = gpu_ns(); wa = ps_cpu(ws); t0 = time.monotonic()
time.sleep(secs)
b = {p: ru(p) for p in pids}; gb = gpu_ns(); wb = ps_cpu(ws); dt = time.monotonic() - t0
TB = 125 / 3  # mach ticks -> ns on Apple silicon
def g(p, k): return getattr(b[p], k) - getattr(a[p], k) if a[p] and b[p] else 0
rows = []
for p in pids:
    name = 'app' if p == pid else helpers[p]
    cpu = (g(p, 'user') + g(p, 'system')) * TB / 1e9 / dt * 100
    gpu = (gb.get(p, 0) - ga.get(p, 0)) / 1e9 / dt * 100
    rows.append((name, cpu, g(p, 'instr') / dt / 1e9, g(p, 'energy_nj') / dt / 1e6, (g(p, 'idle_wk') + g(p, 'intr_wk')) / dt, gpu, b[p].footprint / 2**20 if b[p] else 0))
tot = [sum(r[i] for r in rows) for i in range(1, 7)]
wcpu = (wb - wa) / dt * 100
wgpu = (gb.get(ws, 0) - ga.get(ws, 0)) / 1e9 / dt * 100
print(f"{label:24s} CPU {tot[0]:5.1f}%  Ginstr/s {tot[1]:6.3f}  mW {tot[2]:6.1f}  wakeups/s {tot[3]:6.0f}  GPU {tot[4]:5.2f}%  MB {tot[5]:6.1f} | WindowServer CPU {wcpu:5.1f}% GPU {wgpu:5.2f}%")
for r in rows:
    print(f"    {r[0]:14s} CPU {r[1]:5.1f}%  Ginstr/s {r[2]:6.3f}  mW {r[3]:6.1f}  wakeups/s {r[4]:6.0f}  GPU {r[5]:5.2f}%  MB {r[6]:6.1f}")
