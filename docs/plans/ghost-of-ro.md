# The Ghost of RO retirement plan

The maintainer approved Option B, architectural retirement. Phases 0–1 are
committed at `a643190`, and the maintainer has reviewed the three new compiler
integration witnesses with no blocking issues. The November 27 decision makes
PUSH32 a v0.2.0 requirement and supersedes archival replay as the disposition
for historical executable arithmetic programs. The [November 26 handoff](../bitacora/2026-11-26.md)
retains the earlier seven-opcode release plan and the Phase 0–1 observations.
The maintainer accepted Phase 2 on November 27 after code review and manual
RED, frozen identity and GREEN replays. Phase 2 is committed at `3cf20e7`.
The maintainer approved the Phase 3A disposition and accepted Phase 3B
after reviewing the source and tests. The agent ran the Phase 3B fault
controls and validation gates. Phase 3C proceeds in separately authorized
increments.
[Phase 2 acceptance and manual replay](../bitacora/2026-11-27.md#maintainer-acceptance-and-manual-replay)
· [Phase 3B acceptance](../bitacora/2026-11-27.md#phase-3b-maintainer-acceptance)

Review each increment against [ADR-001](../adr/001-evm-guest-state-abi.md),
[ADR-002](../adr/002-cancun-evm-gas-metering.md) and the
[RF-032 migration matrix](../research/ghost-of-ro.md#phase-2-migration-matrix).
The 63-specimen baseline is immutable. Assembly, machine image, publisher,
frame and instruction-count observations must stay identical. Preserve the
original seven-opcode ADR-002 corpus, independent verifier and benchmark data
as evidence for their measured scope.

| Increment | Dependencies and work | Acceptance and stop conditions |
| --- | --- | --- |
| Phase 0 — The Last Photograph | Completed. Freeze compiler, runtime, benchmark and capacity observations before migration. | Read-only capture reproduces all 63 specimens. The negative control detects an altered expectation by specimen and field. |
| Phase 1 — Preserve the Evidence | Completed. Inventory ProgramRunner and add canonical sample, directed, seeded randomized and decoder/admission witnesses. | Original tests remain at this checkpoint. Reference inputs agree, the common gate passes and both verifiers are intact. |
| Phase 2 — Kill the Ghost | Accepted. Historical programs migrated to canonical bytecode tests. ProgramRunner, host parity plumbing and obsolete host assertions retired. | All seven migration rows reviewed. The maintainer replayed the controlled RED, frozen identity and temporary GREEN gates. The criteria below record the accepted scope. |
| Phase 3 — Bury the Old Linkers | Phase 3A disposition approved, Phase 3B witnesses accepted, and Phase 3C.1 accepted. [Phase 3C.2 retirement](#phase-3c--bury-the-old-linkers) is ready for review. | Preserve LF-026 and LF-027 witnesses, leaf fingerprints, independent transfer and corruption checks, reassembly and split metrics. Run both test gates, research linking tests and canonical capacity probes. Stop if an oracle becomes self-referential or verifier checks weaken. |
| Phase 4 — Remove the Artifacts | Phase 3 and review. Migrate the five historical unlinked generators' consumers and retire the two carriers. Preserve raw sentinel/layout/ABI checks through canonical execution, ADD/SUB standalone translation and historical research replay. Retire historical unlinked PUSH1 translation. | Preserve live canonical interfaces and independent consumers. Review reproducibility of research replay and the scoped CLI change. Run both test gates, capacity, identity and benchmarks. Stop if replay requires a dependency, workspace, ABI or interface redesign. |
| Phase 5 — Close the Tomb | Phase 4 and review. Audit the removals and reconcile the migration matrix, active documentation, compatibility notes and validation evidence. Carry the mandatory historical capacity gate and current research crate versions into release validation. | One supported EVM execution architecture, zero frozen differences, unchanged benchmark metrics and corruption controls, canonical capacity passes and the same controlled PUSH32 RED inventory. Ghost of RO acceptance hands off to The Giant Word. |
| The Giant Word — PUSH32 | Phase 5 and maintainer review. Research constant materialization and independent verifier design, obtain approval and implement canonical PUSH32 after its behavioral requirements are established. | All migrated specimens and new PUSH32 tests GREEN in the ordinary full workspace suite. Preserve the 63-specimen identity and pass the complete release gate. [Preliminary TDD plan](giant-word.md) |

## Phase 2 acceptance criteria

- No live `ProgramRunner` callers or implementation. Review source, tests,
  research consumers and active documentation before and after removal.
  Retire host error strings, empty-result refusal and obsolete host
  POP/DUP1/GAS refusal. Preserve canonical exceptions and empty completion.
- Preserve the original supported bytes and exact decoder assertions.
  Keep the Phase 1 sample, ten directed and 500 seeded frames GREEN, along
  with independent `Rv64Runner` parity, metrics and benchmarks.
- Install all 508 migrated PUSH32 specimens in the dedicated conformance
  target. Preserve the exact interleaved program, all seven directed cases
  and expectations, and all 500 original generator outputs. The same
  serialized bytecode, initial stack and gas limit go to RC and direct
  Cancun REVM. Run every reference check and reach canonical admission for
  every specimen. Accumulate outcomes through the full batch and require
  complete successful frame parity. [Specimens and generator contract](../research/ghost-of-ro.md#authorized-push32-red-inventory)
- Compile every target and require the GREEN gate to pass. Separately,
  require the RED gate to report all five counters and intentionally fail
  with exactly 508 typed canonical PUSH32 admission rejections at offset 0.
- Require zero differences over the 63 immutable specimens and exact
  deterministic benchmark parity. This phase preserves canonical production
  behavior, both verifier layers and the independent arithmetic leaves.

## Phase 3 human checkpoint

- Confirm the accepted Phase 2 baseline and agree on the review split for
  preserving tests and retiring linkers. The scope is the two historical
  whole-program oracles, `compile_evm_bytecode_legacy` and
  `compile_push1_program_legacy`, and the singleton oracles
  `link_guest_add` and `link_guest_sub` with their shared
  `link_guest_arithmetic` implementation. Unlinked generator retirement
  remains in Phase 4. [Historical oracle inventory](../../research/guest-linking/phase-2.5-final-cleanup.md#5-test-oracle-disposition)
- Review a disposition for every legacy assertion. Identify the independent
  expected value or source of evidence, the replacement witness, and the
  deliberate fault it should catch. Cover LF-026 distant overflow and LF-027
  signed transfers, leaf words and fingerprints, reassembly, publisher
  roles and split metrics, and corrupted images whose declarations agree
  with the corruption. Preserve both verifier layers.
  [Phase 3 handoff](../bitacora/2026-11-26.md#phase-3--bury-the-old-linkers)
- Phase 3B has been accepted with no blocking findings. Its agent-executed
  baseline is 301 passed, 0 failed, 5 ignored and 3 intentional GREEN
  exclusions, with all 508 controlled RED specimens accounted for. All
  63 frozen specimens were identical, both benchmark reports matched
  exactly and all four capacity probes passed.
  [Phase 3B validation](../bitacora/2026-11-27.md#phase-3b-validation)

## Phase 3C — Bury the Old Linkers

The maintainer accepted Phase 3C.1 at `d057810`. Phase 3C.2 retires the
singleton patch linkers and is ready for maintainer review. The singleton
test retains exact image size, publisher PCs, and adapter source/image
equality. The accepted Phase 3B witnesses cover the wrapper and leaf words,
publisher roles, reassembly, and execution counts. Phase 3C.3 retires obsolete
verifier layouts, and Phase 3C.4 runs the full acceptance gate.
[Replacement assertions](../bitacora/2026-11-27.md#phase-3b-replacement-assertions)
· [Remaining dependencies](../bitacora/2026-11-27.md#remaining-legacy-dependencies-and-limits)

- Retire the whole-program and singleton patch linkers, their legacy-only
  helpers and verifier layouts once their last callers are accounted for.
  Keep the canonical assertions in tests that also call a legacy oracle.
  Preserve the assembler replay of the historical boundary and signed-jump
  defects, including the numeric ceiling evidence in the stack capacity
  lane. Keep unlinked generators and carriers for Phase 4.
- Audit remaining references across compiler tests and research. Keep both
  canonical verifier layers, independent word expectations, executed
  overflow paths, runtime invariants, split metrics and source/image checks.
- Repeat the approved GREEN and controlled RED gates, frozen identity,
  both benchmark comparisons, the linking research tests and all canonical
  and historical capacity probes. Report the actual test inventory after
  removal and stop for maintainer review. [Capacity, benchmarks and release](#capacity-benchmarks-and-release)

## Validation after the Phase 2 tests land

These commands implement the approved gate policy for the
`push32_conformance` target and its three intentional failures.

### GREEN regression gate

```sh
cargo fmt --all -- --check
cargo clippy --frozen --workspace --all-targets -- -D warnings
cargo test --frozen --workspace --no-run
cargo test --frozen --workspace -- --list
cargo test --frozen --workspace -- --list --exact \
  --skip push32_migrated_full_width \
  --skip push32_migrated_directed \
  --skip push32_migrated_random
cargo test --frozen --workspace --no-fail-fast -- --exact \
  --skip push32_migrated_full_width \
  --skip push32_migrated_directed \
  --skip push32_migrated_random
cargo test --frozen -p ferreth-conformance --test adr002_frame_gas
cargo test --frozen -p ferreth-conformance --test rc_revm_conformance
python3 research/ghost-of-ro/compare.py
git diff --check
```

Before accepting the GREEN run, compare the unfiltered and filtered
listings by target and exact test name. Require exactly the three named
entries from `ferreth-conformance`'s `push32_conformance` target to
disappear. The remaining inventory must match, including tests in other
targets and doctests. Existing opt-in capture and capacity probes still run
through their separate commands. Run focused compiler `rv64_execution`,
`rv64_dup1` and `rv64_frame_gas` and conformance `rv64_execution` targets in
Phase 2 when isolating regressions. Keep verifier and corruption tests active.

### Controlled RED gate

```sh
cargo test --frozen -p ferreth-conformance --test push32_conformance -- --nocapture --test-threads=1
```

Require an intentionally failing target with the three named test
failures. Aggregate each batch's report and verify the totals across all
three tests.

| Counter | Controlled RED total |
| --- | ---: |
| Total specimens executed | 508 |
| Successful REVM reference checks | 508 |
| Successful canonical executions | 0 |
| Typed expected PUSH32 admission rejections at offset 0 | 508 |
| Unexpected failures | 0 |

A specimen counts as executed after its reference check and canonical
admission attempt both run. Each expected rejection must match
`OrchestratorError::Compile(CompileError::UnsupportedInstruction {
opcode: 0x7f, offset: 0 })`. Check the per-specimen diagnostics and batch
counts. Compilation errors, missing or duplicate cases, wrong offsets,
reference failures and any premature canonical success block the
increment. [Accumulation and reporting](../research/ghost-of-ro.md#authorized-push32-red-inventory)

The ordinary unfiltered workspace suite is expected to be RED through
Phases 2–5. The Giant Word must make the same assertions pass in the
unfiltered suite. Its [rejection transition](giant-word.md#existing-rejection-assertions)
preserves the decoder checks and rejection coverage for unsupported widths.

### Capacity, benchmarks and release

Run both benchmark commands at each retirement increment and compare the
deterministic fields and complete JSON against the
[frozen benchmark evidence](../../research/ghost-of-ro/README.md#benchmark-evidence).
Run the three canonical capacity probes in Phases 3–5 and at release.
The historical capacity probe remains mandatory at release. Research
crates retain their current versions.

```sh
cargo run --frozen -p ferreth-conformance -- bench --op ALL --cases 1000 --seed 42 --format json
cargo run --frozen -p ferreth-conformance -- bench guest --format json
cargo test --frozen -p ferreth-compiler --lib capacity -- --ignored --nocapture --test-threads=1
cargo test --frozen -p ferreth-linking-spike --test capacity_probe -- --ignored --nocapture --test-threads=1
```

For **Ferreth v0.2.0 — The Metered Machine**, require complete RO retirement
and eight supported Cancun opcodes (STOP, PUSH1, POP, DUP1, ADD, SUB, GAS
and PUSH32). Repeat the GREEN checks with the following unfiltered
workspace run in place of the temporary selection checks and filtered run.
Validate canonical and historical capacity, benchmarks, PUSH32 boundaries,
both verifiers and corruption controls on the release candidate.
Smoke-test normal GAS and PUSH32, OOG, malformed hex, retained isolated
execution and retired translation. Record the revision, all 63 identity
matches, conformance results and compatibility changes for explicit
maintainer acceptance.

```sh
cargo test --frozen --workspace --no-fail-fast
RUSTDOCFLAGS='-D warnings' cargo doc --frozen -p ferreth-compiler --no-deps
```

PUSH0, PUSH2–PUSH31, dynamic control flow, ZisK and unrelated
architectural changes stay outside v0.2.0. ADR-003 / The Dragon follows
v0.2.0.
