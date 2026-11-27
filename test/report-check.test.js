'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const AUTOPILOT = path.join(__dirname, '..', 'skills', 'autopilot', 'scripts', 'check-report.mjs');
const GOAL_RUNNER = path.join(__dirname, '..', 'skills', 'goal-runner', 'scripts', 'check-run.mjs');

const made = [];
test.after(() => made.forEach((dir) => fs.rmSync(dir, { recursive: true, force: true })));

const git = (cwd, ...args) => {
  const run = spawnSync('git', args, { cwd, encoding: 'utf8' });
  assert.equal(run.status, 0, run.stderr);
  return run.stdout.trim();
};
const repo = () => {
  const dir = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'report-check-')));
  made.push(dir);
  git(dir, 'init', '-q', '-b', 'main');
  git(dir, 'config', 'user.email', 'test@example.invalid');
  git(dir, 'config', 'user.name', 'Test');
  fs.mkdirSync(path.join(dir, 'src'));
  fs.writeFileSync(path.join(dir, 'src', 'a.js'), 'a\n');
  fs.writeFileSync(path.join(dir, 'src', 'b.js'), 'b\n');
  git(dir, 'add', '.');
  git(dir, 'commit', '-q', '-m', 'init');
  return dir;
};
const write = (dir, rel, text) => {
  const file = path.join(dir, rel);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, text);
  return file;
};
const run = (script, args, cwd) => spawnSync(process.execPath, [script, ...args], { cwd, encoding: 'utf8' });

const autopilotReport = (o = {}) => `## Outcome
${o.outcome ?? 'done'}
## Requirements
| # | Requirement (task text, quoted) | Evidence (test name / command → output / file:line) | Status |
|---|---|---|---|
| 1 | "add --json" | \`cli.test.js\` json case → \`1 passed\` | ${o.status ?? 'met'} |
## What changed
${o.changed ?? '- `src/a.js` — adds the flag'}
## Evidence
${o.evidence ?? '- `npm test` → `12 passed` — verified'}
## Review outcome
code-review single pass; 0 blockers.
## Skills used
| Skill | Predicate | Probe | Result | Section applied (heading quoted from the file you opened) |
|---|---|---|---|---|
| code-review | true: always | present at skills/code-review/SKILL.md | ${o.skill ?? 'used'} | ${o.heading ?? '"When to convene the council"'} |
Predicates false: sql-review, migration-safety
## Assumptions
| Question | Choice | Why (file:line or "no precedent found") | Blast radius if wrong |
|---|---|---|---|
| Key case? | camelCase | ${o.why ?? '`src/b.js:1` uses it'} | one line |
## Found along the way
- none
## Your move
\`\`\`bash
git commit -am "feat(cli): add --json"
\`\`\`
`;

test('autopilot: a complete report that matches the tree passes', () => {
  const dir = repo();
  const base = git(dir, 'rev-parse', 'HEAD');
  fs.writeFileSync(path.join(dir, 'src', 'a.js'), 'a2\n');
  const report = write(dir, '.claude/autopilot/report.md', autopilotReport());
  const out = run(AUTOPILOT, [report, '--base', base], dir);
  assert.equal(out.status, 0, out.stdout);
  assert.match(out.stdout, /^report-check: PASS/);
});

test('autopilot: an unreplaced placeholder, a missing heading and an untagged evidence line fail', () => {
  const dir = repo();
  fs.writeFileSync(path.join(dir, 'src', 'a.js'), 'a2\n');
  const text = autopilotReport({ evidence: '- <command> → <quoted output>\n- `npm test` → 12 passed' }).replace('## Found along the way\n- none\n', '');
  const out = run(AUTOPILOT, [write(dir, '.claude/autopilot/r.md', text)], dir);
  assert.equal(out.status, 1);
  assert.match(out.stdout, /report-check: FAIL/);
  assert.match(out.stdout, /placeholder <command>/);
  assert.match(out.stdout, /heading "## Found along the way" is missing/);
  assert.match(out.stdout, /Evidence: line 2 ends without a tag/);
});

test('autopilot: "done" with a gap, a skipped skill or an unverified line is refused', () => {
  const dir = repo();
  fs.writeFileSync(path.join(dir, 'src', 'a.js'), 'a2\n');
  for (const [o, why] of [
    [{ status: 'gap' }, /Requirements row 1 is gap/],
    [{ skill: 'skipped', heading: '—' }, /code-review was skipped/],
    [{ evidence: '- e2e → no browser — not run: no browser available' }, /Evidence line 1 is not run/],
  ]) {
    const out = run(AUTOPILOT, [write(dir, '.claude/autopilot/r.md', autopilotReport(o))], dir);
    assert.equal(out.status, 1, JSON.stringify(o));
    assert.match(out.stdout, why);
  }
  const caveat = run(AUTOPILOT, [write(dir, '.claude/autopilot/r.md', autopilotReport({ outcome: 'done-with-caveats: skipped code-review', skill: 'skipped', heading: '—' }))], dir);
  assert.equal(caveat.status, 0, caveat.stdout);
  const unnamed = run(AUTOPILOT, [write(dir, '.claude/autopilot/r.md', autopilotReport({ outcome: 'done-with-caveats: e2e not run', skill: 'skipped', heading: '—' }))], dir);
  assert.match(unnamed.stdout, /caveat must name it/);
});

