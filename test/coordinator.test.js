'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawn, spawnSync } = require('node:child_process');

const script = path.join(__dirname, '..', 'skills', 'coordinator', 'scripts', 'throttle.sh').replace(/\\/g, '/');
const hasBash = spawnSync('bash', ['--version']).status === 0;
const opts = { skip: hasBash ? false : 'bash is not available' };

function tmp() {
  return fs.mkdtempSync(path.join(os.tmpdir(), 'throttle-')).replace(/\\/g, '/');
}

function throttle(env, args) {
  return new Promise((resolve) => {
    const child = spawn('bash', [script, ...args], { env: { ...process.env, ...env } });
    let err = '';
    child.stderr.on('data', (d) => (err += d));
    child.on('close', (code) => resolve({ code, err }));
  });
}

const twoStep = ['bash', '-c', 'echo s >> "$0"; sleep 1; echo e >> "$0"'];

test('throttle.sh parses', opts, () => {
  assert.equal(spawnSync('bash', ['-n', script]).status, 0);
});

test('throttle.sh passes the exit code through and frees its slot', opts, async () => {
  const dir = tmp();
  const env = { COORD_DIR: dir, COORD_SLOTS: '1' };
  assert.equal((await throttle(env, ['bash', '-c', 'exit 0'])).code, 0);
  assert.equal((await throttle(env, ['bash', '-c', 'exit 7'])).code, 7);
  assert.equal((await throttle(env, ['no-such-command-xyz'])).code, 127);
  assert.deepEqual(fs.readdirSync(dir), []);
});

test('throttle.sh refuses a bad slot count and a missing command', opts, async () => {
  const dir = tmp();
  assert.equal((await throttle({ COORD_DIR: dir, COORD_SLOTS: '0' }, ['true'])).code, 2);
  assert.equal((await throttle({ COORD_DIR: dir, COORD_SLOTS: 'two' }, ['true'])).code, 2);
  assert.equal((await throttle({ COORD_DIR: dir }, [])).code, 2);
});

test('throttle.sh runs two commands at once with two slots', opts, async () => {
  const log = `${tmp()}/log`;
  const env = { COORD_DIR: tmp(), COORD_SLOTS: '2', COORD_POLL: '1' };
  await Promise.all([throttle(env, [...twoStep, log]), throttle(env, [...twoStep, log])]);
  assert.equal(fs.readFileSync(log, 'utf8'), 's\ns\ne\ne\n');
});

test('throttle.sh makes a second command wait when one slot is taken', opts, async () => {
  const log = `${tmp()}/log`;
  const env = { COORD_DIR: tmp(), COORD_SLOTS: '1', COORD_POLL: '1' };
  const [a, b] = await Promise.all([throttle(env, [...twoStep, log]), throttle(env, [...twoStep, log])]);
  assert.equal(fs.readFileSync(log, 'utf8'), 's\ne\ns\ne\n');
  assert.match(a.err + b.err, /slots busy/);
});

test('throttle.sh clears a slot whose owner is gone without waiting a poll interval', opts, async () => {
  const dir = tmp();
  const dead = spawnSync('bash', ['-c', 'echo $$']).stdout.toString().trim();
  fs.mkdirSync(`${dir}/slot-1`);
  fs.writeFileSync(`${dir}/slot-1/owner`, `${dead}\n`);
  const started = Date.now();
  const r = await throttle({ COORD_DIR: dir, COORD_SLOTS: '1', COORD_POLL: '30' }, ['bash', '-c', 'exit 0']);
  assert.equal(r.code, 0);
  assert.ok(Date.now() - started < 10000);
  assert.deepEqual(fs.readdirSync(dir), []);
});

const preload = (code) => {
  const file = `${tmp()}/preload.sh`;
  fs.writeFileSync(file, `${code}\n`);
  return { BASH_ENV: file };
};

test('throttle.sh does not depend on mkdir failing when the slot folder exists', opts, async () => {
  const log = `${tmp()}/log`;
  const env = { COORD_DIR: tmp(), COORD_SLOTS: '1', COORD_POLL: '1', ...preload('mkdir() { command mkdir -p "$@"; }') };
  await Promise.all([throttle(env, [...twoStep, log]), throttle(env, [...twoStep, log])]);
  assert.equal(fs.readFileSync(log, 'utf8'), 's\ne\ns\ne\n');
  assert.deepEqual(fs.readdirSync(env.COORD_DIR), []);
});

test('throttle.sh: a caller slow to clear a dead slot does not remove the lock another caller just took', opts, async () => {
  const log = `${tmp()}/log`;
  const dir = tmp();
  const env = { COORD_DIR: dir, COORD_SLOTS: '1', COORD_POLL: '1' };
  const dead = spawnSync('bash', ['-c', 'echo $$']).stdout.toString().trim();
  fs.mkdirSync(`${dir}/slot-1`);
  fs.writeFileSync(`${dir}/slot-1/owner`, `${dead}\n`);
  const slow = throttle({ ...env, ...preload('rm() { sleep 1; command rm "$@"; }') }, [...twoStep, log]);
  await new Promise((resolve) => setTimeout(resolve, 500));
  await Promise.all([slow, throttle(env, [...twoStep, log])]);
  assert.equal(fs.readFileSync(log, 'utf8'), 's\ne\ns\ne\n');
  assert.deepEqual(fs.readdirSync(dir), []);
});

test('throttle.sh frees its slot when it is terminated', opts, () => {
  const dir = tmp();
  const driver = 'bash "$0" sleep 30 & pid=$!; sleep 1; test -f "$COORD_DIR/slot-1/owner" || exit 3; kill -TERM $pid; wait $pid; exit 0';
  const r = spawnSync('bash', ['-c', driver, script], { env: { ...process.env, COORD_DIR: dir, COORD_SLOTS: '1' } });
  assert.equal(r.status, 0, r.stderr.toString());
  assert.deepEqual(fs.readdirSync(dir), []);
});

test('throttle.sh stops a command that is running when it is terminated', opts, () => {
  const dir = tmp();
  const driver = 'bash "$0" sleep 30 & pid=$!; sleep 1; kill -TERM $pid; wait $pid; echo $?';
  const started = Date.now();
  const r = spawnSync('bash', ['-c', driver, script], { env: { ...process.env, COORD_DIR: dir, COORD_SLOTS: '1' } });
  assert.ok(Date.now() - started < 10000, 'the command should be stopped, not waited out');
  assert.equal(r.stdout.toString().trim(), '143');
  assert.deepEqual(fs.readdirSync(dir), []);
});

test('throttle.sh can be terminated while it waits for a slot', opts, () => {
  const dir = tmp();
  const driver = 'bash "$0" sleep 4 & holder=$!; sleep 1; bash "$0" true & waiter=$!; sleep 1; kill -TERM $waiter; wait $waiter; echo $?; wait $holder';
  const r = spawnSync('bash', ['-c', driver, script], { env: { ...process.env, COORD_DIR: dir, COORD_SLOTS: '1', COORD_POLL: '30' } });
  assert.equal(r.stdout.toString().trim(), '143');
  assert.deepEqual(fs.readdirSync(dir), []);
});
