# Adding your own skills

[Back to the README](../README.md)

Repo conventions for anyone (human or agent) editing skills here live in [`CLAUDE.md`](../CLAUDE.md): skills reference only other skills in this library, descriptions say *what* not *how* and stay under 1024 characters, bodies carry only what a capable model could not know or would get wrong, and a change is verified by a baseline-versus-skill run on a real task.

This library ships with a [`write-a-skill`](../skills/write-a-skill/SKILL.md) skill that scaffolds new ones for you — that's the intended path. Don't hand-edit `SKILL.md` from scratch; the skill knows the structure, writes a trigger-rich description (the part Claude reads to decide whether to load the skill), and updates the README table for you.

Install it once, globally, from npm — no clone needed to use it:

```bash
npx @dennisrongo/skills install write-a-skill
```

From there:

- **For a project skill or a global skill on your machine** — `cd` to the project (or anywhere), open Claude Code, and say `/write-a-skill`. It asks for what it is missing, picks the right location (`./.claude/skills/` for a project skill, `~/.claude/skills/` for a global one), and drops the new `SKILL.md`. Done.
- **To contribute a skill back to this library** — you do need a working tree to commit. Clone the repo, `cd` in, open Claude Code, and say `/write-a-skill`. It detects the library repo, writes to `skills/<name>/SKILL.md`, and adds the row to the table in the README. Commit and push to `main`; on any machine `npx --yes github:dennisrongo/claude-skills install <your-skill-name>` picks it up.

## The directory shape

The library lives in [`skills/`](../skills). Each skill is a directory containing a `SKILL.md` with YAML frontmatter.

```
_template/
└── SKILL.template.md       # starting point — outside skills/ so it is never published or installed
skills/
├── conventional-commits/
│   └── SKILL.md
└── my-new-skill/
    ├── SKILL.md
    ├── references/         # optional supporting files
    └── scripts/            # optional executable helpers
```

## If you'd rather do it by hand

Copy `_template/SKILL.template.md` to `skills/<your-skill-name>/SKILL.md`, edit it, and add a row to the skills table in the README. Minimum viable file:

```markdown
---
name: my-skill-name
description: >-
  What it produces, in one sentence. Use this skill whenever the user says "[phrase]", "[phrase]", "[phrase]" -
  even if they don't name the skill.
---

# My Skill Name

What Claude could not know without this file: commands, conventions, formats, gates.
```

The `description` is the single highest-leverage field — it's the only thing Claude reads when deciding whether to consult the skill. Be explicit about trigger conditions; under-triggering is the more common failure mode. (This is the part [`write-a-skill`](../skills/write-a-skill/SKILL.md) is opinionated about — using it will save you from the rookie mistake of writing "Helps with X.")

## Checking a skill change with a T3 Code workflow (optional)

[`tools/t3/skill-eval.mjs`](../tools/t3/skill-eval.mjs) runs the baseline-versus-skill check from [`CLAUDE.md`](../CLAUDE.md) as a durable T3 Code workflow: it runs `npm test`, plans one task twice on the model you choose (once with the skill text before your edit, once after, each in its own worktree), has a blind judge say which output shows the difference you meant to cause (its quotes are checked word for word, with one re-judge), and asks you to accept or reject. It is not part of any skill and not published to npm; skills never depend on it. Setup and usage are in [`tools/t3/README.md`](../tools/t3/README.md).

> Tip: `npx` caches the package per version spec. If you push an update to `main` and the next `npx github:dennisrongo/claude-skills ...` call doesn't seem to pick it up, run `npx --yes ...` to force a refresh, or clear the cache with `npx clear-npx-cache`.
