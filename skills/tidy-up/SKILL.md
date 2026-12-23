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
opened or merged, before the final report. It is part of "done", not an extra. A Stop hook enforces it
(`scripts/tidy-check.js`, run from `~/.agents/skills/tidy-up/scripts/` on every machine): a turn that edited files, ran builds, made worktrees or commits, started
services, or delegated work, and whose reply has no `Tidy:` section, is sent back once to tidy and report. Work that
must stay up for the user (a dev app to look at) is reported as `kept: <item> - in use`, not removed. Install it on a
machine by adding to `hooks.Stop` in `~/.claude/settings.json` (merge, never replace the array):
`{"hooks":[{"type":"command","command":"sh -c 'N=$(command -v node || ls -d \"$HOME\"/.local/bin/node \"$HOME\"/.nvm/versions/node/*/bin/node /opt/homebrew/bin/node /usr/local/bin/node 2>/dev/null | tail -1); [ -n \"$N\" ] && \"$N\" \"$HOME/.agents/skills/tidy-up/scripts/tidy-check.js\"; exit 0'","timeout":10}]}`
(Windows: `node "C:/Users/<you>/.agents/skills/tidy-up/scripts/tidy-check.js"`). It fails open: no node, no hook. The fallback list covers node outside a hook's PATH (`~/.local/bin` on menace-linux,
nvm on the Mac, Homebrew).

A task that stops early (blocked, abandoned) still tidies what it created; unpushed work is the exception and is kept (rule 2).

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
   running coordinator, another agent, or the user. `git worktree list` shows every checkout: one you did
   not create, or one a live task is using, stays. A worktree bound to a live agent thread or session is in use (the
   tool's own worktree or thread list says which, when it has one).
5. **Deliverables stay, intermediates go.** A deliverable is named in the request, the report, or the repo (final
   export, built artifact the user asked for, committed file). Everything else the task produced is a candidate:
   temp and scratch folders, frame dumps and contact sheets, proxy and preview renders, superseded drafts and test
   renders, extracted archives, downloaded installers, build output the project ignores, logs, `*.bak` files.
   - ❌ Keep `render_v1.mp4` to `render_v9.mp4` "in case".
   - ✅ Keep the final render the user approved, delete the other eight, say so in the report.

   Exception: while the work is uncommitted or unpushed, the environment its tests need (virtual env, test
   dependencies) stays, because the next request is usually "commit and push" and the tests run again before that.
   Too big to keep: delete it and put the command that rebuilds it in the report.
   - ❌ Delete the virtual env with the scratch folder, then find at push time that the tests cannot run.
   - ✅ `kept: .venv-test 1.2 GB - tests before the push`, removed after the push.

   Training state is resume state, not scratch: the prepared datasets, fold checkpoints, reports and training env of a
   model the user keeps refining round after round (PhotoCull's retouch, look and cull networks, any `round-*` or
   `*-lab` folder) stay, like a video's `edit/` folder, unless the user asks to remove them. Report their size.
   - ❌ Delete the 84 GB training folder and its venv at the end of a round: the next round cannot compare against
     the last and has to rebuild everything for hours (photocull, 2026-12-22).
   - ✅ `kept: D:\PhotoCull-Training\round-2026-12-23 61 GB - training state for the next round`.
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
11. **Other machines and delegated agents count.** Anything created over SSH, on a linked machine (T3 environment
    link) or by a child agent you started goes on the Created list too, and is tidied there: test worktrees and their
    build output, patches applied to another checkout (revert them: `git checkout -- <paths>`), temp files under
    `/tmp`, logs and screenshots, background units (`systemd-run --user --unit=<name>`: stop it, then
    `systemctl --user reset-failed <name>`), sign-in helpers you started (`gh auth login` device flows), and the
    user's own app if you closed it to test (reopen it the way the desktop does, outside the agent's session, and
    report its new PID). A child's processes can die when its turn ends, so anything that must outlive the turn
    was started as its own unit, and the child's last turn reports what it left. Ask the child to tidy and report;
    its report is your evidence.
12. **Build output: throwaway goes, persistent stays (Dennis, 2026-12-19).** Build output inside a worktree or scratch
    folder you created goes with it (`target/`, `node_modules/`, `dist/`; it can be 10 GB per Rust worktree). In a
    checkout that stays (the main repo, a machine's test checkout) build output is the next build's cache: keep it
    and put its size in the Tidy report (`kept: src-tauri/target 5.6 GB - build cache`). Clear it (`cargo clean`,
    delete `dist/`) only when the user asks, and say the next build starts from scratch.

## Procedure

1. List: your Created list, plus `git worktree list` and `git branch --list` in each repo you touched, on every
   machine you touched (rule 11).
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
