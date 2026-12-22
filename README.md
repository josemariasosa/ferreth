<p align="center">
  <img src="assets/ferreth-logo.png" alt="Ferreth Compiler logo" width="440">
</p>

<div align="center">

![Rust](https://img.shields.io/badge/language-Rust-orange?logo=rust)
![RISC-V](https://img.shields.io/badge/target-RISC--V-283272)
![EVM](https://img.shields.io/badge/source-EVM-627EEA)
![Status](https://img.shields.io/badge/status-experimental-yellow)
![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)

# An experimental EVM-to-RISC-V compiler.

*Built for open architectures, reproducible research, and hardware exploration.*

</div>

## Why Ferreth?

We believe the future of computing should be built on **open architectures**.

Ferreth explores whether Ethereum Virtual Machine (EVM) bytecode can be compiled into RISC-V instructions while preserving EVM execution semantics.

Our long-term ambition is to investigate a universal EVM-to-RISC-V compilation approach, independent of any particular processor implementation, emulator, or hardware platform.

By combining the EVM's execution model with RISC-V's open instruction set architecture, we hope to make Ethereum-oriented execution more accessible to researchers, compiler engineers, and hardware enthusiasts.

Ferreth compiles bounded, straight-line Cancun EVM bytecode to RV64. The
v0.2.1 release hardened the original
`STOP`, `PUSH1`, `PUSH32`, `POP`, `DUP1`, `ADD`, `SUB`, and `GAS` subset.

## How It Works

Ferreth uses a single canonical pipeline for supported opcodes that is
*independently verifiable and fail-fast focused*, deriving final-image
expectations directly from raw input bytecode and rejecting unsupported
opcodes or malformed images before execution. The
[Cancun coverage matrix](docs/opcodes-cancun.md) identifies those opcodes.

```text
┌──────────────────────┐
│  EVM bytecode input  │
└──────────┬───────────┘
           │
           ▼
┌──────────────────────────────────────────┐
│ Decode and admit supported instructions  │
└──────────┬───────────────────────────────┘
           │
           ▼
┌──────────────────────────────────────────┐
│ Lower to symbolic RV64 opcode fragments  │
│ with guest-owned frame gas checks        │
└──────────┬───────────────────────────────┘
           │
           ▼
┌──────────────────────────────────────────┐
│ Compose a complete RV64 image and        │
│ assemble it with pinned tooling          │
└──────────┬───────────────────────────────┘
           │
           ▼
┌──────────────────────────────────────────┐
│ Verify encoded control transfers         │
│ against declared fragment links          │
└──────────┬───────────────────────────────┘
           │
           ▼
┌──────────────────────────────────────────┐
│ Independently verify final image layout, │
│ publishers, charges, PUSH32 values and   │
│ structural invariants                    │
└──────────┬───────────────────────────────┘
           │
           ▼
┌──────────────────────────────────────────┐
│ Execute on ferrum-rv, then validate the  │
│ published guest result frame             │
└──────────────────────────────────────────┘
```

Use `compiler::compile_evm_bytecode` to obtain the verified image and
`orchestrator::execute_guest_evm_bytecode(bytecode, gas_limit)` to run it.
Generated RV64 code owns stack operations, arithmetic, MSTORE, RETURN and
frame gas. Rust supplies the budget, initializes the guest and validates its
published stack, termination reason and settled gas or typed resource termination.
RETURN exposes the exact owned output bytes after validation.
[ADR-001 guest ABI](docs/adr/001-evm-guest-state-abi.md) ·
[ADR-002 frame metering](docs/adr/002-cancun-evm-gas-metering.md)

The architecture separates compilation from execution through a backend-neutral interface, allowing future experiments with other emulators or native RISC-V hardware.

## Current Status

Ferreth is in early development.

| Component | Status |
|---|---|
| EVM bytecode decoding | Partial |
| RV64 code generation | Experimental |
| Guest stack and runtime ABI | Implemented |
| Whole-program RV64 execution | [Cancun coverage matrix](docs/opcodes-cancun.md) |
| Differential validation against REVM Cancun | Direct frame tests for termination, settled gas, successful stacks and exact return bytes, plus separate transaction-based tests |
| Additional EVM opcodes | Planned |
| Alternative RISC-V backends | Future research |
| RTL and hardware acceleration | Future research |

Frames complete normally at the first `STOP`, `RETURN` or EOF. Positive-cost opcodes
check and debit guest gas before stack validation. `GAS` pushes the
post-charge balance. Guest exceptions settle remaining frame gas to zero.
`PUSH0` pushes a zero word with no immediate for two gas. PUSH1–PUSH32 use
big-endian immediates padded on the right at EOF. The experimental scope
excludes transaction intrinsic gas, refunds, EVM control flow, storage and
calls. Current execution evidence uses ferrum-rv.

The guest stack holds up to 1,024 words, and the executable image is capped at
1,048,572 bytes. Assembler resource limits can reject a program even when its
image would fit. Execution has a shared body and publisher step bound of one
step per encoded RV64 word. [Capacity and release evidence](docs/releases/v0.2.0-acceptance.md#push32-capacity)

The compiler CLI takes EVM bytecode for execution and disassembly. The Rust
library provides metered singleton adapters, `Opcode::assembly` for
standalone arithmetic assembly, and `execution::Rv64Runner` to execute
those standalone routines.
[Compatibility and migration](docs/runbooks/cli.md)

## Getting Started

The recorded checks used Rust and Cargo 1.98.1 on `aarch64-apple-darwin`.
Populate a fresh Cargo cache with `cargo fetch --locked`. After dependency
resolution, build, run and test with `--frozen` and the checked-in `Cargo.lock`.
Native execution embeds the static DTB in `ferrum-rv` and does not require `dtc`
on `PATH`.

The compiler uses `alloy-primitives` 1.7.3, `asm-rs` 0.2.0 and ferrum-rv 0.3.1
from release tag `ferrum-rv-v0.3.1`. The lockfile resolves the tag to commit
`bc15c63a2fadc2b9c74c4f42c1807eec948ca644`. Published ferrum-rv release tags
must never be reassigned. The separate
`ferreth-conformance` crate uses REVM 43.0.3 with `revm-interpreter` 43.0.2 resolved
in the lockfile. [Lockfile](Cargo.lock) · [Dependency qualification](docs/research/the-hollow.md#ferreth-dependency-qualification)

From the repository root, run the full workspace regression suite.

```bash
cargo test --frozen --workspace --no-fail-fast
```

The default `cargo test --frozen` runs compiler tests. The workspace suite
also runs all 508 migrated PUSH32 programs against direct Cancun REVM.
[PUSH32 implementation checkpoint](docs/plans/giant-word.md#implementation-checkpoint)

Execute a simple EVM program:

```bash
cargo run --frozen -p ferreth-compiler -- execute --bytecode 600560030100 --gas 9
```

This program uses two PUSH1s, ADD and STOP to produce stack `[8]` with
zero gas remaining from a frame budget of 9. Add `--show-rv64` to also
print the linked RV64 assembly, machine-code words, and instruction counts
for the opcode body and termination.

Disassemble the EVM bytecode:

```bash
cargo run --frozen -p ferreth-compiler -- decode --bytecode 600560030100
```

Run the arithmetic benchmarks for JSON capture.
[Benchmark stdout requirements](docs/runbooks/benchmark.md#json-stdout)

```bash
cargo run --frozen -p ferreth-conformance -- \
  bench --op ALL --cases 1000 --seed 42 --format json
```

For more commands and examples:

- [CLI Runbook](docs/runbooks/cli.md)
- [Benchmark Runbook](docs/runbooks/benchmark.md)

## Research Directions

ADR-003 (The Dragon) follows The Metered Machine (v0.2.0). Broader opcode
support, dynamic execution, zkVM integration and formal verification remain
research directions.
[Release notes](docs/releases/v0.2.1.md) ·
[Release checklist](docs/plans/giant-word.md#v020-release-candidate)

**EVM-to-RISC-V Compilation**

Expand opcode coverage, improve code generation, and investigate EVM semantic compatibility across different RISC-V execution environments.

**Conformance and Verification**

Develop reproducible differential tests and validation tools to compare compiled execution against established EVM implementations.

**Open Hardware Exploration**

Investigate native RISC-V execution, FPGA implementations, RTL designs, and potential Ethereum-oriented hardware acceleration.

No performance or efficiency advantage is assumed; these are questions to be investigated experimentally.

## Contributing

Ferreth is an open research effort, and contributions are welcome.

Whether you are interested in Rust, compilers, Ethereum, RISC-V, emulators, verification, or digital hardware design, there is room to explore.

You can contribute by improving opcode coverage, adding differential tests, reviewing architecture decisions, investigating execution backends, improving documentation, or proposing experiments.

Open an issue to discuss an idea, report a bug, or propose a research direction. Pull requests are welcome.

**You don't need to be an EVM or RISC-V expert to contribute. Curiosity and a willingness to experiment are enough.**

## License

Licensed under either of:

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

at your option.

---

*Ferreth — Exploring Ethereum execution through open instruction sets.*
