# The Hollow — Phase 0 sparse DRAM reconnaissance

Status and baseline — 2026-12-15. The Hollow is **COMPLETE** within its
approved scope. The maintainer accepted Phase 0, the bounded Phase 1
capability, and Ferreth's adoption of ferrum-rv v0.2.0 with contiguous DRAM.
[Final disposition](#maintainer-acceptance-and-closure)

Ferreth `main`
started the reconnaissance clean at `d00dc026607ed2240b50953d146867246177d23a`.
At that baseline the backend was `rvemu` 0.0.11 from ferrum-rv tag
`ferrum-rv-v0.1.1`, commit
`193d7acc25321b19d45fc742c1884beea698db50`. [Dependency](../../crates/ferreth-compiler/Cargo.toml#L14) · [Lockfile](../../Cargo.lock#L2594)

## Maintainer disposition

Reject Candidate 1's up-front gas admission ceiling and preserve Candidate 2's
full `u64` frame-gas interface. Explore Candidate 3A independently in ferrum-rv
with the existing 1 GiB aperture and Ethereum-agnostic semantics. Keep the
contiguous default. Defer aperture expansion and comprehensive recovery from
resource failures. The experimental path may terminate loudly on exhaustion.
Ferreth correctness, compiler verification and opcode coverage take priority,
followed by reliable execution of generated RV64 and then general emulator
improvements. The remaining First Coin Phase 2A decisions are open. Its Phase
2B implementation is still unauthorized.

## Research question

Can ferrum-rv supply zero-on-demand physical memory within its present 1 GiB
aperture, and what would it take to expose a larger aperture separately?
The maintainer prefers exploring Candidate 2 with transparent backing
(Candidate 3A), preserving all `u64` frame budgets and distinguishing EVM
exceptions from host resource failures. Candidate 1 can reject a high-budget
frame at admission even if it would touch very little memory. The other
Phase 2A design decisions remain open. [Phase 2A alternatives and decision brief](first-memory-architecture.md#maintainer-decision-brief)

The CLI currently uses `u64::MAX` when the caller omits a budget. An
admission ceiling for memory-bearing images would reject that default even
for small successful accesses. [Ferreth CLI](../../crates/ferreth-compiler/src/main.rs#L115-L134)

## Hypotheses and method

Host pages should be transparent to RV64 instructions if every CPU and device
access already goes through a byte-addressable boundary. Recoverable allocation
failure was expected to require a wider host-side path. Compare the two Git
trees, inventory callers and fixed bounds, and trace access, setup and error
paths. Check the tracked device tree independently. This phase uses source
inspection and read-only checks. It includes no emulator runs or resource
measurements.

## Results

### Checkout and dependency baseline

The sibling `/Users/valkyrie/eth/ferrum-rv` is the sole registered worktree.
Its clean branch `ferrum-rv` is at `bfcb5a13ee8eab37f629178d18e26663688f7db3`
(tree `bd9f107fee768d56efab98a69e3e1944f06a0ccd`), equal to the local tracking
ref `origin/ferrum-rv` for the fork. Local `upstream/main` (d0iasm/rvemu) and
`origin/main` are both `f55eb5b376f22a73c0cf2630848c03f8d5c93922`.
The current branch has five commits unique to it and upstream has 37 unique
commits. These are local tracking refs. Live remote heads were not queried.

The tag peels to the lockfile revision. The Cargo Git checkout has that HEAD
and a clean tracked tree, with Cargo's untracked `.cargo-ok` marker. Local
ferrum-rv is two commits ahead of the pin (`5818459`, `bfcb5a1`). The 11 changed
paths are documentation, audit captures and a standalone Ferreth qualification
probe. `src/`, `lib/`, `tests/` and both Cargo files are identical. The pinned
source references below therefore also describe the local production code.

### Memory paths and blast radius

| Boundary | Source-derived behavior and dependencies |
|---|---|
| DRAM | `Dram` exposes `dram: Vec<u8>`. `new` creates 1 GiB of logical zero bytes. `initialize` records the binary length in a private `code_size` field with no reader and splices the prefix, leaving the suffix intact. An oversize direct initialization panics through the splice. `read` and `write` use contiguous slices internally, after `access_range` checks width, base, checked end, aperture and vector length. The supported widths are 8, 16, 32 and 64 bits, assembled little-endian. `write` validates before touching the slice. [DRAM definition and all five methods](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/dram.rs#L9-L72) |
| Bus and construction | `Bus` privately owns one `Dram`. Four methods touch it directly: `with_uart_input`, `initialize_dram`, `read` and `write`. `DRAM_BASE` is public and `DRAM_END = DRAM_BASE + DRAM_SIZE` is private. Dispatch uses `[0x80000000, 0xc0000000)` and DRAM checks the full width. `Emulator::new` / native `new_headless` construct a fresh `Cpu`, bus and DRAM. `Emulator::initialize_dram` delegates to the bus. `reset` delegates to CPU reset and preserves memory. [Bus](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/bus.rs#L42-L113) · [Emulator](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/emulator.rs#L16-L56) · [CPU construction/reset](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/cpu.rs#L245-L278) |
| CPU, fetch and translation | `Cpu::{read,write}` translate then use the bus. Integer, floating-point and compressed memory instructions use these helpers. `execute` first fetches 16 bits, then the selected path fetches 16 or 32 bits. `fetch` maps bus errors to `InstructionAccessFault`. The existing Sv39 page-table walk reads PTEs through the bus when translation is enabled. Machine mode bypasses it. Host backing pages sit below the bus and require no emulated MMU changes, guest page tables or RV64 allocator. [Translation and PTE reads](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/cpu.rs#L369-L410) · [Access and fetch](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/cpu.rs#L544-L621) · [General decoder](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/cpu.rs#L1204-L1540) |
| Atomics | `execute_general` handles word/doubleword AMOs and LR/SC via the same helpers, with natural-alignment checks and a CPU reservation set. AMOs are read/modify/write sequences under the current execution model. With power-of-two pages of at least eight bytes, aligned atomic operands fit within one host backing page. Preserve existing fault classes, reservation behavior and writeback ordering. [Atomic decoder](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/cpu.rs#L1540-L1703) · [Reservation invalidation on writes](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/cpu.rs#L553-L561) |
| Devices and DMA | The bus dispatches ROM and CLINT/PLIC/UART/Virtio MMIO separately. Virtio is the DRAM client among devices. `VirtqDesc::new`, `VirtqAvail::new` and active `Virtio::disk_access` use physical bus reads/writes for descriptors, rings, bytewise payload and completion. `VirtqueueAddr::new` computes legacy queue addresses from device registers. The disk Vec is separate from DRAM. DMA is a sequence of accesses and may already leave earlier effects on error. `check_pending_interrupt` currently calls `disk_access(...).expect(...)`. [MMIO](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/bus.rs#L12-L40) · [Queue and descriptors](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/devices/virtio_blk.rs#L161-L263) · [DMA](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/devices/virtio_blk.rs#L575-L671) · [Interrupt call site](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/cpu.rs#L306-L325) |
| Address consumers | `XRegisters::new` sets initial `sp` to `DRAM_BASE + DRAM_SIZE`. Native CLI `main`, Wasm `emulator_start`, the crate doctest and `rv64_user` fixtures use `DRAM_BASE` for entry. The seven boundary tests exercise derived ends. The ROM generator and tracked DTS/DTB separately advertise **128 MiB** from the same base. That boot discovery contract already differs from the 1 GiB bus. [Initial SP](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/cpu.rs#L75-L82) · [CLI](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/lib/rvemu-cli/src/main.rs#L83-L97) · [Wasm](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/lib/rvemu-wasm/src/lib.rs#L92-L132) · [Doctest](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/lib.rs#L4-L26) · [Native ISA harness](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/tests/rv64_user.rs#L8-L39) · [Boundary tests](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/tests/dram_boundary.rs#L45-L211) · [ROM DTS](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/rom.rs#L77-L80) · [Tracked DTS](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/rvemu.dts#L60-L63) |
| Direct vector consumers | Within production Rust, only `dram.rs` needs the contiguous Vec. Seven legacy Wasm fixture files have **98** direct `bus.dram.dram.splice` sites, already incompatible with private `Bus::dram`. Counts are `rv32f` 26, `rv32i` 37, `rv32m` 8, `rv64d` 6, `rv64f` 4, `rv64i` 12 and `rv64m` 5. `rv32d` and `exception` use `DRAM_BASE` with older emulator entry points. The Makefile leaves browser tests disabled. Public exposure through `pub mod dram` makes removal or retyping of the field a Rust source-breaking change for downstream callers. Consumers beyond these two checkouts were not inventoried. [Wasm fixture sources](https://github.com/josemariasosa/ferrum-rv/tree/193d7acc25321b19d45fc742c1884beea698db50/lib/rvemu-wasm/tests) · [Example splice](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/lib/rvemu-wasm/tests/rv64f.rs#L12-L23) · [Public exports](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/lib.rs#L34-L42) · [Makefile](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/Makefile#L11-L18) |
| Ferreth executor and guest | `RvemuExecutor` imports the base, duplicates 1 GiB, publishes base/end constants and prevalidates host spans and aligned entry/exit PCs. `load_code` copies to a Vec for the infallible loader. `read_memory` and `write_memory` loop through byte bus accesses. `execute_until` steps `Cpu::execute` with no peripheral loop, stringifies execution faults, counts only successful steps and observes exit before fetch. Canonical orchestration creates a fresh executor per frame and initializes code, sentinel, metadata and operand stack. `execution.rs` derives arithmetic scratch addresses from the base. The layout separately hardcodes code/sentinel, metadata, operand stack, unassigned space and native stack bounds. [Adapter](../../crates/ferreth-compiler/src/rv64/executor/rvemu.rs#L15-L165) · [Trait and errors](../../crates/ferreth-compiler/src/rv64/executor/mod.rs#L59-L172) · [Orchestration](../../crates/ferreth-compiler/src/orchestrator.rs#L294-L331) · [Scratch addresses](../../crates/ferreth-compiler/src/execution.rs#L16-L18) · [Layout](../../crates/ferreth-compiler/src/rv64/memory.rs#L94-L104) |

The tracked Rust symbol scan found **19 files**, including the standalone audit
probe, both frontend entry points, nine legacy Wasm test files and the two
native integration test files. The direct backing change alone is one production
file and five existing DRAM methods, with one incompatible public field. The
fallible variant reaches at least six core files (`dram`, `bus`, `cpu`,
`exception` or a dedicated error module, `emulator`, `devices/virtio_blk`)
and both frontend execution paths if supported there. The relevant contracts
are construction, image loading, physical bus read/write, CPU fetch/step,
DMA/interrupt service and `Emulator::start`. In Ferreth the minimum typed
integration is the adapter and `ExecutorError`, plus the manifest/lockfile and
tests upon a future authorized adoption. Existing orchestrator and guest I/O
wrappers already carry `ExecutorError`. The adapter boundary tests and AUD-008
tests use its base/end constants. [Executor tests](../../crates/ferreth-compiler/tests/rv64_executor.rs#L175) · [AUD-008 tests](../../crates/ferreth-compiler/tests/aud008_abyss.rs#L217) · [Error conversion](../../crates/ferreth-compiler/src/orchestrator.rs#L93-L159)

ADR-001's inclusive-end description records the old backend defect. The Git
pin has the AUD-008 fix. Keep its half-open range and load, store/AMO and
instruction fault behavior. ADR-001's host-error ownership and ADR-002's
full-budget entry point still apply. [ADR-001 layout](../adr/001-evm-guest-state-abi.md#initial-rvemu-physical-layout) · [ADR-001 error handling](../adr/001-evm-guest-state-abi.md#7-error-handling) · [ADR-002 execution interface](../adr/002-cancun-evm-gas-metering.md#execution-and-compiler-interfaces) · [AUD-008 qualification](aud008-abyss.md)

### Backing alternatives

| Backing | Lookup, initialization and fragmentation | Failure and targets |
|---|---|---|
| Current contiguous Vec | Constant-time offset and one contiguous span, including page crossings. One zeroed 1 GiB logical buffer at construction. No software page slack or index. Native allocator/OS policy determines how much is resident. | Stable Rust, no new dependency. `vec!` allocation is infallible at the API level. A fallible reservation could handle allocator refusal before zeroing, subject to OS overcommit. On Wasm the whole Vec must fit available linear memory. [Vec guarantees and reservation](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.try_reserve_exact) |
| Fixed pages in `BTreeMap<u64, _>` | `O(log P)` lookup for `P` materialized pages, with ordered iteration and tree node overhead. Allocate and zero a page on first write or image load. Absent reads return zero without insertion. One isolated byte can cost a full page. Split cross-page ranges and use one lookup per touched page. | Native/Wasm std with no new dependency. Stable `BTreeMap` has no fallible node reservation. Its experimental `try_insert` reports occupied keys. Fallible page allocation alone leaves map-node OOM uncovered. [BTreeMap API](https://doc.rust-lang.org/stable/std/collections/struct.BTreeMap.html#method.try_insert) |
| Fixed pages in `HashMap<u64, _>` | Expected constant-time lookup with hashing/probing, collision-sensitive worst case and spare bucket overhead. Same zero, page slack and split rules as the tree. Table growth can temporarily raise memory use. | Native/Wasm std with no new dependency. `try_reserve` can preflight table growth and a separate fallible Vec reservation can preflight each page buffer. `wasm32-unknown-unknown` lacks per-instance randomized hash seeding as on native, so qualify guest-chosen sparse patterns on that target. [HashMap reservation](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.try_reserve) · [Rust Wasm target](https://doc.rust-lang.org/nightly/rustc/platform-support/wasm32-unknown-unknown.html) |
| Anonymous native virtual mapping | Reserve one contiguous virtual region and address by offset. OS supplies zero contents and handles first-touch faults at native page granularity. Cross-page accesses use the same checked span. Include native page slack, page tables and mapping metadata. | Unix `mmap`/`munmap` needs target-specific unsafe bindings or an approved dependency, with other native targets requiring their own implementation. Mapping failure can be returned, while first-touch failure under overcommit can signal or terminate the process. Browser Wasm lacks this syscall path. Linear-memory growth is contiguous and subject to embedder limits. [Linux mmap](https://man7.org/linux/man-pages/man2/munmap.2.html) · [Darwin mmap](https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/mmap.2.html) · [Wasm memory growth](https://www.w3.org/TR/2026/CRD-wasm-core-2-20261208/#exec-memory-grow) |

## Findings and proposed increments

### A. Fixed 1 GiB aperture

- **RF-049 — Sparse backing can stay below the physical bus.** Start a
  separately authorized ferrum-rv prototype with an empty standard `HashMap`,
  `u64` page indices, and 4 KiB as a provisional page size. Keep the existing
  base/end, initial SP, MMIO dispatch and advertised boot memory. Validate the
  full span before splitting, synthesize zero for missing reads and materialize
  only written/loaded pages. Reserve map entries and stage all missing zeroed
  pages before publishing page entries or modifying any payload. Load a binary
  by page chunks after whole-prefix validation and preflight, preserving old
  suffix bytes on reload. Decide how to migrate public Vec callers and expose
  checked initialization. Retain a contiguous comparison path for qualification.
- **RF-050 — Typed failure is the broader change.** Separate recoverable
  allocation or page-quota failure from architectural `Exception` before
  propagation through bus, step and the full-system loops. Preserve fetch's
  remap for architectural bus faults and send resource failures to the host
  without guest trap publication. Replace the DMA panic path for resource
  failures. Preflight host buffer writes as a single span if the API promises
  all-or-nothing behavior. For bytewise DMA, define the completion boundary
  explicitly. A resource stop during a sequence can leave internal effects,
  so the host must surface failure and withhold a completed guest result.
  Use a deterministic page quota or allocation-failure injection to exercise
  the error path. The policy must define which allocator refusals are recoverable
  and the limits of any guarantee under host overcommit or process exhaustion.
- **Ferreth impact.** A backing-only substitution with compatible APIs would
  require a future pin update and qualification. Typed failures additionally
  require the adapter to map construction, image loading, host I/O and CPU-step
  failures into an executor resource error. Account for the adapter's own Vec
  copy and future extraction allocations if included in the guarantee.
  Current generated instructions, guest ABI and CPU instruction semantics
  can stay as they are. The capacity, guest charging and return publication
  proposals in Phase 2A are separate from this backing substitution.

### B. Extended or configurable aperture

- **RF-051 — Address capacity is an independent contract.** In ferrum-rv,
  retain the current default and pass one checked `u64` base/size or exclusive
  end through construction, bus routing and DRAM range validation. Keep host
  `usize` conversion to page-local or actual buffer lengths. Update or expose
  default versus instance bounds, decide whether initial SP tracks the top,
  and decide how larger boot guests discover usable memory via the ROM/DTS/DTB.
  Check supported physical address widths and legacy Virtio PFN/guest-page-size
  limits if high memory is exposed to paged guests or devices. CPU decode and
  instruction semantics can remain unchanged for addresses already representable
  by the execution model. [ROM construction](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/rom.rs#L112-L159) · [CPU translation](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/cpu.rs#L385-L543) · [Virtio address calculation](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/devices/virtio_blk.rs#L161-L182)
- **Ferreth impact.** Use the actual instance bounds in adapter I/O and PC
  checks, with compatibility for existing public default constants. A larger
  physical aperture can run existing images with identical bytes and ABI if
  it covers their layout and preserves required initialization. Using more space
  for EVM memory additionally needs an approved disjoint logical window. The
  present native-stack reservation interrupts a contiguous window starting at
  `0x80109000`. A larger window could relocate that reservation or start above
  it. Either choice needs a layout/ABI decision, checked address construction
  and verification of any generated bounds/base or host-supplied capacity.
  Full `u64` gas can theoretically fund about 3.11 TB of logical EVM memory.
  Sparse backing changes how many pages are allocated, while candidate 2 still
  needs affordability-before-capacity checks and an independent output limit.
  [Phase 2A capacity analysis](first-memory-architecture.md#quantitative-memory-and-gas-analysis) · [ADR-001 reservations](../adr/001-evm-guest-state-abi.md#initial-rvemu-physical-layout)

## Qualification and measurements

These requirements were identified in Phase 0. The Phase 1 section records
the completed subset. Test the same guest inputs on the pinned contiguous
backend and candidate where their contracts overlap.

| Finding | Inputs and required observations |
|---|---|
| RF-049, bytes and lifecycle | Read virgin addresses at base, an interior hole and end minus one. Expect zero with no materialized pages. At a page edge exercise 1/2/4/8-byte widths at aligned and valid unaligned positions, with both pages absent, either absent and both present. For `0x0102030405060708` at a page edge minus three, expect bytes `08 07 06` before the edge and `05 04 03 02 01` after it. Check surrounding bytes and low-width truncation. Load a patterned image longer than one page, reload with a shorter prefix, reset, and create two independent emulators after dirtying one. Check retained suffix on reload/reset and pristine bytes in the other emulator. |
| RF-049, limits and execution | Check each supported width at first/last valid start, one byte past fit, at the exclusive end and with overflowing addresses. Check below base and unsupported width. Require existing architectural fault classes and unchanged valid bytes after a rejected write. Compare a 32-bit instruction beginning two bytes before a page boundary, a compressed fetch, absent-page zero/illegal instruction, exact-end and straddling fetches. Run LR/SC and AMO.W/.D on a virgin page and near a page edge, with successful/failed reservations, misalignment and out-of-range cases. Compare registers, memory, trap/cause and completed steps. Exercise a physical PTE read and cross-page Virtio descriptor/payload transfers in both directions, including status and used ring. |
| RF-050, resources | Inject page-buffer and table-reservation failures on first touch and on the second missing page of a write or binary load. Verify unchanged bytes, no published partial page set for the rejected operation and typed host failure. Exercise setup, CPU store/AMO/SC, DMA and host I/O propagation. Keep guest EVM OOG distinct from allocation and affordable-capacity failure. For a later Candidate 2 implementation, pair one-short and exact expansion gas on the same over-capacity range and require EVM OOG versus host resource failure, with no completed frame result on the host failure. |
| RF-051, aperture | Exercise default and larger configurations, an access immediately above the old end and at the new end, overflow in configuring the aperture, guest entry/stack compatibility, MMIO routing and any advertised memory change. Check high-address page keys on native/Wasm and low-page isolation, then verify protected layout and output bounds when Ferreth adopts a larger logical window. |

Run ferrum-rv's DRAM and RV64 ISA suites (`cargo test --frozen -p rvemu`),
native CLI and Wasm core build checks, and selected executable browser tests
through the public memory boundary before claiming browser compatibility.
Existing AUD-008 evidence has 92 native tests and a Wasm core compile check.
Browser packaging and the prior xv6 limitation remain recorded there. A DMA
fixture can qualify the changed memory path independently of that xv6 issue.
On Ferreth adoption, run workspace formatting, compilation, lint and tests,
including `rv64_executor`, `aud008_abyss`, guest memory/result, frame gas,
final image and Cancun conformance. Keep the Phase 1 memory specimens available
for later opcode work. [Ferrum-rv regression evidence](https://github.com/josemariasosa/ferrum-rv/blob/bfcb5a13ee8eab37f629178d18e26663688f7db3/docs/AUD-008-CLOSURE.md#redgreen-and-regression-evidence) · [Retained compatibility limits](https://github.com/josemariasosa/ferrum-rv/blob/bfcb5a13ee8eab37f629178d18e26663688f7db3/docs/AUD-008-CLOSURE.md#compatibility-evidence-and-retained-limitations) · [Phase 1 specimens](first-memory-reference.md#results)

Compare cold construction, binary loading, sequential instruction fetch,
random reads/writes, first touch, repeated cross-page accesses, dense and
scattered writes, and end-to-end Ferreth fixtures under the same toolchain,
build profile and initial conditions. Report construction and execution times
independently and compare retired guest steps. Record logical aperture bytes,
materialized payload (`P × page size` for software pages), index/page allocator
overhead and slack, host virtual reservation and actual current/peak RSS at
construction, after workload and after drop. For example, 4 KiB pages give
262,144 possible slots in 1 GiB and a single isolated write materializes
4,096 payload bytes under that design. Neither figure measures RSS. Use fresh
processes and repeat samples to distinguish allocator retention from live pages.
For Wasm record runtime/engine, linear-memory size and growth or refusal, with
isolated host RSS when measurable. `Rom::new` creates DTS/DTB files and invokes
`dtc` on native, so use isolated working directories and measure DRAM itself
as well as full construction. Phase 0 established no performance or memory savings.
[ROM initialization](https://github.com/josemariasosa/ferrum-rv/blob/193d7acc25321b19d45fc742c1884beea698db50/src/rom.rs#L112-L159)

## Conclusions and review decisions

**Pursue A as a bounded ferrum-rv prototype after review. Defer B.** The fixed
aperture gives a way to test an Ethereum-agnostic improvement independently
of guest memory semantics. A standard-library HashMap is the first candidate
because allocation for its page index can be reserved fallibly on stable Rust.
Measure against the Vec before selecting a default. Defer extending the
aperture until measured workloads or an approved Ferreth memory profile
justify it and the failure path is qualified.

At Phase 0 review, the maintainer authorized the bounded fixed-aperture
experiment. Public Vec migration, production adoption and comprehensive
error recovery remain separate decisions. The Phase 2A ABI, arithmetic,
verification and output decisions remain with the maintainer.

## Reproduction

From Ferreth, inspect the lockfile and run `git status --porcelain=v2 --branch`.
From the sibling ferrum-rv checkout, the read-only checks used were:

```sh
git status --porcelain=v2 --branch
git worktree list --porcelain
git remote -v
git rev-parse HEAD 'HEAD^{tree}' 'ferrum-rv-v0.1.1^{}' upstream/main
git rev-list --left-right --count HEAD...origin/ferrum-rv
git rev-list --left-right --count HEAD...upstream/main
git log --oneline --left-right ferrum-rv-v0.1.1...HEAD
git diff --name-status ferrum-rv-v0.1.1 HEAD
git diff --exit-code ferrum-rv-v0.1.1 HEAD -- src lib tests Cargo.toml Cargo.lock
git ls-files -z '*.rs' | xargs -0 rg -l '\b(Dram|DRAM_SIZE|DRAM_BASE|DRAM_END)\b|\.dram\b'
git ls-files -z '*.rs' | xargs -0 rg -c -F 'bus.dram.dram'
fdtget -t x rvemu.dtb /memory@80000000 reg
```

The scoped diff exited zero. The scans found 19 Rust paths and 98 legacy
splice sites. `fdtget` printed `0 80000000 0 8000000`, confirming the 128 MiB
device tree region. The host was Darwin arm64 with Rust and Cargo 1.98.1.

## Phase 1 — Fixed-aperture prototype review

The initial candidate was developed on `experiment/the-hollow` from
`bfcb5a13ee8eab37f629178d18e26663688f7db3` in the linked worktree
`/Users/valkyrie/eth/ferrum-rv-the-hollow`. The experiment tests whether a
selectable sparse backing can preserve the pinned contiguous behavior and
expose allocation failure as a host failure without redesigning execution
interfaces.

### Implementation and failure contract

| Files | Change |
|---|---|
| `src/dram.rs` | `Dram::new_sparse` selects an initially empty standard `HashMap<usize, Vec<u8>>` with 4 KiB pages inside private backing state. `access_range` checks the full span before all reads and writes. Reads copy only present page chunks into zeroed output. Writes and binary loads reserve the index and stage all missing zeroed buffers before inserting pages or changing guest bytes. Little-endian access and prefix-only binary reload are preserved. The public `dram: Vec<u8>` remains available on the existing contiguous `Dram::new` path. |
| `src/bus.rs`, `src/cpu.rs`, `src/emulator.rs` | Public `Emulator::new_sparse` is the experiment entry point. It supplies private per-instance `Dram` through the constructor chain. It has headless UART input semantics on native. The existing constructors select the Vec. Bus routing, reset behavior, DRAM constants, initial SP and CPU execution paths retain their prior behavior. |
| `src/dram/tests.rs`, `tests/sparse_dram.rs`, `tests/rv64_user.rs` | Allocation-failure and materialization witnesses, a release resource probe, focused cross-backing regressions and an ISA fixture harness that compares both backings. |

An invalid access still returns its architectural fault before allocating or
mutating memory. Oversize direct image loading is a host panic. Sparse page
index, staging and page-buffer `try_reserve` errors are recognized internally.
The public prototype path emits a diagnostic to native stderr and aborts the
process. CPU stores, image loading and other callers receive no success or
architectural trap for that failure. The abort also prevents resumption after
a DMA sequence that may have already completed earlier accesses. Per-access
preflight preserves visible bytes and page membership on an allocation error.
It may leave extra capacity in the table before termination. Whole-DMA
transactionality, host overcommit or asynchronous process kill, unrelated
allocator paths and recovery in a Wasm embedder remain outside qualification.
The Wasm core build confirms target compilation only.

### RED/GREEN and compatibility evidence

The new integration tests were compiled first on the unchanged branch point.
After supplying a copy of the sibling's existing ignored `Cargo.lock`, the
build failed with three `E0599` errors for the missing `Emulator::new_sparse`
constructor. With the prototype, all five executed and passed. This was a
compile RED for a new interface and a behavioral GREEN against both backings.

| Finding | Executed evidence |
|---|---|
| RF-049 | Five focused differential tests cover 8/16/32/64-bit little-endian byte lanes at page edges, both absent/mixed backing, entire-span rejection and preserved tail bytes. They cover a `0x0102030405060708` store and read starting three bytes before a page edge, patterned multi-page binary load, shorter and empty reload, reset and independent instances. An initial `c.nop` and four RV64 atomic instructions exercise cross-page fetch, virgin `lr.d`, successful `sc.d`, failed `sc.d`, `amoadd.d` and final value 14. A Virtio round trip crosses payload pages in each direction and checks status, used-ring index and bytes. The directed DMA test uses the device's physical-bus path without booting xv6. |
| RF-049, existing suites | All seven original AUD-008 DRAM boundary regressions passed. All 84 ISA fixture tests passed on both backings, with matching terminal PC and all 32 integer registers as well as the original `a0` and mode checks. The native doctest passed. |
| RF-050 | Three native unit tests passed. Virgin and rejected accesses materialized no pages. A synthetic failure at page 2 while staging a write over pages 0–2 preserved the prior byte `0x5a` and sole mapped page. Separate child processes for multi-page image initialization and a cross-page RV64 `sd` both terminated by signal with the expected resource diagnostic. Injection exercises the failure path without exhausting the host. |
| RF-051 | Deferred. Focused tests verify the original exclusive end and initial `sp` at `0xc0000000`. No new aperture configuration was exercised. |

`cargo fmt --all -- --check`, `git diff --check`, native CLI `cargo check`,
and the Wasm core `cargo check` passed. Unmodified Clippy failed on three
baseline diagnostics reproduced in a pristine copy: two `bad_bit_mask`
findings in `virtio_blk.rs` and one `unused_io_amount` in `uart_cli.rs`.
Clippy passed with only those two lint classes allowed for the invocation.
The existing unused `VirtqAvail::flags` warning remains. Browser fixtures,
nightly packaging, xv6 boot and Ferreth on the experimental backend were
outside this run. Ferreth's production pin is untouched.

### Initial resource measurements

Three fresh release processes per backing on Darwin arm64, Rust and Cargo
1.98.1, native page size 16 KiB. The probe uses headless emulators for both
backings and includes ROM and `dtc` in construction time. It loads 8 KiB of
RV64 code and retires 262,144 alternating `sd` and `ld` instructions through
the CPU at a data address three bytes before a 4 KiB boundary. It then writes
and verifies one byte at each of 256 addresses spaced 2 MiB apart. The numbers
below are the raw stage times in microseconds, rounded to three decimals, and
sampled whole-process RSS in KiB from `ps`. Each cell lists samples 1–3.

| Stage | Vec time (µs) | Sparse time (µs) | Vec RSS (KiB) | Sparse RSS (KiB) |
|---|---:|---:|---:|---:|
| Before construction | — | — | 2416 / 2416 / 2416 | 2416 / 2416 / 2416 |
| Construction | 1795.416 / 1673.250 / 1622.333 | 2098.708 / 1735.833 / 1967.750 | 2480 / 2464 / 2464 | 2448 / 2448 / 2448 |
| Binary load | 5.666 / 5.333 / 5.084 | 3.625 / 2.333 / 12.833 | 2496 / 2480 / 2480 | 2464 / 2464 / 2480 |
| RV64 execution | 4927.916 / 5784.500 / 5219.792 | 11981.667 / 11891.125 / 19208.041 | 2544 / 2528 / 2528 | 2480 / 2480 / 2496 |
| Scattered writes and reads | 322.958 / 338.709 / 336.708 | 112.791 / 84.875 / 101.000 | 6640 / 6624 / 6624 | 3568 / 3568 / 3584 |
| Drop | 2.416 / 2.375 / 2.542 | 9.375 / 6.834 / 9.000 | 6640 / 6624 / 6624 | 3568 / 3568 / 3584 |

Logical address capacity was 1,073,741,824 bytes for both. The Vec's length
and reported capacity were each 1,073,741,824 bytes after construction,
with native RSS at about 2.4 MiB at that point. Sparse payload and summed
page-buffer capacity were both 0 at construction, 8,192 bytes after loading,
16,384 after execution and 1,064,960 after scattered writes. Corresponding
materialized page counts were 0, 2, 4 and 260. `HashMap::capacity()` reported
0, 3, 7 and 448 entries. At the last stage, the key and Vec handle occupy
32 bytes per slot on this host, giving a 14,336-byte lower bound based on the
reported capacity. Exact bucket/control-byte size, allocator metadata,
temporary staging overhead and OS page rounding were not measured. RSS
includes all process memory. Post-drop samples did not fall during the
immediate observations. These are stage snapshots and cannot establish peak
RSS or allocator retention alone.

The scattered workload had a median RSS of 6,624 KiB for the Vec and 3,568
KiB for sparse DRAM. The execution loop's median elapsed time was 5.220 ms
and 11.982 ms respectively. Construction measurements include `dtc` and
show no startup advantage for this fixture. The native Vec's low initial
RSS confirms that its length is a poor proxy for resident memory. These
results describe the exercised traces and host only.

### Reproduction and handoff

Start in the experimental worktree. `Cargo.lock` is ignored by ferrum-rv and
was copied from the sibling checkout before any frozen builds. Its SHA-256
is `25754785b4b6da23bf7d129c77d06ddc2720c038d29f4bb5fb495a55c89b2c47`.
The runtime test executables ran serially in temporary working directories
to isolate files emitted by `Rom::new`. To recreate the probe, build the
unit-test executable in release mode and run it from an empty working
directory with permission to read the process RSS through `ps`.

```sh
cargo test --frozen -p rvemu --no-run --message-format=json > /tmp/hollow-debug.json
cargo test --frozen --release -p rvemu --lib --no-run --message-format=json > /tmp/hollow-release.json
cargo check --frozen -p rvemu-cli
cargo check --frozen --target wasm32-unknown-unknown -p rvemu --lib
cargo clippy --frozen -p rvemu --lib --tests -- -A clippy::bad_bit_mask -A clippy::unused_io_amount
```

Run each debug `compiler-artifact` with a non-null `executable` and a test
profile using `--test-threads=1`. The doctest was run with
`cargo test --frozen -p rvemu --doc` in a temporary copy of the manifest,
lockfile and source, including `lib/` workspace members. For the release probe
use the `rvemu` unit-test executable from the release JSON.

```sh
FERRUM_HOLLOW_BACKING=vec "$test_executable" --ignored --exact dram::tests::sparse_dram_resource_probe --nocapture
FERRUM_HOLLOW_BACKING=sparse "$test_executable" --ignored --exact dram::tests::sparse_dram_resource_probe --nocapture
```

The `HOLLOW` columns are stage, elapsed nanoseconds, payload bytes, summed
payload-buffer capacity, materialized sparse pages, index entry capacity and
RSS KiB. Alternate backing order across three pairs of fresh processes. An
initial sandboxed run failed because it could not execute `ps`. The six
reported runs used approved access to collect RSS.

**Review recommendation.** The prototype is credible as an opt-in backend
for eventual Ferreth evaluation. Keep the contiguous default and current
Ferreth pin at this checkpoint. Before any adoption, qualify representative
Ferreth-generated images and decide whether host abort is acceptable for that
use. The source and measurements establish no compiler blocker. Defer general
emulator recovery and aperture expansion unless a concrete Ferreth workload
requires them. First Coin Phase 2B remains a separate maintainer decision.

## Experimental acceptance and pull request

The maintainer accepted the bounded capability for formal review as explicit
opt-in DRAM at the existing 1 GiB aperture. Contiguous DRAM remains the
default, the implementation remains Ethereum-agnostic, and native host
termination on sparse allocation failure is accepted for the experiment.
Aperture expansion, comprehensive resource recovery and performance tuning
remain deferred. Ferreth compiler work remains the priority.

Ferrum-rv commit `d9c5e3d07701b754482a13ede0b2995c0d4afbe2` contains the
implementation, tests, release notes and both raw sampling sets. The branch
`experiment/the-hollow` is pushed to `josemariasosa/ferrum-rv` for review
against that fork's `ferrum-rv` branch at
`bfcb5a13ee8eab37f629178d18e26663688f7db3`. At PR submission, the primary
checkout was clean on the integration branch and independent review was pending.
[Pull request #1](https://github.com/josemariasosa/ferrum-rv/pull/1) · [Proposed release notes](https://github.com/josemariasosa/ferrum-rv/blob/d9c5e3d07701b754482a13ede0b2995c0d4afbe2/docs/RELEASE-NOTES-v0.2.0.md)

The review traced the existing constructors to the contiguous Vec and the new
`Emulator::new_sparse()` constructor to independent page backing. Whole-span
validation precedes sparse access. Sparse writes reserve and stage all missing
pages before modifying guest bytes. Checked resource failures abort at the
host boundary. The direct public `Dram::dram` Vec on default construction
remains available. Native opt-in instances use headless UART input settings.

Requalification in an isolated copy passed all 100 native tests, including
the 84 differential ISA fixtures, the image-load and RV64-store abort
witnesses, and the native doctest. Native CLI and Wasm core compilation,
formatting and diff checks passed. Clippy passed with the two inherited
lint classes allowed for the invocation. Browser execution, browser
packaging, xv6 boot and Ferreth using the experiment remain outside this run.
The three-pair release rerun measured median scattered-write RSS of 6,608
KiB for Vec and 3,568 KiB for sparse, with median RV64 trace times of 5.159 ms
and 11.970 ms respectively. The fork retains all 72 raw stage observations.
[Raw release probe output](https://github.com/josemariasosa/ferrum-rv/blob/d9c5e3d07701b754482a13ede0b2995c0d4afbe2/research/the-hollow/measurements.tsv)

After PR approval, integration and separate release approval, the proposed
disposition is an annotated Git tag `ferrum-rv-v0.2.0` on the accepted
integration revision. The inherited Cargo package stays `rvemu` `0.0.11`,
consistent with the existing fork tags. Ferreth's existing
`ferrum-rv-v0.1.1` pin remains unchanged and First Coin Phase 2B remains
unauthorized.

## Independent approval and integration

On 2026-12-15, the maintainer recorded the independent **APPROVE** verdict for
PR #1 and authorized integration of head
`d9c5e3d07701b754482a13ede0b2995c0d4afbe2` onto `ferrum-rv` base
`bfcb5a13ee8eab37f629178d18e26663688f7db3`. The reviewer inspected the full
diff, reproduced all 100 native test items, verified native CLI and Wasm core
compilation, and confirmed the inherited Clippy diagnostics on the base.
The verdict was supplied in the maintainer handoff. The pre-merge GitHub
check reported the approved revisions, a clean merge state and a mergeable
PR. Its review decision and check rollup were empty at that check.
[Pull request #1](https://github.com/josemariasosa/ferrum-rv/pull/1)

The independent review deferred three non-blocking maintenance findings:

- The ISA test harness does not explicitly distinguish successful termination
  from its 10,000-cycle cutoff.
- Public DRAM method documentation could clarify process-abort behavior.
- The inherited Clippy diagnostics remain in the UART and Virtio code.

### Merge and post-merge qualification

GitHub merged PR #1 at `2026-12-15T17:48:12Z` as
`552f7f9ca0894bedaa683d220bb20a0ce3606c41`. The ordered parents are the
approved base `bfcb5a13ee8eab37f629178d18e26663688f7db3` and the approved
head `d9c5e3d07701b754482a13ede0b2995c0d4afbe2`. The merge and approved
head both have tree `e56f22761d78b03a18afb7c40ec6a1c73bbbab56`, and
`git diff --exit-code <approved-head> <merge>` returned zero. The primary
checkout fast-forwarded to the GitHub merge commit and matches `origin/ferrum-rv`.
The experimental branch and reviewed commit were retained.
[Merged PR #1](https://github.com/josemariasosa/ferrum-rv/pull/1) · [Merge commit](https://github.com/josemariasosa/ferrum-rv/commit/552f7f9ca0894bedaa683d220bb20a0ce3606c41)

The post-merge run used a temporary `git archive` of the merge commit on
macOS arm64 with Rust and Cargo 1.98.1 and the same frozen ferrum-rv lockfile
recorded above. The archive isolated generated ROM files from the checkout.

| Check | Result |
| --- | --- |
| `cargo test --frozen -p rvemu -- --test-threads=1` | 100 passed: 3 sparse DRAM unit tests, 7 boundary tests, 84 RV64 ISA tests on both backings, 5 differential tests and 1 doctest. The release-only resource probe was ignored by this invocation. |
| `cargo fmt --all -- --check` | Passed. |
| `git diff --check` and `git diff --cached --check` | Passed. The base-to-merge diff passed `git diff --check` as well. |
| `cargo check --frozen -p rvemu-cli` | Passed with inherited `VirtqAvail::flags` warning. |
| `cargo check --frozen -p rvemu --target wasm32-unknown-unknown --lib` | Passed with the same warning. Browser execution remains unqualified. |

The integration checkpoint proposed an annotated `ferrum-rv-v0.2.0` Git tag
on the verified merge commit, with the inherited Cargo package `rvemu`
at `0.0.11`. The maintainer accepted the post-merge qualification and
authorized that release.

## v0.2.0 publication and Ferreth checkpoint

GitHub published **ferrum-rv v0.2.0 — The Hollow** at
`2026-12-15T17:55:05Z` as release ID `483653342`. The release uses the
committed notes with the publication status and data link updated and the
existing deferred findings listed. [GitHub release](https://github.com/josemariasosa/ferrum-rv/releases/tag/ferrum-rv-v0.2.0) · [Committed notes](https://github.com/josemariasosa/ferrum-rv/blob/552f7f9ca0894bedaa683d220bb20a0ce3606c41/docs/RELEASE-NOTES-v0.2.0.md)

| Release identity | Verified value |
| --- | --- |
| Repository and release branch | `josemariasosa/ferrum-rv`, `ferrum-rv` |
| Annotated tag | `ferrum-rv-v0.2.0` |
| Tag object | `e6e9d99a44fad6e9e4404f21d81335ad7f92d053` |
| Peeled commit | `552f7f9ca0894bedaa683d220bb20a0ce3606c41` |
| Commit tree | `e56f22761d78b03a18afb7c40ec6a1c73bbbab56` |
| Package in the release tree | `rvemu` `0.0.11` |

The release branch's local and GitHub identities matched the approved
merge of PR #1. The tag was absent locally and remotely before creation.
Local object inspection verified the annotated tag type, peeled commit,
and tree before push. `git ls-remote` verified the annotated and peeled refs
after push. The GitHub API independently confirmed the tag object type,
its commit target, the commit tree, and the published release's tag, title,
body, and standard release status.

The release carries the post-merge evidence of 100 native tests, native
CLI and Wasm core compilation, formatting, and diff checks. Browser
execution and Ferreth dependency integration remain unqualified. The two
release-probe runs cover only the documented workload. Contiguous DRAM
remains the default. `Emulator::new_sparse()` remains experimental and
opt-in, with the existing 1 GiB aperture and RV64 semantics. Sparse
allocation failure terminates the host process, with a diagnostic when
available. The ISA harness cutoff, public DRAM abort documentation, and
inherited Clippy findings remain deferred.

**Next checkpoint — independent Ferreth dependency qualification.** Ferreth
still pins `ferrum-rv-v0.1.1` at `193d7acc25321b19d45fc742c1884beea698db50`.
The GitHub publication leaves the Cargo package version and Ferreth's
compiler and guest contracts unchanged. First Coin Phase 2B remains
unauthorized.

## Ferreth dependency qualification

The maintainer authorized qualification of the published release and a pin
update subject to successful validation. The Ferreth baseline was
`c3370a5138cdf187cf3949303d5b01f98f242b18` with tree
`feee70bc73e33671422582d5e00ee3f7a83d0295`. On that baseline the qualification
branch `qualify/ferrum-rv-v0.2.0` was created from a clean `main`, three
commits ahead of local `origin/main`.

### Identity and compatibility

GitHub's published release was read through `gh release view`. Live
`git ls-remote` returned annotated tag object
`e6e9d99a44fad6e9e4404f21d81335ad7f92d053` and peeled commit
`552f7f9ca0894bedaa683d220bb20a0ce3606c41`. The GitHub API returned a
commit target for that tag object and tree
`e56f22761d78b03a18afb7c40ec6a1c73bbbab56` for that commit. The local
annotated tag and resolved Cargo checkout agree with those identities.
[Published release notes](https://github.com/josemariasosa/ferrum-rv/releases/tag/ferrum-rv-v0.2.0)

| Item | A · v0.1.1 contiguous | B and C · v0.2.0 |
| --- | --- | --- |
| Manifest tag | `ferrum-rv-v0.1.1` | `ferrum-rv-v0.2.0` |
| Resolved `rvemu` | `0.0.11` at `193d7acc25321b19d45fc742c1884beea698db50` | `0.0.11` at `552f7f9ca0894bedaa683d220bb20a0ce3606c41` |
| Cargo.lock SHA-256 | `5d91d4bc0422ef1425c2d2538b904f927478642279ea82b0657f8ac4dfc76cdc` | `af5d159ed8de9e8f663bb7fb2902f9244d5c2451d2c1ed047ffa33e9873d94db` |

`cargo +1.98.1 update -p rvemu` replaced only the rvemu source line in
`Cargo.lock`. The initial offline invocation could resolve the old tag only.
Frozen Cargo metadata had 336 packages in both cases. After mapping the
expected rvemu source and checkout identities and the temporary workspace
roots, the resolution graph, dependencies and features matched. The sole
additional package metadata difference was rvemu's own `sparse_dram`
test target. The locked registry versions and checksums, including the
assembler and the Cancun REVM reference, are identical.

Source inspection confirms that ferrum-rv v0.2.0 still constructs
contiguous `Dram::new()` from Ferreth's native `Emulator::new_headless()`
and Wasm `Emulator::new()` calls. The native headless flag still disables
UART stdin. The existing 1 GiB aperture and public byte-bus operations
are retained. Ferreth's production adapter, compiler, guest ABI, gas,
and final-image verification source have no diffs.
[Constructor source](https://github.com/josemariasosa/ferrum-rv/blob/552f7f9ca0894bedaa683d220bb20a0ce3606c41/src/emulator.rs)

### Method and controls

All native comparisons used the same Ferreth source baseline and Rust,
Cargo and rustdoc 1.98.1 on Darwin arm64, with rustfmt 1.9.0, Clippy 0.1.98,
and DTC 1.8.1. A and B used unmodified compiler and executor source for
the frozen workspace suite. Every replay used one test thread, closed
stdin, and a disposable checkout to isolate ferrum-rv's generated device
tree files. A second native run added the same result observation to
A and B. C added only the one native constructor substitution to those
observations. The observation runs compare full image bytes, validated
terminal records and stacks, gas, sentinel and publisher PCs, and
completed RV64 instruction counts across configurations. The individual
AUD-008 child replays capture fault classifications and completed steps
outside the canonical Ferreth frame path.
[Commands and replay harness](../../research/the-hollow/ferreth/README.md)

### Contiguous validation

| Frozen validation or check | A · v0.1.1 contiguous | B · v0.2.0 contiguous |
| --- | --- | --- |
| `cargo +1.98.1 test --frozen --workspace --no-fail-fast -- --test-threads=1` with stdin closed and both opt-ins unset | 326 passed, 0 failed, 8 ignored, 0 measured, 0 filtered | 326 passed, 0 failed, 8 ignored, 0 measured, 0 filtered |
| `cargo +1.98.1 fmt --all -- --check` | Passed | Passed |
| `cargo +1.98.1 clippy --frozen --workspace --all-targets -- -D warnings` | Passed | Passed |
| `cargo +1.98.1 check --frozen --target wasm32-unknown-unknown -p ferreth-compiler --lib` | Passed | Passed |

The regular suite left `FERRETH_AUD002_ENDURANCE` unset and exercised
12 independent frames in the lifecycle regression. Ignored inventory
per workspace run:

| Tests | Count | Disposition |
| --- | ---: | --- |
| `push1_capacity_boundary`, `gas_capacity_boundary`, `pop_dup1_capacity_probe`, `push32_capacity_boundary` | 4 | Kept ignored. The Ghost capture separately executes exact accepted capacity images for its existing specimens. |
| `measure_symbolic_guest_capacity` | 1 | Kept ignored as the historical assembler experiment. |
| `capture_canonical_observations` | 1 | Replayed explicitly per configuration. |
| `run_laboratory`, `specimen_child` | 2 | Kept ignored in the workspace. Replayed all 19 children individually per configuration. |

One explicit A run of the historical `run_laboratory` parent produced
0 passed, 1 failed, 0 ignored, 0 measured and 1 filtered. It stopped at
`load_at_exclusive_end`, where it expected the old process panic (exit 101).
The child exited zero and reported `LoadAccessFault` with zero completed
instructions. The maintained `rv64_executor` regressions test the current
fault contract and passed on both contiguous pins. The individual child
replay preserves observations for the rest of the historical inventory.

### Three-way execution results

The table counts test items in pass / fail / ignored / measured / filtered
order. The focused runs are additional to the workspace counts.

| Native check | A · v0.1.1 contiguous | B · v0.2.0 contiguous | C · v0.2.0 sparse |
| --- | --- | --- | --- |
| Workspace replay with frame observations | 326 / 0 / 8 / 0 / 0 | 326 / 0 / 8 / 0 / 0 | 326 / 0 / 8 / 0 / 0 |
| Ghost identity capture, 63 specimens | 1 / 0 / 0 / 0 / 0 | 1 / 0 / 0 / 0 / 0 | 1 / 0 / 0 / 0 / 0 |
| AUD-008 children, 19 individually selected runs | 19 / 0 / 0 / 0 / 19 | 19 / 0 / 0 / 0 / 19 | 19 / 0 / 0 / 0 / 19 |
| Focused lifecycle, 12 frames at two native threads | 1 / 0 / 0 / 0 / 0 | 1 / 0 / 0 / 0 / 0 | 1 / 0 / 0 / 0 / 0 |
| Separate release endurance via `FERRETH_AUD002_ENDURANCE=1`, 5,000 frames at two native threads | 1 / 0 / 0 / 0 / 0 | 1 / 0 / 0 / 0 / 0 | 1 / 0 / 0 / 0 / 0 |

The named test outcomes and all 40 target summaries agreed across the
two uninstrumented contiguous runs and the three observation runs.
The existing fixtures exercise every [supported opcode family](../opcodes-cancun.md),
including the intermediate PUSH widths and PUSH32 right-padding, 256-bit
carry and borrow, stack depth 0 and 1,023/1,024, exact and one-short gas,
charge-before-stack checks, preserved prefixes, and the success, overflow,
underflow and OOG publishers. They include 38 Cancun ADR-002 frame tests,
508 migrated PUSH32 programs against direct Cancun REVM, 500 seeded
arithmetic frames, and the transaction-based REVM corpus with 1,000 valid
and 100 underflow programs. Pinned REVM's empty-stack DUP1 error classification
witness retains its existing expected result. The First Coin reference-only
tests ran as part of the workspace suite.
[Per-target counts](../../research/the-hollow/ferreth/workspace.tsv)

All **2,791 frame records** matched as a multiset, including the exact input
and published stacks, terminal status and exception code, validated gas
fields, publisher and sentinel PCs, and body, publisher and total completed
RV64 steps. All **2,064 distinct generated RV64 images** matched byte for
byte. The 63 Ghost records also matched the existing frozen identity snapshot,
including its assembly and image SHA-256 values and the capacity specimens.
The sorted frame-record SHA-256 was
`2a61917ba3c5148ac173fafc4a8f74e693939171e6da68cf85be6c5ae3c99453`.
[Frozen Ghost snapshot](../../research/ghost-of-ro/baseline.tsv)

All **19 AUD-008 child observations** matched, including canonical
publication of stack `[42]` with gas used 3, valid tail accesses,
`LoadAccessFault` and `StoreAMOAccessFault` with zero completed
instructions, and `InstructionAccessFault` after the one completed jump
to the exclusive end. The existing permanent boundary suite also passed
on C. The known reserved SLLI diagnostic reproduced the same successful
raw execution in all three configurations. It remains outside verified
compiler output and is tracked by the earlier audit.
[Shared raw child observations](../../research/the-hollow/ferreth/aud008.txt) ·
[Earlier audit](aud008-abyss.md#phase-4--the-return)

### Review disposition

**Recommend adopting ferrum-rv v0.2.0 with contiguous DRAM.** The native
workspace and differential results satisfy the dependency compatibility
checkpoint. RF-049's Ferreth-side compatibility requirements are verified
within the exercised corpus and fixed aperture. Sparse DRAM remains
experimental evidence at this checkpoint. Its released allocation-failure
policy terminates the host, as characterized in the ferrum-rv prototype
review. This Ferreth run did not inject allocation failures or establish a
resource-recovery contract under RF-050. RF-051 aperture expansion stays
deferred.

Qualification covers native Darwin arm64 and Wasm compilation for the
contiguous pin. It makes no browser execution, Linux runtime, performance,
arbitrary raw RV64 safety, or unsupported EVM opcode claims. The scratch
constructor substitution and recorder were removed after verification. The
qualification checkpoint left the uncommitted pin update for maintainer
review. First Coin Phase 2B remains unauthorized.

### Maintainer acceptance and closure

On 2026-12-15 the maintainer accepted the A/B/C qualification and approved
the v0.2.0 pin for Ferreth's canonical contiguous executor. Sparse DRAM
is a qualified experimental alternative for the documented native Darwin
arm64 corpus at the existing 1 GiB aperture. Linux runtime, browser
execution, and integration of sparse allocation failures remain outside
the qualification. The historical AUD-008 parent discrepancy and the
observed child behavior are preserved above.

The adoption diff changes the dependency tag and lockfile source revision
in production. The qualification annex retains the replay instrumentation and
evidence outside the workspace build. Its AUD-008 capture retains the
original bytes, including the final blank separator, with SHA-256
`d28c21fb4efcdcab31696a7a2593abd2be3545990505c5ec0fadf6ae4c3c743d`.
[Qualification annex](../../research/the-hollow/ferreth/README.md)

Further ferrum-rv development is deferred until a concrete Ferreth
requirement justifies it. The next active objective is The First Coin
Phase 2A architecture review, beginning with dynamic memory metering and
continuing through the guest ABI, ISA, and execution bounds. The full
`u64` frame-gas domain remains in scope. Phase 2B remains unauthorized.
[First Coin checkpoint](../plans/the-first-coin.md#first-memory-increment-checkpoint)
