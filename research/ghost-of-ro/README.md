# The Last Photograph

The objective is to detect canonical assembly, image, publisher, frame-result or instruction-count changes during the Ghost of RO retirement. The expected observations were frozen on `refactor/ghost-of-ro` at `bdce7301d3fe89d920b5e7f1a55f7b246275c1fd`, with accepted ADR-002 production sources and the original test assertions still in place, before adding any Phase 1 migration witnesses. This identity check detects drift from those observations. REVM conformance and independent final-image verification establish separate evidence.

## Environment and inputs

Darwin arm64, Rust `1.98.1 (48a229cea 2026-09-01)`, Cargo `1.98.1 (797e8a9bc 2026-08-05)`, and Device Tree Compiler `1.8.1` on PATH. Use `--frozen` and the workspace lockfile. Relevant pins are `asm-rs 0.2.0`, `rvemu 0.0.11`, `alloy-primitives 1.7.3`, `revm 43.0.3` and `revm-interpreter 43.0.2`. Capture uses `shasum -a 256`; comparison uses Python 3 (observed 3.9.6). The host backend needs working `dtc` for clean benchmark stdout. [Benchmark runbook](../../docs/runbooks/benchmark.md)

The [snapshot](baseline.tsv) contains 63 specimens:

| IDs | Coverage |
| --- | --- |
| V01–V37 | Exact inputs and budgets from the portable corpus, including empty EOF, STOP and dead code, all seven admitted opcodes, charge boundaries, zero remaining on success, overflow, underflow and OOG, prefix preservation, repeated GAS and high-bit unsigned budgets. |
| `original-sample`, `seeded-add-sub`, `seeded-sub-add-stop`, `gas-prefix-before-oog` | Original mixed sample, full-width seeded carry/borrow and surviving lower words, success with no gas remaining, and a successful GAS observation before an unfunded second GAS. |
| `push1-46-*`, `push1-47-*` | EOF and STOP success for 46 and 47 repetitions, and both 47-push overflow witnesses with the exact 1,024-word seeded initial stack. |
| `push1-55-*`, `gas-55-*` | First-instruction OOG long-distance transfers at EOF and STOP. |
| `capacity-*` | Exact last accepted EOF and STOP images for PUSH1, GAS, POP, DUP1, ADD and SUB. Gas 0 exercises the first transfer to OOG. |

The snapshot covers all four resident publisher inventories: Normal alone, Normal/Overflow/OutOfGas, Normal/Underflow/OutOfGas and all four roles. The published PCs are absolute RV64 addresses. The role labels come from canonical assembly and the entry addresses from `CompiledRv64Program::termination_entry_pcs`. The capture checks that the execution API's returned source and image are byte-for-byte equal to those from the compiler API. It records SHA-256 over the exact UTF-8 source and the exact assembled byte sequence, with no normalization. It retains terminal stack even on exceptions as Ferreth-specific identity evidence. The instruction fields are observed dynamic counts for the opcode body, selected publisher and total.

The TSV begins with the field names. Bytecode is literal lowercase hex unless written as `PATTERN*COUNT` plus an optional `+00` suffix. A blank bytecode field is empty EOF. Stack entries are hexadecimal unsigned words ordered bottom to top. `*COUNT` repeats a word and `=initial_stack` denotes exact equality with the input stack. The 47-push overflow seed starts at 42 and generates 1,024 U256 words using four successive xorshift64 draws per word, most significant limb first. Each u64 draw applies XOR shifts left 13, right 7, left 17 with u64 truncation. Its input also includes a SHA-256 of the UTF-8 stack-word serialization for independent replay and drift detection. Multi-megabyte machine images are recorded by digest and size.

## Reproduction and mismatch control

From the workspace root:

```sh
command -v dtc && dtc --version
python3 research/ghost-of-ro/compare.py
```

The comparator runs the opt-in capture target in a temporary directory and reads the expected TSV. The Rust test creates its output exclusively at a new path. It is ignored during ordinary tests. The expected file is never an output of the comparator. Comparison reports absent or extra specimens and names each differing field. To inspect actual observations separately, select a new path:

```sh
capture="$(mktemp -d)"
FERRETH_GHOST_ACTUAL="$capture/actual.tsv" cargo test --frozen \
  -p ferreth-conformance --test ghost_of_ro_baseline -- --ignored --test-threads=1
```

The negative control copied the TSV, replaced the expected `V01.image_sha256` with 64 zeros, and passed the copy with `--expected`. It ran actual canonical capture, then exited 1 with exactly one difference in `V01.image_sha256`. The observed digest was `cf8b875b98a9305b9c026306fbf2010ab33d78f77617fd113ac9b34d5097ad4b`. The original expected file stayed untouched. The positive run exited 0 with 63 expected, 63 actual and zero differences. Its frozen TSV SHA-256 is `c6f2ebb5b5d71e17394fb3c8a911639e173ed17cc75ed18a4f36a8d5157ca2a1`.

## Capacity evidence

