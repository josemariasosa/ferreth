#!/usr/bin/env python3
"""Replay the historical four-way audit against a committed Ferreth tree."""

import argparse
from collections import Counter
from copy import deepcopy
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import runpy
import subprocess
import sys


PROBE = Path("research/audits/v0.2.0/probes/differential")
COMPILER = Path("crates/ferreth-compiler")
DIRECTED = 63
BATCH = 2000
REFERENCE = {"revm": "43.0.3", "revm-interpreter": "43.0.2"}
GENERATED_KINDS = {"random", "stop-tail", "inject-unsupported"}
FRAME_FIELDS = {"id", "kind", "seed", "bytecode", "gas", "init", "ferreth", "revm", "image", "pubs"}


def sha256(path):
    with path.open("rb") as stream:
        digest = hashlib.sha256()
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
        return digest.hexdigest()


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def stanza(lock, package):
    pattern = rf'^\[\[package\]\]\nname = "{re.escape(package)}"\n.*?(?=\n\n|\Z)'
    matches = re.findall(pattern, lock, re.MULTILINE | re.DOTALL)
    if len(matches) != 1:
        raise ValueError(f"expected one {package} lock stanza, found {len(matches)}")
    return matches[0]


def compiler_graph(metadata, lock, manifest):
    packages = {package["id"]: package for package in metadata["packages"]}
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    roots = [package["id"] for package in packages.values()
             if Path(package["manifest_path"]) == manifest]
    if len(roots) != 1:
        raise ValueError("expected one compiler root at the candidate manifest")

    def identity(package_id):
        package = packages[package_id]
        name, version, source = (package[key] for key in ("name", "version", "source"))
        if source is None:
            location = Path(package["manifest_path"]).relative_to(manifest.parents[2])
            return name, version, str(location), ""
        checksum = ""
        if source.startswith("registry+"):
            # The metadata source omits the registry checksum. Match the exact lock row.
            header = f'[[package]]\nname = "{name}"\nversion = "{version}"\nsource = "{source}"\n'
            match = re.findall(re.escape(header) + r'checksum = "([a-f0-9]{64})"', lock)
            if len(match) != 1:
                raise ValueError(f"missing or ambiguous checksum for {package_id}")
            checksum = match[0]
        elif not source.startswith("git+") or not re.search(r"#[a-f0-9]{40}$", source):
            raise ValueError(f"unsupported or unpinned source for {package_id}")
        return name, version, source, checksum

    pending = roots
    graph = {}
    while pending:
        package_id = pending.pop()
        key = identity(package_id)
        if key in graph:
            continue
        node = nodes[package_id]
        edges = []
        for dependency in node["deps"]:
            kinds = [kind for kind in dependency["dep_kinds"] if kind["kind"] != "dev"]
            if kinds:
                edges.append((dependency["name"], identity(dependency["pkg"]),
                              sorted((kind["kind"] or "", kind["target"] or "") for kind in kinds)))
                pending.append(dependency["pkg"])
        graph[key] = {"features": sorted(node["features"]), "edges": sorted(edges)}
    return graph


def coverage(rows, oracle):
    outcomes = Counter()
    directed = {}
    rejections = {}
    deep_mixed = {}
    opcodes = set()
    push32_lengths = set()
    for row in rows:
        case = row["id"]
        kind = row["kind"]
        code = bytes.fromhex(row["bytecode"])
        gas = int(row["gas"])
        depth = len(row["init"])
        if case < DIRECTED:
            directed.setdefault(kind, []).append(case)
            if kind == "push32-trunc":
                push32_lengths.add(len(code) - 1)
        rejection = oracle["admission"](code)
        result = row["ferreth"]
        if rejection is not None:
            rejections[case] = rejection
            outcomes["rejected"] += 1
            continue
        outcome = result["status"]
        if outcome == "GuestException":
            outcome = oracle["HALT"][result["exc"]]
        elif outcome != "Normal" or result["exc"] != 0:
            raise ValueError(f"unexpected Ferreth status for case {case}")
        outcomes[outcome] += 1
        program = set()
        pc = 0
        while pc < len(code):
            op = code[pc]
            program.add(op)
            if op == 0:
                break
            pc += 1 + (op - 0x5F if 0x60 <= op <= 0x7F else 0)
        opcodes.update(program)
        if case >= DIRECTED and depth >= 1022 and len(program - {0}) > 1:
            deep_mixed[case] = {"depth": depth, "gas": gas, "outcome": outcome}
    return {"directed": directed, "mixed_near_capacity": deep_mixed, "opcodes": sorted(opcodes),
            "outcomes": outcomes, "push32_immediate_lengths": sorted(push32_lengths),
            "rejections": rejections}


