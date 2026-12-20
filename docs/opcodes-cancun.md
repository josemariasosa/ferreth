# Ferreth opcode coverage under Cancun

This matrix tracks the named Cancun opcode encodings and their support in
Ferreth’s canonical RV64 execution path. The `decode` CLI statically
disassembles every mnemonic listed here. [Disassembly runbook](runbooks/decode.md)

- **Implemented** means the execution decoder admits the instruction and the
  canonical compiler lowers it into a verified RV64 image that the frame
  runner can execute under Cancun semantics within the supported scope.
- **Decode-only** means the execution decoder admits the instruction and
  canonical compilation does not provide executable lowering. There are
  currently no entries with this status.
- **Unimplemented** means the execution decoder rejects the instruction when
  it encounters it at an opcode boundary.

The accepted Indexed Stack closure covers 72 encodings. The accepted December 18
comparison and bitwise candidate adds eight. The accepted repaired
Checkpoint 3 adds SHL and SHR, and the MLOAD increment adds one more,
bringing coverage to 83 implemented Cancun opcodes (66 unimplemented) in
bounded, straight-line frames with a
1,024-word stack. Guest-authoritative frame gas
metering includes memory expansion for `MLOAD`, `MSTORE` and `RETURN`. Normal
completion occurs at `STOP`, EOF or `RETURN`, with owned output bytes for
`RETURN`. RV64 image, assembler, execution and guest memory limits apply.
Dynamic control flow, storage, calls, and transaction accounting are outside
this scope.
[Comparison and bitwise qualification](bitacora/2026-12-18.md#comparison-and-bitwise-qualification) ·
[Shift acceptance](bitacora/2026-12-18.md#checkpoint-3-acceptance-and-combined-authorization) ·
[Combined qualification review gate](bitacora/2026-12-18.md#the-word-combined-qualification) ·
[Indexed Stack acceptance](bitacora/2026-12-17.md#indexed-stack-final-acceptance) ·
[Native Darwin and Linux qualification](bitacora/2026-12-18.md#native-linux-qualification) ·
[Compiler limits](../README.md#current-status) ·
[Guest ABI](adr/001-evm-guest-state-abi.md) ·
[Cancun frame metering](adr/002-cancun-evm-gas-metering.md)

Check mnemonics and encodings against the static disassembler. Check support
status against the execution decoder, compiler, and frame execution evidence
when changing opcode coverage.
[Disassembler](../crates/ferreth-compiler/src/evm/disassembler.rs) ·
[Execution decoder](../crates/ferreth-compiler/src/lib.rs) ·
[Canonical lowering](../crates/ferreth-compiler/src/compiler/symbolic/lowering.rs) ·
[Frame runner](../crates/ferreth-compiler/src/orchestrator.rs)

## Arithmetic

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `ADD` | `0x01` | Implemented |
| `MUL` | `0x02` | Unimplemented |
| `SUB` | `0x03` | Implemented |
| `DIV` | `0x04` | Unimplemented |
| `SDIV` | `0x05` | Unimplemented |
| `MOD` | `0x06` | Unimplemented |
| `SMOD` | `0x07` | Unimplemented |
| `ADDMOD` | `0x08` | Unimplemented |
| `MULMOD` | `0x09` | Unimplemented |
| `EXP` | `0x0a` | Unimplemented |
| `SIGNEXTEND` | `0x0b` | Unimplemented |

## Comparisons, bitwise operations, and shifts

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `LT` | `0x10` | Implemented |
| `GT` | `0x11` | Implemented |
| `SLT` | `0x12` | Implemented |
| `SGT` | `0x13` | Unimplemented |
| `EQ` | `0x14` | Implemented |
| `ISZERO` | `0x15` | Implemented |
| `AND` | `0x16` | Implemented |
| `OR` | `0x17` | Implemented |
| `XOR` | `0x18` | Unimplemented |
| `NOT` | `0x19` | Implemented |
| `BYTE` | `0x1a` | Unimplemented |
| `SHL` | `0x1b` | Implemented |
| `SHR` | `0x1c` | Implemented |
| `SAR` | `0x1d` | Unimplemented |

## Hashing

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `KECCAK256` | `0x20` | Unimplemented |

## Stack

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `POP` | `0x50` | Implemented |
| `PUSH0` | `0x5f` | Implemented |
| `PUSH1` | `0x60` | Implemented |
| `PUSH2` | `0x61` | Implemented |
| `PUSH3` | `0x62` | Implemented |
| `PUSH4` | `0x63` | Implemented |
| `PUSH5` | `0x64` | Implemented |
| `PUSH6` | `0x65` | Implemented |
| `PUSH7` | `0x66` | Implemented |
| `PUSH8` | `0x67` | Implemented |
| `PUSH9` | `0x68` | Implemented |
| `PUSH10` | `0x69` | Implemented |
| `PUSH11` | `0x6a` | Implemented |
| `PUSH12` | `0x6b` | Implemented |
| `PUSH13` | `0x6c` | Implemented |
| `PUSH14` | `0x6d` | Implemented |
| `PUSH15` | `0x6e` | Implemented |
| `PUSH16` | `0x6f` | Implemented |
| `PUSH17` | `0x70` | Implemented |
| `PUSH18` | `0x71` | Implemented |
| `PUSH19` | `0x72` | Implemented |
| `PUSH20` | `0x73` | Implemented |
| `PUSH21` | `0x74` | Implemented |
| `PUSH22` | `0x75` | Implemented |
| `PUSH23` | `0x76` | Implemented |
| `PUSH24` | `0x77` | Implemented |
| `PUSH25` | `0x78` | Implemented |
| `PUSH26` | `0x79` | Implemented |
| `PUSH27` | `0x7a` | Implemented |
| `PUSH28` | `0x7b` | Implemented |
| `PUSH29` | `0x7c` | Implemented |
| `PUSH30` | `0x7d` | Implemented |
| `PUSH31` | `0x7e` | Implemented |
| `PUSH32` | `0x7f` | Implemented |
| `DUP1` | `0x80` | Implemented |
| `DUP2` | `0x81` | Implemented |
| `DUP3` | `0x82` | Implemented |
| `DUP4` | `0x83` | Implemented |
| `DUP5` | `0x84` | Implemented |
| `DUP6` | `0x85` | Implemented |
| `DUP7` | `0x86` | Implemented |
| `DUP8` | `0x87` | Implemented |
| `DUP9` | `0x88` | Implemented |
| `DUP10` | `0x89` | Implemented |
| `DUP11` | `0x8a` | Implemented |
| `DUP12` | `0x8b` | Implemented |
| `DUP13` | `0x8c` | Implemented |
| `DUP14` | `0x8d` | Implemented |
| `DUP15` | `0x8e` | Implemented |
| `DUP16` | `0x8f` | Implemented |
| `SWAP1` | `0x90` | Implemented |
| `SWAP2` | `0x91` | Implemented |
| `SWAP3` | `0x92` | Implemented |
| `SWAP4` | `0x93` | Implemented |
| `SWAP5` | `0x94` | Implemented |
| `SWAP6` | `0x95` | Implemented |
| `SWAP7` | `0x96` | Implemented |
| `SWAP8` | `0x97` | Implemented |
| `SWAP9` | `0x98` | Implemented |
| `SWAP10` | `0x99` | Implemented |
| `SWAP11` | `0x9a` | Implemented |
| `SWAP12` | `0x9b` | Implemented |
| `SWAP13` | `0x9c` | Implemented |
| `SWAP14` | `0x9d` | Implemented |
| `SWAP15` | `0x9e` | Implemented |
| `SWAP16` | `0x9f` | Implemented |

## Memory

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `MLOAD` | `0x51` | Implemented |
| `MSTORE` | `0x52` | Implemented |
| `MSTORE8` | `0x53` | Unimplemented |
| `MSIZE` | `0x59` | Unimplemented |
| `MCOPY` | `0x5e` | Unimplemented |

## Storage

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `SLOAD` | `0x54` | Unimplemented |
| `SSTORE` | `0x55` | Unimplemented |
| `TLOAD` | `0x5c` | Unimplemented |
| `TSTORE` | `0x5d` | Unimplemented |

## Control flow and termination

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `STOP` | `0x00` | Implemented |
| `JUMP` | `0x56` | Unimplemented |
| `JUMPI` | `0x57` | Unimplemented |
| `PC` | `0x58` | Unimplemented |
| `JUMPDEST` | `0x5b` | Unimplemented |
| `RETURN` | `0xf3` | Implemented |
| `REVERT` | `0xfd` | Unimplemented |
| `INVALID` | `0xfe` | Unimplemented |
| `SELFDESTRUCT` | `0xff` | Unimplemented |

## Execution environment

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `ADDRESS` | `0x30` | Unimplemented |
| `BALANCE` | `0x31` | Unimplemented |
| `ORIGIN` | `0x32` | Unimplemented |
| `CALLER` | `0x33` | Unimplemented |
| `CALLVALUE` | `0x34` | Unimplemented |
| `CALLDATALOAD` | `0x35` | Unimplemented |
| `CALLDATASIZE` | `0x36` | Unimplemented |
| `CALLDATACOPY` | `0x37` | Unimplemented |
| `CODESIZE` | `0x38` | Unimplemented |
| `CODECOPY` | `0x39` | Unimplemented |
| `GASPRICE` | `0x3a` | Unimplemented |
| `EXTCODESIZE` | `0x3b` | Unimplemented |
| `EXTCODECOPY` | `0x3c` | Unimplemented |
| `RETURNDATASIZE` | `0x3d` | Unimplemented |
| `RETURNDATACOPY` | `0x3e` | Unimplemented |
| `EXTCODEHASH` | `0x3f` | Unimplemented |
| `GAS` | `0x5a` | Implemented |

## Block and blob context

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `BLOCKHASH` | `0x40` | Unimplemented |
| `COINBASE` | `0x41` | Unimplemented |
| `TIMESTAMP` | `0x42` | Unimplemented |
| `NUMBER` | `0x43` | Unimplemented |
| `PREVRANDAO` | `0x44` | Unimplemented |
| `GASLIMIT` | `0x45` | Unimplemented |
| `CHAINID` | `0x46` | Unimplemented |
| `SELFBALANCE` | `0x47` | Unimplemented |
| `BASEFEE` | `0x48` | Unimplemented |
| `BLOBHASH` | `0x49` | Unimplemented |
| `BLOBBASEFEE` | `0x4a` | Unimplemented |

## Logs

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `LOG0` | `0xa0` | Unimplemented |
| `LOG1` | `0xa1` | Unimplemented |
| `LOG2` | `0xa2` | Unimplemented |
| `LOG3` | `0xa3` | Unimplemented |
| `LOG4` | `0xa4` | Unimplemented |

## Calls and contract creation

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `CREATE` | `0xf0` | Unimplemented |
| `CALL` | `0xf1` | Unimplemented |
| `CALLCODE` | `0xf2` | Unimplemented |
| `DELEGATECALL` | `0xf4` | Unimplemented |
| `CREATE2` | `0xf5` | Unimplemented |
| `STATICCALL` | `0xfa` | Unimplemented |
