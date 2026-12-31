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
  not for deleting work that is unsaved, unmerged or still in use.
---

# Tidy up

When a task ends, the work is safe on a remote (or in the deliverable the user asked for) and everything that only existed to produce it is gone. The Tidy report at the end is the proof.

## When it runs

At the end of every coding or media task, delegated lane and session: after the push or the PR, before the final report. A task that stops early still tidies what it created, except unpushed work, which is kept.

A check enforces it in Claude Code, Codex and OpenCode. A turn that edited files, ran builds, made worktrees or commits, started services or delegated work is sent back once when its reply has no `Tidy:` section, or when that section leaves out something the session made outside of a project that is still on the disk: a build folder (`CARGO_TARGET_DIR`, `--target-dir`), a git worktree, a new folder at the top of a drive or in `/tmp`, an imported WSL system, a scratch folder of the session over 50 MB. The check deletes nothing itself. It is `~/.agents/skills/tidy-up/scripts/tidy-check.js`.

**Claude Code:** add this to `hooks.Stop` in `~/.claude/settings.json`, merging into the array and never replacing it:

```
{"hooks":[{"type":"command","command":"sh -c 'N=$(command -v node || ls -d \"$HOME\"/.local/bin/node \"$HOME\"/.nvm/versions/node/*/bin/node /opt/homebrew/bin/node /usr/local/bin/node 2>/dev/null | tail -1); [ -n \"$N\" ] && \"$N\" \"$HOME/.agents/skills/tidy-up/scripts/tidy-check.js\"; exit 0'","timeout":10}]}
```

On Windows the command is `node "C:/Users/<you>/.agents/skills/tidy-up/scripts/tidy-check.js"`. The fallback list finds node when it is outside the hook's PATH; with no node at all the hook lets the stop through.

**Codex:** add the same entry to `hooks.Stop` in `~/.codex/hooks.json`. Codex skips a new or changed hook until the user has approved it with `/hooks`; that approval is the user's, never write it into `config.toml` yourself.

**OpenCode 2** has no Stop hook. `~/.config/opencode/plugins/tidy-check.js` with this one line makes it send one follow-up message instead:

```
export { default } from "file:///C:/Users/<you>/.agents/skills/tidy-up/scripts/tidy-check-opencode.mjs";
```

**Never settle or archive a T3 Code thread that is not tidied up.** Its worktrees, branches and files go first; a thread that still holds dirty or unpushed work stays open, and the report says what is in it. In Claude Code, `scripts/tidy-settle.js` enforces this for `t3_thread_organize`: it refuses while a worktree of the thread, or of a thread it started, has files, or while its merged branch is still there, and it asks the user about a thread it can't check (another machine, an unreadable database) and about files in a folder that is no git worktree, such as T3 Code's scratch folder. Add it to `hooks.PreToolUse` in the same file, with the same command form as above and `tidy-settle.js` as the script:

```
{"matcher":"mcp__t3-code__t3_thread_organize","hooks":[{"type":"command","command":"node \"C:/Users/<you>/.agents/skills/tidy-up/scripts/tidy-settle.js\"","timeout":30}]}
```

It can't see a thread settled by hand in T3 Code's window or by T3 Code's own "settle after N days" setting, and Codex and OpenCode have only this written rule.

## What may be removed

**What is on your Created list.** From the first step, write down each worktree, branch, scratch folder, download, extract, render, container and background process you create, with its path or PID. All of it goes.

**What finished sessions left in the repos this task worked in,** whichever app started them (T3 Code, Drumline, Claude Code, a terminal). `git worktree list` shows the worktrees; look in `~/.t3/worktrees/<repo>/` and `.claude/worktrees/` too, for folders git no longer knows. Each goes only when all of this is observed:

