# Phase 4C — Remove the Artifacts

The maintainer accepted Phase 4A and Phase 4B and authorized this breaking
retirement. The agent executed the checks below on the unstaged Phase 4C
candidate based on `02c9722fa6f69f1aef04a972648eca8e4e3cda94`. The branch was
`refactor/ghost-of-ro`. Its worktree and index were clean at entry, and HEAD's
parent was the approved Phase 4A and raw replay pin
`f36af1a6633fef900dba007f789feb6eccb1d935`. After this candidate run the
maintainer completed review and committed Phase 4C at
`e2477be1c18b1f3218dd6a9311ae21f5ffe658f5`. The commands below record the
candidate run.
[Phase 4B evidence](phase-4b.md) · [RF-032](../../docs/research/ghost-of-ro.md#phase-4c-retirement-disposition)

## Source and compatibility disposition

| Location in `crates/ferreth-compiler` | Retirement |
| --- | --- |
| `src/rv64/opcodes/push.rs`, `pop.rs`, `dup.rs`, `add.rs`, `sub.rs` | Removed `generate_guest_push1`, `generate_guest_pop`, `generate_guest_dup1`, `generate_guest_add` and `generate_guest_sub`, respectively, with their exclusive assembler imports and raw-fragment construction. |
| `src/rv64/codegen.rs`, `src/rv64/mod.rs` | Deleted the `codegen` module and its declaration, `GeneratedRv64`, `GeneratedRv64LinkMetadata` and their artifact accessors. |
| `src/rv64/opcodes/mod.rs` and opcode modules | Updated live Rustdoc. Public opcode module declarations are preserved. |
| `src/main.rs` | Removed the PUSH1 translation dispatch, import and usage line. The historical invocation `translate --op PUSH1 --value 5` now exits 1 with usage on stderr and empty stdout. |

This intentionally breaks the public unlinked artifact API and the PUSH1
translation command. The compiler package is marked `publish = false`.
The audit found no other live tracked consumers. External consumer use
is unknown. The retained CLI provides standalone ADD/SUB assembly,
canonical metered singleton PUSH1 and bytecode execution, and static
decode/disassembly.
[CLI runbook](../../docs/runbooks/cli.md)

Source comparison preserved all five symbolic generator bodies, including
`emit_push1_body`. The composer, static charges, shared arithmetic
generator and leaf writers, `Opcode::assembly()`, pointer-ABI leaves,
`Rv64Runner`, orchestrator, memory and publication ABI are shared by the
same retained routes. The composer calls `verify_declared_transfers`
before the independent `verify_final_image`. The DUP1 corruption control
swaps publisher transfers. Matching corrupted declarations allow the
declaration scan to accept the altered bytes, and the fixed-layout
verifier rejects the wrong publisher role. The literal PUSH1 stack-store
corruption control also passed.

## Exact inventory disposition

The accepted Phase 4A TSV has SHA-256
`77cf72b85de816f80c2b7d192e7f770b02865b827d5e9a8566356230bd8e5c22`.
Both listings at clean Phase 4B HEAD matched it by complete Cargo target
header and test name, including empty targets and doctest headers. To
reproduce the comparison, pair the Cargo headers from stderr with stdout
groups terminated by the harness count line. For each selection, compare
the sets of headers and `(header, test_name)` pairs against the TSV.
Apply the changes below to the baseline. For GREEN, keep the original
three exclusions from `push32_conformance`. Both candidate listings
matched the resulting inventories exactly.
[Accepted inventory](phase-4a-inventory.tsv)

| Compiler integration target | Retired tests |
| --- | --- |
| `rv64_push1` (deleted executable) | `push1_machine_code_is_assembled_from_its_readable_assembly`, `push1_overflow_leaves_stack_and_abi_registers_unchanged`, `push1_writes_zero_five_and_maximum_byte_as_little_endian_u256_words` |
| `rv64_pop` | `pop_generator_is_a_minimal_stack_pointer_only_body` |
| `rv64_guest_add` (deleted executable) | `add_aliases_lower_operand_retires_one_slot_and_preserves_abi_registers`, `add_at_maximum_depth_is_valid_and_retires_the_top_slot`, `add_five_and_three_executes_entirely_on_the_guest_stack`, `add_machine_code_matches_assembly_and_exposes_link_points`, `add_propagates_carry_across_u64_limbs_and_wraps_at_u256`, `add_underflow_at_depth_zero_or_one_preserves_stack_and_registers` |
| `rv64_guest_sub` (deleted compiler executable) | `sub_aliases_lower_operand_retires_one_slot_and_preserves_abi_registers`, `sub_at_maximum_depth_is_valid_and_retires_the_top_slot`, `sub_machine_code_matches_assembly_and_exposes_link_points`, `sub_propagates_borrow_and_wraps_at_u256`, `sub_underflow_at_depth_zero_or_one_preserves_stack_and_registers` |
| `rv64_push1_program` | `mixed_linker_keeps_the_generated_add_core_machine_code_unchanged`, `mixed_linker_keeps_the_generated_sub_core_machine_code_unchanged` |

The DUP1 target renamed `rc_ro_and_generator_share_the_linked_rv64_behavior`
to `singleton_and_bytecode_dup1_preserve_stack_and_metering` and dropped
only the raw assembly comparison. Both executions still yield two zero
words, with gas used 3 and 6 respectively and singleton remaining gas
`u64::MAX - 3`. The conformance `rv64_guest_sub` executable retains
`sub_uses_evm_top_first_order_confirmed_by_revm`. Its original stacks
`[5, 3]`, `[3, 5]` and `[5, 5]` yield `U256::MAX - 1`, 2 and 0.
The full stacks agree with direct Cancun REVM. Ferreth publishes Normal,
exception code 0, gas used 3 and gas remaining 1 from budget 4.

The new compiler target `cli_translate` adds one test,
`cli_translate_rejects_push1_and_preserves_standalone_arithmetic`. It
checks exit code and stderr usage with empty stdout for PUSH1, plus
successful ADD and SUB translation against each leaf's assembly.

The candidate has 291 tests in 35 Cargo target headers, including 32
executables and three doctest headers. GREEN selects 288 and passes 283.
The five ignores are `capture_canonical_observations`,
`compiler::symbolic::tests::gas::gas_capacity_boundary`,
`compiler::symbolic::tests::pop_dup1::pop_dup1_capacity_probe`,
`compiler::symbolic::tests::push1_capacity_boundary` and
`measure_symbolic_guest_capacity`. Each ran separately. The only GREEN
exclusions are `push32_migrated_full_width`, `push32_migrated_directed`
and `push32_migrated_random`.

## Replacement witnesses

- `short_push_programs_preserve_layout_and_execution` retains the original
  0, 5 and 255 singleton values at EOF and STOP. Literal instruction words,
  independent fixed-layout transfers, distant overflow execution, full
  allocation and guard checks, register checks and metered publication
  preserve the active contract.
- POP and DUP1 retain literal words, independent fixed-layout transfers
  and canonical runtime boundary tests. The POP body retires the stack
  pointer after the intended charge and metadata accesses.
- `arithmetic_boundary_and_repeated_call_vectors` retains the original
  ADD/SUB cases and maximum-depth vectors. `observe_guest` reads and
  compares all 32 bytes of the retired top slot before the leaf call and
  after retirement. The Phase 4B isolated control flipped one observation
  byte and reached this assertion. It was restored then and the observer
  is unchanged in this increment. The same canonical witness checks leaf
  arguments, return address, ABI preservation, stack-pointer retirement,
  full memory allocation and guards, gas, exceptions and instruction counts.
- `standalone_arithmetic_core_words_and_fingerprints_match` and
  `replays_all_phase_one_mixed_specimens` preserve independent literal
  leaf expectations, all 34 words, exact placement, reassembly, transfer
  and fingerprint checks. The standalone leaf equivalence and natural
  carry, borrow, wraparound and underflow coverage remain executable.
  [Vector and assertion provenance](phase-4b.md#replacement-witnesses)

## Detached replays

Each replay used a separate isolated clone and its pinned lockfile.
The [raw artifact recipe](phase-4b.md#raw-artifact-replay-at-f36af1a)
and [LF recipe](phase-4b.md#lf-026lf-027-replay-at-2aa061c) ran with capture
directory `target/phase-4c`. Both used Darwin arm64, Rust and Cargo 1.98.1,
DTC 1.8.1, and the recorded dependency pins. LF used Python 3.14.5 and EELS
at `d15ecf40062fcfe20d23b7b5ff1c078bcbe251c3`.

| Replay | Exit | Observed result |
| --- | ---: | --- |
| Raw artifact clone, detach, HEAD, status and lock checks | 0 each | Clean at `f36af1a` before and after. Lock SHA-256 `74afb06b2f7e93cbfed7c51e0bdb136c158e6f3de9b24ca1129b6ce389660834` both times. |
| Raw recipe's six compiler test commands, then conformance SUB | 0 each | 3 PUSH1, 4 POP, 5 DUP1, 6 ADD, 5 SUB and 23 mixed compiler tests, totaling 46. One historical conformance SUB passed. |
| Raw recipe's PUSH1 translations with values 2 and 5 | 0 each | Both printed 11 words. Full stdout SHA-256 matched the two Phase 4B digests. |
| LF clone, detach, HEAD, status, lock and Python checks | 0 each | Clean at `2aa061c` before and after. Lock SHA-256 `4712e1d2a8356c6aaac1fa1eed21ff3a7a04ae95d38c5540cfbd814dd3f45d06` both times. |
| LF recipe's `reproduce-probes.sh`, `reproduce-tests.sh`, and `verify.py` | 0 each | All probe subprocesses exited 0. Formatting and both 46-PUSH controls exited 0. All four 47-PUSH regressions exited 101 at +2056 for EOF or +2060 for STOP. Historical workspace fail-fast exited 101 with 122 passed and 4 failed. Complete historical run exited 101 with 137 passed and 4 failed. |
| `cmp` of each `eels-{eof,stop}` and `revm-{eof,stop}` replay stdout against its archived `runs/phase-0/*.txt` | 0 each | Four byte matches. Both reference engines finished the 47-PUSH cases with 47 twos and zero gas remaining. |
| `diff -u runs/phase-0/linking-probe.txt target/phase-4c/lf-capture/probe.stdout` | 1 | Four archived DTC warning lines were absent with working DTC. An exact line comparison confirmed these were the only differences. The raw streams and archive keep their original values. |

The historical encoders emitted `0x7fdff06f` (+1048572) for −4. The
symbolic assembler emitted `0xffdff06f` (−4). The raw artifact replay
and LF research replay use separate revisions and serve different
historical contracts.

## Agent-executed acceptance gates

Run from the candidate workspace root. `$GREEN_ARGS` expands to the
separate harness arguments below. Both listing commands also ran on
clean Phase 4B HEAD before edits and exited 0.

```sh
--exact --skip push32_migrated_full_width --skip push32_migrated_directed --skip push32_migrated_random
```

| Command | Exit | Observed result |
| --- | ---: | --- |
| `cargo fmt --all -- --check` | 0 | The first check exited 1 for the shortened ADD and SUB imports. `cargo fmt --all` exited 0 and the candidate check passed. |
| `cargo clippy --frozen --workspace --all-targets -- -D warnings` | 0 | All targets passed with warnings denied. |
| `cargo test --frozen --workspace --no-run` | 0 | 32 executables. |
| `RUSTDOCFLAGS='-D warnings' cargo doc --frozen -p ferreth-compiler --no-deps` | 0 | Compiler Rustdoc passed with warnings denied. |
| `cargo test --frozen --workspace -- --list` | 0 | Exact inventory, 291 discovered. |
| `cargo test --frozen --workspace -- --list $GREEN_ARGS` | 0 | Exact inventory, 288 selected. |
| `cargo test --frozen --workspace --no-fail-fast -- $GREEN_ARGS` | 0 | 283 passed, zero failures, five ignored, three filtered. |
| `cargo test --frozen -p ferreth-conformance --test push32_conformance -- --nocapture --test-threads=1` | 101 | The three intentional failures ran 7 directed, 1 full-width and 500 random specimens. All 508 IDs occurred once, with 508 successful direct REVM checks, zero canonical successes, 508 typed `UnsupportedInstruction { opcode: 127, offset: 0 }` rejections and zero unexpected outcomes. |
| `cargo test --frozen -p ferreth-conformance --test adr002_frame_gas` | 0 | 38 passed. |
| `cargo test --frozen -p ferreth-conformance --test rc_revm_conformance` | 0 | 4 passed. |
| `cargo test --frozen -p ferreth-compiler --test rv64_execution` | 0 | 3 passed, including the separate GREEN check for PUSH32 opcode `0x7f` at offset 2. |
| `cargo test --frozen -p ferreth-compiler --test rv64_dup1` | 0 | 5 passed. |
| `cargo test --frozen -p ferreth-compiler --test rv64_frame_gas` | 0 | 25 passed. |
| `cargo test --frozen -p ferreth-conformance --test rv64_execution` | 0 | 7 passed. |
| `cargo test --frozen -p ferreth-conformance --test rv64_guest_sub` | 0 | 1 passed with all three seeded stacks. |
| `cargo test --frozen -p ferreth-compiler --test rv64_final_image --test rv64_guest_initialization --test rv64_guest_memory --test rv64_guest_result --test rv64_guest_add_orchestrator --test rv64_guest_sub_orchestrator` | 0 | 34 passed across publisher, guest ABI and metered arithmetic adapter cases. |
| `cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests` | 0 | 38 passed, 3 capacity opt-ins ignored in this selection. |
| `cargo test --frozen -p ferreth-compiler --lib rv64::verify::tests` | 0 | 19 passed. |
| `cargo test --frozen -p ferreth-compiler --lib pinned_push_body_rejects_wrong_stack_store -- --nocapture` | 0 | 1 passed. |
| `cargo test --frozen -p ferreth-compiler --lib fixed_layout_rejects_swapped_dup1_publishers_even_with_matching_declarations -- --nocapture` | 0 | 1 passed. |
| `cargo test --frozen -p ferreth-compiler --lib standalone_arithmetic_core_words_and_fingerprints_match` | 0 | 1 passed. |
| `cargo test --frozen -p ferreth-compiler --test rv64_push1_program repeated_push1_4` | 0 | 6 passed. |
| `python3 research/ghost-of-ro/compare.py` | 0 | Opt-in capture passed. 63 expected, 63 actual, zero differences. |
| `cargo run --frozen -p ferreth-conformance -- bench --op ALL --cases 1000 --seed 42 --format json` | 0 | Complete parsed JSON matched `runs/rv64-arithmetic.json`. Serialized bytes differ. |
| `cargo run --frozen -p ferreth-conformance -- bench guest --format json` | 0 | Complete parsed JSON and stdout bytes matched `guest-benchmarks.json`. |
| `cargo test --frozen -p ferreth-compiler --lib capacity -- --ignored --nocapture --test-threads=1` | 0 | 3 canonical probes passed. |
| `cargo test --frozen -p ferreth-linking-spike --test capacity_probe -- --ignored --nocapture --test-threads=1` | 0 | 1 live historical probe passed. |
| `cargo test --frozen -p ferreth-linking-spike` | 0 | 26 ordinary tests passed, with the historical capacity probe ignored in this selection. |
| `cargo test --frozen -p ferreth-compiler --test cli_translate` | 0 | 1 compatibility test passed. |

The inventory and RED stream checks exited 0. For RED, compare the exact
failure names with the GREEN exclusions, then compare the specimen IDs
and typed diagnostics against the eight named input vectors and random
IDs 0 through 499. Batch outcomes match the exact counters above. The
unfiltered workspace suite was listed and compiled, with the three
intentional failures executed through the dedicated RED target.

For benchmarks, the [frozen comparison recipe](README.md#benchmark-evidence)
compared the two complete parsed JSON values and exited 0. A separate
`cmp research/ghost-of-ro/guest-benchmarks.json target/phase-4c/bench-guest.out`
exited 0. The guest stdout SHA-256 is
`3409612b44590a54d7f29c7718e602abc12ae041cd00601c4cc46294e6ee13a1`.
The arithmetic report includes 1,012 checks per operation, 34 words and
34 executed instructions per case, and the original leaf fingerprints.

### Capacity observations

| Canonical stream | Last accepted repetitions (EOF / STOP) | First failure (EOF / STOP) |
| --- | --- | --- |
| PUSH1 and GAS | 13,795 / 13,795 | 13,796 exceeds reservation with 1,048,612 / 1,048,616 bytes. At 13,797 the OOG publisher is beyond JAL range. |
| POP | 21,842 / 21,842 | 21,843 exceeds reservation with 1,048,580 / 1,048,584 bytes. |
| DUP1 | 10,921 / 10,920 | 10,922 EOF exceeds OOG JAL range. 10,921 STOP exceeds reservation at 1,048,576 bytes. |
| ADD and SUB | 5,139 / 5,139 | 5,140 exceeds OOG JAL range in each mode. |

The canonical stack probe also exercised the later relocation limits
and 100,000-label ceiling. The budgeted runtime observations and first
failure diagnostics matched the accepted probes.
[Accepted capacity contracts](README.md#capacity-evidence)

In the live historical probe, 23,829 PUSH1s fit at 1,048,536 bytes and
71,489 labels. At 23,830 the 1,048,580-byte artifact overlaps the exit
slot. 33,332 POPs fit at 533,404 bytes with 99,999 labels. The next
POP reaches the 100,000-label ceiling at a projected 533,420 bytes.
Default and configured assembler-limit controls passed.

### CLI smoke results

Each argument list below followed
`cargo run --frozen -q -p ferreth-compiler --`.

| Arguments | Exit | Observed result |
| --- | ---: | --- |
| `translate --op PUSH1 --value 5` | 1 | Updated stderr usage and empty stdout. |
| `translate --op ADD` and `translate --op SUB` | 0 each | Standalone `evm_add` and `evm_sub` assembly, with empty stderr. |
| `execute --op PUSH1 --value 5` | 0 | Linked image, stack `[5]`, 26 instructions split 17 body and 9 publisher. |
| `execute --bytecode 600560035000 --gas 10` | 0 | Normal, stack `[5]`, remaining gas 2, used 8 and 54 instructions. |
| `execute --bytecode 5a00 --gas 1` | 0 | Published OutOfGas (3), empty stack, remaining gas 0, used 1 and 16 instructions. |
| `decode --bytecode 6005600350` | 0 | Disassembled PUSH1 0x05 at 0, PUSH1 0x03 at 2 and POP at 4. |
| `decode --bytecode zz` and `execute --bytecode +1` | 1 each | Invalid hexadecimal character at position 0 for each. Execute also printed usage. Both had empty stdout. |

## Final source audit and diff

| Command | Exit | Observed result |
| --- | ---: | --- |
| `git diff --check`, `git diff --cached --check`, `git diff --check f36af1a..HEAD` | 0 each | Worktree, index and accepted Phase 4B range passed. |
| `git diff --no-index --check /dev/null <file>` for each added file | 1 each | The new-file diff returned 1 with no whitespace diagnostics. |

The two Rust reference searches each exited 0 and reported the same
two historical lines, one import and one call in
`research/guest-linking/phase-0.4-0.5/probe.rs`. Its replay compiles
against the detached historical source. The second search includes the
new untracked CLI test. No live definitions, imports, calls or exports
remain.

```sh
git grep -n -E 'generate_guest_(push1|pop|dup1|add|sub)|GeneratedRv64(LinkMetadata)?|rv64::codegen|mod codegen' -- '*.rs'
rg -n 'generate_guest_(push1|pop|dup1|add|sub)|GeneratedRv64(LinkMetadata)?|rv64::codegen|mod codegen' --glob '*.rs' crates research
```

The source review compared each opcode module from its symbolic generator
through EOF against `git show HEAD:<path>`. All five matched byte for
byte, including the shared PUSH1 body. The CLI from `fn execute` through
EOF matched after accounting for the one removed usage line. The diff
also showed zero changes to canonical compiler and orchestrator
implementation, verifier files, metering, execution ABI, conformance
sources, manifests, locks and frozen expectations.

The Rust diff is 16 paths including the new CLI test, with 43 lines
added and 963 removed. It deletes the carrier module and three raw
compiler targets, removes the retired calls inside three retained
compiler targets and preserves the conformance target. The documentation
delta covers the retirement plan, RF-032, CLI runbook, dated bitácora,
historical replay entry point and this report. Raw streams, exit records
and local comparison scripts are in ignored `target/phase-4c/`.

Phase 5 still needs independent maintainer-authorized closure. Its scope
includes auditing the one canonical route and retirement inventory,
reconciling active docs and the migration matrix, and carrying forward
the canonical and historical gates, compatibility notes and research
versions for release validation.
[Closure sequence](../../docs/plans/ghost-of-ro.md#phase-5--close-the-tomb)
