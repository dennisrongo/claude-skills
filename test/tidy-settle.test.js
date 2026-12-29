'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync, spawnSync } = require('node:child_process');

let DatabaseSync;
try { ({ DatabaseSync } = require('node:sqlite')); } catch { /* Node before 22.5 */ }
const skip = DatabaseSync ? false : 'needs node:sqlite';

const HOOK = path.join(__dirname, '..', 'skills', 'tidy-up', 'scripts', 'tidy-settle.js');
const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'tidy-settle-'));
test.after(() => fs.rmSync(dir, { recursive: true, force: true }));

const git = (cwd, ...args) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', '-C', cwd, ...args], { encoding: 'utf8', stdio: 'pipe' });

// A repo with a remote, and T3 Code's two tables with one thread per entry.
function setUp(name, threads) {
  const root = path.join(dir, name, 'repo');
  const remote = path.join(dir, name, 'remote.git');
  fs.mkdirSync(root, { recursive: true });
  execFileSync('git', ['init', '--quiet', '--bare', '-b', 'main', remote]);
  git(root, 'init', '--quiet', '-b', 'main');
  git(root, 'commit', '--quiet', '--allow-empty', '-m', 'first');
  git(root, 'remote', 'add', 'origin', remote);
  git(root, 'push', '--quiet', 'origin', 'main');
  git(root, 'remote', 'set-head', 'origin', 'main');
  const file = path.join(dir, name, 'state.sqlite');
  const db = new DatabaseSync(file);
  db.exec(`CREATE TABLE projection_projects (project_id TEXT, workspace_root TEXT);
    CREATE TABLE orchestration_v2_projection_threads (thread_id TEXT, project_id TEXT, title TEXT, deleted_at TEXT, payload_json TEXT);
    CREATE TABLE orchestration_v2_projection_provider_threads (thread_id TEXT, payload_json TEXT)`);
  db.prepare('INSERT INTO projection_projects VALUES (?, ?)').run('p', root);
  for (const { id, native = null, parent = null, branch = null, worktree } of threads) {
    const worktreePath = worktree ? path.join(dir, name, worktree) : null;
    if (worktreePath) git(root, 'worktree', 'add', '--quiet', '-b', branch, worktreePath);
    db.prepare('INSERT INTO orchestration_v2_projection_threads VALUES (?, ?, ?, NULL, ?)').run(
      id, 'p', `Thread ${id}`, JSON.stringify({ branch, worktreePath, lineage: { parentThreadId: parent } }));
    if (native) db.prepare('INSERT INTO orchestration_v2_projection_provider_threads VALUES (?, ?)').run(id, JSON.stringify({ nativeThreadRef: { nativeId: native } }));
  }
  db.close();
  return { root, file, at: (worktree) => path.join(dir, name, worktree) };
}

function settle(file, input = {}, more = {}) {
  const run = spawnSync(process.execPath, [HOOK], {
    input: JSON.stringify({ tool_name: 'mcp__t3-code__t3_thread_organize', tool_input: { action: 'settle', ...input }, session_id: 'me', ...more }),
    encoding: 'utf8',
    env: { ...process.env, TIDY_T3_DB: file },
  });
  assert.equal(run.status, 0, run.stderr);
  if (!run.stdout) return { decision: 'allow' };
  const { permissionDecision: decision, permissionDecisionReason: reason, hookEventName } = JSON.parse(run.stdout).hookSpecificOutput;
  assert.equal(hookEventName, 'PreToolUse');
  return { decision, reason };
}

test('tidy-settle refuses until the worktree and its merged branch are gone', { skip }, () => {
  const { root, file, at } = setUp('own', [{ id: 'a', native: 'me', branch: 'task', worktree: 'wt' }]);
  for (const input of [{}, { threadId: 'a' }, { threadId: 'a', action: 'archive' }]) {
    const { decision, reason } = settle(file, input);
    assert.equal(decision, 'deny');
    assert.match(reason, /worktree .*wt \(clean and pushed\) of "Thread a"/);
  }
  fs.writeFileSync(path.join(at('wt'), 'new.txt'), 'x');
  assert.match(settle(file).reason, /has changes in no commit/);
  git(at('wt'), 'add', '.');
  git(at('wt'), 'commit', '--quiet', '-m', 'work');
  assert.match(settle(file).reason, /clean, not pushed/);

  git(root, 'worktree', 'remove', at('wt'));
  assert.equal(settle(file).decision, 'allow', 'a branch that is not merged stays and is no reason');
  git(root, 'merge', '--quiet', 'task');
  git(root, 'push', '--quiet', 'origin', 'main');
  assert.match(settle(file).reason, /merged branch task/);
  git(root, 'branch', '-d', 'task');
  assert.equal(settle(file).decision, 'allow');
  fs.mkdirSync(at('wt'));
  assert.equal(settle(file).decision, 'allow', 'an empty folder is fine');
});

test('tidy-settle also looks at the threads that the thread started', { skip }, () => {
  const { file } = setUp('family', [
    { id: 'a', native: 'me' },
    { id: 'b', parent: 'a' },
    { id: 'c', parent: 'b', branch: 'lane', worktree: 'lane' },
    { id: 'other', branch: 'other', worktree: 'other' },
  ]);
  const { decision, reason } = settle(file);
  assert.equal(decision, 'deny');
  assert.match(reason, /Thread c/);
  assert.doesNotMatch(reason, /Thread other/);
});

test('tidy-settle asks the user about what it cannot check', { skip }, () => {
  const { file } = setUp('unknown', [{ id: 'a', native: 'me' }]);
  assert.equal(settle(file, { threadId: 'a', environmentId: 'mac' }).decision, 'ask');
  assert.equal(settle(file, { threadId: 'nobody' }).decision, 'ask');
  assert.equal(settle(file, {}, { session_id: 'somebody' }).decision, 'ask');
  assert.equal(settle(path.join(dir, 'missing.sqlite')).decision, 'ask');
});

test('tidy-settle asks about files in a folder that is no worktree', { skip }, () => {
  const { root, file, at } = setUp('scratch', [{ id: 'a', native: 'me', branch: 'task', worktree: 'wt' }]);
  git(root, 'worktree', 'remove', at('wt'));
  git(root, 'branch', '-d', 'task');
  fs.mkdirSync(at('wt'));
  fs.writeFileSync(path.join(at('wt'), 'report.pdf'), 'x');
  const { decision, reason } = settle(file);
  assert.equal(decision, 'ask');
  assert.match(reason, /report\.pdf/);
});

test('tidy-settle lets every other action and tool through', { skip }, () => {
  const { file } = setUp('else', [{ id: 'a', native: 'me', branch: 'task', worktree: 'wt' }]);
  for (const action of ['pin', 'snooze', 'unsettle', 'unarchive']) assert.equal(settle(file, { action }).decision, 'allow', action);
  assert.equal(settle(file, {}, { tool_name: 'mcp__other__settle' }).decision, 'allow');
});
