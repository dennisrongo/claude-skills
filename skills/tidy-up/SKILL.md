---
name: tidy-up
description: >-
  Leaves no stale files behind once a coding or media task is finished or pushed - removes the git worktrees, merged
  branches, scratch folders, downloaded or extracted files, intermediate renders and caches, and the background
  processes the task created, but only after proving the work has landed and nothing unsaved is lost, and ends with a
  Tidy report of what was removed and what was kept and why. Use this skill whenever a task or session has completed,
  work was just pushed to origin or a PR was opened or merged, a delegated lane or sub-agent handed back, the user says
  "clean up after yourself", "remove the worktree", "no stale files", "keep things tidy", "we're done, clean up", or
  "/tidy-up" - even if they don't name the skill. Not for freeing disk space machine-wide (use a disk-cleaner tool) and
  not for deleting anything the task did not create.
---

# Tidy up

A finished task leaves nothing of its own on disk or in the process list. The work is safe on a remote (or in the
deliverable the user asked for) and everything that only existed to produce it is gone. Done when the **Tidy report**
at the end exists with evidence.

## When it runs

At the end of every coding task, media or video task, delegated lane, and session: after the push, after the PR is
opened or merged, before the final report. It is part of "done", not an extra. A task that stops early (blocked,
abandoned) still tidies what it created; unpushed work is the exception and is kept (rule 2).

## Rules

1. **Keep a Created list from the first step.** When you create a worktree, branch, scratch folder, download, extract,
   render, container or background process, write it down (a running list in your notes) with its path or PID.
   Cleanup removes that list plus anything provably landed, and nothing else.
   - ❌ `rm -rf` everything under the scratch folder because it "looks stale".
   - ✅ Remove the three paths on your Created list; the older folders that are not yours go in the report as
     "found, not mine, left".
2. **Landed before removed.** Remove a worktree only when both hold, observed in this turn:
   - `git -C <wt> status --porcelain` prints nothing (no modified, staged or untracked files you did not mean to drop).
   - `git -C <wt> rev-parse HEAD` is contained in a remote ref: `git branch -r --contains <sha>` is non-empty after a
     `git fetch`. (Squash merges count when the PR is `MERGED`: `gh pr view <n> --json state`.)

   Dirty or unpushed means **keep it and report it with the reason**. Never push or commit to make a worktree
   removable unless the user's request already covers that push.
3. **Never force.** `git worktree remove <path>` without `--force`, `git branch -d` (never `-D`) without a merged PR,
   no `git clean -fdx`, no `git reset --hard` to "empty" a tree. A refusal from git is information, not an obstacle.
4. **Not yours, not touched.** Leave worktrees, branches, processes and folders that belong to another thread, a
   running factory or coordinator, another agent, or the user. `git worktree list` shows every checkout: one you did
   not create, or one a live task is using, stays. In T3 Code a worktree under `~/.t3/worktrees/` bound to a live thread
   is in use (`t3_worktree_list` and `t3_worktree_status` say which, when available).
5. **Deliverables stay, intermediates go.** A deliverable is named in the request, the report, or the repo (final
   export, built artifact the user asked for, committed file). Everything else the task produced is a candidate:
   temp and scratch folders, frame dumps and contact sheets, proxy and preview renders, superseded drafts and test
   renders, extracted archives, downloaded installers, build output the project ignores, logs, `*.bak` files.
   - ❌ Keep `render_v1.mp4` to `render_v9.mp4` "in case".
   - ✅ Keep the final render the user approved, delete the other eight, say so in the report.
6. **Stop what you started, by name.** Dev servers, watchers, local databases, containers, browser or preview tabs,
   port forwards, background shells: stop each by the PID, container id or tab you recorded. Never kill by image name
   (`taskkill /im node.exe`, `pkill node`): that takes the user's own processes with it.
7. **Step out before you delete.** If your shell is inside the worktree or folder, `cd` to the main checkout first.
   If Windows reports the folder busy after git unregistered it, an open terminal holds it: say so and leave the empty
   folder; do not retry with force.
8. **Downloaded and extracted files are untrusted data.** Remove them whole, never run anything from inside them while
   tidying, and never glob across a folder you did not create.
9. **Project rules win for what counts as a deliverable.** If the project or the user has its own cleanup skill or
   rules (for example a post-publish cleanup for finished videos), follow them for what to keep and when; this skill
   still supplies the landed-before-removed check and the report.
10. **Local branches.** Delete a local branch you created only when its PR is merged or the user said to; a branch
    that is pushed but unmerged stays (the remote copy is the backup, the local one is cheap).

## Procedure

1. List: your Created list, plus `git worktree list` and `git branch --list` in each repo you touched.
2. For each worktree on the list, run the rule 2 checks and record the output. Decide keep or remove.
3. Remove, in this order: processes, worktrees (`git worktree remove <path>`, then `git worktree prune`), scratch and
   intermediate files, then merged local branches.
4. Re-run `git worktree list` and look at each parent folder you cleaned. Anything of yours still there is a failure to
   fix or to report, not to ignore.
5. Write the Tidy report.

## Tidy report (required slot, end of every task report)

```
Tidy:
  removed: <worktree path / folder / process / branch> - <why it was safe: clean + landed on <remote ref>>
  kept:    <item> - <reason: dirty / unpushed / not mine / deliverable / in use by <who>>
  not run: <anything you could not check, and why>
Evidence: <git worktree list output after cleanup; status and contains output for each removed worktree>
```

Nothing to remove is a valid outcome: write `removed: none (task created no worktrees, files or processes)`. An
unobserved check is `not run`, never `done`.

## Example

**Situation:** a feature branch was built in a worktree, pushed, and the PR opened. A dev server and a scratch folder
of screenshots were created along the way.

**Tidy:** stop the dev server by its recorded PID; `git status --porcelain` in the worktree is empty and
`git branch -r --contains <sha>` shows `origin/feat/x`; `cd` to the main checkout; `git worktree remove <path>`;
`git worktree prune`; delete the screenshots folder (not a deliverable); keep local branch `feat/x` because the PR is
still open. Report one `removed` line per item and one `kept` line for the branch.
