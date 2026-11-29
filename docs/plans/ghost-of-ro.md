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
controls and validation gates. The three Phase 3C retirement increments
were accepted individually. On November 27 the maintainer accepted
Phase 3 after the agent's Phase 3C.4 validation handoff. The maintainer
accepted the Phase 4A audit and Phase 4B preservation and authorized Phase 4C
artifact retirement. The maintainer completed the Phase 4C review and
committed it at `e2477be1c18b1f3218dd6a9311ae21f5ffe658f5`. The maintainer
authorized Phase 5. Its audit and fresh gate are pending maintainer review.
[Phase 5 closure evidence](../../research/ghost-of-ro/phase-5.md)
[Phase 2 acceptance and manual replay](../bitacora/2026-11-27.md#maintainer-acceptance-and-manual-replay)
· [Phase 3B acceptance](../bitacora/2026-11-27.md#phase-3b-maintainer-acceptance)
· [Final Phase 3 acceptance](../bitacora/2026-11-27.md#phase-3-maintainer-acceptance)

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
| Phase 3 — Bury the Old Linkers | Accepted by the maintainer at the validated revision `e1d6379`. [Phase 3C.4 evidence](../bitacora/2026-11-27.md#phase-3c4-acceptance-gate) | Preserve LF-026 and LF-027 witnesses, leaf fingerprints, independent transfer and corruption checks, reassembly and split metrics. Run both test gates, research linking tests and all four capacity probes. Stop if an oracle becomes self-referential or verifier checks weaken. |
| Phase 4 — Remove the Artifacts | 4A audit and 4B preservation accepted. 4C reviewed and committed. [Agent-executed candidate evidence](../../research/ghost-of-ro/phase-4c.md) | Both test gates, exact inventory accounting, both pinned replays, capacity, identity and benchmarks met their recorded contracts. The scoped CLI and API changes are documented. |
| Phase 5 — Close the Tomb | Phase 4 and review. Audit the removals and reconcile the migration matrix, active documentation, compatibility notes and validation evidence. Carry the mandatory historical capacity gate and current research crate versions into release validation. | One supported EVM execution architecture, zero frozen differences, unchanged benchmark metrics and corruption controls, canonical capacity passes and the same controlled PUSH32 RED inventory. Ghost of RO acceptance hands off to The Giant Word. |
| The Giant Word — PUSH32 | Phase 5 and maintainer review. Research constant materialization and independent verifier design, obtain approval and implement canonical PUSH32 after its behavioral requirements are established. | All migrated specimens and new PUSH32 tests GREEN in the ordinary full workspace suite. Preserve the 63-specimen identity and pass the complete release gate. [TDD plan](giant-word.md) |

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

The maintainer accepted whole-program linker retirement at
`d0578109a7c2b8a6d552ec1e207e7e7eea71764d`, singleton linker retirement at
`d0567e2fc8dbc89bb6c8d6abd5ba754931e70a45` and obsolete verifier layout
retirement at `4834c19a7c67c048daec4c1673475835f0159e78`. Phase 3C.4 is
agent-executed validation and documentation at the formatting follow-up
`e1d6379dd7ab40721a787e6cb7f964f69b49c53d`.
[Retirement inventory](../bitacora/2026-11-27.md#phase-3c4-retirement-audit) ·
[Replacement assertions](../bitacora/2026-11-27.md#phase-3b-replacement-assertions)

- Both patch-linker groups, their exclusive helpers and the obsolete
  verifier variants are absent. Both canonical layers remain active. The
  independent word checks, reassembly, overflow paths, runtime invariants,
  split metrics and historical assembler replay remain executable.
- Exact test inventory changed by six renames and two legacy verifier
  fixture removals. GREEN selected 304 of 307 tests and passed 299 with
  five ignores and three intentional PUSH32 exclusions. The dedicated RED
  gate exited 101 and accounted for all 508 typed rejections.
  [Exact test changes](../bitacora/2026-11-27.md#phase-3c4-exact-test-inventory)
- The agent's Phase 3C.4 formatting, all-target
  Clippy, test compilation, focused tests, linking research and Git
  whitespace checks passed. All 63 frozen specimens and both complete
  benchmark reports matched. The three canonical capacity probes and
  the historical probe passed. The acceptance record attributes the
  earlier Phase 3B source review and Phase 2 manual replays to the
  maintainer and the Phase 3C.4 execution to the agent.
  [Executed commands, exit codes and limits](../bitacora/2026-11-27.md#phase-3c4-acceptance-gate)

### Proposed Phase 4 human checkpoint

The maintainer reviewed the consumer inventory and approved the
replacement dispositions and two separate replay pins in Phase 4A.
[Accepted audit and exact baseline](../../research/ghost-of-ro/phase-4b.md#accepted-phase-4a-audit)

- Map raw PUSH1, POP, DUP1 and ADD/SUB test assertions to independent
  witnesses for sentinel and link offsets, source/image agreement, stack
  order, full allocation and ABI register preservation. Include the
  compiler integration targets `rv64_push1`, `rv64_pop`, `rv64_dup1`,
  `rv64_guest_add`, `rv64_guest_sub` and `rv64_push1_program`, and
  conformance `rv64_guest_sub`.
- Review reproducible historical replay for the Phase 0.4–0.5 probe's
  dependency on the unlinked PUSH1 generator. Keep the historical capacity
  probe runnable with the pinned research workspace. Stop for review if
  the replay needs a dependency, workspace, ABI or interface redesign.
  [Historical replay entry point](../../research/guest-linking/README.md)
- Agree on the public API removal and CLI compatibility note. Retire
  unlinked `translate --op PUSH1` only in Phase 4 and retain standalone
  ADD/SUB translation, decode/disassembly, bytecode execution and metered
  singleton execution. Obtain separate authorization before making changes.

### Phase 4B — Preserve the Relics

Phase 4B adds the original PUSH1 singleton and ADD/SUB boundary and
maximum-depth vectors to current canonical tests. The stepped observer
compares all 32 bytes of the retired arithmetic top slot, and its
isolated corruption control reached the new assertion. The original
conformance SUB test now runs its three original stacks through metered
Ferreth and direct Cancun REVM with budget 4. Both historical replays run
from their own locks, at `2aa061c` for LF-026/LF-027 and at `f36af1a` for
raw artifacts. The exact workspace inventory remains 307 unfiltered and
304 GREEN tests across 37 targets. The live research capacity probe
passed with its existing boundary assertions.
[Witness provenance and validation](../../research/ghost-of-ro/phase-4b.md)

### Phase 4C — Remove the Artifacts

The maintainer accepted Phase 4B at `02c9722` and authorized removal of
the five public unlinked generators, two artifact carriers and PUSH1
translation. The reviewed commit retires 17 tests, migrates the remaining raw
DUP1 consumer to canonical-only assertions, retains the Phase 4B SUB
conformance port and adds a CLI compatibility test. Both replay pins
remain available with their own locks.
[Exact inventory and validation](../../research/ghost-of-ro/phase-4c.md)

The maintainer reviewed and committed Phase 4C. The linked results are
from the agent's candidate run. See the dated entry for evidence
provenance and measured Git deltas.
[November 27 stopping point](../bitacora/2026-11-27.md#end-of-session-state)

## Phase 5 — Close the Tomb

Proposed human-led sequence. Obtain maintainer authorization before
starting. The review is limited to retirement closure.

1. Check `git status --short --branch`, `git rev-parse HEAD main origin/main`,
   `git diff --cached --name-status` and `git ls-files -u`. Establish a clean
   baseline at the accepted Phase 4C revision or its committed documentation
   handoff. Record and obtain review for a different baseline.
2. Audit production sources, tests, workspace research, exports and callers
   for `ProgramRunner`, the whole-program and singleton patch linkers,
   legacy verifier layouts, five raw generators, two carriers and PUSH1
   translation. Trace bytecode and singleton entry points to one verified
   runtime route. Confirm that standalone ADD/SUB leaves and `Rv64Runner`
   serve the retained arithmetic interface.
3. Classify residual references as live or historical. Reconcile RF-032's
   migration matrix with current exact test names, canonical assertions,
   deleted fixtures and detached replay pins. Confirm that the historical
   probe uses its pinned checkout and that the retained linking research
   workspace target and all four capacity probes are runnable.
4. Check the root and compiler READMEs, CLI, decode and benchmark runbooks,
   public Rustdoc, ADR-002 implementation status and research index against
   the seven admitted opcodes, canonical API, exceptions, gas, limits and
   known compatibility breaks. The root README's older no-gas statement
   is one concrete reconciliation item. Keep historical checkpoints.
5. Follow the normal compiler call chain through declaration consistency
   and independent final-image verification. Review both fault controls,
   including the metered DUP1 publisher swap with matching declarations
   and the GAS charge/publisher corruptions.
6. Run the approved [GREEN](#green-regression-gate), [controlled RED](#controlled-red-gate)
   and [capacity and benchmark](#capacity-benchmarks-and-release) gates at
   the closure candidate. Require exact inventory accounting, all 63
   frozen matches, full benchmark comparisons, all three canonical and
   the live historical capacity probes, focused verifier and corruption
   controls, ordinary linking tests, Rustdoc, and CLI compatibility smoke.
   Use the full [Phase 4C command record](../../research/ghost-of-ro/phase-4c.md#agent-executed-acceptance-gates)
   for focused commands, CLI arguments and expected contracts. Inspect the
   worktree, index and retirement-range whitespace checks. During closure
   the three exact PUSH32 exclusions and separate offset-2 test still apply.
7. Record the checked revision, exact inventory and disposition, actual
   results, remaining compatibility notes, DTC difference and any
   evidence reuse. Carry the research crate versions and mandatory
   historical capacity gate into release validation. If a source change
   is needed, identify its concrete blocker and return it for maintainer
   review before changing source or accepting closure.
8. Request explicit maintainer acceptance of the audit and gate results.
9. Prepare the reviewed closure commit, proposed as
   `docs: record legacy execution retirement and supported interfaces`.
   Staging and committing require authorization.
10. Propose a fast-forward from updated `main` after checking
    `git merge-base --is-ancestor main refactor/ghost-of-ro`. If ancestry
    permits and the maintainer authorizes integration, run
    `git merge --ff-only refactor/ghost-of-ro` from `main`, verify its
    resulting revision and status, and record the handoff to The Giant
    Word. If main has diverged, review an integration candidate and
    validate its exact revision before a maintainer-approved merge.

The closure audit and approved gates require fresh evidence. The Phase 4C
candidate captures are a comparison record and cannot stand in for a gate
on the committed closure revision. A maintainer-approved reuse policy may
carry forward the two detached historical replay results and preserved
fault-injection history if their exact Git pins, tree and locks, scripts,
expected captures and relevant toolchain assumptions are unchanged and
the reused evidence remains available. Record those checks and the
decision. If equivalence is uncertain or a required replay remains in the
approved final gate, rerun it. Keep the live historical capacity probe in
the gate regardless of detached replay reuse.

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
