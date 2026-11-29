# Phase 5 — Close the Tomb

Independent closure audit for [RF-032](../../docs/research/ghost-of-ro.md).
The maintainer authorized Phase 5 after reviewing Phase 4C. This report
records the audit and fresh gates for maintainer review. Acceptance and
integration are pending.

## Baseline and toolchain

| Item | Observed |
| --- | --- |
| Active branch and HEAD | `refactor/ghost-of-ro`, `cacdb54925eac4e08dea88c3da4986347085893d` |
| Tested tree | `9b6ec24e43a3ae67c9036d4ad243871e88177fed` |
| Accepted functional revision and handoff parent | `e2477be1c18b1f3218dd6a9311ae21f5ffe658f5` |
| Local `main`, recorded `origin/main`, and merge base | `bdce7301d3fe89d920b5e7f1a55f7b246275c1fd`. Local branch is 0 behind and 14 ahead. Remote refs were not refreshed. |
| Index and worktree at entry | Clean including untracked files, no unmerged index entries, one registered worktree. |
| Handoff delta | Five Markdown modifications only: `docs/bitacora/2026-11-27.md`, both plans, `docs/research/ghost-of-ro.md` and `research/ghost-of-ro/phase-4c.md`. |
| Toolchain | Darwin arm64, Rust and Rustdoc 1.98.1 (`48a229cea`, LLVM 22.1.8), Cargo 1.98.1 (`797e8a9bc`), rustfmt 1.9.0-stable, Clippy 0.1.98, DTC 1.8.1, system Python 3.9.6, Bash 3.2.57, Git 2.54.0 (Apple Git-157). |
| Workspace lock SHA-256 | `74afb06b2f7e93cbfed7c51e0bdb136c158e6f3de9b24ca1129b6ce389660834`. asm-rs 0.2.0, rvemu 0.0.11, alloy-primitives 1.7.3, REVM 43.0.3 and revm-interpreter 43.0.2. |

The live build used a new Cargo target directory,
`target/phase-5/live-build`, and the two pinned replays used separate build
directories and locks. The raw streams, numeric statuses, exact command
arguments and working directories are under `target/phase-5/` in this
checkout. The exact inventory TSV, unmodified runtime capture TSV, benchmark
streams, replay probes and comparison results are there too. The linked
recipes and recorded results are the portable record. No prior gate logs
were used as fresh evidence.

## Retirement delta and public callers

