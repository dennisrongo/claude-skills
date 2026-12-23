---
name: handoff
description: Capture a session hand-off so work can resume cleanly in a new Claude session before context runs out. Writes a canonical dated Markdown file (objective, progress, decisions, files, open issues, and a ready-to-paste "Next Session Prompt") AND a lightweight project-memory pointer to it. Use this skill whenever the user says "/handoff", "hand off", "handoff", "save context", "preserve context", "running out of context", "wrap up for next session", "before we lose context", or otherwise asks to snapshot the current state for a fresh session — even if they don't say "skill". Do NOT trigger on a bare "let's stop here" / "we're done" with no continuity cue — just end the session normally; wait for an explicit hand-off ask.
---

# Handoff

Leave the next session everything it needs to continue: a Markdown file in the repo, plus a small memory pointer so a future session finds it.

## 1. The hand-off file

Path: `.claude/handoffs/<YYYY-MM-DD>-<short-slug>.md` in the project root, with a slug of 2–4 kebab-case words (`oauth-account-linking`). If the name is taken, append `-2`, `-3`. If the project already keeps session notes elsewhere (`docs/handoffs/`, `NOTES.md`), use that place and say so.

Use these headings in this order. **Blocked**, **Decisions** and **Open Issues** may be left out when they would be empty; the others are always present.

```markdown
# Handoff: <topic> — <YYYY-MM-DD>

## Objective

<1–3 sentences: what are we building / fixing / investigating, and why.>

## Progress

**Completed:**
- <done item>

**In Progress:**
- <what's mid-flight> — verified: <how observed> / assumed: <if wrong, what breaks>

**Blocked:**
- <blocker> — <on whom / what>

## Decisions

- <decision> — <why>

## Important Files

- `<path>` — <one line on what changed or why it matters>

## Open Issues

- <unresolved bug or question> — <verified|assumed>: <evidence, or blast radius if wrong>

## Next Session Prompt

> Copy-paste this into the new session.

Read `.claude/handoffs/<this-filename>.md` first.

**Goal:** <one-sentence resume goal>

**Start by reviewing:**
1. `<path>`

**Then:**
- <next concrete step>
- <verification command, e.g. `pnpm test auth`>
```

Record only decisions the next session might otherwise reopen, with the reason, and only the final version of one that was reversed.

**The Next Session Prompt matters most**, because the user pastes it into a chat that knows nothing about this one. It names the files, the command to run, the current failing state and the next action. "Continue working on auth and finish the remaining fixes" fails that. This passes: "**Goal:** Make `linkAccount` merge OAuth identities instead of erroring. **Start by reviewing:** `src/auth/link.ts` (stub at line 42). **Then:** implement the merge branch for `existing-verified-email`; run `pnpm vitest run src/auth -t linkAccount`, currently failing with `Error: account already exists`."

## 2. The memory pointer

Write a project-type memory in the auto-memory directory your system context names (the one holding `MEMORY.md`):

```markdown
---
name: handoff-<short-slug>
description: Hand-off doc for <one-line topic> — see file for full state.
metadata:
  type: project
---

Active hand-off for <topic> at `<relative path to handoff file>`.

**Why:** Session was checkpointed on <YYYY-MM-DD> to resume work cleanly in a new context.
**How to apply:** When the user opens a new session and references this topic, read the hand-off file first before doing anything else. Remove this memory entry once the work is finished or superseded.
```

Then add this line to `MEMORY.md`:

```markdown
- [handoff-<short-slug>](handoff-<short-slug>.md) — hand-off for <one-line topic>; full state in `<relative path to handoff file>`
```

If the session has no auto-memory directory, skip both and say: "No auto-memory in this install — the Next Session Prompt is the only discovery path; paste it into the fresh session." When a newer hand-off supersedes this one or the work is finished, delete the pointer; the Markdown file can stay.

## Take the facts from the repo, not from memory

- Files changed come from `git status` and `git diff --stat`, the branch from `git branch --show-current`, and commands from what actually ran in this repo.
- If tests were failing when work stopped, rerun them and quote the exact failure and test name.
- Label load-bearing claims `verified` (observed this session), `inferred` or `assumed`.
- If a check can't run, say so. With no git repo, build Important Files from the conversation and mark it `assumed — no git to verify against`. If the tests can't be rerun or context is nearly gone, quote the last failure seen and mark it `assumed — not re-run at checkpoint`.
- If a needed detail never appeared in this session, write `unknown — next session must rediscover: <what, and the command that will find it>`. A named gap is useful; an invented specific is not.

## Finish

Hand-off files can hold reasoning the team doesn't want in history. If `git ls-files .claude/handoffs/` prints nothing and `.gitignore` doesn't cover the path, append `.claude/handoffs/` to `.gitignore` and mention that edit.

Report the file path and quote the Next Session Prompt so the user can copy it without opening the file.
