---
name: conventional-commits
description: >-
  Writes git commit messages following the Conventional Commits specification, with the type taken from the staged diff and the ticket carried as a `Refs:` footer when the branch name has one. Use this skill whenever the user says "write a commit message", "help me commit", "commit this", or runs `git commit` — even if they don't explicitly say "conventional commits". Not for repos whose CLAUDE.md, CONTRIBUTING.md or commit template defines a different commit format, or where an organisation commit skill is installed: that convention wins over this skill. Not for PR descriptions, release notes, or changelog entries — write those directly.
---

# Conventional Commits

Write a commit message in [Conventional Commits](https://www.conventionalcommits.org/) form from the staged diff, present it, and stop.

## Check for a house format first

If an organisation commit skill is installed, or the repo's CLAUDE.md, CONTRIBUTING.md or commit template defines a format, use that instead. Otherwise look for commit-lint tooling (`.commitlintrc*`, `commitlint.config.*`, `semantic-release` in `package.json`, a `.husky/commit-msg` hook) and conform to its allowed types, scopes and header length, so the repo's own hooks accept the commit.

## Permission

Run `git add`, `git commit`, `git commit --amend` or `git push` only when the user explicitly asked for it in this session. When asked to commit, commit exactly what is already staged: don't stage more files, and don't amend an existing commit to insert the message.

## Format

```
<type>[(<scope>)][!]: <description>

[optional body]

[optional footer(s)]
```

Types: `feat`, `fix`, `docs`, `style` (formatting only), `refactor`, `perf`, `test`, `build` (build system or dependencies), `ci`, `chore`, `revert`.

- **Type** comes from the diff, not from how the user described the work. A "quick fix" that adds an endpoint is a `feat`.
- **Header** is at most 72 characters including the prefix, lowercase, present tense, with no final period. It states what changed at the level a changelog reader needs: `fix: reject expired refresh tokens instead of issuing new access tokens`, not `fix: fix bug in login`.
- **Scope** is used only when it adds something specific.
- **Body** explains why, wrapped at 72 characters. Add one when the diff touches more than one file, changes more than about 20 lines, or is a breaking change; otherwise leave it out.
- **Breaking changes** get `!` after the type or scope and a `BREAKING CHANGE:` footer.

## Ticket reference

The branch name is the only source for the ticket. Take the last `/`-separated segment of `git rev-parse --abbrev-ref HEAD`; if it starts with digits followed by `-`, `_` or the end of the string, add a `Refs: #<digits>` footer. Otherwise leave the footer out. Don't ask for a number or reuse one from the conversation, because a wrong one links the commit to someone else's ticket.

| Branch | Footer |
|---|---|
| `feature/12345-fix_this_bug`, `12345-fix_this_bug` | `Refs: #12345` |
| `bugfix/9-typo` | `Refs: #9` |
| `main`, `release/v2`, `feature/redesign` | none |

## Writing the message

1. Read `git diff --cached`, or `git diff` if nothing is staged. If both are empty, say there is nothing to commit, name any untracked files from `git status --short`, and stop.
2. If the staged diff holds two unrelated changes, say so and suggest two commits rather than an umbrella like `chore: various updates`.
3. Assemble header, body, then footers, and check the header length by counting it.
4. Present the message with one line on its basis, such as `type feat from the new export endpoint in src/api/export.ts; ticket 12345 from branch feature/12345-csv-export`.

```
feat(auth): add OAuth2 PKCE flow for mobile clients

Mobile clients can't keep a client secret, so the existing
authorization-code flow isn't safe for them.

Refs: #12345
```

```
refactor(db)!: rename `user.email` column to `user.email_address`

BREAKING CHANGE: clients reading `user.email` must update to `user.email_address`.
```
