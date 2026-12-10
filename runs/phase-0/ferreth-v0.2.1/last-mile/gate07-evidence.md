# Gate 7: raw reference evidence gap

Candidate A: `9f1ce58da6756f6837239604384436b64fc99e13`.

The retained [direct PUSH32 output](recovery/onward/mac-log/07-push32.stdout)
records 508 REVM successes and 508 canonical matches across three passing
tests, but prints only `revm=ok`, not the actual raw interpreter results.
The [portable output](recovery/onward/mac-log/07-portable.stdout) records
38 and four passing tests. Both are retained; neither was rerun.

The two retained four-way campaigns contain real raw REVM observations.
For a lookup only, the 508 Gate 7 input keys were reconstructed from A's
direct-test source and deterministic generator: full bytecode, initial gas
`3 * non-STOP instruction count + 8`, and empty initial stack. All 508
keys were distinct. Scanning each campaign's retained `frames.jsonl` for
the exact bytecode, gas and empty stack found **zero matches** in each.
This input reconstruction is not an observation of any reference outcome.
No other per-specimen Gate 7 raw capture was identified in the Trial
evidence. The absence of the raw result remains a release evidence gap.

The candidate's workspace member
[`revm-frame`](../../../../../research/revm-frame/src/main.rs) is an existing
raw-observation tool: it accepts explicit `--code` and `--gas`, uses an
empty initial stack and Cancun, and emits result, raw remaining and consumed
gas, stack and PC. Its manifest selects REVM `=43.0.3` with `std`, and A's
lock selects `revm-interpreter` `43.0.2`. The direct test helper also uses
Cancun and the same versions. The existing four-way probe emits raw REVM
results but accepts only its own generated case stream, not arbitrary Gate 7
inputs. Neither the existing direct test output nor the raw-frame CLI
provides a recorded mapping to all 508 actual Gate 7 inputs by itself.
No new harness or instrumented run was performed.

## Bounded proposal for maintainer review

1. Authorize a separate, candidate-derived scratch capture mechanism to
   observe, not alter, each actual input and raw REVM return during the
   three direct tests. Preserve the existing direct and portable results.
   One option is scratch-only test instrumentation; another is a reviewed
   input-export mechanism feeding the existing `revm-frame` CLI. Neither
   may modify A, its tracked checkout, its lock or production code.
2. Record exact candidate/archive and scratch-diff hashes, tools, frozen
   dependency graph, commands, exit codes and raw output. Retain one row
   per specimen containing identity, actual bytecode, initial stack, gas
   limit, raw REVM termination, raw remaining/spent gas, final stack and
   diagnostic PC. Preserve any failure unmodified.
3. Verify exactly one full-width, seven directed and 500 seeded distinct
   specimen identities and input keys; check no missing, duplicated or
   extra rows. Compare observed success, settled remaining frame gas and
   stack with the corresponding Ferreth frame, preserving raw reference
   values and any diagnostic differences without inference or normalization
   beyond the approved conformance policy. Any discrepancy stops for review.
4. Repeat the required final Gate 2 identity checks after any newly
   authorized execution. Qualification and candidate acceptance remain
   separate maintainer decisions.

This proposal is not an authorization to implement or execute the capture.