test('autopilot: a verified line without a backtick quote fails, a used skill needs a quoted heading', () => {
  const dir = repo();
  fs.writeFileSync(path.join(dir, 'src', 'a.js'), 'a2\n');
  const out = run(AUTOPILOT, [write(dir, '.claude/autopilot/r.md', autopilotReport({ evidence: '- npm test passes — verified', heading: 'council section' }))], dir);
  assert.equal(out.status, 1);
  assert.match(out.stdout, /verified but quotes no output/);
  assert.match(out.stdout, /code-review is used but quotes no heading/);
});

test('autopilot: What changed is compared with the tree in both directions, and commits since base fail', () => {
  const dir = repo();
  const base = git(dir, 'rev-parse', 'HEAD');
  fs.writeFileSync(path.join(dir, 'src', 'b.js'), 'b2\n');
  write(dir, 'src/new.js', 'n\n');
  const out = run(AUTOPILOT, [write(dir, '.claude/autopilot/r.md', autopilotReport()), '--base', base], dir);
  assert.equal(out.status, 1);
  assert.match(out.stdout, /src\/b\.js changed in the tree but is not listed/);
  assert.match(out.stdout, /src\/new\.js changed in the tree but is not listed/);
  assert.match(out.stdout, /src\/a\.js is listed but has no change/);
  git(dir, 'add', '.');
  git(dir, 'commit', '-q', '-m', 'sneaky');
  const committed = run(AUTOPILOT, [write(dir, '.claude/autopilot/r.md', autopilotReport({ changed: 'none' })), '--base', base], dir);
  assert.match(committed.stdout, /1 commit\(s\) since base .*autopilot never commits/);
});

test('autopilot: assumptions need file:line or "no precedent found"; bad usage exits 2', () => {
  const dir = repo();
  fs.writeFileSync(path.join(dir, 'src', 'a.js'), 'a2\n');
  const out = run(AUTOPILOT, [write(dir, '.claude/autopilot/r.md', autopilotReport({ why: 'matches conventions' }))], dir);
  assert.match(out.stdout, /Assumptions: row 1 cites no file:line/);
  const ok = run(AUTOPILOT, [write(dir, '.claude/autopilot/r.md', autopilotReport({ why: 'no precedent found; cheapest to reverse' }))], dir);
  assert.equal(ok.status, 0, ok.stdout);
  assert.equal(run(AUTOPILOT, [], dir).status, 2);
  assert.equal(run(AUTOPILOT, [path.join(dir, 'missing.md')], dir).status, 2);
});

test('autopilot: outside a git tree the git check is reported as not run', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'report-check-nogit-'));
  made.push(dir);
  const out = run(AUTOPILOT, [write(dir, 'r.md', autopilotReport())], dir);
  assert.equal(out.status, 0, out.stdout);
  assert.match(out.stdout, /git: not run/);
});

const coderReport = (o = {}) => `## Status
${o.status ?? 'DONE'}
## What changed
${o.changed ?? '- `src/a.js` — retry on 503'}
## Verification
${o.verification ?? '- `npm test -- retry` → `3 passed` — verified'}
## Assumptions
none
## Found along the way
- none
`;

test('goal-runner: snapshot then report attributes exactly the task\'s changes', () => {
  const dir = repo();
  fs.writeFileSync(path.join(dir, 'src', 'b.js'), 'earlier task\n');
  const snap = path.join(dir, '.claude/goal-runner/roadmap/task-2-before.json');
  const s = run(GOAL_RUNNER, ['snapshot', snap], dir);
  assert.equal(s.status, 0, s.stderr);
  assert.match(s.stdout, /snapshot: 1 dirty file/);
  fs.writeFileSync(path.join(dir, 'src', 'a.js'), 'task 2\n');
  const report = write(dir, '.claude/goal-runner/roadmap/task-2-report.md', coderReport());
  const ok = run(GOAL_RUNNER, ['report', report, '--since', snap], dir);
  assert.equal(ok.status, 0, ok.stdout);
  assert.match(ok.stdout, /PASS \(1 file\(s\) changed since the snapshot\)/);
  fs.writeFileSync(path.join(dir, 'src', 'b.js'), 'task 2 touched this too\n');
  const bad = run(GOAL_RUNNER, ['report', report, '--since', snap], dir);
  assert.equal(bad.status, 1);
  assert.match(bad.stdout, /src\/b\.js changed during the task but is not listed/);
});

