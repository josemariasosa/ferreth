"""Capture Ferreth CLI admission for the specimens and isolated opcode controls."""

import argparse
import csv
import json
import subprocess
from pathlib import Path

from compile import PROFILES, write_json
from opcodes import push_width

BUDGET = "1000000"


def run(binary, bytecode):
    process = subprocess.run([str(binary), "execute", "--bytecode", bytecode, "--gas", BUDGET],
                             capture_output=True, text=True, check=False)
    return {"exit_code": process.returncode, "stdout": process.stdout, "stderr": process.stderr}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("captures", type=Path)
    parser.add_argument("binary", type=Path)
    args = parser.parse_args()
    binary = args.binary.resolve()
    specimens, controls = {}, {}
    for profile in PROFILES:
        artifact = json.loads((args.captures / profile / "ferrum-token.json").read_bytes())
        for label in ("creation", "runtime"):
            if label in artifact:
                specimens[f"{profile}_{label}"] = run(binary, artifact[label]["bytecode"])

    with (args.captures / "ferreth-opcodes.tsv").open(newline="") as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    by_byte = {int(row["opcode"], 16): (row["mnemonic"], row["ferreth_support"]) for row in rows}
    by_byte.setdefault(0x00, ("STOP", "Implemented"))
    by_byte.setdefault(0x5A, ("GAS", "Implemented"))
    for byte, (name, status) in sorted(by_byte.items()):
        # Give implemented stack consumers enough operands to reach Normal.
        depth = {"ADD": 2, "SUB": 2, "POP": 1, "DUP1": 1}.get(name, 0)
        code = "6001" * depth + f"{byte:02x}" + "00" * push_width(byte)
        result = run(binary, code)
        if status == "Implemented":
            matches = (result["exit_code"] == 0
                       and "Final status: Normal" in result["stdout"])
        elif status == "Partially supported":
            matches = (result["exit_code"] == 1
                       and "decoded but not supported" in result["stderr"])
        else:
            matches = (result["exit_code"] == 1
                       and f"0x{byte:02x} at byte offset 0" in result["stderr"])
        controls[f"0x{byte:02x} {name}"] = {
            "input": code, "matches_source_classification": matches, **result,
        }

    write_json(args.captures / "ferreth-admission.json",
               {"frame_gas_limit": int(BUDGET), "specimens": specimens, "controls": controls})
    expected = {f"{profile}_{label}": 5 if (profile, label) == ("D", "runtime") else 4
                for profile in PROFILES for label in ("creation", "runtime")}
    specimens_match = specimens.keys() == expected.keys() and all(
        result["exit_code"] == 1
        and result["stderr"] == f"bytecode decoding failed: unsupported opcode 0x52 "
                                f"at byte offset {expected[key]}\n"
        for key, result in specimens.items()
    )
    return int(not specimens_match or any(not r["matches_source_classification"]
                                          for r in controls.values()))


if __name__ == "__main__":
    raise SystemExit(main())
