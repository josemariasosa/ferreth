# The Trial: interrupted-session recovery review

Review date: 2026-12-09, America/Mexico_City. This is a proposal for
maintainer review, not candidate acceptance or authorization to continue.
The maintainer confirmed initiating the interrupted session, but not accepting
its results. No completed gate was rerun during this review.

Candidate A is `9f1ce58da6756f6837239604384436b64fc99e13`, tree
`3b5f0c99aac2fe66715f30caf8d1e76db5f1f337`, lock SHA-256
`5d91d4bc0422ef1425c2d2538b904f927478642279ea82b0657f8ac4dfc76cdc`.
Canonical HTTPS main and local HEAD matched A during recovery; local tracked,
index and non-ignored untracked state was clean.

## Evidence and integrity

- [Approved gate ledger](../../../../eth/ferreth/docs/releases/v0.2.1-gates.md).
- [Original Trial stop](../../../../eth/ferreth/runs/phase-0/local/ferreth-v0.2.1-candidate-A/trial/qualification.md)
  and [Gate 3 retry / Gate 6 stop](../../../../eth/ferreth/runs/phase-0/local/ferreth-v0.2.1-candidate-A/trial/retry03/qualification.md).
- [Gate 6 correction and rationale](../../../../eth/ferreth/runs/phase-0/local/ferreth-v0.2.1-candidate-A/trial/retry03/onward/gate06-disposition.md),
  [exact validator diff](../../../../eth/ferreth/runs/phase-0/local/ferreth-v0.2.1-candidate-A/trial/retry03/onward/check-workspace.diff).
- [macOS continuation commands](../../../../eth/ferreth/runs/phase-0/local/ferreth-v0.2.1-candidate-A/trial/retry03/onward/mac-log/commands.tsv)
  and [exits](../../../../eth/ferreth/runs/phase-0/local/ferreth-v0.2.1-candidate-A/trial/retry03/onward/mac-log/exits.tsv);
  [Linux continuation commands](../../../../eth/ferreth/runs/phase-0/local/ferreth-v0.2.1-candidate-A/trial/retry03/linux-log/continued/commands.tsv)
  and [exits](../../../../eth/ferreth/runs/phase-0/local/ferreth-v0.2.1-candidate-A/trial/retry03/linux-log/continued/exits.tsv).
- Original candidate, extracted candidate evidence, Trial and retry03
  SHA-256 manifests were checked successfully, as was the separate Gate 6
  capture manifest. The continuation did not have a general pre-existing
  manifest. [Recovery snapshot](recovery-snapshot.sha256) hashes 357
  continuation files and was immediately rechecked. Its SHA-256 is
  `4db71dd98b56212b0a089d288ff820eddc2fa67bf37b8688e5fee47e2e0f5eea`.
  This snapshot protects against subsequent alteration; it does not prove
  these files were unaltered before recovery. Where original per-artifact
  digests exist, they were checked separately below. Scratch paths are not
  durable qualification evidence; promotion at B is still required.
- Provenance records identify macOS 27.2.1 arm64, DTC 1.8.1 and Python
  3.9.6, and native Debian 12 arm64, DTC 1.6.1 and image
  `sha256:7ff39328e610840d627ca1be60e7de2c4d629dcd388eea36b0fafc5ffac8b2c9`;
  both used Rust/Cargo 1.98.1. The wrapper records platform, cwd, arguments,
  environment switches, stdin, exit and separate stdout/stderr. These are
  retained execution records, not independent attestations.

## Proposed inventory

VERIFIED means evidence sufficient for proposed credit, subject to maintainer
review and the integrity limitation above. INCOMPLETE means required evidence
or execution remains. INVALID means a requirement is demonstrably not met;
none is classified INVALID on the evidence reviewed.

