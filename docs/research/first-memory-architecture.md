# The First Coin — Phase 2A memory architecture alternatives

Status and baseline — 2026-12-10. Independent architectural investigation,
pending maintainer decision. Cancun. Production baseline is Ferreth
`6dc45a02fa0da96f60af672a62150b0262c541d6`, tree
`049a597c1646f016379c9cc800537a41e0cd2bf4`, shared by local `main`
and local `origin/main`. The starting index was clean. The worktree
already included the roadmap edit, December 10 bitácora, and accepted Phase 1
report and test. Phase 2A is research only.

## Executive summary

Recommend a fixed, initially zero guest memory window, an explicit
frame-gas admission limit for memory-bearing images, inline guest
expansion charging, and guest publication of a return range. These choices
give a single canonical compiler/guest path and make every affordable range
fit in admitted frames. A fixed 32-byte store and a terminal range
publication permit a proof using the present RV64 image-word budget.
Host extraction remains a separately bounded linear operation.

The capacity policy is the main trade-off. An illustrative 100,000,000
frame-gas ceiling requires at most 7,216,224 active bytes, which fits in
an 8 MiB logical reservation. The existing `u64::MAX` budget can
mathematically fund 3,109,888,487,392 bytes, far beyond even the largest
available guest window. Keeping the full budget interface for memory
images is feasible with a typed resource failure on *affordable* accesses
outside the window, at the cost of wider arithmetic and a new boundary
outcome. Neither policy resolves allocation failure during construction of
the existing emulator's 1 GiB DRAM. Select the admitted profile, result
contract and allocation-failure expectations together.

## Research question

Which extension supports a straight-line Cancun `MSTORE`–`RETURN` frame
with exact output, successful stack and settled frame gas, guest ownership,
independently verified final RV64 bytes, and justified guest and host costs?
Success in Phase 2A means specifying credible alternatives, identifying
their evidence and architectural obligations, and exposing the decisions
that block acceptance. The slice begins with an empty memory per frame
and ends at the current sentinel.

## Hypotheses

Fresh zeroed backing should allow logical expansion with no guest clearing.
An inline range publisher should avoid repeated guest work. Explicit admission
may make capacity fitting provable with simpler arithmetic than a request-time
resource exit. These hypotheses depend on the pinned backend lifecycle,
all address calculations and the actual linked CFG.

## Methodology and evidence baseline

- Read the [December 9 bitácora and Blueprint handoff](../bitacora/2026-12-09.md),
  [December 10 bitácora](../bitacora/2026-12-10.md),
  [First Coin roadmap](../plans/the-first-coin.md), [Profile D research](the-first-coin.md),
  [Opcode Atlas](../opcodes-cancun.md), [ADR-001](../adr/001-evm-guest-state-abi.md)
  and [ADR-002](../adr/002-cancun-evm-gas-metering.md).
  The current baseline includes all PUSH widths. The Atlas classifies
  both `0x52` and `0xf3` as unimplemented. The maintainer reproduced
  rejection at byte 3 for `602a5f5260205ff3` with frame gas 16.
