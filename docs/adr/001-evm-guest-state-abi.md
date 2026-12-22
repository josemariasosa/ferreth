# ADR-001: EVM Guest State and RV64 Runtime ABI

- **Status:** Accepted
- **Implementation:** Implemented. ADR-002 extends the guest ABI with frame gas and GAS.
- **Date:** 2026-11-17

## Implementation Summary

ADR-001 introduced the shared ABI for `STOP`, `PUSH1`, `POP`, `DUP1`, `ADD`, and `SUB`. Ferreth provides a defined RV64 guest memory layout, an ascending U256 stack, a result-publication ABI, PC-sentinel termination, reusable arithmetic cores, and a backend-neutral executor interface. [ADR-002](002-cancun-evm-gas-metering.md) adds GAS, fixed-cost frame metering, and a 48-byte metadata record that retains the original 24-byte prefix.

The canonical compiler and metered singleton adapters share one guest execution route. Ghost of RO retired the historical host-stack `ProgramRunner`. The pointer-based ADD/SUB leaves also serve the standalone arithmetic runner and benchmarks. Sections 1–14 record the original decision and prototype context. [Ghost of RO retirement evidence](../research/ghost-of-ro.md)

**Remaining work:** Broader EVM opcode coverage, stable exception-code definitions, and optional alternative execution backends. Native-stack execution and full EVM compatibility remain outside the initial ADR scope.

| Component | Status | Evidence / Remaining work |
|---|---|---|
| RV64 guest memory map | Implemented | `rv64/memory.rs` defines and validates the accepted code, metadata, EVM-stack, unassigned, and native-stack regions. |
| Guest stack layout and U256 representation | Implemented | `rv64/guest.rs` encodes four little-endian `u64` limbs per 32-byte word and validates the 1024-word ascending stack. |
| Guest state initialization (`s0`, `s1`) | Implemented | `initialize_guest_state` sets both registers to the stack base and metadata to `RUNNING`. The seeded adapter writes the input words and advances `s1`. |
| Guest status and result-publication ABI | Implemented | Generated publishers write the ADR-001 prefix and ADR-002 gas fields before setting terminal status. The host validates the result. |
| Normal completion and guest exceptions | Implemented | `STOP` and EOF lead to the normal publisher. Overflow, underflow and out-of-gas use ADR-002 codes 1, 2 and 3. |
| Backend-neutral `Rv64Executor` interface | Implemented | `rv64/executor/mod.rs` exposes load, memory/register access, bounded execution, completion, and metrics without rvemu types. |
| rvemu execution backend | Implemented | `RvemuExecutor` provides the initial rvemu 0.0.11 adapter and pre-fetch exit-sentinel accounting. |
| Shared RV64 arithmetic cores | Implemented | The metered wrappers embed the pointer-based leaves exposed through `Opcode::assembly`. |
| Metered singleton adapters | Implemented | `orchestrator.rs` compiles and runs isolated PUSH1, POP, DUP1, ADD, and SUB through the canonical route. |
| Rust Compiler (RC) whole-program execution path | Implemented | `compiler::compile_evm_bytecode` produces one verified RV64 executable through the symbolic composer. `orchestrator::execute_guest_evm_bytecode` runs it and validates the published guest result. |
| Supported EVM opcodes | Implemented for the bounded subset | [Cancun coverage matrix](../opcodes-cancun.md) |
| REVM differential validation | Covered for the supported subset | Directed and seeded randomized whole-program RC tests compare generated RV64 execution with REVM 43.0.3 configured for `CANCUN`; broader opcode coverage remains future work. |
| Benchmark scopes (`opcode_core`, `opcode_guest`, `program_guest`) | Implemented | `benchmark.rs` produces the arithmetic baseline and deterministic guest/program measurements with split body and termination counts. |
| Native RV64 execution or alternative executor backends | Not in initial scope | The native stack is reserved but unused; rvemu is the only backend. ADR-001 explicitly leaves Unicorn/other backend work optional. |

## 1. Context

The following context describes the arithmetic prototype at the time of the
ADR decision. See the implementation summary above for the current guest route.

`ferrum-eth-translator` currently supports a narrow experiment: it decodes
`PUSH1`–`PUSH32`, `ADD`, and `SUB`; generates RV64 arithmetic routines for
`ADD` and `SUB`; and checks arithmetic against `revm`. Arithmetic values are
represented by four `u64` limbs, least-significant limb first. The generated
arithmetic functions receive operand and destination pointers in `a0`, `a1`,
and `a2`. The current `ProgramRunner` executes decoded instructions while
managing its EVM stack in Rust; `PUSH` has no corresponding RV64 guest
operation.

The existing emulator harness creates `rvemu::Emulator`, loads generated code
with `initialize_dram`, initializes operand memory and `a0`–`a2`, sets `ra`
(`x1`) to a return sentinel, and sets the PC to `DRAM_BASE`. It executes
instructions until control reaches the sentinel, counting successfully
executed 32-bit instructions and excluding the sentinel. The current harness
does not establish an EVM guest memory layout, initialize a native `sp`
convention, or execute a complete EVM program in RV64.

The intended architecture separates EVM definitions and execution-state
contracts (`evm/`), RV64 generation and guest primitives (`rv64/`), isolated
opcode execution/testing/benchmarking (`orchestrator/`, RO), and complete
program translation (`compiler/`, RC). RO and RC are expected to share the
RV64 opcode implementations and a compatible guest-state representation.
These are architectural goals, not existing repository components.

This ADR records the accepted initial shared guest ABI and the boundary between
generated code and the host executor. ADR acceptance authorizes implementation
according to this contract; it does not claim that the complete guest runtime
is implemented or validated. Runtime conformance is a later milestone. This
ADR does not specify a complete EVM implementation, production error taxonomy,
gas accounting, persistent storage, or dynamic EVM memory.

## 2. Decision Drivers

- Preserve EVM 256-bit word semantics while using native RV64 operations.
- Let isolated opcode runs and compiled programs share the same operand-stack
  representation and opcode implementations.
