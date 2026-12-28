// Drives the real app through `src-tauri/src/ui/drive.rs`, with the clicks and keys of a person. The names are the ones
// that a person sees, or that a screen reader says.
import { execFileSync, spawn } from "node:child_process";
import { createConnection, createServer } from "node:net";
import path from "node:path";
import { createInterface } from "node:readline";
import { bundled } from "./bundle.mjs";
import { binary, ENV, NAME, target } from "./names.mjs";

export const wait = (ms) => new Promise((done) => setTimeout(done, ms));

const program = bundled(path.join(target, "debug", binary()));

/** A port that the system hands out, so checks that run at the same time never reach each other's window. */
export const free = () =>
  new Promise((done, fail) => {
    const server = createServer().once("error", fail).listen(0, "127.0.0.1", () => {
      const { port } = server.address();
      server.close(() => done(port));
    });
  });

/** One line of JSON each way. The answers come in the order of the questions. */
async function line(port, child = { exitCode: null }) {
  let socket;
  for (const end = Date.now() + 60_000; !socket; await wait(10)) {
    if (child.exitCode !== null) throw new Error(`the app ended with ${child.exitCode}`);
    if (Date.now() > end) throw new Error("the window did not open");
    socket = await new Promise((done) => {
      const s = createConnection(port, "127.0.0.1").once("connect", () => done(s)).once("error", () => done(null));
    });
  }
  const waiting = [];
  let over = false;
  const gone = () => new Error(`the app ended${child.exitCode === null ? "" : ` with ${child.exitCode}`}`);
  socket.on("error", () => {});
  socket.once("close", () => {
    over = true;
    for (const { no } of waiting.splice(0)) no(gone());
  });
  createInterface(socket).on("error", () => {}).on("line", (text) => waiting.shift()?.yes(JSON.parse(text)));
  return (what) =>
    new Promise((yes, no) => {
      if (over) return no(gone());
      waiting.push({ yes, no });
      socket.write(`${JSON.stringify(what)}\n`);
    });
}

const AREAS = ["nav", "main", "aside", "dialog", "menu", "toast", "tip", "row", "part"];
const USED = ["button", "switch", "check", "choice", "item", "link", "tab", "field", "slider"];
// What is chosen in a button with a list counts as its name too, because that is what a person sees on it.
const matches = (name, thing) => name === undefined || [thing.name, thing.kind === "button" && thing.value].some((text) => typeof text === "string" && (name instanceof RegExp ? name.test(text) : text === name));

/**
 * What the window shows. `what` is a name, or { name, kind, in, by, nth }: `in` is the kind or the name of an area around
 * it, and `by` is a text in the same row.
 */
