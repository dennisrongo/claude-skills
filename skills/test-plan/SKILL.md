---
name: test-plan
description: Pre-production test plan and coverage audit for a feature, branch, or PR - the test-side complement to code-review (diff quality) and ship-it (release safety). Classifies the surfaces a change touches and walks a fixed 20-type pre-production matrix, from unit, contract and regression tests to property-based, fuzz, performance and threat modeling, marking each Required / Recommended / N-A by surface, never by taste. Plan mode lists the tests to write in risk order before any code exists; audit mode reports each Required type covered, with the test's run quoted, or missing. Zero missing is a valid outcome. Never edits code unprompted. Use this skill whenever the user says "test plan", "test strategy", "what tests do I need", "which tests should I write", "pre-production checklist", "am I missing tests", "test coverage audit", or asks what to test before merging - even if they don't name the skill. Not for diff-level quality (code-review), writing the tests (write-tests), or release safety (ship-it).
---

# Test Plan

The test-side gate. [`code-review`](../code-review/SKILL.md) tells me the diff is clean; [`ship-it`](../ship-it/SKILL.md) tells me it won't page me at 3am; `test-plan` tells me **which tests this change owes me**. Before any code exists it is the plan — what to write, in what order. Before merge it is the audit — what exists, what's missing. The twenty types are the pre-production half of Cindy Sridharan's testing diagram; the testing-in-production half (flags, canary, shadowing, monitoring) is `ship-it`'s.

## When to use this skill

- "test plan" / "test strategy" / "what tests does X need" / "which tests should I write" / "do I need a contract test for this?"
- "pre-production checklist" / "pre-prod checklist" / "am I missing tests?" / "test coverage audit" / "is this change tested?"
- Before merging a feature — after [`code-review`](../code-review/SKILL.md), before [`ship-it`](../ship-it/SKILL.md).
- The user names a PR / branch / module and asks what to test.

Do **not** auto-trigger when the user wants diff-level quality (DRY, dead code, error handling) — [`code-review`](../code-review/SKILL.md); the tests *written* — [`write-tests`](../write-tests/SKILL.md); or release safety (flags, rollback, telemetry) — [`ship-it`](../ship-it/SKILL.md). Bare "is this tested?" on a branch with code means audit mode; on a feature not yet built, plan mode. Ask once if the mode isn't obvious.

## Hard rules

- **Scope before matrix.** Name the unit — a PR, a branch, a tag, a module — the way `ship-it` does: base from `gh pr view --json baseRefName` when a PR exists, else `git merge-base HEAD <default-branch>`. No base resolves → STOP and ask; never audit "the whole repo".
  - ❌ *Planning tests for the billing feature.* — which files, which change?
  - ✅ *Planning tests for `feat/billing-v2` against `main` — 14 files changed.*
- **Surfaces decide, not taste.** Required / Recommended / N-A falls out of the surfaces the diff touches (Phase 1). Name the surfaces and the file that established each before touching the matrix.
- **Audit evidence is a test you can point at and run.** Covered = `file:line` of the test + the command that runs it + its quoted summary line. A test you found but did not run is `not run`, never `passed`; a type with no test is `missing — no test found at <path>`.
  - ❌ `**Contract:** covered — tests/ has contract tests.`
  - ✅ `**Contract:** covered — tests/contracts/invoices.test.ts:18 (\`POST /v2/invoices\` accepts \`currency_code\`) — \`npm test -- contracts\` → "12 passed, 0 failed".`
- **N-A needs a probe grounded in the scope.**
  - ❌ *E2E N-A — backend project.*
  - ✅ *E2E N-A — `git diff --stat` shows no files under `src/components/` or `app/`.*
- **Zero missing is a valid outcome.** Don't invent gaps to look thorough. A missing Recommended type is a suggestion, never blocking.
- **Plan mode writes the list, not the tests.** Hand the Required rows to [`write-tests`](../write-tests/SKILL.md) when the user says go. Never edit code unprompted.
- **Stay in your lane.** Flags, canary, rollback, monitoring, secrets → [`ship-it`](../ship-it/SKILL.md). Seam choice and red-first discipline → [`write-tests`](../write-tests/SKILL.md).

