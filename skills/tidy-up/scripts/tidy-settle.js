#!/usr/bin/env node
// PreToolUse hook for Claude Code: a T3 Code thread may be settled or archived only once it is tidied up.
//
// Denies `t3_thread_organize` with action settle or archive while a worktree of the thread, or of a thread that it
// started, still has files in it, or while the branch of such a worktree is merged and still there. What it can't look
// at (a thread on another machine, a database it can't read) goes to the user as a question, because "not checked" is
// not "tidied up". So does a folder that is no git worktree, such as T3 Code's scratch folder of a thread without a
// project: what is in it can be what the user asked for. It reads T3 Code's database read-only and never deletes anything.
// The rest of what a session left (scratch, build folders, processes) is asked for by the Stop hook, tidy-check.js:
// a thread that settles itself does so at the end of the turn, after that check.

const { execFileSync } = require("child_process");
const fs = require("fs");
const os = require("os");
const path = require("path");

const DB = process.env.TIDY_T3_DB || path.join(os.homedir(), ".t3", "userdata", "statev2.sqlite");

function git(dir, ...args) {
  try {
    return execFileSync("git", ["-C", dir, ...args], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"], timeout: 5000 }).trim();
  } catch {
    return null;
  }
}

// The thread and all threads below it. Without an id: the thread that this Claude Code session runs in.
function threadsOf(threadId, sessionId) {
  const { DatabaseSync } = require("node:sqlite");
  const db = new DatabaseSync(DB, { readOnly: true });
  try {
    const all = db.prepare(
      `SELECT t.thread_id AS id, t.title, p.workspace_root AS root,
         json_extract(t.payload_json, '$.worktreePath') AS worktree, json_extract(t.payload_json, '$.branch') AS branch,
         json_extract(t.payload_json, '$.lineage.parentThreadId') AS parent
       FROM orchestration_v2_projection_threads t LEFT JOIN projection_projects p ON p.project_id = t.project_id
       WHERE t.deleted_at IS NULL`,
    ).all();
    const id = threadId || db.prepare(
      `SELECT thread_id AS id FROM orchestration_v2_projection_provider_threads
       WHERE json_extract(payload_json, '$.nativeThreadRef.nativeId') = ?`,
    ).get(sessionId || "")?.id;
    const first = all.find((t) => t.id === id);
    if (!first) return null;
    const found = new Set([first]);
    for (const t of found) for (const child of all) if (child.parent === t.id) found.add(child);
    return [...found];
  } finally {
    db.close();
  }
}

// What a thread left behind, as { line, unsure }, or null. An empty folder is fine: Windows keeps the one a shell stands in.
function leftover({ title, worktree, branch, root }) {
  if (!worktree) return null;
  let files = [];
  try { files = fs.readdirSync(worktree); } catch { /* gone */ }
  if (files.length) {
    const link = fs.statSync(path.join(worktree, ".git"), { throwIfNoEntry: false });
    if (!link) return { line: `folder ${worktree} of "${title}" with ${files.slice(0, 5).join(", ")}${files.length > 5 ? ` and ${files.length - 5} more` : ""}`, unsure: true };
    if (link.isDirectory()) return null; // the main checkout
    const status = git(worktree, "status", "--porcelain");
    const remote = git(worktree, "branch", "-r", "--contains", "HEAD");
    const state = status === null ? "git does not know it any more" : status ? "has changes in no commit" : remote ? "clean and pushed" : "clean, not pushed";
    return { line: `worktree ${worktree} (${state}) of "${title}"` };
  }
  if (!branch || !root || git(root, "rev-parse", "--verify", "--quiet", `refs/heads/${branch}`) === null) return null;
  const main = git(root, "symbolic-ref", "--short", "refs/remotes/origin/HEAD");
  if (!main || main === `origin/${branch}` || git(root, "branch", "--show-current") === branch) return null;
  return git(root, "merge-base", "--is-ancestor", branch, main) === null ? null : { line: `merged branch ${branch} in ${root}` };
}

function decide({ tool_name: tool, tool_input: input = {}, session_id: sessionId }) {
  if (!/t3_thread_organize$/.test(tool || "") || !/^(settle|archive)$/.test(input.action || "")) return null;
  const ask = (why) => ({ permissionDecision: "ask", permissionDecisionReason: `Tidied up? ${why} Settle it only when its worktrees, branches and files are gone.` });
  if (input.environmentId) return ask("This thread is on another machine, so its leftovers can't be checked from here.");
  let threads;
  try { threads = threadsOf(input.threadId, sessionId); } catch { return ask("T3 Code's list of threads can't be read, so leftovers can't be checked."); }
  if (!threads) return ask("This thread is not in T3 Code's list, so its leftovers can't be checked.");
  const left = threads.map(leftover).filter(Boolean);
  if (!left.length) return null;
  const lines = left.map((l) => `- ${l.line}`).join("\n");
  if (left.every((l) => l.unsure)) return ask(`These may be leftovers, or files that you want to keep:\n${lines}\n`);
  return {
    permissionDecision: "deny",
    permissionDecisionReason:
      `Not settled: this thread is not tidied up.\n${lines}\n` +
      "Run the tidy-up skill on these, then settle again. Work that is in no commit or not pushed is never deleted for " +
      "this: leave the thread open and tell the user what is still in it.",
  };
}

module.exports = { decide };

if (require.main === module) {
  let raw = "";
  process.stdin.on("data", (d) => (raw += d));
  process.stdin.on("end", () => {
    let input;
    try { input = JSON.parse(raw); } catch { return; }
    const decision = decide(input);
    if (decision) process.stdout.write(JSON.stringify({ hookSpecificOutput: { hookEventName: "PreToolUse", ...decision } }));
  });
}