def replay(args, root, out, record):
    def run(command, label, cwd=root, statuses=(0,), env=None):
        stdout = out / f"{label}.stdout"
        stderr = out / f"{label}.stderr"
        entry = {"argv": command, "cwd": str(cwd), "stdin": "/dev/null",
                 "stdout": stdout.name, "stderr": stderr.name}
        record["commands"].append(entry)
        with stdout.open("xb") as output, stderr.open("xb") as errors:
            result = subprocess.run(command, cwd=cwd, env=env, stdin=subprocess.DEVNULL,
                                    stdout=output, stderr=errors)
        entry["exit"] = result.returncode
        if result.returncode not in statuses:
            raise ValueError(f"{label} exited {result.returncode}; see {stderr}")
        return stdout

    tree = run(["git", "rev-parse", "--verify", f"{args.commit}^{{tree}}"], "tree")
    commit = run(["git", "rev-parse", "--verify", f"{args.commit}^{{commit}}"], "commit")
    if commit.read_text().strip() != args.commit:
        raise ValueError("requested object is not the resolved commit")
    archive = out / "candidate.tar"
    run(["git", "archive", "--format=tar", f"--output={archive}", args.commit], "archive")
    candidate = out / "candidate"
    candidate.mkdir()
    run(["tar", "-xf", str(archive), "-C", str(candidate)], "extract")
    probe = candidate / PROBE
    workspace_lock = candidate / "Cargo.lock"
    probe_lock = probe / "Cargo.lock"
    record["candidate"] = {"commit": args.commit, "tree": tree.read_text().strip(),
                           "archive_sha256": sha256(archive), "lock_sha256": sha256(workspace_lock)}
    record["harness"] = {name: sha256(probe / name) for name in
                         ("Cargo.toml", "Cargo.lock", "src/main.rs", "oracle.py")}
    workspace_text = workspace_lock.read_text()
    historical_text = probe_lock.read_text()
    compiler = stanza(historical_text, "ferreth-compiler")
    candidate_compiler = stanza(workspace_text, "ferreth-compiler")
    version_line = r'(?m)^version = "[^"]+"$'
    if re.sub(version_line, "", compiler) != re.sub(version_line, "", candidate_compiler):
        raise ValueError("compiler lock stanza differs beyond the local package version")
    lock_text = historical_text.replace(compiler, candidate_compiler).replace(
        stanza(historical_text, "rvemu"), stanza(workspace_text, "rvemu"))
    probe_lock.write_text(lock_text)
    record["probe_lock_sha256"] = sha256(probe_lock)
    (out / "probe.Cargo.lock").write_text(lock_text)

    rust = run(["rustc", "-Vv"], "rustc").read_text()
    host, = re.findall(r"(?m)^host: (\S+)$", rust)
    record["target"] = host
    run(["cargo", "-V"], "cargo")
    run(["dtc", "--version"], "dtc")
    env = dict(os.environ, CARGO_TARGET_DIR=str(out / "build"))
    record["cargo_target_dir"] = env["CARGO_TARGET_DIR"]
    for label, directory in (("candidate", candidate), ("probe", probe)):
        run(["cargo", "fetch", "--locked", "--target", host], f"{label}-fetch", directory, env=env)
        run(["cargo", "metadata", "--frozen", "--format-version", "1", "--filter-platform", host],
            f"{label}-metadata", directory, env=env)
    candidate_meta = json.loads((out / "candidate-metadata.stdout").read_text())
    probe_meta = json.loads((out / "probe-metadata.stdout").read_text())
    manifest = candidate / COMPILER / "Cargo.toml"
    production = compiler_graph(candidate_meta, workspace_text, manifest)
    evaluated = compiler_graph(probe_meta, lock_text, manifest)
    for label, graph in (("candidate", production), ("probe", evaluated)):
        write_json(out / f"{label}-compiler-graph.json",
                   [{"package": key, **graph[key]} for key in sorted(graph)])
    if production != evaluated:
        raise ValueError("compiler dependency graphs differ; inspect the two graph artifacts")
    record["compiler_graph_packages"] = len(production)
    record["compiler_graph_edges"] = sum(len(node["edges"]) for node in production.values())
    for name, version in REFERENCE.items():
        pinned = stanza(historical_text, name)
        resolved = [package for package in probe_meta["packages"] if package["name"] == name]
        if (len(resolved) != 1 or resolved[0]["version"] != version
                or f'source = "{resolved[0]["source"]}"' not in pinned
                or stanza(lock_text, name) != pinned):
            raise ValueError(f"historical reference identity mismatch for {name}")
    record["reference"] = REFERENCE
    run(["cargo", "build", "--frozen", "--release", "--target", host], "build", probe, env=env)
    if (sha256(workspace_lock) != record["candidate"]["lock_sha256"]
            or sha256(probe_lock) != record["probe_lock_sha256"]):
        raise ValueError("a Cargo lock changed during the replay")

    binary = out / "build" / host / "release" / "ferreth-audit-differential"
    record["probe_binary_sha256"] = sha256(binary)
    total = DIRECTED + args.generated
    capture = out / "frames.jsonl"
    rows = []
    with capture.open("xb") as combined:
        for start in range(0, total, BATCH):
            end = min(start + BATCH, total)
            batch = run([str(binary), str(args.seed), str(args.generated), str(start), str(end)],
                        f"frames-{start}", out)
            data = batch.read_bytes()
            combined.write(data)
            if not data.endswith(b"\n"):
                raise ValueError(f"incomplete JSONL batch starting at case {start}")
            cases = [json.loads(line) for line in data.splitlines()]
            if ([row["id"] for row in cases] != list(range(start, end))
                    or any(row["seed"] != args.seed for row in cases)):
                raise ValueError(f"unexpected case count, IDs or seed in batch starting at {start}")
            for row in cases:
                if not FRAME_FIELDS.issubset(row):
                    raise ValueError(f"missing capture fields for case {row['id']}")
                if (row["id"] >= DIRECTED) != (row["kind"] in GENERATED_KINDS):
                    raise ValueError(f"unexpected directed/generated case split at {row['id']}")
            rows.extend(cases)

    oracle = probe / "oracle.py"
    comparison = run([sys.executable, str(oracle), str(capture)], "positive", out).read_text()
    counts = re.findall(r"(?m)^cases: (\d+)  admitted: (\d+)  rejected-by-model: (\d+) "
                        r"\(agree (\d+)\)  rv64-model-checked: (\d+)$", comparison)
    if len(counts) != 1 or re.findall(r"(?m)^MISMATCHES: (\d+)$", comparison) != ["0"]:
        raise ValueError("missing or unsuccessful comparator summary")
    seen, admitted, rejected, agreed, checked = map(int, counts[0])
    if seen != total or seen != admitted + rejected or rejected != agreed or admitted != checked:
        raise ValueError("comparator counts do not account for every case")
    record["positive"] = {"rows": seen, "admitted": admitted, "rejected": rejected,
                          "rv64_checked": checked, "mismatches": 0, "sha256": sha256(capture)}
    record["coverage"] = coverage(rows, runpy.run_path(str(oracle)))
    if len(record["coverage"]["rejections"]) != rejected:
        raise ValueError("coverage inventory and comparator admission counts disagree")
    write_json(out / "coverage.json", record["coverage"])

    control = deepcopy(rows[18])
    result = control["ferreth"]
    if (control["kind"] != "exact-gas-stop" or result["status"] != "Normal"
            or len(result["stack"]) != 1):
        raise ValueError("case 18 is not the expected successful stack control")
    original = result["stack"][0]
    replacement = f"{int(original, 16) ^ 1:064x}"
    result["stack"][0] = replacement
    negative = out / "negative-case-18.jsonl"
    negative.write_text(json.dumps(control) + "\n")
    output = run([sys.executable, str(oracle), str(negative)], "negative", out, statuses=(1,))
    report = output.read_text()
    diagnostics = re.findall(r"(?m)^ +\(18, 'exact-gas-stop', '(\S+)', ", report)
    if (sorted(diagnostics) != ["MODEL-STACK", "REVM-STACK", "RV64-STACK"]
            or re.findall(r"(?m)^MISMATCHES: (\d+)$", report) != ["3"]):
        raise ValueError("negative control did not produce the expected case 18 stack mismatches")
    record["negative"] = {"case": 18, "original": original, "replacement": replacement,
                          "diagnostics": diagnostics, "sha256": sha256(negative)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--commit", required=True, help="full candidate commit SHA")
    parser.add_argument("--out", required=True, type=Path, help="new scratch directory")
    parser.add_argument("--seed", required=True, type=int)
    parser.add_argument("--generated", required=True, type=int)
    args = parser.parse_args()
    if not re.fullmatch(r"[a-f0-9]{40}", args.commit):
        parser.error("--commit requires a full lowercase commit SHA")
    if not 0 <= args.seed < 2**64 or not 0 <= args.generated < 2**32 - DIRECTED:
        parser.error("seed or generated count is out of range")
    wrapper = Path(__file__).resolve()
    root = wrapper.parents[len(PROBE.parts)]
    out = args.out.resolve()
    record = {"wrapper_sha256": sha256(wrapper), "argv": sys.argv, "seed": args.seed,
              "generated": args.generated, "directed": DIRECTED,
              "platform": platform.platform(), "python": sys.version, "commands": []}
    try:
        out.mkdir()
    except OSError as error:
        parser.error(str(error))
    try:
        replay(args, root, out, record)
    except (OSError, ValueError, KeyError, TypeError) as error:
        record["failure"] = str(error)
        print(f"Replay failed: {error}", file=sys.stderr)
        return 1
    finally:
        write_json(out / "record.json", record)
    print(f"Replay passed. Evidence: {out / 'record.json'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
