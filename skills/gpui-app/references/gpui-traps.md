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
| The app ends at the start and says nothing | No graphics driver that GPUI can use. There is no window to say it in, so the system's own message box does | `platform::complain` |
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
- **A panic in release ends the app without a word.** The hook in `logging.rs` writes it into the error log first. That counts
  for every thread, so a device that can't be opened has to be an error there, not an `expect`.
- **What a thread or a device callback holds stays until somebody drops it.** A sound stream that was leaked to get past `Send`
  keeps the microphone open and its threads alive. Keep it where the stop can take it, and let a worker end when its channel
  is closed (`TryRecvError::Disconnected`), not only when it is empty.
- **An entity is on loan while it renders.** A helper that reads it through a global at that moment ends the app. Give such
  helpers what they need (`&Shell`), and read globals only in handlers.
- **From inside a click or key handler, `window.update` does nothing.** GPUI has that window on loan until the handler is over, and
  the error is easy to miss: a field that should be emptied keeps its text. Do it in `cx.defer(…)`.
- **A second press comes before the next picture.** `disabled` counts only once it is drawn, so set a `busy` flag in the
  handler itself and leave when it was set already.
- **`observe` tells only what changes from now on.** `open_window` makes its window a few turns later, so an answer that was
  asked for at the start can be there before the view that observes it, and then nobody tells it again. In a real app the window
  stayed hidden in about 1 of 45 starts, only on a busy computer. Let `render` read the state, or look once right after
  observing (`cx.defer_in(window, …)`), and check it with a build that opens the window half a second late.
- **Two quick changes to the settings lose one** when each saves the whole file it read. Send only what changed, one after the
  other, and merge it into what is on the disk.

- **Never enlarge a Windows screen capture while it is being closed.** `Direct3D11CaptureFramePool::Recreate` in the frame callback and
  `Close` in another thread wait for each other's locks for ever, and then everything that uses the graphics card stands still, the
  window too. It takes a window that grows at the wrong moment, so it shows as a test that hangs once in many runs. Put both behind one
  mutex that holds the size: closing first sets it to `None`, and the callback enlarges only while it is `Some`. Prove it with a test that
  does both at once a few hundred times, with a time limit that ends the test program.
- **A hang is a finding: look before you stop it.** `python <skill>/scripts/who-waits.py <process id> <folder with the .pdb>` shows on
  Windows where each thread waits and which thread holds that lock. Two threads that wait for each other are the answer.

## It draws wrongly

- **A hover look stays on the old item.** A style that is only there for some states isn't cleared for the others. Always
  give `.hover(…)`, with a look that changes nothing when it doesn't count.
- **On Linux a window opened with `show: false` is on the screen all the same.** GPUI maps every new X11 window. A see-through
  helper window then takes the clicks of everything under it, and an app that starts with the computer shows itself. Unmap it
  right after opening, with an `UnmapNotify` to the root window, and check in the real app that no such window is up.
- **A border is drawn over the children,** not under them. A child that should cover it needs an element of its own.
- **A greyed-out button gets a rim and its text goes missing.** `opacity` fades the fill, the border and the text one by one, not
  the finished button: a border of the fill's colour then shows as a line, and dark text fades into the fill. Leave the border
  see-through and fade only the fill (`bg(colour.opacity(0.4))`).
- **A scroll area grows instead of scrolling.** It has to be in a flex column, and every parent up to the fixed one needs
  `min_h_0()`.
- **A scroll bar is cut where a row stays at the top.** What is painted later covers it. Give the scroll bar a layer of its own
  over the whole area, above such rows.
- **A menu or list is cut off** by the area it is in. Draw it with `deferred(anchored()…)`.
- **The root view** has to be wrapped in `gpui_component::Root`, or the kit's dialogs, fields and messages don't work.
- **The title bar stays light on Windows** in dark mode. The system has to be told (`NativeWindow::dark`), and again when the
  computer's own setting changes.
- **Power use:** an endless `Animation` draws the whole window again for every picture, also in a hidden window, and so does
  `cx.notify()` on a timer. For what turns, fades or grows while something runs, use `with_timed_transformation` on an icon
  (`kit::spinner`): it is painted once. Limit it with `with_max_fps`, stop it when nothing happens, and ask the system whether
  the person wants less motion. In a real app this took the main window from 322 pictures in 5 seconds to 12.
