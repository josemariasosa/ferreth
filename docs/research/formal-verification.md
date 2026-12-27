# Formal Verification Research — Instruction Expansion Checkpoint

**Research snapshot:** 27 December 2026

**Status:** Non-normative exploratory checkpoint closed; no production formal verification architecture adopted

**Compiler baseline:** `ferreth` HEAD [`6da2664192920d01cc35aeadbcbb697e19521b6c`](https://github.com/josemariasosa/ferreth/commit/6da2664192920d01cc35aeadbcbb697e19521b6c)

**Laboratory checkpoint:** [`josemariasosa/FerrethLeanLab`](https://github.com/josemariasosa/FerrethLeanLab) at immutable commit [`e3380e6dfad3b4014e378c13a3e918c31bd78fc2`](https://github.com/josemariasosa/FerrethLeanLab/commit/e3380e6dfad3b4014e378c13a3e918c31bd78fc2)

## 1. Motivation and relationship to Jolt-QED

Ferreth lowers EVM opcodes into RV64I machine-code fragments under the guest ABI defined in [ADR-001](../adr/001-evm-guest-state-abi.md) and [ADR-002](../adr/002-cancun-evm-gas-metering.md). Differential testing against Cancun REVM and EELS establishes strong empirical confidence, but does not provide machine-checked proofs over arbitrary 256-bit inputs.

Following the preliminary [Jolt-QED checkpoint](../bitacora/2026/12-26.md#jolt-qed-research-checkpoint), this investigation evaluated whether Jolt-QED's methodology — verifying instruction expansions in Lean 4 against an externally sourced Sail RISC-V semantics — can be adapted incrementally to Ferreth's actual emitted machine code, while avoiding circular proofs over hand-written models. Whereas Jolt-QED proves equivalence between Sail RISC-V and Jolt's internal instruction set, Ferreth's target proof obligation sits one layer earlier: relating formal EVM semantics (source) to Sail RV64 semantics (target) on the exact bytes emitted by `ferreth-compiler`.

Three distinct assurance layers must remain separated:

| Concern | Question answered | Role in Ferreth |
| --- | --- | --- |
| **Specification correctness** | Does a formal EVM or RV64 model accurately reflect the Cancun EVM or RISC-V ISA specification? | Upstream / external trust boundary (e.g., EELS, Sail RISC-V, prospective EVMYulLean). |
| **Compiler correctness** | Does the RV64 machine code emitted by Ferreth preserve source EVM semantics under explicit guest-ABI invariants? | Primary target of this formal verification research track. |
| **Verifiable execution** | Was a specific RV64 program executed faithfully on a concrete input (e.g., via a zkVM proof)? | Orthogonal concern; a valid execution proof does not prove the EVM-to-RV64 translation was correct. |

## 2. Checkpoint results

Detailed Lean sources, build instructions, provenance hashes, and extraction scripts live in [`FerrethLeanLab`](https://github.com/josemariasosa/FerrethLeanLab/tree/e3380e6dfad3b4014e378c13a3e918c31bd78fc2) and are summarized here rather than duplicated.

### Mathematical `NOT` expansion

The laboratory's initial theorems ([`NotExpansion.lean`](https://github.com/josemariasosa/FerrethLeanLab/blob/e3380e6dfad3b4014e378c13a3e918c31bd78fc2/FerrethLeanLab/NotExpansion.lean), [`FirstTheorem.lean`](https://github.com/josemariasosa/FerrethLeanLab/blob/e3380e6dfad3b4014e378c13a3e918c31bd78fc2/FerrethLeanLab/FirstTheorem.lean)) prove `not_expansion_equiv`: bitwise negation of four concatenated 64-bit limbs (`BitVec 256`) equals four independent 64-bit `x ^^^ allOnes` operations, using only standard Lean axioms `[propext, Classical.choice, Quot.sound]`. By itself, this is an algebraic property disconnected from Ferreth's emitted bytes and ISA semantics.

### Strategy A0 — Binding to actual Ferreth-emitted bytes

To prevent proofs over hand-transcribed or synthetic instruction models, Strategy A0 established a reproducible extraction pipeline ([`scripts/extract_not.py`](https://github.com/josemariasosa/FerrethLeanLab/blob/e3380e6dfad3b4014e378c13a3e918c31bd78fc2/scripts/extract_not.py)) invoking `ferreth_compiler::compile_evm_bytecode(&[0x19])` directly at baseline `6da2664192920d01cc35aeadbcbb697e19521b6c`:

- **Full image (`not.bin`):** 52 words (208 bytes), `sha256 = 039478eb6c4a3cc554da09877b465c8e800d9dd75b6efb1a7f6fde799397fa2f`.
- **Computational body slice (`not_body.bin`):** words `[9..21)` (12 words / 48 bytes), `sha256 = 45f00fb1f0f04cfaa6876c6447e997c0620d3e8af8e8ae9d8b866cc0d8bfd628`, consisting of four `{ld t0, off(s1); xori t0, t0, -1; sd t0, off(s1)}` triplets (`off ∈ {-32, -24, -16, -8}`).
- **Independent cross-check:** all 52 words matched `llvm-objdump` (LLVM 22.1.8, `--triple=riscv64 -d -M no-aliases --no-print-imm-hex`) with 0 mismatches.
- **Lean binding:** [`NotImage.lean`](https://github.com/josemariasosa/FerrethLeanLab/blob/e3380e6dfad3b4014e378c13a3e918c31bd78fc2/FerrethLeanLab/Extracted/NotImage.lean) is auto-generated directly from `not.bin`, with kernel-checked slice and little-endian encoding identities.

### Sail RISC-V provenance and memory-model compatibility

An isolated subproject ([`experiments/sail-rv64-spike/`](https://github.com/josemariasosa/FerrethLeanLab/tree/e3380e6dfad3b4014e378c13a3e918c31bd78fc2/experiments/sail-rv64-spike)) evaluates the pre-generated Sail RV64D Lean model without Mathlib on `leanprover/lean4:v4.37.1`, with pinned commits and canonical tree SHA-256 digests in [`PROVENANCE.toml`](https://github.com/josemariasosa/FerrethLeanLab/blob/e3380e6dfad3b4014e378c13a3e918c31bd78fc2/experiments/sail-rv64-spike/PROVENANCE.toml):

- **Sail Lean runtime:** `rems-project/lean-sail@v8` (`1e5b216bf881ef08da160db63b44ecda430802d6`, 15 files).
- **Sail RV64D model:** `LayerZero-Labs/jolt-qed` (`40b42a12feebf42e6022003f208e605f73f4a197`, sparse `LeanRV64D`, 116 files), generated upstream from `abiswas3/sail-riscv@266473f8...` via `rems-project/sail@0.20.3` using `rv64d_jolt.json` and three Jolt-QED patches.

Source inspection confirmed compatibility with Ferreth's ADR-001 stack memory layout: configuring `Register.pma_regions` with `[0x8000_0000, 0xc000_0000)` R/W/X RAM covers Ferreth's stack `[0x8010_1000, 0x8010_9000)` cleanly above CLINT (`[0x0200_0000, 0x020c_0000)`), `pmpCheck` is trivially satisfied (`sys_pmp_count == 0`), M-mode with `mstatus.MPRV = 0` selects bare translation, HTIF is disabled via `htif_tohost_base = some none`, 8-byte alignment satisfies `plat_enable_misaligned_access = false`, and `SequentialState.mem` implements little-endian byte-addressed `readBytes` / `writeBytes`.

### Proven instruction-level theorems

All Sail theorems below depend strictly on `[propext, Classical.choice, Quot.sound]` (zero `sorry`, zero `native_decide`, zero `Lean.ofReduceBool`):

- **Single `XORI` ([`XoriSpike.lean`](https://github.com/josemariasosa/FerrethLeanLab/blob/e3380e6dfad3b4014e378c13a3e918c31bd78fc2/experiments/sail-rv64-spike/SailRv64Spike/XoriSpike.lean)):** `decode_and_execute_extracted_xori` proves Sail's `ext_decode` + `execute` on extracted `bodyWords[1]` (`0xfff2c293`, `xori t0, t0, -1`) transforms `x5` (`t0`) from `v` to `~~~v`, retires with `RETIRE_SUCCESS`, and preserves all other state.
- **Single-limb `LD → XORI → SD` triplet ([`LimbNotTriplet.lean`](https://github.com/josemariasosa/FerrethLeanLab/blob/e3380e6dfad3b4014e378c13a3e918c31bd78fc2/experiments/sail-rv64-spike/SailRv64Spike/LimbNotTriplet.lean)):** `extracted_ld_xori_sd_limb_not` proves sequential Sail `ext_decode` + `execute` on extracted `bodyWords[0..2]` (`0xfe04b283`, `0xfff2c293`, `0xfe54b023`) under `LimbTripletAssumptions` retires all three instructions, transforms the little-endian 64-bit stack limb at `[s1 - 32, s1 - 24)` from `limb0` to `~~~limb0`, preserves every byte outside `[s1 - 32, s1 - 24)`, sets `x5` to `~~~limb0`, and preserves every register `r ≠ x5`.

## 3. Observation domains, trust assumptions, and unverified boundaries

### Explicit trust assumptions (TCB)

- Lean 4.37.1 kernel and standard library.
- Faithfulness of the pinned Jolt-QED `LeanRV64D` generation (Sail 0.20.3 + `sail-riscv` + Jolt-QED's three patches) and `lean-sail@v8` to the RV64I ISA.
- Faithfulness of the Strategy A0 extraction pipeline and `llvm-objdump` cross-check in capturing `compile_evm_bytecode(&[0x19])` at `6da266419292`.
- Preconditions in `LimbTripletAssumptions`: valid stack pointer `x9 = s1` in `[0x8010_1020, 0x8010_9000]` with 8-byte alignment, M-mode with `MPRV = 0`, HTIF disabled, Ferreth DRAM PMA `[0x8000_0000, 0xc000_0000)`, and target limb bytes mapped in `s.mem`.

### Explicit non-claims and unverified boundaries

- **No complete EVM opcode or compiler correctness theorem has been established.** Only one of the four 64-bit limbs of `NOT`'s computational body (`bodyWords[0..2]`) has been verified under Sail; the remaining three limbs, gas prologue (`words [0..8)`), stack-underflow guard (`word 8`), branch jumps, and termination publishers (`words [23..52)`) are not yet proved.
- **Instruction fetch and PC advancement are not covered.** The theorems feed concrete extracted instruction words directly into Sail's `ext_decode` and `execute`; Sail's top-level `try_step` loop (`fetch`, executable-PMA check, `PC → nextPC = PC + 4`, interrupt dispatch, `minstret`) is excluded.
- **The EVM reference semantics have not yet been formally connected to the RV64 proofs.** No formal Cancun EVM semantics in Lean is bound to the Sail post-state; the link between 256-bit `evmNot` and the RV64 limb theorem remains separate.
- **The executor itself has not been formally verified.** Production execution through `ferrum-rv` (see [The Four Engines](the-four-engines.md)) is validated by differential conformance and lifecycle tests, not by a proof of refinement against Sail.
- **No production formal verification architecture has been adopted.** `FerrethLeanLab` remains an external, isolated research workspace with zero dependency edges from `ferreth`.

## 4. Next research checkpoint

The next research checkpoint is an exploratory feasibility investigation of **EVMYulLean** as a candidate formal EVM reference semantics in Lean 4: assessing its Cancun opcode coverage, toolchain compatibility with Lean 4.37.1 / `FerrethLeanLab`, trusted computing base, and whether a clean refinement theorem can connect EVMYulLean's `NOT` semantics to the Sail RV64 proofs on Strategy A0 extracted bytes. No EVMYulLean investigation or integration is part of this checkpoint.
