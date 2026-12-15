# Ferreth dependency qualification reproduction

The [report](../../../docs/research/the-hollow.md#ferreth-dependency-qualification)
defines the qualification scope and disposition. These commands use the
Ferreth qualification checkout with the v0.2.0 manifest and lockfile and
the baseline commit `c3370a5138cdf187cf3949303d5b01f98f242b18` present in
its Git history. The recorded host was macOS 27.2.1 (26B131), Darwin 27.2.0
arm64, with Rust and Cargo 1.98.1 and DTC 1.8.1. Install the
`wasm32-unknown-unknown` target for that toolchain, and make `dtc` and
`shasum` available on PATH. The replay uses Python 3.9 or newer.

## Contiguous baseline and candidate

Run from the root of the qualification checkout. Use disposable copies
because ferrum-rv's native ROM constructor writes fixed DTS and DTB
filenames. If the cache is empty, run `cargo +1.98.1 fetch --locked` in
each copy before the frozen commands.

```sh
hollow_plain="$(mktemp -d)"
mkdir "$hollow_plain/baseline" "$hollow_plain/candidate"
git archive c3370a5138cdf187cf3949303d5b01f98f242b18 |
  tar -x -C "$hollow_plain/baseline"
git archive c3370a5138cdf187cf3949303d5b01f98f242b18 |
  tar -x -C "$hollow_plain/candidate"
cp Cargo.lock "$hollow_plain/candidate/Cargo.lock"
cp crates/ferreth-compiler/Cargo.toml "$hollow_plain/candidate/crates/ferreth-compiler/Cargo.toml"

for hollow_variant in baseline candidate; do
  (
    cd "$hollow_plain/$hollow_variant" || exit
    shasum -a 256 Cargo.lock
    cargo +1.98.1 metadata --frozen --format-version 1 > "../$hollow_variant-metadata.json"
    cargo +1.98.1 fmt --all -- --check
    cargo +1.98.1 clippy --frozen --workspace --all-targets -- -D warnings
    cargo +1.98.1 check --frozen --target wasm32-unknown-unknown -p ferreth-compiler --lib
    env -u FERRETH_AUD002_ENDURANCE -u FERRETH_GHOST_ACTUAL \
      cargo +1.98.1 test --frozen --workspace --no-fail-fast -- --test-threads=1 </dev/null
  ) > "$hollow_plain/$hollow_variant.log" 2>&1
done
```

For dependency verification compare both lockfiles and frozen metadata.
Normalize the disposable checkout roots, the two Cargo Git checkout paths
and the verified rvemu source IDs. Compare resolved package IDs, edges and
features after normalizing the IDs. Metadata also describes the dependency's
own source targets, including the candidate's additional `sparse_dram`
test target. The Git checkout containing the resolved `rvemu` manifest
can be checked with `git rev-parse HEAD 'HEAD^{tree}'`.

## Three-way native differential

```sh
hollow_replay="$(mktemp -d)"
python3 research/the-hollow/ferreth/qualify.py "$hollow_replay" a
python3 research/the-hollow/ferreth/qualify.py "$hollow_replay" b
python3 research/the-hollow/ferreth/qualify.py "$hollow_replay" c
python3 research/the-hollow/ferreth/qualify.py "$hollow_replay" compare
```

The script applies the same observation code to all three disposable
copies. Only C substitutes `Emulator::new_sparse()` for the native
`Emulator::new_headless()` call. The Rust recorder runs after terminal
result validation and uses the existing execution reports. Each record
includes its test thread, machine image key, initial stack, body and
publisher exit PCs and counts, published metadata and final stack, and
total completed RV64 instructions. The image files hold the full machine
code. The comparison checks every byte in each file and counts duplicate
frame records. The existing Ghost capture supplies assembly and image
SHA-256, original bytecode and budget, publisher inventory, and its own
gas, stack and instruction observations.

The workspace run uses the default lifecycle policy and ignored-test
settings. The script then selects the Ghost capture and the native
lifecycle test. It invokes each historical AUD-008 child separately,
requiring exit zero and comparing the retained ordered diagnostics. The
historical parent test still asserts the vulnerable backend's panic
behavior. The permanent `rv64_executor` tests assert the qualified
boundary behavior, including that rejected writes preserve valid bytes.

The separate release endurance invocation uses the existing explicit opt-in.
Run it from `"$hollow_plain/baseline"`, `"$hollow_plain/candidate"` and a
fresh candidate copy with only the native constructor substitution. Create
that copy by repeating the candidate archive and pin steps, then replace
`emulator: Emulator::new_headless(),` with
`emulator: Emulator::new_sparse(),` in
`crates/ferreth-compiler/src/rv64/executor/rvemu.rs`.

```sh
env -u FERRETH_HOLLOW_OUTPUT FERRETH_AUD002_ENDURANCE=1 \
  cargo +1.98.1 test --frozen --release -p ferreth-compiler --test rv64_lifecycle \
  -- --nocapture --test-threads=1 </dev/null
```
