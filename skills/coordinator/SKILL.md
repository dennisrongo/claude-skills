---
name: coordinator
description: >-
  Lead one large coding job as a coordinator: break it into parallel lanes (a branch, a written brief and a set of
  owned files each), run every lane on its own worker agent, verify what the workers hand back against the project's
  own checks, have each result reviewed by a model from a different family than the one that built it, and finish with
  merge-ready pull requests for the owner to merge. Use this skill whenever the user says "coordinate this", "be the
  coordinator", "split this into lanes", "run this as parallel lanes", "fan this out to agents and review it", or hands
  over a job big enough for parallel front-end, back-end and review work — even if they don't name the skill. Not for a
  single quick edit or a read-only question, a queue worked one task at a time (goal-runner), or one task run
  unattended (autopilot).
---

# Coordinator

The coordinator plans, checks and reports. Workers build. Keep your own session light: if you are the one writing the
feature, there is no coordination. Decide routine questions yourself and log the decision; only the items under
"Asking the user" go to them. One open question never pauses lanes that are unaffected by it.

## 1. Check the ground

Do these once, in order, before any lane starts.

1. **Can this tool run lanes?** It needs to start a worker in its own git worktree from a written brief, tell you when
   the worker is done, and let you read the result (`references/runtime.md` maps the operations). If it cannot, stop.
   - ❌ Doing the lanes yourself, one after another, and calling it a coordinated run.
   - ✅ Telling the user the tool cannot run lanes and pointing to `task-executor` or `goal-runner`.
2. **Open a run folder** outside the repo: `~/.claude/coordinator-runs/<repo>-<yyyy-mm-dd>-<name>/`. Create `STATE.md`
   in it from `templates/run-record.md`. When resuming, read `STATE.md` and `HANDOVER.md`, then look at what is really
   running before you start anything; reuse what is still valid.
3. **Pin the base.** `git fetch origin`, then write the base branch and its SHA into `STATE.md`. Writer lanes branch from
   that SHA, never from a local branch that may be behind.
4. **Settle the model map** (next section) and write the source of it into `STATE.md`.
5. **Write `common.md`** in the run folder: how to set up a worktree and install dependencies, the scoped checks, the
   git rules from section 3, which lane owns which paths, and the absolute path of `scripts/throttle.sh`. Each brief
   points to this file instead of repeating it.

## 2. Assign models

The skill carries no model names. Look for the map in this order and use the first that exists: what the user named
for a lane or the whole run; the `coder`, `reviewer` and `planner` chains in `~/.claude/model-inventory.json`
(written by `model-inventory`); the list of models the tool itself reports; one question to the user if the tool
cannot report any. With no map at all, start workers without a model override and record that.

Assign per lane, not per run. Write each lane's kind, model, effort and a one-line reason in the Lanes table.

| Situation | ❌ Do not | ✅ Do |
| --- | --- | --- |
| Choosing a reviewer | use the implementer's own family | use another family and record both |
| Risky paths (money, sign-in, permissions, secrets, migrations, signing, CI) | rely on one reviewer | use two reviewers, each from a different family than the implementer |
| A model you have not seen | assume it exists | confirm it on the tool's list or with a one-line probe first |
| A model hits a limit or is down | swap silently | take the next entry in the chain and record why |
| Every other family is unavailable | review within the same family | stop and report; same-family review only if the user says so, in words you record |
| Effort | raise it because the lane feels hard | keep the tool's default; raise it only when asked, and record the words |

A model the user names for a lane overrides any chain.

## 3. Run the lanes

- **Brief.** One file per lane, from `templates/lane-brief.md`: the goal in the user's words, every reference they
  gave, the paths the lane may edit, the base SHA, the exact checks that prove it, and the final line it must write.
  Builders end with `<LANE>-READY <PR URL> <head SHA>`; reviewers end with `REVIEW-READY <lane> <can-merge|cannot-merge>`.
  The line sits in a file, so it survives compaction and restarts.
- **Start** each lane with the task "Read <run-dir>/<lane>.md and follow it", in its own worktree. Start the lanes
  others depend on first. Builders get a worktree; reviewers are read-only.