This intervention recompiled and executed the 12 last-accepted images listed below via the snapshot. Accepted image sizes and digests were captured. Label counts, rejection reasons, nonzero-budget capacity behavior and historical capacity evidence are from the accepted ADR-002 probes. The dedicated three canonical probes and historical research probe were not rerun here. The guest code reservation is 1,048,572 bytes, and the upper forward JAL displacement is 1,048,574 bytes (1,048,572 when word-aligned). Paired entries are EOF / STOP.

| Program | Last accepted count | Bytes | Historical label count | Historical first rejection |
| --- | ---: | ---: | ---: | --- |
| PUSH1 | 13,795 | 1,048,536 / 1,048,540 | 55,183 / 55,184 | 13,796 exceeds code reservation at 1,048,612 / 1,048,616 bytes |
| GAS | 13,795 | 1,048,536 / 1,048,540 | 41,388 / 41,389 | 13,796 exceeds code reservation at 1,048,612 / 1,048,616 bytes |
| POP | 21,842 | 1,048,532 / 1,048,536 | 65,529 / 65,530 | 21,843 exceeds code reservation at 1,048,580 / 1,048,584 bytes |
| DUP1 EOF | 10,921 | 1,048,572 | 43,688 | 10,922 OOG relocation at 1,048,608 |
| DUP1 STOP | 10,920 | 1,048,480 | 43,685 | 10,921 exceeds code reservation at 1,048,576 bytes |
| ADD and SUB | 5,139 | 1,048,472 / 1,048,476 | 25,698 / 25,699 | 5,140 OOG relocation at 1,048,616 / 1,048,620 |

PUSH1 and GAS also fail relocation at 13,797 with displacement 1,048,628 / 1,048,632. POP still assembles at 21,844, with displacement 1,048,568 / 1,048,572, and fails relocation at 21,845 at 1,048,616 / 1,048,620. DUP1 STOP fails relocation at 10,922 at 1,048,612. The 100,000-label ceiling fails for POP at 33,333 EOF, and for DUP1 at 25,000 EOF or 24,999 STOP. At the accepted GAS boundary, the historical budget 0 run used 6+10 dynamic instructions, also observed here. Historically budget 2,050 reached stack overflow after 1,024 pushes at 17,419+10 dynamic instructions. That budget's image matched the budget 0 image then. [Accepted probe details and commands](../../docs/bitacora/2026-11-26.md#separate-capacity-evidence) · [Phase 3 boundaries](../../docs/research/adr-002-tdd.md#capacity)

The historical research probe retains the unmetered assembler-override and boundary evidence. Its PUSH1 limit was 23,829 at 1,048,536 bytes and 71,489 labels, with 23,830 exceeding the reservation at 1,048,580 bytes. Its POP limit was 33,332 at 533,404 bytes and 99,999 labels, with the next occurrence failing the label ceiling. Replay remains `cargo test --frozen -p ferreth-linking-spike --test capacity_probe -- --ignored --nocapture --test-threads=1`. [Historical probe](../guest-linking/phase-2.0-readiness.md)

## Benchmark evidence

Both benchmark commands ran before and after migration, using the same frozen lockfile and working `dtc`.

```sh
capture="$(mktemp -d)"
cargo run --frozen -p ferreth-conformance -- \
  bench --op ALL --cases 1000 --seed 42 --format json > "$capture/arithmetic.json"
cargo run --frozen -p ferreth-conformance -- \
  bench guest --format json > "$capture/guest.json"
python3 - "$capture" <<'PY'
import json
from pathlib import Path
import sys

capture = Path(sys.argv[1])
for filename, expected in [
    ("arithmetic.json", "runs/rv64-arithmetic.json"),
    ("guest.json", "research/ghost-of-ro/guest-benchmarks.json"),
]:
    actual = json.loads((capture / filename).read_text())
    assert actual == json.loads(Path(expected).read_text()), filename
    print(f"{filename}: all JSON fields match")
PY
```

Arithmetic matched the [accepted report](../../runs/rv64-arithmetic.json) in every JSON field. Per operation, all 12 directed and 1,000 seed-42 REVM parity cases passed. ADD and SUB each used 34 words and 34 instructions per case, 34,408 total. ADD retained `fnv1a64:0xf1fff32ff47962f3` and SUB `fnv1a64:0x9f008f320eeb7a7b`.

The [frozen metered guest report](guest-benchmarks.json) matched exactly after migration. All five singleton measurements were Normal. Counts in body / publisher / total order were PUSH1 17 / 9 / 26, ADD and SUB 49 / 9 / 58, POP 10 / 9 / 19 and DUP1 21 / 9 / 30. Compared with the [historical unmetered report](../../runs/phase-0/guest-benchmarks.json), all fifteen entries show the accepted ADR-002 increase of seven body instructions per successful positive-cost operation and two termination instructions per frame. The metered artifact SHA-256 is `3409612b44590a54d7f29c7718e602abc12ae041cd00601c4cc46294e6ee13a1`.
