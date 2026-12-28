// Finding, reading and fetching a new version, with a server and a key made for this. `try-update.mjs` really installs one.
import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import path from "node:path";
import { after, before, test } from "node:test";
import { ENV, NAME, tauri, VERSION } from "./names.mjs";
import { open, wait } from "./window.mjs";

const temp = mkdtempSync(path.join(tmpdir(), "update-"));
const data = path.join(temp, "data");
const bytes = randomBytes(4_000_000);
const spoiled = Buffer.from(bytes);
spoiled[2_000_000] ^= 1;
const NEXT = "99.1.0";
const NOTES = `# ${NAME} ${NEXT}\n\nWhat this version is about.\n\n## New\n- **A point** <img src=x>: with its text.\n`;
const platform = { win32: "windows-x86_64", darwin: `darwin-${process.arch === "arm64" ? "aarch64" : "x86_64"}`, linux: "linux-x86_64" }[process.platform];

let mode = "down";
let signature;
let app;
const server = createServer(async (request, answer) => {
  if (mode === "down") return request.socket.destroy();
  if (request.url === "/latest.json") {
    const offer = { url: `http://${request.headers.host}/file`, signature };
    const version = { none: VERSION, replay: "99.2.0" }[mode] ?? NEXT;
    return answer.end(JSON.stringify({ version, notes: NOTES, pub_date: new Date().toISOString(), platforms: { [platform]: offer, [`${platform}-deb`]: offer } }));
  }
  const what = mode === "spoiled" ? spoiled : bytes;
  answer.setHeader("content-length", what.length);
  for (let at = 0; at < what.length && !answer.destroyed; at += 100_000) {
    answer.write(what.subarray(at, at + 100_000));
    if (mode === "slow") await wait(40);
  }
  answer.end();
});

async function start() {
  app = await open({ data, env: { [`${ENV}_UPDATES`]: `http://127.0.0.1:${server.address().port}/latest.json`, [`${ENV}_UPDATES_KEY`]: readFileSync(path.join(temp, "key.pub"), "utf8").trim() } });
}
async function until(what, look, ms = 15_000) {
  let seen;
  for (const end = Date.now() + ms; Date.now() < end; await wait(50)) if (await look().then((ok) => ok, (e) => ((seen = e.message), false))) return;
  assert.fail(`${what}${seen ? `: ${seen}` : ""}`);
}
const says = (area, words) =>
  until(`the ${area} says "${words}"`, async () => {
    const text = await app.text(area);
    if (!text.includes(words)) throw new Error(`it says "${text}"`);
    return true;
  });
const check = async () => {
  await app.go("about");
  await app.click("Check for updates");
};

before(async () => {
  const quiet = { stdio: "ignore", env: { ...process.env, CI: "true" } };
  const key = path.join(temp, "key");
  const file = path.join(temp, "file");
  tauri(["signer", "generate", "--ci", "-p", "", "-w", key], quiet);
  writeFileSync(file, bytes);
  tauri(["signer", "sign", "-f", key, "-p", "", "--app-version", NEXT, file], quiet);
  signature = readFileSync(`${file}.sig`, "utf8");
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  await start();
  await app.click("Get started");
});
after(async () => {
  await app?.quit();
  server.closeAllConnections();
  server.close();
  rmSync(temp, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
});

test("without internet, and with the newest version, it says so", async () => {
  await check();
  await says("toast", "Check your internet connection");
  mode = "none";
  await check();
  await says("toast", "You have the newest version");
});

test("a new version says what is new, and its notes are only words", async () => {
  mode = "spoiled";
  await check();
  await says("dialog", `${NAME} ${NEXT} is available`);
  await says("dialog", "<img src=x>");
});

test("a file with one wrong byte is refused", async () => {
  await app.click({ name: "Update", in: "dialog" });
  await says("dialog", "not the real update");
  assert.equal(await app.get({ name: "Restart now", in: "dialog" }), null);
  await app.click({ name: "Later", in: "dialog" });
  await wait(500);
  assert.equal(await app.get({ name: "Later", in: "dialog" }), null, "it does not come back by itself");
});

test("an old file under a new number is refused", async () => {
  mode = "replay";
  await check();
  await says("dialog", "99.2.0 is available");
  await app.click({ name: "Update", in: "dialog" });
  await says("dialog", "not the real update");
  await app.click({ name: "Later", in: "dialog" });
});

test("a real one is fetched while the app is used, and waits for a yes", async () => {
  mode = "slow";
  await check();
  await says("dialog", `${NEXT} is available`);
  await app.click({ name: "Update", in: "dialog" });
  await app.click("Hide");
  await app.soon(/^Updating, \d+%$/);
  await app.click(`Restart to get ${NEXT}`);
  await app.soon({ name: "Restart now", in: "dialog" });
  await app.click({ name: "Later", in: "dialog" });
});

test("the first start of a new version says so, once", async () => {
  mode = "none";
  await app.quit();
  const file = path.join(data, "settings.json");
  writeFileSync(file, JSON.stringify({ ...JSON.parse(readFileSync(file, "utf8")), lastVersion: "0.0.1" }));
  await start();
  await says("toast", `Updated to ${VERSION}`);
  await app.click("What's new");
  await says("dialog", `What's new in ${VERSION}`);
  await app.quit();
  await start();
  await app.soon({ name: "Settings", kind: "link" });
  await wait(800);
  assert.equal(await app.get({ kind: "toast" }), null);
});
