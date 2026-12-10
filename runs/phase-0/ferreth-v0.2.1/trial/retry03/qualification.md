# The Trial — authorized Gate 3 retry and Gate 6 stop

December 9, 2026, America/Mexico_City. Recommendation **BLOCKED** at Gate 6.

| Identity | Value |
| --- | --- |
| Candidate A | `9f1ce58da6756f6837239604384436b64fc99e13` |
| Tree | `3b5f0c99aac2fe66715f30caf8d1e76db5f1f337` |
| Committed Cargo.lock SHA-256 | `5d91d4bc0422ef1425c2d2538b904f927478642279ea82b0657f8ac4dfc76cdc` |
| Canonical | `https://github.com/josemariasosa/ferreth.git` `refs/heads/main` |

The canonical HTTPS ref matched A at both observations. Local HEAD, main and
origin/main matched A and the canonical checkout had clean tracked and index
state and no non-ignored untracked files. Both fresh native checkouts were
detached at A. Their end commit, tree and lock matched their start identities.
Each disposable checkout contained only six expected ignored rvemu files
after the workspace run (a DTS and DTB under each of the compiler,
conformance and historical linking-spike working directories).

## Authorized Gate 3 correction

The maintainer authorized reproduction, the one-line scratch checker
correction, and a Gate 3 retry on both native platforms. The original
[Trial ledger](../qualification.md) and [artifact hashes](../SHA256SUMS)
preserve both failing attempts. Running the original checker on copies of
the original captures reproduced exit 1 at the same source assertion.
A zsh wrapper initially exited before invoking the checker because the
wrapper used a reserved shell variable. Its evidence is retained with the
diagnostic captures.

The approved compiler manifest and ledger name the URL
`https://github.com/josemariasosa/ferrum-rv.git`. Independently, retained
tag rows pin annotated object `64dfbdd7404224092ae65ba514df8087075af7cd`
and peel `193d7acc25321b19d45fc742c1884beea698db50`. The approved lock
and the full and native frozen metadata from both prior platforms contain
the URL, tag and peeled SHA. The [one-line diff](diagnostics/checker.diff)
inserts only `.git` into the expected source. The exact version, URL
identity, tag and commit assertions remain in the checker.
[Independent source verification](diagnostics/source-verification.stdout)

Both retries performed the ledger's locked fetches, frozen metadata,
inverse rvemu tree and remote tag check. Both corrected comparisons exited
0. Locks matched after only the two approved local version substitutions.
The native package/edge counts were 300/797 on macOS and 299/796 on Linux.
Both full graphs counted 336 packages and 883 edges. The expected
`asm-rs` 0.2.0 registry checksum and the `std` and `riscv` selections,
`alloy-primitives` 1.7.3, and `rvemu` 0.0.11 all verified. The retry
used macOS 27.2.1 (26B131) arm64, DTC 1.8.1 and Python 3.9.6, and native
Debian 12 arm64 with LinuxKit 6.10.14 and DTC 1.6.1 in pinned image
`sha256:7ff39328e610840d627ca1be60e7de2c4d629dcd388eea36b0fafc5ffac8b2c9`.
Both used Rust/Cargo 1.98.1.

## Gate 6 stop

The three specified commands exited 0 on both platforms. Each ran the
ordinary workspace suite with **317 passed, 0 failed, 8 ignored, 0 filtered
across 38 summaries**, and each listed 325 total tests and eight ignores.

The added evidence validator exited 1 on both hosts. It compared Cargo's bare
`--list` names with the hosted run's display labels, ten of which include
` - should panic`. The raw runtime test names, including those annotations,
test dispositions, ignore reasons and per-target summaries match hosted
evidence. A read-only inspection after the stop verified that removing
only this display suffix for the bare-list comparison accounts for all ten
differences. No candidate inventory delta was found.
[macOS attempt](mac-log/06-validate.stdout) ·
[Linux attempt](linux-log/06-validate.stdout) ·
[Read-only inventory diagnosis](diagnostics/gate06-readonly.stdout)

The original checker, both exit-1 records, and the original workspace
outputs are retained. Qualification stopped at the unexpected comparator
exit under the approved ledger. Gate 6 was not rerun and no later gate began.

## Gates 1–20 at stop

