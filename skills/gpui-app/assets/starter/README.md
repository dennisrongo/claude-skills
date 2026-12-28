# {{name}}

{{description}}

A desktop app for Windows, macOS and Linux, written in Rust. Its window is drawn with GPUI, so there is no web view in it.
© {{year}} {{company}}. The terms are in [LICENSE.txt](LICENSE.txt).

## Work on it

You need Rust, Node.js 22 or newer, and what your system builds programs with: the C++ build tools of Visual Studio on
Windows, the command line tools of Xcode on a Mac, or this on Debian and Ubuntu:

```bash
sudo apt install build-essential clang pkg-config libxkbcommon-dev libxkbcommon-x11-dev libfontconfig-dev libxcb1-dev libvulkan1 mesa-vulkan-drivers
```

```bash
npm install
npm run dev
```

`npm run dev` opens the app beside an installed one, with data of its own.

| Command | Does |
|---------|------|
| `npm test` | The scripts, the Rust code, and the real window used like a person does |
| `npm run test:installer` | Builds two test versions, installs one and lets it update itself to the other. It never touches the installed app |
| `npm run icons` | Every icon, from `src-tauri/icons/source.png` |
| `npm run licenses` | The list of open-source parts on the About page. Run it after changing dependencies |
| `npm run version -- 1.2.0` | The next version, in every file that names it |
| `npm run release` | This computer's installer and update file |

## Release it

Before the first release only:

1. Set `updates` in `package.json` to the address where the update files will be. The app that people install keeps asking
   there, so it can't change later. Neither can the identifier in `src-tauri/tauri.conf.json`.
2. Make the key that signs updates: `npx tauri signer generate -w ~/.tauri/{{slug}}-updater.key`. Put the text of the `.pub`
   file into `plugins.updater.pubkey` of `src-tauri/tauri.conf.json`, and keep a copy of the key somewhere safe. Without it,
   installed apps can never be updated again.
3. On a Mac, set `APPLE_SIGNING_IDENTITY` (a Developer ID certificate) and `APPLE_KEYCHAIN_PROFILE` (made with
   `xcrun notarytool store-credentials`).

For every version:

1. `npm run version -- <version>`, write `releases/<version>.md` for the people who use the app, and commit.
2. `npm test`, then `npm run release` on Windows, on a Mac with Apple silicon and on Linux.
3. Copy the files of all three into `release/<version>/` on one computer and run `npm run release -- list` there.
4. Upload the folder `release/<version>`, and `release/latest.json` after it. Installed apps look at that file.
