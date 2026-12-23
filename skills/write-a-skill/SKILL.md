---
name: write-a-skill
description: >-
  Create a new Claude Code skill, or tighten an existing one - a concise `SKILL.md` with a trigger-rich description, placed in this library's `skills/`, a project's `.claude/skills/`, or the global `~/.claude/skills/`, with the README kept in step for library skills. Use this skill whenever the user says "create a skill", "write a skill", "new skill", "add a skill", "make a skill", "optimize my skills", "trim this skill", "/write-a-skill", or pastes a SKILL.md URL and asks for something similar - even if they don't explicitly say "skill author". Not for questions about how skills work.
---

# Write a Skill

A skill has two parts that do different jobs. The description decides whether the skill loads at all. The body tells a capable model what it could not have known or guessed, and nothing else.

## Where it goes

| Signal | Target |
| --- | --- |
| The current directory is this library (`bin/claude-skills.js` exists) | `skills/<name>/SKILL.md` |
| Another project, and the user says "project skill" or "for this repo" | `./.claude/skills/<name>/SKILL.md` |
| "global", "every project", "all my sessions" | `~/.claude/skills/<name>/SKILL.md` |
| Unclear | Ask once |

## Workflow

1. **Check that a skill is the right tool.** A one-off doesn't need one. A project convention belongs in `CLAUDE.md`, and a constraint that a linter, hook or script can enforce belongs there. Restate in one sentence what the skill is for and the phrases that trigger it, and ask about whatever is missing: trigger phrases the user really says, inputs, outputs, and what must not happen. Don't invent triggers the user didn't confirm.
2. **See the failure first, if the skill exists to change a behavior.** Give the scenario to a fresh sub-agent without the skill and note what goes wrong. The skill addresses that. If nothing goes wrong, tell the user, because there is nothing to fix. When tightening an existing skill, this step tells you which of its rules still earn their place.
3. **Name it** in kebab-case, 2–4 words: a verb form when it does something (`write-a-skill`), a noun form when it defines something (`conventional-commits`). If the name is taken in the target directory, ask whether to overwrite, rename or extend.
4. **Draft the body** as described below, starting in this library from `_template/SKILL.template.md`. When adapting someone else's skill, take the ideas and write it fresh.
5. **Write the description last.**
6. **Remove anything sensitive before saving** (see below).
7. **Verify.** Run the scenario from step 2 in a fresh sub-agent with the skill loaded, on the model it will be used with, and record what changed. For a reference skill, check that a fresh agent finds the right entry. For a skill that runs tools, do one real run. Report anything you didn't observe as `not run`.
8. **In this library, update the docs in the same change:** the README skills table row (alphabetical), and whatever `CLAUDE.md` says about conventions, commands or file locations that changed. Then run `npm test`.
9. **Report** the path, the description verbatim, what verification showed, and for a library skill the install command, `npx --yes github:dennisrongo/claude-skills install <name>`.

## The description

It is the only part Claude reads when choosing a skill, and the usual failure is that the skill doesn't load when it should.

- **First sentence:** what the skill produces and its scope, not how it works. A description that lists the steps invites the model to follow the summary and skip the body.
  - ❌ `Executes plans - dispatches a sub-agent per task with a code review between tasks.`
  - ✅ `Executes a written implementation plan task by task.`
- **Then the triggers:** `Use this skill whenever the user says "…", "…", "…" - even if they don't name the skill.` Give at least three, and include symptoms ("flaky", "is this a breaking change") as well as commands.
- **Then non-triggers,** naming the neighboring skill, if one could be confused with it.
- Third person, at most 1024 characters. Use a folded block scalar (`>-`) when it wraps, and make `name:` equal the directory name.

## The body

Current models follow instructions closely and already know how to code, review, test and write. For each line, ask whether the model would get this wrong without it. If not, delete it.

**Keep** what only the author knows: exact commands, flags and paths; output templates and status words; thresholds; house conventions that differ from the default; approval gates; traps with a non-obvious cause; what to do when a dependency is missing.

**Leave out:**

- A "When to use" section. The body loads only after the skill has triggered, so triggers belong in the description.
- Explanations of common knowledge, motivation, and the history of how a rule came about.
- Walk-through examples of ordinary behavior, and anti-pattern lists that repeat the rules in the negative. Use an example when a format or distinction is hard to state, and keep it to one.
- Capitals and stacked "never" and "always". State a rule once, in a normal voice, with its reason; the reason is what lets the model handle a case you didn't foresee.
- Instructions to think harder, restate the goal, double-check, or write out reasoning. Ask for the evidence you need in the output instead.
- Fixed word limits and compressed, article-free phrasing.
- Model names, versions and dates that go stale. Resolve them at run time.

**Match the detail to the risk.** Give exact commands and order where a slip is expensive or the sequence is fragile (migrations, releases, deletion). Where several approaches work, state the goal and the constraints and leave the method open.

**Choose a form that fits the problem:**

| Problem | Form |
| --- | --- |
| A required element goes missing from the output | A slot in the output template |
| The output has the wrong shape | A description of what the output is, part by part |
| Behavior depends on a condition | A condition on something observable ("if `X.md` exists, …") |
| The same code is rewritten on every run | A script in `scripts/` |
| An action needs the user's consent | One gate that says what to ask and what counts as a yes |

**Keep reports honest.** State each of these once, where it applies: the evidence a claim needs (a `file:line`, a quoted summary line), that zero findings is a valid result, and that a check nobody observed is `not run`.

**Size.** Around 150 lines is plenty for most skills. Move long tables and material needed only sometimes to `references/`, linked from `SKILL.md` with a note on when to read each file. Put executables in `scripts/` and refer to them by path.

**Other skills.** A library skill refers only to skills in this library, as "if installed", with a fallback that works without them. If it depends on several, list them in a routing table with a predicate, a probe and the fallback, and give the report a "Skills used" slot.

## Sensitive data

A skill drafted from real work picks up the details around it, and git history keeps what a later edit removes. Before saving, check for each of these: credentials, tokens and connection strings; personal data, including names, emails, usernames and paths that carry them; hostnames, IP ranges, and database, service or repo names; organization and client names; ticket numbers; and record or customer IDs.

Use placeholders (`<org>`, `<repo>`, `example.invalid`, `203.0.113.x`, `~/projects/<name>`), and invent examples rather than redacting real ones, since a redacted case still shows its shape. The skill should read as if anyone could have written it.

## Tightening an existing skill

Read the whole skill and the files that quote it (scripts, tests, other skills, `README.md`, `CLAUDE.md`) before cutting. Section names, status words and output lines that a script parses or another file cites are contracts: keep them, or change every side together. Cut by the test above, then compare with the original to confirm that every gate, threshold, command and template survived or was dropped on purpose. Tell the user about any change in behavior, not only the smaller size.
