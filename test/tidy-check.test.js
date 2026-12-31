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
const reasonFor = (entries, extra = {}) => {
  const transcript = path.join(dir, 'session.jsonl');
  fs.writeFileSync(transcript, entries.map((e) => JSON.stringify(e)).join('\n'));
  const run = spawnSync(process.execPath, [HOOK], {
    input: JSON.stringify({ transcript_path: transcript, ...extra }),
    encoding: 'utf8',
  });
  assert.equal(run.status, 0, run.stderr);
  if (run.stdout === '') return null;
  const { decision, reason } = JSON.parse(run.stdout);
  assert.equal(decision, 'block');
  return reason;
};
const blocked = (entries, extra) => reasonFor(entries, extra) !== null;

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
  assert.equal(blocked([runs('git -C "my repo" status'), says('Clean.')]), false);
  assert.equal(blocked([runs('git -C "my repo" -c user.name=x commit -m x'), says('Done.')]), true);
  assert.equal(blocked([runs('mkdir out'), says('Done.')], { stop_hook_active: true }), false);
});

const buildFolder = (name, ...inside) => {
  const folder = path.join(dir, name);
  fs.mkdirSync(folder, { recursive: true });
  fs.writeFileSync(path.join(folder, 'CACHEDIR.TAG'), '');
  for (const f of inside) fs.mkdirSync(path.join(dir, f), { recursive: true });
  return folder.replace(/\\/g, '/');
};

test('tidy-check wants a build folder outside a project deleted or named in the report', () => {
  const target = buildFolder('trial/target');
  const report = (line) => says(`Done.\n\nTidy:\n- ${line}`);
  for (const command of [
    `CARGO_TARGET_DIR=${target} cargo build`,
    `export CARGO_TARGET_DIR="${target}"; cargo test`,
    `$env:CARGO_TARGET_DIR = '${target}'; cargo build`,
    `cargo build --target-dir ${target}`,
  ]) {
    assert.match(reasonFor([runs(command), report('removed: none')]) || '', /trial.target \(build folder\)/, command);
    assert.equal(blocked([runs(command), report('removed: none')], { stop_hook_active: true }), false);
    assert.equal(blocked([runs(command), report(`kept: ${target} 3 GB - in use`)]), false);
    assert.equal(blocked([runs(command), report(`kept: ${path.dirname(target).replace(/\//g, '\\')} - in use`)]), false);
  }
  // Naming it outside the report is not enough, and a question afterwards is not a change.
  const built = runs(`CARGO_TARGET_DIR=${target} cargo build`);
  assert.equal(blocked([built, says(`Built in ${target}.\n\nTidy:\n- removed: none`)]), true);
  assert.equal(blocked([built, report('removed: none'), says('Any questions?')]), false);
  // Built earlier and still not named: asked again after the next change.
  assert.equal(blocked([built, report('removed: none'), runs('git commit -m x'), report('removed: none')]), true);

  fs.rmSync(target, { recursive: true });
  assert.equal(blocked([built, report('removed: the build folder')]), false);
});

test('tidy-check leaves build folders inside a project and folders it cannot know alone', () => {
  const inside = buildFolder('repo/target', 'repo/.git');
  const report = says('Tidy:\n- removed: none');
  for (const at of [inside, 'target/other', '$SOMEWHERE/target', `${dir}/not-there`.replace(/\\/g, '/')])
    assert.equal(blocked([runs(`CARGO_TARGET_DIR=${at} cargo build`), report]), false, at);
});

test('tidy-check wants an imported WSL system named', () => {
  const distro = path.join(dir, 'distro');
  fs.mkdirSync(distro);
  fs.writeFileSync(path.join(distro, 'ext4.vhdx'), '');
  const run = runs(`wsl --import trial "${distro}" base.tar`);
  assert.match(reasonFor([run, says('Tidy:\n- removed: none')]), /WSL system/);
});

test('tidy-check wants a worktree removed or named', () => {
  const tree = path.join(dir, 'tree').replace(/\\/g, '/');
  fs.mkdirSync(tree);
  fs.writeFileSync(path.join(tree, '.git'), 'gitdir: elsewhere');
  const run = runs(`git -C repo worktree add -b trial "${tree}" origin/main`);
  assert.match(reasonFor([run, says('Tidy:\n- removed: none')]) || '', /tree \(git worktree\)/);
  assert.equal(blocked([run, says(`Tidy:\n- kept: ${tree} - unpushed`)]), false);
  fs.rmSync(tree, { recursive: true });
  assert.equal(blocked([run, says('Tidy:\n- removed: the worktree')]), false);
});