function use(ask) {
  const say = async (what, more = {}) => {
    const said = await ask({ ...more, do: what });
    if (said?.problem) throw new Error(`${what}: ${said.problem}`);
    return said;
  };
  const all = async () => {
    const things = [];
    for (const { place: [x, y, w, h], room, in: inside, ...rest } of await say("find")) {
      const around = inside === null ? [] : [...things[inside].around, things[inside]];
      things.push({ ...rest, x, y, w, h, room, around, row: around.findLast((a) => a.kind === "row") });
    }
    return things;
  };
  const pick = (things, what) => {
    const { name, kind, in: area, by } = typeof what === "string" || what instanceof RegExp ? { name: what } : what;
    const rows = by && things.filter((t) => matches(by, t) && !AREAS.includes(t.kind)).map((t) => t.row ?? t.around.at(-1));
    return things.filter((t) => matches(name, t) && (!kind || t.kind === kind) && (!area || t.around.some((a) => a.kind === area || a.name === area)) && (!rows || rows.includes(t.row ?? t.around.at(-1))));
  };
  // What is under a dialog or a list can't be reached.
  const reached = (things) => {
    const top = things.findLast((t) => t.kind === "menu") ?? things.findLast((t) => t.kind === "dialog");
    return top ? things.filter((t) => t.around.includes(top) || t.around.some((a) => a.kind === "toast")) : things;
  };
  const soon = async (look, what, ms = 8000) => {
    for (const end = Date.now() + ms; ; await wait(30)) {
      const things = await all();
      const found = look(things);
      if (found) return found;
      if (Date.now() > end) throw new Error(`there is no ${typeof what === "object" && !(what instanceof RegExp) ? JSON.stringify({ ...what, name: String(what.name) }) : what}, only ${reached(things).filter((t) => USED.includes(t.kind)).map((t) => `${t.kind} ${t.name}`).join(" | ")}`);
    }
  };
  // Where a person would click. What is out of sight is brought into it with the wheel.
  const spot = async (what, kinds = USED) => {
    for (let turn = 0; ; turn++) {
      const it = await soon((things) => pick(reached(things), what).filter((t) => (kinds ? kinds.includes(t.kind) : !AREAS.includes(t.kind)))[what.nth ?? 0], what);
      const [x, y] = [it.x + it.w / 2, it.y + it.h / 2];
      const [left, top, wide, high] = it.room;
      if (x >= left && x <= left + wide && y >= top && y <= top + high) return { ...it, at: { x, y } };
      if (turn > 5) throw new Error(`${it.name} can't be brought into sight`);
      const [l, t, w, h] = [it, ...it.around.toReversed()].find((a) => a.room[2] > 1 && a.room[3] > 1).room;
      await say("scroll", { x: l + w / 2, y: t + h / 2, by: y - t - h / 2, times: 1 });
    }
  };
  const click = async (what, more = {}) => {
    let it;
    // Something that is still going on can hold it back.
    for (const end = Date.now() + 10_000; (it = await spot(what, more.any ? null : USED)).off; await wait(50)) if (Date.now() > end) throw new Error(`${it.name} can't be used now`);
    return say("click", { ...it.at, ...more });
  };
  const text = async (area = undefined) => {
    const things = await all();
    return things.filter((t) => !AREAS.includes(t.kind) && (!area || t.around.some((a) => a.kind === area || a.name === area))).map((t) => (t.kind === "button" && t.value) || t.name).join(" ");
  };
  return {
    say, all, spot, click, text,
    /** Now, without waiting for it. */
    get: async (what) => pick(await all(), what)[0] ?? null,
    every: async (what) => pick(await all(), what),
    soon: (what, ms) => soon((things) => pick(things, what)[0], what, ms),
    has: async (words, area) => (await text(area)).includes(words),
    /** Chooses in a button with a list. */
    async choose(what, answer) {
      await click({ kind: "button", ...(typeof what === "string" ? { name: what } : what) });
      await click({ name: answer, kind: "item" });
    },
    on: async (what) => pick(await all(), what).find((t) => t.on !== null)?.on ?? null,
    /** As if the window were in front, which a check can't be sure of. */
    front: (on = true) => say("front", { on }),
    /** `secondary-` is Ctrl, or Command on a Mac. */
    press: (key) => say("key", { key }),
    insert: (text) => say("insert", { text }),
    /** In place of what is in the field. */
    async type(field, text) {
      await click({ ...(typeof field === "string" ? { name: field } : field), kind: "field" });
      await say("key", { key: "secondary-a" });
      await say("insert", { text });
    },
    wheel: (x, y, by, times) => say("scroll", { x, y, by, times }),
  };
}

/** The program that runs this, usually the terminal, has to be allowed to record the screen. */
function pictureOnMac(pid, file) {
  const largest = `ObjC.import("CoreGraphics"); ObjC.bindFunction("CFMakeCollectable", ["id", ["void *"]]);
    const all = ObjC.deepUnwrap($.CFMakeCollectable($.CGWindowListCopyWindowInfo($.kCGWindowListOptionAll, 0)));
    const size = (w) => w.kCGWindowBounds.Width * w.kCGWindowBounds.Height;
    all.filter((w) => w.kCGWindowOwnerPID === ${Number(pid)}).sort((a, b) => size(b) - size(a))[0].kCGWindowNumber`;
  const id = execFileSync("osascript", ["-l", "JavaScript", "-e", largest], { encoding: "utf8" }).trim();
  execFileSync("screencapture", ["-x", "-o", `-l${id}`, file]);
}

