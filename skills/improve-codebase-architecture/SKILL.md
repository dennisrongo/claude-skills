---
name: improve-codebase-architecture
description: >-
  Surfaces architectural friction in a codebase and proposes deepening opportunities — refactors that turn shallow modules into deep ones, informed by the project's `CONTEXT.md` glossary and `docs/adr/` decisions. Produces numbered candidates with cited evidence and helps design the one the user picks; writes no production code. Use this skill whenever the user says "improve architecture", "improve the architecture", "architecture review", "find refactoring opportunities", "find deepening opportunities", "find shallow modules", "make this more testable", "this code is hard to navigate", or invokes `/improve-codebase-architecture` — even if they don't name the skill. Not for implementing a chosen refactor (task-executor), a bug (diagnose), or reviewing a specific diff (code-review).
---

# Improve Codebase Architecture

Find where the architecture causes friction and propose **deepening opportunities**: refactors that put more behaviour behind a smaller interface, so the code is easier to test and to navigate.

Read [LANGUAGE.md](LANGUAGE.md) first and use its terms (module, interface, depth, seam, adapter, leverage, locality) in every suggestion, instead of "component", "service", "API" or "boundary". Name domain concepts the way the project's `CONTEXT.md` does: "the Order intake module", not "the FooBarHandler".

## 1. Explore

Read `CONTEXT.md` and any ADRs in `docs/adr/` that cover the area, then walk the code, using an `Explore` sub-agent when the area is large. Look for friction:

- Understanding one concept means bouncing between many small modules.
- A module's interface is nearly as complex as its implementation.
- Pure functions were extracted for testability, but the bugs are in how they are called.
- Tightly coupled modules leak across their seams.
- Code is untested, or hard to test through its current interface.

A candidate needs both of these:

- **Observed friction, cited.** The awkward call sites, the files that always change together (`git log --oneline -- <dir>`), or the test that needs 40 lines of setup for one branch. "`OrderMapper`'s 3 call sites each re-wrap its output (`intake.ts:41`, `sync.ts:88`, `api.ts:120`)" is a candidate; "`OrderMapper` could be more flexible" is not.
- **A deletion test done from the code.** Read the module and at least 2 of its call sites. If every caller could use the layer below directly with no loss of clarity, the module is a pass-through. If deleting it would spread validation, ordering or error translation across its callers, it is earning its place.

## 2. Present candidates

Give a numbered list. For each candidate:

- **Files** — the modules involved
- **Problem** — why the current architecture causes friction
- **Evidence** — the friction and the call sites you read, with `file:line`
- **Solution** — what would change, in plain English
- **Benefits** — in terms of locality and leverage, and how the tests improve

No candidates is a valid result; say what you checked.

Leave ADR decisions alone unless the friction is real enough to reopen one, and then mark it: _"contradicts ADR-0007 — but worth reopening because…"_.

Don't propose interfaces yet. Ask which candidate the user wants to explore.

## 3. Design the chosen candidate with the user

Work through the constraints, the dependencies, the shape of the deepened module, what sits behind the seam, and which tests survive. [DEEPENING.md](DEEPENING.md) gives the test strategy for each kind of dependency. If the user wants alternative interfaces, follow [INTERFACE-DESIGN.md](INTERFACE-DESIGN.md).

Record decisions as they are made:

- When a module is named after a new concept, or a fuzzy term gets sharpened, update `CONTEXT.md` right then as a plain glossary entry. Create the file if it doesn't exist.
- When the user rejects a candidate for a reason a future review would need, offer an ADR: _"Want me to record this as an ADR so future architecture reviews don't re-suggest it?"_ Skip that for temporary or self-evident reasons.

This skill stops at the design. Hand the candidate and its interface to [`task-executor`](../task-executor/SKILL.md) (if installed), or give the user the decided design to implement.

---

Adapted from Matt Pocock's [`improve-codebase-architecture`](https://github.com/mattpocock/skills/tree/main/skills/engineering/improve-codebase-architecture).
