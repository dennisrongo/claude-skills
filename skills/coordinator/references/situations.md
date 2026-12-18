# First moves for common situations

| Situation | First move |
| --- | --- |
| The user sends a screenshot or design feedback | Pass their words and the image, unedited, to the lane that owns that surface. Do not fix it yourself. Every reference they gave goes into the brief. |
| The same bug is reported a second time | Stop guessing. Get a reproduction or logs before a third fix, and answer with what was tried and what the evidence shows. |
| A review fails twice | Apply the second-round rule in `gate-and-ship.md`. Hold the affected work; keep ready work moving. |
| A change touches money, privacy, migrations, deletion, signing or the updater | Review the plan before building, then gate, then two cross-family reviews on the exact head, then a release packet, then the owner's yes. Pricing, refunds and tax are the owner's calls: bring a recommendation. |
| A decision is hard to undo (a storage boundary, an interface several lanes share) | Give a fresh planner lane the user's words, the verified facts and the fixed constraints, without your own preference. Compare its proposal with yours against the code and record what you adopted and rejected. |
| The gate fails | Work out whose failure it is (`gate-and-ship.md`). Send the owning lane the file, the assertion and your reading; list the PRs that passed. |
| Two lanes conflict | The first to be merged wins; the other lane merges the base and is checked again. Lanes sharing a rules file conflict often, so order them. |
| A lane has stalled | Read its activity. Idle without a READY line: nudge it with the brief path. Waiting on a question: answer from the user's decisions and the project docs, or decide and log it. |
| The machine is overloaded | Route builds and full suites through `scripts/throttle.sh`, run one full suite per machine, close finished lanes. |
| Usage limits are close | Agree a stop threshold with the user before an unattended stretch, and whether paid credit may be used. |
| The user adds work mid-run | Route each item to its lane in the same turn. When asked for status: what is merge-ready, what is in review, what is next. |
| A lane asks a question | Answer from the user's decisions and the docs; otherwise decide and log it. Only the list in section 5 of `SKILL.md` goes to the user. |
