#!/usr/bin/env python3
"""Replay the native differential in disposable copies of the same Ferreth tree."""

import argparse
import filecmp
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import zipfile


HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
BASELINE = "c3370a5138cdf187cf3949303d5b01f98f242b18"
CARGO = ["cargo", "+1.98.1"]
NATIVE = ["--test-threads=1"]
DEP = Path("crates/ferreth-compiler")
LOCK_SHA256 = {
    "a": "5d91d4bc0422ef1425c2d2538b904f927478642279ea82b0657f8ac4dfc76cdc",
    "b": "af5d159ed8de9e8f663bb7fb2902f9244d5c2451d2c1ed047ffa33e9873d94db",
    "c": "af5d159ed8de9e8f663bb7fb2902f9244d5c2451d2c1ed047ffa33e9873d94db",
}


def substitute(path, old, new):
    source = path.read_text()
    if source.count(old) != 1:
        raise ValueError(f"{path}: expected exactly one source anchor")
    path.write_text(source.replace(old, new))


def configure(root, configuration):
    source = root / DEP / "src"
    if configuration != "a":
        for path in [DEP / "Cargo.toml", Path("Cargo.lock")]:
            shutil.copyfile(REPO / path, root / path)
    assert hashlib.sha256((root / "Cargo.lock").read_bytes()).hexdigest() == LOCK_SHA256[configuration]
    if configuration == "c":
        substitute(
            source / "rv64/executor/rvemu.rs",
            "emulator: Emulator::new_headless(),",
            "emulator: Emulator::new_sparse(),",
        )
    shutil.copyfile(HERE / "observe.rs", source / "hollow_observe.rs")
    substitute(
        source / "orchestrator.rs",
        "fn execute_raw_program(",
        'include!("hollow_observe.rs");\n\nfn execute_raw_program(',
    )
    substitute(
        source / "orchestrator.rs",
        "    Ok(OrchestratorResult {",
        """    record_qualification_frame(
        &machine_code, initial_stack, &body_report, &termination_report, &guest_result, total,
    );
    Ok(OrchestratorResult {""",
    )


def run(work, configuration):
    output = work / configuration
    output.mkdir()
    (output / "images").mkdir()
    root = output / "checkout"
    archive = output / "baseline.zip"
    subprocess.run(
        ["git", "archive", "--format=zip", "--output", str(archive), BASELINE],
        cwd=REPO, check=True,
    )
    with zipfile.ZipFile(archive) as snapshot:
        snapshot.extractall(root)
    configure(root, configuration)

    env = os.environ.copy()
    env.pop("FERRETH_AUD002_ENDURANCE", None)
    env.pop("FERRETH_GHOST_ACTUAL", None)
    env["FERRETH_HOLLOW_OUTPUT"] = str(output)

    def cargo(label, args, **extra_env):
        logfile = output / f"{label}.log"
        print(f"{configuration} {label} → {logfile}", flush=True)
        with logfile.open("w") as log:
            subprocess.run(
                CARGO + args, cwd=root, env=env | extra_env, stdin=subprocess.DEVNULL,
                stdout=log, stderr=subprocess.STDOUT, check=True,
            )
        return logfile.read_text()

    cargo("workspace", ["test", "--frozen", "--workspace", "--no-fail-fast", "--", *NATIVE])
    cargo("ghost", [
        "test", "--frozen", "-p", "ferreth-conformance", "--test", "ghost_of_ro_baseline", "--",
        "--ignored", "--exact", "capture_canonical_observations", *NATIVE,
    ], FERRETH_GHOST_ACTUAL=str(output / "ghost.tsv"))
    lifecycle = cargo("lifecycle", [
        "test", "--frozen", "-p", "ferreth-compiler", "--test", "rv64_lifecycle", "--",
        "--nocapture", *NATIVE,
    ])
    assert re.search(r"completed 12 independent frames at \d+ native threads", lifecycle)
    specimens = re.findall(
        r'^        name: "([a-z0-9_]+)",$',
        (root / DEP / "tests/aud008_abyss.rs").read_text(), re.MULTILINE,
    )
    assert len(specimens) == 19
    with (output / "aud008.txt").open("w") as observations:
        for name in specimens:
            result = cargo(f"aud008-{name}", [
                "test", "--frozen", "-p", "ferreth-compiler", "--test", "aud008_abyss", "--",
                "--ignored", "--exact", "specimen_child", "--nocapture", *NATIVE,
            ], AUD008_CASE=name)
            lines = re.findall(r"(?:^|(?<= \.\.\. ))(?:case=|result=|x[56]=|final_dram_byte=).*",
                               result, re.MULTILINE)
            assert lines and lines[0].startswith(f"case={name} "), name
            observations.write("\n".join(lines) + "\n\n")


def compare(work):
    baseline = work / "a"
    frames = sorted((baseline / "frames.txt").read_bytes().splitlines())
    images = sorted(path.name for path in (baseline / "images").iterdir())
    assert frames and images
    counts = re.compile(
        r"^test result: (.*?; \d+ filtered out);", re.MULTILINE,
    )
    tests = re.compile(r"^test (.*?) \.\.\. (ok|ignored|FAILED)(?:, (.*))?$", re.MULTILINE)
    baseline_log = (baseline / "workspace.log").read_text()
    inventory = counts.findall(baseline_log)
    outcomes = tests.findall(baseline_log)
    assert inventory
    assert filecmp.cmp(
        baseline / "ghost.tsv", HERE.parent.parent / "ghost-of-ro" / "baseline.tsv", shallow=False,
    ), "historical Ghost identity capture differs"
    for candidate in ("b", "c"):
        output = work / candidate
        observed = sorted((output / "frames.txt").read_bytes().splitlines())
        assert frames == observed, f"{candidate}: frame records differ"
        log = (output / "workspace.log").read_text()
        assert (inventory, outcomes) == (counts.findall(log), tests.findall(log)), candidate
        for name in ("ghost.tsv", "aud008.txt"):
            assert filecmp.cmp(baseline / name, output / name, shallow=False), (candidate, name)
        assert images == sorted(path.name for path in (output / "images").iterdir()), candidate
        for name in images:
            assert filecmp.cmp(
                baseline / "images" / name, output / "images" / name, shallow=False,
            ), (candidate, name)
    print(f"Equal across A/B/C: {len(frames)} frame records, {len(images)} exact RV64 images, "
          f"{len((baseline / 'ghost.tsv').read_bytes().splitlines()) - 1} identity specimens, "
          "19 AUD-008 child observations.")
    print("Sorted frame records SHA-256:", hashlib.sha256(b"\n".join(frames) + b"\n").hexdigest())
    for name in ("ghost.tsv", "aud008.txt"):
        print(f"{name} SHA-256:", hashlib.sha256((baseline / name).read_bytes()).hexdigest())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("work", type=Path, help="scratch directory")
    parser.add_argument("configuration", choices=["a", "b", "c", "compare"])
    args = parser.parse_args()
    if args.configuration == "compare":
        compare(args.work.resolve())
    else:
        run(args.work.resolve(), args.configuration)
