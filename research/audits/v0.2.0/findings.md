# Ferreth v0.2.0 — Detailed audit findings

Audited revision: `b10666d8167e8882862c2faaca6cddb3c6b7f16c` (tag `v0.2.0`, clean tree).
Index, scope and disposition: [README.md](README.md). Evidence under [results/](results/),
probes under [probes/](probes/).

Evidence legend used below:

- **[NEW]** observation executed during this audit, reproducible with the commands in the README.
- **[SRC]** derived from reading source; not executed.
- **[DEL]** produced by a delegated read-only sub-task (dependency and methodology review). Raw
  outputs were not preserved in the repository; the cited source lines are re-checkable.
- **[REC]** recorded by the project before this audit and not re-run here.

Severity is calibrated for an explicitly experimental project. No finding is Critical. No wrong
EVM result was produced by any admitted program in any experiment (see AUD-000).

---

## AUD-000 — Negative result: no semantic defect found in the supported subset (Informational)

- **Confidence:** Strongly Supported (finite corpus; not a proof).
- **Evidence [NEW]:** [results/differential-20261129.txt](results/differential-20261129.txt),
  [results/differential-7.txt](results/differential-7.txt). Two seeds, 6,063 cases each (12,126
  total; 11,811 admitted, 315 rejected as expected). Each admitted case was compared across four
  implementations: Ferreth on rvemu, direct Cancun REVM 43.0.3 (`Interpreter::run_plain`), a
  Python big-integer EVM model written for this audit, and a from-scratch Python RV64 interpreter
  that executes the **compiled image bytes** under the ADR-001/002 ABI.
- **Result:** 0 mismatches in termination class, settled remaining gas, success stack, gross gas
  used, final `s1` register, executed-instruction count (rvemu vs the Python interpreter agree
  step for step), and 0 loads/stores outside the code/metadata/stack regions. The only
  differences are the 106 REVM empty-stack `DUP1` label differences (`StackOverflow` instead of
  `StackUnderflow`), already documented by the project as diagnostic-only
  (`docs/research/ferreth-evm-conformance.md:24`).
- **Dimensions covered that the project's own random REVM differential does not vary** (its seeded
  generator runs transactions at a fixed 1,000,000 gas, `crates/ferreth-conformance/tests/
  rc_revm_conformance.rs:64`): frame gas at 0, exact, exact−1, exact+1, 2^63−1, 2^63, 2^63+need,
  u64::MAX−1, u64::MAX; seeded initial stacks of depth 0–8 and 1022–1024; truncated PUSH32 at every
  length 0..=33; embedded opcode bytes in PUSH immediates; limb-boundary operands (limbs in
  {0, 1, MAX, random}); PUSH1/GAS fills of 1022–1026 slots.
- **Limits:** generator biased to valid prefixes (85%); only programs of up to ~120 opcodes;
  straight-line only; no EELS re-run (EELS evidence is [REC]).

---

## AUD-001 — The production final-image verifier does not check the data path of PUSH1 and DUP1 (Medium)

- **Confidence:** Confirmed. **Affected revision:** `b10666d`.
- **Paths:** `crates/ferreth-compiler/src/rv64/verify.rs:316-324` (PUSH1 sites), `:367-377` (DUP1 sites),
  `:24` (`Fragment::MeteredPush1` carries no payload); `rv64/opcodes/push.rs:61-79`,
  `rv64/opcodes/dup.rs:20-39` (emitters). Contrast `verify.rs:325-339` (PUSH32), `:340-356` (GAS),
  `:378-415` (ADD/SUB), `:357-366` (POP).
- **Explanation.** `Fragment::verify` pins the charge block, control transfers and publishers for
  every fragment. Beyond that, PUSH32, GAS, POP and ADD/SUB pin all data-path words (PUSH32
  reconstructs the value; ADD/SUB pins the 34-word core and the pointer setup). PUSH1 and DUP1 pin
  only their branch/JAL sites. Every other word in the fragment is checked only to be "not a
  control transfer". Unchecked: the `lui`/`add` that build the capacity limit (a memory-safety
  guard), the PUSH1 immediate, all `sd`/`ld` offsets and registers, and the `addi s1, s1, 32`
  stack-pointer advance.
