#!/bin/bash
set -euo pipefail
lab=${1:?scratch root}
mkdir -p "$lab/gate-logs"
cd "$lab/candidate"
logs="$lab/gate-logs"
run() {
    local name=$1 status=0
    shift
    "$@" </dev/null >"$logs/$name.stdout" 2>"$logs/$name.stderr" || status=$?
    printf '%s\t%s\t%s\n' "$name" "$status" "$*" | tee -a "$logs/status.tsv"
    return "$status"
}
run tree cargo tree --frozen -i rvemu
run fmt cargo fmt --all -- --check
run wasm-lib cargo check --frozen --manifest-path "$lab/wasm/Cargo.toml" -j 2 -p rvemu --lib --target wasm32-unknown-unknown
run build cargo build --frozen -j 2 --workspace
run workspace cargo test --frozen -j 2 --workspace --no-fail-fast
run focused cargo test --frozen -j 2 -p ferreth-compiler --test rv64_executor --test rv64_guest_initialization --test rv64_guest_memory --test rv64_guest_result --test rv64_final_image --test rv64_execution --test rv64_frame_gas -- --test-threads=1
run orchestrator cargo test --frozen -j 2 -p ferreth-compiler --lib orchestrator::tests -- --test-threads=1
run portable cargo test --frozen -j 2 -p ferreth-conformance --test adr002_frame_gas --test rc_revm_conformance -- --test-threads=1
run push32 cargo test --frozen -j 2 -p ferreth-conformance --test push32_conformance -- --nocapture --test-threads=1
run frozen env FERRETH_GHOST_ACTUAL="$logs/canonical.tsv" cargo test --frozen -j 2 -p ferreth-conformance --test ghost_of_ro_baseline -- --ignored --test-threads=1
run identity cmp research/ghost-of-ro/baseline.tsv "$logs/canonical.tsv"
run capacity cargo test --frozen -j 2 -p ferreth-compiler --lib capacity -- --ignored --nocapture --test-threads=1
run historical-capacity cargo test --frozen -j 2 -p ferreth-linking-spike --test capacity_probe -- --ignored --nocapture --test-threads=1
run arithmetic cargo run --frozen -j 2 -p ferreth-conformance -- bench --op ALL --cases 1000 --seed 42 --format json
run guest cargo run --frozen -j 2 -p ferreth-conformance -- bench guest --format json
run bench-guest-identity cmp research/ghost-of-ro/guest-benchmarks.json "$logs/guest.stdout"
run bench-arithmetic-identity python3 -c 'import json,sys; a,b=map(lambda p: json.load(open(p)),sys.argv[1:]); assert a == b' runs/rv64-arithmetic.json "$logs/arithmetic.stdout"
run clippy cargo clippy --frozen -j 2 --workspace --all-targets -- -D warnings
run rustdoc env RUSTDOCFLAGS='-D warnings' cargo doc --frozen -j 2 -p ferreth-compiler --no-deps
