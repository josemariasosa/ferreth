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
Checkpoint 3 adds SHL and SHR, the MLOAD increment adds one more, and
Frame Inputs Increments 1–3 add `CALLER`, `CALLVALUE`, `CALLDATALOAD`, and
`CALLDATASIZE`, bringing coverage to 87 implemented Cancun opcodes (62
unimplemented) in bounded, straight-line frames with a 1,024-word stack.
Guest-authoritative frame gas metering includes memory expansion for `MLOAD`,
`MSTORE` and `RETURN` against host-initialized runtime capacity
(`available_memory_words`). Immutable frame context (`CALLER`, `CALLVALUE`,
`CALLDATASIZE`, `CALLDATALOAD`) is host-initialized in the 176-byte metadata
record and the 32-byte-aligned high-end calldata partition of the unassigned
aperture. Normal completion occurs at `STOP`, EOF or `RETURN`, with owned
output bytes for `RETURN`. RV64 image, assembler, execution and guest memory
limits apply. Dynamic control flow, storage, calls, and transaction accounting
are outside this scope.
[Comparison and bitwise qualification](bitacora/2026/12-18.md#comparison-and-bitwise-qualification) ·
[Shift acceptance](bitacora/2026/12-18.md#checkpoint-3-acceptance-and-combined-authorization) ·
[Combined qualification review gate](bitacora/2026/12-18.md#the-word-combined-qualification) ·
[Indexed Stack acceptance](bitacora/2026/12-17.md#indexed-stack-final-acceptance) ·
[Native Darwin and Linux qualification](bitacora/2026/12-18.md#native-linux-qualification) ·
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

## Progress

| Category | ✅ | ❌ | Total | Coverage |
| --- | ---: | ---: | ---: | ---: |
| Arithmetic | 2 | 9 | 11 | 18.2% |
| Comparisons, bitwise operations, and shifts | 10 | 4 | 14 | 71.4% |
| Hashing | 0 | 1 | 1 | 0% |
| Stack | 66 | 0 | 66 | 100% |
| Memory | 2 | 3 | 5 | 40% |
| Storage | 0 | 4 | 4 | 0% |
| Control flow and termination | 2 | 7 | 9 | 22.2% |
| Execution environment | 5 | 12 | 17 | 29.4% |
| Block and blob context | 0 | 11 | 11 | 0% |
| Logs | 0 | 5 | 5 | 0% |
| Calls and contract creation | 0 | 6 | 6 | 0% |
| **Total** | **87** | **62** | **149** | **58.4%** |

✅ means implemented; ❌ means unimplemented.

## Arithmetic

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `ADD` | `0x01` | ✅ |
| `MUL` | `0x02` | ❌ |
| `SUB` | `0x03` | ✅ |
| `DIV` | `0x04` | ❌ |
| `SDIV` | `0x05` | ❌ |
| `MOD` | `0x06` | ❌ |
| `SMOD` | `0x07` | ❌ |
| `ADDMOD` | `0x08` | ❌ |
| `MULMOD` | `0x09` | ❌ |
| `EXP` | `0x0a` | ❌ |
| `SIGNEXTEND` | `0x0b` | ❌ |

## Comparisons, bitwise operations, and shifts

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `LT` | `0x10` | ✅ |
| `GT` | `0x11` | ✅ |
| `SLT` | `0x12` | ✅ |
| `SGT` | `0x13` | ❌ |
| `EQ` | `0x14` | ✅ |
| `ISZERO` | `0x15` | ✅ |
| `AND` | `0x16` | ✅ |
| `OR` | `0x17` | ✅ |
| `XOR` | `0x18` | ❌ |
| `NOT` | `0x19` | ✅ |
| `BYTE` | `0x1a` | ❌ |
| `SHL` | `0x1b` | ✅ |
| `SHR` | `0x1c` | ✅ |
| `SAR` | `0x1d` | ❌ |

## Hashing

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `KECCAK256` | `0x20` | ❌ |

## Stack

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `POP` | `0x50` | ✅ |
| `PUSH0` | `0x5f` | ✅ |
| `PUSH1` | `0x60` | ✅ |
| `PUSH2` | `0x61` | ✅ |
| `PUSH3` | `0x62` | ✅ |
| `PUSH4` | `0x63` | ✅ |
| `PUSH5` | `0x64` | ✅ |
| `PUSH6` | `0x65` | ✅ |
| `PUSH7` | `0x66` | ✅ |
| `PUSH8` | `0x67` | ✅ |
| `PUSH9` | `0x68` | ✅ |
| `PUSH10` | `0x69` | ✅ |
| `PUSH11` | `0x6a` | ✅ |
| `PUSH12` | `0x6b` | ✅ |
| `PUSH13` | `0x6c` | ✅ |
| `PUSH14` | `0x6d` | ✅ |
| `PUSH15` | `0x6e` | ✅ |
| `PUSH16` | `0x6f` | ✅ |
| `PUSH17` | `0x70` | ✅ |
| `PUSH18` | `0x71` | ✅ |
| `PUSH19` | `0x72` | ✅ |
| `PUSH20` | `0x73` | ✅ |
| `PUSH21` | `0x74` | ✅ |
| `PUSH22` | `0x75` | ✅ |
| `PUSH23` | `0x76` | ✅ |
| `PUSH24` | `0x77` | ✅ |
| `PUSH25` | `0x78` | ✅ |
| `PUSH26` | `0x79` | ✅ |
| `PUSH27` | `0x7a` | ✅ |
| `PUSH28` | `0x7b` | ✅ |
| `PUSH29` | `0x7c` | ✅ |
| `PUSH30` | `0x7d` | ✅ |
| `PUSH31` | `0x7e` | ✅ |
| `PUSH32` | `0x7f` | ✅ |
| `DUP1` | `0x80` | ✅ |
| `DUP2` | `0x81` | ✅ |
| `DUP3` | `0x82` | ✅ |
| `DUP4` | `0x83` | ✅ |
| `DUP5` | `0x84` | ✅ |
| `DUP6` | `0x85` | ✅ |
| `DUP7` | `0x86` | ✅ |
| `DUP8` | `0x87` | ✅ |
| `DUP9` | `0x88` | ✅ |
| `DUP10` | `0x89` | ✅ |
| `DUP11` | `0x8a` | ✅ |
| `DUP12` | `0x8b` | ✅ |
| `DUP13` | `0x8c` | ✅ |
| `DUP14` | `0x8d` | ✅ |
| `DUP15` | `0x8e` | ✅ |
| `DUP16` | `0x8f` | ✅ |
| `SWAP1` | `0x90` | ✅ |
| `SWAP2` | `0x91` | ✅ |
| `SWAP3` | `0x92` | ✅ |
| `SWAP4` | `0x93` | ✅ |
| `SWAP5` | `0x94` | ✅ |
| `SWAP6` | `0x95` | ✅ |
| `SWAP7` | `0x96` | ✅ |
| `SWAP8` | `0x97` | ✅ |
| `SWAP9` | `0x98` | ✅ |
| `SWAP10` | `0x99` | ✅ |
| `SWAP11` | `0x9a` | ✅ |
| `SWAP12` | `0x9b` | ✅ |
| `SWAP13` | `0x9c` | ✅ |
| `SWAP14` | `0x9d` | ✅ |
| `SWAP15` | `0x9e` | ✅ |
| `SWAP16` | `0x9f` | ✅ |

## Memory

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `MLOAD` | `0x51` | ✅ |
| `MSTORE` | `0x52` | ✅ |
| `MSTORE8` | `0x53` | ❌ |
| `MSIZE` | `0x59` | ❌ |
| `MCOPY` | `0x5e` | ❌ |

## Storage

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `SLOAD` | `0x54` | ❌ |
| `SSTORE` | `0x55` | ❌ |
| `TLOAD` | `0x5c` | ❌ |
| `TSTORE` | `0x5d` | ❌ |

## Control flow and termination

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `STOP` | `0x00` | ✅ |
| `JUMP` | `0x56` | ❌ |
| `JUMPI` | `0x57` | ❌ |
| `PC` | `0x58` | ❌ |
| `JUMPDEST` | `0x5b` | ❌ |
| `RETURN` | `0xf3` | ✅ |
| `REVERT` | `0xfd` | ❌ |
| `INVALID` | `0xfe` | ❌ |
| `SELFDESTRUCT` | `0xff` | ❌ |

## Execution environment

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `ADDRESS` | `0x30` | ❌ |
| `BALANCE` | `0x31` | ❌ |
| `ORIGIN` | `0x32` | ❌ |
| `CALLER` | `0x33` | ✅ |
| `CALLVALUE` | `0x34` | ✅ |
| `CALLDATALOAD` | `0x35` | ✅ |
| `CALLDATASIZE` | `0x36` | ✅ |
| `CALLDATACOPY` | `0x37` | ❌ |
| `CODESIZE` | `0x38` | ❌ |
| `CODECOPY` | `0x39` | ❌ |
| `GASPRICE` | `0x3a` | ❌ |
| `EXTCODESIZE` | `0x3b` | ❌ |
| `EXTCODECOPY` | `0x3c` | ❌ |
| `RETURNDATASIZE` | `0x3d` | ❌ |
| `RETURNDATACOPY` | `0x3e` | ❌ |
| `EXTCODEHASH` | `0x3f` | ❌ |
| `GAS` | `0x5a` | ✅ |

## Block and blob context

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `BLOCKHASH` | `0x40` | ❌ |
| `COINBASE` | `0x41` | ❌ |
| `TIMESTAMP` | `0x42` | ❌ |
| `NUMBER` | `0x43` | ❌ |
| `PREVRANDAO` | `0x44` | ❌ |
| `GASLIMIT` | `0x45` | ❌ |
| `CHAINID` | `0x46` | ❌ |
| `SELFBALANCE` | `0x47` | ❌ |
| `BASEFEE` | `0x48` | ❌ |
| `BLOBHASH` | `0x49` | ❌ |
| `BLOBBASEFEE` | `0x4a` | ❌ |

## Logs

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `LOG0` | `0xa0` | ❌ |
| `LOG1` | `0xa1` | ❌ |
| `LOG2` | `0xa2` | ❌ |
| `LOG3` | `0xa3` | ❌ |
| `LOG4` | `0xa4` | ❌ |

## Calls and contract creation

| Mnemonic | Hex | Canonical execution |
| --- | --- | --- |
| `CREATE` | `0xf0` | ❌ |
| `CALL` | `0xf1` | ❌ |
| `CALLCODE` | `0xf2` | ❌ |
| `DELEGATECALL` | `0xf4` | ❌ |
| `CREATE2` | `0xf5` | ❌ |
| `STATICCALL` | `0xfa` | ❌ |
