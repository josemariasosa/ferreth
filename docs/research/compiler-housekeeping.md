# Compiler architectural housekeeping before Frame Inputs and The Labyrinth

Status and baseline — Source and dependency review, 2026-12-19; accepted, published, and closed 2026-12-20. Maintainer accepted Checkpoints A, B and C and authorized D. Combined housekeeping passed independent Neon review on `5bdd8f0ba92ec8a24bfc09ca98227e7084a802d1` with one medium finding (M-1) resolved at replacement source `fa222221c4154630d3ee9bca6e62f181992ffffd`. Independent Neon closure review returned APPROVE with zero new findings; the maintainer accepted `fa222221c4154630d3ee9bca6e62f181992ffffd` and all review dispositions. Published on `main` at `350d94f482d144cba869b264eae9bdbab8105ef2` (tree `ec7a15c1f0eb3cdcb2f7ca07fec1a4c4255e27d8`); native Linux arm64 CI run `50661491462` passed for that exact published SHA. Reviewed baseline `311f06642ed249b804a7a7d98e5b690a4a3b541a`, tree `a74832930beea2de8b5cc0c54edc2eebf3fbfce1`. The compiler, conformance sources, manifests and lockfile matched accepted MLOAD source `8308faad5c3231356b7b88d2a2304f5da44e89d0`. [Published revision and native Linux arm64 qualification](#published-revision-and-native-linux-arm64-qualification)

## Recommended disposition

Approve a focused implementation sequence for review, beginning with test extraction and singleton isolation. Prioritize the compiler stage split, guest ABI ownership and execution-bound ownership before the future milestones. Preserve the standalone arithmetic benchmark, emitter-side publisher ordering, independent verifier and historical JSON identity. The checkpoints below each have a bounded source scope and qualification requirement.

## Research question

Which existing responsibilities should be separated or relocated before the compiler begins accepting immutable frame inputs and repeated physical-PC execution? A successful housekeeping candidate retains every current public Rust and CLI contract, exact emitted source and image, independent verification, guest layout and semantics, execution accounting and qualification evidence. It makes the relevant boundaries easier to inspect without introducing a second execution path or a new representation of EVM operations.

Scope covers all seven maintainer observations, the complete production module graph, test and downstream consumers, ADR-001/002, prior linker, RO retirement, standalone arithmetic and executor decisions. Frame Inputs metadata, calldata placement, REVERT, dynamic control flow and bounds, new IR, dependencies, and opcode expansion require separate authorization.

## Hypotheses

- The existing canonical architecture is sound within its accepted straight-line domain. Most proposed work can move existing code with unchanged public facades.
- The symbolic composer currently combines distinct responsibilities. Extraction can reduce the dependencies needed by opcode emission while keeping verification at the existing trust boundary.
- The emitter's publisher role and emitter implementation represent the same set of outcomes. Verification and host interpretation each possess independent obligations.
- Exception assignments and the execution limit have clearer ownership than their current declaration sites suggest. The executor's identity string has historical output compatibility implications.

## Methodology and reviewed baseline

Inspected source imports, entry points, private helpers, tests and workspace dependency edges, then checked the relevant accepted contracts and historical qualifications. Used repository history for the December 15 structural cleanup, symbolic linking cutover, retired RO and isolated arithmetic, ferrum-rv releases and exact-image qualification. The following are the reproducible inspection commands (from the workspace root).

```sh
git status --short --branch
git rev-parse HEAD 'HEAD^{tree}' origin/main
git diff --stat 8308faa HEAD -- crates Cargo.lock Cargo.toml
shasum -a 256 Cargo.lock
cargo tree --frozen -p ferreth-compiler --depth 1
cargo tree --frozen --workspace -i ferreth-compiler --depth 1
rg -l 'ferreth_compiler' --glob '*.rs'
rg -n 'PublisherRole|PublisherLayout|VerifiedImage|Fragment::from_decoded|fixed_layout' crates/ferreth-compiler/src
rg -n 'EXCEPTION_CODE|EXECUTOR_IDENTITY|executor_identity\(|instruction_limit\(' --glob '*.rs'
rg -n 'orchestrator::tests::|compiler::symbolic::tests::' docs research .github
git show --stat 61e7c27
```

The Git, hash, dependency-tree, consumer and history inspections were executed successfully. The review consisted of source inspection and dependency-tree queries. All behavioral claims below derive from source or specifically identified previous experiments. The lockfile digest is `af5d159ed8de9e8f663bb7fb2902f9244d5c2451d2c1ed047ffa33e9873d94db`. Direct compiler dependencies resolved to alloy-primitives 1.7.3, asm-rs 0.2.0 and package rvemu 0.0.11 at tag `ferrum-rv-v0.2.0`, commit `552f7f9ca0894bedaa683d220bb20a0ce3606c41`. The reverse tree has ferreth-conformance as a normal consumer and ferreth-linking-spike (research/guest-linking/phase-1) as a dev consumer. The workspace's revm-frame reference tool depends independently on REVM. The pinned reference versions remain REVM 43.0.3 / interpreter 43.0.2 and EELS 2.19.0 at `d15ecf40062fcfe20d23b7b5ff1c078bcbe251c3`.

## Results

### 1. Current dependency and execution structure

The table lists the production module dependencies within the compiler, excluding standard-library imports, documentation links and test-only edges. Names indicate source ownership, including imports through crate-root reexports. All Rust modules compile together within one crate. Cycles here are dependencies between responsibilities, with no separate Cargo build cycle.

| Module | Dependencies and responsibility |
| --- | --- |
| `lib` | Public facades `compiler`, `orchestrator`, `execution`, `rv64`. Reexports decoder types/functions, `disassembler` and `Opcode`. Private `evm`, `hex` and `standalone_arithmetic`. |
| `main` | Public decoder, disassembler, orchestrator, compiler exception constants and guest result types. Formats CLI diagnostics and exit codes. |
| `evm::{decoder,disassembler,opcodes}` | Decoder and disassembler share opcode metadata and PUSH widths. Decoder uses U256. Disassembler uses hex formatting/parsing. Metadata has no target dependency. Decoder stops at STOP/RETURN or EOF, pads truncated PUSH. Disassembly independently covers physical byte stream. |
| `hex` | Byte-oriented formatting/parsing, reexported parser through `disassembler`. |
| `compiler` | `symbolic`, `publisher`, `memory`, `verify`, decoder error. Public compile entry and `CompiledRv64Program`, `CompileError`, public exception constants. |
| `compiler::symbolic` | Decoder, PUSH-width metadata, opcode generators, `Publisher`, memory layout/window, verifier types and functions, asm-rs and compiler artifact/errors. Owns fragment declarations, lowering, inventory, assembly and binding. |
| `compiler::publisher` | Compiler exception constants and guest status. Emits publisher source and legacy symbolic names. |
| `rv64::opcodes::{push,pop,dup,swap,gas,word,add,sub,arithmetic,mload,mstore,evm_return}` | Emitters depend on symbolic fragment/declaration types and verification descriptor/transfer types. PUSH/POP/DUP/SWAP/word/arithmetic/MLOAD/MSTORE reuse the static gas emitter. ADD/SUB select their shared pointer-based leaf through the arithmetic wrapper. MLOAD and RETURN reuse MSTORE constant and cost emitters. Memory emitters use accepted memory layout/window and affordability bound. RETURN owns its special range/charge path. |
| `rv64::memory` | Layout, word size, stack capacity, code region and sentinel, validated EVM memory window and maximum affordable extent. Pure layout checks independent of compiler and executor. |
| `rv64::verify` | Decoded operation/bytecode and PUSH-width metadata, compiler exception constants, guest route and record size, memory layout. Owns independent fragment/publisher checks, declared-transfer scan, physical-PC graph, and `VerifiedImage`. `verify::{mstore,mload,evm_return,word}` interpret exact words and transfers, with shared independent instruction constructors and cost templates in `verify::mstore`. |
| `rv64::guest` | Memory layout, executor register/memory/report APIs and U256. Initializes state, validates stack pointers, encodes words/metadata, checks publication and reads results. Owns `GuestTerminalRoute` and resource/result interpretation. |
| `rv64::executor::{mod,rvemu}` | Generic register indices, errors, reports and low-level executor trait. Backend uses locked rvemu for memory, registers and stepping. Has EVM-named register aliases but no EVM compiler/state dependency. |
| `orchestrator` | Compiler, verified image, guest initialization/validation, memory layout, executor, U256. Public result/error and metrics, isolated wrappers, canonical two-stage execution, test-only raw runner. |
| `standalone_arithmetic` | `Opcode` selects ADD/SUB source from shared `rv64::opcodes::{add,sub}`. |
| `execution` | `Opcode`, low-level executor, asm-rs, U256. Owns standalone leaf assembly, harness, instruction categories, metrics, operand vectors and fingerprints. |

Source: [crate root](../../crates/ferreth-compiler/src/lib.rs), [frontend](../../crates/ferreth-compiler/src/evm/mod.rs), [compiler](../../crates/ferreth-compiler/src/compiler.rs), [symbolic](../../crates/ferreth-compiler/src/compiler/symbolic.rs), [publisher](../../crates/ferreth-compiler/src/compiler/publisher.rs), [opcode modules](../../crates/ferreth-compiler/src/rv64/opcodes/mod.rs), [verifier](../../crates/ferreth-compiler/src/rv64/verify.rs), [memory](../../crates/ferreth-compiler/src/rv64/memory.rs), [guest](../../crates/ferreth-compiler/src/rv64/guest.rs), [executor](../../crates/ferreth-compiler/src/rv64/executor/mod.rs), [orchestrator](../../crates/ferreth-compiler/src/orchestrator.rs), [execution](../../crates/ferreth-compiler/src/execution.rs), [standalone selection](../../crates/ferreth-compiler/src/standalone_arithmetic.rs).

```mermaid
flowchart TD
    B[Bytecode] --> D[Execution decoder]
    B --> S[Static disassembler]
    D --> L[Symbolic lowering]
    D --> E[Verifier expected fragments]
    B --> E
    L --> G[Opcode emitters]
    G --> F[Source and transfer declarations]
    F --> C[Composition and publisher inventory]
    C --> A[asm-rs final image and labels]
    A --> T[Bind owned transfer sites]
    F --> T
    T --> V[Declared transfer verification]
    V --> I[Independent final image verification]
    E --> I
    I --> P[VerifiedImage with window and routes]
    P --> R[Canonical frame orchestrator]
    W[Isolated guest wrappers] --> B
    W --> R
    R --> H[Guest initialization and result validation]
    R --> X[Low-level executor]
    H --> X
    Q[Standalone Opcode and Rv64Runner] --> X
    Q --> K[Shared ADD and SUB leaf emitters]
    K --> G
```

The diagram shows data and execution paths. The table records code dependencies. In particular, emitters import `compiler::symbolic` and `rv64::verify::Fragment` even though the composer imports emitters. `verify` also imports compiler exception codes. These dependencies explain the proposed extraction and ABI ownership changes. The independently decoded expected fragments and the linker-declared transfers enter two distinct checks before the bytes receive their execution binding. `Fragment::from_decoded` currently reads the original PUSH payload, word operation, and indexed stack opcode data as applicable independently of emitter claims. `SymbolicFragment::fixed_layout` is stored only under `cfg(test)`. Its constructor still takes a `Fragment` and emitters populate it for fixture composition. `Transfer` is a small typed description of B/JAL/leaf-return intent used by both declaration and machine-code checks. `ArithmeticCore` selects independently frozen 34-word templates. Those shared vocabulary and fixture edges must be distinguished from sharing the actual verification logic.

#### Consumer and compatibility inventory

| Surface | Current consumers and compatibility obligation |
| --- | --- |
| Root `decode`, `decode_detailed`, `Instruction`, `DecodedInstruction`, `DecodeError`, `WordOp`; `disassembler` including `parse_hex` | CLI, compiler tests, conformance tests and research probes. Preserve admission, exact offsets, error order, padding, public enum variants and full-stream disassembly. |
| `compiler::{compile_evm_bytecode, CompiledRv64Program, CompileError}` | Orchestrator, integration layout tests (notably `rv64_push1_program`, `rv64_final_image`, `rv64_frame_gas`, memory/RETURN), conformance directly stepping images and research workspace. Preserve method signatures, `Debug`/`Clone`/`Eq` contracts, bytes/source, entry and exit, publisher PCs and resident counts. |
| `orchestrator::{execute_guest_evm_bytecode, execute_guest_evm_bytecode_with_initial_stack, OrchestratorResult, OrchestratorError, GuestInstructionMetrics}` | CLI, all canonical differential and memory/word suites, benchmarks, lifecycle, research and exact-result snapshots. Preserve both execution entry points and typed errors, results/owned return data and dynamic counts. |
| `orchestrator::execute_guest_{push1,add,sub,pop,dup1}` and four seeded adapters | Compiler singleton integration tests, conformance `rv64_guest_sub`, `benchmark::run_guest_benchmark`, historical snapshot/probes. Preserve all nine functions and the default stack/gas/operand ordering. |
| `Opcode` and `execution::{Rv64Runner,Rv64Execution,InstructionMetrics,OperandCase,directed_cases,random_u256,hex,DEFAULT_RANDOM_SEED}` | ferreth-conformance's `run_evm`, benchmark, arithmetic test support, `rv64_execution`, PUSH32 differential inputs, compiler `rv64_execution`, `rv64_executor` and research. Preserve root and module imports, field names, methods and deterministic formatting/vectors. |
| `rv64::executor`, `rv64::guest`, `rv64::memory` | Compiler and conformance tests seed and step images directly; research linking-spike validates layout and routes. Public consumers implement/use the trait, construct reports, use register aliases, guest metadata, word helpers, errors and memory constants. Preserve public type and function paths, trait signatures and low-level semantics. |
| `rv64::opcodes::{add,sub,push,dup,pop}` | Public module paths remain following Ghost of RO. Current emitter functions are crate-visible, and canonical lowering calls them internally. No reason to alter public module visibility in housekeeping. |
| `compiler` exception constants, orchestrator underflow alias and `EXECUTOR_IDENTITY` | CLI exception labels, conformance, compiler and research integration tests use the constants. Guest JSON uses identity directly and result exposes it. Preserve values, types, paths and serialization. |

The current CLI supports `decode --bytecode HEX` and `execute --bytecode HEX [--gas U64] [--show-rv64]`. `translate --op` and isolated `execute --op` were retired intentionally in December 15 commits. The Rust singleton adapters and standalone APIs were explicitly retained. The independent leaf runner survives removal of the historical Rust stack interpreter and patch linkers. Current tests and qualified research scripts consume these APIs. The standalone historical Rust consumers include `research/audits/v0.2.0/probes/differential`, `research/four-engines/phase-3b/endurance.rs`, `research/frontier/probe.rs`, `research/giant-word/layout.rs`, and `research/guest-linking/phase-0.3/observe.rs` and `phase-0.4-0.5/probe.rs`. Archived probes referencing retired artifacts should be replayed at their recorded revisions, as required by Ghost of RO. They supply history, while the live `ferreth-linking-spike` workspace tests and existing public paths must continue compiling. [December 15 decisions](../bitacora/2026-12-15.md) · [Ghost of RO inventory](ghost-of-ro.md) · [CLI runbook](../runbooks/cli.md)

### 2. Evaluation of maintainer observations

The classifications apply to the actual proposal, with compatibility requirements and future decisions called out even where the immediate change is useful. All dispositions below are recommendations.

| Proposal | Classification | Disposition |
| --- | --- | --- |
| Extract inline orchestrator tests | Cosmetic, low-risk maintainability | Accept as a pure move preserving test identities. |
| Separate isolated opcode execution adapters | Genuine responsibility separation | Accept as private child module with existing reexports and error mapping. |
| Group standalone arithmetic infrastructure | Genuine ownership clarification, mostly physical relocation | Accept small grouping under existing private standalone module. Retain public facade and shared leaf generation. |
| Separate symbolic lowering, composition and final-image binding | Genuine architectural improvement | Accept incremental private extraction using existing representations. Keep independent verifier boundary intact. |
| Consolidate `PublisherRole` and `Publisher` | Genuine local simplification | Consolidate the two emitter-side enums only after preserving ordering and names. |
| Clarify guest ABI ownership, including exception codes | Genuine dependency correction | Place numeric ABI constants with guest state and reexport old paths. Larger ABI redesign is a future decision. |
| Executor identity and duplicated execution bound | Identity ownership and bound consolidation are genuine small improvements; changing provenance output or bound semantics requires decisions | Preserve label and numerical budget, relocate identity to backend and centralize exact image-word calculation. |

#### RF-057 — Extract orchestrator tests without altering qualification identities

`orchestrator.rs` ends with eight inline tests in `#[cfg(test)] mod tests`, followed by separate `mload_tests`, `mstore_tests`, `return_tests` files. The inline witnesses cover window mismatch even at equal rounded capacity, raw one- and three-word self-loop limits, publisher remaining budget, full-stack overflow, normal PUSH, singleton arithmetic image equality and linked source reassembly. They inspect private helpers, so a child-module extraction is natural. Move only that block to `orchestrator/tests.rs`, preserving `orchestrator::tests::*` and the existing three other module names. No production visibility or raw-runner change is needed. A separate integration-test conversion would expose internals or weaken fixture access with little benefit. Historical release procedure [gates 12–15](../releases/v0.2.1-gates.md) selects `orchestrator::tests::raw_program_enforces` and `orchestrator::tests::publisher_exhausts_only_the_budget_left_by_the_body`; a misplaced module can silently select zero tests. Require inventory equality and nonzero exact selections. [Tests extracted at H1](../../crates/ferreth-compiler/src/orchestrator/tests.rs)

#### RF-058 — Isolated guest adapters are compatibility entry points to one runner

There are nine singleton entry functions. PUSH1 supplies `[0x60, immediate]` and an empty stack via canonical execution. ADD/SUB seed `[a,b]` (SUB computes `b-a`) and compile one opcode at implicit `u64::MAX`; their seeded routes deliberately call `map_compilation_error`, converting layout and link errors to the older top-level `OrchestratorError` variants. POP and DUP1 default to `[0]` and their seeded variants propagate `CompileError` through `From` as `OrchestratorError::Compile`. Canonical bytecode execution likewise wraps compile errors. These differences derive from source. Some mappings may be unreachable in normal singleton compilation on current images. Stack-depth checks occur inside execution after compilation/window binding. Retain error mapping, sequencing, initial stack and budget.

Move the singleton functions plus `map_compilation_error` to private `orchestrator/isolated.rs` and reexport the same nine names from `orchestrator`. Leave `execute_linked_program`, verified execution, `PublisherStops`, initialization, resource/terminal validation and instruction accounting in the orchestrator. The child can call the existing parent functions. Avoid expanding wrapper coverage, unifying different mappings, or recreating the host stack interpreter. This boundary is already supported by the ADR-001 shared ABI decision and RF-032's retirement of RO. [Adapters relocated at H2](../../crates/ferreth-compiler/src/orchestrator/isolated.rs) · [RF-032](ghost-of-ro.md)

#### RF-059 — Standalone arithmetic is an independent measurement harness

`standalone_arithmetic.rs` owns `Opcode` while `execution.rs` owns everything needed for its operand and instruction evidence. Both compile the leaf through `Opcode::assembly` and the low-level executor, independently of canonical frames. `Rv64Runner` reuses one executor, sets a0/a1/a2 pointers to DRAM offsets `0x1000/0x1020/0x1040` and ra to its appended EBREAK sentinel. It uses a 256-step bound and requires observed count equal to static classified words, excludes EBREAK from metrics and hashes, preserves pointer-ABI SUB `a-b` (canonical wrapper passes top first), and exposes the historical directed and seeded vector sequence. Moving a public method or changing a seed/format would alter downstream reports. ADR-001 explicitly preserves arithmetic benchmark comparability. The December 15 `61e7c27` move made `Opcode` private in implementation with root reexport, while `e28bcf4` moved standalone emitters alongside their shared RV64 leaves. Those changes establish the current boundary.

Group `execution.rs` implementation beneath `standalone_arithmetic` (for example `standalone_arithmetic/runner.rs`), retaining `execution.rs` as a public reexport facade for its existing names and keeping the root `Opcode` reexport. Keep `write_add_core` and `write_sub_core` in `rv64::opcodes`, shared between pointer routine and metered stack wrapper without duplicating either leaf. Leave `InstructionMetrics`, `OperandCase` and deterministic input utilities with the harness unless a future actual consumer requires extraction. Moving only the selector again, splitting a metrics directory, or converting standalone execution to a canonical guest frame offers little benefit and could change evidence. The arithmetic reference uses the same operation selector but an independent REVM calculation. Keep it that way. [ADR-001 benchmark compatibility](../adr/001-evm-guest-state-abi.md#8-benchmark-compatibility) · [Arithmetic core decision](../../research/guest-linking/phase-2.3c-symbolic-arithmetic.md) · [Benchmark contract](../runbooks/benchmark.md)

#### RF-060 — Lowering, composition and binding have distinct inputs and trust responsibilities

`symbolic.rs` (469 lines) combines several stages. `compile_for_window` validates the window before decoding, constructs the independent expected fragment sequence from decoded instructions and source bytes, lowers via `lower_decoded`, then calls `compose_for_window`. Lowering currently chooses deterministic occurrence-based entry and successor names, STOP fragment, PUSH padding and opcode dispatch; generator owns body/declarations. Composition checks duplicate entries, builds sorted role inventory including Normal, emits source in fragment/publisher order, projects one 4-byte word per instruction line, checks code bounds, and performs one asm-rs assembly at ENTRY_PC. Binding resolves publisher and fragment labels, walks fragments backwards to bound transfer ownership, checks local/external declarations, constructs `VerifiedImage` only via its verifier constructor, and computes resident publisher counts; composition checks actual versus projected byte length after binding. Errors, including layout/link variants and messages, depend on this order.

Propose private modules under the existing symbolic parent (`fragment`, `lowering`, `compose`, `binding`), with `compile` and `compile_for_window` remaining the coordinator. Exact names are flexible. Keep the existing `SymbolicFragment`, `ExternalDeclaration`, `LocalDeclaration`, `Transfer` and verifier `Fragment` representations, moving only the code and visibility needed by their consumers. The parent can reexport the declaration types crate-internally, and keep test fixture adapters at their current test module paths. Lowering owns `lower_decoded` and `stop_fragment`; composition owns duplicate names, role inventory/order, source projection and assembly; binding owns label resolution, owned declaration sites and verification calls followed by the final compiled artifact and static publisher sizes. `rv64::verify` retains sole control of accepted bytes, routes and bound window. Keep its independent expectation derivation and exact word templates even though emitters import descriptor types for test fixtures. A later simplification of the test-only `fixed_layout` inputs would require carefully replacing fixtures and proving their negative controls still exercise both checks, and is unnecessary now.

The historical Phase 2.3 Option B specifically chose an emitted source/namespace/transfer record and independent final checks over a general IR. Numeric patching and reassembly-only validation were retired after LF-026/LF-027 and the RF-023–026 witnesses. Tests such as `matching_pop_continuation_cannot_skip_the_next_fragment`, `declaration_site_must_belong_to_its_fragment` and the coherent shift mutations show why labels or declarations cannot certify their own correctness. Keep duplicate-label errors, source diagnostic precedence, owned transfer range checks, actual decoded branch fields, complete literal layouts, graph checks, and window-bound verified routes. The graph check is explicitly invoked for memory-bearing or word-operation images; other admitted fragments rely on their exact verified layouts. ADD/SUB backward leaf returns remain constrained to one continuation. Physical-PC nonrepetition is the current bounded-domain basis, including the constrained backward leaf return. Changing label conventions, relaxing transfer ownership, inferring expected fragments from emitted declarations, sharing assembler output as a verification template, or replacing these stages with a general graph/IR requires a distinct architectural decision. [Phase 2.3 boundary review](../../research/guest-linking/phase-2.3-boundary-review.md) · [Linking research](ferreth-guest-linking.md) · [Shift rejection and requalification](../bitacora/2026-12-18.md#checkpoint-3-verifier-requalification)

#### RF-061 — Consolidate only the emission-side publisher representation

Three enums exist. `compiler::symbolic::PublisherRole` has six roles and ordered comparison. Its `publisher()` performs a one-to-one mapping to `compiler::publisher::Publisher`, which supplies the exact labels and source. `rv64::verify::Publisher` independently checks literal ABI words and exact boundary/order; `PublisherLayout` and `GuestTerminalRoute` additionally express expected inventory and validated runtime route. The first two enums are redundant representations of the same emitter roles. Use one emission-side type (retain `PublisherRole` in `compiler/publisher.rs` with `label` and `assembly`, and reexport crate-internally as needed). Its order must be **Normal, Underflow, Overflow, OutOfGas, Resource, Return**. The current generator enum declares Overflow before Underflow, so deriving `Ord` from that definition would change emitted source, publisher addresses, encoded transfers and verifier expectations. Preserve label strings `normal_exit`, `binary_stack_underflow_exit`, `push1_stack_overflow_exit`, `out_of_gas_exit`, `memory_capacity_exit`, `return_exit` even where names are historical. Inventory always includes Normal, including a RETURN-only frame. The normal publisher is 9 words, each resident exceptional publisher 10, resource 7 and RETURN 12. The public exceptional count excludes resource and RETURN. Runtime metrics count the selected route only. ABI and verifier/layout/route enums are separate contracts. Consolidating their inventory/order/body logic with the emitter would remove independence and require architectural review. [Emitter role consolidated at H5](../../crates/ferreth-compiler/src/compiler/publisher.rs#L10) · [Publisher emission](../../crates/ferreth-compiler/src/compiler/publisher.rs) · [Independent role derivation](../../crates/ferreth-compiler/src/rv64/verify.rs#L190) · [Publisher verification](../../crates/ferreth-compiler/src/rv64/verify.rs#L899)

#### RF-062 — ABI ownership belongs with guest state and layout

ADR-001 §6 explicitly assigns exception-code ownership to the EVM guest runtime. ADR-002 assigns accepted values despite the retained `PROVISIONAL_` spelling: 1 overflow, 2 underflow, 3 OOG, 0 on normal completion. The compiler currently defines all three public constants, publisher imports them, verifier imports them to construct terminal routes, and `GuestMetadata::validate_published_terminal` separately accepts `1..=3`. That makes the verifier depend on compiler for protocol values and obscures the natural owner. Move definitions into `rv64::guest` (or a private child containing only existing ABI definitions), with the same public constant names at `compiler` and the underflow alias at `orchestrator`. A crate-private definition plus a public constant alias can avoid exposing an additional path. Preserve type `u64`, names, numeric codes, the host validator's accepted set and error precedence. Use the guest-owned constants for emitter and route construction; keep independently encoded verifier checks, including literal store offsets and immediate values. If replacing the validation range with named alternatives, demonstrate identical accepted values and rejected unknown values. `GuestMetadata` structurally decodes a raw `u64`; verified results require route/status/code agreement. A typed public exception enum or renumbering would change the accepted API/ABI.

Current ownership is legitimately distributed across `memory` (physical map, fixed code and sentinel, EVM stack and selected window), `guest` (protocol and host access), and `executor` (architectural registers and execution mechanism). ADR-001 reserves guest `s0`/`s1`, `ra` leaf return, and native stack, and exposes the EVM aliases on `IntegerRegister`. Keep those public aliases, avoid circular dependency from executor into guest. `guest` owns explicit little-endian 48-byte `GuestMetadata`, full 88-byte initialized record, status codes 0/1/2 and success reason fields. Offsets are `0x00` status, `0x08` exception, `0x10` final s1, `0x18` limit, `0x20` live, `0x28` published, `0x30` resource tag, `0x38` active words, `0x40` reason, `0x48` return offset, `0x50` return length. The public 48-byte encoded-size constant and full initialized size are distinct. Fresh contiguous memory, 32-byte little-endian stack limbs, big-endian EVM memory words and status-last publication remain requirements. Resource route keeps RUNNING, encodes tagged affordable request in `+0x30`, checks sentinel and window, and returns typed host capacity error without EVM result. Normal STOP/EOF reason is 1, RETURN 2, exception reason 0. Raw `read_guest_result` accepts a legacy normal reason 0/1 and caller-provided report under its documented trust assumptions; canonical verified reader checks actual bound route and return range. Preserve this difference. Retain the remaining guest helpers at their current paths. Field-offset literals in emission and independent machine checks have evidentiary value. A broad ABI module, register reassignment or sharing generated layout encodings across producers and verifier offers little immediate benefit and can obscure regressions. Frame Inputs proposals for the appended metadata and disjoint calldata window are still unapproved. [ADR-001](../adr/001-evm-guest-state-abi.md) · [ADR-002](../adr/002-cancun-evm-gas-metering.md) · [Guest result validation](../../crates/ferreth-compiler/src/rv64/guest.rs#L729) · [Frame Inputs proposal](first-memory-architecture.md#proposed-phase-2c--frame-inputs-and-mload)

#### RF-063 — Executor identity is historical presentation, backend provenance is incomplete

`orchestrator::EXECUTOR_IDENTITY` is the public `&str` literal `rvemu 0.0.11`. `OrchestratorResult` stores it and returns it via `executor_identity()`. `ferreth-conformance::benchmark::GuestBenchmarkReport::to_json` uses the constant directly in the schema-version-1 `executor` field. Current production adapter in `rv64/executor/rvemu.rs` runs ferrum-rv: native headless contiguous DRAM; Wasm constructor chooses browser UART. Cargo package name/version still `rvemu 0.0.11`, so the string is factually correct as a package identity and insufficient to distinguish registry upstream from three released fork revisions. [The Four Engines](the-four-engines.md) documents the headless cutover. [The Hollow](the-hollow.md#ferreth-dependency-qualification) records the v0.2.0 pin and canonical constructor while preserving benchmark and historical image identity. `Cargo.lock` is authoritative for the actual source and revision. Changing the identity string alone would alter byte-stable guest JSON and public result values. The provenance ambiguity is confirmed by source inspection and historical artifact, with no indication of incorrect execution.

Place the compatibility label with the concrete backend implementation, expose it internally through the executor module, and keep the existing public constant as an alias at `orchestrator::EXECUTOR_IDENTITY`. Preserve the result accessor and exact JSON string. The backend owns the value even if the public facade remains the same. Keeping a result field despite a single backend preserves the current struct's derived Debug/equality behavior. No new trait method, configurable executor, runtime introspection, build script or feature is required. If maintainers want precise backend identity in artifacts, decide schema/version, source revision and platform/constructor metadata separately; continue recording pin, revision, and constructor in qualification records. [Backend](../../crates/ferreth-compiler/src/rv64/executor/rvemu.rs) · [Guest benchmark](../../crates/ferreth-conformance/src/benchmark.rs) · [Frozen report](../../research/ghost-of-ro/guest-benchmarks.json) · [Independent ferrum-rv package identity review](ferrum-rv-package-identity.md)

#### RF-064 — One image-word calculation, caller-owned execution policy

`CompiledRv64Program::instruction_limit()` computes `machine_code().len() as u64 / RV64_INSTRUCTION_SIZE`. `orchestrator::execute_program` computes `u64::try_from(machine_code.len() / 4).expect(...)`. The canonical image is validated for alignment and length; the two expressions agree across supported hosts. The latter is also used by test-only `execute_raw_program`, which intentionally bypasses image verification to exercise execution-limit and publication faults. `VerifiedImage` binds exact bytes, stops, terminal routes and validated memory window, and yields execution parts only when the requested window equals the verified one (even if rounded capacity matches). The orchestrator supplies `N` to `execute_until` to stop before the selected publisher, then `N - completed_body` via checked subtraction to `execute` until EXIT_PC. The publisher entry is counted once, sentinel excluded. The executor's caller-supplied limit applies to successfully completed steps, with pre-fetch stop check before limit check. `ExecutionAccounting`, `InstructionLimitExceeded`, executor faults and EVM OOG are distinct. `Rv64Runner` uses an unrelated 256-step leaf harness limit and remains untouched. Direct-step tests compute or consume `N` for independent boundary assertions; they retain their numerical expectations.

Consolidate production count calculation using the existing `RV64_INSTRUCTION_SIZE` in one crate-private image-word helper colocated with the code layout in `rv64::memory`, used by the compiled accessor and raw/verified execution path. The helper computes encoded words under the existing execution proof. Preserve integer truncation for raw test paths and all established checks, including checked subtraction/addition, error variants, the 262,143-word reservation and full code validation before execution. Do not add a cached count field that could disagree with image bytes. A second option is to compute the verified limit on `VerifiedImage` and pass it from execution parts, but this adds a raw-test calculation or new carried state; the one arithmetic helper is sufficient now. Ownership of a future execution budget for repeated PCs must be decided in The Labyrinth separately from the executor mechanism and image length. No increase, dynamic gas-derived bound, repeated-PC execution, loop or watchdog design is approved here. [Compiled accessor](../../crates/ferreth-compiler/src/compiler.rs#L53) · [Runner](../../crates/ferreth-compiler/src/orchestrator.rs#L287) · [Executor loop](../../crates/ferreth-compiler/src/rv64/executor/rvemu.rs#L125) · [First Memory execution-bound finding](first-memory-architecture.md#final-phase-2a-disposition) · [Labyrinth roadmap](../plans/the-first-coin.md#roadmap)

## Findings and conclusions

RF-057 is housekeeping at the file level. RF-058–064 address concrete ownership or dependency issues while retaining existing APIs and behavior. The critical changes before either future milestone are the compiler stage split, guest-owned ABI constants, and clear ownership of the current execution bound. Test extraction, singleton isolation, publisher consolidation and standalone grouping reduce review cost and can be accepted independently. None is a semantic prerequisite for MLOAD or proof of future opcode feasibility. There is no evidence here that canonical execution needs an architectural rewrite.

The accepted contracts fully specify the current guest path even where implementation placement is historical. ADR-001 initially left stable exception encodings open. ADR-002 resolves the values for the current scope. Preserve the provisional constant spelling as a public compatibility detail. The existing backend identity correctly reflects the Cargo package version and needs locked-source information to provide complete provenance. The old linking report and Ghost of RO qualification also contain historical inventories and publisher sizes appropriate to their earlier baselines. Current metered images and accepted later evidence control today's scope.

The reviewed behavior is consistent with the applicable accepted ADRs. This review established ownership issues and a provenance limitation. That conclusion is limited to source dependencies and the reviewed contracts. No new runtime, mutation, parity, capacity or platform experiment was performed. In particular, full future image identity still needs candidate-to-baseline comparison. Existing captures cover selected historical cases, and the current accepted suite provides more coverage. Neither constitutes a comparison against a hypothetical refactor.

## Implications for Ferreth — proposed qualification checkpoints

All checkpoints are proposed. Approval of the review or a future checkpoint does not authorize Frame Inputs or Labyrinth implementation. Each checkpoint is independently acceptable or deferrable. Freeze the exact approved preceding revision before work, constrain the diff to the listed files and direct test/evidence needed for qualification, and ask the maintainer to accept the exact resulting source revision. Do not proceed to another checkpoint on unresolved code/ABI/result differences. Preserve all previous accepted regressions, pins and archived evidence.

### Common qualification contract

1. **API and discovery.** Record `cargo test --frozen --workspace -- --list` at the accepted baseline and candidate, including ignored names. Compare qualified test names, targets and totals, using the separate `--ignored --list` inventory for ignored cases. Require every focused selection to discover its expected tests. Use existing public consumer compilation (all targets, docs and workspace) and review public signature/visibility diff, including inherent/trait methods, fields, enum cases and reexports. A temporary scratch client can compile the old public paths and types if the existing tests do not exercise every reexport. Keep the CLI forms and status/error text under their existing tests. The baseline has 424 passed, 0 failed, 8 ignored over 45 targets. Any approved additional qualification-only tests must be accounted for explicitly in a revised count.
2. **Identity.** Capture the same inputs with the same locked dependencies on baseline and candidate in disposable checkouts. Compare complete assembly text and machine bytes (with recorded SHA-256 and lengths), publisher PC ordering, normal and exceptional resident counts, entry/exit addresses, instruction limit and compilation errors including variants, offsets and messages. Compare selected publisher and actual stage counts, terminal status/code/reason, complete stack, settled and used gas, output and active memory where relevant. Record initial stack, budget and memory window; compare exact host error variants and diagnostics. Do not refresh goldens from the candidate. Run the existing [63-specimen Ghost comparator](../../research/ghost-of-ro/README.md), retaining all fields. Supplement it with a bounded baseline/candidate capture of all currently admitted opcode encodings and recent memory, indexed stack and word cases. The [Hollow observation procedure](../../research/the-hollow/ferreth/README.md) provides a precedent and input/output format, pinned to its earlier revision. Reuse its method only after adapting a symmetric scratch capture to today's approved baseline and expanded coverage. Its 2,064 image count and 2,791 frame count describe the historical qualification. Establish the new baseline inventory independently.
3. **Independence.** Keep exact-word tests and negative mutation witnesses unchanged, including coherent source/declaration changes and verifier rejection after assembler agreement. Continue deriving expected layout from decoded operations/original bytes, including PUSH padding and raw supported indexed/word identities. Preserve independent publisher inventory/body validation and physical-PC/window checks. Run the existing direct REVM Cancun differential and transaction-based differential tests under their established comparison conditions. Replay pinned EELS cases where applicable to the checkpoint using accepted inputs and the current reproduction procedures. Preserve raw reference observations and diagnostic normalization. Host-side bounds and resource failures remain separate from EVM gas and result outcomes.
4. **Runtime and tooling.** Execute the commands below serially where needed (native ferrum-rv writes fixed DTS/DTB names), with DTC available, Rust 1.98.1 and the locked environment. Use native Darwin arm64 and Linux arm64 for final combined qualification. Require the existing local format, Clippy, workspace tests, docs and Wasm build for each source candidate; obtain native Linux evidence for each accepted published revision as in the current process. Preserve exact SHA, tree, lockfile digest, command status, environment and observations with a reviewable evidence record. All historical ignored tests retain their dispositions. Run applicable opt-ins explicitly, and record the separate selections.

```sh
cargo fmt --all -- --check
cargo clippy --frozen --workspace --all-targets -- -D warnings
cargo test --frozen --workspace -- --list
cargo test --frozen --workspace -- --ignored --list
# Capture host and tools as in .github/workflows/ci.yml.
env -u FERRETH_AUD002_ENDURANCE -u FERRETH_GHOST_ACTUAL cargo test --frozen --workspace --no-fail-fast -- --test-threads=1 </dev/null
RUSTDOCFLAGS='-D warnings' cargo doc --frozen --workspace --no-deps
cargo check --frozen --target wasm32-unknown-unknown -p ferreth-compiler --lib
git diff --check
shasum -a 256 Cargo.lock
```

Native arm64 execution evidence and compile-only Wasm remain separate. Browser runtime, full EVM/Cancun conformance, full ERC-20 behavior, native RV64 hardware, arbitrary raw-image execution and the accepted resource/allocation limits remain outside the qualified domain.

### Bounded checkpoint sequence

The focused gates below supplement the common contract. Command filters must select the expected cases. No checkpoint requires a future checkpoint for correctness.

| Checkpoint and finding | Allowed change | Focused regression requirement / qualification |
| --- | --- | --- |
| H1 — extract eight orchestrator tests (RF-057) | `orchestrator.rs` and `orchestrator/tests.rs` only. Keep the exact module paths and test bodies. | `cargo test --frozen -p ferreth-compiler --lib orchestrator::tests:: -- --test-threads=1` must select eight tests. Existing raw self-loop 1/3-word rejection, remaining publisher budget 9, selected 65 vs 64 window rejection, stack/publisher and canonical equality cases retain expected behavior. Exact discovery equality. |
| H2 — private isolated adapters (RF-058) | Move nine functions plus mapping into `orchestrator/isolated.rs`, parent reexports. No canonical runner edits. | Run `rv64_guest_add_orchestrator`, `rv64_guest_sub_orchestrator`, `rv64_pop`, `rv64_dup1`, `rv64_execution` compiler integration targets, `rv64_guest_sub` conformance and `orchestrator::tests::isolated_arithmetic_uses_the_canonical_metered_image`. Compare one-op images for PUSH1 0/5/255, ADD/SUB with empty/one/two/full-depth stacks, default POP/DUP1 plus underflow/full-depth seeded routes. Include excessive seed depth and implicit max gas. Preserve variant mapping through source review and targeted fixture if needed. Exact guest benchmark output. |
| H3 — arithmetic grouping (RF-059) | Private child of `standalone_arithmetic`, existing `execution` public facade. No leaf, generator, classification, random vector, operand layout, or serializer edits. | Compiler/conformance `rv64_execution`, `rv64_executor`, symbolic `standalone_arithmetic_core_words_and_fingerprints_match`, standalone `Opcode` test. Run accepted arithmetic JSON with seed 42 and 1,000 random plus 12 directed cases each. ADD and SUB both 34 instructions/case, 34,408 total, hashes `0xf1fff32ff47962f3` and `0x9f008f320eeb7a7b`, full JSON equality. Compare leaf assembly and guest wrapper images. |
| H4 — ABI constants (RF-062) | `rv64/guest.rs` or private ABI child, compatibility reexports in `compiler.rs` and `orchestrator.rs`, imports in publisher and verifier as needed. Keep all actual machine templates independent. | `rv64_guest_initialization`, `rv64_guest_memory`, `rv64_guest_result`, `rv64_return`, `rv64_frame_gas`, memory conformance, `rv64::guest` unit tests and verifier publisher mutations. Compare 48/88-byte records, all codes and unknown code rejection, exact offsets, status-last, final-s1 mismatch, gas settlement, resource marker and return-range checks. Replay charge-first short/exact gas, overflow and underflow with prefix state. Verify old constant paths, types and CLI labels. |
| H5 — emitter publisher consolidation (RF-061) | `compiler/publisher.rs`, symbolic import/reexport, emitter imports if needed. Keep verifier, ordered role semantics and labels. | Run `compiler::symbolic::tests` and `rv64::verify::tests`, with special emphasis on `public_publisher_inventory_counts_resident_exceptional_bodies`, normal status-last and corrupted OOG publication. Compare all publisher inventories reachable in the accepted domain, including empty EOF, STOP, PUSH-only, POP-only, DUP, MLOAD/MSTORE and explicit RETURN. Compare entire source, bound PCs, static counts and dynamic selected routes; far publisher positions and all mutation witnesses. |
| H6a — extract fragment declarations and lowering (RF-060) | Existing `compiler/symbolic.rs` plus private child files, preserve crate-private imports/reexports and test namespace. Move the minimal declaration records and lower/stop functions. Leave code body and binder logic intact. | Full symbolic suite, decoder/disassembler tests, admission and large PUSH32 padding, indexed stack and word conformance. Compare exact unsupported offsets, unique entry/continuation names, terminal cutoff/dead bytes and full-width PUSH data. Confirm expected descriptors still constructed through `Fragment::from_decoded` before lowering. |
| H6b — extract composition and binding (RF-060) | Remaining compose/emission/assembly and binding helpers to two private children. `compile_for_window` remains coordination. No change to verifier implementations or artifact visibility. | Full symbolic and verifier mutation suites, Ghost capture, exact baseline/candidate matrix, all current capacity probes and historical linking-spike capacity probe. Check missing, duplicate, foreign-owner and misdirected transfer, unexpected expansion, coherent bad continuation, shift per-word/coherent mutations, MLOAD/RETURN exact template changes, label and image reservation failures. Double-check ordering of layout/decode/link errors and observed code length. Maintain `VerifiedImage` constructor as sole authority. |
| H7 — backend label (RF-063) | Move identity constant into concrete executor adapter, reexport through existing orchestrator path. No trait change or dependency update. | Compare exact guest benchmark bytes (including `executor`) and result accessor for valid/exceptional frames. `rv64_executor` and `rv64_lifecycle`, all five typed DRAM boundary cases, native/Wasm checks. Record frozen dependency ID and constructor. |
| H8 — shared image word count (RF-064) | Add one private pure count helper to `rv64/memory.rs`, use in compiler and orchestrator. No budget semantics change. | Exact body/publisher limit witnesses H1, low-level `rv64_executor`, combined word and memory stepped cases and exact reservation (262,143 words, one extra rejected). Confirm empty/STOP at bound, distant publishers, pre-fetch sentinel, raw malformed/loop limit, count coherence and typed failures. Compare compiled image identity and full execution output, including prior-effects/gas/error behavior. |
| H9 — combined qualification | No further production change. Integrate accepted checkpoints only after individual review. | Run common contract with all focused gates, frozen exact images and results, reference regressions and capacity opt-ins. Obtain independent adversarial review (separate from the implementation author) of boundaries and all acceptance evidence, then maintainer disposition and native qualification at the exact approved revision before advancing the roadmap. |

H1/H2 can be sequenced first for ease of review. H3 and H7 are independent of the compiler stage split. H4 and H5 can precede H6 so compiler extraction uses the final existing-contract ownership. H8 can follow H6, or qualify separately beforehand. The plan permits stopping after any accepted increment; housekeeping should remain small and should not acquire a new implementation framework.

#### Exact-output matrix and existing opt-ins

In addition to the existing workspace tests and historical captures, use the accepted MLOAD and combined-word examples, memory-window fixtures and indexed stack cases as the baseline for H4–H8/H9. Cover each admitted PUSH width plus truncated forms, all DUP/SWAP depths, ten word operations, ADD/SUB leaf call/return, POP/GAS, MSTORE/MLOAD/RETURN, STOP/EOF and rejected/dead-tail input. Use existing directed vectors and seeded inputs instead of inventing new semantics. At least one case for each resident publisher combination and its actual reachable outcome should compare bytes, metadata, gas and dynamic counts. Include zero/exact/one-short and max budgets, empty/full stack, memory offsets 0/1/31/32/33, full-width impossible offsets, equal rounded but distinct windows, affordable capacity versus OOG and RETURN empty/nonempty with prior state. Existing full-length reservation regressions compare the last accepted image and reject one-word excess. Source/key expectations for these inputs come from approved regressions, not from the proposed modules.

```sh
# Existing historical identity comparison and exact benchmark commands.
# Use the comparator and temporary captures documented in research/ghost-of-ro/README.md.
# Four canonical capacity probes, preserving qualified full names.
cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests::gas::gas_capacity_boundary -- --ignored --exact --nocapture --test-threads=1
cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests::pop_dup1::pop_dup1_capacity_probe -- --ignored --exact --nocapture --test-threads=1
cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests::push1_capacity_boundary -- --ignored --exact --nocapture --test-threads=1
cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests::push32::push32_capacity_boundary -- --ignored --exact --nocapture --test-threads=1
cargo test --frozen -p ferreth-linking-spike --test capacity_probe -- --ignored --nocapture --test-threads=1
# Bounded lifecycle plus existing optional 5,000-frame endurance for backend-related combined qualification.
FERRETH_AUD002_ENDURANCE=1 cargo test --frozen --release -p ferreth-compiler --test rv64_lifecycle -- --nocapture --test-threads=1 </dev/null
```

The legacy AUD-008 laboratory parent retains its old panic expectations. Use the individual child replay procedure at the accepted current pin and the permanent typed-fault regressions for current qualification. Replaying the historical parent on the fixed backend would fail its obsolete expectation. Existing evidence and unqualified categories remain governed by [v0.2.1 qualification gates](../releases/v0.2.1-gates.md), with current source/test totals and MLOAD/Word/Indexed Stack gates superseding earlier inventory/totals. The ignored Ghost observation test and historical capacity probes run explicitly in their applicable gates. `run_laboratory` and `specimen_child` retain the separate AUD-008 disposition. Do not silently delete or enable ignored tests.

## References and reproduction

- Accepted authority: [ADR-001 guest ABI](../adr/001-evm-guest-state-abi.md), [ADR-002 Cancun gas](../adr/002-cancun-evm-gas-metering.md), [First Memory architecture and MLOAD acceptance](first-memory-architecture.md), [First Coin roadmap](../plans/the-first-coin.md).
- Historical architecture and decisions: [The Phase 2.3 boundary review](../../research/guest-linking/phase-2.3-boundary-review.md), [Phase 2.4 public cutover](../../research/guest-linking/phase-2.4-public-cutover.md), [Ghost of RO](ghost-of-ro.md), [December 15 public API and structural cleanup](../bitacora/2026-12-15.md), [The Four Engines](the-four-engines.md), [The Hollow](the-hollow.md), [Human-Led Walk](../../research/guest-linking/ferreth-human-led-walk.md).
- Qualification evidence: [Ghost baseline comparator](../../research/ghost-of-ro/README.md), [Hollow observation reproduction](../../research/the-hollow/ferreth/README.md), [benchmark and JSON recipe](../runbooks/benchmark.md), [v0.2.1 acceptance](../releases/v0.2.1-acceptance.md), [Indexed Stack acceptance](../bitacora/2026-12-17.md#indexed-stack-final-acceptance), [The Word requalification](../bitacora/2026-12-18.md#checkpoint-3-verifier-requalification), [MLOAD reference and verification](first-memory-architecture.md#mload-only-implementation-and-qualification).

The structural review used the accepted baseline, inspected dependency trees and source, and produced the checkpoint plan. Subsequent approval and implementation status are recorded below. Frame Inputs, future ABI changes and repeated-PC execution are independent architectural decisions.

## Maintainer approval and grouped qualification

On December 19 the maintainer approved the direction with four grouped checkpoints. A contains H1–H3, B contains H4–H5, C contains H6a–H6b, and D contains H7–H9. Retain small local commits for individual changes, run each focused gate and run full workspace qualification at each group. Capture accepted baseline before production changes. Preserve exact generated source, images and observable behavior in combined qualification, independent verifier, historical public APIs, benchmark identity, diagnostic behavior and qualified test names. Pause at A for maintainer review before beginning B. No intermediate publication authorized. All future opcode, ABI-semantic and execution-policy decisions remain deferred.

The [frozen baseline witness](../../research/compiler-housekeeping/README.md) records current image/result observations, test inventory, benchmark output and the historical Ghost comparison disposition. It is the comparison baseline for all housekeeping groups. The earlier Ghost snapshot remains archived and its current MLOAD hash differences were observed before implementation.

## Checkpoint A — structural housekeeping qualification

Status — H1–H3 implemented and qualified locally. Awaiting maintainer review of exact source SHA `13cd09ea2369a4e31fb79e2b901aff25d7e1126e`, tree `9a0beb9f988e716fd875b0a7b53bc83f530752db`. No B–D source work has begun.

| Increment | Local commit and focused qualification |
| --- | --- |
| Approved baseline and plan | `5c994d62f599dd293eb874d8977ae017dcca19ce`. The baseline [capture record](../../research/compiler-housekeeping/README.md) includes prior-at-baseline failures and dispositions. |
| H1 / RF-057 | `c818be9609e461eed1641dfcc5e169bb1b037f34`. Extracted eight tests into `orchestrator/tests.rs`, preserving `orchestrator::tests::*`. Eight passed, zero failed in `cargo test --frozen -p ferreth-compiler --lib orchestrator::tests:: -- --test-threads=1`. Initial formatting check exposed two wrapped expressions after dedenting. Formatted the moved file and reran the eight tests successfully. All original test-body tokens were preserved. |
| H2 / RF-058 | `8ac046b86d4cbdf131df3702c6f1aaeeda6dce5e`. Moved nine singleton functions and private compile-error mapper to `orchestrator/isolated.rs`, preserving public reexports. All function bodies match the previous source exactly. Compiler integration gates (`rv64_guest_add_orchestrator`, `rv64_guest_sub_orchestrator`, `rv64_pop`, `rv64_dup1`, `rv64_execution`) 17/17. Conformance `rv64_guest_sub` 1/1, exact singleton image witness 1/1. Guest benchmark stdout matches baseline. |
| H3 / RF-059 | `13cd09ea2369a4e31fb79e2b901aff25d7e1126e`. Relocated the standalone arithmetic runner, metrics and inputs under `standalone_arithmetic/runner.rs`, leaving the public `execution` module as explicit reexports. The moved file differs only in the imports of the existing opcode and executor. Compiler integration `rv64_execution` and `rv64_executor` 20/20; conformance `rv64_execution` 7/7; exact core words/fingerprints 1/1; selector test 1/1. Arithmetic benchmark stdout matches baseline. |

### Grouped qualification

Darwin arm64, Rust/Cargo 1.98.1 and DTC 1.8.1. Same dependency source and lock digest `af5d159ed8de9e8f663bb7fb2902f9244d5c2451d2c1ed047ffa33e9873d94db`. Candidate was clean at freeze. Actual commands (all exit 0, except the already recorded baseline-only attempts).

| Check | Observed result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass. |
| `cargo clippy --frozen --workspace --all-targets -- -D warnings` | Pass. |
| `RUSTDOCFLAGS='-D warnings' cargo doc --frozen --workspace --no-deps` | Pass. |
| `cargo check --frozen --target wasm32-unknown-unknown -p ferreth-compiler --lib` | Pass, compile-only. |
| `cargo test --frozen --workspace -- --list`; `cargo test --frozen --workspace -- --ignored --list` | Entire stdout byte-identical to both frozen inventory files. 432 named tests, eight ignored. |
| `env -u FERRETH_AUD002_ENDURANCE -u FERRETH_GHOST_ACTUAL cargo test --frozen --workspace --no-fail-fast -- --test-threads=1 </dev/null` | 424 passed, 0 failed, 8 ignored, 0 filtered, 45 target summaries (132.03 s summed durations). |
| `cargo run --frozen -q -p ferreth-conformance -- bench --op ALL --cases 1000 --seed 42 --format json` | Byte-identical to frozen current baseline. ADD and SUB each 1,012/1,012, 34 instructions each, hashes `0xf1fff32ff47962f3` and `0x9f008f320eeb7a7b`. |
| `cargo run --frozen -q -p ferreth-conformance -- bench guest --format json` | Byte-identical to frozen and historical metered JSON. Executor field unchanged. |
| `python3 research/ghost-of-ro/compare.py --expected research/compiler-housekeeping/ghost-baseline.tsv` | 63 expected, 63 actual, 0 differences. Historical earlier snapshot remains intact. |
| `python3 -B research/compiler-housekeeping/capture.py capture . /tmp/ferreth-housekeeping.77IzQa/checkpoint-a/capture` | 215 specimens, 1,894 files. SHA-256 manifest byte-identical (`d38d41eec345ea2d097c40e29da03836f4dadab972863891e045adee0b7614ee`). |
| `python3 -B research/compiler-housekeeping/capture.py compare /tmp/ferreth-housekeeping.77IzQa/baseline-approved/records /tmp/ferreth-housekeeping.77IzQa/checkpoint-a/capture/records` | 1,894 raw files match byte for byte. Includes compiled and executed assembly, encoded images, exact input/output and error records, metadata and selected publisher observations. A scratch negative control rejected both a changed byte and an unexpected file. |
| `git diff --check 311f066 HEAD`; lockfile and manifest diff | Pass. Production diff limited to six authorized compiler source files. `compiler`, `rv64`, `evm`, and crate root are byte-identical to accepted baseline. All test additions are relocated existing tests. |

The [baseline reproduction](../../research/compiler-housekeeping/README.md) provides the pinned inputs, executable public-client procedure, exact inventory, benchmarks, Ghost observations and manifest. Raw baseline/candidate files and command logs are retained locally in `/tmp/ferreth-housekeeping.77IzQa`. The observed output identity is scoped to these inputs and previous independent regressions. Public path/consumer checks passed through the old entry points, strict rustdoc and all workspace targets. The type implementation location is now the private runner module. No ABI, compiler-stage, verifier, execution-policy or dependency changes were made.

The full native workspace and reference-based regressions ran. The separate canonical capacity and historical linking capacity opt-ins remain scheduled for compiler-stage and combined qualification, and optional backend endurance/individual AUD-008 replays remain scheduled for the backend-related checkpoint as applicable. No separate new pinned EELS experiment was needed for the structural moves. Native Linux arm64 qualification on this source SHA remains pending the combined checkpoint and separately authorized publication/qualification. Wasm is compile-only.

**Maintainer gate:** H1–H3 (RF-057–059) implemented and locally qualified, with exact source and outcome equivalence on the recorded matrix. H4–H9 (RF-060–064) remain unimplemented and unqualified. Review the three individual source commits and grouped evidence before B. Do not begin B or publish an intermediate candidate without maintainer disposition.

## Checkpoint A — structural acceptance

The maintainer found the grouped qualification satisfactory, requested the resulting module tree and source diff, and confirmed the intended boundaries on December 19 before H4 work began. Exact accepted source `13cd09ea2369a4e31fb79e2b901aff25d7e1126e` and documentation closure `108bfed80a6d3e5158ff93aedf0520ab735e5b81`. Only three Markdown files differ at the latter revision. Checkpoint B (H4–H5) is authorized for local qualification and review. C–D require subsequent disposition.

The resulting production module tree (with unchanged nested opcode, verifier and frontend test modules abbreviated) was presented for review.

```text
crates/ferreth-compiler/src/
├── lib.rs
├── main.rs
├── compiler.rs
│   ├── publisher.rs
│   └── symbolic.rs
│       └── tests.rs + tests/
├── evm/
│   ├── mod.rs
│   ├── decoder.rs + decoder/tests.rs
│   ├── disassembler.rs + disassembler/tests.rs
│   └── opcodes.rs + opcodes/tests.rs
├── hex.rs + hex/tests.rs
├── orchestrator.rs
│   ├── isolated.rs
│   ├── tests.rs
│   ├── mload_tests.rs
│   ├── mstore_tests.rs
│   └── return_tests.rs
├── execution.rs
├── standalone_arithmetic.rs
│   └── runner.rs
└── rv64/
    ├── mod.rs
    ├── executor/{mod.rs,rvemu.rs}
    ├── guest.rs + guest/return_tests.rs
    ├── memory.rs
    ├── opcodes/{mod.rs,add.rs,arithmetic.rs,dup.rs,evm_return.rs,gas.rs,mload.rs,mstore.rs,pop.rs,push.rs,sub.rs,swap.rs,word.rs}
    └── verify.rs + verify/{tests.rs,evm_return.rs,mload.rs,mstore.rs,word.rs}
```

Source-only diff from `5c994d6` to `13cd09e`:

| Path under `crates/ferreth-compiler/src/` | Added | Removed | Responsibility |
| --- | ---: | ---: | --- |
| `orchestrator.rs` | 9 | 258 | Canonical run and public singleton reexports |
| `orchestrator/isolated.rs` | 94 | 0 | Nine private singleton adapter implementations |
| `orchestrator/tests.rs` | 169 | 0 | Eight relocated unit tests |
| `execution.rs` | 3 | 389 | Public standalone arithmetic facade |
| `standalone_arithmetic.rs` | 2 | 0 | Standalone operation selection and private runner child |
| `standalone_arithmetic/runner.rs` | 394 | 0 | Standalone execution, metrics and operand inputs |
| Total | 671 | 647 | Six files, net +24 lines |

Confirmed by `git diff --numstat 5c994d6 13cd09e` and source inspection. Canonical compiler, RV64/guest/verification modules, frontend, crate root and dependency pins were identical to the accepted baseline at A. The maintainer confirmed these boundaries, including the proposed B ownership of guest exception codes and ordered emitter publisher roles while retaining independent verification.

## Checkpoint B — guest ABI and publisher ownership qualification

Status — H4–H5 implemented and locally qualified, pending maintainer review. Exact source candidate `3b729c946c6b2ca8b9cfe176a7c0954c6f2cd931`, tree `09ecf7423eece30105f1ff2430346d93aee4b566`. A was confirmed before H4 implementation. No C–D source work has begun. No publication authorized.

### H4 — guest exception ownership (RF-062)

Local commit `2fe18719b5c883bf86253663dee81d2726d5031e`. Crate-private overflow 1, underflow 2 and OOG 3 constants now reside in `rv64::guest`. All three historical `compiler` public `u64` constants alias those values, and `orchestrator::PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE` continues to reexport the compiler alias. The guest validator uses the three named alternatives, preserving the earlier numeric range. Publisher emission and the verifier's terminal-route metadata import the guest-owned values. Independent publisher word templates, expected inventory derivation, and layout/resource/RETURN checks remain unchanged. Neither initialized size nor the encoded prefix, register aliases, physical memory layout, metadata offsets, status or success reason, gas semantics, route selection, and error precedence changed. The verifier source after imports and all verifier submodules are byte-identical to A.

Focused checks (exit 0):

- `cargo test --frozen -p ferreth-compiler --test rv64_guest_initialization --test rv64_guest_memory --test rv64_guest_result --test rv64_return --test rv64_frame_gas -- --test-threads=1` — 52 passed.
- `cargo test --frozen -p ferreth-compiler --lib rv64::guest:: -- --test-threads=1` — 13 passed.
- `cargo test --frozen -p ferreth-compiler --lib rv64::verify::tests:: -- --test-threads=1` — 30 passed.
- `cargo test --frozen -p ferreth-conformance --test first_memory_reference --test mstore_conformance -- --test-threads=1` — 19 passed.
- `cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests::normal_publisher_writes_remaining_before_status -- --exact --test-threads=1` — 1 passed.
- Public-client ABI check compiled with `rustc --edition=2021 h4-abi.rs -L dependency=target/debug/deps --extern ferreth_compiler=target/debug/libferreth_compiler.rlib -o h4-abi` against a `cargo build --frozen -p ferreth-compiler --lib` artifact. Constant paths and boundary values below passed. The source is given to reproduce this focused check without adding or renaming workspace tests.

```rust
use ferreth_compiler::{
    compiler::{PROVISIONAL_STACK_OVERFLOW_EXCEPTION_CODE, PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE, OUT_OF_GAS_EXCEPTION_CODE},
    orchestrator::PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE as ORCHESTRATOR_UNDERFLOW,
    rv64::{guest::{GuestExecutionStatus, GuestMetadata, GuestMetadataError}, memory::EVM_STACK_REGION},
};
const CODES: [u64; 4] = [PROVISIONAL_STACK_OVERFLOW_EXCEPTION_CODE, PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE, OUT_OF_GAS_EXCEPTION_CODE, ORCHESTRATOR_UNDERFLOW];
fn main() {
    assert_eq!(CODES, [1, 2, 3, 2]);
    for code in [0, 1, 2, 3, 4, 42, u64::MAX] {
        let record = GuestMetadata::new(GuestExecutionStatus::GuestException, code, EVM_STACK_REGION.start(), 7, 0, 0);
        let result = record.validate_published_terminal(true, 7);
        if (1..=3).contains(&code) {
            assert_eq!(result.unwrap().exception_code(), code);
        } else {
            assert_eq!(result, Err(GuestMetadataError::UnknownExceptionCode(code)));
        }
    }
    println!("Public constant paths [1, 2, 3, 2], valid 1–3 and invalid 0/4/42/u64::MAX pass");
}
```

- Captured 215 public-client specimens, 1,894 exact files using the frozen baseline procedure. Manifest and raw records byte-identical to MLOAD baseline. Total focused workspace tests 115 passed, 0 failed. No workspace test modifications.

### H5 — emitter publisher ownership (RF-061)

Local commit `3b729c946c6b2ca8b9cfe176a7c0954c6f2cd931`. `compiler::publisher::PublisherRole` combines the prior emitter roles and assembly selector. `compiler::symbolic` crate-internally reexports it for existing emitter/test imports. Variant ordering matches the original `PublisherRole` ordering exactly (Normal, Underflow, Overflow, OutOfGas, Resource, Return). `label()` and `assembly()` bodies are byte-identical to A; `emit()` calls `role.assembly()` directly. The ordered set, source concatenation, assembler and binding are otherwise identical. The independent `rv64::verify::Publisher` and `PublisherLayout` remain as before, with no H5 verifier changes. `GuestTerminalRoute` remains the independently bound host result route.

Focused checks (exit 0):

- `cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests:: -- --test-threads=1` — 76 passed, 0 failed, 4 existing capacity probes ignored.
- `cargo test --frozen -p ferreth-compiler --lib rv64::verify::tests:: -- --test-threads=1` — 30 passed, 0 failed.
- Full 215-specimen public-client capture matched both 1,894-file manifest and each raw file. All eight reachable publisher inventories are represented by the following frozen specimens (remaining labels in exact source order). This verifies concrete relative ordering, publisher addresses and encoding; independent mutation tests establish rejection of incorrect images.

| Specimen | Ordered roles |
| --- | --- |
| `eof` | Normal |
| `gas` | Normal, Overflow, OutOfGas |
| `op-01-exact` | Normal, Underflow, OutOfGas |
| `dup-01` | Normal, Underflow, Overflow, OutOfGas |
| `memory-0-exact` | Normal, Underflow, OutOfGas, Resource |
| `mload-composition` | Normal, Underflow, Overflow, OutOfGas, Resource |
| `return-empty` | Normal, Underflow, OutOfGas, Resource, Return |
| `return-range` | Normal, Underflow, Overflow, OutOfGas, Resource, Return |

Total focused H5 workspace tests 106 passed, 0 failed, 4 ignored; plus exact-image evidence and all source ordering checks. Existing test names and source fixtures remained intact.

### B source review

`git diff --numstat 108bfed 3b729c9`:

| Path under `crates/ferreth-compiler/src/` | Added | Removed |
| --- | ---: | ---: |
| `compiler.rs` | 5 | 5 |
| `compiler/publisher.rs` | 8 | 8 |
| `compiler/symbolic.rs` | 4 | 29 |
| `rv64/guest.rs` | 13 | 1 |
| `rv64/verify.rs` | 5 | 9 |
| Total | 35 | 52 |

No change to source files outside these five. Stage separation, execution policy, memory layout, executor, gas charging, opcode coverage, generated instruction sequences, public API paths and dependency pins remain preserved. Source inspection confirmed exact verifier logic and submodules after imports, plus exact emitter label and assembly bodies and role variant ordering. The frozen capture demonstrated unchanged images and observable behavior across its bounded input matrix.

### Grouped qualification

Darwin arm64, Rust/Cargo 1.98.1 and DTC 1.8.1. Cargo.lock SHA-256 `af5d159ed8de9e8f663bb7fb2902f9244d5c2451d2c1ed047ffa33e9873d94db`. Candidate clean at freeze. Every grouped command exited 0.

| Check | Observed result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass. |
| `cargo clippy --frozen --workspace --all-targets -- -D warnings` | Pass. |
| `RUSTDOCFLAGS='-D warnings' cargo doc --frozen --workspace --no-deps` | Pass. |
| `cargo check --frozen --target wasm32-unknown-unknown -p ferreth-compiler --lib` | Pass, compile-only. |
| `cargo test --frozen --workspace -- --list` and `cargo test --frozen --workspace -- --ignored --list` | Both stdout captures byte-identical to the frozen test inventories (432 names, eight ignored). |
| `env -u FERRETH_AUD002_ENDURANCE -u FERRETH_GHOST_ACTUAL cargo test --frozen --workspace --no-fail-fast -- --test-threads=1 </dev/null` | 424 passed, 0 failed, 8 ignored, 0 filtered, 45 summaries (136.20 s summed durations). |
| `cargo run --frozen -q -p ferreth-conformance -- bench --op ALL --cases 1000 --seed 42 --format json` | Byte-identical arithmetic JSON. 1,012 cases per operation, 34 instructions each, unchanged hashes. |
| `cargo run --frozen -q -p ferreth-conformance -- bench guest --format json` | Byte-identical guest JSON and executor label. |
| `python3 research/ghost-of-ro/compare.py --expected research/compiler-housekeeping/ghost-baseline.tsv` | 63 expected, 63 actual, 0 differences. |
| `python3 -B research/compiler-housekeeping/capture.py capture . /tmp/ferreth-housekeeping.77IzQa/checkpoint-b/capture` | 215 specimens, 1,894 exact files. Manifest SHA-256 `d38d41eec345ea2d097c40e29da03836f4dadab972863891e045adee0b7614ee`, byte-identical to frozen baseline. |
| `python3 -B research/compiler-housekeeping/capture.py compare /tmp/ferreth-housekeeping.77IzQa/baseline-approved/records /tmp/ferreth-housekeeping.77IzQa/checkpoint-b/capture/records` | 1,894 raw files match byte for byte. Includes generated source and image, diagnostic outcomes, exact results/metadata, publisher selection and instruction counts. |
| `git diff --check 311f066 HEAD`; manifest and lockfile comparison | Pass. |

Raw outputs and command logs are retained in `/tmp/ferreth-housekeeping.77IzQa/checkpoint-b`, with the unchanged [tracked baseline and reproducible capture procedure](../../research/compiler-housekeeping/README.md). The separate capacity opt-ins remain scheduled for C and D. The exact reservation and far-publisher regressions ran in both the focused and grouped suites, and the Ghost snapshot includes the earlier capacity boundary images. The default workspace suite exercises the existing pinned-reference regressions. No new standalone EELS reference experiment, optional endurance campaign or historical AUD-008 laboratory replay was warranted by H4–H5. Linux arm64 qualification remains pending the combined and separately authorized publication/qualification gate. Wasm runtime is unqualified.

**Maintainer review gate:** A is accepted. B (RF-061–062) is implemented and locally qualified at exact source SHA `3b729c946c6b2ca8b9cfe176a7c0954c6f2cd931`. C–D remain gated. The next proposed action after maintainer acceptance is H6a, extraction of declarations and lowering. No publication or further implementation has been authorized at this review boundary.

## Checkpoint C — compiler-stage separation

The maintainer accepted Checkpoint B at exact source `3b729c946c6b2ca8b9cfe176a7c0954c6f2cd931` within its qualified scope and authorized H6a–H6b. The implementation remains scoped to RF-060. Checkpoint D and publication are unauthorized. C source candidate `129f0fdee6cbf8954bfce0646ace7d541e92d8c6`, tree `7a3e425896979ccbe82a6a9b097e7b4b8b588204`.

### Resulting boundaries

```text
compiler.rs
└── compiler/
    ├── publisher.rs
    ├── symbolic.rs                # Compilation coordinator and test fixture adapters
    └── symbolic/
        ├── fragment.rs            # Existing source and transfer declaration records
        ├── lowering.rs            # Opcode dispatch and deterministic symbols
        ├── composition.rs         # Inventory, source projection, and assembly
        ├── binding.rs             # Resolved sites, independent checks, artifact construction
        ├── tests.rs               # Same test namespace and bodies
        └── tests/                 # Existing unchanged nested test modules
```

The coordinator is 83 lines, including imports and test-only fixture adapters. Fragment fields are visible only within the existing symbolic module subtree. Existing crate-private record constructors and reexports preserve generator imports. `PublisherRole` remains defined at `compiler/publisher.rs`; `Transfer`, `Fragment` and `VerifiedImage` remain defined in the independent verifier. No compiler-public types or paths changed.

`compile_for_window` still validates the selected memory window, decodes the requested input, then derives the independent verification expectation through `Fragment::from_decoded` using the decoded operation and original bytecode. This happens before lowering. Production composition receives that descriptor iterator explicitly. The `fixed_layout` field remains `cfg(test)` and the synthetic test fixture helpers still use it through their original paths. No generated declaration can replace the production expectation.

Lowering still creates the same deterministic occurrence-based continuation names, opcode dispatch, PUSH immediate padding, STOP body and transfer declarations. Composition still detects duplicate entries, sorts and deduplicates publisher inventory with Normal always present, emits source in original order, calculates one encoded word per non-label instruction line, checks reservation, then assembles once. It invokes binding and checks projected versus actual size only after binding, preserving error precedence. Binding still checks actual assembler base and length, resolves publisher and fragment labels, walks fragments backwards from Normal, checks each declared transfer's ownership bounds and resolves its target. It verifies declared transfers against encoded words and then invokes `VerifiedImage::new` with the independent expectation, actual publisher PCs and selected window. It retains the resident publisher counts and constructs the existing `CompiledRv64Program`. The independent verifier and its literal instruction, publisher, layout, graph and window checks are byte-identical to B. No new IR, CFG or execution model was introduced.

### Individual local commits and focused qualification

**H6a — extract fragment declarations and lowering.** `575f526fe5f7555ed633769a324e9d0e12980e21`. Moved the three fragment records and constructor to `fragment.rs`, changing fragment field visibility to `pub(super)`, and `lower_decoded`/`stop_fragment` to `lowering.rs` with `pub(super)` visibility. Coordinator, composition/binding and lowering bodies match B exactly. Existing qualified test imports were adjusted, with no test-body changes. Initial symbolic run passed with one unused test-root gas-generator import warning (a nested test already imported it). Removed the unused import and repeated the symbolic suite with the same result, then strict compiler all-target Clippy passed.

| Command | Observed focused result |
| --- | --- |
| `cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests:: -- --test-threads=1` | 76 passed, 0 failed, four existing capacity opt-ins ignored; repeated after import correction (76/0/4). |
| `cargo test --frozen -p ferreth-compiler --lib evm::decoder::tests:: -- --test-threads=1` | 9 passed. |
| `cargo test --frozen -p ferreth-compiler --lib evm::disassembler::tests:: -- --test-threads=1` | 8 passed. |
| `cargo test --frozen -p ferreth-conformance --test push32_boundaries --test push32_conformance --test indexed_stack_conformance --test word_conformance -- --test-threads=1` | 27 passed in four targets (9/9/3/6). |
| `cargo clippy --frozen -p ferreth-compiler --all-targets -- -D warnings` | Pass. |
| Public-client matrix capture and raw comparison | 215 specimens, 1,894 exact files, manifest and raw records match the frozen MLOAD baseline. |

120 unique focused tests passed, 0 failed. Four capacity probes were qualified explicitly in H6b.

**H6b — separate composition and final-image binding.** `129f0fdee6cbf8954bfce0646ace7d541e92d8c6`. Moved `compose_for_window`, `publisher_inventory`, `emit` and `assemble_image` into `composition.rs`, and `bind_program` and `transfer_site_pc` into `binding.rs`. The coordinator and test-only adapters remain in `symbolic.rs`. Only their imports and function visibility changed. Exact source comparison confirmed moved composition and binding bodies, coordinator and fixture adapters identical to H6a after accounting for `pub(super)` and formatter wrapping of the transfer-site function declaration. Test code after imports is byte-identical to B. Verifier implementation, publisher implementation, opcode emitters and public compiler facade are identical to B.

| Command | Observed focused result |
| --- | --- |
| `cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests:: -- --test-threads=1` | 76 passed, 0 failed, four existing opt-ins ignored. Includes coherent declaration/image mutation, transfer-site ownership, exact layout, error precedence, and long reservation witnesses. |
| `cargo test --frozen -p ferreth-compiler --lib rv64::verify::tests:: -- --test-threads=1` | 30 passed, 0 failed. |
| Four canonical capacity opt-ins and historical linking-spike capacity probe (exact commands below) | Five passed, 0 failed. Each selected one test. |
| `python3 research/ghost-of-ro/compare.py --expected research/compiler-housekeeping/ghost-baseline.tsv` | 63 expected, 63 actual, 0 differences. |
| Public-client capture and raw comparison | 215 specimens, 1,894 exact files, manifest and raw records match MLOAD. |

111 focused symbolic/verifier/capacity tests passed, plus the separate Ghost observation test and capture. The four capacity tests excluded by the ordinary symbolic suite passed explicitly. Earlier accepted test names and bodies remain intact. The accepted historical image and publisher evidence is maintained.

### Capacity and error-precedence observations

The five explicit probes executed on the H6b source candidate and retained their qualified test selectors. All returned exit 0. The actual outputs include the expected reservation, relocation and label-limit rejections, and reachable distant OOG, underflow and overflow publishers. The following are selected observed boundaries; Raw probe outputs are retained in the local scratch evidence directory with the SHA-256 inventory below.

| Probe | Last accepted canonical layout (EOF / STOP) | Next/rejection witness |
| --- | --- | --- |
| GAS | 13,795 / 13,795, 1,048,536 / 1,048,540 bytes | 13,796 reservation rejection; 13,797 raw `BranchOutOfRange`, canonical layout rejection. Gas 0 reaches OOG in 6+10 RV64 steps. |
| PUSH1 | 13,795 / 13,795, 1,048,536 / 1,048,540 bytes | 13,796 raw assembly succeeds, layout rejected at 1,048,612 / 1,048,616 bytes; 13,797 raw relocation rejection. |
| POP | 21,842 / 21,842, 1,048,532 / 1,048,536 bytes | 21,843 layout rejection, 21,845 raw JAL range rejection, 33,333 EOF exceeds 100,000 label limit. |
| DUP1 | 10,921 / 10,920, 1,048,572 / 1,048,480 bytes | STOP 10,921 measures 1,048,576 bytes and is rejected; 10,922 raw relocation rejection. Full stack and underflow select distinct publishers. |
| PUSH32 repeated | 4,227 / 4,227, 1,048,412 / 1,048,416 bytes | 4,228 layout rejection. Budget 0 sees OOG; budget 3,079 sees full-stack overflow. |
| PUSH32 mixed | 1,048 / 1,048, 1,048,156 / 1,048,160 bytes | 1,049 layout rejection. Budget 22,008 completes with zero remaining gas; EOF/STOP 244,193/244,194 RV64 steps. |
| Historical linking-spike | Unmetered symbolic PUSH1 23,829 at 1,048,536 bytes; POP 33,332 at 533,404 bytes | Next PUSH1 layout rejected, next POP hits label exhaustion. This remains a historical assembler probe distinct from current metered compiler limits. |

The POP/DUP1 capacity probe also reproduced the historical signed immediate overflows at POP count 124 (`2048`) and DUP1 count 32 (`2068`), and current ADD/SUB 5,139 EOF/STOP accepted, 5,140 rejected. Exact current reservation was reached by the combined-word witness (262,143 encoded words) and one extra rejected. The production tests `capacity_check_preserves_decode_error`, `capacity_check_preserves_unresolved_link_target`, `declaration_site_must_belong_to_its_fragment` and `matching_pop_continuation_cannot_skip_the_next_fragment` passed with the full symbolic suite. Independent verifier per-word and coherent mutation suites passed. These observations and exact source comparison support the existing precedence and ownership contracts within this domain.

```sh
cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests::gas::gas_capacity_boundary -- --ignored --exact --nocapture --test-threads=1
cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests::pop_dup1::pop_dup1_capacity_probe -- --ignored --exact --nocapture --test-threads=1
cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests::push1_capacity_boundary -- --ignored --exact --nocapture --test-threads=1
cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests::push32::push32_capacity_boundary -- --ignored --exact --nocapture --test-threads=1
cargo test --frozen -p ferreth-linking-spike --test capacity_probe -- --ignored --nocapture --test-threads=1
```

### C source review

`git diff --numstat fb7f7f2 129f0fd`:

| Path under `crates/ferreth-compiler/src/` | Added | Removed |
| --- | ---: | ---: |
| `compiler/symbolic.rs` | 14 | 375 |
| `compiler/symbolic/fragment.rs` | 54 | 0 |
| `compiler/symbolic/lowering.rs` | 133 | 0 |
| `compiler/symbolic/composition.rs` | 86 | 0 |
| `compiler/symbolic/binding.rs` | 137 | 0 |
| `compiler/symbolic/tests.rs` | 20 | 4 |
| Total | 444 | 379 |

Capacity raw stdout SHA-256 checksums:

```text
1c544abc4b2a2650e2dc033bc89cdd19b3fc5099961d45bf8772f92b70104a0d  h6b-capacity-gas.stdout
723c9e215867713c06096d1a1e3e8fb1b1923b106bf9dd8c18cd638b78a1af6e  h6b-capacity-historical.stdout
d3d0a4f4c65ff0ae2c6fa693fe1ca47c2998ad14a6dd385fa085799b5ddc6163  h6b-capacity-pop-dup.stdout
b2feeca1610860ddc65220ee22e8df3aeb6e95b601c1d741d840920d2b8f0783  h6b-capacity-push1.stdout
7db2df145ecada904c15bd30182c11a7586ba82ad054250845d12bb5c67f1f66  h6b-capacity-push32.stdout
```

### Grouped qualification

Darwin arm64, Rust/Cargo 1.98.1 and DTC 1.8.1. Cargo.lock SHA-256 `af5d159ed8de9e8f663bb7fb2902f9244d5c2451d2c1ed047ffa33e9873d94db`. Exact C source candidate was clean at freeze. All grouped checks exited 0.

| Check | Observed result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass. |
| `cargo clippy --frozen --workspace --all-targets -- -D warnings` | Pass. |
| `RUSTDOCFLAGS='-D warnings' cargo doc --frozen --workspace --no-deps` | Pass. |
| `cargo check --frozen --target wasm32-unknown-unknown -p ferreth-compiler --lib` | Pass, compile-only. |
| `cargo test --frozen --workspace -- --list` and `cargo test --frozen --workspace -- --ignored --list` | Entire stdout byte-identical to frozen inventories (432 named tests, eight ignored). |
| `env -u FERRETH_AUD002_ENDURANCE -u FERRETH_GHOST_ACTUAL cargo test --frozen --workspace --no-fail-fast -- --test-threads=1 </dev/null` | 424 passed, 0 failed, 8 ignored, 0 filtered, 45 target summaries (134.09 s summed durations). |
| `cargo run --frozen -q -p ferreth-conformance -- bench --op ALL --cases 1000 --seed 42 --format json` | Byte-identical arithmetic JSON. 1,012/1,012 ADD and SUB, each 34 instructions/case and original fingerprints. |
| `cargo run --frozen -q -p ferreth-conformance -- bench guest --format json` | Byte-identical guest JSON and executor label. |
| `python3 research/ghost-of-ro/compare.py --expected research/compiler-housekeeping/ghost-baseline.tsv` | 63 expected, 63 actual, 0 differences. |
| `python3 -B research/compiler-housekeeping/capture.py capture . /tmp/ferreth-housekeeping.77IzQa/checkpoint-c/capture` | 215 specimens, 1,894 exact files. Manifest match, SHA-256 `d38d41eec345ea2d097c40e29da03836f4dadab972863891e045adee0b7614ee`. |
| `python3 -B research/compiler-housekeeping/capture.py compare /tmp/ferreth-housekeeping.77IzQa/baseline-approved/records /tmp/ferreth-housekeeping.77IzQa/checkpoint-c/capture/records` | 1,894 raw files match byte for byte, including generated source/images, compile and execute diagnostics, result records, and stepped publisher and memory observations. |
| `git diff --check 311f066 HEAD`; dependency scope and lockfile equality | Pass. |

The [tracked frozen baseline](../../research/compiler-housekeeping/README.md) stays intact. Candidate observations, commands and raw capacity outputs are retained locally in `/tmp/ferreth-housekeeping.77IzQa/checkpoint-c`. All native workspace reference-based regressions ran. A separate standalone EELS replay was unnecessary for this file-level extraction. Native Linux arm64 qualification remains pending the combined and separately authorized publication/qualification gate. The optional backend endurance and historical AUD-008 replay remain planned for the backend-related checkpoint; Wasm execution is unqualified. The verified equivalence is within the captured inputs and independent current regressions.

**Maintainer review gate:** A and B accepted. C (H6a–H6b / RF-060) implemented and locally qualified at exact source SHA `129f0fdee6cbf8954bfce0646ace7d541e92d8c6`. Review the two local commits and grouped qualification before D. H7–H9, publication and Frame Inputs/The Labyrinth remain unauthorized.

## Checkpoint D — executor ownership and combined housekeeping qualification

Status — Maintainer accepted C at `129f0fdee6cbf8954bfce0646ace7d541e92d8c6` within its qualified scope on December 20 and authorized H7–H9. Source candidate `5bdd8f0ba92ec8a24bfc09ca98227e7084a802d1`, tree `952da52598ec8d5c8946316d9566365703861950`, frozen locally for independent peer-agent review. Publication, backend identity transition, Frame Inputs and dynamic control flow remain unauthorized.

### H7 — executor identity ownership (RF-063)

Commit `d1b32a6929a9ac3784f3cc7e06fca2662e4219cd`. The crate-private associated constant `RvemuExecutor::IDENTITY` owns the existing package label `rvemu 0.0.11`. Public `orchestrator::EXECUTOR_IDENTITY` remains a `&str` alias and `OrchestratorResult::executor_identity()` returns the same stored value. The backend module remains private. There is no new trait method or public field. The concrete backend constructor and every operation are byte-identical to the accepted baseline after the new associated constant. Native `Emulator::new_headless()` and Wasm `Emulator::new()` remain the selected constructors. Cargo package `rvemu` 0.0.11 is pinned to ferrum-rv tag `ferrum-rv-v0.2.0`, commit `552f7f9ca0894bedaa683d220bb20a0ce3606c41`. This pin identifies the source precisely while the historical JSON label remains unchanged.

| Command | Result |
| --- | --- |
| `cargo test --frozen -p ferreth-compiler --test rv64_executor --test rv64_lifecycle -- --test-threads=1` | 18 passed (17 executor and 1 lifecycle), 0 failed. Includes all five typed DRAM boundary cases. |
| `cargo check --frozen --target wasm32-unknown-unknown -p ferreth-compiler --lib` | Pass, compile-only. |
| `cargo run --frozen -q -p ferreth-conformance -- bench guest --format json` | Byte-identical to frozen current and historical metered guest report. |
| Frozen public-client capture and raw comparison | 215 specimens, 1,894 files match byte for byte, including identity accessor for successful and exceptional frames. |

### H8 — shared image-word count (RF-064)

Commit `5bdd8f0ba92ec8a24bfc09ca98227e7084a802d1`. Crate-private `rv64::memory::image_word_count(code_len: usize) -> u64` returns the existing floor division `u64::try_from(code_len / RV64_INSTRUCTION_SIZE as usize).expect("code length fits u64")`. Both `CompiledRv64Program::instruction_limit` and `orchestrator::execute_program` use it. No stored derived value was added. On the supported hosts the former compiled accessor (`len as u64 / 4`) and runner's previous checked word-count conversion agree exactly. Raw test-only images retain truncation on trailing bytes. Verification continues to validate the canonical code length and alignment independently. The body receives `N` and the publisher receives `N - body_report.executed_instructions`, with the same checked subtraction and addition, pre-fetch sentinel, count-before/after boundaries and typed failures. The unrelated standalone 256-step leaf limit remains intact.

Extended the existing `orchestrator::tests::raw_program_enforces_one_instruction_limit` case to run the same self-loop with 0, 1, 2 and 3 trailing bytes (length 4–7). This directly protects truncation, including malformed raw input that bypasses the verified image admission path. Each case returns `InstructionLimitExceeded { limit: 1, executed_instructions: 1 }`. The extended test ran successfully with the original calculation before H8 production edits and with the shared helper afterwards. Existing test names, count and the aligned case remain preserved. No production raw route was added.

| Command | Result |
| --- | --- |
| `cargo test --frozen -p ferreth-compiler --lib orchestrator::tests::raw_program_enforces_one_instruction_limit -- --exact --test-threads=1` | 1 passed on H7 source with the extended regression before H8. |
| `cargo test --frozen -p ferreth-compiler --lib orchestrator:: -- --test-threads=1` | 28 passed on H8. Includes the extended regression, both raw bound cases, shared publisher remainder, selected window mismatch, combined word, MLOAD/MSTORE/RETURN and prior-effect stepped witnesses. |
| `cargo test --frozen -p ferreth-compiler --lib rv64::memory::tests:: -- --test-threads=1` | 10 passed. |
| `cargo test --frozen -p ferreth-compiler --lib reservation -- --test-threads=1` | 8 passed, including exact 262,143-word image, rejection of one additional word, distant publishers, and distinct error routes. |
| `cargo test --frozen -p ferreth-compiler --test rv64_executor --test rv64_final_image --test rv64_frame_gas -- --test-threads=1` | 54 passed (17/9/28). |
| Frozen public-client capture and raw comparison | 215 specimens, 1,894 files match byte for byte. |

100 focused tests passed, 0 failed. The pre-change trailing-byte regression passed separately. Exact source comparison from original MLOAD confirms the entire `execute_program` function body differs only in the shared count expression, and the executor implementation beneath its associated constant is identical. No execution policy or guest ABI change.

### H9 — combined source review

No H9 production change. Group D production and test diff from accepted C handoff `9c2d3d8` to `5bdd8f0` consists of five compiler files (28 insertions, 14 deletions). Across A–D, the source-only diff from pre-housekeeping revision `311f066` has 18 files (1,166 insertions, 1,080 deletions, net +86 lines). The complete list is reproducible with `git diff --stat 311f066 5bdd8f0 -- crates`. Source additions predominantly relocate previously existing bodies and imports. All compiler changes remain inside `crates/ferreth-compiler/src/`; all manifests, lockfile, compiler integration tests, conformance, research workspace code, opcode emitters, decoder/disassembler, and crate-root exports are identical to MLOAD. The final module tree is the [A structural tree](#checkpoint-a--structural-acceptance) with the [C symbolic children](#resulting-boundaries). B and D change ownership within existing modules. Independent review should inspect these bounded commits in order:

| Checkpoint | Individual source commits | Responsibility |
| --- | --- | --- |
| A (accepted) | `c818be9`, `8ac046b`, `13cd09e` | Relocated eight tests, singleton compatibility adapters, standalone arithmetic runner. |
| B (accepted) | `2fe1871`, `3b729c9` | Guest-owned numeric codes and historical aliases, unified emission-side publisher roles. |
| C (accepted) | `575f526`, `129f0fd` | Fragment records and lowering, composition, final-image binding. |
| D (review candidate) | `d1b32a6`, `5bdd8f0` | Backend-owned compatibility label and shared existing count, trailing-byte regression. |

Independent verifier `rv64/verify.rs` differs only in H4 imports for the guest-owned code constants. The entire source from `const BRANCH:` onward and all verifier child modules are byte-identical to MLOAD. Publisher label/assembly bodies, `compile_for_window` expectation derivation before lowering, all original binder/composition checks and raw error precedence remain intact. This was checked by comparing actual old and new source sections as well as executing the original mutation tests. The `VerifiedImage` constructor remains the sole acceptance authority; generation, composition, byte inspection, and host result extraction retain their independent responsibilities. The existing test names and all original semantic assertions are retained, with the explicitly strengthened raw limit regression.

### Combined qualification

Darwin arm64, Rust/Cargo 1.98.1 (rustc `48a229ceaefd4985c50990b14116b6d856af0985`), DTC 1.8.1 and Cargo.lock SHA-256 `af5d159ed8de9e8f663bb7fb2902f9244d5c2451d2c1ed047ffa33e9873d94db`. Candidate clean at freeze. Every grouped command exited 0.

| Check | Actual result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass. |
| `cargo clippy --frozen --workspace --all-targets -- -D warnings` | Pass. |
| `RUSTDOCFLAGS='-D warnings' cargo doc --frozen --workspace --no-deps` | Pass. |
| `cargo check --frozen --target wasm32-unknown-unknown -p ferreth-compiler --lib` | Pass, compile-only. |
| `cargo test --frozen --workspace -- --list` and `cargo test --frozen --workspace -- --ignored --list` | Both exact stdout inventories match the frozen MLOAD files, 432 named tests and eight ignored. |
| `env -u FERRETH_AUD002_ENDURANCE -u FERRETH_GHOST_ACTUAL cargo test --frozen --workspace --no-fail-fast -- --test-threads=1 </dev/null` | 424 passed, 0 failed, 8 ignored, 0 filtered, 45 summaries (133.97 s summed durations). All prior default focused regression suites execute here. |
| `cargo run --frozen -q -p ferreth-conformance -- bench --op ALL --cases 1000 --seed 42 --format json` | Byte-identical frozen arithmetic report, ADD and SUB each 1,012/1,012, 34 instructions/case, hashes `0xf1fff32ff47962f3`, `0x9f008f320eeb7a7b`. |
| `cargo run --frozen -q -p ferreth-conformance -- bench guest --format json` | Byte-identical frozen and historical metered report, executor label `rvemu 0.0.11`. |
| `python3 research/ghost-of-ro/compare.py --expected research/compiler-housekeeping/ghost-baseline.tsv` | 63 expected, 63 actual, 0 differences. |
| `python3 -B research/compiler-housekeeping/capture.py capture . /tmp/ferreth-housekeeping.77IzQa/checkpoint-d/capture` | 215 specimens, 1,894 exact files. Manifest matches the **original frozen pre-housekeeping MLOAD baseline** exactly, SHA-256 `d38d41eec345ea2d097c40e29da03836f4dadab972863891e045adee0b7614ee`. |
| `python3 -B research/compiler-housekeeping/capture.py compare /tmp/ferreth-housekeeping.77IzQa/baseline-approved/records /tmp/ferreth-housekeeping.77IzQa/checkpoint-d/capture/records` | 1,894 complete files match byte for byte. Exact assembly, code images, input/result/diagnostic records, settled gas, metadata, stepped memory/stack, selected publisher and dynamic instruction counts. No normalization. |
| Five explicit capacity probes (commands and vectors under [Checkpoint C](#capacity-and-error-precedence-observations)) | 5 passed, 0 failed. Each selected one test. All diagnostic/layout records byte-identical to C after removing only the test-harness `finished in ...s` duration from the comparison. Raw stdout files have the checksums below. |
| `env -u FERRETH_HOLLOW_OUTPUT FERRETH_AUD002_ENDURANCE=1 cargo test --frozen --release -p ferreth-compiler --test rv64_lifecycle -- --nocapture --test-threads=1 </dev/null` | 1 passed, 0 failed. Completed 5,000 independent frames at 2 native threads (59.18 s), including each fixture's exact stack, status, exception, gas and counts. |
| `git diff --check 311f066 HEAD` and dependency-manifest/lockfile comparison | Pass. No dependency or source changes outside the reviewed compiler files. |

Raw capacity stdout digests (D):

```text
a28c9462748b35320fc02b11c11678aee3ad8a843f6d730afb0843e958066cda  capacity-gas.stdout
5684cf6b13f2da6a13815ecba285b87e5f117045304fe0bcde3ac2c69f056d43  capacity-historical.stdout
c6f942eceb4c2e10c4f458ad4ce81c7286aac5c875f04ed217b129292b295293  capacity-pop-dup.stdout
a1d78b9758607caa14b1993d2886265bf2960256d59ff5b473e7540ab0652760  capacity-push1.stdout
c9ed935dab351a2f253ebbcc414b5b347207d312109ddc19c31c975387aa8  capacity-push32.stdout
```

The eight default ignores retain their original names and dispositions. The four canonical and one historical capacity opt-ins and Ghost capture were explicitly run. The historical AUD-008 parent retains obsolete panic expectations. Its 19 individual children were replayed separately against disposable exact archives of MLOAD `311f06642ed249b804a7a7d98e5b690a4a3b541a` and combined `5bdd8f0ba92ec8a24bfc09ca98227e7084a802d1`, each with the same frozen lock. All 19 passed in each, including five typed DRAM boundary errors. The raw ordered observation records are byte-identical. Compared with the older Hollow observations, 18 raw cases match; the canonical verified-image/result row already differs on MLOAD because of the accepted First Memory changes. The previous artifact is preserved. The current supplemental MLOAD reproduction records all observations in `research/compiler-housekeeping/combined/aud008-mload-replay.txt` and is distinct from the original frozen public-client baseline. See the [supplementary replay instructions](../../research/compiler-housekeeping/README.md#combined-qualification-supplements-december-20).

The installed EELS runtime was independently checked as `ethereum-execution` 2.19.0 with direct Git revision `d15ecf40062fcfe20d23b7b5ff1c078bcbe251c3`. The reference-only replay reran eight accepted composite word/RETURN/exception rows and 15 MLOAD reference rows, 23/23 matches on the specified raw EELS outputs, stacks, memory, remaining gas, and diagnostics (including PC assertions for the eight combined rows). It ran EELS alone. Candidate equivalence is established separately by the MLOAD baseline comparisons and current differential regressions. The MLOAD and word conformance suite also passed its direct REVM Cancun comparisons. Underfunded empty MLOAD/shift cases retain the previously recorded raw EELS underflow diagnostic, with Ferreth preserving charge-first behavior and settled exception gas. The supplementary replay script and actual raw observations are in the [combined qualification supplements](../../research/compiler-housekeeping/README.md#pinned-eels-replay).

Candidate command logs, raw capacity/benchmark results and captures are available locally at `/tmp/ferreth-housekeeping.77IzQa/checkpoint-d`. The frozen baseline and exact output capture procedures are tracked and reproducible from the pinned revisions. Supplementary replay scripts and observations are tracked under `research/compiler-housekeeping/combined/`, with no change to original baseline capture inputs or files. The full test-count and image-identity conclusions apply to the current supported straight-line domain and recorded input set. Browser runtime and Linux arm64 runtime for the new candidate remain unqualified. Native Linux qualification requires a later separately authorized gate; no publication occurred. The accepted older MLOAD Linux evidence remains applicable to the original revision only. Full ERC-20, dynamic control and full Cancun conformance remain outside this qualification.

### Independent peer-agent review handoff

Review exact combined source candidate `5bdd8f0ba92ec8a24bfc09ca98227e7084a802d1`, tree `952da52598ec8d5c8946316d9566365703861950`, against clean original `311f06642ed249b804a7a7d98e5b690a4a3b541a`, tree `a74832930beea2de8b5cc0c54edc2eebf3fbfce1`, and the nine individual source changes listed above (H1, H2, H3, H4, H5, H6a, H6b, H7 and H8). The final documentation/evidence handoff follows that source candidate and does not alter its production tree. Review the accepted ADR-001/002 contracts, preservation of public names and semantics, exact independent verification and binding-before-projection order, count and fault behavior including raw trailing bytes, and historical benchmark identity. Reproduce the grouped tests, [frozen baseline comparison](../../research/compiler-housekeeping/README.md#capture-and-comparison), capacity tests and optional backend/EELS replay using the pinned toolchain. The full command inventory and baseline digest make it possible to verify a fresh disposable checkout without relying on scratch paths. Prior A–C acceptance remains recorded. The independent reviewer must disposition any finding separately, then the maintainer must accept the exact combined source before any publication or later architecture work.

**Review status:** RF-057–064 implemented and locally qualified; H9 combined local qualification complete. Final independent review and maintainer acceptance remain pending. Publication, backend identity changes, Frame Inputs, new ABI design and dynamic control flow remain unauthorized.

## Independent Neon review and M-1 replacement candidate

Status — The maintainer reported independent Neon review **APPROVE** for source SHA `5bdd8f0ba92ec8a24bfc09ca98227e7084a802d1`, with one non-blocking medium architectural finding. The maintainer required its resolution before final acceptance, dispositioned the remaining findings, and authorized only M-1 implementation. Replacement source `fa222221c4154630d3ee9bca6e62f181992ffffd`, tree `6ee4fd972f1a6cdf55e2f5de9652dcce0f5276f6`, passed independent Neon closure review (**APPROVE**, zero new findings), received final maintainer acceptance along with all review dispositions on 2026-12-20, was published on `main` at `350d94f482d144cba869b264eae9bdbab8105ef2`, and passed native Linux arm64 CI run `50661491462`. The housekeeping increment is **closed**. No further refactoring, Frame Inputs, dynamic control flow, or backend identity transition is authorized.

### Finding dispositions

| Finding | Maintainer disposition and evidence |
| --- | --- |
| M-1 — composition-to-binding dependency | Resolve before final acceptance. `composition` previously accepted verification expectations and window, invoked `binding::bind_program`, and returned a verified program. Move stage coordination to `symbolic.rs`, preserving the post-binding projection check. Implemented at `fa22222`; exact scope and qualification below. |
| L-1 — opcode-emitter dependency cycle and verifier coupling | Document and defer. Opcode emitters still import `ExternalDeclaration`, `LocalDeclaration`, `PublisherRole`, and `SymbolicFragment` through `crate::compiler::symbolic`, retaining the parent-module dependency cycle. They also import `rv64::verify::Fragment` for the `_fixed_layout` constructor argument, discarded outside tests. The coupling predates housekeeping and remains within RF-060's accepted scope. Production verification expectations still derive independently from decoded instructions and the original bytes. Future architectural work can evaluate that dependency and fixture contract. No L-1 source changes. |
| L-2 — EELS replay evidentiary scope | Clarify. The 23-row pinned EELS replay invokes only the reference runner. It demonstrates reproducibility of accepted reference observations, including raw diagnostic differences. It does not execute Ferreth or compare the replacement candidate to EELS directly. Candidate evidence comes from the frozen MLOAD equivalence matrix and current independent verifier and differential tests (including pinned REVM), with the previous EELS conformance observations attributable to their original qualified revisions. The combined replay still matches its reference expectations. |
| L-3 — incomplete recorded H2 isolated-wrapper coverage | Record the independent result with attribution. The H2 proposal called for PUSH1 0/5/255, ADD/SUB at 0/1/2/full depth, POP/DUP1 full-depth seeds, and excess depth. `observe.rs` actually records PUSH1(5) and non-full/non-excessive isolated seed cases; its canonical bytecode routes exercise full and excessive depth separately. Neon reported independent execution of the omitted isolated-wrapper cases on archived baseline `311f066` and reviewed candidate `5bdd8f0`, at immediates 0/5/255 and depths 0/1/2/1024/1025, with exact equivalence. The constructor also separately reproduced a 23-case wrapper matrix for the replacement, described below; the original `observe.rs` and frozen baseline inventory remain intact. |
| I-1 — documentation reference drift and helper coverage | Correct the Cancun atlas's canonical lowering link to `compiler/symbolic/lowering.rs` and this review's executor loop source anchor to `rvemu.rs#L125` (confirmed current `execute_until`). Existing indirect coverage of `image_word_count` is accepted: `raw_program_enforces_one_instruction_limit` uses 4–7 bytes, `raw_program_enforces_multi_word_body_limit` uses 12, and exact reservation tests reach 1,048,572 bytes. No additional production changes or dedicated helper tests. |
| I-2 — historical revision coupling | Accepted. Historical probes/replays remain associated with their recorded source revisions, e.g. The Hollow's `qualify.py` explicitly selects its historical baseline. New evidence uses the frozen pre-housekeeping MLOAD baseline and the exact replacement revision. Preserve historical artifacts, replay procedures and evidence as accepted. |

### M-1 sibling stages

The only production change is `compiler/symbolic.rs` and `compiler/symbolic/composition.rs` (41 insertions, 21 deletions). `compose_image(fragments)` now returns `ComposedImage`, a private stage result consisting of ordered publishers, assembly text, the unverified `AssemblyResult`, and projected length. Composition has no direct dependency on `binding`, `VerifiedImage`, verifier `Fragment`, the expectation iterator, or the selected memory window. The coordinator `symbolic::compose_for_window` destructures the assembled result and invokes `binding::bind_program` with the original fragments, publishers, assembly, actual image, independently derived expectations and validated window. Only after binding succeeds does the coordinator check the actual compiled image length against the original projection. The diagnostic string is preserved precisely. No new IR, graph, dynamic execution model, or public path was added.

```text
symbolic.rs
├── lowering.rs / fragment.rs  → source and transfer declarations
├── composition.rs            → unverified assembly result and projection
└── binding.rs                → independently verified image / compiled program
```

The coordinator continues to validate window, decode, independently derive `Fragment::from_decoded` expectations, and lower in the same order. Exact source-section comparison confirmed unchanged duplicate-entry check, publisher set/order, emission, source projection and code reservation preflight, assembly call, post-binding check text, original compile and test-helper bodies, and all of `binding.rs`. Independent final-image verifier, guest ABI and all other compiler production/test files remain identical to the reviewed D source. Existing public paths and independent contracts carry forward.

### Focused verification and direct error-precedence witness

| Command | Result |
| --- | --- |
| `cargo test --frozen -p ferreth-compiler --lib compiler::symbolic::tests:: -- --test-threads=1` | 76 passed, 0 failed, four existing capacity opt-ins ignored. Includes error precedence, coherent transfer and ownership mutations, exact reservation and deterministic symbol fixtures. |
| `cargo test --frozen -p ferreth-compiler --lib rv64::verify::tests:: -- --test-threads=1` | 30 passed, 0 failed. |
| `cargo test --frozen -p ferreth-compiler --test rv64_final_image --test rv64_frame_gas -- --test-threads=1` | 37 passed (9/28). |
| Frozen baseline public-client capture and raw comparison | 215 specimens, 1,894 exact files, identical to accepted MLOAD. |

143 focused tests passed, 0 failed, before freezing the source. The qualified test namespace and fixtures are unchanged. To directly verify the post-binding ordering, the constructor appended the same scratch-only test to `compiler/symbolic/tests.rs` in disposable archives of baseline `311f06642ed249b804a7a7d98e5b690a4a3b541a` and replacement `fa222221c4154630d3ee9bca6e62f181992ffffd`. An added `li t0, 0x12345` in the STOP fragment expands to more instructions than the projection. Both assemble to 48 actual bytes from a 44-byte projected source and reject the declared transfer first with identical exact diagnostics:

```text
projected=44 actual=48 error=Link { description: "RV64 final-image verification failed: unexpected control transfer 0x0040006f at 0x80000008" }
```

Each scratch test passed (1/1), with expected error preceding the projection-length mismatch. The [reproduction supplement](../../research/compiler-housekeeping/README.md#closure-m-1-supplements) contains the scratch witness and procedure. This test is evidence in disposable archives only and adds no workspace test or production change to the qualified candidate.

### L-3 supplemental parity reproduction on replacement source

Neon's independent observation applies to the originally reviewed `5bdd8f0` candidate and is attributed above. To carry the missing coverage forward to the M-1 replacement, the constructor ran a separate scratch public-client witness using the same wrapper families, immediates and depths. This witness uses deterministic seed words `1..=depth` (Neon's exact seeded values were not supplied). Three PUSH1 calls and four seeded wrappers (ADD, SUB, POP, DUP1) at five depths generate 23 result records per archive. The debug representation contains the actual assembly, machine bytes, guest result and dynamic metrics; typed errors include both Debug and Display diagnostics. Original MLOAD and replacement capture records match byte for byte, SHA-256 `7a3f362d36f96ecfc8d81d05758f5a4d9329ba8ce5a94ff076be47fb4d58068a`. The source and procedure are in the [closure supplement](../../research/compiler-housekeeping/README.md#closure-m-1-supplements). Raw observations are retained in scratch. This bound supplemental case set establishes wrapper parity for the reported omissions on the replacement. It does not change the original 215-specimen baseline, observer, or qualified test inventory.

### Replacement combined qualification

Darwin arm64, Rust/Cargo 1.98.1, DTC 1.8.1, unchanged Cargo.lock SHA-256 `af5d159ed8de9e8f663bb7fb2902f9244d5c2451d2c1ed047ffa33e9873d94db`. The exact replacement candidate was clean at the start of grouped qualification. The full D command sequence was rerun and every command returned exit 0.

| Check | Actual result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass. |
| `cargo clippy --frozen --workspace --all-targets -- -D warnings` | Pass. |
| `RUSTDOCFLAGS='-D warnings' cargo doc --frozen --workspace --no-deps` | Pass. |
| `cargo check --frozen --target wasm32-unknown-unknown -p ferreth-compiler --lib` | Pass, compile-only. |
| `cargo test --frozen --workspace -- --list` and `cargo test --frozen --workspace -- --ignored --list` | Both stdout inventories byte-identical to frozen MLOAD (432 test names and eight ignored). |
| `env -u FERRETH_AUD002_ENDURANCE -u FERRETH_GHOST_ACTUAL cargo test --frozen --workspace --no-fail-fast -- --test-threads=1 </dev/null` | 424 passed, 0 failed, 8 ignored, 0 filtered, 45 targets (135.38 s summed durations). |
| `cargo run --frozen -q -p ferreth-conformance -- bench --op ALL --cases 1000 --seed 42 --format json` | Byte-identical frozen arithmetic report. ADD/SUB each 1,012/1,012, 34 instructions/case, original fingerprints. |
| `cargo run --frozen -q -p ferreth-conformance -- bench guest --format json` | Byte-identical frozen and historical metered guest JSON. |
| `python3 research/ghost-of-ro/compare.py --expected research/compiler-housekeeping/ghost-baseline.tsv` | 63 expected, 63 actual, 0 differences. |
| `python3 -B research/compiler-housekeeping/capture.py capture . /tmp/ferreth-housekeeping.77IzQa/closure-m1/capture` | 215 specimens, 1,894 files. Manifest byte-identical to original pre-housekeeping MLOAD snapshot, SHA-256 `d38d41eec345ea2d097c40e29da03836f4dadab972863891e045adee0b7614ee`. |
| `python3 -B research/compiler-housekeeping/capture.py compare /tmp/ferreth-housekeeping.77IzQa/baseline-approved/records /tmp/ferreth-housekeeping.77IzQa/closure-m1/capture/records` | 1,894 complete files match byte for byte, including both generated source representations, encoded bytes, diagnostics and gas, result and stepped observations. No normalization. |
| Five capacity probes (exact commands under [Checkpoint C](#capacity-and-error-precedence-observations)) | 5 passed, 0 failed, all actual diagnostic/layout records match D after removing the test-harness elapsed duration only. Raw stdout checksums below. |
| `env -u FERRETH_HOLLOW_OUTPUT FERRETH_AUD002_ENDURANCE=1 cargo test --frozen --release -p ferreth-compiler --test rv64_lifecycle -- --nocapture --test-threads=1 </dev/null` | 1 passed, 0 failed. Completed 5,000 independent frames at 2 native threads (56.97 s). |
| Existing pinned EELS reference replay | 23/23 reference expectations reproduced; exact output SHA-256 `5110af33febab0783405e08c73ea906284a1854f7210e7d95130913cd97c8812`, identical to tracked reference artifact. Reference-only as clarified in L-2. |
| Individual AUD-008 replay from archived replacement SHA | 19/19 child cases returned exit 0; byte-identical to the supplementary MLOAD replay, SHA-256 `cc4991482430bc7a797cf20b0a1391aacaf737577a3c23d2c6bfb504769b409f`. Historical parent remains ignored with its original panic expectations. |
| `git diff --check 311f066 HEAD`; dependency scope | Pass. |

Capacity raw stdout checksums (replacement):

```text
90e7f30dc2d15a10acb9fae5016cfb2a135adca5c6aee695e43f0f1d67dd19ef  capacity-gas.stdout
a484ced67170631e6a308d1902351565fa97f5fd80ec7c266b5b3096ef2f074b  capacity-historical.stdout
858b35827ad5c553325929fbb05e69c5db8bac3ad6a270400f9f6ab87afa2f51  capacity-pop-dup.stdout
a736c4cf73609688267a4168ba05130926763b36b90d74d8557a5829071cceca  capacity-push1.stdout
586af0729cde59185cc40224df8da5bdb5474682f68e594d48dbe5b30e35907e  capacity-push32.stdout
```

The original frozen baseline files and prior D qualification record remain intact. Grouped raw captures and logs are retained locally in `/tmp/ferreth-housekeeping.77IzQa/closure-m1`; the [baseline and closure reproduction procedure](../../research/compiler-housekeeping/README.md) supports repeating the evidence from pinned revisions. All group and focused outcomes apply to the current supported straight-line domain and recorded inputs. The EELS replay is reference-only, browser runtime is unqualified, and native Linux arm64 runtime for the replacement remains pending the separate authorization gate. The published MLOAD's Linux evidence retains its original scope. No publication or future architecture implementation occurred.

**Closure review and final acceptance:** Independent Neon closure review returned **APPROVE** for exact replacement source SHA `fa222221c4154630d3ee9bca6e62f181992ffffd` (tree `6ee4fd972f1a6cdf55e2f5de9652dcce0f5276f6`) and evidence commit `c7611bfe935fb224c2a1fd3223207d96d30c0a00`, with zero new blocking, medium, or low findings. The reviewer independently verified the two-file production diff (`compiler/symbolic.rs` and `compiler/symbolic/composition.rs`, `+41 / -21`), sibling-stage decoupling, exact binding-before-projection error precedence (`stage-precedence.rs` on archived `311f066` and `fa22222`), 143 focused compiler/verifier/final-image/frame-gas tests, exact test inventories (432/8), `fmt`/`clippy`/`rustdoc`/`wasm32` checks, all 1,894 public-client capture files (`baseline.sha256` match), 23-row wrapper parity (`7a3f362d36f96ecfc8d81d05758f5a4d9329ba8ce5a94ff076be47fb4d58068a`), and all finding dispositions.

On 2026-12-20, the maintainer accepted `fa222221c4154630d3ee9bca6e62f181992ffffd` and all review dispositions (M-1 resolved; L-1 deferred; L-2 clarified; L-3 attributed and reproduced; I-1 links corrected and indirect helper coverage accepted; I-2 accepted) and authorized publication to `main` to obtain native Linux arm64 CI qualification. Production source remains identical to `fa222221c4154630d3ee9bca6e62f181992ffffd`. No additional refactoring, Frame Inputs, dynamic control flow, or backend identity transition is authorized.

### Published revision and native Linux arm64 qualification

The accepted combined compiler housekeeping source is `fa222221c4154630d3ee9bca6e62f181992ffffd` (tree `6ee4fd972f1a6cdf55e2f5de9652dcce0f5276f6`, combined production/test diff `311f066..fa22222`: 18 compiler source files, `+1,187 / -1,081`). It was published on `main` at documentation-only acceptance commit `350d94f482d144cba869b264eae9bdbab8105ef2` (tree `ec7a15c1f0eb3cdcb2f7ca07fec1a4c4255e27d8`). Between `fa222221c4154630d3ee9bca6e62f181992ffffd` and `350d94f482d144cba869b264eae9bdbab8105ef2`, `crates/`, `Cargo.toml`, `Cargo.lock`, `research/guest-linking/phase-1`, and `research/revm-frame` are byte-identical (only documentation and closure research files differ).

Push-triggered [Linux arm64 Actions run 50661491462](https://github.com/josemariasosa/ferreth/actions/runs/50661491462) (job `156325082133`, `Workspace (Linux arm64)`, duration 2m9s) completed with conclusion `success` for that exact published revision:

- **Checkout & tree:** `HEAD = 350d94f482d144cba869b264eae9bdbab8105ef2`, `HEAD^{tree} = ec7a15c1f0eb3cdcb2f7ca07fec1a4c4255e27d8`, clean git status at start and end.
- **Lockfile:** `Cargo.lock` SHA-256 `af5d159ed8de9e8f663bb7fb2902f9244d5c2451d2c1ed047ffa33e9873d94db` unchanged at start and end (`git diff --exit-code HEAD -- Cargo.lock` passed).
- **Environment:** `ubuntu-24.04-arm` (image `20261213.212.1`, Ubuntu 24.04.5 LTS Noble Numbat, Linux `aarch64` kernel `7.0.0-1020-azure`), `rustc 1.98.1 (48a229cea 2026-09-01)` (`aarch64-unknown-linux-gnu`), `cargo 1.98.1 (797e8a9bc 2026-08-05)`, `rustfmt 1.9.0-stable`, `clippy 0.1.98`, `rustdoc 1.98.1`, `DTC 1.7.0` (`device-tree-compiler 1.7.0-2build1`).
- **Checks:** `cargo fmt --all -- --check`, `cargo fetch --locked`, `cargo clippy --frozen --workspace --all-targets -- -D warnings`, frozen serial workspace tests (**424 passed, 0 failed, 8 ignored, 0 measured, 0 filtered across 45 targets**), and build-size (`2.2G target`) / lockfile checks all passed.

**Increment status:** Closed (accepted, published, and native Darwin + Linux arm64 qualified; Wasm remains compile-only). Browser runtime, full Cancun/ERC-20 conformance, Frame Inputs, ABI redesign, dynamic control flow, and backend identity transitions remain outside this scope and unauthorized.
