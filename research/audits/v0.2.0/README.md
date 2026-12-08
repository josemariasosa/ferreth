# The Reckoning — Independent technical audit of Ferreth v0.2.0

- **Audited revision:** `b10666d8167e8882862c2faaca6cddb3c6b7f16c` (`main`, annotated tag `v0.2.0`,
  tagger date 2026-11-29 10:27:59 −0600). `git rev-parse v0.2.0^{commit}` equals the expected commit;
  worktree clean before the audit; tree `1f384d440f1fbc1c944c4dece6850866428a8b0c`.
- **Audit date:** 2026-11-29. Platform: macOS arm64, rustc/cargo 1.98.1, Python 3, `dtc` present.
- **Scope:** [findings.md](findings.md) (all details), [results/](results/) (captured observations),
  [probes/](probes/) (executable experiments). Nothing outside `research/audits/v0.2.0/` was modified
  (`git status` shows only this directory); build products live under the ignored `target/audit-v0.2.0/`.
  No dependency was updated, nothing was committed, pushed or published. No remediation was started.

## 1. Executive assessment

Ferreth v0.2.0 does what its contract says for the eight admitted opcodes. In 12,126 independently
generated frames (two seeds, 11,811 admitted, 315 rejected as predicted) I found **no divergence** between
Ferreth/rvemu, direct Cancun REVM, a Python EVM model written from the rules, and a from-scratch Python RV64
interpreter executing the compiled image bytes, including step-for-step instruction counts and a
memory-region check on every load and store. The tagged tree reproduces the recorded results
(294 passed, 6 ignored, 36 targets). 400,000 random byte strings through decode/disassemble/compile
produced no panic.

The weaknesses are not wrong answers; they are **guarantees that are narrower than they read** and
**robustness/process gaps** that will matter as soon as the project grows:

1. The production verifier pins the data path of six of eight fragment kinds but **not PUSH1 and DUP1**
   (8/19 and 11/24 words can be replaced with `nop` or bit-flipped and still verify; accepted mutants
   compute wrong stacks). Tests, not the verifier, are what stop wrong PUSH1/DUP1 code (AUD-001).
2. **Every execution leaks an OS thread** inside rvemu; the 4,096th execution in one process panics
   (AUD-002).
3. ADR-002, the "authoritative" contract, does not mention PUSH32; the tag points at a tree that was not
   the validated one; the documentation outweighs the code by roughly 3:1 (AUD-003/004/011).

## 2. Findings index

| ID | Title | Severity | Confidence | Blocks next opcode? |
|---|---|---|---|---|
| AUD-000 | Negative result: no semantic defect in 12,126-case four-way differential | Informational | Strongly Supported | n/a |
| AUD-001 | Verifier does not check PUSH1/DUP1 data path (constants, stores, `s1` advance, capacity-guard setup) | **Medium** | Confirmed | Fix first (small) |
| AUD-002 | rvemu executor leaks a thread per run; panic at ≈4,096 runs/process; ≈12 ms + `dtc` per run | **Medium** | Confirmed | No (document) |
| AUD-003 | ADR-002 (Accepted) lacks the PUSH32 contract; stale "candidate/pending/seven-opcode" text | **Medium** (process) | Confirmed | No |
| AUD-010 | Only ≈57/294 tests use an external oracle; baselines are self-observations; no CI | **Medium** (evidence) | Strongly Supported | No |
| AUD-011 | Documentation/research overhead ≈3:1 vs code; fragmented RF registry; `target/` provenance | **Medium** (method) | Strongly Supported | No |
| AUD-004 | Tag validated on a different tree than committed; no CI | Low (process) | Confirmed | No |
| AUD-005 | Orchestrator step bound untested for tightness (mutant survived); sound only for straight-line | Low / arch. risk | Confirmed | Before control flow |
| AUD-006 | Capacity: 204× expansion for ADD/SUB; inconsistent capacity error types | Low | Confirmed | No |
| AUD-007 | ADR-002 says `ra` preserved; ADD/SUB overwrite it | Low (doc) | Confirmed | No |
| AUD-008 | rvemu leniencies and inclusive-bound DRAM panic | Low | Strongly Supported | No |
| AUD-009 | Dependency posture (asm-rs deprecated/young, rvemu unmaintained, caret pins) | Low | Confirmed/[DEL] | No |
| AUD-012 | Diagnostic/interface nits (offset ordering, CLI `0x`, standalone runner, duplicated tables) | Informational | Confirmed | No |

