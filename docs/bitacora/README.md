# Ferreth — Bitácora

*A compiler grows. The swamp remembers.*

Start here when returning to Ferreth after a break.

The bitácora is our working memory. One file per working day (`YYYY-MM-DD.md`), no mandatory cadence. Whether we return tomorrow or in three weeks, the latest entry should be enough to resume.

**Agent:** follow `AGENTS.md`. Use this README as the template, not previous entries.

## The rules of the swamp

- **Self-contained.** Carry forward the context, unfinished work and agreed plans needed to resume.
- **Memory, not backlog.** Research belongs in `docs/research/`, architectural contracts in `docs/adr/`, and operational procedures in `docs/runbooks/`. Reference rather than duplicate formal artifacts.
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
