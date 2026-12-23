---
name: task-executor
description: >-
    Disciplined, legible, resumable execution of a single already-defined task — one task,
    one plan the user approves before any code is written, every change validated. Use this
    skill whenever the user says "/task-executor", "task-executor", "Work on task: <description>",
    "execute this task", "implement this ticket", "work this item", or hands you one concrete,
    already-specified task — even if they don't name the skill. Not for a greenfield idea with a
    fuzzy spec (design-brief), something broken (diagnose), or a one-line fix, rename or doc edit.
---

# Task Executor

Executes one already-defined task: inspect, get a plan approved, then change and validate one step at a time. Every message carries the same status block, so the user or a later session can see the state at a glance.

If the spec turns out to be fuzzy, stop and ask the user to clarify it.

## Status block

Open every turn of this skill, from the first response to the final report, with these seven sections in this order and with exactly these headers. An empty section says `_(none yet)_`.

```markdown
## Goal
<one short paragraph — the task in the user's terms, restated>

## Current understanding
<what is now known about the task, the code, the constraints — updated each turn>

## Files to inspect
- path/to/file1.ext — why
- path/to/file2.ext — why

## Plan
1. Step
2. Step
3. Step

## Progress
- [x] <step> — `<command>` → `<observed output>`   (no automated signal: `- [x] <step> — no automated signal: <what you observed>`)
- [ ] Pending step
- [ ] Pending step

## Risks
- Risk or open question
- Risk or open question

## Assumptions
- Assumption being relied on that has NOT been confirmed by code or the user
- Assumption being relied on that has NOT been confirmed by code or the user
```

- **Goal** stays the same from turn to turn. If the user redirects the task, update it and note the redirect in `Current understanding`.
- **Files to inspect** is a live list. When a file has been read, move it to `Current understanding` with the one takeaway that affects the plan. Add files you discover mid-task here too.
- **Progress** never loses a step silently. A dropped step is struck through and explained. In a long session, collapse old completed steps into a one-line summary; the final turn lists every step.
- **Assumptions** holds everything you inferred. When the code or the user confirms one, move it to `Current understanding`; when one proves false, say what changed.

**Resuming in a fresh session.** The last block, or a `.claude/handoffs/` file from the `handoff` skill, describes a tree you haven't seen. Reconcile `git status` and `git diff --stat` with `Progress`, re-run the last ticked step's validation and quote it. Un-tick anything you cannot re-observe, then continue from the first unticked step.

**Git posture.** The user owns the history and the working tree, so git is read-only apart from the branch created in Phase 3: no `stash`, `checkout`, `reset`, `rebase`, `commit` or `push`. To see another revision, use `git show <ref>:<path>`.

## Model routing

Understanding, the plan, the plan gate, every validation and every ruling stay on the session model, which this skill cannot change. Two kinds of work can go to a sub-agent on another model: reading (the Phase 2 council, role `scout`) and coding one approved plan step (Phase 4, role `coder`, or `coder_high_risk` when the step touches auth, money, deletion, migrations or concurrency).

Resolve each role once per task and state the result in the first `Current understanding`, for example `Routing: scout → sonnet (inventory), coder → opus (user), plan/validate → session`:

1. **The user's words** ("use opus for coding") outrank everything. Pass only bare aliases (`haiku` / `sonnet` / `opus` / `fable`) as the Agent tool's `model`.
2. **The inventory,** `~/.claude/model-inventory.json`, if it parses, `probed` is `true`, and `generated_at` is under 7 days old. Take the role chain's first entry not marked `unavailable`, `blocked-by-auth` or `quota-exhausted`. If it is stale or missing and the `model-inventory` skill is installed, run that once before the first spawn, never mid-execution.
3. **No override.** Otherwise spawn without `model`. Routing never blocks a task.

If a spawn is rejected over its model, use the next chain entry, then no override, and log it in `Risks`.

## Phases

### Phase 1 — Understand

If `.claude/design-briefs/` holds an `APPROVED` brief whose Intent line matches this task, that brief is the spec: its Decisions, Interfaces and Constraints go into `Current understanding` verbatim, and its Intent line becomes `Goal`.

