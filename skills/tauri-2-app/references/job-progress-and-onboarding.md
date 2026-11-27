# Long jobs, progress and first-run onboarding

Patterns from the photocull desktop app. It runs minute-long jobs (analysis, AI review, batch edits, export) from a Rust engine, and new users meet it through a welcome flow.

## Progress lines are a contract

The engine's progress callback stays a plain `&dyn Fn(&str)`, so the CLI, the MCP server and the app share it. The lines it emits are a small, stable protocol:

- `[n/total] <item>: <detail>` for each item (`[3/9] DSC0042.ARW: straighten 1.2°`).
- A stage line when a stage starts (`analyzing 21 photos`, `editing 3 photos with claude`, `exporting 3 photos`).
- **Every item reports, including the ones with nothing to do** (`already up to date`, `skipped`, `edited by hand, left alone`, `failed (…)`). Otherwise the count stops short of the total, and tiles stay "queued" for the whole run.
- Don't report items you won't process. Reopening an unchanged folder should report nothing, not "0 of 21".

The frontend parses lines in a pure module (`lib/progress.ts`). `start(job, now)` and `advance(state, line, now)` return `{ stages, done, total, item, detail, eta, finished }`, and vitest feeds them a real run's lines. Each job kind has a stage list. When the engine skips a stage (the look is already chosen), mark it done as soon as the next stage starts. Show an ETA only once at least 2 items are done.

`useJob` keeps the progress in a ref as well as state, so the end of a run reads the last line synchronously.
- **Work that never started returns `null`**: for example, a folder picker closed with Cancel. Show no "Done" card for it.
- **A stopped job shows "Stopped"**, not "Failed", and raises no error toast.

## Show it working

- **A floating progress card**, which you can keep browsing behind. It holds:
  - the stage stepper;
  - a determinate bar with "3 of 9 · about 20 s left";
  - an indeterminate shimmer while a stage has no count;
  - the current item's thumbnail and note;
  - Stop.

  It shows "Done" briefly, then leaves.
- **A 2 px bar under the toolbar** for the whole job.
- **Grid tiles show their own state** (queued, working, done) from `progress.finished` and the job's targets.
- **Results land live.** While a stage writes results, refresh the view at most once a second. Refreshes then overlap, so give each request a number and apply only the newest answer:

  ```ts
  const asked = useRef(0);
  const refresh = useCallback(async () => {
    const n = ++asked.current;
    const view = await call<Shoot>("refresh_shoot");
    if (n === asked.current) setShoot(view);
    return view;
  }, []);
  ```
- **Notices are toasts, not a status line.**
  - Toasts stack and keep their action buttons (Undo, Show).
  - Info toasts clear themselves; errors stay until dismissed.
  - The same text replaces its earlier toast rather than stacking.

## Onboarding without bothering existing users

- **Settings get a version bump.** The migration counts anyone who already has recent items as onboarded, so the welcome flow only greets new users. Test it: `old_settings_with_recents_count_as_onboarded`.
- **Keep the setup state `null` until it loads.** Render nothing for the flow until then, so a returning user never sees it flash.
- **The guided first run is one card at a time**, each stored once (`guide { opened, autoDone, exported }`). A pure `nextGuide(setup, state)` decides which card shows and is unit-tested. Opening the first item finishes onboarding, even if the user skipped the flow.
- **Help & setup reopens the flow** by setting `onboarded = false` in the frontend only. Closing it saves it as finished again.

## Save a choice when the user makes it

Write the user's picks (AI provider, model) to settings in their own command (`choose_provider`), called from the picker. Runs shouldn't save them as a side effect. A run may use an override, such as "Use AI" off, which runs locally. If runs saved the provider, that override would silently replace the user's choice. Each run takes the provider as an argument and leaves settings alone.

Optimistic toggles (batch settings) update the UI first. If the save fails, reload the saved state from the backend, then rethrow so the caller shows the error. Don't leave the UI showing a value that was never saved.

## State that must outlive a remount

A view keyed to force a reset (`<EditView key={epoch} />` after a reload) loses all its local state on every job. Choices the user expects to stick, like the batch scope "selected" vs "picks", live in the parent. Pass them down as `value` and `onChange`, and reset them only on purpose, for example when another folder opens.

## Global shortcuts vs focused controls

A `window` keydown handler for single-key shortcuts (Enter opens the loupe, arrows move, 1-5 rate) steals keys from the control that has focus. Skip it when the control owns the key:

```ts
function ownsKey(e: KeyboardEvent): boolean {
  const el = e.target instanceof Element ? e.target : null;
  if (document.querySelector("[data-popover]") || el?.closest("[role=menu], [role=dialog]")) return true;
  return (e.key === "Enter" || e.key === " ") && el?.closest("button, a, [role=menuitem], [role=switch], [role=radio]") != null;
}
```

Mark the open popover (`data-popover`). While it is open, no shortcut applies, even when focus is still on its trigger. Inputs and textareas are skipped already by the keymap itself.

## Checking it in the real app

Drive the release build over CDP; see [`updater-and-e2e.md`](updater-and-e2e.md).
- **Back up the app's `settings.json` first.** Onboarding, guide and batch settings are written to it as you test. Afterwards, restore it and `cmp` the two files.
- **Find folders by regex, not by a path with backslashes.** Windows mangles the `\\` in a script passed as a `node cdp.mjs eval "…"` argument, which ends as an "Invalid Unicode escape" (`\u…`) syntax error. Matching `/ui2$/` avoids it. For anything longer, keep the script in a `.js` file.
- **Local jobs can finish within one poll.** Record every card and toast text in a loop, rather than waiting for one element to appear.
- **Patch scripts on Windows:** Python's text mode writes CRLF. Open with `newline=''` (or run `sed -i 's/\r$//'`) when the repo's `.gitattributes` says `eol=lf`. Check the changed files with `file … | grep CRLF` before committing.
