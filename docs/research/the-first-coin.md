# The First Coin — Preliminary research

Status and baseline — RF-036, preliminary and pending maintainer review, 2026-12-01. Ferreth `main` at `0210bcc3b70d1d31829c9fa90053736523e91930`, equal to local `origin/main`, with a clean starting index and worktree. Cancun. Native `solc 0.8.39+commit.ce47f2c8.Darwin.appleclang`. OpenZeppelin Contracts v5.4.0 at `c64a1edb67b6e3f4a15cca8909c9482ad33a02b0`. The prospective oracle is the workspace's pinned REVM 43.0.3 with interpreter 43.0.2. RF-035 was the highest existing RF identifier. [Laboratory and provenance](../../research/erc20/README.md)

## Research question

Can a vanilla OpenZeppelin ERC-20 serve as a concrete, capability-driven candidate milestone for Ferreth v0.3.0? This phase succeeds if a pinned offline specimen compiles under the four specified Cancun profiles, the independent inventories can be reconciled with solc, and the current production gaps can be tied to specific contract behavior. Milestone acceptance would require compiling and executing deployment and calls on RV64 with behavioral conformance against Cancun REVM.

## Hypotheses

The same Solidity source should compile under all four profiles and retain its interface and storage layout. Optimizer settings and the IR pipeline may change code size and instruction demand. The specimen is expected to exercise contract capabilities beyond the current fixed-cost stack machine, including memory, branching, storage and logs. A creation bytecode sweep is expected to include deployment payload bytes.

## Methodology

