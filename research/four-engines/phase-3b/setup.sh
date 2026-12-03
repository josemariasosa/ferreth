#!/bin/bash
set -euo pipefail
ferreth=${1:?path to Ferreth checkout}
ferrum=${2:?path to ferrum-rv checkout}
lab=${3:?new absolute scratch directory}
sources="$(cd "$(dirname "$0")" && pwd)"
baseline=66b2ff66f64c6cfb6b7cea3e4ed1129bdf908934
candidate=c484893f501086c37c0a6ef6ca2441d49c944e76

mkdir "$lab"
mkdir "$lab"/{bin,registry,ferrum-rv,wasm}
for name in control candidate control-probe candidate-probe; do
    mkdir "$lab/$name"
    git -C "$ferreth" archive "$baseline" | tar -xf - -C "$lab/$name"
done
git -C "$ferrum" archive "$candidate" | tar -xf - -C "$lab/ferrum-rv"
for name in candidate candidate-probe; do
    patch -d "$lab/$name" -p1 < "$sources/integration.diff"
done

# Generate only the scratch consumer lock; the candidate repository ships no workspace lock.
witness="$lab/control/research/four-engines/uart-reproducer"
cp "$witness"/{Cargo.toml,Cargo.lock} "$lab/wasm/"
mkdir "$lab/wasm/src"
cp "$witness/src/main.rs" "$lab/wasm/src/"
printf '\n[patch.crates-io]\nrvemu = { path = "../ferrum-rv" }\n' >> "$lab/wasm/Cargo.toml"
cargo tree --offline --manifest-path "$lab/wasm/Cargo.toml"
cargo tree --frozen --manifest-path "$lab/control/Cargo.toml" -i rvemu
for name in control candidate; do
    python3 "$sources/instrument.py" "$lab/$name-probe"
    (
        cd "$lab/$name-probe"
        CARGO_TARGET_DIR="$lab/probe-target" cargo build --frozen --release -j 2 \
            -p ferreth-compiler --example phase3b_endurance
    )
    cp "$lab/probe-target/release/examples/phase3b_endurance" "$lab/bin/$name"
done
nm "$lab/bin/control" | awk '/Emulator.*new/{print}'
nm "$lab/bin/candidate" | awk '/Emulator.*new_headless/{print}'
