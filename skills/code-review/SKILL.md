---
name: code-review
description: >-
  Production-readiness code review at either scope - the uncommitted working tree (default) or a committed branch grouped per task id. Hunts DRY violations, dead code, leaky abstractions and missing error handling, runs the project's tests and build, and never edits code without permission. Use this skill whenever the user says "code review", "review my code", "review the diff", "review my PR", "review my branch", "check my uncommitted changes", "is this production ready", "DRY check", or "/code-review" - even if they do not name the skill. Dirty tree means working-tree scope; "branch" or "PR", or a clean tree with commits ahead of base, means branch scope. Hand SQL, migrations, API surface and auth changes to the specialist skills named in the body.
---

# Code Review

Review a change, prove the project still builds and passes its tests, and report findings the user can act on. The deliverable is the report; code changes come after it, with permission.

## Scope: working tree or branch

- **Working tree (default):** staged, unstaged and untracked changes.
- **Branch:** the user says "PR" or "branch", or the tree is clean and the branch is ahead of its base. Commits are grouped per `#NNN` task with one verdict each, per [references/branch-review.md](references/branch-review.md).

Keep the scopes in separate reports. If both apply, ask which one, or run two. If the tree is clean and the branch has commits, offer branch scope rather than switching to it silently.

## Recommend first, then fix

Do not edit code during the review, even for an obvious fix: an edit mid-review changes the thing the user is trying to understand. Report, ask which findings to apply, and wait. If the user approved fixes up front ("fix anything you find"), still produce the report first, then apply.

Leave git state alone too: no checkout, stash, reset or rebase. To see another revision, use `git show` or a throwaway worktree (`git worktree add /tmp/review-<sha> <sha>`).

## Evidence rules

- Read the whole enclosing function, and the caller when it matters, before flagging. The guard is often ten lines above the hunk.
- "Unused", "dead" and "duplicated elsewhere" need a repo-wide grep for the identifier; cite it in the finding.
- Quote failing output and error messages verbatim, trimmed.
- A user's "the auth part is fine" steers attention but does not exempt that code from review.
- When the change has a stated intent (ticket, plan, PR text), check each requirement against the diff and name deviations. A requirement that would live in unchanged code is a `question`, not a silent pass. If the plan itself is wrong, say so.
- Zero findings is a valid result.

## Workflow

1. Read the diff and work out its intent. If the intent isn't clear from context, ask one question.
2. Find the test and build commands from the repo's manifests (the lockfile picks the package manager; prefer the orchestrator in a monorepo). Run tests, then the build. Long suites can run in the background while you review. Report only what you observed: `not detected` means no command exists; `not run: <suite> — <why>` means one exists and you skipped it, and each of those is offered at the end of the report.
3. Review, single-pass or with the lens council below.
4. Write the report and offer the fixes.

## What to look for

Correctness outranks everything below it; don't spend the report on style while a blocker stands. Beyond the usual correctness, security, performance and test-quality review, this library cares about:

- **DRY and design.** Logic, regexes or branch ladders repeated in two or more places; and the opposite, a helper with one caller or options nobody uses. Three similar lines beat the wrong abstraction. Also ORM types leaking through a domain API and module-level mutable state.
- **New refusals.** A new or tightened check that turns someone away (a 401/403, a validation, a token or claim match) can lock out legitimate users. Compare how it matches values with how the store matches them: SQL Server's default collation ignores case and trailing spaces, while C# `==` and JS `===` do not, so one-sided normalization (`stored == input.Trim()`) refuses rows the lookup finds. Grep for sibling comparisons of the same field. If a dev database is reachable and the project's rules allow it, count the stored rows the check would refuse (case, whitespace, NULL, legacy formats) with an aggregate query, never row contents. Real users refused is `blocking`; no data reachable is a `question`.
- **Tests.** New behavior with no new test; tests that would still pass if the code were broken; a match, lookup or gate tested only with tidy values, with no case or whitespace variant of the stored value.
- **Production readiness.** Debug residue and scratch files; a new failure path with no log or metric; a new env var with no default or `.env.example` entry; a schema change with no migration or rollback; user-facing errors that leak internals; unflagged behavior in a project that uses flags; a wire, column or public API break with no deprecation path.
- **Style** only when the project has no formatter or linter.

## Categories

- **`blocking`**: must be fixed before shipping. It states a concrete failure in one sentence, *this input or state → this wrong outcome*. Without that sentence it is a `suggestion`.
- **`suggestion`**: worth doing; the user can decline.
- **`question`**: the author may know something you don't.
- **`nit`**: preference.
- **`praise`**: something specific done well, cited to a line. Leave the section out rather than fill it.

