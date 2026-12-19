#!/usr/bin/env python3
"""Capture exact public compiler/guest observations from the selected checkout."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess


def capture(repo, output):
    output.mkdir()
    command = ["cargo", "build", "--frozen", "-p", "ferreth-compiler", "--lib", "--message-format=json"]
    build = subprocess.run(command, cwd=repo, check=True, text=True, stdout=subprocess.PIPE)
    libraries = {}
    for line in build.stdout.splitlines():
        message = json.loads(line)
        if message.get("reason") == "compiler-artifact":
            name = message["target"]["name"]
            for path in message["filenames"]:
                if path.endswith(".rlib") and name in ("ferreth_compiler", "alloy_primitives"):
                    libraries[name] = Path(path)
    if set(libraries) != {"ferreth_compiler", "alloy_primitives"}:
        raise RuntimeError(f"missing required build artifacts: {libraries}")
    probe = Path(__file__).with_name("observe.rs").resolve()
    binary = output / "observe"
    args = ["rustc", "--edition=2021", str(probe), "-L", f"dependency={libraries['alloy_primitives'].parent}"]
    for name, path in libraries.items():
        args.extend(["--extern", f"{name}={path}"])
    subprocess.run([*args, "-o", str(binary)], cwd=repo, check=True)
    records = output / "records"
    subprocess.run([str(binary), str(records)], cwd=output, check=True, stdin=subprocess.DEVNULL)
    entries = sorted(path for path in records.rglob("*") if path.is_file())
    with (output / "manifest.sha256").open("x") as manifest:
        for path in entries:
            manifest.write(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.relative_to(records)}\n")
    print(f"{len(list(path for path in records.iterdir() if path.is_dir()))} specimens, {len(entries)} exact files")


def compare(baseline, candidate):
    def paths(root):
        return {path.relative_to(root) for path in root.rglob("*") if path.is_file()}
    expected, actual = paths(baseline), paths(candidate)
    if expected != actual:
        raise RuntimeError(f"missing {expected - actual}, unexpected {actual - expected}")
    for path in sorted(expected):
        if (baseline / path).read_bytes() != (candidate / path).read_bytes():
            raise RuntimeError(f"byte difference: {path}")
    print(f"{len(expected)} exact files match byte for byte")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    cap = sub.add_parser("capture")
    cap.add_argument("repo", type=Path)
    cap.add_argument("output", type=Path)
    cmp = sub.add_parser("compare")
    cmp.add_argument("baseline", type=Path)
    cmp.add_argument("candidate", type=Path)
    args = parser.parse_args()
    if args.command == "capture":
        capture(args.repo.resolve(), args.output.resolve())
    else:
        compare(args.baseline.resolve(), args.candidate.resolve())


if __name__ == "__main__":
    main()
