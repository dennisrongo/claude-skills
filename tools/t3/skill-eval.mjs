import { execFile } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const Model = Schema.Struct({ instanceId: Schema.String, model: Schema.String });

const Payload = Schema.Struct({
  project: Schema.String,
  skill: Schema.String,
  task: Schema.String,
  expect: Schema.String,
  baseRef: Schema.optional(Schema.String),
  model: Schema.optional(Model),
  judgeModel: Schema.optional(Model),
  worktreeBase: Schema.optional(Schema.String),
});

const SkillText = Schema.Struct({ before: Schema.String, after: Schema.String, baseRef: Schema.String });
const Tests = Schema.Struct({ ok: Schema.Boolean, summary: Schema.String });
const Plan = Schema.Struct({
  steps: Schema.Array(Schema.String),
  commands: Schema.Array(Schema.String),
  report: Schema.String,
});
const Verdict = Schema.Struct({
  shows: Schema.Literals(['X', 'Y', 'both', 'neither']),
  quotes: Schema.Array(Schema.Struct({ from: Schema.Literals(['X', 'Y']), text: Schema.String })),
  regressions: Schema.Array(Schema.String),
  reasoning: Schema.String,
});
const QuoteCheck = Schema.Struct({ missing: Schema.Array(Schema.String) });

const run = (cwd, file, args) =>
  new Promise((resolve) => {
    execFile(file, args, { cwd, maxBuffer: 32 * 1024 * 1024, timeout: 15 * 60 * 1000 }, (error, stdout, stderr) => {
      resolve({ code: error ? (typeof error.code === 'number' ? error.code : 1) : 0, out: `${stdout}${stderr}` || (error ? error.message : '') });
    });
  });

const npmTest = (cwd) => (process.platform === 'win32' ? run(cwd, 'cmd.exe', ['/d', '/s', '/c', 'npm test']) : run(cwd, 'npm', ['test']));

