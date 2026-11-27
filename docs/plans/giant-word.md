# The Giant Word — PUSH32

PUSH32 is an additive requirement for **Ferreth v0.2.0 — The Metered
Machine**. Begin after Ghost of RO Phase 5 and maintainer review. Extend
the canonical RC path, stack ABI and guest-owned gas contract. The accepted
ADR-002 corpus and all 63 frozen specimens retain their original seven-opcode
scope and expectations. PUSH0, PUSH2–PUSH31, dynamic control flow and ZisK
remain out of scope. ADR-003 / The Dragon follows v0.2.0.
[Retirement and release gates](ghost-of-ro.md#capacity-benchmarks-and-release)

## Research before implementation

Constant materialization and independent final-image verifier design are
deferred to this milestone. Review both before implementing the lowering.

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

## Preliminary TDD sequence

| Increment | Behaviors to specify and verify |
| --- | --- |
| Admission and decoding | Admit decoded opcode `0x7f` through canonical compilation and execution. Preserve opcode, offsets, big-endian interpretation and first STOP behavior. Cover all truncation lengths (0–31 supplied bytes), including opcode-like immediate bytes. Right-pad the immediate with zero bytes and complete normally at EOF when funded. Cover full PUSH32 followed by STOP and dead bytes, and adjacent instructions at the correct offsets. |
| Metering and stack boundary | Check sufficiency with an unsigned comparison and debit the guest-owned fixed cost of 3 before checking stack capacity. Exercise gas 0, 1, 2, 3 and 4, high-bit budgets and `u64::MAX`, and initial depths 0, 1,023 and 1,024. At full depth with insufficient gas, publish OOG (code 3). At full depth with sufficient gas, publish overflow (code 1). Both settle to zero remaining gas. Observe the live debit before the overflow publisher through stepped execution. Preserve successful prefix state in failing mixed frames. |
| Materialization and exact writes | Use the reviewed approach to push arbitrary U256 values, including zero, all ones, sign/limb boundaries and distinct asymmetric limbs. Check offsets 0, 8, 16 and 24 for the four little-endian limbs, least significant first. Advance `s1` by exactly 32 on success. Step execution to verify untouched lower words, inactive slots, guards and preserved ABI registers. On failure require unchanged stack bytes and pointer, with only the contract's gas and terminal metadata effects. |
| Composition and independent verification | Extend symbolic fragments and declared-transfer verification and independently check final machine words, stack effects and transfers under the approved representation. Cover normal, overflow and OOG paths, including distant publishers and mixed role combinations. Add corruption controls for materialization or data, store offsets, stack update and guard/transfer behavior as applicable. Include matching corrupted declarations so the independent check exercises the final image. Preserve existing verifier coverage and opcode images. |
| Frame and limit validation | Compare equivalent direct Cancun REVM frames for successful and exceptional cases. Check the complete successful stack, termination and settled gas. Assert Ferreth exception codes and failure invariants. Exercise repeated PUSH32 and mixed PUSH1/POP/DUP1/ADD/SUB/GAS frames with STOP and EOF. Measure bytes, body/publisher/total dynamic instructions, accepted capacity and adjacent rejection reasons. Document relocation and step limits. |
| Complete GREEN | Bring the original full-width interleaving, seven directed and 500 randomized programs from controlled RED to GREEN without changing the specimens or assertions. Require 508 executed, 508 successful REVM checks, 508 successful canonical executions with full frame parity, zero admission rejections and zero unexpected failures. Run the unfiltered workspace suite, 63-specimen comparator, original portable corpus, independent verifier and corruption controls, canonical and historical capacity probes and benchmark comparisons. Add PUSH32 observations without replacing frozen expectations. |

## Existing rejection assertions

During Ghost of RO, keep
`ferreth-compiler/tests/rv64_execution.rs::decoder_preserves_wide_immediates_that_canonical_compilation_rejects`
GREEN, including its typed PUSH32 rejection at offset 2. In The Giant Word,
preserve the specimen's exact detailed decode, projection and first STOP
assertions. Replace the rejection assertion with successful canonical
admission and execution of the same bytes, and rename the test. Keep the
decoder's truncated wide-immediate vector and the disassembler's truncated
PUSH32 display check.

Keep the `rv64_push1_program` complete/truncated PUSH2 rejection and the
symbolic compiler's unsupported-width and decoded-order controls. Include
boundary coverage for unsupported widths and PUSH0 in the new admission
checks. The release candidate requires explicit maintainer acceptance after
the [complete release gate](ghost-of-ro.md#capacity-benchmarks-and-release).
