---
name: context-diet
description: >-
  Finds the plugins, skills, agents, hooks and MCP servers that load into
  every session but are rarely or never used, judged from real usage in past
  sessions, and removes the plugins, skill folders and user-level hooks the
  user picks, reversibly, with proof from a fresh session that they are gone.
  Use this skill whenever the user says "trim my context", "clean up my
  skills", "which skills do I never use", "my context window is bloated",
  "disable unused plugins", "what is eating my context", or "/context-diet" -
  even if they don't name the skill. Not for compacting one conversation, and
  not for editing a skill's own text (write-a-skill).
---

# Context Diet

Every enabled skill, agent, MCP server and session-start hook adds text to every session before any work starts. This skill measures that cost against what past sessions used, removes what the user picks, and checks in a fresh session that it is gone. Everything it removes can be restored.

Run the tool as `node "<base directory>/scripts/diet.mjs" <command>` (Node 20+, no packages), where the base directory is the one shown when this skill was loaded; quote the path. It reads `~/.claude/projects/` and keeps its state, `keep.json` included, in `~/.claude/context-diet/`; both move under `CLAUDE_CONFIG_DIR` when that is set. It writes nothing into a repo.

## Workflow

1. **Scan.** Run `scan` in the background or with a long timeout, since a large history can take several minutes, and wait for it before applying. Quote the `Coverage:` line. Exit code 2 means there is nothing it can judge (no sessions, or an unrecognized transcript format): write `Scan: not run (<the printed message>)` and stop. Read `references/transcript-format.md` only when it printed `FORMAT UNRECOGNIZED`.
2. **Show the report as printed**, with its thresholds, without adding, dropping or reordering rows. If "Removal candidates" says `none`, say so and finish; that is a valid outcome.
3. **Let the user choose the ids.** See [What counts as a pick](#what-counts-as-a-pick).
4. **Apply.** Run `apply --pick "<id,id,...>"` with the ids exactly as printed, from the directory the user works in, because listings differ by project. It uses the latest scan, so scan again if anything changed since. It takes a before-snapshot, makes each change, then starts a fresh session and prints a verdict. `apply` starts two short headless sessions and `verify` one; each sends one tiny request to the model.
5. **Report** with the slots below. If the verdict is `INCOMPLETE` and "Collateral loss" has a line marked `unstable, rerun`, run `verify "<manifest>"` once more first.
6. **Undo on request.** `restore <manifest>` puts everything back. `purge <manifest> --yes` permanently deletes quarantined folders and works only after a passing verify; run it only when the user asks for it by name.

## What counts as a pick

Removal needs ids from the user. A wish such as "disable unused plugins" gets the report and the question, not an `apply`. One shortcut exists: if the user's own words name the section "Removal candidates" (any letter case), as in "remove everything under Removal candidates", its rows are the pick. No other section name and no paraphrase ("unused", "stale", "dead") counts.

- **"Rarely used"** rows can be removed only when the user names their ids.
- **"Review by hand"** and **"Same skill under several names"** are information, not suggestions. Show the note and let the user decide.
- **"Protected"** and **"Guard hooks"** rows are never removed, even on request. Quote the printed reason: "`plugin:guard-p@market` is protected: plugin supplies a PreToolUse guard."
- **A plugin is the smallest unit** for what it supplies. Pick `plugin:<id>`; `apply` refuses its individual skills.

To protect something for good, the user adds it to `keep.json` in the state folder (see `assets/keep.example.json`).

## Reading the results

- **"Unused" needs the numbers:** `listed` at or above the printed threshold and `used` 0. Below the threshold, say "listed in 4 sessions and used in 0: too few to judge".
- **"MCP servers that did not connect" is history.** Check `last seen` before suggesting action; the server may already be fixed or disabled.
- **Only `Verdict: PASS` is done.** For anything else, quote the verdict and the restore command printed with it.
- **`unstable, rerun`** marks an MCP server outside the change that differed between the two sessions, since servers can start intermittently. It is neither damage nor a pass. Report both runs: "first verify INCOMPLETE (unstable mcp:x); rerun PASS". If it is still missing after the rerun, quote the line and call it unexplained.
- **`STILL PRESENT`:** quote the printed reason and stop. Don't guess a cause or suggest editing `settings.json` or a skill folder by hand; `apply` is what records the undo.
- **Savings:** report projected and measured separately, and never the projected figure as saved. The skill listing has a size cap, so freed space can go to the remaining skills and the measured number may barely move. Judge by the entries that are gone.

## When something fails

- `scan`, `verify` or `restore` error: change the one thing the message names and retry once, then stop and show the output.
- A failed or partial `apply`: don't retry. Quote the output and offer `restore <manifest>`.
- An unreadable `keep.json` or `settings.json`: show the message and stop. Don't repair, rewrite or delete either file, because `keep.json` holds the user's protections.

## Privacy

Transcripts are private: never open, quote or summarize one. The scan prints only counts, names, sizes, dates and hook command lines. The backups folder holds a copy of `settings.json`, which can contain secrets; tell the user it exists and don't paste from it.

## Report slots (all required)

After `apply`, the final message is this block filled from the printed output, with at most two sentences after it. Write `not run` in any slot whose output you did not see.

```
Coverage:    <the printed line>
Picked:      <ids>          Skipped: <id: reason, or none>
Verdict:     <PASS | FAIL | INCOMPLETE | NOT-OBSERVED>
Verified by: <per id: GONE / STILL PRESENT / NOT OBSERVED, from the fresh session>
Collateral:  <none | the lost entries | unstable, with the rerun result | not run>
Guards:      <still in place | what was lost>
Savings:     projected <n> tokens/session, measured <n | not run>
Restore:     <manifest path and the restore command>
Not run:     <anything skipped, or none>
```