- Keep EVM stack semantics separate from the native RISC-V call stack.
- Make final guest state observable to Rust, including on exceptional exit.
- Bound accesses to the physical memory exposed by the selected executor.
- Preserve a comparable dynamic RV64 instruction-count measurement as execution
  expands from arithmetic routines to guest operations and full programs.
- Keep the guest ABI independent of executor-specific memory, traps, and
  execution-control APIs.

## 3. Decision

Adopt a shared guest ABI with a maximum of 1024 EVM words, each 32 bytes and
stored as four consecutive 64-bit limbs in least-significant-limb-first order.
The 1024-word bound is the EVM architectural stack limit, not a configurable
project capacity. The stack grows toward increasing guest addresses and is
independent of the native RISC-V `sp`.

Reserve `s0` (`x8`) for the EVM stack base and `s1` (`x9`) for the next-free
stack address. Derive depth from `(s1 - s0) / 32`; no dedicated depth register
is required initially. Keep these hot pointers in registers during execution
and maintain a guest-memory metadata/result record for initialization and
host-visible completion. Publish the final status, exception code when
applicable, and `s1` before any deliberate normal or guest-exception exit.
The host derives and validates final depth and reads the live stack words from
guest memory. The ABI does not require synchronizing the complete state after
every opcode.

RO should call the same reusable RV64 opcode implementations used by RC, with
a thin adapter for isolated test inputs. Preserve the existing pointer-based
ADD/SUB arithmetic cores as leaf implementations behind stack-aware guest
wrappers; do not duplicate their arithmetic logic. Keep the existing
`opcode_core` benchmark comparable with historical results.

The guest result contract is independent of how an executor detects exit.
For initial rvemu execution, reserve PC `0x800FFFFC` as an exit sentinel,
checked before the next instruction is fetched or executed. The sentinel is
the final four-byte slot in the code reservation and is reserved exclusively
for deliberate guest termination; generated executable code must not occupy
it, and normal guest control flow must never enter it accidentally. `STOP`
means successful EVM execution termination: publish the final result record,
then deliberately jump to the exit PC. It is not a native RISC-V `ret`,
`EBREAK`, or `ECALL`. Guest exceptions, emulator failures, and host
instruction-limit exhaustion remain distinct outcomes.

The intended code boundaries are `evm/` for EVM semantics, decoding, and state
definitions; `rv64/` for code generation, opcode implementations, guest
runtime, and executor infrastructure; `orchestrator/` (RO) for isolated
opcode execution, differential validation, and benchmarking; and `compiler/`
(RC) for whole-program EVM-to-RV64 compilation and execution. This is the
shared architecture, not a claim that those components already exist.

## 4. Guest State and Memory Model

### Operand stack representation

Each EVM word occupies 32 contiguous bytes and is represented as four
little-endian 64-bit limbs:

| Offset from word address | Content |
| --- | --- |
| `+0` | limb 0, least significant 64 bits |
| `+8` | limb 1 |
| `+16` | limb 2 |
| `+24` | limb 3, most significant 64 bits |

The least-significant limb is at the lowest address, and bytes within each
limb use little-endian order. This matches the explicit multi-byte load/store
behavior in rvemu 0.0.11's DRAM implementation. The current arithmetic core
also processes limbs from offset 0 upward.

For the architectural maximum of 1024 words, the stack occupies 32 KiB. Given
base `s0` and depth `d`, its next-free address is `s1 = s0 + 32*d`. The top
item, when present, begins at `s1 - 32`. Depth zero means `s1 == s0`; full
capacity means `s1 == s0 + 32768`.

The approved indexed DUP contract uses the same ascending stack. For
`DUPn` (1 through 16), require depth at least `n` and room for one word
after static gas charging. Copy the four limbs at `s1 - 32*n` into
the next-free slot at `s1` in their existing order, then increment `s1`
by 32. On failed preflight preserve the complete allocation and pointer.
The DUP1 machine layout and ABI remain compatible with the existing
singleton entry point. The maintainer accepted the parameterized implementation on 2026-12-17 at
`6e2b68106268f354d4b1484f4b4b479b405d6fba` following independent APPROVE with zero findings.

