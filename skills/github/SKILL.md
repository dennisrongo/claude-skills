---
name: github
description: >-
  Work with GitHub issues and pull requests via the gh CLI — query assigned/milestone issues (incl. cross-repo search and Projects v2 boards), read an issue's description AND download+view its embedded screenshots, publish branches, and create PRs with configured house defaults (reviewers, auto-merge, issue linked via closing keyword, one PR per repo). Reads reviewer/branch/title settings from `.claude/github.json` and offers to create it on first use. Use this skill whenever the user says "pull my issues", "what's assigned to me", "read issue 123", "get the screenshots from the issue", "link the PR to the issue", "enable auto-merge", or mentions "gh", "github issues", "github project board" — even if they don't explicitly say "github skill". For "create a PR" defer to the create-pr skill (this skill is its GitHub backend and supplies the PR mechanics). Not for non-GitHub hosts or local git-only operations.
---

# GitHub

Issue reading with image attachments, assigned-work queries, and PR creation with house defaults, all through `gh`. Owners, repos and reviewers come from config, so don't hardcode them in anything you save.

## Step 0 — Resolve configuration

Run `gh auth status`. If it fails, stop and tell the user to run `gh auth login`; don't ask for tokens. Then read `.claude/github.json` in the project root, falling back to `~/.claude/github.json`:

```json
{
  "targetBranch": "main",
  "reviewers": ["<github-username>"],
  "prTitlePattern": "#<id> (<SCOPE>) <description>",
  "linkKeyword": "Closes",
  "autoMerge": { "enabled": false, "strategy": "squash" },
  "project": { "owner": "<org-or-user>", "number": 0 }
}
```

If the file is missing, infer what you can (`gh repo view --json defaultBranchRef` gives the target branch), ask once for the rest, and offer to write the file so the questions don't repeat.

## Query issues

- Assigned in this repo: `gh issue list --assignee @me --state open --json number,title,state,milestone,labels`
- Across repos and orgs: `gh search issues --assignee @me --state open --json repository,number,title`
- Milestone (the sprint equivalent): add `--milestone "<name>"`
- Projects v2 board: `gh project item-list <number> --owner <owner> --format json` (needs `gh auth refresh -s project`)

An empty array with exit code 0 means nothing is assigned. Report that rather than widening the query; auth failures exit non-zero.

## Read an issue, with its screenshots

1. `gh issue view <N> --json title,body,state,labels,milestone,comments`. Read the comments too, because acceptance criteria and later screenshots are often there. Quote acceptance criteria verbatim; the exact field name, status code or copy string is the requirement.
2. Collect image URLs from body and comments, in both `![...](url)` and `<img src>` form: `https://github.com/user-attachments/assets/<uuid>` and the older `user-images.githubusercontent.com/...`.
3. Download each with the token, since a private repo's attachment URL otherwise returns an HTML login page: `curl -sL -H "Authorization: token $(gh auth token)" -o <scratchpad>/imgN.png <url>`. Check that the file is an image, then Read it, and report it alongside the text it belongs to.
4. An image you did not open is `not viewed`. Give its URL and the error, and don't infer its contents from the surrounding text: "Viewed 3 of 4 screenshots. The 4th (`.../assets/9f2c…`) returned HTML despite the auth header — not viewed."

## Publish a branch and create a PR

1. `git push -u origin <branch>`, only with user approval.
2. Create one PR per repo:
   `gh pr create --base <targetBranch> --title "<per prTitlePattern>" --body <text> --reviewer <user1>,<user2>`.
   Put `<linkKeyword> #<id>` in the body to link the issue. A closing keyword closes the issue on merge, so use `Refs #<id>` when it should stay open, and ask if that's unclear.
3. For multi-repo work, link sibling PRs as `owner/repo#number` (a bare `#N` resolves inside the same repo) and state the deploy order.
4. If auto-merge is configured: `gh pr merge <n> --auto --<strategy>`. A failure usually means the repo hasn't enabled auto-merge or has no branch protection; report that instead of retrying.
5. Verify: `gh pr view <n> --json reviewRequests,autoMergeRequest,closingIssuesReferences,baseRefName`. Report a setting as set only if this shows it. `closingIssuesReferences` stays empty for a `Refs` link, so check the body for that one.

GitHub has no required-reviewer flag on a PR; branch protection and CODEOWNERS enforce it. If the user asks for required reviewers, check whether CODEOWNERS covers the paths and say what enforces it.

## gh notes

- Use `--json` with explicit fields rather than parsing the human-readable output, and `--paginate` on raw `gh api` list calls.
- `gh` acts on the repo of the current directory; pass `--repo <owner>/<name>` elsewhere.
- "Missing required scopes" names its fix: `gh auth refresh -s <scope>`.
- For any other failure, change the one thing stderr names and retry once. After a second failure, stop and quote the error.