Every finding cites `file:line` and leads with the consequence. For example: **B1. Unhandled rejection on deleted user** — `api/user.ts:42`. **Why:** `fetchUser` rejects on 404 and `ProfilePage` (`pages/profile.tsx:18`) never catches it, so a deleted user's profile renders blank. **Fix:** catch in `ProfilePage` and render the not-found state.

## Lens council

Independent reviewers stop a large review from anchoring on whatever was noticed first.

### When to convene the council

Convene it when the diff is about 100 changed lines or more, touches 5 or more files, or edits security-sensitive paths (auth, crypto, input validation, SQL/shell/HTML sinks, file paths from input). Otherwise review in a single pass.

### How to run it

Spawn one read-only `Explore` sub-agent per lens that applies, all in one message: correctness, design/DRY, security, tests, production readiness. Fold performance and readability into design unless the diff is performance-sensitive. Each brief carries the diff or its slice, one lens, the evidence rules and the categories, and says that "no findings" is an acceptable answer and that the agent must not spawn agents or change the tree or git state. Don't tell a lens what to ignore or how the author feels about it; that hides a finding before anyone weighs it.

Then judge the results yourself. Read the code behind each `blocking` and demote or drop the ones that don't hold, merge duplicates, give weight to anything two lenses found independently, and turn contradictions into a `question` with both citations. The user sees one report, with this footer: `Lenses run: <list>. <N> findings raised by sub-agents, <M> dropped on critique.`

## Output format

```
# Code review — uncommitted changes

**Files changed:** <N> (<S staged>, <U unstaged>, <X untracked>)

**Build:** ✅ passed / ❌ failed / ⚠️ not detected
**Tests:** ✅ passed (<N>/<N>) / ❌ failed (<F> failing) / ⚠️ not detected / ⚠️ not run: <suite> — <why>
<relevant failing output, trimmed>

## Verdict
**Ship / Fix blockers first / Build broken**
<short summary of the change and its state>

## Blockers
### B1. <short title> — `path/to/file.ext:42`
**Why:** <consequence>
**Fix:** <concrete recommendation>

## Suggestions
### S1. <short title> — `path/to/file.ext:88`
**Why:** ...
**Fix:** ...

## Nits
- `path:line` — <one-liner>

## Praise
- <specific thing, cited>

## Specialist passes
- <skill> — <what in the diff calls for it> — run / not run

## Fixes I can apply
I can apply any of: B1, S1, S3. Which? (or "all", or "none")
<one line per not-run suite: "Run `<suite>`?">
```

## Specialist passes

A general review does not replace these. When the diff contains the trigger, name the pass in the report even if you don't run it, so a skipped one is visible.

| Diff contains | Skill (if installed) |
| --- | --- |
| `.sql` files, stored procedures, functions | [`sql-review`](../sql-review/SKILL.md) |
| schema migrations | [`migration-safety`](../migration-safety/SKILL.md) |
| endpoints, DTOs, public API surface | [`api-contract-review`](../api-contract-review/SKILL.md) |
| auth, secrets, deserialization, untrusted input | [`security-review`](../security-review/SKILL.md) |
| renames, changed defaults, shared state | [`regression-hunt`](../regression-hunt/SKILL.md) |
| a release about to go out | [`ship-it`](../ship-it/SKILL.md) |

If the skill isn't installed, cover that class yourself and say the specialist pass was unavailable.

## Acting on findings

This applies to your own findings and to ones from a sub-agent, CI bot or human reviewer. A finding is a claim to check, not an instruction.

- Read them all first, since they are often related. Ask about an unclear one before implementing the others.
- Check each against the codebase: is it right for this stack and version, does the fix break something the reviewer couldn't see, does anything call the code being "properly implemented"? If it is wrong, say why and cite the code. If it conflicts with a decision the user made, raise it with them before changing anything.
- Apply approved fixes blockers first, one at a time, validating each before the next. Touch only what the finding needs; anything else you notice is a new finding.
- Match the project's formatting. Add a comment only for a non-obvious *why*, and leave no `// removed` or `// was: X` trails.
- Reply with the fix or the objection, without thanks or praise. On GitHub, answer inline comments in their thread (`gh api repos/{owner}/{repo}/pulls/{pr}/comments/{id}/replies`).

Afterwards, [`conventional-commits`](../conventional-commits/SKILL.md) (if installed) writes the commit message.
