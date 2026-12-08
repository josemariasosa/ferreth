# AUD-008 — The Abyss laboratory

Status — Phase 0 preserves the v0.1.0 reproduction. Phase 4 preserves the v0.1.1 qualification accepted by the maintainer on 2026-12-07. AUD-008 is **RESOLVED** for the five qualified DRAM boundary faults and Ferreth's currently supported canonical execution path.

The Phase 0 baseline is Ferreth `ab754b3e4cabe9482f13cb2dd2504d2e6732b728` with the frozen workspace dependency graph and `ferrum-rv-v0.1.0` at `c484893f501086c37c0a6ef6ca2441d49c944e76`. The specimens use the public `Rv64Executor` interface. Each specimen runs in a separate child process so a host panic is captured without stopping the remaining cases. The canonical EVM control uses `execute_guest_evm_bytecode`; direct raw RV64 cases intentionally bypass final-image verification and are not represented as compiler-generated images.

## Reproduction

From the Ferreth repository root, run:

```sh
cargo test --frozen -p ferreth-compiler --test rv64_executor -- --test-threads=1
cargo test --frozen -p ferreth-compiler --test aud008_abyss -- \
  --ignored --exact run_laboratory --nocapture --test-threads=1
```

The frozen laboratory output is retained in [phase-0-output.txt](phase-0-output.txt). Specimen images, initial registers, data bytes, result values and child exit codes are printed in that capture. The executable source is the ignored test-only probe [aud008_abyss.rs](../../../../crates/ferreth-compiler/tests/aud008_abyss.rs).

## Scope

- The parent process launches specimens sequentially and records each child’s output and status.
- Five specimens are expected to panic on the audited baseline: guest load at `DRAM_END`, guest load crossing the end, guest store at the end, guest store crossing the end, and fetch at the end.
- A `DRAM_END - 1` byte load, `DRAM_END - 8` doubleword load, ordinary out-of-region accesses, compiler-verified execution, and bounded instruction exhaustion provide controls.
- The raw images are test inputs, not verified canonical compiler output. They do not authorize bypassing production image verification.
- No production Ferreth or ferrum-rv source, manifests, or lockfiles are changed by this experiment.

## Phase 4 — Permanent regression and integration evidence

Phase 0 above is retained as the historical reproduction on `ferrum-rv-v0.1.0`;
its five panic expectations and raw capture are unchanged. Phase 4 adds five
independent permanent tests to `rv64_executor.rs` and integrates the published
`ferrum-rv-v0.1.1` tag, which keeps package version `0.0.11` and resolves to
`193d7acc25321b19d45fc742c1884beea698db50`.

