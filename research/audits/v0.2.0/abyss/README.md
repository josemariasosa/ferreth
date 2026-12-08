# AUD-008 — The Abyss laboratory

Status — Phase 0 reproduction evidence on Ferreth `ab754b3e4cabe9482f13cb2dd2504d2e6732b728`, using the frozen workspace dependency graph and `ferrum-rv-v0.1.0` at `c484893f501086c37c0a6ef6ca2441d49c944e76`. AUD-008 remains open pending maintainer review.

The specimens use the public `Rv64Executor` interface. Each specimen runs in a separate child process so a host panic is captured without stopping the remaining cases. The canonical EVM control uses `execute_guest_evm_bytecode`; direct raw RV64 cases intentionally bypass final-image verification and are not represented as compiler-generated images.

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
