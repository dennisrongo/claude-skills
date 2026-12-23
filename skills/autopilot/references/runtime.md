# Autopilot — runtime notes

How sub-agent models are chosen, and how to launch a run so the harness does not add prompts back. The contract itself is in [SKILL.md](../SKILL.md).

## Sub-agent model routing

Read `routing.agent_tool` from `~/.claude/model-inventory.json`. The file counts only if it parses, `probed` is `true`, and `generated_at` is under 7 days old.

- If the file fails that test and `model-inventory` is present, run that skill once at kickoff, route from the fresh file, and log in the report what was probed and found.
- If the skill is absent or discovery fails, spawn with no model override and log one line. This is never a hard stop.
- Don't probe models after kickoff, and don't edit the inventory file; only the `model-inventory` workflow writes it.

| Work | Chain | Notes |
|---|---|---|
| Phase 1 inspection explorers | `scout` | parallel `Explore` agents, one per layer |
| Phase 4 review sub-agents (e.g. `code-review` lenses) | `reviewer` | |
| Delegated coding | `coder` | `coder_high_risk` when the task touches auth, money, migrations, or 3+ layers |

Take the chain's first entry not marked `unavailable`, `blocked-by-auth` or `quota-exhausted`. Pass bare aliases only (`haiku` / `sonnet` / `opus` / `fable`) and skip anything else. If a spawn is rejected over its model, use the next entry, then no override, and log it: "Spawn on `opus` rejected (entitlement) → `sonnet` per the `reviewer` chain."

## Launching autonomously

- **Interactive session, hands-off:** use auto-accepting permissions (`--permission-mode acceptEdits`) or the project's pre-approved allowlist.
- **Headless:** `claude -p "autopilot task 12345" --permission-mode acceptEdits`. Use `bypassPermissions` / `--dangerously-skip-permissions` only in a sandboxed or disposable environment, because it removes the last safety net.
- The never-commit rule is contract item 3 of the skill. No permission mode turns it off.
