# The Judgment

RF-037 · 2026-12-02 · Acceptance evidence for Ferreth `aab67b85cbaf342b298c313e546a3c191334c669`

## Baseline and scope

The checkout started clean on `fix/aud-002-headless-executor` at `aab67b85cbaf342b298c313e546a3c191334c669` (`fix(executor): use ferrum-rv for headless native frames`). Local `origin/main` was `fe92988bf45dc8d8b1f8d3a385f5bf098cffcfea`. The compiler manifest selects the Git tag `ferrum-rv-v0.1.0` and frozen Cargo resolves package `rvemu` 0.0.11 at `c484893f501086c37c0a6ef6ca2441d49c944e76`. The cached local tag resolved to the same commit. The committed lock's SHA-256 is `75aea1ee95a32311ffe79878b63d65c40212bbf07929134e027ac27bfb92b971`. No dependency override or production instrumentation was used. Production gates ran in fresh archives of the committed revision with stdin closed and generated files confined to scratch. This subsequent documentation update has no runtime sources, manifests or locks in its diff. [Compiler manifest](../../../crates/ferreth-compiler/Cargo.toml) · [Workspace lock](../../../Cargo.lock)

The native executor calls the headless constructor and each canonical frame creates and drops its own executor. The WASM adapter's existing browser UART constructor is intentional. The historical exhaustion run, registry control, Phase 3A experiments and candidate comparison were left at their recorded baselines. [Adapter](../../../crates/ferreth-compiler/src/rv64/executor/rvemu.rs) · [Orchestrator](../../../crates/ferreth-compiler/src/orchestrator.rs) · [Phase 3B](../phase-3b/README.md)

## Procedure

### Exact-tree gates

Create an archive of the specified commit in scratch and run the macOS commands from its root. The command record uses `$lab` for the scratch path and `$logs` for the gate output directory. Commands use stdin from `/dev/null`. Capture each command's exit status and stop on a failing gate. The direct Cancun REVM PUSH32 test includes 508 specimens across its three Rust tests. The ordinary suite includes the production verifier's 556-mutation regression. [Commands](gate-commands.tsv) · [Results](results.txt) · [PUSH32 test](../../../crates/ferreth-conformance/tests/push32_conformance.rs) · [Permanent verifier sweep](../../../crates/ferreth-compiler/src/rv64/verify/tests.rs)

### Endurance

The release-mode opt-in uses the committed integration-test binary. It checks status and exception code, full live stack, gas limit and settlement, exact body/publisher/total instructions and the native process thread count after each frame. The Phase 3B replays use the same empty input and the same 16 heterogeneous specimens in the same order. The example calls the unmodified public orchestration API. It compares the full image on each frame against the precompiled specimen bytes and checks those bytes against the retained SHA-256. The compiled publisher address is checked against the original registry observation. The API exposes component instruction counts, while the actual body exit PC is internal and was not separately sampled. Darwin malloc snapshots and checkpoint handshakes live in the example. RSS and thread sampling live in the original Phase 3B supervisor. Neither adds an observation hook to Ferreth or ferrum-rv. [Permanent test](../../../crates/ferreth-compiler/tests/rv64_lifecycle.rs) · [Workload order](../phase-3b/coverage.tsv) · [Retained registry oracle](../phase-3b/registry-observations.tsv) · [Example changes](campaign.patch) · [Supervisor](../phase-3b/measure.py)

From the Ferreth root, set `lab` to a new scratch directory that contains the candidate archive above. Use Rust 1.98.1, `dtc` and Python 3. The build emits the permanent integration-test executable path in its JSON output. Run it with `FERRETH_AUD002_ENDURANCE=1 <executable> --nocapture </dev/null` in a fresh scratch working directory and record its exit status. The release build is equivalent to invoking the Cargo test with the environment switch and no `--no-run`.

```sh
evidence="$PWD/research/four-engines"
rev=aab67b85cbaf342b298c313e546a3c191334c669
export CARGO_TARGET_DIR="$lab/release-target"
(cd "$lab/candidate" && cargo test --frozen --release -j 2 -p ferreth-compiler \
  --test rv64_lifecycle --no-run --message-format=json > "$lab/lifecycle-build.jsonl")
mkdir "$lab/probe"
git archive "$rev" | tar -xf - -C "$lab/probe"
example="$lab/probe/crates/ferreth-compiler/examples/judgment_endurance.rs"
mkdir -p "$(dirname "$example")"
patch -s -o "$example" "$evidence/phase-3b/endurance.rs" "$evidence/judgment/campaign.patch"
(cd "$lab/probe" && cargo build --frozen --release -j 2 -p ferreth-compiler \
  --example judgment_endurance)
for campaign in A B; do
  python3 "$evidence/phase-3b/measure.py" \
    "$CARGO_TARGET_DIR/release/examples/judgment_endurance" "$campaign" 5000 \
    "$evidence/phase-3b" "$lab/campaign-$campaign" compare headless
  shasum -a 256 "$lab/campaign-$campaign/"*.bin
done
```

Check each emitted digest and size against the row of the same name in the registry oracle. The supervisor requires every checkpoint, exact completed/attempted totals, zero mismatches, zero caught panics and zero host errors, the final marker, and process exit zero. It polls about every 50 ms with guards of 240 seconds, 3 GiB sampled RSS and a single native thread. Checkpoints are taken before frames, every 250 frame returns, and five and 15 seconds after completion. Wall times include supervision and scheduling and are descriptive. [Resource checkpoints](checkpoints.csv) · [Image digests](images.tsv)

