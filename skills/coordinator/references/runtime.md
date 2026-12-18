# Mapping lanes onto your tool

The coordinator needs six operations. Before the first lane, find what your tool offers for each and write the answer
in `STATE.md`.

| Operation | Requirement | Things that can provide it |
| --- | --- | --- |
| Start | a worker that reads a brief, works in its own worktree and runs on a model you choose | a subagent call with worktree isolation; a child thread; a CLI agent launched in a `git worktree add` checkout |
| Learn it finished | no polling | the tool wakes your session when the worker ends; a file the worker writes last |
| Read the result | the worker's output plus the hand-over file named in the brief | the worker's final message; the file in the run folder |
| Follow up | more instructions to the same worker | a message to an addressable worker |
| Stop | end a worker that cannot continue | the tool's cancel call; never kill processes by image name |
| Close | remove what the worker left | `git worktree remove` (no `--force`), `git branch -d` after the merge |

A tool that cannot pick a model per worker cannot satisfy section 2 of `SKILL.md`. Record that and do what the user says
instead.

## Worktree notes

- A worker's worktree starts at the commit its parent session is on, without uncommitted edits. When a lane needs the
  pinned base instead, its first step is `git fetch origin && git switch -c <lane-branch> <base-sha>`.
- A fresh worktree has no installed dependencies, so each lane installs its own.
  ❌ Symlinking `node_modules` from the main checkout. ✅ A real install in the worktree.
- On Windows, git fails on paths over 260 characters unless `core.longpaths` is true.

## Unknowns to check on your tool

- Whether several workers started in one turn run in parallel or one after another.
- How many concurrent lanes it tolerates (nothing here is verified above about ten).
- Whether a long-running worker survives context compaction.
- Which usage quota worker sessions draw from.

## When something watches from outside

Some tools show a parent session as idle while its workers run. An outside watcher then concludes the run is over. If
anything watches, end each turn with the `RUN-WAITING` line from `SKILL.md`, naming the running workers.
