# Ferreth Benchmark Runbook

## Overview

ADR-001 defines three measurement scopes. Each reports dynamically executed
RV64 instructions; none is an EVM gas count, CPU-cycle count, or elapsed-time
measurement.

| Scope | What it measures | Command |
| --- | --- | --- |
| `opcode_core` | The arithmetic RV64 routine operating on 256-bit values through its pointer-based core interface. This is the historical ADD/SUB baseline. | `ferreth-conformance bench --op ALL --cases 1000 --format json` |
| `opcode_guest` | One metered singleton, including guest charging, stack handling and termination. | `ferreth-conformance bench guest --format json` |
| `program_guest` | One supported EVM bytecode frame, including guest charging and shared termination. | `ferreth-conformance bench guest --format json` |

These scopes include different amounts of generated code and runtime work.
Do not compare their totals as if they were the same workload.

## JSON stdout

Starting with `ferrum-rv` 0.3.1, ROM initialization embeds the static DTB and no
longer requires runtime `dtc` on `PATH` or writes `rvemu.dts` / `rvemu.dtb` to
the current working directory. Validate the entire captured stdout as shown
below. Historical `dtc` warning evidence from earlier backend versions is
preserved in [LF-031 reproduction and raw-stream evidence](../../research/lf-031/README.md).

## Historical arithmetic benchmarks

Run commands from the workspace root:

```sh
cargo run --frozen -p ferreth-conformance -- bench --op ADD --cases 1000 --seed 42 --format json
cargo run --frozen -p ferreth-conformance -- bench --op SUB --cases 1000 --seed 42 --format json
cargo run --frozen -p ferreth-conformance -- bench --op ALL --cases 1000 --seed 42 --format json
```

The current CLI accepts the following options:

| Option | Required | Valid values and meaning |
| --- | --- | --- |
| `--op` | Yes | `ADD`, `SUB`, or `ALL` (`ALL` runs both operations). |
| `--cases` | Yes | A non-negative `usize` count of randomized operand pairs **per operation**. The report also includes 12 directed cases per operation. |
| `--seed` | No | An unsigned 64-bit seed, decimal or `0x`-prefixed. If omitted, the implementation default is `0x123456789abcdef0`. |
| `--format` | Yes | `json` only. |

`ALL` resets the random generator to the same seed for each operation, so ADD
and SUB receive the same ordered random operand pairs. If differential parity
fails, the command still writes the JSON evidence and exits unsuccessfully.

The versioned `rv64-arithmetic-baseline` schema v2 includes:

- `configuration`: seed, randomized cases per operation, random generator,
  backend package name/version and Cargo identity, EVM reference/specification,
  and dependency versions.
- `operations`: opcode and EVM byte, directed/random/total/passed/failed case
  counts, and RV64 measurements.
- `rv64`: executed cases, FNV-1a machine-code hash, static routine instruction
  words, per-case min/max/mean, and aggregate instruction categories.
- `failures`: structured case and error evidence; it is empty for a passing
  run.

### Historical reference and approved current baseline

The original historical JSON report was accidentally lost during repository
migration and is not present in this checkout or its inspected Git history.
The approved pre-transition baseline is
[`runs/rv64-arithmetic.json`](../../runs/rv64-arithmetic.json), schema v1. It is
not a recovered historical artifact; it records the implementation with
`revm` `43.0.3`. Preserve it unchanged. The ferrum-rv 0.3.0 candidate uses
schema v2 and is captured separately at
[`runs/rv64-arithmetic-v2.json`](../../runs/rv64-arithmetic-v2.json); it does
not replace the approved baseline before maintainer acceptance.

The v1-to-v2 metadata transition is intentional: `schema_version` changes;
`configuration.emulator` becomes a structured `configuration.backend`
(`package`, `version`, `identity`); the backend dependency key changes from
`rvemu` to `ferrum-rv`; and the RV64 measurement description no longer embeds
the old package label. These are identity/schema differences, not execution
or measurement results. Qualification compares every operation's case
outcomes, counts, instruction metrics, machine-code hashes, and failures
separately and requires them to remain identical. Exact Git provenance remains
in the candidate qualification record rather than benchmark JSON.

