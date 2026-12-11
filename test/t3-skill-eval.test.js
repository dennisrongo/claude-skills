'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { pathToFileURL } = require('node:url');

const WORKFLOW = path.join(__dirname, '..', 'tools', 't3', 'skill-eval.mjs');

const made = [];
test.after(() => made.forEach((dir) => fs.rmSync(dir, { recursive: true, force: true })));

class Stop extends Error {}

const eff = (run) => ({
  run,
  *[Symbol.iterator]() {
    return yield this;
  },
});
const Effect = {
  gen: (body) =>
    eff(async () => {
      const it = body();
      let step = it.next();
      while (!step.done) step = it.next(await step.value.run());
      return step.value;
    }),
  promise: (thunk) => eff(thunk),
  sync: (thunk) => eff(async () => thunk()),
  all: (effects) => eff(() => Promise.all(effects.map((e) => e.run()))),
};
const schema = (name) => (...args) => ({ schema: name, args });
const Schema = new Proxy({ String: { schema: 'String' }, Boolean: { schema: 'Boolean' } }, {
  get: (target, key) => target[key] ?? schema(key),
});
const Option = { isSome: (o) => o._tag === 'Some' };

const harness = (script) => {
  const calls = [];
  const T3 = {
    workflow: (name, options, body) => ({ name, ...options, body }),
    title: (value) => eff(async () => calls.push({ kind: 'title', value })),
    tags: (value) => eff(async () => calls.push({ kind: 'tags', value })),
    stop: (reason) => eff(async () => {
      throw new Stop(reason);
    }),
    step: (name, options, effect) =>
      eff(async () => {
        const value = await effect.run();
        calls.push({ kind: 'step', name, value });
        return value;
      }),
    ask: (name, options) =>
      eff(async () => {
        calls.push({ kind: 'ask', name, options });
        return script.answer ?? { _tag: 'Some', value: { choice: 'accept' } };
      }),
  };
  const agent = (name, options) => {
    calls.push({ kind: 'agent', name, options });
    return script.agents[name](options);
  };
  T3.agent = Object.assign((name, options) => eff(async () => ({ value: agent(name, options), thread: { threadId: `t-${name}` } })), {
    try: (name, options) =>
      eff(async () => {
        const value = agent(name, options);
        return value === undefined ? { outcome: 'failed', reason: 'it died' } : { outcome: 'done', value, thread: { threadId: `t-${name}` } };
      }),
  });
  return { T3, calls };
};

const load = async (T3) => {
  Object.assign(globalThis, { T3, Effect, Schema, Option });
  return (await import(`${pathToFileURL(WORKFLOW).href}?${Math.random()}`)).default;
};

const repo = (testScript = 'node -e "console.log(\'5 passed\')"') => {
  const dir = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 't3-eval-')));
  made.push(dir);
  const git = (...args) => assert.equal(spawnSync('git', args, { cwd: dir }).status, 0);
  git('init', '-q', '-b', 'main');
  git('config', 'user.email', 'test@example.invalid');
  git('config', 'user.name', 'Test');
  fs.mkdirSync(path.join(dir, 'skills', 'demo'), { recursive: true });
  fs.writeFileSync(path.join(dir, 'skills', 'demo', 'SKILL.md'), 'OLD RULES\n');
  fs.writeFileSync(path.join(dir, 'package.json'), JSON.stringify({ scripts: { test: testScript } }));
  git('add', '.');
  git('commit', '-q', '-m', 'init');
  return dir;
};

const plan = (report) => ({ steps: ['read the code'], commands: ['npm test'], report });
const payload = (project) => ({ project, skill: 'demo', task: 'add a flag', expect: 'the report ends with a report-check line' });

