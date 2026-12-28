# Ferreth — Bitácora

*A compiler grows. The swamp remembers.*

Start here when returning to Ferreth after a break.

The bitácora is our working memory. One file per working day (`YYYY/MM-DD.md` under `docs/bitacora/`), no mandatory cadence. Related entries and translations retain their filename suffixes, for example `YYYY/MM-DD-checkpoint-en.md`. Whether we return tomorrow or in three weeks, the latest entry should be enough to resume.

**Agent:** follow `AGENTS.md`. Use this README as the template, not previous entries.

## Entries

- [2026-12-27](2026/12-27.md)
- [2026-12-26](2026/12-26.md)
- [2026-12-22](2026/12-22.md)
- [2026-12-20](2026/12-20.md)
- [2026-12-19](2026/12-19.md)
- [2026-12-18](2026/12-18.md) · Checkpoint: [English](2026/12-18-checkpoint-en.md) · [Español](2026/12-18-checkpoint-es.md)
- [2026-12-17](2026/12-17.md)
- [2026-12-16](2026/12-16.md)
- [2026-12-15](2026/12-15.md)
- [2026-12-10](2026/12-10.md)
- [2026-12-09](2026/12-09.md)
- [2026-12-08](2026/12-08.md)
- [2026-12-07](2026/12-07.md)
- [2026-12-02](2026/12-02.md)
- [2026-12-01](2026/12-01.md)
- [2026-11-29](2026/11-29.md)
- [2026-11-27](2026/11-27.md)
- [2026-11-26](2026/11-26.md)
- [2026-11-23](2026/11-23.md)
- [2026-11-20](2026/11-20.md)
- [2026-11-18](2026/11-18.md)

## The rules of the swamp

- **Self-contained.** Carry forward the context, unfinished work and agreed plans needed to resume.
- **Memory, not backlog.** Internal investigations belong in `docs/research/`, external literature and tool notes in `docs/references/`, architectural contracts in `docs/adr/`, and operational procedures in `docs/runbooks/`. Reference rather than duplicate formal artifacts.
- **Evidence matters.** Distinguish verified observations, hypotheses and untested claims.
- **Human at the helm.** Bitácora entries are not specifications, accepted ADRs or authorization to implement. Respect pending human checkpoints.
- **Don't lose things.** Flag stale or superseded work before dropping it.
- **Keep it light.** Aim for 80 lines before the annex. Self-contained beats DRY.
- **History stays.** Don't rewrite yesterday's understanding with today's knowledge.

## Returning to the swamp

1. Read this README and the latest dated entry.
2. Check the recorded repository state against reality.
3. Summarize where we are, what's unresolved and what comes next.
4. Identify the first concrete action and any pending human review.

Reading is not permission to implement.

## Leaving the swamp

1. Create or update today's entry, preserving earlier work from the same day.
2. Reconcile previous open work with the session's outcomes.
3. Preserve unfinished plans, decisions, evidence and lessons.
4. Record the actual repository state and last observed test results.
5. Write the coffee section last, but keep it at the top.

Closing a session is not an invitation to start another experiment.

## Template

```markdown
# Bitácora — YYYY-MM-DD

Current objective:
Previous entry:

## ☕ First thing after coffee

- <Concrete first action: command, file, test or review>

## Today in brief

- <Outcomes, not activities>

## On top of mind

- <Open work, context, state and next step>
- <Agreed plans and pending human checkpoints>

## Active experiment

- Hypothesis:
- Evidence:
- Success / failure criteria:
- Next step:

## Open questions

## Decisions

## Learned today

## End-of-session state

- Branch / HEAD:
- Worktree:
- Last observed tests and tested revision:
- Pending integration:
- Active constraints:

## Annex

### A.1 <Title>

<Commands, outputs, code, research, long notes>
```

Keep the header, coffee, brief, open work and repository state. Other sections are optional.

English by default. Spanish, jokes and ferretero nonsense welcome. The annex has no size limit.

## The test

A fresh agent, with no conversation history, reads this README and the latest entry.

Can we resume without rediscovering what we already knew?

If yes, the bitácora works.

Back to the swamp.
