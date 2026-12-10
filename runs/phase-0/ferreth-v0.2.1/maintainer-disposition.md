# The Candidate — Maintainer disposition

Recorded December 9, 2026, America/Mexico_City.

## Gate 4 passes

The maintainer accepted the integration of candidate A for qualification
and explicitly accepted the GitHub-hosted runner image transition from
`20261129.199.1` to `20261207.207.1`. Gate 4 receives qualification
credit for candidate A's successful exact-commit hosted run.

- Candidate A commit `9f1ce58da6756f6837239604384436b64fc99e13`.
- Candidate A tree `3b5f0c99aac2fe66715f30caf8d1e76db5f1f337`.
- Candidate hosted run [48429394684, attempt 1, job 148751609522](https://github.com/josemariasosa/ferreth/actions/runs/48429394684/job/148751609522).
- Accepted Sentinel baseline [48427643326, attempt 1, job 148745454708](https://github.com/josemariasosa/ferreth/actions/runs/48427643326/job/148745454708).
- Both runs recorded 317 passed, 0 failed, 8 ignored and 0 filtered
  across 38 summaries. Their full test inventories and per-target summary
  inventories matched byte-for-byte.
- The original observations remain in the verified archive and its
  extracted evidence directory. The two environment captures and
  `evidence/hosted-environment.diff` retain the image identities and
  comparison. The raw logs retain the hosted compute agent versions.
  This disposition supersedes the earlier blocked decision in
  `evidence/checkpoint.md` and `evidence/candidate-verification.txt`.

Candidate A is ready for The Trial. Remaining trial gates, release
acceptance, and publication are pending. AUD-004 is OPEN. AUD-011 remains
MITIGATED and non-blocking. Retain this authorization alongside the
decisive output in the eventual acceptance evidence at B.

## Maintainer authorization

> The Candidate — Maintainer disposition
>
> The candidate A integration is accepted for qualification purposes.
>
> The hosted runner image transition from `20261129.199.1` to `20261207.207.1` is explicitly accepted based on the reported environment comparison and identical test inventory.
>
> Grant Gate 4 qualification credit to the successful exact-candidate hosted run. Preserve both environment identities, the comparison evidence, and this maintainer authorization.
>
> Ensure the retained evidence is preserved outside temporary directories.
>
> Do not modify candidate A, advance canonical main, or create an additional commit.
>
> AUD-004 remains OPEN.
>
> Confirm readiness for The Trial and stop.
