---
name: grill-with-docs
description: Interview-driven design review - stress-tests a plan, idea, RFC or feature description against the project's domain model and documented decisions, crystallising the result into the glossary and ADRs. No production code is written. Use this skill whenever the user says "grill me", "grill this", "stress-test this plan", "challenge this design", "validate against the domain", "sharpen the terminology", "review the docs", "/grill-with-docs", or pastes a design / RFC / feature idea and wants it pressure-tested before any implementation - even if they do not name the skill. Do NOT use when the user wants the feature actually built (use `plan-and-build`), when the goal is a fresh spec file rather than pressure-testing an existing plan (use `design-brief`), when something is broken (use `diagnose`), or for proofreading prose.
---

# Grill with Docs

A design review before implementation: question the plan one decision at a time, check it against the code and the project's documented decisions, and write terms and decisions into the canonical docs as they settle. The result is a sharper plan and tighter documentation.

This skill writes only to `CONTEXT.md` (root or per-context), `CONTEXT-MAP.md` and the ADR directory. It does not touch source, run migrations or run tests. If the conversation turns up a code bug, note it as separate work. To build afterwards, hand the sharpened spec to [`plan-and-build`](../plan-and-build/SKILL.md) if installed.

## Phase 1 — Locate the canonical docs

- `CONTEXT.md` at the root: the glossary of domain terms.
- `CONTEXT-MAP.md`: in multi-context repos, how contexts relate and which terms are translated at the boundaries.
- `src/<context>/CONTEXT.md`: per-context glossaries.
- `docs/adr/`, `docs/decisions/` or `docs/architecture/decisions/`: Architecture Decision Records.
- `README.md`, `ARCHITECTURE.md`, `CLAUDE.md`: secondary sources for project language.

Before the first question, post a one-line inventory covering all five: `Docs found: CONTEXT.md ✓ · CONTEXT-MAP.md ✗ · docs/adr/ ✓ (highest: 0007) · README/ARCHITECTURE/CLAUDE.md ✓`. If none exist, say so once, propose a root `CONTEXT.md`, and carry on. Create a file only when there is a settled entry to put in it.

## Phase 2 — Grill

Ask one question at a time with `AskUserQuestion`: 2–4 mutually exclusive options, the recommended one first and marked "(Recommended)". Without that tool, ask the same single question as text with lettered options. Wait for the answer either way.

- **Ask only questions that fork the design or the docs.** "Should we handle payment API failures?" moves nothing. "When the payment API fails mid-checkout, does the order persist as `PaymentPending` with a retry worker, or roll back entirely?" decides a status and a background job.
- **Read before asking.** If the code answers it, open the file. Don't build a question or an objection on code you haven't read this session.
- **Test the plan with invented scenarios.** Make up a concrete situation that the text doesn't cover and ask what happens: "Two users press Cancel on the same order at the same moment. Who wins, and what does the other one see?" A named case finds gaps that "any edge cases?" doesn't.
- **Hold the terminology.** Check every noun and verb against the glossary. When a word is vague or overloaded ("account", "cancel"), offer the canonical terms and get a choice.
- **Cite every objection**: the `CONTEXT.md` term, ADR number or `file:line` it conflicts with. No conflicts is a valid result.
- **Yield on preference, not on facts.** If an answer contradicts a documented decision or cited code, present the conflict once more with the citation. If the user still overrules it, record their call and move on.

Areas to cover, skipping any the user's own text already answers: intent and the observable outcome; which bounded context owns it and what is translated at a boundary; entities, and why a new one isn't an extension of an existing one; whether each verb is a state change, query, event or process; authorization and tenancy; side effects; concurrency and retries; edge cases; observability; and for each choice with a defensible alternative, why this one won.

If the user asks not to be grilled, cut to the questions whose answers change the design rather than skipping the review.

## Phase 3 — Update docs in-flight

Write each entry in the same response that settles it; batched updates get lost.

### `CONTEXT.md` — pure glossary

Each entry is a canonical term and a one- or two-sentence definition, with related terms in **bold**. Leave out field lists, API shapes and implementation. Keep the file's existing order (alphabetical or by aggregate). In a multi-context repo the entry goes in the owning context's file; the root holds only shared terms. When starting a new glossary, seed it with the terms from this session only.

```markdown
## Cancel (an Order)

A status transition from `Pending` to `Cancelled`. The row is retained for audit and child **OrderLine** rows are not deleted. Triggers an `OrderCancelled` domain event.
```

### ADRs — only when all three conditions hold

1. **Hard to reverse:** changing it later needs a coordinated migration, a backfill, or breaks consumers.
2. **Non-obvious:** a reader of the code alone would not see why.
3. **Real trade-offs:** a defensible alternative was rejected for a stated reason.

An index on `Orders(CustomerId)` fails all three. Moving webhook delivery to an at-least-once queue meets them: consumers must stay idempotent, sync was the obvious default, and an outbox was weighed.

Write to the ADR directory Phase 1 found (create `docs/adr/` only if there is none) as `NNNN-short-title-kebab.md`, numbered after the highest existing ADR, starting at `0001`:

```markdown
# NNNN. <Short imperative title>

- **Status:** Proposed | Accepted | Superseded by [ADR-XXXX](XXXX-other.md)
- **Date:** YYYY-MM-DD
- **Deciders:** <names / roles>

## Context

<The forces, constraint or requirement behind the decision. Two to five sentences.>

## Decision

<"We will <do X>." One paragraph.>

## Consequences

- <What becomes easier, harder, or needs maintaining>

## Alternatives considered

- **<Option A>** — <why rejected>
```

An accepted ADR is immutable. A changed decision gets a new ADR, and the old one is marked `Superseded by`.

## Phase 4 — Exit criteria

Stop when the last two answers changed nothing (no entry, no renamed term, no fork), when every term in the spec has an entry and no contradiction remains, when the user says it's good enough, or when the right next step is something else, such as a prototype or [`diagnose`](../diagnose/SKILL.md). Close with:

- **Decisions captured:** glossary entries and ADRs with paths, listing only writes you saw succeed.
- **Resolved terminology:** terms whose meaning changed in the session.
- **Open questions:** what the user deferred.
- **Suggested next step.**

Adapted from Matt Pocock's [`grill-with-docs`](https://github.com/mattpocock/skills/blob/main/skills/engineering/grill-with-docs/SKILL.md).