test('tidy-check wants a new folder in /tmp named, not an older one', { skip: process.platform === 'win32' }, () => {
  const made = fs.mkdtempSync('/tmp/tidy-check-new-');
  try {
    const at = (offset) => ({ ...runs(`git clone https://example.invalid/x ${made}/x`), timestamp: new Date(Date.now() + offset).toISOString() });
    const report = says('Tidy:\n- removed: none');
    assert.match(reasonFor([at(-60000), report]) || '', /tidy-check-new-\w+ \(new folder/);
    assert.equal(blocked([at(-60000), says(`Tidy:\n- kept: ${made} - in use`)]), false);
    assert.equal(blocked([at(60000), report]), false);
    assert.equal(blocked([{ ...runs(`ls ${made}`), timestamp: at(-60000).timestamp }, runs('mkdir out'), report]), false);
  } finally {
    fs.rmSync(made, { recursive: true, force: true });
  }
});

test('tidy-check wants a big scratch folder of the session named', () => {
  const scratch = path.join(dir, 'claude', path.basename(dir), 'session', 'scratchpad');
  fs.mkdirSync(scratch, { recursive: true });
  fs.writeFileSync(path.join(scratch, 'a.bin'), Buffer.alloc(2048));
  const saved = { ...process.env };
  Object.assign(process.env, { TMPDIR: dir, TEMP: dir, TMP: dir, TIDY_SCRATCH_LIMIT: '1024' });
  try {
    const turn = [runs('mkdir out'), says('Tidy:\n- removed: none')];
    assert.match(reasonFor(turn) || '', /scratchpad \(scratch folder of this session\)/);
    process.env.TIDY_SCRATCH_LIMIT = '4096';
    assert.equal(blocked(turn), false);
  } finally {
    for (const k of ['TMPDIR', 'TEMP', 'TMP', 'TIDY_SCRATCH_LIMIT']) if (k in saved) process.env[k] = saved[k]; else delete process.env[k];
  }
});

test('tidy-check reads Codex sessions', () => {
  const target = buildFolder('codex-target');
  const item = (payload) => ({ timestamp: '2026-12-28T10:00:00Z', type: 'response_item', payload });
  const exec = (cmd) => item({ type: 'custom_tool_call', name: 'exec', input: `text((await tools.exec_command({cmd:${JSON.stringify(cmd)}})).output); [1].map(x => x)` });
  const reply = (text) => item({ type: 'message', role: 'assistant', content: [{ type: 'output_text', text }] });
  assert.equal(blocked([exec('git status'), reply('Clean.')]), false);
  assert.equal(blocked([exec('mkdir out'), reply('Done.')]), true);
  assert.equal(blocked([item({ type: 'custom_tool_call', name: 'exec', input: 'await tools.apply_patch(p)' }), reply('Done.')]), true);
  const built = exec(`CARGO_TARGET_DIR="${target}" cargo build`);
  assert.equal(blocked([built, reply('Tidy:\n- removed: none')]), true);
  // The last message counts also when it is not in the file yet.
  assert.equal(blocked([built], { last_assistant_message: `Tidy:\n- kept: ${target} - in use` }), false);
  assert.equal(blocked([built], { last_assistant_message: 'Done.' }), true);
});

test('tidy-check asks once per turn in OpenCode', async () => {
  const { check } = await import('../skills/tidy-up/scripts/tidy-check-opencode.mjs');
  const target = buildFolder('opencode-target');
  const user = (text) => ({ type: 'user', text });
  const shell = (command) => ({ type: 'assistant', content: [{ type: 'tool', name: 'shell', state: { input: { command } } }] });
  const reply = (text) => ({ type: 'assistant', content: [{ type: 'text', text }] });
  let turn = 0;
  const asks = async (messages, session = {}, id = `evt_${++turn}`) => {
    const sent = [];
    await check({ session: { get: async () => session, context: async () => messages, prompt: async (p) => sent.push(p.text) } }, { id, data: { sessionID: 's' } });
    return sent;
  };
  const built = [user('Build it'), shell(`CARGO_TARGET_DIR=${target} cargo build`), reply('Tidy:\n- removed: none')];
  const [message] = await asks(built);
  assert.match(message, /opencode-target \(build folder\)/);
  assert.deepEqual(await asks([...built, user(message), reply('It stays.')]), []);
  assert.deepEqual(await asks(built, { parentID: 'other' }), []);
  assert.deepEqual(await asks([user('Hi'), shell('git status'), reply('Clean.')]), []);
  assert.equal((await asks(built, {}, 'evt_same')).length, 1);
  assert.deepEqual(await asks(built, {}, 'evt_same'), []);
});
