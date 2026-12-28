// Installs a test version of the app and lets it update itself to the next one, with real installers made by the real
// release script. The test app has another name, a key and data of its own, so the installed one isn't touched.
//   npm run test:installer
// On a Mac both versions go to Apple; without APPLE_SIGNING_IDENTITY it tries everything but Apple's approval. On Linux it
// installs with dpkg, so it runs as root, on a computer with a screen that nobody minds.
import { execFileSync, spawn } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { homedir, tmpdir } from "node:os";
import path from "node:path";
import * as names from "./names.mjs";
import { join, wait } from "./window.mjs";

const [NAME, ID, PROGRAM] = [`${names.NAME.replaceAll(" ", "")}Trial`, `${names.ID}.trial`, `${names.SLUG}-trial`];
const PORT = 9382;
const ADDRESS = `http://127.0.0.1:${PORT}`;
const DRIVEN = PORT + 1;
const [OLD, NEW] = ["1.0.0", "1.0.1"];
const withoutApple = process.platform === "darwin" && !process.env.APPLE_SIGNING_IDENTITY;
const { root } = names;
const temp = mkdtempSync(path.join(tmpdir(), "trial-"));
const copy = path.join(temp, "app");

const run = (command, args, options) => execFileSync(command, args, { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"], ...options });
const powershell = (code) => run("powershell", ["-NoProfile", "-Command", code]).trim();
const change = (file, ...pairs) => {
  let text = readFileSync(path.join(copy, file), "utf8").replaceAll("\r\n", "\n");
  for (const [from, to] of pairs) {
    if (!text.includes(from)) throw new Error(`${file} has no "${from}" any more, so this test has to change with it.`);
    text = text.replaceAll(from, to);
  }
  writeFileSync(path.join(copy, file), text);
};
let failed = 0;
const check = async (what, look, ms = 5000) => {
  let ok = false;
  let error = "";
  const begun = Date.now();
  for (; !ok; await wait(100)) {
    try { ok = !!(await look()); } catch (e) { error = ` (${e.message})`; }
    if (Date.now() - begun > ms) break;
  }
  if (!ok) failed++;
  console.log(`${ok ? "ok   " : "FAIL "} ${what}${ok ? ` (${((Date.now() - begun) / 1000).toFixed(1)} s)` : error}`);
};

// Installed packages are borrowed from here, everything else is a copy.
const links = [];
function makeCopy() {
  const borrowed = ["node_modules"].map((f) => path.join(root, f));
  const skip = [".git", "release", "src-tauri/target"].map((f) => path.join(root, f));
  cpSync(root, copy, { recursive: true, filter: (from) => !borrowed.includes(from) && !skip.includes(from) });
  for (const from of borrowed) {
    mkdirSync(from, { recursive: true });
    const link = path.join(copy, path.relative(root, from));
    symlinkSync(from, link, "junction");
    links.push(link);
  }
  const key = path.join(temp, "trial.key");
  run(process.execPath, [path.join(root, "node_modules/@tauri-apps/cli/tauri.js"), "signer", "generate", "--ci", "-p", "", "-w", key], { stdio: "ignore" });
  const file = path.join(copy, "src-tauri/tauri.conf.json");
  const config = JSON.parse(readFileSync(file, "utf8"));
  Object.assign(config, { productName: NAME, identifier: ID });
  Object.assign(config.plugins.updater, { pubkey: readFileSync(`${key}.pub`, "utf8").trim(), dangerousInsecureTransportProtocol: true });
  config.plugins["deep-link"].desktop.schemes = [PROGRAM];
  writeFileSync(file, JSON.stringify(config, null, 2));
  change("package.json", [`"updates": "${names.ADDRESS}"`, `"updates": "${ADDRESS}"`]);
  change("src-tauri/Info.plist", [names.ID, ID]);
  change("src-tauri/src/names.rs", [`IDENTIFIER: &str = "${names.ID}"`, `IDENTIFIER: &str = "${ID}"`], [`NAME: &str = "${names.NAME}"`, `NAME: &str = "${NAME}"`], [`SLUG: &str = "${names.SLUG}"`, `SLUG: &str = "${PROGRAM}"`], [`SCHEME: &str = "${names.config.plugins["deep-link"].desktop.schemes[0]}"`, `SCHEME: &str = "${PROGRAM}"`]);
  change("src-tauri/Cargo.toml", [`name = "${names.SLUG}"`, `name = "${PROGRAM}"`], [`default-run = "${names.SLUG}"`, `default-run = "${PROGRAM}"`]);
  // Other release builds can't be used by a script. The new version is opened by the installer, which passes nothing on.
  change("src-tauri/src/ui/drive.rs", ["names::for_tests(names::DRIVE)?.parse().ok()", `Some(${DRIVEN})`]);
  return key;
}

const news = async (app) => { await app.soon({ kind: "dialog" }, 60_000); return app.text("dialog"); };
/** Takes the update and changes a setting right before it. */
async function takeUpdate(app) {
  await app.click("Get started");
  // A window in front offers the new version by itself. A click on the button would then close that again.
  await app.soon(`Update to ${NEW}`, 60_000);
  await app.soon({ kind: "dialog" }, 3000).catch(() => app.click(`Update to ${NEW}`));
  const offered = await news(app);
  await check("it offers the new version and says what is new in it", () => offered.includes(`A point of ${NEW}`));
  await app.click({ name: "Update", in: "dialog" });
  await app.soon({ name: "Restart now", in: "dialog" }, 60_000);
  await check("it fetched the update", () => fetched.some((f) => f.startsWith(`/${NEW}/`)));
  await app.click({ name: "Later", in: "dialog" });
  await app.click({ name: "Settings", kind: "link" });
  await app.click("Theme: Dark");
  await app.click(`Restart to get ${NEW}`);
  // The app may be gone before it has answered.
  await app.click({ name: "Restart now", in: "dialog" }).catch(() => {});
}

function build(version, key) {
  for (const [file, pattern] of [["src-tauri/tauri.conf.json", /"version": "[^"]+"/], ["package.json", /"version": "[^"]+"/], ["src-tauri/Cargo.toml", /^version = "[^"]+"/m]]) {
    const text = readFileSync(path.join(copy, file), "utf8");
    writeFileSync(path.join(copy, file), text.replace(pattern, (line) => line.replace(/\d[^"]*/, version)));
  }
  const env = { ...process.env, CARGO_TARGET_DIR: names.target, [`${names.ENV}_UPDATER_KEY`]: key, ...(withoutApple && { WITHOUT_APPLE: "1" }) };
  // The other name and version go into Cargo.lock too.
  run("cargo", ["update", "--workspace", "--offline"], { cwd: path.join(copy, "src-tauri"), env, stdio: "ignore" });
  writeFileSync(path.join(copy, `releases/${version}.md`), `# ${NAME} ${version}\n\nWhat ${version} is about.\n\n## New\n- **A point of ${version}**: with its text.\n`);
  const begun = Date.now();
  run(process.execPath, ["scripts/release.mjs", "--tested"], { cwd: copy, env, stdio: ["ignore", "ignore", "pipe"] });
  console.log(`      built ${version} in ${Math.round((Date.now() - begun) / 1000)} s`);
}
const made = (end) => path.join(copy, "release", OLD, readdirSync(path.join(copy, "release", OLD)).find((f) => f.endsWith(end)));

// Linux keeps only 15 letters of a program's name, so there the whole command is compared.
const running = process.platform === "linux" ? ["-f", `^(/usr/bin/)?${PROGRAM}( |$)`] : ["-x", PROGRAM];
const pgrep = () => { try { return run("pgrep", running).split("\n").filter(Boolean); } catch { return []; } };
const systems = {
  win32: () => {
    const folder = path.join(process.env.LOCALAPPDATA, NAME);
    const app = path.join(folder, `${PROGRAM}.exe`);
    return {
      app,
      data: [path.join(process.env.APPDATA, ID), path.join(process.env.LOCALAPPDATA, ID)],
      install: () => run(made(".exe"), ["/S"]),
      start: () => spawn(app, ["--minimized"], { detached: true, stdio: "ignore" }).unref(),
      version: () => powershell(`(Get-Item '${app}').VersionInfo.ProductVersion`),
      processes: () => powershell(`(Get-Process ${PROGRAM} -ErrorAction SilentlyContinue).Id -join ' '`).split(" ").filter(Boolean),
      // An uninstaller that meets an app which is still closing gives up without a word. It also keeps the installer's own note.
      remove: () => powershell(`$app = Get-Process ${PROGRAM} -ErrorAction SilentlyContinue; if ($app) { $app | Stop-Process -Force; $app | Wait-Process -Timeout 20 }
        if (Test-Path '${folder}\\uninstall.exe') { Start-Process -Wait '${folder}\\uninstall.exe' -ArgumentList /S }
        Remove-Item 'HKCU:\\Software\\${names.config.bundle.publisher}\\${NAME}' -Recurse -ErrorAction SilentlyContinue; exit 0`),
    };
  },
  darwin: () => {
    const app = path.join(homedir(), "Applications", `${NAME}.app`);
    const disk = path.join(temp, "disk");
    return {
      app,
      data: ["Application Support", "Caches"].map((d) => path.join(homedir(), "Library", d, ID)),
      install: () => {
        // It shows the terms first and waits for a yes.
        run("hdiutil", ["attach", "-nobrowse", "-mountpoint", disk, made(".dmg")], { input: "Y\n", stdio: ["pipe", "ignore", "inherit"], env: { ...process.env, PAGER: "cat" } });
        try { run("ditto", [path.join(disk, `${NAME}.app`), app]); } finally { run("hdiutil", ["detach", "-force", disk]); }
      },
      start: () => run("open", [app]),
      version: () => run("defaults", ["read", path.join(app, "Contents/Info"), "CFBundleShortVersionString"]).trim(),
      processes: pgrep,
      // Apple's own word on the app that the update left there.
      genuine: () => {
        run("codesign", ["--verify", "--deep", "--strict", app], { stdio: "ignore" });
        run("spctl", ["-a", app], { stdio: "ignore" });
        run("xcrun", ["stapler", "validate", app], { stdio: "ignore" });
        return true;
      },
      remove: () => {
        try { run("pkill", running); } catch { /* It does not run. */ }
        rmSync(app, { recursive: true, force: true });
      },
    };
  },
  linux: () => ({
    app: `/usr/bin/${PROGRAM}`,
    data: [path.join(homedir(), ".local/share", ID), path.join(homedir(), ".cache", ID)],
    install: () => run("dpkg", ["-i", made(".deb")]),
    start: () => spawn(PROGRAM, [], { detached: true, stdio: "ignore" }).unref(),
    version: () => run("dpkg-query", ["-W", "-f", "${Version}", PROGRAM]).trim(),
    processes: pgrep,
    genuine: () => run("dpkg", ["--verify", PROGRAM]) === "",
    remove: () => {
      try { run("pkill", running); } catch { /* It does not run. */ }
      run("dpkg", ["--purge", PROGRAM]);
    },
  }),
};
const it = systems[process.platform]();
if (existsSync(it.app)) throw new Error(`${it.app} is already there, left by an earlier run. Remove it first.`);

const fetched = [];
const server = createServer((ask, answer) => {
  fetched.push(ask.url);
  const file = path.join(copy, "release", decodeURIComponent(ask.url));
  if (!existsSync(file)) return answer.writeHead(404).end();
  answer.end(readFileSync(file));
});
const theme = () => JSON.parse(readFileSync(path.join(it.data[0], "settings.json"), "utf8")).theme;

try {
  const key = makeCopy();
  for (const version of [OLD, NEW]) build(version, key);
  await new Promise((done) => server.listen(PORT, "127.0.0.1", done));
  it.install();
  await check(`${OLD} is installed`, () => it.version() === OLD);
  it.start();
  await check("it runs", () => it.processes().length === 1, 30_000);
  const [before] = it.processes();
  await takeUpdate(await join(DRIVEN, before, NAME));
  await check(`${NEW} is in its place`, () => it.version() === NEW, 120_000);
  await check("the new version opened by itself, once, and the old one is gone", () => {
    const now = it.processes();
    return now.length === 1 && (now[0] !== before || process.platform === "linux");
  }, 120_000);
  const app = await join(DRIVEN);
  await check("its window is there, and says that it was updated", async () => (await app.say("shown")) && (await app.text("toast")).includes(`Updated to ${NEW}`), 30_000);
  await app.click("What's new");
  const updated = await news(app);
  await check("it shows what is new", () => updated.includes(`A point of ${NEW}`));
  await app.click({ name: "Close", in: "dialog" });
  await check("the setting from right before the update is there", () => theme() === "dark");
  if (withoutApple) console.log("not run  Apple's approval of the app");
  else if (!it.genuine) console.log("not run  the system's word on the app: Windows gives none on an app without a certificate");
  else await check("the system accepts the app that the update put there", it.genuine);
} catch (e) {
  failed++;
  console.log(`FAIL  ${e.stack}\n${e.stderr ?? ""}`);
} finally {
  server.close();
  server.closeAllConnections();
  it.remove();
  await check("it can be removed", () => !existsSync(it.app), 20_000);
  for (const folder of it.data) rmSync(folder, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
  // Only the links go, never what is behind them. If one stays, this stops before the folder is emptied.
  for (const link of links) unlinkSync(link);
  rmSync(temp, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
}
console.log(failed ? `\n${failed} failed` : "\nAll good");
process.exitCode = failed ? 1 : 0;
