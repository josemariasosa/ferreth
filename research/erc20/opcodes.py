"""Cancun byte framing and comparison with solc's text disassembly."""

from dataclasses import dataclass

# EELS Cancun Ops (d15ecf40062fcfe20d23b7b5ff1c078bcbe251c3).
# EELS calls 0x20 KECCAK. Use the KECCAK256 spelling and add EIP-141 INVALID.
GROUPS = {
    0x00: "STOP ADD MUL SUB DIV SDIV MOD SMOD ADDMOD MULMOD EXP SIGNEXTEND",
    0x10: "LT GT SLT SGT EQ ISZERO AND OR XOR NOT BYTE SHL SHR SAR",
    0x20: "KECCAK256",
    0x30: "ADDRESS BALANCE ORIGIN CALLER CALLVALUE CALLDATALOAD CALLDATASIZE "
          "CALLDATACOPY CODESIZE CODECOPY GASPRICE EXTCODESIZE EXTCODECOPY "
          "RETURNDATASIZE RETURNDATACOPY EXTCODEHASH",
    0x40: "BLOCKHASH COINBASE TIMESTAMP NUMBER PREVRANDAO GASLIMIT CHAINID "
          "SELFBALANCE BASEFEE BLOBHASH BLOBBASEFEE",
    0x50: "POP MLOAD MSTORE MSTORE8 SLOAD SSTORE JUMP JUMPI PC MSIZE GAS "
          "JUMPDEST TLOAD TSTORE MCOPY",
    0xF0: "CREATE CALL CALLCODE RETURN DELEGATECALL CREATE2",
    0xFA: "STATICCALL",
    0xFD: "REVERT INVALID SELFDESTRUCT",
}
OPCODES = {base + offset: name for base, names in GROUPS.items()
           for offset, name in enumerate(names.split())}
for base, family, count, start in (
    (0x5F, "PUSH", 33, 0), (0x80, "DUP", 16, 1),
    (0x90, "SWAP", 16, 1), (0xA0, "LOG", 5, 0),
):
    OPCODES.update({base + offset: f"{family}{start + offset}" for offset in range(count)})


def push_width(opcode):
    return opcode - 0x5F if 0x60 <= opcode <= 0x7F else 0


@dataclass(frozen=True)
class Instruction:
    offset: int
    opcode: int
    mnemonic: str
    immediate: bytes

    @property
    def length(self):
        """Instruction length encoded by the opcode, even at a truncated EOF."""
        return 1 + push_width(self.opcode)

    @property
    def available_length(self):
        return 1 + len(self.immediate)

    @property
    def immediate_value(self):
        return int.from_bytes(self.immediate.ljust(self.length - 1, b"\0"), "big")

    @property
    def compiler_form(self):
        name = self.mnemonic if self.opcode in OPCODES else f"0x{self.opcode:x}"
        value = self.immediate_value if self.length > 1 else None
        return name, value


def decode(code):
    offset = 0
    while offset < len(code):
        opcode = code[offset]
        end = offset + 1 + push_width(opcode)
        yield Instruction(offset, opcode, OPCODES.get(opcode, "UNDEFINED"),
                          code[offset + 1:end])
        offset = end


def compiler_listing(listing):
    tokens = iter(listing.split())
    for token in tokens:
        if token in ("KECCAK", "SHA3"):
            token = "KECCAK256"
        if token.startswith("0x"):
            token = hex(int(token, 16))
        has_operand = token.startswith("PUSH") and token != "PUSH0"
        yield token, int(next(tokens), 16) if has_operand else None