- **Violated assumption.** Release notes (`docs/releases/v0.2.0.md:6-9`) describe "independent
  final-image verification"; the audit brief's question — "wrong constants, wrong stack stores"
  — is answered "accepted" for two of eight opcodes. The Phase 2.1 contract
  (`research/guest-linking/phase-2.1-final-image-verification.md:50-60`) discloses a transfer-site
  contract, so this is a gap between a reasonable reading of the release claim and the evidence,
  not an undisclosed regression.
- **Reproduction [NEW].** `research/audits/v0.2.0/probes/verifier-coverage/run.sh` (copies the crate to
  `target/`, installs a probe module, replays the exact production calls `verify_declared_transfers`
  + `verify_final_image`). Output: [results/verifier-coverage.txt](results/verifier-coverage.txt).
- **Observed.** Replacing a single word with `nop` or flipping bit 20 is accepted by both layers
  for **8 of 19** PUSH1 words and **11 of 24** DUP1 words. 0 of 102 ADD/SUB, 0 of 62 PUSH32,
  0 of 19 GAS, 0 of 12 POP, and 0 of 10/9 publisher words are accepted. Accepted mutants run to
  completion with wrong results under the production host ABI:

  | Witness | Bytecode | Original | Verifier-accepted mutant |
  |---|---|---|---|
  | W1 PUSH1 immediate 7→6 | `6007` | `[0x7]` | `[0x6]`, `Normal` |
  | W2 DUP1 wrong source limb | `600780` | `[0x7, 0x7]` | `[0x7, 0x0]`, `Normal` |
  | W3 PUSH1 drops `s1` advance | `60076008` | `[0x7, 0x8]` | `[0x8]`, `Normal` |
  | W4 DUP1 drops `s1` advance | `600780` | `[0x7, 0x7]` | `[0x7]`, `Normal` |
  | C1 PUSH32 drops `s1` advance (control) | `7f..` | `[0xaa..]` | **rejected** |
- **Mitigation present.** The test suite pins these words independently in test code
  (`compiler/symbolic/tests/words.rs:15-50`, `assert_push_body`/`assert_dup_body`) and a mutation
  campaign (AUD-006, results/mutation.txt: M01–M06) shows the suite kills all PUSH1/DUP1 mutants I tried,
  including the capacity-guard mutants (M05, M06). The protection is therefore test-time only: a
  compiler built from a faulty emitter would still *ship* an image the verifier accepts. The test
  named `pinned_push_body_rejects_wrong_stack_store` exercises the test helper, not the
  production verifier.
- **Impact.** Verification guarantee narrower than stated; wrong-code risk is currently contained by
  tests. It becomes a real exposure as soon as emitters change (new opcodes copy the PUSH1/DUP1
  pattern, not PUSH32/GAS).
- **Remediation.** Pin every word of every fragment in `Fragment::verify` (the `Site::fixed` list
  already exists for GAS/PUSH32; PUSH1 needs the 8-bit immediate carried in `Fragment::MeteredPush1(u8)`
  derived from the source byte as PUSH32 does). Where possible derive expectations from the RV64
  semantics, not by capturing emitter output.
- **Regression test.** For every `Fragment` kind, loop over all words of a compiled image, mutate each
  to `nop` and to a bit-flip, and require rejection or an explicitly allow-listed word. The probe in
  this audit is the prototype (AUD-001 table is its expected-to-be-zero oracle).
- **Scope:** small (≈40 lines in `verify.rs`, one probe-derived test). **Blocks development:** should
  precede the next opcode; does not block v0.2.x use.

---

## AUD-002 — Each rvemu executor leaks an OS thread; the 4,096th execution in a process panics (Medium)

- **Confidence:** Confirmed. **Affected revision:** `b10666d` with rvemu 0.0.11.
- **Paths:** `crates/ferreth-compiler/src/rv64/executor/rvemu.rs:19-24` (`Emulator::new()`),
  `orchestrator.rs:305` (`RvemuExecutor::new()?` per execution); rvemu
  `src/devices/uart_cli.rs:72` (`thread::spawn(move || loop { io::stdin().read(..) })`, never joined
  or stopped); rvemu `src/rom.rs:115` (`Command::new("dtc")` on every `Emulator::new`).
