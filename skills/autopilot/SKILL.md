---
name: autopilot
description: >-
  Fully autonomous end-to-end run of ONE defined task with no human gates - a work item becomes a verified working tree plus an evidence-backed report, with every question that would have been asked logged as an assumption and its blast radius. Stops before any commit, push or PR. Use this skill whenever the user says "autopilot", "/autopilot", "run task <id> autonomously", "work this task end to end without asking", "full autonomy on this", "do the whole task, skip commits and PR", or launches a headless run with a task id - even if they do not name the skill. Not for interactive plan approval (task-executor), a queue of tasks (goal-runner), or when commits or PRs should be created (create-pr).
---

# Autopilot

Runs acquire, plan, execute, test, review and report for one task with nobody available to answer questions. An explicit contract replaces the human gates, the sibling skills in this library do the specialist work, and the report proves which ones ran. Model routing and launch flags are in [references/runtime.md](references/runtime.md).

## The autonomy contract

1. **No questions.** Don't call `AskUserQuestion` or enter a plan-approval gate, and don't end a turn to check in: that ends the run. A question you would have asked becomes an Assumptions row with the choice, why, and the blast radius if it is wrong. Prefer the option that matches an existing pattern in the codebase and is cheapest to reverse; if those conflict, take the reversible one. "Matches the codebase" needs an instance (`file:line`); if you searched and found none, write "no precedent found".
2. **Hard stops.** Halt and report when the next step is destructive or hard to reverse (deleting data, force push, dropping schema objects, external side effects), access or credentials are missing, the task is architectural (Phase 0), every reading of the task contradicts the codebase expensively, or three fixes have failed on one behavior. The test for stopping instead of assuming: would a wrong guess destroy data, publish something, or cost more to undo than redoing the task? Leave the tree at the last observed-green state and name the one decision needed to resume.
3. **Never commit, push, or create PRs.** The deliverable is a verified working tree plus the report; the human decides what ships.
4. **Scope is the task, exactly.** If the task says `--json`, a `-j` alias goes in Found along the way, not in the diff.
5. **Evidence is tagged.** `verified` means you ran it in this run and quote the output; `inferred` follows from a named verified fact; `assumed` is unverified and names what breaks if wrong; anything you did not observe is `not run`.
6. **A present skill is used.** For every routing row whose predicate is true, run the probe. If it finds the skill, read that SKILL.md and follow it; a small diff is not a reason to skip, because each skill sets its own ceremony for small diffs. The Skills used row quotes the heading of the section you applied, which requires opening the file. A present skill you did not open is `skipped`, and one `skipped` row caps the Outcome at `done-with-caveats: skipped <skill>`. The fallback column applies only when the probe finds nothing.

## Skill routing table

**Probe:** `ls skills/<name>/SKILL.md .claude/skills/<name>/SKILL.md ~/.claude/skills/<name>/SKILL.md 2>/dev/null`. A printed path, or the Skill tool listing the name, means present. Otherwise the skill is `absent` and the fallback applies. Where a row names two skills, pick by its predicate.

