#!/usr/bin/env bash
# Reproduces the verifier single-word corruption sweep (finding F-001).
# Copies crates/ferreth-compiler to an isolated directory, installs the probe as
# a child of compiler::symbolic, and runs it. Repository sources are not modified.
set -euo pipefail
repo="$(cd "$(dirname "$0")/../../../../.." && pwd)"
work="${AUDIT_WORK:-$repo/target/audit-v0.2.0/verifier-copy}"
rm -rf "$work"
mkdir -p "$work"
cp -R "$repo/crates/ferreth-compiler/." "$work/"
cp "$repo/Cargo.lock" "$work/Cargo.lock"
printf '\n[workspace]\n' >> "$work/Cargo.toml"
cp "$(dirname "$0")/audit_probe.rs" "$work/src/compiler/symbolic/audit_probe.rs"
printf '\n#[cfg(test)]\nmod audit_probe;\n' >> "$work/src/compiler/symbolic.rs"
cd "$work"
CARGO_TARGET_DIR="$repo/target/audit-v0.2.0/build-probe" \
  cargo test --offline --lib verifier_single_word_corruption_sweep -- --ignored --nocapture 2>&1 \
  | grep -E '^(PROBE|WORD|SUMMARY|WITNESS)|panicked|error' 
