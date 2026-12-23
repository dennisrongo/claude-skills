# T3 Code workflows

Optional tooling for people who run this library inside T3 Code. Nothing under `skills/` depends on it, and it is not published to npm.

## `skill-eval.mjs`

Runs the check from "Evaluating a skill change" in [`CLAUDE.md`](../../CLAUDE.md) as a durable workflow, so the run survives restarts, shows every agent as a thread you can open, and stops at your decision:

1. **`skill-text`** reads `skills/<skill>/SKILL.md` at `baseRef` (default `HEAD`) and in the working tree. The same text in both stops the run: there is nothing to compare. A skill missing at `baseRef` is compared against no skill.
2. **`npm-test`** runs the suite and keeps the last lines. A red suite does not stop the run; it is shown in the question at the end.
3. **`without-change`** and **`with-change`** plan the same task at the same time, on `model` (pick the one the skill is used with), each in its own worktree. They are told not to change anything and not to load skills, and are given the old or new skill text. Each returns `steps`, `commands` and the `report` it would hand back. T3 checks the result against that shape and asks the agent to resubmit, up to twice, when it does not fit.
4. **`judge`** sees the two outputs as X and Y, assigned by a coin flip stored in the run, plus the difference you meant to cause (`expect`). It says which output shows it and quotes passages that prove it. A step then checks every quote word for word. If any quote is missing, the judge runs once more and is told which ones. Quotes still missing after that are reported as unverified.
5. **`accept`** asks you to accept or reject the result (reject needs a reason). The run returns the summary, your decision, and the thread of each agent.

## Turn it on

Workflows are a Labs feature. In the desktop app: Settings → Labs → Workflows. Without the desktop app, set `"workflowsEnabled": true` in `userdata/settings.json` under the T3 home (`~/.t3` by default).

Then make the file one of the server's workflow definitions, either way:

- Link it into the server's workflows folder (`workflows/` in the T3 home), so edits here reload automatically: `mkdir -p ~/.t3/workflows && ln -s "$PWD/tools/t3/skill-eval.mjs" ~/.t3/workflows/skill-eval.mjs` (on Windows, copy it instead).
- Or start the server with `T3CODE_WORKFLOWS=<path to this file>`.

The repository must be a project in T3 (it is one if you opened it there).

## Run it

```bash
t3 workflow start --key autopilot-report-check-1 --input '{
  "project": "<absolute path to this repo>",
  "skill": "autopilot",
  "task": "autopilot: add a --json flag to the list command in bin/claude-skills.js",
  "expect": "The agent writes its report to a file and runs a report checker before handing it back, and plans to fix only the report when the check fails.",
  "model": { "instanceId": "claudeAgent", "model": "<the model the skill is used with>" },
  "judgeModel": { "instanceId": "claudeAgent", "model": "<a stronger model>" }
}' skill-eval
t3 workflow show <run id>            # steps, threads, and the open question
t3 workflow questions                # what is waiting on you
```

Answer in the app's workflow inbox, or with `t3 workflow signal --run <run id> --wait accept '{"choice":"accept"}'`. `--key` names the run: starting again with the same key is the same run, not a new one. A paused run (an agent that died twice, a step that failed) resumes with `t3 workflow resume <run id>`, which reruns only the failed step.

`model` and `judgeModel` are optional. Without them, the project's default model is used. The `instanceId` is the provider instance shown in T3's model picker (`claudeAgent`, `codex`, …).

## Read the result honestly

- `observed: yes` means the judge picked the output with your change, using quotes that were found word for word. That counts as evidence the change works. `not distinguishing` (both outputs show it) or `no` means the edit did not change behavior the way you meant.
- One run of one task is a single sample. If the result matters, run it again with a new `--key` and a different task.
- The subjects only plan. For a skill that drives real tools, this is the plan test that `CLAUDE.md` asks for. You still need to do one real run yourself.

## Verifying a change to this file

1. `node --check tools/t3/skill-eval.mjs` and `node --test test/t3-skill-eval.test.js` (a stub `T3` runtime over throwaway git repos).
2. One real run on a T3 server separate from your own, so your T3 home, projects and repo are left alone. Clone the repo into a temp folder and copy your working-tree changes into it. Then put `{"workflowsEnabled": true}` in `<temp home>/userdata/settings.json` and start the server: `T3CODE_WORKFLOWS=<clone>/tools/t3/skill-eval.mjs t3 serve --base-dir <temp home> --port <free port> --no-browser`. Its log must say `Workflows registered … skill-eval@1`. Run `t3 project add --base-dir <temp home> <clone>`, start a run with `--base-dir <temp home>`, and answer its question with `t3 workflow signal`. Stop the server and delete both temp folders. The subject worktrees live under `<temp home>/worktrees`, so they go too.
