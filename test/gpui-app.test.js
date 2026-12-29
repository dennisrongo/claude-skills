'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const { spawn, spawnSync } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

const SKILL = path.join(__dirname, '../skills/gpui-app');
const SCRIPT = path.join(SKILL, 'scripts/new-app.mjs');
const STARTER = path.join(SKILL, 'assets/starter');
const GOOD = {
  name: 'Pocket Notes',
  identifier: 'com.example.pocket-notes',
  company: 'Example Ltd',
  description: 'Notes that are always one key away.',
  website: 'https://example.com',
};

const load = () => import(`file://${SCRIPT.replaceAll('\\', '/')}`);
const all = (folder) =>
  fs.readdirSync(folder, { recursive: true, withFileTypes: true }).filter((f) => f.isFile()).map((f) => path.join(f.parentPath, f.name));
const isText = (file) => !/\.(png|ico|icns|ttf|otf|woff2?)$/.test(file);

function inFolder(work) {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'gpui-app-'));
  try {
    return work(folder);
  } finally {
    fs.rmSync(folder, { recursive: true, force: true });
  }
}

test('gpui-app: the other names come from the name of the app', async () => {
  const { names } = await load();
  const words = names(GOOD, 2030);
  assert.equal(words.slug, 'pocket-notes');
  assert.equal(words.snake, 'pocket_notes');
  assert.equal(words.ENV, 'POCKET_NOTES');
  assert.equal(words.scheme, 'pocketnotes');
  assert.equal(words.year, '2030');
  assert.equal(names({ ...GOOD, accent: '#FF8800' }).accent, 'ff8800');
});

test('gpui-app: answers that would break an installer are refused, with their option', async () => {
  const { names } = await load();
  const wrong = {
    name: ['', 'a"b', 'a/b', 'ends.'],
    identifier: ['', 'notes', 'com.example.notes.app', 'com.example.my notes'],
    company: ['', 'A & B', 'A <b>'],
    description: ['', 'two\nlines', 'a {{b}}'],
    website: ['http://example.com', 'example.com'],
    slug: ['Notes', '1notes', 'notes-'],
    scheme: ['my-app', 'x'],
    accent: ['blue', 'fff'],
    updates: ['http://example.com/u'],
  };
  for (const [key, values] of Object.entries(wrong)) {
    for (const value of values) assert.throws(() => names({ ...GOOD, [key]: value }), new RegExp(`--${key}:`), `${key} = ${JSON.stringify(value)}`);
  }
});

test('gpui-app: a new app is complete, and nothing in it is left to fill in', async () => {
  const { create, names } = await load();
  inFolder((folder) => {
    const words = names(GOOD);
    create(folder, words);
    const files = all(folder);
    for (const file of files.filter(isText)) {
      assert.doesNotMatch(fs.readFileSync(file, 'utf8'), /(?<!\$)\{\{\w+\}\}/, `${path.relative(folder, file)} has something left to fill in`);
    }
    const read = (file) => fs.readFileSync(path.join(folder, file), 'utf8');
    const config = JSON.parse(read('src-tauri/tauri.conf.json'));
    assert.equal(config.productName, GOOD.name);
    assert.equal(config.identifier, GOOD.identifier);
    assert.equal(config.plugins.updater.pubkey, '', 'every app makes a key of its own');
    assert.equal(JSON.parse(read('package.json')).version, config.version);
    assert.match(read('src-tauri/Cargo.toml'), new RegExp(`^version = "${config.version}"`, 'm'));
    assert.ok(fs.existsSync(path.join(folder, `releases/${config.version}.md`)));
    for (const file of ['.gitignore', '.gitattributes', 'LICENSE.txt', 'README.md', 'CLAUDE.md', '.github/workflows/tests.yml']) {
      assert.ok(fs.existsSync(path.join(folder, file)), `${file} is missing`);
    }
    for (const [file, size] of [['source.png', 1024], ['tray-template.png', 44]]) {
      const png = fs.readFileSync(path.join(folder, 'src-tauri/icons', file));
      assert.equal(png.subarray(1, 4).toString(), 'PNG');
      assert.deepEqual([png.readUInt32BE(16), png.readUInt32BE(20)], [size, size]);
    }
    assert.throws(() => create(folder, words), /is not empty/);
  });
});

test('gpui-app: the command line writes the app or says what is wrong', () => {
  inFolder((folder) => {
    const to = path.join(folder, 'app');
    const run = (given) => spawnSync(process.execPath, [SCRIPT, '--to', to, ...Object.entries(given).flatMap(([k, v]) => [`--${k}`, v])], { encoding: 'utf8' });
    const bad = run({ ...GOOD, identifier: 'notes' });
    assert.equal(bad.status, 1);
    assert.match(bad.stderr, /--identifier:/);
    assert.ok(!fs.existsSync(to), 'nothing is written after a wrong answer');
    const good = run(GOOD);
    assert.equal(good.status, 0, good.stderr);
    assert.match(good.stdout, /npm run licenses/);
  });
});

