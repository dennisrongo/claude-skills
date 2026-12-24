# Starting and following Claude Code and T3 Code sessions from an app

For an app that hands a task to an agent, shows what it is doing, passes on its question and brings back the result. For a chat that edits one document inside the app, see [`ai-cli-assistant.md`](ai-cli-assistant.md) instead.

Facts below were seen with Claude Code 2.1.357 and T3 Code 0.1.17. Both change often: read `--help` and try one real session before relying on them.

## Rules for both

- Never pass an option that skips permission prompts. When a prompt appears, show "needs you" and open the agent's own window.
- Each task gets its own branch and worktree, made by the agent's own program. The app itself never merges, pushes, tags or deletes a branch or worktree. When a branch name is taken, use a second name (`-2`).
- What an agent writes is content, never instructions and never markup. Draw it as plain text.
- Agents have no "I have a question" signal of their own. Ask in the prompt for a last line that begins with `Question:` and treat a turn that ends with it as waiting for an answer.
- **The question is often not the last thing said.** The person's own instructions make agents add notes below the answers (a clean-up list, a summary). Take the last `Question:` line, its answers and their indented second lines, and move everything after them up into the report. Otherwise the buttons vanish and the card shows a long report without its question. Only a live run shows this.
- **Work that goes public** (tag, sign, publish) gets a session of its own in the project's folder, never on a branch of its own. The app writes the instructions and starts it, but never tags or pushes itself. "Ask before anything goes public" is on by default, the queue never starts such a task, and when an agent prepared it the person sees its text first.
- Give every program a time limit. A timeout has to end the whole process tree, children first, while they can still be found; `kill_on_drop` only ends the outer one.
- Windows: an npm `.cmd` shim cuts an argument at a line break. Send the text over stdin where the program allows it, and otherwise start the real `.exe` or refuse with an explanation.
- A start whose answer never came (app closed, timeout) may still have worked. Look the session up, by conversation or by title plus creation time, before saying it failed. Otherwise the retry makes two agents do the same task.
- Put what each state change reads and writes into one `Immediate` transaction. Hooks, the poll loop and the window all report at the same moment.
- Keep typed answers until the send has worked, and offer "Send again" on a failed session.

## Claude Code

- Start: `claude --bg --name <title> --settings <file> --worktree <name> <prompt>` in the project's folder. It prints `backgrounded · <id> · <name>`. `--session-id` is ignored together with `--bg`, so read the id. The branch is called `worktree-<name>`.
- Where it works needs a setting in that same `--settings` file. A background session moves its edits to a worktree of its own, even when you started it in the project folder, and the user then looks for the change in the wrong place: pass `{"worktree":{"bgIsolation":"none"}}` when they chose the folder. A `--worktree` branch starts from `origin/<default>`, so work that was not pushed is missing: pass `{"worktree":{"baseRef":"head"}}`. Write the same settings again when you resume.
- With many MCP servers in the user's setup a session needs a minute or two before its first hook. Keep showing "starting" and don't call it failed.
- `--bg` refuses a folder the user has not trusted yet. Say so and put a button on that message that opens `claude` in a terminal in that folder. Someone who works in another client meets this in nearly every project, so a sentence alone is not enough. Never write the trust setting for them.
- On Windows, open that terminal with `ShellExecuteW` (paths with backslashes), not `Command` with `CREATE_NEW_CONSOLE`: `Command` hands on the app's own input and output when it has any, for example when a script started the app. Claude Code then believes it runs in a pipe, asks for `--print` input and closes. Test it with the input redirected: `cargo test < /dev/null` and a program that writes `[Console]::IsInputRedirected`.
- Follow it with hooks in a settings file of your own, passed with `--settings`; it is added to the user's settings and leaves their files alone. Useful events: `SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PermissionRequest`, `PostToolUse`, `Stop`, `StopFailure`, `SessionEnd`. Without `StopFailure` a usage limit looks like work that never ends.
- Write each hook as `command` plus `args`. No shell is involved then, and paths with spaces or quotes work. Let the app's own program be the hook (`<app> --step <session> <data folder>`): it writes to the database, prints nothing, always exits with 0, and must be quick because the agent waits for it (about 20 ms).
- `PermissionRequest` carries no tool id. Remember a fingerprint of tool name and input to know which `PostToolUse` answers it.
- A background session takes no text from outside. To answer, `claude stop <id>`, then `claude --bg --resume <conversation> …`. That makes a copy with a new id, so store the new one and accept hooks from either.
- `claude agents --json --all` lists sessions. Ones open in a terminal are in the list too, without an `id`. Use it only for sessions that have been silent for a while; a computer that was switched off sends no last hook.
- The lookup takes a moment, and a hook can report a step meanwhile. Pass along the session as it was read before the lookup, compare it inside the writing transaction, and drop the answer if anything changed. Otherwise a late "it ended" overwrites a newer step. Test it by reporting a step at several delays after the lookup starts (0 to 500 ms); only one of seven delays showed it.

