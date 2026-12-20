#!/usr/bin/env python3
"""Reproducible Cancun REVM vs. EELS cross-check for Frame Input opcodes.

Runs the pinned direct REVM frame binary (`revm-frame`) and the pinned EELS
Cancun runner (`run_frame.py`) across 51 Frame Input vectors covering CALLER,
CALLVALUE, CALLDATASIZE, CALLDATALOAD, and straight-line memory composition.
"""

from __future__ import annotations

import ast
import subprocess
import sys
from pathlib import Path

EELS_DIR = Path(__file__).resolve().parent
REPO_ROOT = EELS_DIR.parent.parent
EELS_SCRIPT = EELS_DIR / "run_frame.py"

CALLER_ZERO = "0x" + "00" * 20
CALLER_LEAD = "0x00000102030405060708090a0b0c0d0e0f101112"
CALLER_FULL = "0x101112131415161718191a1b1c1d1e1f20212223"
ORIGIN_DIFF = "0x" + "aa" * 20
ASCENDING = "0x0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20"
U256_MAX = "0x" + "ff" * 32
U64_MAX = (1 << 64) - 1


def patterned_hex(length: int) -> str:
    data = bytes(
        (v if (v := (i * 37 + 1) % 251) != 0 else 0xFF) for i in range(length)
    )
    return "0x" + data.hex()


def push32(hex_u256: str) -> str:
    return "7f" + hex_u256.removeprefix("0x").rjust(64, "0")


COMPOSE_CALLDATA = "0x70a08231" + "00" * 12 + CALLER_FULL.removeprefix("0x")
COMPOSE_CODE = "5f3560e01c6004353314340136015f525f51015f525a60205ff3"

VECTORS = [
    # CALLER (0x33)
    ("caller-zero-diff-origin", "3300", 2, CALLER_ZERO, ORIGIN_DIFF, "0", "0x"),
    ("caller-lead-zero", "3300", 2, CALLER_LEAD, ORIGIN_DIFF, "0", "0x"),
    ("caller-full-gas-succ", "335a00", 10, CALLER_FULL, ORIGIN_DIFF, "0", "0x"),
    ("origin-and-caller", "323300", 10, CALLER_FULL, ORIGIN_DIFF, "0", "0x"),
    ("caller-oog-1", "3300", 1, CALLER_FULL, ORIGIN_DIFF, "0", "0x"),
    ("caller-u64max", "3300", U64_MAX, CALLER_FULL, ORIGIN_DIFF, "0", "0x"),
    ("caller-full-stack-oog", "5f" * 1024 + "3300", 2049, CALLER_FULL, ORIGIN_DIFF, "0", "0x"),
    ("caller-full-stack-ovf-exact", "5f" * 1024 + "3300", 2050, CALLER_FULL, ORIGIN_DIFF, "0", "0x"),
    ("caller-full-stack-ovf-extra", "5f" * 1024 + "3300", 2058, CALLER_FULL, ORIGIN_DIFF, "0", "0x"),
    # CALLVALUE (0x34)
    ("callvalue-zero", "3400", 2, CALLER_ZERO, ORIGIN_DIFF, "0", "0x"),
    ("callvalue-one", "3400", 2, CALLER_ZERO, ORIGIN_DIFF, "1", "0x"),
    ("callvalue-ascending", "345a00", 10, CALLER_ZERO, ORIGIN_DIFF, ASCENDING, "0x"),
    ("callvalue-u256max", "3400", 2, CALLER_ZERO, ORIGIN_DIFF, U256_MAX, "0x"),
    ("callvalue-oog-1", "3400", 1, CALLER_ZERO, ORIGIN_DIFF, ASCENDING, "0x"),
    ("callvalue-u64max", "3400", U64_MAX, CALLER_ZERO, ORIGIN_DIFF, ASCENDING, "0x"),
    ("callvalue-full-stack-ovf", "5f" * 1024 + "3400", 2050, CALLER_ZERO, ORIGIN_DIFF, ASCENDING, "0x"),
    # CALLDATASIZE (0x36)
    ("calldatasize-0", "3600", 2, CALLER_ZERO, ORIGIN_DIFF, "0", "0x"),
    ("calldatasize-1", "3600", 2, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(1)),
    ("calldatasize-31", "3600", 2, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(31)),
    ("calldatasize-32", "3600", 2, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(32)),
    ("calldatasize-33", "365a00", 10, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(33)),
    ("calldatasize-100", "3600", 2, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(100)),
    ("calldatasize-oog-1", "3600", 1, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(33)),
    ("calldatasize-u64max", "3600", U64_MAX, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(33)),
    ("calldatasize-full-stack-ovf", "5f" * 1024 + "3600", 2050, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(33)),
    # CALLDATALOAD (0x35)
    ("cdl-empty-off0", "5f3500", 5, CALLER_ZERO, ORIGIN_DIFF, "0", "0x"),
    ("cdl-empty-u256max", push32(U256_MAX) + "3500", 6, CALLER_ZERO, ORIGIN_DIFF, "0", "0x"),
    ("cdl-len1-off0", "5f3500", 5, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(1)),
    ("cdl-len1-off1", "60013500", 6, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(1)),
    ("cdl-len31-off0", "5f3500", 5, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(31)),
    ("cdl-len32-off0", "5f3500", 5, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(32)),
    ("cdl-len32-off1", "60013500", 6, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(32)),
    ("cdl-len32-off31", "601f3500", 6, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(32)),
    ("cdl-len32-off32", "60203500", 6, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(32)),
    ("cdl-len33-off1", "60013500", 6, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(33)),
    ("cdl-len33-off32", "60203500", 6, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(33)),
    ("cdl-len33-off33", "60213500", 6, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(33)),
    ("cdl-len33-u64max", push32(hex(U64_MAX)) + "3500", 6, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(33)),
    ("cdl-len33-2p64", push32(hex(1 << 64)) + "3500", 6, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(33)),
    ("cdl-len33-u256max", push32(U256_MAX) + "3500", 6, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(33)),
    ("cdl-gas-succ", "5f355a00", 10, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(32)),
    ("cdl-u64max-gas", "5f3500", U64_MAX, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(32)),
    ("cdl-empty-stack-gas0", "3500", 0, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(32)),
    ("cdl-empty-stack-gas2", "3500", 2, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(32)),
    ("cdl-empty-stack-gas3", "3500", 3, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(32)),
    ("cdl-empty-stack-gas10", "3500", 10, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(32)),
    ("cdl-depth1-oog-gas4", "5f3500", 4, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(32)),
    ("cdl-full-stack-1024-ok", "5f" * 1024 + "3500", 2051, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(32)),
    ("cdl-full-stack-1024-oog", "5f" * 1024 + "3500", 2050, CALLER_ZERO, ORIGIN_DIFF, "0", patterned_hex(32)),
    # Straight-line composition
    ("compose-exact", COMPOSE_CODE, 60, CALLER_FULL, ORIGIN_DIFF, "7", COMPOSE_CALLDATA),
    ("compose-short", COMPOSE_CODE, 59, CALLER_FULL, ORIGIN_DIFF, "7", COMPOSE_CALLDATA),
]