## 3. Provenance of evidence

| Evidence | Origin |
|---|---|
| Tag/commit/tree identity; baseline suite (294/0/6, 36 targets) | Newly executed |
| Word-level verifier corruption sweep and 4 semantic witnesses | Newly executed ([results/verifier-coverage.txt](results/verifier-coverage.txt)) |
| 12,126-case four-way differential, directed gas/stack/truncation cases | Newly executed ([results/differential-20261129.txt](results/differential-20261129.txt), [results/differential-7.txt](results/differential-7.txt)) |
| Thread-leak witness | Newly executed ([results/thread-leak.txt](results/thread-leak.txt)) |
| Capacity maxima and cost | Newly executed ([results/capacity-max.txt](results/capacity-max.txt)) |
| Decode/compile fuzz, 400k cases | Newly executed ([results/fuzz.txt](results/fuzz.txt)) |
| 15-mutant production mutation campaign | Newly executed ([results/mutation.txt](results/mutation.txt)) |
| Disassembler table vs independent Cancun opcode set; CLI/admission directed checks | Newly executed (commands in findings, no artifact) |
| rvemu runtime leniencies/`DRAM_END` panic; asm-rs `li`, relaxation and range behaviour; licences; maintenance dates; doc/process metrics | **Delegated sub-tasks** (read-only); source lines re-checked where cited; raw outputs not preserved |
| EELS comparisons, Ghost of RO 63-row baseline, LF-026/027 replays, RF-033 reproduction, project capacity probes, benchmarks | **Previously recorded by the project; not re-run** |

## 4. Reproduction

All commands from the repository root. Build outputs go to `target/audit-v0.2.0/` (ignored).

```sh
# Baseline (tagged tree)
CARGO_TARGET_DIR=$PWD/target/audit-v0.2.0/build cargo test --frozen --workspace --no-fail-fast

# AUD-001: verifier corruption sweep + witnesses (throwaway crate copy; ~1 min)
research/audits/v0.2.0/probes/verifier-coverage/run.sh

# AUD-000: four-way differential (batches of 2,000 per process because of AUD-002; ~1.5 min each)
research/audits/v0.2.0/probes/differential/run.sh 20261129 6000
research/audits/v0.2.0/probes/differential/run.sh 7 6000

# AUD-002 witness (~55 s); AUD-006 capacity; fuzz
B=target/audit-v0.2.0/build-diff/release/ferreth-audit-differential
$B leak </dev/null ; $B cap add max </dev/null ; $B cap push32 max </dev/null ; $B fuzz 1 200000 </dev/null

# AUD-005/AUD-010 mutation campaign (copies the repo to target/, ~15 min)
python3 research/audits/v0.2.0/probes/mutation/run.py
```

`probes/differential/Cargo.toml` is a standalone workspace; `Cargo.lock` was copied from the repository so
revm 43.0.3, asm-rs 0.2.0, rvemu 0.0.11 and alloy-primitives 1.7.3 are exactly the pinned versions.
Run `cargo` with `--offline` after the registry cache is warm. `oracle.py` needs only Python 3.
Note: the verifier probe and mutation script append to / patch *copies* only.

## 5. Maintainer briefing

1. **Does v0.2.0 satisfy its declared experimental contract?** Yes. Bounded straight-line Cancun frames
   over the eight opcodes execute correctly on rvemu across everything I could generate; scope limits
   (PUSH0, PUSH2–31, dynamic features) are enforced loudly. Gaps are in how strongly the verification
   claims are supported, not in observed behaviour.
2. **Most serious confirmed defect?** AUD-001 (verifier blind to PUSH1/DUP1 data path) if judged by
   correctness-assurance impact; AUD-002 (thread leak ⇒ process panic after ≈4k executions) if judged by
   real failure. Neither produced a wrong EVM result.