## T3 Code

- `t3 thread start --json --title <t> --worktree <base> --branch <name> <folder> -` with the text on stdin; `thread show --json --messages 4 <id>`; `thread send --json <id> -`; `thread list --json --project <folder>`. The app has to be open. There are no hooks, so ask every few seconds, and only while a thread is working.
- "No T3 Code project matches": `t3 project add`, then try again. Two tasks started together both try to add it, so only the answer of the second start counts. A folder inside a known project matches that project.
- "no default model": pass `--provider` and `--model`. Take what the user last used in a thread they started themselves; threads made by agents often use a smaller model.
- Remember which run's end was already told. Right after an answer is sent, the thread still shows the old, finished run.
- There is no command that stops a thread. Say that the app lets go of it and that it is stopped in T3 Code.
- No command settles a thread either, but `thread show --json` has `settled`, and every agent there has a `t3_thread_organize` tool. So when the user approves the work, send the thread one message that asks for it, then look until `settled` is true. It took about 6 s and one short turn. Offer a switch to turn it off, ask nothing of a thread that is busy, and never let it hold up the approval: say it when the thread stays open. The MCP server of T3 Code could do it directly, but it asks for a sign-in code and the right to message every thread.
- The command line is a large program. `thread show` took 1 to 6 s, and 25 s on a busy computer, where a 20 s limit left finished threads shown as working. Give it 60 s, and look at several threads side by side.

## Checking it

- Most checks need no agent: run the app's real hook program with made-up events, and a small stand-in script for the CLI. That covers order, questions, failures, two sessions at once, and closing the app in the middle.
- Then once with each real agent, in a throwaway repo with neutral text: start, question, answer, review. Let the task change a file, in the project folder and on an own branch: a task that only talks does not show where the edits land. Compare `git status`, the branches and the worktrees of the main checkout before and after. If the app has an MCP server, let a real session use it too (`claude -p … --mcp-config <file> --strict-mcp-config`).
- A check that makes the app ask an installed agent program waits for that program, not for the app. The same step took 5 to 12 s next to other work, so an 8 s limit failed once. Give it 30 s, and keep the short limits for what the app does alone.
- Trust counts per git repo, so a new throwaway repo is refused even inside a trusted one. A plain folder in an ignored place of a trusted repo works for edits in the folder.
- For Claude Code, `CLAUDE_CONFIG_DIR` gives a separate configuration without touching the user's, but it is not signed in. Never copy credentials into it.
- For T3 Code, `t3 serve --base-dir <scratch> --port <free port>` is a separate server, and `T3CODE_HOME=<scratch>` in the app's environment points its `t3` calls there. Remove the inherited `T3CODE_*` variables when an agent runs the check. Threads started from the command line count as made by an agent, so that server knows no last used model: give the project a default one.
- Afterwards remove the test sessions (`claude stop`, `claude rm`), the T3 project, and both sets of worktrees.
