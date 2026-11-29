"""Run selected directed cases on the project-pinned EELS Cancun runner."""
import csv
from importlib.metadata import distribution
import json
from pathlib import Path
import runpy
import sys

ROOT = Path(__file__).resolve().parents[2]
PIN = "d15ecf40062fcfe20d23b7b5ff1c078bcbe251c3"
CASES = {
    "trunc-00", "trunc-01", "trunc-31", "full-stop-dead", "stop-dead",
    "depth-0-gas-2", "depth-0-gas-3", "depth-1023-gas-3",
    "depth-1024-gas-2", "depth-1024-gas-3", "overflow-residual",
    "prefix-oog", "prefix-overflow", "mixed-eof", "mixed-stop",
    "mixed-gas-visible", "mixed-prefix-oog",
}


def main():
    installed = distribution("ethereum-execution")
    origin = json.loads(installed.read_text("direct_url.json"))
    assert origin["vcs_info"]["commit_id"] == PIN, origin
    run_frame = runpy.run_path(str(ROOT / "research/eels-cancun/run_frame.py"))["run_frame"]
    print("id\tseed_prefix_bytes\tseed_prefix_gas\ttotal_limit\tresult\tpc\tremaining\tdepth\tseed_equal\tsuffix_after_seed")
    observed = set()
    with open(sys.argv[1]) as reference:
        for row in csv.DictReader(reference, delimiter="\t"):
            name = row["id"]
            if name not in CASES:
                continue
            observed.add(name)
            depth = int(row["seed_depth"])
            seed = list(range(1, depth + 1))
            # EELS has no seed argument. Use a charged executable prefix and
            # add its exact gas cost so the probe site sees the same state.
            prefix = b"".join(b"\x61" + word.to_bytes(2, "big") for word in seed)
            prefix_gas = 3 * depth
            limit = int(row["limit"]) + prefix_gas
            frame = run_frame(prefix + bytes.fromhex(row["code_hex"]), limit)
            error = type(frame.error).__name__ if frame.error else "None"
            suffix = ",".join(f"{int(word):064x}" for word in frame.stack[depth:]) or "-"
            seed_equal = frame.stack[:depth] == seed
            print(name, len(prefix), prefix_gas, limit, error, frame.pc, frame.gas_left,
                  len(frame.stack), seed_equal, suffix, sep="\t")
            expected = {"Stop": "None", "OutOfGas": "OutOfGasError",
                        "StackOverflow": "StackOverflowError"}[row["raw_result"]]
            assert error == expected, (name, error)
            assert int(frame.gas_left) == int(row["settled_remaining"]), name
            if error == "None":
                assert seed_equal and suffix == row["observed_suffix_after_seed"], name
    assert observed == CASES


if __name__ == "__main__":
    main()
