#!/usr/bin/env bash
# Differential campaign: Ferreth(rvemu) vs direct Cancun REVM vs independent
# Python EVM model vs independent Python RV64 interpreter running the compiled image.
# Usage: run.sh [seed] [random_cases]   (defaults: 20261129 6000)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../../../../.." && pwd)"
seed="${1:-20261129}"
count="${2:-6000}"
out="$repo/target/audit-v0.2.0"
mkdir -p "$out"
cd "$here"
[ -f Cargo.lock ] || cp "$repo/Cargo.lock" Cargo.lock
CARGO_TARGET_DIR="$out/build-diff" cargo build --offline --release >/dev/null
# Each rvemu Emulator leaks a stdin-reader thread (finding F-003), so run in
# batches of separate processes to stay below the per-process thread limit.
: > "$out/diff-$seed.jsonl"
start=0
while true; do
  chunk="$("$out/build-diff/release/ferreth-audit-differential" "$seed" "$count" "$start" "$((start + 2000))" </dev/null)"
  [ -z "$chunk" ] && break
  printf '%s\n' "$chunk" >> "$out/diff-$seed.jsonl"
  start=$((start + 2000))
done
python3 "$here/oracle.py" "$out/diff-$seed.jsonl"
