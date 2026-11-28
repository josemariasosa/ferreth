# Phase 4B — Preserve the Relics

The maintainer accepted the read-only Phase 4A audit in conversation and authorized test preservation and replay. This handoff persists the accepted findings and exact inventory. The entry branch was `refactor/ghost-of-ro` at `f36af1a6633fef900dba007f789feb6eccb1d935`, with a clean worktree and index, no unmerged entries and one registered worktree.

## Accepted Phase 4A audit

The five public unlinked generators are `generate_guest_push1`, `generate_guest_pop`, `generate_guest_dup1`, `generate_guest_add` and `generate_guest_sub`. The two public carriers are `GeneratedRv64` and `GeneratedRv64LinkMetadata` in `rv64::codegen`. The canonical production compiler and execution paths have zero callers of these candidates. The compiler CLI has one PUSH1 translation branch. The original LF-026/LF-027 probe calls the unlinked PUSH1 generator in its pinned checkout. The live historical capacity probe has zero dependencies on the candidates.

| Package and integration target | Tests dependent on raw artifacts at the pin | Accepted disposition |
| --- | ---: | --- |
| Compiler `rv64_push1` | 3, the whole target | Preserve singleton values, expected metered body words, stack and ABI through the canonical PUSH1 table and stepped overflow witnesses. Replay the exact raw words, overflow sentinel and fragment counts at the raw pin. |
| Compiler `rv64_pop` | 1, `pop_generator_is_a_minimal_stack_pointer_only_body` | Preserve canonical POP body words, stack-pointer and fault checks. Replay the raw body at the pin. The three canonical integration tests remain live. |
| Compiler `rv64_dup1` | 1, `rc_ro_and_generator_share_the_linked_rv64_behavior` | Preserve canonical DUP1 word layout, full-width copy, depth, allocation and fault checks. Replay the raw-generator comparison at the pin. The four canonical integration tests remain live. |
| Compiler `rv64_guest_add` | 6, the whole target | Preserve the original operands, max-depth case, lower-slot alias and inactive top, with existing independent word, reassembly, call/return and ABI checks. Replay raw layout, link offsets and trampoline behavior at the pin. |
| Compiler `rv64_guest_sub` | 5, the whole target | Same disposition for SUB, including original borrow and wrap cases and top-first order. |
| Compiler `rv64_push1_program` | 2, `mixed_linker_keeps_the_generated_add_core_machine_code_unchanged` and `mixed_linker_keeps_the_generated_sub_core_machine_code_unchanged` | Keep the independent canonical leaf word and fingerprint checks. Replay both generator-to-embedded-core comparisons at the raw pin. |
| Conformance `rv64_guest_sub` | 1, `sub_uses_evm_top_first_order_confirmed_by_revm` | Port in place to seeded metered execution and direct Cancun REVM. Replay the previous raw-fragment and transaction-reference test at the raw pin. |

The 19 affected tests are spread across seven integration targets. The in-place SUB port resolves one candidate dependency. All 18 generator-dependent compiler tests, five generators, two carriers and the CLI branch remain for maintainer review. All seven integration targets and their test names remain live. Shared emitters and standalone ADD/SUB leaves continue to serve canonical compilation or the independent arithmetic runner. The Phase 0.4–0.5 scripts and their archived evidence retain the LF-specific pin.

## Replacement witnesses

All stack inputs below are in bottom-to-top order. Phase 4B expands existing tests under the accepted ADR-001 and ADR-002 contracts.

