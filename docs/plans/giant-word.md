# The Giant Word — PUSH32

PUSH32 is an additive requirement for **Ferreth v0.2.0 — The Metered
Machine**. Begin after Ghost of RO Phase 5 and maintainer review. Extend
the canonical RC path, stack ABI and guest-owned gas contract. The accepted
ADR-002 corpus and all 63 frozen specimens retain their original seven-opcode
scope and expectations. PUSH0, PUSH2–PUSH31, dynamic control flow and ZisK
remain out of scope. ADR-003 / The Dragon follows v0.2.0.
[Retirement and release gates](ghost-of-ro.md#capacity-benchmarks-and-release)

## Compiler starting point before PUSH32

- `lib.rs::decode_detailed` already decodes every width from PUSH1 to
  PUSH32 and retains `U256`, the original opcode and byte offset. Missing
  bytes at EOF are padded on the right, and the decoder advances by the
  declared width. The `decode` projection drops width and offset. First
  decoded STOP ends the stream. `DecodeError::TruncatedPush` remains for
  source compatibility. `compiler/symbolic.rs::compile` admits only
  `0x60` among pushes. It also dispatches the continuation label for
  the next decoded instruction, so PUSH32 needs admission in both places.
  PUSH2–PUSH31 remain typed compile rejections. PUSH0 remains a decoder
  rejection. [Decoder](../../crates/ferreth-compiler/src/lib.rs) ·
  [Compiler dispatch and composition](../../crates/ferreth-compiler/src/compiler/symbolic.rs)
- `generate_symbolic_push1` emits an eight-word guest charge, then an
  11-word body. A capacity guard derives the upper stack bound from
  `s0` and compares it with next-free `s1`. The body loads the immediate
  with `addi`, stores one limb and three zero limbs, advances `s1` by
  32 and transfers to the continuation. The OOG and overflow JALs reach
  shared publishers. The static charge compares unsigned and debits
  before the capacity guard. [PUSH1 emitter](../../crates/ferreth-compiler/src/rv64/opcodes/push.rs) ·
  [Static charge](../../crates/ferreth-compiler/src/rv64/opcodes/gas.rs)
- Guest storage is one aligned 32-byte slot per U256, four little-endian
  u64 limbs with the least significant limb at offset 0 and the most
  significant at 24. `s0` is the stack base and `s1` the next free slot.
  The host seed and readback use the same ABI. Publisher code writes
  terminal status, exception code, final `s1` and settled remaining gas.
  The canonical result reader validates publication and reads the full
  live stack. [Guest serialization](../../crates/ferreth-compiler/src/rv64/guest.rs) ·
  [Publisher](../../crates/ferreth-compiler/src/compiler/publisher.rs) ·
  [ABI](../adr/001-evm-guest-state-abi.md)
- The declaration scan requires all executable body words to use the
  base width and each branch, JAL and JALR to match its declared site,
  operands and destination. The independent verifier walks the image
  from the requested fragment kinds, checks fixed block sizes, charge
  words, required destinations and publisher layouts. Its PUSH1
  post-charge block verifies the transfer shape. The independent literal
  `assert_push_body` test pins value materialization, store offsets and
  pointer advance. `pinned_push_body_rejects_wrong_stack_store` shows the
  literal assertion catches a flipped store operand. For PUSH32,
  propose independent production validation of the materialized value
  as well as the charge, store, pointer and transfer instructions.
  [Both verifier layers](../../crates/ferreth-compiler/src/rv64/verify.rs) ·
  [Literal witnesses](../../crates/ferreth-compiler/src/compiler/symbolic/tests/words.rs)

## Cancun contract

Pinned EELS at `d15ecf40062fcfe20d23b7b5ff1c078bcbe251c3` defines
PUSH32 as `0x7f` and specializes `push_n` to 32 bytes. The implementation
charges 3, reads from PC + 1 with right-zero padding, interprets the
result as big endian, pushes one word and advances PC by 33 on success.
For example, bytecode `7fab` pushes `0xab << 248` and completes at EOF
with sufficient budget. Opcode-like immediate bytes remain part of the
constant. EELS charges before checking the 1,024-word stack limit.
Its exceptional-halt handler settles gas to zero. These are source
observations. RF-005 experimentally confirms padding for PUSH1 and
records the Ferreth decoder witness for a truncated PUSH32. The
existing Phase 4 REVM evidence covers funded PUSH32 arithmetic specimens
with complete immediates. The Giant Word probes now cover truncation,
explicit STOP and simultaneous faults with raw REVM and EELS diagnostics.
[RF-034](../research/giant-word.md#rf-034--cancun-push32-frame-behavior-observed)
[Pinned reference recipe](../../research/eels-cancun/README.md) ·
[RF-005](../research/ferreth-evm-conformance.md#rf-005--truncated-push-immediates-are-zero-padded) ·
[Cancun PUSH source](https://ethereum.github.io/execution-specs/src/ethereum/forks/cancun/vm/instructions/stack.py.html#push-n) ·
[Cancun padded reads](https://ethereum.github.io/execution-specs/src/ethereum/forks/cancun/vm/memory.py.html#buffer-read)

Apply ADR-002's Ferreth-specific contract to the new fragment. OOG
publishes code 3 before any stack write, even at full depth. Funded
overflow publishes code 1 after debit, with the stack and pointer intact.
Both publish zero settled remaining gas and gross gas used equal to
the supplied budget. Normal completion publishes code 0, the full
stack and unused gas. Use equivalent bytes, seeds and budgets with the
locked direct Cancun REVM frame helper. Preserve reference diagnostics
and document any settlement or precedence discrepancy under the
conformance policy. Inspect EELS and REVM terminal PCs as diagnostics,
especially when a truncated PUSH advances beyond the input length.
[ADR-002](../adr/002-cancun-evm-gas-metering.md) ·
[Direct REVM helper](../../crates/ferreth-conformance/tests/support/revm_frame.rs)

## Research before implementation

The research checkpoint reproduced the baseline, ran the reference and
materialization probes, and measured adjacent repeated and mixed fixture
bounds. It proposes the fixed 11-word per limb sequence, a 62-word
fragment and independent reconstruction from final words against the
right-padded bytecode. The maintainer approved this design with a focused
implementation gate. Canonical capacity remains a milestone acceptance gate.
[Implementation checkpoint](#implementation-checkpoint) ·
[Research checkpoint](../research/giant-word.md) ·
[Reproduction and captures](../../research/giant-word/README.md)

The following research requirements governed the completed checkpoint
and document what its replay covers.

- Confirm the exact Cancun PUSH32 behavior using the locked direct REVM
  frame helper (`revm` 43.0.3, `revm-interpreter` 43.0.2) and targeted checks
  with [pinned EELS Cancun](../../research/eels-cancun/README.md). Record raw
  results for full and truncated immediates, zero/partial/exact budgets,
  full-stack overflow and simultaneous faults. Distinguish raw diagnostics
  from settled frame gas and Ferreth's charge-first contract.
- Which RV64 constant-materialization approach produces arbitrary 64-bit
  limb values correctly within the existing register, assembler and
  execution constraints? Measure representative and worst-case constants
  and repeated and mixed programs. Compare image bytes, executed RV64
  instructions, scratch-register needs, memory effects, transfer ranges
  and how independently the resulting image can be verified. Determine
  what independent checks can prove for each representation and which
  corruption controls exercise that evidence. Record reproducible results
  and seek maintainer review before choosing the lowering and verifier
  design.
- Determine the first rejected and last accepted repeated and mixed images
  for EOF and STOP. Check the 1,048,572-byte code reservation, conditional
  branch and JAL reach, assembler label limits and executor step bound.
  Distinguish static image capacity from funded execution and early OOG.
  Record any design implications for maintainer review.

### Candidate materialization strategies

| Candidate | Why evaluate it | What the evidence must establish |
| --- | --- | --- |
| Explicit fixed-length RV64I arithmetic per limb | A baseline can use one initial unsigned 9-bit chunk and five 11-bit chunks, each appended with `slli` and a nonnegative `addi`. At 11 instructions per limb this gives fixed transfer indices and permits independent evaluation of the emitted words modulo 2^64. | Prove the expansion for all 64 bits with one scratch register, verify the width and destination registers, and measure the 44 materialization words per PUSH32 before selecting this cost. |
| Explicit variable-length RV64I or pinned asm-rs `li` | Variable size can reduce words for sparse or short values. Signed low chunks, `lui`, `addi`, `addiw` and `slli` are available RV64I mechanisms. The pinned `li` has a recursive 64-bit expansion and needs the regression below. | Verify bit-pattern parsing and actual expansion for the toolchain. Prove block length and transfer sites independently of assembler declarations. Check legal operations, register effects and evaluated values. Run positive sign-extension edges before relying on the pseudo-op. |
| PC-relative read-only literal words | Compare potential reductions in executed instructions with 32 constant bytes per PUSH32, alignment and load costs. | A pool requires a way to distinguish nonexecutable bytes from scanned instruction regions, verify address and data independently, prevent fallthrough, and account for image footprint and the current step bound. Confirm assembler relocation/directive support before considering a layout change. This approach needs separate architectural review. |

Compare these in isolated experiments using the pinned assembler and
executor on zero, all ones, asymmetric limbs, signed 12-bit and 32-bit
rounding boundaries, bit 63, and seeded arbitrary bit patterns. Record
source, exact emitted words and independent assembly/decoding/runtime
observations. Measure number of encoded words and executed instructions,
scratch registers, guest memory accesses, transfer distances and how
many representative PUSH32 fragments fit with EOF and STOP. Use the
explicit fixed-width sequence as a measurement baseline. Choose the
production representation with the maintainer after the correctness and
capacity results and verifier design are available. Keep the same
production composer, metering, publisher and executor entry points.
[RV64I sign-extension and shift rules](https://docs.riscv.org/reference/isa/v20260120/unpriv/rv64.html)

### RF-033 — Pinned RV64 li sign-extension edge

Reproduced in rvemu and by independent evaluation of the emitted words.
The original source derivation follows. In the local Cargo
registry for `asm-rs 0.2.0`, `src/riscv.rs` handles signed 32-bit
`li` with rounded `LUI` plus `ADDI`. The recursive `emit_li_rv64`
helper repeats the same signed-32-bit base case. For the positive limb
`0x0000_0000_7fff_f800`, the direct path computes an upper field
`0x80000` and low immediate −2048. RV64 `LUI` sign-extends its
32-bit result and `ADDI` adds a signed 12-bit operand without truncating
to 32 bits. The predicted register value is
`0xffff_ffff_7fff_f800`. The expected limb is
`0x0000_0000_7fff_f800`. This calculation does not establish what
the full assembler and runtime do or which other constants are affected.

Required future regression: assemble and step the exact limb above and
its neighbors `0x7fff_f7ff`, `0x7fff_f801`, `0x7fff_ffff` and
`0x8000_0000` in RV64 mode, then exercise the selected lowering through
canonical PUSH32 with the edge value in each limb and direct Cancun
REVM parity. Capture the source, words and register value and check
recursive expansion boundaries too. If the candidate fails, compare a
reviewed explicit sequence that avoids the 32-bit rounding issue.
Assembler changes, dependence on a new version, and changes to the
guest image or verifier layout require maintainer review. The approved
fixed-width lowering avoids the pseudo-op.
[RF-033 reproduction and recursive witness](../research/giant-word.md#rf-033--pinned-rv64-li-sign-extension-edge-reproduced)
[Pinned compiler dependency](../../crates/ferreth-compiler/Cargo.toml) ·
[RV64I behavior](https://docs.riscv.org/reference/isa/v20260120/unpriv/rv64.html)

### Capacity and layout constraints

The existing executable reservation is 1,048,572 bytes between
`ENTRY_PC` and the reserved exit sentinel. Base instructions are four
bytes. Forward conditional branches reach +4,092 and JAL +1,048,572
at word-aligned destinations. The assembler convention caps labels
at 100,000. Canonical execution uses `machine_code.len() / 4` as a
shared instruction budget across body and publisher. Keep the existing
1,024-slot ABI and separate image capacity from what a given gas
budget and initial depth can execute. Report static bytes, label
counts, forward and backward transfers where applicable, executed
body/publisher/total counts and adjacent typed failures. Probe both
repeated PUSH32 and deterministic mixed frames at EOF and with STOP.
At maximum fitting sizes, exercise early OOG, funded 1,024 pushes
followed by overflow, and successful bounded execution using POP
or arithmetic to maintain depth. Any need to change reservation,
step limit, labels/relocation policy or code/data layout goes back
to the maintainer. The isolated fixed-width fixture fit 4,227 repeated
pushes or 1,048 balanced mixed cycles, both at EOF and STOP. Each adjacent
fixture failed its first OOG relocation. The canonical compiler must
reproduce the expectations after approval.
[RF-035 candidate evidence and estimates](../research/giant-word.md#measured-candidate-capacity-and-canonical-estimates) ·
[Existing accepted bounds](../../research/ghost-of-ro/README.md#capacity-evidence) ·
[Memory layout](../../crates/ferreth-compiler/src/rv64/memory.rs) ·
[Execution bound](../../crates/ferreth-compiler/src/orchestrator.rs)

## Original TDD and milestone validation matrix

| Increment | Behaviors to specify and verify |
| --- | --- |
| Admission and decoding | Admit decoded opcode `0x7f` through canonical compilation and execution. Preserve opcode, offsets, big-endian interpretation and first STOP behavior. Cover all truncation lengths (0–31 supplied bytes), including opcode-like immediate bytes. Right-pad the immediate with zero bytes and complete normally at EOF when funded. Cover full PUSH32 followed by STOP and dead bytes, and adjacent instructions at the correct offsets. |
| Metering and stack boundary | Check sufficiency with an unsigned comparison and debit the guest-owned fixed cost of 3 before checking stack capacity. Exercise gas 0, 1, 2, 3 and 4, high-bit budgets and `u64::MAX`, and initial depths 0, 1,023 and 1,024. At full depth with insufficient gas, publish OOG (code 3). At full depth with sufficient gas, publish overflow (code 1). Both settle to zero remaining gas. Observe the live debit before the overflow publisher through stepped execution. Preserve successful prefix state in failing mixed frames. |
| Materialization and exact writes | Use the reviewed approach to push arbitrary U256 values, including zero, all ones, sign/limb boundaries and distinct asymmetric limbs. Check offsets 0, 8, 16 and 24 for the four little-endian limbs, least significant first. Advance `s1` by exactly 32 on success. Step execution to verify untouched lower words, inactive slots, guards and preserved ABI registers. On failure require unchanged stack bytes and pointer, with only the contract's gas and terminal metadata effects. |
| Composition and independent verification | Extend symbolic fragments and declared-transfer verification and independently check final machine words, stack effects and transfers under the approved representation. Cover normal, overflow and OOG paths, including distant publishers and mixed role combinations. Add corruption controls for materialization or data, store offsets, stack update and guard/transfer behavior as applicable. Include matching corrupted declarations so the independent check exercises the final image. Preserve existing verifier coverage and opcode images. |
| Frame and limit validation | Compare equivalent direct Cancun REVM frames for successful and exceptional cases. Check the complete successful stack, termination and settled gas. Assert Ferreth exception codes and failure invariants. Exercise repeated PUSH32 and mixed PUSH1/POP/DUP1/ADD/SUB/GAS frames with STOP and EOF. Measure bytes, body/publisher/total dynamic instructions, accepted capacity and adjacent rejection reasons. Document relocation and step limits. |
| Complete GREEN | Bring the original full-width interleaving, seven directed and 500 randomized programs from controlled RED to GREEN without changing the specimens or assertions. Require 508 executed, 508 successful REVM checks, 508 successful canonical executions with full frame parity, zero admission rejections and zero unexpected failures. Run the unfiltered workspace suite, 63-specimen comparator, original portable corpus, independent verifier and corruption controls, canonical and historical capacity probes and benchmark comparisons. Add PUSH32 observations without replacing frozen expectations. |

The research and maintainer design review are complete. The implementation
checkpoint covers the coherent canonical increment, focused directed tests,
both verification layers, the 508 original specimens, the unfiltered
workspace, and frozen observations. Capacity, benchmark comparisons and
historical replay belong to milestone acceptance.

### Implementation checkpoint

The maintainer approved admission, the fixed 62-word lowering and both
verifier layers as one increment under
[ADR-001](../adr/001-evm-guest-state-abi.md) and
[ADR-002](../adr/002-cancun-evm-gas-metering.md). The 508 migrated frames
and 63 frozen rows retain their original inputs and assertions.
Comprehensive capacity, benchmark comparison and historical replay
belong to subsequent milestone acceptance.

The focused RED run on `ad7cbad` used only test changes and preceded
production edits.

```sh
cargo test --frozen -p ferreth-compiler -p ferreth-conformance --lib \
  --test rv64_execution --test push32_boundaries --no-fail-fast -- --test-threads=1
```

Exit 101. The stepped compiler test and four directed frame tests hit
`UnsupportedInstruction { opcode: 127, offset: 0 }` on their first
PUSH32 attempt. The converted frontend witness passed its decoder
assertions and hit the same error at offset 2. The other 115 tests
passed and three were ignored. The raw log is at
`target/giant-word/implementation-red.log`.

The implemented fragment follows the approved 62-word layout and ADR-002
gas ordering. The emitter receives the decoded value. The compiler builds
the verifier descriptor separately from the admitted byte offset and
right-padded input. The declaration scan checks transfers, and the
independent layer checks exact charge, guard, shift, add, store, pointer
and transfer words and compares each reconstructed limb with its expected
bytes. The existing composer, executor and publishers serve all opcodes.
The production delta is 159 added lines across three files, including
formatting. The implementation follows the approved technical design.
The original PUSH1 assembly and machine image hashes matched in the
frozen-observation gate.

#### GREEN on the unstaged implementation

| Command | Observed result |
| --- | --- |
| `cargo test --frozen -p ferreth-compiler --lib push32 -- --test-threads=1` | 5 passed. Stepped guest checks, admission checks, the raw-word witness and both verifier layers passed. Wrong transfers failed with stale declarations and again at the independent layer with matching declarations. |
| `cargo test --frozen -p ferreth-conformance --test push32_boundaries -- --test-threads=1` | 4 passed. Covers 32 truncation lengths, the six RF-033 constants in each limb, gas and depth, mixed execution and successful prefixes before exceptions. |
| `cargo test --frozen -p ferreth-conformance --test push32_conformance -- --nocapture --test-threads=1` | All 508 unique IDs matched complete direct Cancun REVM frames. Zero admission rejections and zero unexpected outcomes. The original test source and assertions are unchanged. |
| `cargo test --frozen --workspace --no-fail-fast` | 294 passed, zero failed, five existing opt-in tests ignored and zero filtered. The three migrated PUSH32 tests ran. |
| `python3 research/ghost-of-ro/compare.py` | 63 expected, 63 actual, zero differences. Runs the workspace's opt-in identity capture separately. |
| `cargo fmt --all -- --check`, `cargo clippy --frozen --workspace --all-targets -- -D warnings`, `git diff --check` | Passed. |

Logs are under `target/giant-word/implementation-*.log`. RF-033 and RF-034
have canonical regressions in
[directed frames](../../crates/ferreth-conformance/tests/push32_boundaries.rs)
and [stepped and corrupted images](../../crates/ferreth-compiler/src/compiler/symbolic/tests/push32.rs).
The four workspace capacity ignores, RF-035 canonical adjacency,
benchmark comparisons and historical replays are pending at the
milestone acceptance checkpoint. Maintainer review of the unstaged
implementation comes next.

### Original corpus and additional directed cases

The exact programs and directed stack expectations live in
`push32_conformance`. RF-032 records their provenance and the full-width
and directed expectations. All starts are empty and terminate at EOF.
Every push serializes as `0x7f` plus 32 big-endian bytes. The target uses
`used = 3 * non_STOP_op_count` and `budget = used + 8`. REVM checks
normal STOP-classified completion and gas before the Ferreth comparison.
All three batch assertions already require GREEN parity. The random
generator starts at `0x1234_5678_9abc_def0` with continuous state.
Each U256 uses four xorshift64 draws (left 13, right 7, left 17) in
most-significant-limb-first order. Each scheduling draw consumes
one U256 and takes its low limb. Preserve the operation count, draw
order, depth short-circuit and scheduled first two operations.
Keep all 500 IDs and the observed composition of 2,698 ADD and
2,812 SUB. Execute the same three tests on the implemented compiler
with the same reference, inputs and assertions, then remove the three
exact exclusions when each batch passes. The 508-case parity is a
requirement even if focused PUSH32 tests already pass.
[Exact program source](../../crates/ferreth-conformance/tests/push32_conformance.rs) ·
[RF-032 corpus contract](../research/ghost-of-ro.md#authorized-push32-red-inventory)

Add separate directed cases for behaviors outside this funded
arithmetic corpus.

| Boundary | Proposed input and expected checks |
| --- | --- |
| Encoding and EOF/STOP | Full zero, max and asymmetric limbs. Cover 0–31 supplied immediate bytes with right-zero padding and opcode-like bytes such as `00`, `7f` and `80`. Exercise EOF, explicit STOP after 32 bytes, unreachable trailing bytes and offsets after adjacent PUSH32, as well as a PUSH32 following PUSH1, POP, DUP1, ADD, SUB and GAS with valid seeds. |
| Gas and depth | Cross budgets 0–4 with depths 0, 1,023 and 1,024, and include high-bit budgets and `u64::MAX`. At full depth, budget 2 yields OOG and 3 yields overflow. At 1,023, a funded PUSH32 makes depth 1,024. A second PUSH32 with remaining budget 2 or 3 distinguishes the two faults after a successful prefix. Assert the full seeded allocation, stack guards, reserved registers, debit timing, pointer and settled publication. |
| Mixed operations | Carry and borrow across each 64-bit boundary, all-ones wraparound, top-first SUB, DUP1 of a nonuniform word, POP followed by slot reuse, and GAS before and after PUSH32 checking the post-charge value. Include all publisher-role combinations relevant to PUSH32 and both termination modes. |
| Source and image | Compile and reassemble exact source and compare bytes and publisher PCs. Compare results returned by the compiler and execution APIs. Preserve independent literal words for selected values. Mutate materialization (or literal payload), store offsets, pointer advance, charge and control-transfer destinations. For transfer controls, include corrupted declarations that agree with a wrong image so the independent verifier rejects it. |
| Static capacity | Record last accepted and first rejected repeated and mixed programs and the actual causes. Include constants with the smallest and largest layouts if the selected representation varies by value. Preserve the accepted seven-opcode capacity contracts. |

## Existing rejection assertions

The Ghost of RO offset-2 admission witness now runs as
`ferreth-compiler/tests/rv64_execution.rs::decoder_preserves_wide_immediates_through_canonical_execution`.
It retains the detailed decode, projection and first STOP assertions and
executes the same bytes with exact stack and gas expectations. The decoder's
truncated wide-immediate vector and the disassembler's truncated PUSH32
display check still run.

Keep the `rv64_push1_program` complete/truncated PUSH2 rejection and the
symbolic compiler's unsupported-width and decoded-order controls. Include
boundary coverage for unsupported widths and PUSH0 in the new admission
checks. The release candidate requires explicit maintainer acceptance after
the [complete release gate](ghost-of-ro.md#capacity-benchmarks-and-release).

## v0.2.0 release candidate

Human-reviewed checklist for **The Metered Machine**.

Ghost of RO is integrated in the Giant Word base. The maintainer accepted
the PUSH32 implementation and authorized release preparation. The release
record tracks the canonical capacity regression, validation and remaining
review steps. The production-path opt-in confirmed the RF-035 predictions
at EOF and STOP. [Release acceptance record](../releases/v0.2.0-acceptance.md)

- Confirm explicit Ghost of RO closure acceptance and integration into
  `main`. Base The Giant Word on the integrated revision. Obtain
  maintainer acceptance of PUSH32 implementation, independent verifier,
  evidence and measured boundaries before release preparation.
- Require all three previously RED tests to pass with 508/508 direct Cancun
  REVM checks and complete matching Ferreth frames. Remove the obsolete
  GREEN exclusions after that evidence. List the exact final workspace
  inventory by target and test name, including doctests, every opt-in
  ignore and its separate outcome. Explain changes from the Phase 4C
  inventory. Run `cargo test --frozen --workspace --no-fail-fast` and
  the focused Cancun and guest ABI suites. Compare successful full
  stacks and settled gas as well as exceptional termination, gas and
  Ferreth-specific diagnostic codes.
- Exercise both canonical verifier layers and their existing and new
  corruption controls. Run all three canonical capacity probes and the
  live historical linking capacity probe, 26 ordinary linking tests
  at the retirement baseline, and the new PUSH32 repeated and mixed
  measurements. Record accepted bounds, neighboring rejection classes
  and execution budgets. Carry forward or replay the detached history
  under the documented [Phase 5 evidence policy](ghost-of-ro.md#phase-5--close-the-tomb).
- Rebuild with a fresh Cargo target directory using the recorded
  toolchain and frozen lock. Run formatting, frozen all-target Clippy
  with warnings denied, compile-only test builds, compiler Rustdoc with
  warnings denied and Git whitespace checks. Capture exact commands,
  environment, results and exit statuses.
- Compare all 63 original seven-opcode specimens with zero differences.
  Run the portable ADR-002 corpus and both complete deterministic
  benchmark comparisons, retaining the guest byte identity check.
  Document benchmark context and distinguish RV64 instruction counts
  from gas. Keep the original frozen artifacts immutable. If PUSH32
  merits new benchmark or regression data, capture separately versioned
  evidence with input, seed, revision, toolchain and measurement provenance.
  [Original baseline and benchmark commands](../../research/ghost-of-ro/README.md)
- Smoke-test CLI GAS, PUSH32, OOG, malformed hex, retained isolated
  execution, static decoding and retired PUSH1 translation. Check all
  eight admitted opcodes and remaining unsupported widths in the root
  and compiler READMEs, Rustdoc and CLI/decode/benchmark runbooks.
  Explain compatibility breaks and migration commands for ProgramRunner
  and the raw artifact API. Check ADR implementation status and the
  release notes or existing changelog for consistency.
- Review version-only changes to `ferreth-compiler` and
  `ferreth-conformance` from 0.1.0 to 0.2.0, their corresponding
  workspace lock entries and any explicit local path version constraints.
  Keep `revm-frame`, `ferreth-linking-spike` and EELS research metadata
  at their recorded versions. Review package publishing settings,
  dependency pins and release notes with the maintainer.
- Record the exact clean candidate commit and tree, verify clean worktree
  and index, and request human release review. With authorization,
  integrate from the updated `main` using a reviewed fast-forward where
  ancestry permits. Review and validate any non-fast-forward integration
  candidate as its own revision. Confirm and validate the exact
  integrated release revision. After explicit release approval, check
  that `v0.2.0` is unused and create an annotated tag at that revision,
  for example `git tag -a v0.2.0 <approved-sha> -m "Ferreth v0.2.0 — The Metered Machine"`.
  Verify the tag's peeled commit and report it for maintainer review.
  Publishing or pushing requires separate authorization.

Deferred research includes PUSH0 and PUSH2–PUSH31, JUMP and CALL,
dynamic control flow, EVM memory/storage expansion, ZisK or other zkVM
integration and formal-verification implementation. ADR-003 / The Dragon
follows v0.2.0. The release gate covers the accepted eight-opcode Cancun
subset and the stated experimental boundaries.
