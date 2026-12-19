# The First Coin — Phase 2A memory architecture alternatives

Status and baseline — Phase 2A formally accepted on December 15, 2026.
Phase 2B remains unauthorized. The December 10 Cancun investigation used Ferreth
`6dc45a02fa0da96f60af672a62150b0262c541d6`, tree
`049a597c1646f016379c9cc800537a41e0cd2bf4`, shared by local `main`
and local `origin/main`. The starting index was clean. The worktree
already included the roadmap edit, December 10 bitácora, and accepted Phase 1
report and test. The maintainer accepted the complete architecture,
including the physical-PC nonrepetition proof and preservation of the
existing image-word budget. The memory lowering, ABI implementation and
qualification remain future work. [Final disposition](#final-phase-2a-disposition)

## Executive summary

Candidate 2 preserves the full `u64` frame-gas domain with a fixed,
initially zero guest memory window. The guest determines exact affordability
before comparing the rounded active extent with the window. An unaffordable
request is an EVM exception. An affordable request beyond capacity is a host
resource failure. The accepted transport combines the observed resource
publisher entry, a single publication word and successful sentinel
completion. The accepted layout uses the full unassigned DRAM interval
for EVM memory and an 88-byte metadata record.
[Maintainer disposition on gas admission](the-hollow.md#maintainer-disposition)

The maintainer accepted inline, acyclic charging with `MUL` and `MULHU`
as the two additional encodings to qualify, a zero-expansion reuse
path, a single active word count and an independent exact-integer oracle.
The maximum budget can mathematically fund 3,109,888,487,392 active bytes.
The existing aperture and 1 GiB DRAM construction are separate resource
constraints. RETURN publishes a byte range and the host extracts owned
bytes. Extraction is bounded by the validated range and host
representation limits, with distinct allocation and read failures.
The accepted image-word budget relies on physical-PC nonrepetition.
Phase 2B must verify that property on every new linked memory image.

## Research question

Which extension supports a straight-line Cancun `MSTORE`–`RETURN` frame
with exact output, successful stack and settled frame gas, guest ownership,
independently verified final RV64 bytes, and justified guest and host costs?
Success in Phase 2A means specifying credible alternatives, identifying
their evidence and architectural obligations, and exposing the decisions
that block acceptance. The slice begins with an empty memory per frame
and ends at the current sentinel.

## Hypotheses

The December 10 investigation started with these hypotheses.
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
- The December 10 lockfile SHA-256 was
  `5d91d4bc0422ef1425c2d2538b904f927478642279ea82b0657f8ac4dfc76cdc`.
  It pins crates.io `asm-rs` 0.2.0 and `alloy-primitives` 1.7.3.
  REVM and its handler are 43.0.3, its interpreter and context interface
  43.0.2. The investigation used the Git build of `rvemu` 0.0.11,
  ferrum-rv tag `ferrum-rv-v0.1.1`, commit
  `193d7acc25321b19d45fc742c1884beea698db50`. The Cargo Git checkout
  matched that commit with no tracked changes. Source and integer checks
  ran on Darwin arm64 with rustc 1.98.1 (`48a229ceaefd4985c50990b14116b6d856af0985`),
  Cargo 1.98.1 and Python 3.9.6.
- The December 15 leaf trace used Ferreth revision `504b383` and the
  adopted `ferrum-rv-v0.2.0` pin at
  `552f7f9ca0894bedaa683d220bb20a0ce3606c41`. The adopted
  [lockfile](../../Cargo.lock) continues to pin the same reference
  engine and assembler. [Adoption evidence](the-hollow.md#maintainer-acceptance-and-closure) ·
  [Leaf trace](#physical-pc-nonrepetition-in-the-existing-image)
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
bytes in the accepted window start zero. Verified writes stay within
the paid target extent, and successful growth commits that extent
before the next EVM instruction. Reusing an executor, sharing backing
between frames, or loading data into that window would require a
fresh-zero guarantee through clearing, remapping or an equivalent
mechanism. A logical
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
Filling it costs `C(K)`. The last budget that guarantees fit,
`C(K+1)-1`, describes the historical admission alternative and provides
an analytical boundary for Candidate 2. A prepared `RETURN` of length 1
at offset `32K` needs word `K+1`. At `C(K+1)` expansion gas from
empty memory, it is affordable and crosses the usable extent by one byte.
PUSH preparation can be included separately, or a test can supply the
operands through the existing initial-stack entry point. These budgets
are analytical and make no network-limit assumption.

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

The canonical window's first unavailable word costs 2,194,412,070,934
gas from zero. The window also bounds the largest possible return copy.
The accepted contract uses the validated range and host representation
limits for extraction. It adds no fixed extraction ceiling. A smaller
window remains configurable for directed tests and changes neither
the admitted budget domain nor the backend's DRAM reservation.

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

Candidate 2 uses the following guest preflight and commit order.

1. At entry debit the static 3 for `MSTORE` using the existing unsigned
   charge-first guard. RETURN has static cost zero. Validate depth two
   before any operand loads. Read top offset and next value or length
   from live stack slots with no pointer change.
2. For RETURN test all four length limbs for zero. On zero take the
   successful empty path, canonicalize the output range to `(0,0)`,
   consume both operands, and preserve active size and remaining gas.
   Otherwise inspect every upper limb of each *used* offset/length before
   narrowing. The MSTORE value retains all 256 bits.
3. Use the global affordable end bound `T = 32*W(u64::MAX)`.
   After narrowing with checked upper limbs,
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
   accept equality. Use a two-limb square. After shifting the product by
   nine, the guarded total fits in 64 bits by the exact `W(u64::MAX)`
   bound. For an affordable request, require `w' <= floor(B/32)` for
   backing size `B` before effect commits. This covers the entire
   rounded active extent. A partial trailing word is outside the usable
   extent. The physical base follows the alignment required by the
   emitted accesses.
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

The accepted metering design keeps the active word count as its sole
live memory accounting field. Growth recomputes both totals inline.
The reuse path has zero expansion charge. The arithmetic is acyclic
and the existing static charge guard remains separate. Execution uses
guest-calculated gas. Independent exact-integer arithmetic supplies
the verification oracle across the full `u64` frame-gas domain.
[Static guard emitter](../../crates/ferreth-compiler/src/rv64/opcodes/gas.rs) ·
[Independent charge check](../../crates/ferreth-compiler/src/rv64/verify.rs) ·
[ADR-002 charging and settlement](../adr/002-cancun-evm-gas-metering.md#execution-semantics)

The present generated subset is RV64I, with fixed 32-bit words. The review
accepts qualifying just the additional `MUL` and `MULHU` encodings for
this arithmetic. Pinned
`asm-rs` `riscv.rs` can encode `mul`, `mulhu`, `divu`,
`sb`, and `srli`. The pinned CPU implements them in `execute_general`.
The selected arithmetic uses `MULHU` and `MUL` to produce `hi:lo`,
then computes `(hi << 55) | (lo >> 9)` and adds `(w << 1) + w`.
The guarded cost bound makes the final addition exact. The review also
considered a fixed unrolled RV64I shift-and-add square. That alternative
preserves the base ISA with a larger block and more intermediate states
to verify. The December 10 assembler and CPU inspection found no
`rev8` support. Four aligned limb loads in reverse limb
order, logical shifts, and 32 byte stores express every byte explicitly,
including at arbitrary destination alignment.
[Current emitted subset](the-four-engines.md#phase-0--the-wound) ·
[Assembler source](https://docs.rs/crate/asm-rs/0.2.0/source/src/riscv.rs) ·
[Investigation CPU pin](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/cpu.rs)

The review checked Python register-operation models of both square
sequences against `3*w + w*w//512` on 4,105 counts. Those were 0, 1,
22, 23, `2^32-1`, `2^32`, `2^32+1`, `W-1`, `W`, and 4,096
counts from Python `Random(0).randrange(W+1)` with `W=W(u64::MAX)`.
Both models agreed. At `2^32` the exact total is
36,028,809,903,865,856, one above the pinned REVM saturated result.
Future oracle coverage must exercise guard, cost and unsigned
affordability boundaries across the full domain. The review evidence
is modeled arithmetic. Phase 1 remains the executed Cancun reference
evidence, and The Hollow's native multiply fixtures establish existing
instruction-level backend evidence. Ferreth's emitted memory sequence
and its final-image verifier still require qualification.
[Phase 1 limits](first-memory-reference.md#conclusions-and-limitations) ·
[Adopted backend evidence](the-hollow.md#maintainer-acceptance-and-closure)

Extend final-image verification from exact structural checks. Derive
the expected memory instruction and terminal kind from canonical
decoding/input, and expected caps/constants from the accepted profile
and ABI. Independently specify accepted instructions, register use,
metadata offsets, memory address derivations, guards and branch
destinations. Use exact encodings or equivalent decoded-instruction
predicates, with a separately checked arithmetic argument over the
guarded domain. Verify that depth checks dominate stack reads, full
range checks dominate narrowing/addressing, the dynamic debit or
verified zero-delta edge precedes memory effects and operand retirement
on nonempty success, and failure edges reach their designated publisher
or resource boundary. Check that big-endian extraction covers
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
The review decision preserves every `u64` entry budget and places
capacity classification at request time. The ADR extensions are
deliverables of separately authorized Phase 2B work.
[ADR-002 execution, interfaces and exclusions](../adr/002-cancun-evm-gas-metering.md)

### Request-time capacity and host resource failure

Candidate 2 classifies a nonempty request using the exact expansion delta
and the live gas after static charging. Only the affordable edge tests
the rounded target extent against the image's usable capacity.

With 64 bytes of capacity and two words already active, `MSTORE` at
offset 33 ends at 65 and needs three words. Its expansion debit is
`C(3)-C(2)=3`. Starting the opcode with 5 gas leaves 2 after the base
charge and takes the EVM OOG route. Starting with 6 leaves 3 and takes
the host resource route. In both cases the earlier bytes, two active
words and both input operands are preserved up to termination.

| Outcome | State at the boundary | Host interpretation |
|---|---|---|
| EVM exception | Static gas is debited if its guard succeeded. The failing instruction has no dynamic debit, memory writes, growth, stack retirement or return payload. The exception publisher settles gas to zero. Earlier guest effects are retained. | Validated EVM exceptional frame result. |
| Affordable capacity failure | Earlier guest effects and any static debit stand in the abandoned instance. The resource publisher records the cause before any dynamic debit, memory writes, growth, stack retirement or return descriptor. Live gas remains at its post-static value as internal state. | Typed host resource error with no completed frame result or EVM gas settlement. |
| Unexpected executor fault | The fault may occur during setup, preflight, effects or publication. A fault during effects may interrupt a sequence of stores. The instance is abandoned. | Executor error if reported by the backend. Completion, rollback and EVM gas settlement are unavailable. |

**Accepted transport.** Retain the verified resource publisher entry
address in compiled program metadata. The existing first execution stage
reports the publisher entry actually reached before its first fetch. The
second stage executes that publisher to the pre-fetch `EXIT_PC`
sentinel. Acceptance requires a successful report at that sentinel.
The existing execution reports supply both PCs.

The host initializes a single aligned little-endian `u64` resource
publication word to zero. The resource publisher's last store writes the
capacity tag in bit 63, clears reserved bits 62–37 and supplies the
requested rounded word count in bits 36–0. The tag and count are one
publication store at metadata offset `0x30`.
EVM status remains `RUNNING` on this route. EVM publishers leave the
resource word zero and retain their existing status-last discipline.

After sentinel completion, require the observed resource publisher role,
a supported tag with zero reserved bits, no completed EVM result, and
`available_words < requested_words <= W(u64::MAX)`. Derive available
words from the verified host configuration. Validate the resource route
before ordinary frame-result decoding or output reads. A missing marker,
unknown encoding, route/status mismatch or impossible count is a
publication-validation error. An executor fault or cutoff takes precedence
over any apparent record. A failed metadata read remains a distinct
read error. The resource word carries terminal diagnostics. The active
word count remains the sole live memory accounting field.

The public Rust entry point can retain
`Result<OrchestratorResult, OrchestratorError>`. A validated capacity
stop calls for a typed `OrchestratorError` variant with requested and
available words, while a guest exception remains a validated result and
an unexpected executor fault uses the existing executor error route.
Adding a public enum variant affects downstream exhaustive matches.
The CLI can surface the capacity error on stderr with a failure exit
and suppress final stack, output and settled-gas reporting for that
run. Today a validated EVM exception is printed through the result path
and the CLI exits successfully. The omitted-budget default remains
`u64::MAX` under Candidate 2.
[ADR-002 publication](../adr/002-cancun-evm-gas-metering.md#guest-state-and-publication) ·
[Current result reader](../../crates/ferreth-compiler/src/rv64/guest.rs) ·
[Two-stage execution](../../crates/ferreth-compiler/src/orchestrator.rs) ·
[CLI](../../crates/ferreth-compiler/src/main.rs)

The final-image verifier must derive the memory opcode and capacity from
canonical inputs and verify the linked instruction bytes and branch
targets. For a nonempty access, the full-width and depth checks must
precede their dependent reads, conversions and arithmetic. The verified
unsigned comparison must send insufficiency to OOG and equality to the
affordable path. The rounded capacity predicate is reachable only on
that affordable path. Its failure edge reaches only the resource
publisher. Its success edge and the dynamic charge or verified zero-delta
path precede every memory write, active-size update, stack retirement
and nonempty return descriptor.
The empty RETURN edge separately proves zero length and consumes operands
without a range check or dynamic debit. Check all predecessors, publisher
stores, marker-last order, sentinel transfers and nonrepetition. A
metadata consistency check at runtime complements this proof. The
verified branch and store sequence establishes how the record was reached.

### Frontier C — Frame publication and return-byte ownership

#### Accepted memory layout

Keep the existing code, metadata and stack reservations. Use the entire
currently unassigned interval for canonical EVM memory. Smaller test
windows keep the same base. The host configuration bound to the verified
image supplies the window size `B` and usable capacity
`K=floor(B/32)` words.

| Physical guest interval, end exclusive | Ownership |
|---|---|
| `[0x80000000,0x80100000)` | Existing generated code and exit slot. Entry is `0x80000000`, and `EXIT_PC` is `0x800ffffc`, observed before fetch. |
| `[0x80100000,0x80101000)` | Existing metadata page. The accepted record uses its first 88 bytes. |
| `[0x80101000,0x80109000)` | Existing 1,024-slot EVM operand stack. `s0` holds the base and `s1` the next-free pointer. |
| `[0x80109000,0x80109000+B)` | Linear memory window. For canonical execution, the exclusive end is `0xbfff0000`. Logical offset zero maps to the base. The usable extent is `32*K` bytes. |
| `[0x80109000+B,0xbfff0000)` | Unassigned tail for smaller test windows. |
| `[0xbfff0000,0xc0000000)` | Existing native RV64 stack reservation. |

The checked difference `0xbfff0000 - 0x80109000` gives 1,072,590,848
bytes, or 33,518,464 words. The current stack end, window start, window
end and native stack base match at their respective boundaries. The
canonical first and last accessible byte addresses are `0x80109000`
and `0xbffeffff`. A 32-byte MSTORE at offset `B-32` ends exactly at
`0xbfff0000`. These checks use the current source reservations and
adopted 1 GiB aperture, with no executed boundary claim for the new
memory instructions. The guest holds an aligned little-endian `u64` active word
count, initialized explicitly to zero on frame setup. After affordability
and rounded capacity pass, successful growth advances the count
monotonically. At completion, the frozen live count serves as the final
extent. The active byte interval is `[0,32*w)` relative to the window.
The available capacity is bound to the image and verified guest guards.
It has no guest publication slot. The memory verifier must enforce logical
isolation within the backend's broader DRAM aperture.
[Existing layout](../../crates/ferreth-compiler/src/rv64/memory.rs) ·
[Existing host initialization](../../crates/ferreth-compiler/src/rv64/guest.rs)

All fields below are aligned little-endian `u64` words relative to
`0x80100000`. Offsets through `0x28` are the existing ABI. The
accepted extension occupies offsets `0x30` through `0x50`.

| Offset | Field | Initialization and publication |
|---|---|---|
| `0x00` | EVM status | Host initializes `RUNNING=0`. A completed EVM publisher stores `NORMAL=1` or `GUEST_EXCEPTION=2` last. Resource termination preserves `RUNNING`. |
| `0x08` | Exception code | Host initializes zero. Existing EVM publishers write zero for normal completion or the existing exception code. |
| `0x10` | Final `s1` | Host initializes to the stack base. An EVM publisher writes the final stack pointer. |
| `0x18` | Initial gas limit | Host writes the caller's limit. Guest reads it. |
| `0x20` | Live remaining gas | Host initializes to the limit. Guest charges live gas and settles exceptions to zero. |
| `0x28` | Published remaining gas | Host initializes zero. An EVM publisher writes remaining gas on success or zero on exception. |
| `0x30` | Resource publication | Host initializes zero. The resource publisher writes its accepted tag and requested rounded count in one final store. |
| `0x38` | Active memory words | Host initializes zero. Guest updates on successful growth. The value freezes at termination. |
| `0x40` | Success reason | Host initializes zero. Value 1 denotes STOP/EOF and 2 denotes RETURN. Zero accompanies exceptions and resource stops. |
| `0x48` | Return offset in bytes | Host initializes zero. RETURN publishes an offset relative to the EVM memory base. Empty payloads use zero. |
| `0x50` | Return length in bytes | Host initializes zero. RETURN publishes the exact requested length. |

#### Zeroing and exact byte writes

The current canonical executor constructs fresh contiguous DRAM for each
run. The adopted backend zero-initializes the Vec and copies the image
into its prefix. Ferreth setup places code, the sentinel, metadata and
initial stack outside the accepted memory window. With verified stores
confined to their paid, activated spans, every unwritten byte remains
zero, including a gap below a distant write and the padding at the end
of a newly activated word. Growth can therefore update the count without
an explicit clearing loop. Executor reuse or preload into the window
would require a fresh zeroing argument.

EVM stack slots already contain four little-endian `u64` limbs,
least-significant limb first. Accepted MSTORE lowering reads the limbs
most-significant first and emits each limb's bytes most-significant
first, in increasing destination address order. Byte stores permit every
offset and preserve bytes outside the exact 32-byte span. A later
overlapping write replaces every byte in its own span, including zeros.
The verifier must establish all 32 byte values and destinations, plus
the isolation of metadata, stack, code and untouched EVM memory.

Starting from empty memory and assuming sufficient gas and capacity:

- MSTORE of the value with big-endian bytes `01 02 … 20` at offset 31
  writes those bytes at offsets 31–62 and activates 64 bytes. Offset
  30 and offset 63 read as zero. Its stack slot held `20 1f … 01`
  in increasing-address order under the existing limb representation.
- MSTORE of 42 at offset 33 writes 31 zero bytes followed by `2a` at
  offset 64. This overlaps the first store, preserves `01 02` at
  31–32 and activates 96 bytes. Offsets 65–95 remain zero.
  RETURN of offset 30 and length 6 would yield `00 01 02 00 00 00`.
  As a separate termination of the same prefix, RETURN of offset 95
  and length 2 would yield `00 00` and activate 128 bytes.

The adopted ferrum-rv v0.2.0 also has experimental sparse DRAM at the
same aperture. An absent 4 KiB page reads as zero and newly allocated
pages start zero. On a sufficiently large window, a store beginning
at logical offset 4095 crosses a page boundary with one byte in the
first page and 31 in the next. The EVM charge and active extent depend
on the requested byte end. Page materialization remains a backing
operation. A process abort on sparse page allocation failure is a
documented backend limitation, separate from the verified capacity
stop. Contiguous DRAM remains canonical. Ferreth owns frame gas, active
size and output semantics. ferrum-rv supplies ordinary RV64-addressed
storage and execution.
[Adopted DRAM implementation](https://github.com/josemariasosa/ferrum-rv/blob/552f7f9ca0894bedaa683d220bb20a0ce3606c41/src/dram.rs) ·
[The Hollow closure](the-hollow.md#maintainer-acceptance-and-closure) ·
[Phase 1 byte and gas evidence](first-memory-reference.md#findings)

#### Return range and extraction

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

Under the accepted layout, STOP/EOF publishes `(0,0)` with the Stop
reason. An exception publishes `(0,0)` with its existing exception
code and zero settled gas. RETURN publishes its range and Return reason
before the normal status store and sentinel transfer. With zero length,
the guest still validates stack depth and retires both operands. It
ignores the offset, including `2^256-1`, preserves gas and active size,
and publishes `(0,0)` with the Return reason. The verifier binds each
return predecessor's validated values to the publisher's stores and checks all publisher
entry boundaries, permitted stores, reason encoding, gas/stack stores,
status-last order and sole terminal sentinel transfer, including rejection
of any body edge to the sentinel. For a dedicated copy it also verifies
copy completion and its source/destination access proof before status.

After sentinel completion and resource-route handling, the host checks
the publisher and status/code/reason combination, gas and live stack
pointers. Check `w <= K`, compute active bytes with checked
multiplication, and require canonical `(0,0)` on empty payloads. For
nonempty RETURN check the complete relative range with checked end,
require that it lies within the active and usable extents, check physical
base addition and validate length against `usize` and the host byte
buffer's representation limits before allocating. Empty payloads require
no memory read. The validated range and host limits govern extraction.

The host reserves storage fallibly, initializes the buffer and copies the
exact bytes into an owned `Vec<u8>` while the executor is still alive.
After a successful copy the result owns the bytes independently of the
executor. Failed output allocation and failed byte reads are distinct
host extraction errors. Discard any partially filled buffer. The current
`read_memory` calls the bus once per byte and reports access errors.
The output allocation contract is separate from executor construction
and its existing DRAM allocation behavior.
Terminal validation establishes consistency under the verified-image
and fresh-frame assumptions. It cannot prove runtime metering from
metadata alone. [Current metadata decoder and reader](../../crates/ferreth-compiler/src/rv64/guest.rs) ·
[Current publisher](../../crates/ferreth-compiler/src/compiler/publisher.rs) ·
[Adapter reads](../../crates/ferreth-compiler/src/rv64/executor/rvemu.rs)

`GuestResult` owns the bytes and exposes a typed success reason
distinguishing STOP/EOF from RETURN, alongside existing status, stack and
gas. `OrchestratorResult` can
continue to carry it with the image and metrics. Its derived Clone,
Debug and Eq contracts merit review because a large payload adds linear
copy/format/compare work. The public bytecode signature can retain
`u64` and expose typed capacity, validation and extraction errors
under `OrchestratorError`. Define how the CLI displays completion
reason and exact output bytes. A streamed hex rendering needs two
characters per byte and should avoid a second full hex allocation.
Current CLI reports a retrieved guest exception in a successful result
and host or compile errors with failure exit status. Capacity diagnostic
format and output rendering details remain open.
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

#### Physical-PC nonrepetition in the existing image

ADD and SUB share a Rust emitter. Each decoded occurrence has a distinct
index and emits its own 34-word leaf after that occurrence's wrapper.
The fixed-layout verifier requires the call to land nine words into
the post-charge body, checks the complete leaf bytes, and binds its
return to that call's `PC+4` stack update. The declaration verifier
also checks the encoded transfer and the return anchor. A call into
another fragment's leaf fails the fixed-layout check. The decoder and
linker give ordinary continuations only the next fragment entry or
normal publication. The failure edges lead to publishers.
[Indexed lowering](../../crates/ferreth-compiler/src/compiler/symbolic.rs) ·
[Per-occurrence leaf emission](../../crates/ferreth-compiler/src/rv64/opcodes/arithmetic.rs) ·
[Independent image verifier](../../crates/ferreth-compiler/src/rv64/verify.rs)

The successful path through one arithmetic fragment executes the
charge and wrapper prefix, its private leaf, then the two as-yet
unexecuted wrapper instructions for stack update and continuation.
The leaf return goes backward in address but enters that unexecuted
suffix. The suffix then leaves the fragment. A failure exits through a
publisher. No path re-enters a completed fragment or enters another
fragment's private leaf. Thus each fragment's visited addresses are
distinct, different fragments occupy disjoint physical addresses, and
one terminal publisher executes once before the sentinel. This proves
physical-PC nonrepetition across the linked image. Acyclicity over
`(PC, return address)` alone would allow the same leaf address to be
visited under two different return addresses.

**Executed witness.** At compiler HEAD `504b383` with the adopted
ferrum-rv v0.2.0 pin, compiled and ran the two-byte programs below with
initial stack `[2,3,6]` bottom-to-top, budget 6 and implicit EOF.
For each image, the call edges were `0x80000034 -> 0x80000044` and
`0x80000100 -> 0x80000110`. The return edges were
`0x800000c8 -> 0x80000038` and `0x80000194 -> 0x80000104`.
The leaves occupied disjoint half-open intervals
`[0x80000044,0x800000cc)` and `[0x80000110,0x80000198)`.
The normal publisher was reached at `0x80000198`.

| EVM bytecode | Final stack | Image words | Body | Publisher | Distinct executed physical PCs |
|---|---:|---:|---:|---:|---:|
| `0101` | `[11]` | 131 | 98 | 9 | 107 |
| `0303` | `[1]` | 131 | 98 | 9 | 107 |
| `0103` | `[7]` | 131 | 98 | 9 | 107 |

The trace used the existing executor without backend instrumentation.
To reproduce, build the compiler library with
`cargo build --frozen -p ferreth-compiler --lib` and compile each
vector with `compile_evm_bytecode`. Initialize a fresh executor with
that image, the sentinel, budget and stack. For each current PC call
`execute_until` with one step and every other encoded word address
plus the sentinel as stops. Record the current address before each
step and assert that it is new, that the report counts one instruction,
and that the returned address is in the stop set. Record the publisher
entry separately and compare the counts and stack with
`execute_guest_evm_bytecode_with_initial_stack`. All eight tests in
`cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests::arithmetic`
passed, including the repeated-call and colliding-leaf tests. The
one-step traces are bounded witnesses. The disjoint-fragment argument
establishes the general bound for currently accepted images.

**Budget disposition.** Retain `image_bytes/4`. The current path
model already satisfies it. If a future image shares physical leaf
addresses, the verifier must instead count the instructions of each
reachable call at its verified continuation, for example by taking
the longest path in a call-expanded graph with one unit per executed
instruction. Such a graph counts visits rather than unique addresses.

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
read. Under Candidate 2 the usable backing extent bounds a successful
return range, subject to host representation and successful allocation.
There is no additional fixed extraction ceiling. Actual RSS, allocation
success and latency depend on the host.
Neither the RV64 instruction budget nor EVM gas reports host extraction
work. [Guest result reader](../../crates/ferreth-compiler/src/rv64/guest.rs) ·
[Executor address and length validation](../../crates/ferreth-compiler/src/rv64/executor/rvemu.rs)

### Coherent candidates and decision matrix

**1. Gas-bounded window, inline charging, range publication (historical alternative).** Admit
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
range publication (selected direction).** Admit the full
budget range. Apply the exact global bound and live gas comparison before
capacity. A gas-affordable request may still exceed the usable window.
The [accepted resource-stop route](#request-time-capacity-and-host-resource-failure)
terminates with a typed host error before the dynamic debit and
instruction effects. Include that route in the final-image path proof.

**3. Growing backing, inline wide charging and range publication (deferred alternative).**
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
  analytical. Regression needs full-domain affordability boundaries,
  both sides of the rounded capacity edge, and a case with affordable
  memory past usable capacity.
- **RF-046 — Fresh contiguous DRAM can implement logical zero expansion.**
  Pinned source establishes zero-filled construction and source-derived
  isolation of initialization writes. Given verified stores confined to
  the paid target extent, unwritten newly active bytes need no guest clear.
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

The December 10 investigation originally recommended Candidate 1 because
its admission ceiling guarantees backing fit and simplifies arithmetic.
The maintainer subsequently selected Candidate 2 so every `u64` budget,
including the CLI default, can reach execution. An empty RETURN with an
enormous offset illustrates why an entry ceiling can reject a frame with
minimal memory use. Candidate 2 distinguishes affordable requests beyond
the usable window from EVM OOG. The maintainer accepted the full
unassigned window, metadata and resource fields, range publication and
owned extraction. Contiguous DRAM remains canonical after The Hollow.
[December 15 handoff](../bitacora/2026-12-15.md#decisions-and-lessons)

The numerical fit and overflow arguments are exact integer analysis.
Source inspection and executed leaf traces support the existing image
bound. The memory lowering and verification are unimplemented. No linked
memory image, large allocation experiment, new runtime benchmark or
Ferreth memory arithmetic qualification exists.
The Phase 1 reference ceiling does not measure throughput, allocator
behavior, boundary success at MiB-scale or compatibility of a new image
with the emulator.
Extreme theoretical gas vectors need a mathematical/specification
oracle because the locked REVM intermediate saturation changes the cost
expression outside the backing domain. Pin differential execution to
Cancun, identical initial stack/memory/input and frame budget, and
compare images and conditions with suitable reference
semantics.

## Implications for Ferreth

### Final-image verification review

Extend the existing fixed-layout verifier for these fragments and
publishers. Independently derive expected opcode occurrences from the
canonical EVM decode, and derive ABI addresses, allowed registers and
capacity constants from the accepted layout and validated host
configuration. Inspect the assembled bytes for each instruction and
each successor. Use separate verifier-side word checks or decoded
instruction predicates for the new blocks, including ordinary
arithmetic and stores. Emitter declarations locate candidate sites.
The existing transfer declaration check and instruction-width checks
alone cannot establish the required dataflow or rule out an extra
ordinary store. Check the entire image through the last publisher and
bind the verified publisher inventory to the two-stage stop list.
[Current declaration and layout checks](../../crates/ferreth-compiler/src/rv64/verify.rs)

1. **Arithmetic and operand bounds.** Check the dominating depth guard
   and the exact operand slots. For nonempty requests, check every
   upper limb of each used range operand and the unsigned
   `n <= T`, `o <= T-n` guards before forming the end, where
   `T=32*W(u64::MAX)`. Verify ceiling and maximum with the current
   count. On growth, verify the exact `MULHU`/`MUL` inputs,
   distinct live product halves, shifts by 9 and 55, additions for
   `3*w`, and subtraction of the two individually floored totals.
   A supporting integer proof establishes the cost and delta fit
   under the guards. Independent integer vectors check the bound and
   bit-level calculation without reusing the lowering.
2. **Control flow and preflight.** Derive actual taken and fallthrough
   successors. Require MSTORE static charge before depth checking,
   then full-width preflight, unsigned affordability, rounded
   capacity and dynamic debit in that order. Equality takes the
   affordable path. The reuse edge carries a zero expansion debit. The
   empty RETURN edge requires two operands and all four length limbs
   zero before bypassing address arithmetic. Only success retires the
   operands. Preflight failure edges bypass instruction effects and
   reach their designated publishers.
3. **Registers and scratch state.** Require valid incoming `s0` and
   aligned `s1` in the EVM stack reservation. Keep `s0`, native
   `sp` and `ra` unchanged in memory fragments. Require exactly one
   64-byte retreat of `s1` on success and preserve it on failure.
   Check each scratch definition before use, all allowed clobbers,
   and the specific values handed to a terminal publisher. Values
   carried across a branch must be defined on every permitted
   predecessor. Ordinary continuations recover live EVM state from
   its ABI locations. Existing arithmetic leaves retain their verified
   per-occurrence call and return contract.
4. **Memory confinement and byte order.** Verify the exact full byte
   span and the paid rounded extent before forming the physical
   address. For MSTORE, check four aligned loads from the value slot
   and exactly 32 byte stores at `base+o+i`, for `i=0..31`.
   Store `i` takes the low byte after shifting limb
   `3-floor(i/8)` right by `8*(7-(i mod 8))`. Verify the store
   width, offsets and source values. Therefore overlap affects only
   bytes inside the later span. No memory opcode has an unchecked
   access to code, metadata or either stack.
5. **Active size and zeroing.** Combine host setup and verified
   transitions. Fresh, zeroed backing and disjoint setup writes
   establish the base case with `w=0`. At every opcode boundary,
   require `0 <= w <= K` and a monotone transition to
   `max(w,ceil(end/32))` on paid success. The store sequence may
   write into the paid target extent before committing the new count.
   Bound every write by that target and verify every active-size
   writer. Bytes beyond the committed extent and unwritten gaps
   remain zero by induction. Empty RETURN and failed preflight
   preserve the count. An interrupted executor supplies no completed
   frame result.
6. **Publishers and capacity binding.** Derive the publisher roles
   and legal incoming edges. Check exact stores, reason/status/code
   agreement, canonical empty ranges, and validated range or requested
   count dataflow. Resource publication keeps EVM status `RUNNING`
   and writes only the accepted tagged word. Verify each last marker
   store and the sole final transfer to the sentinel. Bind the
   expected base and `K` to the actual encoded checks and retain
   them with the verified image and publisher addresses. The host
   rejects inconsistent setup before execution and uses that same
   verified configuration for diagnostics and extraction. A smaller
   test window requires its own verified image/configuration pairing.
7. **Execution bound.** Build the reachable PC graph from the verified
   successors, resolving each existing leaf return to its unique
   continuation. Include normal, RETURN, EVM exception and resource
   publishers. Check acyclicity on executable addresses with the
   sentinel as a terminal boundary. An arithmetic return can target a
   lower numerical PC without forming a cycle. With `N=image_bytes/4`,
   each successful step visits a distinct image PC. The two stages
   share the same budget: the first stops before executing the
   publisher and the second receives `N-body_steps`. No sentinel
   instruction is counted. At the reservation limit, `N=262,143`.
   Host extraction is linear in validated output bytes and takes
   place outside the guest instruction budget.

### Preliminary invariants and verification obligations

The table records construction and proof obligations for implementing
and qualifying the accepted architecture.

| Invariant | Construction and runtime validation | Independent final-image check | Differential and boundary evidence | Future formal reasoning |
|---|---|---|---|---|
| Memory region isolation | Fixed disjoint interval, checked full span before base addition, backend physical checks | All permitted loads/stores use approved bases, widths and dominating checks, including metadata and stack | Offsets at word and region edges, malformed metadata, verify reserved regions inaccessible | Address-range preservation for every transition |
| Monotone logical extent | One word count initialized to zero and updated only after charge, validate result against capacity | Verify max/ceil and all active-size writers | M03–M12, M26, exact-end vs one byte across | Induction on `w`, prior effects and consumed gas |
| Zero initialization | Fresh zero DRAM, excluding setup writes and abandoned executors | Restrict writes to already paid, activated ranges and verify no future-range stores | M05, M08, M11, then cross-frame dirty-to-zero test | Induction on initialized, active and untouched ranges |
| Byte order and overlap | Reverse limb order and extract each byte, preserve bytes outside the 32-byte span | Check all 32 byte effects and exact addresses | M01, M07, M08, M11, M12 plus limb boundaries and opposite overlap directions | Byte mapping from U256 and memory update relation |
| Checked ranges | Check full width, empty return rule, safe carry/rounding and physical bounds | Verify branch polarity, dominance and exact constants | M23–M25, every upper limb, low-limb carry, cap and word edges | Bit-vector equivalence to natural-integer bounds |
| Exact dynamic debit | One unsigned compare/subtract after static charge, zero on reuse, equality succeeds | Check both floored totals, delta, check order and live gas store | M01–M10, M11/M26, next GAS and one-short growth | Telescoping invariant and exact square/shift equivalence |
| No memory effects or operand retirement on failed preflight or charge | Defer retirement and writes. Settle gas to zero on EVM exceptions. Keep post-static gas internal on capacity failure. | Failure edges bypass the effect block and reach the correct publisher. | M02, M04, M06, M13–M17, M24/25, growth failure over a populated prefix | State relation between opcode entry and each failure publication |
| Valid terminal range and reason | Status last, validator before allocation/read, sentinel required and canonical empty fields | All publisher roles and legal predecessor role/range combinations | M01, M05, M11/12, M18–M23, corrupted reason/range/status/sentinel | Terminal record and single-publisher path correspondence |
| Guest vs host failure and bounded work | Typed capacity, executor and extraction errors, no partial frame result, bounded read | Only semantic failure paths enter EVM exception publisher. Verify the resource edge and nonrepetition | Same rounded overrun with one-short and exact expansion gas, failed allocation/read, instruction cutoff before sentinel and malformed ABI | CFG path bound, rounded extent, extraction cost bound and provenance |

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

Additional evidence required to qualify the accepted architecture:

- Validate the accepted usable window and host extraction limits against
  supported targets, existing 1 GiB initialization and CLI output
  policy. With a test window of `K` usable words, check ends `32K`
  and `32K+1`. Pair `RETURN` length 1 at offset `32K` from empty
  memory with `C(K+1)-1` and `C(K+1)` expansion gas. Expect EVM OOG
  and an affordable capacity failure respectively. Include an unaligned
  backing length and an end within its unusable trailing bytes. Use
  small test windows or injected boundaries and pure arithmetic for
  the extremes. Check a zero-length RETURN at zero gas via an initialized
  two-word stack.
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

#### Required qualification

- **Integer and pinned ISA.** Run an independent exact-integer oracle
  over word rounding, `2^32` square saturation, `W` and `W+1`,
  unsigned gas around `2^63` and `u64::MAX`, reuse, and exact/one-short
  debits. Qualify actual assembled `MUL`, `MULHU` and byte stores on
  the pinned Ferreth execution path, including a nonzero product high
  half. Use pure arithmetic or small injected windows for extreme
  vectors. Keep supported target build checks distinct from executed
  guest checks.
- **Negative image checks.** Mutate each class independently: width
  guard, arithmetic input or shift, branch polarity and target,
  scratch register, limb selection, store width and address, active
  count writer, capacity constant, publisher role and marker ordering.
  Include a route that bypasses a guard, a path that repeats a PC,
  a wrong leaf return and an extra ordinary store. Check the canonical
  and directed-test image configurations, including a mismatch between
  verified capacity and host configuration.
- **Runtime conformance.** Compare the Phase 1 specimens and existing
  regressions in equivalent Cancun frames. Cover direct frame gas,
  exact bytes, termination, successful stack and Ferreth-specific
  failure preservation. Exercise zeroed gaps, unaligned overlaps in
  both directions, word and page crossings, exact window end and
  one byte beyond. Test fresh-frame zeroing after a dirty frame and
  the same affordable/one-short overrun with a small configured window.
- **Publication and bound integration.** Exercise success, OOG and
  capacity routes with exact predicted body and publisher instruction
  counts, the remaining-budget handoff, branch reach and the largest
  legal image and first oversize layout. Inject a mismatched publisher,
  malformed or incomplete metadata, a cutoff or fault before the
  sentinel including after marker publication, output allocation
  failure and partial/failed reads. Require distinct typed errors and
  no completed frame result. Run applicable formatting, compilation,
  lint and workspace regression checks.

### Proposed Phase 2B implementation order

This plan grants no implementation authority. Each checkpoint requires
separate maintainer authorization before work and explicit acceptance
before requesting the next. Once authorized, establish each missing
behavior with a focused RED test, then demonstrate GREEN on the
canonical path. A lowering and its independent final-image checks
must land together. Keep the baseline, observed RED/GREEN output and
any limitations with each checkpoint. Record a pre-existing passing
regression as baseline evidence.

#### Checkpoint 1 — The Foundations

- **Scope and invariants.** Extend the Ferreth ABI and initialization
  to 88 bytes; validate the canonical and smaller test configurations
  and bind the selected capacity and publisher metadata to the verified
  image. Preserve the 48-byte prefix, sentinel and fresh-frame isolation.
  Initialize the active count and new publication fields to zero.
  Keep the existing opcode admission during this checkpoint.
- **RED/GREEN.** Pin an exact initialized byte record from a prefilled
  metadata page, with asymmetric gas and zero new fields. Reject
  overlapping or overflowing windows and an image/host configuration
  mismatch before execution. Check the last usable byte and first
  unavailable byte of canonical and test windows. Reproduce all
  existing fixed-cost frame and publisher regressions.
- **Independent verification and acceptance.** Derive allowed regions,
  alignment, initial field encodings and cap constants independently
  from the ABI and host configuration. Verify that the executed image
  is bound to those inputs. Acceptance requires byte-exact setup,
  negative binding checks, unchanged legacy results and recorded
  initialization and allocator limitations. This establishes the
  layout and fresh-zero premises of RF-045 and RF-046.

#### Checkpoint 2 — Verified MSTORE and resource termination

- **Scope and invariants.** Add MSTORE lowering, exact inline charging,
  checked 32-byte big-endian writes and monotone active count. Add the
  resource publisher and typed capacity path using the verified first
  stop PC and successful sentinel completion. Preserve preflight
  failure effects and the full `u64` budget domain.
- **RED/GREEN.** Use M03/M04 at the 11/10-gas store threshold and M09/M10
  at the first quadratic increment. Test an unaligned overlapping
  write and a populated prefix followed by failing growth. With 64
  bytes already active in a 64-byte test window, MSTORE at offset 33
  must yield OOG at 5 live gas and a capacity error at 6. Both retain
  the operands and earlier bytes through preflight. The capacity route
  publishes the tagged three-word request and leaves EVM status
  `RUNNING`. Qualify actual multiply and byte-store encodings, including
  a nonzero high product half against an exact-integer oracle.
- **Independent verification and acceptance.** Check arithmetic,
  scratch states, all 32 source bytes and destinations, cap constant,
  charge ordering, resource predecessor and marker store. Mutate
  each category independently and require rejection. Demonstrate the
  exact bytes, gas, failure classification, preserved state, and
  nonrepeating paths on verified images before accepting the MSTORE
  slice. Carry RF-041 through RF-043 and RF-045 through RF-048 into
  the applicable store, capacity and publisher tests.

#### Checkpoint 3 — Verified RETURN, owned extraction and public reporting

- **Scope and invariants.** Add RETURN as a canonical terminator with
  empty and nonempty paths. Publish the typed success reason and exact
  relative range before the normal status marker. Extract into an
  owned buffer only after sentinel and record validation. Preserve
  distinct capacity, validation, executor, metadata-read, output
  allocation and output-read outcomes and the CLI budget default.
- **RED/GREEN.** Use M05/M06 for expansion, M11/M12/M26 for exact
  slices, and M18–M25 for termination, empty return and extreme
  operands. Include a seeded two-operand empty RETURN at zero gas,
  RETURN before trailing unsupported bytes, and the complete M01/M02
  specimen at 16/15. An empty RETURN with maximal offset yields
  `(0,0)` and the Return reason. Inject malformed descriptors,
  mismatched publishers, failed allocation and partial reads.
  Check owned bytes after the executor is dropped and the Rust and
  CLI distinctions among outcomes.
- **Independent verification and acceptance.** Prove the empty path
  tests all length limbs and bypasses address arithmetic, and the
  nonempty path carries a paid, capacity-checked range to the exact
  publisher stores. Verify marker-last and the sentinel path, reject
  mutated branches or stores, and validate result-side range bounds
  before allocation. Acceptance requires exact output, successful
  stack, settled gas and completion class, plus no completed frame
  result from host failures. Cover RF-041 through RF-044 and RF-046
  through RF-048 on applicable return paths.

#### Checkpoint 4 — Combined qualification

- **Scope and invariants.** Qualify the complete increment at a named
  revision with pinned dependencies and contiguous DRAM. Keep
  differential reference observations, analytical extremes,
  final-image checks and target execution evidence distinct.
- **RED/GREEN.** Demonstrate rejection of a repeated physical PC,
  wrong leaf return, guard bypass or out-of-image transfer, and
  malformed or interrupted publication. Add a combined legacy
  ADD/SUB plus MSTORE/RETURN image that records distinct executable
  PCs and exact body/publisher counts. Check exact-fit and one-word
  oversize code reservation, branch reach and the budget handoff.
  Reproduce all M01–M26 reference requirements, directed extreme gas
  and capacity boundaries, fresh-frame zeroing, CLI result shapes,
  and existing workspace regressions.
- **Independent verification and acceptance.** Review the proof on
  the actual final bytes for every route, run the qualification suite
  and the documented formatting, compile and lint checks, and record
  target coverage, failures and skipped checks. Acceptance requires
  the RF-041 through RF-048 regressions to be traceable to passing
  evidence within scope, rejection of mutated images, and a verified
  instruction budget for the combined image. Any uncovered target
  or process-level allocation limitation requires explicit disposition.
  Integration and publication require separate authorization.

### Required ADR and ABI follow-through

- **ADR-001 extension.** Allocate a disjoint EVM memory region and define
  the active-size owner, zeroing/lifecycle contract, representation and
  addressing proof. Define reason, active size and range fields with
  stable encoding, publication ownership and ordering. Record the
  two-stage resource route and accepted pre-fetch sentinel observation.
  Keep ABI meaning independent of backend-specific allocation
  and trap details.
- **ADR-002 extension.** Define static-first, full-width preflight,
  unchecked-operation exclusions, exact dynamic charge, commit order
  and exceptional settlement. Record the request-time resource
  classification, the two multiply encodings approved for qualification
  and the path-bound requirement. Keep frame gas, transaction gas, guest instruction
  counts and host work separate.
- **Compiler and API contracts.** Establish RETURN as a terminator in
  canonical detailed decoding and CLI presentation, analogous to STOP's
  trailing-code behavior. Audit all compile and execution callers and the
  meaning of termination instruction accessors when a second success
  route exists. Preserve bytecode-only compilation and the full
  `u64` entry domain, including the CLI's omitted-budget default.
  Specify how execution binds the usable memory window to the verified
  image and which capacity diagnostics a caller receives.
  Record the accepted result reasons, owned bytes and distinct host
  failures. Decide whether existing process-level constructor OOM is
  an accepted qualification limitation.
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

## Final Phase 2A disposition

The maintainer formally accepted Phase 2A on December 15, 2026. This
acceptance covers the architecture, the physical-PC nonrepetition proof
for existing linked images and retention of the current image-word
budget. It grants no Phase 2B implementation authority.

- **Execution and metering.** Candidate 2 preserves every `u64`
  frame budget, including the CLI default. The guest validates used
  full-width operands and computes exact unsigned affordability before
  comparing rounded active extent with capacity. Static MSTORE charging
  precedes depth validation. Metering stays inline and acyclic, with
  only `MUL` and `MULHU` added for qualification, zero cost on reuse,
  one live active word count and an exact-integer oracle across the
  full gas domain.
- **Layout and effects.** Use the full current unassigned DRAM window
  with smaller verified test windows. The accepted 88-byte metadata
  record and field offsets preserve the existing prefix. Fresh zeroed
  backing, disjoint setup and verified writes to paid spans establish
  zero memory. Byte-wise big-endian MSTORE supports arbitrary alignment
  and overlap. Failed preflight preserves operands and earlier effects.
- **Capacity and publication.** Retain the verified resource publisher
  entry in compiled metadata and reuse the observed first-stage PC and
  successful pre-fetch sentinel completion. Publish the one tagged
  aligned word at `+0x30` last and keep EVM status `RUNNING` on the
  resource route. Derive capacity from the verified host configuration.
  Keep validated EVM results distinct from typed capacity, malformed
  publication, executor and metadata-read failures.
- **Return and extraction.** Distinguish STOP/EOF from RETURN with a
  typed success reason. Publish exact byte ranges and canonical empty
  descriptors. Validate range arithmetic and host representation limits
  before owned `Vec<u8>` extraction. Use distinct allocation and read
  failures with no added fixed extraction ceiling.
- **Execution bound.** The existing linked model duplicates ADD/SUB
  leaves per occurrence. Source-derived physical-PC nonrepetition
  and the executed witnesses support retaining the image-word budget.
  The memory extension must independently preserve that property through
  all publishers. Contiguous ferrum-rv v0.2.0 remains canonical.

## Maintainer decision brief

Phase 2A is closed and accepted. The new memory image, its verifier proof
and target execution remain qualification obligations. The next session
starts with [Checkpoint 1 — The Foundations](#checkpoint-1--the-foundations),
subject to explicit maintainer authorization. Use the
[independent proof](#final-image-verification-review),
[required qualification](#required-qualification) and
[gated Phase 2B sequence](#proposed-phase-2b-implementation-order).
Record the supported execution targets and existing process-level DRAM
allocation limitation at qualification. Phase 2B checkpoints each
require separate authorization. None is authorized by this report.

## Proposed Phase 2C — Frame Inputs and MLOAD

Status and baseline — Planning proposal on Ferreth `main` at
`4b2ce04449a2360c8dc3ae706300e96f968e682a`, tree
`1743f8c8d2c738b3a22520f4b5c7f9ede963c0cf`, clean worktree, Cargo.lock
SHA-256 `af5d159ed8de9e8f663bb7fb2902f9244d5c2451d2c1ed047ffa33e9873d94db`.
Rust/Cargo 1.98.1. Cancun references remain REVM 43.0.3 /
interpreter 43.0.2 and EELS 2.19.0 at
`d15ecf40062fcfe20d23b7b5ff1c078bcbe251c3`. The maintainer approved the
roadmap direction on 2026-12-19. This document proposes an ABI and work
sequence only; it is not architectural acceptance or implementation
authorization. The Phase 2A status at the beginning of this historical
research report predates completion of Phase 2B: First Memory (`MSTORE`,
`RETURN`) is now accepted within its qualified scope. See the current
[First Coin roadmap](../plans/the-first-coin.md#roadmap).

### Research question

Can the four immutable frame-input opcodes (`CALLER`, `CALLVALUE`,
`CALLDATASIZE`, `CALLDATALOAD`) and `MLOAD` be added and independently
qualified while preserving the accepted First Memory memory/capacity contract,
the entire `u64` gas domain, guest-owned stack, charge-first fault precedence,
and physical-PC nonrepetition?

### Hypotheses and source-derived baseline

- The existing initialized state is an 88-byte record. Its accepted
  terminal fields occupy `+0x00` through `+0x57`; there is room in the
  existing 4-KiB metadata reservation for a separate immutable input
  extension without moving the accepted fields. The current public execution
  API supplies only bytecode and gas, and the current initializer accepts only
  gas. [Guest ABI](../adr/001-evm-guest-state-abi.md) ·
  [Initializer and metadata constants](../../crates/ferreth-compiler/src/rv64/guest.rs)
- The physical RV64 memory is a fixed one-GiB aperture. The full
  `UNASSIGNED_REGION` is currently the canonical EVM memory window, and
  `compile_for_window` binds a selected window into the verified image.
  The executor adapter validates accesses against the fixed aperture.
  [Memory layout](../../crates/ferreth-compiler/src/rv64/memory.rs) ·
  [Executor adapter](../../crates/ferreth-compiler/src/rv64/executor/rvemu.rs) ·
  [Window-bound compilation](../../crates/ferreth-compiler/src/compiler/symbolic.rs)
- The accepted MSTORE contract already computes
  `C(w') - C(w)`, where `C(w)=3w+floor(w²/512)`, checks full-width offsets
  against the maximum affordable range, uses the verified memory window for
  capacity, and delays stack/memory effects until preflight succeeds. Fresh
  zeroed backing supplies newly exposed zero bytes. MLOAD uses the same
  nonempty 32-byte expansion range and formula; it additionally reads the
  loaded bytes and replaces the top word. [MSTORE lowering](../../crates/ferreth-compiler/src/rv64/opcodes/mstore.rs) ·
  [Independent MSTORE verifier](../../crates/ferreth-compiler/src/rv64/verify/mstore.rs) ·
  [Accepted Cancun metering](../adr/002-cancun-evm-gas-metering.md#first-coin-mstore-metering)
- The RV64 executor interface exposes memory reads and writes but no guest
  host-call or resumable input-service boundary. Its canonical image budget
  is the number of encoded instructions; every accepted memory-bearing image
  has independent transfers and physical-PC verification. Adding a host
  callback or a guest loop would change more than these opcodes require.
  [Executor contract](../../crates/ferreth-compiler/src/rv64/executor/mod.rs) ·
  [Runner bound](../../crates/ferreth-compiler/src/orchestrator.rs) ·
  [Final-image verifier](../../crates/ferreth-compiler/src/rv64/verify.rs)

No new REVM or EELS vectors for these five opcodes were run in this planning
increment. The claims above are source-derived and must be confirmed by the
reference matrix below before implementation acceptance.

### Proposed frame-input ownership and ABI

The host owns caller, call value and calldata for one frame. It copies the
caller/value words and calldata bytes into freshly initialized guest memory
before execution. The guest treats them as immutable; no host pointer survives
the call. These are frame values (`CALLER`, `CALLVALUE`, message data), not
transaction-origin, transaction-gas or persistent-state inputs.

**Preferred layout, pending maintainer approval:** preserve bytes
`[+0x00,+0x58)` of the accepted result ABI exactly and append input fields
inside the existing metadata reservation:

| Metadata offset | Proposed field | Encoding and use |
|---|---|---|
| `+0x58` | Caller | 32-byte EVM word, four little-endian 64-bit limbs; address zero-extended to 256 bits. |
| `+0x78` | Call value | 32-byte EVM word in the same limb encoding. |
| `+0x98` | Calldata length | Little-endian `u64`; `CALLDATASIZE` widens it to U256. |
| `+0xa0` | Calldata base | Little-endian `u64`; host/image-bound address of immutable source bytes. |

This makes the initialized input/result record 168 bytes. Input fields are
host-owned and must remain unchanged; the existing guest result, memory
publication and status-last rules remain unchanged. Preserve existing
`execute_guest_evm_bytecode(bytecode, gas_limit)` and initial-stack entry
points. Add a typed frame-input entry point (and initial-stack counterpart)
for non-default contexts. Whether the old entry points explicitly supply
the REVM-default zero caller/value and empty data, or return a typed
missing-frame-context error for these new opcodes, is a maintainer decision;
do not silently invent context.

**Preferred calldata placement, pending maintainer approval:** place the
calldata byte span at the high end of the current `UNASSIGNED_REGION`; reserve
its checked 32-byte-rounded extent as a separate read-only input region. The
remaining low prefix is the EVM-memory window. For `n` input bytes, compute
`padded = ceil(n/32)*32`, `input_base = region.end - padded`, and
`memory_window = input_base - region.start`, with checked arithmetic. The
input source is exactly `[input_base,input_base+n)`; padding is not calldata
and is never observed as input. For empty calldata, reserve zero bytes and
retain the full current EVM-memory window. Bind the input base/length and
memory window to the compiled image and host initialization.

This does not cap calldata at an arbitrary 4-KiB metadata-page size or an
arbitrary protocol constant. The existing physical aperture is the limit:
input that cannot fit is a typed host resource error before guest execution,
not EVM OOG. The memory window shrinks only by the actual rounded input
reservation, so an otherwise affordable EVM expansion that exceeds this
per-frame window continues to use the accepted typed memory-capacity route.
The frame gas limit remains any `u64`.

The practical consequence is that the verified image's memory capacity
depends on calldata length. The current compiler already accepts a selected
memory window; the frame-aware orchestration must compile or otherwise bind
the exact per-frame window. A reusable image with a separately configured
maximum calldata reservation is an alternative, but makes that reservation
part of its public resource contract.

### Alternatives and trade-offs

| Option | Benefits | Costs and disposition |
|---|---|---|
| **Partition the existing unassigned aperture** (preferred) | Uses the existing fixed DRAM and executor interface; isolates calldata from zeroed EVM memory; retains the full gas domain and existing typed memory-capacity behavior; no new dependency or host callback. | EVM-memory capacity is reduced by the input reservation and is image-bound per calldata size. Explicitly surface the resulting host resource limit. |
| Extend/map a separate input region beyond current DRAM | Preserves the entire canonical EVM-memory aperture and permits separate read-only bounds. | `RvemuExecutor` and pinned emulator currently expose a fixed one-GiB aperture. Requires a supported backend-size/map change, fallible allocation and revised layout/resource validation; do not assume the pinned emulator can grow. Revisit only if the capacity trade-off blocks a traced use case. |
| Put calldata in the EVM-memory window | No additional mapping or input region. | Violates initially zero EVM memory and lets `MLOAD` observe calldata before any EVM write. Reject. |
| Host-call/service on each `CALLDATALOAD` | Avoids copying all calldata and keeps the full EVM-memory aperture. | Requires a new guest/executor interaction ABI, trap or callback, input lifetime and failure protocol, verifier model and execution-bound accounting. Defer absent evidence that the aperture partition is inadequate. |
| Fixed small calldata limit in metadata | Simple host setup. | An arbitrary cap is unjustified and rejects valid frames. Reject unless a separately approved resource policy supplies evidence for the limit. |

### Architectural prerequisites versus implementation convenience

The following are architectural prerequisites and require an explicit
maintainer decision: disjoint EVM-memory and calldata regions; host ownership
and guest immutability; exact caller/value/data representation; checked
input/window sizing and its typed host failure; image/host binding of the
selected memory window; and behavior of legacy entry points when frame inputs
are absent. The selected arrangement must keep EVM memory initially zero and
preserve the accepted capacity and gas contracts.

The exact appended field order, helper names, internal `FrameInputs` Rust
type shape, absolute versus metadata-derived source base, byte assembly
sequence, and diagnostic formatting are implementation choices once those
invariants are approved. They must not impose a new calldata ceiling, change
the public gas domain, create a host-call boundary, or weaken independent
verification. Qualify `lbu` in the pinned assembler/CPU before choosing the
bytewise implementation; another sequence is acceptable if it proves the
same bounds, endian and zero-fill behavior.

### CALLER, CALLVALUE, CALLDATASIZE and CALLDATALOAD contract

All four use the immutable input record/source above and retain the accepted
charge-first precedence.

| Opcode | Cancun effect | Lowering and independent verifier obligations |
|---|---|---|
| `CALLER` (`0x33`, cost 2) | Push the current frame caller, zero-extended to U256. | Charge before stack-capacity validation; verify the exact caller-field read, complete 32-byte stack write, pointer advance and overflow/OOG/continuation transfers. |
| `CALLVALUE` (`0x34`, cost 2) | Push the current frame value as U256. | Same push/fault obligations, bound to the call-value field rather than a runtime constant or transaction value. |
| `CALLDATASIZE` (`0x36`, cost 2) | Push the exact byte length as U256. | Same push/fault obligations; verify the checked length field and three zero upper limbs. |
| `CALLDATALOAD` (`0x35`, cost 3) | Replace the top offset with the 32-byte big-endian word at that offset; bytes beyond calldata are zero. | Charge before depth/operand access; a full-width offset beyond the finite input yields zero rather than address wrap. Verify exact source-region loads, right-zero-padding, big-endian-to-limb assembly, unchanged height, and no EVM-memory/active-word mutation. |

The precise RV64 byte-load encoding and pinned CPU behavior must be qualified.
Prefer a fixed, statically unrolled read of at most 32 bytes with guarded
zero-fill; do not introduce a guest loop or rely on unaligned wide-load
behavior without source and execution evidence. Verify checked `base + offset`
only after proving the offset is within calldata length, and never read
padding as input.

The host must validate caller/value encodings, checked conversion of calldata
length, source/window non-overlap, region endpoints and the exact per-image
configuration before execution. New input-source failures must not be
reported as EVM exceptions. Guest input fields and bytes remain immutable
through terminal publication. Existing result metadata and `GuestResult`
remain output-only.

### MLOAD contract and reuse

`MLOAD` (`0x51`) costs 3 static gas, requires one stack word, interprets the
top word as a full-width byte offset, expands through the exclusive end
`offset+32`, reads 32 bytes as a big-endian U256, replaces the top word and
preserves stack height.

Reuse MSTORE's exact memory cost
`C(w')-C(w)`, `C(w)=3w+floor(w²/512)`, active-word tracking, verified
window, OOG publisher, and typed resource publisher. For nonempty MLOAD,
`w'=max(w,ceil((offset+32)/32))`. Static cost is charged first; then depth
is checked; then full-width range/affordability and capacity are preflighted
before any memory, active-word or stack effect. An unaffordable range is
EVM OOG with settled gas zero and the input stack/prior memory preserved.
An affordable range beyond the selected physical window follows the
existing typed host-capacity route without committing growth. On success,
fresh zeroed backing supplies newly exposed bytes, the active word count
advances if needed, and the top stack word is replaced with the exact loaded
word. A reuse read incurs no expansion debit. Do not copy MSTORE's store
body or alter its accepted verifier.

The independent MLOAD verifier must derive the complete post-static-charge
image template: exact static charge, depth guard, four-limb offset handling,
`offset+32`/rounding, candidate and current memory costs, unsigned
affordability, selected-window capacity, byte reads, endian conversion,
active-word publication, stack replacement and all fault/success transfers.
It must check input data reads separately from EVM-memory reads and reject
any read outside the respective verified region. MLOAD has no reason to
change the accepted physical-PC bound: use a finite forward-only body,
occurrence-local transfers and no loop/shared re-entered helper.

### Reference methodology and vectors

Use the tracked lockfile and identical Cancun direct-frame conditions:
REVM 43.0.3/interpreter 43.0.2, and EELS 2.19.0 at the pinned execution-specs
revision. Do not include transaction intrinsic gas. Preserve raw reference
outcomes; compare termination, successful stack, output/memory where
observable, and remaining frame gas. Normalize exceptional settlement only
when pinned source establishes it, retaining raw stack, PC and error labels
as diagnostics.

The current [REVM frame helper](../../crates/ferreth-conformance/tests/support/revm_frame.rs)
uses `InputsImpl::default()` and has no explicit frame context. The
[standalone REVM runner](../../research/revm-frame/src/main.rs) likewise uses
default inputs. The [EELS runner](../../research/eels-cancun/run_frame.py)
currently hard-codes caller, zero value and empty data. Parameterize research
runners/tests for caller, value and data before using them as independent
oracles. Keep origin distinct from caller in at least one vector so
`CALLER` cannot accidentally use origin. Preserve existing EELS and REVM
pins; no dependency changes are needed.

Required focused vectors:

- Scalar input values: zero and nonzero caller; caller with leading zero
  bytes; zero, one and a multi-limb call value; calldata lengths 0, 1, 31,
  32, 33 and a larger ordinary sample. For each positive-cost opcode use
  underfunded, exact-cost, and one-more-gas cases plus stack-capacity failure.
- `CALLDATALOAD`: offsets 0, 1, 31, 32, `len-1` for nonzero lengths, `len`,
  `U256::MAX`, and
  offsets with nonzero upper limbs; short tails of 1–31 bytes; compare exact
  32-byte big-endian stack result and no memory expansion.
- `MLOAD`: empty memory at offsets 0, 1, 31 and 32; a prior MSTORE then
  reuse and growth; unaligned values; exact expansion-gas threshold and one
  less; high-limb and maximum offsets; depth underflow versus OOG precedence;
  small verified window with affordable over-capacity and unaffordable
  over-capacity cases. Compare exact stack, active bytes/words, memory bytes,
  frame gas and typed host outcome. Use exact-integer cost vectors and avoid
  reference cases that allocate enormous memory.
- Cross-engine independent-frame and integrated Ferreth cases: frame input
  scalar/load cases first; MLOAD separately; then a single straight-line
  image composing calldata load, MSTORE, MLOAD and RETURN plus caller/value/
  size pushes. Never add a branch or loop to these vectors.

Reproduction will extend the existing direct-frame test harness and invoke
the pinned EELS runner after its input arguments are parameterized. Record
raw outputs, input vectors, budgets, frame conditions and exact revisions.
The existing [First Memory differential suite](../../crates/ferreth-conformance/tests/first_memory_reference.rs)
is the MLOAD/memory regression baseline.

### Test-driven checkpoints and acceptance gates

1. **Gate A — Maintainer architecture decision (required before production
   work).** Accept, revise or reject the calldata partition and ABI fields;
   decide legacy-API missing-context behavior, input capacity reporting and
   whether images are per-frame-window or use an explicit reusable
   configuration. No implementation begins before these are settled.
2. **Checkpoint 1 — ABI and host initialization.** RED tests prove current
   lack of explicit inputs. GREEN tests establish byte-exact extension
   initialization, preserve the first 88 bytes, validate source/window
   separation and upper bounds, seed caller/value/data, reject malformed or
   mismatched image configuration, and distinguish setup/resource failures
   from guest results. Existing memory, gas and The Word suites remain green.
   Independent review checks the initializer, image/config binding and
   absence of guest writes to input fields/source.
3. **Checkpoint 2 — Frame-input opcodes.** Add each opcode's failing
   reference vector before lowering. Independently qualify caller, value,
   size and calldata load; require exact frame results, full-width and
   zero-padding cases, charge-first behavior, input immutability and
   physical-PC nonrepetition. Independent image mutations cover field
   substitutions, omitted bytes, endian/zero-fill changes, bad addresses,
   stack/pointer effects and misdirected transfers. A frozen candidate gets
   independent review and maintainer acceptance.
4. **Checkpoint 3 — MLOAD.** Begin with failing REVM/EELS vectors and
   exact expansion oracle. Independently qualify memory reuse/growth,
   unaligned reads, charge/depth/range/capacity precedence, failed-preflight
   preservation and all publisher routes. Mutations cover cost constants,
   offset limbs, rounding, read-byte order, active-word stores, stack stores
   and transfer targets. Demonstrate exact final-image verification and the
   existing image-word execution bound. Freeze, independently review and
   obtain maintainer acceptance separately from frame inputs.
5. **Checkpoint 4 — Combined qualification.** Only after Checkpoints 2 and
   3 are independently accepted, run a small composition matrix covering
   all five opcodes with existing MSTORE/RETURN and frame gas. Verify exact
   results against both references, preserve prior First Memory and The
   Word evidence, inspect the combined image's physical-PC graph and bound,
   and qualify the exact candidate before independent review and maintainer
   acceptance.

Every implementation checkpoint must record the baseline, RED failure,
GREEN result, exact source/lockfile and target, focused test commands,
existing-suite results, ignored tests and limitations. A documented test
requirement is not an implemented regression.

### Findings and disposition

- **RF-052 — Frame inputs need a disjoint, host-owned source.** Current
  metadata contains no frame inputs, EVM memory owns the complete unassigned
  aperture, and no host-call boundary exists. The preferred proposal
  partitions that aperture and binds both extents; alternative layouts carry
  the trade-offs above. Source inspection only; no reference experiment has
  established implementation behavior.
- **RF-053 — MLOAD can reuse accepted memory expansion and resource
  accounting.** Its nonempty 32-byte range uses the same cumulative memory
  cost formula and selected-window preflight. It still needs its own lowering,
  endian conversion and independent final-image proof. Source/spec-derived;
  no MLOAD differential run has been performed.
- **RF-054 — Frame inputs and MLOAD should qualify independently.** They
  have separate state sources and failure boundaries; only the final
  composition test requires both. Independent acceptance isolates ABI
  defects from memory-metering defects before combined evidence.

### Conclusions, limitations and authorization

The preferred partition is the least architectural extension that uses the
existing executor and preserves the accepted memory/gas contracts. Its
calldata-dependent memory capacity and resulting per-frame image binding
are material trade-offs requiring maintainer approval. If that trade-off is
not acceptable, extending the backend aperture is the principal alternative;
neither a fixed small calldata cap nor data seeding inside EVM memory is
justified.

The proposal does not claim successful Profile D execution. Branching,
loops, REVERT, CODECOPY, hashing, state, logs, transactions and deployment
remain outside this increment. No production files were changed and no
reference execution for the five planned opcodes was run.

### References and reproduction

[First Coin roadmap and profile](../plans/the-first-coin.md) ·
[ADR-001 guest ABI](../adr/001-evm-guest-state-abi.md) ·
[ADR-002 gas contract](../adr/002-cancun-evm-gas-metering.md) ·
[MSTORE lowering](../../crates/ferreth-compiler/src/rv64/opcodes/mstore.rs) ·
[MSTORE independent verifier](../../crates/ferreth-compiler/src/rv64/verify/mstore.rs) ·
[REVM frame support](../../crates/ferreth-conformance/tests/support/revm_frame.rs) ·
[EELS runner and pin](../../research/eels-cancun/README.md) ·
[Direct REVM runner and pin](../../research/revm-frame/README.md) ·
[First Memory regressions](../../crates/ferreth-conformance/tests/first_memory_reference.rs)

## MLOAD-only implementation and qualification

Status and authority — The maintainer authorized MLOAD as an independent
implementation increment on 2026-12-19. This supersedes the earlier combined
Frame Inputs + MLOAD work sequence: Frame Inputs and every proposed guest ABI,
memory-partition or public-API change are deferred and explicitly unauthorized.
MLOAD-only source candidate
`8308faad5c3231356b7b88d2a2304f5da44e89d0` passed local qualification and
independent closure review; the maintainer accepted that exact source
candidate. All review findings are reconciled below. The source remains
unchanged. It was published to `main`, and native Linux arm64 qualification
passed for the published tip. The historical proposal above is retained as
planning evidence, not authority for the deferred work.

### Question and scope

Does a straight-line `MLOAD` fragment preserve the accepted memory, gas,
fault-precedence, resource and physical-PC contracts while producing the
exact Cancun 32-byte big-endian word? Only opcode `0x51` is in scope. No guest
ABI fields, frame inputs, dynamic control flow, dependency or unrelated opcode
support was added.

### Baseline and reproduction

Baseline source is Ferreth `4b2ce04449a2360c8dc3ae706300e96f968e682a`;
the tracked Cargo.lock SHA-256 is
`af5d159ed8de9e8f663bb7fb2902f9244d5c2451d2c1ed047ffa33e9873d94db`.
The direct frame references are Cancun REVM 43.0.3 / interpreter 43.0.2
and EELS 2.19.0 at execution-specs
`d15ecf40062fcfe20d23b7b5ff1c078bcbe251c3`. The EELS project pins that
revision in `research/eels-cancun/pyproject.toml`; commands used
`--locked` for Cargo and `--no-sync` for `uv`.

Representative commands:

```sh
cargo run --locked -q -p revm-frame -- --code 60005100 --gas 9
uv run --no-sync --project research/eels-cancun python research/eels-cancun/run_frame.py --code 60005100 --gas 9
cargo test --frozen -p ferreth-conformance --test first_memory_reference mload_ -- --nocapture
cargo test --frozen -p ferreth-compiler --lib mload_ -- --nocapture
```

Before production changes, the four added MLOAD integration tests ran
against the unsupported baseline. All four failed at compilation with
`Decode(UnsupportedOpcode { opcode: 81 })` at byte offsets 2, 0, 6 and 33;
their REVM reference observations were printed first. That is the RED
evidence. The focused tests now pass after implementation (eight conformance
tests and three compiler tests); full qualification is recorded separately
below.

### Reference observations

Each runner executes a direct Cancun frame without transaction intrinsic gas.
REVM exposes raw stack, memory and PC; the EELS runner exposes stack, gas,
error and PC. Raw exceptional diagnostics are retained here rather than
mistaken for the accepted Ferreth guest contract.

| Input and frame gas | REVM observation | EELS observation | Ferreth requirement / result |
|---|---|---|---|
| `60005100`, 9 | STOP, stack `[0]`, 32 active bytes, 0 remaining | STOP, stack `[0]`, 0 remaining | Pass; zero-initialized expansion to one word. |
| `60005100`, 8 | MemoryOOG, raw 2 remaining, stack `[0]`, 0 active bytes; memory accounting reports one word | OutOfGas, 0 remaining, empty stack | Pass; settled OOG preserves the offset stack and leaves active memory unchanged. |
| `60015100`, 12 | STOP, stack `[0]`, 64 active bytes | STOP, stack `[0]`, 0 remaining | Pass; unaligned range rounds to two words. |
| `601f5100` / `60205100`, 12; `60215100`, 15 | STOP, stack `[0]`; active bytes 64, 64 and 96 | STOP, stack `[0]` in all three | Pass; exact exclusive-end rounding at offsets 31, 32 and 33. |
| `602a5f5260015100`, 20 | STOP, stack `[10752]` (`0x2a00`), 64 active bytes | STOP, stack `[10752]`, 0 remaining | Pass; MSTORE then unaligned MLOAD establishes big-endian byte order. |
| Same code, 19 | MemoryOOG, raw 2 remaining, stack `[1]`, prior 32-byte store remains active | OutOfGas, 0 remaining, empty stack | Pass; settled OOG preserves stack `[1]` and the prior MSTORE bytes. |
| `7f0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f205f525f5100`, 16 | STOP, stack equals the full 32-byte ascending word, 32 active bytes | STOP, stack `[455867356320691211509944977504407603390036387149619137164185182714736811808]`, 0 remaining | Pass; all four EVM stack limbs are reconstructed in big-endian order. |
| Offset `u64::MAX`, 1,000,000 gas | MemoryOOG, raw 999,994 remaining, original offset retained, no active bytes; REVM's diagnostic memory-word counter advances | OutOfGas, 0 remaining, empty stack | Pass; full-width offset is unaffordable, does not wrap, and guest state is preserved. |
| Offset `U256::MAX`, 1,000,000 gas | InvalidOperandOOG, raw 999,994 remaining, original offset retained | OutOfGas, 0 remaining, empty stack | Pass; Ferreth maps this exceptional case to its accepted OOG result and preserves the full offset. |
| `51`, gas 2 / 3 | OOG / StackUnderflow, each settled to 0 | StackUnderflow at both limits | Pass; accepted charge-first behavior is OOG at 2 and underflow after the affordable 3-gas debit. |
| `6000515a00`, 20 | STOP, stack `[0,9]`, 9 remaining | STOP, stack `[0,9]`, 9 remaining | Pass; successor GAS observes the exact MLOAD debit. |
| `60005160001400`, 15 | STOP, stack `[1]`, 0 remaining | STOP, stack `[1]`, 0 remaining | Pass; loaded word composes with the existing EQ fragment. |
| `600051600701801400`, 21 | STOP, stack `[1]`, 0 remaining | STOP, stack `[1]`, 0 remaining | Pass; MLOAD composes with ADD, DUP1 and EQ. |
| `602a5f5260015160205ff3`, 25 | RETURN, exact 32-byte output ending in `2a`, stack `[10752]`, 0 remaining, PC 11 | RETURN, stack `[10752]`, 0 remaining, PC 10 | Pass; exact output and stack agree. Post-step PC is diagnostic and differs by one. |

The observed EELS differences on exceptional stack contents, raw remaining
gas and the gas-2 underflow case are diagnostics. They do not override the
accepted charge-first Ferreth contract; successful stack, output, termination
and gas agree. REVM's high-offset `words_num` can advance before physical
memory growth, so it is not treated as active bytes.

### Lowering and independent final-image obligations

The MLOAD fragment charges three static gas before checking depth. It rejects
nonzero upper offset limbs and low offsets above the largest `u64`-affordable
32-byte range, computes `ceil((offset+32)/32)`, and reuses the accepted
`C(w')-C(w)` calculation. It checks affordability before the image-bound
window capacity and makes no stack, active-word or memory effect before both
guards pass. An affordable request beyond the fixed aperture uses the
existing typed resource publisher; an unaffordable range uses the EVM OOG
publisher. The ABI is unchanged.

On success the guest performs 32 statically emitted `lbu` reads, assembles
the four EVM stack limbs in big-endian word order, replaces the existing top
word without moving the stack pointer, and publishes a larger active-word
count only after the load. This is a finite forward-only body with no loop or
shared re-entered helper. The encoded MLOAD fragment is 172 RV64 words
(8-word static-charge region plus its 164-word exact body); mixed-image runs
are bounded by the existing linked image-word limit.

The independent verifier derives MLOAD from the source opcode, checks the
exact charge and post-charge body words, full-width guards, cost arithmetic,
affordability and capacity transfers, 32 byte-load addresses and widths,
shift/OR order, four stack stores, conditional active-word update and every
publisher target. Mutations of every linked word, extra code, mismatched
publisher order, a different capacity and inconsistent source opcode are
rejected. Memory-bearing final-image construction retains the existing
physical-PC graph check.

The focused 64-byte-window regression stores 42, then attempts MLOAD at
offset 33. With gas 15, the expansion is affordable and the host receives a
typed `MemoryCapacityExceeded { requested_words: 3, available_words: 2 }`;
with gas 14, the request is unaffordable and the guest selects OOG before
capacity. Both paths preserve the first store, active extent and MLOAD input.
A full-domain regression at `C(MAX_AFFORDABLE_MEMORY_WORDS)+3` proves the
same capacity/OOG ordering near the `u64` gas ceiling without allocating a
large memory range.

### Frame-memory ownership and zeroing

The canonical frame path creates a new `RvemuExecutor` in
[`execute_program`](../../crates/ferreth-compiler/src/orchestrator.rs) for
each execution. The adapter constructs a new `Emulator::new_headless()`, and
the Cargo.lock-pinned backend at
`552f7f9ca0894bedaa683d220bb20a0ce3606c41` constructs `Dram::new`;
that implementation allocates `vec![0; DRAM_SIZE as usize]`. This directly
confirms fresh-zero backing for the accepted canonical frame contract; the
pinned source does not contradict it. `Dram::initialize` replaces the binary
prefix in that allocation, leaving the rest zero-initialized.
[Pinned `Emulator::new_headless`](https://github.com/josemariasosa/ferrum-rv/blob/552f7f9ca0894bedaa683d220bb20a0ce3606c41/src/emulator.rs) ·
[pinned `Dram::new`](https://github.com/josemariasosa/ferrum-rv/blob/552f7f9ca0894bedaa683d220bb20a0ce3606c41/src/dram.rs) ·
[workspace lockfile](../../Cargo.lock).
[`initialize_guest_state`](../../crates/ferreth-compiler/src/rv64/guest.rs)
does not clear EVM memory on an intentionally reused low-level executor, so
the zero guarantee applies to canonical frames, not arbitrary manual reuse.

The regression `mload_reads_zeroed_memory_after_a_prior_frame_wrote_memory`
executes two canonical frames sequentially. The first returns the nonzero
word `0x2a`; the second executes `PUSH0; MLOAD; STOP`, observes stack word
zero and confirms all 32 active memory bytes are zero. This confirms frame
isolation through the canonical API without changing the guest ABI.

### Qualification status and limits

| Gate | Status |
|---|---|
| Pinned Cancun reference runs and baseline RED tests | Complete. |
| Decoder, MLOAD lowering and independent exact-image verifier | Implemented; focused image tests pass. |
| Zero memory, exact/one-short gas, 31/32/33 boundaries, unaligned MSTORE/MLOAD, full-width offsets and fault preservation | Focused differential regressions pass. |
| Capacity affordability precedence, full `u64` gas boundary and physical-PC trace | Focused compiler regressions pass. |
| Four-limb MLOAD and composition with MSTORE, RETURN, GAS, ADD, DUP1 and EQ | Focused REVM/Ferreth integration regressions pass; EELS cross-checks available stack/gas observations. |
| Established workspace suite | Complete on Darwin arm64: 424 passed, 0 failed and 8 ignored across 45 test targets. |
| Formatting, strict Clippy, workspace rustdoc and Wasm compiler-library check | Complete; all passed with warnings denied where applicable. |
| Adversarial independent review | APPROVE; no blocking defects. One medium verification gap and four low-severity follow-ups are disposed below. |
| Independent closure review | APPROVE for exact source SHA `8308faad5c3231356b7b88d2a2304f5da44e89d0`; no new blocking or medium findings. Its low documentation-status finding is closed below. |
| Maintainer acceptance | Accepted for source SHA `8308faad5c3231356b7b88d2a2304f5da44e89d0`. |
| Native Linux arm64 CI and publication | Complete. Push-triggered CI run `50528963082` passed for published tip `6862810147d11f2b3a9cf0176df397d23944523d`, whose production source is the accepted MLOAD candidate `8308faad5c3231356b7b88d2a2304f5da44e89d0`. |

Final qualification ran with `rustc 1.98.1 (48a229cea 2026-09-01)` and
`cargo 1.98.1 (797e8a9bc 2026-08-05)` on Darwin arm64, at baseline
`4b2ce04449a2360c8dc3ae706300e96f968e682a` with the candidate worktree
derived from that source. The exact commands were:

```sh
cargo fmt --all -- --check
cargo clippy --frozen --workspace --all-targets -- -D warnings
env -u FERRETH_AUD002_ENDURANCE cargo test --frozen --workspace --no-fail-fast -- --test-threads=1 </dev/null
cargo check --frozen --target wasm32-unknown-unknown -p ferreth-compiler --lib
RUSTDOCFLAGS='-D warnings' cargo doc --frozen --workspace --no-deps
git diff --check
```

The workspace command completed successfully with 424 passed, 0 failed and
8 ignored across 45 test targets. The eight MLOAD conformance cases and
three compiler/image/capacity cases passed. The two existing replay-subset
fixtures were updated only to keep explicitly rejecting MLOAD as outside
their scope; no MLOAD execution or coverage was added there. Strict all-target
Clippy, rustdoc, Wasm compiler-library, formatting and whitespace checks all
passed. The exact candidate SHA is maintainer-accepted; publication to
`main` and native Linux arm64 qualification are recorded below.

### Published revision and native qualification

The accepted MLOAD source candidate is
`8308faad5c3231356b7b88d2a2304f5da44e89d0`. It was published on `main`
with documentation reconciliation commit
`6862810147d11f2b3a9cf0176df397d23944523d` (tree
`82206f36d06ef1fcd910258228044f118e0ceb81`). The only changes between the
accepted source commit and publication tip are the roadmap, this research
record, and the 2026-12-19 bitácora; production source is unchanged.

Push-triggered [Linux arm64 Actions run
50528963082](https://github.com/josemariasosa/ferreth/actions/runs/50528963082)
completed successfully for that exact publication SHA on `ubuntu-24.04-arm`
(Ubuntu 24.04.5, `aarch64-unknown-linux-gnu`, Rust/Cargo 1.98.1). The recorded
tree was `82206f36d06ef1fcd910258228044f118e0ceb81` and Cargo.lock SHA-256 was
`af5d159ed8de9e8f663bb7fb2902f9244d5c2451d2c1ed047ffa33e9873d94db`. Formatting,
locked dependency fetch, strict workspace Clippy, frozen serial workspace
tests, and the lockfile/build-size checks all passed. The 45 test targets
reported 424 passed, 0 failed, and 8 ignored.

### Review finding dispositions and original RED reproduction

The initial read-only review reported no findings on its worktree snapshot.
The subsequent adversarial review returned APPROVE with no blocking defects,
one medium and four low findings. Closure review returned APPROVE for exact
source SHA `8308faad5c3231356b7b88d2a2304f5da44e89d0`, with no new blocking or
medium finding and one low documentation-status follow-up. The maintainer
accepted that source SHA. Every finding and disposition is recorded here:

| Severity / finding | Classification | Disposition |
|---|---|---|
| Medium — canonical fresh-zero frame memory was an assumption without a frame-isolation regression. | Verification gap; source behavior is correct. | Pinned source tracing establishes a fresh executor and zeroed DRAM per canonical frame. Added the sequential dirty-writer/zero-reader regression above. Manual reuse through `initialize_guest_state` remains intentionally different and is documented. |
| Low — MLOAD verifier expressed memory base as `EVM_STACK_SIZE`, unlike the MSTORE verifier's `EVM_STACK_REGION.size()`. | Verification-contract inconsistency, not an observed behavior defect; both evaluate to 32 KiB under the validated layout. | MLOAD verifier now derives the base from `EVM_STACK_REGION.size()`, matching MSTORE's independent contract. |
| Low — no named semantic mutations for MLOAD limb selection and shifts. | Targeted-verification gap; the existing whole-image mutation sweep already rejected changed words. | Added explicit verifier mutations changing the first source-byte offset from 24 to 16 and the first shift from 56 to 55; both are rejected. |
| Low — earlier review record called the review complete without findings, while that review had used cached Clippy and had not run the full workspace. | Evidence/reporting gap, not an implementation defect. | The adversarial findings are recorded above. Closure review of exact SHA `8308faad5c3231356b7b88d2a2304f5da44e89d0` reran the full workspace, fresh all-target Clippy and rustdoc successfully; the candidate's final Darwin qualification is recorded above. |
| Low — the initial unsupported-opcode RED result was not repeated from an isolated worktree. | Reproducibility-evidence gap, not an implementation defect. | Repeated the four original probes in a detached worktree at `4b2ce04449a2360c8dc3ae706300e96f968e682a`; no production files were changed in that worktree. |
| Low — closure-review status still said independent review was pending. | Stale documentation, not a code defect. | Updated this status to APPROVE for the exact accepted SHA and recorded maintainer acceptance. The accepted source was published and passed native Linux qualification; exact evidence is above. |

**Accepted limitation.** Calling `initialize_guest_state` again on a manually
reused low-level executor does not clear the EVM-memory window. Canonical
frame execution does not reuse that executor; it constructs a fresh one.
Any future API that deliberately reuses an executor across frames must
explicitly provide frame-memory clearing or remapping. This increment does not
change that low-level initialization contract.

The RED worktree received the candidate's conformance test file and a
temporary byte-33 probe containing `PUSH32 <ascending-word>; MLOAD; STOP`.
Each test was run separately with
`cargo test --frozen -p ferreth-conformance --test first_memory_reference <filter> -- --exact --nocapture --test-threads=1`.
All four test processes exited 101 with `0 passed; 1 failed`; compilation
returned `Compile(Decode(UnsupportedOpcode { opcode: 81 }))` at these exact
byte offsets:

| Probe | Unsupported-opcode offset |
|---|---:|
| `mload_expands_zero_memory_at_the_exact_gas_boundary` (`60005100`) | 2 |
| `mload_preserves_charge_first_underflow_precedence` (`51`) | 0 |
| `mload_reads_big_endian_bytes_from_unaligned_memory` (`602a5f5260015100`) | 6 |
| Temporary byte-33 probe (`7f<32-byte ascending word>5100`) | 33 |

The isolated worktree was detached at the unchanged baseline commit and
contained only the copied regression test file plus the temporary probe.
No ABI, opcode scope or guest implementation changed.

**RF-055 — MLOAD uses the accepted memory charge and returns the exact
big-endian 32-byte word.** Pinned direct-frame vectors establish zero-memory
expansion, unaligned byte order, exact gas boundaries, successor GAS and
MSTORE/RETURN composition within this straight-line slice. REVM and EELS raw
exception diagnostics differ; the Ferreth regression uses the accepted
charge-first precedence and preserves raw observations.

**RF-056 — MLOAD requires no guest ABI or execution-bound change.** The
selected-window capacity check, typed resource route, acyclic byte reads and
independent final-image proof compose with the existing memory ABI. The
full-domain and trace regressions cover the current `u64` gas domain and
physical-PC bound. This establishes only the tested MLOAD slice, not broader
EVM conformance.