The documented historical reference used seed `42` and `1000` randomized cases
per operation, in addition to 12 directed cases. Generate a candidate for
comparison with that reference using:

```sh
cargo run --frozen -p ferreth-conformance -- bench --op ALL --cases 1000 --seed 42 --format json
```

| Operation | Successful cases | Dynamic instructions per case | Dynamic instructions total | Routine words | FNV-1a machine-code hash |
| --- | ---: | ---: | ---: | ---: | --- |
| ADD | 1,012 | 34 | 34,408 | 34 | `fnv1a64:0xf1fff32ff47962f3` |
| SUB | 1,012 | 34 | 34,408 | 34 | `fnv1a64:0x9f008f320eeb7a7b` |

The static routine size is 34 instruction words. Each successful case
executes all 34 words, excluding the harness `EBREAK` return sentinel, giving
`1,012 * 34 = 34,408` dynamic instructions per operation.

The documented historical metadata used `revm` `19.7.0`; the approved current
baseline uses `revm` `43.0.3`. With seed 42 and 1,000 randomized cases, the
current baseline preserves the listed ADD/SUB case counts, instruction counts,
aggregate totals, routine sizes, and hashes. These matching measurements do
not establish byte-for-byte equivalence with the lost historical artifact.

## Guest benchmarks

The current guest benchmark command is:

```sh
cargo run --frozen -p ferreth-conformance -- bench guest --format json
```

The equivalent `--format=json` spelling is also accepted. The JSON schema v2
has top-level `schema_version`, `experiment`, `backend`, `measurement`,
`opcode_guest`, and `program_guest` fields. Each measurement object contains
`input`, `status`, and `rv64`; `rv64` contains `opcode_body`,
`guest_termination`, and `total`.