def parse_kv(stdout: str) -> dict[str, str]:
    out: dict[str, str] = {}
    for line in stdout.splitlines():
        if ": " in line:
            key, val = line.split(": ", 1)
            out[key.strip()] = val.strip()
    return out


def ensure_revm_binary() -> Path:
    subprocess.run(
        ["cargo", "build", "--frozen", "-p", "revm-frame"],
        cwd=REPO_ROOT,
        check=True,
        capture_output=True,
        text=True,
    )
    return REPO_ROOT / "target/debug/revm-frame"


def run_tool(cmd: list[str]) -> dict[str, str]:
    res = subprocess.run(cmd, cwd=REPO_ROOT, check=True, capture_output=True, text=True)
    return parse_kv(res.stdout)


def main() -> int:
    revm_bin = ensure_revm_binary()
    semantic_mismatches = 0
    diagnostic_diffs: list[tuple[str, str, str, str]] = []
    ok_count = 0
    halt_count = 0

    for vid, code, gas, caller, origin, val, data in VECTORS:
        args = [
            "--code", code,
            "--gas", str(gas),
            "--caller", caller,
            "--origin", origin,
            "--callvalue", val,
            "--calldata", data,
        ]
        revm = run_tool([str(revm_bin), *args])
        eels = run_tool([sys.executable, "-B", str(EELS_SCRIPT), *args])

        r_ok = revm["Success"] == "true"
        e_ok = eels["Success"] == "True"
        r_stack = ast.literal_eval(revm["Stack"])
        e_stack = ast.literal_eval(eels["Stack"])
        r_raw_rem = int(revm["Raw remaining gas"])
        e_rem = int(eels["Remaining gas"])
        r_settled = r_raw_rem if r_ok else 0
        r_out = revm["Output"]
        e_out = eels["Output"]
        r_mem = int(revm["Active memory bytes"])
        e_mem = int(eels["Active memory bytes"])

        if r_ok:
            ok_count += 1
        else:
            halt_count += 1

        sem_ok = (r_ok == e_ok) and (r_settled == e_rem)
        if r_ok:
            sem_ok = sem_ok and (r_stack == e_stack) and (r_out == e_out) and (r_mem == e_mem)
        if not sem_ok:
            semantic_mismatches += 1
            print(f"SEMANTIC MISMATCH {vid}: REVM={revm} EELS={eels}", file=sys.stderr)

        diffs = []
        if r_raw_rem != e_rem:
            diffs.append(f"raw_rem(revm={r_raw_rem}, eels={e_rem})")
        if r_stack != e_stack:
            diffs.append(f"stack_len(revm={len(r_stack)}, eels={len(e_stack)})")
        if revm["PC"] != eels["PC"]:
            diffs.append(f"pc(revm={revm['PC']}, eels={eels['PC']})")
        if not r_ok:
            r_err = revm["Result"]
            e_err = eels["Error type"]
            if (
                (r_err == "OutOfGas" and e_err != "OutOfGasError")
                or (r_err == "StackUnderflow" and e_err != "StackUnderflowError")
                or (r_err == "StackOverflow" and e_err != "StackOverflowError")
            ):
                diffs.append(f"err(revm={r_err}, eels={e_err})")
        if diffs:
            diagnostic_diffs.append((vid, revm["Result"], eels["Error type"], ", ".join(diffs)))

    print(f"Total vectors: {len(VECTORS)} (success={ok_count}, halt={halt_count})")
    print(f"Portable semantic mismatches: {semantic_mismatches}")
    print(f"Diagnostic-only differences ({len(diagnostic_diffs)}):")
    for vid, r_res, e_err, desc in diagnostic_diffs:
        print(f"  {vid:30s} REVM={r_res:15s} EELS={e_err:20s} | {desc}")
    return 1 if semantic_mismatches else 0


if __name__ == "__main__":
    raise SystemExit(main())
