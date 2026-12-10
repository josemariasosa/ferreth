# Ferreth release acceptance

Status — v0.2.1 was published and verified on 2026-12-09. The maintainer approved the procedure and all 20 gates and recorded release-specific evidence exceptions at acceptance. AUD-004 is **RESOLVED**. AUD-011 remains **MITIGATED** and non-blocking. [v0.2.1 acceptance](v0.2.1-acceptance.md) · [Publication verification](v0.2.1-publication.md)

The versioned [v0.2.0 acceptance record](v0.2.0-acceptance.md) established the review and publication sequence. It records a pre-documentation worktree tree, `6eb28553d0726472f56946b247c10c050496763e`. The release tag peels to commit `b10666d8167e8882862c2faaca6cddb3c6b7f16c`, tree `1f384d440f1fbc1c944c4dece6850866428a8b0c`. The audit replayed the ordinary suite on that tag with 294 passes and six ignores. A durable record of the full gate on that exact committed revision is missing. Whether additional validation ran off-record remains unknown. This procedure addresses future releases and preserves the historical record. [AUD-004 finding](../../research/audits/v0.2.0/findings.md#aud-004--the-release-tag-points-at-a-tree-that-the-acceptance-record-did-not-validate-low-process)

## v0.2.1 gates

Use the [ordered v0.2.1 command ledger](v0.2.1-gates.md) for all 20 gates, including preparation, exact-commit qualification, evidence retention and publication. The ledger carries forward [The Reckoning acceptance criteria](../bitacora/2026-11-29.md#proposed-v021-release-acceptance), the [December 1 checkpoint](../bitacora/2026-12-01.md#a6-the-reckoning--hardening-checkpoint) and the [December 2 handoff](../bitacora/2026-12-02.md#on-top-of-mind). Complete the hosted provenance prerequisite and review the release contents before authorizing candidate selection.

## Select and qualify the candidate

1. With the approved procedure and completed hosted provenance prerequisite, obtain separate authorization to integrate the complete release source as **A** on canonical `main`. Include approved versions, manifests, lockfile, the release notes and all other content intended for the tag. Record the full integrated commit and tree from canonical history. The actual integration SHA qualifies even when a prior revision has the same tree.
2. Run the ledger on fresh detached checkouts of A, using isolated scratch outputs and candidate-derived archives for the specified probes. Preserve production code and dependency identities. Separate historical controls use their recorded baselines. Record expected results before execution and retain original observations, including failures and retries.
3. Obtain successful hosted Ferreth CI with the logged checkout equal to A before canonical `main` advances to **B**. Use the canonical push run or an authorized dispatch on canonical `main` while it points to A. A pull request's default checkout can be a synthetic merge; the run's logged SHA is decisive.
4. Stop on any failed or missing gate, provenance mismatch, unexplained comparison or inventory difference, or uncontrolled environment change. Preserve the failed attempt and submit the discrepancy for maintainer review. A diagnosed infrastructure or environment failure can be retried on the same A with the cause, remedy and result recorded. Any change to A, including a documentation-only change or a new commit with an identical tree, requires full qualification and acceptance of the new commit. Earlier results retain their original provenance.

## Preserve evidence, authorize tagging, and verify publication

1. Obtain explicit maintainer acceptance of A's full commit and tree, qualification evidence and audit dispositions. Preserve the accepted record and evidence in a documentation-only commit **B** on canonical history with appropriate integration authorization. Review the evidence diff and confirm A is reachable from canonical `main`. Retain compact decisive outputs in Git and give each acceptance claim a durable reference. Record corrections in a linked follow-up and renew acceptance if the qualification decision changes.
2. Verify B's immutable permalink before requesting authorization to create the annotated local tag. Use A's full SHA as the explicit target and put the B permalink in the tag message. The source archive comes from A and the permalink points to the acceptance evidence at B. B's own full SHA belongs in the external pointer or a later record.
3. Obtain distinct authorizations for remote tag push and GitHub Release publication. Verify the local annotated object, peeled commit and accepted tree, then verify the same identities on the canonical remote after the authorized push. Publish only after the remote tag checks pass and publication is authorized. Verify that the published Release uses the verified tag and links to B.
4. Preserve post-tag and publication observations and approval references in a subsequent linked versioned record. Keep AUD-004 open until the actual release satisfies the procedure and the maintainer accepts its closure.

## Acceptance-record template

Copy this outline into the versioned record at `docs/releases/v0.2.1-acceptance.md`. Use one gate row per command or link a command ledger with the same fields.

- **Candidate** — Release, canonical repo/ref and time observed, full A commit and tree, approved version metadata, checkout commands, before/after status and lock SHA-256, identity of any candidate-derived scratch harness.
- **Dependencies** — Frozen metadata location, exact production sources, versions, enabled features, registry checksums and Git commits, ferrum-rv published tag object, peeled SHA, locked SHA and comparison.
- **Platforms and tools** — OS, kernel, architecture, target, runner/image, tool versions, environment switches and execution conditions for each gate.
- **Gate ledger** — Gate, platform, input pin, command, exit code, expected and observed result, test dispositions and retained evidence. Include every row in the release-specific checklist. Record failures, retries, corrected comparisons and any outputs omitted from retention.
- **CI** — Workflow and job links, run attempt, event, logged checkout, canonical revision comparison, runner and tools, gate outcomes, ordinary totals and ignore names, and retained log evidence.
- **Limitations** — Untested platforms and behaviors, remaining measurement limits and scope of any reconciled requirement.
- **Audit dispositions** — One entry per finding with status, rationale, evidence and maintainer decision. Record the remaining AUD-004 post-tag criterion.
- **Acceptance and publication** — Maintainer, time and decision accepting exact A and its tree, immutable B permalink once retained, separate tag authorization and publishing approvals, and the linked post-tag record with local and remote tag object, peeled commit, tree and GitHub Release verification.