The backend object identifies package `ferrum-rv`, version `0.3.1`, and the
Cargo-derived identity `ferrum-rv 0.3.1`. The preserved `ferrum-rv` 0.3.0
schema v2 capture remains at
[`runs/rv64-guest-benchmarks-v2.json`](../../runs/rv64-guest-benchmarks-v2.json);
the frozen v1 guest reports also remain unchanged. All 15 statuses are `normal`.
Current measurements include guest charging and gas publication. The frozen
guest report retains its original five singleton and ten frame workloads.
GAS and PUSH32 capacity measurements have separate release evidence.
[Release measurements](../releases/v0.2.0-acceptance.md#push32-capacity)
[Frozen metered report](../../research/ghost-of-ro/guest-benchmarks.json) ·
[Historical unmetered report](../../runs/phase-0/guest-benchmarks.json)

| Scope | Case | Opcode body | Guest termination | Total |
| --- | --- | ---: | ---: | ---: |
| `opcode_guest` | `PUSH1 0x05` | 17 | 9 | 26 |
| `opcode_guest` | `ADD 0x05 0x03` | 49 | 9 | 58 |
| `opcode_guest` | `SUB 0x05 0x03` | 49 | 9 | 58 |
| `opcode_guest` | `POP [0x00]` | 10 | 9 | 19 |
| `opcode_guest` | `DUP1 [0x00]` | 21 | 9 | 30 |
| `program_guest` | `6005` | 17 | 9 | 26 |
| `program_guest` | `60056003` | 34 | 9 | 43 |
| `program_guest` | `6005600301` | 83 | 9 | 92 |
| `program_guest` | `6005600303` | 83 | 9 | 92 |
| `program_guest` | `600560030100` | 84 | 9 | 93 |
| `program_guest` | `600550` | 27 | 9 | 36 |
| `program_guest` | `600580` | 38 | 9 | 47 |
| `program_guest` | `60058001` | 87 | 9 | 96 |
| `program_guest` | `6005600350` | 44 | 9 | 53 |
| `program_guest` | `60058050` | 48 | 9 | 57 |

For `program_guest`, input strings are bytecode hex without a `0x` prefix.
`600560030100` is the `PUSH1 5; PUSH1 3; ADD; STOP` program; explicit STOP
adds one executed instruction compared with the same program without STOP.
The added cases are `PUSH1 5; POP`, `PUSH1 5; DUP1`, `PUSH1 5; DUP1; ADD`,
`PUSH1 5; PUSH1 3; POP`, and `PUSH1 5; DUP1; POP`, respectively. These extend
only the guest report arrays; arithmetic results, hashes and instruction
counts remain unchanged. The identity/schema transition is tracked separately.

## Output interpretation

- **Dynamic versus static:** dynamic counts are instructions actually executed
  by the guest. The arithmetic report's `routine_instruction_words` is the
  static size of the routine; it is separate from the aggregate dynamic count.
- **Opcode body versus termination:** guest metrics split the instructions in
  the opcode/program body from the shared guest termination publisher. Their
  sum is `total`.
- **Exit sentinel:** the Ferreth executor checks whether the PC is at the
  configured exit boundary before fetching the next instruction. The sentinel
  is therefore observed but is not executed or counted. Guest termination
  instructions leading to that sentinel are counted.
- **Backend counting:** Ferreth's backend adapter increments the count only
  after `cpu.execute()` completes successfully. An execution fault or
  instruction limit is an error, not a successful instruction count.
- **Different scopes:** `opcode_core` counts the arithmetic routine with its
  direct pointer interface; `opcode_guest` includes guest stack work and
  termination; `program_guest` includes all compiled bodies in one full
  program and a shared termination path.
- **Different backends:** a future executor may define or collect instruction
  metrics differently. The current report names its backend package identity,
  and counts from different executor backends should not be assumed directly
  comparable.

## Reproducing and comparing results

Never redirect a new benchmark into the canonical artifact path. The following
commands save both reports in temporary files and parse each complete stdout
stream. Run from the workspace root with `python3` available. Check
both the benchmark and parser exit statuses.

```sh
capture="$(mktemp -d)"

cargo run --frozen -p ferreth-conformance -- \
  bench --op ALL --cases 1000 --seed 42 --format json \
  > "$capture/arithmetic.stdout"
python3 -m json.tool "$capture/arithmetic.stdout"

cargo run --frozen -p ferreth-conformance -- bench guest --format json \
  > "$capture/guest.stdout"
python3 -m json.tool "$capture/guest.stdout"
```

Because live output uses schema v2 with `ferrum-rv` `0.3.1` while the frozen
v1 baselines use schema v1 and the preserved v2 captures record `ferrum-rv`
`0.3.0`, do not assert full-payload or byte equality against those historical
files. Instead, validate the v2 schema and backend metadata explicitly and
compare all unchanged measurement fields separately against the preserved
baselines:

```sh
python3 - "$capture" <<'PY'
import json
from pathlib import Path
import sys

capture = Path(sys.argv[1])
expected_backend = {
    "package": "ferrum-rv",
    "version": "0.3.1",
    "identity": "ferrum-rv 0.3.1",
}

arith_v1 = json.loads(Path("runs/rv64-arithmetic.json").read_text())
arith_v2 = json.loads((capture / "arithmetic.stdout").read_text())
assert arith_v2["schema_version"] == 2
assert arith_v2["experiment"] == arith_v1["experiment"]
cfg_v1, cfg_v2 = arith_v1["configuration"], arith_v2["configuration"]
assert "emulator" not in cfg_v2
assert cfg_v2["backend"] == expected_backend
assert cfg_v2["dependencies"] == {
    "asm_rs": cfg_v1["dependencies"]["asm_rs"],
    "revm": cfg_v1["dependencies"]["revm"],
    "ferrum-rv": expected_backend["version"],
}
for key in (
    "seed",
    "random_cases_per_operation",
    "random_generator",
    "evm_reference",
    "evm_spec",
):
    assert cfg_v2[key] == cfg_v1[key], key

assert len(arith_v2["operations"]) == len(arith_v1["operations"])
for op_v1, op_v2 in zip(arith_v1["operations"], arith_v2["operations"]):
    assert op_v2["name"] == op_v1["name"]
    assert op_v2["evm_opcode"] == op_v1["evm_opcode"]
    assert op_v2["cases"] == op_v1["cases"]
    assert op_v2["failures"] == op_v1["failures"]
    rv_v1, rv_v2 = dict(op_v1["rv64"]), dict(op_v2["rv64"])
    rv_v1.pop("measurement")
    assert rv_v2.pop("measurement") == (
        "decoded 32-bit instructions successfully executed by backend; "
        "harness EBREAK excluded"
    )
    assert rv_v2 == rv_v1, op_v1["name"]

guest_v1 = json.loads(Path("research/ghost-of-ro/guest-benchmarks.json").read_text())
guest_v2 = json.loads((capture / "guest.stdout").read_text())
assert guest_v2["schema_version"] == 2
assert guest_v2["experiment"] == guest_v1["experiment"]
assert "executor" not in guest_v2
assert guest_v2["backend"] == expected_backend
assert guest_v2["measurement"] == guest_v1["measurement"]
assert guest_v2["opcode_guest"] == guest_v1["opcode_guest"]
assert guest_v2["program_guest"] == guest_v1["program_guest"]

for actual_name, historical_v2_path in [
    ("arithmetic.stdout", "runs/rv64-arithmetic-v2.json"),
    ("guest.stdout", "runs/rv64-guest-benchmarks-v2.json"),
]:
    actual_obj = json.loads((capture / actual_name).read_text())
    hist_obj = json.loads(Path(historical_v2_path).read_text())
    if "configuration" in actual_obj:
        assert actual_obj["configuration"]["backend"] == expected_backend
        assert actual_obj["configuration"]["dependencies"]["ferrum-rv"] == expected_backend["version"]
        actual_obj["configuration"]["backend"] = hist_obj["configuration"]["backend"]
        actual_obj["configuration"]["dependencies"]["ferrum-rv"] = hist_obj["configuration"]["dependencies"]["ferrum-rv"]
    else:
        assert actual_obj["backend"] == expected_backend
        actual_obj["backend"] = hist_obj["backend"]
    assert actual_obj == hist_obj, actual_name

print("v2 metadata, v1 measurement parity, and historical v2 parity verified")
PY
```

The frozen v1 reports and the
[historical v1 comparison recipe](../../research/ghost-of-ro/README.md#benchmark-evidence)
are preserved unchanged.

The CLI has no output-file option; shell redirection is the supported way to
capture reports. Use a new temporary path for each run. Do not treat a
candidate as an approved baseline without explicit authorization.

## Regression checklist

- [ ] Validate the complete stdout of both benchmark commands.
- [ ] Run the historical arithmetic command and confirm ADD and SUB each pass
      1,012 cases at 34 instructions per case (34,408 total).
- [ ] Confirm the arithmetic machine-code hashes remain
      `0xf1fff32ff47962f3` for ADD and `0x9f008f320eeb7a7b` for SUB.
- [ ] Run `bench guest --format json` repeatedly and confirm the guest metrics
      remain reproducible.
- [ ] Confirm `6005600301` reports 92 instructions and explicit STOP in
      `600560030100` reports 93.
- [ ] Confirm POP/DUP1 guest opcode totals are 19 and 30, and the last five
      program totals are 36, 47, 96, 53, and 57 in listed order.
- [ ] Write reports to a temporary file; do not create or overwrite
      `runs/rv64-arithmetic.json`. For the identity transition, capture schema
      v2 to `runs/rv64-arithmetic-v2.json` and
      `runs/rv64-guest-benchmarks-v2.json`.
- [ ] Run the unfiltered workspace and opt-in capacity probes separately.
      [Release checklist](../plans/giant-word.md#v020-release-candidate)