test('goal-runner: a fabricated file, DONE with an unverified line, and a commit during the task fail', () => {
  const dir = repo();
  const snap = path.join(dir, '.claude/goal-runner/r/before.json');
  run(GOAL_RUNNER, ['snapshot', snap], dir);
  fs.writeFileSync(path.join(dir, 'src', 'a.js'), 'x\n');
  const report = write(dir, '.claude/goal-runner/r/report.md', coderReport({
    changed: '- `src/a.js` — x\n- `src/ghost.js` — never written',
    verification: '- `npm test` → `3 passed` — verified\n- manual check — not run: no device',
  }));
  const out = run(GOAL_RUNNER, ['report', report, '--since', snap], dir);
  assert.equal(out.status, 1);
  assert.match(out.stdout, /src\/ghost\.js is listed but did not change/);
  assert.match(out.stdout, /is DONE but verification line\(s\) 2 are not verified/);
  git(dir, 'commit', '-qam', 'coder committed');
  const moved = run(GOAL_RUNNER, ['report', report, '--since', snap], dir);
  assert.match(moved.stdout, /HEAD moved .* the coder never commits/);
  const concerns = write(dir, '.claude/goal-runner/r/report2.md', coderReport({ status: 'BLOCKED: no API key', changed: 'none', verification: 'none' }));
  assert.equal(run(GOAL_RUNNER, ['report', concerns], dir).status, 0);
  const badStatus = write(dir, '.claude/goal-runner/r/report3.md', coderReport({ status: 'Finished!' }));
  assert.match(run(GOAL_RUNNER, ['report', badStatus], dir).stdout, /"Finished!" is not DONE/);
});

