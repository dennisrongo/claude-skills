# Checks that use the real window

`npm run test:window` starts the debug build with a data folder of its own and uses it through a small port that only debug
builds open (`src-tauri/src/ui/drive.rs`). Nothing takes the person's mouse or keyboard, so it can run while they work.

## Writing one

```js
await app.click("Settings");                              // the name people see, or a screen reader says
await app.click({ name: "Remove", kind: "button", by: "Old note" });   // the one in the same row as "Old note"
await app.type("Title", "Shopping");
await app.choose("Sort by", "Newest");
await until("it is saved", () => settings().sort === "newest");
```

`open()` in `scripts/window.mjs` starts an app and returns these:

| Call | Does |
|------|------|
| `click(what)`, `type(field, text)`, `insert(text)`, `press("secondary-a")`, `choose(what, answer)`, `wheel(…)` | What a person does. `secondary` is Ctrl, or Command on a Mac |
| `soon(what)`, `get(what)`, `every(what)`, `on(what)` | Waits for something, or looks once |
| `has(words)`, `text(area)` | What can be read. The words in a button are its value, so look for them with `has`, not `soon` |
| `front(true)` | Acts as if the window were in front. Needed for what only a window in front does, such as reading a hotkey |
| `picture(file)` | A picture of the window. The tests take theirs when `PICTURES` is set to a folder. Linux needs ImageMagick; on a Mac the terminal must be allowed to record the screen |

`what` is a name, a pattern or `{ name, kind, in, by, nth }`, where `in` is an area around it and `by` a text in the same row.
Areas are `nav`, `main`, `dialog`, `menu`, `toast`, `aside`, or the name of a part. A row is what `kit::row` and `kit::line` make. What is out of sight is scrolled to. What lies under a dialog or
a menu can't be reached, as for a person. A control without a name can't be found: give it one, because a screen reader
can't find it either.

A hidden window is never drawn, so nothing can be found in it: `say("shown")` is all to ask then.

Wait for a result (`until`, `soon`), never for a time. Check what was saved, not only what is shown.
- **A stand-in for another program has to refuse what the real one refuses.** One that answered every question hid that the real
  program takes an id only on the connection that was told about it, so every picture was missing in real use. Try the real one once,
  copy each refusal you see into the stand-in, and look at the check fail before you fix the app.

## Three checks worth adding to an app that runs all day

- **Does something stay behind?** Do each thing that people repeat (open a page, record, save) 60 times through `drive`, after
  a warm-up, and compare memory, threads and handles after each quarter. Count the middle of the steps: a leak grows in every
  quarter, a buffer that finds its size only once. When it grows by little, run it alone three times as long before looking
  for a cause. Windows: `Get-Process` and `GetGuiResources`; macOS: `footprint`, `ps -M`, `lsof`; Linux:
  `/proc/<pid>/smaps_rollup`, `task`, `fd`. Take a release build for memory. Stand-ins hide leaks in the real device, so try
  the microphone or camera by itself.
- **Is a see-through window really see-through?** Photograph the screen with a white and then a black window behind it. White
  minus black is how much comes through each pixel: anything between the shape and the window's edge is a frame, a shadow or a
  box. Do it in each state, at more than one scale, and after it has gone.

- **How long does somebody wait?** Measure from the press to the answer, for the start, for each thing people do all day, and
  for the same with a year of data. Take the times from the app's own log in a release build, and report the middle and the
  slowest of 15. A slow one is only the app's when the stand-ins are innocent: one that opened a file for each note it took was
  the whole wait. To compare two builds, run them in turns.

## When it fails on one system only

- **Linux without a screen:** `xvfb-run -a -s "-screen 0 1400x1000x24 -noreset" dbus-run-session -- sh -c 'openbox & npm run test:window'`.
  Without a window manager such as `openbox` nothing can be made small, which is what closing does without a tray. Without `-noreset` the screen starts over
  when its last window closes. GPUI needs Vulkan; `mesa-vulkan-drivers` gives it one without a graphics card.
  The window manager decides some results, so name it in the check: `openbox` for most; none at all for "nothing opens while the
  window is away", because a manager puts the window in front and then it should open; not `xfwm4` for clicks at a place on the screen, where
  the app draws its own shadow and everything sits about 10 px further.
- **Linux under WSL:** take the Windows folders (`/mnt/…`) out of `PATH`. Looking for a program there can hang for minutes.
  Unset `WAYLAND_DISPLAY` when the check has an X11 screen of its own.
- **A real GNOME desktop with Wayland, without a screen:** a WSL system or virtual machine with systemd, `gnome-shell`,
  `ubuntu-session`, `xdg-desktop-portal-gnome` and `pkexec`, a user with a password, then
  `systemctl start gnome-headless-session@<user>`. In WSL `/tmp/.X11-unix` is a read-only mount: unmount it and make it again first,
  and keep some `wsl` command running, or the system is shut down. Set `org.gnome.desktop.session idle-delay` to 0, or it locks itself.
  `scripts/gnome-hand.py` clicks, types and takes pictures there. This finds what Xvfb can't: the tray, the portal's questions,
  and the password question in the middle of an update.
- **macOS:** the program must be inside a bundle, or it ends at the start. `scripts/bundle.mjs` makes one with an identifier of
  its own, so an installed app's permissions stay.
- **Windows:** a program that starts minimized gets its real size only when it is shown. `windows.rs` settles that.
- **Windows:** a running check holds the program's file, so a build beside it fails with "Access is denied", and the check goes on with
  the old program. Never build and check at the same time, and compare the file's time with the last change before believing a pass.
- **Times:** a system that is compiling at the same moment makes waits run out. Run it again alone before looking for a
  mistake, and report both runs.
