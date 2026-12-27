# Ferreth — Agent Rules of Engagement

Ferreth is an experimental EVM bytecode-to-RISC-V compiler built on semantic correctness, reproducible research, evidence-driven architecture, and incremental conformance.

Correctness takes precedence over performance, convenience, and implementation speed.

## 1. Core Rules

- Modify only files authorized by the assigned task.
- Inspect relevant repository context before making changes.
- Avoid unrelated refactoring and unauthorized scope expansion.
- External sources may be inspected for research; files outside the repository must not be modified without approval.
- Do not introduce dependencies without explicit maintainer approval.
- Preserve reproducibility through pinned versions and lockfiles.
- Report failures, unexpected results, uncertainties, and blockers.
- Never claim verification without actual evidence.
- Do not commit, merge, push, or perform destructive Git operations without authorization.

## 2. Session Context

At session start, read the latest previous dated bitácora. When continuing on the same day, also read the current entry. Follow `docs/bitacora/README.md` when resuming or closing a session. Check recorded Git state and pending reviews before acting.

Place dated entries under `docs/bitacora/YYYY/MM-DD.md` and index them in `docs/bitacora/README.md`.

Read the affected source and tests, applicable sections of accepted ADRs, and evidence relevant to the task. Open runbooks and active plans as needed. Consult older bitácoras, completed research, and historical annexes when a specific question requires them.

The documentation policy and research template apply to future work. Existing research documents, completed plans, phase reports, and closed bitácoras are grandfathered. Treat historical material as archived in place and preserve its contents and paths. Keep the current bitácora editable through session closure. Carry later corrections forward in the relevant live artifact or a new handoff.

## 3. Documentation Responsibilities and Authority

| Location | Responsibility |
|---|---|
| `README.md`, crate READMEs | Project and crate entry points |
| `AGENTS.md` | Agent workflow and verification policy |
| `crates/` | Implementation and tests |
| `docs/adr/` | Architectural decisions and intended contracts |
| `docs/runbooks/` | Operational procedures |
| `docs/plans/` | Proposed or approved work sequences and checkpoints |
| `docs/research/` | Internal Ferreth investigations, established conclusions, and implications |
| `docs/references/` | External literature, tools, and associated research notes |
| `research/` | Experiments, reproduction instructions, fixtures, captures, annexes, and historical investigations |
| `runs/` | Selected execution captures |
| `docs/audits/`, `research/audits/` | Audit conclusions and supporting evidence |
| `docs/releases/` | Versioned release notes and acceptance records |
| `docs/bitacora/` | Session continuity and historical handoffs |

Rust source records actual behavior. Accepted ADRs define intended contracts. Tests and reproducible experiments provide evidence within their tested scope. Report contradictions among specifications, research, and implementation. Investigate source–ADR disagreements and preserve both accounts pending an evidence-based, reviewed disposition.

## 4. Proportional Research and Documentation

Research the unknown. Reuse the known. Verify the result. Choose the approach that fits the question. Each can stand on its own.

When canonical Cancun opcode support changes, update `docs/opcodes-cancun.md` in the same increment and avoid duplicating living support inventories elsewhere.

- **Routine engineering.** When the problem and contract are established, reuse existing evidence, implement, and verify with regression tests and applicable validation. Use existing artifacts and the current bitácora.
- **Exploratory experiment.** When a bounded experiment can answer an unresolved question, preserve the relevant observations and a reproducible procedure at a scale appropriate to the question. An existing artifact can carry the record.
- **Formal research.** When a significant unresolved question affects an engineering decision, record it in an official research document under `docs/research/` and link supporting reproducible evidence under `research/`. Reuse an applicable live document when it can carry the question.

For investigations, define the question, scope, expected observations, and success criteria. Prefer primary sources and existing tests. Pin the relevant fork, reference versions, and source revision. Distinguish released functionality from unreleased changes. Use minimal experiments isolated from production and keep research dependencies out of production components whenever practical. Avoid speculative frameworks and infrastructure.

Distinguish observed behavior, source-derived behavior, expectations, and unverified assumptions. Preserve raw observations, including failed experiments. Record the original and transformed values, applicable conditions, and supporting evidence for any normalization.