3. **Guarantees stronger than the evidence?** "Independent final-image verification" (true for control
   flow, publishers, charge, PUSH32, GAS, POP, ADD/SUB; false for PUSH1/DUP1 data words); "mandatory
   verifier" read as semantic assurance (it is structural pinning against author-typed tables, partly
   captured from emitter output; not translation validation or formal); "63 frozen observations" as
   correctness evidence (they are self-observations); ADR-002 as complete (no PUSH32 row).
4. **Sound decisions.** Guest-authoritative metering with charge-before-validation; status-last
   publication and the pre-fetch exit sentinel; straight-line fixed-width fragments making the step bound
   trivially sound; exclusive host bounds; REVM/EELS kept as external oracles; the executor trait; the
   `Fragment` pin-table idea (it works where applied); preserving failed experiments.
5. **Unnecessarily complex or fragile.** Hand-maintained word indices duplicated between generators and
   `verify.rs`; the four-variant `PublisherLayout` enum; 34-word leaf inlined per ADD/SUB; per-run emulator
   construction with `dtc` and a leaked thread; four separate opcode tables; a standalone arithmetic harness
   outside the verifier; seven documentation layers for one fact.
6. **Is verification meaningful?** Yes for what it pins: control-transfer completeness and exact publisher/charge
   words have real corruption controls and caught 100% of single-word mutants outside PUSH1/DUP1 data words.
   Its two layers share an author, constants and (for the arithmetic core) the emitter's own output, so
   independence is organizational, not epistemic. It is not formal verification.
7. **Is the test suite trustworthy; where is it weakest?** The assertions are strong where an oracle exists
   (508 specimens, 37 vectors, my 12k campaign agrees). Weakest: only ≈19% of tests have an external oracle;
   no gas-varying random differential; no CI; the orchestrator step bound is untested (mutant survived);
   exact-count assertions will churn.
8. **Is the research methodology proportionate?** Not for routine opcodes: ≈73% of the release delta was
   documents, Ghost of RO spent ≈4.1k doc lines to delete ≈1.3k code lines, and evidence lives in ignored
   `target/` paths. Proportionate for genuine unknowns (RF-033, DUP1 label, charge ordering).
9. **Fix before adding opcodes:** AUD-001 (pin all words, derive PUSH1 payload), AUD-003 (ADR-002 row),
   AUD-002(a) (one executor per process or subprocess; typed init error), AUD-005 (bound tests), and
   typed capacity errors (AUD-006).
10. **Deliberately keep unchanged:** ADR-001 memory layout and sentinel, charge-before-validation order,
    status-last publication, fixed-width PUSH32 chunking (it avoids the `li` defect and verifies cleanly),
    the executor trait, frozen baselines as *regression* anchors, the REVM/EELS oracle split.
11. **Most valuable next milestone.** Not more straight-line opcodes. A *control-flow spike* (JUMP/JUMPDEST/
    JUMPI with static destination analysis) that forces the two load-bearing assumptions to be revisited —
    instruction bound ⇒ gas bound, and fragment pinning ⇒ per-fragment translation validation — paired
    with the cycle-count comparison below.
12. **Is Ferreth a worthwhile research direction?** Yes, conditionally. See §7.

## 6. Prioritized remediation backlog

**Immediate correctness fixes (before the next opcode)**
1. AUD-001: pin every word of PUSH1 and DUP1 (carry the PUSH1 byte in the fragment), add the
   all-words nop/flip regression sweep for every `Fragment`.
2. AUD-002(a): reuse or isolate the executor; map spawn failure to `ExecutorError::Initialization`.
3. AUD-003: add PUSH32 to ADR-002; fix the `ra` sentence (AUD-007).

**v0.2.x hardening**
4. Orchestrator step-bound tests (AUD-005); typed capacity errors, check image length before assembler reach (AUD-006).
5. Make the independent Python interpreter/differential an opt-in conformance target (seeded, with gas and depth variation); CI job for fmt, clippy, `cargo test --locked`, tag-on-green (AUD-004, AUD-010).
6. Exact pins `=` for asm-rs and rvemu; make `orchestrator` generic over `Rv64Executor`.
7. Single findings registry (`docs/research/findings.md`: ID, claim, evidence path, status); stop citing `target/`.