I reviewed the complete `git diff main..HEAD`, including tests, production
exports, workspace manifests and replay scripts. The Rust endpoint diff
has 35 paths, 1,525 additions and 2,665 deletions. Manifests and the lock
are unchanged. The committed branch also contains the frozen observations,
migration witnesses, roadmap and a Dragon artwork addition from `0172af9`.
These are part of the inspected baseline. [Original scope and inventory](../../docs/research/ghost-of-ro.md#responsibilities-and-inventory)

| Retired surface | Source-derived disposition |
| --- | --- |
| `execution::ProgramRunner` | The struct, Rust operand stack, dispatch to leaf runners, host exceptions and top-word projection were removed in `3cf20e7`. The former compiler integration callers and conformance helper chain are gone. Neither CLI nor benchmark dispatch reaches a host EVM interpreter. |
| Whole-program patch oracle | `d057810` removed `compile_evm_bytecode_legacy`, `compile_push1_program_legacy`, `compile_supported_program_legacy`, their operation carriers, string patchers and relative JAL/word helpers. The affected tests now build through the symbolic compiler. |
| Singleton patch oracle | `d0567e2` removed `link_guest_add`, `link_guest_sub`, `link_guest_arithmetic`, the linked carrier, legacy epilogues and duplicated numeric helpers. The symbolic compiler's `assembly_error` adapter still translates assembler errors. |
| Unmetered layout verifier | `4834c19` removed unmetered PUSH1/POP/DUP1/arithmetic fragment variants and `PushOnly`, `Mixed` and `IsolatedArithmetic` publisher layouts. The remaining Normal-only layout handles STOP and EOF, while positive-cost layouts include OOG. |
| Raw generators and carriers | `e2477be` removed the five `generate_guest_{push1,pop,dup1,add,sub}` functions, `GeneratedRv64`, `GeneratedRv64LinkMetadata` and the `rv64::codegen` export. `translate` dispatches only ADD and SUB. The former PUSH1 invocation reaches usage. |
| Residual reference | `research/guest-linking/phase-0.4-0.5/probe.rs` still imports the obsolete generator by design. It is outside Cargo targets and `reproduce-probes.sh` compiles it against the pinned `2aa061c` library. The live `ferreth-linking-spike` capacity test includes its own unmetered symbolic PUSH fixture and uses the current public `validate_generated_code` helper. Research docs, saved outputs and pins are historical witnesses. |

The live caller trace starts with the CLI `main.rs::execute` bytecode arm
and conformance guest benchmarks. Both enter `execute_guest_evm_bytecode`,
which delegates to the seeded variant. The bytecode and seeded callers pass
through `compile_evm_bytecode` and the private `execute_linked_program`.
PUSH1 uses the empty-stack entry directly. The seeded ADD, SUB, POP and DUP1
adapters compile one opcode and call the same private runner with
`u64::MAX`. ADD/SUB retain their compile-error mapping. The runner's
private `execute_raw_program` has exactly one caller, which supplies bytes
and publisher PCs from the verified artifact. It loads and initializes
rvemu, optionally seeds the stack, runs to the selected publisher, then to
the pre-fetch exit sentinel. The host validates the published frame and
reads the complete live stack. Decoding for display and static disassembly
have no execution role. [CLI](../../crates/ferreth-compiler/src/main.rs) ·
[Adapters and runner](../../crates/ferreth-compiler/src/orchestrator.rs) ·
[Benchmark callers](../../crates/ferreth-conformance/src/benchmark.rs)

Standalone `translate --op ADD|SUB` uses `Opcode::assembly`. The
arithmetic benchmarks and leaf differential tests call
`execution::Rv64Runner`, which assembles and executes those pointer-ABI
leaves through the low-level rvemu executor with its own return sentinel.
The metered arithmetic wrappers embed the same leaf writers and call them
with guest stack addresses. The public low-level executor accepts RV64
input and has no EVM decoding or alternate bytecode compiler.
[Standalone leaves](../../crates/ferreth-compiler/src/lib.rs) ·
[Leaf runner](../../crates/ferreth-compiler/src/execution.rs) ·
[Metered wrapper](../../crates/ferreth-compiler/src/rv64/opcodes/arithmetic.rs)

### Mandatory verifier layers

`compile_evm_bytecode` calls `symbolic::compile`, then `compose` and
`verified_program`. Width-aware admission happens through the detailed
decoder. Each positive-cost fragment emits an unsigned sufficiency check
and guest debit before stack validation. The composer emits one RV64 source
and obtains the assembled image and publisher labels. After checking the
code reservation and resolving fragment-owned declarations, it requires:

1. `verify_declared_transfers` to check width and every encoded body
   branch, JAL and JALR against the resolved declarations.
2. `verify_final_image` to check the declared opcode sequence's fixed
   fragment layouts, charges, transfer addresses and roles, arithmetic
   cores, publisher words and image extent. It uses the requested
   fragment kinds, publisher layout and resolved PCs without access to the
   transfer declaration table.

Both calls propagate errors before construction of the artifact. The
direct DUP1 test rejects the swapped publisher targets with the intact
declarations, accepts them in the declaration scan after the declarations
are changed, and still rejects them in the layout verifier. The companion
test exercises the composer's `verified_program` gate. GAS controls
cover charge and publication mutations, including agreeing declarations
with the wrong OOG target. Literal body tests also check the non-transfer
words of selected stack operations. The independent fixed-layout checks
do not constitute a general RV64 semantic proof.
[Composer and error propagation](../../crates/ferreth-compiler/src/compiler/symbolic.rs) ·
[Verifier](../../crates/ferreth-compiler/src/rv64/verify.rs) ·
[Direct controls](../../crates/ferreth-compiler/src/rv64/verify/tests.rs) ·
[GAS controls](../../crates/ferreth-compiler/src/compiler/symbolic/tests/gas.rs)

## Evidence disposition

The named mappings below reconcile the removals with live witnesses and
historical observations. Compilation identity, execution parity and historical
mechanisms establish different properties.

| Original assertions | Accepted disposition checked at Phase 5 |
| --- | --- |
| Host underflow at depth 0/1 and empty-result refusal | `canonical_frames_publish_underflow_and_empty_completion` keeps the original ADD/SUB bytes, guest exception code, stack preservation and settlement, and checks successful empty completion. Host error strings and instruction indices belonged to the retired interpreter. |
| Host DUP1, GAS and POP refusals | `dup1_executes_in_supported_bytecode_sequences`, `gas_decodes_with_offsets_and_first_stop`, `canonical_admission_distinguishes_immediates_and_first_stop` and canonical POP coverage preserve decode, exact offsets, first STOP and supported execution. Host-only refusal messages have no canonical behavior to preserve. |
| Supported sample and differential arithmetic | `canonical_sample_matches_complete_revm_frame` keeps the exact bytes and decode projection, stack and gas. The ten Phase 1 directed and 500 seeded frames remain independently GREEN. |
| Full-width interleaving, seven directed and 500 historical random programs | Original bytecode inputs, generator and expectations survive as the three exact RED tests. The seeded split prefix/suffix witnesses remain GREEN. The original single-frame parity waits for PUSH32. |
| Short, truncated and long PUSH1, explicit STOP and EOF | `short_push_programs_preserve_layout_and_execution`, `frontend_preserves_truncated_push_and_first_stop`, `long_push_programs_take_distant_overflow` and the six `repeated_push1_4` cases preserve literal body words, reassembly, independent destinations, exact 46/47 PUSH success and seeded overflow, counts and unchanged allocation at the fault. |
| LF-026 numeric forward boundary and LF-027 signed JAL | Canonical distant-jump runtime witnesses preserve destination and execution checks. `assembler_replays_historical_numeric_jal_ceiling_and_signed_transfer` checks numeric rejection and symbolic words at +2048/+2056/+2060/+2064/+2068 and the signed transfer. The separate `2aa061c` replay preserves the original +2056/+2060 linker failure and negative encoding in the pinned helpers. Symbolic capacity is the live compiler requirement. |
| Mixed POP/DUP1 layouts and stack boundaries | `pop_runtime_boundaries`, `dup1_runtime_boundaries`, `mixed_stack_operations_preserve_stack_and_metrics` and literal body and transfer checks preserve successful and failing path observations. Full allocation, both guards, reserved registers and split counts stay covered. |
| Mixed and singleton arithmetic layout, leaf identity and runtime | `replays_all_phase_one_mixed_specimens`, `arithmetic_boundary_and_repeated_call_vectors`, `standalone_arithmetic_core_words_and_fingerprints_match` and `isolated_arithmetic_uses_the_canonical_metered_image` preserve seeded and repeated arithmetic, exact leaf words, placement, fingerprints, reassembly, call/return, aliasing, retired slot and canonical image equality. |
| Two legacy-only verifier fixtures | `rejects_wrong_roles_and_local_anchors_in_reassembled_mixed_image` and `verifies_fragment_and_publisher_inventory_and_publication_roles` preserve roles, local anchors, extent, inventory and publication against metered layouts. Independent corruption tests exercise both layers. |
| Legacy-only order, unused publishers, textual patch operands and unmetered counts | Retired by the approved layout disposition. Requiring unused tails, numeric source spelling or old instruction counts would encode the deleted implementation. The canonical role order, required inventory, exact publisher words, image extent, reassembly and metered count splits remain asserted. |
| Three raw PUSH1 tests and one raw POP test | `short_push_programs_preserve_layout_and_execution` keeps 0/5/255, EOF/STOP, exact words, overflow and ABI observations. Canonical POP keeps body words, only the intended stack retirement, boundaries and fault behavior after the guest charge. `f36af1a` retains raw words, fragment widths, offsets and sentinels. |
| Raw DUP1 comparison | `singleton_and_bytecode_dup1_preserve_stack_and_metering` keeps both stack and gas comparisons. Literal DUP1 body and runtime witnesses retain allocation, boundary and fault properties. `f36af1a` preserves the raw source/image comparison. |
| Six raw ADD and five raw SUB tests, and two mixed raw/embedded core checks | Canonical arithmetic tests retain original ordinary, carry/borrow, wrap, alias, underflow and maximum-depth vectors. The stepped observer checks all 32 retired-slot bytes, guards, pointer and register preservation. Independent words and fingerprints pin each 34-word leaf. Raw widths, link offsets, self-jumps, exact raw assembly and embedding comparison remain at `f36af1a`. |
| Original conformance SUB and PUSH1 translation | `sub_uses_evm_top_first_order_confirmed_by_revm` keeps three seeds and now compares full settled frames against direct Cancun REVM at budget 4. The prior raw and transaction reference comparison and both PUSH1 translations replay at `f36af1a`. The CLI regression pins the retired invocation and retained ADD/SUB leaf assembly. |
| Live research capacity | The Cargo target and its unmetered assembler/boundary assertions remain independently runnable. Its capacity describes the research fixture rather than the metered compiler image. |

The full original-to-current inventory is reconstructible from the [seven
Phase 2 migration rows](../../docs/research/ghost-of-ro.md#phase-2-migration-matrix),
[Phase 3 assertions and rationale](../../docs/bitacora/2026-11-27.md#phase-3b-replacement-assertions),
[Phase 3 exact names](../../docs/bitacora/2026-11-27.md#phase-3c4-exact-test-inventory),
[Phase 4A consumer matrix and Phase 4B witnesses](phase-4b.md#accepted-phase-4a-audit)
and [Phase 4C exact retirements](phase-4c.md#exact-inventory-disposition).
The seven Phase 4 raw generator targets in that matrix include the original
conformance SUB target. The two original raw SUB targets
are distinguished by package. Compiler `rv64_guest_sub_orchestrator`
remains live.

## Fresh acceptance gate

All commands ran from the workspace root unless a replay recipe specifies
its detached checkout. A command group in the table expands to one invocation
per listed target or name, except the single grouped ABI command. The
authoritative command sets are the [retirement plan](../../docs/plans/ghost-of-ro.md#validation-after-the-phase-2-tests-land)
and [Phase 4C record](phase-4c.md#agent-executed-acceptance-gates).

| Command | Exit | Expected and observed |
| --- | ---: | --- |
| `cargo fmt --all -- --check` | 0 | Formatting passed. |
| `cargo build --frozen --workspace` | 0 | Workspace built from the frozen lock. |
| `cargo test --frozen --workspace --no-run` | 0 | 32 test executables compiled. |
| `cargo clippy --frozen --workspace --all-targets -- -D warnings` | 0 | Passed with warnings denied. |
| `RUSTDOCFLAGS='-D warnings' cargo doc --frozen -p ferreth-compiler --no-deps` | 0 | Compiler Rustdoc passed with warnings denied. |
| `git diff --check main..HEAD`, `git diff --check f36af1a..HEAD`, `git diff --cached --check`, `git diff --check` | 0 each | Branch, retirement, index and worktree whitespace passed. |
| `cargo test --frozen --workspace -- --list` | 0 | 291 discovered, zero inventory differences. |
| `cargo test --frozen --workspace -- --list $GREEN_ARGS` | 0 | 288 selected, zero inventory differences. |
| `cargo test --frozen --workspace --no-fail-fast -- $GREEN_ARGS` | 0 | 283 passed, 0 failed, 5 ignored and 3 exact exclusions. |
| `cargo test --frozen -p ferreth-conformance --test push32_conformance -- --nocapture --test-threads=1` | 101 | Exactly the three intended failures accounting for all 508 specimens. |
| `cargo test --frozen -p ferreth-conformance --test <target>` for `adr002_frame_gas`, `rc_revm_conformance`, `rv64_execution`, `rv64_guest_sub` | 0 each | 38, 4, 7 and 1 passed respectively. The ADR-002 target includes 37 portable corpus vectors. SUB checks all three seeded frames. |
| `cargo test --frozen -p ferreth-compiler --test <target>` for `rv64_execution`, `rv64_dup1`, `rv64_frame_gas`, `cli_translate` | 0 each | 3, 5, 25 and 1 passed respectively. `decoder_preserves_wide_immediates_that_canonical_compilation_rejects` checks the separate typed `0x7f` rejection at byte offset 2. |
| `cargo test --frozen -p ferreth-compiler --test rv64_final_image --test rv64_guest_initialization --test rv64_guest_memory --test rv64_guest_result --test rv64_guest_add_orchestrator --test rv64_guest_sub_orchestrator` | 0 | 34 ABI and adapter cases passed. |
| `cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests` | 0 | 38 passed including compiler-path corruption controls, with three separate capacity opt-ins. |
| `cargo test --frozen -p ferreth-compiler --lib rv64::verify::tests` | 0 | 19 direct verifier tests passed. |
| `cargo test --frozen -p ferreth-compiler --lib <name> -- --nocapture` for `pinned_push_body_rejects_wrong_stack_store`, `fixed_layout_rejects_swapped_dup1_publishers_even_with_matching_declarations`, `gas_verifier_rejects_corruption_even_when_declarations_agree` and `standalone_arithmetic_core_words_and_fingerprints_match` | 0 each | One pass each. The wrong-store test expects and observed a panic at the word assertion. |
| `cargo test --frozen -p ferreth-compiler --test rv64_push1_program repeated_push1_4` | 0 | Six long-PUSH witnesses passed. |
| `python3 research/ghost-of-ro/compare.py` | 0 | 63 expected, 63 actual, zero differences. |
| `FERRETH_GHOST_ACTUAL="$PWD/target/phase-5/actual.tsv" cargo test --frozen -p ferreth-conformance --test ghost_of_ro_baseline -- --ignored --test-threads=1` | 0 | A separate fresh capture retained all actual rows. The same comparator applied to that TSV also exited 0 with zero differences. |
| `cargo run --frozen -p ferreth-conformance -- bench --op ALL --cases 1000 --seed 42 --format json` | 0 | Complete parsed arithmetic JSON matched. Serialization differs. |
| `cargo run --frozen -p ferreth-conformance -- bench guest --format json` | 0 | Complete parsed guest JSON and stdout bytes matched. |
| `cargo test --frozen -p ferreth-compiler --lib capacity -- --ignored --nocapture --test-threads=1` | 0 | All three canonical probes passed. |
| `cargo test --frozen -p ferreth-linking-spike --test capacity_probe -- --ignored --nocapture --test-threads=1` | 0 | The live historical capacity probe passed. |
| `cargo test --frozen -p ferreth-linking-spike` | 0 | 26 ordinary research tests passed. The one ignored probe ran through the preceding command. |

### Exact test inventory and controlled RED

`GREEN_ARGS` is the separate harness argument sequence

```sh
--exact --skip push32_migrated_full_width --skip push32_migrated_directed --skip push32_migrated_random
```

The exact comparison paired each Cargo header from stderr with its stdout
group, including empty targets and all three doctest headers. It used the
[accepted 307-test TSV](phase-4a-inventory.tsv), SHA-256
`77cf72b85de816f80c2b7d192e7f770b02865b827d5e9a8566356230bd8e5c22`,
and applied the [exact Phase 4C delta](phase-4c.md#exact-inventory-disposition):
17 compiler tests removed, one DUP1 rename, one CLI addition, three
compiler executables removed, one added. The conformance SUB name and
executable remain. Both fresh listings match exactly by complete logical
target header and name. Only the `target/phase-5/live-build/` prefix was
mapped to `target/` for comparison. Executable names and hashes were kept.
The normalized observed TSV, sorted by name within each reported target
in Cargo order, has SHA-256
`a641d2cb325e94382756b3029cbe2a2747499ba1fbd7b49ded9c13712062439d`.
The original listings are preserved separately.

The only unfiltered-to-GREEN differences were
`push32_migrated_directed`, `push32_migrated_full_width` and
`push32_migrated_random` in `ferreth-conformance/tests/push32_conformance.rs`.
The run's exact outcomes matched the GREEN listing. The five ignores were:

- `capture_canonical_observations`
- `compiler::symbolic::tests::gas::gas_capacity_boundary`
- `compiler::symbolic::tests::pop_dup1::pop_dup1_capacity_probe`
- `compiler::symbolic::tests::push1_capacity_boundary`
- `measure_symbolic_guest_capacity`

All five ran via the dedicated commands above. The first execution-log
comparison exited 1 because its parser missed the harness's `- should
panic` annotation on the passing wrong-store control. The corrected
comparison recognized the annotation and exited 0 against the original
logs. Both attempts are preserved. There was no test result change.

| RED batch | Executed | Direct Cancun REVM passes | Canonical successes | Typed rejections at 0 | Unexpected |
| --- | ---: | ---: | ---: | ---: | ---: |
| Full width | 1 | 1 | 0 | 1 | 0 |
| Directed | 7 | 7 | 0 | 7 | 0 |
| Random | 500 | 500 | 0 | 500 | 0 |
| Total | 508 | 508 | 0 | 508 | 0 |

The RED comparison exited 0. It matched the exact three failure names,
eight [named vectors](../../docs/research/ghost-of-ro.md#authorized-push32-red-inventory)
and random IDs 0 through 499 once each. Every row reported REVM success
and `Compile(UnsupportedInstruction { opcode: 127, offset: 0 })` with
`unexpected=false`. The generator reported 2,698 ADD and 2,812 SUB.
The full workspace inventory was listed and compiled. The unfiltered
workspace execution is a release requirement after PUSH32. The three
known failures were executed together in the dedicated RED target here.

### Capacity and benchmarks

| Canonical program | Last accepted repetitions EOF / STOP | First rejected EOF / STOP |
| --- | --- | --- |
| PUSH1 | 13,795 / 13,795 | 13,796 at 1,048,612 / 1,048,616 bytes, beyond reservation. |
| GAS | 13,795 / 13,795 | 13,796 at 1,048,612 / 1,048,616 bytes, beyond reservation. |
| POP | 21,842 / 21,842 | 21,843 at 1,048,580 / 1,048,584 bytes, beyond reservation. |
| DUP1 | 10,921 / 10,920 | 10,922 EOF beyond OOG JAL reach. 10,921 STOP at 1,048,576 bytes, beyond reservation. |
| ADD and SUB | 5,139 / 5,139 | 5,140 beyond OOG JAL reach in either mode. |

The probes covered the accepted image sizes, runtime gas observations,
later relocations and assembler label ceilings. At the accepted GAS
boundary, budget 0 produced OOG with 6+10 RV64 instructions. Budget 2,050
produced overflow at depth 1,024 with 17,419+10 instructions. At 13,797,
both PUSH1 and GAS exceeded OOG JAL reach. The live historical probe
passed the default and overridden assembler limits. It accepted
23,829 unmetered PUSH1s at 1,048,536 bytes and 71,489 labels. At 23,830
the 1,048,580-byte artifact overlaps the exit slot. It accepted 33,332
POPs at 533,404 bytes and 99,999 labels. The next POP reaches the
100,000-label ceiling at a projected 533,420 bytes.
[Exact probe contracts and reproduction](README.md#capacity-evidence)

For benchmarks, the complete stdout of each command parsed directly as
JSON. Every field matched its frozen file and the byte comparison for the
guest report passed. Both ADD and SUB passed 1,012 REVM arithmetic cases
and used 34 RV64 instructions per case, with their original leaf hashes.
The metered guest payload matched at SHA-256
`3409612b44590a54d7f29c7718e602abc12ae041cd00601c4cc46294e6ee13a1`.
[Commands and immutable expectations](README.md#benchmark-evidence)

### Detached historical replays

Both clones began and ended clean with detached HEAD. To honor the
no-branch-switch constraint, I ran `git clone --shared --revision=<pin>
"$PWD" <destination>` from the live root rather than creating or switching
a branch. The rest of each replay followed the committed recipe. Clone,
revision, tree, status and lock checks all exited 0.

| Replay item | Exit | Observed |
| --- | ---: | --- |
| Raw-artifact pin `f36af1a6633fef900dba007f789feb6eccb1d935` | 0 | Tree `1ccdbbd3f804f204f98941e9daec03e0532ce745`, lock SHA-256 `74afb06b2f7e93cbfed7c51e0bdb136c158e6f3de9b24ca1129b6ce389660834` before and after. |
| Six compiler targets, then conformance SUB | 0 each | 3 PUSH1, 4 POP, 5 DUP1, 6 ADD, 5 SUB and 23 mixed compiler cases (46 total), plus 1 historical SUB differential case. |
| Raw PUSH1 translations 2 and 5 | 0 each | 11 words each. Complete stdout digests `8218ba355b1e0682a9155db97f1471e71f6e3d1d1fd43b613213fd694b4e0ec7` and `22f810b578ccd8547a82ae4ec5589d857057b6fe22480eb738cbdb88beeea15a` matched the recorded values. |
| LF pin `2aa061cf46794588b8d95d3b252dda2e45c1f338` | 0 | Tree `2256420130da79face0ff23dd158ffae5891b22d`, lock SHA-256 `4712e1d2a8356c6aaac1fa1eed21ff3a7a04ae95d38c5540cfbd814dd3f45d06` before and after. |
| EELS metadata, `reproduce-probes.sh`, `reproduce-tests.sh`, `verify.py` | 0 each | Python 3.14.5 and EELS `d15ecf40062fcfe20d23b7b5ff1c078bcbe251c3`. All probe subprocesses exited 0. Historical format and two 46-PUSH cases passed. Four 47-PUSH tests failed as expected at +2056 (EOF) and +2060 (STOP). Historical fail-fast exited 101 with 122 passes and 4 failures. Complete run exited 101 with 137 passes and 4 failures. |
| Four `cmp` runs against archived EELS and REVM stdout | 0 each | EOF and STOP matched byte for byte for each engine. Both references completed the 47-PUSH frame with 47 twos and zero remaining from budget 141. |
| `diff -u` against the archived linking probe, then exact warning check | 1, 0 | Only four archived lines were absent in the fresh output. They are the two DTC warning strings, repeated twice, at archive lines 1–2 and 7–8. With DTC 1.8.1 the remaining bytes match exactly. The archive and raw fresh stream remain as captured. |

The 46-PUSH probes completed normally at 467 and 468 RV64 instructions.
The old encoders returned `0x7fdff06f` (+1,048,572) for −4. Symbolic
assembly returned `0xffdff06f` (−4). The four reference streams retain
EELS terminal PCs 94 and 95 and REVM PC 95 for both cases.
[Raw recipe and original expectations](phase-4b.md#raw-artifact-replay-at-f36af1a)
· [LF recipe](phase-4b.md#lf-026lf-027-replay-at-2aa061c)
· [Archived DTC lines](../../runs/phase-0/linking-probe.txt)

### CLI and public interfaces

Each argument list followed `cargo run --frozen -q -p ferreth-compiler --`.
The compiled Rustdoc and source expose the canonical compile and empty/seeded
execute APIs, the five metered singleton adapters, and the standalone
leaf interface. The removed API has no entries in the generated docs.

| Arguments | Exit | Observed |
| --- | ---: | --- |
| `--help` or no arguments | 1 each | Empty stdout and identical stderr usage listing translate ADD/SUB, all five metered adapters, bytecode with optional gas, and decode. |
| `translate --op PUSH1 --value 5` | 1 | Empty stdout and usage. |
| `translate --op ADD`, `translate --op SUB` | 0 each | Standalone `evm_add` and `evm_sub` assembly. The compatibility test compares exact output against the leaf APIs. |
| `execute --op PUSH1 --value 5` | 0 | Linked assembly and words, stack `[5]`, 17 body plus 9 publisher instructions. |
| `execute --bytecode 600560035000 --gas 10` | 0 | Normal, stack `[5]`, remaining 2, gas used 8, 54 RV64 instructions. |
| `execute --bytecode 5a00 --gas 2` and `--gas 1` | 0 each | Budget 2: Normal, stack `[0]`, remaining 0, gas used 2, 27 RV64 instructions. Budget 1: OutOfGas (3), empty stack, remaining 0, gas used 1, 16 RV64 instructions. |
| `decode --bytecode 6005600350` | 0 | PUSH1 5 at 0, PUSH1 3 at 2, POP at 4. |
| `decode --bytecode zz`, `execute --bytecode +1` | 1 each | Empty stdout, invalid hex at position 0. Execute also printed usage. |
| `decode --bytecode 7f01`, `execute --bytecode 7f01 --gas 3` | 0, 1 | Disassembly shows truncated PUSH32 with 31 immediate bytes missing. Canonical compile diagnostic reports unsupported `0x7f` at offset 0. |
| `execute --bytecode 600560030100 --gas 9` | 0 | Root README sample. Normal, stack `[8]`, gas used 9, remaining 0, 93 RV64 instructions. |
| `execute --bytecode 600101 --gas 20` | 0 | Underflow (2), stack `[1]`, remaining 0, gas used 20, 37 RV64 instructions. |
| `execute --bytecode 00 --gas 0`, `execute --bytecode '' --gas 0` | 0 each | Normal, empty stack, remaining and used 0, 10 and 9 RV64 instructions respectively. |
| `execute --bytecode 5a00 --gas 0` | 0 | OutOfGas (3), remaining and used 0, 16 RV64 instructions. |
| `execute --bytecode "$code" --gas 3080`, with `code` from `python3 -c 'print("6001" * 1024 + "5a00")'` | 0 | Overflow (1), unchanged 1,024 ones, remaining 0, gas used 3080, 17,429 RV64 instructions. |

## Documentation reconciliation

- The root and compiler READMEs now describe the seven Cancun opcodes,
  guest-owned charging, both verifier layers, the retained arithmetic
  interfaces and the current test gate. The new root example was replayed.
  [Root README](../../README.md) · [Compiler README](../../crates/ferreth-compiler/README.md)
- ADR-001's implementation summary describes the canonical path and the
  ADR-002 extension. ADR-002 records its prior implementation acceptance.
  The original ABI decision, historical references and measured evidence
  retain their context.
  [ADR-001](../../docs/adr/001-evm-guest-state-abi.md) ·
  [ADR-002](../../docs/adr/002-cancun-evm-gas-metering.md)
- The runbooks document current metered benchmarks, PUSH32 decode versus
  admission, and the replacement entry points for the withdrawn interfaces.
  The historical guest benchmark remains linked from the runbook.
  [Benchmark](../../docs/runbooks/benchmark.md) ·
  [Decode](../../docs/runbooks/decode.md) · [CLI](../../docs/runbooks/cli.md)
- RF-032 and the retirement plan link the closure evidence and record the
  pending human decision. The historical linking and conformance summaries
  now point readers to the current contracts.
  [RF-032](../../docs/research/ghost-of-ro.md) ·
  [Retirement plan](../../docs/plans/ghost-of-ro.md) ·
  [Engineering handoff](../../docs/bitacora/2026-11-29.md)

Final worktree, index and committed-range `git diff --check` commands
exited 0. Each new Markdown file's no-index whitespace check exited 1
for the addition with no diagnostics. All added local link targets and
anchors resolved. All 15 benchmark runbook rows matched the fresh guest
JSON. A fresh `shasum -a 256 -c` against the initial capture verified the
63-row baseline, both benchmark expectations, inventory TSV and five
archived LF and reference streams. HEAD and the index match the entry
state. Proposed changes are unstaged Markdown only.

## Limits, decision and handoff

No functional blocker was observed in the authorized closure scope.
External Rust consumers and scripts that used the removed API or CLI are
unknown. The Rust compatibility changes are source-breaking for those
callers. A compiled metered frame exposes different bytes, execution scope,
gas and status than an unlinked fragment or the old host stack runner.
Publish the interface changes and migration examples with release review.
The measured identity, reference and capacity vectors cover the supported
subset on the recorded Darwin arm64 toolchain. Native or alternate
backends and wider EVM behavior were outside the audit. The committed
corruption controls ran freshly. Earlier temporary source-mutation
experiments remain historical observations. The intentional PUSH32
failures remain a release blocker owned by The Giant Word.

1. Review the closure docs, raw Phase 5 outputs and optional manual replays.
   Require explicit maintainer acceptance before staging or committing the
   proposed `docs: record legacy execution retirement and supported interfaces`.
2. After separate integration authorization, check ancestry against updated
   `main`. Local `git merge-base --is-ancestor main HEAD` exited 0 during
   Phase 5. If updated ancestry still permits, integrate by fast-forward and
   verify the resulting revision and clean state. A divergent candidate
   requires its own review and validation.
3. Hand the integrated revision to The Giant Word under separate authority.
   Start with current RED reproduction and reference-only Cancun boundary
   evidence. Reproduce RF-033 and bring the materialization, layout,
   verifier and corruption-control design to the maintainer before
   implementing. Keep the original 508 programs and 63 frozen specimens.
   [The Giant Word](../../docs/plans/giant-word.md#research-before-implementation)
4. v0.2.0 still requires eight admitted opcodes, 508 complete frame
   comparisons, the unfiltered workspace gate, canonical and historical
   capacity, PUSH32 boundary and corruption evidence, both benchmark
   comparisons, release notes and version review, and explicit approval
   of the exact integrated candidate. The research package versions
   `revm-frame`, `ferreth-linking-spike` and `eels-cancun` remain 0.1.0.
   The live historical capacity gate is mandatory at release.
   [v0.2.0 checklist](../../docs/plans/giant-word.md#v020-release-candidate)

### Maintainer review and manual replay

```sh
git status --short --branch
git rev-parse HEAD main origin/main
git diff --cached --name-status
git diff --check
git diff --stat
git diff
git diff --no-index /dev/null research/ghost-of-ro/phase-5.md
git diff --no-index /dev/null docs/bitacora/2026-11-29.md
```

The last two commands show the new unstaged files and return 1 for the
diff. For independent replay, use the exact commands under
[Fresh acceptance gate](#fresh-acceptance-gate) and both
[detached recipes](#detached-historical-replays), with a new capture and
build directory. The expected nonzero statuses are identified in the tables.