- **Explanation.** `Uart::new` spawns a perpetual stdin-reader thread per emulator. `RvemuExecutor`
  is created once per execution (`execute_raw_program`) and dropped, but the thread is never
  reclaimed. `RvemuExecutor::new()` has a `Result` signature, yet `Emulator::new()` panics on
  thread-spawn failure, so resource exhaustion is not reported as `ExecutorError::Initialization`.
- **Reproduction [NEW].** `research/audits/v0.2.0/probes/differential/` →
  `ferreth-audit-differential leak </dev/null` (loops `execute_guest_evm_bytecode(&[], 0)`).
  [results/thread-leak.txt](results/thread-leak.txt).
- **Observed.** On macOS arm64 (`kern.num_taskthreads` = 4096): iterations 0–4,094 succeed; iteration
  4,095 panics `failed to spawn thread: Os { code: 35, … }` in `Emulator::new`. Cost ≈ 12 ms and one
  `dtc` process + two cwd file writes per execution. The first, un-batched 6,000-case differential campaign hit the same wall after 4,095 admitted
  (executor-creating) cases and had to be batched across processes.
- **Expected.** A bounded, error-returning executor; no per-run thread leak.
- **Impact.** Any host that runs more than ≈4k frames in one process (fuzzers, services, large
  benchmark loops) crashes. Also, because the leaked threads read process stdin [SRC], an embedding
  host can lose input bytes to them. The repository's own suites stay below the limit (largest
  single-process loop: 508 executions) so CI-style evidence is unaffected. The reference
  `Rv64Runner` avoids the issue by reusing one executor.
- **Remediation.** (a) Short term: create one `RvemuExecutor` per process (reset DRAM/registers) or run each
  frame in a subprocess; document the limit; map the panic to `ExecutorError::Initialization` via
  `catch_unwind` at the adapter boundary. (b) Medium term: replace rvemu behind the existing
  `Rv64Executor` trait (see AUD-009).
- **Regression test.** A test that executes ≥5,000 empty frames in one process and asserts success
  (marked opt-in).
- **Scope:** small for (a). **Blocks:** defer; document before any service-style use.

---

## AUD-003 — ADR-002 (Accepted) does not contain the PUSH32 contract that the release implements (Medium, process)

- **Confidence:** Confirmed. **Affected revision:** `b10666d`.
- **Paths:** `docs/adr/002-cancun-evm-gas-metering.md:3` ("original seven-opcode … subset"), `:6`
  ("existing six opcodes and GAS"), `:16-24` (operation table has no PUSH32 row), `:56`; contract
  actually stated in `docs/plans/giant-word.md` and `docs/releases/v0.2.0.md:16-17`.
