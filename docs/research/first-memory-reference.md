# The First Coin — Cancun memory and return reference

Status and baseline — Phase 1 evidence complete, awaiting maintainer review.
The starting worktree and index were clean on local `main` at
`6dc45a02fa0da96f60af672a62150b0262c541d6`, tree
`049a597c1646f016379c9cc800537a41e0cd2bf4`. Local `origin/main` matched,
including the integrated Opcode Atlas. The workspace [lockfile](../../Cargo.lock)
resolves `revm` and `revm-handler` to 43.0.3 and `revm-interpreter` to
43.0.2. Its SHA-256 is
`5d91d4bc0422ef1425c2d2538b904f927478642279ea82b0657f8ac4dfc76cdc`.
The run used Darwin arm64, Cargo 1.98.1 and rustc 1.98.1.

## Research question

What must the first straight-line `MSTORE` → `RETURN` slice reproduce at
the Cancun frame boundary? Success requires exact returned bytes and stack,
observable zeroing and expansion at bounded sizes, exact gas thresholds,
and a record of the termination and operand cases that affect architectural
review under [ADR-001](../adr/001-evm-guest-state-abi.md) and
[ADR-002](../adr/002-cancun-evm-gas-metering.md).

## Hypotheses

The specimen `602a5f5260205ff3` should successfully return 32 bytes encoding
42 in big-endian order with an empty stack, one active word and 16 gas used.
A gas budget of 15 should fail at the final `PUSH0`. Isolated store and
return expansion should cross their respective success thresholds at 11
and 8 gas including operand preparation.

The planned controls expect byte-granular and overlapping stores, zero
bytes in unwritten ranges, exact-length return slices, and no expansion for
an already-active range or a zero-length return. Static `MSTORE` gas
should precede stack validation. An unrepresentable offset should matter
only when the instruction actually uses it.

## Methodology

The [reference test](../../crates/ferreth-conformance/tests/first_memory_reference.rs)
uses the existing [direct Cancun helper](../../crates/ferreth-conformance/tests/support/revm_frame.rs).
Each row runs through REVM's `run_plain` with a fresh `SharedMemory`,
empty initial stack, default inputs, a non-static Cancun frame,
`DummyHost`, and explicit frame gas. The largest active range observed was
736 bytes. The runs use no transactions and observe no intrinsic gas,
code-deposit gas, or RV64 instructions.

The test records the raw instruction result, output bytes, stack in
bottom-to-top order, terminal interpreter PC, gas, active byte length
from `SharedMemory::len()`, and the gas tracker's accounted word count.
The test asserts the expected result, exact bytes, active length, raw
gas and diagnostic PC for every row, plus the final stack and agreement
between active length and accounted words on success. Exceptional stack
contents and accounted word counts are printed as diagnostics.

The raw PC is the interpreter position after the last step. The failing
opcode PCs below are source-derived from that observation, the exact
bytecode, and the pre-dispatch PC increment in `Interpreter::step`.
Gas components are source-derived from the pinned Cancun instruction gas
table and memory-cost formula and checked against raw totals and the
direct prefix controls. Individual debits were not sampled. On success,
settled gas is the observed raw gas. For exceptional rows the settled
remaining value of zero is source-derived from the locked handler's
`handle_reservoir_remaining_gas`, which spends all child regular gas on
halt. Raw observations are retained alongside the transformed values,
following the [ADR-002 reference comparison](../../crates/ferreth-conformance/tests/adr002_frame_gas.rs).

## Results

### Specimens and outcomes

Rows give exact bytecode in hex. Brace expressions concatenate the exact
byte strings below with the surrounding digits. The reference command
prints expanded bytecode and output for every row.

```text
A = 0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20
B = a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0
F = ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff
```

An empty output is exactly `0x`. All successful final stacks were
`[]` except M22, which was `[42]`. The outcome and byte expectations
matched in all 26 final-run rows. The companion table gives measured
gas and memory, including the initial gas hypothesis discrepancy.