The approved SWAPn contract (1 through 16) requires depth at least n+1
after static gas charging. Exchange the four corresponding limbs at
`s1 - 32` and `s1 - 32*(n+1)`, loading both original limbs before either
store in each pair. Preserve `s1`, every other stack slot and protected
ABI state. All valid depths from n+1 through 1,024 permit the operation.
Failed preflight preserves the complete stack allocation and pointer.
The maintainer accepted the parameterized SWAP implementation on 2026-12-17
at `2bc71bf062fc12458e50bc5c7db3c6c1bc46b808` following independent APPROVE.
The combined Indexed Stack increment was accepted at
`66a3594457036b129204dc9db30a780ff87eb0f7` following independent APPROVE
with zero new findings. The accepted ABI is preserved.
[Indexed stack plan](../plans/the-first-coin.md#semantic-and-layout-contract) ·
[Combined evidence](../bitacora/2026/12-17.md#indexed-stack-final-acceptance)

The approved December 18 word contract extends the same stack model.
LT, GT, SLT, EQ, AND, OR, SHL and SHR require depth two after charging. With top
operand A and next operand B, store the result in B's four limbs at
`s1-64`, then decrement `s1` by 32. ISZERO and NOT require one operand,
replace its four limbs at `s1-32` and preserve `s1`. Predicate results
are complete U256 words (0 or 1). All ten admit a full stack and use
occurrence-local RV64I bodies with guarded accesses. Comparisons and
bitwise operations use scratch t0–t2. Shifts use t0–t6, saturate a full-width
count of 256 or greater to zero, preserve the value at count zero and
perform alias-safe limb writes for the remaining counts.
Failed preflight preserves the complete allocation and stack pointer.
Their independent image contract checks every word, successor and role,
including physical-PC nonrepetition for word-bearing images. The maintainer
accepted comparison/bitwise lowering at `ab87483` and repaired shifts at
`de8dd93` following independent APPROVE. Combined qualification awaits
independent review. [Plan and qualification gate](../plans/the-first-coin.md#remaining-the-word-implementation-and-qualification-plan)

### Initial rvemu physical layout

The initial rvemu layout uses these **half-open** intervals:

| Region | Address interval | Initial role |
| --- | --- | --- |
| Generated RV64 code and exit boundary | `[0x80000000, 0x80100000)` | 1-MiB code reservation. Entry PC is `0x80000000`; the final four-byte slot `[0x800FFFFC, 0x80100000)` is reserved as the exit PC and is not executable code. |
| Guest metadata/result | `[0x80100000, 0x80101000)` | 4-KiB metadata allocation; the 24-byte result record begins at `0x80100000`. |
| EVM operand stack | `[0x80101000, 0x80109000)` | Exactly 32 KiB for 1024 words; use its base as `s0` and its exclusive upper bound as `stack_limit`. |
| Unassigned space | `[0x80109000, 0xBFFF0000)` | Not available to guest state without a later layout decision. |
| Native RV64 stack reservation | `[0xBFFF0000, 0xC0000000)` | 64-KiB reservation, independent of the EVM operand stack; use only if runtime code needs it. |

The 1-MiB code reservation, 4-KiB metadata allocation, and 64-KiB native
stack reservation are initial implementation choices, not RISC-V or EVM
requirements. With entry PC `0x80000000`, the maximum generated code size is
`0xFFFFC` bytes: code starts at the entry PC, has a length divisible by four,
and occupies a half-open interval ending no later than `0x800FFFFC`. Thus the
entry and exit PCs are four-byte aligned, the exit slot is inside the code
reservation but outside generated code, and the executable cannot overlap
metadata. Validate the code size, entry address, and alignment together.
Keep half-open bounds in the guest contract and validate the entire byte
range of each host-mediated access, including its width. Future executor
backends may use different physical addresses while preserving the logical
guest ABI.

rvemu 0.0.11 defines `DRAM_BASE` as `0x80000000` and allocates 1 GiB, giving
the intended DRAM interval `[0x80000000, 0xC0000000)`. Its bus dispatch uses an
inclusive range through `DRAM_END`, however, while the DRAM byte vector has
indices only through `DRAM_SIZE - 1`. An access beginning at the nominal
exclusive end, or a multi-byte access crossing a region end, can therefore
index outside the backing vector. Host-side address and access-width checks
are required; do not rely on the bus range as a safe bounds check.

rvemu uses shared DRAM for instruction fetches and data accesses and does not
provide guest-level memory protection between our logical regions. Host-side
address validation protects host-mediated loading and memory access, but does
not prevent arbitrary guest RV64 stores from writing outside their intended
regions. Generated stack primitives must implement the required boundary
checks. The initial runtime is a trusted-code research environment, not a
sandbox for arbitrary untrusted RV64 binaries. `initialize_dram` replaces
bytes at the start of DRAM without clearing the remainder; `cpu.reset()`
resets CPU state but does not clear guest memory. Reinitialization must
explicitly overwrite or clear every region whose previous contents could be
observed. These are source-inspection findings, not substitutes for runtime
tests of the initial layout.

### Stack growth

The ascending stack is an ABI decision. `s0` is the first stack byte, `s1`
points to the next free 32-byte slot, and `stack_limit` is the exclusive upper
bound. The top item begins at `s1 - 32` when nonempty.

## 5. Register Convention and ABI Invariants

The guest runtime convention is:

| Register | Meaning | Compatibility |
| --- | --- | --- |
| `s0` (`x8`) | EVM operand-stack base address | Reserved by the guest ABI. |
| `s1` (`x9`) | Address of the next free EVM stack slot | Reserved by the guest ABI. |
| `sp` (`x2`) | Native RV64 stack pointer, independent of the EVM stack | Not required unless generated code uses the native stack. When used, observe the applicable psABI alignment and remain within its reservation. |
| `a0`–`a2` (`x10`–`x12`) | Existing arithmetic core: operand A, operand B, destination pointers | Preserve the pointer-based core interface; guest wrappers adapt stack slots to it. |
| `t0`–`t5` | Scratch registers used by current ADD/SUB cores | Caller-saved temporaries; do not keep live guest state in them across a core call. |
| `ra` (`x1`) | Standard return address when a routine call uses it | It is not the guest execution exit contract. |

`s0` and `s1` are callee-saved registers under the RISC-V integer calling
psABI. Source inspection of the current generated ADD/SUB cores confirms they
use `a0`–`a2` for pointers, `t0`–`t5` as scratch, do not modify `s0` or `s1`,
and do not use the native stack. These register assignments are compatible
with those cores. The guest ABI's custom register reservation still applies
to every generated RV64 routine and wrapper.

The following invariants define the accepted guest ABI:

1. `s0 <= s1 <= stack_limit`.
2. `s1 - s0` is divisible by 32.
3. Depth is `(s1 - s0) / 32` and is in `0..=1024`.
4. A valid push requires depth below 1024; validate before writing the word or
   advancing `s1`.
5. A valid pop requires depth above zero; validate before retreating `s1`.
   Popped bytes need not be cleared because they are outside the live stack.
6. Binary operations require at least two operands. With the top operand first,
   `a0 = s1 - 32` and `a1 = s1 - 64`. Set `a2 = s1 - 64`, reusing the lower
   operand's slot as the result; after successful execution decrement `s1` by
   32. For `SUB`, the core computes top-of-stack minus the next operand.
7. An explicitly handled guest error must preserve these stack invariants and
   must validate preconditions before modifying live stack state.
8. The EVM operand stack and native `sp` remain separate. The native stack, if
   used, has independent bounds and alignment.

The current limb-by-limb ADD/SUB cores load both input limbs before storing the
corresponding output limb, so exact destination aliasing with either input is
safe for these routines when the destination does not partially overlap the
other input. Do not assume partial destination/input overlap is safe: an
earlier store could overwrite a later input limb. Stack-wrapper integration
and aliasing constraints require targeted tests before being considered
validated.

Deriving depth from `s0` and `s1` avoids an extra mutable count and prevents
register/metadata count drift. It is a good initial choice for a bounded stack;
it costs subtraction and shift/division if depth is frequently needed and
requires reliable access to both pointers. A separate count register is
unnecessary initially. Guest memory should hold a canonical result depth or
final pointer for host retrieval rather than duplicating a live count on every
operation. The host validates both pointers and derives final depth from them.
Revisit this trade-off only if later profiling or ABI requirements justify it.

## 6. Initialization and Termination Contract

### Before execution

Rust, as the host harness, is responsible for:

- Constructing and configuring the emulator, loading generated code and
  required guest regions, and setting the entry PC.
- Enforcing host-side region bounds and initializing the result record before
  execution.
- Setting `s0` and `s1` consistently for an empty stack, with depth zero.
- Initializing all live stack words (none at depth zero); no value may be read
  from an uninitialized slot.
- Initializing `status` to `RUNNING`, with `exception_code` zero and
  `final_s1` initialized consistently with the empty stack.
- Initializing any required runtime context, including native `sp` if generated
  code uses the native stack.
- Enforcing a host-side execution-step limit and retaining enough information
  to distinguish a guest result from failure of the emulator or harness.

The 24-byte result record begins at `0x80100000` and consists of three
little-endian `u64` fields:

| Offset | Field | Type |
| --- | --- | --- |
| `+0x00` | `status` | `u64` |
| `+0x08` | `exception_code` | `u64` |
| `+0x10` | `final_s1` | `u64` |

The numeric status values are:

| Name | Value | Meaning |
| --- | --- | --- |
| `RUNNING` | `0` | Execution is in progress or no result has been published. |
| `NORMAL` | `1` | Guest execution completed normally. |
| `GUEST_EXCEPTION` | `2` | Guest execution completed with a guest-published exception. |

Rust initializes the record before execution. At deliberate guest termination,
the guest publishes fields in this order:

1. Write the final stack pointer to `final_s1`.
2. Write `exception_code` if terminating exceptionally; for normal
   termination it is zero.
3. Write `status` last (`NORMAL` or `GUEST_EXCEPTION`) to signal publication.
4. Transfer control to the executor's exit PC.

The host recognizes termination only at the expected exit boundary, accepts
only `NORMAL` or `GUEST_EXCEPTION` status there, validates the published
stack-pointer invariants, and retrieves live stack contents from guest memory.
`RUNNING` or an unknown status at the exit boundary is invalid. A result is
valid only after deliberate guest termination and successful validation of
the published record; an incomplete record is never a valid EVM result. Guest
exception-code ownership and future encoding belong to the EVM guest runtime
contract; exact numeric codes remain provisional. No atomics or additional
synchronization are required for this single-threaded initial runtime.

Generated code owns valid guest stack transitions during execution. An
emulator failure can leave partially changed registers or memory and does not
produce a valid EVM result; no rollback is guaranteed. No full-state memory
synchronization is required after every opcode.

The pre-ADR arithmetic harness demonstrated code loading with `initialize_dram`,
initialization of data using `cpu.bus.write`, direct integer-register setup,
and `initialize_pc`. It constructed the emulator with `Emulator::new`, which
has DTB/DTS side effects relative to the working directory. The prototype did
not demonstrate custom region setup, stack initialization, or a complete guest
result protocol. In rvemu 0.0.11 the host can inspect CPU
registers and bus memory directly, while `cpu.execute()` returns a typed
exception on instruction failure. These interfaces support the intended
minimal executor boundary but still require runtime tests for result
publication and memory layout.

### `STOP` and host return

Conceptually, EVM `STOP` marks normal guest completion, preserves the final
observable execution state, and transfers control to Rust. It does not return
a single word: the stack may contain zero, one, or multiple live values.

The guest result contract must expose at least:

| Result field | Meaning |
| --- | --- |
| Execution status | Successful EVM termination or a guest-published exceptional termination. |
| Guest exception code | `u64`; zero for normal termination, guest-published for exceptions. Exact numeric assignments and encoding remain open. |
| Final next-free stack pointer | The published `s1`; host validates it against `s0` and `stack_limit`. |
| Final stack depth | Derived by the host as `(s1 - s0) / 32` after pointer validation. |
| Final live stack contents | All live 32-byte words in ascending address order; the top is the last word. |

The initial rvemu execution protocol is:

1. Guest publishes `final_s1`, then `exception_code` when applicable (zero for
   normal termination), and writes `status` last.
2. Guest deliberately jumps to `exit_pc = 0x800FFFFC`.
3. The host checks `pc == exit_pc` before fetching or executing the next
   instruction.
4. The host verifies the expected exit boundary, validates the published
   status and stack pointers, then retrieves the final live stack contents.

Rust recovers the result from the published record and executor interface; it
does not need to replay or interpret individual EVM opcodes.

The final successfully executed jump is included in dynamic instruction
counts. The exit sentinel itself is never executed and is not counted. This
is an rvemu executor-specific mechanism, not a universal guest ABI requirement.
Another executor may use different control mechanisms while observing the
same result contract.

In rvemu 0.0.11, `cpu.execute()` returns typed exceptions; executing `EBREAK`
returns a breakpoint exception and `ECALL` returns an environment-call
exception. Neither is the selected successful guest exit. The current
arithmetic harness already uses a PC sentinel and checks it before executing
the appended `EBREAK`, so its existing pattern supports this initial protocol.
EVM `STOP` denotes successful EVM termination; it is not equivalent to native
`ret`, `EBREAK`, or `ECALL`.

### First Coin memory layout and initialization

The [accepted Phase 2A layout](../research/first-memory-architecture.md#accepted-memory-layout)
assigns the original unassigned interval `[0x80109000, 0xbfff0000)`
to canonical EVM memory. A directed test may select a shorter byte length
`B` at the same base. The usable extent is `32 * floor(B / 32)` bytes.
Code, the exit slot, metadata and both stacks retain their reservations.
The canonical host constructs fresh zeroed contiguous DRAM for each frame.
Code loading, sentinel setup, metadata initialization and stack seeding
are outside the EVM memory window.

The initialized metadata record was originally 88 bytes; Frame Inputs
Increment 1 extends it to 176 bytes while preserving `[+0x00, +0x58)` (see
[Frame Inputs Increment 1](#frame-inputs-increment-1--immutable-context-extension-caller-callvalue)).
The 88-byte layout below is unchanged. Its first 48 bytes retain the
[ADR-002 fixed-cost ABI](002-cancun-evm-gas-metering.md#guest-state-and-publication).
The initializer writes zero to each of the following aligned little-endian
`u64` fields in the same metadata write, before setting the stack registers.

| Offset | Field |
| --- | --- |
| `+0x30` | Resource publication |
| `+0x38` | Active memory words |
| `+0x40` | Success reason |
| `+0x48` | Return offset in bytes |
| `+0x50` | Return length in bytes |

Checkpoint 1 binds the checked publisher entries to the exact bytes accepted
by the final-image verifier. Increment 2 supersedes the original per-image
window binding: the selected window is no longer part of the verified image.
The host validates its requested window in `0..=UNASSIGNED_REGION.size()`
before execution, initializes `available_memory_words` from it, and stops
at the verified publisher entry and then at the pre-fetch sentinel.
The EVM publishers and terminal result reader use the 48-byte prefix.
[Gated implementation plan](../research/first-memory-architecture.md#proposed-phase-2b-implementation-order)

### First Coin MSTORE and resource publication

MSTORE owns the live active word count at `+0x38`. It starts at zero and
advances only on successful paid growth. After affordability and capacity
checks, the guest writes exactly 32 big-endian bytes at `base + offset`
and advances the active count as needed before retiring both operands.
Fresh contiguous backing and confined stores preserve zeroes in unwritten
bytes. [MSTORE metering](002-cancun-evm-gas-metering.md#first-coin-mstore-metering)

The final-image verifier binds the resource publisher entry to the checked
bytes. Capacity is read at runtime from `available_memory_words` (`+0xa8`)
rather than bound as a rounded immediate (superseded by Increment 2). On affordable capacity failure the publisher
writes a single little-endian word at `+0x30` with bit 63 set, bits 62–37
clear and the requested word count in bits 36–0. Status stays `RUNNING`.
The host requires the observed resource publisher entry and successful
pre-fetch sentinel completion before accepting the marker. It validates
`available_words < requested_words <= 97_184_015_231` against the host's
runtime capacity and returns a typed host capacity error. EVM publishers leave the
marker zero. Executor failures take precedence over terminal metadata.
Malformed publication and metadata reads follow distinct error paths.
Checkpoint 3 uses the reserved reason and range fields as described below.

### First Coin RETURN publication and extraction

The verified STOP/EOF publisher writes success reason 1 at `+0x40`.
The verified RETURN publisher writes reason 2 and the exact byte offset
relative to the EVM memory base and byte length at `+0x48` and `+0x50`.
Empty RETURN publishes `(0,0)`. Both success routes preserve the initialized
zero exception code and zero resource marker, publish live `s1` and remaining
gas, write NORMAL status last, and jump to the pre-fetch sentinel. STOP/EOF
leaves the initialized zero range. Exceptions leave the reason and range
zero. The resource publisher keeps its tagged-word and RUNNING contract.

The canonical host accepts output only after the observed verified publisher
and sentinel. It checks the terminal reason, status, code, gas and stack
pointers. The checked relative and physical endpoints must lie within the
active extent and the usable runtime window. The length must fit the host
buffer representation. The host reserves storage fallibly and copies the
exact bytes into a `Vec<u8>` while the executor is alive. Empty ranges require
no output memory reads. Allocation failure, output read failure, metadata
access failure and malformed publication remain typed host errors. The
validated buffer owns its bytes after executor disposal. The public
`GuestResult` exposes success reason and bytes independently. Exceptions
have no success reason. The low-level legacy result reader requires
canonical orchestration for a RETURN range.
[Accepted layout and extraction contract](../research/first-memory-architecture.md#return-range-and-extraction)

### Frame Inputs Increment 1 — Immutable Context Extension (`CALLER`, `CALLVALUE`)

Frame Inputs Increment 1 extends the initialized metadata record inside
`METADATA_REGION` `[0x80100000, 0x80101000)` from 88 bytes to 176 bytes,
preserving bytes `[+0x00, +0x58)` unchanged and appending a host-owned,
guest-immutable 88-byte frame-input block:

| Offset | Width | Field | Increment 1 initialization and guest contract |
| --- | ---: | --- | --- |
| `+0x58` | 32 | `caller` | 20-byte frame caller `Address` zero-extended to 256 bits in four little-endian `u64` limbs (independent of `tx.origin`). Read by `CALLER` (`0x33`). |
| `+0x78` | 32 | `call_value` | 256-bit frame call value in four little-endian `u64` limbs. Read by `CALLVALUE` (`0x34`). |
| `+0x98` | 8 | `calldata_len` | Reserved `u64` calldata byte length, initialized to `0` (`CALLDATASIZE`/`CALLDATALOAD` deferred to Increment 3). |
| `+0xa0` | 8 | `calldata_base` | Reserved `u64` calldata base address, initialized to `UNASSIGNED_REGION.end()` (`0xbfff0000`). |
| `+0xa8` | 8 | `available_memory_words` | Host-owned `u64` EVM memory word capacity (`floor(window_bytes / 32)`), read at runtime by `MSTORE`, `MLOAD`, and `RETURN` in Increment 2. |

Both `CALLER` and `CALLVALUE` charge 2 static gas before checking stack capacity
(`s1 < s0 + 32768`), copy their four limbs from `[+0x58, +0x78)` or
`[+0x78, +0x98)` into `0(s1)..24(s1)`, and advance `s1` by 32. Neither modifies
metadata or expands EVM memory. Final-image verification checks exact encodings,
source-opcode identity, metadata offsets, overflow-guard dominance, absence of
writes to `[+0x58, +0xb0)`, and physical-PC nonrepetition. Canonical post-exit
validation additionally checks that `[+0x58, +0xb0)` matches the host-initialized
bytes (`GuestMetadataError::FrameInputsMutated`) on normal, exceptional, and
resource routes. Legacy execution entry points supply explicit
`FrameInputs::default()` (zero caller and zero call value), and verified images
can be reused across distinct `FrameInputs` and gas limits.

### Frame Inputs Increment 2 — Runtime Memory Capacity (`available_memory_words`)

Frame Inputs Increment 2 transitions `MSTORE`, `MLOAD`, and `RETURN` from
compile-time capacity immediates to loading the host-owned, guest-immutable
`available_memory_words` word at metadata offset `+0xa8` (`ld t2, 168(t1)`).
This reduces each memory-bearing fragment by four RV64 instruction words
(`MSTORE`: 133, `MLOAD`: 168, `RETURN`: 69) and decouples `VerifiedImage` from
per-frame window sizes. The host validates the requested window in
`0..=UNASSIGNED_REGION.size()` before execution, writes `floor(window_bytes / 32)`
to `+0xa8`, and re-checks `[+0x58, +0xb0)` immutability on every verified exit
(including the resource route). One compiled, independently verified program is
reusable across any admissible memory capacity without recompilation.
`CALLDATALOAD`, `CALLDATASIZE`, and calldata aperture partitioning were
deferred to Increment 3 and are completed below.

### Frame Inputs Increment 3 — Calldata Partitioning and Access (`CALLDATASIZE`, `CALLDATALOAD`)

Frame Inputs Increment 3 completes the host-owned, guest-immutable 176-byte
metadata ABI by partitioning `UNASSIGNED_REGION` (`[0x80109000, 0xbfff0000)`,
1,072,590,848 bytes = 33,518,464 words) between low-end EVM linear memory and
high-end immutable calldata:

- For calldata length `n` bytes, the host rejects `n > UNASSIGNED_REGION.size()`
  pre-execution with typed `OrchestratorError::CalldataCapacityExceeded` (distinct
  from EVM OOG and `MemoryCapacityExceeded`), without imposing arbitrary policy
  caps below the physical aperture.
- Otherwise, `reserved = ceil(n / 32) * 32`, `calldata_base = UNASSIGNED_REGION.end() - reserved`
  (always 32-byte aligned), and `max_memory_bytes = calldata_base - UNASSIGNED_REGION.start()`.
  Empty calldata preserves `calldata_len = 0`, `calldata_base = 0xbfff0000`, and
  `available_memory_words = 33,518,464`.
- Default execution derives `available_memory_words = max_memory_bytes / 32` from
  the partition. Directed window execution (`execute_compiled_program_with_memory_window`)
  validates both aperture bounds and disjointness (`window_bytes <= max_memory_bytes`),
  rejecting overlap with `LayoutError::EvmMemoryWindowOverlapsCalldata`.
- The host populates metadata `+0x98` (`calldata_len`), `+0xa0` (`calldata_base`),
  and `+0xa8` (`available_memory_words`), writes calldata bytes to
  `[calldata_base, calldata_base + n)` when `n > 0` without touching EVM memory,
  and verifies `[+0x58, +0xb0)` immutability post-exit on normal, exceptional,
  and resource routes.
- `CALLDATASIZE` (`0x36`, 19 RV64 words) charges 2 static gas, checks stack
  capacity (`s1 < s0 + 32768`), loads `calldata_len` from `+0x98(t1)`, writes
  three zero upper limbs, and advances `s1` by 32.
- `CALLDATALOAD` (`0x35`, 197 RV64 words) charges 3 static gas, checks stack
  depth (`s1 >= s0 + 32`, admissible at full depth 1,024 via in-place top-of-stack
  replacement), branches to an all-zero word whenever any upper offset limb is
  nonzero or unsigned `offset_lo >= calldata_len` (without dereferencing
  `calldata_base`), and otherwise loads the big-endian word via a per-byte
  `i < calldata_len - offset_lo` guarded acyclic unrolled `lbu` sequence that
  right-zero-pads without depending on trailing DRAM bytes and never expands EVM
  memory.
- Independent final-image verification checks exact encodings, source-opcode
  identity, metadata offsets, guard dominance, absence of unauthorized writes,
  and physical-PC acyclicity. One verified image is reusable across distinct
  `FrameInputs`, calldata contents/lengths, and admissible memory capacities.

The maintainer accepted Frame Inputs Increment 3 at candidate
`56dd2856cd895fc850296d3836e7ec8c83844d9c` (merged on `main` at
`405c256bccb90828c861486ba64a40346dd02a2f`, identical tree
`e3d9b834366620d29a1c6f89e7f41a8f1e5e069d`) following independent **APPROVE**
with two non-blocking review items (L-1 unwindowed default-partition boundary
regression, I-1 reuse-test comment fix), resolved in the subsequent test-and-docs
follow-up PR without modifying production code, ABI, or `Cargo.lock`.
[Acceptance and follow-up evidence](../bitacora/2026/12-22.md)

## 7. Error Handling

This ADR does not define a complete production EVM error model. The initial
ownership boundary is:

| Condition | Owner | Contract |
| --- | --- | --- |
| Stack underflow/overflow | Guest runtime execution | Validate before modifying live stack state; publish an exceptional status while preserving the stack invariants. Exact EVM error-code assignments are open. |
| Invalid/unsupported opcode in input | Compilation/decoding | Reject before guest execution with byte offset and opcode where available. Do not silently substitute a guest operation. |
| Unsupported or malformed generated RV64 | Compilation / host setup | Report generation or assembly/validation failure, not an EVM exception. |
| Normal termination (`STOP`) | Guest runtime execution | Normal status and preserved final state. |
| Emulator fetch, memory, or execution failure | Host executor / emulator | Executor failure, distinct from a guest-published exception. Do not treat potentially incomplete guest state as an EVM result or promise rollback of a partially executed RV64 operation. |
| Execution-step limit exceeded | Host executor policy | Host-limited/incomplete execution, not normal guest termination and not automatically an EVM exception. |

Where the emulator reports a trap caused by guest-generated code, the host
must not relabel it as normal termination without an explicit guest protocol.
For anticipated guest errors, validate required preconditions before mutating
live stack values or pointers. Unexpected emulator failures are not
transactional: partial register or memory updates may remain, and such state
must not be treated as a valid published guest result.

## 8. Benchmark Compatibility

Retain three measurement scopes and report dynamic RV64 instruction counts,
not static code size, elapsed time, hardware cycles, or EVM gas. Current rvemu
counts successfully executed instructions: the harness fetches the instruction
at the PC, calls `cpu.execute()`, then increments the metric only on success.
The PC sentinel is detected before fetch/execute; an executed guest jump to it
is counted, but the sentinel is not. Preserve the existing arithmetic
`opcode_core` benchmark and its results.

Report distinct measurement scopes:

| Metric | Measurement boundary |
| --- | --- |
| `opcode_core` | Dynamic instructions in the isolated pointer-based arithmetic core. Exclude host setup and the host return sentinel. Preserve historical ADD/SUB comparability. |
| `opcode_guest` | Dynamic instructions for one guest opcode, including guest-side stack checks, loads/stores, pointer updates, status/error checks, and opcode body. Exclude executor initialization and host-only result extraction. |
| `program_guest` | Dynamic instructions for a full generated program, including guest initialization/dispatch and any guest-executed termination code. Exclude executor construction, code/data loading, host initialization, and host result retrieval. |

Counts are executor-specific measurements. rvemu counts successfully
executed instructions; Unicorn code hooks fire before execution and may observe
instructions that then fault. Record emulator identity and exact counting
semantics with each benchmark report. Do not automatically treat counts from
different engines as equivalent. Keep host policy such as instruction limits
visible where it may affect completion, and exclude host-only fetch/decode work
from guest instruction counts.

The current `InstructionMetrics` records the fetched instruction only after
`cpu.execute()` succeeds and reports aggregates across cases, so rvemu's
current count represents successfully executed instructions.
In `Rv64Runner` the sentinel is detected before execution. The benchmark also
reports static routine instruction words separately; that value must not be
presented as the dynamic count.

## 9. Consequences and Trade-offs

- The 1024-word bound is the EVM architectural maximum. Its 32-KiB stack region
  is reserved even when little is live.
- Increasing-address growth makes pointer arithmetic and depth derivation
  simple; it is now an ABI commitment for generated code.
- The hybrid register-plus-memory contract keeps hot state available to guest
  code while offering a stable host result boundary. It adds synchronization
  obligations: final status, exception code when applicable, and stack pointer
  must be published before deliberate termination.
- Sharing the guest contract lets RO test the same opcode behavior RC uses.
  Isolated core measurements remain useful but do not measure stack handling
  or whole-program overhead.
- Existing `ADD`/`SUB` assembly can be retained as arithmetic cores, but
  adapting stack slots to their pointer parameters requires careful operand
  order, exact-aliasing discipline, targeted integration tests, and adherence
  to callee-saved register rules.
- The accepted initial physical map is specific to the rvemu executor. The
  logical guest ABI is independent of those addresses and of executor-specific
  exit mechanisms.
- rvemu 0.0.11 uses shared DRAM for code and data and provides no guest-level
  protection between logical regions. Host-side address validation protects
  host-mediated loading and access, but cannot prevent arbitrary guest RV64
  stores from leaving their intended regions; generated stack primitives
  must enforce stack bounds. The initial runtime is trusted-code research
  infrastructure, not a sandbox for arbitrary untrusted binaries. Unexpected
  emulator failures may leave partially modified state and do not guarantee
  rollback.
- The executor boundary allows future replacement without making EVM semantics
  or the RV64 compiler depend on rvemu-specific Rust types.
- Full gas accounting, persistent storage, dynamic EVM memory, and complete
  EVM exception semantics remain outside this decision.
- The existing Rust-managed `ProgramRunner` behavior remains distinct from
  the guest runtime until a later implementation adopts this ADR.

## 10. Alternatives Considered

### All stack metadata in registers

Fast and avoids memory loads, but makes host-side state retrieval dependent on
register inspection and risks losing the canonical final state at a trap or
context boundary. Rejected as the sole representation; registers remain the
accepted live representation.

### All stack metadata in guest memory

Provides a straightforward host-visible record and avoids reserving registers,
but requires loads/stores for every stack operation and does not provide a
simple shared fast-path convention. Not selected as the sole live
representation; metadata memory remains the canonical initialization/result
state.

### Dedicated depth register

Makes depth reads direct but duplicates information encoded by `s0` and `s1`,
creating a consistency invariant on every stack operation. Defer unless
measurement or later execution requirements justify it.

### Descending stack

Conventional native stacks often grow downward, but the EVM stack is a
separate logical structure. An ascending stack offers simple base/limit checks
and a next-free pointer; neither direction is imposed by current code. The
ascending direction is selected for the guest ABI; runtime tests remain
necessary to validate its implementation.

### Different RO and RC guest ABIs

Could reduce isolated-opcode harness overhead, but would create adapters and
risk validating behavior different from the compiler's. Use one guest ABI for
both. Preserve a distinct low-level `opcode_core` measurement/interface for
the existing arithmetic routines rather than creating a second guest ABI.

### Reimplement arithmetic inside stack operations

Would couple opcode correctness to duplicated arithmetic logic. Rejected;
invoke or generate the existing shared RV64 core implementation through
stack-aware wrappers.

### Execute a trap instruction to terminate guest code

Executing `EBREAK` or `ECALL` raises a typed rvemu exception; treating either
as success would conflate guest completion with an exception path and make
results executor-specific. Use a PC sentinel in the initial rvemu protocol.
Other executors may use their own internal mechanisms as long as they preserve
the guest result contract.

### Bind the guest ABI to one emulator

Would make EVM semantics, code generation, or the observable result depend on
rvemu-specific types and execution controls. Rejected in favor of a small
`Rv64Executor` boundary under RV64 infrastructure.

## 11. Executor Boundary and Emulator Choice

Keep **rvemu 0.0.11** as the primary emulator for current development. Unicorn
Engine and its Rust bindings are a possible future alternative, not a required
migration. The independent Unicorn investigation found the engine viable for
RV64 execution, memory/register access, execution control, and instrumentation.
Correctness, instruction-count comparability, and macOS ARM64 compatibility
still need experiments before any future backend decision.

Introduce a minimal `Rv64Executor` abstraction under RV64 infrastructure when
implementation begins. It should let the host load RV64 machine code, read
and write guest memory and registers, execute with an instruction limit,
observe completion and failures, and obtain instruction-count metrics with
explicit semantics. The initial implementation is rvemu-based. Do not design
a universal emulation framework or require identical internal execution
mechanisms across backends.

Keep responsibilities separate:

| Guest ABI | Executor interface |
| --- | --- |
| EVM state representation, stack layout and bounds, register conventions, state publication, observable result/exit contract. | Loading code, initializing emulator memory/registers, controlling execution, observing guest termination and failures, and collecting metrics. |

Executor-specific addresses, traps, hooks, and execution-control APIs are not
universal guest ABI requirements. The guest ABI must remain stable if the
executor implementation changes.

## 12. Open Questions

1. **Exception codes:** Assign stable guest exception-code values and document
   their encoding in the result record.
2. **Native stack:** Decide whether generated code needs the 64-KiB native
   stack reservation in the first runtime milestone; preserve its separation
   and applicable alignment if used.
3. **Future EVM state:** Define dynamic EVM memory, persistent storage, and
   gas support in later decisions.
4. **Executor interface:** Finalize the minimal `Rv64Executor` API during
   implementation without leaking rvemu types into EVM semantics or compiler
   contracts.
5. **Optional future executor research:** Unicorn compatibility, correctness,
   macOS ARM64 operation, hook/counting semantics, and metric comparability
   may be investigated before a backend or cross-engine comparison is
   considered. Such work is not required by this ADR and no Unicorn migration
   is authorized or implied.

The following architectural decisions are accepted and are not open design
questions: stack limit and direction, `s0`/`s1` assignments, depth derivation,
rvemu's nominal DRAM range and little-endian data accesses, code-size and
alignment constraints, the initial memory layout and exit PC, the result
record and publication protocol, the rvemu PC-sentinel protocol, the hybrid
result contract, and shared RO/RC ABI and opcode implementations.

## 13. ADR Acceptance and Implementation Validation Criteria

**ADR acceptance:** We agree on the architectural contract and authorize
implementation according to it.

**Milestone validation:** Runtime tests and benchmarks must later demonstrate
that the implementation conforms to the accepted contract. The complete
runtime does not need to exist before an architectural decision can be
accepted. The criteria below are obligations for the implementation phase;
they are not claims that these tests or benchmarks have already been run.

### Implementation Validation Criteria

1. Validate memory regions, code-size and access bounds, entry and exit
   addresses, and initialization/reuse behavior.
2. Validate register initialization, including `s0`, `s1`, and native `sp`
   when used.
3. Validate stack invariants, valid push/pop behavior, underflow/overflow
   handling, and that generated stack primitives enforce their bounds.
4. Validate result-record initialization, ordered publication, exit-boundary
   handling, status and pointer checks, and retrieval of the live stack.
5. Validate normal and exceptional termination, and distinguish guest errors,
   emulator errors, and instruction-limit exhaustion. Incomplete emulator
   state must never be returned as a valid EVM result.
6. Validate ADD/SUB stack integration, EVM operand ordering, exact destination
   alias behavior, and unsupported partial overlap.
7. Preserve historical `opcode_core` ADD/SUB benchmark compatibility, and
   record `opcode_guest`/`program_guest` boundaries and executor-specific
   instruction-count semantics.

The guest ABI, register convention, result layout, and executor boundary must
be implemented consistently for RO and RC. Runtime evidence must be based on
executed tests and benchmarks where applicable; source inspection alone is
not validation evidence. Exact exception-code assignments, immediate
native-stack necessity, and executor API details remain implementation
choices if they preserve the accepted decisions and observable contract.
Future Unicorn support and cross-engine metric equivalence are not
prerequisites.

The original implementation plan called for guest-state initialization, stack
access, and result retrieval first. It then called for guest-side `PUSH1`,
`ADD`, `SUB`, and `STOP`, including execution of `PUSH1 5; PUSH1 3; ADD; STOP`
as one complete RV64 program. See the implementation summary for status.

## 14. References to Existing Code

The `translator/` paths below refer to the pre-ADR prototype.

- `translator/src/lib.rs`: `Instruction`, `decode`, and `Opcode`; decoding
  accepts `PUSH1`–`PUSH32`, `ADD`, and `SUB`. `add_u256` and `sub_u256`
  implement little-endian four-limb arithmetic; generated RV64 routines use
  pointer arguments in `a0`–`a2` and current scratch registers `t0`–`t5`.
- `translator/src/execution.rs`: `Rv64Runner` loads code with
  `initialize_dram`, initializes operand memory and registers, sets the PC,
  steps `rvemu`, counts dynamic instructions, and retrieves the result.
  `ProgramRunner` maintains a Rust `Vec` stack and invokes the isolated
  arithmetic runners; it returns only the top item and errors on an empty
  result stack.
- `translator/src/benchmark.rs`: the current report describes executed
  decoded instructions and excludes the harness `EBREAK` sentinel; it also
  reports static routine instruction words separately. Its JSON identifies
  rvemu 0.0.11 as the emulator.
- `translator/README.md`: documents the present pointer calling convention,
  host-managed stack, emulator execution path, and the limits of the current
  experiment.
- `translator/Cargo.toml`: declares `rvemu = "0.0.11"`.
- [rvemu 0.0.11 `bus.rs`](https://docs.rs/crate/rvemu/0.0.11/source/src/bus.rs)
  and [`dram.rs`](https://docs.rs/crate/rvemu/0.0.11/source/src/dram.rs):
  DRAM base and size, bus address dispatch, byte layout, and DRAM
  initialization behavior.
- [rvemu 0.0.11 `cpu.rs`](https://docs.rs/crate/rvemu/0.0.11/source/src/cpu.rs)
  and [`exception.rs`](https://docs.rs/crate/rvemu/0.0.11/source/src/exception.rs):
  register and reset behavior, `cpu.execute()` results, and typed exception
  handling for breakpoints and environment calls.
