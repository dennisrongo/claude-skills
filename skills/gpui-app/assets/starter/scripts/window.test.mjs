// The window, used the way a person uses it, in an app with data of its own. `PICTURES=<folder>` also takes pictures.
import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { after, before, test } from "node:test";
import { NAME } from "./names.mjs";
import { open, wait } from "./window.mjs";

const data = mkdtempSync(path.join(tmpdir(), "window-"));
const file = path.join(data, "settings.json");
const settings = () => JSON.parse(readFileSync(file, "utf8"));
let app;

async function until(what, look, ms = 5000) {
  let last;
  for (const end = Date.now() + ms; Date.now() < end; await wait(50)) {
    try {
      if (await look()) return;
    } catch (e) {
      last = e;
    }
  }
  assert.fail(`${what}${last ? `: ${last.message}` : ""}`);
}
async function picture(name) {
  if (!process.env.PICTURES) return;
  mkdirSync(process.env.PICTURES, { recursive: true });
  // Whether there is one says nothing about the app.
  await app.picture(path.join(process.env.PICTURES, `${name}.png`)).catch((e) => console.warn(`no picture of ${name}: ${e.message}`));
}

/** Only one copy runs with the same data, so one that a failed test left goes first. */
async function start(more) {
  await app?.quit();
  app = await open({ data, ...more });
}

before(() => start());
after(async () => {
  await app?.quit();
  rmSync(data, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
});

test("the first start welcomes someone, once", async () => {
  await app.soon(`Welcome to ${NAME}`);
  await picture("welcome");
  await app.click("Get started");
  await app.soon({ name: "Settings", kind: "link" });
  await until("it is remembered", () => settings().welcomed === true);
  await picture("home");
});

test("the settings open, and a theme is kept", async () => {
  await app.click({ name: "Settings", kind: "link" });
  await app.soon({ name: "General", kind: "tab" });
  assert.ok(await app.has("Start with the computer", "main"));
  assert.equal((await app.every({ kind: "switch", by: "Start with the computer" })).length, 1);
  await app.click("Theme: Dark");
  await until("dark is saved", () => settings().theme === "dark");
  await wait(200);
  await picture("settings-dark");
  await app.click("Theme: Light");
  await until("light is saved", () => settings().theme === "light");
  await wait(200);
  await picture("settings-light");
});

test("a hotkey is read from the keyboard and can be removed", async () => {
  await app.click("Shortcuts");
  await app.front();
  await app.click("Hotkey for Open the settings");
  await until("it listens", () => app.has("Press the keys"));
  await app.press("ctrl-alt-shift-f9");
  await until("it is saved", () => /F9$/i.test(settings().hotkeys.settings));
  await picture("shortcuts");
  await app.click("Remove the hotkey for Open the settings");
  await until("it is gone", () => settings().hotkeys.settings === "");
  await app.front(false);
});

test("the terms and every open-source part can be read", async () => {
  await app.click("About");
  await app.click("Read the terms");
  await until("the terms are there", async () => (await app.text("dialog")).includes("reverse engineer, decompile or disassemble"));
  await picture("terms");
  await app.press("escape");
  await until("they close", async () => !(await app.get({ kind: "dialog" })));
  await picture("about");
});

test("parts of the app and links ask for a page", async () => {
  await app.go("home");
  await until("home is there", async () => !(await app.get({ name: "General", kind: "tab" })));
  await app.go("about");
  await until("about is there", () => app.on({ name: "About", kind: "tab" }));
});

test("escape leaves the settings", async () => {
  await app.press("escape");
  await until("home is there", async () => !(await app.get({ name: "General", kind: "tab" })));
});

test("everything can be reached in a small window", async () => {
  await app.size(520, 440);
  await app.click({ name: "Settings", kind: "link" });
  for (const tab of ["Shortcuts", "About", "General"]) await app.click({ name: tab, kind: "tab" });
  await picture("small");
  await app.size(1080, 720);
});

test("closing the window leaves the app running, and quitting ends it", async () => {
  await app.say("close");
  await until("the window is gone", async () => !(await app.say("shown")) || (await app.say("small")));
  assert.equal(app.child.exitCode, null);
  await app.quit();
  assert.ok(existsSync(file));
  assert.notEqual(app.child.exitCode, null);
});

test("a start with the computer shows no window", async () => {
  await start({ args: ["--minimized"], behind: false });
  // It answers, so it has opened everything that it opens at a start.
  await app.say("size");
  await wait(1000);
  assert.equal(await app.say("shown"), false);
});

test("settings that can't be read are kept, and the app starts all the same", async () => {
  await app.quit();
  writeFileSync(file, "{ broken");
  await start();
  await app.soon(`Welcome to ${NAME}`);
  assert.equal(readFileSync(path.join(data, "settings.unreadable.json"), "utf8"), "{ broken");
});