Capture what done looks like, the constraints that were stated, and anything the user said not to do. Ambiguities go in `Risks`. If one blocks the design, ask one question with `AskUserQuestion`; if you have more than two, ask the user to tighten the spec instead.

Classify the task in `Current understanding`, so the user can override it:

- **Spike:** a feasibility question. The output is an answer, and anything built is throwaway. Keeping the code is a new task.
- **Bounded:** a change to a flow that already exists in this repo. If there is no existing flow to change, it is not bounded, however familiar the kind of app is.
- **Architectural:** a new subsystem, moved component boundaries, or interfaces others depend on. Stop and get the design agreed first, with `design-brief` if installed, otherwise in a short conversation covering the goal, constraints, boundaries and interfaces. Come back with the approved design as the spec.

Hidden complexity found later upgrades the classification: stop, say so in `Risks`, and re-plan or route out. Nothing downgrades mid-task.

### Phase 2 — Inspect

1. **Find the project's commands.** Read `CLAUDE.md`, `AGENTS.md`, `CONTRIBUTING.md`, `.editorconfig` and the `scripts` block or its equivalent, and record the test, build, lint and format commands. A guessed command is an assumption.
2. **Baseline the suite before touching anything.** Record `BASE=$(git rev-parse HEAD)` and quote the test command's summary line. Existing failures belong to the baseline; later gates mean "no new failures". If there is no runnable suite, say so, and name an observable signal for each step instead.
3. **Capture what must not change.** If some output or behavior has to stay the same, run it now and save it outside the tree (`node bin/cli.js list > /tmp/list.before.txt`), so Phase 5 can `diff` against it. The unmodified tree exists only now.
4. **Read the relevant code** until you know the existing pattern for each layer the task touches, the wiring points (DI, routes, exports, schema), and the sibling test file that new tests belong in.
5. **Check library APIs.** If the plan depends on a third-party symbol and the version is pinned in this repo, look up the docs for that version (`context7` if available) before planning.

Read inline when the set is up to about 5 files or stays in one layer. Convene an **inspection council** when it spans two or more layers and the reading would crowd out the context needed for execution: 2–4 non-overlapping slices (for example controller, service, persistence, tests), one `Explore` sub-agent each, all spawned in a single message with the `scout` model. Each brief carries the `Goal` paragraph, its one slice, and what to report: the existing pattern, wiring points, the sibling test file, forbidden-pattern signals, a `file:line` for every claim, and an explicit "no pattern found" where that is the case. Scouts report findings, not plans. Merge the results into one picture in `Current understanding`; anything with no pattern to follow goes to `Assumptions`.

### Phase 3 — Plan (gate on approval)

Write numbered steps, each one logical change with its validation given as the exact command or observable check:

`3. Add --json to OPTIONS in bin/cli.js and branch in the list case → validate: node bin/cli.js list --json | node -e "JSON.parse(require('fs').readFileSync(0,'utf8'))" exits 0.`

- New or changed behavior starts with its test. The failing test (red for the right reason) and the minimum that turns it green are separate steps, each before the next behavior begins. If the tests ended up clustered at the end, reorder before presenting. A step that can't have a test names its observable signal.
- If the current branch is the default branch, propose a branch name and create it as step 0, unless the user explicitly agrees to work on the default branch.
- Settle open questions that would change the design before presenting.

Enter Plan Mode (`EnterPlanMode`), present the plan with the status block, call `ExitPlanMode` and wait. If Plan Mode is unavailable, end the turn with "Reply **approved** to start, or tell me what to change." Write no files until the user approves. Silence, or "looks reasonable" with a question attached, is not approval: answer, revise, and present again.

### Phase 4 — Execute incrementally

Work one step at a time, and update `Progress` as each step lands.

1. **Make the smallest change that completes the step.** Improvements you notice go to `Risks`, not into the diff. Anything the task did not ask for, or done differently than it said, is recorded in `Risks` when you make it: `Deviation: <what> — <why> — <how to revert>`, so the user can veto it early.
2. **Validate right away** with the step's own command.
3. **Tick the box with what you observed this turn:** the command and its output, each in backticks (`` `dotnet test` → `Passed! 42 passed, 0 failed` ``). If there is no automated signal, say so in the form the template shows. Something you did not run cannot be ticked.

