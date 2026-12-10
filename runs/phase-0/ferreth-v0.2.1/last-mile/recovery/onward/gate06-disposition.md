# Gate 6 authorized inventory validation retry

The maintainer accepted the diagnosis subject to a successful corrected
validation and authorized using the retained exact-candidate workspace
results. The earlier Trial manifests rehashed cleanly. The original
validator and both exit-1 outputs are retained in the parent continuation.

The ten names with a hosted ` - should panic` display suffix have a matching
`#[should_panic]` attribute in A's tracked test source. This was checked from
the committed object separately from the inventory validator. The corrected
validator uses the bare test name only when comparing the two Cargo listing
formats. It retains the original runtime annotation, target, disposition,
reason and multiplicity and compares per-target runtime summaries with
the accepted hosted inventory. It asserts that the normalization is
injective per target and that all 325 entries remain accounted for.
The scratch-only correction is in check-workspace.diff.

The corrected command exited 0 independently on macOS 27.2.1 arm64 and
native Debian 12 arm64 with their existing Rust/Cargo 1.98.1 and exact A
checkouts. Each platform had 325 listed tests, eight listed ignores, and
38 summaries with 317 passed, zero failed, eight ignored, zero measured
and zero filtered. The test/target tuples and all raw runtime labels and
outcomes match hosted. No full native workspace executions were repeated.

macOS command
`python3 <onward>/check-workspace.py <prior mac-log>`

Debian command
`docker exec ferreth-v021-trial-a-retry python3 /trial/onward/check-workspace.py /trial/linux-log`

The retained test invocations, checkout, tools, and output paths are in
the prior immutable workspace evidence. The corrected stdout and stderr
are in the native onward logs. The initial source search and macOS
command-wrapper launch failed before validation due to scratch command
scope and a missing wrapper environment variable, respectively. Their
corrections and the actual validator exits are retained.
