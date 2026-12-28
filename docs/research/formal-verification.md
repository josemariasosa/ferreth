# Formal Verification Research — Instruction Expansion Checkpoint

**Research snapshot:** 27 December 2026

**Status:** Non-normative exploratory research track (Strategy A0 + Sail RV64 baseline plus Verification Expansion Steps 1, 2A, and 2B closed); no production formal verification architecture adopted

**Compiler baseline:** `ferreth` HEAD [`6da2664192920d01cc35aeadbcbb697e19521b6c`](https://github.com/josemariasosa/ferreth/commit/6da2664192920d01cc35aeadbcbb697e19521b6c)

**Laboratory checkpoints:** [`josemariasosa/FerrethLeanLab`](https://github.com/josemariasosa/FerrethLeanLab) — original Lean 4.37.1 baseline [`e3380e6dfad3b4014e378c13a3e918c31bd78fc2`](https://github.com/josemariasosa/FerrethLeanLab/commit/e3380e6dfad3b4014e378c13a3e918c31bd78fc2); Verification Expansion Step 1 [`71d0163e6c10daf56d4b246dc4feacf823799236`](https://github.com/josemariasosa/FerrethLeanLab/commit/71d0163e6c10daf56d4b246dc4feacf823799236); Step 2A [`662f48c27bb3573ae530ea5ce2f16f678f100878`](https://github.com/josemariasosa/FerrethLeanLab/commit/662f48c27bb3573ae530ea5ce2f16f678f100878); Step 2B `9b4e58fe64b33a0a3307425e70e556c3fd1030f9` (local `main`, unpushed)

## 1. Motivation and relationship to Jolt-QED

Ferreth lowers EVM opcodes into RV64I machine-code fragments under the guest ABI defined in [ADR-001](../adr/001-evm-guest-state-abi.md) and [ADR-002](../adr/002-cancun-evm-gas-metering.md). Differential testing against Cancun REVM and EELS establishes strong empirical confidence, but does not provide machine-checked proofs over arbitrary 256-bit inputs.

Following the preliminary [Jolt-QED checkpoint](../bitacora/2026/12-26.md#jolt-qed-research-checkpoint), this investigation evaluated whether Jolt-QED's methodology — verifying instruction expansions in Lean 4 against an externally sourced Sail RISC-V semantics — can be adapted incrementally to Ferreth's actual emitted machine code, while avoiding circular proofs over hand-written models. Whereas Jolt-QED proves equivalence between Sail RISC-V and Jolt's internal instruction set, Ferreth's target proof obligation sits one layer earlier: relating formal EVM semantics (source) to Sail RV64 semantics (target) on the exact bytes emitted by `ferreth-compiler`.

Three distinct assurance layers must remain separated:

| Concern | Question answered | Role in Ferreth |
| --- | --- | --- |
| **Specification correctness** | Does a formal EVM or RV64 model accurately reflect the Cancun EVM or RISC-V ISA specification? | Upstream / external trust boundary (e.g., EELS, Sail RISC-V, EVMLean). |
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

### Verification Expansion (Steps 1, 2A, and 2B — isolated Lean 4.36.0 environment)

Following a read-only evaluation of EVMYulLean and its derivatives, [EVMLean](https://github.com/lefterislazar/EVMLean/tree/771bd5bfa1043f8bfec69bba2f6f4c71e12fdcc0) (`771bd5bfa1043f8bfec69bba2f6f4c71e12fdcc0`) was selected for source-side formal EVM semantics because of its explicit `Fork.cancun` parameterization and existing `Ethereum.EVM.step_not` theorem. All Verification Expansion work lives in `FerrethLeanLab/experiments/reference-semantics/` on pinned Lean 4.36.0 (`611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9`), leaving the 866 original Lean 4.37.1 baseline files unchanged (`74e5472eb11e3ab64267d7f52968419161a5127abc7593762a66354dc8d2829f`):

- **Step 1 — Common reference semantics environment (`71d0163e6c10daf56d4b246dc4feacf823799236`):** Combined EVMLean (`771bd5b`), Mathlib (`fc4f59e`, bounded via 1,110 targeted upstream cache objects), Sail v8 (`1e5b216`), and Jolt-QED `LeanRV64D` (`40b42a1`) under one locked manifest (`b5082b0a…`) with zero semantic modifications or compatibility patches; all 87 original declarations matched the Lean 4.37.1 baseline by canonical hash and all 54 hard-gated theorems (including `Ethereum.EVM.step_not`) passed on standard Lean axioms only.
- **Step 2A — `UInt256`–`BitVec 256` representation bridge (`662f48c27bb3573ae530ea5ce2f16f678f100878`):** Defined `toBitVec` / `ofBitVec` over pinned `Ethereum.UInt256`, proved both universal round-trip identities, proved bidirectional bitwise complement preservation against `Ethereum.UInt256.lnot` (`toBitVec_lnot`), proved a concrete counterexample and universal refutation against two's-complement negation, and established a hardened live audit gate (15/15 enumerated declarations on standard axioms only; 19/19 unit and end-to-end bypass regression tests).
- **Step 2B — EVM `NOT` source semantics (`9b4e58fe64b33a0a3307425e70e556c3fd1030f9`):** Bound `a0NotBytecode : ByteArray := ⟨#[0x19]⟩` directly to the immutable Strategy A0 manifest (`not.manifest.json`, SHA-256 `285483efb2fe…`, all 8 artifact files checked), proved decoding through `Ethereum.EVM.decode` / `parseInstr` (`a0_not_decode`), proved full-state normal execution through `Ethereum.EVM.Xstep` under `Fork.cancun` with `Ethereum.EVM.D_J` for arbitrary `UInt256` operands and stack tails under explicit preconditions (`a0_not_step`), composed the post-state stack with Step 2A's `toBitVec_lnot` (`a0_not_step_bitvec`), and proved an execution-level negative control refuting two's-complement negation (`a0_not_step_negative_control`). Following an independent defensive review that closed three audit-gate enforcement defects (closed upstream schemas/universes/imports/signatures, trusted root policy loading and Step 2A key disjointness, and stray compiled root `.olean` rejection plus isolated E2E path handling), Step 2B passed live verification (21/21 local records + 8/8 audited upstream declarations on `{propext, Classical.choice, Quot.sound}` only) and all 27 Step 2B, 19 Step 2A, and 7 Step 1 regression tests.

## 3. Observation domains, trust assumptions, and unverified boundaries

### Explicit trust assumptions (TCB)

- Lean 4.37.1 (baseline) and Lean 4.36.0 (`experiments/reference-semantics/`) kernels, elaborators, Lake trace recording, and versioned audit scripts/inventories.
- Faithfulness of pinned EVMLean (`771bd5b`) to the Cancun EVM specification, and of the pinned Jolt-QED `LeanRV64D` generation (Sail 0.20.3 + `sail-riscv` + Jolt-QED's three patches) and `lean-sail@v8` to the RV64I ISA, plus the pinned official upstream Mathlib cache (`fc4f59e`, 1,110 objects).
- Faithfulness of the Strategy A0 extraction pipeline and `llvm-objdump` cross-check in capturing `compile_evm_bytecode(&[0x19])` at `6da266419292`.
- Preconditions in `LimbTripletAssumptions` (target-side RV64 triplet) and `a0_not_step` (source-side Cancun normal `NOT` entry state: A0 bytecode, `pc = 0`, nonempty stack `x :: tail`, `3 ≤ gasAvailable.toNat`, `tail.length + 1 ≤ 1024`).

### Explicit non-claims and unverified boundaries

- **No end-to-end source-to-target equivalence or compiler correctness theorem has been established.** Source-side Cancun `NOT` execution (`a0_not_step_bitvec`) and single-limb target-side Sail execution (`extracted_ld_xori_sd_limb_not`) are proved in the same Lean 4.36.0 environment, but no formal state relation yet connects EVM stack/gas/memory state to Ferreth's ADR-001 RV64 guest-ABI memory and registers.
- **Target-side `NOT` coverage remains single-limb.** Only one of the four 64-bit limbs of `NOT`'s computational body (`bodyWords[0..2]`) has been verified under Sail; the remaining three limbs, gas prologue (`words [0..8)`), stack-underflow guard (`word 8`), branch jumps, termination publishers (`words [23..52)`), and exceptional-frame refinement (`OutOfGas`, `StackUnderflow`, `StackOverflow`) are not yet proved.
- **Instruction fetch and PC advancement are not covered on the RV64 side.** The Sail theorems feed concrete extracted instruction words directly into `ext_decode` and `execute`; Sail's top-level `try_step` loop (`fetch`, executable-PMA check, `PC → nextPC = PC + 4`, interrupt dispatch, `minstret`) is excluded.
- **The executor itself has not been formally verified.** Production execution through `ferrum-rv` (see [The Four Engines](the-four-engines.md)) is validated by differential conformance and lifecycle tests, not by a proof of refinement against Sail.
- **No production formal verification architecture has been adopted.** `FerrethLeanLab` remains an external, isolated research workspace with zero dependency edges from `ferreth`.

## 4. Next research checkpoint

The next research checkpoint is defining an explicit **source-to-target state relation** in `FerrethLeanLab/experiments/reference-semantics/` connecting EVMLean's bridged `NOT` post-state (`BitVec 256` stack) to Ferreth's ADR-001 RV64 guest-ABI stack layout, alongside extending target-side Sail composition across all four limbs of `not_body.bin` and eventually the prologue, guards, and termination paths. No production compiler, executor, or architectural commitment is part of this track.
