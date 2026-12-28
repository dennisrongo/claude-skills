# GPUI traps

Each of these cost time in a real app. The starter already handles them; the last column says where, so a change keeps it.

## Nothing shows, or it shows at the wrong moment

| What happens | Why, and what to do | In the starter |
|--------------|---------------------|----------------|
| On Linux the app runs and no window comes | `gpui_platform` needs a feature for it. With `x11` it runs on every desktop, on Wayland through Xwayland. Wayland itself lets no app hide, place or raise its windows | `Cargo.toml` |
| On a Mac the window has no letters | The feature `font-kit` is missing | `Cargo.toml` |
| On a Mac the program ends at the start | It is not inside a bundle, and only a bundle may show notifications | `scripts/bundle.mjs` |
| On Linux a window that should start hidden is seen | GPUI shows every window it opens there. Hide it right after opening | `ui/mod.rs` |
| On Windows a hidden or minimized window has the wrong size when it comes | It gets its size only when it is shown first. Set it again at that moment | `platform/windows.rs` |
| It starts and Linux says that there is no graphics device | GPUI draws with Vulkan. The package depends on `mesa-vulkan-drivers`, which works without a graphics card | `tauri.linux.conf.json` |
| After an update no window comes | The old arguments said "start hidden". The start after an update always shows it | `lib.rs` |

## It stands still or crashes

- **One thread draws.** Everything else sends it a message over an unbounded channel that `cx.spawn` reads. On that thread:
  no files, no network, and no waiting for an answer that the same thread has to give.
- **Don't move, hide, show or close a window while GPUI works on it,** for example in a click handler. The system answers with
  an event at once, and GPUI is still busy with the window. Do it from another thread or a moment later (`Host::aside`).
  On a Mac only the main thread may touch windows, so there it is a later turn of the main queue.
- **The tray icon and the hotkey manager belong to the window's thread** and end when they are dropped. Keep them in a global.
- **Quitting:** use `QuitMode::Explicit`, or the app ends when its last window closes. `on_window_should_close` returns
  `false` for an app that stays in the tray.
- **A panic in release ends the app without a word.** The hook in `logging.rs` writes it into the error log first.

## It draws wrongly

- **A hover look stays on the old item.** A style that is only there for some states isn't cleared for the others. Always
  give `.hover(…)`, with a look that changes nothing when it doesn't count.
- **A border is drawn over the children,** not under them. A child that should cover it needs an element of its own.
- **A scroll area grows instead of scrolling.** It has to be in a flex column, and every parent up to the fixed one needs
  `min_h_0()`.
- **A menu or list is cut off** by the area it is in. Draw it with `deferred(anchored()…)`.
- **The root view** has to be wrapped in `gpui_component::Root`, or the kit's dialogs, fields and messages don't work.
- **The title bar stays light on Windows** in dark mode. The system has to be told (`NativeWindow::dark`), and again when the
  computer's own setting changes.
- **Power use when idle:** an endless animation draws all the time, also in a hidden window. Stop it when nothing happens, and
  ask the system whether the person wants less motion.
- **A window that is not in front draws less often.** For an overlay that never gets the focus, and in checks, set
  `inactive_frame_interval: None`.

## Keys and focus

- **Tab doesn't leave a field.** The kit gives Tab to its `Input`. Bind Tab and Shift+Tab again in the context `Input`, after
  `gpui_component::init`.
- **Fields of several lines** take Tab as an indent (`IndentInline`, `OutdentInline`). Catch both actions where that isn't
  wanted.
- **A dialog lets Tab out** without `focus_trap` from `gpui_base`. When it closes, give the focus back to what opened it.
- **A shortcut that is already set can't be recorded again,** because the system takes it first. Turn all of them off while the
  person records one, and on again after it, also when they cancel.
- **Keys that are only held** (Ctrl, Shift, Fn) and a few that the system keeps come to no window as a key press. Ask for them
  in a loop while recording.

## Said to nobody

A GPUI element has no name or role by itself. Without them a screen reader is silent and no check can find it. Give each
control a role and an `aria_label`; the starter's `.says(…)` and `kit.rs` do that.

## In the system around it

- **Tray:** GNOME shows no tray icon without an extension. Closing must not hide the window there, or nobody gets it back
  (`tray_is_visible`). On a Mac a click opens the menu, elsewhere it opens the window, and the Mac's icon is a black
  template image.
- **A second start** has to hand its arguments to the first copy and end. On a Mac the system does it (`on_reopen`,
  `on_open_urls`), elsewhere the app itself (`single.rs`).
- **A debug build uses the installed app's data** unless it has a folder and an identifier of its own. `npm run dev` and the
  checks set them.
- **Settings:** write to a new file and rename it, or a crash leaves half of one. If the file can't be read, keep it under
  another name and start with the defaults. If it can't even be opened, because another program holds it, save nothing until
  the next start. Never write over what nobody has read.
