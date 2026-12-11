#!/usr/bin/env node
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';

const HEADINGS = ['Outcome', 'Requirements', 'What changed', 'Evidence', 'Review outcome', 'Skills used', 'Assumptions', 'Found along the way', 'Your move'];
const PLACEHOLDERS = ['<one sentence', '<caveat>', '<decision needed>', '"<quoted>"', '<observed evidence>', '<file>', '<why>', '<command>', '<quoted output>', '<fact>', '<what breaks if wrong>', '<increment>', '<quoted failing line>', '<quoted summary>', '<lenses run', '<name>', '<evidence>', '<path>', '<heading>', '<comma-separated', '<q>', '<choice>', '<blast radius>', '<adjacent problem', '<paste-ready'];
const SCRATCH = ['.claude/autopilot/', '.claude/goal-runner/', '.claude/handoffs/', '.claude/design-briefs/', '.claude/worktrees/'];
const STATUSES = ['met', 'gap', 'deviation'];
const TAG = /\s[—-]\s*(verified|inferred from \S.*|assumed \(.+\)|not run(: \S.*| \(.+\))?)\s*$/;

const usage = () => {
  process.stderr.write('usage: check-report.mjs <report.md> [--repo <dir>] [--base <sha>]\n');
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
const reportPath = path.resolve(args[0]);
let text;
try {
  text = fs.readFileSync(reportPath, 'utf8').replace(/\r\n/g, '\n');
} catch (error) {
  process.stderr.write(`check-report: cannot read ${args[0]}: ${error.code ?? error.message}\n`);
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
    current = heading[1];
    order.push(current);
    sections.set(current, []);
  } else if (current !== undefined) sections.get(current).push(line);
}

for (const name of HEADINGS) if (!sections.has(name)) problem(name, 'heading "## ' + name + '" is missing');
const known = order.filter((name) => HEADINGS.includes(name));
if (known.join('|') !== HEADINGS.filter((name) => sections.has(name)).join('|')) problem('Report', `headings are out of order: ${known.join(' → ')}`);
for (const name of order) if (!HEADINGS.includes(name) && name !== 'Report check') problem(name, 'unknown heading; keep the template headings verbatim');

for (const token of PLACEHOLDERS) if (text.includes(token)) problem('Report', `template placeholder ${token}${token.endsWith('>') || token.endsWith('"') ? '' : '…>'} was not replaced`);
if (/report-check: (PASS|FAIL)/.test(text)) problem('Report check', 'it already quotes a report-check result; the checker has not judged this text yet, so fill the section only after it passes');

const body = (name) => (sections.get(name) ?? []).filter((line) => line.trim() !== '');
const rows = (name) =>
  body(name)
    .filter((line) => line.trim().startsWith('|'))
    .map((line) => line.trim().replace(/^\||\|$/g, '').split('|').map((cell) => cell.trim()))
    .slice(2);
const isNone = (name) => body(name).length === 1 && /^_?none\.?_?$/i.test(body(name)[0].replace(/^- /, '').trim());

const outcome = (body('Outcome')[0] ?? '').trim().replace(/\.$/, '');
let outcomeKind;
if (/^done$/i.test(outcome)) outcomeKind = 'done';
else if (/^done-with-caveats: \S/.test(outcome)) outcomeKind = 'caveats';
else if (/^hard-stopped at Phase [0-5]: \S/.test(outcome)) outcomeKind = 'stopped';
else if (sections.has('Outcome')) problem('Outcome', `"${outcome}" is not "done", "done-with-caveats: <caveat>" or "hard-stopped at Phase <n>: <decision needed>"`);
const notDone = [];

const requirements = rows('Requirements');
if (sections.has('Requirements') && requirements.length === 0 && outcomeKind !== 'stopped') problem('Requirements', 'the table has no rows; one row per acceptance criterion');
requirements.forEach((cells, i) => {
  const status = (cells[3] ?? '').toLowerCase();
  if (!STATUSES.includes(status)) problem('Requirements', `row ${i + 1} status "${cells[3] ?? ''}" is not met / gap / deviation`);
  if (status === 'met' && /^(—|-|)$/.test(cells[2] ?? '')) problem('Requirements', `row ${i + 1} is met with no evidence`);
  if (status && status !== 'met') notDone.push(`Requirements row ${i + 1} is ${status}`);
});

