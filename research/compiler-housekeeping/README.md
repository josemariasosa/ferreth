# Compiler housekeeping baseline

Accepted source `8308faad5c3231356b7b88d2a2304f5da44e89d0`, reviewed at `311f06642ed249b804a7a7d98e5b690a4a3b541a` (tree `a74832930beea2de8b5cc0c54edc2eebf3fbfce1`). Capture completed before production changes. Darwin arm64, Rust/Cargo 1.98.1, DTC 1.8.1. Cargo.lock SHA-256 `af5d159ed8de9e8f663bb7fb2902f9244d5c2451d2c1ed047ffa33e9873d94db`. See the [approved housekeeping record](../../docs/research/compiler-housekeeping.md).

## Capture and comparison

The public-client probe covers all 83 admitted opcode encodings, including exact and short budgets, truncated PUSH, indexed stack underflow, full stack and excess seed depth, isolated wrappers, memory load/store/RETURN and composed word/memory frames. It captures the exact accepted 262,143-word reservation and first excess, failed full-width accesses and affordable capacity failure, selected publisher and full pre/post metadata, active stack and memory for stepped cases. It records compile and orchestrator errors with Debug and Display, and records standalone leaf source. It is identity evidence for the specified inputs. Existing independent verifier mutations and reference tests supply separate semantic evidence.

`capture.py` obtains precise compiler and alloy rlib paths from Cargo's frozen build messages. It builds `observe.rs` as a standalone public client, executes in a new scratch directory and hashes each complete output file. `baseline.sha256` records 1,894 files from 215 specimens and two standalone source files. Raw observations are generated files (23 MiB) retained locally at `/tmp/ferreth-housekeeping.77IzQa/baseline-approved/records`. The tracked manifest can verify a newly reproduced baseline from the pinned Git revision. Preserve this file for all grouped checkpoints. To compare every source, image and result byte, regenerate the original raw capture if the scratch directory disappears. No candidate is allowed to overwrite the baseline.

Run from the workspace root with the pinned toolchain and dependency cache. The capture tool can operate on a separate checkout of the original revision. Use fresh output paths.

```sh
python3 -B research/compiler-housekeeping/capture.py capture /path/to/baseline /tmp/housekeeping-baseline
cmp research/compiler-housekeeping/baseline.sha256 /tmp/housekeeping-baseline/manifest.sha256
python3 -B research/compiler-housekeeping/capture.py capture . /tmp/housekeeping-candidate
python3 -B research/compiler-housekeeping/capture.py compare /tmp/housekeeping-baseline/records /tmp/housekeeping-candidate/records
cmp research/compiler-housekeeping/baseline.sha256 /tmp/housekeeping-candidate/manifest.sha256
```

For integrity, compare the manifest against the tracked one and then compare raw records. No normalization is applied. The trace uses only the public canonical memory window. Window-specific/private verifier tests exercise the small and equal-rounded windows, raw instruction limit, corrupt images and their errors. Explicit opt-ins and historical release evidence remain independent of the probe.

## Other frozen observations

- `tests.txt` and `ignored.txt` are the exact stdout from `cargo test --frozen --workspace -- --list` and `cargo test --frozen --workspace -- --ignored --list`. 432 named tests, eight ignored. Capture the same stdout for comparison at each grouped checkpoint.
- `arithmetic-baseline.json` and `guest-baseline.json` are the complete stdout of `cargo run --frozen -q -p ferreth-conformance -- bench --op ALL --cases 1000 --seed 42 --format json` and `cargo run --frozen -q -p ferreth-conformance -- bench guest --format json`. Both commands passed. Parsed arithmetic JSON equals `runs/rv64-arithmetic.json` (historical formatting differs). Guest JSON equals the historical metered report byte for byte. Compare candidate stdout directly with these two baseline files.
- `ghost-baseline.tsv` is the current approved MLOAD baseline's exact 63-specimen observation set. `python3 research/ghost-of-ro/compare.py` initially exited 1 on this accepted source. All 63 observations matched historical nonhash fields, with 63 assembly hash and 63 image hash differences. Current publisher source includes the accepted First Memory success-reason store changes, among other intervening source changes. The original historical snapshot remains intact, and the observation test itself passed. Reexecuted using `FERRETH_GHOST_ACTUAL` at a fresh output path, with 63 rows captured before production changes. Use the comparator's `--expected` option against this new MLOAD-specific baseline for housekeeping.

