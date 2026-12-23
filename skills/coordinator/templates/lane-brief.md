# Lane: <name> — <model>, <effort>

First read <run-dir>/common.md. You run unattended: do not ask questions. Decide and note the assumption in your
hand-over, or stop and say what you need.

## Goal
<one paragraph, quoting the user where they set the target>

## References from the user
- <link or saved file>: <what they said about it> — say in the hand-over where you used it.

## Boundaries
- You may edit: <paths>. You must not touch: <other lanes' paths>, production settings, hosted databases, signing or
  release files, account settings.
- Base: <sha>. Run `git fetch origin`. If `<branch>` exists at `<sha>`, switch to it; if it does not exist,
  `git switch -c <branch> <sha>`; if it exists at another commit, stop and report. Then install dependencies (through
  `bash <throttle.sh path>` when the install builds anything).
- Never merge, except the base into `<branch>` when the coordinator asks. Push only `<branch>`. No force-push, no bare
  `git pull` or `git push`. Commits follow the project's convention.

## Finished when
- <exact scoped checks>, each reported with its command, exit status and counts. For UI work, screenshots at <widths> in
  every theme.
- Figures shown to users come from the module that defines them, never from memory or a placeholder.

## Delivery: builders
1. `git push -u origin <branch>`.
2. `gh pr create --base <base> --head <branch> --title "<title>" --body-file <file>` (not a draft), then
   `gh pr view --json baseRefName,headRefName,isDraft` to confirm.
3. Write <run-dir>/handover-<name>.md: what changed, checks with commands and real results, evidence paths, open
   questions, and everything left unverified (missing inputs, unavailable tools, skipped checks).
4. Make the last line of your reply, at the start of a line: `<NAME>-READY <PR URL> <head SHA>`.

## Delivery: reviewers (instead of the above)
- Read-only: no branch, commit, push or install. Read the pinned head with `git show <sha>:<path>` and
  `git diff <base>..<sha>`.
- What blocks: <paste the "What blocks a review" rule from gate-and-ship.md> plus the checks the project requires.
- Write <run-dir>/review-<name>.md in this order: can merge / cannot merge; each blocking finding with `file:line` (or
  "no blocking finding"); the scope reviewed (heads, paths, checks run); what you left unchecked; other findings under
  "Later", most serious first.
- Make the last line of your reply, at the start of a line: `REVIEW-READY <name> <can-merge|cannot-merge>`.
