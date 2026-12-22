'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const HOOK = path.join(__dirname, '..', 'skills', 'tidy-up', 'scripts', 'tidy-check.js');
const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'tidy-check-'));
test.after(() => fs.rmSync(dir, { recursive: true, force: true }));

const says = (text) => ({ type: 'assistant', message: { content: [{ type: 'text', text }] } });
const runs = (command) => ({
  type: 'assistant',
  message: { content: [{ type: 'tool_use', name: 'Bash', input: { command } }] },
});
const blocked = (entries, extra = {}) => {
  const transcript = path.join(dir, 'session.jsonl');
  fs.writeFileSync(transcript, entries.map((e) => JSON.stringify(e)).join('\n'));
  const run = spawnSync(process.execPath, [HOOK], {
    input: JSON.stringify({ transcript_path: transcript, ...extra }),
    encoding: 'utf8',
  });
  assert.equal(run.status, 0, run.stderr);
  return run.stdout !== '' && JSON.parse(run.stdout).decision === 'block';
};

test('tidy-check accepts the report as a label or as a heading', () => {
  for (const title of ['Tidy:', '**Tidy:**', '**Tidy**:', '## Tidy:', '## Tidy', '### **Tidy**', '## **Tidy:**', '## Tidy: nothing left']) {
    assert.equal(blocked([runs('mkdir out'), says(`Done.\n\n${title}\n- removed: out`)]), false, title);
  }
});

test('tidy-check sends back a changing turn whose text only mentions tidying', () => {
  for (const text of ['Done.', '## Tidy up steps\n- later', 'I will tidy: later', 'Tidy\n- no colon and no heading']) {
    assert.equal(blocked([runs('mkdir out'), says(text)]), true, text);
  }
});

test('tidy-check wants a new report when something changed after the last one', () => {
  const first = [runs('mkdir out'), says('## Tidy\n- removed: out')];
  assert.equal(blocked([...first, says('Any questions?')]), false);
  assert.equal(blocked([...first, runs('mkdir more'), says('Done.')]), true);
});

test('tidy-check lets read-only turns and the second stop through', () => {
  assert.equal(blocked([runs('git status'), says('Clean.')]), false);
  assert.equal(blocked([runs('mkdir out'), says('Done.')], { stop_hook_active: true }), false);
});
