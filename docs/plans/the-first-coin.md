# Ferreth v0.3.0 — The First Coin

Status: proposed, living roadmap · 2026-12-09

## Objective

Compile, deploy, and execute FerrumToken, the pinned vanilla OpenZeppelin ERC-20 specimen, through Ferreth's RV64 execution path and compare its behavior with pinned Cancun REVM. Full ERC-20 conformance is a conditional v0.3.0 goal. Use observed paths to decide which capabilities and opcode families to implement.

## Starting point

v0.2.1 is published and The Reckoning is closed. That release covers eight straight-line opcodes with guest gas metering and final-image checks. RF-036 found that all four FerrumToken profiles first fail admission at `MSTORE`. Profile D has the smallest creation and runtime objects and is the first reference profile. [Release notes](../releases/v0.2.1.md) · [Current Cancun coverage](../opcodes-cancun.md) · [RF-036](../research/the-first-coin.md)

## Roadmap

| Stage | Capability and work | Observable outcome |
| --- | --- | --- |
| 0 — The Blueprint | Assess the repository and run a directed Profile D deployment and `balanceOf(deployer)` against pinned Cancun REVM before extending Ferreth. | Confirm the paired runtime, mint and balance. Record executed PCs and gas at the frame and transaction boundaries. |
| 1 — The Word | `PUSH0`–`PUSH32` are implemented. The maintainer accepted The Empty Word, which completes the PUSH family. Add indexed stack operations, U256 comparisons, bitwise operations and shifts as the traced slices require them. | Fixed-cost word operations match REVM at normal and exceptional boundaries. Seven directed `PUSH0` frames also matched Cancun EELS. [Cross-check](../bitacora/2026-12-09.md#a2-directed-cancun-eels-cross-check) |
| 2 — The Memory | Define byte memory, expansion gas, frame inputs, byte output, and distinct success, revert and exceptional outcomes. Design execution bounds here as well, since memory helpers can revisit RV64 instructions. | Start with a small `MSTORE` to `RETURN` frame. Explore `CODECOPY` and returned runtime bytes with stateless init code while the memory interface is still small. |
| 3 — The Labyrinth | Map EVM byte PCs to valid destinations, implement dynamic jumps and loops, and apply the execution bounds designed alongside Memory. | A valid loop can exceed the image-word count. Invalid destinations, EVM out-of-gas, and the host watchdog have distinct outcomes. |
| 4 — The Oracle | Add `KECCAK256` once the memory interface is stable. Evaluate implementation placement against the guest/host contract. | Hash bytes and gas match REVM for empty and boundary inputs. |
| 5 — The Ledger | Establish state ownership and commit/rollback before adding storage and logs. Cover Cancun warmth, dynamic charges, and refunds as required. | A successful frame persists its effects. A reverted frame discards writes and logs and preserves unused gas. |
| 6 — The Genesis | Run full FerrumToken init code after Ledger can handle constructor writes and logs. Keep init-frame gas, code deposit and transaction accounting distinct. | Install the exact runtime and commit the expected constructor state and mint event. |
| 7 — The First Coin | Compare deployment, reads, transfers, approvals, delegated transfers, and failure paths across multiple accounts. | Exact return and revert bytes, resulting state, ordered logs, termination, and gas agree at the chosen boundary. |
| 8 — The Reckoning II | Review the new architecture and its regressions, document the verified scope, and qualify the exact release commit. | Reproducible evidence for the experimental release. |

## Architecture checkpoints

- Review memory, frame publication and execution bounds together before expanding control flow. Revisit the bounds after the first looping slice.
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

## First Memory increment checkpoint

- **Phase 0 accepted.** The maintainer accepted the architecture
  reconnaissance. [December 9 handoff](../bitacora/2026-12-09.md)
- **Phase 1 accepted.** The maintainer independently reproduced the 26
  Cancun REVM specimens covering exact bytes and gas, expansion
  thresholds, operand failures and termination. The December 15
  resumption reproduced the focused reference and Profile D checks.
  [Phase 1 reference](../research/first-memory-reference.md) ·
  [December 15 validation](../bitacora/2026-12-15.md#validation)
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
  Checkpoint 2 remains unauthorized. Each subsequent checkpoint requires
  separate maintainer authorization. Lowering and its independent
  verification land together.
  [Checkpoint 1 evidence](../bitacora/2026-12-16.md)
  · [Gated implementation plan](../research/first-memory-architecture.md#proposed-phase-2b-implementation-order)

  1. [The Foundations](../research/first-memory-architecture.md#checkpoint-1--the-foundations) — ABI, layout, initialization and image/configuration binding.
  2. Verified MSTORE and resource termination.
  3. Verified RETURN, owned extraction and public reporting.
  4. Combined qualification.
