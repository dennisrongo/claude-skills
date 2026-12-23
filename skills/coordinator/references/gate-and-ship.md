# Gate and delivery

The project's own gate decides. The coordinator runs it on the right head and reports what it saw.

## Running the gate

1. **Right base.** The PR head must contain the pinned base. If it does not, send it back to its lane to merge the base
   (`git fetch origin <base>`, then `git merge origin/<base>`; no rebase).
2. **Right head.** Builders run scoped checks. The gate runs the full set on the exact head and records the result next
   to that SHA. Recheck the head and base again before listing the PR.
3. **Right scope.** Changed tests, the tests next to changed source, typecheck, and the project's checks for the touched
   areas. Run that per PR and the full suite once a day.
4. **Callers of shared code.** When a PR changes something many callers depend on (auth, payments, access checks), run
   the callers' tests as well; search for the symbol's uses to find them.
5. **Evidence that it ran.** A name filter can skip every assertion and still exit 0; a "changed files" check that reads
   uncommitted files sees nothing in a committed merge. Look at what executed.
6. **Reuse, don't repeat.** If a lane already ran the full gate on the same head over the same base, read its results,
   check both SHAs and record the pass.
7. **Other platforms.** If the project ships on several operating systems, list the checks you could not run as pending,
   with the reason. A pass on one platform says nothing about another.

## Whose failure?

1. Clear generated output (types, caches) first; stale output produces errors that are not in the code.
2. Rerun the failing file alone, twice. A timeout that passes both times is load; one isolated failure is real.
3. Run it on the exact base. A failure there is a baseline problem, and the question becomes whether the test is stale or
   the product is wrong.
4. Anything else belongs to the candidate. Edit a test only when the new behaviour was intended.

## What blocks a review

Show the triggering case and its consequence. A finding blocks when the change mishandles money, loses data, breaks
privacy, widens access, sends a wrong message outside the team, breaks a build, deploy or migration, shows users wrong or
contradictory output, violates a project requirement users can see, or leaves a required check failed or unverified.
Optional coverage, wording and documentation tidying go under "Later". Put this rule in every review brief.

**Second round onward:** recheck the earlier blockers and the diff since the last reviewed head, nothing more. After two
rounds, close the suggestions. A third round needs a named open blocker, who it affects, the triggering case and the check
that settles it. Hold the affected work in the meantime; ask the owner when accepting the risk would change a promise.

## The merge-ready list

- One entry per PR: the head the gate tested, its checks (command, exit status, counts), each review verdict with the
  model, and what is pending.
- High-risk PRs (money, privacy, migrations, deletion, signing) are listed apart and never grouped with others.
- When PRs touch the same files, state the merge order and have the later lane merge the base afterwards.
- Documentation-only changes ride along with the next code PR.

## High-risk releases

Each gets its own reviewed runbook and a packet from `templates/release-packet.md`. Never reuse another release's order.
