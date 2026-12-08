# The Abyss — AUD-008 executor fault boundaries

Status and baseline — **The Abyss is complete.** On 2026-12-07 the maintainer accepted The Return and marked **AUD-008 RESOLVED** for the five qualified DRAM boundary faults and Ferreth's currently supported canonical execution path. Phase 0 began on Ferreth `ab754b3e4cabe9482f13cb2dd2504d2e6732b728`; Phase 4 qualified the working-tree integration on `fix/the-return` at `a2451158be856f02b708b4298cdc5ebcdf433b3e`. [Audit follow-up](../../research/audits/v0.2.0/README.md#15-follow-up--aud-008-phase-4-the-return-2026-12-07)

## Research question

Do the original AUD-008 executor and memory-boundary observations still reproduce after the accepted AUD-002 migration, and which layer should own any correction? Separate compiler-generated, verified Ferreth images from raw RV64 images passed directly to the public executor interface.

Success criteria were an exact lock and source identity, a compiler-path positive control, raw boundary controls on both sides of DRAM's end, isolated reproduction of panic-prone cases, and explicit classification of architectural faults, host errors, instruction-budget exhaustion, and guest terminal publication.

## Hypotheses

- H1 — The inclusive bus dispatch at `DRAM_END` still routes a one-past-end access into the 1 GiB DRAM vector, and a width that crosses the end can panic.
- H2 — The accepted AUD-002 headless constructor changed UART lifecycle only; it did not alter guest memory or instruction semantics.
- H3 — The final-image verifier protects canonical compiler output, but does not protect direct callers of `Rv64Executor`.
- H4 — Some original “leniencies” are valid RV64C or optional execution-environment behavior, while reserved SLLI bits are a distinct decoder correctness issue.

## Methodology

The relevant baseline facts are:

