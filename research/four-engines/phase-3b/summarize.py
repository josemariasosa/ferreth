"""Reduce a scratch campaign to checkpoint and timing summaries."""
import csv
import math
from pathlib import Path
import statistics
import sys


def main():
    root = Path(sys.argv[1])
    output = Path(sys.argv[2])
    names = ("oracle-a", "oracle-b", "control-a64", "candidate-a64",
             "control-b64", "candidate-b64", "campaign-a", "campaign-b")
    with (output / "checkpoints.csv").open("w", newline="") as stream, \
         (output / "latency.tsv").open("w") as timing, \
         (output / "campaign-results.txt").open("w") as summaries:
        checkpoints = csv.writer(stream, lineterminator="\n")
        print("run\tframes\tmetric\tmean_ms\tp50_ms\tp95_ms\tmax_ms", file=timing)
        for name in names:
            run = root / name
            if not (run / "result.txt").exists():
                continue
            print(name, file=summaries)
            print((run / "result.txt").read_text(), file=summaries, end="")
            with (run / "samples.csv").open() as samples:
                events = csv.DictReader(samples)
                if name == names[0]:
                    checkpoints.writerow(["run", *events.fieldnames])
                for row in events:
                    if row["stage"] != "poll":
                        checkpoints.writerow([name, *row.values()])
            if not (run / "latency.tsv").exists():
                print((run / "run.log").read_text()[-2500:], file=summaries)
                continue
            with (run / "latency.tsv").open() as raw_latency:
                rows = list(csv.DictReader(raw_latency, delimiter="\t"))
            for metric in ("frame_ns", "construction_ns", "execution_ns"):
                values = sorted(int(row[metric]) / 1e6 for row in rows)
                mean, p50 = statistics.mean(values), statistics.median(values)
                p95, high = values[math.ceil(len(values) * 0.95) - 1], values[-1]
                print(f"{name}\t{len(values)}\t{metric}\t{mean:.6f}\t{p50:.6f}\t{p95:.6f}\t{high:.6f}", file=timing)


if __name__ == "__main__":
    main()
