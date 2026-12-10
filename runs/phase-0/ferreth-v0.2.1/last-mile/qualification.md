# The Trial — Last Mile qualification handoff

2026-12-09, America/Mexico_City. Recommendation **BLOCKED**: Gate 7 still
requires raw direct REVM specimen evidence and a maintainer decision on the
[bounded capture proposal](gate07-evidence.md). This is not acceptance of A.

Candidate A `9f1ce58da6756f6837239604384436b64fc99e13`, tree
`3b5f0c99aac2fe66715f30caf8d1e76db5f1f337`, committed lock SHA-256
`5d91d4bc0422ef1425c2d2538b904f927478642279ea82b0657f8ac4dfc76cdc`.
Canonical HTTPS main and local HEAD matched A at final observation; the
canonical tracked worktree and index were clean, with no non-ignored
untracked files. AUD-004 is OPEN; AUD-011 is MITIGATED and non-blocking.

## Evidence lineage

- [Maintainer disposition](maintainer-disposition.md) accepts the recovered
  review and grants Gates 1, 3–6 and 8–15 credit. It expressly acknowledges
  that the recovery snapshot establishes integrity only from recovery onward.
- [Unchanged recovery review](recovery/review.md), [snapshot](recovery/snapshot.sha256),
  and separately copied `recovery/onward/` and `recovery/linux-log/continued/`
  preserve the reviewed artifacts. The snapshot was verified against both
  the originals and the copy. The review's evidence links refer to its
  original session location; the original evidence is also under `../trial/`.
- The original candidate, Trial and retry03 manifests and failures remain
  unchanged under `../`. In particular Gate 3's original URL-checker
  failures and authorized scratch correction, and Gate 6's original
  inventory-validator failures and authorized normalization, are retained
  separately from successful corrections.
- [macOS last-mile command records](mac-log/commands.tsv) and
  [exits](mac-log/exits.tsv); [Linux records](linux-log/commands.tsv) and
  [exits](linux-log/exits.tsv). Linux's original new logs remain in
  `../trial/retry03/linux-log/last-mile/`; the copy compared byte-for-byte.
  Logs include commands, cwd, environment switches, stdin, exit and
  stdout/stderr. Their hashes are in the last-mile `SHA256SUMS`.

## Gate disposition