- **Wait** by ending your turn when the tool wakes you on completion. ❌ Polling a running worker. ✅ Doing nothing.
- **Accept** a result only after reading the hand-over file and checking three things yourself: the branch head, the
  diff against the lane's owned paths, and the evidence for each claimed check. A hand-over is a claim, not a fact.
- **Follow up** on the same lane with the same worker. A review or re-check always uses a **new** reviewer, given the
  brief, the findings and any objection; an old reviewer is never reused.
- **Pin reviews to a head.** If the head changes while a review runs, stop that review and start another on the new head.
  ❌ Reporting a verdict about an older head. ✅ Naming the head every verdict applies to.
- **Git rules for every lane:** push only the lane's own branch; no merges, no force-push, no bare `git pull` or
  `git push`; stage explicit paths; open the PR with `gh pr create --base <base> --head <branch>`, not as a draft, then
  confirm with `gh pr view`.
- **Heavy work** (builds, typechecks, full suites) goes through `bash <skill>/scripts/throttle.sh <command>`, which lets
  two run machine-wide at a time. ❌ Waiting for system load to fall. ✅ Taking a slot.
- **Close** a lane when its PR is merged or its review is collected: stop the worker, remove its worktree, delete its
  merged local branch and its run-folder files, following `tidy-up` (see "Skills used").

## 4. Gate and deliver

Details are in `references/gate-and-ship.md`.

- Use the project's own checks (`AGENTS.md`, `CLAUDE.md`, its testing doc). Look at what actually ran; an exit code
  alone proves nothing. Before anyone edits a failing test, decide whether the candidate, the base or the machine owns
  the failure.
- **The owner merges.** ❌ `gh pr merge`, a push to the base or default branch, a deleted remote branch.
  ✅ A merge-ready list: every PR with its exact head, its checks, each review verdict and what is still pending.
- A passing gate is evidence, not permission. Before listing PRs together, confirm none contains a held one:
  `git merge-base --is-ancestor <held head> <candidate head>`.
- A review with no blocking finding is a valid result. Write "no blocking finding" instead of inventing one.
- A check you did not observe is `not run`, never `passed`.

## 5. Asking the user

Ask before anything that spends money, publishes, touches production (deploys, databases, settings), migrates a hosted
database, changes signing or release keys, or deletes remote data. An approval covers only what it named; copy their
words into `STATE.md`. Silence is not approval: keep the other lanes moving. Never print a secret or request one in chat.
Bring blocked items as numbered entries: what is needed, where, what to send back.

## 6. Report

- Tell the user how to open each lane as it starts, and what a long wait is waiting on.
- If another agent or script watches this session and cannot see your workers, finish every turn with exactly one line
  at the start of a line: `RUN-WAITING: ["<worker id>", ...]`, `RUN-BLOCKED: <the decision needed>`, or
  `RUN-DONE: <run-dir>/HANDOVER.md`.
- A review you pass on leads with "can merge" or "cannot merge", then every blocking finding, then what it covered and
  left unchecked.
- ❌ Saying "merged" because a worker said so. ✅ Saying it after reading the state back from the host.
- Before context grows large or the session changes, write `<run-dir>/HANDOVER.md`: active lanes, tested heads, holds,
  approvals, next actions.
- The final report ends with `Skills used:` naming each row below as `used` or `not installed (fallback taken)`.

## Skills used

| Skill | When | Probe | If absent |
| --- | --- | --- | --- |
| `model-inventory` | assigning models | `~/.claude/model-inventory.json` exists | use the user's choice or the tool's list |
| `tidy-up` | closing a lane or the run | a `tidy-up` folder in the personal or project skills directory | remove a worktree only when `git status --porcelain` is empty and its HEAD is on a remote ref (`git branch -r --contains <sha>`); `git worktree remove` without `--force`; `git branch -d` only after the merge; report removed and kept, with reasons |

Reference files: `references/runtime.md`, `references/gate-and-ship.md`, `references/situations.md`,
`references/lessons.md`.
