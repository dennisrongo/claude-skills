#!/usr/bin/env node
// Stop hook for Claude Code and Codex: a turn that changed things must end with a Tidy report, and the report must
// name every big leftover outside a project that the session made and that is still there.
//
// Blocks the stop (once; stop_hook_active prevents a loop) when, since the last assistant message that contained a
// "Tidy:" report, the session used a tool that creates or changes something (file edits, worktrees, commits, builds,
// installs, background services, delegated or remote work) and
//   - the final message has no "Tidy:" section, or
//   - it has one, but a build folder outside a checkout (CARGO_TARGET_DIR, --target-dir), a git worktree, a new folder
//     at the top of a drive or in the temp folder, an imported WSL system or a big scratch folder of the session is
//     still on the disk and not named in it.
// It never deletes anything. Read-only sessions and plain Q&A pass. Fails open: any error lets the stop through.
// Lives in claude-skills/skills/tidy-up/scripts/ so every machine gets it with git pull; SKILL.md, "When it runs",
// says how each agent runs it. OpenCode uses the same `decide` through tidy-check-opencode.mjs.

const fs = require("fs");
const os = require("os");
const path = require("path");

const CHANGING_TOOLS = /^(Edit|Write|NotebookEdit|EnterWorktree)$|^(edit|write|patch|apply_patch)$|delegate_task|t3_thread_send|t3_thread_launch|create_threads|preview_open|device_open/;
const CHANGING_BASH =
  /\bgit\s+(?:-[Cc]\s+(?:"[^"]*"|'[^']*'|\S+)\s+)*(worktree\s+add|commit|clone|checkout\s+-b|switch\s+-c|branch\s+\S|stash)|\b(mkdir|cp|mv|curl\s.*-[oO]|wget|unzip|tar\s+-?x|7z\s+x)\b|\b(cargo\s+(build|test|run|clean)|npm\s+(ci|install|i|run)|npx|pnpm|yarn|bun|pip\s+install|tauri|ffmpeg|docker\s+(run|compose|build))\b|\b(systemd-run|nohup|setsid|start-process|new-item|set-content|out-file|copy-item)\b|\bwsl(\.exe)?\s+--import\b|\bssh\s|[^2&]>\s*[^&\s]/i;

// The report's title: "Tidy:" at the start of a line (bold or not), or a heading, with or without the colon.
const TIDY_REPORT = /(^|\n)\s*(?:(?:#{1,6}\s+)?\**Tidy\**\s*:|#{1,6}\s+\**Tidy\**\s*(?:\n|$))/;

const NO_REPORT =
  "This turn created or changed things but the reply has no Tidy report. Before finishing, run the " +
  "tidy-up skill on everything this session created (worktrees, branches, scratch/test files, temp " +
  "patches, build output inside throwaway worktrees, build folders outside a project, dev servers and " +
  "background services, and the same on other machines or delegated agents), then end the reply with the " +
  "'Tidy:' section (removed / kept with reason / not run). If the work is still in progress or the user " +
  "needs it running, say so in 'Tidy:' (kept: <item> - in use) rather than removing it.";

// A path as a command writes it, as a path on this computer; null when it can't be known (a variable, a relative path).
function localPath(raw) {
  let p = raw.trim().replace(/^["']|["']$/g, "").replace(/\\/g, "/");
  p = p.replace(/^(~|\$HOME|\$\{HOME\}|\$env:USERPROFILE)(?=\/|$)/i, os.homedir());
  p = p.replace(/^(\$env:TEMP|\$\{?TEMP\}?|\$\{?TMPDIR\}?|%TEMP%)(?=\/|$)/i, os.tmpdir());
  if (process.platform === "win32") {
    p = p.replace(/^\/tmp(?=\/|$)/, os.tmpdir()).replace(/^\/([a-z])(?=\/|$)/i, "$1:");
    if (!/^[a-z]:[\\/]/i.test(p)) return null;
  }
  if (/[$%`*?<>|]/.test(p) || !path.isAbsolute(p)) return null;
  return path.resolve(p);
}

const plain = (p) => p.replace(/\\/g, "/").replace(/\/+$/, "").toLowerCase();

function insideCheckout(dir) {
  for (let d = dir; ; d = path.dirname(d)) {
    if (fs.existsSync(path.join(d, ".git"))) return true;
    if (path.dirname(d) === d) return false;
  }
}

// The folder right below /tmp or an external drive that a path is in; Claude Code's own /tmp/claude-<uid> is not one.
const UNIX_TOP = /^(?:(?:\/private)?(?:\/var)?\/tmp|\/Volumes\/[^/]+|\/mnt\/[^/]+|\/media\/[^/]+\/[^/]+)\/(?!claude(?:-\d+)?(?:\/|$))[^/]+/;

const SCRATCH_LIMIT = Number(process.env.TIDY_SCRATCH_LIMIT) || 50 * 1024 * 1024;

// Whether the files in a folder add up to more than the limit. Stops looking at the limit or after 20,000 entries.
function isBig(folder) {
  let bytes = 0;
  let seen = 0;
  const todo = [folder];
  while (todo.length) {
    const at = todo.pop();
    let entries = [];
    try { entries = fs.readdirSync(at, { withFileTypes: true }); } catch { /* gone or not ours */ }
    for (const e of entries) {
      if (++seen > 20000) return true;
      const p = path.join(at, e.name);
      if (e.isDirectory()) todo.push(p);
      else if (e.isFile()) try { bytes += fs.statSync(p).size; } catch { /* gone */ }
      if (bytes > SCRATCH_LIMIT) return true;
    }
  }
  return false;
}

// Claude Code's scratch folder of this session, when it is big: <temp>/claude-<uid>/<project>/<session>/scratchpad.
function bigScratch(transcript) {
  const own = path.join(path.basename(path.dirname(transcript)), path.basename(transcript, ".jsonl"), "scratchpad");
  const uid = process.getuid ? process.getuid() : null;
  const roots = [path.join(os.tmpdir(), "claude")];
  if (uid !== null) roots.push(path.join(os.tmpdir(), `claude-${uid}`), `/private/tmp/claude-${uid}`, `/tmp/claude-${uid}`);
  const dir = roots.map((root) => path.join(root, own)).find((d) => fs.existsSync(d));
  return dir && isBig(dir) ? [{ dir, raw: dir, what: "scratch folder of this session" }] : [];
}

const WORD = `("[^"]+"|'[^']+'|[^\\s;&|)\`"',]+)`;

// What these commands made outside of a project and what is still on the disk: [{ dir, raw, what }].
function leftovers(commands, startedAt) {
  const found = new Map();
  const add = (raw, what, stillThere) => {
    const dir = localPath(raw);
    try {
      if (dir && !found.has(plain(dir)) && fs.statSync(dir).isDirectory() && stillThere(dir)) found.set(plain(dir), { dir, raw, what });
    } catch { /* gone */ }
  };
  const has = (...names) => (dir) => names.some((n) => fs.existsSync(path.join(dir, n)));
  for (const command of commands) {
    for (const m of command.matchAll(new RegExp(`(?:CARGO_TARGET_DIR["']?\\s*=\\s*|--target-dir[=\\s]\\s*)${WORD}`, "g")))
      add(m[1], "build folder", (dir) => has("CACHEDIR.TAG", ".rustc_info.json")(dir) && !insideCheckout(dir));
    for (const m of command.matchAll(new RegExp(`\\bwsl(?:\\.exe)?\\s+--import\\s+${WORD}\\s+${WORD}`, "gi")))
      add(m[2], "WSL system", has("ext4.vhdx"));
    for (const m of command.matchAll(/\bworktree\s+add\b([^;&|\n]*)/g))
      for (const w of m[1].match(new RegExp(WORD, "g")) || [])
        add(w, "git worktree", (dir) => fs.statSync(path.join(dir, ".git"), { throwIfNoEntry: false })?.isFile());
    if (process.platform !== "win32" && startedAt && CHANGING_BASH.test(command))
      for (const w of command.match(new RegExp(WORD, "g")) || []) {
        const top = (localPath(w) || "").match(UNIX_TOP);
        if (top) add(top[0], "new folder in the temp folder or on a drive", (dir) => fs.statSync(dir).birthtimeMs >= startedAt);
      }
    // Only a folder that is newer than the session: `mkdir -p` also names folders that were there before.
    for (const m of command.matchAll(/\b(?:mkdir|new-item)\b([^;&|\n]*)/gi))
      for (const w of m[1].match(new RegExp(WORD, "g")) || []) {
        const top = (localPath(w) || "").match(/^[a-z]:\\[^\\]+/i);
        if (top && startedAt) add(top[0], "folder at the top of the drive", (dir) => fs.statSync(dir).birthtimeMs >= startedAt);
      }
  }
  return [...found.values()];
}

// The report names a leftover by its path, the way the command wrote it, or by a folder above it.
function named(report, { dir, raw }) {
  const text = plain(report);
  if (text.includes(plain(raw.replace(/^["']|["']$/g, "")))) return true;
  const tooWide = new Set([os.homedir(), os.tmpdir(), path.parse(dir).root].map(plain));
  for (let d = dir; !tooWide.has(plain(d)) && path.dirname(d) !== d; d = path.dirname(d)) if (text.includes(plain(d))) return true;
  return false;
}

// steps: [{ text, changed, commands }] in order; others: leftovers that no command shows. Returns why the turn may not end yet, or null.
function decide(steps, startedAt, others = []) {
  let changed = false;
  let covered = false; // the last report followed a change
  let lastText = "";
  const commands = [];
  for (const { text, changed: c, commands: more } of steps) {
    if (text && text.trim()) lastText = text;
    if (TIDY_REPORT.test(text || "")) { covered = changed; changed = false; }
    if (c) changed = true;
    commands.push(...(more || []));
  }
  const at = lastText.search(TIDY_REPORT);
  if (at < 0) return changed ? NO_REPORT : null;
  if (!changed && !covered) return null;
  const open = [...leftovers(commands, startedAt), ...others].filter((l) => !named(lastText.slice(at), l));
  if (!open.length) return null;
  return (
    "The Tidy report leaves out what this session made outside of a project and what is still on the disk:\n" +
    open.map((l) => `- ${l.dir} (${l.what})`).join("\n") +
    "\nDelete each one that no running process, other session or next step needs (the next build makes a build folder " +
    "again), and end the reply with the 'Tidy:' section again. One that has to stay is named there with its size, the " +
    "reason and who removes it when."
  );
}

const step = (text, changed, commands = []) => ({ text, changed: changed || commands.some((c) => CHANGING_BASH.test(c)), commands });

function claudeStep(entry) {
  if (entry.isSidechain || entry.type !== "assistant" || !entry.message) return null;
  const { content } = entry.message;
  if (typeof content === "string") return step(content, false);
  if (!Array.isArray(content)) return null;
  const tools = content.filter((c) => c && c.type === "tool_use");
  return step(
    content.filter((c) => c && c.type === "text").map((c) => c.text || "").join("\n"),
    tools.some((c) => CHANGING_TOOLS.test(c.name || "")),
    tools.filter((c) => c.name === "Bash" || c.name === "PowerShell").map((c) => (c.input && c.input.command) || ""),
  );
}

// Codex: its `exec` tool gets JavaScript that calls the shell, so the commands are the `cmd` strings in it.
function codexStep({ type, payload: p }) {
  if (type !== "response_item" || !p) return null;
  if (p.type === "message" && p.role === "assistant")
    return step((p.content || []).map((c) => c.text || "").join("\n"), false);
  if (p.type !== "custom_tool_call" && p.type !== "function_call") return null;
  const code = String(p.input || p.arguments || "");
  const strings = code.matchAll(/["']?\b(?:cmd|command)["']?\s*:\s*(`(?:\\.|[^`\\])*`|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*')/g);
  const commands = [...strings].map((m) => m[1].slice(1, -1).replace(/\\n/g, "\n").replace(/\\(.)/g, "$1"));
  return step("", CHANGING_TOOLS.test(p.name || "") || /\btools\.(apply_patch|\w*delegate_task)\b/.test(code), commands);
}

function main(raw) {
  const input = JSON.parse(raw || "{}");
  if (input.stop_hook_active) return;
  const file = input.transcript_path;
  if (!file || !fs.existsSync(file)) return;
  const steps = [];
  let startedAt = 0;
  for (const line of fs.readFileSync(file, "utf8").split("\n")) {
    if (!line.trim()) continue;
    let entry;
    try { entry = JSON.parse(line); } catch { continue; }
    startedAt = startedAt || Date.parse(entry.timestamp) || 0;
    const s = claudeStep(entry) || codexStep(entry);
    if (s) steps.push(s);
  }
  // The last message may not be in the file yet.
  const last = input.last_assistant_message;
  const seen = steps.filter((s) => s.text && s.text.trim()).pop();
  if (last && last.trim() && (!seen || seen.text.trim() !== last.trim())) steps.push(step(last, false));
  const reason = decide(steps, startedAt, bigScratch(file));
  if (reason) process.stdout.write(JSON.stringify({ decision: "block", reason }));
}

module.exports = { decide, step, CHANGING_TOOLS };

if (require.main === module) {
  let raw = "";
  process.stdin.on("data", (d) => (raw += d));
  process.stdin.on("end", () => {
    try { main(raw); } catch { /* fail open */ }
  });
}