- **A shadow is twice as wide as in the design.** `blur_radius` is half of what CSS and Figma call blur.
- **A see-through window has a frame, a shadow or a black box around it.** See "A window beside the main one" in
  `optional-parts.md`.
- **A window that is not in front draws less often.** For an overlay that never gets the focus, and in checks, set
  `inactive_frame_interval: None`.
- **Small pictures to choose from that show a made-up example look broken** next to the real thing. Draw them with the code that draws
  the result, from the person's own content and with the other choices already made, away from the main thread. Keep the last ones until
  the new ones are there, wait 200 ms while something is dragged, and don't let them push the large picture out of a cache of one. Give
  each a thin line, or a background like that of the tile makes it disappear in one of the two themes: look at both.

## It is slow

Measure with a release build, one change at a time, both orders, and processor time as well as time per frame: more threads can
make a frame faster and the computer hotter. In a real app moving a slider went from 65 to 26 ms of processor time per step.

- **More pieces than the memory can feed cost time.** Painting big pictures waits for memory, not for the processor. Try 4, 6 and
  8 pieces, not one per core, and keep the big buffer between two pictures instead of asking the system for a new one.
- **The first video opens late,** because the graphics card is asked for the first time. Ask for it on another thread shortly after
  the start.
- **An empty place while a file opens feels slow.** Show the small picture that the library already has until the real one is there.
  In a real app something was to be seen after 49 ms instead of 216.
- **The start reads every font of the computer,** because `gpui_component::init` looks for a font for code. Name one before it
  (`look::load_components`): about 0.1 s less on Windows.
- **Starting a program for each action costs 100 to 250 ms.** On a Mac `osascript` is the usual one. Turn the sound off with
  CoreAudio, and type with key events (`CGEvent`). Which key makes which letter is only told on the main thread, so read the
  layout there at the start and when it changes. In a real app a window came after 12 ms instead of 255.
- **On X11, `xdotool type` waits 12 ms after each letter,** 0.7 s for 100. Give it `--delay 0`; GTK, Qt, Tk and xterm lost nothing.
  It also loses letters that the keyboard lacks (é on a US one), because it takes them off their spare key at once. Put them on
  spare keys yourself (`change_keyboard_mapping`) and leave them, or paste. Always leave one
  spare key empty: with none left, xdotool types nothing. Wait until Ctrl, Alt, Shift and Super are up first.
- **Now and then it takes seconds, and nobody can say why.** A drive can stand still for that long, and then every open, new or
  deleted file waits. Look for files on the way between a press and its answer: remember what was found, keep a log open and
  write to it.

## Keys and focus

- **Tab doesn't leave a field.** The kit gives Tab to its `Input`. Bind Tab and Shift+Tab again in the context `Input`, after
  `gpui_component::init`.
- **Fields of several lines** take Tab as an indent (`IndentInline`, `OutdentInline`). Catch both actions where that isn't
  wanted.
- **With `submit_on_enter(true)` Enter can still type a line break.** The field passes the action on, and when nobody stops it, the
  window types the key's own letter. When sending fails and the text stays, it has an empty line then. Put the field into a
  `div` with `.on_action(|_: &Enter, _, cx| cx.stop_propagation())`.
- **On Windows a hidden window can keep the keyboard,** and what someone types next goes nowhere. It happens when the window was
  opened with a shortcut and no other one asks for the keyboard. `Window::hide` in the starter gives it to the window below.
  When the app remembers who was in front, give it back *before* hiding: only the app in front may. Checks that keep their
  window at the back can't see this, so press the real shortcuts once and record who has the keyboard (`GetForegroundWindow`).
- **A dialog lets Tab out** without `focus_trap` from `gpui_base`. When it closes, give the focus back to what opened it.
- **A key for a field may already mean something.** Tab, Ctrl+C and the Mac menu's keys are actions, which run before a
  field's `on_key_down`. A field that records a shortcut has to use `cx.intercept_keystrokes`.