| Witness | Original input and expected result | Provenance and checks |
| --- | --- | --- |
| `short_push_programs_preserve_layout_and_execution` | Individual PUSH1 values `0`, `5`, `255`, each at EOF and with STOP, yielding one matching word | Compiler `rv64_push1` singleton value test. Canonical body words, composition/layout, published stack, final pointer, guards, reserved registers, gas and instruction counts stay asserted. |
| `arithmetic_boundary_and_repeated_call_vectors` | ADD `[5,3]` → 8, `[2^128-1,1]` → `2^128`, `[MAX,1]` → 0. SUB `[1,2^128]` → `2^128-1`, `[1,0]` → MAX. | Compiler `rv64_guest_add` and `rv64_guest_sub` ordinary, carry, borrow and wrap tests. Canonical EOF, budget 3 and 49 body + 9 publisher instructions for each successful singleton. |
| Same arithmetic witness | Lower limbs `[7,11,13,17]`, top limbs `[19,23,29,31]`. ADD yields limbs `[26,34,42,48]`, SUB `[12,12,16,14]`. Both underflow with seed `[9]`. | Raw alias and one-slot underflow tests. The existing failure-path observer checks the whole allocation and both guards at each step, plus pointer and ABI registers. |
| Same arithmetic witness at maximum depth | 1,022 zero words followed by `[5,3]`, with ADD yielding 8 or SUB yielding `MAX-1` in slot 1,022. Final depth 1,023. | Original maximum-depth tests. The canonical witnesses also verify the entire live result and retain the existing random full-stack vectors. |
| `observe_guest` | Compare all 32 bytes at `next_free - EVM_WORD_SIZE` before the arithmetic leaf call and immediately after the one-instruction retirement | Raw ADD/SUB inactive-top checks. The same observer verifies call and return PCs, return address, operand pointers, unchanged `s1` through the leaf, retirement by one word and static/dynamic instruction contracts through its callers. |
| `sub_uses_evm_top_first_order_confirmed_by_revm` | SUB at EOF with budget 4. Seeds `[5,3]`, `[3,5]`, `[5,5]` produce `[MAX-1]`, `[2]`, `[0]`. | Original conformance SUB vectors. Both engines return normally with 1 gas remaining. Ferreth publishes code 0 and gas used 3. The complete guest stack equals the directly observed Cancun REVM stack. |

### Retired-slot corruption control

In a detached clone at the raw pin, apply only the three compiler test changes. Immediately after the post-retirement read in `observe_guest`, add `retired_top[0] ^= 1;` to the test observer. Run from that checkout before and after removing the injected line.

```sh
cargo test --frozen -p ferreth-compiler --lib \
  compiler::symbolic::tests::arithmetic::arithmetic_boundary_and_repeated_call_vectors -- --exact
```

The corrupted observation exited 101 with one failure at the retired-slot assertion, slot `0x80101020`, call `0x80000034`. The observed first byte was 2 and the expected first byte was 3, with the other 31 bytes zero in both arrays. The restored observation exited 0 with one pass. The observer was restored byte for byte, then the candidate patch was reversed in the detached clone. The first shell wrapper used zsh's read-only `status` variable and failed to record the exit. A Bash retry restored the observer but could not reverse the pre-format candidate with the formatted patch. The final run applied and reversed the same formatted patch. The detached checkout finished clean.

## Replay toolchain

Darwin arm64, rustc `1.98.1 (48a229cea 2026-09-01)` with LLVM 22.1.8, Cargo `1.98.1 (797e8a9bc 2026-08-05)`, rustfmt `1.9.0-stable`, Clippy `0.1.98`, DTC `1.8.1`, Git `2.54.0 (Apple Git-157)`, Bash `3.2.57(1)` and system Python `3.9.6`. EELS used Python `3.14.5` and execution-specs pin `d15ecf40062fcfe20d23b7b5ff1c078bcbe251c3`. Both Cargo locks pin asm-rs 0.2.0, rvemu 0.0.11, REVM 43.0.3 and revm-interpreter 43.0.2. Each replay used a separate detached checkout and build output with its own lockfile.

## Raw-artifact replay at f36af1a

Run from the repository root with a fresh capture directory.

```sh
repo="$PWD"
out="$repo/target/phase-4b"
mkdir -p "$out"
git clone --shared --no-checkout "$repo" "$out/raw-source"
git -C "$out/raw-source" switch --detach f36af1a6633fef900dba007f789feb6eccb1d935
cd "$out/raw-source"
git status --porcelain=v1 --branch
git rev-parse HEAD
shasum -a 256 Cargo.lock
cargo test --frozen -p ferreth-compiler --test rv64_push1
cargo test --frozen -p ferreth-compiler --test rv64_pop
cargo test --frozen -p ferreth-compiler --test rv64_dup1
cargo test --frozen -p ferreth-compiler --test rv64_guest_add
cargo test --frozen -p ferreth-compiler --test rv64_guest_sub
cargo test --frozen -p ferreth-compiler --test rv64_push1_program
cargo test --frozen -p ferreth-conformance --test rv64_guest_sub
cargo run --frozen -q -p ferreth-compiler -- translate --op PUSH1 --value 2
cargo run --frozen -q -p ferreth-compiler -- translate --op PUSH1 --value 5
git status --porcelain=v1 --branch
shasum -a 256 Cargo.lock
```

