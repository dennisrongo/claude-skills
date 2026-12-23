---
name: diagnose
description: >-
  Finds and fixes the root cause of hard bugs, flaky tests and performance regressions, proven by a repeatable
  repro and locked in with a regression test. Use this skill whenever the user says "diagnose this", "debug this",
  "/diagnose", reports a bug, says something is broken / throwing / failing / flaky / hanging / crashing / leaking,
  shares a stack trace, error log or failing test and asks why, or describes a performance regression ("got slower",
  "p95 climbed", "memory growing") — even if they don't explicitly ask for a "diagnose skill". Not for typos and
  one-line fixes whose cause is already known, or for questions about how code works when nothing is wrong.
---

# Diagnose

Find the cause with evidence, fix that cause once, and leave a test that would catch it. Use the project's domain glossary for vocabulary and check the ADRs covering the area. Skip a phase only when you can say why it doesn't apply.

## Phase 1 — Build a feedback loop

Get a fast, deterministic pass/fail signal for this bug that you can run yourself. Every later phase consumes it, so this is where the effort goes. Prefer the first of these that reaches the bug:

1. A failing test at whatever seam reaches it.
2. An HTTP script against a running dev server.
3. A CLI invocation with a fixture input, diffed against a known-good snapshot.
4. A headless browser script asserting on DOM, console and network.
5. A captured request, payload or event log replayed through the code path in isolation.
6. A throwaway harness: the smallest subset of the system that exercises the path with one call.
7. A property or fuzz loop, for "sometimes wrong output".
8. A bisection harness (`git bisect run`), when it broke between two known states.
9. A differential loop: the same input through two versions or configs, outputs diffed.
10. As a last resort, a script that prompts a human through the manual steps and captures the result in machine-readable form.

Then tighten it: faster, asserting on the specific symptom, with time, randomness, filesystem and network pinned.

For a non-deterministic bug the goal is a higher reproduction rate, not a clean repro. Loop the trigger, parallelise, add load, narrow timing windows. 50% is debuggable and 1% is not, so keep raising the rate.

If you cannot build a loop, stop and say so. List what you tried and ask the user for access to an environment that reproduces it, a captured artifact (HAR, log dump, core dump, timestamped recording), or permission to add temporary production instrumentation. Don't hypothesise without a loop.

## Phase 2 — Reproduce

Run the loop and watch it fail. Confirm it is the failure the user described and not a nearby one, that it repeats across runs (or at a workable rate), and list every symptom, because Phase 5 checks the fix against that list.

Quote error text verbatim. The exact column name, status code or line number is often what separates two hypotheses, and a paraphrase loses it.

## Phase 3 — Hypothesise

Write 3–5 ranked hypotheses before testing any of them, since a single one anchors you. Each states a prediction: "If X is the cause, then changing Y will make the bug disappear / changing Z will make it worse." One without a prediction gets sharpened or dropped.