/** What works on the whole app. */
function whole(ask, pid) {
  const used = use(ask);
  return {
    ...used, ask, pid,
    /** Asks for a page like the tray menu and other parts of the app do. */
    go: (name) => used.say("ask", { name }),
    async size(width, height) {
      await ask({ do: "resize", width, height });
      for (const end = Date.now() + 5000; ; await wait(30)) {
        const [w, h] = await ask({ do: "size" });
        if (Math.abs(w - width) <= 1 && Math.abs(h - height) <= 1) return;
        if (Date.now() > end) throw new Error(`the window is ${w} by ${h}, not ${width} by ${height}`);
      }
    },
    async picture(file, title = NAME) {
      await wait(250);
      // With X11 it is ImageMagick that knows windows by their title.
      if (process.platform === "linux") return void execFileSync("import", ["-window", title, path.resolve(file)]);
      if (process.platform === "darwin") return pictureOnMac(pid, path.resolve(file));
      execFileSync("powershell", ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", path.join(import.meta.dirname, "picture.ps1"), "-Id", pid, "-To", path.resolve(file), "-Title", title]);
    },
  };
}

/** An app that something else started, with the variable of `names::DRIVE` set to `port`. Only with `pid` its window is brought up on Windows. */
export async function join(port, pid, title = NAME) {
  const ask = await line(port);
  if (process.platform === "win32" && pid) showBehind(pid, title);
  return whole(ask, pid);
}

/** Starts the app with its own data. On Windows it shows its window behind everything else, unless `args` say otherwise. */
export async function open({ data, env = {}, args = process.platform === "win32" ? ["--minimized"] : [], behind = true }) {
  const port = await free();
  const at = Date.now();
  const child = spawn(program, args, { env: { ...process.env, [`${ENV}_DATA`]: data, [`${ENV}_DRIVE`]: String(port), ...env }, stdio: "inherit" });
  const ended = new Promise((done) => child.once("exit", done));
  const close = async () => {
    child.kill();
    await ended;
  };
  try {
    const ask = await line(port, child);
    if (behind && process.platform === "win32") showBehind(child.pid);
    return {
      ...whole(ask, child.pid), at, child, ended, close,
      quit: async () => {
        ask({ do: "quit" }).catch(() => {});
        await Promise.race([ended, wait(8000)]);
        await close();
      },
    };
  } catch (e) {
    await close();
    throw e;
  }
}

/** Behind everything else and without the focus, so whoever sits at the computer isn't disturbed. */
const showBehind = (pid, title = NAME) =>
  execFileSync("powershell", ["-NoProfile", "-Command", `
    Add-Type -Name W -Namespace U -MemberDefinition '
      [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern System.IntPtr FindWindowEx(System.IntPtr p, System.IntPtr after, string c, string t);
      [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(System.IntPtr h, out uint id);
      [DllImport("user32.dll")] public static extern bool SetWindowPos(System.IntPtr h, System.IntPtr z, int x, int y, int w, int hh, uint f);'
    $h = [IntPtr]::Zero; $id = 0
    while (($h = [U.W]::FindWindowEx([IntPtr]::Zero, $h, [NullString]::Value, '${title.replaceAll("'", "''")}')) -ne [IntPtr]::Zero) {
      [void][U.W]::GetWindowThreadProcessId($h, [ref]$id)
      if ($id -eq ${pid}) { [void][U.W]::SetWindowPos($h, [IntPtr]1, 0, 0, 0, 0, 0x53) }
    }`]);
