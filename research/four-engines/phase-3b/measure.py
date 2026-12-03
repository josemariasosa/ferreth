"""Measure one macOS arm64 campaign process with the RF-037 task API."""
import argparse
import csv
import ctypes as c
import os
from pathlib import Path
import re
import resource
import signal
import subprocess
import time


class TaskInfo(c.Structure):
    _fields_ = [(name, c.c_uint64) for name in
                ("virtual", "resident", "user", "system", "threads_user", "threads_system")]
    _fields_ += [(name, c.c_int32) for name in
                 ("policy", "faults", "pageins", "cow", "sent", "received",
                  "mach", "unix", "csw", "threads", "running", "priority")]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("campaign", choices=("A", "B"))
    parser.add_argument("count", type=int, choices=(1, 16, 64, 5000))
    parser.add_argument("registry", type=Path)
    parser.add_argument("directory", type=Path)
    parser.add_argument("mode", choices=("record", "compare"))
    parser.add_argument("backend", choices=("registry", "headless"))
    args = parser.parse_args()
    if args.backend == "registry" and args.count > 64:
        parser.error("registry runs are limited to 64 constructions")
    if args.backend == "headless" and args.mode == "record":
        parser.error("only the registry may record the oracle")

    libproc = c.CDLL("/usr/lib/libproc.dylib", use_errno=True)
    libproc.proc_pidinfo.argtypes = [c.c_int, c.c_int, c.c_uint64, c.c_void_p, c.c_int]
    args.directory.mkdir()
    log = args.directory / "run.log"
    sampled_peak = 0
    max_threads = 0
    checkpoints = []
    summary = ""
    done = False
    failure = ""
    start = time.monotonic()
    with log.open("wb") as output, log.open() as reader,          (args.directory / "samples.csv").open("w", newline="") as samples:
        writer = csv.writer(samples)
        writer.writerow(("elapsed_s", "stage", "completed", "native_threads",
                         "rss_bytes", "vsz_bytes", "malloc_blocks", "malloc_in_use_bytes",
                         "malloc_reserved_bytes"))
        child = subprocess.Popen(
            [args.binary.resolve(), args.campaign, str(args.count),
             args.registry.resolve(), args.mode],
            cwd=args.directory, stdin=subprocess.DEVNULL, stdout=output,
            stderr=subprocess.STDOUT, start_new_session=True,
        )
        try:
            completed = 0
            while True:
                malloc_stats = ("", "", "")
                for line in reader:
                    checkpoint = re.fullmatch(r"checkpoint (baseline|drop|settled|extended) (\d+) (\d+) (\d+) (\d+)\n", line)
                    if checkpoint:
                        stage, count, *malloc_stats = checkpoint.groups()
                        completed = int(count)
                        checkpoints.append((stage, completed))
                        break
                    if line.startswith("summary "):
                        summary = line
                    if line.strip() == "done":
                        done = True
                        child.wait(timeout=5)
                        break
                else:
                    stage = "poll"

                alive = child.poll() is None
                elapsed = time.monotonic() - start
                if not alive:
                    break
                if elapsed > 240:
                    raise RuntimeError("240-second wall time guard")
                task = TaskInfo()
                size = libproc.proc_pidinfo(child.pid, 4, 0, c.byref(task), c.sizeof(task))
                if size != c.sizeof(task):
                    if child.poll() is not None:
                        continue
                    raise RuntimeError(f"proc_pidinfo returned {size}, errno={c.get_errno()}")
                sampled_peak = max(sampled_peak, task.resident)
                max_threads = max(max_threads, task.threads)
                writer.writerow((f"{elapsed:.3f}", stage, completed,
                                 task.threads, task.resident, task.virtual, *malloc_stats))
                if task.resident > 3 * 1024**3 or task.threads > 96:
                    raise RuntimeError("RSS or native thread guard")
                if args.backend == "headless" and task.threads != 1:
                    raise RuntimeError(f"unexpected headless native thread count {task.threads}")
                if stage != "poll":
                    (args.directory / f"ack-{stage}-{completed}").touch()
                time.sleep(0.05)
        except (RuntimeError, subprocess.TimeoutExpired) as error:
            failure = str(error)
        finally:
            if child.poll() is None:
                try:
                    os.killpg(child.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                except PermissionError:
                    if child.poll() is None:
                        child.kill()
            status = child.wait(timeout=5)
    expected = [("baseline", 0)]
    interval = 250 if args.count == 5000 else 16
    expected.extend(("drop", n) for n in range(interval, args.count, interval))
    expected.extend((("drop", args.count), ("settled", args.count)))
    if args.count == 5000:
        expected.append(("extended", args.count))
    valid_summary = re.fullmatch(
        rf"summary attempted={args.count} completed={args.count} mismatches=0 "
        r"caught_panics=0 host_errors=0 loop_elapsed_ns=\d+\n", summary
    )
    passed = status == 0 and checkpoints == expected and valid_summary and done and not failure
    report = (
        f"result={'PASS' if passed else 'FAIL'} exit={status} wall_seconds={time.monotonic()-start:.3f} "
        f"sampled_peak_rss_bytes={sampled_peak} "
        f"rusage_peak_rss_bytes={resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss} "
        f"max_native_threads={max_threads} reason={failure or 'process exited'}"
    )
    (args.directory / "result.txt").write_text(report + "\n" + summary)
    print(report)
    print(summary.rstrip())
    if not passed:
        print(log.read_text()[-2500:])
        raise SystemExit(1)


if __name__ == "__main__":
    main()