test('skill-eval: blind judge, labels mapped back, quotes verified, human asked', async () => {
  const dir = repo();
  fs.writeFileSync(path.join(dir, 'skills', 'demo', 'SKILL.md'), 'NEW RULES\n');
  const agents = {
    'without-change': () => plan('Done.'),
    'with-change': () => plan('Done.\nReport check: PASS'),
    judge: (o) => {
      const xHasIt = o.brief.split('## Output Y')[0].includes('Report check: PASS');
      return { shows: xHasIt ? 'X' : 'Y', quotes: [{ from: xHasIt ? 'X' : 'Y', text: 'Report check: PASS' }], regressions: [], reasoning: 'r' };
    },
  };
  const { T3, calls } = harness({ agents });
  const def = await load(T3);
  assert.equal(def.name, 'skill-eval');
  const result = await def.body(payload(dir), { id: 'r1' }).run();
  assert.equal(result.observed, 'yes');
  assert.equal(result.quotesVerified, true);
  assert.equal(result.tests, 'npm test passed');
  assert.deepEqual(result.quotes, [{ from: 'with-change', text: 'Report check: PASS' }]);
  assert.equal(result.decision.choice, 'accept');
  const briefs = Object.fromEntries(calls.filter((c) => c.kind === 'agent').map((c) => [c.name, c.options]));
  assert.match(briefs['without-change'].brief, /OLD RULES/);
  assert.doesNotMatch(briefs['without-change'].brief, /NEW RULES/);
  assert.match(briefs['with-change'].brief, /NEW RULES/);
  assert.equal(briefs['with-change'].workspace.type, 'worktree');
  assert.doesNotMatch(briefs.judge.brief, /with-change|without-change|OLD RULES|NEW RULES/);
  assert.ok(calls.some((c) => c.kind === 'ask' && /observed = yes/.test(c.options.title)));
});

test('skill-eval: invented quotes get one re-judge, then are reported unverified', async () => {
  const dir = repo();
  fs.writeFileSync(path.join(dir, 'skills', 'demo', 'SKILL.md'), 'NEW RULES\n');
  const bad = () => ({ shows: 'both', quotes: [{ from: 'X', text: 'a sentence nobody wrote' }], regressions: ['slower'], reasoning: 'r' });
  const { T3, calls } = harness({ agents: { 'without-change': () => plan('A'), 'with-change': () => plan('B'), judge: bad, 'judge-again': (o) => {
    assert.match(o.brief, /were not found word for word/);
    return bad();
  } } });
  const result = await (await load(T3)).body(payload(dir), { id: 'r2' }).run();
  assert.equal(result.observed, 'not distinguishing');
  assert.equal(result.quotesVerified, false);
  assert.ok(calls.some((c) => c.kind === 'agent' && c.name === 'judge-again'));
  assert.ok(calls.some((c) => c.kind === 'ask' && /some quotes unverified/.test(c.options.title)));
});

test('skill-eval: an unchanged skill stops before any agent; a failing suite is surfaced, not hidden', async () => {
  const same = repo();
  const { T3, calls } = harness({ agents: {} });
  await assert.rejects((await load(T3)).body(payload(same), { id: 'r3' }).run(), (e) => e instanceof Stop && /nothing to compare/.test(e.message));
  assert.equal(calls.filter((c) => c.kind === 'agent').length, 0);

  const red = repo('node -e "console.log(\'1 failed\'); process.exit(1)"');
  fs.writeFileSync(path.join(red, 'skills', 'demo', 'SKILL.md'), 'NEW RULES\n');
  const h = harness({
    answer: { _tag: 'Some', value: { choice: 'reject', reason: 'suite red' } },
    agents: { 'without-change': () => plan('A'), 'with-change': () => plan('B'), judge: () => ({ shows: 'neither', quotes: [], regressions: [], reasoning: 'r' }) },
  });
  const result = await (await load(h.T3)).body(payload(red), { id: 'r4' }).run();
  assert.match(result.tests, /npm test failed:[\s\S]*1 failed/);
  assert.equal(result.observed, 'no');
  assert.deepEqual(result.decision, { choice: 'reject', reason: 'suite red' });
  assert.ok(h.calls.some((c) => c.kind === 'ask' && /npm test FAILED/.test(c.options.title)));
});

test('skill-eval: a new skill compares against no skill; a judge that fails stops the run', async () => {
  const dir = repo();
  fs.mkdirSync(path.join(dir, 'skills', 'fresh'));
  fs.writeFileSync(path.join(dir, 'skills', 'fresh', 'SKILL.md'), 'FRESH\n');
  const { T3, calls } = harness({ agents: { 'without-change': () => plan('A'), 'with-change': () => plan('B'), judge: () => undefined } });
  await assert.rejects((await load(T3)).body({ ...payload(dir), skill: 'fresh' }, { id: 'r5' }).run(), (e) => e instanceof Stop && /the judge failed/.test(e.message));
  const baseline = calls.find((c) => c.name === 'without-change').options.brief;
  assert.match(baseline, /Work as you normally would, with no skill/);
  assert.doesNotMatch(baseline, /## Skill text/);
});
