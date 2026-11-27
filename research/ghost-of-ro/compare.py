"""Compare a fresh canonical observation with the reviewed Phase 0 snapshot."""

import argparse
import csv
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def read_observations(path):
    with path.open(newline="", encoding="utf-8") as stream:
        reader = csv.DictReader(stream, delimiter="\t", quoting=csv.QUOTE_NONE)
        if not reader.fieldnames or reader.fieldnames[0] != "specimen":
            raise ValueError(f"{path}: missing specimen header")
        rows = {}
        for row in reader:
            identity = row["specimen"]
            if not identity or identity in rows or None in row or None in row.values():
                raise ValueError(f"{path}:{reader.line_num}: invalid row for {identity!r}")
            rows[identity] = row
        if not rows:
            raise ValueError(f"{path}: no specimens")
        return reader.fieldnames, rows


def compare(expected_path, actual_path):
    fields, expected = read_observations(expected_path)
    actual_fields, actual = read_observations(actual_path)
    if fields != actual_fields:
        print(f"Fields differ. Expected {fields}, actual {actual_fields}")
        return 1

    differences = 0
    for rows, other, message in [
        (expected, actual, "missing actual specimen"),
        (actual, expected, "unexpected actual specimen"),
    ]:
        for identity in sorted(rows.keys() - other.keys()):
            print(f"{identity}.specimen: {message}")
            differences += 1
    for identity in sorted(expected.keys() & actual.keys()):
        for field in fields:
            before, after = expected[identity][field], actual[identity][field]
            if before != after:
                print(f"{identity}.{field}: expected {before!r}, actual {after!r}")
                differences += 1
    print(f"{len(expected)} expected, {len(actual)} actual, {differences} differences")
    return int(differences != 0)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--expected", type=Path, default=HERE / "baseline.tsv",
        help="read-only expected file (an override is useful for negative controls)",
    )
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="ferreth-ghost-") as capture:
        actual = Path(capture) / "actual.tsv"
        subprocess.run(
            [
                "cargo", "test", "--frozen", "-p", "ferreth-conformance",
                "--test", "ghost_of_ro_baseline", "--", "--ignored", "--test-threads=1",
            ],
            cwd=ROOT,
            env={**os.environ, "FERRETH_GHOST_ACTUAL": str(actual)},
            check=True,
        )
        return compare(args.expected, actual)


if __name__ == "__main__":
    raise SystemExit(main())
