# Release packet — <release name>

Needs the owner's yes for exactly this change. Nothing here has run against production. Follow this release's own reviewed
runbook (<path>); fill the sequence from it, not from another release.

## Facts (FILLED means sourced, not approved)
- PRs at exact heads; SQL file SHA-256; the build or deployment they bind to.
- The gate run and report; each review's model, verdict, round and the head it covered.
- Production baseline, read-only: <history, main SHA, sizes> at <time>.

## Compatibility
- The old app against the prepared database: <how it was proved>. Mixed versions during rollout: <how proved>.
- Every writer and recovery path (workers, cron, webhooks, the updater, other hosts) and who owns it.

## Sequence: stage → stop if → readback
1. <stage> → <condition> → <what proves it>

## Rollback
- A recovery artifact for each stage, proved compatible with the state after that stage.
- The stage after which rollback is unsafe; from there, only forward fixes.
- On an ambiguous failure, read the real schema and history before any retry.

## Not in this release (each needs its own yes)
- <later stages, live mode, settings>

Status words: FILLED, PLANNED (future check, owner, evidence path), UNRESOLVED (a named owner must supply it). None of
them is permission.
