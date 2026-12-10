# The Trial — The Last Mile: maintainer disposition

Received 2026-12-09.

> The interrupted-session recovery review is accepted.
>
> Qualification credit is granted to Gates 1, 3–6 and 8–15 based on the reviewed retained evidence.
>
> The maintainer explicitly acknowledges the integrity limitation of the recovery snapshot: it establishes integrity from recovery onward, not retrospective integrity before recovery.
>
> Preserve this qualification in the final acceptance record.
>
> Gates 2, 7, 16 and 17 remain INCOMPLETE.
>
> No gate is currently classified INVALID.

The [unaltered recovery review](recovery/review.md), its
[hash snapshot](recovery/snapshot.sha256), and a separately verified copy
of the 357 snapshotted continuation artifacts are preserved in `recovery/`.
The review was copied byte-for-byte from session storage; its relative
evidence links are relative to its original location, not this copy. The
original Trial and retry evidence remain in `../trial/`.

The maintainer authorized only remaining qualification execution, with
candidate A and all tracked files unchanged. No acceptance, commits, tags,
publication or new opcode work are authorized. AUD-004 remains OPEN and
AUD-011 remains MITIGATED and non-blocking.