The regression tests were run against the original `v0.1.0` dependency first:
11 passed, while each of the five boundary witnesses failed independently with
a bounds panic (5 failed; 0 ignored or filtered). With `v0.1.1`, all 16
executor tests passed, including exact `ExecutionFault` classifications,
last-valid-byte and last-valid-doubleword controls, and the canonical verified
`PUSH1 0x2a; STOP` result. The maintainer accepted the bounded resolution.
[The Abyss research report](../../../../docs/research/aud008-abyss.md#phase-4--the-return)

### Qualified worktree and dependency identity

Phase 4 qualified base `a2451158be856f02b708b4298cdc5ebcdf433b3e` with the
three pre-existing integration edits below. Both the Linux and Darwin
resource-campaign scratch copies matched these file bytes at closure.

| File | SHA-256 |
|---|---|
| `Cargo.lock` | `f5f948e67942c2cbb1618daf296bdeaf47812d74b437eb3c3c0bf02484eb1466` |
| `crates/ferreth-compiler/Cargo.toml` | `649889da67a44e9282d0467fe746c2d42b43968e0c6862a0c2950f08d8ca4cc7` |
| `crates/ferreth-compiler/tests/rv64_executor.rs` | `033d4bc92d6a48c80908e8f1ec964809c63c931f96a77d2d3b23e92423f8468b` |

The saved resource replay patch matched
`git diff --binary HEAD -- Cargo.lock crates/ferreth-compiler/Cargo.toml crates/ferreth-compiler/tests/rv64_executor.rs`
byte for byte (SHA-256 `90ad4d9576389eb51f6cffb36338180a29adbb93d92b37808b26fe3eb9f3d245`).

The published tag query recorded these refs. The local annotated tag was
checked again at closure and matched both objects.

```text
64dfbdd7404224092ae65ba514df8087075af7cd  refs/tags/ferrum-rv-v0.1.1
193d7acc25321b19d45fc742c1884beea698db50  refs/tags/ferrum-rv-v0.1.1^{}
```

The frozen Cargo source is
`git+https://github.com/josemariasosa/ferrum-rv.git?tag=ferrum-rv-v0.1.1#193d7acc25321b19d45fc742c1884beea698db50`.
The package remains `rvemu 0.0.11`. The baseline lock SHA-256 was
`75aea1ee95a32311ffe79878b63d65c40212bbf07929134e027ac27bfb92b971`.
The lock comparison found only the rvemu source-line change. The normalized
frozen metadata comparison found the same 336 packages (295 distinct names),
dependency edges and enabled features after accounting for the rvemu tag,
commit and checkout path. Ferreth compiler remained `0.2.0`.
[Provenance and reproduction commands](../../../../docs/research/aud008-abyss.md#baseline-and-provenance)

### Executor RED and GREEN

Both RED runs used v0.1.0 (`c484893f501086c37c0a6ef6ca2441d49c944e76`)
and reported the same five failures. Each reported
`index out of bounds: the len is 1073741824 but the index is 1073741824`.
The table retains the source positions and libtest results with local cache
paths and process thread IDs omitted. GREEN used v0.1.1 and exercised the
typed fault assertions, including no partial write in the crossing store.

| Test | RED panic in `src/dram.rs` | GREEN |
|---|---|---|
| `fetch_at_dram_end_returns_instruction_access_fault` | 99:26 | ok |
| `load_at_dram_end_returns_load_access_fault` | 93:18 | ok |
| `load_crossing_dram_end_returns_load_access_fault` | 118:26 | ok |
| `store_at_dram_end_returns_store_access_fault` | 58:18 | ok |
| `store_crossing_dram_end_returns_store_access_fault_without_partial_write` | 84:18 | ok |

```text
RED initial: test result: FAILED. 11 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.44s
RED repeat:  test result: FAILED. 11 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.75s
GREEN:       test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.51s
```

GREEN also passed the last-valid-byte load/store, last-valid-doubleword
load, checked host ranges, exit sentinel and instruction-limit controls.
The canonical control passed with normal status, stack `[42]`, gas used 3
and 27 RV64 instructions.
[Exact assertions](../../../../crates/ferreth-compiler/tests/rv64_executor.rs)

### Native qualification

The saved native status record contains 13 zero exits. The Linux status
record contains 17 zero exits, including environment setup, locked fetch
and frozen dependency-tree inspection. The Linux replay used Debian 12
arm64, kernel `6.10.14-linuxkit`, Rust/Cargo 1.98.1 and DTC 1.6.1 in the
cached image `sha256:7ff39328e610840d627ca1be60e7de2c4d629dcd388eea36b0fafc5ffac8b2c9`.
Darwin arm64 used Rust/Cargo 1.98.1 and DTC 1.8.1.
[Darwin commands](../../../../docs/research/aud008-abyss.md#compatibility-and-qualification) ·
[Linux commands](../../../four-engines/judgment/linux-gates.sh)

| Gate | Darwin arm64 | Linux arm64 |
|---|---|---|
| Executor GREEN | 16 passed, 0 failed/ignored/filtered | Passed within workspace suite |
| Final-image verifier | 9 passed, 0 failed/ignored/filtered | Passed within workspace suite |
| AUD-005 body/publisher budget | 2 body passed, 125 filtered. 1 publisher passed, 126 filtered. | Passed within workspace suite |
| Unfiltered workspace | 38 summaries, 317 passed, 0 failed, 8 ignored, 0 filtered | 38 summaries, 317 passed, 0 failed, 8 ignored, 0 filtered |
| Frozen workspace build | Exit 0 | Exit 0 |
| Canonical capture and byte comparison | 1 passed. All 63 rows matched. | 1 passed. All 63 rows matched. |
| AUD-002 routine lifecycle | 1 passed. 12 independent frames, 2 native process threads. | 1 passed. 12 independent frames, 2 native process threads. |
| AUD-002 release opt-in | 1 passed. 5,000 independent frames, 2 native process threads. Repeat also passed. | 1 passed. 5,000 independent frames, 2 native process threads. |
| Formatting and strict workspace Clippy | Both exit 0 | Outside this replay |
| Frozen WASM compiler-library check | Exit 0 for `wasm32-unknown-unknown` | Outside this replay |

The Darwin initial capture, Darwin repeat and Linux capture each matched the
tracked [63-row baseline](../../../ghost-of-ro/baseline.tsv) byte for byte,
SHA-256 `c6f2ebb5b5d71e17394fb3c8a911639e173ed17cc75ed18a4f36a8d5157ca2a1`.
This is frozen compatibility evidence. The exact committed v0.2.1 release
candidate and release gates remain for AUD-004.

### Ignored test accounting

Both unfiltered suites listed the same eight entries. The 5,000-frame
lifecycle opt-in uses an environment variable and is accounted for above.

| Test in the workspace output | Phase 4 disposition |
|---|---|
| `compiler::symbolic::tests::gas::gas_capacity_boundary` | Multi-megabyte GAS capacity opt-in. Outside Phase 4. |
| `compiler::symbolic::tests::pop_dup1::pop_dup1_capacity_probe` | Multi-megabyte POP/DUP1 capacity opt-in. Outside Phase 4. |
| `compiler::symbolic::tests::push1_capacity_boundary` | Multi-megabyte PUSH1 capacity opt-in. Outside Phase 4. |
| `compiler::symbolic::tests::push32::push32_capacity_boundary` | Multi-megabyte PUSH32 capacity opt-in. Outside Phase 4. |
| `run_laboratory` | Historical v0.1.0 parent runner. Phase 0 passed, accounting for 19 isolated subprocess specimens. Phase 4 used the permanent RED/GREEN tests. |
| `specimen_child` | Subprocess entry point invoked by the Phase 0 parent with a selected specimen. Results and exits are in the Phase 0 capture. The child is outside standalone Phase 4 coverage. |
| `capture_canonical_observations` | Separately invoked on both v0.1.1 platforms. One pass per invocation, 63 data rows byte-identical to the tracked baseline. |
| `measure_symbolic_guest_capacity` | Historical symbolic assembler and guest-capacity experiment. Outside Phase 4. |

The prior capacity outcomes and the Phase 0 child exits remain in their
original records. Release opt-in requirements remain in the release procedure.
[Frontier capacity results](../../../../docs/bitacora/2026-12-07.md#a7-the-frontier--phase-1-the-boundary) ·
[Phase 0 child output](phase-0-output.txt) ·
[Release gates](../../../../docs/releases/README.md#v021-gates)

### Darwin resource campaigns

The saved supervisor output records the following results. Each run met the
240-second wall-time, 3 GiB sampled RSS, and one-native-thread guards and
completed the baseline, 20 post-drop, 5-second and 15-second checkpoints.

```text
A — empty
result=PASS exit=0 wall_seconds=76.155 sampled_peak_rss_bytes=1076854784 rusage_peak_rss_bytes=1076854784 max_native_threads=1 reason=process exited
summary attempted=5000 completed=5000 mismatches=0 caught_panics=0 host_errors=0 loop_elapsed_ns=60889660792

B — heterogeneous
result=PASS exit=0 wall_seconds=77.425 sampled_peak_rss_bytes=1080426496 rusage_peak_rss_bytes=1080426496 max_native_threads=1 reason=process exited
summary attempted=5000 completed=5000 mismatches=0 caught_panics=0 host_errors=0 loop_elapsed_ns=62253291000
```

Selected rows from the saved samples retain the original byte counts. Each
row recorded one native thread. Across the post-drop checkpoints at frames
250 through 5,000, campaign A reported 198 live malloc blocks and 14,464 bytes
in use at every checkpoint. Campaign B reported 265 blocks and 222,064 to
222,096 bytes in use.

| Campaign | Checkpoint | Frames | RSS bytes | Malloc blocks | Malloc bytes in use | Malloc bytes reserved |
|---|---|---:|---:|---:|---:|---:|
| A | Baseline | 0 | 2392064 | 195 | 13344 | 16777216 |
| A | Post-drop | 250 | 1076854784 | 198 | 14464 | 25165824 |
| A | Post-drop | 5000 | 1076625408 | 198 | 14464 | 25165824 |
| A | 5 seconds | 5000 | 1076625408 | 197 | 14432 | 25165824 |
| A | 15 seconds | 5000 | 1076625408 | 197 | 14432 | 25165824 |
| B | Baseline | 0 | 5079040 | 262 | 220912 | 20971520 |
| B | Post-drop | 250 | 1080246272 | 265 | 222096 | 29360128 |
| B | Post-drop | 5000 | 1080426496 | 265 | 222064 | 29360128 |
| B | 5 seconds | 5000 | 6684672 | 264 | 222000 | 29360128 |
| B | 15 seconds | 5000 | 6684672 | 264 | 222000 | 29360128 |

The closure rehashed the saved image bytes and confirmed that the empty
specimen and all 16 heterogeneous specimens matched their corresponding
lengths and SHA-256 digests in the tracked registry oracle. The supervisor
comparison also checked semantic results and exact instruction counts per
frame. Linux repeated the lifecycle test and opt-in without resource
sampling. The observed RSS difference remains unexplained.
[Registry oracle with all 17 matching digests](../../../four-engines/phase-3b/registry-observations.tsv) ·
[Workload and supervisor commands](../../../../docs/research/aud008-abyss.md#aud-002-resource-qualification)
