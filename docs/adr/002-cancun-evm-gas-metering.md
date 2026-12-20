# ADR-002: Cancun EVM Gas Metering

- **Status** — Accepted and implemented. Ferreth v0.2.0 extends the original seven-opcode Cancun subset to include PUSH32. [Giant Word implementation](../plans/giant-word.md#implementation-checkpoint)
- **Maintainer approval date** — 2026-11-23.
- **Originally proposed** — 2026-11-17. Reconciled against v0.1.0 and the subsequent reference experiment.
- **Decision** — Apply guest-authoritative Cancun frame metering. The original fixed-cost decision is extended by the First Coin MSTORE and RETURN contracts below.

## Context and evidence

[Accepted ADR-001](001-evm-guest-state-abi.md) establishes a single autonomous guest image, ascending four-limb little-endian U256 words, 1,024 stack slots, base s0 and next-free s1, a 24-byte terminal prefix and pre-fetch sentinel termination. The original proposal described patchable bodies. At v0.1.0 production uses symbolic fragments, one assembly pass and independent final-image checks. The original frame-oracle prerequisite has experimental evidence. See the [readiness assessment](../research/adr-002-readiness.md), [37-vector corpus](../research/adr-002-reference-corpus.md) and [incremental implementation plan](../research/adr-002-tdd.md). This decision extends ADR-001.

## Execution semantics

The caller supplies a u64 frame budget. For each executed opcode, compare remaining gas with its cost as unsigned. On insufficiency enter OOG before any stack effect. Otherwise debit exactly once, then validate the stack before operand writes, pointer changes or arithmetic calls. Equality permits execution. Each successor sees the previous debit. On any guest exception preserve the failing operation's input stack and earlier successful effects, and settle remaining gas to zero.

| Operation | Cost | Operation after charge |
|---|---:|---|
| STOP | 0 | Complete normally, including with zero remaining. Ignore trailing bytecode. Empty and implicit EOF also complete without charge. |
| PUSH0 | 2 | Check capacity and push a zero word. The instruction has no immediate bytes. |
| PUSH1–PUSH32 | 3 | Check capacity and push the big-endian immediate. Append zero bytes on the right if EOF truncates the immediate. |
| POP | 2 | Require one word and retire it. |
| DUP1–DUP16 | 3 | Require depth at least n and one free slot, then append the nth word from the top. |
| SWAP1–SWAP16 | 3 | Require depth at least n+1, exchange the top and (n+1)th words, preserve height. |
| ADD | 3 | Require two words, replace them with their sum modulo 2^256. |
| SUB | 3 | Require two words, replace them with top minus next modulo 2^256. |
| LT, GT, SLT, EQ, AND, OR | 3 | Require depth two, replace the operands with the comparison (canonical 0 or 1) or bitwise result. Top operand is first. SLT is signed over 256 bits. |
| SHL, SHR | 3 | Require depth two, shift the next word by the full-width top count. SHL truncates to 256 bits. SHR zero-fills. Counts of 256 or greater yield zero. |
| ISZERO, NOT | 3 | Require depth one, replace the top word with the zero predicate or 256-bit complement. |
| GAS | 2 | Check capacity and push post-charge remaining gas in the low limb with three zero upper limbs. |
| CALLER | 2 | Check capacity and push the host-initialized 20-byte frame caller zero-extended to 256 bits (independent of `tx.origin`). |
| CALLVALUE | 2 | Check capacity and push the host-initialized 256-bit frame call value. |
| CALLDATALOAD | 3 | Require depth one (admissible at full depth 1,024), replace top offset in place with the big-endian 32-byte calldata word right-zero-padded past `calldata_len` (zero when full-width U256 offset `>= calldata_len`). Does not expand EVM memory. |
| CALLDATASIZE | 2 | Check capacity and push the host-initialized `u64` calldata byte length in the low limb with three zero upper limbs. Does not expand EVM memory. |

Portable tests require terminal class, exact settled remaining and gross used, and exact successful stack. Charge-first diagnostic precedence is a Ferreth contract. EELS pops before charging POP, ADD and SUB. REVM charges before dispatch. Terminal PCs, raw exception names and exceptional stacks remain diagnostic across engines. V22's settled REVM value is source-derived. See [observations and normalization](../research/adr-002-reference-corpus.md).

The maintainer approved the indexed DUP contract on 2026-12-17. All sixteen
indices charge 3 before depth and capacity validation. The pinned REVM
43.0.3 interpreter 43.0.2 reports `StackOverflow` for both paid DUP depth
and capacity failures. Ferreth publishes underflow code 2 for insufficient
depth and overflow code 1 for capacity, consistent with the pinned EELS
cross-check. Underfunded paths use code 3 before stack validation. Compare
exceptional termination and zero settled gas while retaining raw reference
diagnostics. The parameterized DUP implementation was accepted on 2026-12-17 at
`6e2b68106268f354d4b1484f4b4b479b405d6fba` following independent APPROVE with zero findings.

All sixteen SWAP indices likewise charge 3 before validating depth.
Paid insufficient depth publishes underflow code 2, including SWAP16
with only 16 words. The reference matrix observes raw REVM
`StackUnderflow` in these cases. Budgets below 3 publish OOG code 3
at every valid depth. Full-depth SWAP is admissible after charging;
there is no capacity debit or overflow route. The maintainer accepted SWAP
on 2026-12-17 at `2bc71bf062fc12458e50bc5c7db3c6c1bc46b808` following
independent APPROVE. Combined qualification was accepted at
`66a3594457036b129204dc9db30a780ff87eb0f7` after independent APPROVE
with zero new findings. [Indexed stack plan and diagnostic contract](../plans/the-first-coin.md#reference-diagnostics-and-normalization)

The December 18 comparison, bitwise and shift implementations use the
existing static charge emitter and publishers. On budgets below 3, OOG precedes underflow.
On a paid depth failure, publish underflow; successful operands consume
exactly 3 gas without a capacity check. The direct REVM matrix agrees on
termination, settled gas and successful stack. Pinned EELS pops before
charging these operations, so its raw error label and exceptional stack
remain diagnostic. The maintainer accepted comparison/bitwise at `ab87483`
and repaired SHL/SHR at `de8dd93` following independent APPROVE. Combined
qualification awaits independent review.
[Qualification](../bitacora/2026/12-18.md#comparison-and-bitwise-qualification) ·
[Shift acceptance](../bitacora/2026/12-18.md#checkpoint-3-acceptance-and-combined-authorization)

## Guest state and publication

Extend the existing allocation at 0x80100000 in place. All six fields are little-endian aligned u64 words. Total encoded length is 48 bytes. The first three offsets and status values are ADR-001 contracts. ADR-002 defines the gas fields and OOG code.

| Offset | Field | Initialization and ownership | Terminal meaning and validation |
|---|---|---|---|
| 0 | status | Host writes RUNNING (0). Guest writes terminal status last. | NORMAL (1) or GUEST_EXCEPTION (2), accepted after executor observes EXIT_PC. Reject RUNNING and unknown values. |
| 8 | exception | Host initializes zero. Selected guest publisher writes its code. | Normal requires 0. Exception requires overflow 1, underflow 2 or OOG 3. |
| 16 | final s1 | Host uses existing RUNNING initialization. Publisher writes live s1. | Validate range, alignment, depth, live pointer and base as today. |
| 24 | input limit | Host writes caller budget once. Guest reads only. | Must equal host's original budget. |
| 32 | live remaining | Host writes input limit. Generated guest debits on successful checks. Exceptional publisher sets zero. | At terminal, must equal published remaining and be within input limit. |
| 40 | published remaining | Host initializes zero as an incomplete result. Publisher explicitly stores live remaining for success or zero for exception. | Require equality with live gas and zero on exception. Status-last, executor boundary and verified store establish validity even when zero is legitimate. |

Publish final s1, code and gas before terminal status, then jump to the existing sentinel. The host reads the record after successful executor completion and derives gross used by checked subtraction of terminal remaining from the original input. Return validated limit, remaining and gross used through GuestResult accessors. Malformed metadata, emulator faults and instruction-limit errors follow host error paths. No valid gas value doubles as an unpublished marker.

## Execution and compiler interfaces

The canonical public bytecode entry point is `execute_guest_evm_bytecode(bytecode: &[u8], gas_limit: u64)`, returning `Result<OrchestratorResult, OrchestratorError>`. It replaces the historical one-argument signature. The CLI resolves an omitted budget to `u64::MAX` before calling it and passes explicit budgets through, including zero. Isolated guest APIs delegate to the same internal stack-and-budget execution implementation. All callers share opcode admission, compilation, generated bodies, execution and publication. The gas accounting contract in the table above is mandatory for all callers and budgets. `compile_evm_bytecode` takes bytecode alone. Exact guest instruction counts, image bytes and maximum source lengths can change with instrumentation. Standalone arithmetic-core measurement keeps its current scope.

Use a shared Rust emission routine to insert inline RV64 checks at each positive-cost symbolic fragment entry. Load, compare unsigned, and subtract only on sufficiency. Derive metadata addresses from s0 as publishers already do. Scratch t0–t2 may be clobbered before operand setup. Preserve `s0` and native `sp`, and change `s1` only for a successful stack operation. Keep no live gas in a caller-saved register across a leaf call. Share the ADD/SUB wrapper and preserve the arithmetic leaf bytes. The wrapper writes `ra` as the leaf link register with `jal ra, leaf`. The leaf returns through `ra` to the wrapper's stack-pointer update. The selected publisher terminates the frame by jumping to the pre-fetch `EXIT_PC` sentinel after publishing the terminal record, as defined by ADR-001. Zero-cost STOP needs only its existing normal transfer.

Declare a fragment-local conditional transfer and symbolic JAL to a shared OOG publisher, with occurrence-specific local labels. Register OOG in publisher inventory, boundaries and instruction accounting. Update word indices for existing transfers including arithmetic call/return. Extend independent fixed-layout verification for metered guards, expected successors, leaves, exact publisher stores, status-last and sentinel JALR. Include all reachable role combinations. Retain declaration verification and reject undeclared or misdirected transfers. Test long layouts with OOG beyond conditional-branch reach. The code reservation, assembler limits and host step bound still apply.

## Alternatives, limits and approval

Inline memory-backed charging avoids a new register reservation, guest helper ABI or per-opcode host callbacks. Basic-block aggregation and persistent register caching are deferred pending evidence. Gross used is derived, with no separate consumed counter. Future reversible state would have its own rollback rules. The original decision excluded transaction intrinsic gas, dynamic pricing, memory expansion, storage, refunds, external calls, other forks and backend integrations. RV64 instruction counts measure execution work independently of frame gas.

The maintainer approved the incremental TDD plan alongside this decision and
later accepted the implemented seven-opcode milestone after manual CLI
review and automated validation.
[Implementation acceptance](../bitacora/2026/11-26.md#final-maintainer-acceptance--adr-002)

## First Coin MSTORE metering

MSTORE charges a static 3 before checking depth two and reading the operands.
The top stack word is the offset and the next word is the value. All three
upper offset limbs must be zero. The guest checks `offset <= T-32`, where
`T=32*97_184_015_231`, before forming the exclusive byte end or rounding it.
Let `w` be the active words and `w'` the greater of `w` and the rounded end.
The exact expansion debit is `C(w')-C(w)` with `C(x)=3*x+floor(x*x/512)`.
Expansion charges telescope from zero, so `C(w)+live <= initial_limit`.
This proves the range guard for every `u64` entry budget. A failed range
guard is EVM OOG. The guest reuses active memory with zero expansion debit.
Growth uses inline unsigned `MUL` and `MULHU` and computes both floored totals.

Unsigned dynamic affordability admits equality and precedes the check against
the host-initialized runtime capacity (`available_memory_words` at metadata
offset `+0xa8`, introduced in Frame Inputs Increment 2). On success the guest
debits the dynamic charge and commits the store, growth and operand retirement.
Failed preflight preserves the input operands and prior memory and active words.
EVM exceptions settle gas to zero. An affordable capacity stop preserves
post-static live gas in the abandoned guest and returns a host error through
the resource publisher.
[Memory and resource ABI](001-evm-guest-state-abi.md#first-coin-mstore-and-resource-publication)

The independent verifier checks the linked preflight, arithmetic, runtime
capacity load (`ld t2, 168(t1)`), memory writes, publisher roles and transfers
from decoded bytecode without binding a fixed window into the image.
Verified physical PCs do not repeat, including along arithmetic leaf returns.
Both stages share the image-word budget with the publisher receiving only the
remaining steps. Frame gas, RV64 instruction counts and host errors are separate.
[Accepted Phase 2A disposition](../research/first-memory-architecture.md#final-phase-2a-disposition)


## First Coin RETURN metering

RETURN has zero static cost. Check depth two before loading the range
operands. The top word is the offset and the next is the length. If all
four length limbs are zero, ignore the offset, retire both operands and
complete with the empty descriptor. Gas and active words are preserved.

For nonempty output, require zero upper limbs for both operands. Check
`length <= T` and `offset <= T-length` before computing the exclusive end.
Use the same exact difference of floored memory totals as MSTORE, with a
zero-delta reuse path and unsigned affordability before rounded capacity.
Successful paid growth updates the active word count. Success retires
both operands and carries the relative range to the RETURN publisher.
Failed preflight preserves both operands and prior memory state. EVM
exceptions settle to zero. An affordable capacity stop has no expansion
debit and follows the typed resource route.

RETURN cuts execution decoding at its opcode boundary. The final-image
verifier checks the operand and charging sequence, all success/failure
edges, and publisher register and store dataflow. Both execution stages
share the image-word budget under physical-PC nonrepetition. Owned output
extraction occurs on the host after the sentinel.
[Return publication and extraction](001-evm-guest-state-abi.md#first-coin-return-publication-and-extraction)
