# Ferreth v0.3.0 — The First Coin

Status: proposed, living roadmap · 2026-12-09

## Objective

Compile, deploy, and execute FerrumToken, the pinned vanilla OpenZeppelin ERC-20 specimen, through Ferreth's RV64 execution path and compare its behavior with pinned Cancun REVM. Full ERC-20 conformance is a conditional v0.3.0 goal. Use observed paths to decide which capabilities and opcode families to implement.

## Starting point

v0.2.1 is published and The Reckoning is closed. That release covers eight straight-line opcodes with guest gas metering and final-image checks. RF-036 found that all four FerrumToken profiles first fail admission at `MSTORE`. Profile D has the smallest creation and runtime objects and is the first reference profile. [Release notes](../releases/v0.2.1.md) · [Current Cancun coverage](../opcodes-cancun.md) · [RF-036](../research/the-first-coin.md)

## Roadmap

| Stage | Capability and work | Observable outcome |
| --- | --- | --- |
| 0 — The Blueprint | Assess the repository and run a directed Profile D deployment and `balanceOf(deployer)` against pinned Cancun REVM before extending Ferreth. | Confirm the paired runtime, mint and balance. Record executed PCs and gas at the frame and transaction boundaries. |
| 1 — The Word | `PUSH0`–`PUSH32` are implemented. The maintainer accepted The Empty Word, which completes the PUSH family. Add indexed stack operations, U256 comparisons, bitwise operations and shifts as the traced slices require them. | Fixed-cost word operations match REVM at normal and exceptional boundaries. Seven directed `PUSH0` frames also matched Cancun EELS. [Cross-check](../bitacora/2026-12-09.md#a2-directed-cancun-eels-cross-check) |
| 2 — The Memory | Define byte memory, expansion gas, frame inputs, byte output, and distinct success, revert and exceptional outcomes. Design execution bounds here as well, since memory helpers can revisit RV64 instructions. | Start with a small `MSTORE` to `RETURN` frame. Explore `CODECOPY` and returned runtime bytes with stateless init code while the memory interface is still small. |
| 3 — The Labyrinth | Map EVM byte PCs to valid destinations, implement dynamic jumps and loops, and apply the execution bounds designed alongside Memory. | A valid loop can exceed the image-word count. Invalid destinations, EVM out-of-gas, and the host watchdog have distinct outcomes. |
| 4 — The Oracle | Add `KECCAK256` once the memory interface is stable. Evaluate implementation placement against the guest/host contract. | Hash bytes and gas match REVM for empty and boundary inputs. |
| 5 — The Ledger | Establish state ownership and commit/rollback before adding storage and logs. Cover Cancun warmth, dynamic charges, and refunds as required. | A successful frame persists its effects. A reverted frame discards writes and logs and preserves unused gas. |
| 6 — The Genesis | Run full FerrumToken init code after Ledger can handle constructor writes and logs. Keep init-frame gas, code deposit and transaction accounting distinct. | Install the exact runtime and commit the expected constructor state and mint event. |
| 7 — The First Coin | Compare deployment, reads, transfers, approvals, delegated transfers, and failure paths across multiple accounts. | Exact return and revert bytes, resulting state, ordered logs, termination, and gas agree at the chosen boundary. |
| 8 — The Reckoning II | Review the new architecture and its regressions, document the verified scope, and qualify the exact release commit. | Reproducible evidence for the experimental release. |

## Architecture checkpoints

- Review memory, frame publication and execution bounds together before expanding control flow. Revisit the bounds after the first looping slice.
- Review persistence, gas settlement and rollback after the first stateful slice, before full deployment. If stateless Cancun frames are already useful and stateful work needs more time, consider an intermediate release.
- Review actual conformance and limitations before publication. Use these checkpoints to adjust the engineering sequence as evidence changes.

## Scope and validation

- Keep the compiler profile, contract source and reference fork pinned. Any expansion to proxies, arbitrary cross-contract calls or unrelated EVM coverage requires a scope decision.
- Prefer the existing fixtures, Rust tests and pinned REVM. Keep the historical Python interpreters and four-engine tooling outside default maintenance. Consider independent tools when a concrete question requires them.

## First reference result

Pinned Cancun REVM deployed the exact Profile D creation object into fresh state at zero value and installed the captured 1,488-byte runtime. The constructor emitted one mint `Transfer` from the zero address to the deployer. A new transaction against that state returned the ABI word for `10^24` from `balanceOf(deployer)`. [Profile D fixture](../../research/erc20/captures/D/ferrum-token.json) · [Directed reference test](../../crates/ferreth-conformance/tests/first_coin_reference.rs)

| Path | EVM steps | Frame gas at entry | Frame gas after RETURN | Intrinsic gas | Code deposit | Transaction gas charged |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Constructor | 297 | 908,254 | 816,794 | 91,746 | 297,600 | 480,806 |
| `balanceOf(deployer)` | 100 | 978,568 | 976,056 | 21,432 | 0 | 23,944 |

The frame samples bracket interpreter opcode execution and precede code deposit. Both transactions had zero refund. The test prints the ordered byte PCs and opcode bytes plus the distinct mnemonics for each frame.

```sh
cargo test --frozen -p ferreth-conformance --test first_coin_reference -- --nocapture
```

Both traced paths hit `MSTORE` before their first branch and later use jumps, Keccak and storage. This motivated the small straight-line `MSTORE` to `RETURN` slice, with exact bytes, frame gas and out-of-gas boundaries measured against REVM. The constructor executes `SSTORE`, `LOG3` and `CODECOPY`, while the read uses calldata dispatch and `SLOAD`. These two successful paths leave other selectors, revert, rollback and `MCOPY` coverage open.

## First Memory increment checkpoint

- **Phase 0 accepted.** The maintainer accepted the architecture
  reconnaissance. [December 9 handoff](../bitacora/2026-12-09.md)
- **Phase 1 accepted.** The maintainer independently reproduced the 26
  Cancun REVM specimens covering exact bytes and gas, expansion
  thresholds, operand failures and termination. The December 15
  resumption reproduced the focused reference and Profile D checks.
  [Phase 1 reference](../research/first-memory-reference.md) ·
  [December 15 validation](../bitacora/2026-12-15.md#validation)
- **Phase 2A formally accepted on December 15, 2026.** The final disposition
  consolidates Candidate 2, arithmetic, resource publication and the
  memory and return ABI. Existing ADD/SUB leaves are duplicated per
  occurrence. The maintainer accepted the physical-PC nonrepetition
  proof and retained the image-word budget. The memory increment
  must independently verify that property in its own linked images.
  [Final disposition](../research/first-memory-architecture.md#final-phase-2a-disposition)
  · [Leaf-bound evidence](../research/first-memory-architecture.md#physical-pc-nonrepetition-in-the-existing-image)
- **Phase 2B Checkpoint 1 accepted on December 16, 2026.** The maintainer
  accepted the layout, initialization and verified image binding.
  Checkpoint 2 was unauthorized at that handoff. Each subsequent checkpoint requires
  separate maintainer authorization. Lowering and its independent
  verification land together.
  [Checkpoint 1 evidence](../bitacora/2026-12-16.md#checkpoint-1--the-foundations)
  · [Gated implementation plan](../research/first-memory-architecture.md#proposed-phase-2b-implementation-order)
- **Phase 2B Checkpoint 2 accepted on December 16, 2026.** The maintainer
  accepted the independent **APPROVE** disposition for
  `72210ec343d8a05ca67d934dea4e668a896ee2b5`, with zero BLOCKER, MAJOR or MINOR
  findings. The review confirmed both pre-implementation conditions and
  independently reproduced 344 passed, 0 failed and 8 ignored across 42
  targets. It added CLI witnesses at `T-32` and `T-31` with `u64::MAX` gas.
  The incomplete semantic RED/GREEN history and redundant metadata reads
  are non-blocking observations. Strict Clippy, Wasm compilation and rustdoc
  are constructor-reported results.
  [Review evidence](../bitacora/2026-12-16.md#checkpoint-2-independent-review-and-acceptance)
- **Phase 2B Checkpoint 3 accepted on December 16, 2026.** The maintainer
  accepted the independent **APPROVE** disposition for
  `ea50a3f9cef22eb0373e5559d0f65eaeab947c06` with no mandatory corrections.
  The reviewer reproduced 362 passed, 0 failed and 8 ignored across 43
  targets and confirmed the first end-to-end MSTORE-to-RETURN CLI result
  and its one-gas-short boundary. The [opcode atlas](../opcodes-cancun.md)
  records 41 accepted Cancun opcodes.
  [Independent review and acceptance](../bitacora/2026-12-16.md#checkpoint-3-independent-review-and-acceptance) ·
  [CLI witness](../bitacora/2026-12-16.md#first-accepted-mstore-to-return-witness)
- **Phase 2B Checkpoint 4 and First Memory accepted on December 17, 2026.**
  The maintainer accepted the independent **APPROVE** disposition with
  zero findings for `1650dc0a7871ff82d9889f27699aabdd2828d664`.
  All four checkpoints are closed. The combined qualification links
  RF-041–RF-048 to passing regressions and establishes the combined
  image's nonrepeating execution bound, exact arithmetic-to-memory
  dataflow and distinct resource and EVM terminal outcomes.
  The accepted Linux arm64 baseline is production-identical to the
  candidate. Linux execution of the three added integration tests
  remains unverified at acceptance until CI reproduces them.
  [Acceptance and qualification limits](../bitacora/2026-12-17.md#final-maintainer-acceptance)
  · [Regression traceability](../bitacora/2026-12-17.md#regression-traceability)

  1. [The Foundations](../research/first-memory-architecture.md#checkpoint-1--the-foundations) — ABI, layout, initialization and image/configuration binding.
  2. [Verified MSTORE and resource termination](#checkpoint-2-implementation-and-qualification-plan).
  3. [Verified RETURN, owned extraction and public reporting](#checkpoint-3-implementation-and-qualification-plan).
  4. [Combined qualification](#checkpoint-4-combined-qualification-plan) — accepted and closed.

### Checkpoint 2 implementation and qualification plan

**Status — Accepted at `72210ec343d8a05ca67d934dea4e668a896ee2b5`.** The maintainer
authorized implementation after the review-condition documentation commit and
clean-worktree check. The implementation started from accepted
Checkpoint 1 at `cd074703387b682814acd94d11615462371a692d`. Use the
[accepted Checkpoint 2 contract](../research/first-memory-architecture.md#checkpoint-2--verified-mstore-and-resource-termination),
[Phase 2A disposition](../research/first-memory-architecture.md#final-phase-2a-disposition),
[ADR-001 memory layout](../adr/001-evm-guest-state-abi.md#first-coin-memory-layout-and-initialization)
and [ADR-002 execution semantics](../adr/002-cancun-evm-gas-metering.md#execution-semantics).
Scope ends at MSTORE and resource termination. RETURN, additional memory opcodes,
emulator development, performance work and housekeeping are outside this checkpoint.

The independent pre-implementation review returned **APPROVE WITH CONDITIONS**
with zero blockers, zero major findings and two minor findings. The maintainer
accepted the disposition and both conditions. The crossed precedence cases and
exact offset specimens below resolve the planning findings. Their RED/GREEN
execution is part of implementation qualification.

#### TDD increments

Capture RED on the missing behavior, then GREEN on the verified execution path.
Record pre-existing passing cases as baseline evidence. Land lowering and its
independent final-image verification together, including the resource publisher.

1. **Admission, operand preflight and continuation.** Extend `evm/decoder.rs`,
   `compiler/symbolic.rs` and the RV64 opcode and verifier modules for `0x52`.
   Test the compact and offset-bearing decode, `0x52` inside PUSH data, first STOP,
   implicit EOF, trailing unsupported bytes after STOP and continued rejection of
   reachable RETURN and other unsupported opcodes. Verify deterministic
   occurrence-local labels and continuation into another MSTORE, ordinary opcode
   or normal publisher. Charge 3 unsigned before the depth-two guard and any
   operand read. The top word is the offset and the next word is the value. Test
   the following crossed cases with a malformed offset containing an upper-limb
   bit. At depths one and two, gas 2 reaches static OOG without an operand read
   or static debit. At depth one, gas 3 debits static gas and reaches underflow
   without an operand read. At depth two, gas 3 debits static gas and reaches the
   full-width rejection after the depth check. Include depth zero at gas 2 and 3.
   Observe the verified paths before publisher settlement to distinguish static
   OOG from range OOG. Check that every failure preserves `s1`, live operand
   slots, active words and prior memory, with no dynamic debit. Verify read and
   write dominance against final words and executed instruction paths. With
   depth two, reject a nonzero bit in each upper offset limb even when its low limb
   appears valid. Keep all four value limbs. Include maximal U256, low-limb
   `u64::MAX` and an end that would exceed U256. Check surviving stack prefixes,
   `s0`, native `sp` and `ra`. Only the success edge retreats `s1` by 64 bytes.
2. **Exact charging and ISA qualification.** Let `C(w)=3w+floor(w²/512)`.
   Starting from zero, telescoping expansion debits prove
   `C(w)+remaining <= initial_limit`. Let `W=97_184_015_231` be the last word
   count with `C(W) <= u64::MAX` and `T=32*W`. After upper-limb validation,
   check `offset <= T-32` before computing the exclusive end. Check rounded
   `w' = max(w, ceil(end/32))`. Reuse has zero expansion debit. Growth computes
   `C(w')-C(w)` inline using both halves of each unsigned square and floors each
   total separately. Verify the `(hi << 55) | (lo >> 9)` reconstruction, fit of
   both totals and their difference, unsigned sufficiency and equality. Use a
   test-side `u128` oracle independent of the emitter and verifier. Cover rounding,
   22 to 23 words, reuse, `2^32 ± 1`, `W ± 1`, gas around `2^63` and
   `u64::MAX`, exact and one-short budgets, and deterministic sampled counts.
   Assemble and execute `MUL`, `MULHU` and `SB` with locked asm-rs `0.2.0`
   and ferrum-rv v0.2.0 at `552f7f9ca0894bedaa683d220bb20a0ce3606c41`.
   Check words and results, including a high-bit operand to distinguish unsigned
   multiplication. In an actual verified image, seed an empty-memory frame for
   `w'=2^32`, offset `137_438_953_440`. Budgets `36_028_809_903_865_858`
   and `36_028_809_903_865_859` yield OOG and a typed capacity error respectively.
   This executes a nonzero high product half without writing at the large offset.
   At `T-32` the exclusive end is `T` and the range guard admits `W` words.
   Require OOG at `C(W)+2` and a `W`-word capacity request at `C(W)+3` and
   `u64::MAX`. At `T-31` the exclusive end would be `T+1`. With `u64::MAX`,
   require range OOG before forming the end or evaluating expansion or capacity.
3. **Capacity, active words and byte effects.** Bind `K=floor(B/32)` from the
   validated window to the verified image. Only the affordable edge checks
   `w' <= K`. Only its success edge debits the dynamic charge once or takes the
   verified zero-delta path, forms the physical address and writes memory. Verify
   32 increasing-address `SB` operations, with bytes from the four little-endian
   value limbs in big-endian order. Commit the monotone active word count at
   metadata `+0x38` on growth and retire both inputs. Exercise aligned and
   unaligned addresses, 31/32/33 byte edges, a 4 KiB page crossing, same-offset
   and both directions of overlap including zero overwrites, zero gaps and
   padding, fresh zeroing after a dirty frame, and exact fit and one-byte overrun
   in canonical and directed windows. Use 64- and 65-byte windows to show the
   effect of rounding down and reject a mismatched binding even at equal `K`.
   With two words active, a store at offset 33 with 5 or 6 gas at opcode entry
   must produce EVM OOG or a three-word capacity request respectively. Check
   both operands, earlier bytes and two active words at the boundary. At the
   resource boundary live gas is 3 and the dynamic debit has not occurred.
4. **Typed terminal route.** Extend `compiler/publisher.rs`, `VerifiedImage`,
   `rv64/guest.rs` and `orchestrator.rs`. Bind checked publisher roles and PCs
   alongside the bytes and window. Match the first stage's observed entry and
   require successful second-stage completion at pre-fetch `EXIT_PC`. The
   resource publisher's sole store writes `+0x30` with tag bit 63, reserved
   bits 62–37 clear and the request in bits 36–0. Status stays `RUNNING`.
   Before ordinary result decoding, validate the route, tag, status and
   `K < requested_words <= W`. EVM publishers leave the marker zero and keep
   their status-last and gas settlement rules. Use a typed `OrchestratorError`
   carrying requested and available words. The existing CLI error path must
   exit with failure and report that diagnostic without final stack or settled
   gas. Preserve the meaning of the legacy exceptional publisher count and
   include resource in the verified stop list and image-word budget. Test
   absent, stale and malformed markers, wrong roles and status, impossible
   counts, metadata read failures, wrong sentinel and executor fault or cutoff
   before the sentinel, including after a marker store. Execution failures take
   precedence over metadata. None of these failures yields a completed frame.
5. **Independent linked-image and bound qualification.** Work from the
   canonical decoded stream and validated ABI/window, independently of emitted
   fragment metadata. Verify every memory-fragment and publisher word, actual
   branch successors and fallthrough, guard dominance and polarity, scratch
   definitions at joins, exact addresses, byte and metadata writes, and terminal
   count dataflow. Preserve all legacy layout and transfer checks. Mutate final
   words across each category, including width checks, multiply operands or
   result halves, shifts, rounding, subtraction, equality, capacity constant,
   scratch liveness, value limb, store width and address, active-size writer,
   extra store, marker order, publisher target and sentinel jump. Include
   coherent mutations of bytes and their symbolic declarations. Require rejection
   for guard bypass, cycle, cross-fragment entry or wrong ADD/SUB leaf return.
   Derive the graph over physical PCs, resolving each per-occurrence arithmetic
   leaf to its own continuation. Use local conditional branches and verified
   far jumps where needed. Exercise branch reach, the largest admitted mixed
   layout and the first oversize layout. Check the 262,143-word reservation
   boundary directly if the fragment sizes skip it. Witness nonrepetition and
   exact body/publisher counts for
   mixed and repeated memory operations, both growth and reuse, normal, OOG,
   underflow and resource routes. Keep `N=image_bytes/4`, with stage two receiving
   `N-body_steps`. The publisher entry is counted only in stage two. The sentinel
   is excluded from both counts.
6. **Cancun differential and regression closure.** Use the existing direct
   frame harness and lockfile (`revm` `43.0.3`, `revm-interpreter` `43.0.2`).
   Compare identical bytecode, bottom-to-top initial stack, budget and fresh
   memory under Cancun. Use M03/M04 at 11/10 gas, M09/M10 and an 86/85-gas
   pair on M10 for the exact/one-short 22-to-23-word delta, M13–M15, M25 and M26.
   Run STOP/EOF adaptations of the
   store prefixes in M07/M08/M11/M12. Compare termination, settled remaining
   and gross gas, successful stack, active extent and exact bytes. Use a
   private test observation of verified guest memory before disposal to check
   bytes and active words. Compare post-store GAS with REVM and test funded and
   unfunded second-store growth over a populated prefix. Record raw REVM gas,
   PC, stack, memory and exception labels. Normalize exceptional gas to zero
   under the accepted settlement rule and assert Ferreth's preserved failure
   state directly. Qualify capacity stops and extreme arithmetic against the
   architectural predicates and exact oracle. The pinned REVM saturation at
   `2^32` words and host backing differences limit those differential cases.
   Keep the original 26 reference cases as regressions.

#### Acceptance

- Trace RF-041–RF-043 and RF-045–RF-048 to passing store, capacity, publication
  and bound regressions. Record fixtures, budgets, raw and settled observations,
  RED/GREEN results, limitations and tested revision in the handoff.
- Pass focused compiler and differential tests, frozen workspace regressions,
  formatting, strict Clippy, Wasm compiler-library build and documentation
  checks. Report native execution and target build evidence separately, including
  skipped tests and the existing process-level contiguous allocator limitation.
- Update ADR-001 and ADR-002 to record the implemented part of the accepted
  contract. Update the Cancun coverage matrix in the same increment. Preserve
  the 88-byte initializer, 48-byte prefix, fresh contiguous frames, bytecode-only
  public compilation, full `u64` entry budget and unchanged lockfile. Leave
  Checkpoint 3 gated. Any concrete blocker to an accepted invariant requires
  evidence and maintainer review before changing the contract.

The accepted increment includes lowering, host interpretation and independent
verification. Evidence covers the crossed preflight paths, exact range edges,
differential specimens and linked-image mutations.
[Qualification and remaining limits](../bitacora/2026-12-16.md#checkpoint-2-qualification)

### Checkpoint 3 implementation and qualification plan

**Status — Accepted at `ea50a3f9cef22eb0373e5559d0f65eaeab947c06`.**
The maintainer authorized implementation on
`78638830c5b2cba6793772496d2d2babaf92432c`. The scope followed the
[accepted Checkpoint 3 contract](../research/first-memory-architecture.md#checkpoint-3--verified-return-owned-extraction-and-public-reporting)
and ADRs [001](../adr/001-evm-guest-state-abi.md) and
[002](../adr/002-cancun-evm-gas-metering.md). Keep MSTORE lowering and
verification intact. Reuse the window binding, fresh backing, resource route,
and inline cost arithmetic pattern. Keep RETURN preflight local.

1. **Admission and empty RETURN.** Admit terminal `0xf3` in both execution
   decoders, preserving offsets, PUSH parsing, and reachable-unsupported
   diagnostics. Test the terminal cut and actual guest behavior separately.
   At zero static cost, check depth two before operand loads. Test all four
   length limbs before using offset. Empty RETURN retires both operands,
   leaves gas and active words unchanged, and publishes relative range
   `(0,0)` even with maximal U256 offset. Include zero gas, insufficient
   depth, a surviving stack prefix, and preceding writes.
2. **Nonempty range and charging.** Check both operands' upper limbs,
   `length <= T` and `offset <= T-length` before forming the end, with
   `T=32*97_184_015_231`. Round the end, take the maximum with active words,
   and check exact unsigned expansion affordability before rounded capacity.
   Use both square halves and independently floor each total. Equality
   succeeds. Only successful preflight debits expansion, commits growth and
   retires operands. Reuse costs zero. Exceptions settle gas and preserve
   failing operands and earlier memory effects. Affordable capacity failure
   follows the existing typed resource route without expansion debit.
   Test upper limbs, carry, the T boundary, word rounding, 22-to-23 words,
   the high product half, unsigned gas, and 64/65-byte window boundaries
   against independent exact integers.
3. **Publication, ownership and reporting.** Bind the distinct RETURN
   publisher to verified bytes and the two-stage stop list. STOP/EOF and
   RETURN publish reason 1 and 2 respectively, with exact relative range
   before normal status and sentinel transfer. Exceptions expose no success
   reason. Validate observed route, sentinel, metadata, gas, stack and
   checked active/usable and host representation bounds before allocation.
   Use fallible owned extraction via existing backend reads. Inject bounded
   allocation and partial read failures, and malformed publication, without
   exhausting host memory. Keep typed outcomes for extraction, metadata,
   resource and execution errors. Test ownership after executor disposal
   and public Rust and streamed CLI output including empty RETURN. Keep
   the CLI budget default and existing frame result conventions.
4. **Final image and bound.** Land lowering with independent final-image
   verification derived from decoded bytecode and the validated ABI/window.
   Check words, successors, guard order, register definitions, output
   dataflow, confinement, publisher stores, and terminal transfer. Mutate
   linked words including coherent declaration changes. Reject bypasses,
   cycles, cross-fragment entries and wrong leaf returns. Test branch reach,
   code reservation boundaries, distinct physical PCs across terminal
   paths, and exact split counts. Preserve the single image-word budget,
   charging the publisher entry in stage two and excluding the sentinel.

For every increment, capture a genuine semantic RED and its GREEN, with
baseline and diagnostic outcomes distinguished from admission failures. Use
locked Cancun direct frames (REVM 43.0.3, interpreter 43.0.2), comparing
reason, exact bytes, settled gas and stack from the same execution where
possible. Identify any separate observations and preserve raw diagnostic
evidence. Include M01/M02, M05–M08, M11/M12, M16–M26 and the existing
reference and MSTORE regressions. Use the architectural oracle for extreme
arithmetic and capacity cases beyond the comparable reference domain.

Acceptance requires traceable RF-041–RF-044 and RF-046–RF-048 regressions
and RF-045 boundary evidence. Run focused and frozen workspace tests,
formatting, strict Clippy, Wasm library compilation and rustdoc. Record
commands, RED/GREEN evidence, structural diffstat, fragment and publisher
sizes, API changes, lockfile comparison and limitations. Update ADRs, the
Cancun opcode matrix, CLI runbook and bitácora with the qualified scope.
Submit the candidate for maintainer acceptance.

The accepted increment adds the verified opcode, publication, owned
extraction and reporting described above. At Checkpoint 3 closure, the
next action was maintainer review of the Combined Qualification contract.
Checkpoint 4 subsequently closed the First Memory increment. ERC-20
conformance remains open.
[Implementation evidence](../bitacora/2026-12-16.md#checkpoint-3-qualification) ·
[Qualification limits](../bitacora/2026-12-16.md#qualification-limits)

### Checkpoint 4 Combined qualification plan

**Status — Accepted and closed on December 17, 2026, at
`1650dc0a7871ff82d9889f27699aabdd2828d664`.**

The maintainer approved the [Combined Qualification contract](../research/first-memory-architecture.md#checkpoint-4--combined-qualification)
with a focused integration and evidence-reconciliation scope on
`6908033d9a610712c632b7ee4a5a78b95c1bb9dd`. The three accepted checkpoints
carry forward their existing qualification evidence. The approved conditions
require distinguishing illegal out-of-image transfers from the verified
publisher-to-sentinel route, inspecting existing Linux arm64 CI before
additional platform work, and freezing an identifiable candidate before
independent review. Report newly discovered semantic or architectural gaps
to the maintainer before expanding scope.

- Exercise arithmetic results flowing directly into MSTORE and RETURN in
  a single image, with exact and one-short frame budgets and affordable
  growth beyond a small verified window. Compare the canonical cases
  with pinned direct Cancun REVM.
- Reuse the accepted memory, publication, arithmetic, mutation and
  reservation-boundary regressions. Add integrated mutations for illegal
  transfers and inspect the actual combined image's physical-PC graph,
  including all publisher roles and the remaining-budget handoff.
- Reconcile RF-041–RF-048 with the implemented passing regressions.
  Reuse Linux CI evidence from the production-identical starting
  revision, qualify the new integration tests on Darwin arm64, and
  retain the Wasm compiler-library check.
- Record focused and frozen workspace outcomes, formatting, strict Clippy,
  rustdoc, target coverage, lockfile and known limitations with the candidate.
  The maintainer accepts the existing process-level failure of contiguous
  1 GiB backing allocation within the current experimental scope.
  Large-output allocation behavior, downstream enum compatibility,
  redundant metadata reads, historical RED/GREEN gaps and otherwise
  deferred observations retain their prior dispositions.

The maintainer accepted the frozen candidate following independent
**APPROVE** with zero findings. The three new regressions and the carried
evidence cover RF-041–RF-048, and the existing qualification limitations
and deferred observations retain their dispositions. The Linux arm64
baseline run was accepted, with execution of the three new integration
tests on Linux unverified at the acceptance gate until CI reproduces
them. The maintainer authorized publication of the accepted commits and
the documentation closure. First Memory is closed within the accepted
experimental scope. Full FerrumToken conformance, production readiness
and subsequent opcode implementation remain separately gated.
[Candidate evidence and reproduction](../bitacora/2026-12-17.md) ·
[Final acceptance](../bitacora/2026-12-17.md#final-maintainer-acceptance)