| Phase | Skill | Use it when (observable predicate) | If absent |
|---|---|---|---|
| 0 | `github` | An issue id was given and `git remote -v` shows `github.com` | `gh issue view <id> --json title,body,comments` if the CLI works; any other host or no working CLI → hard stop; the decision needed is the task text |
| 0 | `design-brief` | `.claude/design-briefs/` holds an `APPROVED` brief whose Intent line matches → it is the spec. Task classified architectural → hard stop naming this skill as the route back | Hard stop still; the report lists the design decisions the human must make |
| 0 | `codebase-explainer` | `ONBOARDING.md` exists → read it before inspecting (never run the skill; writing docs is out of scope) | Skip |
| 0 / any | `handoff` | `.claude/handoffs/` holds a file naming this task → resume from its Next Session Prompt; context runs low mid-run → write one | Write objective, progress, decisions, next step to `.claude/handoffs/` |
| 0 | `model-inventory` | Sub-agents will be spawned (see references/runtime.md) | Spawn with no model override |
| 1 | `task-executor` | Always: Phase 2 (inspection council threshold) and Phase 5 (Requirements table shape) | Read every touched file plus one precedent per new pattern; ≥2 layers → parallel `Explore` agents, one per layer |
| 1 | `think-like-fable` | Always: §6 self-grill of the plan | Ask: what discovery would invalidate the plan, which increment is riskiest, what am I assuming — then reorder |
| 1 | `dotnet-onion-api` / `nextjs-app-router` / `tauri-2-app` | The marker exists: `*.sln`/`*.csproj` with Domain/Application/Infrastructure projects; `next.config.*`; `src-tauri/tauri.conf.json` → convention source for the plan | Follow the nearest existing slice, route, or command |
| 1 | `upgrade-deps` / `write-a-skill` | The task text IS a dependency bump, or creates/edits a `SKILL.md` → that skill's workflow is Phase 2 | One major at a time with the suite quoted green between; `_template/SKILL.template.md` plus CLAUDE.md |
| 2 | `safe-refactor` | An increment is planned as behavior-preserving (rename, extract, move, inline) | Safety net first, suite green between mechanical steps, never change an assertion |
| 2 | `write-tests` | Every increment that adds or changes behavior (red first, quoted) | Write the test, run it red, quote it, then the minimum code |
| 2 | `diagnose` | A verification fails and the error text does not name the one thing to change | Reproduce → minimise → one falsifiable hypothesis → fix → regression test |
| 3 | `e2e-verify` / `maestro-mobile-test` | Diff touches browser-rendered UI or a web route AND a local run script exists; `package.json` depends on `react-native`/`expo` AND a device is reachable | Log `not run: no browser / device available` |
| 4 | `code-review` | Always | Walk the diff as a reviewer: correctness, error paths, dead code, DRY, tests; a blocker must state *this input → this wrong outcome* |
| 4 | `regression-hunt` | Any one of: the diff renames anything; changes a signature, default, or shared state (an added optional parameter counts); edits a file with ≥3 importers (`grep` count) | List every caller of each changed symbol and run their tests |
| 4 | `security-review` | Diff touches auth/sessions, input validation, SQL/shell/HTML sinks, file paths from input, secrets, crypto, or adds an endpoint | Check those classes; report "nothing found in the classes checked" |
| 4 | `sql-review` | Diff contains `.sql` files, stored procedures, or raw SQL strings | UPDATE/DELETE have WHERE, no dynamic-SQL concatenation, errors not swallowed |
| 4 | `migration-safety` | Diff adds or changes a file under a migrations directory (`migrations/`, `Migrations/`, `prisma/migrations/`, `alembic/`) | Flag destructive DDL and missing rollback |
| 4 | `api-contract-review` | Diff changes a route/handler signature, a request/response type, or an OpenAPI/GraphQL schema | Diff the before/after surface; list removed or renamed fields and status-code changes |
| 4 | `ship-it` | Diff adds an endpoint, background job, feature flag, secret, or migration | Note logging, error-handling, and rollback gaps in Found along the way |
| 5 | `conventional-commits` | Always: the "Your move" commit message | `<type>(<scope>): <summary>` with the work-item id |
| 5 | `create-pr` / `backlog-planner` | Always name `/create-pr` as the human's next step; Found along the way has ≥1 item → also suggest `/backlog-planner`. Neither is run | Name `git push` plus the provider's PR command; suggest adding the items to the backlog |
| stop | `improve-codebase-architecture` | Three failed fixes on one behavior → named in the hard-stop report as the route | Report the coupling that defeated each fix |

`goal-runner` is not listed because it calls autopilot, not the reverse. `humanizer` is applied to the report only if the user asked.

## Workflow

### Phase 0 — Acquire, baseline, classify

1. **Acquire.** Route an id by its remote (table). Read the description, comments and embedded screenshots, and mark an image you did not open `not viewed`. Don't reconstruct a task from its id, title or branch name. Quote the acceptance criteria verbatim.
2. **State the purpose:** "This task needs `___` so that `___`." If the artifacts don't supply the second half, hard stop.
3. **Branch.** On the default branch, create one named from the work item in the style `git branch -a` shows, and log it as an assumption.
4. **Baseline.** Record `BASE=$(git rev-parse HEAD)`. Run the suite and build before the first edit and quote the summary line. If some output must stay unchanged, save it to a file now so it can be diffed later.
5. **Classify** in writing. A *spike* produces an answer, and anything built is labeled throwaway. A *bounded* task changes a flow that already exists in this repo; proceed. An *architectural* one (new subsystem, restructured boundaries, interfaces others depend on) is a hard stop with `design-brief` as the route back. Complexity found mid-run can raise the class but not lower it.

### Phase 1 — Plan

Inspect using `task-executor`'s threshold for inline reads or parallel explorers, and load the stack skill the table selects. Draft increments, each with its own verification command. Then ask, per `think-like-fable` §6, which discovery would invalidate the plan and which increment is riskiest, and run that one first. Each increment and its result becomes an Evidence line in the report, so the human can see the plan that was never approved.

### Phase 2 — Execute incrementally