| Gate | Status | Evidence |
| --- | --- | --- |
| 1 | PASS — maintainer credit | Exact candidate integration and canonical identity; recovery review. |
| 2 | PASS at this checkpoint | Final native SHA, tree, status, lock diff/cmp/hash and separate tracked/index checks exited 0 after Gates 16 and 17. Repeat after any future Gate 7 execution. |
| 3 | PASS — maintainer credit | Authorized checker retry, frozen graphs and dependencies; original failures retained. |
| 4 | PASS — maintainer credit | Exact-A hosted [run 48429394684, attempt 1](https://github.com/josemariasosa/ferreth/actions/runs/48429394684/job/148751609522) and accepted runner transition. |
| 5 | PASS — maintainer credit | Contract review, macOS fmt/build/Clippy/Rustdoc and Linux build. |
| 6 | PASS — maintainer credit | Both hosts 325 entries, 317 passes, 0 failures, 8 ignored, 0 measured/filtered and 38 summaries; ten display suffixes independently confirmed. |
| 7 | INCOMPLETE | Existing direct and portable tests passed; the ledger-required raw per-specimen REVM results are not retained. See [investigation and proposal](gate07-evidence.md). |
| 8 | PASS — maintainer credit | Both native captures 63 rows plus header and exact baseline digest. |
| 9 | PASS — maintainer credit | Seed 20261129: 6,063 rows, 5,891 admitted, 172 agreed rejections, 56 diagnostic differences, zero mismatches. |
| 10 | PASS — maintainer credit | Seed 7: 6,063 rows, 5,920 admitted, 143 agreed rejections, 50 diagnostic differences, zero mismatches. |
| 11 | PASS — maintainer credit | Matching frozen compiler graphs and candidate/harness identity; both negative controls produced the three expected stack diagnostics. |
| 12 | PASS — maintainer credit | Six data-path passes, 556 production mutation rejections, independent 278-word sweep and five rejected witnesses. |
| 13 | PASS — maintainer credit | Body, publisher and 25 frame-gas checks with specified focused filtered counts. |
| 14 | PASS — maintainer credit | Capacity opt-ins, nine historical image/PC comparisons, errors and CLI controls. |
| 15 | PASS — maintainer credit | Arithmetic parsed JSON and guest byte identity. |
| 16 | PASS | Previously retained 12- and 5,000-frame lifecycle results on both hosts were not rerun. Both new isolated macOS resource campaigns passed 5,000/5,000, zero mismatches, panics or host errors, one sampled native thread, 23 checkpoints and final marker. Each retained post-drop window. The 17 image sizes and hashes match the oracle. |
| 17 | PASS | Native macOS and Linux executor selections each passed the same 16 tests, zero failed/ignored/filtered. Frozen macOS WASM compiler-library check exited 0. Historical RED and Phase 0 parent/19-child evidence remain retained. |

No gate is classified INVALID. Gates 18–20 have not been performed.

## New qualification observations

**Gate 16.** Campaign A elapsed 77.315 seconds, sampled peak RSS
1,076,805,632 bytes, and collected 1,424 samples. Campaign B elapsed
81.180 seconds, sampled peak RSS 1,080,705,024 bytes, and collected 1,497
samples. Each stayed inside the existing 240-second, 3-GiB, one-thread
guards. Full results, samples, checkpoint acknowledgements, run logs, images,
the original patch, workload order and oracle are under
[mac-log](mac-log/). The separate A archive SHA-256 is
`57b4a3a57e9f7a7c703bedf28c04f3bfbd4251e2719f0405a0e0144cef6ac182`,
matching the retained candidate archive. Lock comparisons before and after
the scratch build passed. The approved patched example compares status,
exception, gas, full stack, instruction counts and image on **each** frame
to the retained oracle, aborting on mismatch; the run retains the oracle,
workload order, source and zero-mismatch summaries, not individual raw
per-frame rows. Actual body exit PC was not separately sampled.

**Gate 17.** Both native `cargo test --frozen -p ferreth-compiler --test
rv64_executor -- --test-threads=1` invocations exited 0 with identical
16-test name/outcome inventories, including five typed DRAM fault cases.
The macOS `cargo check --frozen -p ferreth-compiler --lib --target
wasm32-unknown-unknown` exited 0 with the previously provisioned target.
The old executor's accepted RED and Phase 0 ignored-test disposition were
retained, not re-executed.

**Gate 2.** Both detached candidate checkouts had the exact A commit, tree
and lock hash above; committed-lock comparisons, tracked worktree and index
checks passed, and non-ignored status was empty. Linux has six ignored
generated files: `rvemu.dts` and `rvemu.dtb` in each of compiler,
conformance and linking-spike directories, as recorded at the prior stop.
macOS has those six plus a root `rvemu.dts` and `rvemu.dtb`; these appeared
at 19:03:47, concurrent with Gate 15 benchmark execution in the checkout
root. The root DTS matches the compiler-directory generated DTS byte for
byte. Their exact generating invocation is not independently logged.
They remain ignored in the disposable checkout and were not removed.

macOS was arm64, macOS 27.2.1, Rust/Cargo 1.98.1, DTC 1.8.1 and Python
3.9.6. Linux was native arm64 Debian 12, pinned image
`sha256:7ff39328e610840d627ca1be60e7de2c4d629dcd388eea36b0fafc5ffac8b2c9`,
Rust/Cargo 1.98.1 and DTC 1.6.1.

## Limitations and next checkpoint

The raw Gate 7 observations are not available and no inferred values are
substituted. Review the bounded capture proposal before any new harness or
instrumentation. If a capture is authorized, preserve its observations and
repeat final Gate 2 checks afterward. The Gate 18 acceptance proposal must
wait until all technical requirements are satisfied. Acceptance, evidence
commit B, tags and publication need separate authorization; AUD-004 remains
open until post-publication verification and explicit closure.

WASM runtime, Linux x86_64, Linux RSS/allocation endurance, arbitrary raw
images, inherited MMIO, xv6 boot and full ISA conformance remain outside
qualification; deferred raw reserved SLLI remains scoped to RF-040.
