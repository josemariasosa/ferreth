"""Replay the exact Ghost of RO RED, GREEN, and frozen identity gates."""
import argparse
from collections import Counter
import hashlib
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target/giant-word"
EXCLUDED = {"push32_migrated_full_width", "push32_migrated_directed", "push32_migrated_random"}
IGNORED = {
    "capture_canonical_observations",
    "compiler::symbolic::tests::gas::gas_capacity_boundary",
    "compiler::symbolic::tests::pop_dup1::pop_dup1_capacity_probe",
    "compiler::symbolic::tests::push1_capacity_boundary",
    "measure_symbolic_guest_capacity",
}


def gate(name, command, expected_exit=0):
    result = subprocess.run(command, cwd=ROOT, text=True, capture_output=True)
    (OUT / f"{name}.out").write_text(result.stdout)
    (OUT / f"{name}.err").write_text(result.stderr)
    assert result.returncode == expected_exit, (name, result.returncode, result.stderr)
    return result.stdout, result.stderr


def red():
    output, _ = gate("red", ["cargo", "test", "--frozen", "-p", "ferreth-conformance",
                             "--test", "push32_conformance", "--", "--nocapture",
                             "--test-threads=1"], 101)
    expected = {
        "full width", "ADD then SUB", "SUB then ADD", "multiple dependent operations",
        "overflow then underflow", "multi-limb carry then borrow", "top operand first",
        "multiple stack values and top result",
    } | {f"random program {i}" for i in range(500)}
    suffix = " revm=ok canonical=Compile(UnsupportedInstruction { opcode: 127, offset: 0 }) unexpected=false"
    specimens = re.findall(r"specimen=(.*)", output)
    assert all(row.endswith(suffix) for row in specimens)
    assert Counter(row[:-len(suffix)] for row in specimens) == Counter(expected)
    batches = re.findall(r"^batch=.*$", output, re.M)
    assert batches == [
        f"batch={batch} executed={n} revm_successes={n} canonical_successes=0 "
        f"push32_rejections={n} unexpected_failures=0"
        for batch, n in [("directed", 7), ("full_width", 1), ("random", 500)]
    ]
    failure_summary = output.split("\nfailures:\n")[-1]
    assert Counter(re.findall(r"^    (push32_migrated_\w+)$", failure_summary, re.M)) == Counter(EXCLUDED)
    assert "0 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out" in failure_summary
    assert "random composition: ADD=2698 SUB=2812" in output
    print("RED exit 101; 508 unique specimens, three intentional failures.")
    print(*batches, sep="\n")
    print("random composition: ADD=2698 SUB=2812")


def targets(stderr):
    return [line.strip() for line in stderr.splitlines()
            if line.lstrip().startswith(("Running ", "Doc-tests "))]


def listing(stdout, stderr):
    headers = targets(stderr)
    blocks = re.split(r"^\d+ tests?, 0 benchmarks?\n", stdout, flags=re.M)
    assert len(headers) == len(set(headers)) == len(blocks) - 1 == 35
    assert not blocks[-1].strip()
    inventories = {}
    for header, block in zip(headers, blocks):
        names = [line.removesuffix(": test") for line in block.splitlines() if line]
        assert len(names) == len(set(names))
        inventories[header] = set(names)
    return inventories


def green():
    test = ["cargo", "test", "--frozen", "--workspace"]
    selection = ["--exact"]
    for name in sorted(EXCLUDED):
        selection.extend(["--skip", name])
    all_names = listing(*gate("all", test + ["--", "--list"]))
    selected = listing(*gate("green-list", test + ["--", "--list"] + selection))
    assert list(all_names) == list(selected)
    exclusions = {header: names - selected[header] for header, names in all_names.items()
                  if names != selected[header]}
    [(header, omitted)] = exclusions.items()
    assert header.startswith("Running tests/push32_conformance.rs ")
    assert omitted == EXCLUDED
    inventory = "cargo_target\ttest_name\tgreen\n"
    for header, names in all_names.items():
        for name in sorted(names) or ["-"]:
            included = "yes" if name not in exclusions.get(header, set()) else "no"
            inventory += f"{header}\t{name}\t{included}\n"
    digest = hashlib.sha256(inventory.encode()).hexdigest()
    # The Phase 5 digest includes Cargo executable names/hashes and target order.
    assert digest == "a641d2cb325e94382756b3029cbe2a2747499ba1fbd7b49ded9c13712062439d", digest
    (OUT / "inventory.tsv").write_text(inventory)
    stdout, stderr = gate("green", test + ["--no-fail-fast", "--"] + selection)
    assert targets(stderr) == list(selected)
    blocks = re.split(r"^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; "
                      r"(\d+) measured; (\d+) filtered out.*$", stdout, flags=re.M)
    assert len(blocks) == 6 * len(selected) + 1 and not blocks[-1].strip()
    total = Counter()
    ignored = set()
    for i, (header, names) in enumerate(selected.items()):
        start = 6 * i
        results = re.findall(r"^test (\S+)(?: - should panic)? \.\.\. (ok|ignored)(?:, .*)?$",
                             blocks[start], re.M)
        assert Counter(name for name, _ in results) == Counter(names), header
        count = Counter(status for _, status in results)
        ignored.update(name for name, status in results if status == "ignored")
        filtered = len(exclusions.get(header, set()))
        assert tuple(map(int, blocks[start+1:start+6])) == (count["ok"], 0, count["ignored"], 0, filtered)
        total.update(count)
    assert sum(map(len, all_names.values())) == 291
    assert total == {"ok": 283, "ignored": 5}
    assert ignored == IGNORED
    print(f"GREEN exact Phase 5 inventory SHA-256 {digest}.")
    print("35 targets; 291 discovered, 288 selected, 283 passed, 5 ignored, 3 excluded, 0 failed.")
    print(*sorted(ignored), sep="\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("gate", nargs="?", choices=["all", "red", "green", "identity"], default="all")
    mode = parser.parse_args().gate
    OUT.mkdir(parents=True, exist_ok=True)
    if mode in ("all", "red"):
        red()
    if mode in ("all", "green"):
        green()
    if mode in ("all", "identity"):
        stdout, _ = gate("identity-compare", ["python3", "research/ghost-of-ro/compare.py"])
        line = "63 expected, 63 actual, 0 differences"
        assert line in stdout
        print(line)


if __name__ == "__main__":
    main()