- **A Mac app without a menu has no Cmd+Q, Cmd+W, Cmd+H or Cmd+M.** GPUI adds none by itself (`platform::set_app_menu`).
- **A list that opens** needs the whole keyboard: arrows, Home, End, Page Up and Down, letters, Enter and Escape. Arrows only
  mark a row; Enter chooses.
- **`on_focus_out` also comes when the whole window goes to the back.** A list that closes on it is gone when the person comes
  back from another program. Ask `window.is_window_active()` first.
- **A shortcut that is already set can't be recorded again,** because the system takes it first. Turn all of them off while the
  person records one, and on again after it, also when they cancel.
- **Tab goes to a control that is out of sight** and the page stays where it is. A browser scrolls there, and it scrolls with
  the arrows, Page Up and Down, Home, End and Space too; GPUI does neither. Scroll to what got the focus, and listen with
  `observe_keystrokes`, leaving keys alone that a field or a list uses.
- **Keys that are only held** (Ctrl, Shift, Fn) and a few that the system keeps come to no window as a key press. Ask for them
  in a loop while recording.

## Said to nobody

A GPUI element has no name or role by itself. Without them a screen reader is silent and no check can find it. Give each
control a role and an `aria_label`; the starter's `.says(…)` and `kit.rs` do that.

- **A change that can't be saved** looks like a switch that springs back by itself. Say that it failed, and why.
- **An answer that comes after the person left the page is lost** when it is only told to that page. Saving, exporting and
  checking a key report through `ui/work.rs`, which outlives the page.
- **Text on a GPUI page can't be selected** unless it is a `SelectableText` of `gpui_base`. Use it for error messages, versions
  and folders, or support gets a photo. A `stop_propagation()` on mouse down anywhere above it kills the marking; to keep a
  press from what lies under a dialog, `.occlude()` is enough.
- **Two parts with one id** stop a debug build, but only while a screen reader listens; a release build silently leaves one out.
  Give rows an id of their own, and let the window checks run with accessibility awake.
- **A screen reader can't press what is scrolled away** by its place. Answer the action itself (`on_a11y_action` with `Click`).
  A field that hides its text must not offer `SetValue` or its value.
- **On Windows a screen reader hears of no focus at all** when the app started while another app was in use. The window was
  the active one of its program before it came to the front, so GPUI's `WM_ACTIVATE` came too early and never again. The
  starter's `NativeWindow::follow_front` says it once more. A check inside the app can't see this: ask UI Automation from
  another program which element has the focus.

## In the system around it

- **In AppleScript `app` is a word of the language** (short for "application"), so a script that names a variable like that ends
  with an error. The step that asks for a password is the one nobody tries: test the script without the password.
- **Tray:** GNOME shows no tray icon without an extension. Closing must not hide the window there, or nobody gets it back
  (`tray_is_visible`). On a Mac a click opens the menu, elsewhere it opens the window, and the Mac's icon is a black
  template image.
- **GNOME remembers a "no" to full screen screenshots for ever** and answers for the person from then on. Ask the portal again with
  `interactive(true)`: GNOME's own picker is always allowed. Escape in that picker comes back as "other", not "cancelled", so
  neither may show an error.
- **An app opened from a Mac's disk image can't replace itself.** Know it by the drive being read-only (`statfs`), not by a
  path under `/Volumes`: other drives are there too, and people keep apps on them.
- **A second start** has to hand its arguments to the first copy and end. On a Mac the system does it (`on_reopen`,
  `on_open_urls`), elsewhere the app itself (`single.rs`).
- **A debug build uses the installed app's data** unless it has a folder and an identifier of its own. `npm run dev` and the
  checks set them.
- **A trial build with another identifier can still use the real app's data,** when the folder's name is written in the code.
  Start it with the folder given, and look which files it has open (`lsof`, Process Explorer) before pressing anything. This
  changed a person's settings once.
- **On X11 the scale is read once, at the start.** Who changes it while the app runs has to start the app again.
- **Settings:** write to a new file and rename it, or a crash leaves half of one. If the file can't be read, keep it under
  another name and start with the defaults. If it can't even be opened, because another program holds it, save nothing until
  the next start. Never write over what nobody has read.