| Gate | Classification | Evidence and outstanding requirement |
| --- | --- | --- |
| 1 | VERIFIED | Candidate commit, tree, lock, reviewed preparation and canonical ref are in the hash-checked candidate bundle. Canonical main still matched A on recovery. |
| 2 | INCOMPLETE | Both native initial detached checkouts, clean starting states, pins and tool identities are recorded and hash-checked. End checks at the Gate 6 stop passed, but the ledger requires final checks **after all gates**. Current read-only checks still show both candidate SHAs, trees, clean non-ignored status and lock hashes. macOS now has eight ignored generated files rather than the six at the stop; the additional root `rvemu.dts`/`rvemu.dtb` have timestamps coincident with Gate 15 and require final accounting. Repeat the prescribed end checks after remaining work, including lock comparison and ignored inventories. |
| 3 | VERIFIED | Corrected scratch metadata comparison passed on both hosts after the preserved `.git` URL assertion failures. Full graphs 336 packages/883 edges; native macOS 300/797 and Linux 299/796. Lock, feature, source and remote annotated-tag/peeled-commit evidence are in the checked retry manifest. |
| 4 | VERIFIED | Maintainer's recorded Gate 4 disposition accepts the hosted image transition and gives exact-A credit to [run 48429394684, attempt 1, job 148751609522](https://github.com/josemariasosa/ferreth/actions/runs/48429394684/job/148751609522). The hosted evidence and logs are covered by the checked candidate manifest. |
| 5 | VERIFIED | macOS fmt, frozen workspace build, denied-warning Clippy and Rustdoc, and Linux frozen workspace build each exited 0; contract review and raw captures are covered by the retry manifest. |
| 6 | VERIFIED | The original validator failed on both hosts and raw captures were preserved. Independent `git grep` of A confirmed all ten corresponding `#[should_panic]` attributes. Both native corrected validations were repeated read-only: 325 entries, 317 passed, 0 failed, 8 ignored, 0 measured/filtered, 38 summaries, no per-target identity/multiplicity collision or missing entry. Original manifests and all 16 Gate 6 capture hashes checked. No full workspace suite was rerun. |
| 7 | INCOMPLETE | macOS direct tests report 1 + 7 + 500 REVM and canonical successes, no unexpected admissions, and 3 passes; portable commands report 38 + 4 passes. Source inspection confirms checks of status, stack and gas. A separate derivation of the deterministic generator gave 500 distinct random first PUSH values with no overlap with fixed first operands; fixed programs are distinct. However, the successful direct-test output records `revm=ok`, not the per-specimen **raw reference results** required by the ledger. Source assertions and derived values are not raw observations. Locate additional retained raw reference captures or obtain a reviewed evidence plan; do not silently substitute inferred values. |
| 8 | VERIFIED | Each host recorded one pass, 64 lines, comparison exit 0 and expected SHA-256 `c6f2ebb5b5d71e17394fb3c8a911639e173ed17cc75ed18a4f36a8d5157ca2a1`. Both retained captures were independently compared with A's baseline; macOS recorded hash and Linux capture hash rechecked. |
| 9 | VERIFIED | macOS seed 20261129: 6,063 rows, 5,891 admitted and RV64 checked, 172 agreed rejections, 56 diagnostic-only labels and zero mismatches. Original five recorded artifact hashes checked and retained copies matched the hashed scratch originals. |
| 10 | VERIFIED | macOS seed 7: 6,063 rows, 5,920 admitted and RV64 checked, 143 agreed rejections, 50 diagnostic-only labels and zero mismatches. Original five recorded artifact hashes checked and retained copies matched the hashed scratch originals. |
| 11 | VERIFIED | Both retained compiler graph pairs compare equal (216 packages, 473 edges). Original campaign artifacts, candidate archive, harness and wrapper digests, exact two-stanza probe-lock substitution, frozen build and probe binary were rechecked. Each positive comparator exited 0; each isolated case 18 mutation changed 1 to 0 and exited 1 with all three required stack diagnostics. |
| 12 | VERIFIED | Six data-path passes; one production sweep rejected 556 mutations. Separate archive matched a fresh `git archive A` SHA-256; retained original test module matched the archived source, the test-only module diff and lock were checked, and its original recorded digests matched. The independent pass logged 278 words, zero accepted NOP/bit-20 changes and five rejected witnesses. Historical verifier coverage and Watchman record match candidate history. |
| 13 | VERIFIED | Two body passes/125 filtered, one publisher pass/126 filtered, and 25 frame-gas passes. Candidate source assertions cover 1-word, 3/3 body, 9/9 publisher, STOP/EOF instruction counts and image-word bounds; retained command outputs and exits match. |
| 14 | VERIFIED | Four canonical opt-ins, one historical-algorithm opt-in and seven ordinary passes with four ignored were recorded. Rechecked repeated probe and nine historical fitting rows; all nine image/PC pairs match between historical `ed7f03122ca93c4815493998420bf61ef9621b80` and A, with recorded file hashes. Public errors, four PUSH32 size/relocation/gas/instruction cases, and three isolated CLI exit-1 controls match the ledger. Source of the public probe asserts the typed orchestrator error even though it prints only its Display form. |
| 15 | VERIFIED | Arithmetic JSON comparator and guest byte comparison exited 0. Recorded digests rechecked; arithmetic has 1,012 cases and 34,408 instructions each for ADD and SUB. Guest capture matches the baseline byte-for-byte. The root ignored rvemu files mentioned under Gate 2 appeared at the time of this gate. |
| 16 | INCOMPLETE | Both native lifecycle commands passed: 12 and 5,000 frames, two native threads, on each platform. Historical thread-leak capture matches A. Neither required macOS 5,000-frame resource campaign was started; both isolated campaigns, guard/checkpoint and 17-image oracle evidence remain required. Do not rerun the successful lifecycle commands during recovery. |
| 17 | INCOMPLETE | No candidate native executor tests or WASM library check are recorded in the continuation. Both 16-test native GREEN runs and the macOS frozen WASM check remain required. Historical Phase 0 parent/19-child evidence and accepted RED are retained; a fresh historical run was not requested. |

Gate 18 acceptance and evidence commit B, Gate 19 tagging, and Gate 20
publication remain outside this recovery authorization. AUD-004 remains OPEN.

## Recovery verification notes

The two original `SHA256SUMS` sets for Trial and retry03, the candidate bundle
and extracted evidence all returned 0 with `shasum -a 256 -c`. The native
Gate 6 validators were run on the retained logs, not the workspace suites.
For campaigns, the captured hashes were verified, retained files compared
against the hashed scratch files, and the existing read-only provenance and
lock-input checks run again. The independent verifier's recorded digest
check was rerun from its recorded scratch working directory; an initial
recovery check from the candidate directory could not find the relative
`audit_probe.rs`, and the correct-cwd check passed. Frontier recorded file
hashes, matching directories and output comparisons were rechecked without
executing the probe. No production test, gate campaign, commit, tag or
publication was performed during this review.

The next step is maintainer review of the proposed credits, Gate 7 raw-result
gap, and remaining Gate 2, 16 and 17 work. Any execution after that review
must preserve the existing evidence and respect the approved ledger.
