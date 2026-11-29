# The Giant Word — reproducible PUSH32 research

Which explicit RV64 layout can materialize any four-limb word in one
verified guest image, and which direct Cancun observations must the
canonical implementation preserve? The success criteria for this phase
are a reproduced controlled baseline, independent agreement on decoded
and executed instruction behavior, a reference contract with raw
diagnostics, and a reviewable candidate with measured layout bounds.
The [research findings and proposed design](../../docs/research/giant-word.md)
record decisions for review and the tests required after approval.

## Provenance

| Item | Observed at session start |
| --- | --- |
| Date and host | 2026-11-29, Darwin arm64 (`aarch64-apple-darwin`) |
| Working tree and branch | `/Users/valkyrie/eth/ferreth`, sole worktree, `feat/giant-word` |
| HEAD, local main and locally recorded origin/main | All `4545d5a25281c860571d78fe6bfa443470c8eeb5`. Each merge base with HEAD is that same revision. No ahead/behind difference. Remote state was not refreshed. |
| HEAD tree | `e12644be6233c402815f4b520a1c268e8e03c167` |
| Worktree/index initially | Clean worktree, empty staged diff and no unmerged entries. |
| Relevant ancestor | `e06487e` is the Ghost of RO closure commit. `4545d5a` adds only root README edits on top. The historical Phase 5 report describes its own pre-integration state. |
| Build tools | Rust `1.98.1 (48a229cea 2026-09-01)` / LLVM 22.1.8, Cargo `1.98.1 (797e8a9bc 2026-08-05)`, Git 2.54.0 (Apple Git-157), DTC 1.8.1, Python 3.9.6 for the Rust probe driver |
| Cargo lock | SHA-256 `74afb06b2f7e93cbfed7c51e0bdb136c158e6f3de9b24ca1129b6ce389660834`. asm-rs 0.2.0 with std/riscv, rvemu 0.0.11, alloy-primitives 1.7.3, revm 43.0.3, revm-interpreter 43.0.2 and revm-bytecode 43.0.0. Registry checksums are in the unchanged lock. |
| EELS | Python 3.14.5, ethereum-execution 2.19.0 installed from `d15ecf40062fcfe20d23b7b5ff1c078bcbe251c3`, confirmed through installed `direct_url.json` and pinned by `research/eels-cancun/uv.lock`. |

The committed plan and request agree on a research-only checkpoint
with canonical work reserved for a later maintainer decision. The plan
also requests targeted EELS checks and adjacent capacity probes for
repeated and mixed images at EOF/STOP. Those were included here. The
capacity measurements are for research fixtures. Canonical capacity
belongs to the later checkpoint in the plan. The committed plan's
starting notes described directed reference evidence and RF-033 as
pending. The captures here resolve those investigations. The earlier
bitácora and Phase 5 report still record the historical pending
integration checkpoint at the time of their writing. The current
repository state and supplied maintainer context establish integration.
[Committed plan](../../docs/plans/giant-word.md) ·
[Historical closure](../ghost-of-ro/phase-5.md)

For local source review, Cargo's registry cache contains
`asm-rs-0.2.0/src/lexer.rs` (integer tokens), `src/riscv.rs`
(`"li"`, `encode_li_rv64`, `emit_li_rv64`), and `src/assembler.rs`
(`ResourceLimits`). The direct reference uses the existing
[REVM frame helper](../../crates/ferreth-conformance/tests/support/revm_frame.rs).
In the pinned REVM sources inspect `revm-interpreter-43.0.2/src/interpreter.rs`
(`step`, `halt`), `src/instructions/stack.rs` (`push<N>`),
`src/interpreter/stack.rs` (`push_slice`) and
`revm-bytecode-43.0.0/src/legacy/analysis.rs` (bytecode padding).
The pinned EELS environment provides Cancun's `vm/instructions/stack.py`
(`push_n`), `vm/memory.py` (`buffer_read`) and the interpreter loop.
[Existing EELS runner and setup](../eels-cancun/README.md)

## Artifacts and deterministic inputs

| Path | Purpose |
| --- | --- |
| [baseline.py](baseline.py), [baseline.txt](baseline.txt) | Replay and audit the exact 508-specimen RED gate, full and selected GREEN inventory and outcomes, and all 63 frozen identities. The compact capture preserves the actual counters and observed inventory hash. |
| [run.py](run.py), [probe.rs](probe.rs) | Standalone build and mode dispatch. Cargo selects pinned libraries, then rustc compiles the probe with explicit library paths. All build output is under `target/giant-word`. There is no added Cargo target. |
| [constants.rs](constants.rs), [constants.tsv](constants.tsv) | Materialization A/B/C across 31 curated patterns and 32 xorshift64 draws. Seed `0x243f6a8885a308d3`, shifts 13 left, 7 right, 17 left with u64 truncation and one output per updated state. The 31 directed values also use signed decimal for candidate A. The 220 rows retain exact RV64 source (one instruction per semicolon-delimited segment), hex words in increasing PC order, independent decoded instructions and intermediate values, and final decoded and rvemu values. |
| [literal.txt](literal.txt) | Source, raw words and u64 load results for the same probe's four-limb `.quad` experiment, including the tested relocation syntax failure. |
| [reference.rs](reference.rs), [revm.tsv](revm.tsv) | 65 direct Cancun REVM cases and exact bytecode. Seed depth denotes the distinct stack words 1 through depth in bottom-to-top order. The full seed prefix is checked in every row. A dash denotes an empty observed suffix. Raw and settled gas are recorded separately. |
| [eels.py](eels.py), [eels.tsv](eels.tsv) | 17 paired EELS cases using the existing runner. Stack seed via `PUSH2` adds the recorded prefix bytes and gas to the input. The capture preserves original EELS PCs and gas limits. |
| [layout.rs](layout.rs), [layout.txt](layout.txt) | Candidate capacity and execution probes using valid PUSH1 placeholders only as source templates. Records range checks, label counts, neighboring assembly errors, settled result and dynamic instruction counts for fixed, dense variable and zero variable images. The candidate constants are literal arrays declared in the source. |
| [Research checkpoint](../../docs/research/giant-word.md) | RF-033 through RF-035, normalization, alternatives, proposed fixed layout and verifier, TDD and corruption controls, estimates and approval questions. |