## Workflow

### Phase 1 — Scope and surfaces

Echo the scope in one line. Then read the diff and tick every surface touched — a change usually hits one to three; name the file that established each.

| Surface | Signs in the diff |
|---|---|
| **Logic** | pure functions, algorithms, parsers, formatters, money math, date math |
| **API** | routes, handlers, RPC, request/response types, validation schemas, status codes |
| **Data** | migrations, models/ORM, queries, seed scripts |
| **UI** | components, screens, navigation, styles with behavior — web, desktop, or mobile |
| **Auth** | authn/authz, sessions, tokens, tenant scoping, permissions |
| **Integration** | third-party API client, webhook handler, queue consumer, file I/O |
| **Infra** | config, env vars, Dockerfile, deploy scripts, workflow/automation definitions, cron jobs |
| **Money** | pricing, billing, invoices, currency, totals, tax, allocation |
| **SDK** | exported library API, CLI commands, anything consumers import |
| **AI** | LLM call, prompt template, tool schema, agent loop, retrieval, eval |

Echo: *Surfaces: API, Data, Money, UI — `src/api/invoices.ts`, `migrations/0042_currency.sql`, `src/lib/money.ts`, `src/screens/InvoiceList.tsx`.*

Detect the stack before naming a tool — `package.json` scripts, `pyproject.toml` / `pytest.ini`, `Cargo.toml`, the CI workflow files — and use what the repo already has. Per-stack tool tables: [references/stack-tooling.md](references/stack-tooling.md).

### Phase 2 — Walk the 20-type matrix

For each row decide Required / Recommended / N-A from the surfaces; plan mode names the concrete test, audit mode finds the evidence (Hard rules). The list is fixed — never extend it ad hoc; stack-specific tooling goes in the reference file, not a new row.