Use the unmodified transitively imported sources from the official stable v5.4.0 release, pinned by commit. `FerrumToken` inherits ERC20 and uses its default 18 decimals. The constructor sets `Ferrum` and `FER` and mints `1_000_000 × 10^18` base units to `msg.sender`. Those properties are source-derived. Profile A disables optimization and via IR, B enables optimization with 200 runs and disables via IR, C disables optimization and enables via IR, and D enables both with 200 runs. All inputs use `evmVersion: "cancun"`, `metadata.appendCBOR: false` and `metadata.bytecodeHash: "none"`. The disabled profiles omit the runs field. The output selection targets only `FerrumToken`. [Specimen](../../research/erc20/FerrumToken.sol) · [Vendoring manifest](../../research/erc20/upstream.json) · [Standard JSON settings](https://docs.soliditylang.org/en/v0.8.39/using-the-compiler.html)

Sweep each creation and runtime object as bytes using the pinned Cancun opcode definitions. Normalize only the rendering of compiler output by parsing PUSH operands as integers and accepting conventional names for Keccak. Cross-check mnemonic and operand order throughout each listing. Use compiler assembly, instruction-ordinal source maps, byte equality and resolved CODECOPY operands to identify the regions. Establish the entry prefix by inspecting the instructions from PC 0 through the first branch. Compare each discovered byte with the canonical decoder, lowering, final-image verifier and execution path. Submit the artifacts and isolated admission controls to a freshly built CLI. [Laboratory procedure](../../research/erc20/README.md#reproduce-offline) · [Solidity source mapping](https://docs.soliditylang.org/en/latest/internals/source_mappings.html)

## Results

All four profiles compiled with exit code 0, empty stderr and zero compiler diagnostics. ABI (18 entries), all nine function selectors and all five storage slots were identical. Slots 0–4 hold balances, nested allowances, total supply, name and symbol, respectively. The captures carry exact solc input and output plus the extracted artifact digests, source maps and layouts. [Profile captures](../../research/erc20/captures/)

Each cell below gives bytes / decoded instructions / unique opcode bytes. Constructor is the compiler-emitted init code before the separator.

| Profile | Creation sweep | Constructor | Runtime |
|---|---:|---:|---:|
| A | 5,937 / 3,271 / 58 | 2,436 / 1,380 / 52 | 3,500 / 1,890 / 48 |
| B | 2,906 / 2,031 / 55 | 1,195 / 845 / 49 | 1,710 / 1,185 / 49 |
| C | 5,395 / 3,453 / 57 | 2,138 / 1,364 / 50 | 3,256 / 2,088 / 53 |
| D | 2,451 / 1,584 / 55 | 962 / 624 / 48 | 1,488 / 959 / 48 |

### Bytecode layout and cross-check

The complete creation and runtime sweeps match all eight solc opcode listings after normalization. No undefined bytes or truncated PUSH operands were found at decoded instruction boundaries. All four creation listings contain one extra `INVALID` beyond the sum of constructor and runtime instruction counts. That byte separates the constructor body from the runtime object. It is a defined abort byte, and solc's constructor `.code` and source map omit it. The deployed objects contain no decoded `INVALID`. The lab's first layout check failed because it indexed the end of the full creation sweep when checking the seam. A subsequent check exposed a third copy/return sequence in D. The final check compares the actual constructor boundary and verifies all three forms. [Inventory summary](../../research/erc20/captures/inventory.json) · [EIP-141](https://eips.ethereum.org/EIPS/eip-141)

| Profile | Constructor range | Separator | Embedded runtime range | CODECOPY PC |
|---|---:|---:|---:|---:|
| A | [0, 2436) | 2436 | [2437, 5937) | 2433 |
| B | [0, 1195) | 1195 | [1196, 2906) | 1192 |
| C | [0, 2138) | 2138 | [2139, 5395) | 33 |
| D | [0, 962) | 962 | [963, 2451) | 422 |

Ranges are zero-based and half-open. Each embedded suffix equals the deployed object byte for byte and occurs once in the creation object. The compiler reports one nested object under `.data["0"]` and no auxdata or additional assembly data regions. Each CODECOPY sequence contains the resolved suffix offset and runtime size and feeds a RETURN. The constructor and runtime opcode sequences align with their compiler-emitted `.code` and source-map instruction counts. PUSH immediates are instruction operands. These observations identify compiler-emitted code and the embedded payload without establishing reachability of every instruction. From PC 0, the first straight-line segment through the first branch spans 12, 12, 10 and 10 bytes in A–D creation and 12, 12, 13 and 14 bytes in A–D runtime, assuming sufficient gas and a normal initial frame. Dynamic opcode coverage remains unmeasured.

### Ferreth support

The [consolidated opcode table](../../research/erc20/captures/ferreth-opcodes.tsv) contains all 62 distinct opcode bytes in the raw sweeps, with counts for raw creation, constructor code and deployed runtime in each profile. Six observed bytes are implemented: ADD, SUB, POP, PUSH1, PUSH32 and DUP1. Seven observed widths are decode-only and lack canonical lowering: PUSH2, PUSH3, PUSH4, PUSH6, PUSH8, PUSH10 and PUSH20. The other 49 are rejected by production decoding, including the separator byte. No observed classification required an uncertain status. STOP and GAS are implemented and absent from the specimen inventories. The presentation disassembler knows additional mnemonics. The execution decoder admits a narrower set and stops scanning after STOP. Canonical lowering assembles and verifies the RV64 image before the orchestrator executes it. [Execution decoder](../../crates/ferreth-compiler/src/lib.rs#L123) · [Symbolic lowering](../../crates/ferreth-compiler/src/compiler/symbolic.rs#L98) · [Final-image verifier](../../crates/ferreth-compiler/src/rv64/verify.rs) · [Orchestrator](../../crates/ferreth-compiler/src/orchestrator.rs#L259)

The production CLI rejected all eight artifacts with exit code 1 at `0x52 MSTORE`, at byte 4 except D runtime at byte 5. The failure lies on the established entry prefix before any branch. The 64 isolated controls matched the source classifications, with eight Normal completions and 56 typed admission rejections. An initial probe match used the wrong success label, resulting in eight false negatives in the probe assertions. Raw stdout showed Normal completions, and correcting the label made all controls pass. [CLI capture](../../research/erc20/captures/ferreth-admission.json)

Across the four runtime images, 44 distinct opcode bytes are shared. All four contain the same broad gaps, including JUMP/JUMPI/JUMPDEST, CALLDATALOAD/CALLDATASIZE, SLOAD/SSTORE, KECCAK256, LOG3, MCOPY, RETURN and REVERT. D removes MUL/DIV/EXP from the swept bytecode, while all four retain the contract-level capabilities. D has the fewest bytes on both objects. C has fewer bytes than A but more decoded instructions in the runtime. Static size and sweep counts provide no execution-cost comparison. [Opcode counts](../../research/erc20/captures/inventory.json)

## Findings

**RF-036 — A pinned ERC-20 specimen defines a contract-level capability target.** The four successful reproductions and invariant interface make the specimen suitable for a scoped investigation of EVM capabilities. The first missing operation is evidenced independently of the sweep by the entry code and CLI rejection. The common compiler-emitted operations imply substantial work across Ferreth's frame and state model. Optimization alters the static demand, and the embedded runtime contributes to the creation sweep without being constructor code.

## Conclusions and limitations

FerrumToken can serve as a candidate research target. Feasibility as a v0.3.0 deliverable remains open. The current production compiler cannot admit any of the four creation or runtime profiles. The study establishes compilation, byte layout and current admission. No FerrumToken deployment, call trace, gas measurement, persisted state comparison or REVM differential run was performed. There is no canonical compilation profile. Common static instructions are evidence for capability planning and still require path-specific confirmation.

## Implications for Ferreth

| Capability | Evidence and contract question |
|---|---|
| EVM stack and U256 operations | Wider PUSH operands, PUSH0 and indexed DUP/SWAP coexist with word arithmetic, comparisons and shifts. The existing verified lowering covers a subset. |
| Control flow | JUMP, JUMPI and JUMPDEST require EVM byte-PC mapping and target validation that excludes PUSH data. The current verifier and the orchestrator's image-word instruction bound rely on the straight-line guest model. Revisited code requires a new argument for correctness and resource accounting. |
| Frame input and byte memory | Constructor caller/value, runtime calldata, MSTORE/MLOAD, CODECOPY, MCOPY and hashing require frame context, byte addressing, bounds, memory expansion and dynamic charges. The current guest ABI exposes a stack and terminal metadata. |
| Deployment and frame output | Creation copies and returns the runtime. Deployment needs an interface to persist the returned code and constructor state. RETURN and REVERT need byte output and separate settlement, and exceptional halt needs its own class. The specimen bytecode has no CREATE instruction. Top-level deployment still has creation semantics. |
| Storage, logs and gas | Balance and allowance mappings and supply/metadata slots need persistence across frames. KECCAK256, SLOAD/SSTORE and LOG3 imply memory-dependent charges, storage access warmth, refund accounting, logs and a journal with rollback. The current ADR-002 scope covers fixed-cost guest frame metering. |

[Guest ABI](../adr/001-evm-guest-state-abi.md) · [Cancun gas contract](../adr/002-cancun-evm-gas-metering.md) · [Current instruction-bound handoff](../bitacora/2026-12-01.md#a4-aud-005-closure)

Candidate regression requirements for a follow-up are recorded below. These are source-derived expectations and planned comparisons. No FerrumToken behavior regression has been implemented or verified.

| Vector and conditions | Expected semantic outcome |
|---|---|
| Deploy the exact no-argument creation bytecode from account A, with zero value, fresh state and sufficient Cancun gas. Read metadata, totalSupply and balanceOf(A). | Returned deployment code agrees with the paired runtime. Name `Ferrum`, symbol `FER`, decimals 18, supply and A balance `10^24` base units. Constructor emits `Transfer(0x0, A, 10^24)`. |
| From deployment, transfer 7 base units from A to B, approve C for 5, then call transferFrom(A, B, 3) from C. | Calls return ABI `true`. B ends at 10, A at `10^24 − 10`, allowance at 2 and supply unchanged. Each transfer emits its Transfer log. Approval emits Approval, and allowance spending in this OpenZeppelin release emits only the Transfer log. |
| Repeat transferFrom(A, zero address, 1) from C with allowance 2 and adequate gas, then read the allowance. | Custom `ERC20InvalidReceiver(address)` revert with zero address argument. The tentative allowance decrement and logs roll back, allowance remains 2 and unused frame gas is preserved. |
| Call transfer to B for more than A's balance with sufficient gas, then repeat with a zero frame budget in a separate fresh equivalent frame. | Funded case reverts with exact `ERC20InsufficientBalance` payload. Zero-budget case halts exceptionally with zero settled frame gas. State and logs stay at their pre-frame values for both. |

The paired runs would compare exact returned bytes, resulting state, ordered logs, termination class and equivalent settled frame gas; stack and diagnostic evidence follow the repository conformance policy. Transaction intrinsic gas, code-deposit costs and refunds need explicit handling at the chosen comparison boundary. The next research step for maintainer review is a bounded REVM deployment-and-call trace for the four profiles to confirm dynamic demand and define that boundary. The existing hardening work remains governed by its current review checkpoints.

## References and reproduction

The lab's four Python tests passed, including a parameterized operand test for all 32 PUSH widths. An offline replay reproduced all four builds and their derived captures byte for byte under `diff -r`. A frozen build of the production CLI succeeded and `cargo test --frozen -p ferreth-compiler --test rv64_frame_gas` passed all 25 existing tests. Those Rust tests cover the current frame subset.

[Offline build, tests and exact capture replay](../../research/erc20/README.md#reproduce-offline) · [OpenZeppelin v5.4.0 release](https://github.com/OpenZeppelin/openzeppelin-contracts/releases/tag/v5.4.0) · [Pinned Cancun opcode definitions](https://github.com/ethereum/execution-specs/blob/d15ecf40062fcfe20d23b7b5ff1c078bcbe251c3/src/ethereum/forks/cancun/vm/instructions/__init__.py)