**Future architectural work**
8. Replace hand-written word-index tables with translation validation: symbolically execute each fragment's decoded
   words (RV64 subset is tiny) against a Rust/SMT model of the opcode; generate pin tables from the model.
9. Decide the plan for gas-bounded loops: bound = f(gas), not image length.
10. Share arithmetic leaves via call/return once control flow exists (cap on 204× expansion).

**Research questions**
- How many RV64 instructions/cycles per EVM opcode versus an interpreter (revm) compiled to RV64 on the same contracts?
- Does a static-destination JUMP analysis cover real contracts' control flow; what fraction needs dynamic dispatch?
- Can the exception/gas epilogue be aggregated per basic block without breaking charge-before-validation observability?
- Can the Sail RISC-V model replace rvemu as the semantic reference for the instruction subset?

**Changes not recommended**
- A rewrite of composition/verification; replacing rvemu or asm-rs *only* because of version age (replace rvemu
  only for AUD-002/008 reasons, behind the existing trait); replacing the PUSH32 chunking with `li`;
  requiring research documents or ADRs for each new fixed-cost opcode; deleting the frozen baselines.

### Five highest-value actions, ranked

1. Close the verifier gap (AUD-001) with an all-words regression sweep. Highest assurance gain, ~40 lines.
2. Add a control-flow spike plus an interpreter-on-RISC-V cycle comparison (§7). Largest knowledge gain.
3. Fix executor lifetime (AUD-002) so any harness/service can run long campaigns.
4. Adopt the lightweight methodology below and a minimal CI; reconcile ADR-002 and tag provenance.
5. Promote the independent differential (gas × depth × truncation × limb boundaries) into the conformance suite.

## 7. Strategic assessment

*Is EVM→RV64 compilation meaningful?* Yes, as a research direction, because RV64 is the common currency of
zkVMs and open hardware and the dominant cost in proving is guest cycles. A compiler can specialize away
per-opcode dispatch and decode, which an interpreter compiled to RISC-V (e.g. revm in a zkVM) pays on
every step. That advantage is **speculative today**: the measured payload is 17 body + 9 termination
instructions for a PUSH1 (≈26 steps for a single-opcode frame) with 256-bit stack words in memory; no
comparison against an interpreter exists in the repository. The straight-line, fixed-cost subset is also
exactly where the compiler advantage is cheapest to claim and least interesting: real contracts are
dominated by JUMPI, memory, storage and calls, where design choices (control flow lowering, memory and
gas bounding, host interface) decide whether the approach wins.

Where Ferreth could differentiate: (a) *verified compilation* — a tiny RV64 subset and per-fragment
templates make translation validation or a Sail/SMT proof feasible, giving a trust story interpreters
lack; (b) *guest-authoritative metering* embedded as straight-line checks, whose cost can be measured
per opcode; (c) a published, reproducible conformance protocol against REVM/EELS. Where it is merely
reimplementing: the 8-opcode subset and the executor harness.

Highest-yield experiments: (1) cycle/instruction comparison against revm-on-RISC-V on identical
straight-line + loop contracts; (2) JUMP/JUMPDEST/JUMPI spike with gas-derived step bound; (3) translation
validation of the existing fragments (tests the "formal" claim cheaply); (4) memory + expansion gas.
Expanding opcode coverage is *not* the best next step.

## 8. Lightweight research methodology (proposal)

- **Research is warranted** only to resolve a specific unknown that could change a design: an unobserved
  reference semantic, a toolchain encoding edge (RF-033-class), a capacity/cost measurement that gates an ADR.
  Deliverable: one reproducible probe + one entry in the single findings registry.
- **Reuse** existing evidence whenever a differential harness already pins the semantics (REVM/EELS).
  Do not restate counts in prose; put them in the fixture and assert them.
- **Direct TDD is sufficient** for a new fixed-cost opcode under an accepted ADR: amend the ADR table (one row),
  commit failing tests (a real RED commit), commit the implementation, run frozen baselines + the differential
  with gas/depth variation. No plan document, no acceptance transcript.
- **Pure deletions:** characterization commit, deletion commit, frozen comparator; no per-phase closure audits
  unless a gate fails.