**Delegating a step.** Give a step to a fresh `general-purpose` coder sub-agent when the user asked for a model split, or when it touches 3+ files or a risky path (auth, money, deletion, migration, concurrency). Otherwise write it inline. The brief contains:

- the plan step verbatim with its validation, and the `Goal` paragraph;
- the `file:line` findings for the files involved and the pattern to follow;
- the rules: follow the cited pattern or state "no precedent — chose X because cheapest to reverse"; test first where a seam exists, quoting the red; on a command failure read the full error, change one thing, retry once, then stop and report; stay inside this step and list adjacent problems separately; don't commit, branch, edit other steps' files or spawn sub-agents;
- the report format: files changed, commands with quoted output, verified vs. assumed, found along the way, and one status of `DONE` / `DONE_WITH_CONCERNS` / `NEEDS_CONTEXT` / `BLOCKED`.

The report is testimony, so run the step's validation yourself before ticking it. For `DONE_WITH_CONCERNS`, settle the concerns first. For `NEEDS_CONTEXT`, supply it and re-dispatch. Treat `BLOCKED` as a failed step.

**When a command or validation fails:**

- Read the full error, change the one thing it names, and retry once. After a second failure on the same step, stop, put the verbatim error in `Risks`, and tell the user. If it needs real debugging, suggest pausing for `diagnose`.
- When you stop, revert that step's edits (`git diff -- <files>` shows them), so the tree is back at its last observed-green state.
- Three failed fixes on the same behavior means the approach is wrong. Name what the plan assumed that the code contradicts, then re-plan or route out.

### Phase 5 — Final validation and report

1. **Re-run the full validation** (tests, build, acceptance criteria, and the `diff` against any captured output). An earlier green run proves an earlier tree.
2. **Review the whole diff.** If 3+ files changed or a risky path was touched, run `code-review` if installed; otherwise review it yourself for debug residue, dead code, magic values and untested error paths. If you renamed something, changed a default or signature, or touched shared state, run `regression-hunt` if installed. Fix blockers, log suggestions in `Risks`, and record a skipped review as a `Deviation:`.
3. **Write the final turn:** the status block with every step ticked, `Assumptions` empty or each remaining item justified as out of scope, and an eighth section that appears only here:

   ```markdown
   ## Requirements
   | # | Requirement (task text, quoted) | Evidence (test name / command → output / file:line) | Status |
   |---|---|---|---|
   | 1 | "print one warning line per such skill to STDERR" | cli.test.js `list warns on stderr…` → pass | met |
   | 2 | "stdout must stay byte-for-byte unchanged" | diff /tmp/list.before.txt <(node bin/cli.js list) → empty | met |
   | 3 | … | no test covers this; verified manually only | gap |
   ```

   Give one row per requirement in the task text. `met` needs observed evidence in the cell; anything else is `gap` or `deviation`, the latter matching a `Deviation:` line in `Risks`. Close with a short paragraph: every changed file by path, what to run, and what was deliberately not done.
4. **Check the turn before sending it — at most two corrections.** Write it to `.claude/task-executor/<task slug>-final.md`, keeping the folder out of git (`git check-ignore -q .claude/task-executor || echo '.claude/task-executor/' >> .git/info/exclude`), and run `node <skill dir>/scripts/check-final.mjs .claude/task-executor/<task slug>-final.md --base <BASE>`, where `<skill dir>` is the folder this SKILL.md was loaded from. It checks the headers, leftover template text, the evidence on every step and `met` row, open assumptions, that every changed file is named, and that nothing was committed since `BASE`.
   - On `report-check: FAIL`, fix only the listed problems. Output you did not observe is re-run now or the row becomes `gap`; it is never written from memory. A changed file the task never asked for is reverted, or named as a `Deviation:`.
   - After a third FAIL, send the turn with the checker's output under `Risks`.
   - On PASS, add the checker's first line as the turn's last line. Adding it earlier fails the check, because the result has not been observed yet.
