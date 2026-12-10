# The Trial — Ferreth v0.2.1 candidate A

December 9, 2026, America/Mexico_City. Recommendation **BLOCKED** at Gate 3.

| Identity | Value |
| --- | --- |
| Candidate A | `9f1ce58da6756f6837239604384436b64fc99e13` |
| Tree | `3b5f0c99aac2fe66715f30caf8d1e76db5f1f337` |
| Committed Cargo.lock SHA-256 | `5d91d4bc0422ef1425c2d2538b904f927478642279ea82b0657f8ac4dfc76cdc` |
| Canonical branch | `https://github.com/josemariasosa/ferreth.git`, `refs/heads/main` |
| Dependency baseline | `72f4570fb632d410533647f28185f773a2aff7a1`, tree `8e62169fa8296f6275da8990287d64f89cd1d0e8` |

Canonical HTTPS main, local HEAD, main and origin/main matched A at start and
stop. The canonical repository had clean tracked and index state and no
non-ignored untracked files. The pre-existing ignored inventory matched at
both observations. Both fresh canonical clones were detached at A, with empty
normal and ignored inventories and byte-identical committed locks at start and
stop. The initial sandboxed canonical HTTPS query exited 128 due to DNS. The
same read-only query succeeded with escalated network access before Gate 2.
See [identity captures](identity).

## Ordered gate dispositions

| Gate | Expected | Observed and disposition |
| --- | --- | --- |
| 1 | Approved integration, canonical main at A and correct tree and lock | Accepted credit verified. Reviewed six-file diff from the recorded baseline and verified canonical state. [Candidate checkpoint](../evidence/checkpoint.md) |
| 2 | Fresh exact checkouts and pinned environments on both native platforms | Passed on macOS arm64 and Debian 12 arm64. Rust/Cargo 1.98.1, DTC 1.8.1/1.6.1 respectively. macOS Python 3.9.6 and WASM target provisioned. End checks passed. |
| 3 | Frozen identity on both hosts with only two local version substitutions | **Blocked.** All ledger shell commands succeeded. The evidence comparator recorded exit 1 on both platforms due to the dependency URL assertion described below. |
| 4 | Successful exact A hosted workflow, pinned evidence and resolved environment transition | Accepted credit verified. Push run 48429394684, attempt 1, job 148751609522. 317 passed, 0 failed, 8 ignored, 0 filtered across 38 summaries. [Maintainer disposition](../maintainer-disposition.md) |
| 5 | Contract, fmt, builds, Clippy and Rustdoc | Pending at stop. |
| 6 | Both native workspace inventories and 317/0/8/0 across 38 summaries | Pending at stop. Gate 4 retains the hosted totals. |
| 7 | Direct Cancun PUSH32, portable frames and REVM conformance | Pending at stop. |
| 8 | Each native host captures 63 matching canonical observations | Pending at stop. |
| 9 | Seed 20261129, 6,063 vectors, 5,891 admitted, 172 rejected, 56 known diagnostic differences and zero mismatches | Pending at stop. Zero vectors executed on A in this gate. |
| 10 | Seed 7, 6,063 vectors, 5,920 admitted, 143 rejected, 50 known diagnostic differences and zero mismatches | Pending at stop. Zero vectors executed on A in this gate. |
| 11 | Frozen provenance, positive comparisons and three Case 18 stack diagnostics per negative control | Pending at stop. |
| 12 | Production verifier controls and independent corruption sweep | Pending at stop. |
| 13 | Body, publisher and terminal instruction bounds and frame gas | Pending at stop. |
| 14 | Capacity opt-ins, Frontier comparisons and CLI errors | Pending at stop. |
| 15 | Arithmetic and guest benchmark identity | Pending at stop. |
| 16 | Native lifecycle and two macOS resource campaigns | Pending at stop. |
| 17 | Native typed DRAM controls, AUD-008 historical carry-forward and WASM compiler-library check | Pending at stop. Historical ignored-test evidence reviewed below. |
| 18 | Complete evidence, explicit candidate acceptance and evidence commit B | Blocked by incomplete qualification. Candidate acceptance and B require authorization. |
| 19 | Authorized local annotated tag explicitly targeting A | Pending separate authorization and predecessor gates. |
| 20 | Authorized tag push, Release verification and explicit audit closure | Pending separate authorizations and predecessor gates. |

## Platform, commands and Gate 3 discrepancy

The macOS host was macOS 27.2.1 (26B131), Darwin 27.2.0, arm64.
The Linux environment was native arm64 Debian 12, kernel
`6.10.14-linuxkit`, from local image
`sha256:7ff39328e610840d627ca1be60e7de2c4d629dcd388eea36b0fafc5ffac8b2c9`.
The container used a read-only bind of the evidence runner directory with a
writable bind only for Linux logs. The canonical working tree was outside
both build environments. The Gate 2 scripts record the argument vectors
for tool provisioning, clone, checkout, tool version and lock checks.

The macOS Gate 3 reports recorded equality of 336 packages and 883 named
edges across the full graphs and 300 packages and 797 edges across the
native graphs. Linux equality covered 336/883 and 299/796 respectively.
Both metadata checks compared all JSON fields after mapping checkout/target
roots and only the two allowed local version identifiers. The baseline
and candidate locks matched after the two local version substitutions.
Both remote tag commands confirmed annotated object
`64dfbdd7404224092ae65ba514df8087075af7cd` and peeled commit
`193d7acc25321b19d45fc742c1884beea698db50`.