test('goal-runner: next names the step to resume at from the ledger', () => {
  const dir = repo();
  const ledger = (lines) => write(dir, '.claude/goal-runner/r/progress.md', `# ROADMAP.md\n${lines.join('\n')}\n`);
  const next = (lines) => run(GOAL_RUNNER, ['next', ledger(lines)], dir).stdout.trim();
  assert.match(next([]), /no task in flight/);
  assert.match(next(['Task 1: started (BASE abc1234)', 'Task 1: complete (12 passed)']), /no task in flight/);
  assert.match(next(['Task 2: started (BASE abc1234)']), /Task 2 at code/);
  assert.match(next(['Task 2: started', 'Task 2: coded (DONE)']), /at report check/);
  assert.match(next(['Task 2: coded (DONE)', 'Task 2: report check FAIL (3 problems)']), /at report correction 1\/2/);
  assert.match(next(['Task 2: coded (DONE)', 'Task 2: report check FAIL', 'Task 2: report check FAIL', 'Task 2: report check FAIL']), /BLOCKED \(the report failed/);
  assert.match(next(['Task 2: coded (DONE)', 'Task 2: report check PASS']), /at review/);
  assert.match(next(['Task 2: report check PASS', 'Task 2: reviewed (2 blockers)']), /at fix round 1\/2/);
  assert.match(next(['Task 2: reviewed (1 blocker)', 'Task 2: fix round 1/2 (null check)']), /at report check/);
  assert.match(next(['Task 2: fix round 1/2', 'Task 2: fix round 2/2', 'Task 2: reviewed (1 blocker)']), /BLOCKED \(two fix rounds/);
  assert.match(next(['Task 2: reviewed (0 blockers)']), /at regression/);
  assert.match(next(['Task 2: reviewed (0 blockers)', 'Task 2: regression (12 passed, baseline 12)', 'Ruling: keep X — why — cost']), /at close-out/);
  const unknown = run(GOAL_RUNNER, ['next', ledger(['Task 3: pondering'])], dir);
  assert.equal(unknown.status, 3);
  assert.equal(run(GOAL_RUNNER, ['bogus', 'x'], dir).status, 2);
});

const TASK_EXECUTOR = path.join(__dirname, '..', 'skills', 'task-executor', 'scripts', 'check-final.mjs');

const finalTurn = (o = {}) => `## Goal
Add --json to the list command.

## Current understanding
\`src/a.js\` holds the list command.

## Files to inspect
_(none yet)_

## Plan
1. test for --json → red
2. implement → green

## Progress
${o.progress ?? '- [x] test for --json → red — `node --test` → `1 failed`\n- [x] implement → green — `node --test` → `1 passed`'}

## Risks
${o.risks ?? '_(none yet)_'}

## Assumptions
${o.assumptions ?? '_(none yet)_'}

## Requirements
| # | Requirement (task text, quoted) | Evidence (test name / command → output / file:line) | Status |
|---|---|---|---|
| 1 | "add --json" | \`node --test\` → \`1 passed\` | ${o.status ?? 'met'} |

Changed \`src/a.js\`; run \`node --test\`.
`;

test('task-executor: a complete final turn that mentions every changed file passes', () => {
  const dir = repo();
  const base = git(dir, 'rev-parse', 'HEAD');
  fs.writeFileSync(path.join(dir, 'src', 'a.js'), 'a2\n');
  const out = run(TASK_EXECUTOR, [write(dir, '.claude/task-executor/final.md', finalTurn()), '--base', base], dir);
  assert.equal(out.status, 0, out.stdout);
  assert.match(out.stdout, /^report-check: PASS \(git: 1 changed file/);
});

test('task-executor: unticked steps, claimed evidence, open assumptions and a missing header fail', () => {
  const dir = repo();
  const text = finalTurn({
    progress: '- [x] test for --json → red — tests pass\n- [ ] implement → green\n- [x] ~~old step~~ dropped: merged into step 2\n- [x] wiring — no automated signal: the flag shows in --help',
    assumptions: '- the flag needs no short alias',
  }).replace('## Files to inspect\n_(none yet)_\n', '');
  const out = run(TASK_EXECUTOR, [write(dir, '.claude/task-executor/f.md', text)], dir);
  assert.equal(out.status, 1);
  assert.match(out.stdout, /step 1 is ticked without a quoted command and its quoted output/);
  assert.match(out.stdout, /step 2 is unticked in the final turn/);
  assert.doesNotMatch(out.stdout, /step 3|step 4/);
  assert.match(out.stdout, /Assumptions: item 1 is still open/);
  assert.match(out.stdout, /heading "## Files to inspect" is missing/);
  const scoped = run(TASK_EXECUTOR, [write(dir, '.claude/task-executor/f.md', finalTurn({ assumptions: '- a -j alias: out of scope, noted in Risks' }))], dir);
  assert.equal(scoped.status, 0, scoped.stdout);
});

test('task-executor: requirements need evidence; a deviation needs a Deviation line; unmentioned changes and commits fail', () => {
  const dir = repo();
  const base = git(dir, 'rev-parse', 'HEAD');
  const dev = run(TASK_EXECUTOR, [write(dir, '.claude/task-executor/f.md', finalTurn({ status: 'deviation' }))], dir);
  assert.match(dev.stdout, /row 1 is a deviation but Risks has no "Deviation:" line/);
  const devOk = run(TASK_EXECUTOR, [write(dir, '.claude/task-executor/f.md', finalTurn({ status: 'deviation', risks: '- Deviation: kept the old key — callers need it — revert one line' }))], dir);
  assert.equal(devOk.status, 0, devOk.stdout);
  const bare = finalTurn().replace('`node --test` → `1 passed` | met', 'tests pass | met');
  assert.match(run(TASK_EXECUTOR, [write(dir, '.claude/task-executor/f.md', bare)], dir).stdout, /row 1 is met but its evidence names no command/);
  fs.writeFileSync(path.join(dir, 'src', 'b.js'), 'drive-by\n');
  const sneaky = run(TASK_EXECUTOR, [write(dir, '.claude/task-executor/f.md', finalTurn()), '--base', base], dir);
  assert.match(sneaky.stdout, /src\/b\.js changed in the tree but the final turn never mentions it/);
  git(dir, 'commit', '-qam', 'committed');
  assert.match(run(TASK_EXECUTOR, [write(dir, '.claude/task-executor/f.md', finalTurn()), '--base', base], dir).stdout, /1 commit\(s\) since base .*the user owns commits/);
  assert.equal(run(TASK_EXECUTOR, [], dir).status, 2);
});

test('a report or final turn that quotes a check result before the check ran fails', () => {
  const dir = repo();
  fs.writeFileSync(path.join(dir, 'src', 'a.js'), 'a2\n');
  const pre = autopilotReport() + '## Report check\nreport-check: PASS (git: 1 changed file(s) compared)\n';
  const a = run(AUTOPILOT, [write(dir, '.claude/autopilot/r.md', pre)], dir);
  assert.equal(a.status, 1);
  assert.match(a.stdout, /Report check: it already quotes a report-check result/);
  const placeholder = autopilotReport() + "## Report check\n<the checker's first line, verbatim, and the round it passed on>\n";
  assert.equal(run(AUTOPILOT, [write(dir, '.claude/autopilot/r.md', placeholder)], dir).status, 0);
  const t = run(TASK_EXECUTOR, [write(dir, '.claude/task-executor/f.md', finalTurn() + '\nreport-check: PASS (git: 1 changed file(s) checked)\n')], dir);
  assert.equal(t.status, 1);
  assert.match(t.stdout, /Turn: it already quotes a report-check result/);
});