const evidence = body('Evidence').filter((line) => /^\s*[-*] /.test(line));
if (sections.has('Evidence') && evidence.length === 0 && !isNone('Evidence') && outcomeKind !== 'stopped') problem('Evidence', 'no evidence lines');
evidence.forEach((line, i) => {
  const tag = TAG.exec(line);
  if (!tag) return problem('Evidence', `line ${i + 1} ends without a tag (verified / inferred from … / assumed (…) / not run): ${line.trim().slice(0, 80)}`);
  if (tag[1] === 'verified' && !/`[^`]+`/.test(line)) problem('Evidence', `line ${i + 1} is verified but quotes no output in backticks`);
  if (tag[1] !== 'verified') notDone.push(`Evidence line ${i + 1} is ${tag[1].startsWith('not run') ? 'not run' : tag[1].split(' ')[0]}`);
});

const skills = rows('Skills used');
skills.forEach((cells) => {
  const [name, , , result = '', section = ''] = cells;
  const kind = result.toLowerCase().split(/\s/)[0];
  if (!['used', 'skipped', 'absent'].includes(kind)) return problem('Skills used', `${name} result "${result}" is not used / skipped / absent → fallback`);
  if (kind === 'used' && !/"[^"]+"/.test(section)) problem('Skills used', `${name} is used but quotes no heading from the file it opened`);
  if (kind === 'skipped') notDone.push(`${name} was skipped`);
});
if (sections.has('Skills used') && !body('Skills used').some((line) => /^Predicates false:/.test(line.trim()))) problem('Skills used', 'the "Predicates false:" line is missing');

if (!isNone('Assumptions')) {
  rows('Assumptions').forEach((cells, i) => {
    const why = cells[2] ?? '';
    if (!/[\w./-]+:\d+/.test(why) && !/no precedent found/i.test(why)) problem('Assumptions', `row ${i + 1} cites no file:line and does not say "no precedent found"`);
    if (!cells[3] || /^(—|-)$/.test(cells[3])) problem('Assumptions', `row ${i + 1} has no blast radius`);
  });
}

if (sections.has('Your move') && !body('Your move').some((line) => /^\s*```/.test(line))) problem('Your move', 'no fenced command block');

if (outcomeKind === 'done' && notDone.length > 0) problem('Outcome', `is "done" but ${notDone.join('; ')}; say done-with-caveats with the caveat in the same sentence`);
if (outcomeKind === 'caveats' && notDone.some((item) => item.endsWith('was skipped')) && !/skipped/.test(outcome)) problem('Outcome', 'a skill was skipped; the caveat must name it ("skipped <skill>")');

const git = (cwd, ...gitArgs) => {
  const run = spawnSync('git', gitArgs, { cwd, encoding: 'utf8' });
  return run.status === 0 ? run.stdout : undefined;
};
const repo = path.resolve(repoArg ?? process.cwd());
const top = git(repo, 'rev-parse', '--show-toplevel')?.trim();
const checks = [];
if (top === undefined) {
  if (repoArg !== undefined || base !== undefined) problem('Git', `${repo} is not a git work tree`);
  else checks.push('git: not run (not a git work tree)');
} else {
  const scratch = (file) => SCRATCH.some((dir) => file.startsWith(dir));
  const changed = new Set();
  for (const line of (git(top, 'status', '--porcelain', '--untracked-files=all') ?? '').split('\n')) {
    if (line.length < 4) continue;
    const file = line.slice(3).split(' -> ').pop().replace(/^"|"$/g, '');
    if (!scratch(file)) changed.add(file);
  }
  if (base !== undefined) {
    const count = git(top, 'rev-list', '--count', `${base}..HEAD`);
    if (count === undefined) problem('Git', `base ${base} is not a commit in this repository`);
    else if (Number(count) > 0) problem('Git', `${count.trim()} commit(s) since base ${base}; autopilot never commits`);
  }
  const listed = new Set();
  for (const line of body('What changed')) {
    const file = /^\s*[-*] `([^`]+)`/.exec(line)?.[1];
    if (file) listed.add(file.replace(/^\.\//, ''));
  }
  if (!isNone('What changed') || changed.size > 0) {
    for (const file of changed) if (!listed.has(file)) problem('What changed', `${file} changed in the tree but is not listed`);
    for (const file of listed) if (!changed.has(file)) problem('What changed', `${file} is listed but has no change in the tree`);
  }
  checks.push(`git: ${changed.size} changed file(s) compared${base === undefined ? '' : `, commits since ${base} counted`}`);
}

if (problems.length === 0) {
  process.stdout.write(`report-check: PASS (${[...checks].join('; ') || 'no git checks'})\n`);
  process.exit(0);
}
process.stdout.write(`report-check: FAIL (${problems.length} problem${problems.length === 1 ? '' : 's'})\n${problems.map((p) => `- ${p}`).join('\n')}\n`);
process.exit(1);
