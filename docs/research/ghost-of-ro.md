# RF-032 — The Ghost of RO

The maintainer approved Option B, architectural retirement, on the accepted post-ADR-002 baseline. This intervention authorizes evidence capture and additive migration tests. The removal phases require a subsequent maintainer review. The preceding conversational assessment is unavailable in this checkout and in the supplied conversation. The Option B scope below comes from the maintainer's instructions. The inventory and trade-offs were reconstructed from the repository. The descriptions of A and C and the effort estimates are working interpretations for review.

## Responsibilities and inventory

ADR-001's historical Rust Orchestrator (RO) used a Rust operand stack and selected isolated RV64 arithmetic leaves. It accepted decoded wide pushes, returned only the top word, and reported host errors. The canonical Rust Compiler (RC) admits STOP, PUSH1, POP, DUP1, ADD, SUB and GAS and emits one verified guest image. ADR-002 makes that guest authoritative for metering, stack changes and terminal publication. The current `orchestrator` module also exposes the canonical guest execution APIs and metered singleton adapters. Its name alone does not identify a removal candidate. ADR-002's body still contains its pre-implementation status wording. The final maintainer acceptance and integrated implementation establish the revision used for this study. [ADR-001](../adr/001-evm-guest-state-abi.md) · [ADR-002](../adr/002-cancun-evm-gas-metering.md) · [Acceptance and public API audit](../bitacora/2026-11-26.md)

| Classification | Source inventory at bdce730 | Disposition |
| --- | --- | --- |
| Historical host execution | One public `execution::ProgramRunner`, seven direct tests across four integration targets. Two conformance helper routes construct test bytecode or compare a runner result. No executable CLI caller. | Retire in Phase 2 after reviewing the migration matrix. |
| Historical patch linkers | Four test-only entry functions in two groups. Whole-program oracles `compile_evm_bytecode_legacy` and `compile_push1_program_legacy` in `compiler.rs`, and singleton `link_guest_add` / `link_guest_sub` delegating to one `link_guest_arithmetic` implementation in `orchestrator.rs`. | Retire the two groups in Phase 3 after reviewing their independent assertions and legacy verifier layout dependencies. |
| Historical unlinked artifacts | Five public generators, `generate_guest_push1`, `generate_guest_pop`, `generate_guest_dup1`, `generate_guest_add`, `generate_guest_sub`. Two public carriers, `GeneratedRv64` and `GeneratedRv64LinkMetadata`. Consumers include both patch-linker groups, `translate --op PUSH1`, compiler raw-fragment and layout tests, conformance `rv64_guest_sub`, and the research Phase 0.4–0.5 probe. | Retire in Phase 4 once consumers and historical replay have a reviewed disposition. |
| Canonical execution | `compile_evm_bytecode`, symbolic fragments and composer, declared-transfer verification and independent fixed-layout final-image verification, the canonical `CompiledRv64Program`, publisher/ABI logic, public empty and seeded bytecode execution, `OrchestratorResult`, and metered singleton adapters. | Preserve. |
| Shared and independent | `Rv64Runner`, `Rv64Execution`, standalone ADD/SUB leaves, directed and seeded helpers, metrics and fingerprints, executor and sentinel/register contracts, decode and disassembly, benchmark APIs and research workspace. | Preserve. Decoder support for wide pushes remains independent of compiler admission. |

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

The seven direct tests were counted from workspace Rust references to `ProgramRunner`, with the helper-mediated callers counted as tests only once. The linker and generator counts are source counts. [Host and leaf runners](../../crates/ferreth-compiler/src/execution.rs) · [Symbolic compiler](../../crates/ferreth-compiler/src/compiler/symbolic.rs) · [Legacy linker audit](../../research/guest-linking/phase-2.5-final-cleanup.md) · [Artifact types](../../crates/ferreth-compiler/src/rv64/codegen.rs)

## Alternatives and approved scope

