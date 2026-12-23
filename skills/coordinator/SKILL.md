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

The coordinator plans, checks and reports; workers build. Keep your own session free for that, and don't write the
feature yourself. Decide routine questions and log the decision; only the items in section 5 go to the user. An open
question pauses only the lanes it affects.

## 1. Check the ground

Do these once, in order, before any lane starts.

1. **Can this tool run lanes?** It needs to start a worker in its own git worktree from a written brief, tell you when
   the worker is done, and let you read the result (`references/runtime.md` maps the operations). If it cannot, tell the
   user so and point to `task-executor` or `goal-runner`. Doing the lanes yourself one after another is not a coordinated
   run.
2. **Open a run folder** outside the repo: `~/.claude/coordinator-runs/<repo>-<yyyy-mm-dd>-<name>/`. Create `STATE.md`
   in it from `templates/run-record.md`. When resuming, read `STATE.md` and `HANDOVER.md`, then look at what is really
   running before you start anything, and reuse what is still valid.
3. **Pin the base.** `git fetch origin`, then write the base branch and its SHA into `STATE.md`. Writer lanes branch from
   that SHA, because a local branch may be behind.
4. **Settle the model map** (section 2) and write its source into `STATE.md`.
5. **Write `common.md`** in the run folder: worktree setup and dependency install, the scoped checks, the git rules from
   section 3, which lane owns which paths, and the absolute path of `scripts/throttle.sh`. Each brief points to this file
   instead of repeating it.

## 2. Assign models

The skill carries no model names. Use the first map that exists: what the user named for a lane or the whole run; the
`coder`, `reviewer` and `planner` chains in `~/.claude/model-inventory.json` (written by `model-inventory`); the list of
models the tool reports; one question to the user if the tool reports none. With no map at all, start workers without a
model override and record that. A model the user names for a lane overrides any chain.

Assign per lane, and write each lane's kind, model, effort and a one-line reason in the Lanes table.

- **Reviewers come from a different model family than the implementer,** because a family tends to miss its own mistakes.
  Record both.
- **Risky paths get two reviewers:** money, sign-in, permissions, secrets, migrations, signing and CI. Each comes from a
  different family than the implementer.
- **Confirm a model you have not used** on the tool's list or with a one-line probe before relying on it.
- **When a model hits a limit or is down,** take the next entry in the chain and record why.
- **If every other family is unavailable,** stop and report. Review within the same family only if the user says so, and
  record their words.
- **Keep the tool's default effort.** Raise it only when the user asks, and record their words.

## 3. Run the lanes

- **Brief.** Write one file per lane from `templates/lane-brief.md`: the goal in the user's words, every reference they
  gave, the paths the lane may edit, the base SHA, the exact checks that prove it, and the final line it must write.
  Builders end with `<LANE>-READY <PR URL> <head SHA>`; reviewers end with `REVIEW-READY <lane> <can-merge|cannot-merge>`.
  Match that line only at the start of a line, since a sentence containing "ready" is not completion.
- **Start** each lane with the task "Read <run-dir>/<lane>.md and follow it". Builders get their own worktree; reviewers
  are read-only. Start the lanes others depend on first. Use the call that takes model options, then read back which
  model and effort the worker is running with.
- **Wait** by ending your turn when the tool wakes you on completion. Don't poll a running worker.
- **Accept** a result after reading the hand-over file and checking three things yourself: the branch head, the diff
  against the lane's owned paths, and the evidence for each claimed check.
- **Follow up** on a lane with the same worker. A review or re-check always goes to a new reviewer, given the brief, the
  findings and any objection.
- **Pin reviews to a head,** and name that head with every verdict. If the head changes while a review runs, stop the
  review and start another on the new head.
- **Git rules for every lane:** push only the lane's own branch; no merges, no force-push, no bare `git pull` or
  `git push`; stage explicit paths; open the PR with `gh pr create --base <base> --head <branch>`, not as a draft, then
  confirm with `gh pr view`. The one merge allowed is the base into the lane's own branch, when you ask for it.
- **Heavy work** (builds, typechecks, full suites) goes through `bash <skill>/scripts/throttle.sh <command>`, which lets
  two run machine-wide at a time. Take a slot instead of waiting for system load to fall.
- **Close** a lane when its PR is merged or its review is collected: stop the worker, remove its worktree, delete its
  merged local branch and its run-folder files, following `tidy-up` (see "Skills used").

## 4. Gate and deliver

Details are in `references/gate-and-ship.md`.

- Use the project's own checks (`AGENTS.md`, `CLAUDE.md`, its testing doc) and look at what actually ran, not only the
  exit code. A check you did not observe is `not run`, never `passed`.
- Before anyone edits a failing test, decide whether the candidate, the base or the machine owns the failure.
- **The owner merges.** Never run `gh pr merge`, push to the base or default branch, or delete a remote branch; a passing
  gate is evidence, not permission. Deliver a merge-ready list instead: every PR with its exact head, its checks, each
  review verdict and what is still pending.
- Before listing PRs together, confirm none contains a held one:
  `git merge-base --is-ancestor <held head> <candidate head>`.
- "No blocking finding" is a valid review result.

## 5. Asking the user

Ask before anything that spends money, publishes, touches production (deploys, databases, settings), migrates a hosted
database, changes signing or release keys, or deletes remote data. An approval covers only what it named and only this
run; copy the user's words into `STATE.md`. Silence is not approval, so keep the other lanes moving. Never print a secret
or request one in chat. Bring blocked items as numbered entries: what is needed, where, and what to send back.

## 6. Report

- Tell the user how to open each lane as it starts, and what a long wait is waiting on.
- If another agent or script watches this session and cannot see your workers, finish every turn with exactly one line
  at the start of a line: `RUN-WAITING: ["<worker id>", ...]`, `RUN-BLOCKED: <the decision needed>`, or
  `RUN-DONE: <run-dir>/HANDOVER.md`.
- A review you pass on leads with "can merge" or "cannot merge", then every blocking finding, then what it covered and
  left unchecked.
- Say "merged" only after reading the state back from the host.
- Before context grows large or the session changes, write `<run-dir>/HANDOVER.md`: active lanes, tested heads, holds,
  approvals, next actions.
- The final report ends with `Skills used:` naming each row below as `used` or `not installed (fallback taken)`.

## Skills used

| Skill | When | Probe | If absent |
| --- | --- | --- | --- |
| `model-inventory` | assigning models | `~/.claude/model-inventory.json` exists | use the user's choice or the tool's list |
| `tidy-up` | closing a lane or the run | a `tidy-up` folder in the personal or project skills directory | remove a worktree only when `git status --porcelain` is empty and its HEAD is on a remote ref (`git branch -r --contains <sha>`); `git worktree remove` without `--force`; `git branch -d` only after the merge; report removed and kept, with reasons |

Reference files: `references/runtime.md`, `references/gate-and-ship.md`, and `references/situations.md` for first moves
when something unexpected happens.
