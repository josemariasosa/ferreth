#!/bin/bash
set -euo pipefail
mkdir -p /work/logs
run() {
    local name=$1 status=0
    shift
    "$@" </dev/null >"/work/logs/$name.stdout" 2>"/work/logs/$name.stderr" || status=$?
    printf '%s\t%s\t%s\n' "$name" "$status" "$*" | tee -a /work/logs/status.tsv
    return "$status"
}
cd /work/candidate
run kernel uname -a
run distro cat /etc/os-release
run apt-https sed -i s@http://deb.debian.org@https://deb.debian.org@g /etc/apt/sources.list.d/debian.sources
run apt-index apt-get update
run apt-dtc apt-get install -y --no-install-recommends device-tree-compiler
run dtc dtc --version
run rustup rustup toolchain install 1.98.1 --profile minimal
export RUSTUP_TOOLCHAIN=1.98.1
export CARGO_TARGET_DIR=/tmp/ferreth-target
run rustc rustc -Vv
run cargo cargo -V
run fetch cargo fetch --locked --target aarch64-unknown-linux-gnu
run tree cargo tree --frozen -i rvemu
run lifecycle env -u FERRETH_AUD002_ENDURANCE cargo test --frozen -j 2 -p ferreth-compiler --test rv64_lifecycle -- --nocapture
run lifecycle-endurance env FERRETH_AUD002_ENDURANCE=1 cargo test --frozen --release -j 2 -p ferreth-compiler --test rv64_lifecycle -- --nocapture
run workspace env -u FERRETH_AUD002_ENDURANCE cargo test --frozen -j 2 --workspace --no-fail-fast
run build cargo build --frozen -j 2 --workspace
run canonical env FERRETH_GHOST_ACTUAL=/work/logs/canonical.tsv cargo test --frozen -j 2 -p ferreth-conformance --test ghost_of_ro_baseline -- --ignored --test-threads=1
run canonical-identity cmp research/ghost-of-ro/baseline.tsv /work/logs/canonical.tsv
