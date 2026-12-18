# Why the rules exist

Each entry is a failure mode and the rule that answers it.

**Authority**
- A passing gate was treated as permission to push. → A pass is evidence only; the owner merges.
- A UI branch quietly contained its back-end branch. → Check `git merge-base --is-ancestor` before grouping PRs.
- One run's approvals were copied into standing rules. → Approvals live in the run record with their scope.
- PRs opened without `--base` landed on the default branch. → Always pass `--base` and `--head`, then read the PR back.

**Checks**
- A gate missed the callers of shared code. → Run the callers' tests.
- A full suite ran for a tiny change. → Scoped checks per PR, the full suite daily.
- The base was already red. → Reproduce on the exact base before blaming the candidate.
- A test filter matched nothing and exited 0. → Read what executed.
- Stale generated types made fake type errors. → Clear generated output before trusting a red check.
- Load made short timeouts flaky. → Rerun alone twice; one isolated failure is real.

**Machines**
- Too many heavy builds at once swamped the machine. → Two slots through `throttle.sh`.
- A lane waited hours for load to drop. → Slots, not load thresholds.
- A symlinked `node_modules` broke a build. → One real install per worktree.
- A stale local branch hid newer upstream work. → Branch from a fetched, recorded SHA.
- A folder-wide `git add` committed stray files. → Stage explicit paths.

**Watching lanes**
- A sentence containing "ready" counted as completion. → One completion line at the start of a line, spelled as the brief says.
- A worker started from a command line ran at a lower effort than intended. → Start workers through the call that takes model options, then read back which model ran.
- A parent session looked idle while its worker ran. → Name running workers on a `RUN-WAITING` line.

**Working with the user**
- A day was lost to questions nobody needed to ask. → Decide routine choices and log them.
- References the user gave went unused. → They go into the brief; the hand-over says where each was used.
- A placeholder number reached a draft. → Figures come from the source module, never from memory.
- Two reviewers on different models each caught a serious defect the other missed. → Two cross-family reviewers on risky changes.