| Option | Scope | Trade-off and estimated review/implementation effort after Phase 1 |
| --- | --- | --- |
| A · Minimal retirement | Remove ProgramRunner alone after preserving arithmetic and decoding witnesses. | About one focused increment. Leaves both obsolete patch linkers and the unlinked artifact API in maintenance scope. |
| B · Architectural retirement, approved | Remove ProgramRunner, the historical patch linkers, the five unlinked generators and their carriers. Migrate unique assertions and retain replay. Preserve the canonical guest and independent tools. | About four reviewable increments. Most uncertainty is in linker-oracle replacement and replay without the public artifact API. |
| C · Broad cleanup | Extend retirement to wider tooling, research or CLI simplification. | Additional design and compatibility review. Time depends on separately approved scope. Risks losing independent validation or breaking supported workflows. |

These are relative planning estimates, separate from measured source counts or implemented changes. Phase 2 is expected to be the smallest removal. Phase 3 requires careful fixture provenance and corruption controls. Phase 4 has a public CLI compatibility change and a research dependency to resolve. Phase 5 closes out the release evidence.

Later retirement affects callers of `ProgramRunner`, unlinked generator functions and unlinked artifact/link metadata types. The historical linkers are test-only. Once Phase 4 is authorized, retire `translate --op PUSH1`; preserve ADD/SUB translation, `execute --op`, `execute --bytecode`, and decoding/disassembly. Keep the accepted ABI, result contracts, executor limits, manifests, versions, and research workspace membership in this intervention. Review later decisions about the replay boundary for the Phase 0.4–0.5 probe, the public API release note, three mandatory canonical capacity probes and a separate historical replay, and independent experimental package versions. The last two release proposals are pending.

## Phase 1 migration matrix

Each original test remains active. The canonical witnesses below run separately from historical parity. Compiler and conformance paths in this table are relative to their package's `tests/` directory.

| Existing test | Property and existing coverage | Canonical witness and historical disposition |
| --- | --- | --- |
| Compiler `rv64_execution::decoded_program_rejects_stack_underflow` | ADD at depth zero and SUB at depth one fail. The Rust instruction index in the error string and the empty-return error are historical. Portable V21–V22/V03 exercise canonical ADD underflow and empty completion. | `canonical_frames_publish_underflow_and_empty_completion` runs the exact input bytes and checks guest code, complete prefix stack and settlement. An empty guest succeeds with its budget intact. Retire host error strings with the runner. |
| Compiler `rv64_dup1::legacy_host_stack_runner_rejects_dup1` | Decodes PUSH1/DUP1 and rejects DUP1 in the host runner. V12–V15/V36 and `rv64_dup1` already exercise canonical admission and stack boundaries. | `canonical_admission_distinguishes_immediates_and_first_stop` checks DUP1 offset, canonical execution and complete result alongside POP/GAS. Retire only the host rejection in Phase 2. |
| Compiler `rv64_frame_gas::gas_decodes_with_offsets_and_requires_guest_execution` | Keeps opcode/offset projection, PUSH-immediate discrimination and first STOP. Its GAS rejection is historical. V02/V26–V31/V34–V35/V37 exercise admitted GAS. | `canonical_admission_distinguishes_immediates_and_first_stop` checks a combined case with a malformed dead tail and identical prefix image. In Phase 2 retain the original detailed and projected decoder assertions when dropping the host assertion. |
| Conformance `rv64_execution::decoded_sample_matches_revm` | Original supported sample, exact decode projection, modulo SUB followed by ADD. Previously checks only the returned top via a transaction wrapper. | `canonical_sample_matches_complete_revm_frame` uses the original bytes, budget 30, stack `[2^256-5]`, Normal/code 0, remaining 9 and used 21. Preserve the original decode projection when removing the historical comparison. |
| Conformance `rv64_execution::decoded_full_width_program_matches_revm_across_limbs` | PUSH32 decode and interleaved full-width carry, borrow and dependent arithmetic. Canonical bytecode cannot admit the wide pushes. | `canonical_directed_arithmetic_matches_complete_revm_frames` checks the ADD prefix and seeded SUB/ADD suffix independently. Compiler `decoder_preserves_wide_immediates_that_canonical_compilation_rejects` preserves opcode, offsets, big-endian immediate, first STOP, projection and rejection. Existing PUSH2 rejection tests remain. Keep the original interleaved PUSH32 vectors as historical evidence. |
| Conformance `rv64_execution::mixed_arithmetic_directed_programs` | Seven host arithmetic shapes. Isolated leaf and metered arithmetic tests already check individual operations. | Canonical directed cases cover all seven shapes and exact successful stacks, with added equal maximum operands. Retain the original wide-push routes as replay evidence. |
| Conformance `rv64_execution::mixed_arithmetic_random_programs` | 500 seeded mixed programs with interleaved arbitrary wide pushes, varying stack depth and transaction top-word comparisons. | `canonical_seeded_random_arithmetic_matches_complete_revm_frames` covers 500 seeded frames with 3–20 dependent operations each and two lower live words preserved in the full-stack comparison. Retain the original generator/input distribution as historical replay evidence. |