| ID | Purpose | Code | Budget | Observed REVM class and output |
|---|---|---|---:|---|
| M01 | Specimen at exact budget | `602a5f5260205ff3` | 16 | Return, O1 |
| M02 | Specimen one below exact budget | `602a5f5260205ff3` | 15 | OutOfGas at final PUSH0, PC 6, empty |
| M03 | MSTORE expansion succeeds | `602a5f5200` | 11 | Stop, empty |
| M04 | MSTORE expansion fails | `602a5f5200` | 10 | MemoryOOG at MSTORE, PC 3, empty |
| M05 | RETURN expands initially empty memory | `60205ff3` | 8 | Return, O5 |
| M06 | RETURN expansion fails | `60205ff3` | 7 | MemoryOOG at RETURN, PC 3, empty |
| M07 | Second store and return reuse one word | `602a5f52602b5f5260205ff3` | 30 | Return, O7 |
| M08 | Unaligned store crosses the first word boundary | `602a60015260215ff3` | 30 | Return, O8 |
| M09 | Expand through word 22 | `5f6102a05200` | 100 | Stop, empty |
| M10 | Grow from word 22 to 23 | `5f6102a0525f6102c05200` | 100 | Stop, empty |
| M11 | Unaligned nonuniform store, leading zeros, extended return | `7f{A}60035260426001f3` | 30 | Return, O11 |
| M12 | Overlapping stores and interior return slice | `7f{A}6003527f{B}601352602a600ff3` | 40 | Return, O12 |
| M13 | Unfunded MSTORE, zero operands | `52` | 2 | OutOfGas at MSTORE, PC 0, empty |
| M14 | Funded MSTORE, zero operands | `52` | 9 | StackUnderflow at MSTORE, PC 0, empty |
| M15 | Funded MSTORE, one operand | `5f52` | 10 | StackUnderflow at MSTORE, PC 1, empty |
| M16 | RETURN with zero operands and zero gas | `f3` | 0 | StackUnderflow at RETURN, PC 0, empty |
| M17 | RETURN with one operand | `5ff3` | 7 | StackUnderflow at RETURN, PC 1, empty |
| M18 | Empty RETURN | `5f5ff3` | 10 | Return, empty |
| M19 | Explicit STOP | `00` | 10 | Stop, empty |
| M20 | Empty bytecode reaches implicit EOF | Empty | 10 | Stop, empty |
| M21 | RETURN before INVALID and a PUSH | `5f5ff3fe602a` | 10 | Return, empty |
| M22 | Implicit EOF after PUSH | `602a` | 10 | Stop, empty |
| M23 | Empty RETURN with maximal offset | `5f7f{F}f3` | 10 | Return, empty |
| M24 | Nonempty RETURN with maximal offset | `60017f{F}f3` | 10 | InvalidOperandOOG at RETURN, PC 35, empty |
| M25 | MSTORE with maximal offset | `5f7f{F}52` | 10 | InvalidOperandOOG at MSTORE, PC 34, empty |
| M26 | M11 store-only prefix, before RETURN expands | `7f{A}60035200` | 30 | Stop, empty |

Exact nonempty outputs, in increasing byte order:

```text
O1  000000000000000000000000000000000000000000000000000000000000002a
O5  0000000000000000000000000000000000000000000000000000000000000000
O7  000000000000000000000000000000000000000000000000000000000000002b
O8  00000000000000000000000000000000000000000000000000000000000000002a
O11 00000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f200000000000000000000000000000000000000000000000000000000000000000
O12 0d0e0f10a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0000000000000
```

### Gas and memory observations

Prep is completed operand-preparation PUSH gas. Base is successful
static charging for `MSTORE`, `RETURN`, or `STOP`. Expansion is
successfully debited expansion gas. A failed required charge appears in
parentheses. For static OOG the raw halt already spends the budget,
so the raw total includes the remainder consumed by the halt. Gas pairs
are **remaining / used**. Active bytes, accounted words, and the post-step
PC are direct observations. Settled exceptional gas uses the methodology
above.