test('gpui-app: it also works through a link to the skill, which is how skills are often installed', () => {
  inFolder((folder) => {
    const link = path.join(folder, 'link');
    fs.symlinkSync(SKILL, link, 'junction');
    const to = path.join(folder, 'app');
    const made = spawnSync(process.execPath, [path.join(link, 'scripts/new-app.mjs'), '--to', to, ...Object.entries(GOOD).flatMap(([k, v]) => [`--${k}`, v])], { encoding: 'utf8' });
    assert.equal(made.status, 0, made.stderr);
    assert.ok(fs.existsSync(path.join(to, 'package.json')));
    fs.unlinkSync(link);
  });
});

test('gpui-app: every icon that the starter names is there', () => {
  const look = fs.readFileSync(path.join(STARTER, 'src-tauri/src/ui/look.rs'), 'utf8');
  const named = [...look.match(/= icons!\(([\s\S]*?)\);/)[1].matchAll(/"([\w-]+)"/g)].map((m) => m[1]);
  const there = fs.readdirSync(path.join(STARTER, 'src-tauri/assets/icons')).filter((f) => f.endsWith('.svg')).map((f) => f.slice(0, -4));
  assert.deepEqual(named.sort(), there.sort());
});

test('gpui-app: npm would not leave a file of the starter out', () => {
  for (const file of all(STARTER)) assert.doesNotMatch(path.basename(file), /^\.(gitignore|npmignore|gitattributes)$|^package-lock\.json$/, file);
});

test('gpui-app: what the skill and its references name is there', () => {
  const texts = ['SKILL.md', ...fs.readdirSync(path.join(SKILL, 'references')).map((f) => `references/${f}`)].map((f) => fs.readFileSync(path.join(SKILL, f), 'utf8')).join('\n');
  const { scripts } = JSON.parse(fs.readFileSync(path.join(STARTER, 'package.json'), 'utf8'));
  for (const [, name] of texts.matchAll(/npm run ([\w:]+)/g)) assert.ok(scripts[name], `npm run ${name}`);
  for (const [, file] of texts.matchAll(/`((?:ui|platform)\/\w+\.rs|\w+\.rs)`/g)) assert.ok(['', 'ui'].some((at) => fs.existsSync(path.join(STARTER, 'src-tauri/src', at, file))), file);
  for (const [, file] of texts.matchAll(/`(scripts\/\w[\w.-]*\.mjs|windows\/hooks\.nsh)`/g)) {
    assert.ok(['', 'src-tauri'].some((at) => fs.existsSync(path.join(STARTER, at, file))), file);
  }
});

const python = process.platform === 'win32' && ['python', 'py'].find((name) => spawnSync(name, ['-c', 'import struct; assert struct.calcsize("P") == 8']).status === 0);

test('gpui-app: who-waits.py names both threads of a deadlock and lets the program go on', { skip: !python && 'needs Windows and 64-bit Python' }, async () => {
  const stuck = `
import ctypes, os, threading, time
k = ctypes.WinDLL("kernel32"); locks = [ctypes.create_string_buffer(40) for _ in range(2)]
for l in locks: k.InitializeCriticalSection(l)
taken = threading.Barrier(2)
def run(a):
    k.EnterCriticalSection(locks[a]); taken.wait(); k.EnterCriticalSection(locks[1 - a])
threads = [threading.Thread(target=run, args=(a,), daemon=True) for a in (0, 1)]
for t in threads: t.start()
time.sleep(0.5)
print(os.getpid(), *(t.native_id for t in threads), flush=True)
input()
print("on", flush=True)
os._exit(0)`;
  const program = spawn(python, ['-c', stuck]);
  const line = () => new Promise((done, failed) => { program.stdout.once('data', (d) => done(String(d).trim())); program.once('error', failed); });
  try {
    const [pid, one, two] = (await line()).split(' ');
    const found = spawnSync(python, [path.join(SKILL, 'scripts/who-waits.py'), pid], { encoding: 'utf8', timeout: 60_000 });
    assert.equal(found.status, 0, found.stderr);
    for (const [waits, holds] of [[one, two], [two, one]]) {
      assert.match(found.stdout, new RegExp(`== ${waits} [^=]*waits for ${holds}, which holds the lock`));
    }
    const goesOn = line();
    program.stdin.write('\n');
    assert.equal(await goesOn, 'on');
  } finally {
    program.kill();
  }
});
