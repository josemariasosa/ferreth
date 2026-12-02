# The Giant Word — PUSH32 research and design checkpoint

Ferreth v0.2.0 shipped canonical PUSH32 after maintainer acceptance.
[Implementation checkpoint](../plans/giant-word.md#implementation-checkpoint)

This checkpoint records the research and design proposed before implementation,
when the pipeline admitted seven opcodes. The research establishes the reference
behavior and a candidate layout. The [Giant Word plan](../plans/giant-word.md)
sets the scope for implementation.

## RF-033 — Pinned RV64 li sign-extension edge reproduced

The standalone probe assembled in RV64 mode at `0x80000000` with the
workspace's asm-rs 0.2.0. An instruction evaluator consumed the emitted
little-endian machine words and recorded each register result. Separately,
rvemu 0.0.11 stepped each word from a nonzero initial `x5`. The two
observations agreed on every row, including the failures. The test
submitted both unsigned hexadecimal and signed decimal spellings of the
directed bit patterns. The 32 random values used unsigned hexadecimal.
[Inputs, source and raw register observations](../../research/giant-word/constants.tsv)

| Intended u64 (hex) | Source form | Emitted words in execution order (hex) | Independent result and rvemu x5 |
| --- | --- | --- | --- |
| `000000007ffff7ff` | `li t0, 0x7ffff7ff` | `7ffff2b7 7ff28293` | `000000007ffff7ff` |
| `000000007ffff800` | `li t0, 0x7ffff800` | `800002b7 80028293` | `ffffffff7ffff800` |
| `000000007ffff801` | `li t0, 0x7ffff801` | `800002b7 80128293` | `ffffffff7ffff801` |
| `000000007fffffff` | `li t0, 0x7fffffff` | `800002b7 fff28293` | `ffffffff7fffffff` |
| `0000000080000000` | `li t0, 0x80000000` | `00100293 01f29293` | `0000000080000000` |
| `00007ffff8010001` | `li t0, 0x7ffff8010001` | `800002b7 80128293 01029293 00128293` | `ffff7ffff8010001` |

Pinned source inspection explains the results. The lexer represents number
tokens as `i128`. The RV64 encoder narrows the operand to `i64`, so both
spellings map to the same signed value for a given u64 bit pattern. The
signed 12-bit branch emits `ADDI rd,x0,imm`. The signed 32-bit branch
sign-extends the low 12 bits, subtracts them with 32-bit wraparound and
emits the rounded upper field with `LUI`, omitting `ADDI` when the low
part is zero. The computed upper field flips to `0x80000` throughout
positive `0x7ffff800..=0x7fffffff`. RV64 `LUI` yields
`0xffffffff80000000`. RV64 `ADDI` extends the negative low operand and
adds at XLEN, so `-2048` gives `0xffffffff7ffff800`. The interval is
derived from the algorithm. Three directed points inside it were observed.
An `ADDIW` would truncate the sum to 32 bits and sign-extend that result.
[RV64I 2.1](https://docs.riscv.org/reference/isa/v20240411/unpriv/rv64.html) ·
[RV32I ADDI semantics](https://docs.riscv.org/reference/isa/unpriv/rv32.html) ·
[Pinned dependency and source locations](../../research/giant-word/README.md#provenance)

For a full signed-64 input outside the direct cases, `emit_li_rv64` peels
the signed low 12 bits, wrapping-subtracts them, takes the resulting u64's
trailing-zero count clamped to 12–63, and arithmetically right-shifts the
remainder as i64. It recurses through the same rounded signed-32-bit
base case, then appends `SLLI` and an optional `ADDI`. For
`0x00007ffff8010001`, the low part is 1 and `shamt=16`. Recursion
misloads `0x7ffff801` with excess high ones that survive that shift.
For `0x00007ffff8000000`, more trailing zeros lead to a smaller upper
operand and the observed expansion succeeds. Values at and above bit 63
include negative two's-complement operands and still produced their expected
bit patterns on the tested cases. Width varied from one through eight
words. Four of the 63 hex specimens failed and the same four failed in
the 31 signed-decimal reruns. These counts describe the probes.
[Complete per-step observations](../../research/giant-word/constants.tsv)

**Implication and regression requirement.** Candidate A is incorrect for
arbitrary limbs at the pinned version. Carry the five direct edge and
neighbor specimens `0x7ffff7ff`, `0x7ffff800`, `0x7ffff801`,
`0x7fffffff`, `0x80000000` and the recursive witness
`0x00007ffff8010001` into the canonical PUSH32 tests. Place each in every
limb alongside distinct other limbs and require successful REVM frame
parity and exact guest bytes. Keep both boundary signs and high-bit
patterns. The standalone evidence exists. Canonical regressions await
maintainer approval.

## RF-034 — Cancun PUSH32 frame behavior observed

The existing `run_cancun_frame` helper returned 65 directed frames with
REVM 43.0.3 / interpreter 43.0.2 against `SpecId::CANCUN`. The raw
capture retains bytecode, seed depth, budget, terminal result and PC,
raw gas remaining and spent, and final stack. The seed is the exact
bottom-to-top sequence `1..=depth` and the capture stores a seed-prefix
reference plus the observed suffix after checking equality of every seed
word. Separate settled columns use raw remaining on completion and zero
for exceptional halts, with settled used equal to limit minus settled
remaining. At budget 7 and depth 1,024, raw remaining/spent is 4/3 and
settled remaining/used is 0/7. The normalization follows the accepted
exceptional frame contract. REVM's static charge is in
`Interpreter::step`, before dispatch, and `halt` spends all on
`OutOfGas`. The PUSH handler checks the result of `stack.push_slice`
before advancing past the 32 immediate bytes.
[Raw and settled REVM capture](../../research/giant-word/revm.tsv) ·
[Settlement policy](adr-002-reference-corpus.md)

- All 32 truncated lengths completed at exact budget 3. `7f` yields
  zero and `7fab` yields `0xab << 248`. Missing bytes are trailing
  zeros in the 32 big-endian bytes. Full zero, all ones and the asymmetric
  immediate succeeded. Embedded `00 7f 80` remained immediate data.
  A following STOP terminated and ignored dead bytes. Leading STOP
  with budget 0 suppressed an unreachable full PUSH32.
- At depths 0 and 1,023, budgets 0–2 exhausted gas and 3–4 succeeded,
  as did `2^63` and `u64::MAX`. At 1,024, budgets 0–2 produced
  OutOfGas at raw PC 1, and 3 or more produced StackOverflow at raw
  PC 1. The full seeded stack survived either fault. At depth 1,023
  two pushes with budget 5 or 6 preserved the first push and failed the
  second with OOG or overflow respectively at raw PC 34.
- The mixed sequence `PUSH32, DUP1, PUSH1 1, ADD, SUB, GAS, POP, POP`
  used 21 gas and returned empty at EOF and STOP. Immediately after
  `GAS`, the same sequence's prefix at budget 30 yielded `[1, 13]`.
  The complete mixed input at budget 16 failed at GAS, retaining `[1]`.
- The pinned EELS runner reproduced 17 selected cases. Its runner has
  no seeded-frame input. For seeded checks, a `PUSH2` prefix loads
  exactly the REVM seed and the initial budget includes 3 extra gas per
  seed word. This makes stack and gas equivalent immediately before the
  probe and adds three bytes to EELS PC per seed word. Captures preserve
  absolute EELS PCs and total limits. Unseeded truncation at EOF ends
  at EELS PC 33 and REVM PC 34. REVM dispatch advances the opcode byte
  before charging and counts the padded STOP at EOF. EELS advances the
  PUSH PC by 33 on success and its loop exits at EOF. EELS leaves PC
  on the failing opcode in these exceptions. The source orders the
  PUSH charge before `stack.push`. Both engines preserved the successful
  stack prefix in the observed exceptions.
  [EELS capture](../../research/giant-word/eels.tsv) ·
  [Cancun push_n](https://ethereum.github.io/execution-specs/src/ethereum/forks/cancun/vm/instructions/stack.py.html#push-n)

**Implication and regression requirement.** Compare equivalent direct
Cancun frames by termination class, settled gas and complete successful
stack. Exceptional stacks, raw gas, exact error class and interpreter PC
are diagnostic reference observations. Ferreth verifies its own precise
code, full stack and write invariants, unsigned debit ordering and
publication under ADR-001 and ADR-002. Its tests must observe the live gas
before the publisher overwrites it, with budget 7 giving live gas 4
on overflow and budget 2 giving live gas 2 before OOG settlement.
The guide below identifies the new canonical RED cases. [Accepted gas ABI](../adr/002-cancun-evm-gas-metering.md)

## RF-035 — Fixed-width explicit RV64I layout is viable in the candidate probe

The two explicit candidates use nonnegative chunks. In C, initialize with
the top 9 bits, then append five successive 11-bit fields, from high to
low, using `SLLI 11` and `ADDI`. After each pair, the result is the
unsigned prefix of the input across the fields processed so far. The
shift clears the bottom 11 bits and the addend is 0–2047, so adding
equals OR. The final bit width is exactly `9 + 5*11 = 64`. The first
`ADDI` takes x0 as its source, so the original register contents have no
effect. There are no negative immediates in this reconstruction, and no
32-bit intermediate sign extension. In B, omitting leading zero fields
and omitting an addition of zero preserves the same prefix argument.
The proof covers the domain. The 63 executed values per explicit candidate
and the capacity probes test the pinned tools and chosen encodings.
[Executable probes and captures](../../research/giant-word/README.md)

| Candidate | Per-limb materialization | Complete PUSH32 fragment with existing charge, guards and four stores | Dependencies and independent verification |
| --- | --- | --- | --- |
| A. Pinned `li` | 1–8 words observed. Mean 5.33 for 63 hex inputs. Four incorrect values. | Estimated 22–50 words, 88–200 bytes over the observed width range. | x5 only for the limb. Depends on parser casts, pseudo expansion and recursive decomposition. Would need independent variable-length layout and support for every admitted instruction. Exclude at the pinned version. |
| B. Explicit variable width | 1–11 words observed. Mean 8.84 for the same 63 inputs. All matched. | 22–62 words, 88–248 bytes. Funded success executes 20–60 instructions. Zero gives the minimum. | x5 only. Uses base `ADDI` and `SLLI`. Independent verification must determine the correct span of each reconstruction and all transfer sites when widths vary. Dense case equalled C in the layout probe. |
| C. Explicit fixed width | 11 words for every limb, including zero. All 63 matched. | 62 words, 248 bytes. Funded success executes 60 instructions, early OOG 6 and funded overflow 11, before publisher execution. | x5 only. Uses base instructions with a unique fixed layout. The assembler's ordinary symbolic branch/JAL relocations remain in use. The verifier can recover every limb and store site from fixed PC offsets. |
| Local PC-relative literal pool | One AUIPC and four LDs for four limbs. The isolated harness also used one jump. All four literals matched in rvemu. | A 128-byte estimate with 23 words and 32 data bytes before 0–4 bytes of alignment, assuming an existing continuation jump can skip the pool. No complete PUSH32 layout measured. | x6 for the PC base and x5 for the loaded limb. Four extra data reads. Numeric offsets and `.quad` worked. The tested `%pcrel_hi/lo` syntax failed to parse. A verifier would need executable/data region boundaries, independent address and data checks, and control-flow exclusion of the pool. Separate architectural review applies. |

A, B and C require four slot stores on the funded success path and no
data reads for materialization. All candidates require the existing charge
load and store. Select **C for review**. It trades capacity and executed
steps on small values for exact transfer indices, a tight instruction
allowlist and a value-independent image size. B saves up to 160 bytes per
PUSH32 and 40 dynamic instructions on sparse values like zero. The
comparison makes no execution-speed claim. Literal pools also change the
meaning of the current `len/4` step bound and both scans over executable
words. [Numeric literal-pool experiment](../../research/giant-word/literal.txt)

### Measured candidate capacity and canonical estimates

The standalone layout probe compiles same-revision, supported PUSH1
placeholders and substitutes only the materialization and four stores.
It retains the existing charge, guard, symbolic routes and publisher
source, assembles the result and checks the production reservation. It
uses `RvemuExecutor`, the production initializer and result reader,
and one shared `image.len()/4` budget split at the selected publisher.
The probe records actual assembler failures and independently decodes
all relative B and JAL offsets in the assembled fixture. It bypasses
canonical admission and both production verifiers for the altered image.
The proposed canonical results are estimates under exactly this layout,
publisher inventory and symbol density. Future canonical tests must
demonstrate those bounds through `compile_evm_bytecode`.
[Raw layout and runtime record](../../research/giant-word/layout.txt)

| Fixture and strategy | Last fitting cycles EOF / STOP | Bytes EOF / STOP | Labels EOF / STOP | First rejected cycles and reason |
| --- | ---: | ---: | ---: | --- |
| Repeated C or dense B | 4,227 / 4,227 | 1,048,412 / 1,048,416 | 16,911 / 16,912 | 4,228, OOG JAL out of range at +1,048,600 / +1,048,604 |
| Mixed C or dense B | 1,048 / 1,048 | 1,048,156 / 1,048,160 | 32,492 / 32,493 | 1,049, OOG JAL out of range at +1,049,096 / +1,049,100 |
| Repeated B, zero | 11,914 / 11,914 | 1,048,548 / 1,048,552 | 47,659 / 47,660 | 11,915, OOG JAL out of range at +1,048,576 / +1,048,580 |
| Mixed B, zero | 1,248 / 1,248 | 1,048,476 / 1,048,480 | 38,692 / 38,693 | 1,249, OOG JAL out of range at +1,049,256 / +1,049,260 |

The mixed cycle is the eight-opcode sequence from RF-034. In C it uses
1,000 bytes per cycle and 31 labels. The pure repeated cycle uses 248
bytes and four labels per push. Publisher tails are 116 bytes for
Normal/Overflow/OOG and 156 for all four roles. STOP adds four bytes and one
label. Dividing the space left after those fixed costs by the cycle width
predicts the limits above. At each next cycle the projected size also
exceeds the 1,048,572-byte reservation. Assembly failed first because
of the initial OOG relocation. On an accepted C image, PUSH32 local
branches are +8 and +204, within the +4,092 word-aligned branch limit.
Across the measured C images the largest JAL displacement is +1,048,356,
below the aligned +1,048,572 limit. The fixture layout has only forward
B/JAL targets. Leaf returns and the terminal jump are JALR. Labels fit
below 100,000. The proposed explicit successor omits the fixture's
one co-located PUSH1 continuation label per PUSH32. This projects
12,684 / 12,685 repeated labels and 31,444 / 31,445 mixed labels for C.
It leaves the destination PCs and the byte/relocation bounds above
unchanged under the proposed layout.
[Assembler limits and existing capacity evidence](../../research/ghost-of-ro/README.md#capacity-evidence)

At maximum C sizes, early OOG used body/publisher/total **6/10/16**.
At budget 3,079 the repeated image pushed 1,024 identical words, debited
for the overflow attempt, and settled live gas 4 to zero
(**61,451/10/61,461**) in either termination mode. Mixed C completed
at budget 22,008, depth zero, with **244,184/9/244,193** at EOF and one
additional body instruction with STOP. For sparse B the repeated
overflow used **20,491/10/20,501** and mixed completion at budget 26,208
used **240,864/9/240,873** at EOF and one additional body instruction
with STOP. Mixed figures are for different counts of executed cycles.
All observed runs stayed under the shared step bound. The dynamic proof
for this proposed fragment is structural: it goes forward through the
charge, the capacity guard, the stores or exactly one error trampoline,
and into a forward continuation or terminal publisher. Each fragment's
instructions execute at most once per frame. Existing arithmetic calls
execute their inline leaf once and return to the wrapper. The unused
path and unused publishers contribute static space without consuming steps.

**Implication and regression requirement.** Canonicalize the layout only
after review. Reproduce EOF/STOP adjacency with real PUSH32 bytecode
at 4,227/4,228 repeated and 1,048/1,049 mixed cycles under the proposed
fixed layout. Require independent verification, publisher ordering, typed
boundary results, dynamic counts and original seven-opcode capacity
evidence. These tests are pending.

## Proposed canonical layout and verifier

### Decode, admission and composition

1. Keep `decode_detailed` as the bytecode frontend. It advances by
   the encoded width, pads a truncated PUSH32 on the right, interprets
   32 big-endian bytes as U256 and retains the opcode and byte offset.
   STOP terminates decoding only at an opcode boundary. `compiler::symbolic::compile`
   admits `0x7f` and resolves the next entry to its new PUSH32 occurrence
   label. Keep PUSH1's existing local continuation and GAS's explicit
   successor pattern. The new fragment follows GAS and targets the
   next fragment's entry, STOP if present, or Normal at EOF. Use three
   labels per occurrence for entry, gas-sufficient and overflow.
   The successor JAL needs no local alias. PUSH2–PUSH31
   remain typed compile rejections and PUSH0 remains a decoder rejection.
2. For each PUSH32, lower the decoded value to four u64 limbs in
   least-significant-first order. If `b` is the normalized big-endian
   immediate, limb `i` is `u64::from_be_bytes(b[24-8*i..32-8*i])`.
   The RV64 `sd` writes those limbs in little-endian representation at
   `0,8,16,24(s1)` respectively. Use one `t0` scratch register
   sequentially for the four reconstructions. `s0`, native `sp`,
   `ra`, and unrelated registers are preserved. Existing charge
   clobbers `t0–t2`. The publisher uses `t0,t1`.
3. Follow the existing single assembly pass at `ENTRY_PC` with
   resolved symbols and the existing executable reservation check.
   Declare only the same five branch/JAL roles as for a metered push.
   Keep shared Normal, Overflow and OOG publishers and add Underflow
   only when required by other opcodes. No separate guest call path or
   return convention is needed.

| Zero-based fragment word | Exact proposed behavior |
| --- | --- |
| 0–7 | Existing `emit_static_charge(cost=3)`. At 4, unsigned `bgeu t0,t2` to 6. Insufficient gas goes from 5 to OOG without debit or stack access. At 6–7 subtract 3 and store to the live gas field at metadata +32. |
| 8–10 | `lui t0,8`, `add t0,s0,t0`, `bgeu s1,t0` from 10 to 61. Bound is `s0 + 32768`. Overflow at 1,024 follows the debit and reaches the publisher with input stack and s1 intact. |
| 11–58 | Four consecutive 12-word blocks. Each has 11 fixed materialization words then one `sd t0, offset(s1)`. Store words are 22, 34, 46, 58. |
| 59–61 | `addi s1,s1,32` once, then `jal zero, successor` at 60. The local overflow trampoline at 61 is `jal zero, Overflow`. Next fragment starts at word 62. |

The trap-free in-range aligned stores occur after both EVM failure
checks. On success only the next free 32-byte slot is written and
only then does `s1` advance. Under guest OOG or overflow the failing
operation never writes a stack byte or changes `s1`. A backend fault
remains a host error with no published EVM result. Publishers record
final `s1` and exception code, preserve the input budget and
publish settled gas (zero on exceptions) before writing terminal status
last and jumping to the reserved sentinel. The orchestrator runs to a
publisher and then to the sentinel using the shared word budget.
`read_guest_result` validates metadata and reconstructs the live stack.
[Symbolic compiler](../../crates/ferreth-compiler/src/compiler/symbolic.rs) ·
[PUSH1](../../crates/ferreth-compiler/src/rv64/opcodes/push.rs) ·
[GAS and static charge](../../crates/ferreth-compiler/src/rv64/opcodes/gas.rs) ·
[Publisher](../../crates/ferreth-compiler/src/compiler/publisher.rs) ·
[Execution and readback](../../crates/ferreth-compiler/src/orchestrator.rs)

### Two mandatory verification layers

1. **Declared transfers.** Use the existing declaration scan to require
   base-width words and exactly one matching declaration per transfer
   in the executable body. Record branch 4 → 6, OOG JAL 5, branch
   10 → 61, successor JAL 60 and Overflow JAL 61. Verify PC, opcode,
   condition, registers and resolved symbolic destination. Keep the scan
   on every composed image.
2. **Independent final-image verification.** At the compiler boundary
   attach a PUSH32 verification descriptor carrying expected big-endian
   bytes. Construct it outside the emitter from caller bytecode at the
   admitted offset, with a separately zero-initialized 32-byte buffer
   and bounded copy of the physical immediate bytes. Derive it before
   lowering and keep it separate from source text and declarations.
   The production verifier safely walks the requested fragment list from
   ENTRY_PC, using its own 62-word PUSH32 contract. Reuse its independent
   eight-word charge checker with expected cost 3 and verify bounds,
   all instruction words, the successor computed from PC + 248, and the
   separately verified role-ordered publisher boundaries. Require exact
   consumption of the image.
3. **Value proof within layer two.** For each 11-word reconstruction,
   decode instruction fields from final words. Require I-type ADDI
   writing x5 from x0 with an immediate in 0–511, then five exact
   SLLI x5,x5,11 words (including reserved bits) each followed by an
   I-type ADDI x5,x5 with immediate 0–2047. Decode the ADDIs as signed
   12-bit immediates and apply the stated bounds. Fold the decoded
   fields with `acc = (acc << 11) | chunk`. Convert each recovered
   limb to big-endian bytes and place it into the expected 32-byte
   orientation by its independently verified store offset. Compare the
   resulting word byte-for-byte with the original right-padded bytes.
   Require each exact S-type `sd` encoding with x5 data, x9 base and
   the correct byte displacement. Check the exact capacity preamble,
   conditional operands, s1 advance and both unconditional transfers.
   Reject wrong or extra words even when the final numeric value would
   happen to match. No emitter decomposition helper, assembler listing,
   generated expected machine words or transfer declarations serve as
   the value oracle.
4. **Independent input witnesses.** The expectation still relies on
   correct frontend instruction boundaries. Directed byte-offset and
   raw input tests plus direct REVM comparisons cover common frontend
   boundary mistakes. Include a disjoint literal raw-word witness for
   a known nonuniform word as a test of the verifier's own decoder.
   Existing checks for fixed publisher operations, status-last and
   sentinel JALR continue to apply.

[Existing declared and independent verifiers](../../crates/ferreth-compiler/src/rv64/verify.rs) ·
[Existing literal test witnesses](../../crates/ferreth-compiler/src/compiler/symbolic/tests/words.rs)

## Proposed TDD and corruption-control matrix

Stage the new tests after authorization. Keep the three exact historical
batches with unchanged generators, seeds, byte programs and assertions.
Test the new witnesses as RED against the baseline, then turn admission,
lowering and both verifier checks on in one reviewable increment. An
admission-only increment cannot satisfy the verified image contract.
The historical acceptance target is 508 observed reference successes
and 508 canonical successes with full frame parity, zero typed rejections
and zero unexpected outcomes. Remove the three exclusions after parity.
[508-case source](../../crates/ferreth-conformance/tests/push32_conformance.rs)

| New RED requirement | Inputs and required results | Witness |
| --- | --- | --- |
| Full and truncated framing | Replay all 32 truncations in RF-034 and full zero, ones and asymmetric words. Explicit STOP after 32 bytes, STOP at byte 0 with dead PUSH32 including its truncated form, embedded opcode-like bytes, EOF and two adjacent full pushes at offsets 0 and 33. Decode a PUSH32 at offset 2 in the existing regression and transition its exact specimen from typed rejection to success. | Portable REVM complete successful stack and gas. Detailed decoder offsets, projected instructions and original display probes on Ferreth. |
| Gas/depth and prefix | Replay directed depth/budget matrix, including high-bit budgets, at depths 0, 1,023 and 1,024. Use `prefix-oog`, `prefix-overflow`, `overflow-residual` and `mixed-prefix-oog`. | Portable termination and settled gas. Ferreth exact codes, slot/pointer and prepublisher live gas checks. Use an independently seeded full allocation with distinct inactive bytes and guards. |
| Exact limbs and arithmetic | Repeat RF-033 edge values per limb and the asymmetric pattern. Carry/borrow across each limb boundary, all-ones wrap, top-first SUB, DUP1 and POP slot reuse. Run GAS, PUSH32, GAS with budget 10 and expect `[8, immediate, 3]` bottom to top, plus the mixed cycle. | Portable full stack and gas. Ferreth reads exact 32-byte slot, lower and inactive slots and guards. Step before and after the four stores and check advance, metadata and register ownership. |
| Canonical dispatch and publication | Put PUSH32 after PUSH1, GAS, POP, DUP1, ADD and SUB with valid seeds and after another PUSH32. Select next opcode, STOP or EOF. Exercise Normal/Overflow/OOG without underflow and the four-role inventory using mixed operations. For Underflow, run a funded ADD from one operand after successful PUSH32. | Both verification layers through the compiler API. Reassemble exact source and compare image and publisher PCs. Execute with canonical orchestrator and check selected status, code, pointer and gas against the stepped witness and reference. |
| Admission exclusions | PUSH0 byte `5f` at opcode boundary. PUSH2–PUSH31 complete and truncated, at offset 0 and after admitted opcodes. | Typed error and correct offset. Preserve existing unsupported width tests. |
| Capacity and historical gates | Adjacent repeated and mixed capacities from RF-035 with EOF and STOP, early OOG and funded runs. Re-run 63 identities, portable ADR-002 and both original benchmarks, existing linking/capacity probes, and complete unfiltered workspace gate. | Canonical machine bytes and dynamic metrics. Preserve frozen identity and benchmark expectations and Ghost of RO evidence. |

For the controls below, start with a valid image and an asymmetric
expected value from the EVM input. Mutate a fresh copy for each control.
For semantic mutations with intact transfers, require the declaration
check to pass and the independent check to fail at the mutated contract.
For branch or JAL mutations run both stale-declaration and
matching-declaration controls. Assert that the latter passes layer one
and fails layer two. Use separate stepped or reference witnesses to expose
the observable impact where safe, using validated normal image runs for
the ABI checks and never exposing corrupt images as compiled programs.

| Defect injected | Concrete control | Required detector and expected result |
| --- | --- | --- |
| Wrong immediate byte order or right padding | Reverse bytes within a limb in reconstruction, or materialize `7fab` as low-byte 0xab. Keep original bytecode. | Layer two reconstructs bytes different from the expected stream. Portable reference expects `0xab<<248` for the truncated case. |
| Wrong limb order | Swap two unequal 11-word sequences but leave their store indices in place. | Layer two identifies mismatched bytes at the corresponding offsets. Slot witness detects transposed storage. |
| Sign extension or bad constant | Encode a negative chunk, wrong shift, flip one legal immediate bit, or replace an edge value with the bad sign-extended `li` result in the fixed shape. | Layer two rejects an illegal instruction, range or value. The constant boundary and portable frame witnesses pin the expected bits independently. |
| Wrong destination or initialization | Change the first ADDI's `rd` to x6, or use x5 instead of x0 as initial `rs1`. | Layer two rejects the register fields even if initial register contents make one run match. |
| Invalid stack store | Mutate the SD base register, data register or immediate, including `8 → 16` with a duplicate offset. | Layer two rejects the exact store contract. Stepped success witnesses observe duplicate/missing bytes or altered guard/slot. |
| Premature stores on failure | Replace a gas or capacity setup word with SD, or redirect a failure branch into the stores and update its declaration. | Layer two rejects the replaced word or wrong target. Compare full prepublisher stack allocation and guard bytes and incoming s1 on OOG/overflow. |
| Wrong gas charge or debit | Encode cost 2 or 4, wrong subtraction register, omit metadata debit or redirect the debit store. Mutate BGEU to signed with a matching declaration. | Independent charge verifier rejects the wrong cost, exact word or predicate. Runtime tests at exact and high-bit budgets and before publication detect the debit/order errors. |
| Wrong capacity check | Use `lui t0,7`, swap comparison operands or redirect the local overflow branch. | Layer two checks bound derivation, predicate and target. Depth pair 1,023/1,024 distinguishes acceptance and overflow. |
| Wrong s1 advance | Change `addi s1,s1,32` to 24, 64 or a write to another register. | Layer two rejects the exact word. Stepped result checks the next-free pointer, slot bytes and final publication. |
| Wrong continuation or exception target | Redirect success past the next opcode/STOP to Normal, swap OOG/Overflow JALs, or redirect to another valid publisher. Test the mutations with original and matching declarations. | With original declarations layer one rejects. With matching declarations layer two rejects successor/role. Wrong publisher code word with intact transfers must also fail layer two. |
| Unexpected code or skipped validation | Insert a compressed word or extra transfer in the body, or replace a legal non-transfer with an unrelated non-transfer of the same width. Exercise mutation through the mandatory compiler verification route. | Layer one rejects width/undeclared transfer. For intact transfer declarations, layer two rejects unexpected instruction or size, including trailing words. |

## Open questions and approval

Approve the 11-word per limb representation, the 62-word fragment, the
bytecode-derived verifier expectation and the proposed corruption controls.
The candidate images used production PUSH1 placeholder labels. The future
PUSH32 entry naming must retain the distinct occurrence ownership and
three-label scheme described above. Actual canonical capacity, image verification
under mutation, full implementation conformance, and performance on other
backends remain unmeasured. A need to change the image reservation,
assembler pin or limits, publication ABI, execution step bound, or code/data
layout returns to the maintainer. Read the
[reproduction guide](../../research/giant-word/README.md) before reviewing
the [implementation and release sequence](../plans/giant-word.md).
