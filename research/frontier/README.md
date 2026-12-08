# The Frontier — Phase 0 reproduction

2026-12-07 · [RF-038 and proposed acceptance criteria](../../docs/research/the-frontier.md) · [Observed output](results.txt)

Run from the repository root with a warm Cargo cache. The observed baseline is `ed7f03122ca93c4815493998420bf61ef9621b80` on macOS arm64, Rust and Cargo 1.98.1. The standalone probe links the actual frozen production library, and its fixed inputs and assertions are in [probe.rs](probe.rs). The output prints structured Rust errors and their separate display strings. The FNV-1a values are image fingerprints for comparison. Comparing both run logs checks repeatability on this host.

```sh
mkdir -p target/frontier
cargo build --frozen --release -p ferreth-compiler --lib --message-format=json > target/frontier/build.jsonl
rustc --edition=2021 -O -L dependency=target/release/deps \
  --extern ferreth_compiler=target/release/libferreth_compiler.rlib \
  research/frontier/probe.rs -o target/frontier/probe
target/frontier/probe > target/frontier/probe-a.txt
target/frontier/probe > target/frontier/probe-b.txt
cmp target/frontier/probe-a.txt target/frontier/probe-b.txt

cargo test --frozen -p ferreth-compiler --lib capacity -- --ignored --nocapture --test-threads=1 \
  > target/frontier-opt-ins.log 2>&1 </dev/null

cargo build --frozen --release -p ferreth-compiler --bin ferreth-compiler
python3 - <<'PY' > target/frontier/cli.txt
import subprocess

cases = {
    'ADD EOF 5140': bytes([1]) * 5140,
    'DUP1 STOP 10921': bytes([0x80]) * 10921 + bytes([0]),
}
for case, code in cases.items():
    proc = subprocess.run(['target/release/ferreth-compiler', 'execute', '--bytecode', code.hex(), '--gas', '0'], stdin=subprocess.DEVNULL, capture_output=True, text=True)
    print(f'{case}: exit={proc.returncode} stdout={proc.stdout!r}')
    print(proc.stderr, end='')
    assert proc.returncode == 1 and not proc.stdout
PY
```

Both frozen builds, probe compilation, both probe invocations, `cmp`, the opt-in test command and the Python driver exited 0. The opt-ins returned four passes, zero failures and 118 filtered tests. The CLI subprocesses each exited 1 as expected. An initial build command using the wrong CLI target name `ferreth` exited 101. The corrected target is `ferreth-compiler`.

The initial `git ls-remote --exit-code origin refs/heads/main` exited 128 due to sandbox DNS. A scoped retry exited 0 and returned the same `c0cd5c93755c2dd4aa2e41c5d8466b4cc4880ae8` as local `origin/main`. `git rev-list --left-right --count HEAD...origin/main` returned `1 0`. `git diff --exit-code origin/main HEAD -- Cargo.toml Cargo.lock crates` exited 0. The additional commit contains the release provenance procedure and updates to the December 7 bitácora. The earlier hosted CI and AUD-009 commits are ancestors of both refs. See the [December 7 handoff](../../docs/bitacora/2026-12-07.md) for their acceptance states.

### Pinned assembler source

The lock pins registry `asm-rs` 0.2.0, checksum `b43cd6bd0e5c09388248d6619d4f7e79b2f4f86b4aecf1f830430e40acee1455`. In the cached crate inspect `src/assembler.rs` for `ResourceLimits::default`, `Assembler::emit` and `Assembler::finish`. Inspect `src/linker.rs` for `RelocKind::RvJal20` and `RelocKind::RvBranch12`, and `src/error.rs` for `AsmError::BranchOutOfRange`. The output byte limit of 16 MiB is applied after relocation. The label limit applies as labels are registered. The release probe observed both a normal layout error and a JAL range error, and the canonical POP/DUP1 test separately observed label limit diagnostics from the raw assembler.