## Exact reproduction

Run from the repository root on the baseline plus these research files.
Have the recorded Rust toolchain, locked Cargo sources and `dtc` on PATH.
The baseline comparator checks the same Cargo target and test names with
the Phase 5 executable basenames and hashes. Different host or toolchain
artifact names can change the inventory digest. Verify inventories by
logical target and test name before interpreting a cross-host mismatch.

```sh
git status --short --branch
git worktree list --porcelain
git rev-parse HEAD 'HEAD^{tree}' main origin/main
git merge-base HEAD main
git merge-base HEAD origin/main
git diff --cached --name-status
git ls-files -u
rustc -Vv
cargo -V
dtc --version
shasum -a 256 Cargo.lock research/ghost-of-ro/baseline.tsv

mkdir -p target/giant-word
python3 research/giant-word/baseline.py > target/giant-word/baseline.txt
diff -u research/giant-word/baseline.txt target/giant-word/baseline.txt

for mode in constants revm; do
  python3 research/giant-word/run.py "$mode" > "target/giant-word/$mode.tsv" || break
  diff -u "research/giant-word/$mode.tsv" "target/giant-word/$mode.tsv" || break
done
for mode in literal layout; do
  python3 research/giant-word/run.py "$mode" > "target/giant-word/$mode.txt" || break
  diff -u "research/giant-word/$mode.txt" "target/giant-word/$mode.txt" || break
done

(cd research/eels-cancun && uv sync --locked)
PYTHONDONTWRITEBYTECODE=1 research/eels-cancun/.venv/bin/python \
  research/giant-word/eels.py research/giant-word/revm.tsv > target/giant-word/eels.tsv
diff -u research/giant-word/eels.tsv target/giant-word/eels.tsv
```

The existing pinned EELS environment was available for the observed run.
`uv sync --locked` is the setup command for a fresh checkout. It was
not needed to execute the observed EELS checks. The Rust probe's
`constants` invocation also writes a compact widths and mismatch summary
to stderr. The full per-word record is the TSV.

The baseline driver invokes the following tests, checks an exit of 101
only for RED, and preserves separate stdout and stderr in the output
directory. All other listed commands expect exit 0.

```sh
cargo test --frozen -p ferreth-conformance --test push32_conformance -- --nocapture --test-threads=1
cargo test --frozen --workspace -- --list
cargo test --frozen --workspace -- --list --exact \
  --skip push32_migrated_directed --skip push32_migrated_full_width --skip push32_migrated_random
cargo test --frozen --workspace --no-fail-fast -- --exact \
  --skip push32_migrated_directed --skip push32_migrated_full_width --skip push32_migrated_random
python3 research/ghost-of-ro/compare.py
```

## Fresh baseline results

RED exited 101 because of exactly the three intended test assertions.
Each of the 508 expected IDs appeared once with direct REVM success and
typed compile rejection of opcode `0x7f` at offset 0. Observed 508 typed
rejections, zero canonical successes and zero unexpected results. The
generator produced 2,698 ADDs and 2,812 SUBs. The test sources, generator,
seed, order and expected outcomes are the original [RF-032 inventory](../../docs/research/ghost-of-ro.md#authorized-push32-red-inventory).

GREEN matched the exact Phase 5 inventory by target and test name and
ran the 288 selected tests. It passed 283, ignored five and failed zero.
The separate offset-2 rejection passed as part of GREEN. The 63-specimen
comparator returned 0 with zero differences. In a separate capture,
the observed TSV was byte-identical to the frozen TSV, whose SHA-256 is
`c6f2ebb5b5d71e17394fb3c8a911639e173ed17cc75ed18a4f36a8d5157ca2a1`.
An initial invocation passed that path as a positional argument to
`compare.py`, which exited 2 because the script accepts only an expected
file option. The byte comparison below and the documented comparator
invocation both passed.

```sh
capture="$(mktemp -d target/giant-word/identity.XXXXXX)"
FERRETH_GHOST_ACTUAL="$PWD/$capture/actual.tsv" cargo test --frozen \
  -p ferreth-conformance --test ghost_of_ro_baseline -- --ignored --test-threads=1
cmp research/ghost-of-ro/baseline.tsv "$capture/actual.tsv"

cargo fmt --all -- --check
cargo clippy --frozen --workspace --all-targets -- -D warnings
cargo test --frozen --workspace --no-run
cargo test --frozen -p ferreth-conformance --test adr002_frame_gas --test rc_revm_conformance
cargo test --frozen -p ferreth-compiler --lib capacity -- --ignored --nocapture --test-threads=1
cargo test --frozen -p ferreth-linking-spike --test capacity_probe -- --ignored --nocapture --test-threads=1
rustfmt --check --edition 2024 --config skip_children=true research/giant-word/{probe,constants,layout,reference}.rs
git diff --check
git diff --cached --check
```

Formatting, Clippy and the 32-executable compile-only build passed.
The focused conformance suites passed 38 and 4 respectively. All three canonical capacity probes and the live historical capacity probe
passed in their separate runs. The full release checklist and post-PUSH32 conformance
are later gates. [Original frozen observations and replay policy](../ghost-of-ro/README.md)