| ID | Prep | Base | Expansion | Raw gas | Settled gas | Active bytes / accounted words | Terminal PC |
|---|---:|---:|---:|---:|---:|---:|---:|
| M01 | 10 | 3 | 3 | 0 / 16 | 0 / 16 | 32 / 1 | 8 |
| M02 | 8 (2 failed) | 3 | 3 | 0 / 15 | 0 / 15 | 32 / 1 | 7 |
| M03 | 5 | 3 | 3 | 0 / 11 | 0 / 11 | 32 / 1 | 5 |
| M04 | 5 | 3 | 0 (3 failed) | 2 / 8 | 0 / 10 | 0 / 1 | 4 |
| M05 | 5 | 0 | 3 | 0 / 8 | 0 / 8 | 32 / 1 | 4 |
| M06 | 5 | 0 | 0 (3 failed) | 2 / 5 | 0 / 7 | 0 / 1 | 4 |
| M07 | 15 | 6 | 3 | 6 / 24 | 6 / 24 | 32 / 1 | 12 |
| M08 | 11 | 3 | 6 | 10 / 20 | 10 / 20 | 64 / 2 | 9 |
| M09 | 5 | 3 | 66 | 26 / 74 | 26 / 74 | 704 / 22 | 6 |
| M10 | 10 | 6 | 70 | 14 / 86 | 14 / 86 | 736 / 23 | 11 |
| M11 | 12 | 3 | 9 | 6 / 24 | 6 / 24 | 96 / 3 | 41 |
| M12 | 18 | 6 | 6 | 10 / 30 | 10 / 30 | 64 / 2 | 77 |
| M13 | 0 | 0 (3 failed) | 0 | 0 / 2 | 0 / 2 | 0 / 0 | 1 |
| M14 | 0 | 3 | 0 | 6 / 3 | 0 / 9 | 0 / 0 | 1 |
| M15 | 2 | 3 | 0 | 5 / 5 | 0 / 10 | 0 / 0 | 2 |
| M16 | 0 | 0 | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 |
| M17 | 2 | 0 | 0 | 5 / 2 | 0 / 7 | 0 / 0 | 2 |
| M18 | 4 | 0 | 0 | 6 / 4 | 6 / 4 | 0 / 0 | 3 |
| M19 | 0 | 0 | 0 | 10 / 0 | 10 / 0 | 0 / 0 | 1 |
| M20 | 0 | 0 | 0 | 10 / 0 | 10 / 0 | 0 / 0 | 1 |
| M21 | 4 | 0 | 0 | 6 / 4 | 6 / 4 | 0 / 0 | 3 |
| M22 | 3 | 0 | 0 | 7 / 3 | 7 / 3 | 0 / 0 | 3 |
| M23 | 5 | 0 | 0 | 5 / 5 | 5 / 5 | 0 / 0 | 35 |
| M24 | 6 | 0 | 0 | 4 / 6 | 0 / 10 | 0 / 0 | 36 |
| M25 | 5 | 3 | 0 | 2 / 8 | 0 / 10 | 0 / 0 | 35 |
| M26 | 6 | 3 | 6 | 15 / 15 | 15 / 15 | 64 / 2 | 37 |

The exceptional raw stacks were `[32]` in M02, `[0]` in M15 and
M17, and `[]` in every other exceptional row. M04 and M06 observed
one accounted word but zero active bytes. The pinned expansion code
updates its gas tracker before attempting the debit and resizes the
byte buffer only after the debit succeeds. The tracker count therefore
cannot stand in for active memory on these error paths.

The initial focused run had two passing tests and one failed test.
M11 returned the expected bytes with 24 gas used and 6 remaining, where
the test initially predicted 23 used and 7 remaining. The corrected
decomposition is 12 gas for four PUSH instructions, 3 for MSTORE,
6 to grow to two words, and 3 for RETURN to grow to three. M12 had
not executed in that group when M11 failed. Its unchecked draft
expectation of 24 used was corrected before running it, accounting
for all six PUSH instructions. The final focused run passed all three
tests with all 26 rows exercised.

## Findings

- **RF-041 — Active memory is byte-addressed and grows in words.** M01,
  M07, M08, M11, M12 and M26 establish big-endian stores at aligned and
  unaligned addresses, overwrite of only the overlapping bytes, and exact
  return slices with zeros in unwritten or newly active bytes. M26 → M11
  isolates growth from 64 to 96 bytes. Regression requirement: compare
  exact byte strings and successful stacks for those vectors.
- **RF-042 — Expansion charges the increase in total memory cost.** M03–M08
  and M26 → M11 distinguish initial growth, reuse and return-only growth.
  M09 → M10 measures 12 extra gas, of which 8 is preparation and base
  cost. The remaining 4 matches the delta from `C(22)=66` to
  `C(23)=70` for `C(w)=3w+floor(w*w/512)`. Regression requirement:
  reproduce exact and insufficient budgets, zero extra gas on reuse,
  the first word boundary and the 22-to-23-word delta.