The Trial-authored evidence checker incorrectly expected the source URL
`https://github.com/josemariasosa/ferrum-rv` in the lockfile. The exact
locked source uses `https://github.com/josemariasosa/ferrum-rv.git` and
resolves to the expected peeled commit. The checker passed metadata and
lock equality and stopped at its source-string assertion before reaching
its final checksum and tag-row assertions. The original script and its
exit-1 records are retained. A read-only inspection of the captured lock
and remote rows confirmed the source and commit diagnosis. Both host
attempts were already started when macOS exited. No Gate 3 retry or later
qualification gate was started. [macOS failed check](mac-log/03-compare.stderr) ·
[Linux failed check](linux-log/03-compare.stderr) ·
[Read-only diagnosis](identity/diagnostics.stdout)

The original hosted evidence retains the transition from image
`20261129.199.1` to `20261207.207.1` and the accompanying compute-agent
version change from `20261111.635` to `20261207.648`. The maintainer's
Gate 4 disposition supersedes the original blocked checkpoint. The raw
candidate and Sentinel logs and matching test inventories remain in the
verified upstream bundle.

## All eight ignored tests

| Ignored test | Disposition at stop |
| --- | --- |
| `compiler::symbolic::tests::gas::gas_capacity_boundary` | Hosted ignored inventory verified. Candidate Gate 14 pass pending. |
| `compiler::symbolic::tests::pop_dup1::pop_dup1_capacity_probe` | Hosted ignored inventory verified. Candidate Gate 14 pass pending. |
| `compiler::symbolic::tests::push1_capacity_boundary` | Hosted ignored inventory verified. Candidate Gate 14 pass pending. |
| `compiler::symbolic::tests::push32::push32_capacity_boundary` | Hosted ignored inventory verified. Candidate Gate 14 pass pending. |
| `measure_symbolic_guest_capacity` | Hosted ignored inventory verified. Historical algorithm invocation from A pending at Gate 14. |
| `capture_canonical_observations` | Hosted ignored inventory verified. Both native candidate captures pending at Gate 8. |
| `run_laboratory` | Retained historical parent passed on the v0.1.0 executor. Candidate GREEN executor suite pending at Gate 17. |
| `specimen_child` | Retained historical parent accounts for 19 children (14 exit 0, five expected panics with exit 101). Selected by the parent. |

Historical Phase 0 output is in the candidate tree under
`research/audits/v0.2.0/abyss/phase-0-output.txt` with SHA-256
`f7ab709265e5070cb9ec434f0d217dfe1ee173f073fb0c85ce5efbdba613179c`.
The historical dispositions supply the ledger's carry-forward credit.

## Audit matrix at stop

Existing accepted resolutions retain their original scopes. Pending A gates
remain release qualification requirements.

| Finding | Disposition | Evidence or remaining checkpoint |
| --- | --- | --- |
| AUD-000 | Informational | Original v0.2.0 four-way result retained. Full campaigns on A pending, Gates 9–11. |
| AUD-001 | RESOLVED | Accepted Watchman verifier scope. Gate 12 pending. |
| AUD-002 | RESOLVED | Accepted native headless lifecycle scope. Gate 16 pending. |
| AUD-003 | RESOLVED | PUSH32 contract in accepted ADR-002. Gates 5 and 7 pending. |
| AUD-004 | OPEN | Exact-A hosted provenance verified. Complete acceptance and post-tag release verification and maintainer closure remain outstanding. |
| AUD-005 | RESOLVED | Accepted straight-line instruction bound scope. Gate 13 pending. |
| AUD-006 | RESOLVED | Accepted Frontier capacity classification and preservation scope. Gate 14 pending. |
| AUD-007 | RESOLVED | Accepted ADR-002 documents the arithmetic wrapper's `ra` link. Gate 5 pending. |
| AUD-008 | RESOLVED | Accepted typed DRAM fault scope in The Return. Retained historical evidence verified. Gate 17 pending. |
| AUD-009 | RESOLVED | Accepted dependency pin scope. Candidate Gate 3 evidence signoff blocked at this stop. |
| AUD-010 | RESOLVED | Accepted bounded Witness scope. Both mandatory full A runs and negative controls pending. |
| AUD-011 | MITIGATED, non-blocking | Existing documentation policy and current release evidence procedure. |
| AUD-012 | Informational | Historical interface and diagnostic observations carried forward. Capacity diagnostic controls pending at Gate 14. |

The original findings and accepted follow-ups are indexed in
`research/audits/v0.2.0/README.md` and `research/audits/v0.2.0/findings.md`.

## Evidence and handoff

- [macOS commands](mac-log/commands.tsv) and [exits](mac-log/exits.tsv)
- [Debian commands](linux-log/commands.tsv) and [exits](linux-log/exits.tsv)
- [Identity and evidence checks](identity) and [trial SHA-256 manifest](SHA256SUMS)
- [Prior SHA-256 manifest](../SHA256SUMS) and [original candidate/hosted evidence](../evidence)

Each native log directory retains every attempted command's stdout and stderr
including empty outputs, the committed lock copy, original frozen metadata,
normalized metadata, remote dependency rows, and the comparator's final error.
The preceding accepted archive and extracted evidence match across 54 archive
members. The canonical checkout is clean apart from its unchanged ignored
inventory, which includes the durable local evidence location.

Review the Gate 3 discrepancy at the maintainer checkpoint and determine the
authorized disposition for the same A. Gates 5–17 require dedicated release
execution afterward. A Gate 18 acceptance proposal requires successful
qualification. No tracked file, commit, branch, local tag or release was
changed.
