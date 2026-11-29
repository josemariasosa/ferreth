# RF-032 — The Ghost of RO

The maintainer approved Option B, architectural retirement, on the accepted post-ADR-002 baseline. The original investigation authorized evidence capture and additive witnesses in Phases 0–1. Its inventory and trade-offs were reconstructed from repository sources. The descriptions of A and C and the effort estimates are working interpretations.

On November 27 the maintainer accepted the three Phase 1 compiler witnesses and superseded the Phase 2 archival replay disposition for historical arithmetic programs. Phase 2 preserves those programs as executable canonical conformance tests. PUSH32 is required for v0.2.0 and remains intentionally RED during Ghost of RO. Historical replay still applies to implementation details such as legacy linker layouts and research probes. See the [November 26 handoff](../bitacora/2026-11-26.md) for the earlier decisions and measured Phase 0–1 results and the [November 27 handoff](../bitacora/2026-11-27.md#phase-2-evidence) for the Phase 2 review checkpoint.

## Responsibilities and inventory

ADR-001's historical Rust Orchestrator (RO) used a Rust operand stack and selected isolated RV64 arithmetic leaves. It accepted decoded wide pushes, returned only the top word, and reported host errors. The canonical Rust Compiler (RC) admits STOP, PUSH1, POP, DUP1, ADD, SUB and GAS and emits one verified guest image. ADR-002 makes that guest authoritative for metering, stack changes and terminal publication. The `orchestrator` module exposes the canonical guest execution APIs and metered singleton adapters. The accepted ADR-002 implementation establishes the revision used for this study. [ADR-001](../adr/001-evm-guest-state-abi.md) · [ADR-002](../adr/002-cancun-evm-gas-metering.md) · [Acceptance and public API audit](../bitacora/2026-11-26.md)

| Classification | Source inventory at bdce730 | Disposition |
| --- | --- | --- |
| Historical host execution | One public `execution::ProgramRunner`, seven direct tests across four integration targets. Two conformance helper routes construct test bytecode or compare a runner result. No executable CLI caller. | Retired in Phase 2 after reviewing the migration matrix. |
| Historical patch linkers | Four test-only entry functions in two groups. Whole-program oracles `compile_evm_bytecode_legacy` and `compile_push1_program_legacy` in `compiler.rs`, and singleton `link_guest_add` / `link_guest_sub` delegating to one `link_guest_arithmetic` implementation in `orchestrator.rs`. | Retired with their exclusive helpers and verifier variants. The maintainer accepted Phase 3. [Retirement inventory](#phase-3-retirement-disposition) |
| Historical unlinked artifacts | Five public generators, `generate_guest_push1`, `generate_guest_pop`, `generate_guest_dup1`, `generate_guest_add`, `generate_guest_sub`. Two public carriers, `GeneratedRv64` and `GeneratedRv64LinkMetadata`. Consumers include both patch-linker groups, `translate --op PUSH1`, compiler raw-fragment and layout tests, conformance `rv64_guest_sub`, and the research Phase 0.4–0.5 probe. | Retired in the reviewed Phase 4C commit. [Evidence](../../research/ghost-of-ro/phase-4c.md) |
| Canonical execution | `compile_evm_bytecode`, symbolic fragments and composer, declared-transfer verification and independent fixed-layout final-image verification, the canonical `CompiledRv64Program`, publisher/ABI logic, public empty and seeded bytecode execution, `OrchestratorResult`, and metered singleton adapters. | Preserve. |
| Shared and independent | `Rv64Runner`, `Rv64Execution`, standalone ADD/SUB leaves, directed and seeded helpers, metrics and fingerprints, executor and sentinel/register contracts, decode and disassembly, benchmark APIs and research workspace. | Preserve. Decoder support for wide pushes remains independent of compiler admission. |

The following diagram records the execution routes at the original inventory.

```mermaid
flowchart TD
  Decode[Strict bytecode decoder] --> Compiler[Canonical symbolic compiler]
  Decode --> Historical[Historical ProgramRunner]
  Historical --> LeafRunner[Standalone Rv64Runner]
  LeafRunner --> Leaves[Shared ADD and SUB leaves]
  Compiler --> Leaves
  Compiler --> Declarations[Declared-transfer verification]
  Compiler --> Image[Independent final-image verification]
  Declarations --> Run[Canonical metered guest execution]
  Image --> Run
  LeafRunner --> Executor[Low-level RV64 executor]
  Run --> Executor
  Generators[Five historical unlinked generators] --> Patch[Test-only patch linker oracles]
  Generators --> Translate[Unlinked PUSH1 translation]
  Generators --> Probe[Historical research replay]
```

The seven direct tests were counted from workspace Rust references to `ProgramRunner`, with the helper-mediated callers counted as tests only once. The linker and generator counts are source counts. Inspect the removed artifact types with `git show bdce730:crates/ferreth-compiler/src/rv64/codegen.rs`. [Retained leaf runner](../../crates/ferreth-compiler/src/execution.rs) · [Symbolic compiler](../../crates/ferreth-compiler/src/compiler/symbolic.rs) · [Legacy linker audit](../../research/guest-linking/phase-2.5-final-cleanup.md)

## Alternatives and approved scope

| Option | Scope | Trade-off and estimated review/implementation effort after Phase 1 |
| --- | --- | --- |
| A · Minimal retirement | Remove ProgramRunner alone after preserving arithmetic and decoding witnesses. | About one focused increment. Leaves both obsolete patch linkers and the unlinked artifact API in maintenance scope. |
| B · Architectural retirement, approved | Remove ProgramRunner, the historical patch linkers, the five unlinked generators and their carriers. Migrate executable programs and unique assertions. Retain replay for historical implementation details. Preserve the canonical guest and independent tools. | About four reviewable increments. Most uncertainty is in linker-oracle replacement and replay without the public artifact API. |
| C · Broad cleanup | Extend retirement to wider tooling, research or CLI simplification. | Additional design and compatibility review. Time depends on separately approved scope. Risks losing independent validation or breaking supported workflows. |

These are relative planning estimates, separate from measured source counts or implemented changes. Phase 2 is expected to be the smallest removal. Phase 3 requires careful fixture provenance and corruption controls. Phase 4 has a public CLI compatibility change and a research dependency to resolve. Phase 5 closes out the release evidence.

Phase 2 removed the public `ProgramRunner` API. Phase 3 removed the historical patch linkers. Phase 4C removed the public unlinked generators and carriers and withdrew `translate --op PUSH1`. ADD/SUB translation, `execute --op`, `execute --bytecode`, and decoding/disassembly remain supported. The accepted ABI, result contracts, executor limits, manifests, versions and research workspace membership govern the intervention. The three canonical capacity probes and the historical linking capacity probe are mandatory at release. Research crates retain their current versions.

## Phase 2 migration matrix

All original tests were active at `a643190`. The matrix records each executable witness after Phase 2. Compiler and conformance paths are relative to each package's `tests/` directory.

| Existing test | Property and existing coverage | Canonical witness and Phase 2 disposition |
| --- | --- | --- |
| Compiler `rv64_execution::decoded_program_rejects_stack_underflow` | ADD at depth zero and SUB at depth one fail. The Rust instruction index and the empty-return error were host details. | GREEN. `canonical_frames_publish_underflow_and_empty_completion` runs the exact inputs and checks guest code, complete prefix stack and settlement. The empty frame succeeds with its budget intact. |
| Compiler `rv64_dup1::legacy_host_stack_runner_rejects_dup1` | PUSH1/DUP1 decode and a host-only DUP1 refusal. | GREEN. `dup1_executes_in_supported_bytecode_sequences` executes the exact original bytes and checks both stack words. `canonical_admission_distinguishes_immediates_and_first_stop` checks DUP1's detailed offset and canonical result with POP/GAS. |
| Compiler `rv64_frame_gas::gas_decodes_with_offsets_and_requires_guest_execution` | Opcode/offset projection, PUSH-immediate discrimination and first STOP, followed by a host-only GAS refusal. | GREEN. Renamed to `gas_decodes_with_offsets_and_first_stop` with both original decode assertions retained. The combined admission witness still checks the malformed dead tail and identical prefix image. |
| Conformance `rv64_execution::decoded_sample_matches_revm` | Original supported sample, exact decode projection, modulo SUB followed by ADD. | GREEN. `canonical_sample_matches_complete_revm_frame` asserts the original bytes and exact decode projection, budget 30, stack `[2^256-5]`, Normal/code 0, remaining 9 and used 21. |
| Conformance `rv64_execution::decoded_full_width_program_matches_revm_across_limbs` | Interleaved PUSH32, full-width carry, borrow and dependent arithmetic. | Controlled RED on the original complete interleaving in `push32_migrated_full_width`. Both seeded prefix/suffix witnesses remain GREEN, as do the independent PUSH32 offset-2 and complete/truncated PUSH2 admission checks. |
| Conformance `rv64_execution::mixed_arithmetic_directed_programs` | Seven host arithmetic shapes. | Controlled RED on all seven original programs in order in `push32_migrated_directed`, with full fixed stacks including `[999, 53]`. All ten Phase 1 canonical directed frames remain GREEN. |
| Conformance `rv64_execution::mixed_arithmetic_random_programs` | 500 seeded mixed programs with interleaved wide pushes and varying stack depth. | Controlled RED in `push32_migrated_random` using the original generator and identical inputs. The separate 500 Phase 1 seeded canonical frames remain GREEN. |

The POP gate in ProgramRunner has no separate direct test. Its refusal is historical, like DUP1 and GAS. Existing portable and compiler POP coverage and the combined witness preserve execution and decoder behavior. `Rv64Runner` parity, case generation, instruction metrics, leaf hashes and sentinel/register checks are outside the removal list. [Compiler witnesses](../../crates/ferreth-compiler/tests/rv64_execution.rs) · [Admission witness](../../crates/ferreth-compiler/tests/rv64_frame_gas.rs) · [Arithmetic witnesses](../../crates/ferreth-conformance/tests/rv64_execution.rs)

## Phase 1 equivalence and evidence limits

The sample runs the same supported bytes on both engines. Four directed scenarios use PUSH1 for small numbers, retaining their arithmetic and in-frame pushes. The overflow/underflow, limb carry/borrow and lower-word scenarios put the original leading operand values in the initial stack. Each seeded pair of engines sees exactly the same bytecode, stack order and explicit budget. Removing leading pushes from the measured frame changes gas and initial state relative to the historical program. The original full-width bytecode pushes again after ADD. Its two seeded frames independently establish the prefix and suffix with an explicit intermediate expectation. They do not establish a single-frame replay.

A replay of the legacy deterministic generator found an immediate greater than 255 after an arithmetic operation in all 500 historical programs. The historical run contains 2,698 ADD and 2,812 SUB occurrences. The new deterministic schedule contains 2,856 ADD and 2,851 SUB occurrences across 500 frames, with explicit STOP and EOF both covered. The seeded fold preserves operand order, dependent arithmetic, full-width values, and lower live words. It does not preserve arbitrary push timings or the legacy distribution of stack shapes. The revised migration keeps the original generator as active test code when retiring its runner.

The new test helper seeds the pinned REVM Cancun interpreter using its stack API. The inputs are EVM storage order, bottom to top. Each frame asserts REVM raw STOP, compares the entire REVM stack to Ferreth's published state and checks initial, remaining and gross used gas. Normal STOP preserves the raw remaining gas; the existing portable suite continues to distinguish raw from settled outcomes on exceptions. Fixed expected directed stacks are an additional assertion. Transaction-based checks in `rc_revm_conformance` and independent machine-image verification remain separate. [Test-only reference helper](../../crates/ferreth-conformance/tests/support/revm_frame.rs) · [RF-028](adr-002-reference-corpus.md)

The Phase 0 snapshot detects changes to the reviewed canonical revision. Phase 3B adds direct metered layout and corruption tests, compact literal body and leaf assertions, and assembler replay for LF-026 and LF-027. The [replacement matrix and provenance](../bitacora/2026-11-27.md#phase-3b-replacement-assertions) record the executable evidence and historical dispositions alongside the original oracles. [Snapshot and reproduction](../../research/ghost-of-ro/README.md) · [Retirement roadmap](../plans/ghost-of-ro.md)

## Phase 3 retirement disposition

On November 27 the maintainer accepted Phase 3 — Bury the Old Linkers at
the validated revision `e1d6379`. The maintainer reviewed the Phase 3B
source and tests. The documented maintainer manual RED, frozen identity
and GREEN replays belong to Phase 2. The agent performed the Phase 3B
fault controls and Phase 3C.4 audit and validation.
[Final Phase 3 acceptance and evidence provenance](../bitacora/2026-11-27.md#phase-3-maintainer-acceptance)

The maintainer accepted 3C.1 at `d0578109a7c2b8a6d552ec1e207e7e7eea71764d`
(whole-program linkers), 3C.2 at `d0567e2fc8dbc89bb6c8d6abd5ba754931e70a45`
(singleton arithmetic linkers) and 3C.3 at
`4834c19a7c67c048daec4c1673475835f0159e78` (unmetered verifier variants and
fixtures). At `e1d6379` the agent confirmed source removal of both linker
groups, their exclusive patching helpers and the obsolete verifier
layouts. The normal symbolic compile path still calls the declared-transfer
scan and independent fixed-layout verifier. The exact inventory delta from
Phase 3B is six renames and two legacy-only verifier fixture removals.
[Source audit](../bitacora/2026-11-27.md#phase-3c4-retirement-audit) ·
[Exact test names](../bitacora/2026-11-27.md#phase-3c4-exact-test-inventory)

The agent-executed Phase 3C.4 gates passed their contracts. GREEN passed
299 with zero failures, five ignores and the three intentional PUSH32
exclusions. The dedicated RED gate exited 101 with 508 successful REVM
checks, zero canonical successes, 508 typed opcode `0x7f` rejections at
offset 0 and zero unexpected outcomes. The frozen capture matched all
63 specimens exactly. Both complete benchmark JSON reports matched every
field, and the guest report also matched byte for byte. All three canonical
capacity probes and the historical linking probe passed.
[Commands and results](../bitacora/2026-11-27.md#phase-3c4-acceptance-gate)

At the Phase 3 checkpoint, the Phase 4 audit still had to account for the
five unlinked emitters and two carriers, their raw fragment consumers, the
Phase 0.4–0.5 replay and the translation interfaces. The review criteria
covered independent raw sentinel, layout and ABI witnesses, research replay
and the compatibility disposition for unlinked PUSH1 translation. The
scope preserved standalone ADD/SUB translation and canonical execution.
[Proposed Phase 4 human checkpoint](../plans/ghost-of-ro.md#proposed-phase-4-human-checkpoint)

Identity conclusions apply to the 63 immutable specimens. Reassembly
checks consistency using the pinned assembler. PUSH32 success remains a
release requirement for The Giant Word.

## Phase 4A audit and Phase 4B preservation

At `f36af1a`, the accepted audit counted five unlinked generators, two
carriers, zero canonical production callers, 19 affected tests across
seven integration targets and one PUSH1 translation branch. The live
historical capacity probe has zero retirement-candidate dependencies.
The exact baseline matches the accepted Phase 3C.4 inventory.
[Audit and dispositions](../../research/ghost-of-ro/phase-4b.md#accepted-phase-4a-audit) ·
[Exact baseline](../../research/ghost-of-ro/phase-4a-inventory.tsv)

Phase 4B preserved the original PUSH1 and arithmetic vectors and made
retired-slot preservation an explicit byte comparison. An isolated
mutated observation failed at that assertion and passed after restoration.
The in-place SUB port checks the three original seeds and frame gas in
both Ferreth and direct Cancun REVM. The LF-026/LF-027 replay reproduced
its historical failures at `2aa061c`. All affected raw targets and the
original PUSH1 translation passed separately at `f36af1a`. The live
historical capacity probe reproduced its boundaries.
[Witness provenance and replay observations](../../research/ghost-of-ro/phase-4b.md)

## Phase 4C retirement disposition

The maintainer accepted Phase 4B and authorized the public API and CLI
withdrawal, then reviewed and committed Phase 4C at
`e2477be1c18b1f3218dd6a9311ae21f5ffe658f5`. It removed the five unlinked
generators, their two carriers and the PUSH1 translation arm. The raw replay
preserves implementation details such as self-jumps and relative link
offsets. The LF-026/LF-027 probe stays at its independent replay pin.

The replacement witnesses remain in canonical execution and verify the
retired arithmetic slot, exact leaf and wrapper words, gas settlement,
and the fixed layout independently of transfer declarations. The renamed
DUP1 test keeps both singleton and bytecode stack and gas checks. The
Phase 4B SUB conformance test keeps its name and all three original seeds.
The new CLI test exercises usage for the retired invocation and exact
ADD/SUB assembly output. The Phase 4C gate was agent-executed on the
unstaged candidate. Phase 5 records independent validation on the committed
handoff. Maintainer acceptance of the retirement remains pending.
[Retirement inventory and executed gates](../../research/ghost-of-ro/phase-4c.md)
· [Closure obligations](../plans/ghost-of-ro.md#phase-5--close-the-tomb)

## Phase 5 closure evidence

On November 29 the audit traced the live callers and reconciled the
retired assertions against canonical witnesses and both pinned replays.
Fresh validation on `cacdb54` met the exact GREEN and controlled RED
contracts, preserved all 63 frozen rows and both deterministic benchmark
reports, and passed all four capacity probes. The remaining work is the
maintainer's closure and integration decision followed by The Giant Word.
[Closure report](../../research/ghost-of-ro/phase-5.md) ·
[November 29 handoff](../bitacora/2026-11-29.md)

## Authorized PUSH32 RED inventory

These are the Phase 2 tests in the `ferreth-conformance` target
`push32_conformance`. Source provenance is
`crates/ferreth-conformance/tests/rv64_execution.rs` at `a643190`. Preserve
the existing PUSH32 serializer's exact big-endian encoding and explicit STOP
behavior. These historical programs start with empty stacks and end at EOF.
The new differential checks use direct Cancun REVM (43.0.3,
`revm-interpreter` 43.0.2) and canonical bytecode execution on the same bytes
and with identical initial stacks and gas limits.

| Test | Original specimens and expected successful stack |
| --- | --- |
| `push32_migrated_full_width` | One program. Push limbs `[MAX64, MAX64, MAX64, 0x1234]` and `[1, 0, 0, 1]`, ADD, push `[1, 0, 0, 1]` and `[0, 0, 0, 0x1236]`, SUB, ADD. The final stack is one word with limbs `[MAX64, MAX64, MAX64, 0x246a]`. Limb arrays list least significant first. |
| `push32_migrated_directed` | Seven original programs, in the order below, with the original top-word expectations. |
| `push32_migrated_random` | Original programs 0–499 in generator order, each with its full expected stack from direct Cancun REVM. |

| Original directed label | Complete expected stack (bottom to top) |
| --- | --- |
| ADD then SUB | `[2^256 - 8]` |
| SUB then ADD | `[22]` |
| multiple dependent operations | `[2^256 - 28]` |
| overflow then underflow | `[2^256 - 1]` |
| multi-limb carry then borrow | `[2^192 - 1]` |
| top operand first | `[5]` |
| multiple stack values and top result | `[999, 53]` |

Preserve `DEFAULT_RANDOM_SEED = 0x1234_5678_9abc_def0` and the state
continuously across all 500 programs. Move the generator with its
`next_program_random` helper intact. Each such draw uses the low limb from
one full `random_u256` draw. Preserve the 3–20 operation draw, the two initial
wide operands, the short-circuit depth check and conditional one-in-four
pushes, and the alternating first two operations keyed by program index.
Later operation choices use the original parity draw. Preserve random draw
order, operand values, push timing, operation sequence and stack-depth
distribution. The observed 2,698 ADD and 2,812 SUB occurrences are migration
cross-checks. Every original directed or random `Push(value)` serializes
as PUSH32, including values that fit in PUSH1.

For each original specimen, set an explicit budget at least equal to the
expected cost of 3 per PUSH32, ADD or SUB. Before calling Ferreth, check
direct REVM normal completion, exact remaining and used gas and the fixed
stack expectations above. Record the reference verdict for every specimen. Compare guest status, exception code zero, full stack,
budget, remaining and used gas. Compare successful stacks in storage order.
A normal EOF is reported as STOP by the current REVM reference helper.

Accumulate outcomes across each batch and assert the batch result after
the loop. Every specimen must run its reference checks and attempt
canonical admission. Record a failed reference check as unexpected and
continue through the batch, including the admission attempt. Compare
frames only after that specimen's reference expectations pass. Report
each specimen ID and diagnostic outcome, then report total specimens
executed, successful REVM checks, successful canonical executions with
full frame parity, typed expected PUSH32 admission rejections, and
unexpected failures. A case with an unexpected outcome remains a failure
even if another stage of the case succeeds.

Controlled RED requires batch totals of 1, 7 and 500, with every reference
check passing and every canonical attempt returning the typed
`UnsupportedInstruction` wrapped in `OrchestratorError::Compile`. The
expected opcode is `0x7f` at offset 0 in all cases. The target must fail
intentionally on the unmet successful frame assertions after recording
all 508 expected rejections, zero canonical successes and zero unexpected
failures. Check exact IDs for missing or duplicate specimens.

After The Giant Word, require 508 executed specimens, 508 successful REVM
checks and 508 successful canonical executions with full frame parity,
with zero admission rejections and zero unexpected failures. Retain the
same specimens and assertions in the ordinary workspace suite.

Retain the compiler's exact PUSH32 rejection at offset 2 during retirement
as a GREEN admission check. The Giant Word changes that assertion to
successful admission and execution while retaining detailed and projected
decode checks. Existing complete and truncated PUSH2 rejection and
unsupported-width diagnostic ordering checks remain GREEN.
[Validation gates](../plans/ghost-of-ro.md#validation-after-the-phase-2-tests-land)
· [Giant Word transition](../plans/giant-word.md#existing-rejection-assertions)