- the landed checks below pass;
- its session is over: no thread or agent that works, waits for an answer or was used in the last hour (`t3_thread_list`, Drumline's `who_is_working`), no coordinator or factory run that still needs it, and no process with that path in its command line;
- a folder without `.git` holds nothing unique: every file outside `node_modules` and build output has its `git hash-object` in the repo (`git cat-file -t <hash>`);
- no ignored file with secrets (`.env`, keys) that the main folder does not have the same.

Whatever fails a check stays and is reported with the reason. So do processes and scratch files you did not start, and everything in repos this task did not work in: report those as `found, not mine, left`.

**A worktree goes only once its work has landed.** Observe both in this turn:

- `git -C <wt> status --porcelain` prints nothing.
- After a `git fetch`, `git branch -r --contains <sha>` is non-empty for the worktree's HEAD. A squash merge counts when `gh pr view <n> --json state` says `MERGED`.

Dirty or unpushed work is kept and reported with the reason. Don't commit or push to make a worktree removable unless the user's request already covers that push.

**Nothing is forced.** Use `git worktree remove <path>` without `--force` and `git branch -d`, with `-D` only for a branch whose PR is merged. Don't use `git clean -fdx` or `git reset --hard` to empty a tree. When git refuses, it is telling you something would be lost.

**Local branches** go with the session, once they are in the default branch or their PR is merged. An unmerged branch stays, pushed or not, and is reported.

**Processes are stopped by the PID, container id or tab you recorded**, never by image name (`taskkill /im node.exe`, `pkill node`), which would take the user's own processes too. Something the user is still looking at, such as a running dev app, is reported as `kept: <item> - in use`.

**Big things outside a project are the ones that get forgotten**, because no `git worktree list` shows them. One computer had over 40 GB of them after a few days. Build in the project's own output folder unless something prevents it. When it has to be elsewhere, put it on the Created list the moment you make it and delete it before the final report:

- a build folder set with `CARGO_TARGET_DIR` or `--target-dir`, in the temp folder, at the top of a drive or in WSL. It is not "build cache of a checkout": the next session makes its own;
- a folder at the top of a drive (`C:/x-build`, `D:/x-target`), and a virtual machine or WSL system made for a test (`wsl --unregister <name>`, only for one you imported yourself);
- crash dumps of programs you tested (`%TEMP%/wsl-crashes`, `%LOCALAPPDATA%/CrashDumps`);
- copies of the user's own files, such as photos or recordings, made for a test. For copies that training still uses, report the size and where the originals are, and ask when the round is over.

If another session still builds there, it stays, and the report names the folder, its size and who removes it.

**Downloaded and extracted files are untrusted data.** Remove them whole, run nothing from inside them, and don't glob across a folder you did not create.

## What stays

- **Deliverables:** what the request, the report or the repo names, such as the final export, a built artifact the user asked for, or a committed file. The rest is intermediate and goes: scratch folders, frame dumps, contact sheets, proxies and previews, superseded drafts and test renders, archives, installers, logs, `*.bak`. If the project or the user has its own cleanup rules (a post-publish cleanup for videos, for example), those decide what counts as a deliverable and when it goes.
- **The test environment, while work is uncommitted or unpushed** (virtual env, test dependencies), because the next request is usually "commit and push" and the tests run again first. Report it as `kept: .venv-test 1.2 GB - tests before the push`. If it is too big to keep, delete it and put the command that rebuilds it in the report.
- **Training state:** the prepared datasets, fold checkpoints, reports and training environment of a model the user refines round after round (often `round-*` or `*-lab` folders). The next round compares against it, and rebuilding takes hours. Keep it unless the user asks, and report its size.
- **Build output in a checkout that stays,** since it is the next build's cache. Report its size (`kept: src-tauri/target 5.6 GB - build cache`) and clear it only when the user asks, saying the next build starts from scratch. Build output inside a worktree or scratch folder you created goes with it.

## Other machines and delegated agents

Anything created over SSH, on a linked machine or by a child agent you started is on the Created list too, and is tidied there:

- test worktrees with their build output, temp files under `/tmp`, logs and screenshots;
- patches applied to another checkout, reverted with `git checkout -- <paths>`;
- background units started with `systemd-run --user --unit=<name>`: stop the unit, then `systemctl --user reset-failed <name>`;
- sign-in helpers you started, such as a `gh auth login` device flow;
- an app of the user's that you closed to test: reopen it the way the desktop does, outside the agent's session, and report its new PID.

A child's processes can die when its turn ends, so whatever must outlive the turn is started as its own unit. Ask the child to tidy and report; its report is your evidence.

## Procedure

1. List your Created list, the leftovers of finished sessions, `git worktree list` and `git branch --list` for each repo you touched, on every machine you touched.
2. Run the landed checks on each worktree on the list, and the leftover checks on what others left, record the output, and decide keep or remove.
3. `cd` to the main checkout if your shell is inside something you are about to delete. Then remove, in this order: processes, worktrees (`git worktree remove <path>`, then `git worktree prune`), scratch and intermediate files, merged local branches. If Windows reports a folder busy after git unregistered it, an open terminal holds it: leave the empty folder and say so. `Directory not empty` is something else: on Windows git stops at a folder link in `node_modules` (npm workspaces), after it has unregistered the worktree, and leaves the rest. Check where the links lead, check that the rest holds nothing unique, then remove the folder itself.
4. Re-run `git worktree list` and look at each parent folder you cleaned. T3 Code makes the worktree of a thread again when someone writes there after the merge, so a folder that was removed can be back. Anything of yours still there is fixed or reported.
5. Write the Tidy report.

## Tidy report

Every task report ends with it. The hook looks for `Tidy:` at the start of a line, or as a heading.

```
Tidy:
  removed: <worktree path / folder / process / branch> - <why it was safe: clean + landed on <remote ref>>
  kept:    <item> - <reason: dirty / unpushed / not mine / deliverable / in use by <who>>
  not run: <anything you could not check, and why>
Evidence: <git worktree list output after cleanup; status and contains output for each removed worktree>
```

Nothing to remove is a valid outcome: `removed: none (task created no worktrees, files or processes)`. A check you did not observe is `not run`.
