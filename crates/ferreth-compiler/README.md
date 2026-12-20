# Ferreth compiler v0.2.1

Ferreth compiles bounded, straight-line EVM bytecode to one RV64 guest.
See the [Cancun coverage matrix](../../docs/opcodes-cancun.md) for canonical
execution support.
The execution decoder reads through the first `STOP`, `RETURN` or EOF and right-pads truncated
push immediates with zeros. `PUSH0` pushes a zero word and consumes no immediate.
The guest has finite stack, memory and image capacity, and fitting the
image reservation does not guarantee that the assembler can accept it.
The RV64 runner shares a step bound of one step per encoded RV64 word
between the body and publisher. This experimental frame subset excludes
dynamic control flow, storage, calls, refunds and transaction intrinsic gas.

Use `compiler::compile_evm_bytecode` to obtain assembly and machine code, or
`orchestrator::execute_guest_evm_bytecode(bytecode, gas_limit)` to compile and
run from an empty stack. The `execute_guest_evm_bytecode_with_initial_stack`
variant also accepts caller-provided stack words in bottom-to-top order.
Declaration checks and independent fixed-layout verification are both required
before compilation returns an executable image. The independent verifier
reconstructs PUSH32 values from the encoded words and checks them against
the right-padded bytecode. Generated RV64 code owns the
stack, arithmetic, metering and terminal publication. The host initializes the
guest, runs it in ferrum-rv, and validates its published result. Successful
RETURN exposes its exact owned bytes and a distinct success reason.
[Guest ABI](../../docs/adr/001-evm-guest-state-abi.md) ·
[Frame metering](../../docs/adr/002-cancun-evm-gas-metering.md)