| Item | Observed identity |
|---|---|
| Ferreth revision | `ab754b3e4cabe9482f13cb2dd2504d2e6732b728` (`main`, equal to local `origin/main`) |
| Workspace `Cargo.lock` SHA-256 | `75aea1ee95a32311ffe79878b63d65c40212bbf07929134e027ac27bfb92b971` |
| Locked emulator | `rvemu 0.0.11`, `https://github.com/josemariasosa/ferrum-rv.git?tag=ferrum-rv-v0.1.0#c484893f501086c37c0a6ef6ca2441d49c944e76` |
| Ferrum-rv sibling | Clean `ferrum-rv` branch at `c484893f501086c37c0a6ef6ca2441d49c944e76`; local release tag `ferrum-rv-v0.1.0` points to the same commit |
| Host and tools | Darwin arm64; Rust/Cargo 1.98.1; DTC 1.8.1 |
| Latest canonical Ferreth CI | [Run 47963677891](https://github.com/josemariasosa/ferreth/actions/runs/47963677891), `Ferreth CI`, success on the baseline SHA |

The accepted Frontier implementation at `d7ed61ebe3f10324dc0b582ec4b937bba819f25a` is an ancestor of this baseline. The maintainer acceptance is recorded in [the December 7 bitácora](../bitacora/2026-12-07.md#a8-the-frontier--maintainer-acceptance). AUD-002 remains resolved only for the canonical native headless executor; see [RF-037](the-four-engines.md) and the [AUD-002 acceptance](../../research/audits/v0.2.0/README.md#11-follow-up--aud-002-acceptance-on-2026-12-02).

The retained lab is a test-only probe using Ferreth's existing public `Rv64Executor` interface. Each specimen runs in a fresh child process so Rust panics do not suppress later observations. The canonical positive control calls `execute_guest_evm_bytecode`; the raw cases call the executor directly and intentionally do not claim verifier provenance. No production Ferreth or ferrum-rv source, manifest, or lockfile was changed. The exact command and full output are in the [laboratory record](../../research/audits/v0.2.0/abyss/README.md).

Executed from the Ferreth repository root:

```sh
cargo test --frozen -p ferreth-compiler --test rv64_executor -- --test-threads=1
cargo test --frozen -p ferreth-compiler --test aud008_abyss -- \
  --ignored --exact run_laboratory --nocapture --test-threads=1
```

The first command passed all 9 existing executor tests. The laboratory command exited 0 with one parent test passing; it launched 19 child specimens sequentially. Fourteen children exited 0. Five deliberately exposed the baseline bounds panic and exited 101; the capture checks the panic diagnostic as well as the child status. See [raw output](../../research/audits/v0.2.0/abyss/phase-0-output.txt).

## Results

### Source-derived boundary behavior

At the pinned revision, `DRAM_BASE` is `0x80000000`, `DRAM_SIZE` is `0x40000000`, and `DRAM_END` is `0xc0000000`, the exclusive end of the allocated vector. `Bus::read` and `Bus::write` dispatch using `DRAM_BASE..=DRAM_END`, and dispatch based on the starting address only. `Dram::read` and `Dram::write` select a byte width but use direct vector indexing without checking the complete access range. This agrees with the original lead and predicts both the one-past access and crossing-width failure. See the pinned [bus.rs](https://github.com/josemariasosa/ferrum-rv/blob/c484893f501086c37c0a6ef6ca2441d49c944e76/src/bus.rs#L43-L111) and [dram.rs](https://github.com/josemariasosa/ferrum-rv/blob/c484893f501086c37c0a6ef6ca2441d49c944e76/src/dram.rs#L8-L113).

The same inclusive `..=` dispatch pattern appears in the bus's MROM, CLINT, PLIC, UART and virtio ranges. This experiment dynamically tested DRAM only; it does not establish that each peripheral end has the same runtime consequence.

Instruction fetch uses the bus for halfword and word reads. A returned bus error is converted to `InstructionAccessFault`, but an indexing panic never returns through that conversion. `Cpu::execute_general` advances the PC by four before decoding/executing an ordinary instruction; exceptions are returned as `Err`. Ferreth's executor adapter maps returned exceptions to `ExecutorError::ExecutionFault`, but does not invoke ferrum-rv's trap handler. See pinned [cpu.rs fetch and dispatch](https://github.com/josemariasosa/ferrum-rv/blob/c484893f501086c37c0a6ef6ca2441d49c944e76/src/cpu.rs#L565-L623), [general instruction PC update](https://github.com/josemariasosa/ferrum-rv/blob/c484893f501086c37c0a6ef6ca2441d49c944e76/src/cpu.rs#L1204-L1210), and [executor/rvemu.rs](../../crates/ferreth-compiler/src/rv64/executor/rvemu.rs).

### Specimen outcomes

The printed image bytes, initial register values, initial memory bytes, instruction limits, result values and child exit codes are retained in the raw capture.

| Trust/input class and specimen | Expected behavior | Observed behavior |
|---|---|---|
| Verified EVM image `602a00`, empty stack, gas 3 | Normal terminal publication with stack `[42]`, gas used 3 | Normal publication; 27 RV64 instructions; child exit 0. Full generated image and initial state are in the capture. |
| Raw `ADDI x5,x0,42; JAL x0,EXIT_PC` | `ExecutionReport` at `EXIT_PC`, x5=42 | Two instructions, x5=42; child exit 0. |
| Raw `LBU` at `DRAM_END-1`, byte initialized to `0xa5` | Read the final allocated byte without panic | Succeeded with x6=`0xa5`; child exit 0. |
| Raw `SB` at `DRAM_END-1`, x6=`0x5a` | Write the final allocated byte without panic | Succeeded; readback=`0x5a`; child exit 0. |
| Raw `LD` at `DRAM_END-8`, bytes `11..18` | Read the final allocated doubleword | Succeeded with x6=`0x1817161514131211`; child exit 0. |
| Raw misaligned `LD` at `DRAM_BASE+0x2001` | EEI may either complete or raise a misaligned-load exception | Completed with x6=`0x1817161514131211`; child exit 0. This is not a defect by itself. |
| Raw `LD` at `DRAM_END+8` | Return `LoadAccessFault`, not panic | `ExecutionFault` with `LoadAccessFault`, zero completed instructions; child exit 0. |
| Raw `SD` at `DRAM_END+8` | Return `StoreAMOAccessFault`, not panic | `ExecutionFault` with `StoreAMOAccessFault`, zero completed instructions; child exit 0. |
| Raw `LBU` at `DRAM_END` | Return `LoadAccessFault`, not panic | Rust bounds panic at index/length `1,073,741,824`; child exit 101. |
| Raw `LD` at `DRAM_END-4` | Return `LoadAccessFault` for the crossing access | Rust bounds panic at index/length `1,073,741,824`; child exit 101. |
| Raw `SB` at `DRAM_END` | Return `StoreAMOAccessFault`, not panic | Rust bounds panic at index/length `1,073,741,824`; child exit 101. |
| Raw `SD` at `DRAM_END-4` | Return `StoreAMOAccessFault` for the crossing access | Rust bounds panic at index/length `1,073,741,824`; child exit 101. |
| Raw JAL from `DRAM_END-4` to `DRAM_END` | Return `InstructionAccessFault`, not panic | Fetch panicked in `Dram::read32`; child exit 101. |
| Raw SLLI with `funct6=1` | Raise `IllegalInstruction` | Executed and reached sentinel; two instructions completed; child exit 0. |
| Raw JAL to 2-mod-4 `C.NOP` | Valid RV64C halfword target executes and reaches sentinel | Three instructions completed; child exit 0. |
| Raw valid `FENCE` | Accepted under the sequential test execution model | Executed and reached sentinel; child exit 0. Full ordering semantics were not measured. |
| Raw M-mode `CSRRS x6,mstatus,x0` | Complete and return the prior `mstatus` in x6 | Completed with x6=0; child exit 0. |
| Raw `EBREAK` | Surface architectural breakpoint distinctly from guest publication | `ExecutionFault` with `Breakpoint`, zero completed instructions; child exit 0. |
| Raw `JAL x0,0`, limit 3 | Return bounded `InstructionLimitExceeded`, not successful completion | `InstructionLimitExceeded { limit: 3, executed_instructions: 3 }`; child exit 0. |

The existing adapter checks still reject host-initiated read/write ranges outside DRAM, including a range that crosses its end. Those checks do not mediate effective addresses used by guest load/store instructions. The retained regression for those host-side checks passed in the 9-test executor suite.

### Original AUD-008 disposition

The original [AUD-008 finding](../../research/audits/v0.2.0/findings.md#aud-008--rvemu-leniencies-and-an-inclusive-bound-dram-panic-could-mask-or-crash-on-a-bad-image-low-del--src) reports the inclusive bus range and a delegated panic witness, plus acceptance of misaligned `LD`, 2-mod-4 targets, compressed instructions, a reserved SLLI `funct6`, and CSR/FENCE instructions. Its runtime probe and exact original commands were not retained, so this is an independent reconstruction from the claims, not a byte-for-byte replay of the original witness.

- **Confirmed, still present after AUD-002:** the DRAM endpoint bug and host panic reproduce on the exact pinned ferrum-rv commit. The headless constructor changes UART input-thread behavior, not the bus, DRAM, or CPU implementation.
- **Confirmed decoder issue:** the reserved SLLI `funct6` encoding executes. The pinned CPU decoder computes `funct6` but does not validate it in the SLLI arm. A corrected RV64I decoder should reject reserved encodings. Related immediate-shift legality, including SLLIW's reserved `imm[5]`, requires review in the same decoder pass.
- **Observed but not a defect by itself:** misaligned data access can be supported by an execution environment; the supported compiler emits aligned accesses. RV64C permits halfword-aligned instruction targets, and the raw 2-mod-4 target is a legal compressed-instruction case. The Ferreth generator/verifier deliberately admits its narrower four-byte-aligned, non-compressed image format.
- **Not evidence of illegal acceptance:** the tested FENCE and M-mode CSRRS encodings are valid instructions. This does not test invalid CSR privilege/read-only accesses or establish complete CSR/FENCE conformance.
- **Source-derived, not externally observable through this adapter:** the PC advances before a returned general-instruction exception. The executor exposes an error and does not expose its internal PC or take the trap; the current orchestrator discards the executor after the frame. No guest-visible PC defect was reproduced.
- **Correctly distinguished host outcomes:** returned architectural exceptions become host `ExecutionFault`s; invalid host memory-helper ranges become `MemoryOutOfRange`; bounded loops become `InstructionLimitExceeded`; Rust bounds panics are a separate failure mode. Only successful canonical sentinel arrival proceeds to guest result validation/publication.
- **Historical mitigation remains limited:** the original finding records 11,811 verified images checked by a strict Python interpreter. This run did not repeat that corpus. Such coverage does not protect raw images passed directly to `Rv64Executor`.

## Findings

**RF-039 — Pinned ferrum-rv panics for guest DRAM accesses at or across the exclusive end.** The bus includes `DRAM_END` in a one-address dispatch range while DRAM storage uses unchecked width-dependent vector indexes. Raw guest loads, stores and fetches can therefore panic instead of returning architectural access faults. Boundary-adjacent positive controls pass. This was reproduced on the exact locked dependency.

**RF-040 — Pinned ferrum-rv executes a reserved RV64I SLLI encoding.** The decoder ignores the reserved `funct6` field in the SLLI arm. The raw specimen executed instead of raising `IllegalInstruction`. The compiler's final-image verifier rejects arbitrary instruction words and keeps this out of currently generated images, but direct low-level executor callers are not verified.

The upstream [d0iasm/rvemu#26](https://github.com/d0iasm/rvemu/issues/26) report is **confirmed for the pinned fork's DRAM dispatch**. Its hypothesis precisely matches the fork's constants and `..=` range, and the endpoint/crossing controls reproduce the predicted panic. The upstream report did not itself establish a runtime panic; the retained lab now does for DRAM. Peripheral end behavior remains untested.

## Conclusions and limitations

This section and the following proposed phases and regression requirements
record the Phase 0 assessment under v0.1.0. The accepted downstream
implementation and verification status is recorded in [The Return](#phase-4--the-return).

The upstream issue applies to the pinned ferrum-rv fork. Two fork-owned correctness defects are reproduced for raw RV64 images: panic-prone DRAM boundary access and acceptance of a reserved SLLI encoding. The present compiler-generated, verified path completed its positive control and no evidence shows that canonical images can reach either defect. AUD-008 therefore remains low severity and non-blocking for the current opcode subset, but the raw public executor contract is affected.

The smallest defensible remediation belongs primarily in **ferrum-rv**:

1. Use exclusive region ends for bus dispatch and validate the complete checked access interval `[address, address + width)` before indexing DRAM. Return the appropriate load/store access fault on invalid ranges. Ensure fetch translates such failures to `InstructionAccessFault`; audit equivalent end/width behavior in other mapped regions, including ROM.
2. Validate RV64I immediate-shift reserved bits before execution. Return `IllegalInstruction` for invalid SLLI encodings and audit related shift-immediate encodings.
3. Keep Ferreth's existing host-side half-open checks and canonical final-image verification. They protect host helpers and generated images, respectively, but cannot repair arbitrary guest effective addresses. No adapter-level catch-all panic conversion or executor redesign is recommended.
4. No compiler/orchestrator production correction is evidenced for the current generated images. Add focused downstream regressions only when integrating an accepted fork release.

### Proposed implementation and release phases

1. **Maintainer review (this checkpoint):** accept, narrow, or reject RF-039/RF-040 and the proposed raw-image scope. No implementation is authorized by this report.
2. **Separate ferrum-rv change:** add focused tests for half-open dispatch, checked access widths, fetch fault classification, last-valid-byte/word controls, and reserved SLLI plus related shift-immediate encodings. Review the other mapped region ends and ensure panic-free access on all paths.
3. **New ferrum-rv release:** after fork review and tests, publish an immutable new version/tag (for example a patch release if maintainers agree). Never move or reassign `ferrum-rv-v0.1.0`.
4. **Ferreth integration, separately authorized:** update the exact tag and workspace lock to the new commit; retain the raw executor regressions and canonical verified positive control. Re-run focused tests and CI before considering broader qualification.

### Permanent regression requirements

| Requirement | Expected outcome | Status |
|---|---|---|
| Last in-range read/write at width 1, 2, 4 and 8 | Succeeds with exact bytes and no panic | Documented; not implemented against a corrected fork |
| Access at `DRAM_END` and each width crossing the boundary, for read and write | Returns architectural access fault; never panics or mutates out-of-range memory | Documented; current raw cases reproduce the defect |
| Fetch at one-past-end and across a fetch boundary | Returns `InstructionAccessFault`; never panics | Documented; current raw case reproduces the defect |
| Ordinary unmapped address and checked host helper ranges | Architectural fault is surfaced as `ExecutionFault`; host access is `MemoryOutOfRange` | Existing behavior and controls pass |
| Legal and reserved RV64I SLLI/SRLI/SRAI and RV64W shift-immediate encodings | Legal encodings execute; reserved encodings return `IllegalInstruction` | Documented; current SLLI witness reproduces acceptance |
| Canonical verified EVM image | Same terminal class, published stack/gas, and sentinel completion | Positive control passes; retain unchanged across dependency upgrade |
| Bounded nontermination and architectural exception | Distinct `InstructionLimitExceeded` and `ExecutionFault`; neither masquerades as guest publication | Existing and lab controls pass |

These are regression requirements, not tests of a corrected implementation. No production correction or permanent upstream-fix regression has been made in this increment.

## Implications for Ferreth

The new ferrum-rv release is **justified**, but is not a prerequisite for the current compiler-supported images or the next opcode solely on the evidence here. It is justified before Ferreth advertises the low-level executor as safely handling arbitrary RV64 images: the current public raw-image interface can deterministically panic the host process, and the pinned decoder accepts a reserved encoding.

Acceptance should require: source and tests at the proposed fork commit; no panic on all tested access widths and fetch cases; correct architectural access-fault/illegal-instruction outcomes; preserved normal verified-image output and instruction counts; a new immutable tag and matching lock identity; and explicit maintainer review before Ferreth dependency integration. AUD-002 remains closed within its accepted native headless scope. AUD-004 remains open. This experiment did not run full release qualification, Linux runtime, WASM runtime, a full ISA compliance suite, or a full device-boundary sweep.

## References and reproduction

- Original audit: [AUD-008](../../research/audits/v0.2.0/findings.md#aud-008--rvemu-leniencies-and-an-inclusive-bound-dram-panic-could-mask-or-crash-on-a-bad-image-low-del--src).
- Upstream lead: [d0iasm/rvemu#26](https://github.com/d0iasm/rvemu/issues/26).
- Pinned dependency: [ferrum-rv `bus.rs`](https://github.com/josemariasosa/ferrum-rv/blob/c484893f501086c37c0a6ef6ca2441d49c944e76/src/bus.rs), [dram.rs](https://github.com/josemariasosa/ferrum-rv/blob/c484893f501086c37c0a6ef6ca2441d49c944e76/src/dram.rs), [cpu.rs](https://github.com/josemariasosa/ferrum-rv/blob/c484893f501086c37c0a6ef6ca2441d49c944e76/src/cpu.rs).
- Ferreth adapter and execution: [RvemuExecutor](../../crates/ferreth-compiler/src/rv64/executor/rvemu.rs), [public executor contract](../../crates/ferreth-compiler/src/rv64/executor/mod.rs), [final-image verifier](../../crates/ferreth-compiler/src/rv64/verify.rs), and [canonical orchestrator](../../crates/ferreth-compiler/src/orchestrator.rs).
- Reproduction source and raw captures: [AUD-008 lab](../../research/audits/v0.2.0/abyss/README.md), [ignored integration probe](../../crates/ferreth-compiler/tests/aud008_abyss.rs), and [Phase 0 output](../../research/audits/v0.2.0/abyss/phase-0-output.txt).

## Phase 4 — The Return

### Baseline and provenance

The requested `fix/the-return` branch was at base commit
`a2451158be856f02b708b4298cdc5ebcdf433b3e`. The worktree was **not clean at
session start**: the compiler manifest, workspace lock and executor test already
contained the v0.1.1 integration and five regression tests. These exact changes
were inspected and preserved; the clean-worktree acceptance item was therefore
not met at the initial checkpoint.

The original workspace lock digest was
`75aea1ee95a32311ffe79878b63d65c40212bbf07929134e027ac27bfb92b971`. The old
identity was `rvemu 0.0.11`, tag `ferrum-rv-v0.1.0`, commit
`c484893f501086c37c0a6ef6ca2441d49c944e76`. The new tag was checked directly
with `git ls-remote`: annotated tag object
`64dfbdd7404224092ae65ba514df8087075af7cd`, peeled commit
`193d7acc25321b19d45fc742c1884beea698db50`. The sibling ferrum-rv checkout was
clean on branch `ferrum-rv` at
`bfcb5a13ee8eab37f629178d18e26663688f7db3`; its local release tag agrees with
the remotely verified object and is immutable. The published tag's manifest
keeps package version `0.0.11`. Its retained
`FIRST-CUT.md` and `tests/dram_boundary.rs` were inspected; the latter includes
fault, width, end-access, misalignment and no-partial-write coverage.

The resulting workspace lock digest is
`f5f948e67942c2cbb1618daf296bdeaf47812d74b437eb3c3c0bf02484eb1466`. The lock
diff is exactly the single `rvemu` source line; its package version and listed
dependency edges are unchanged. Manifest diff changes only the Git tag.
`cargo metadata` snapshots before and after the integration retained the same
336 package identities (295 distinct package names), compiler version `0.2.0`,
all resolved dependency edges and enabled features after normalizing the rvemu
tag, commit and checkout path. No production executor source was changed.

The provenance and final graph checks were:

```sh
git show HEAD:Cargo.lock | shasum -a 256
git ls-remote --exit-code https://github.com/josemariasosa/ferrum-rv.git \
  'refs/tags/ferrum-rv-v0.1.1*'
cargo tree --frozen -i rvemu
cargo metadata --frozen --format-version 1 \
  > target/the-return/v1.1-final/metadata-final.json
shasum -a 256 Cargo.lock
```

### Permanent regressions and RED/GREEN

The five tests in `crates/ferreth-compiler/tests/rv64_executor.rs` are
independently runnable and require host-facing `ExecutionFault` results with
the expected RISC-V fault descriptions:

| RF-039 witness | Required host result | Completed RV64 instructions |
|---|---|---:|
| Byte load at `DRAM_END` | `LoadAccessFault` | 0 |
| Doubleword load from `DRAM_END - 4` | `LoadAccessFault` | 0 |
| Byte store at `DRAM_END` | `StoreAMOAccessFault` | 0 |
| Doubleword store from `DRAM_END - 4` | `StoreAMOAccessFault` with all four final in-range bytes unchanged | 0 |
| Fetch from `DRAM_END` after a jump from the final valid instruction slot | `InstructionAccessFault` | 1 |

RED was reproduced by temporarily selecting v0.1.0 in the working-tree
manifest and lock, using
`cargo test --frozen -p ferreth-compiler --test rv64_executor -- --test-threads=1`:
11 passed, each of the five named tests failed independently on a Rust bounds
panic, 0 ignored and 0 filtered. The original Phase 0 laboratory and
`phase-0-output.txt` remain unchanged. After restoring v0.1.1, the same command
passed all 16 tests, 0 failed/ignored/filtered. The suite retains valid guest
accesses at `DRAM_END - 1` and `DRAM_END - 8`, host-side range checks, sentinel
controls, and a canonical verified `PUSH1 0x2a; STOP` publication with normal
status, stack `[42]`, gas used `3` and `27` RV64 instructions.
[Retained RED/GREEN evidence](../../research/audits/v0.2.0/abyss/README.md#executor-red-and-green)

### Compatibility and qualification

| Gate | Result |
|---|---|
| Final-image verifier | 9 passed, 0 failed/ignored/filtered |
| AUD-005 body and publisher instruction-budget tests | Body: 2 passed, 125 filtered; publisher: 1 passed, 126 filtered |
| Darwin arm64 full unfiltered workspace | 317 passed, 0 failed, 8 ignored, 0 filtered across 38 summaries |
| Linux arm64 full unfiltered workspace | 317 passed, 0 failed, 8 ignored, 0 filtered across 38 summaries |
| 63 frozen compatibility observations | Byte-identical on macOS and Linux; SHA-256 `c6f2ebb5b5d71e17394fb3c8a911639e173ed17cc75ed18a4f36a8d5157ca2a1` |
| AUD-002 lifecycle regression | Passed on Darwin and Linux arm64 |
| AUD-002 5,000-frame lifecycle endurance | Passed on Darwin and Linux arm64; each reports 5,000 independent frames at 2 process threads |
| AUD-002 resource campaigns | Both Darwin 5,000-frame campaigns passed with 1 sampled native thread, zero mismatches/errors, and all 17 image digests matching the registry |
| Frozen workspace build | Passed on Darwin and Linux arm64 |
| Formatting / strict workspace Clippy | Passed on Darwin arm64 (`cargo fmt --all -- --check`; Clippy with `-D warnings`) |
| WASM compiler-library check | Passed for `wasm32-unknown-unknown` |
| Git whitespace / dependency-scope checks | Passed; no other lock or manifest dependency changes |

The Linux arm64 replay used the retained Debian 12 Docker Desktop LinuxKit
image, Rust/Cargo 1.98.1 and DTC 1.6.1; its full workspace/build/canonical and
12-frame plus 5,000-frame lifecycle gates all passed. Native macOS used
Rust/Cargo 1.98.1 and DTC 1.8.1. The WASM check compiles the compiler library
only; no WASM runtime qualification was performed.

The principal native commands, all executed from the Ferreth root, were:

```sh
cargo test --frozen -p ferreth-compiler --test rv64_executor -- --test-threads=1
cargo test --frozen -p ferreth-compiler --test rv64_final_image -- --test-threads=1
cargo test --frozen -p ferreth-compiler --lib orchestrator::tests::raw_program_enforces -- --test-threads=1
cargo test --frozen -p ferreth-compiler --lib orchestrator::tests::publisher_exhausts_only_the_budget_left_by_the_body -- --exact
env -u FERRETH_AUD002_ENDURANCE cargo test --frozen --workspace --no-fail-fast -- --test-threads=1
env FERRETH_GHOST_ACTUAL="$PWD/target/the-return/v1.1-final/canonical.tsv" cargo test --frozen -p ferreth-conformance --test ghost_of_ro_baseline -- --ignored --test-threads=1
cmp research/ghost-of-ro/baseline.tsv target/the-return/v1.1-final/canonical.tsv
env -u FERRETH_AUD002_ENDURANCE cargo test --frozen -j 2 -p ferreth-compiler --test rv64_lifecycle -- --nocapture
env FERRETH_AUD002_ENDURANCE=1 cargo test --frozen --release -j 2 -p ferreth-compiler --test rv64_lifecycle -- --nocapture
cargo build --frozen --workspace
cargo fmt --all -- --check
cargo clippy --frozen --workspace --all-targets -- -D warnings
cargo check --frozen --target wasm32-unknown-unknown -p ferreth-compiler --lib
git diff --check
```

The full Linux arm64 replay used the tracked
[`linux-gates.sh`](../../research/four-engines/judgment/linux-gates.sh) in
the exact cached image. The container mounted a scratch copy of the base
with the integration applied and the tracked script copied to `gates.sh`.
[Retained Linux gate record](../../research/audits/v0.2.0/abyss/README.md#native-qualification)

```sh
docker run --rm --pull=never --user 0 \
  --mount "type=bind,source=$PWD/target/the-return/linux-v0.1.1,target=/work" \
  --entrypoint /bin/bash \
  sha256:7ff39328e610840d627ca1be60e7de2c4d629dcd388eea36b0fafc5ffac8b2c9 \
  /work/gates.sh
```

For RED, the working-tree manifest temporarily selected `ferrum-rv-v0.1.0` and ran
`cargo update -p rvemu --precise c484893f501086c37c0a6ef6ca2441d49c944e76`
before the focused executor command. The manifest and lock were then restored
to v0.1.1 with
`cargo update -p rvemu --precise 193d7acc25321b19d45fc742c1884beea698db50`.

The eight ignored tests were identical in the two full workspace runs. The
canonical identity capture passed separately on both hosts. The four capacity
opt-ins and historical symbolic-capacity experiment were outside Phase 4, and
the two laboratory entries retain their original v0.1.0 reproduction role.
[Per-test accounting and runtime records](../../research/audits/v0.2.0/abyss/README.md#ignored-test-accounting)

### AUD-002 resource qualification

The existing Darwin supervisor ran the exact 5,000-frame empty and
heterogeneous campaigns sequentially against v0.1.1, using the retained
registry observations as semantic, instruction-count and image-byte oracles.
Both completed 5,000/5,000 frames with zero mismatches, caught panics or host
errors. The existing 240-second, 3-GiB RSS and one-native-thread guards passed:

| Campaign | Supervisor wall time | Loop time | Peak sampled RSS | Maximum sampled native threads |
|---|---:|---:|---:|---:|
| A — empty frame | 76.155 s | 60.890 s | 1,076,854,784 bytes | 1 |
| B — heterogeneous frames | 77.425 s | 62.253 s | 1,080,426,496 bytes | 1 |

The generated empty image and all 16 heterogeneous image byte lengths and
SHA-256 digests matched the retained registry oracle. This preserves the
previously accepted native lifecycle disposition for the tested workloads.
At the 15-second checkpoint the empty campaign still had 1,076,625,408 bytes
of RSS, while the heterogeneous campaign had fallen to 6,684,672 bytes. The
sampled allocator in-use bytes remained stable after warm-up. The inherited
1 GiB DRAM remains a resource cost, and the measurements do not establish the
cause of the difference in RSS residency.
[Retained supervisor results and checkpoints](../../research/audits/v0.2.0/abyss/README.md#darwin-resource-campaigns)

Exact commands from the repository root (the harness binary and campaign
directories were under the ignored `target/the-return/phase4-resource/` tree):

```sh
git archive HEAD | tar -xf - -C target/the-return/phase4-resource/candidate
git diff --binary HEAD -- Cargo.lock crates/ferreth-compiler/Cargo.toml \
  crates/ferreth-compiler/tests/rv64_executor.rs \
  > target/the-return/phase4-resource/integration.patch
patch -d target/the-return/phase4-resource/candidate -p1 \
  < target/the-return/phase4-resource/integration.patch
mkdir -p target/the-return/phase4-resource/candidate/crates/ferreth-compiler/examples
patch -s -o target/the-return/phase4-resource/candidate/crates/ferreth-compiler/examples/judgment_endurance.rs \
  research/four-engines/phase-3b/endurance.rs \
  research/four-engines/judgment/campaign.patch
cp research/four-engines/phase-3b/registry-observations.tsv \
  target/the-return/phase4-resource/registry/
(cd target/the-return/phase4-resource/candidate && \
  CARGO_TARGET_DIR="$PWD/../target" cargo build --frozen --release -j 2 \
  -p ferreth-compiler --example judgment_endurance)
python3 research/four-engines/phase-3b/measure.py \
  target/the-return/phase4-resource/target/release/examples/judgment_endurance \
  A 5000 research/four-engines/phase-3b \
  target/the-return/phase4-resource/campaign-A-v1.1 compare headless
python3 research/four-engines/phase-3b/measure.py \
  target/the-return/phase4-resource/target/release/examples/judgment_endurance \
  B 5000 research/four-engines/phase-3b \
  target/the-return/phase4-resource/campaign-B-v1.1 compare headless
```

### Maintainer acceptance and remaining limitations

On 2026-12-07 the maintainer accepted The Return and marked **AUD-008
RESOLVED** for the five RF-039 DRAM boundary faults and Ferreth's currently
supported canonical compiler-to-executor path. **The Abyss is complete.**
The five downstream regressions passed with v0.1.1 under the conditions
above. The final-image verifier continues to constrain canonical output.

RF-040's reserved SLLI `funct6` finding remains deferred for raw RV64 inputs,
outside the currently supported canonical compiler path. Broader DRAM width
and fetch cases, arbitrary raw-image safety, inherited MMIO/device boundaries,
xv6 boot and full ISA conformance remain outside this qualification. The WASM
result covers compiler-library compilation only. WASM runtime and
packaging/release qualification remain unverified. The inherited 1 GiB DRAM,
ROM/device-tree generation, external `dtc` requirement and fixed
`rvemu.dts`/`rvemu.dtb` working-directory writes remain limitations.

AUD-002 retains its accepted canonical native headless scope. AUD-004 and
AUD-010 remain open. The next session starts with the AUD-010 handoff, then
AUD-004 exact release-candidate qualification and provenance, followed by
maintainer release acceptance and publication.
[Closing handoff](../bitacora/2026-12-07.md)