### Independent audit replay

Create a separate archive of the same commit. In its standalone differential lock, substitute only the historical `rvemu` package stanza with the one from the committed workspace lock. This selects the same locked Git package as production while retaining the audit's other pins. In the scratch `run.sh`, replace `cargo build --offline --release` with `cargo build --frozen --release -j 2`. The original script's 2,000-input batches and Python oracles stayed intact. Run both recorded seeds with 6,000 generated inputs each and 63 directed inputs per seed. Require exactly 6,063 JSONL rows and `MISMATCHES: 0` on each.

```sh
probe=research/audits/v0.2.0/probes/differential
bash "$probe/run.sh" 20261129 6000 </dev/null
bash "$probe/run.sh" 7 6000 </dev/null
```

In the separate archive, install the original verifier probe as a test-only module. The frozen production dependency configuration stays in effect. Require 278 original words, zero accepted NOP or bit-20 mutations and five rejected witnesses. The probe prints guest results for the five witnesses via its raw test execution path so the audit can confirm their diagnostic significance.

```sh
cp research/audits/v0.2.0/probes/verifier-coverage/audit_probe.rs \
  crates/ferreth-compiler/src/compiler/symbolic/audit_probe.rs
printf '\n#[cfg(test)]\nmod audit_probe;\n' >> crates/ferreth-compiler/src/compiler/symbolic.rs
cargo test --frozen -j 2 -p ferreth-compiler --lib verifier_single_word_corruption_sweep \
  -- --ignored --nocapture </dev/null
```

The standalone audit remains an independent test harness. No audit tooling, historical lock or historical capture was edited in the worktree. [Original audit](../../audits/v0.2.0/README.md) · [Audit replay output](audit-results.txt)

### Linux arm64 replay

Docker Desktop provided a native arm64 Debian 12 VM with LinuxKit kernel `6.10.14-linuxkit`. The disposable container used the existing `env-embedded-rust:latest` image `sha256:7ff39328e610840d627ca1be60e7de2c4d629dcd388eea36b0fafc5ffac8b2c9`. The image's initial Rust 1.85 and missing `dtc` required provisioning. The first apt attempt as the image's default user exited 100 with a permissions error. Running as root inside the disposable container with Debian HTTPS sources provisioned DTC 1.6.1 and Rust/Cargo 1.98.1. A locked fetch prepared the target dependencies. All production commands use `--frozen` thereafter. The container has no production-tree bind mount. [Linux commands and exits](gate-commands.tsv) · [Provisioning and gate script](linux-gates.sh)

```sh
evidence="$PWD/research/four-engines/judgment"
rev=aab67b85cbaf342b298c313e546a3c191334c669
mkdir -p "$lab/linux/candidate"
git archive "$rev" | tar -xf - -C "$lab/linux/candidate"
cp "$evidence/linux-gates.sh" "$lab/linux/gates.sh"
docker run --rm --pull=never --user 0 \
  --mount "type=bind,source=$lab/linux,target=/work" --entrypoint /bin/bash \
  sha256:7ff39328e610840d627ca1be60e7de2c4d629dcd388eea36b0fafc5ffac8b2c9 /work/gates.sh
```

The pinned ferrum-rv revision contains `.github/workflows/test.yml` (workflow **CI**, push trigger, `ubuntu-latest` and `macos-latest` nightly matrix). It builds and tests the fork and boots xv6. The Ferreth candidate and the local `origin/main` ref have no tracked workflow. The Linux qualification here comes from the committed Ferreth consumer running locally in Linux. A Ferreth release CI gate still needs maintainer disposition. [Pinned fork workflow](https://github.com/josemariasosa/ferrum-rv/blob/c484893f501086c37c0a6ef6ca2441d49c944e76/.github/workflows/test.yml) · [Ferreth release checkpoint](../../../docs/bitacora/2026-12-01.md#a6-the-reckoning--hardening-checkpoint)

## Disposition

| Scope | Qualification |
| --- | --- |
| macOS arm64 native runtime and complete acceptance suite | **PASS** |
| Linux arm64 native runtime, permanent routine and opt-in, frozen workspace/build and canonical capture | **PASS** |
| WASM compiler-library compilation | **PASS** |
| WASM runtime, Linux x86_64, Linux resource endurance and Ferreth CI | **NOT TESTED** |

The initial overlapping heterogeneous attempt failed the supervisor's wall-time check. Its last confirmed checkpoint was 2,750 frames, with one sampled thread and stable live allocation counts. The completed isolated replay used the same 240-second, RSS and thread guards. Both completed macOS workloads held steady post-drop allocations and returned near startup RSS by the 15-second checkpoint. These sampling windows support the lifecycle finding for the tested workloads. They do not identify the allocator or VM mechanism behind RSS residency. [Original attempt and completed runs](results.txt) · [All checkpoint values](checkpoints.csv)

On 2026-12-02 the maintainer accepted The Judgment and marked **AUD-002 RESOLVED** for Ferreth's canonical native executor using the pinned headless constructor. RF-037 is complete. The historical interactive constructor retains its UART worker limitation. AUD-008 remains pending, and the 1 GiB DRAM backing, ROM and device-tree generation, external `dtc`, and its working-directory writes remain separate costs. Branch integration, Ferreth CI and the remaining release findings belong to the v0.2.1 handoff. [Audit disposition](../../audits/v0.2.0/README.md#11-follow-up--aud-002-acceptance-on-2026-12-02) · [Closing handoff](../../../docs/bitacora/2026-12-02.md#on-top-of-mind)