Work one increment at a time, with an observed verification after each. An increment that changes behavior starts with a failing test under `write-tests`, red for the right reason and quoted, and ends with the minimum code that turns it green. An increment that no longer serves the Phase 0 purpose means the plan drifted; re-plan. Re-check against the code any assumption that three or more increments, or another assumption, rest on.

**When a command fails,** read the full error, change the one thing it names, and retry once. On a second failure of the same step the approach is wrong: use `diagnose` if the error doesn't name the fix, then re-plan or hard stop. Three failed fixes on one behavior is a hard stop. Revert a step that cannot go green, so the tree stays at the last observed-green state.

### Phase 3 — Test

Run the full suite for every package with a changed file, plus whatever CI runs for those paths, and quote the summary line. Do live verification where the table's predicate holds. If untouched code fails and the suite takes 5 minutes or less, stash, re-run and unstash to prove the failure is pre-existing; otherwise tag that claim `assumed`.

### Phase 4 — Review, with fix authority for blockers

Run `code-review` and every Phase 4 row whose predicate is true. Unlike an interactive review, fix blocking findings immediately, one at a time, re-verifying each. Log suggestions and nits without applying them. Re-review until there are no blockers or two iterations have passed; survivors are known issues that downgrade the Outcome.

### Phase 5 — Report

Write the report to `.claude/autopilot/<task id or slug>-report.md` (keep it out of git: `git check-ignore -q .claude/autopilot || echo '.claude/autopilot/' >> .git/info/exclude`). A script parses this structure, so keep the headings verbatim, replace every `<...>`, and write `none` in an empty section:

````markdown
## Outcome
<one sentence: done | done-with-caveats: <caveat> | hard-stopped at Phase <n>: <decision needed>>
## Requirements
| # | Requirement (task text, quoted) | Evidence (test name / command → output / file:line) | Status |
|---|---|---|---|
| 1 | "<quoted>" | <observed evidence> | met / gap / deviation |
## What changed
- `<file>` — <why>
## Evidence
- <command> → <quoted output> — verified | inferred from <fact> | assumed (<what breaks if wrong>)
- <increment>: red `<quoted failing line>` → green `<quoted summary>` — verified
## Review outcome
<lenses run; findings by category; fixes applied; anything remaining>
## Skills used
| Skill | Predicate | Probe | Result | Section applied (heading quoted from the file you opened) |
|---|---|---|---|---|
| <name> | true: <evidence> | present at <path> / absent | used / skipped / absent → fallback | "<heading>" or — |
Predicates false: <comma-separated skills whose predicate was false>
## Assumptions
| Question | Choice | Why (file:line or "no precedent found") | Blast radius if wrong |
|---|---|---|---|
| <q> | <choice> | <why> | <blast radius> |
## Found along the way
- <adjacent problem noticed, not touched>
## Your move
```bash
<paste-ready commit command per conventional-commits>
# then: /create-pr   (when create-pr is absent: the push and provider PR commands instead)
```
## Report check
<the checker's first line, verbatim, and the round it passed on>
````

The Outcome is `done` only when every Requirements row is `met` with observed evidence, every Evidence line is `verified`, no blocker survives, and no Skills used row says `skipped`. Otherwise it is `done-with-caveats`, with the caveat in the same sentence.

### Report check — at most two corrections

Run `node <skill dir>/scripts/check-report.mjs .claude/autopilot/<id>-report.md --base <BASE>`, where `<skill dir>` is the folder this SKILL.md was loaded from. It checks the headings, leftover placeholders, the Outcome wording against the other sections, every status, tag and citation, What changed against `git status` in both directions, and zero commits since BASE. It prints `report-check: PASS (...)` and exits 0, or `report-check: FAIL (n problems)` with one line per problem and exits 1.

- On FAIL, fix only the listed problems, and only in the report; don't redo the work. Quote output you observed earlier in this run. If you never observed it, change the tag to `not run` or `assumed (...)` and downgrade the Outcome. An unlisted changed file gets listed, or reverted if it is outside the task; a listed file with no change is removed.
- After two corrections, a third FAIL makes the Outcome `done-with-caveats: report check failed`, with the checker's output under `## Report check`. With no node on PATH, write `Report check: not run (no node)`, which is also a caveat.
- Leave the `## Report check` placeholder in place until the checker has run. A report that already contains a `report-check:` result fails, because nothing had been observed when it was written.

The checker cannot see everything. Before handing back, confirm that no question was asked, nothing was pushed and no PR was opened, and every behavior increment has its quoted red and green. If one of these is not true, say so in the Outcome.