The POP gate in ProgramRunner has no separate direct test. Its refusal is historical, like DUP1 and GAS. Existing portable and compiler POP coverage and the combined witness preserve execution and decoder behavior. `Rv64Runner` parity, case generation, instruction metrics, leaf hashes and sentinel/register checks are outside the removal list. [Compiler witnesses](../../crates/ferreth-compiler/tests/rv64_execution.rs) · [Admission witness](../../crates/ferreth-compiler/tests/rv64_frame_gas.rs) · [Arithmetic witnesses](../../crates/ferreth-conformance/tests/rv64_execution.rs)

## Equivalence and evidence limits

The sample runs the same supported bytes on both engines. Four directed scenarios use PUSH1 for small numbers, retaining their arithmetic and in-frame pushes. The overflow/underflow, limb carry/borrow and lower-word scenarios put the original leading operand values in the initial stack. Each seeded pair of engines sees exactly the same bytecode, stack order and explicit budget. Removing leading pushes from the measured frame changes gas and initial state relative to the historical program. The original full-width bytecode pushes again after ADD. Its two seeded frames independently establish the prefix and suffix with an explicit intermediate expectation. They do not establish a single-frame replay.

A replay of the legacy deterministic generator found an immediate greater than 255 after an arithmetic operation in all 500 historical programs. The historical run contains 2,698 ADD and 2,812 SUB occurrences. The new deterministic schedule contains 2,856 ADD and 2,851 SUB occurrences across 500 frames, with explicit STOP and EOF both covered. The seeded fold preserves operand order, dependent arithmetic, full-width values, and lower live words. It does not preserve arbitrary push timings or the legacy distribution of stack shapes. Keep the original program generator or a reproducible historical checkout when retiring its runner.

The new test helper seeds the pinned REVM Cancun interpreter using its stack API. The inputs are EVM storage order, bottom to top. Each frame asserts REVM raw STOP, compares the entire REVM stack to Ferreth's published state and checks initial, remaining and gross used gas. Normal STOP preserves the raw remaining gas; the existing portable suite continues to distinguish raw from settled outcomes on exceptions. Fixed expected directed stacks are an additional assertion. Transaction-based checks in `rc_revm_conformance` and independent machine-image verification remain separate. [Test-only reference helper](../../crates/ferreth-conformance/tests/support/revm_frame.rs) · [RF-028](adr-002-reference-corpus.md)

The Phase 0 snapshot is a change detector for the reviewed canonical revision. Phase 3 still needs specific dispositions for old independent layout comparisons, including distant overflow, exact leaf embedding, split termination metrics, raw bytecode/assembly checks and matching-but-wrong declaration corruption. The snapshot cannot by itself replace those independent checks. [Snapshot and reproduction](../../research/ghost-of-ro/README.md) · [Retirement roadmap](../plans/ghost-of-ro.md)
