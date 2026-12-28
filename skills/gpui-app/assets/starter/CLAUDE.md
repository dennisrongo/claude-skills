# {{name}}

{{description}} A desktop app in Rust, drawn with GPUI and GPUI Component. There is no web view and no TypeScript in the app;
the Tauri command line tool only packs and signs it.

## Where things are

| Place | Holds |
|-------|-------|
| `src-tauri/src/names.rs` | Name, identifier, link scheme and the variables that checks may set. `tauri.conf.json` has the same names; a test compares them |
| `src-tauri/src/host.rs` | What the app is made of, and the only way from the backend to the windows |
| `src-tauri/src/commands.rs` | What the pages ask for. May take time, so pages call it through `ui/work.rs` |
| `src-tauri/src/platform/` | One file for each system with the same functions. No other module checks the system |
| `src-tauri/src/settings.rs`, `storage.rs` | Settings with defaults, and JSON files that are never half written |
| `src-tauri/src/update.rs`, `update/place.rs` | Finding, checking, fetching and installing a new version |
| `src-tauri/src/ui/shell.rs` | The window: pages (`PAGES`), its bar and messages |
| `src-tauri/src/ui/look.rs`, `kit.rs`, `layer.rs` | Colours, letters and icons; the parts pages are made of; dialogs and menus |
| `src-tauri/src/ui/drive.rs`, `scripts/window.mjs` | How the checks use the window |

## Rules

- **Nothing slow on the window's thread:** no files, no network, no waiting for a lock. Use `ui/work.rs`.
- **Only the window's thread touches windows, the tray and the hotkeys.** Other threads send an `Event` through `Host`.
- **Every control has a role and a name.** Screen readers and the checks both use them, so text goes in with `.says(…)` and
  controls come from `kit.rs`.
- **Colours come from `Tone`,** and every page is looked at in light, dark and the smallest window size.
- **Nothing keeps moving while nothing happens.** An endless animation costs power all day.
- **New settings have a default,** so files of older versions can still be read.
- **Never change after the first release:** the identifier, the address of the updates, the update key and the product name.
- Checks never use the data of an installed app: they set `{{ENV}}_DATA` to a folder of their own.

## Add a page

1. A module in `ui/` with a view, and a `View` for it in `ui/shell.rs`, with its line in `PAGES`.
2. An icon: its file from Lucide in `src-tauri/assets/icons/`, its name in `ICONS` in `ui/look.rs`. The crate
   `gpui-kit-assets` in `~/.cargo/registry/src` has all of them. Set `stroke-width` to 1.8 like in the others.
3. What it does with files or the network as a function in `commands.rs`, with a test. What the page saves goes through
   `shell::save`, so it is written in the right order and the app doesn't end before it is done.
4. Each entry of a list inside `kit::line`, so that its buttons belong to it.
5. A test in `scripts/window.test.mjs` that uses the page by the names people see. Set `PICTURES=<folder>` to look at it.

To put another page in the place of Home, change its name in `ui/shell.rs` (`View`, `PAGES`, `start`, `back`, `render`),
`ui/requests.rs`, `windows.rs` (`PageRequest`), `links.rs` and `scripts/window.test.mjs`.

## Before a change is done

`npm test` passes, `cargo build` gives no warnings, and `CHANGELOG.md` says what changed. What people notice goes into
`releases/<version>.md` too, in their words: the update window shows that file. After changing dependencies, run
`npm run licenses`. After changing updates, installers or data folders, run `npm run test:installer`.