All commands exited 0. The detached checkout was clean before and after, with lockfile SHA-256 `74afb06b2f7e93cbfed7c51e0bdb136c158e6f3de9b24ca1129b6ce389660834` both times. The six compiler targets passed 3, 4, 5, 6, 5 and 23 tests in command order. The historical SUB conformance target passed 1. There were zero failures, ignores or filters.

The original research translation command used value 2. The value-5 command corroborates the CLI runbook and the raw compiler fixture. Both printed 11 machine words. In order, the value-2 words were:

```text
000082b7 005402b3 0254f063 00200293 0054b023 0004b423
0004b823 0004bc23 02048493 0080006f 0000006f
```

Value 5 changed the fourth word to `00500293`. The final two words were the forward continuation and the patchable overflow self-jump. Exact stdout SHA-256 was `8218ba355b1e0682a9155db97f1471e71f6e3d1d1fd43b613213fd694b4e0ec7` for value 2 and `22f810b578ccd8547a82ae4ec5589d857057b6fe22480eb738cbdb88beeea15a` for value 5. [Original translation command](../guest-linking/ferreth-linking-architecture.md#11-reproducibility-appendix) · [CLI example](../../docs/runbooks/cli.md)

## LF-026/LF-027 replay at 2aa061c

From the current workspace root, use the existing replay scripts verbatim.

```sh
repo="$PWD"
out="$repo/target/phase-4b"
evidence="$repo/research/guest-linking/phase-0.4-0.5"
export EELS_PYTHON="${EELS_PYTHON:-$repo/research/eels-cancun/.venv/bin/python}"
git clone --shared --no-checkout "$repo" "$out/lf-source"
git -C "$out/lf-source" switch --detach 2aa061cf46794588b8d95d3b252dda2e45c1f338
git -C "$out/lf-source" status --porcelain=v1 --branch
git -C "$out/lf-source" rev-parse HEAD
shasum -a 256 "$out/lf-source/Cargo.lock"
"$EELS_PYTHON" --version
bash "$evidence/reproduce-probes.sh" "$out/lf-source" "$out/lf-capture"
bash "$evidence/reproduce-tests.sh" "$out/lf-source" "$out/lf-capture/tests"
python3 "$evidence/verify.py" "$out/lf-capture" "$out/lf-capture/tests"
git -C "$out/lf-source" status --porcelain=v1 --branch
shasum -a 256 "$out/lf-source/Cargo.lock"
```

All top-level commands exited 0, including the verifier. Both checkout checks showed detached HEAD and a clean tree. Its lockfile SHA-256 was `4712e1d2a8356c6aaac1fa1eed21ff3a7a04ae95d38c5540cfbd814dd3f45d06`. Every subprocess captured by the probe script exited 0. The test script recorded formatting exit 0, two 46-PUSH passes at exit 0, and all four expected 47-PUSH failures at exit 101. EOF and STOP rejected numeric JAL displacements +2056 and +2060, respectively, in both normal and full-stack cases. The fail-fast workspace replay exited 101 with 122 passed and 4 failed. The complete replay exited 101 with 137 passed and the same 4 failures.

The two private encoders returned `0x7fdff06f` (+1048572) for −4. The symbolic assembler returned `0xffdff06f` (−4). Both EELS and direct Cancun REVM completed the 47-PUSH inputs with 47 twos and no gas remaining from 141. Raw EELS/REVM stdout matched the four archived reference captures byte for byte. EELS terminal PCs were 94 (EOF) and 95 (STOP), and REVM reported 95 for both. The probe stdout differed from the tracked archive by four rvemu warning lines present only in the archive. Working DTC accounts for the absent warnings in this run. The other lines matched, including 467 and 468 instructions for the successful 46-PUSH runs. The raw replay output and archive were preserved separately. [Existing replay](../guest-linking/README.md#phases-04-and-05-boundary-and-regression-capture) · [Archived probe](../../runs/phase-0/linking-probe.txt)

## Local validation and exact inventory

Run from the current workspace root. In the table, expand `$GREEN_ARGS`
as these separate harness arguments.

```sh
--exact --skip push32_migrated_full_width --skip push32_migrated_directed --skip push32_migrated_random
```

| Command | Exit | Observed result |
| --- | ---: | --- |
| `cargo fmt --all -- --check` | 0 | Clean. |
| `git diff --check`, `git diff --cached --check` | 0 each | No whitespace errors. For both new evidence files, `git diff --no-index --check /dev/null <file>` exited 1 for the new-file diff and emitted no whitespace diagnostics. |
| `cargo clippy --frozen --workspace --all-targets -- -D warnings` | 0 | Passed with warnings denied. |
| `cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests` | 0 | 38 passed and 3 capacity probes ignored in this selection. |
| `cargo test --frozen -p ferreth-conformance --test rv64_guest_sub` | 0 | 1 passed, covering all three original seeds. |
| `cargo test --frozen --workspace --no-run` | 0 | 34 executables. |
| `cargo test --frozen --workspace -- --list` | 0 before and after | 307 tests. |
| `cargo test --frozen --workspace -- --list $GREEN_ARGS` | 0 before and after | 304 tests. |
| `cargo test --frozen --workspace --no-fail-fast -- $GREEN_ARGS` | 0 | 299 passed, 0 failed, 5 ignored and 3 intentional exclusions. The five opt-ins ran separately below. |
| `cargo test --frozen -p ferreth-conformance --test push32_conformance -- --nocapture --test-threads=1` | 101 | All 508 unique IDs reproduced successful REVM checks and typed Ferreth `UnsupportedInstruction { opcode: 127, offset: 0 }` rejections. Zero canonical successes and zero unexpected failures. Exact failing names match the GREEN exclusions. |
| `cargo test --frozen -p ferreth-conformance --test adr002_frame_gas` | 0 | 38 passed. |
| `cargo test --frozen -p ferreth-conformance --test rc_revm_conformance` | 0 | 4 passed. |
| `python3 research/ghost-of-ro/compare.py` | 0 | Opt-in capture passed. 63 expected, 63 actual, 0 differences. |
| `cargo run --frozen -p ferreth-conformance -- bench --op ALL --cases 1000 --seed 42 --format json` | 0 | All parsed JSON fields matched `runs/rv64-arithmetic.json`. Compact stdout differs in serialization. |
| `cargo run --frozen -p ferreth-conformance -- bench guest --format json` | 0 | The complete stdout matched `guest-benchmarks.json` byte for byte. |
| `cargo test --frozen -p ferreth-compiler --lib capacity -- --ignored --nocapture --test-threads=1` | 0 | All 3 canonical probes passed with the previously accepted bounds. |
| `cargo test --frozen -p ferreth-linking-spike --test capacity_probe -- --ignored --nocapture --test-threads=1` | 0 | 1 passed. The existing source and expectations matched the pin. |

The live historical probe accepted 23,829 PUSH1s at 1,048,536 bytes and
71,489 labels. At 23,830 the 1,048,580-byte artifact overlapped the exit
slot. It accepted 33,332 POPs at 533,404 bytes and 99,999 labels. At 33,333
the projected 533,420-byte artifact hit the 100,000-label ceiling. The
probe also passed the default and configured assembler-limit checks.

The pre-edit listing was captured from the clean Phase 4A pin. Both
selections matched the saved Phase 3C.4 listings exactly by complete
Cargo target header and test name, including the three doctest headers.
The two Phase 4B listings matched the corresponding pre-edit listings.
There were zero added, removed or renamed tests or targets. The
[exact baseline TSV](phase-4a-inventory.tsv) records all 37 target headers,
all 307 names, and GREEN membership. A dash in the test field marks a
target with zero tests. Baseline TSV SHA-256 is
`77cf72b85de816f80c2b7d192e7f770b02865b827d5e9a8566356230bd8e5c22`.
To reconstruct it, pair the ordered Cargo headers from stderr with the
ordered stdout test groups delimited by harness count summaries. Compare
both sets of pairs and retain headers for empty targets.

The first build and Clippy attempt exited 101 because the architectural
capacity constant is a `u64` and vector indices require `usize`. Reusing the
existing full stack's length fixed the build. All results above are from the
corrected candidate. Raw streams, exits, and comparison scripts are in
ignored `target/phase-4b/` on the validation checkout. The Phase 4B results
apply to this test-preservation increment. Run the complete Phase 4 gate
again on any separately authorized removal candidate.
