---
name: gpui-app
description: >-
    A complete desktop app for Windows, macOS and Linux in Rust and GPUI, without a web view: made from a tested starter
    that already has a window with pages, light and dark, settings, a tray icon, global shortcuts, a first start, start
    with the computer, one running copy, links, an error log, license terms, open-source credits, signed updates that
    install themselves, installers for three systems, and checks that use the real window like a person. Also adds pages
    and optional parts to such an app. Use this skill whenever the user says "create a GPUI app", "new desktop app in
    GPUI", "scaffold a GPUI project", "native Rust desktop app", "desktop app without a web view", "make a fast native
    app like Zed", "add a page to my GPUI app", "GPUI window doesn't show", or "/gpui-app" - even if they don't name the
    skill. Not for a desktop app with a web frontend (tauri-2-app), for phone or web apps, or for terminal programs.
---

# GPUI App

Makes a desktop app that is ready to be used and sold, not a window with "Hello". The starter in `assets/starter/` holds
everything an app needs apart from its purpose, and a script fills in the names.

| Mode | For | Result |
|------|-----|--------|
| `new-app` | A new app in a new or empty folder | The whole app, built, tested and looked at |
| `add-page` | A new page, setting or action in an app made this way | The page, its command, its test, and pictures of it |
| `add-part` | Sign-in, a database, an overlay, an MCP server and the like | One of [`optional-parts.md`](references/optional-parts.md), wired in and tested |

For a GPUI app that was not made from this starter, keep its structure and use only the references. For moving an existing
app from another toolkit, make a new app next to it and move one page at a time, keeping the old identifier, data folder and
update key, so that people's settings and updates carry on.

## References

| File | Read it |
|------|---------|
| [`gpui-traps.md`](references/gpui-traps.md) | Before writing any window code, and when something doesn't show, move, close or take keys |
| [`updates-and-release.md`](references/updates-and-release.md) | Before a first release, or when touching updates, signing or installers |
| [`checks.md`](references/checks.md) | Before writing a window test, or when checks fail on one system only |
| [`optional-parts.md`](references/optional-parts.md) | For `add-part`, and in `new-app` when the user wants one of them |

## New app

### 1. Ask for what can't be guessed

| Needed | Note |
|--------|------|
| Name, and one sentence about what it does | The sentence is shown on the first start and in the installers |
| Identifier (`com.<company>.<app>`) | Can't change after the first release. macOS permissions and the data folder hang on it |
| Company or person that owns it | For the terms and the copyright |
| Website | Optional. Links in the app and installers go there |
| Address for updates | Optional now, needed before the first release, and can't change after it |

Ask once, for all that is missing. Slug, link scheme and accent colour have defaults; mention them, don't ask. If the user
wants a part from `optional-parts.md`, note it for step 5.

The starter's `LICENSE.txt` is for an app that is sold: it forbids copying, reselling and reverse engineering. If the user
says that the app is open source, put their license into that file. The app shows the same file, and three tests look for
sentences of it (`about.rs`, `ui/about.rs`, `window.test.mjs`).

### 2. Make it

```bash
node <skill>/scripts/new-app.mjs --to <folder> --name "My App" --identifier com.example.my-app \
  --company "Example Ltd" --description "What it does, in one sentence." --website https://example.com \
  [--slug my-app] [--scheme myapp] [--accent 3b82f6] [--updates https://example.com/updates/my-app]
```

It writes only into a new or empty folder, and refuses answers that would break an installer. Then, in the new folder:
`git init` if there is none, `npm install`, `npm run icons`, `cargo generate-lockfile --manifest-path src-tauri/Cargo.toml`,
`npm run licenses`.

### 3. Look for newer versions

The starter pins versions that work together. Check for newer ones of Rust crates and npm packages. GPUI and GPUI Component
belong together: take both from the same moment, or neither. If the newer pair doesn't compile after a short try, stay on
the pinned one and say so. Run `npm run licenses` again after a change.

### 4. Prove it

1. `npm test`: the scripts, the Rust code and the real window. The first build takes several minutes.
2. Look at it: `PICTURES=<folder> npm run test:window` writes pictures of the pages. Open them in light, dark and small.
3. `npm run test:installer`: two real installers of a test version, one installed, updating itself to the other. It uses
   names, a key and data of its own. It takes two release builds, so run it in the background. On Linux it needs root and a
   machine that nobody minds.

What runs on the other two systems is `not run` until it ran there. `.github/workflows/tests.yml` runs the tests on all three.

### 5. Make it theirs

Replace the empty Home page with the first real page (see below), and replace `src-tauri/icons/source.png` (1024 × 1024) and
`tray-template.png` (black on transparent, for the Mac's menu bar) when there is a real icon. Run `npm run icons` after it.

## Add a page

The new app's `CLAUDE.md` has the places and rules, and wins over this file if the app has moved on. In short: a view in
`ui/`, a line in `PAGES` in `ui/shell.rs`, slow work in `commands.rs` through `ui/work.rs`, parts from `ui/kit.rs`, saving through `shell::save`, and a test
in `scripts/window.test.mjs` that finds things by the names people see. Copy the way `ui/settings.rs` does it.

- A field, list, menu or dialog exists already in `kit.rs` or `layer.rs`. Look there before making one.
- Every empty, loading and failed state of the page gets a sentence that says what to do.
- A list that can get long comes in pages of about 24, with the page bar always in sight below what scrolls. At the end of the
  scroll nobody finds it. Messages stand above that bar.
- Everything that can take a moment shows it, deleting and copying too. Read "Showing that something is going on" in
  `references/optional-parts.md`.
- Look at pictures of the page in light, dark and the smallest window before saying that it is done.

## Report

```
App: <name> in <folder> (GPUI <version>, GPUI Component <version>)
Works: <what was seen, each with its check: npm test (n passed), pictures looked at, installer test>
Not run: <system or check, and why>
Before the first release: update address, update key and its backup, Apple certificate, real icon   (only what is still open)
Next: <the first page to build>
```

Write `not run` for every check that was not observed, on each system. If `tidy-up` is installed, use it for the test folders
and builds that this work left; else remove the ones you made and name what stays.
