#!/bin/bash
set -euo pipefail
lab=${1:?scratch root}
repo="$lab/candidate"
patch_file="$lab/ferrum-rv"
out="$lab/audit-results"
mkdir "$out"
cd "$repo"
# The probe creates a standalone Cargo workspace. Its own root needs the override.
diff_probe=research/audits/v0.2.0/probes/differential
printf '\n[patch.crates-io]\nrvemu = { path = "%s" }\n' "$patch_file" >> "$diff_probe/Cargo.toml"
for seed in 20261129 7; do
    /bin/bash "$diff_probe/run.sh" "$seed" 6000 </dev/null > "$out/differential-$seed.txt" 2>"$out/differential-$seed.stderr"
    grep -qx 'MISMATCHES: 0' "$out/differential-$seed.txt"
    test "$(wc -l < "target/audit-v0.2.0/diff-$seed.jsonl" | tr -d ' ')" -eq 6063
done

# As in the 2026-12-01 Watchman replay, install the original probe as an
# internal test module in a scratch copy. Retain the workspace lock and override.
cp research/audits/v0.2.0/probes/verifier-coverage/audit_probe.rs \
    crates/ferreth-compiler/src/compiler/symbolic/audit_probe.rs
printf '\n#[cfg(test)]\nmod audit_probe;\n' >> crates/ferreth-compiler/src/compiler/symbolic.rs
cargo test --frozen -j 2 -p ferreth-compiler --lib verifier_single_word_corruption_sweep \
    -- --ignored --nocapture </dev/null > "$out/verifier.stdout" 2>"$out/verifier.stderr"
grep -E '^(PROBE|SUMMARY|WITNESS|test result)' "$out/verifier.stdout"
awk '$1 == "SUMMARY" && $2 != "kind" { words += $3; bad += $4 + $5 }
     END { exit !(words == 278 && bad == 0) }' "$out/verifier.stdout"
test "$(grep -c '^WITNESS .*verifier_accepts=false' "$out/verifier.stdout")" -eq 5