- **Human checkpoints** at irreversible/architectural points only: ADR acceptance, public API removal,
  tagging. Record each as one line tied to a SHA.
- **Provenance:** commit small raw outputs under `runs/`; never cite `target/`; validate the tagged SHA in CI.
- **Bitácora:** a rewritten "current state" file plus git history; keep the ≤80-line rule it already states.

## 9. Areas not sufficiently investigated

- **EELS** was not re-run (no Python environment set up); EELS comparisons are previously recorded.
- **Historical replays** (LF-026, LF-027, RF-033 reproductions, Ghost of RO 63-row comparator) and the project's
  own capacity probes were not re-run; asm-rs behaviours come from a delegated probe.
- **rvemu runtime leniencies** and the `DRAM_END` panic are delegated observations (the inclusive bound was
  re-read in source); I did not re-run them, nor review rvemu CSR handling.
- **Formal verification, SMT translation validation** and a second hardware-faithful reference (Spike/Sail) were not attempted.
- **Debug-build compile time/memory**, other platforms (Linux, Windows), `dtc` absence behaviour, and the
  parallel-test `rvemu.dts` race were not exercised.
- **Benchmarks** (`ferreth-conformance` JSON, `runs/*.json`) were not re-validated.
- Differential generator is biased to valid prefixes and short programs; ADR-002 vectors V01–V37 were
  re-read, not re-executed outside the baseline suite.
- `docs` metrics (line counts, duplication counts) come from a delegated measurement.

## 10. Overall disposition

**SOUND EXPERIMENTAL FOUNDATION**

Rationale: no wrong result, panic (outside the documented thread-exhaustion case) or memory-region violation was found
in 12,126 independently checked frames and 400,000 fuzz inputs; the architecture is coherent, single-path and
extensible by increment. I did **not** choose "…with material correctness gaps" because no correctness gap was
demonstrated in shipped behaviour; AUD-001 is a verification-coverage gap contained by tests. That disposition is
conditional on closing AUD-001 and AUD-002(a) before the next opcode lands; if the project begins to describe the
verifier as semantic assurance, the disposition would need to be revisited.

## 11. Follow-up — AUD-002 acceptance on 2026-12-02