| Gate | Disposition |
| --- | --- |
| 1 | Accepted credit verified, canonical main still at A. |
| 2 | Passed on both native platforms. Fresh exact-candidate identities and tools verified again before the retry. |
| 3 | **Passed on authorized retry**, on both native platforms. |
| 4 | Accepted credit verified. Hosted run 48429394684 attempt 1, job 148751609522. Accepted image transition 20261129.199.1 → 20261207.207.1. |
| 5 | **Passed**. macOS formatting, workspace build, denied-warning Clippy and Rustdoc. Debian frozen workspace build. [Contract review](gate05-contract.md) |
| 6 | **Blocked on unexpected evidence-validator exit**. Both native test and inventory results meet the observed test criteria. |
| 7 | Pending direct Cancun PUSH32 and portable/differential frames. |
| 8 | Pending both native frozen captures. |
| 9 | Pending seed 20261129. 0 of 6,063 qualification vectors executed. |
| 10 | Pending seed 7. 0 of 6,063 qualification vectors executed. |
| 11 | Pending both campaigns' provenance, separate diagnostic counts, and negative controls. |
| 12 | Pending production verifier and independent corruption sweep. |
| 13 | Pending body, publisher and terminal bounds. |
| 14 | Pending capacity opt-ins, Frontier comparisons and CLI controls. |
| 15 | Pending arithmetic and guest benchmark comparisons. |
| 16 | Pending both native lifecycle checks and macOS resource campaigns. |
| 17 | Pending both native DRAM results and WASM compiler-library check. Historical Phase 0 credit retained. |
| 18 | Incomplete qualification. Candidate acceptance and evidence commit B require authorization. |
| 19 | Pending prerequisites and local tag authorization. |
| 20 | Pending prerequisites, remote tag push, publication and closure authorizations. |

## Eight ignored-test dispositions

| Test | Disposition |
| --- | --- |
| `compiler::symbolic::tests::gas::gas_capacity_boundary` | Inventoried on both hosts. Candidate Gate 14 opt-in pending. |
| `compiler::symbolic::tests::pop_dup1::pop_dup1_capacity_probe` | Inventoried on both hosts. Candidate Gate 14 opt-in pending. |
| `compiler::symbolic::tests::push1_capacity_boundary` | Inventoried on both hosts. Candidate Gate 14 opt-in pending. |
| `compiler::symbolic::tests::push32::push32_capacity_boundary` | Inventoried on both hosts. Candidate Gate 14 opt-in pending. |
| `measure_symbolic_guest_capacity` | Inventoried on both hosts. Candidate Gate 14 historical algorithm invocation pending. |
| `capture_canonical_observations` | Inventoried on both hosts. Both Gate 8 captures pending. |
| `run_laboratory` | Inventoried on both hosts. Retained historical parent pass on the v0.1.0 executor. |
| `specimen_child` | Inventoried on both hosts. Retained parent accounts for 19 children, 14 exit 0 and five expected panic exits. |

## Audit dispositions at stop

| Finding | Disposition and candidate evidence |
| --- | --- |
| AUD-000 | Informational. Historical four-way result retained. Gates 9–11 pending. |
| AUD-001 | RESOLVED in accepted scope. Gate 12 pending. |
| AUD-002 | RESOLVED in accepted scope. Gate 16 pending. |
| AUD-003 | RESOLVED. Gate 5 contract review complete. Gate 7 pending. |
| AUD-004 | **OPEN**. Exact-A hosted credit retained. Candidate acceptance, verified publication and explicit closure pending. |
| AUD-005 | RESOLVED in accepted scope. Gate 13 pending. |
| AUD-006 | RESOLVED in accepted scope. Gate 14 pending. |
| AUD-007 | RESOLVED. Gate 5 reviewed ADR-002 and the unchanged arithmetic implementation. |
| AUD-008 | RESOLVED in accepted scope. Phase 0 historical dispositions retained. Gate 17 pending. |
| AUD-009 | RESOLVED. Native Gate 3 dependency pin evidence has passed. |
| AUD-010 | RESOLVED within the accepted Witness scope. Full candidate campaigns and controls pending. |
| AUD-011 | **MITIGATED, non-blocking**. |
| AUD-012 | Informational. Historical observations retained. Follow-up controls pending. |

The decision at this checkpoint is the Gate 6 evidence-validator
disposition. Both full seed campaigns, all focused runtime gates and both
WASM and benchmark checks remain required. Candidate A is unchanged. No
tracked changes, commit B, candidate acceptance, tags or publication were
made.

## Evidence inventory

[macOS command records](mac-log/commands.tsv) and [exits](mac-log/exits.tsv).
[Linux command records](linux-log/commands.tsv) and [exits](linux-log/exits.tsv).
The raw stdout and stderr files, frozen metadata, pinned checkout and
lock observations, both stopped inventory-check attempts, and the source
correction and diagnosis are covered by the [SHA-256 manifest](SHA256SUMS).
The original hosted evidence and maintainer disposition are retained in the
[parent candidate bundle](../../maintainer-disposition.md).
