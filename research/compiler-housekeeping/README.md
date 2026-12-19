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