Native and WASM builds use ferrum-rv 0.3.0 from `ferrum-rv-v0.3.0`
(`7a2069b466ff19c1dbdf557243cfda69b405e9de`). Native builds select its
contiguous headless constructor; WASM builds use its browser UART constructor.
Both create a fresh executor for each frame. The AUD-002 lifecycle regression
runs on macOS and Linux.
[Dependency qualification](../../docs/research/the-hollow.md#ferreth-dependency-qualification) ·
[Lifecycle history](../../docs/research/the-four-engines.md#the-judgment) ·
[AUD-008 integration and fault-boundary evidence](../../docs/research/aud008-abyss.md#phase-4--the-return)

The executor regressions require guest loads, stores and instruction fetches at
or across the exclusive DRAM end to return typed execution faults. They also
retain valid end-of-DRAM accesses and a canonical verified-image publication
control. These tests do not establish arbitrary raw-image safety: the reserved
SLLI encoding observation remains deferred outside the currently qualified
canonical compiler path.

Run from the repository root using the [recorded toolchain and lockfile versions](../../README.md#getting-started).

```sh
cargo run --frozen -p ferreth-compiler -- execute --bytecode 600560030100
cargo test --frozen -p ferreth-compiler
```

Append `--gas U64` to `execute --bytecode HEX` to pass an explicit budget in
decimal or `0x`-prefixed hexadecimal. Omission passes `u64::MAX`, and an
explicit zero passes zero. STOP and EOF complete without an extra charge.
RETURN has zero static cost and pays for memory expansion before publishing
its exact output range.
The guest debits 3 for PUSH1–PUSH32, ADD, SUB, DUP1–DUP16, SWAP1–SWAP16
and LT, GT, SLT, EQ, ISZERO, AND, OR, NOT, SHL, SHR, and 2 for PUSH0, POP and GAS. SWAPn requires n+1 words and preserves stack height, including at full capacity.
The public execution decoder retains the existing DUP1 variants and exposes
DUP2–DUP16 through `Instruction::Dup(u8)` and
`DecodedInstruction::Dup { index, offset }`, and SWAP1–SWAP16 through
`Instruction::Swap(u8)` and `DecodedInstruction::Swap { index, offset }`.
The comparison, bitwise and shift operations use `Instruction::Word(WordOp)` and
`DecodedInstruction::Word { op, offset }`. Exhaustive matches must account
for these variants. Unary operations replace the top slot; binary operations
replace the next slot and retire the top. Predicates write all four limbs.
SHL and SHR shift the next word by the top count, returning zero for a
full-width count of at least 256. SHR is logical.
`GAS` pushes the post-charge balance. Insufficient gas takes precedence
over a stack fault, and guest exceptions settle remaining gas to zero.
MSTORE charges 3 before checking operands and pays the exact expansion debit.
An affordable request past the verified memory window yields a typed capacity
error. The library's metered singleton adapters use the same compiler and runtime with
`u64::MAX`. [CLI and compatibility](../../docs/runbooks/cli.md)

Use `execute --bytecode HEX --show-rv64` to append the complete linked
assembly, machine-code words, and dynamic body and termination counts to
the frame report. The flag can also be used with `--gas U64`.

## Upgrading from v0.1.0

Replace `ProgramRunner` with the metered bytecode runner and migrate raw
artifact callers to `compiler::compile_evm_bytecode`. The migration guide
covers seeded execution, verified machine images and migration from the
retired opcode commands. [Migration guide](../../docs/runbooks/cli.md#migrating-from-v010)

## Isolated ADD and SUB routines

The original arithmetic experiment emits GNU-style assembly for ADD and SUB
modulo 2^256. Use `Opcode::assembly` to inspect the standalone
pointer-based routines and `execution::Rv64Runner` to execute them.

The native Rust helpers `ferreth_compiler::add_u256` and
`ferreth_compiler::sub_u256` were intentionally removed from the public API.
Downstream code that imports either helper must migrate before it can compile.

## Reproducible RV64 execution baseline

The `bench --op` command uses the isolated arithmetic differential harness.
It assembles the routines with `asm-rs`, executes them in ferrum-rv, and compares
the complete 256-bit result with REVM under Cancun. The baseline measures
retired RV64 instructions. For machine-readable capture, check `dtc` before
running the command and validate the complete stdout stream.
[Benchmark stdout requirements](../../docs/runbooks/benchmark.md#json-stdout)

```sh
cargo run --frozen --release -p ferreth-conformance -- \
  bench --op ALL --cases 1000 --seed 42 --format json \
  > runs/rv64-arithmetic-candidate.json
```

`ADD`, `SUB`, and `ALL` are accepted values for `--op`; `ALL` applies the same
shared directed vectors and the same seed-reset xorshift64 random operand pairs
to each operation. `--cases` is the number of random pairs per operation; the
JSON report separately identifies the 12 directed cases. A parity or execution
failure produces a nonzero status and writes JSON with operation, case index,
operands, available results, seed, and execution error evidence in the
operation's `failures` array.

If omitted, `--seed` defaults to `0x123456789abcdef0`; always retain the
reported seed with evidence so the exact random input sequence can be replayed.

The `instruction_categories` values are aggregate counts over successfully
executed cases. They are mutually exclusive and sum to `total_executed`.
Classification is performed on the decoded 32-bit instruction at the
backend's PC immediately before execution, so assembler-expanded `li` and
`ret` are counted as their real instructions. The harness `EBREAK` return
sentinel is excluded.
Unrecognized instruction encodings are counted as `other`; this baseline only
classifies base 32-bit RV64 encodings and would require extension if compressed
or other instruction formats were introduced.

The benchmark is provided by `ferreth-conformance`; the compiler crate itself
does not depend on REVM. The command writes its JSON report to stdout, so use a
new candidate path and do not overwrite an existing baseline file.

## Calling convention

`evm_add` and `evm_sub` use the RISC-V integer calling convention: `a0` points
to operand A, `a1` to operand B, and `a2` to the destination. Each points to
four 8-byte-aligned `u64` limbs in little-endian limb order (least significant
first), using the target's native byte order. The destination may be exactly
the same address as either input, but must not otherwise overlap either 32-byte
input region. The inputs may overlap each other. The functions write four limbs
at `a2`; they have no register return value.

The functions read `a0`-`a2`, clobber caller-saved `t0`-`t5`, and preserve all
other registers. They use no stack. ADD detects unsigned overflow with `sltu`
for each addition and propagates carry. SUB computes `A - B`, detects the
borrow from `A - B`, subtracts the incoming borrow, and detects that second
borrow with `sltu`; the OR is propagated to the next limb. Each final carry or
borrow is discarded, giving arithmetic modulo 2^256. `li` and `ret` are GNU
assembler pseudoinstructions; the resulting instructions are RV64I and thus
also valid on RV64IM.

For `a = [5, 0, 0, 0]` and `b = [7, 0, 0, 0]`, the written limbs are
`[12, 0, 0, 0]` (hex: `000000000000000c 0000000000000000
0000000000000000 0000000000000000`).

## Arithmetic differential tests

The `ferreth-conformance` arithmetic integration test assembles the generated
RV64 source with `asm-rs` and executes the machine code instruction by
instruction in ferrum-rv. The harness
removes only the GNU metadata directives, which do not encode instructions.
The test initializes the emulator's memory and `a0`/`a1`/`a2` registers
directly, uses an `EBREAK` return address for deterministic termination, and
enforces a 256-instruction limit. The generated function uses RV64I
instructions, which are a subset of RV64IM. It does not use a software
fallback for RV64 execution.

The other path constructs EVM bytecode with `PUSH32`, the tested opcode,
`MSTORE`, and `RETURN` and executes it through revm 43 using the fixed Cancun
hardfork. The reference uses an in-memory contract and a validated call with
zero gas price and a 1,000,000 gas limit. For SUB it pushes B first and then
A, so the EVM stack evaluates `A - B`. Each path produces all 32 result bytes
independently; ADD compares
seven fixed cases and 1,000 deterministic randomized inputs, while SUB checks
nine directed cases (including wraparound and multi-limb borrows), 1,000
random pairs, and their reverse-operand counterparts, all with seed
`0x123456789abcdef0`.

Run from the repository root:

```sh
cargo test --frozen -p ferreth-conformance --test rv64_execution -- --nocapture
```

The command prints an executed `ADD(5, 7)` example and its results. It also
runs the canonical sample `6003600701601460050301`, ten directed arithmetic
frames and 500 seeded frames. The sample checks the exact decode projection
and expects a single stack word, 2^256 - 5. The frame comparisons check normal
completion, full stack and exact gas against direct Cancun REVM.

The historical full-width program, seven directed sequences and 500 seeded
mixed programs live in `push32_conformance`. All use PUSH32 for their
immediates, with the original deterministic programs still generated from
seed `0x123456789abcdef0`. All three tests run in the workspace suite and
require complete successful frame parity with direct Cancun REVM.
[PUSH32 implementation checkpoint](../../docs/plans/giant-word.md#implementation-checkpoint) ·
[Whole-program conformance findings](../../docs/research/ferreth-evm-conformance.md)
