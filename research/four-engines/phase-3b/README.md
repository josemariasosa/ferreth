# Phase 3B — The Trial of Endurance

RF-037 · 2026-12-02 · Experimental validation on macOS arm64

- Ferreth `main` and local `origin/main` started clean at `66b2ff66f64c6cfb6b7cea3e4ed1129bdf908934`. This commit contains the RF-037 consolidation.
- ferrum-rv `experiment/the-first-cut` started clean at `c484893f501086c37c0a6ef6ca2441d49c944e76`, a direct child of the reconciled `df57a0a949a5ed545c3278588a8540f3a12d5ecb`. The functional delta is limited to (Emulator → CPU → bus → native UART) constructor selection. The commit also adds `FIRST-CUT.md`. The fork's `main` and local `origin/main` both point to `f55eb5b376f22a73c0cf2630848c03f8d5c93922`.
- The control used crates.io rvemu 0.0.11, checksum `e2cf2d0137e679b050f594199a7fddd31f06a80be7c8dc572cee89fa850e732b`. The candidate used the exact fork archive via a workspace-local Cargo patch. The lockfile changes only rvemu's registry source and checksum fields. The adapter changes one call to `Emulator::new_headless()`. Cargo resolution and the disassembled call site independently identify the linked constructor. [Scratch integration diff](integration.diff) · [Environment and resolution](environment.txt)

## Workloads and oracles

Campaign A reuses the AUD-002 witness input of empty bytecode, an empty initial stack and zero gas. Every call to the canonical orchestration entry point must complete normally with code 0, an empty stack, zero gas used and remaining, and exactly 0 body, 9 publisher and 9 total RV64 instructions. The normal publisher is at `0x80000000`.

Campaign B cycles over 16 deterministic specimens in the recorded order for 312 full rounds plus eight frames. It alternates normal and exceptional outcomes and short and long images. The eight short images span 40–1,072 bytes. The eight long images span 3,612–5,908 bytes and use 46 or 47 metered fragments before any trailing POP or arithmetic work. Specimens reuse the frozen original mixed frame, GAS pair, 46/47 PUSH1 boundary shape and seed-42 full stack. Directed variations exercise carries and borrows across 64-bit limbs, U256 wrap, full-width and truncated PUSH32, a full stack with a successful replacement prefix, a popped-to-empty stack, and zero and exact-cost budgets. The seed is used only for the 1,024 starting words. [Specimen source and independently specified expected stacks and gas](endurance.rs) · [Frame order and counts](coverage.tsv) · [Opcode reach and completion counts derived from the fixed workload](opcode-coverage.tsv)

The 5,000 B frames comprise 2,500 normal, 625 underflows, 625 overflows and 1,250 out-of-gas outcomes. In 1,875 exceptional frames, the guest completed at least one opcode before halting. Each specimen's expected stack and gas follow ADR-002, including a zero settled balance on exceptions and preservation of the successful prefix. The unmodified registry adapter produced exact publisher PCs, three component/total counts, and machine-code bytes for the 17 inputs in separate processes capped at 1 and 16 constructions. The harness validated those runs against the explicit semantic fixtures before recording. Every measured frame, on both builds, then checked semantics against the fixture, matched the observed body exit PC and the three counts to the registry record, and compared the full machine-code byte array against the registry image. The compiled publisher map also checks that the body exit PC corresponds to the expected outcome. [Registry observations and image hashes](registry-observations.tsv)

## Measurement protocol

Each campaign uses one release-mode process invoking the canonical orchestrator with fresh inputs per frame. The orchestrator creates and drops its own `RvemuExecutor` on each call. Campaign-only hooks read the already observed body exit PC and time the constructor and the two RV64 execution calls together. Guest execution timing includes the small remaining instruction-budget calculation between calls. Frame timing covers compilation, setup, execution, result extraction and executor drop. Oracle comparisons and the resource-sampling handshake occur outside the frame timing. The uninstrumented candidate archive was used for the full gates. [Scratch instrumentation](instrument.py) · [Measurement observer](phase3b_observer.rs)