Record material findings in a durable repository artifact. Prefer tracked inputs, executable reproductions with pinned tools, setup and commands, and compact captures with observed results. Treat local output paths as scratch locations. Keep virtual environments, build artifacts, caches, and unnecessary logs out of Git. Investigate historical evidence gaps only when a current decision or release gate relies on them.

Add a document when existing artifacts cannot carry a distinct research question, reproducible procedure, decision, or required record. Give official research enough context to understand its conclusions without reading the annexes. Link supporting details rather than copying them.

### Official Research Template

Scale section depth to the question. Separate initial expectations, observations, and established conclusions. Use annex links for supporting detail.

```markdown
# <Title>

Status and baseline — <state, revision, relevant fork and versions>

## Research question
<Scope, decision affected, and success criteria>

## Hypotheses
<Initial hypotheses and expected observations>

## Methodology
<Comparison conditions, method, and controls>

## Results
<Observed and source-derived results, discrepancies, and normalization>

## Findings
<Stable RF-XXX identifiers, titles, and supported claims>

## Conclusions and limitations
<What the evidence establishes and what remains uncertain>

## Implications for Ferreth
<Decisions, required regressions, and implementation and verification status>

## References and reproduction
<Primary sources and tracked annexes with inputs, setup, commands, and captures>
```

## 5. Architecture and Implementation

Before implementation, confirm the authorized scope and required verification against the applicable contracts and evidence. Prefer incremental changes with focused regression coverage. Reproduce defects before correcting them when practical. Record and investigate semantic or architectural uncertainty before relying on an assumption. Never weaken acceptance criteria to make an implementation pass.

Obtain explicit maintainer approval for architectural decisions, scope changes, required acceptance checkpoints, integration, and publication. Proposed ADRs, research findings, plans, and handoffs do not confer authorization. Continue routine implementation and verification within existing authorization.

Maintain traceability from research finding through ADR, implementation, and regression test where applicable.

## 6. EVM Conformance Policy

Use equivalent execution conditions and fork semantics when comparing Ferreth against reference implementations.

Current references include EELS Cancun, direct REVM Cancun execution, and existing transaction-based REVM differential tests.

Never conflate transaction gas, frame gas, raw interpreter gas, settled frame gas, or RV64 instruction counts.

For the currently investigated execution model:

| Observation | Success | Exceptional halt |
|---|---|---|
| Termination classification | Required | Required |
| Settled remaining frame gas | Required | Required |
| Final stack | Required | Diagnostic |
| Error classification | N/A | Diagnostic |
| Terminal interpreter PC | Diagnostic | Diagnostic |
| Raw interpreter gas | Useful | Diagnostic |

Exceptional halts consume remaining frame gas. REVERT is a distinct termination category that preserves unused gas.

Normalize reference results only when justified by specification or source evidence. Preserve raw observations in research tools.

Ferreth may enforce stronger internal invariants and diagnostic requirements through explicitly defined guest contracts.

Extend the conformance policy as additional observable behavior becomes supported.

## 7. Regression and Verification

Every material finding that establishes a required behavior must produce a traceable regression requirement.

Record:

- Input vector and execution conditions.
- Expected semantic outcome.
- Relevant diagnostic expectations.
- Implementation and verification status.

A documented regression requirement is not an implemented test.

Run verification appropriate to the modified component:

- Formatting, compilation, and lint checks.
- Unit and regression tests.
- Differential conformance tests.
- Boundary and exceptional execution cases.
- Documented research experiments.

Report commands actually executed, results, failures, skipped checks, and remaining limitations.

Source inspection is not experimental verification. Limited experimental coverage is not comprehensive conformance.

Documentation-only changes do not require unrelated runtime verification.

## 8. Git and Task Completion

Keep research and implementation changes independently reviewable. Prefer focused branches and descriptive commits.

Before completing a task:

- Review changes against the authorized scope.
- Complete applicable verification.
- Reconcile unresolved questions and regression status in the applicable artifact. Update an active plan when its status or next action changes.
- Exclude unrelated changes and generated artifacts.

The completion report must identify changes, evidence, verification results, limitations, and the next logical action.

Another engineer or agent must be able to reproduce and continue the work without relying on undocumented conversation history.