The original v0.2.0 finding recorded a retained UART worker per native executor and a thread-spawn
panic on the 4,096th execution on macOS arm64 with crates.io rvemu 0.0.11. That observation applies
to the audited revision `b10666d` and its interactive constructor. [Original finding](findings.md#aud-002--each-rvemu-executor-leaks-an-os-thread-the-4096th-execution-in-a-process-panics-medium) · [Original capture](results/thread-leak.txt) · [Upstream issue #41](https://github.com/d0iasm/rvemu/issues/41)

The maintainer accepted The Judgment and marked **AUD-002 RESOLVED** for Ferreth's canonical native
executor. On the validated production revision `aab67b85cbaf342b298c313e546a3c191334c669`, it uses
the headless constructor from `ferrum-rv-v0.1.0`, resolved to
`c484893f501086c37c0a6ef6ca2441d49c944e76`. This constructor avoids creating the native stdin
worker. The permanent 12-frame regression and its 5,000-frame opt-in passed on macOS arm64 and
Linux arm64. The two macOS resource campaigns and WASM compiler-library compilation also passed.
**NOT TESTED** · WASM runtime, Linux x86_64, Linux RSS and allocation endurance, and Ferreth CI.
[RF-037](../../../docs/research/the-four-engines.md) · [The Judgment results and attempts](../../four-engines/judgment/results.txt)

The historical interactive constructor retains its UART worker limitation. The inherited 1 GiB DRAM
backing, ROM and device-tree generation, external `dtc` invocation, and `rvemu.dts` and `rvemu.dtb`
working-directory writes remain costs of native execution. AUD-008 remains pending as a separate
raw-image fault finding. [AUD-008](findings.md#aud-008--rvemu-leniencies-and-an-inclusive-bound-dram-panic-could-mask-or-crash-on-a-bad-image-low-del--src)

## 12. Follow-up — AUD-009 acceptance on 2026-12-07

The maintainer accepted Phase 1 — The Anchor and marked **AUD-009 RESOLVED** for
production dependency constraints and locked resolution. Commit
`3f1d250ab357ff991f5e181ef05d4af7d7bf8d1f` requires `asm-rs =0.2.0`, excludes
0.2.1, and preserves the locked dependency graph and byte-identical `Cargo.lock`.
Production `rvemu` 0.0.11 uses the published immutable `ferrum-rv-v0.1.0` tag
and the locked commit `c484893f501086c37c0a6ef6ca2441d49c944e76`.
[Original AUD-009](findings.md#aud-009--dependency-posture-youngdeprecated-assembler-unmaintained-emulator-loosely-expressed-pins-low-del--src) · [Phase 1 evidence](../../../docs/bitacora/2026-12-07.md#a1-dependency-evidence-and-replay)

The assembler's deprecation and encoding limitations remain qualifications.
Executor replaceability, inherited DRAM and ROM costs, external `dtc` and fixed
device-tree filenames remain separate concerns. AUD-002 retains its accepted
native headless scope, and AUD-008 remains pending.
[AUD-002 acceptance](#11-follow-up--aud-002-acceptance-on-2026-12-02)

## 13. Follow-up — AUD-006 acceptance on 2026-12-07

The maintainer accepted The Frontier Phase 1 — The Boundary and marked **AUD-006
RESOLVED** within the canonical capacity error-classification scope. The accepted
implementation is `d7ed61ebe3f10324dc0b582ec4b937bba819f25a`, based on the Phase 0
research commit `f67a63d259a64f2d469b6bca87afb6a646ee3900`. It returns the existing
typed layout error and exact projected end before relocation, using the current
fixed-width canonical source format and preserving the post-assembly checks.
The generated code still has 1,048,572 bytes available before the four-byte exit
slot at `0x800ffffc`. [Original finding](findings.md#aud-006--capacity-limits-are-real-hit-before-common-bytecode-sizes-and-reported-through-inconsistent-errors-low) · [RF-038 and fixed-width qualification](../../../docs/research/the-frontier.md#implications-for-ferreth)

The accepted evidence includes the expected RED and passing GREEN, all eight EOF
boundaries, nine fitting-image comparisons, 63 byte-identical frozen observations,
four capacity opt-ins, and 310 ordinary workspace passes on macOS arm64.
Cross-platform runtime, host memory exhaustion, exhaustive assembler diagnostics,
and full release qualification remain outside this evidence. AUD-004 remains
**OPEN** pending exact release qualification. AUD-008 is the recommended next
increment, with applicability of the upstream boundary report to the pinned fork
still open. [Phase 1 evidence](../../../docs/bitacora/2026-12-07.md#a7-the-frontier--phase-1-the-boundary) · [AUD-008 handoff](../../../docs/bitacora/2026-12-02.md#aud-008--upstream-memory-region-boundary-lead)

## 14. Follow-up — AUD-008 Phase 0, The Abyss (2026-12-07)

Phase 0 independently reproduced the DRAM endpoint mismatch and panic on
Ferreth `ab754b3e4cabe9482f13cb2dd2504d2e6732b728`, with the frozen workspace
lock resolving `ferrum-rv-v0.1.0` to
`c484893f501086c37c0a6ef6ca2441d49c944e76`. Five isolated raw-image cases
panicked: load at the exclusive end, width-crossing load, store at the end,
width-crossing store, and fetch at the end. Adjacent valid controls passed.
The raw SLLI reserved-funct6 witness also executed instead of faulting.

The compiler-verified `PUSH1 0x2a; STOP` positive control published the expected
normal result. Raw RV64 specimens are outside that verified-image path.
Misaligned access, compressed/2-mod-4 control flow, and the tested valid
CSR/FENCE encodings are not defects by themselves. Returned architectural
exceptions and instruction-budget exhaustion remain distinct host errors;
they did not publish guest terminal results.

The upstream [d0iasm/rvemu#26](https://github.com/d0iasm/rvemu/issues/26) lead
is confirmed for pinned ferrum-rv DRAM access. RF-039 records the boundary
panic; RF-040 records reserved SLLI acceptance. The proposed primary ownership
was ferrum-rv, followed by a separately authorized new immutable release and
Ferreth dependency update. AUD-008 was open at this Phase 0 checkpoint.
The existing `ferrum-rv-v0.1.0` tag must not be changed.
[Phase 0 report](../../../docs/research/aud008-abyss.md) ·
[Laboratory and raw output](abyss/README.md) ·
[December 7 handoff](../../../docs/bitacora/2026-12-07.md#a9-the-abyss--phase-0)

## 15. Follow-up — AUD-008 Phase 4, The Return (2026-12-07)

The published `ferrum-rv-v0.1.1` annotated tag object is
`64dfbdd7404224092ae65ba514df8087075af7cd` and peels to
`193d7acc25321b19d45fc742c1884beea698db50`. Its Cargo package remains
`rvemu 0.0.11`. Ferreth's canonical Git dependency now selects that immutable
tag; the workspace lock changed only the rvemu source line. The original lock
SHA-256 was
`75aea1ee95a32311ffe79878b63d65c40212bbf07929134e027ac27bfb92b971`; the
resulting lock SHA-256 is
`f5f948e67942c2cbb1618daf296bdeaf47812d74b437eb3c3c0bf02484eb1466`.
The compiler package remains `0.2.0`; Cargo metadata comparison found no other
package identity, dependency-edge or enabled-feature changes.

Five independent executor regressions require typed host-facing load, store
and fetch faults at or crossing the exclusive DRAM end. Against v0.1.0 the
focused suite reported 11 passed and the five individual panics (5 failed,
0 ignored/filtered). Against v0.1.1 all 16 passed, including valid end-access
and canonical publication controls. The original Phase 0 laboratory and
expectations remain intact.

Darwin arm64 and the retained Debian 12 Linux arm64 environment each passed
the unfiltered workspace suite (317 passed, 0 failed, 8 ignored, 0 filtered
across 38 summaries), frozen workspace build, canonical 63-row byte-identity
comparison, and 12-frame plus 5,000-frame AUD-002 lifecycle checks. Both
Darwin 5,000-frame AUD-002 resource campaigns also passed: 5,000/5,000
completions, zero mismatches/panics/host errors, one sampled native thread,
and matching sizes and SHA-256 values for the empty and all 16 heterogeneous
images. The canonical capture SHA-256 is
`c6f2ebb5b5d71e17394fb3c8a911639e173ed17cc75ed18a4f36a8d5157ca2a1` on both
platforms. Darwin also passed final-image tests, AUD-005 instruction-budget
regressions, formatting, strict workspace Clippy, and the frozen WASM
compiler-library check. The AUD-002 resource campaigns and their measured
checkpoints are recorded in [The Abyss Phase 4 report](../../../docs/research/aud008-abyss.md#phase-4--the-return).

On 2026-12-07 the maintainer accepted The Return and marked **AUD-008
RESOLVED** for the five RF-039 DRAM boundary faults and Ferreth's currently
supported canonical execution path. **The Abyss is complete.** The eight
workspace ignores are individually accounted for with the retained RED/GREEN,
compatibility and lifecycle evidence. [Phase 4 laboratory record](abyss/README.md#phase-4--permanent-regression-and-integration-evidence)

RF-040's reserved SLLI encoding remains deferred for raw RV64 inputs,
outside the currently supported canonical path. Arbitrary raw-image safety,
inherited MMIO/device boundaries, xv6 boot, full ISA conformance, WASM runtime
and packaging/release qualification remain outside the accepted evidence.
The inherited DRAM, ROM/device-tree generation, external `dtc` and fixed
working-directory artifacts remain limitations. [Accepted scope and limitations](../../../docs/research/aud008-abyss.md#maintainer-acceptance-and-remaining-limitations)

AUD-002 retains its accepted native headless scope. AUD-001, AUD-003,
AUD-005, AUD-006, AUD-007 and AUD-009 retain their previously accepted
dispositions. AUD-011 remains mitigated and non-blocking. AUD-010 and
AUD-004 remain open for subsequent sessions, followed by separate maintainer
release acceptance and publication. [December 7 handoff](../../../docs/bitacora/2026-12-07.md)
