"""Sweep the specimen, check compiler evidence, and write per-byte inventories."""

import argparse
import csv
import json
from collections import Counter
from itertools import zip_longest
from pathlib import Path

from compile import PROFILES, SOURCE, digest, write_json
from opcodes import OPCODES, compiler_listing, decode
from support import write_comparison


def check_listing(instructions, listing):
    actual = (i.compiler_form for i in instructions)
    return [
        {"index": n, "offset": instructions[n].offset if n < len(instructions) else None,
         "decoded": decoded, "solc": compiler}
        for n, (decoded, compiler) in enumerate(zip_longest(actual, compiler_listing(listing)))
        if decoded != compiler
    ]


def assembly_matches(instructions, assembly, source_map):
    emitted = [entry for entry in assembly[".code"] if entry["name"] != "tag"]
    if len(instructions) != len(emitted) or len(emitted) != len(source_map.split(";")):
        return False
    for instruction, entry in zip(instructions, emitted):
        name = entry["name"]
        if name.startswith("PUSH"):
            if not instruction.mnemonic.startswith("PUSH"):
                return False
            if name == "PUSH" and instruction.immediate_value != int(entry["value"], 16):
                return False
        elif name != instruction.mnemonic:
            return False
    return True


def verify_regions(creation, runtime, creation_code, runtime_code, assembly, artifact):
    start = len(creation) - len(runtime)
    split = sum(i.offset < start for i in creation_code)
    if (start < 1 or creation[start:] != runtime or creation[start - 1] != 0xFE
            or [i.offset for i in creation_code[split - 1:split + 1]] != [start - 1, start]
            or creation.find(runtime) != start):
        raise ValueError("Expected a single runtime suffix preceded by an INVALID separator")
    if (set(assembly[".data"]) != {"0"} or assembly.get(".auxdata")
            or set(assembly[".data"]["0"]) != {".code"}):
        raise ValueError("Unexpected compiler data or auxiliary sections")
    body = creation_code[:split - 1]
    if not assembly_matches(body, assembly, artifact["creation"]["source_map"]):
        raise ValueError("Constructor structure disagrees with compiler assembly/source map")
    if not assembly_matches(runtime_code, assembly[".data"]["0"], artifact["runtime"]["source_map"]):
        raise ValueError("Runtime structure disagrees with compiler assembly/source map")
    copy_index, = [n for n, i in enumerate(body) if i.mnemonic == "CODECOPY"]
    window = body[copy_index - 4:copy_index + 3]
    # Check resolved size and source in the local load/copy/return sequence.
    names = [i.mnemonic for i in window]
    values = [i.immediate_value for i in window]
    if names == ["PUSH2", "DUP1", "PUSH2", "PUSH0", "CODECOPY", "PUSH0", "RETURN"]:
        size, offset = values[0], values[2]
    elif names[1:] == ["PUSH2", "PUSH2", "DUP3", "CODECOPY", "PUSH2", "SWAP1"]:
        size, offset = values[1], values[2]
        if values[5] != size or body[copy_index + 3].mnemonic != "RETURN":
            raise ValueError("Unexpected via-IR copy/return structure")
    elif [i.mnemonic for i in body[copy_index - 5:copy_index + 2]] == [
        "PUSH2", "SWAP1", "DUP2", "PUSH2", "DUP3", "CODECOPY", "RETURN"
    ]:
        size, offset = body[copy_index - 5].immediate_value, values[2]
    else:
        raise ValueError("Unexpected copy/return structure")
    if (size, offset) != (len(runtime), start):
        raise ValueError("CODECOPY operands do not describe the embedded runtime")
    return start, body[copy_index].offset


def entry_span(instructions):
    branch = next(i for i in instructions if i.mnemonic in ("JUMP", "JUMPI"))
    return [0, branch.offset + branch.length]


def describe(instructions, byte_count):
    counts = Counter(i.opcode for i in instructions)
    return {
        "bytes": byte_count,
        "instructions": len(instructions),
        "unique_opcode_bytes": len(counts),
        "undefined_bytes": {hex(byte): count for byte, count in counts.items() if byte not in OPCODES},
        "truncated_push_offsets": [i.offset for i in instructions if i.available_length != i.length],
        "opcode_counts": {f"0x{byte:02x} {OPCODES.get(byte, 'UNDEFINED')}": count
                          for byte, count in sorted(counts.items())},
    }


def write_rows(path, instructions, runtime_start=None):
    with path.open("w", newline="") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(("offset", "byte", "mnemonic", "immediate_hex", "length",
                         "available_length", "region"))
        for i in instructions:
            if runtime_start is None:
                region = "runtime_code"
            elif i.offset >= runtime_start:
                region = "embedded_runtime"
            elif i.offset == runtime_start - 1:
                region = "separator"
            else:
                region = "constructor_code"
            writer.writerow((i.offset, f"0x{i.opcode:02x}", i.mnemonic, i.immediate.hex(),
                             i.length, i.available_length, region))


def analyze(profile_dir):
    artifact = json.loads((profile_dir / "ferrum-token.json").read_bytes())
    if "creation" not in artifact:
        return {"status": "compilation failed"}, {}
    assembly = json.loads((profile_dir / "output.json").read_bytes())[
        "contracts"][SOURCE]["FerrumToken"]["evm"]["legacyAssembly"]
    creation, runtime = (bytes.fromhex(artifact[label]["bytecode"])
                         for label in ("creation", "runtime"))
    full, deployed = list(decode(creation)), list(decode(runtime))
    for label, bytecode in (("creation", creation), ("runtime", runtime)):
        if (len(bytecode) != artifact[label]["size_bytes"]
                or digest(bytecode) != artifact[label]["sha256"]):
            raise ValueError(f"{profile_dir.name} {label} disagrees with its extracted digest")
    start, copy = verify_regions(creation, runtime, full, deployed, assembly, artifact)
    init = [i for i in full if i.offset < start - 1]
    summary = {
        "creation": describe(full, len(creation)), "runtime": describe(deployed, len(runtime)),
        "constructor": describe(init, start - 1),
        "layout": {"constructor_range": [0, start - 1], "separator_offset": start - 1,
                   "embedded_runtime_range": [start, len(creation)], "codecopy_offset": copy,
                   "constructor_entry_through_first_branch": entry_span(init),
                   "runtime_entry_through_first_branch": entry_span(deployed)},
        "solc_listing_mismatches": {
            label: check_listing(instructions, artifact[label]["compiler_opcodes"])
            for label, instructions in (("creation", full), ("runtime", deployed))
        },
    }
    write_rows(profile_dir / "creation.tsv", full, start)
    write_rows(profile_dir / "runtime.tsv", deployed)
    return summary, {label: Counter(i.opcode for i in instructions)
                     for label, instructions in (("creation", full), ("runtime", deployed),
                                                 ("constructor", init))}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("captures", type=Path)
    args = parser.parse_args()
    results, counts = {}, {}
    for profile in PROFILES:
        results[profile], counts[profile] = analyze(args.captures / profile)
    write_json(args.captures / "inventory.json", results)
    write_comparison(args.captures / "ferreth-opcodes.tsv", counts)
    return int(any("status" in result or any(result["solc_listing_mismatches"].values())
                   for result in results.values()))


if __name__ == "__main__":
    raise SystemExit(main())