- **RF-043 — Operand and expansion failures settle the frame.** M13–M17
  show REVM's static-charge and underflow order. M04 and M06 show
  expansion failure with neither an active range nor a returned payload.
  M23–M25 show that nonzero accesses depend on a representable range
  and empty RETURN ignores even a maximal offset. Regression requirement:
  compare exceptional class and settled gas. Preserve raw PC, gas, stack
  and memory diagnostics in reference evidence.
- **RF-044 — Successful RETURN publishes an exact byte range and stops the frame.**
  M18–M23 distinguish the reference's Return and Stop reasons while
  both can yield empty bytes and preserve unused gas. M21 shows that
  trailing INVALID and PUSH bytes have no runtime effect. M22 retains
  the stack at EOF. Regression requirement: check termination, exact
  output, gas and successful stack, including empty output and trailing bytes.

## Conclusions and limitations

The successful byte, stack, termination and gas observations define the
comparison target for this slice. Active size was measured for this
investigation. Internal REVM exception labels, exceptional stack contents,
gas-tracker word counts and terminal PCs are diagnostic. In particular,
REVM's operand pops before range and expansion failures do not resolve
Ferreth's current policy for preserving the failing opcode's input stack.

This experiment ran one pinned engine on one host. It establishes neither
a maximum legal logical memory size nor a choice of physical backing,
capacity policy, allocation behavior, timing, instruction bound, or
behavior of a future Ferreth implementation. Large affordable requests,
host allocation failure, and RV64 execution were outside the experimental
scope. Direct frame settlement is source-derived on exceptional paths.
All listed regression requirements are verified reference vectors only.
Ferreth implementation and cross-engine verification remain pending.

## Implications for Ferreth

| Frontier | Observation that constrains the decision | Open decision for maintainer review |
|---|---|---|
| Memory ownership | Unaligned byte access, zero-filled growth and partial overlap are observable. Active length and attempted gas-accounting size can differ on failure. | Define logical range, checked full-width conversion, active-size ownership, zeroing and isolation from reserved regions. Decide how to classify gas-affordable accesses beyond available backing. |
| Gas metering | MSTORE has a static charge before the operation, and either opcode can need an operand-dependent expansion charge. Empty RETURN can bypass conversion and expansion. | Define the guest check, charge and mutation order and exceptional diagnostics. Scope the extension to ADR-002 and the independent verifier obligation. |
| Frame publication | RETURN and STOP can both succeed with empty bytes. RETURN can also expose exact nonempty subranges, including zero-filled expansion. | Decide which completion distinctions the guest and public API carry, how returned bytes outlive the executor, and how validation and allocation are bounded. |
| Execution bounds | EVM expansion and output lengths vary at fixed bytecode size, as M05, M11 and M23 illustrate. | Derive bounds from the selected guest implementation and host extraction path. Review any repeated RV64 work against the current image-word limit. |

## References and reproduction

Run from the repository root with the pinned workspace lockfile:

```sh
cargo test --frozen -p ferreth-conformance --test first_memory_reference -- --nocapture --test-threads=1
cargo test --frozen -p ferreth-conformance --test first_coin_reference -- --nocapture
cargo clippy --frozen -p ferreth-conformance --test first_memory_reference -- -D warnings
cargo fmt --all -- --check
git diff --check
```

The first command reproduces the complete per-row raw diagnostic stream.
It passed three tests and 26 specimens. The existing Profile D reference
test passed separately. It retains its transaction-level accounting and
does not supply gas measurements for this experiment.

Primary reference source is available in the locked Cargo packages.
In `revm-interpreter` 43.0.2, see `src/instructions.rs` for the static
gas table, `src/interpreter.rs` for `step` and `halt`,
`src/instructions/{memory,control,macros}.rs` for operand and return
handling, and `src/interpreter/shared_memory.rs` for resize and zero
initialization. The formula and Cancun coefficients are in
`revm-context-interface` 43.0.2, `src/cfg/gas_params.rs`. Exceptional
settlement is in `revm-handler` 43.0.3, `src/frame.rs`.