- **Violated rule.** `AGENTS.md` §5: "Accepted ADRs define authoritative architectural contracts."
  The cost/charge/capacity-order contract for the eighth opcode lives only in a plan and release
  notes. Other stale statements at the tagged commit: `docs/research/giant-word.md:3-6` ("proposed
  … approval required before implementation"), `docs/research/ghost-of-ro.md:159` and
  `docs/plans/ghost-of-ro.md:19` ("acceptance pending"), `README.md:30,175`,
  `docs/releases/v0.2.0.md:3`, and `docs/bitacora/2026-11-29.md` ("Branch/HEAD `feat/giant-word`")
  [DEL, spot-checked: `docs/adr/002…md:3` and `:6` confirmed].
- **Impact.** A reader following the authoritative ADR would not know PUSH32 is metered or what it
  costs; the repository's own rule cannot be applied mechanically.
- **Remediation.** Add the PUSH32 row to the ADR-002 table (one line) and retire "candidate/pending/
  seven-opcode" wording with a release checklist grep.
- **Regression test:** CI grep for `candidate|pending|seven-opcode` on tags. **Scope:** trivial.
  **Blocks:** no.

---

## AUD-004 — The release tag points at a tree that the acceptance record did not validate (Low, process)

- **Confidence:** Confirmed (facts); Hypothesis (whether post-commit validation happened off-record).
- **Evidence.** `docs/releases/v0.2.0-acceptance.md:17-22` validated "the baseline plus unstaged
  changes", Git content tree `6eb28553…` *before* the acceptance record and bitácora update.
  `git rev-parse b10666d^{tree}` = `1f384d44…`. The commit is 10:24:28 and the annotated tag 10:27:59
  (`git cat-file -p v0.2.0`); the record states that "a clean committed release SHA and tree remain
  a maintainer checkpoint" (`:17-23`; a later section requires the committed revision to be validated, per [DEL]).
- **Independent check [NEW].** I ran the unfiltered workspace suite on the tagged tree:
  `cargo test --frozen --workspace --no-fail-fast` → 294 passed, 0 failed, 6 ignored, 36 targets
  (target dir `target/audit-v0.2.0/build`). This matches the acceptance record's counts.
- **Impact.** Provenance only; the result is reproducible. **Remediation.** Validate the tagged SHA
  (or tag after the gate) and add a minimal CI job (fmt, clippy, `cargo test --locked`) — there is no
  CI configuration in the repository [DEL]. **Scope:** small. **Blocks:** no.

---

## AUD-005 — The host instruction bound is untested for tightness; its soundness rests on straight-line code (Low / architectural risk)

- **Confidence:** Confirmed (test gap); Strongly Supported (soundness for the current subset).
- **Paths:** `orchestrator.rs:320-330`, `compiler.rs:51-54` ("every emitted instruction at most once").
- **Analysis.** For every admitted image the bound is sound: control flow is acyclic (all transfers go
  forward; the one backward edge is the arithmetic `ret` that returns exactly once), so body steps
  ≤ fragment words and exactly one publisher (≤10 words) runs. Normal path: body + 9; exceptional:
  body + 10; total ≤ image words. My Python interpreter executed 11,811 images with the same
  step bound ×2 and never reached it (step counts equal rvemu's exactly).
- **Mutation evidence [NEW].** Mutant M15 (bound loosened 1000×) **survived** the whole compiler +
  conformance suite (results/mutation.txt): no test requires the orchestrator bound to be tight or
  asserts that a looping/overrunning image yields `InstructionLimitExceeded` at the orchestrator.
- **Assumptions that stop holding** with JUMP/JUMPI (cycles), memory expansion (word-level loops in
  guest helpers), CALL/host syscalls, or shared leaf routines: the bound must become a function of
  gas, not of image size.
- **Remediation / test.** Add an orchestrator-level test with a hand-built looping image expecting
  `InstructionLimitExceeded`, and a property test asserting `steps ≤ words` for all admitted programs.
  **Scope:** small. **Blocks:** no (but required before dynamic control flow).

---

## AUD-006 — Capacity limits are real, hit before common bytecode sizes, and reported through inconsistent errors (Low)

- **Confidence:** Confirmed [NEW] — [results/capacity-max.txt](results/capacity-max.txt).
- **Measurements (release build, one process per probe).** Image words per fragment: PUSH1 19, PUSH32 62,
  DUP1 24, POP 12, GAS 19, ADD/SUB 51 (34-word leaf inlined per occurrence), STOP 1; publishers 9 (normal)
  and 10 (each exceptional). Maximum compilable repetition counts under the 1,048,572-byte reservation:

  | Opcode mix | Max count | Bytecode bytes | Image bytes |
  |---|---:|---:|---:|
  | PUSH32 | 4,227 | 139,491 | 1,048,412 |
  | PUSH1 | 13,795 | 27,590 | 1,048,536 |
  | ADD or SUB | 5,139 | 5,139 | 1,048,472 |
  | DUP1 | 10,921 | 10,921 | 1,048,572 |
  | POP | 21,842 | 21,842 | 1,048,532 |
  | GAS | 13,795 | 13,795 | 1,048,536 |
  | 7-opcode rotation (PUSH1, PUSH32, DUP1, ADD, GAS, SUB, POP) | 7,708 reps | 44,042 | 1,048,384 |

  Compile time 75–137 ms and ≈230 MB peak RSS at the limit (release build).
- **Observation 1.** An `ADD`/`SUB`-only program of 5,140 bytes (EIP-170 allows 24,576) cannot compile
  because the 204-byte-per-opcode inline leaf expands 204×. The reservation itself is
  documented (`docs/releases/v0.2.0.md:46-48`); the 204× per-opcode expansion factor is not. A design trade, not a
  defect, but it will dominate as MUL/DIV-class leaves arrive.
- **Observation 2 (defect, cosmetic).** The same limit produces different error types depending on
  the mix: `CompileError::Layout(CodeOverlapsExitSlot)` for PUSH1/POP/GAS/mixed, but a raw assembler
  error `BranchOutOfRange { label: "out_of_gas_exit", disp: 1048600, max: 1048574 }` for PUSH32,
  ADD/SUB, DUP1. Both are loud; neither is silent. The JAL reach (±1 MiB) and the code
  reservation coincide closely enough that no image within the reservation was observed to exceed JAL
  reach, but that is an accident of constants, not a checked invariant (`symbolic.rs:248-262`
  validates length after assembly).
- **Existing probes.** The project's capacity probes (`#[ignore]` tests, `docs/releases/
  v0.2.0-acceptance.md:95-127`) report homogeneous maxima like those above; I did not re-run them [REC].
  They measure real production constraints (the reservation) but only for homogeneous or balanced mixes.
- **Remediation.** Check `image.len()` against the reservation before/independently of assembler
  reach; map `BranchOutOfRange` to a typed capacity error. Track bytes-per-opcode as a metric before
  adding opcodes with large leaves. **Regression test:** a typed-error assertion at max+1 for each opcode
  kind. **Scope:** small. **Blocks:** no.

---

## AUD-007 — ADR-002 states `ra` is preserved; ADD/SUB fragments overwrite it (Low, doc/code conflict)

- **Confidence:** Confirmed [SRC]. `docs/adr/002-cancun-evm-gas-metering.md:47` ("Preserve s0, native sp
  and ra") versus `rv64/opcodes/arithmetic.rs:30` (`jal ra, {leaf}`) and the verifier's
  `Site::jal(5, RA, …)` (`verify.rs:378-385`). ADR-001 (`docs/adr/001-evm-guest-state-abi.md:210`) says `ra`
  "is not the guest execution exit contract", which is what the code satisfies. The host does not read
  `ra`, and `sp` is never touched [SRC].
- **Impact.** None functional. The ADR text is wrong for `ra`. **Remediation:** amend the sentence.
  **Scope:** trivial.

---

## AUD-008 — rvemu leniencies and an inclusive-bound DRAM panic could mask or crash on a bad image (Low) [DEL + SRC]

- **Confidence:** Strongly Supported. The inclusive range is verified in source by me
  (`rvemu-0.0.11/src/bus.rs:88,100`: `DRAM_BASE..=DRAM_END` with `DRAM_END = BASE + SIZE`); the
  runtime demonstrations (host panic on a guest access to exactly `DRAM_END`; acceptance of
  misaligned `ld`, 2-mod-4 jump targets, RVC encodings, reserved `slli` funct6; CSR/fence accepted;
  PC advanced before fault) were produced by a delegated probe and are not preserved in the repo.
- **Why it matters.** The project's emulator-independence rests on (i) the verifier (which rejects
  `word & 3 != 3`, odd targets) and (ii) host bounds checks that are exclusive and correct
  (`executor/rvemu.rs:25-39`). Neither applies to a *guest-executed* wild access or an image that
  bypasses the verifier (not reachable from the public `compile_evm_bytecode` path).
- **Independent mitigation [NEW].** My Python RV64 interpreter is strict (unmodelled instruction ⇒
  failure, any access outside code/metadata/stack ⇒ violation, store into code ⇒ violation). All
  11,811 verified images executed on it with zero violations, so rvemu leniency did not hide an
  incorrect access in the exercised envelope. Its instruction subset covers only what Ferreth emits
  (lui, addi, slli, add, sub, sltu, or, ld, sd, jal, jalr, bltu, bgeu).
- **Remediation.** Keep the independent interpreter (or an existing one such as a Sail/Spike run) as a
  second backend in CI; do not rely on rvemu for fault semantics. **Blocks:** no.

---

## AUD-009 — Dependency posture: young/deprecated assembler, unmaintained emulator, loosely expressed pins (Low) [DEL + SRC]

- **asm-rs 0.2.0** (assembler, `compiler/symbolic.rs:5,239-245`): crate created 2026-02, ~2k downloads;
  0.2.1 is a deprecation shim for `asm-kit`; `Cargo.toml` states caret `"0.2.0"` (floats to the shim
  without `--locked`); RF-033's root cause (`li` sign-extension for 0x7ffff800..0x7fffffff,
  `riscv.rs:316-326`) is unfixed upstream per the delegated diff. Production exposure is nil today:
  PUSH32 uses 11-bit `slli`/`addi` chunks (`push.rs:95-98`), and the only `li` is `li t3, 0`
  (`lib.rs:247,282`). Label branches are silently *relaxed* when out of range
  (`bltu` over 4.4 KiB → +4 bytes), so layout depends on distance; the word-index-based verifier
  would reject any such expansion. The pinned encodings in `verify.rs` (`ArithmeticCore::words`,
  `:40-100`) were captured from asm-rs output ("accepted Phase 2.3b.1 revision"), so an encoder bug
  would be common-mode; my Python interpreter now independently confirms their semantics [NEW].
- **rvemu 0.0.11:** last release 2021, effectively unmaintained; requires `dtc` and writes
  `rvemu.dts/.dtb` into the cwd on every construction (`rom.rs`); see AUD-002 and AUD-008.
- **alloy-primitives 1.7.3, REVM 43.0.3 / revm-interpreter 43.0.2:** actively maintained; used only
  for `U256` and as an oracle (REVM is test/conformance-only; REVM internals such as `run_plain` and
  `gas_table_spec` are unstable between majors). Licences MIT or MIT/Apache-2.0: compatible. One transitive
  Python dependency of the EELS tooling (`spec256k1`) has no licence metadata on PyPI (tooling only; unverified).
- **Replaceability.** The executor boundary is a real trait (`Rv64Executor`, `executor/mod.rs:139-172`),
  but `execution.rs` and `orchestrator.rs` instantiate the concrete type (`orchestrator.rs:305`;
  `EXECUTOR_IDENTITY` hard-coded `"rvemu 0.0.11"`). Swapping the executor ≈ 1 adapter (~160 lines) +
  2 call sites + revalidation of instruction-count metrics. Swapping the assembler touches two
  production files but requires re-establishing all pinned encodings.
- **Remediation.** `=0.2.0` exact pins for asm-rs and rvemu (they are already pinned by the lockfile);
  make `orchestrator` generic over the executor. No replacement is recommended on version age alone.

---

## AUD-010 — Test-evidence quality: external oracles cover a minority of tests; several "baselines" are self-observations (Medium, evidence validity)

- **Confidence:** Strongly Supported [NEW counts from baseline log; REC for content].
- **Counts.** 294 tests pass (36 targets). REVM is used in 6 conformance targets only
  (`adr002_frame_gas` 38, `push32_conformance` 3 functions covering 508 specimens, `rc_revm_conformance` 4,
  `rv64_execution` 7, `rv64_guest_sub` 1, `push32_boundaries` 4 ≈ 57 functions). The remaining ≈237 are
  self-referential: they check Ferreth output against literals captured from earlier Ferreth
  versions (`tests/words.rs:1-3`: "derived from the historical guest instruction sequences").
- **Weaknesses.**
  1. The 63 frozen observations (`research/ghost-of-ro/baseline.tsv`) are Ferreth's own prior output.
     They detect change, not error; valuable for refactors (they did their job in Ghost of RO), not
     evidence of correctness.
  2. The seeded REVM differential (1,000 valid + 100 invalid) runs transactions at fixed 1,000,000 gas;
     gas semantics rely on 37 directed ADR-002 vectors and unit tests. (AUD-000 fills this gap.)
  3. `ArithmeticCore::words` and the PUSH1/DUP1 pins originate from emitter output, i.e. oracle and
     implementation share an origin; the REVM differential, not the pin, is what establishes semantics.
  4. No CI: the "mandatory" gates exist only as manual commands (`docs/releases/v0.2.0-acceptance.md`).
  5. Tests that survive on incidental detail: the exact-instruction-count assertions
     (`orchestrator.rs` tests: 17/9/26 steps, `compiled.machine_code().len() == 320`) will break on any
     emitter change and add maintenance cost without a semantic oracle.
- **Mutation evidence [NEW]** ([results/mutation.txt](results/mutation.txt)): 15 targeted production
  mutants (probes/mutation/run.py), 14 killed, 1 survived (M15, AUD-005). Notably all PUSH1/DUP1
  data-path and capacity-guard mutants (M01–M06) were killed by the pinned-word tests, not by the
  verifier (AUD-001), and decoder and host-validation mutants (M12–M14) were each killed by only one or two
  tests, so those controls are thin but present.
- **Valuable, keep:** the 508 PUSH32 specimens (a real direct-REVM oracle at the ABI edge), the 37-vector
  corpus (cited per-vector provenance), verifier corruption controls (word-level), LF-026/027 replays.
- **Missing dimensions:** randomized gas budgets (added here), initial-stack depth near 1,024 in mixed
  programs (added here), orchestrator bound tightness (AUD-005), long-process executor lifetime
  (AUD-002), an independent RV64 evaluation of the emitted images (added here), fuzzing of
  decode/compile for panics (added here: 400,000 random byte strings, 0 panics, results/fuzz.txt).
- **Remediation.** Keep the independent differential probe as an opt-in conformance test (seeded, with gas
  and depth variation); gate tags on CI. **Scope:** medium. **Blocks:** no.

---

## AUD-011 — Research and documentation overhead is disproportionate to the code it governs (Medium, methodology) [DEL; key facts re-checked]

- **Measured [DEL], tracked files at HEAD:** ≈7.6k lines under `docs/` + `AGENTS.md` and ≈13.1k under
  `research/`; production Rust ≈5.5k lines, test Rust ≈9.7k. The `4545d5a..b10666d` release span is
  +3,774/−119: ≈73% documentation, ≈177 production lines. Giant-Word-specific research + plan docs ≈2.2k
  lines (+0.57k release docs) for a ≈177-line production delta. Ghost of RO deleted ≈1.3k lines of
  production code at the cost of ≈4.1k documentation lines over three working days.
- **Fragmentation.** `RF-` IDs: 35 unique, only 12 with a heading in a research document; RF-008..027
  exist only inside historical phase reports; RF-029..031 only in a bitácora entry, which the bitácora
  README says is not a findings store. `docs/research/ferreth-evm-conformance.md:604-614` still lists
  RF-002/RF-007 as pending although ADR-002 was implemented. Facts such as "508 specimens" are
  restated in 19 files.
- **Provenance.** 44 lines in 16 docs cite artifacts under ignored `target/` paths; the RED run for
  PUSH32 is claimed on `ad7cbad`, which contains no test changes (tests first appear in `1660826`
  with the implementation) [DEL].
- **Valuable [DEL, consistent with my reading]:** RF-033 (a genuine design-shaping assembler defect), the
  preserved failed-experiment replays, characterization-before-deletion commits, the frozen comparator
  with a mutation control.
- **Recommendation.** See the lightweight methodology in the README (§Methodology). **Blocks:** no.

---

## AUD-012 — Minor diagnostic and interface observations (Informational)

1. **Admission is whole-frame and precedes execution.** `01 fe` (ADD underflow before INVALID) is rejected
   rather than executed to its first halt; bytes after the first STOP are never examined (correct for
   straight-line code). Intentional scope limit [NEW directed check].
2. **Diagnostic ordering.** For `61 00 00 02` the reported error is the 0x02 at offset 3 (decode phase)
   rather than the PUSH2 at offset 0 (compile phase). The CLI also prints "Decoded instructions" for
   PUSH2–PUSH31 programs and then fails at compile. [NEW]
3. **CLI hex.** `--bytecode 0x6005` is rejected (`invalid hexadecimal character 'x'`) while `--gas 0x10`
   is accepted. [NEW]
4. **Standalone arithmetic harness.** `execution::Rv64Runner` assembles `evm_add`/`evm_sub` text outside
   the final-image verifier, reuses one executor/result region across runs (a store-omitting mutant
   could pass on stale data), and its "metrics" count static words (instruction counts equal the word count
   by construction; the runner asserts equality with executed steps) [SRC].
5. **Duplicated opcode tables.** `decode`, `Opcode::from_byte`, the disassembler table and the lowering
   `match` each encode opcode knowledge. The disassembler's 256-entry table matches an independent Cancun
   opcode set exactly (0 mismatches over 0x00–0xff) [NEW]; the decode/lowering split (PUSH2–31 decoded then
   rejected) is the one place that needs care when widening admission.
6. **Legacy names.** Publisher labels `push1_stack_overflow_exit` and `binary_stack_underflow_exit`
   (`compiler/publisher.rs:15-20`) and `PROVISIONAL_*` exception constants persist after acceptance.
7. **Gas result field order.** Metadata uses `final_s1` at +16 and published remaining at +40; host
   validation checks equality of live and published gas but not that a guest-published exception code
   matches the *cause* (an emitter that published OOG for an underflow would pass host validation;
   caught only by tests) [SRC].

---

## Architecture summary (reconstructed from source)

```
bytes ──decode_detailed (lib.rs:120-155)  — STOP ends decode; PUSH zero-padded; unsupported → DecodeError
      ──lower (symbolic.rs:102)           — one SymbolicFragment per instruction; PUSH2–31 → UnsupportedInstruction
                                            each fragment: asm text + entry symbol + declared transfers + fixed_layout kind
      ──compose (symbolic.rs:198)         — publisher inventory; emit text; asm-rs assemble (base 0x8000_0000)
      ──verified_program (symbolic.rs:248)— validate_generated_code (≤ 0x800ffffc); layer 1 verify_declared_transfers
                                            (fragment-owned site/target declarations vs decoded words);
                                            layer 2 verify_final_image (fixed layout per Fragment kind, publisher words)
      ──CompiledRv64Program               — machine code + publisher PCs
      ──orchestrator::execute_raw_program — rvemu load, EBREAK at exit slot, initialize ABI, execute_until publishers,
                                            execute to sentinel, read_guest_result validation
```

- The canonical path is single: all isolated opcode APIs (`execute_guest_add`, `…_pop`, …) call the same
  `compile_evm_bytecode` + `execute_raw_program`. The only parallel path is the **standalone arithmetic
  harness** (`execution.rs`, AUD-012.4), which shares the leaf text but not the verifier.
- **Trusted computing base** of a published result: asm-rs (word encodings and label relocation) →
  verifier tables in `verify.rs` (captured from emitter output; independent of asm-rs only for the words
  they pin — all of ADD/SUB/GAS/POP/PUSH32/publishers, **not** PUSH1/DUP1 data words) → rvemu (instruction
  semantics, memory, no-trap behaviour) → host ABI reader (`rv64/guest.rs:672-722`, which validates
  consistency, not correctness) → the 8-opcode semantic model in the author's head, encoded as tests.
  The verification is a structural/pinning check, not formal verification and not translation validation:
  it proves "these words equal what the author pinned", not "these words implement the opcode".
- **Extensibility.** Adding an opcode requires: a generator, a `Fragment` variant, verifier word table,
  publisher-role/layout-enum updates (`PublisherLayout` has four hard-coded variants,
  `symbolic.rs:297-312`), ADR row, ≥1 test file. Hard-coded word indices (`STATIC_CHARGE_WORDS + 14`,
  `site_word: 61`) are duplicated between generator and verifier and are the likeliest source of
  silent drift. Incremental improvement (generate the pin tables from a decoded model of the emitted words,
  or validate by symbolic execution) suffices; no rewrite is justified.

## Soundness of design decisions

Sound: guest-authoritative metering with charge-before-validation (matches REVM and the ADR);
status-written-last publication with a pre-fetch exit sentinel; fixed-layout straight-line fragments
(bound is trivially sound); host-side bounds that are exclusive and checked; zero-copy independent
result validation; keeping REVM/EELS as external oracles; symbolic transfer declarations plus fixed-layout
pins as two partially independent layers (value is real for control flow; limited for data path).

Fragile or accidental complexity: hard-coded word indices; one-hot `PublisherLayout` enumeration; inline
34-word leaf per ADD/SUB (204× expansion); per-execution emulator construction (AUD-002); doc layering
(AUD-011); four places encoding opcode tables.