- **Evidence.** Cite `file:line` only for lines you read this session, and claim "never called" only after grepping for callers. Label the rest unverified.
- **Mundane causes first.** Before ranking a race condition or a framework bug, rule out: the running code isn't the code you're reading (stale build, cached bundle, old image); wrong branch, environment or database; the input never reached the function; the config was never loaded; a slip in the most recent diff. Behavior that makes no sense usually means the wrong code, process or environment.
- **A working sibling.** Find the nearest thing that works (a sibling endpoint, the same pattern in another module, the library's reference usage), read it completely, and list every difference from the broken path. Each difference is a hypothesis with a built-in test: make the broken path match.
- **The user's diagnosis is hypothesis #1, not the conclusion.** Rank it, give it a prediction, and test it like the others, however sure they sound.

### Decision gate: inline vs. hypothesis council

Work inline with 1–2 hypotheses when the cause is obvious from one read. Run the council when there are several plausible causes, the bug spans modules, the regression appeared between releases with no obvious change, or your first three hypotheses feel equally plausible.

### Hypothesis council

1. Write 3–5 candidate hypotheses as one-liners.
2. Spawn one read-only `Explore` sub-agent per hypothesis, all in a single message so none sees another's case. Each gets the repro and failure text verbatim, its one hypothesis, and this brief: build the strongest case against the actual code, state the falsifiable prediction, cite `file:line` for every piece of evidence, and say plainly if the code offers no support, which is a useful answer.
3. Read the cases side by side. Drop hypotheses whose defender found no support, demote weak or untestable predictions, and write the falsifying checks for each survivor.

Show the user the ranked list before testing: prediction, evidence with `file:line`, and the check Phase 4 will run. They often know something that re-ranks it. If they are away, proceed with your ranking.

## Phase 4 — Instrument

Each probe tests one prediction and changes one variable. Prefer a debugger or REPL, then targeted logs at the boundaries that separate hypotheses.

- **Tag every debug log** with one unique prefix such as `[DEBUG-a4f2]`, so cleanup is a single grep.
- **Several layers** (client → API → service → DB; CI → build → signing): log what enters and leaves each boundary in one run, with secrets shown only as SET/UNSET, and find the first boundary where reality diverges. Only that layer gets hypotheses.
- **Third-party library behavior:** look up the current docs for that symbol (a docs MCP server such as `context7` if available, otherwise the official docs) before instrumenting around assumed behavior.
- **Performance:** take a baseline measurement (timing harness, profiler, query plan) and bisect from it. Logs rarely answer these.
- **A probe that fails to run:** change the one thing its error names and retry once. After two failures, stop and report. A probe that did not run gave no observation.
- **About three probe cycles that neither confirm nor falsify the leading hypothesis:** return to Phase 3 with the new evidence and re-rank.

## Phase 5 — Fix + regression test

The accepted hypothesis has to explain every symptom from Phase 2. One it doesn't explain means an incomplete cause or a second bug, so go back to Phase 3.

Write the regression test before the fix, at a correct seam: one that exercises the bug as it occurs at the real call site. A seam that is too shallow gives false confidence. If no correct seam exists, that is a finding; record it instead of writing the test.

1. Turn the minimised repro into a failing test at that seam and watch it fail.
2. Apply one fix, scoped to the cause. Unrelated improvements go in the post-mortem.
3. Watch the test pass, then re-run the Phase 1 loop against the original, un-minimised scenario.

Comment the fix or the test only where the why isn't visible: an upstream bug (with a link), a subtle invariant, a domain rule.

If the fix doesn't hold, go back to Phase 3 with the new evidence. **After three failed fixes, stop.** Fixes that keep exposing new coupling point at the architecture, not at another hypothesis. Say so and raise it with the user, or hand off to `improve-codebase-architecture` if installed, before attempting a fourth.

## Phase 6 — Cleanup + post-mortem

Done means:

- [ ] The original repro no longer reproduces (Phase 1 loop re-run)
- [ ] The regression test passes, or the missing seam is documented
- [ ] All `[DEBUG-...]` instrumentation is gone (grep the prefix)
- [ ] Throwaway harnesses are deleted
- [ ] The hypothesis that proved correct is in the commit or PR message

Then say what would have prevented the bug, now that the fix has shown you the cause. If the answer is architectural (no seam, tangled callers, hidden coupling), recommend it as a follow-up with specifics. Two smaller hardenings are worth naming when they apply: validate at the boundary where the bad value entered, not only where it crashed; and replace a fixed sleep with polling for the actual condition.

## Several independent failures at once

When three or more failures have unrelated causes, dispatch one sub-agent per domain in a single message, each with its exact failing tests and error text, the files it may change, and a request for root cause plus what changed. If fixing one might fix another, investigate them together first. When they return, check that the diffs don't overlap and run the full suite once.

## Notes

Adapted from Matt Pocock's `diagnose` skill.