The supervisor uses Darwin `proc_pidinfo` task statistics roughly every 50 ms and acknowledges explicit checkpoints at baseline, after every 250 validated frames, at completion, five seconds after the loop, and 15 seconds after the loop for endurance. The final probe streams timings through a fixed-size output buffer. It also records in-use bytes, reserved bytes and live block counts from Darwin’s summed malloc zone statistics after each drop. The 64-frame runs sample after each block of 16. The parent records the OS child peak RSS via `getrusage` as well as the sampled peak. The supervisor requires process exit zero, the complete ordered checkpoint sequence, an explicit summary with the exact attempted/completed totals and zero failures, and a final marker. A typed error, caught panic, field or image mismatch, or incomplete run fails the campaign. Guards cover 240 seconds, 3 GiB sampled RSS, 96 native threads, and exactly one sampled candidate thread. All children use stdin from `/dev/null` and separate scratch working directories. The historic 4,096th-attempt failure remains the negative control for exhaustion. [Original AUD-002 capture](../baseline/probe.log) · [Upstream UART issue](https://github.com/d0iasm/rvemu/issues/41) · [Supervisor](measure.py)

## Results

Both campaigns completed 5,000 of 5,000 attempted frames. There were zero caught construction or execution panics, host errors, validation mismatches or incomplete results. A executed 0 body and 9 publisher instructions on every frame. B matched every registry PC/count row and every image byte. The resource-tracking runs took 89.920 s and 78.236 s for the loops, and 105.267 s and 93.442 s including observation and process exit. They overlapped portions of the independent audit replay, so the bounded comparison below uses separately timed runs. [Explicit completion summaries](campaign-results.txt)

| Sample | A RSS MiB | B RSS MiB | Native threads in either campaign |
| --- | ---: | ---: | ---: |
| Baseline | 2.28 | 4.92 | 1 |
| 250 drops | 1,026.92 | 1,029.62 | 1 |
| 1,250 drops | 1,026.92 | 1,029.64 | 1 |
| 2,500 drops | 1,026.70 | 1,029.64 | 1 |
| 3,750 drops | 1,026.70 | 1,030.36 | 1 |
| 5,000 drops | 1,026.70 | 1,030.36 | 1 |
| Five seconds after loop | 1,026.70 | 1,030.36 | 1 |
| Fifteen seconds after loop | 1,026.70 | 1,030.36 | 1 |
| OS peak RSS | 1,026.92 | 1,030.38 | 1 maximum sampled |

RSS rose during warm-up and stayed near 1 GiB after execution in both the candidate and the matched registry controls. In A, drop checkpoints had exactly 20,704 live malloc bytes throughout and a constant 16 MiB zone reservation. In B, live malloc bytes remained between 228,560 and 228,608 after the first 250 drops. The zone reservation stepped from 20 to 24 MiB and then plateaued. At 15 seconds, the in-use totals were 20,640 and 228,496 bytes. These measurements distinguish the recurring DRAM cost and post-drop process residency from accumulation of live emulator allocations. They do not attribute the resident mapping to a particular macOS allocator or VM cache. RSS did not return to baseline in this observation window. The preliminary A run accumulated one timing page per 250 frames. Streaming the timing rows removed that slope. [All resource checkpoints](checkpoints.csv) · [Preliminary capture and observer correction](preliminary-measurements.txt)

| 64-frame workload | Median frame, registry → headless (ms) | Median constructor (ms) | Median guest execution (µs) |
| --- | ---: | ---: | ---: |
| Empty | 11.153 → 10.949 | 11.143 → 10.940 | 0.500 → 0.458 |
| Heterogeneous | 11.450 → 11.265 | 11.127 → 10.963 | 1.708 → 1.667 |

The control and candidate ran the same frames in adjacent processes. The two registry controls retained 65 threads each after 64 drops and at the follow-up. The candidate held one. Construction consumed nearly the whole median frame latency in both builds. The small measured differences come from one bounded sample per configuration, with no repeatability claim or performance threshold. The first-frame and scheduling effects are reflected in the distribution. [Timing distribution](latency.tsv)

## Verification gates

The unfiltered workspace passed 304 tests on 36 targets, with no failures, six ignores and zero exclusions. All six opt-ins passed separately, including four canonical capacity probes, the historical capacity probe and the frozen capture. The 65 focused tests and seven orchestrator controls passed, including body and publisher limits, exact-budget completion, guest initialization and final-image checks. The 37 portable vectors, four RC Cancun tests and all 508 direct Cancun REVM PUSH32 specimens passed. The auditor's two four-way runs reported zero mismatches in 12,126 cases, including 315 agreed admission rejections. The independent RV64 model checked all 11,811 admitted cases. The original corruption sweep rejected 556 mutations over 278 words and all five witnesses. [Gate commands](gate-commands.tsv) · [Gate results](gate-results.txt) · [Independent differential and verifier captures](audit-results.txt)

The 63-row capture matched the committed TSV byte for byte with SHA-256 `c6f2ebb5b5d71e17394fb3c8a911639e173ed17cc75ed18a4f36a8d5157ca2a1`, including assembly and emitted image identities. The historical ADD and SUB core benchmarks matched the entire committed JSON after parsing. Each passed 1,012 cases at exactly 34 instructions per leaf and 34,408 total per operation. The guest benchmark matched its frozen JSON byte for byte. Formatting, workspace frozen build, Clippy with warnings denied, and compiler Rustdoc with warnings denied passed. The local rvemu emitted the inherited `VirtqAvail::flags` dead-code warning as a dependency. Only local verification was in scope and the baseline has no workflow under `.github/workflows`.

## Platform qualification

- **PASS** · Native macOS arm64 runtime and rvemu library compilation for `wasm32-unknown-unknown`.
- **NOT TESTED** · Native Linux runtime. Docker was installed, but its daemon was unreachable and no existing Linux environment was available.
- **NOT TESTED** · WASM runtime. The fork library compiles for WASM using its browser UART path. The experimental Ferreth adapter calls a native-only API. A frozen full-adapter WASM check stopped at uncached `jiff-tzdb 0.1.10`, before compiling the adapter. The native API has no WASM equivalent in this experiment.
- The 1 GiB DRAM allocation, ROM generation, `dtc` invocation and `rvemu.dts`/`rvemu.dtb` writes still occur on construction. RSS is process-wide. These samples cannot attribute pages to a specific allocator, device, or allocation instruction. AUD-008 and separate release acceptance remain open.

## Reproduce

Use macOS arm64 with the tools in [the environment capture](environment.txt), `dtc` on PATH and the pinned Cargo dependencies cached. From Ferreth's root, use a new scratch path. Git archives can be generated from the recorded commits even if the research files are still unstaged.

```sh
evidence="$PWD/research/four-engines/phase-3b"
scratch=$(mktemp -d /private/tmp/ferreth-phase3b.XXXXXXXX)/run
/bin/bash "$evidence/setup.sh" "$PWD" "$PWD/../ferrum-rv" "$scratch"
/bin/bash "$evidence/gates.sh" "$scratch"
/bin/bash "$evidence/campaigns.sh" "$scratch"
mkdir "$scratch/report"
python3 "$evidence/summarize.py" "$scratch" "$scratch/report"
```

The gate script uses the pinned scratch lock with `--frozen`. The setup script resolves the separate WASM witness's scratch lock offline. Keep bulky build trees, generated files, full timing logs and binary reference images in scratch. The retained checkpoints, hashes and summary tables are sufficient to review the results. Inspect the initial observer exit-status race and buffered timing measurements in the [preliminary capture](preliminary-measurements.txt). Repeat `otool -tvV` on each scratch probe to inspect the actual constructor call. The release-relevant audit probes can be replayed after timing with `/bin/bash "$evidence/audit.sh" "$scratch"`.

## Review disposition

| Criterion | Disposition |
| --- | --- |
| 5,000 validated empty frames in one process | **PASS** |
| 5,000 validated heterogeneous frames in one process | **PASS** |
| Fresh executor per frame and zero sampled thread growth | **PASS** |
| Zero caught panics, host failures, incomplete results, contamination or contract mismatches | **PASS** |
| Canonical image identity and established native gates | **PASS** |
| No unexplained cumulative resource growth under the tested workload | **PASS** |
| Production sources, manifests and lockfiles preserved in both repositories | **PASS** |
| Linux runtime, WASM runtime and full WASM adapter build | **NOT TESTED** |

Both production repositories retain the starting HEAD and index. Ferreth's unstaged changes are this annex, the RF-037 report, the laboratory index and the current bitácora. The ferrum-rv worktree remains clean. The evidence is ready for Phase 4 maintainer review of the pinned remedy and upstream options. AUD-002 remains open and production adoption requires separate authorization.
