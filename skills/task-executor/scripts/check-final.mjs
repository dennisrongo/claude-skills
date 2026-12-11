#!/usr/bin/env node
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';

const HEADINGS = ['Goal', 'Current understanding', 'Files to inspect', 'Plan', 'Progress', 'Risks', 'Assumptions', 'Requirements'];
const PLACEHOLDERS = ['<one short paragraph', '<what is now known', 'path/to/file1.ext', 'Risk or open question', 'Assumption being relied on that has NOT', 'Completed step (with one-line evidence', 'Pending step', '<command>', '<observed output>', '<what you observed>'];
const SCRATCH = ['.claude/task-executor/', '.claude/autopilot/', '.claude/goal-runner/', '.claude/handoffs/', '.claude/design-briefs/', '.claude/worktrees/'];
const STATUSES = ['met', 'gap', 'deviation'];

const usage = () => {
  process.stderr.write('usage: check-final.mjs <final-turn.md> [--repo <dir>] [--base <sha>]\n');
  process.exit(2);
};
const args = process.argv.slice(2);
const opt = (name) => {
  const i = args.indexOf(name);
  if (i < 0) return undefined;
  const value = args[i + 1];
  if (value === undefined || value.startsWith('--')) usage();
  args.splice(i, 2);
  return value;
};
const repoArg = opt('--repo');
const base = opt('--base');
if (args.length !== 1) usage();
let text;
try {
  text = fs.readFileSync(path.resolve(args[0]), 'utf8').replace(/\r\n/g, '\n');
} catch (error) {
  process.stderr.write(`check-final: cannot read ${args[0]}: ${error.code ?? error.message}\n`);
  process.exit(2);
}

const problems = [];
const problem = (where, what) => problems.push(`${where}: ${what}`);

const sections = new Map();
const order = [];
let current;
let inFence = false;
for (const line of text.split('\n')) {
  if (/^\s*(```|~~~)/.test(line)) inFence = !inFence;
  const heading = !inFence && /^## (.+?)\s*$/.exec(line);
  if (heading) {
    order.push((current = heading[1]));
    sections.set(current, []);
  } else if (current !== undefined) sections.get(current).push(line);
}
for (const name of HEADINGS) if (!sections.has(name)) problem(name, `heading "## ${name}" is missing`);
const known = order.filter((name) => HEADINGS.includes(name));
if (known.join('|') !== HEADINGS.filter((name) => sections.has(name)).join('|')) problem('Turn', `headings are out of order: ${known.join(' → ')}`);
for (const name of order) if (!HEADINGS.includes(name) && name !== 'Report check') problem(name, 'unknown heading; the final turn has exactly the eight headers');
for (const token of PLACEHOLDERS) if (text.includes(token)) problem('Turn', `template text "${token}" was not replaced`);
if (/report-check: (PASS|FAIL)/.test(text)) problem('Turn', 'it already quotes a report-check result; the checker has not judged this text yet, so add its line only after it passes');

const body = (name) => (sections.get(name) ?? []).filter((line) => line.trim() !== '');
const empty = (name) => body(name).length === 0 || (body(name).length === 1 && /^(- )?_?\(?none( yet)?\)?\.?_?$/i.test(body(name)[0].trim()));

const progress = body('Progress').filter((line) => /^\s*[-*] \[[ xX]\]/.test(line));
if (sections.has('Progress') && progress.length === 0) problem('Progress', 'no checkbox lines');
progress.forEach((line, i) => {
  const item = line.replace(/^\s*[-*] \[[ xX]\]\s*/, '');
  if (/^\s*[-*] \[ \]/.test(line)) return problem('Progress', `step ${i + 1} is unticked in the final turn: ${item.slice(0, 70)}`);
  if (/^~~.+~~/.test(item)) return;
  const quotes = item.match(/`[^`]+`/g) ?? [];
  if (quotes.length < 2 && !/no automated signal: \S/.test(item)) problem('Progress', `step ${i + 1} is ticked without a quoted command and its quoted output: ${item.slice(0, 70)}`);
});

const risks = body('Risks').join('\n');
const rows = body('Requirements')
  .filter((line) => line.trim().startsWith('|') && !/^\|[\s:|-]+\|$/.test(line.trim()))
  .slice(1)
  .map((line) => line.trim().replace(/^\||\|$/g, '').split('|').map((cell) => cell.trim()));
if (sections.has('Requirements') && rows.length === 0) problem('Requirements', 'the table has no rows; one row per requirement in the task text');
rows.forEach((cells, i) => {
  const status = (cells[3] ?? '').toLowerCase();
  if (!STATUSES.includes(status)) return problem('Requirements', `row ${i + 1} status "${cells[3] ?? ''}" is not met / gap / deviation`);
  if (status === 'met' && /^(—|-|)$/.test(cells[2] ?? '')) problem('Requirements', `row ${i + 1} is met with no evidence`);
  if (status === 'met' && !/`[^`]+`|→|\b\w[\w.-]*:\d+/.test(cells[2] ?? '')) problem('Requirements', `row ${i + 1} is met but its evidence names no command, output or file:line`);
  if (status === 'deviation' && !/Deviation: \S/.test(risks)) problem('Requirements', `row ${i + 1} is a deviation but Risks has no "Deviation:" line`);
});

if (!empty('Assumptions')) {
  body('Assumptions').forEach((line, i) => {
    if (!/out[- ]of[- ]scope/i.test(line)) problem('Assumptions', `item ${i + 1} is still open in the final turn; confirm it, kill it, or justify it as out of scope`);
  });
}

const git = (cwd, ...gitArgs) => {
  const run = spawnSync('git', gitArgs, { cwd, encoding: 'utf8' });
  return run.status === 0 ? run.stdout : undefined;
};
const repo = path.resolve(repoArg ?? process.cwd());
const top = git(repo, 'rev-parse', '--show-toplevel')?.trim();
let note;
if (top === undefined) {
  if (repoArg !== undefined || base !== undefined) problem('Git', `${repo} is not a git work tree`);
  note = 'git: not run (not a git work tree)';
} else {
  if (base !== undefined) {
    const count = git(top, 'rev-list', '--count', `${base}..HEAD`);
    if (count === undefined) problem('Git', `base ${base} is not a commit in this repository`);
    else if (Number(count) > 0) problem('Git', `${count.trim()} commit(s) since base ${base}; the user owns commits`);
  }
  const changed = [];
  for (const line of (git(top, 'status', '--porcelain', '--untracked-files=all') ?? '').split('\n')) {
    if (line.length < 4) continue;
    const file = line.slice(3).split(' -> ').pop().replace(/^"|"$/g, '');
    if (!SCRATCH.some((dir) => file.startsWith(dir))) changed.push(file);
  }
  for (const file of changed) if (!text.includes(file) && !text.includes(path.basename(file))) problem('Git', `${file} changed in the tree but the final turn never mentions it`);
  note = `git: ${changed.length} changed file(s) checked${base === undefined ? '' : `, commits since ${base} counted`}`;
}

if (problems.length === 0) {
  process.stdout.write(`report-check: PASS (${note})\n`);
  process.exit(0);
}
process.stdout.write(`report-check: FAIL (${problems.length} problem${problems.length === 1 ? '' : 's'})\n${problems.map((p) => `- ${p}`).join('\n')}\n`);
process.exit(1);
