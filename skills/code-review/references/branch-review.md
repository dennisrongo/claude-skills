# Branch scope — committed work, grouped per `#NNN` task

What changes when `code-review` runs on a committed branch instead of the working tree. The evidence rules, categories, lens council and recommend-first rule in [SKILL.md](../SKILL.md) still apply.

The base below is `develop`; substitute the branch this one forked from. A branch usually carries one `#NNN` task, sometimes several.

## Workflow

1. `git fetch origin develop` so the baseline is current. Don't pull or check out the base. With no `origin` remote, use local `develop` and note it in the report.
2. List the commits and their messages: `git log origin/develop..HEAD --format="%H%n%B%n---"`.
3. Group them by the `#NNN` tokens in subjects and bodies. A commit that names several tasks belongs to each: review it once and note it in both verdicts. A commit with none goes in an `unscoped` bucket, which is still reviewed, with the missing reference flagged.
4. Work out each task's intent from its commit messages. If it is unclear, ask before reviewing.
5. Get each task's diff with `git show <sha>` per commit, or `git diff <first>^..<last>` when the commits are contiguous. Keep tasks separate rather than reviewing one combined diff.
6. Review each task, deciding single-pass or lens council per task. Council sub-agents see only that task's diff and intent.
7. Look for what each task's diff is missing, such as tests for new behavior or a migration for a schema change.

Run the tests and build once, on the branch head.

## A finding belongs to the task that introduced it

Pre-existing code that is only visible in the diff context is out of scope unless the task made it worse, for example by adding a second caller to an unsafe function. Mention a pre-existing issue in one line outside the verdict ("pre-existing, not introduced by #123"), and don't block the task for it.

## Output format

Each task gets its own verdict, so it can be approved or blocked independently.

```
**Build:** / **Tests:** <as in the SKILL.md report>

## #123 — <inferred or stated task intent>

Commits:
- <sha> <subject>

Verdict: Approve / Approve with suggestions / Request changes / Comment

Strengths:
- ...

Blockers:
- ...

Suggestions:
- ...

---

## unscoped — commits without a #NNN reference

(same structure; flag the missing task reference as a blocker or nit per project convention)
```

Close with the specialist passes and the offer to fix from the SKILL.md report, and a one-line roll-up: `Overall: 2 approve, 1 request changes, 1 unscoped`.
