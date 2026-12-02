"""Source-derived Ferreth support at 0210bcc3b70d1d31829c9fa90053736523e91930."""

import csv

from compile import PROFILES
from opcodes import OPCODES

IMPLEMENTED = set("STOP ADD SUB POP GAS DUP1 PUSH1 PUSH32".split())
CAPABILITIES = [
    ("Frame termination", "Normal publisher and EOF completion", "STOP"),
    ("U256 arithmetic", "Metered shared arithmetic leaf", "ADD SUB"),
    ("U256 arithmetic", "Top-first operands, full-width result and stack/gas checks", "MUL DIV"),
    ("U256 arithmetic and dynamic gas", "Exponent byte length affects Cancun cost", "EXP"),
    ("U256 comparisons", "Signed semantics for SLT, unsigned for LT and GT", "LT GT SLT EQ ISZERO"),
    ("U256 bitwise logic and shifts", "Full-width bit operations and shifts at or above 256", "AND OR XOR NOT SHL SHR"),
    ("EVM byte memory and Keccak", "Hash a memory slice with expansion and per-word cost", "KECCAK256"),
    ("Frame context", "Expose caller address or supplied value", "CALLER CALLVALUE"),
    ("Frame calldata", "Expose input length or load a zero-padded big-endian word", "CALLDATALOAD CALLDATASIZE"),
    ("EVM byte memory and code image", "Copy code bytes with zero padding and dynamic gas", "CODECOPY"),
    ("EVM byte memory", "Word access, zero initialization and memory-expansion gas", "MLOAD MSTORE"),
    ("EVM byte memory", "Overlap-safe copying with expansion and per-word gas", "MCOPY"),
    ("Persistent storage and Cancun gas", "Track access warmth and read the addressed slot", "SLOAD"),
    ("Journaled persistent storage and Cancun gas",
     "Track original/current/new values, warmth, refund, write restrictions and rollback", "SSTORE"),
    ("EVM control flow and execution bound", "Resolve and validate EVM jump targets, including across PUSH data", "JUMP JUMPI"),
    ("EVM control flow and execution bound", "Recognize valid destination boundaries", "JUMPDEST"),
    ("Guest stack", "Metered stack pop, duplication or immediate push", "POP DUP1 PUSH1 PUSH32"),
    ("Guest stack", "Zero push, cost 2, no immediate", "PUSH0"),
    ("Guest stack", "Depth and capacity checks for indexed stack operations", "indexed"),
    ("Guest stack", "Width-specific decoding exists, lowering rejects the instruction", "wide_push"),
    ("Frame gas", "Push the remaining budget after the GAS charge", "GAS"),
    ("Logs and journal", "Capture topics/data, charge dynamic gas and roll back on failure", "LOG3"),
    ("Frame exit and output", "Publish returned bytes and preserve unused gas", "RETURN"),
    ("Frame exit and rollback", "Publish revert data, preserve unused gas and discard effects", "REVERT"),
    ("Code/data boundary and exceptional halt", "Only the init/runtime separator in these captures", "INVALID"),
]


def support(opcode):
    name = OPCODES.get(opcode, "UNDEFINED")
    if name == "UNDEFINED":
        return "Uncertain", "Code/data boundary", "Undefined Cancun byte in raw sweep"
    if name in IMPLEMENTED:
        status = "Implemented"
        admission = "Production decode, verified lower and guest path"
    elif 0x61 <= opcode <= 0x7E:
        status = "Partially supported"
        admission = "Decode only"
        name = "wide_push"
    else:
        status = "Not implemented"
        admission = "Production decoder rejects"
        if 0x81 <= opcode <= 0x9F:
            name = "indexed"
    for capability, observation, members in CAPABILITIES:
        if name in members.split():
            return status, capability, f"{admission}. {observation}."
    raise ValueError(f"Missing reviewed capability for {name} ({opcode:#x})")


def write_comparison(path, counts):
    labels = ("creation", "constructor", "runtime")
    opcodes = sorted({byte for profile in counts.values() for label in labels
                      for byte in profile.get(label, {})})
    with path.open("w", newline="") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(["opcode", "mnemonic", "presence",
                         *(f"{profile}_{label}" for profile in PROFILES for label in labels),
                         "ferreth_support", "architectural_capability", "observations"])
        for byte in opcodes:
            presence = ", ".join(label for label in labels
                                 if any(p.get(label, {}).get(byte, 0) for p in counts.values()))
            writer.writerow([f"0x{byte:02x}", OPCODES.get(byte, "UNDEFINED"), presence,
                             *(counts[p][label][byte] if label in counts[p] else ""
                               for p in PROFILES for label in labels),
                             *support(byte)])