**Tier 1 — every change (Required unless the row's own predicate is false)**

| Type | The test | Covered means |
|---|---|---|
| **Static analysis** | typecheck on the changed files | the repo's typecheck script / CI step + a clean run quoted |
| **Lint** | linter on the diff; no new suppressions without a stated reason | lint run quoted + `git diff` free of bare `eslint-disable` / `#[allow]` / `# noqa` |
| **Unit** | one test per behavior at the seam ([`write-tests`](../write-tests/SKILL.md)) | test `file:line` + run command + summary |
| **Functional** | the behavior through its public interface — handler, store action, CLI command | a test that calls the interface, not internals |
| **Coverage** | a tripwire, not a target: list the *changed* lines no test reaches and name the behavior living there | the uncovered-changed-lines list with a verdict per cluster: tested elsewhere / decision / gap |
| **Smoke** | the thing boots and answers its entry point (health, root, launch) | smoke script or CI job + its last run quoted |
| **Acceptance** | each acceptance criterion from the ticket or brief as a test at the highest seam | one test per criterion, named after it |

**Tier 2 — Required when the predicate is true, N-A with its probe otherwise**

| Type | Required when | The test | Covered means |
|---|---|---|---|
| **Component** | UI | render + assert on accessible output; interactions | `Component.test.*` `file:line` + run |
| **UI/UX (E2E)** | a user flow changes | one E2E per critical path — [`e2e-verify`](../e2e-verify/SKILL.md) for web, [`maestro-mobile-test`](../maestro-mobile-test/SKILL.md) for native | spec `file:line` + run summary + the red-capable proof quoted |
| **Usability** | new UI or changed UX | a manual pass against the design | PR note "manual: checked against <mock>" — labelled manual |
| **Contract** | API / Integration / SDK shape changes; AI tool schema | consumer-driven contract or a schema snapshot both sides validate | contract / schema `file:line` + the check that fails on drift, run |
| **Regression** | bug fix; prompt change (AI) | the failing test that reproduces the bug, committed before the fix; eval cases per prompt change | test named after the issue + its red run quoted |
| **Property-based** | Logic with invariants: parser, serializer, round-trip, Money math, allocation | generated inputs against named invariants | property test `file:line` + invariants listed + run |
| **Fuzz** | untrusted input boundary: upload, webhook, user file, tool args | a fuzz target or malformed-input suite | fuzz file / CI job + run |
| **Performance** | hot path, API latency, list rendering, a new query | a budget and a test asserting it | perf test `file:line` + the budget number + run |
| **Benchmark** | a hot path's implementation changed | before/after numbers in the PR | bench file + both numbers |
| **Penetration** | Auth, Money, new public surface | dependency audit + authz probe ([`security-review`](../security-review/SKILL.md)) | the scan run and its summary quoted — otherwise `not checked` |
| **Threat model** | Auth, Money, Integration, new Data store | assets, actors, entry points, abuse cases in the PR body | the PR / docs section cited |

**Tier 3 — Recommended or N-A; say which**

| Type | When it matters | Otherwise |
|---|---|---|
| **Mutation** | critical Logic — Money, Auth, parsing | Recommended: run the mutation tool on the changed module, review surviving mutants |
| **Formal verification** | a protocol: crypto, consensus, a serialization-format spec | N-A — "application code, no protocol to prove" |

### Phase 3 — Produce the report

Both modes use this shape; every slot is required.

```markdown
# Test Plan — <scope>            (audit mode: # Test Coverage Audit — <scope>)
Mode: plan | audit
Surfaces: <list> — <file that established each>
Stack detected: <from which file>

## Required — missing            (audit)   /   ## Write, in this order   (plan)
1. **<Type>** — <the test, one line> — <missing: no test found at <path> | found, not run>

## Required — covered            (audit only)
- **<Type>** — <test file:line> (<test name>) — <command> → "<summary line>"

## Recommended — not done
- **<Type>** — <why it's worth it>

## N-A
- **<Type>** — <reason grounded in the scope> (probe: <what established it>)

## Skills used
| Skill | Predicate | Probe | Result | Section applied |
|---|---|---|---|---|

Verdict: <n Required types missing — merge after they exist | nothing required is missing — run ship-it for the release half>
```

**Count to twenty before presenting.** Every row of the matrix lands in exactly one bucket — Required-covered, Required-missing, Recommended, or N-A. A row you can't place wasn't assessed: file it as Required-missing labelled `not checked`. While counting, confirm every covered line carries `file:line` + command + quoted summary, and every N-A names its probe. A report that doesn't sum to twenty isn't a test plan.

Plan mode order is by risk: Regression (locks the bug) → Contract (locks the interface) → Property-based (locks the invariants) → Unit / Functional → Coverage → Smoke → the rest.

### Phase 4 — Hand off

- Plan mode → *"Hand this list to `write-tests` and start with the regression test?"*
- Audit, nothing missing → *"`test-plan` is clear. Run `ship-it` for the release half."*
- Audit with missing Required types → offer to write them through [`write-tests`](../write-tests/SKILL.md); wait for go-ahead.

## Skill routing table

**Probe** (run it, quote the result): `ls skills/<name>/SKILL.md .claude/skills/<name>/SKILL.md ~/.claude/skills/<name>/SKILL.md 2>/dev/null`. Any path printed, or the Skill tool listing the name → present: open it and apply the section you cite in Skills used. Nothing → absent → the fallback column, marked `absent`.

| Phase | Skill | Use it when (observable predicate) | If absent |
|---|---|---|---|
| 1 | `api-contract-review` | API / Integration / SDK surface and its shape changed → the Contract row's evidence | Diff the consumer-visible surface yourself (`git show <base>:<file>` vs the working tree); cite each removed, renamed, or retyped field |
| 2 | `security-review` | Auth, Money, or new public surface → the Penetration and Threat model rows | Walk the trust boundary inline — who can call it, what they reach, what they shouldn't — each finding with an attack path |
| 2 | `migration-safety` / `sql-review` | Data surface (`migrations/`, `.sql`) | Inline: destructive DDL? lock? deploy order both ways? rollback? |
| 2 | `e2e-verify` / `maestro-mobile-test` | A UI flow changed AND a browser / device is reachable | Mark E2E `not run: <reason>`; never "e2e passes" from reading code |
| 2 / 4 | `write-tests` | Plan mode hands over the list; audit has a missing Required type and the user says write it | Write each test red-first yourself — fail, minimal code, green — and quote both runs |
| 4 | `ship-it` | Audit is clear and the change is heading to production | Walk the release half inline — kill switch, rollback, error tracking, dashboard — as a separate section |
| 4 | `code-review` | The user asks about diff quality (DRY, dead code, error handling) | Out of scope here — name it and stop |

## The other half — testing in production

This skill ends at "pre-production is covered". The diagram's deploy → release → post-release column maps onto [`ship-it`](../ship-it/SKILL.md): deploy (integration, load, shadowing, soak) → its migrations and rollback categories plus the Performance row here; release (canary, traffic shaping, flagging, monitoring, exception tracking) → its telemetry and feature-flag categories; post-release (profiling, logs, tracing, RUM, chaos, A/B, on-call) → its logging and telemetry categories. `test-plan` says the change is *verified*; `ship-it` says it is *safe to release*.

## Examples

### Example 1: Plan mode — API + Data + Money

**User:** "what tests does the invoice currency change need?" *(branch `feat/billing-v2` touches `src/api/invoices.ts`, `migrations/0042_currency.sql`, `src/lib/money.ts`; fixes #123)*

**Claude:**
1. Echoes the scope; surfaces: API, Data, Money.
2. Tier 1 all Required. Tier 2: Contract, Regression (bug fix), Property-based (money math) Required; Performance Recommended (list endpoint unchanged). N-A with probes: Component / E2E / Usability (`git diff --stat` → no UI files), Fuzz (no untrusted-input boundary in the diff), Penetration / Threat model (internal endpoint, no auth change).
3. Emits the plan in risk order: Regression → Contract → Property-based → Unit / Functional → Coverage → Smoke.
4. Offers to hand the list to `write-tests`.

### Example 2: Audit mode — UI + Auth

**User:** "am I missing tests on this PR?" *(PR adds an admin-only screen: `src/screens/Admin.tsx`, `src/lib/authz.ts`)*

**Claude:**
1. Surfaces: UI, Auth.
2. Finds and runs `Admin.test.tsx:22` (role-based rendering), `authz.test.ts:9`, and the Playwright spec for the admin flow — each summary quoted. Manual usability note in the PR, labelled manual. No threat-model section in the PR body; `npm audit` run → 0 vulnerabilities.
3. Reports: Threat model missing (Required — no section found in the PR body), Penetration covered (`npm audit` quoted; `security-review` present and applied), everything else covered or N-A with probes. Count: 20 rows placed.
4. Offers to draft the threat-model section.

## Anti-patterns

- ❌ Coverage as a pass condition ("92%, ship it"). ✅ Coverage as a tripwire — the changed lines no test reaches, and what lives there.
- ❌ E2E for everything. ✅ E2E on critical paths; unit + component + functional carry the bulk.
- ❌ "Covered — `tests/` exists." ✅ `file:line` + command + quoted summary, or `not run`.
- ❌ Auditing a half-built branch and reporting twelve gaps. ✅ That's plan mode — list what to write, in order.
- ❌ Re-auditing flags, rollback, and secrets here. ✅ Note "→ `ship-it`" and move on.
- ❌ Dropping Recommended rows silently, or promoting them to blocking. ✅ List them under Recommended with the reason; the user decides.
- ❌ Naming a tool the repo doesn't have (Stryker in a pytest repo). ✅ Detect the stack first; recommend only what fits it.
- ❌ A nineteen-row report. ✅ Count to twenty; the unplaced row is `not checked`.

## Notes

- The 20 pre-production types are adapted from Cindy Sridharan's "Testing in Production" diagram; the testing-in-production half is `ship-it`'s.
- Per-stack tool commands (TypeScript/React, Rust, React Native, Python, workflow automation, LLM/agent code): [references/stack-tooling.md](references/stack-tooling.md).
- Pairs with [`write-tests`](../write-tests/SKILL.md) (writes them, red-first), [`code-review`](../code-review/SKILL.md) (diff quality), [`ship-it`](../ship-it/SKILL.md) (release half), [`e2e-verify`](../e2e-verify/SKILL.md) / [`maestro-mobile-test`](../maestro-mobile-test/SKILL.md) (the E2E rows).
