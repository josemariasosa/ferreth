# Ferreth v0.3.0 — The First Coin

Status — living roadmap, updated 2026-12-22. First Memory and the Indexed Stack increment are accepted within their qualified experimental scope. Indexed Stack acceptance, publication and native Linux qualification completed on December 17 (Mexico City time). The [remaining The Word plan](#remaining-the-word-implementation-and-qualification-plan) completed Checkpoints 1–3 with maintainer acceptance and has closed Checkpoint 4 after independent review and maintainer acceptance. MLOAD source candidate `8308faad5c3231356b7b88d2a2304f5da44e89d0` is accepted and published at `6862810147d11f2b3a9cf0176df397d23944523d`; native Linux arm64 CI run `50528963082` passed for that exact published SHA. Compiler architectural housekeeping source `fa222221c4154630d3ee9bca6e62f181992ffffd` is accepted, closed, and published at `350d94f482d144cba869b264eae9bdbab8105ef2`; native Linux arm64 CI run `50661491462` passed for that exact published SHA. The ferrum-rv 0.3.0 integration and Frame Inputs Increments 1–3 (`CALLER`, `CALLVALUE`, runtime `available_memory_words` capacity, `CALLDATASIZE`, `CALLDATALOAD`, high-end calldata aperture partitioning) are accepted and merged (Increment 3 accepted at `56dd2856cd895fc850296d3836e7ec8c83844d9c`, merged on `main` at `405c256bccb90828c861486ba64a40346dd02a2f` following independent APPROVE, with non-blocking review follow-ups L-1/I-1 closed in a dedicated test-and-docs PR). Dynamic control flow (The Labyrinth) and `CALLDATACOPY` remain deferred and unauthorized.
Combined The Word is accepted and closed at candidate
`4f61ec02e3b14b9b5517c1bd0bffa80a76de1c45`, following independent
APPROVE with zero findings. Native Linux arm64 CI run `50358498712`
completed successfully for that exact published SHA.

## Objective

Compile, deploy, and execute FerrumToken, the pinned vanilla OpenZeppelin ERC-20 specimen, through Ferreth's RV64 execution path and compare its behavior with pinned Cancun REVM. Full ERC-20 conformance is a conditional v0.3.0 goal. Use observed paths to decide which capabilities and opcode families to implement.

## Starting point

v0.2.1 is published and The Reckoning is closed. That release covers eight straight-line opcodes with guest gas metering and final-image checks. RF-036 found that all four FerrumToken profiles first fail admission at `MSTORE`. Profile D has the smallest creation and runtime objects and is the first reference profile. [Release notes](../releases/v0.2.1.md) · [Current Cancun coverage](../opcodes-cancun.md) · [RF-036](../research/the-first-coin.md)

## Roadmap

| Stage | Capability and work | Observable outcome |
| --- | --- | --- |
| 0 — The Blueprint | Assess the repository and run a directed Profile D deployment and `balanceOf(deployer)` against pinned Cancun REVM before extending Ferreth. | Confirm the paired runtime, mint and balance. Record executed PCs and gas at the frame and transaction boundaries. |
| 1 — The Word | **Accepted and closed.** `PUSH0`–`PUSH32`, `DUP1`–`DUP16`, `SWAP1`–`SWAP16`, comparison, bitwise and shift support compose under the accepted experimental scope. Combined candidate `4f61ec02e3b14b9b5517c1bd0bffa80a76de1c45` passed independent review and native Linux arm64 qualification. | Fixed-cost word operations match REVM at normal and exceptional boundaries. Seven directed `PUSH0` frames matched Cancun EELS, and the combined regressions preserved prior memory and guest fault operands. [Cross-check](../bitacora/2026/12-09.md#a2-directed-cancun-eels-cross-check) · [Indexed stack acceptance](#indexed-stack-increment-proposed-plan) · [Combined acceptance](../bitacora/2026/12-18.md#the-word-final-acceptance) |
| 2 — The Memory | **Frame Inputs Increments 1–3 accepted.** First Memory (`MSTORE`, `RETURN`), the independent MLOAD increment, and Frame Inputs Increments 1–3 (`CALLER`, `CALLVALUE`, runtime `available_memory_words` capacity, `CALLDATASIZE`, `CALLDATALOAD`, high-end calldata partition) are accepted within the straight-line bound (Increment 3 accepted at `56dd2856cd895fc850296d3836e7ec8c83844d9c`, merged at `405c256bccb90828c861486ba64a40346dd02a2f`, with L-1/I-1 closed in a test-and-docs follow-up PR). `REVERT`, `CALLDATACOPY`, and dynamic control flow remain separate. | MLOAD expands and reads zero-initialized memory with exact gas, byte order, capacity precedence, settled faults and independently verified code; Frame Inputs provides host-owned, guest-immutable context and calldata with verified-image reuse across frame inputs and admissible memory capacities. [MLOAD-only increment](#mload-only-increment) · [Guest ABI](../adr/001-evm-guest-state-abi.md#frame-inputs-increment-3--calldata-partitioning-and-access-calldatasize-calldataload) · [Increment 3 acceptance](../bitacora/2026/12-22.md) |
| 3 — The Labyrinth | Establish execution bounds for repeated physical PCs, map EVM byte PCs to valid destinations, and implement dynamic jumps and loops. Follow the bounds checkpoint with the variable-length copying slice (`CODECOPY`, stateless init code, and `MCOPY` as further traced paths require it). | A valid loop can exceed the image-word count. Invalid destinations, EVM out-of-gas, and the host watchdog have distinct outcomes. Stateless init code returns exact runtime bytes with verified copying and gas. |
| 4 — The Oracle | Add `KECCAK256` once the memory interface is stable. Evaluate implementation placement against the guest/host contract. | Hash bytes and gas match REVM for empty and boundary inputs. |
| 5 — The Ledger | Establish state ownership and commit/rollback before adding storage and logs. Cover Cancun warmth, dynamic charges, and refunds as required. | A successful frame persists its effects. A reverted frame discards writes and logs and preserves unused gas. |
| 6 — The Genesis | Run full FerrumToken init code after Ledger can handle constructor writes and logs. Keep init-frame gas, code deposit and transaction accounting distinct. | Install the exact runtime and commit the expected constructor state and mint event. |
| 7 — The First Coin | Compare deployment, reads, transfers, approvals, delegated transfers, and failure paths across multiple accounts. | Exact return and revert bytes, resulting state, ordered logs, termination, and gas agree at the chosen boundary. |
| 8 — The Reckoning II | Review the new architecture and its regressions, document the verified scope, and qualify the exact release commit. | Reproducible evidence for the experimental release. |

## Architecture checkpoints

- **Closed (2026-12-20):** [Compiler architectural housekeeping](../research/compiler-housekeeping.md#published-revision-and-native-linux-arm64-qualification) (RF-057–064, Checkpoints A–D and M-1 closure). Checkpoints A (`13cd09ea2369a4e31fb79e2b901aff25d7e1126e`), B (`3b729c946c6b2ca8b9cfe176a7c0954c6f2cd931`), C (`129f0fdee6cbf8954bfce0646ace7d541e92d8c6`), and D (`5bdd8f0ba92ec8a24bfc09ca98227e7084a802d1`) completed with independent Neon review; M-1 replacement source `fa222221c4154630d3ee9bca6e62f181992ffffd` (tree `6ee4fd972f1a6cdf55e2f5de9652dcce0f5276f6`) passed independent Neon closure review (APPROVE, zero new findings), received final maintainer acceptance with all review dispositions, was published on `main` at `350d94f482d144cba869b264eae9bdbab8105ef2`, and passed native Linux arm64 CI run `50661491462` (424 passed, 0 failed, 8 ignored across 45 targets; unchanged lockfile). No additional refactoring, Frame Inputs, dynamic control flow, or backend identity transition is authorized.
- Review memory, frame publication and execution bounds together before expanding control flow or adopting a variable-length copy implementation that revisits physical PCs. Qualify the first looping slice and revisit the bounds before relying on them for copying. See the [ordering rationale](#roadmap-ordering-and-copy-dependency).
- Review persistence, gas settlement and rollback after the first stateful slice, before full deployment. If stateless Cancun frames are already useful and stateful work needs more time, consider an intermediate release.
- Review actual conformance and limitations before publication. Use these checkpoints to adjust the engineering sequence as evidence changes.

## Scope and validation

- Keep the compiler profile, contract source and reference fork pinned. Any expansion to proxies, arbitrary cross-contract calls or unrelated EVM coverage requires a scope decision.
- Prefer the existing fixtures, Rust tests and pinned REVM. Keep the historical Python interpreters and four-engine tooling outside default maintenance. Consider independent tools when a concrete question requires them.

## First reference result

Pinned Cancun REVM deployed the exact Profile D creation object into fresh state at zero value and installed the captured 1,488-byte runtime. The constructor emitted one mint `Transfer` from the zero address to the deployer. A new transaction against that state returned the ABI word for `10^24` from `balanceOf(deployer)`. [Profile D fixture](../../research/erc20/captures/D/ferrum-token.json) · [Directed reference test](../../crates/ferreth-conformance/tests/first_coin_reference.rs)

| Path | EVM steps | Frame gas at entry | Frame gas after RETURN | Intrinsic gas | Code deposit | Transaction gas charged |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Constructor | 297 | 908,254 | 816,794 | 91,746 | 297,600 | 480,806 |
| `balanceOf(deployer)` | 100 | 978,568 | 976,056 | 21,432 | 0 | 23,944 |

The frame samples bracket interpreter opcode execution and precede code deposit. Both transactions had zero refund. The test prints the ordered byte PCs and opcode bytes plus the distinct mnemonics for each frame.

```sh
cargo test --frozen -p ferreth-conformance --test first_coin_reference -- --nocapture
```

Both traced paths hit `MSTORE` before their first branch and later use jumps, Keccak and storage. This motivated the small straight-line `MSTORE` to `RETURN` slice, with exact bytes, frame gas and out-of-gas boundaries measured against REVM. The constructor executes `SSTORE`, `LOG3` and `CODECOPY`, while the read uses calldata dispatch and `SLOAD`. These two successful paths leave other selectors, revert, rollback and `MCOPY` coverage open.

## Indexed stack increment proposed plan

Status — approved by the maintainer, 2026-12-17. Checkpoint 1 reference
completed and Checkpoint 2 DUP accepted at `6e2b68106268f354d4b1484f4b4b479b405d6fba` following independent APPROVE with zero findings. Checkpoint 3 SWAP is accepted at `2bc71bf062fc12458e50bc5c7db3c6c1bc46b808` following independent APPROVE. Checkpoint 4 is accepted at `66a3594457036b129204dc9db30a780ff87eb0f7` following independent APPROVE with zero new findings. The Indexed Stack increment is closed.
Baseline `3ec9197a28a47ac2aecccadfc345e6e312408462`, clean `main`
equal to local `origin/main` at review start. First Memory is accepted.
Reference Cancun REVM 43.0.3, interpreter 43.0.2, EELS 2.19.0 at
`d15ecf40062fcfe20d23b7b5ff1c078bcbe251c3`, asm-rs 0.2.0 and
ferrum-rv v0.2.0 at `552f7f9ca0894bedaa683d220bb20a0ce3606c41`.
Use the tracked lockfile and existing executor. Freeze the qualified DUP
candidate for independent review before beginning SWAP.

Planning publication — `14dcbaa9fcef74f9789ad2c18ae9d955c530f4c5` on
`origin/main`. Checkpoint 1 reference observations and Checkpoint 2 DUP
candidate qualification are recorded in the [December 17 handoff](../bitacora/2026/12-17.md#indexed-dup-checkpoints-1-and-2).

### Objective and scope

Complete Cancun `DUP1`–`DUP16` and `SWAP1`–`SWAP16` using one
parameterized lowering per family and independently parameterized
final-image verification. Preserve the existing public DUP1 behavior,
guest-owned stack, static gas contract, memory ABI and execution bound.
The accepted increment adds 31 encodings to the First Memory baseline of
41. The [opcode atlas](../opcodes-cancun.md) records 72 implemented
encodings and 77 unimplemented, including the 15 added DUP encodings and
16 added SWAP encodings.

The pinned reference replay reproduced 297 constructor steps and 100
balance-read steps, with 27 and 19 distinct missing opcodes respectively.
Their union has 30 missing encodings. `DUP2`–`DUP4` and `SWAP1`–`SWAP4`
account for seven of those and 70 executed opcode occurrences (63 in
the constructor and seven in the read). The full constructor and runtime
code inventories also require deeper indexed operations, including
`DUP9` and `SWAP7`. Supporting the entire families is feasible within
the existing stack representation. It eliminates the need for another
depth-specific implementation increment. Comparisons, bitwise operations,
shifts, MLOAD, branching, frame inputs, copying and state remain subsequent
capabilities. [Reference test](../../crates/ferreth-conformance/tests/first_coin_reference.rs) ·
[Profile D constructor inventory](../../research/erc20/captures/D/creation.tsv) ·
[Profile D runtime inventory](../../research/erc20/captures/D/runtime.tsv)

### Semantic and layout contract

Use the accepted [guest stack ABI](../adr/001-evm-guest-state-abi.md#operand-stack-representation)
and [charge-first contract](../adr/002-cancun-evm-gas-metering.md#execution-semantics).
Let `d` be the valid initial depth, `S` the bottom-to-top stack, `n`
the opcode's one-based index (1 through 16), `B = s0`, and
`s1 = B + 32*d`. The stack has 1,024 slots of 32 bytes, each storing
four little-endian 64-bit limbs at offsets 0, 8, 16, 24.

| Family | Encodings | Minimum depth | Capacity | Successful effect |
| --- | --- | --- | --- | --- |
| DUPn | `0x7f+n` | `n` | `d < 1024` | Append `S[d-n]` to S, advance `s1` by 32. |
| SWAPn | `0x8f+n` | `n+1` | `d <= 1024` | Exchange `S[d-1]` with `S[d-1-n]`, preserve `s1`. |

Both opcodes are one byte, consume no immediate and cost exactly 3
Cancun gas. The guest first checks unsigned remaining gas against 3.
If affordable, debit exactly 3 before stack validation. On a paid DUP
check depth first and then room for one additional word. On a paid SWAP
check depth. A full stack is valid for every SWAP. For valid input depth
the DUP underflow and overflow predicates are mutually exclusive.

| Gas at entry | Input stack condition | Ferreth outcome | Settled remaining |
| --- | --- | --- | --- |
| 0, 1 or 2 | Any valid depth | OutOfGas (3) | 0 |
| >=3 | DUP depth below n or SWAP depth below n+1 | StackUnderflow (2) | 0 |
| >=3 | DUP at depth 1024 | StackOverflow (1) | 0 |
| >=3 | All preconditions satisfied | Continue | entry gas minus 3 |

Equality permits execution. On every failed preflight, preserve `s1`,
the complete stack allocation, prior memory effects and all protected
ABI state; the selected publisher settles frame gas to zero. The host
validates the initial stack and retains its existing typed rejection for
an invalid initial depth above 1,024. Such an input lies outside an EVM
opcode's valid execution domain. Host compilation, execution and resource
failures retain their existing classification.

#### Feasibility of parameterized lowering

- DUP reads the four limbs at `s1-32*n + {0,8,16,24}` and writes
  them to `s1 + {0,8,16,24}` before the one pointer increment.
  SWAP exchanges the corresponding four limbs at `s1-32` and
  `s1-32*(n+1)`, loading both limbs of a pair before either store.
  All four pair exchanges occur after the depth guard. Distinct slots
  cannot overlap because `n >= 1`.
- The largest depth threshold is 544 bytes for SWAP16. The most negative
  limb displacement is -544; the deepest DUP source is -512. All stack
  displacements and depth thresholds fit signed RV64 12-bit immediates.
  A depth guard can compare `s1` against `s0+32*n` or
  `s0+32*(n+1)` using unsigned address comparison. The existing
  stack-end computation (`s0+32768`) supplies DUP's overflow guard.
  Alignment and bounds follow from the initial and inductive stack ABI.
- Generate fixed, inline instruction sequences using existing RV64
  arithmetic, branches, aligned loads and stores. The four limb pairs
  can be emitted using a Rust iteration with a fixed count. Each linked
  occurrence has its own code and labels. Use existing temporary-register
  conventions and preserve `s0`, `sp`, `ra` and protected registers.
  SWAP uses two scratch limbs per pair; DUP can retain its four scratch
  limbs. No memory growth, additional ABI field, guest helper, host
  service, backend instruction or dependency is required by this design.
- Preserve the public `Instruction::Dup1`, `DecodedInstruction::Dup1`
  and existing isolated DUP1 entry points. Admit deeper DUP and all SWAP
  indices using parameterized variants with decoded byte offsets. Map
  DUP1 to index one in the shared lowering and verifier. Retain its
  compact `s0 >= s1` depth guard as the index-one case, preserving its
  current machine words, transfer layout and instruction counts. Wider
  depths use the threshold guard above. New public enum variants require
  exhaustive downstream matches to be updated; review all workspace
  callers and document that API effect.

The proposed shapes have the following expected sizes, excluding other
fragments and publishers. The static charge has eight encoded words and
executes seven on the paid path. The deeper DUP guard adds one word
relative to DUP1. The SWAP body uses two depth-check words, sixteen
load/store words, a continuation and an underflow transfer.

| Fragment | Encoded RV64 words | Successful RV64 steps before successor |
| --- | ---: | ---: |
| DUP1 (existing layout) | 24 | 21 |
| DUP2–DUP16 | 25 | 22 |
| SWAP1–SWAP16 | 28 | 26 |

The deeper-family counts were design predictions. The DUP and SWAP checkpoint qualifications independently verified these layouts and failure paths.

The feasibility argument is source-derived. Actual assembly, verifier
acceptance and differential execution are recorded in the December 17
[DUP](../bitacora/2026/12-17.md#indexed-dup-checkpoints-1-and-2) and
[SWAP](../bitacora/2026/12-17.md#indexed-swap-checkpoint-3) qualifications.
[DUP1 emitter](../../crates/ferreth-compiler/src/rv64/opcodes/dup.rs) ·
[Static charging](../../crates/ferreth-compiler/src/rv64/opcodes/gas.rs) ·
[Decoder](../../crates/ferreth-compiler/src/evm/decoder.rs)

### Independent verification obligations

Extend the independent expected fragment layouts from decoded bytecode.
Derive the family and index directly from the source opcode and compare
them with decoded metadata. Reject an out-of-range or inconsistent
index. The verifier computes required depth, source/destination limb
displacements, guard encodings, fixed word count and expected transfers
independently of lowering helpers, assembler labels and declarations.

- Verify the complete three-gas prologue and all preflight branches.
  Prove that every stack access follows successful gas and depth guards,
  and every DUP write follows the capacity guard. Prove no effects or
  pointer update occur on any failure edge.
- Check every load and store's base register, signed displacement, width,
  source/destination register and order. Check all four limbs are copied
  or exchanged exactly, with both original values read before overwriting
  each pair. Verify DUP's sole pointer update and SWAP's stable pointer.
- Derive publisher inventory independently: DUP requires Underflow,
  Overflow and OutOfGas; SWAP requires Underflow and OutOfGas. Preserve
  normal and other publisher roles as determined by the whole program.
  Verify selected publisher entries, terminal route, stores, status-last
  ordering and sentinel transfer. Every reachable body edge must be a
  verified local forward edge, the following fragment or a valid publisher.
- Verify linked words and relocation reach, including distant exception
  publishers and mixed memory/RETURN programs. Preserve the 262,143-word
  code reservation and shared body/publisher instruction budget. The
  full fixed-block checks establish nonrepetition for indexed-only images;
  also exercise the existing physical-PC graph checker in representative
  indexed-only verifier tests. The production graph check already applies
  to memory-bearing images. The new fragments introduce no leaf calls,
  backward edges or shared helper addresses.
- Enumerate the actual generated words for all 32 opcode encodings and
  independently check layout and paths. Reject a single-word corruption
  at every site using the existing mutation-test pattern, including
  publishers. Exercise coherent emitter/declaration mutations that change
  the selected depth, guard, source/destination address, limb ordering,
  store order, stack update, continuation or failure route. Verify that
  valid neighboring depths with the same layout still fail when checked
  against the original opcode. Reject branch bypasses and sentinel or
  publisher misdirection through the independently expected contract.

[Final-image verifier](../../crates/ferreth-compiler/src/rv64/verify.rs) ·
[Existing verifier mutation tests](../../crates/ferreth-compiler/src/rv64/verify/tests.rs) ·
[Accepted execution bound](../research/first-memory-architecture.md#physical-pc-nonrepetition-in-the-existing-image)

### Differential conformance and regression requirements

Reuse `run_cancun_frame` and `execute_guest_evm_bytecode_with_initial_stack`
with identical bytecode, valid bottom-to-top input stack and u64 frame
budget. Build a deterministic input stack with distinct per-slot values
and distinct nonzero limbs, including high bits. Derive the complete
expected output stack from the input vector using the family semantics
above. Include zero, maximum U256 and repeated equal values in separate
controls. Compare the independent expected stack, REVM and Ferreth on
every successful frame, including depth and final `s1`.

| Requirement | Proposed vectors and acceptance |
| --- | --- |
| IS-01 Encoding and admission | Every byte `0x80`–`0x9f` with one-byte offsets, correct mnemonic and index; neighboring PUSH32 and PUSH data containing family bytes; neighboring unsupported byte `0xa0`; mixed successor, STOP/RETURN cutoff, EOF. Preserve DUP1 callers and old binary/layout witnesses. |
| IS-02 Required depth | For each DUPn use depths `0`, `n-1`, `n`, `n+1`, `1023`, `1024`; for each SWAPn use `0`, `n-1`, `n`, `n+1`, `n+2`, `1023`, `1024`. Deduplicate identical rows. Correct depth-boundary success or underflow according to the contract. |
| IS-03 Gas and capacity | Cross IS-02 with budgets `0`, `1`, `2`, `3`, `4`, `u64::MAX`. For success expect remaining `G-3`; for exceptions expect settled zero. At depth 1023 DUP succeeds and fills slot 1023, at 1024 it overflows; every SWAP succeeds at both capacities with enough gas. |
| IS-04 Exact word and stack effects | All four limbs and all unaffected slots match the independent stack oracle. Include nonzero retired-slot reuse (`POP; DUPn`), repeat DUP until full, `SWAPn; SWAPn` identity with 6 gas, and mixed families with depths changing between operations. |
| IS-05 Failure preservation | Seed guards around the stack, nonzero unused slots and protected registers; step each failure route through the verified image. Check stack bytes and `s1` at every step before publication. Check live gas before the publisher (unchanged on OOG, entry-minus-3 on paid stack faults) and terminal metadata. Reject invalid host seed depth 1025 before execution. |
| IS-06 Composition | Run seeded and ordinary empty-stack bytecode paths. Mix with PUSH, POP, ADD, SUB, GAS, MSTORE and RETURN. Check a successor GAS sees the correct debit, including unsigned high-budget cases. Check STOP and EOF, exact return bytes, memory extent, capacity and OOG routes, preservation of earlier memory effects. |
| IS-07 Linked-image integrity and limits | Execute all families through canonical compilation and orchestration; perform the independent word, transfer and mutation checks above. Test far publishers, boundary-sized and oversize images, observed body and publisher counts, nonrepeating physical PCs, malformed route and sentinel rejection. |

Specific mixed-frame witnesses, with empty initial memory and stack:

| Bytecode | Frame budget | Expected outcome |
| --- | ---: | --- |
| `602a60079081015f5260205ff3` | 28 | SWAP1 and DUP2 feed ADD, then MSTORE and RETURN. Return the 32-byte word 49, final stack `[7]`, active memory 32 bytes, settled remaining 0. |
| Same | 27 | OOG on the final PUSH0, settled 0, preserved stack `[7,32]`, prior store of 49 and 32 active bytes intact. |
| `602a5f52600190` | 17 | Paid SWAP1 underflow, settled 0, stack `[1]`, prior store of 42 intact. |
| Same | 16 | OOG before SWAP1 depth validation, settled 0, stack `[1]`, prior store of 42 intact. |
| `60016002905a00` | 12 | SWAP1 followed by GAS and STOP, final stack `[2,1,1]`, remaining 1. |

The five expectations in the table were established through the direct
Cancun reference and Ferreth execution observations recorded in the
[SWAP handoff](../bitacora/2026/12-17.md#indexed-swap-checkpoint-3).
IS-01–IS-07 are provisional requirement identifiers local to this
increment. [DUP checkpoint traceability](../bitacora/2026/12-17.md#indexed-dup-checkpoints-1-and-2)
records the completed DUP portion. [SWAP checkpoint traceability](../bitacora/2026/12-17.md#indexed-swap-checkpoint-3) records the completed SWAP portion. [Combined qualification](../bitacora/2026/12-17.md#indexed-stack-checkpoint-4-combined-qualification) reconciles all seven requirements. Independent APPROVE with zero new findings satisfied the maintainer acceptance gate.

#### Reference diagnostics and normalization

The pinned interpreter's gas table assigns 3 to all 32 encodings. Its
`instructions/stack.rs::dup<N>` maps either failure of `stack.dup(N)`
to `StackOverflow`; `interpreter/stack.rs::dup` fails for insufficient
depth or capacity. The SWAP handler maps failed `exchange(0,N)` to
`StackUnderflow`. These observations are source-derived for the wider
families. The existing V15 regression already records the observed
DUP1 empty-stack discrepancy with REVM and EELS.

For every paid DUP with insufficient depth, expect REVM's raw
`StackOverflow` and require Ferreth's guest code 2. A paid full-stack
DUP expects REVM `StackOverflow` and Ferreth code 1. SWAP depth faults
expect REVM `StackUnderflow` and Ferreth code 2. Underfunded paths expect
REVM `OutOfGas` and Ferreth code 3. Validate these diagnostic expectations
against actual reference runs. Preserve raw instruction result, raw gas,
PC and stack alongside the explicit normalization. Compare success or
exceptional termination, exact settled frame gas, gross used and exact
successful stack. Exceptional stack equality across engines is diagnostic;
Ferreth's stronger failure preservation remains mandatory. Normalize
exceptional remaining gas to zero under the existing frame-settlement
policy. Keep transaction accounting and RV64 steps distinct.

Reuse the pinned EELS frame runner for a small independent diagnostic
cross-check using ordinary bytecode with PUSH prefixes. For each family
cover indices 1 and 16 at one-short and exact depth, sufficient and
insufficient opcode gas, plus full-stack DUP overflow and SWAP success.
Include one interior index to check depth interpretation and limb order.
Retain raw EELS diagnostics and use the conformance policy for any
instruction-order discrepancy. No new EELS dependency or runner API is
required. Confirm the existing pinned environment before invoking it.

[V15 and settlement evidence](../research/adr-002-reference-corpus.md#interpretation-and-limits) ·
[Existing observed REVM regression](../../crates/ferreth-conformance/tests/rc_revm_conformance.rs) ·
[Direct frame harness](../../crates/ferreth-conformance/tests/support/revm_frame.rs) ·
[EELS runner](../../research/eels-cancun/run_frame.py)

### Prospective implementation and qualification checkpoints

1. **Reference and RED.** Establish the full boundary matrix against the
   pinned REVM source and direct frame harness. Cross-check the selected
   EELS vectors. Capture raw results, input vectors, settled gas and
   expected Ferreth diagnostics. Demonstrate current rejection of new
   encodings at their opcode boundary. Retain existing DUP1 successes and
   failures as baseline controls. Reconcile any discrepancy at review
   before depending on it.
2. **Parameterized DUP.** Extend decoder and symbolic dispatch, then land
   the shared DUP emission and independent expected fragment verifier in
   the same increment. Preserve DUP1 bytes and tests. Exercise all DUP
   cases, mutations and publisher routes. Audit public callers, CLI and
   standalone convenience paths. Require a passing focused qualification
   before moving to SWAP.
3. **Parameterized SWAP.** Extend decoder, lowering and independent
   verification together for all SWAP indices. Prove that a full stack
   remains admissible and SWAP-only images require no overflow publisher.
   Execute all SWAP cases, including exact depth 17 for SWAP16 and full
   capacity, as well as same-layout substitutions and corruption tests.
4. **Combined qualification.** Run the mixed witnesses, all 32 encodings in
   one linked image, exact instruction count/limit and far-transfer cases.
   Re-run prior arithmetic, gas and First Memory coverage. Record all
   results and reconcile IS-01–IS-07. Update the atlas and the applicable
   ADR sections upon qualified implementation. Keep the accepted memory
   scope and existing resource limitation.

   Include manual CLI execution of the 28-gas mixed witness and its
   one-short control through the normal empty-stack entry point. Compare
   the result and split instruction counts with the corresponding library
   execution and retain the exact commands and outputs.

All four checkpoints are accepted. Each family landed lowering and
verification together, and combined qualification added tests and evidence
without changing production source. Independent review of the frozen
combined candidate returned APPROVE with zero new findings. The maintainer
authorized acceptance and publication under this condition. The accepted
ABI, backend, execution bound and dependency pins carry forward.

Focused targets and the frozen qualification suite:

```sh
cargo test --frozen -p ferreth-compiler --lib -- --test-threads=1
cargo test --frozen -p ferreth-compiler --test rv64_dup1 -- --test-threads=1
cargo test --frozen -p ferreth-compiler --test rv64_frame_gas -- --test-threads=1
cargo test --frozen -p ferreth-conformance --test indexed_stack_conformance -- --nocapture --test-threads=1
cargo test --frozen -p ferreth-conformance --test first_memory_reference -- --test-threads=1
cargo test --frozen -p ferreth-conformance --test first_coin_reference -- --nocapture
cargo fmt --all -- --check
cargo clippy --frozen --workspace --all-targets -- -D warnings
env -u FERRETH_AUD002_ENDURANCE cargo test --frozen --workspace --no-fail-fast -- --test-threads=1 </dev/null
cargo check --frozen --target wasm32-unknown-unknown -p ferreth-compiler --lib
RUSTDOCFLAGS='-D warnings' cargo doc --frozen --workspace --no-deps
git diff --check
```

The existing executor allocates fresh contiguous 1 GiB DRAM for each
frame. Use serial execution for the deterministic boundary matrix and
record actual test duration and resource failures. Preserve the complete
required case coverage if tests are split across targets or invocations.
Capture exact revision/tree, lockfile digest, toolchain, host platform,
commands, raw reference observations, candidate counts, and skipped or
failed checks. Qualify native Darwin arm64 and Linux arm64 at the same
candidate source and lockfile. At acceptance, constructor and independent
Darwin qualification both passed 390 tests across 44 targets. The
production- and test-identical published closure
`fad211f2866ea61cc35111e56175f2c11ea2d6ff` passed native Linux arm64
CI with 390 passed, 0 failed, 8 ignored and 0 filtered across 44 targets.
The run completed December 17 at 21:35:52 CST (UTC−06:00), and its logs
were verified December 18. All six combined regressions passed on Linux.
The prior First Memory and DUP Linux runs also succeeded. Wasm remains
compile-only and the existing qualification limitations carry forward.
[Final acceptance](../bitacora/2026/12-17.md#indexed-stack-final-acceptance) ·
[Linux qualification and closure verification](../bitacora/2026/12-18.md#native-linux-qualification)

### Roadmap ordering and copy dependency

The full indexed stack families are accepted. Replay of the existing pinned
Profile D reference and comparison with the accepted atlas leaves 23
distinct missing encodings across the constructor and balance-read paths.
The next development objective is to plan and review the traced fixed-cost
word operations (LT, GT, SLT, EQ, ISZERO, AND, OR, NOT, SHL and SHR), with
62 executed occurrences across both reference paths. Implementation
requires the next maintainer authorization. [Roadmap reconciliation](../bitacora/2026/12-17.md#post-increment-roadmap-reassessment)
Then exploit the established First Memory preflight for MLOAD. Frame inputs can establish immutable caller/value
and calldata data sources (including CALLDATALOAD zero padding); REVERT
can extend the range publisher and preserve unused gas for stateless
frames. Rollback of storage and logs requires the later Ledger contract.

The earlier roadmap placed stateless CODECOPY before The Labyrinth.
The accepted First Memory execution bound is now explicitly founded on
physical-PC nonrepetition. General CODECOPY and MCOPY can require
variable-length loops, with repeated RV64 PCs and memory-dependent gas.
Even a stateless guest can therefore exceed the encoded image-word
count. A verified copy requires source and destination confinement,
zero padding where applicable, an exact copy/expansion charge and a
bound for setup, iterations and tails. MCOPY additionally needs overlap
semantics. CODECOPY must use the original EVM bytes including embedded
runtime payload. Neither the 1,488-byte FerrumToken payload nor a
successful two-frame trace establishes a general execution bound.

The proposed ordering puts the Labyrinth execution-bound checkpoint
before general variable-length copying, followed by a stateless
CODECOPY/RETURN specimen and subsequent MCOPY when needed. The shared
dependency is the justified repeated-execution bound. If an independently
qualified copy-specific proof can retain or extend the bound earlier,
the copy slice could be reviewed before full dynamic jump implementation.
Retain the distinction between EVM gas exhaustion, host watchdog or
resource errors and code reservation. Hashing follows the approved
memory and execution contracts. The Ledger establishes state ownership,
warmth, gas, refunds and rollback before Genesis installs the runtime
and commits constructor effects. Full First Coin conformance remains
conditional on further traced paths.

[First Memory bound disposition](../research/first-memory-architecture.md#final-phase-2a-disposition) ·
[Loop and copy accounting research](../research/first-memory-architecture.md#frontier-d--execution-bounds)

### Planning review gate

The maintainer approved the indexed stack family scope, proposed emitter
and independent verifier contract, DUP1 compatibility, qualification
matrix and revised copy dependency on 2026-12-17. Publish the planning
documentation on `origin/main`, establish the pinned reference evidence,
and freeze the qualified DUP1–DUP16 candidate for independent review.
The maintainer accepted DUP following independent APPROVE with zero findings,
accepted SWAP following independent APPROVE, and authorized Checkpoint 4.
The independent combined review returned APPROVE with zero new findings at
`66a3594457036b129204dc9db30a780ff87eb0f7`, satisfying the maintainer
condition for acceptance and publication. [Final disposition](../bitacora/2026/12-17.md#indexed-stack-final-acceptance)

## Remaining The Word implementation and qualification plan

**Status — Approved on 2026-12-18. Checkpoints 1–3 accepted. Checkpoint 4 combined qualification authorized; candidate held for independent review.**
Baseline `314070d9941bd221776fdc6eedf2f1024bbb6738`, tree
`a5f81cd675c8e3e5e058a9cc66bff3bd37798746`. The accepted Indexed Stack
candidate and its native Darwin/Linux qualification carry forward.
[Closure](../bitacora/2026/12-18.md#native-linux-qualification)

### Scope and contract

Complete the ten word encodings accounting for 62 executed occurrences
in the pinned Profile D constructor and balance read. Successful closure
would take the [Cancun atlas](../opcodes-cancun.md) from 72 to 82 implemented
encodings, leaving 13 of the 23 distinct traced gaps. The other comparison,
bitwise, arithmetic and shift encodings, and the subsequent Memory and
Labyrinth work, require separate authorization.

All ten are single-byte, immediate-free instructions costing 3 Cancun gas.
Let `A` be the top U256 and `B` the next word. Under
[ADR-001](../adr/001-evm-guest-state-abi.md#5-register-convention-and-abi-invariants)
and [ADR-002](../adr/002-cancun-evm-gas-metering.md#execution-semantics),
check unsigned live gas first, debit 3 once if affordable, then validate
depth before any operand access. Binary operations replace B at `s1-64`
with the result and decrement `s1` by 32 exactly once; unary operations
replace A at `s1-32` and preserve `s1`. Full depth 1,024 is valid for both.
Gas 0–2 selects OOG (3) at every valid depth; paid insufficient depth
selects underflow (2). Both settle remaining gas to zero and preserve the
complete stack allocation, `s1`, protected registers and earlier memory
effects. On success remaining gas is entry gas minus 3. Initial depth
above 1,024 retains the typed host rejection.

| Opcode | Result and minimum depth | Required semantic cases |
| --- | --- | --- |
| LT `0x10`, GT `0x11` | Unsigned `A < B`, `A > B`, depth 2 | Equality, operand reversal, highest differing limb at every position, conflicting lower limbs, zero and max. |
| SLT `0x12` | Signed two's-complement `A < B`, depth 2 | Opposite signs, equal negatives, same-sign unequal values, `-2^255`, `2^255-1`, `-1`, zero; lower limbs compare unsigned when the top limb agrees. |
| EQ `0x14`, ISZERO `0x15` | `A == B` (depth 2), `A == 0` (depth 1) | Equal nonzero full words, single-bit differences/nonzero bits in each limb. All five predicates write canonical U256 0 or 1 with three zero upper limbs. |
| AND `0x16`, OR `0x17`, NOT `0x19` | `A & B`, `A \| B` (depth 2), `~A` (depth 1) | Zero, all ones, complementary and alternating masks, distinct bits across all limbs; NOT complements exactly 256 bits. |
| SHL `0x1b`, SHR `0x1c` | `(B << A) mod 2^256`, logical `B >> A`, depth 2 | Full-width count >=256 yields zero; zero count is identity. Cross-limb carries, counts 1, 63/64/65, 127/128/129, 191/192/193, 255/256/257, high-limb counts and max; SHR zero-fills even with bit 255 set. |

### Reuse and proposed RV64 design

- Extend the existing [execution decoder](../../crates/ferreth-compiler/src/evm/decoder.rs)
  and symbolic continuation dispatch. The static disassembler already
  names all ten. Preserve offsets, PUSH payload parsing, STOP/RETURN cutoff
  and reachable unsupported-byte errors. Public enum additions affect
  exhaustive downstream matches; retain historical variants and review
  that compatibility impact explicitly as for Indexed Stack.
- Reuse `emit_static_charge`, ADD/SUB's binary depth guard and operand
  order, POP's unary depth guard, the four-limb stack access pattern and
  existing continuation/publisher machinery. Prefer inline, occurrence-local
  bodies with shared arity handling. Preserve the existing standalone
  arithmetic core interface and its 34-word ADD/SUB leaves. The current
  arithmetic wrapper has hard-coded leaf length and return-site declarations;
  the graph verifier also resolves each leaf return at entry plus 33 words.
  Inline bodies avoid extending that call/return model.
- Compare limbs from offset 24 down to 0, using `sltu` for unsigned limbs
  and `slt` only for SLT's most significant limb. GT reverses the comparison.
  Use local forward conditionals to select the first unequal limb, then
  write the full boolean word. For EQ reduce four XOR differences with OR;
  ISZERO OR-reduces all limbs; `sltiu rd, rs, 1` produces a boolean.
  AND/OR operate independently on each limb; NOT uses `xori` with -1.
- For shifts, reject any nonzero count upper limb or low limb >=256 into
  a four-zero-store success path. Decompose a valid count into `q = A >> 6`
  whole limbs and `r = A & 63` bits. Use four fixed, forward-dispatched
  cases for q, explicitly handle r=0, and combine adjacent limbs using
  `sll`, `srl` and `or` for r in 1–63. Missing source limbs are zero.
  Because RV64 masks register shift counts to six bits, the r=0 path
  must avoid evaluating a complementary 64-bit shift. Load each required
  source before overwriting B (high-to-low destinations for SHL,
  low-to-high for SHR, or snapshot the source limbs in scratch registers).
  Join at the common stack update and continuation. No guest loops or
  table-driven indirect jumps are needed.
- Required candidate instructions are RV64I: established `ld`, `sd`,
  `addi`, `sub`, `sltu`, `or`, `slli`, `srli`, branch and `jal` forms,
  plus proposed `slt`, `xor`, `sltiu`, `and`, `xori`, `andi`, `sll`, `srl`.
  The latter are new to the current canonical emitted subset. The pinned
  asm-rs 0.2.0 RV64 encoder and ferrum-rv `552f7f9` CPU have corresponding
  source implementations; qualify their exact encodings and execution,
  especially signed comparison, sign-extended immediates and six-bit shift
  masking. No additional ISA extension is anticipated. The accepted
  MSTORE/RETURN `MUL`/`MULHU` scope remains sufficient. Any additional ISA
  extension, register reservation, native stack use, shared leaf, indirect
  transfer or repeated-PC scheme requires maintainer review.

### Independent final-image qualification

Extend [the verifier](../../crates/ferreth-compiler/src/rv64/verify.rs)
from source opcode and decoded offset, independently of emitted assembly
and declared transfers, as for DUP/SWAP. Determine arity, operation, gas,
fragment size and publisher inventory from that expectation. Check every
machine word and successor, charge and depth guard dominance, exact limb
addresses and operand order, arithmetic and boolean semantics, all shift
dispatch and zero-count/overshift paths, defined scratch dataflow,
alias-safe writes, protected state, pointer update and continuation. Verify
the shared OOG/underflow publisher roles and terminal sentinel transfer.
Use the existing complete-word and coherent declaration mutation patterns,
including swapped operands, signed/unsigned and shift-direction changes,
missing upper zero writes, incorrect masks, dispatch targets and source
limb offsets, skipped guards and cross-fragment entry.

Preserve the fixed 32-bit image and 262,143-word reservation. Each local
path must be acyclic, each occurrence has its own physical PCs, and
continuations advance through the source sequence or terminate. Run the
existing physical-PC graph pass for word-bearing images, including pure
word frames (currently the production graph pass is conditional on a
memory capacity publisher) and mixed ADD/SUB and memory images. Retain
the independently verified graph's existing ADD/SUB return handling.
Check distant publisher reach, maximum admitted reservation and one-word
oversize, using existing exact-size padding or direct reservation tests.
Derive expected fragment sizes and body/publisher steps for each branch class,
including both faults and mixed successes. Witness distinct traversed PCs
and the bound `N = image_bytes/4`, with publisher budget `N-body_steps`;
count the publisher entry only in stage two and exclude the sentinel.
Preserve the 88-byte initializer, 48-byte metadata prefix, fresh contiguous
memory, active extent and output publication, full u64 gas interface and
bytecode-only compilation. No new memory reads/writes beyond guarded stack
slots and existing metering/publication are needed.

### Shared reference and regression strategy

Use pinned Cancun REVM 43.0.3 / interpreter 43.0.2 and
[the direct frame harness](../../crates/ferreth-conformance/tests/support/revm_frame.rs).
The local interpreter `instructions/bitwise.rs` and `instructions.rs` confirm
the table above, including charge 3. The pinned EELS 2.19.0 revision
`d15ecf40062fcfe20d23b7b5ff1c078bcbe251c3` comparison and bitwise sources
pop before charging; REVM charges before dispatch. These are source
observations. The new reference matrix and execution results are pending.

| Regression | Planned evidence |
| --- | --- |
| W-01 Admission | All ten exact encodings/offsets, PUSH immediate controls, STOP/EOF and RETURN cutoff, and rejection of SGT, XOR, BYTE and SAR. Capture admission RED before enabling a family and retain semantic assertions independently. |
| W-02 Metering and depth | One shared matrix for arities 1/2, depths 0, 1, 2, 3, 1023, 1024 and budgets 0, 1, 2, 3, 4, `2^63`, `u64::MAX`; invalid seed 1025. Use distinctive surviving prefixes, exact/one-short gas and GAS successor at available capacity. Step paid underflow and OOG to check allocation, retired slots, guards, live debit and settlement. |
| W-03 Word semantics | Use the table's directed values, single-bit witnesses for predicates and masks, paired operand reversals, reproducibly seeded full-width random pairs and exhaustive valid count 0–255 per shift on distinctive four-limb words. Add high count in each upper limb, including low bits 0/1, and all-ones and sign-bit values. Check explicit expected values from integer semantics (signed conversion at bit 255, 256-bit mask, logical shift and count saturation) plus direct REVM. |
| W-04 Composition | Mix all ten with PUSH32, DUP/SWAP, ADD/SUB, POP and GAS; include repeated unary/binary execution and reuse of retired slots. Feed comparison, mask and shift results into existing MSTORE/RETURN; compare exact bytes, stack and gas, and preserve earlier writes and active extent across later underflow/OOG. Use normal, EOF and RETURN paths with exact/one-short budgets, and reuse existing resource cases. |
| W-05 Image and bound | All actual images, source-derived templates, corruption controls, graph, reservation and split counts described above. |

Record one deterministic reference corpus with input bytecode, seed in
bottom-to-top order, budget, independent expected outcome and raw reference
result, PC, gas and stack. Require matching success/exception classification,
settled remaining and gross gas, exact successful stack and output bytes
where applicable. Normalize exceptional remaining gas to zero under
ADR-002. Preserve raw diagnostics and assert Ferreth's stronger failure
preservation directly. Do not require EELS's pop-first diagnostic parity.

Cross-check a directed subset of the same logical cases with the existing
[EELS runner](../../research/eels-cancun/README.md), using PUSH32 prefixes
for seeded stacks (3 gas per push) and adjusting budgets equally in all
engines. Cover each opcode, paid exact/one-short and insufficient depth,
signed/limb edges, canonical false/true and shift counts around 64 and 256
including upper-limb counts. Compare full frame gas in the prefixed runs;
keep direct `u64::MAX` budget cases in REVM/Ferreth because including a
prefix would exceed the canonical budget domain. Retain diagnostic
differences, especially underfunded+underflow precedence and partial pops.
Use existing indexed and First Memory observations, mutation helpers,
stepped execution and frozen regressions, without duplicating captures.

### Proposed checkpoints and acceptance gate

1. **Reference and RED.** Establish W-01–W-03 shared vectors, direct REVM
   reference and EELS subset against the accepted baseline; record raw and
   normalized results and baseline admission failures. Review discrepancies
   before implementation. Qualify newly used RV64I instruction forms in
   focused assembler/executor tests as each family is introduced.
2. **Comparisons and bitwise.** Land the eight operations in focused
   changes, extending verifier and tests with each family. Complete their
   W-01–W-03 and W-05 paths including unary/binary and boolean writebacks.
   Record semantic RED/GREEN where practical, distinguishing admission
   RED and deliberate mutation controls from actual semantic failures.
   Freeze an independently reviewable candidate for maintainer acceptance
   before progressing to shifts.
3. **Shifts.** Implement both directions using the bounded dispatch above,
   complete the valid/oversized shift matrix, independent image and stepped
   paths, and mixed arithmetic/memory dataflow. Freeze for independent
   review and maintainer acceptance before combined closure.

Checkpoint 3 status: the maintainer rejected acceptance of
`a0496b74db7e4ed842c1fd9e21ca234556369e64` after adversarial review.
The replacement candidate `de8dd9367bc60d496f81a1985509ce753ecd6acc`
repairs the independent shift verifier and adds complete per-word and
coherent semantic mutation coverage, including the reproduced RED witness.
The maintainer accepted this replacement on December 18 following
independent **APPROVE** and resolution of all four adversarial audit
findings, and authorized Checkpoint 4. The rejected revision and
[RED/GREEN remediation history](../bitacora/2026/12-18.md#checkpoint-3-verifier-requalification)
remain part of the qualification record. [Acceptance](../bitacora/2026/12-18.md#checkpoint-3-acceptance-and-combined-authorization)

4. **Combined qualification.** Close W-01–W-05 with minimal integration
   regressions and carry forward accepted evidence. Freeze an exact
   revision/tree with unchanged lockfile, reproduce focused tests and
   `cargo test --frozen --workspace --no-fail-fast -- --test-threads=1`
   with `FERRETH_AUD002_ENDURANCE` unset and stdin closed. Run formatting,
   strict all-target Clippy, strict rustdoc and Wasm compiler-library check.
   Record exact commands, totals, ignored tests, failures, RED/GREEN
   evidence and limitations. Independently review the candidate with no
   unresolved findings, seek maintainer acceptance and publication, and
   reconcile native Linux arm64 qualification for the published source.
   Update the ADR implementation status, READMEs as applicable, atlas,
   roadmap and bitácora in the corresponding increments. Existing
   resource/allocator limitations, optional probes and compile-only Wasm
   disposition carry forward.

The maintainer approved the plan, including the decoder enum impact, inline
lowering and graph verification scope. Checkpoints 1 and 2 were accepted
at `ab87483` and Checkpoint 3 was authorized.
[Evidence](../bitacora/2026/12-18.md#comparison-and-bitwise-qualification)
Checkpoint 3 is accepted at `de8dd93` after independent APPROVE and
resolution of four audit findings. Checkpoint 4 adds focused composition
and execution-bound regressions, preserving production source and lockfile.
[Combined qualification](../bitacora/2026/12-18.md#the-word-combined-qualification)
records the evidence and frozen candidate. Independent review and maintainer
acceptance remain required before publication or subsequent implementation.
The Memory and Labyrinth gates remain in the accepted roadmap order.

## First Memory increment checkpoint

- **Phase 0 accepted.** The maintainer accepted the architecture
  reconnaissance. [December 9 handoff](../bitacora/2026/12-09.md)
- **Phase 1 accepted.** The maintainer independently reproduced the 26
  Cancun REVM specimens covering exact bytes and gas, expansion
  thresholds, operand failures and termination. The December 15
  resumption reproduced the focused reference and Profile D checks.
  [Phase 1 reference](../research/first-memory-reference.md) ·
  [December 15 validation](../bitacora/2026/12-15.md#validation)
- **Phase 2A formally accepted on December 15, 2026.** The final disposition
  consolidates Candidate 2, arithmetic, resource publication and the
  memory and return ABI. Existing ADD/SUB leaves are duplicated per
  occurrence. The maintainer accepted the physical-PC nonrepetition
  proof and retained the image-word budget. The memory increment
  must independently verify that property in its own linked images.
  [Final disposition](../research/first-memory-architecture.md#final-phase-2a-disposition)
  · [Leaf-bound evidence](../research/first-memory-architecture.md#physical-pc-nonrepetition-in-the-existing-image)
- **Phase 2B Checkpoint 1 accepted on December 16, 2026.** The maintainer
  accepted the layout, initialization and verified image binding.
  Checkpoint 2 was unauthorized at that handoff. Each subsequent checkpoint requires
  separate maintainer authorization. Lowering and its independent
  verification land together.
  [Checkpoint 1 evidence](../bitacora/2026/12-16.md#checkpoint-1--the-foundations)
  · [Gated implementation plan](../research/first-memory-architecture.md#proposed-phase-2b-implementation-order)
- **Phase 2B Checkpoint 2 accepted on December 16, 2026.** The maintainer
  accepted the independent **APPROVE** disposition for
  `72210ec343d8a05ca67d934dea4e668a896ee2b5`, with zero BLOCKER, MAJOR or MINOR
  findings. The review confirmed both pre-implementation conditions and
  independently reproduced 344 passed, 0 failed and 8 ignored across 42
  targets. It added CLI witnesses at `T-32` and `T-31` with `u64::MAX` gas.
  The incomplete semantic RED/GREEN history and redundant metadata reads
  are non-blocking observations. Strict Clippy, Wasm compilation and rustdoc
  are constructor-reported results.
  [Review evidence](../bitacora/2026/12-16.md#checkpoint-2-independent-review-and-acceptance)
- **Phase 2B Checkpoint 3 accepted on December 16, 2026.** The maintainer
  accepted the independent **APPROVE** disposition for
  `ea50a3f9cef22eb0373e5559d0f65eaeab947c06` with no mandatory corrections.
  The reviewer reproduced 362 passed, 0 failed and 8 ignored across 43
  targets and confirmed the first end-to-end MSTORE-to-RETURN CLI result
  and its one-gas-short boundary. The [opcode atlas](../opcodes-cancun.md)
  records 41 accepted Cancun opcodes.
  [Independent review and acceptance](../bitacora/2026/12-16.md#checkpoint-3-independent-review-and-acceptance) ·
  [CLI witness](../bitacora/2026/12-16.md#first-accepted-mstore-to-return-witness)
- **Phase 2B Checkpoint 4 and First Memory accepted on December 17, 2026.**
  The maintainer accepted the independent **APPROVE** disposition with
  zero findings for `1650dc0a7871ff82d9889f27699aabdd2828d664`.
  All four checkpoints are closed. The combined qualification links
  RF-041–RF-048 to passing regressions and establishes the combined
  image's nonrepeating execution bound, exact arithmetic-to-memory
  dataflow and distinct resource and EVM terminal outcomes.
  The accepted Linux arm64 baseline is production-identical to the
  candidate. Linux execution of the three added integration tests
  remains unverified at acceptance until CI reproduces them.
  [Acceptance and qualification limits](../bitacora/2026/12-17.md#final-maintainer-acceptance)
  · [Regression traceability](../bitacora/2026/12-17.md#regression-traceability)

  1. [The Foundations](../research/first-memory-architecture.md#checkpoint-1--the-foundations) — ABI, layout, initialization and image/configuration binding.
  2. [Verified MSTORE and resource termination](#checkpoint-2-implementation-and-qualification-plan).
  3. [Verified RETURN, owned extraction and public reporting](#checkpoint-3-implementation-and-qualification-plan).
  4. [Combined qualification](#checkpoint-4-combined-qualification-plan) — accepted and closed.

### Checkpoint 2 implementation and qualification plan

**Status — Accepted at `72210ec343d8a05ca67d934dea4e668a896ee2b5`.** The maintainer
authorized implementation after the review-condition documentation commit and
clean-worktree check. The implementation started from accepted
Checkpoint 1 at `cd074703387b682814acd94d11615462371a692d`. Use the
[accepted Checkpoint 2 contract](../research/first-memory-architecture.md#checkpoint-2--verified-mstore-and-resource-termination),
[Phase 2A disposition](../research/first-memory-architecture.md#final-phase-2a-disposition),
[ADR-001 memory layout](../adr/001-evm-guest-state-abi.md#first-coin-memory-layout-and-initialization)
and [ADR-002 execution semantics](../adr/002-cancun-evm-gas-metering.md#execution-semantics).
Scope ends at MSTORE and resource termination. RETURN, additional memory opcodes,
emulator development, performance work and housekeeping are outside this checkpoint.

The independent pre-implementation review returned **APPROVE WITH CONDITIONS**
with zero blockers, zero major findings and two minor findings. The maintainer
accepted the disposition and both conditions. The crossed precedence cases and
exact offset specimens below resolve the planning findings. Their RED/GREEN
execution is part of implementation qualification.

#### TDD increments

Capture RED on the missing behavior, then GREEN on the verified execution path.
Record pre-existing passing cases as baseline evidence. Land lowering and its
independent final-image verification together, including the resource publisher.

1. **Admission, operand preflight and continuation.** Extend `evm/decoder.rs`,
   `compiler/symbolic.rs` and the RV64 opcode and verifier modules for `0x52`.
   Test the compact and offset-bearing decode, `0x52` inside PUSH data, first STOP,
   implicit EOF, trailing unsupported bytes after STOP and continued rejection of
   reachable RETURN and other unsupported opcodes. Verify deterministic
   occurrence-local labels and continuation into another MSTORE, ordinary opcode
   or normal publisher. Charge 3 unsigned before the depth-two guard and any
   operand read. The top word is the offset and the next word is the value. Test
   the following crossed cases with a malformed offset containing an upper-limb
   bit. At depths one and two, gas 2 reaches static OOG without an operand read
   or static debit. At depth one, gas 3 debits static gas and reaches underflow
   without an operand read. At depth two, gas 3 debits static gas and reaches the
   full-width rejection after the depth check. Include depth zero at gas 2 and 3.
   Observe the verified paths before publisher settlement to distinguish static
   OOG from range OOG. Check that every failure preserves `s1`, live operand
   slots, active words and prior memory, with no dynamic debit. Verify read and
   write dominance against final words and executed instruction paths. With
   depth two, reject a nonzero bit in each upper offset limb even when its low limb
   appears valid. Keep all four value limbs. Include maximal U256, low-limb
   `u64::MAX` and an end that would exceed U256. Check surviving stack prefixes,
   `s0`, native `sp` and `ra`. Only the success edge retreats `s1` by 64 bytes.
2. **Exact charging and ISA qualification.** Let `C(w)=3w+floor(w²/512)`.
   Starting from zero, telescoping expansion debits prove
   `C(w)+remaining <= initial_limit`. Let `W=97_184_015_231` be the last word
   count with `C(W) <= u64::MAX` and `T=32*W`. After upper-limb validation,
   check `offset <= T-32` before computing the exclusive end. Check rounded
   `w' = max(w, ceil(end/32))`. Reuse has zero expansion debit. Growth computes
   `C(w')-C(w)` inline using both halves of each unsigned square and floors each
   total separately. Verify the `(hi << 55) | (lo >> 9)` reconstruction, fit of
   both totals and their difference, unsigned sufficiency and equality. Use a
   test-side `u128` oracle independent of the emitter and verifier. Cover rounding,
   22 to 23 words, reuse, `2^32 ± 1`, `W ± 1`, gas around `2^63` and
   `u64::MAX`, exact and one-short budgets, and deterministic sampled counts.
   Assemble and execute `MUL`, `MULHU` and `SB` with locked asm-rs `0.2.0`
   and ferrum-rv v0.2.0 at `552f7f9ca0894bedaa683d220bb20a0ce3606c41`.
   Check words and results, including a high-bit operand to distinguish unsigned
   multiplication. In an actual verified image, seed an empty-memory frame for
   `w'=2^32`, offset `137_438_953_440`. Budgets `36_028_809_903_865_858`
   and `36_028_809_903_865_859` yield OOG and a typed capacity error respectively.
   This executes a nonzero high product half without writing at the large offset.
   At `T-32` the exclusive end is `T` and the range guard admits `W` words.
   Require OOG at `C(W)+2` and a `W`-word capacity request at `C(W)+3` and
   `u64::MAX`. At `T-31` the exclusive end would be `T+1`. With `u64::MAX`,
   require range OOG before forming the end or evaluating expansion or capacity.
3. **Capacity, active words and byte effects.** Bind `K=floor(B/32)` from the
   validated window to the verified image. Only the affordable edge checks
   `w' <= K`. Only its success edge debits the dynamic charge once or takes the
   verified zero-delta path, forms the physical address and writes memory. Verify
   32 increasing-address `SB` operations, with bytes from the four little-endian
   value limbs in big-endian order. Commit the monotone active word count at
   metadata `+0x38` on growth and retire both inputs. Exercise aligned and
   unaligned addresses, 31/32/33 byte edges, a 4 KiB page crossing, same-offset
   and both directions of overlap including zero overwrites, zero gaps and
   padding, fresh zeroing after a dirty frame, and exact fit and one-byte overrun
   in canonical and directed windows. Use 64- and 65-byte windows to show the
   effect of rounding down and reject a mismatched binding even at equal `K`.
   With two words active, a store at offset 33 with 5 or 6 gas at opcode entry
   must produce EVM OOG or a three-word capacity request respectively. Check
   both operands, earlier bytes and two active words at the boundary. At the
   resource boundary live gas is 3 and the dynamic debit has not occurred.
4. **Typed terminal route.** Extend `compiler/publisher.rs`, `VerifiedImage`,
   `rv64/guest.rs` and `orchestrator.rs`. Bind checked publisher roles and PCs
   alongside the bytes and window. Match the first stage's observed entry and
   require successful second-stage completion at pre-fetch `EXIT_PC`. The
   resource publisher's sole store writes `+0x30` with tag bit 63, reserved
   bits 62–37 clear and the request in bits 36–0. Status stays `RUNNING`.
   Before ordinary result decoding, validate the route, tag, status and
   `K < requested_words <= W`. EVM publishers leave the marker zero and keep
   their status-last and gas settlement rules. Use a typed `OrchestratorError`
   carrying requested and available words. The existing CLI error path must
   exit with failure and report that diagnostic without final stack or settled
   gas. Preserve the meaning of the legacy exceptional publisher count and
   include resource in the verified stop list and image-word budget. Test
   absent, stale and malformed markers, wrong roles and status, impossible
   counts, metadata read failures, wrong sentinel and executor fault or cutoff
   before the sentinel, including after a marker store. Execution failures take
   precedence over metadata. None of these failures yields a completed frame.
5. **Independent linked-image and bound qualification.** Work from the
   canonical decoded stream and validated ABI/window, independently of emitted
   fragment metadata. Verify every memory-fragment and publisher word, actual
   branch successors and fallthrough, guard dominance and polarity, scratch
   definitions at joins, exact addresses, byte and metadata writes, and terminal
   count dataflow. Preserve all legacy layout and transfer checks. Mutate final
   words across each category, including width checks, multiply operands or
   result halves, shifts, rounding, subtraction, equality, capacity constant,
   scratch liveness, value limb, store width and address, active-size writer,
   extra store, marker order, publisher target and sentinel jump. Include
   coherent mutations of bytes and their symbolic declarations. Require rejection
   for guard bypass, cycle, cross-fragment entry or wrong ADD/SUB leaf return.
   Derive the graph over physical PCs, resolving each per-occurrence arithmetic
   leaf to its own continuation. Use local conditional branches and verified
   far jumps where needed. Exercise branch reach, the largest admitted mixed
   layout and the first oversize layout. Check the 262,143-word reservation
   boundary directly if the fragment sizes skip it. Witness nonrepetition and
   exact body/publisher counts for
   mixed and repeated memory operations, both growth and reuse, normal, OOG,
   underflow and resource routes. Keep `N=image_bytes/4`, with stage two receiving
   `N-body_steps`. The publisher entry is counted only in stage two. The sentinel
   is excluded from both counts.
6. **Cancun differential and regression closure.** Use the existing direct
   frame harness and lockfile (`revm` `43.0.3`, `revm-interpreter` `43.0.2`).
   Compare identical bytecode, bottom-to-top initial stack, budget and fresh
   memory under Cancun. Use M03/M04 at 11/10 gas, M09/M10 and an 86/85-gas
   pair on M10 for the exact/one-short 22-to-23-word delta, M13–M15, M25 and M26.
   Run STOP/EOF adaptations of the
   store prefixes in M07/M08/M11/M12. Compare termination, settled remaining
   and gross gas, successful stack, active extent and exact bytes. Use a
   private test observation of verified guest memory before disposal to check
   bytes and active words. Compare post-store GAS with REVM and test funded and
   unfunded second-store growth over a populated prefix. Record raw REVM gas,
   PC, stack, memory and exception labels. Normalize exceptional gas to zero
   under the accepted settlement rule and assert Ferreth's preserved failure
   state directly. Qualify capacity stops and extreme arithmetic against the
   architectural predicates and exact oracle. The pinned REVM saturation at
   `2^32` words and host backing differences limit those differential cases.
   Keep the original 26 reference cases as regressions.

#### Acceptance

- Trace RF-041–RF-043 and RF-045–RF-048 to passing store, capacity, publication
  and bound regressions. Record fixtures, budgets, raw and settled observations,
  RED/GREEN results, limitations and tested revision in the handoff.
- Pass focused compiler and differential tests, frozen workspace regressions,
  formatting, strict Clippy, Wasm compiler-library build and documentation
  checks. Report native execution and target build evidence separately, including
  skipped tests and the existing process-level contiguous allocator limitation.
- Update ADR-001 and ADR-002 to record the implemented part of the accepted
  contract. Update the Cancun coverage matrix in the same increment. Preserve
  the 88-byte initializer, 48-byte prefix, fresh contiguous frames, bytecode-only
  public compilation, full `u64` entry budget and unchanged lockfile. Leave
  Checkpoint 3 gated. Any concrete blocker to an accepted invariant requires
  evidence and maintainer review before changing the contract.

The accepted increment includes lowering, host interpretation and independent
verification. Evidence covers the crossed preflight paths, exact range edges,
differential specimens and linked-image mutations.
[Qualification and remaining limits](../bitacora/2026/12-16.md#checkpoint-2-qualification)

### Checkpoint 3 implementation and qualification plan

**Status — Accepted at `ea50a3f9cef22eb0373e5559d0f65eaeab947c06`.**
The maintainer authorized implementation on
`78638830c5b2cba6793772496d2d2babaf92432c`. The scope followed the
[accepted Checkpoint 3 contract](../research/first-memory-architecture.md#checkpoint-3--verified-return-owned-extraction-and-public-reporting)
and ADRs [001](../adr/001-evm-guest-state-abi.md) and
[002](../adr/002-cancun-evm-gas-metering.md). Keep MSTORE lowering and
verification intact. Reuse the window binding, fresh backing, resource route,
and inline cost arithmetic pattern. Keep RETURN preflight local.

1. **Admission and empty RETURN.** Admit terminal `0xf3` in both execution
   decoders, preserving offsets, PUSH parsing, and reachable-unsupported
   diagnostics. Test the terminal cut and actual guest behavior separately.
   At zero static cost, check depth two before operand loads. Test all four
   length limbs before using offset. Empty RETURN retires both operands,
   leaves gas and active words unchanged, and publishes relative range
   `(0,0)` even with maximal U256 offset. Include zero gas, insufficient
   depth, a surviving stack prefix, and preceding writes.
2. **Nonempty range and charging.** Check both operands' upper limbs,
   `length <= T` and `offset <= T-length` before forming the end, with
   `T=32*97_184_015_231`. Round the end, take the maximum with active words,
   and check exact unsigned expansion affordability before rounded capacity.
   Use both square halves and independently floor each total. Equality
   succeeds. Only successful preflight debits expansion, commits growth and
   retires operands. Reuse costs zero. Exceptions settle gas and preserve
   failing operands and earlier memory effects. Affordable capacity failure
   follows the existing typed resource route without expansion debit.
   Test upper limbs, carry, the T boundary, word rounding, 22-to-23 words,
   the high product half, unsigned gas, and 64/65-byte window boundaries
   against independent exact integers.
3. **Publication, ownership and reporting.** Bind the distinct RETURN
   publisher to verified bytes and the two-stage stop list. STOP/EOF and
   RETURN publish reason 1 and 2 respectively, with exact relative range
   before normal status and sentinel transfer. Exceptions expose no success
   reason. Validate observed route, sentinel, metadata, gas, stack and
   checked active/usable and host representation bounds before allocation.
   Use fallible owned extraction via existing backend reads. Inject bounded
   allocation and partial read failures, and malformed publication, without
   exhausting host memory. Keep typed outcomes for extraction, metadata,
   resource and execution errors. Test ownership after executor disposal
   and public Rust and streamed CLI output including empty RETURN. Keep
   the CLI budget default and existing frame result conventions.
4. **Final image and bound.** Land lowering with independent final-image
   verification derived from decoded bytecode and the validated ABI/window.
   Check words, successors, guard order, register definitions, output
   dataflow, confinement, publisher stores, and terminal transfer. Mutate
   linked words including coherent declaration changes. Reject bypasses,
   cycles, cross-fragment entries and wrong leaf returns. Test branch reach,
   code reservation boundaries, distinct physical PCs across terminal
   paths, and exact split counts. Preserve the single image-word budget,
   charging the publisher entry in stage two and excluding the sentinel.

For every increment, capture a genuine semantic RED and its GREEN, with
baseline and diagnostic outcomes distinguished from admission failures. Use
locked Cancun direct frames (REVM 43.0.3, interpreter 43.0.2), comparing
reason, exact bytes, settled gas and stack from the same execution where
possible. Identify any separate observations and preserve raw diagnostic
evidence. Include M01/M02, M05–M08, M11/M12, M16–M26 and the existing
reference and MSTORE regressions. Use the architectural oracle for extreme
arithmetic and capacity cases beyond the comparable reference domain.

Acceptance requires traceable RF-041–RF-044 and RF-046–RF-048 regressions
and RF-045 boundary evidence. Run focused and frozen workspace tests,
formatting, strict Clippy, Wasm library compilation and rustdoc. Record
commands, RED/GREEN evidence, structural diffstat, fragment and publisher
sizes, API changes, lockfile comparison and limitations. Update ADRs, the
Cancun opcode matrix, CLI runbook and bitácora with the qualified scope.
Submit the candidate for maintainer acceptance.

The accepted increment adds the verified opcode, publication, owned
extraction and reporting described above. At Checkpoint 3 closure, the
next action was maintainer review of the Combined Qualification contract.
Checkpoint 4 subsequently closed the First Memory increment. ERC-20
conformance remains open.
[Implementation evidence](../bitacora/2026/12-16.md#checkpoint-3-qualification) ·
[Qualification limits](../bitacora/2026/12-16.md#qualification-limits)

### Checkpoint 4 Combined qualification plan

**Status — Accepted and closed on December 17, 2026, at
`1650dc0a7871ff82d9889f27699aabdd2828d664`.**

The maintainer approved the [Combined Qualification contract](../research/first-memory-architecture.md#checkpoint-4--combined-qualification)
with a focused integration and evidence-reconciliation scope on
`6908033d9a610712c632b7ee4a5a78b95c1bb9dd`. The three accepted checkpoints
carry forward their existing qualification evidence. The approved conditions
require distinguishing illegal out-of-image transfers from the verified
publisher-to-sentinel route, inspecting existing Linux arm64 CI before
additional platform work, and freezing an identifiable candidate before
independent review. Report newly discovered semantic or architectural gaps
to the maintainer before expanding scope.

- Exercise arithmetic results flowing directly into MSTORE and RETURN in
  a single image, with exact and one-short frame budgets and affordable
  growth beyond a small verified window. Compare the canonical cases
  with pinned direct Cancun REVM.
- Reuse the accepted memory, publication, arithmetic, mutation and
  reservation-boundary regressions. Add integrated mutations for illegal
  transfers and inspect the actual combined image's physical-PC graph,
  including all publisher roles and the remaining-budget handoff.
- Reconcile RF-041–RF-048 with the implemented passing regressions.
  Reuse Linux CI evidence from the production-identical starting
  revision, qualify the new integration tests on Darwin arm64, and
  retain the Wasm compiler-library check.
- Record focused and frozen workspace outcomes, formatting, strict Clippy,
  rustdoc, target coverage, lockfile and known limitations with the candidate.
  The maintainer accepts the existing process-level failure of contiguous
  1 GiB backing allocation within the current experimental scope.
  Large-output allocation behavior, downstream enum compatibility,
  redundant metadata reads, historical RED/GREEN gaps and otherwise
  deferred observations retain their prior dispositions.

The maintainer accepted the frozen candidate
`4f61ec02e3b14b9b5517c1bd0bffa80a76de1c45` following independent
**APPROVE** with zero findings. The three new regressions and the carried
evidence cover RF-041–RF-048, and the existing qualification limitations
and deferred observations retain their dispositions.

Native Linux arm64 CI run `50358498712` completed successfully for the
exact published SHA. The runner used Linux `aarch64`, Ubuntu 24.04.5,
Rust/Cargo/Rustfmt/Clippy/Rustdoc 1.98.1 and DTC 1.7.0. It recorded
`4f61ec02e3b14b9b5517c1bd0bffa80a76de1c45`, tree
`1a80a290ebbb5b1b4197b528047bac67186f6ba0`, and
Cargo.lock SHA-256
`af5d159ed8de9e8f663bb7fb2902f9244d5c2451d2c1ed047ffa33e9873d94db`.
The workspace reported 413 passed, 0 failed and 8 ignored across 45
targets; formatting and Clippy also passed, and lockfile diff checks
passed.

The maintainer authorized publication of the accepted candidate and
the documentation closure. The Word is closed within the accepted
experimental scope. First Memory and the Indexed Stack increment remain
closed within their existing scopes. Full FerrumToken conformance,
production readiness and subsequent opcode implementation remain
separately gated.
[Candidate evidence and reproduction](../bitacora/2026/12-17.md) ·
[Final acceptance](../bitacora/2026/12-17.md#final-maintainer-acceptance)

## MLOAD-only increment

Status — The maintainer authorized independent MLOAD implementation on
2026-12-19. Candidate `8308faad5c3231356b7b88d2a2304f5da44e89d0`
implements only opcode `0x51`; focused REVM/EELS
references, RED evidence, integration regressions, and exact final-image
verification are recorded in the [memory architecture research](../research/first-memory-architecture.md#mload-only-implementation-and-qualification).
The candidate passed the established Darwin arm64 qualification (424 passed,
0 failed, 8 ignored across 45 targets) plus strict Clippy, rustdoc, Wasm
compiler-library, formatting and whitespace checks. Adversarial review and
exact-SHA closure review APPROVED; all one medium and five low findings are
dispositioned in the research record. The maintainer accepted this exact
source SHA. Published at `6862810147d11f2b3a9cf0176df397d23944523d`;
native Linux arm64 workflow run `50528963082` passed for that exact tip.
The publication commit is documentation-only atop the accepted source commit.

### Scope and acceptance

- Preserve the accepted `MSTORE`/`RETURN` memory contract, 88-byte guest
  ABI, charge-first fault precedence, full `u64` gas domain, typed capacity
  route and physical-PC execution bound.
- Independently verify the 3-gas charge, depth and full-width offset guards,
  exact expansion formula, affordability-before-capacity ordering, 32
  bytewise reads and big-endian word replacement, active-word update, and
  all transfers. MLOAD uses no guest loop or ABI modification.
- Cover empty and zero-initialized memory, offsets 0/1/31/32/33, unaligned
  MSTORE/MLOAD round trips, exact/one-short gas, high/full-width offsets,
  prior-effect preservation, affordable capacity failure versus OOG, and
  composition with `RETURN`, `GAS` and existing word operations.
- The established workspace suite (424 passed, 0 failed, 8 ignored across 45
  targets), formatting, Clippy, rustdoc and Wasm compiler-library check pass
  on Darwin arm64. Independent closure review and maintainer acceptance are
  complete for source SHA `8308faad5c3231356b7b88d2a2304f5da44e89d0`.
  Published tip `6862810147d11f2b3a9cf0176df397d23944523d` passed native
  Linux arm64 qualification in run `50528963082`.

Frame Inputs (`CALLER`, `CALLVALUE`, `CALLDATASIZE`, `CALLDATALOAD`) and
all proposed metadata, memory-partition or public-API changes are explicitly
deferred and unauthorized. Dynamic control flow, copying, storage, logs,
hashing and transaction accounting remain outside this increment.
