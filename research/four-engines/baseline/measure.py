import ctypes as c
import os
from pathlib import Path
import re
import resource
import signal
import subprocess as sp
import time

scratch = Path(__file__).resolve().parent
run = scratch / "run"
run.mkdir(exist_ok=False)
libproc = c.CDLL("/usr/lib/libproc.dylib", use_errno=True)
libproc.proc_pidinfo.argtypes = [c.c_int, c.c_int, c.c_uint64, c.c_void_p, c.c_int]

class TaskInfo(c.Structure):
    _fields_ = [(name, c.c_uint64) for name in
                ("virtual", "resident", "user", "system", "threads_user", "threads_system")]
    _fields_ += [(name, c.c_int32) for name in
                 ("policy", "faults", "pageins", "cow", "sent", "received",
                  "mach", "unix", "csw", "threads", "running", "priority")]

def vm():
    output = sp.check_output(["/usr/bin/vm_stat"], text=True, timeout=3)
    size = int(re.search(r"page size of (\d+)", output)[1])
    pages = [int(re.search(rf"Pages {key}:\s+(\d+)", output)[1])
             for key in ("free", "speculative")]
    return [size * n for n in pages]

print("initial free/speculative bytes:", vm(), flush=True)
for key in ("kern.num_taskthreads", "hw.memsize"):
    result = sp.run(["/usr/sbin/sysctl","-n", key], capture_output=True, text=True)
    print(key, result.returncode, (result.stdout or result.stderr).strip(), flush=True)
with (run / "probe.log").open("wb") as output, (run / "probe.log").open("rb") as reader, \
     (run / "samples.csv").open("w", buffering=1) as samples:
    samples.write("seconds,threads,rss_bytes,vsz_bytes,last_completed_index,free_bytes,speculative_bytes\n")
    start = time.monotonic()
    probe = sp.Popen([scratch / "target/release/ferreth-audit-differential", "leak"],
                    cwd=run, stdin=sp.DEVNULL, stdout=output, stderr=sp.STDOUT,
                    start_new_session=True)
    counter = -1
    samples_seen = 0
    info_error = None
    reason = "probe exited"
    free, speculative = "", ""
    next_vm = 0
    try:
        while probe.poll() is None:
            for line in reader:
                match = re.match(rb"LEAK ok iteration (\d+)", line)
                if match:
                    counter = int(match[1])
            elapsed = time.monotonic() - start
            if elapsed >= next_vm:
                free, speculative = vm()
                next_vm = elapsed + 1
            task = TaskInfo()
            got = libproc.proc_pidinfo(probe.pid, 4, 0, c.byref(task), c.sizeof(task))
            if got == c.sizeof(task):
                samples_seen += 1
                samples.write(f"{elapsed:.3f},{task.threads},{task.resident},{task.virtual},{counter},{free},{speculative}\n")
            else:
                info_error = (got, c.get_errno())
                samples.write(f"{elapsed:.3f},,,,{counter},{free},{speculative}\n")
            if elapsed >= 150 or counter >= 5000 or task.threads >= 5100 or task.resident > 3 * 1024**3:
                reason = "guard reached"
                break
            time.sleep(0.25)
    finally:
        if probe.poll() is None:
            try:
                os.killpg(probe.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        status = probe.wait(timeout=5)
    print(f"{reason}, exit={status}, elapsed={time.monotonic()-start:.3f}s, samples={samples_seen}, proc_pidinfo_error={info_error}, child_maxrss_bytes={resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss}")
print("ending free/speculative bytes:", vm())
print((run / "probe.log").read_text())