```sh
python3 research/ghost-of-ro/compare.py --expected research/compiler-housekeeping/ghost-baseline.tsv
```

The first public-client build attempt had the wrong Cargo library search directory. The second filtered out the compiler's top-level rlib. Corrected both by using the alloy artifact's dependency directory and Cargo's emitted compiler path. A Python `py_compile` check attempted to write the system Python cache and was denied. The script subsequently ran with `-B`. The first successful public-client capture used gas 13/12 for the simple RETURN specimen, both short. Corrected to the already accepted 16/15 exact/short budgets and reran the full capture on the identical source before freezing the manifest. No production files changed during capture. The historical comparator failure stopped the first baseline shell before a redundant full baseline workspace rerun. The accepted source's existing 424/0/8 qualification remains the baseline evidence. Full workspace execution is required at each approved grouped candidate.

## Combined qualification supplements (December 20)

The pre-housekeeping baseline above is preserved exactly. The following supplementary observations were collected for H9 from the pinned original MLOAD revision and the frozen final combined source. They extend evidence for the existing architecture and do not replace the original capture or historical artifacts. The [combined qualification record](../../docs/research/compiler-housekeeping.md#checkpoint-d--executor-ownership-and-combined-housekeeping-qualification) records exact revisions, environment, commands, results and acceptance status.

### AUD-008 child replay

The current backend fixes the faults that the historical parent expects to panic. Replay each of its 19 children individually, following the observation extraction in `research/the-hollow/ferreth/qualify.py`. The parent remains ignored with its original expectations. The two replay trees were constructed from the exact baseline `311f06642ed249b804a7a7d98e5b690a4a3b541a` and combined candidate `5bdd8f0ba92ec8a24bfc09ca98227e7084a802d1`. Both use the frozen lock and fresh target directories. All 19 children passed in both trees. Their ordered raw records match exactly, including the current canonical image, success-reason fields, result, metrics, raw registers and five formerly panicking DRAM boundary cases. The older Hollow record differs only in its canonical image/result row; all other 18 rows equal the reconstructed MLOAD baseline. This earlier artifact remains unchanged.

From the repository root, using fresh disposable paths:

```sh
review_dir="$(mktemp -d)"
for rev in 311f06642ed249b804a7a7d98e5b690a4a3b541a 5bdd8f0ba92ec8a24bfc09ca98227e7084a802d1; do
    mkdir "$review_dir/$rev"
    git archive --format=tar --output="$review_dir/$rev.tar" "$rev" \
      Cargo.toml Cargo.lock crates research/revm-frame research/guest-linking/phase-1
    tar -xf "$review_dir/$rev.tar" -C "$review_dir/$rev"
    python3 -B research/compiler-housekeeping/combined/replay-aud008.py \
      "$review_dir/$rev" "$review_dir/$rev-observations"
    cmp research/compiler-housekeeping/combined/aud008-mload-replay.txt \
      "$review_dir/$rev-observations/observations.txt"
done
```

The tracked current observation replay is [aud008-mload-replay.txt](combined/aud008-mload-replay.txt), SHA-256 `cc4991482430bc7a797cf20b0a1391aacaf737577a3c23d2c6bfb504769b409f`. It was reconstructed from the accepted MLOAD SHA after the original baseline capture, and the candidate matched every byte. The historical record remains at [The Hollow](../the-hollow/ferreth/aud008.txt).

### Pinned EELS replay

Run with the existing `research/eels-cancun` locked environment. The script verifies installed `ethereum-execution` 2.19.0 and exact VCS revision `d15ecf40062fcfe20d23b7b5ff1c078bcbe251c3`. It replays the eight accepted combined-word rows from the [December 18 handoff](../../docs/bitacora/2026/12-18.md#composition-results) and 15 accepted MLOAD rows from the [MLOAD reference matrix](../../docs/research/first-memory-architecture.md#reference-observations). All 23 assertions passed. The raw EELS diagnostic differences on pre-charge underflow and exceptional stack behavior remain distinct from the accepted Ferreth charge-first contract. Existing direct Cancun REVM and transaction differential tests ran in the combined workspace suite.

```sh
research/eels-cancun/.venv/bin/python -B research/compiler-housekeeping/combined/replay-eels.py > /tmp/ferreth-eels-review.txt
cmp research/compiler-housekeeping/combined/eels-replay.txt /tmp/ferreth-eels-review.txt
```

[Raw reference observations](combined/eels-replay.txt), SHA-256 `5110af33febab0783405e08c73ea906284a1854f7210e7d95130913cd97c8812`.

## Closure M-1 supplements

The replacement candidate `fa222221c4154630d3ee9bca6e62f181992ffffd` was checked against the original MLOAD revision. Neon independently reported exact isolated-wrapper equivalence for the prior candidate at the omitted input depths described in the [finding disposition](../../docs/research/compiler-housekeeping.md#finding-dispositions). The following separate constructor proof reproduces the omitted coverage on the replacement. It leaves the original `observe.rs`, baseline inventory and qualified workspace test names intact.

Create fresh archived trees from the original MLOAD and replacement source, as in the combined AUD-008 replay. Use the same pinned Rust/Cargo and lockfile, fresh target directories and working DTC. This example runs the supplemental wrapper probe before appending a scratch-only stage precedence test. These are research fixtures and are excluded from the production/workspace test inventory.

```sh
closure_dir="$(mktemp -d)"
for rev in 311f06642ed249b804a7a7d98e5b690a4a3b541a fa222221c4154630d3ee9bca6e62f181992ffffd; do
    mkdir "$closure_dir/$rev"
    git archive --format=tar --output="$closure_dir/$rev.tar" "$rev" \
      Cargo.toml Cargo.lock crates research/revm-frame research/guest-linking/phase-1
    tar -xf "$closure_dir/$rev.tar" -C "$closure_dir/$rev"
    python3 -B research/compiler-housekeeping/closure/wrapper-capture.py \
      "$closure_dir/$rev" "$closure_dir/$rev-wrappers"
    cat research/compiler-housekeeping/closure/stage-precedence.rs \
      >> "$closure_dir/$rev/crates/ferreth-compiler/src/compiler/symbolic/tests.rs"
    (
      cd "$closure_dir/$rev"
      cargo test --frozen -p ferreth-compiler --lib \
        compiler::symbolic::tests::scratch_projection_mismatch_preserves_binding_error \
        -- --exact --nocapture --test-threads=1
    )
done
cmp "$closure_dir/311f06642ed249b804a7a7d98e5b690a4a3b541a-wrappers/observations.txt" \
    "$closure_dir/fa222221c4154630d3ee9bca6e62f181992ffffd-wrappers/observations.txt"
```

The wrapper probe uses the same historical API paths at PUSH1 immediates 0/5/255 and ADD/SUB/POP/DUP1 seed depths 0/1/2/1024/1025 (deterministic seed words `1..=depth`). All 23 records match exactly between archives, with complete generated assembly, machine image, guest result, metrics and typed failure diagnostics. SHA-256 of both raw outputs is `7a3f362d36f96ecfc8d81d05758f5a4d9329ba8ce5a94ff076be47fb4d58068a`. The scratch-only precedence test passed on both trees with `projected=44 actual=48 error=Link { description: "RV64 final-image verification failed: unexpected control transfer 0x0040006f at 0x80000008" }`. It demonstrates the binding failure preceding the length-projection mismatch. Raw local logs are retained under `/tmp/ferreth-housekeeping.77IzQa/closure-m1`.

The EELS replay is reference-only. It checks the pinned EELS runtime against existing expected EELS outputs and does not execute Ferreth or directly compare the replacement with EELS. Its 23 rows reproduced the existing raw reference artifact, while the candidate's semantic evidence comes from the frozen MLOAD equivalence capture, current verifier and differential regression suites, and inherited cross-engine evidence at the referenced qualified revisions.