- Phase 1 accepted evidence consists of three direct Cancun REVM tests
  covering 26 fresh frames with a maximum active size of 736 bytes. The
  maintainer independently reproduced the tests, formatting, focused
  Clippy and diff checks. These observations establish the comparison
  target within their scope. Profile D's constructor and balance read
  crossed `MSTORE` before their first branch. Its frame-entry budgets
  were 908,254 and 978,568. The deployment returned the pinned 1,488-byte
  runtime. Those observations motivate the next slice and do not set a
  general frame or output limit. [Phase 1 vectors](first-memory-reference.md#results) ·
  [Test and harness](../../crates/ferreth-conformance/tests/first_memory_reference.rs) ·
  [Profile D result](../plans/the-first-coin.md#first-reference-result)
- The [lockfile](../../Cargo.lock) SHA-256 is
  `5d91d4bc0422ef1425c2d2538b904f927478642279ea82b0657f8ac4dfc76cdc`.
  It pins crates.io `asm-rs` 0.2.0 and `alloy-primitives` 1.7.3.
  REVM and its handler are 43.0.3, its interpreter and context interface
  43.0.2. The production executor is the Git build of `rvemu` 0.0.11,
  ferrum-rv tag `ferrum-rv-v0.1.1`, commit
  `193d7acc25321b19d45fc742c1884beea698db50`. The Cargo Git checkout
  matched that commit with no tracked changes. Source and integer checks
  ran on Darwin arm64 with rustc 1.98.1 (`48a229ceaefd4985c50990b14116b6d856af0985`),
  Cargo 1.98.1 and Python 3.9.6.
- Inspected the decoder, symbolic linker, final-image checks, publishers,
  orchestration, terminal reader and pinned assembler, executor and REVM
  source. Compared against Cancun execution-specification source for
  memory and return. Evaluated ranges and gas using exact integers
  without allocating candidate backings or exercising exhaustion.
  [Repository and dependency source navigation](#references-and-reproduction)

| Kind | Contract or observation |
|---|---|
| Cancun semantics | Byte-addressed initially zero memory, word-rounded growth, big-endian 32-byte MSTORE, exact output interval on RETURN, zero length ignoring offset, no trailing execution, exact cost delta, zero settled gas on exception. |
| REVM diagnostics | Post-step interpreter PC, raw gas and specific exception labels, post-pop exceptional stack, and accounted words that can advance ahead of physical growth. REVM STOP also represents implicit EOF in the accepted harness. |
| Current Ferreth invariants | Static debit first, failing operation preserves its input stack and earlier successful effects, guest settles gas, terminal status last, host accepts only verified sentinel completion and validated metadata. |
| Hypotheses and limits | Zero-on-fresh-frame can serve as the physical zeroing guarantee, the range publisher can preserve the image-word bound, and a chosen admission policy can guarantee fit. No current ABI for linear memory or returned bytes. |

EELS presents combined static and expansion charging for `MSTORE` after
stack pops. Ferreth's charge-first diagnostics follow ADR-002 and match the
relevant Phase 1 REVM precedence observations. The portable comparison is
terminal class, settled gas, successful stack and bytes. REVM's raw
diagnostics remain recorded. In particular, M04/M06 observed two gas
remaining before settlement and one accounted word with zero active bytes.
REVM updates its tracker before charging and resizes after charging.
[Phase 1 diagnostics](first-memory-reference.md#gas-and-memory-observations) ·
[Cancun MSTORE](https://ethereum.github.io/execution-specs/src/ethereum/forks/cancun/vm/instructions/memory.py.html#mstore) ·
[Cancun RETURN](https://ethereum.github.io/execution-specs/src/ethereum/forks/cancun/vm/instructions/system.py.html#return_)

## Results

### Frontier A — Memory ownership and capacity

ADR-001 reserves code/sentinel `[0x80000000,0x80100000)`, metadata
`[0x80100000,0x80101000)`, EVM stack
`[0x80101000,0x80109000)`, and native stack
`[0xbfff0000,0xc0000000)`. The contiguous unassigned interval
`[0x80109000,0xbfff0000)` is 1,072,590,848 bytes, word-aligned at
both ends. This is the largest window available without moving a
reservation and assumes no guards, additional output reservation, or
future input regions within it. This is logical isolation. The adapter
checks physical DRAM bounds and the pinned backend checks full-width
accesses, but neither enforces the EVM region, active extent or code and
metadata write protection by itself. [ADR-001 layout](../adr/001-evm-guest-state-abi.md#4-guest-state-and-memory-model) ·
[Layout constants](../../crates/ferreth-compiler/src/rv64/memory.rs) ·
[Adapter](../../crates/ferreth-compiler/src/rv64/executor/rvemu.rs) ·
[Pinned DRAM](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/dram.rs)

| Memory option | Ownership, lifecycle and over-capacity behavior |
|---|---|
| A. Fixed byte window, full budget interface | Keep a separate active word count. Map logical offset zero to a fixed base. Correctly meter a large range before deciding whether backing can serve it. Unaffordable requests are guest OOG. Affordable requests beyond capacity require a typed host resource outcome. Reserve and validate the full 32-byte span even when unaligned or overlapping an older store. |
| B. Growing or paged backing | The current constructor allocates a single zeroed Vec. The bus, DRAM access checks and adapter enforce a fixed address interval, and the executor trait has no map/grow operation or resumable memory-service boundary. Extending Vec length alone cannot extend guest addressability. A backend that transparently supplies zero-on-first-touch backing for a larger contiguous aperture could preserve guest addresses and count. An explicit grow protocol would require mapping permissions, continuation and trap semantics, quotas, teardown and typed allocation failure. Growth would follow guest range/charge preflight, with guest stack and active size committed only once backing is available. A software-paged guest would need guest page lookup, allocator and cross-page store/copy logic plus a backing pool that is itself bounded. |
| C. Gas-bounded fixed window | Same byte layout and word count as A. Admit an explicit budget domain for memory-bearing images before executor construction. A telescoping-cost proof makes every affordable successful range fit. Requests beyond the guaranteed extent can be classified as OOG by the guest after operand validation because they are mathematically unaffordable in the admitted domain. Keep a physical guard or an independently proved implication. A discrepancy within an admitted execution is a host/ABI invariant failure. Rejection of a frame budget at admission is a host policy outcome. |

The canonical orchestrator creates a fresh executor per run.
`Emulator::new_headless` on native and `Emulator::new` on Wasm lead to
a fresh bus/DRAM. `Dram::new` constructs a Vec initialized to zero,
and `initialize` replaces only the binary-length prefix. Setup writes
the sentinel, metadata and stack in separate regions. Therefore untouched
bytes in the proposed window start zero. If all writers stay within the
activated range and later growth is monotone, no instruction has written
future active bytes. Reusing an executor, sharing backing between frames,
or loading data into that window would require a fresh-zero guarantee
through clearing, remapping or an equivalent mechanism. A logical
reservation within current DRAM leaves the existing allocation size
at 1 GiB. The constructor uses infallible `vec!` allocation despite
the adapter's `Result` signature. Process-level OOM is a current
limitation even with a small active-memory cap.
[Frame setup](../../crates/ferreth-compiler/src/orchestrator.rs) ·
[Pinned emulator](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/emulator.rs) ·
[Pinned bus](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/bus.rs) ·
[Pinned DRAM](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/dram.rs)

All three approaches need full-width operand semantics, exact checked
end and round-up, and frame-local active size. A byte window naturally
supports `MLOAD` with inverse byte/limb conversion, `MSIZE` as
`32w`, and `MSTORE8` using the low byte. `MCOPY` must consider both
nonempty ranges for expansion and preserve overlapping copy semantics.
`CODECOPY` needs a separate code source and zero padding for bytes beyond
it, including when that overwrites existing memory. Fresh backing only
accounts for unwritten bytes. Paging adds page-crossing and isolation
obligations for each of these operations. Variable-length copies also
have their own dynamic charge and alter the budget argument if they repeat
guest PCs. [Cancun memory instructions](https://ethereum.github.io/execution-specs/src/ethereum/forks/cancun/vm/instructions/memory.py.html) ·
[Cancun system instructions](https://ethereum.github.io/execution-specs/src/ethereum/forks/cancun/vm/instructions/system.py.html) ·
[Roadmap, Memory through Genesis](../plans/the-first-coin.md#roadmap)

### Quantitative memory and gas analysis

For nonempty range `[o,o+n)`, use mathematical integers
`w' = max(w, ceil((o+n)/32))`. The debit is `C(w') - C(w)`
for `C(w) = 3w + floor(w²/512)`. For a current extent `w`
and gas `r` after the static debit, the maximum affordable target is
`W(C(w)+r)`, where `W(g)` is the largest integer with `C(W) <= g`.
Starting from zero with no credits or refunds increasing live frame
gas, accumulated expansion debits telescope to `C(w)`. Consequently
`C(w)+r <= G` for entry budget `G`. An earlier successful debit
stays paid, and future gas credits or preinitialization would require
rechecking the proof. [Cancun memory gas](https://ethereum.github.io/execution-specs/src/ethereum/forks/cancun/vm/gas.py.html#calculate_gas_extend_memory) ·
[ADR-002 gas contract](../adr/002-cancun-evm-gas-metering.md#execution-semantics)

Exact inversion uses `w² + 1536w <= 512(g+1)-1`. Equivalently
`W(g) = (isqrt(1536² + 2048(g+1)-4)-1536)//2`. Here `g` is
the budget available for expansion from zero, so small frame budgets
in the first table are upper bounds before PUSH and static costs. For
the accepted vectors M01 has 3 available at its first expansion, M03/M04
have 3/2 at MSTORE, M05/M06 have 3/2 at RETURN. M09 pays 66 for
22 words. M10 pays another 4 to grow to 23. [Phase 1 gas table](first-memory-reference.md#gas-and-memory-observations)

| Expansion gas available | Max words | Active bytes | Cost at max | Cost at next word |
|---:|---:|---:|---:|---:|
| 0 or 2 | 0 | 0 | 0 | 3 |
| 3 or 5 | 1 | 32 | 3 | 6 |
| 6, 7 or 8 | 2 | 64 | 6 | 9 |
| 10 or 11 | 3 | 96 | 9 | 12 |
| 15 or 16 | 5 | 160 | 15 | 18 |
| 30 | 10 | 320 | 30 | 33 |
| 66 or 69 | 22 | 704 | 66 | 70 |
| 70 | 23 | 736 | 70 | 73 |
| 100 | 32 | 1,024 | 98 | 101 |
| 1,000,000 | 21,872 | 699,904 | 999,960 | 1,000,048 |
| 30,000,000 | 123,169 | 3,941,408 | 29,999,590 | 30,000,074 |
| 100,000,000 | 225,507 | 7,216,224 | 99,999,581 | 100,000,465 |
| 1,000,000,000 | 714,774 | 22,872,768 | 999,999,538 | 1,000,002,334 |
| 18,446,744,073,709,551,615 | 97,184,015,231 | 3,109,888,487,392 | 18,446,744,073,620,873,785 | 18,446,744,074,000,498,848 |

For backing of `B` bytes the usable word count is `K=floor(B/32)`.
Filling it costs `C(K)`; the largest sufficient general gas ceiling
is `C(K+1)-1`. For example, a prepared `RETURN` with length 1
and offset `32K` needs word `K+1`. At `C(K+1)` expansion gas
this request is affordable and crosses the physical boundary by one
byte. PUSH preparation can be included separately, or a test can supply
the operands through the existing initial-stack entry point. These
budgets are analytical and make no network-limit assumption.

| Backing | Bytes | Words | Gas to fill | Last budget guaranteeing fit |
|---|---:|---:|---:|---:|
| One word | 32 | 1 | 3 | 5 |
| Two words | 64 | 2 | 6 | 8 |
| First quadratic increment | 736 | 23 | 70 | 72 |
| 4 KiB | 4,096 | 128 | 416 | 418 |
| 64 KiB | 65,536 | 2,048 | 14,336 | 14,346 |
| 1 MiB | 1,048,576 | 32,768 | 2,195,456 | 2,195,586 |
| 8 MiB | 8,388,608 | 262,144 | 135,004,160 | 135,005,186 |
| 32 MiB | 33,554,432 | 1,048,576 | 2,150,629,376 | 2,150,633,474 |
| 128 MiB | 134,217,728 | 4,194,304 | 34,372,321,280 | 34,372,337,666 |
| Entire unassigned window | 1,072,590,848 | 33,518,464 | 2,194,411,940,000 | 2,194,412,070,933 |

The last window's first unavailable word costs 2,194,412,070,934
gas from zero. Using the complete theoretical fit ceiling for a large
window would allow similarly large host output copies. Choose a resource
profile with an acceptable extraction ceiling as well as sufficient
address space. A smaller virtual reservation helps control possible
output and preserves room for future frame resources. Its effect on
emulator allocation remains zero under the pinned constructor.

At `u64::MAX`, `W < 2^37`, the largest affordable exclusive end is
below `2^42`, and the largest affordable word count has a 73-bit
square. Pinned `revm-context-interface` 43.0.2 computes
`len.saturating_mul(len)` in `u64` before division. That expression
diverges from exact Cancun math once `w >= 2^32`. Its range conversion
also uses host `usize`, and the interpreter uses saturating addition
for the range end. These source observations constrain oracle selection
for extreme analytic cases. The tables use the specified integer
formula, and no large REVM execution was performed.
[Locked formula source](https://docs.rs/crate/revm-context-interface/43.0.2/source/src/cfg/gas_params.rs) ·
[Locked expansion source](https://docs.rs/crate/revm-interpreter/43.0.2/source/src/interpreter/shared_memory.rs)

### Frontier B — Guest-authoritative dynamic metering

Recommended sequencing for both fixed-window variants:

1. At entry debit the static 3 for `MSTORE` using the existing unsigned
   charge-first guard. RETURN has static cost zero. Validate depth two
   before any operand loads. Read top offset and next value or length
   from live stack slots with no pointer change.
2. For RETURN test all four length limbs for zero. On zero take the
   successful empty path, canonicalize the output range to `(0,0)`,
   consume both operands, and preserve active size and remaining gas.
   Otherwise inspect every upper limb of each *used* offset/length before
   narrowing. The MSTORE value retains all 256 bits.
3. Use a proven affordable end bound. For cap `Gmax` use
   `T = 32*W(Gmax)`, and for the full-budget option use
   `T = 32*W(u64::MAX)`. After narrowing with checked upper limbs,
   require `n <= T` and `o <= T-n` before computing `end=o+n`.
   A failing range is semantically unaffordable by the telescoping
   invariant, including ranges whose mathematical sum exceeds U256.
   This guard also prevents `u64` wrap and justifies rounded size
   `(end>>5) + ((end&31)!=0)` or an explicitly proved safe
   `(end+31)>>5`. It governs the exclusive end, including for
   unaligned access. Host pointer conversion and base addition are
   downstream of the physical bound.
4. With `w'=max(w,ceil(end/32))`, no growth means an exact zero
   charge. Otherwise compute the difference of the two floored total
   costs, compare unsigned with live remaining after base charge, and
   accept equality. Under the bounded profile both totals and squares
   fit in 64 bits for the illustrative capacities. Under the full API,
   use a two-limb square. After shifting the product by nine, the
   guarded total fits in 64 bits by the exact `W(u64::MAX)` bound.
   Compare the resulting delta against remaining gas. If an alternative
   uses a looser range guard and allows larger totals, it must compare
   wide with `C(w)+remaining` before narrowing. For an affordable
   request, classify any oversized physical range before effect commits.
5. After preflight debit the dynamic charge once. For MSTORE write exactly
   32 increasing-address bytes in big-endian order, publish the new
   active size to live guest state and retire both operands. For RETURN
    commit growth and retirement, then transfer the validated range to
   its terminal publisher. A guest exception preserves the failing
   instruction's input stack and prior byte effects and publishes zero
   remaining gas through the existing exception discipline. An executor
   fault during writes or publication remains a host failure and yields
   no valid partial frame result. There is no rollback claim for the
   failed emulator instance.

A compact representation is one live word-count slot in metadata, with
capacity/base fixed by the image/profile. The live gas fields already
reside in metadata. Keeping total memory cost in a second slot could
remove one square on growth at the cost of an additional invariant;
recomputing both costs needs only one authoritative size. A host-side
oracle for actual dynamic gas would duplicate guest semantics. A combined
guest charge after preflight would need separate proof of static-charge
precedence, while duplicating the existing charging logic. Keep the
existing guard and share a semantic expansion definition across
emitters, independent verification and tests. Inline the emitted sequence
per occurrence initially. This shares the rule without introducing a
runtime dispatcher, shared mutable accounting framework, or helper ABI.
[Static guard emitter](../../crates/ferreth-compiler/src/rv64/opcodes/gas.rs) ·
[Independent charge check](../../crates/ferreth-compiler/src/rv64/verify.rs) ·
[ADR-002 charging and settlement](../adr/002-cancun-evm-gas-metering.md#execution-semantics)

The present generated subset is RV64I, with fixed 32-bit words. Pinned
`asm-rs` `riscv.rs` can encode `mul`, `mulhu`, `divu`,
`sb`, and `srli`. The pinned CPU implements them in `execute_general`.
Canonical verification and qualification would have to approve newly
emitted encodings. Division by 512 needs a logical shift, and
`3w` needs a shift and addition. One bounded-profile square can use
`mul` with a checked bound, or a fixed unrolled shift-and-add over the
proved bit width (18 bits for `W(100,000,000)`). The latter uses only
base instructions and costs more code and verification. Full-budget
arithmetic can use `mul`/`mulhu` and an exact cross-limb shift by
9 plus carry-aware addition. No reliance on `rev8`: the inspected
assembler has no such mnemonic and the pinned CPU's shift-immediate
decode has no matching case. Four aligned limb loads in reverse limb
order, logical shifts, and 32 byte stores express every byte explicitly,
including at arbitrary destination alignment.
[Current emitted subset](the-four-engines.md#phase-0--the-wound) ·
[Assembler source](https://docs.rs/crate/asm-rs/0.2.0/source/src/riscv.rs) ·
[Pinned CPU](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/cpu.rs)

Extend final-image verification from exact structural checks. Derive
the expected memory instruction and terminal kind from canonical
decoding/input, and expected caps/constants from the accepted profile
and ABI. Independently specify accepted instructions, register use,
metadata offsets, memory address derivations, guards and branch
destinations. Use exact encodings or equivalent decoded-instruction
predicates, with a separately checked arithmetic argument over the
guarded domain. Verify that depth checks dominate stack reads, full
range checks dominate narrowing/addressing, the dynamic debit dominates
all EVM mutations and every failure edge goes only to its intended
publisher or resource boundary. Check that big-endian extraction covers
each target byte once. Verify the full image and its transfers, including
absence of extra instructions, alternate paths bypassing guards,
unexpected instructions in output fields, or unauthorized stores.
Emitter annotations can locate sites. They provide no proof that the
encoded arithmetic, branch polarity or effect order is correct.
[Existing independent block and publisher verification](../../crates/ferreth-compiler/src/rv64/verify.rs) ·
[Existing composition and declaration checks](../../crates/ferreth-compiler/src/compiler/symbolic.rs)

ADR-002's unsigned sufficiency/equality, static charge-first rule,
failure stack preservation, exceptional settlement, original-limit
validation, gas publication, gas metric separation and single path
still apply. Its fixed-cost scope, all-budget contract for supported
opcodes, exact current fragment inventory and compatibility with the
image-word argument require an explicit extension or clarification.
Leaving the public gas parameter as `u64` alone does not define the
admitted domain. No new architecture decision is assumed here.
[ADR-002 execution, interfaces and exclusions](../adr/002-cancun-evm-gas-metering.md)

### Frontier C — Frame publication and return-byte ownership

| Publication option | Validation and lifetime | Cost and reason to choose |
|---|---|---|
| A. Publish offset and length | Guest supplies memory-relative range plus final active size and reason. Host validates before reading, copies once into owned bytes, and drops executor. Canonical empty range is `(0,0)`. | Fixed guest work. Host needs read access and kept-alive backing only through extraction. Appropriate when the entire frame ends before extraction. |
| B. Copy to a dedicated output region | Verify source inside active memory, destination inside reserved output capacity, and exact length before copy. Copy completes before status store and terminal jump. Host validates published reason/length and reads output region into owned bytes. | Gives a stable ABI base independent of backing and could help a future executor without a stable memory read view. Today it duplicates guest storage, adds length-dependent guest work and leaves host extraction. To serve all admitted outputs from a window of size `B`, the output region must hold the maximum permitted return length as well. A smaller output capacity creates its own resource failure. |

A borrow into emulator memory would require retaining the entire executor
with the result and exposing it through a durable pinned-memory interface.
The existing trait provides byte copying, and the orchestration drops
the executor after publication. The benefit of one avoided copy does
not justify retaining the 1 GiB backing for small results. A blind
ownership transfer of the DRAM allocation adds the same lifetime and
region-isolation concerns. [Executor contract](../../crates/ferreth-compiler/src/rv64/executor/mod.rs) ·
[Orchestrator lifetime](../../crates/ferreth-compiler/src/orchestrator.rs)

Successful completion reason and payload should be independent public
concepts. STOP and EOF can report one success reason, `Stop`, matching
the accepted reference, with a finer trace distinction deferred.
`Return` remains distinguishable even with an empty byte vector.
Guest exception reports a validated exception code and no data. Future
`Revert` needs its own terminal class with retained unused gas, optional
nonempty bytes using the same validated range, and separate rollback
policy. Presence or length of output cannot encode these classes.
[Termination specimens M18–M23](first-memory-reference.md#specimens-and-outcomes) ·
[Cancun REVERT](https://ethereum.github.io/execution-specs/src/ethereum/forks/cancun/vm/instructions/system.py.html#revert)

For range publication, keep the 48-byte prefix semantics and extend the
internal record with an explicit reason and the active-size and output
fields, subject to ABI approval. One proposal uses the live active count
as its final value once frozen by terminal execution. It can be
validated for range and contract consistency without duplicating it
unless a separate snapshot is useful. Initialize fields deterministically.
STOP/EOF and every exception explicitly publish empty range fields
with their own reason/code and ordinary final gas/stack state. RETURN
writes its canonical range/reason before the publisher sets status last
and jumps to `EXIT_PC`. The verifier binds the return predecessor's
validated values to the publisher's stores and checks all publisher
entry boundaries, permitted stores, reason encoding, gas/stack stores,
status-last order and sole terminal sentinel transfer, including rejection
of any body edge to the sentinel. For a dedicated copy it also verifies
copy completion and its source/destination access proof before status.

The host validates the actual sentinel report and status/code/reason
combination, gas, live stack pointers, bounded active words, and the
complete relative range with checked end, checked base addition,
capacity and `usize` conversion. Read nothing for empty payloads.
After validation reserve the output storage fallibly and read into an
owned, initialized buffer. A failed reserve or read returns a typed
host error, and any partial buffer is discarded. The current
`read_memory` calls the bus once per byte and reports access errors.
Terminal validation establishes consistency under the verified-image
and fresh-frame assumptions. It cannot prove runtime metering from
metadata alone. [Current metadata decoder and reader](../../crates/ferreth-compiler/src/rv64/guest.rs) ·
[Current publisher](../../crates/ferreth-compiler/src/compiler/publisher.rs) ·
[Adapter reads](../../crates/ferreth-compiler/src/rv64/executor/rvemu.rs)

`GuestResult` is the natural owner of bytes and the reason accessor,
alongside existing status, stack and gas. `OrchestratorResult` can
continue to carry it with the image and metrics. Its derived Clone,
Debug and Eq contracts merit review because a large payload adds linear
copy/format/compare work. The public bytecode signature can retain
`u64` and expose typed admission, validation and extraction errors
under `OrchestratorError`. Define how the CLI displays completion
reason and exact output bytes. A streamed hex rendering needs two
characters per byte and should avoid a second full hex allocation.
Current CLI reports a retrieved guest exception in a successful result
and host or compile errors with failure exit status. A new CLI default,
exit-policy change or public EOF distinction requires a decision.
[Public orchestration types](../../crates/ferreth-compiler/src/orchestrator.rs) ·
[CLI execute path](../../crates/ferreth-compiler/src/main.rs)

### Frontier D — Execution bounds

The current code reservation allows at most 1,048,572 executable bytes
or 262,143 four-byte words before the sentinel. The orchestrator uses
actual image words as the limit. It executes to a selected publisher
entry, then uses the remaining allowance to run that publisher. The
adapter checks for the stop PC before fetch and before the step limit,
and counts only successfully completed guest instructions. Current ADD
and SUB have one leaf per fragment occurrence. The return PC can be
numerically earlier than the leaf without revisiting any dynamic PC.
A proof must inspect the matched call and return, rather than requiring
all displacement signs to be positive. [Layout and code limit](../../crates/ferreth-compiler/src/rv64/memory.rs) ·
[Orchestrator budget](../../crates/ferreth-compiler/src/orchestrator.rs) ·
[Adapter exit loop](../../crates/ferreth-compiler/src/rv64/executor/rvemu.rs) ·
[Leaf-return verification](../../crates/ferreth-compiler/src/rv64/verify.rs)

For straight-line memory with inline arithmetic, skip paths, fixed byte
stores, no clearing and range publication, verify a finite acyclic graph
over encoded PCs, including fixed leaf return continuations and every
publisher entry. From each fragment exit permit only the next fragment
or a publisher, and prevent any path out of a publisher except through
its sentinel jump. Local conditional branches may skip work. They
cannot make a PC repeat. The total path length is consequently bounded
by the number of encoded words, including the publisher body and
excluding the sentinel. An independent longest-path calculation could
check the same argument without changing the runtime limit. Inline
bounded shift-and-add works here too, with larger encoded images.
Near the reservation boundary, account for body and publisher sizes and
relocation reach from actual encodings. The symbolic compiler's
projected-length check and independent final-image layout checks supply
existing starting points. [Composition](../../crates/ferreth-compiler/src/compiler/symbolic.rs) ·
[Final-image checks](../../crates/ferreth-compiler/src/rv64/verify.rs) ·
[Existing image capacity evidence](the-frontier.md)

A shared helper reached from multiple fragments can repeat its PCs, so
the image-word argument ceases to follow. Derive a bound by charging
verified helper path length at each reachable call site and proving its
return convention. For a loop over explicit zeroing or copying, derive
a count from the checked byte span and stride. A loop copying `s`
bytes per iteration has at most `ceil(L/s)` iterations given a checked
length `L`, with verified setup, tail and per-iteration path lengths.
For monotone zeroing, summed newly activated spans are at most final
active bytes, with per-op rounding and fixed setup accounted for if
using chunks. Counter initialization, progress, zero case and exit
tests must be checked in the final image. A backend that maps zero pages
behind an ordinary memory operation may keep guest PCs nonrepeating,
but page faults, callbacks or mapping work require their own accounting.
No arbitrary multiplier follows from these designs.

Encoded bytes govern admission. Executed RV64 instructions govern the
executor budget. Cancun gas measures frame work by the protocol cost
schedule. Backing capacity limits addressability. Host costs include the
existing 1 GiB DRAM allocation, setup, up to 1,024 live stack words read
at completion, and a separate output allocation and O(output length)
read. For the illustrative admitted profile, the maximum successful
payload bound is 7,216,224 bytes even if the logical reservation is
8 MiB. Actual RSS, allocation success and latency depend on the host.
Neither the RV64 instruction budget nor EVM gas reports host extraction
work. [Guest result reader](../../crates/ferreth-compiler/src/rv64/guest.rs) ·
[Executor address and length validation](../../crates/ferreth-compiler/src/rv64/executor/rvemu.rs)

### Coherent candidates and decision matrix

**1. Gas-bounded window, inline charging, range publication.** Admit
memory-bearing images over a published frame-gas domain with a proved
fit bound. Keep legacy admitted fixed-cost images on the same pipeline
with their current `u64` budget contract. Mark memory capability from
decoded reachable straight-line fragments and independently bind it to
the verified image so all entry points enforce the same rule. There is
no opcode execution in admission. Guest performs static charge, full
preflight, exact dynamic debit and mutation, and publishes the range.
Uses the extended metadata/result contract and a typed budget-admission
error. Requires independent narrow-arithmetic and nonrepeating-path
proof, terminal range validation and bounded extraction. Images without
memory still complete with an empty range. A later control-flow design
must revisit how the image's memory capability is certified.

**2. Full budget interface, fixed window, inline wide charging and
range publication.** Admit the full budget range. Guest uses the
global mathematical bound and widened cost comparison before deciding
capacity. On affordable overflow, take an independently verified
resource-stop route before changing stack, active size or bytes.
One compatible shape is a verified resource publisher that records
a typed host resource cause under a transport outcome distinct from
EVM terminal statuses, writes its marker last and jumps to the same
sentinel. The host validates this route and returns a typed error with
no frame result. The normal and guest-error paths share Candidate 1's
publication and bounds. Verification must prove affordability-before-
capacity precedence, exact wide arithmetic, correct classification and
non-repeating paths including the resource publisher. This candidate
offers more useful high-budget executions with small memory. It cannot
promise an EVM result for every gas-affordable program on current DRAM.

**3. Growing backing, inline wide charging and range publication.**
Use a backend exposing a larger zero-on-demand aperture, per-frame
ownership and typed mapping failures, with a guest-visible logical
count and the full-budget arithmetic from Candidate 2. If mapping
is transparently guaranteed for the activated range from the guest's
perspective, successful guest execution can use the same inline
sequences and no guest copy. If explicit host mapping is required
before commit, define a verified request/resume point, budget accounting
across the transition and failure without partial result. Lazy faults
on access may also occur during extraction and must remain typed host
failures. The ABI needs an aperture/availability contract and a
separate host-resource bound. This alternative is credible for a later
backend decision. Current executor construction, fixed bus and
address checks and absence of a mapping/failure-service interface make
it incompatible with the present boundary. A dedicated output buffer
could simplify exposing bytes from an opaque backing, with the extra
publication, capacity and copy-bound obligations described above.

| Decision factor | 1. Gas-bounded window | 2. Full budget, fixed window | 3. Growing backing |
|---|---|---|---|
| Affordable range guarantee | All admitted requests fit | May stop with typed resource failure | Depends on aperture and quota, plus successful mapping |
| Existing `u64` callers with memory images | Above-cap budgets rejected at entry | Accepted, subject to request-time resource outcomes | Accepted within backend resource policy |
| Guest arithmetic and effect checks | Narrow exact square with a proved bound | Wide exact square, checked precedence and extra boundary | Wide charge and mapping/commit contract |
| RV64 step bound for this slice | Image words, subject to final-image CFG proof | Same with verified resource terminal path | Same for transparent mapping with nonrepeating PCs, new argument for explicit services |
| Host resources | Fixed DRAM plus profile-bounded extraction | Fixed DRAM plus up to backing-sized extraction | Demand-backed DRAM and independently bounded extraction |
| Contract and implementation effort | Moderate ABI, ISA and profile change | Higher due to wide arithmetic and typed resource publisher | Highest, requires backend/interface and lifecycle work |
| Roadmap pressure | Adequate for bounded stateless creation experiments, revise profile with evidence | Flexible for large budgets with small memory, repeated resource policy at each memory consumer | Supports larger or sparse memory experiments, increases backend and proof burden before initial memory evidence |

## Findings

- **RF-045 — Exact cumulative charging yields a backing fit bound.**
  A fresh memory starts at `C(0)=0` and cumulative paid expansion is
  `C(w)`. The inequality `C(w)+remaining <= initial gas` proves
  a sufficient domain for all gas-affordable ranges. Phase 1 validates
  selected small deltas. The full-interface capacity counterexample is
  analytical. Regression needs admission boundaries, both sides of the
  capacity edge, and a case with affordable memory past physical capacity.
- **RF-046 — Fresh contiguous DRAM can implement logical zero expansion.**
  Pinned source establishes zero-filled construction and source-derived
  isolation of initialization writes. Given verified stores confined to
  current active bytes, unwritten newly active bytes need no guest clear.
  Regression needs two successive independent frames, unaligned and
  overlapping byte vectors and failed growth after earlier writes.
- **RF-047 — Range publication admits a nonrepeating guest path.**
  A fixed-size store, finite inline arithmetic and constant-size terminal
  descriptor can use nonrepeating PCs in this slice. This is a
  construction argument subject to linked-image proof. Regression needs
  independent image mutations, maximal admitted code layouts and split
  body/publisher count assertions. Output extraction needs its own
  range, allocation and read-failure evidence.
- **RF-048 — Reason, bytes and infrastructure failures require independent
  representation.** Phase 1 distinguishes empty RETURN and STOP despite
  the same payload. Affordable capacity failures and extraction failures
  originate in infrastructure or its policy. Future REVERT can carry
  bytes while preserving unused gas. Regression needs the terminal
  matrix and validated host failure paths.

## Conclusions and limitations

Recommend Candidate 1 with guest-published ranges for the first increment.
It gives the strongest resource claim inside a declared profile and
requires the smallest change to guest arithmetic and execution accounting.
The core semantic commitments are guest ownership of memory and gas,
byte-addressed active memory with fresh zero state, independently checked
preflight and publication, and typed host failures. Capacity, address
constant, narrow multiplication sequence, exact metadata offsets and
whether to cache total cost are choices that can be revised within those
commitments. Admission behavior and result reason are public contracts
and need deliberate compatibility decisions even if internally simple.

**Counterarguments.** Admission can reject a high-budget program whose
actual memory use would be tiny, including empty RETURN at enormous
offset. Candidate 2 would run it and preserves the current meaning of
the CLI's omitted `u64::MAX` budget. Candidate 1 consumes more image
words per occurrence than a shared helper and may reach the image-size
ceiling earlier. Its fresh-backing argument ties the initial scope to
one-frame lifecycle. It also leaves the existing 1 GiB allocation and
process-level OOM exposure in place. If the maintainer prioritizes
default API compatibility over guaranteed fit for admitted frames,
Candidate 2 is the stronger choice. If every affordable full-budget
operation must complete subject to ordinary host allocation success, a
backend/layout investigation is the next necessary decision.

The numerical fit and overflow arguments are exact integer analysis.
Instruction and lifecycle findings come from source inspection. No
new memory code, bound, large allocation experiment, runtime benchmark
or extended ISA conformance result exists. The Phase 1 reference ceiling
does not measure throughput, allocator behavior, boundary success
at MiB-scale or compatibility of a new image with the emulator.
Extreme theoretical gas vectors need a mathematical/specification
oracle because the locked REVM intermediate saturation changes the cost
expression outside the backing domain. Pin differential execution to
Cancun, identical initial stack/memory/input and frame budget, and
compare only admitted images and conditions with suitable reference
semantics.

## Implications for Ferreth

### Preliminary invariants and verification obligations

The table proposes how to establish each claim. The construction and
proof columns are obligations for a future accepted design.

| Invariant | Construction and runtime validation | Independent final-image check | Differential and boundary evidence | Future formal reasoning |
|---|---|---|---|---|
| Memory region isolation | Fixed disjoint interval, checked full span before base addition, backend physical checks | All permitted loads/stores use approved bases, widths and dominating checks, including metadata and stack | Offsets at word and region edges, malformed metadata, verify reserved regions inaccessible | Address-range preservation for every transition |
| Monotone logical extent | One word count initialized to zero and updated only after charge, validate result against capacity | Verify max/ceil and all active-size writers | M03–M12, M26, exact-end vs one byte across | Induction on `w`, prior effects and consumed gas |
| Zero initialization | Fresh zero DRAM, excluding setup writes and abandoned executors | Restrict writes to already paid, activated ranges and verify no future-range stores | M05, M08, M11, then cross-frame dirty-to-zero test | Induction on initialized, active and untouched ranges |
| Byte order and overlap | Reverse limb order and extract each byte, preserve bytes outside the 32-byte span | Check all 32 byte effects and exact addresses | M01, M07, M08, M11, M12 plus limb boundaries and opposite overlap directions | Byte mapping from U256 and memory update relation |
| Checked ranges | Check full width, empty return rule, safe carry/rounding and physical bounds | Verify branch polarity, dominance and exact constants | M23–M25, every upper limb, low-limb carry, cap and word edges | Bit-vector equivalence to natural-integer bounds |
| Exact dynamic debit | One unsigned compare/subtract after static charge, zero on reuse, equality succeeds | Check both floored totals, delta, check order and live gas store | M01–M10, M11/M26, next GAS and one-short growth | Telescoping invariant and exact square/shift equivalence |
| No effects on failed preflight or charge | Defer retirement and writes, settle guest gas to zero | Failure edges bypass effect block and reach correct publisher | M02, M04, M06, M13–M17, M24/25, growth failure over a populated prefix | State relation between opcode entry and exceptional publication |
| Valid terminal range and reason | Status last, validator before allocation/read, sentinel required and canonical empty fields | All publisher roles and legal predecessor role/range combinations | M01, M05, M11/12, M18–M23, corrupted reason/range/status/sentinel | Terminal record and single-publisher path correspondence |
| Guest vs host failure and bounded work | Typed admission, executor and extraction errors, no partial frame result, bounded read | Only semantic failure paths enter EVM exception publisher. Verify nonrepetition and resource exit if applicable | Failed allocation/read, instruction cutoff before sentinel and malformed ABI, plus cap-admission vs OOG | CFG path bound, fit theorem, extraction cost bound and provenance |

### Accepted specimens and additional evidence

All rows refer to the exact bytecode, budgets, conditions, output bytes
and diagnostic expectations in [Phase 1](first-memory-reference.md#results).
Their reference status is accepted. Ferreth differential regressions
and proposed invariants remain pending.

| IDs | Required comparison and Ferreth-specific follow-through |
|---|---|
| M01, M02 | Full sample returns 32 bytes of 42 at 16 gas. At 15 the failed PUSH0 settles gas and prior MSTORE effects stand. |
| M03, M04 | One-word store succeeds at equality. One-short case leaves both preflight input stack words and no activated bytes under the Ferreth contract. |
| M05, M06 | RETURN-only expansion supplies exact zeros, with the one-short case leaving current active bytes and stack unchanged up to terminal settlement. |
| M07, M08 | Reuse carries zero extra charge and last store wins. Unaligned store crosses the first word edge with exact gas and bytes. |
| M09, M10 | Verify 22 words then 23, with delta 4 at the first quadratic increment. |
| M11, M12, M26 | Nonuniform limb byte order, exact interior slice, overwrite overlap, earlier prefix alone at 64 active bytes and extended return at 96. |
| M13, M14, M15 | MSTORE static gas precedence, depth-zero/depth-one checks, preserved exceptional input stack. |
| M16, M17 | RETURN underflow with zero and one operand, including zero gas. |
| M18, M19, M20, M22 | Empty Return vs successful Stop/EOF, with successful stack and remaining gas preserved according to each vector. |
| M21 | RETURN control-flow cut, including admission of a valid prefix with an unsupported trailing opcode and no successor effects. |
| M23, M24, M25 | Full-width maximal offset ignored for empty output; nonempty RETURN and MSTORE settle OOG for unaffordable offset, with diagnostic stack checked against Ferreth's own invariant. |

Additional evidence required for the architectural decision and eventual
acceptance:

- Validate the proposed cap and extraction ceiling with a small resource
  envelope assessment covering native and Wasm targets, existing 1 GiB
  initialization and CLI output policy. Before implementation, use
  checked integer vectors for end `B` and `B+1`, where `B` is an
  approved test window. Pair `RETURN` length 1 and offset `B` at
  `C(B/32+1)-1` and `C(B/32+1)` expansion gas to distinguish exact
  OOG from a host budget gate or an affordable physical failure. Use
  small test windows or pure arithmetic and injected boundaries so the
  checks do not allocate the production upper limit. Use a test
  profile with cap equal to `C(B/32+1)-1` if isolating that exact
  distinction. Check an admitted zero-length RETURN at zero gas via an
  initialized two-word stack.
- Cover offsets and lengths with a bit in each upper limb, nonzero
  length with a zero low limb, `u64::MAX+1` range end via low-limb
  addition, and mathematical range exceeding U256. Check word
  boundaries 31/32/33, first quadratic step and extreme square
  boundaries separately with exact integers. In a fresh Cancun frame
  `602a5f525a00` with budget 14, expect GAS to push 1 and STOP to
  preserve it and the remaining gas of 1. For `602a5f52602b60015200`
  at 22 gas, expect settled OOG on the second store, active size 32,
  the original big-endian 42 intact, and failing input stack `[43, 1]`
  under the Ferreth contract. Budget 23 should succeed with two active
  words and an empty stack. These are derived expectations.
- Verify a nonempty RETURN ending exactly at active/capacity boundary,
  empty RETURN following writes, same-offset and reverse-direction
  overlap, and a fresh frame reading zeros where its predecessor
  wrote. Exercise exact STORE fit and one-byte overrun. Sample active
  size through appropriate instrumentation or validated metadata as
  agreed. Use expected original bytes as well as exposed slices.
- Independently mutate final-image guards, narrow/wide arithmetic,
  source limb order, store addresses, status order and terminal
  destinations. Cover forward branch range, longest paths and images
  just below and above code capacity. Inject malformed or stale
  descriptors, sentinel mismatch, wrong publisher reason, allocation
  failure and partial/failed backend read. Require typed errors and
  absence of a guest result. Qualify the additional ISA instructions
  through the pinned assembler and emulator on supported targets.
  These are proposed tests and acceptance evidence, with no Phase 2A
  implementation or execution implied.

### Required ADR and ABI decisions

- **ADR-001 extension.** Allocate a disjoint EVM memory region and define
  the active-size owner, zeroing/lifecycle contract, representation and
  addressing proof. Define reason, active size and range fields with
  stable encoding, publication ownership and ordering. Retain pre-fetch
  sentinel observation and decide whether and how a resource publisher
  uses it. Keep ABI meaning independent of backend-specific allocation
  and trap details.
- **ADR-002 extension.** Define static-first, full-width preflight,
  unchecked-operation exclusions, exact dynamic charge, commit order
  and exceptional settlement. Record the admission or request-time
  resource classification, allowed RV64 instructions and independently
  verified path bound. Keep frame gas, transaction gas, guest instruction
  counts and host work separate.
- **Compiler and API contracts.** Establish RETURN as a terminator in
  canonical detailed decoding and CLI presentation, analogous to STOP's
  trailing-code behavior. Audit all compile and execution callers and the
  meaning of termination instruction accessors when a second success
  route exists. Preserve bytecode-only compilation unless the selected
  profile requires a deliberate change. Specify how execution learns the
  image's memory admission requirement and how a caller discovers the
  limit, including the CLI's current omitted-budget `u64::MAX`.
  Choose result reason and byte ownership, typed host failures and
  whether process-level constructor OOM is an accepted limitation.
  [Canonical decoder](../../crates/ferreth-compiler/src/lib.rs) ·
  [Compiled program API](../../crates/ferreth-compiler/src/compiler.rs) ·
  [Orchestrator entry points](../../crates/ferreth-compiler/src/orchestrator.rs) ·
  [CLI](../../crates/ferreth-compiler/src/main.rs)

Defer backend growth, frame reuse, page management, shared dynamic helpers,
guest output copies and a generalized frame runtime. Also defer execution
of REVERT, rollback, bulk-copy loops and control-flow gas bounds until
their own scope is approved. The completion reason and byte contract can
accommodate later REVERT; state commit/rollback is a separate roadmap
gate. For CODECOPY and stateless creation, guest input/code bytes will
need isolation and a proof for copying and larger outputs. Transaction
code deposit and runtime installation remain later layers.
[Roadmap](../plans/the-first-coin.md#roadmap)

## References and reproduction

The local primary source entry points are the [canonical decoder](../../crates/ferreth-compiler/src/lib.rs),
[symbolic compiler](../../crates/ferreth-compiler/src/compiler/symbolic.rs),
[publisher](../../crates/ferreth-compiler/src/compiler/publisher.rs),
[verifier](../../crates/ferreth-compiler/src/rv64/verify.rs),
[executor adapter](../../crates/ferreth-compiler/src/rv64/executor/rvemu.rs),
[guest metadata and result reader](../../crates/ferreth-compiler/src/rv64/guest.rs)
and [orchestrator](../../crates/ferreth-compiler/src/orchestrator.rs).
The relevant existing tests include [layout/DRAM boundaries](../../crates/ferreth-compiler/tests/rv64_guest_memory.rs),
[guest results](../../crates/ferreth-compiler/tests/rv64_guest_result.rs),
[frame gas](../../crates/ferreth-compiler/tests/rv64_frame_gas.rs),
[final image](../../crates/ferreth-compiler/tests/rv64_final_image.rs),
and [verifier corruption tests](../../crates/ferreth-compiler/src/rv64/verify/tests.rs).
Use the revision in the lockfile to locate the Cargo Git checkout and
inspect `src/{emulator,bus,dram,cpu}.rs`. The crates.io `rvemu`
package shares the version number with the pinned Git backend and has
different DRAM boundary handling. Use the Git source for production
claims. The [Abyss report](aud008-abyss.md) records qualification of the
pinned boundary correction.

REVM source anchors in the locked package directories are
`revm-interpreter-43.0.2/src/instructions/{memory,control,macros}.rs`,
`src/{instructions,interpreter}.rs` and
`src/interpreter/shared_memory.rs`. The memory formula is in
`revm-context-interface-43.0.2/src/cfg/gas_params.rs` and the settlement
routine in `revm-handler-43.0.3/src/frame.rs`. The published Cancun EELS
pages above provide specification corroboration. The attempts to open
raw EELS at the prior December 9 pin did not resolve through the web
tool. This review does not claim a new pinned EELS run. Reproduce Phase 1
with its [recorded commands](first-memory-reference.md#references-and-reproduction).

Phase 2A verification executed the embedded reproducer and independently
checked all 14 gas rows and 10 capacity rows by integer bisection.
The specimen map covers M01–M26. Local links, anchors and whitespace
were checked in the report and handoffs. The reference test and report
matched their starting file hashes. Runtime tests were outside the
documentation-only review.

The following pure integer check generates the boundary and capacity
rows and verifies the inversion's adjacent costs. It ran in Phase 2A
with Python 3.9.6 and requires only its standard library.

```sh
python3 - <<'PY'
from math import isqrt

def cost(words):
    return 3 * words + words * words // 512

budgets = (0, 2, 3, 5, 6, 7, 8, 10, 11, 15, 16, 30, 66, 69, 70, 100,
           10**6, 30 * 10**6, 10**8, 10**9, 2**64 - 1)
for gas in budgets:
    words = (isqrt(1536**2 + 2048 * (gas + 1) - 4) - 1536) // 2
    assert cost(words) <= gas < cost(words + 1)
    print(gas, words, 32 * words, cost(words), cost(words + 1))

capacities = (32, 64, 736, 4096, 65536, 1048576, 8388608, 33554432,
              134217728, 0xbfff0000 - 0x80109000)
for size in capacities:
    words = size // 32
    print(size, words, cost(words), cost(words + 1) - 1)
PY
```

## Maintainer decision brief

1. Accept Candidate 1's up-front admission contract and select a backing,
   a budget ceiling and a matching extraction limit, or prefer Candidate
   2 with an affordable-capacity host failure. The 8 MiB / 100 million
   pairing illustrates the trade-off and remains open.
2. Decide whether memory-bearing CLI executions require an explicit
   budget or use a documented profile default. Confirm how all execution
   entry points expose admission errors while fixed-cost images retain
   their current gas domain.
3. Accept or revise the guest active-size and return-range ABI, terminal
   success reason, host ownership of output, and the policy that
   exceptional preflight keeps the failing opcode's input stack and
   earlier writes. Decide whether EOF merits a public distinction from
   STOP and how to represent future REVERT.
4. Decide whether to qualify the minimal RV64M addition for exact square
   or require a fixed base-ISA sequence. Accept or revise the independent
   final-image arithmetic, control-flow and publication obligations.
   Retain the image-word bound only if the eventual linked-image proof
   covers all paths through the selected publisher.
5. Decide whether existing process-level DRAM allocation behavior is
   acceptable for the first increment. If fallible initialization,
   cross-target memory viability or a larger supported aperture is
   required, investigate that backend boundary before approving a
   design. Approve the additional arithmetic, image and host fault
   evidence needed for the chosen profile.

Phase 2A ends at this review. All design recommendations and proposed
verification obligations remain pending explicit maintainer disposition.
