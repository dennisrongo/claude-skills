# Updates, installers and signing

## How an update works

The app asks `<updates>/latest.json` for the newest version, shows what is new, fetches the file while the person goes on
working, checks it, and installs it when they say so. It accepts a file only if it was signed with the app's own key **for
exactly that version**; the version is part of the signature. Without that, someone who can change the list could offer an old
version with a known fault as a new one.

| System | Update file | Goes in place by |
|--------|-------------|------------------|
| Windows | The installer (`_x64-setup.exe`) | `/P /UPDATE /R`: shows its progress, keeps shortcuts as they are, starts the app |
| macOS | The app, packed (`.app.tar.gz`) | Swapping the app folders. Asks for an administrator if the folder needs one |
| Linux | The package (`.deb`) | `pkexec dpkg -i`, which asks for a password |

A build looks for updates only if the release script gave it the address (`<APP>_UPDATES_ADDRESS` while compiling), so debug
builds and other people's builds never do.

## Can't change after the first release

Installed apps know only these, so write them down with the user before it:

- **The address** (`updates` in `package.json`). Use a domain of the user's own that can point somewhere else later, and one
  that answers programs without a browser check.
- **The update key.** `npx tauri signer generate -w ~/.tauri/<slug>-updater.key`, the text of the `.pub` file goes into
  `tauri.conf.json`. Say plainly that a lost key means that no installed copy can be updated any more, and ask where the
  backup is. Never print the key, and never use it for tests: `test:installer` makes one of its own.
- **The identifier and the product name.** The data folder, the Mac's permissions and the installer's folder hang on them.

## Release

1. `npm run version -- <version>`, then `releases/<version>.md`: what people notice, in their words. It is shown in the update
   window as plain words, so no HTML and no links.
2. `npm run release` on each system. It checks names, key and notes, runs the Rust tests, builds without folders of this
   computer in the program, makes the installer, signs it and writes `release/`.
3. `npm run release -- list` where the files of all systems are together. A system that is missing is named; its apps
   then hear nothing of this version, which is better than an offer that fails.
4. Upload the files first and `latest.json` last, then fetch the list and each address in it to see that they answer.
   Uploading makes a version public. Do it only when the user asked for the release.

**Windows** without a certificate shows "unknown publisher" (SmartScreen). With one, set `bundle.windows.signCommand` in
`tauri.conf.json`; it has to run before the update signature, which the release script takes care of by signing last. The command is
run for the program, the plugins of the installer, the uninstaller and the installer. Afterwards ask `Get-AuthenticodeSignature`
whether both files are `Valid` and have a time stamp: without one, a certificate of Azure stops counting after three days.

**macOS** needs a Developer ID certificate and Apple's approval, or it refuses to open the app. The script sends the disk image
to Apple, attaches the answer to the app and the image, packs the update file again and only then signs it. The login keychain
is closed in an SSH session, so run it in a terminal on the Mac's own screen. A path with a space to Xcode breaks some builds;
`DEVELOPER_DIR` can point to the command line tools.

**Linux** gets a `.deb`. Tauri adds its web view to the package's needs, which this app doesn't have, so the script takes them
out again and signs after that. Look at `dpkg-deb -f <file> Depends` when a part with a library of its own is added.

## Traps in updates

- **The installer starts while the old app still quits,** and Windows holds the program file for a moment longer. The hook in
  `windows/hooks.nsh` waits for it. Tauri's own template can stop there with "Error opening file for writing".
- **Old installers stay in the temporary folder,** because the app ends before its installer does. The next start removes the
  ones with this app's own name, and only real files, because others can write to that folder too.
- **Linux adds " (deleted)" to the program's own path** after the package was replaced. Read the path at the start.
- **The new copy waits on a pipe for the old one to end** (`start_when_dropped`), not with `kill -0`: a process that has ended
  still answers that until the program that started it has looked, and then the app came back up to a minute late.
- **Save before installing.** Windows ends the app during the install.
- **Say it once:** the first start of a new version shows that it was updated and what is new.
- **C++ libraries keep folder names of the build computer** in their messages (`__FILE__`), which Rust's `trim-paths` doesn't
  touch. Compile them with `-ffile-prefix-map` (Clang, GCC) or `/d1trimfile:` (MSVC), and clean the package once, because Cargo
  and CMake go on using the library that they already have. No backslash before a closing quote
  (`"/d1trimfile:C:\x"`, not `C:\x\"`): it swallows the quote and the options behind it. Then run a real release build.
- **A check for such folders** has to look for the folder with a separator behind it: `/root` is also in `/root.rs` and in
  `/proc/<pid>/root`.
- **A new Windows lacks `VCRUNTIME140.dll`,** and the app doesn't open there, while it does on every computer with developer
  tools. A Tauri app has the file built in through its build script, a plain Rust program doesn't. The release script builds
  with `+crt-static` and stops when the finished program still asks for the file.

## The oldest systems

A package that installs on an older system can still refuse to open there, and no computer of a developer shows it.

- **Linux:** a program asks for the C library of the system it was built on. The release script says which one that is. For
  Ubuntu 22.04 and newer, build in Ubuntu 22.04. Without Docker or root, `ubuntu-base-22.04` unpacked to a folder and entered
  with `bwrap --unshare-user` is enough. Libraries that Cargo downloads ready-made count too: `objdump -T <file> | grep GLIBC_`.
- **Linux libraries inside the package** (`/usr/lib/<app>`): link the program with
  `-Wl,--disable-new-dtags,-rpath,$ORIGIN/../lib/<app>`. The newer kind of rpath doesn't count for what those libraries need
  themselves. `ldd` on such a library alone says "not found" and proves nothing; look at `ldd` of the program.
- **Try the package** in containers of each system, installed with `apt-get install --no-install-recommends ./app.deb` and
  opened under Xvfb with `mesa-vulkan-drivers` added after the needs were checked.
- **macOS:** the deployment target alone is not enough. A C or C++ library that turns on a newer interface itself gets a weak
  symbol, which is address 0 on an older macOS, and the app ends when it is called. `nm -m -u <program> | grep weak` lists them.
  `-C target-cpu=native` in a Cargo config makes the app for the chip of the build computer.
- **Cargo and CMake go on using a C library that was compiled with other flags.** Clean that package when the flags change.
- **An older macOS to try it on** is a virtual machine (`tart` runs macOS 12 and newer on Apple silicon). Its graphics driver
  can get stuck when windows open and close quickly; then even `kill -9` doesn't end the app, and only a restart of the machine
  helps. Run the checks there one at a time.

## An app that people already have

An app that was made with Tauri or Electron before can move to GPUI through its own update. What the installed copies know has
to stay: the identifier, product name, program name, update key, address and list format, the data folder and its files, the
installer's kind, and arguments like `--background` that a start entry holds. Let `tauri bundle` pack the new program, so the
installer is the same one. Then prove it with real copies on each system, with a key made for the test: old to new, and new to
newer, with settings, sign-in and downloaded files still there.

Run `npm run test:installer` after changing any of this. It tries the whole way with real installers, and checks that settings
are still there afterwards.

While you work on it, `CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16` in front of the command makes
each build after the first take seconds instead of minutes. Run it once without them before a release.
