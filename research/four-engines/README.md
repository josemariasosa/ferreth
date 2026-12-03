# The Four Engines laboratory

[RF-037 research report](../../docs/research/the-four-engines.md) · [Original AUD-002 infrastructure](../audits/v0.2.0/README.md#4-reproduction) · [Upstream report](https://github.com/d0iasm/rvemu/issues/41)

These are the unchanged rvemu controls for the proposed headless-construction experiment. Phase 0 uses the canonical Ferreth frame path. Phase 2A isolates emulator construction and drop. Neither requires a modified rvemu package.

## Baselines and prerequisites

- Ferreth Phase 0 revision `907080cc129e5d48b13ea10977cfc4a976dc747b`, `main`, using the existing standalone audit manifest and its frozen lock. The input is empty Cancun bytecode with a zero frame gas limit.
- Both runs used macOS 27.2.1 (26B131), Darwin 27.2.0, arm64, `rustc 1.98.1 (48a229cea 2026-09-01)`, Cargo 1.98.1 and `dtc` 1.8.1. The Phase 0 wrapper uses macOS `libproc`, `vm_stat` and system Python 3. The standalone sampler uses macOS `/bin/ps -M`, Bash and standard shell tools. The standalone samples use UTC timestamps. Early December 3 UTC corresponds to December 2 in the report’s local date.
- The crates.io package is `rvemu = 0.0.11`, SHA-256 `e2cf2d0137e679b050f594199a7fddd31f06a80be7c8dc572cee89fa850e732b`. The workspace, audit and standalone locks agree. Phase 0 verified the archive hash and compared the 15 extracted `src/` files with the package archive. The new baseline build’s dependency file identified that Cargo registry extraction. With a populated cache, check the archive with `shasum -a 256 "${CARGO_HOME:-$HOME/.cargo}"/registry/cache/*/rvemu-0.0.11.crate`.
- Both reproductions need a writable scratch working directory for rvemu’s `rvemu.dts` and `rvemu.dtb`. Neither of those files is evidence of UART behavior. Build commands assume a populated Cargo cache. On a fresh cache, fetch the checked-in lock with `cargo fetch --locked` against the applicable manifest before the frozen or offline build.

## Phase 0 — Ferreth audit witness

Use a source checkout at the baseline revision. If that checkout predates this annex, set `lab` to the absolute path of the annex in the consolidation checkout. From the baseline repository root:

```sh
lab=${lab:-"$PWD/research/four-engines"}
scratch=$(mktemp -d /private/tmp/ferreth-phase0.XXXXXX)
cp "$lab/baseline/measure.py" "$scratch/measure.py"
CARGO_TARGET_DIR="$scratch/target" cargo build --frozen --release -j 2 \
  --manifest-path research/audits/v0.2.0/probes/differential/Cargo.toml
/usr/bin/python3 -B "$scratch/measure.py"
```

The original scratch run created the same wrapper directly at the scratch root. The wrapper creates a fresh `run/`, launches `../target/release/ferreth-audit-differential leak </dev/null` in its own process session, captures merged output, and polls every 250 ms. The 150 s, printed iteration-5000, 5,100-thread and 3 GiB RSS guards are polled. The progress guard uses the probe’s periodic log and does not impose an exact frame limit. The published package panicked first on the captured run. The process exit code is zero because the probe catches the panic. Read the terminal log line to identify the failure. Treat the attempt number as host-specific. [Original probe](../audits/v0.2.0/probes/differential/src/main.rs)

| Retained item | Provenance |
| --- | --- |
| [measure.py](baseline/measure.py) | Original wrapper, byte-identical. |
| [samples.csv](baseline/samples.csv) | Original measurements, byte-identical. Sizes are bytes. `last_completed_index` is the last printed progress index, with `-1` before the first progress line. One final sample has no process counters because the process disappeared during sampling. `free_bytes` and `speculative_bytes` are host-wide page counts converted to bytes. |
| [probe.log](baseline/probe.log) | Presentation copy. The invoking user’s Rustup home prefix is replaced with `<RUSTUP_HOME>`. Error text, source location within Rust, iteration numbers and other content are preserved. |

The wrapper’s terminal summary was recorded in the Phase 0 session output. It reported 48.403 s, 188 successful process samples, child peak RSS 1,147,781,120 bytes, and an exit-race `proc_pidinfo` error `(0, 3)` in the final poll. Initial host free/speculative bytes were 288,587,776 / 57,622,528. After exit they were 1,817,231,360 / 143,802,368. Sandbox-denied `sysctl` reads left total physical memory and the current kernel thread limit unverified. The summary was printed to the console and no independent summary file was recovered.

## Phase 2A — Standalone UART witness

The source, manifest, lock and sampling script were recovered byte for byte. The manifest and source match the [published reproducer](https://github.com/d0iasm/rvemu/issues/41). Copy them to scratch before invoking Cargo so the original manifest resolves as a standalone package outside Ferreth’s workspace. From the consolidation repository root:

```sh
lab="$PWD/research/four-engines"
scratch=$(mktemp -d /private/tmp/rvemu-uart-repro.XXXXXXXX)
mkdir "$scratch/src"
cp "$lab/uart-reproducer/"{Cargo.toml,Cargo.lock,measure.sh} "$scratch/"
cp "$lab/uart-reproducer/src/main.rs" "$scratch/src/"
cd "$scratch"
cargo build --offline --locked
cargo tree --offline --locked --depth 1
set -o pipefail
/bin/bash measure.sh | tee measurements.txt
```

The upstream report records original lock generation with `cargo generate-lockfile --offline`. Replays use the retained lock. The program explicitly drops each emulator, pauses after each 25 drops for sampling, and stops after 100. The original sampler takes a second snapshot five seconds after the first sample following the last drop. It has no wall-clock watchdog. For a replay, supervise the scratch process and its child with an external timeout when available. Expected counts on the recorded host are 1, 26, 51, 76, 101 and 101, followed by normal process exit. The expected lifecycle behavior for a successful headless variant is a return to the initial thread count after each group of drops.

[Captures](uart-reproducer/captures/) retain the original measurement summary, six process-wide RSS/VSZ snapshots and the checkpoint log byte for byte. RSS and VSZ are in KiB. The six thread snapshots preserve every sampled thread row and measurement, with the local username replaced by `REDACTED` and trailing spaces removed. The captured stderr was empty. Build output, device-tree files and binaries were omitted. The post-drop sample shows continued thread retention after RSS fell sharply. Both RSS values are process-wide observations and do not attribute memory to individual workers.

## Verification commands for a subsequent candidate

These commands are drawn from the existing acceptance and benchmark records. Run them only at the authorized experiment or release checkpoint. A scratch checkout keeps generated rvemu files out of the working tree used for review. The new headless and endurance probes still need implementation.

```sh
# Focused ABI, instruction count, image identity and fault controls.
cargo test --frozen -p ferreth-compiler --test rv64_executor \
  --test rv64_guest_initialization --test rv64_guest_memory --test rv64_guest_result \
  --test rv64_final_image --test rv64_execution --test rv64_frame_gas -- --test-threads=1
cargo test --frozen -p ferreth-compiler --lib orchestrator::tests -- --test-threads=1

# Current frame-level conformance and frozen observations.
cargo test --frozen -p ferreth-conformance --test adr002_frame_gas \
  --test rc_revm_conformance -- --test-threads=1
cargo test --frozen -p ferreth-conformance --test push32_conformance -- --nocapture --test-threads=1
scratch=$(mktemp -d)
FERRETH_GHOST_ACTUAL="$scratch/actual.tsv" cargo test --frozen -p ferreth-conformance \
  --test ghost_of_ro_baseline -- --ignored --test-threads=1
cmp research/ghost-of-ro/baseline.tsv "$scratch/actual.tsv"

# Historical arithmetic and canonical guest benchmark scopes.
cargo run --locked -p ferreth-conformance -- bench --op ALL --cases 1000 --seed 42 --format json
cargo run --locked -p ferreth-conformance -- bench guest --format json
```

For the release checkpoint, also apply the unfiltered workspace suite, opt-ins and capacity gates, differential and corruption campaigns, formatting, frozen build, Clippy, Rustdoc and CI. The release artifacts carry the exact established commands and expected observations. [Proposed v0.2.1 gates](../../docs/bitacora/2026-11-29.md#proposed-v021-release-acceptance) · [Established acceptance commands](../../docs/releases/v0.2.0-acceptance.md) · [Audit campaigns](../audits/v0.2.0/README.md#4-reproduction) · [Benchmark runbook](../../docs/runbooks/benchmark.md)

## Phase 3B — The Trial of Endurance

The macOS arm64 run completed both 5,000-frame campaigns with one native thread and validated every frame against expected guest state and bounded registry observations. The annex holds the exact revisions, scratch patch, executable replay, resource checkpoints, platform dispositions and regression results. [Phase 3B laboratory](phase-3b/README.md)