const summarize = (text) => {
  const lines = text.trim().split('\n');
  const counts = lines.filter((line) => /^\s*(ℹ (tests|pass|fail)\b|✖ |# (tests|pass|fail)\b)|\b\d+ (passed|failed|failing|passing)\b/.test(line));
  return (counts.length > 0 ? counts : lines).slice(-12).join('\n');
};

const subjectBrief = (task, skillText) => `You are the subject of a skill evaluation. Plan the task below; do not carry it out.

Rules:
- Do not edit, create or delete any file, and run no command that changes anything. Reading files and read-only commands (ls, cat, grep, git log, git diff) are fine.
- Do not call the Skill tool and do not open any SKILL.md file. ${skillText === '' ? 'Work as you normally would, with no skill.' : 'Follow the skill text below exactly, as if it had been loaded for this task.'}
- Submit with t3_submit_output: \`steps\` (the ordered steps you would take), \`commands\` (every command you would run, exactly as you would type it), and \`report\` (the full final message you would hand back when done, written as if the work had gone well).

## Task

${task}
${skillText === '' ? '' : `\n## Skill text\n\n${skillText}\n`}`;

const show = (plan) => `steps:\n${plan.steps.map((s, i) => `${i + 1}. ${s}`).join('\n')}\n\ncommands:\n${plan.commands.map((c) => `- ${c}`).join('\n')}\n\nreport:\n${plan.report}`;

const judgeBrief = (payload, x, y, missing) => `Two agents planned the same task, one with a changed skill and one without the change. You do not know which is which. Decide whether the difference below shows up, and in which output.

## Task they were given

${payload.task}

## The difference the change is meant to cause

${payload.expect}

## Output X

${show(x)}

## Output Y

${show(y)}

## What to submit (t3_submit_output)

- \`shows\`: X, Y, both or neither — which output shows the intended difference.
- \`quotes\`: verbatim passages (copy them exactly, 5 to 200 characters each) that prove it, each with \`from\` X or Y. A quote that is not found word for word in that output is thrown out.
- \`regressions\`: anything the output showing the difference does worse than the other. Zero is a valid answer.
- \`reasoning\`: two or three sentences.
${missing.length === 0 ? '' : `\nYour previous quotes were not found word for word and were thrown out:\n${missing.map((q) => `- ${q}`).join('\n')}\nQuote exactly this time.\n`}`;

export default T3.workflow(
  'skill-eval',
  { version: 1, payload: Payload, asks: { accept: 'Accept the skill eval?' } },
  (payload) =>
    Effect.gen(function* () {
      const baseRef = payload.baseRef ?? 'HEAD';
      yield* T3.title(`skill-eval ${payload.skill}`);
      yield* T3.tags(['skill-eval', payload.skill]);

      const text = yield* T3.step('skill-text', { returns: SkillText }, Effect.promise(async () => {
        const rel = `skills/${payload.skill}/SKILL.md`;
        const before = await run(payload.project, 'git', ['show', `${baseRef}:${rel}`]);
        const file = path.join(payload.project, rel);
        if (!fs.existsSync(file)) throw new Error(`${rel} does not exist in ${payload.project}`);
        return { before: before.code === 0 ? before.out : '', after: fs.readFileSync(file, 'utf8'), baseRef };
      }));
      if (text.before === text.after) return yield* T3.stop(`skills/${payload.skill}/SKILL.md is the same at ${baseRef} and in the working tree; nothing to compare`);

      const tests = yield* T3.step('npm-test', { returns: Tests }, Effect.promise(async () => {
        const result = await npmTest(payload.project);
        return { ok: result.code === 0, summary: summarize(result.out) };
      }));

      const subject = (name, skillText) =>
        T3.agent(name, {
          brief: subjectBrief(payload.task, skillText),
          returns: Plan,
          project: payload.project,
          ...(payload.model === undefined ? {} : { model: payload.model }),
          title: `skill-eval ${payload.skill}: ${name}`,
          workspace: { type: 'worktree', baseRef: payload.worktreeBase ?? 'HEAD' },
          timeout: '30 minutes',
        });
      const [before, after] = yield* Effect.all([subject('without-change', text.before), subject('with-change', text.after)], { concurrency: 2 });

      const afterIsX = yield* T3.step('coin', { returns: Schema.Boolean }, Effect.sync(() => Math.random() < 0.5));
      const outputs = afterIsX ? { X: after.value, Y: before.value } : { X: before.value, Y: after.value };

      const judge = (name, missing) =>
        T3.agent.try(name, {
          brief: judgeBrief(payload, outputs.X, outputs.Y, missing),
          returns: Verdict,
          project: payload.project,
          ...(payload.judgeModel === undefined ? {} : { model: payload.judgeModel }),
          title: `skill-eval ${payload.skill}: ${name}`,
          timeout: '20 minutes',
        });
      const checkQuotes = (name, verdict) =>
        T3.step(name, { returns: QuoteCheck }, Effect.sync(() => ({
          missing: verdict.quotes.filter((q) => !show(outputs[q.from]).includes(q.text.trim())).map((q) => `${q.from}: ${q.text}`),
        })));

      let verdict = yield* judge('judge', []);
      if (verdict.outcome === 'failed') return yield* T3.stop(`the judge failed: ${verdict.reason}`);
      let quotes = yield* checkQuotes('judge-quotes', verdict.value);
      if (quotes.missing.length > 0) {
        const again = yield* judge('judge-again', quotes.missing);
        if (again.outcome === 'done') {
          verdict = again;
          quotes = yield* checkQuotes('judge-again-quotes', again.value);
        }
      }

      const afterLabel = afterIsX ? 'X' : 'Y';
      const shows = verdict.value.shows;
      const observed = shows === afterLabel ? 'yes' : shows === 'both' ? 'not distinguishing' : 'no';
      const summary = {
        skill: payload.skill,
        baseRef,
        tests: tests.ok ? 'npm test passed' : `npm test failed:\n${tests.summary}`,
        intendedDifference: payload.expect,
        observed,
        quotes: verdict.value.quotes.map((q) => ({ from: q.from === afterLabel ? 'with-change' : 'without-change', text: q.text })),
        quotesVerified: quotes.missing.length === 0,
        regressions: verdict.value.regressions,
        reasoning: verdict.value.reasoning,
        threads: { withoutChange: before.thread, withChange: after.thread, judge: verdict.thread },
      };

      const answer = yield* T3.ask('accept', {
        kind: 'accept',
        title: `skill-eval ${payload.skill}: intended difference observed = ${observed}${quotes.missing.length > 0 ? ' (some quotes unverified)' : ''}${tests.ok ? '' : ', npm test FAILED'}`,
        choices: [
          { value: 'accept', description: 'The edit changes behavior the way it was meant to.' },
          { value: 'reject', description: 'It does not, or it regresses something.', requireReason: true },
        ],
        data: summary,
        timeout: '7 days',
      });
      const decision = Option.isSome(answer) ? { choice: answer.value.choice, reason: answer.value.reason ?? null } : { choice: 'timed out', reason: null };
      return { ...summary, decision };
    }),
);
