# Optional parts

Not in the starter, because many apps don't need them. Look up the current documentation of a crate before using it, add only
what was asked for, run `npm run licenses` after it, and give each part a test. What a part sends over the internet
goes into the privacy sentence on the About page.

| Part | Build it like this | Easy to get wrong |
|------|--------------------|-------------------|
| **Secrets** (API keys, a login) | The system's own store, through the crate `keyring`. The settings file only says that there is one | A Linux desktop may have no store. Then say so and ask again at the next start; don't write the secret into a file. Never log it |
| **Database** | `rusqlite` with `bundled`, in the data folder, opened once in `AppState`. Numbered migrations in one transaction each. Copy the file before a migration | Never on the window's thread. A newer version's file must not be opened by an older app: check the number and say so |
| **Sign-in** | The website decides who has access. The app keeps a token in the system's store, asks again once a day, and goes on for some days without internet | A check only in the app can be edited away. Let the website sign the answer and check it in the app with the public half of the key |
| **License for some computers** | Send a hash of the machine's id with the app's name in it, and the computer's name, at sign-in. Signing out gives the place back | Changing how the hash is made turns every computer into a new one. Show the person their computers on the website, with a way to remove one. In the app say whose license it is and give a paid copy a small badge ("Pro") beside its name. Never show the day until which it works offline: people read it as the end of what they paid for. Say it only when a few days are left without internet |
| **Overlay or small window** | A second window: no title bar, `focus: false`, `WindowKind::PopUp`, `inactive_frame_interval: None` | Place it in real pixels of the screen it is on, not scaled ones, when screens have different scales. Keep it inside the visible area, and remember the place as a part of the screen, not as a number. Read "A window beside the main one" below |
| **No title bar of the system** | The page's own header reaches the upper edge, moves the window, and has minimize, maximize and close at its right end. A Mac keeps its three lights | A bar above a header says everything twice, so ask whether the person wants this in every app with a header of its own; Dennis does. Read "The top edge without a bar" below |
| **Text into other apps** | Clipboard and the paste keys, then the old clipboard back. On a Mac this needs the permission for Accessibility | The person may still hold the shortcut's own keys: wait until they are up. The permission hangs on the app's signature, so a test build with another one asks again |
| **MCP server** | A second start of the same program with `--mcp`, which talks over stdin and stdout and asks the running app over the same way as `single.rs` | Nothing else may be written to stdout. Off by default for whatever changes data, and shown in the settings with the line to copy |
| **Large downloads** | A time limit for the connection and for silence, none for the whole file. Go on where it stopped, check size and SHA-256, rename at the end | Progress at most a few times a second, or the window only draws numbers |
| **Notifications** | `cx.show_system_notification`, only when the window isn't in front | On a Mac they need the bundle, and the person's permission |
| **More languages** | All sentences in one module first, then a file for each language | Checks find things by name: let them run in one fixed language |
| **Usage numbers** | Off until the person says yes, and only counts | It changes the privacy sentence and the website's policy too |

## A window beside the main one

- **A press on it takes the keyboard away** from the program that the person writes in, also with `focus: false`. On Windows
  GPUI answers `WM_MOUSEACTIVATE` with "activate": answer it first with `MA_NOACTIVATE` in a `SetWindowSubclass` handler, and
  set `WS_EX_NOACTIVATE`. On a Mac the pop-up is a panel: `setBecomesKeyOnlyIfNeeded: true`. X11 pop-ups never get it.
- **To remember the screen,** use a name that stays the same after a restart: on a Mac `CGDisplayModelNumber`, not the display's
  number. On X11 GPUI reports all monitors as one display; ask RandR (`x11rb` with the feature `randr`), and take the
  panels of the desktop off with `_NET_WORKAREA`, which counts for the main monitor only.
- **Its window must not be seen around what it shows,** and `WindowBackgroundAppearance::Transparent` alone is not enough. On
  Windows GPUI opens pop-ups without a style, and the system makes that a window with a title, whose frame and large shadow stand
  around the see-through part: clear `WS_CAPTION | WS_THICKFRAME | WS_SYSMENU`, set `WS_POPUP`, set `DWMWA_NCRENDERING_POLICY` to
  `DWMNCRP_DISABLED`, then `SetWindowPos` with `SWP_FRAMECHANGED`. On a Mac `setHasShadow: false`, or the system adds a shadow
  of its own. On Linux without a compositor (plain `openbox`, some remote desktops) see-through is black: ask who owns
  `_NET_WM_CM_S<screen>`, and with nobody there cut the window to its shape (`x11rb` with the feature `shape`).
- **Something that moves all the time** is cheaper painted on one `canvas` than laid out from many elements. Draw it only while
  it moves.
- **Empty it before it hides.** A hidden window gets no paint, so the next show flashes what was there. Draw nothing first, wait
  until that picture is out (`cx.defer` from `render` runs after it), then hide.
- **Measure what it shows with a width given.** A window that starts hidden has a wrong size until it is placed, and text wrapped
  to that size gives a wrong height.
- **Check where it is drawn with `ClientToScreen`,** not with `GetWindowRect`. The outer frame can be right while everything
  inside is shifted by an invisible border; a check that used the frame missed 8 px for a whole version.
- **If all of it moves the window (`WindowControlArea::Drag`), every button in it needs `.occlude()`,** like in the header (see "The
  top edge without a bar" below). Without it, Windows swallows the first presses and only a quick second one gets
  through: "the button needs a few clicks". A check that presses inside of the app never notices. Ask the window with
  `WM_NCHITTEST` for the middle of every button in every state (1 is right, 2 moves the window), and press once with the real mouse.
- **A list or menu opens in the window that draws the layer,** which is the main one. Remember the window of each list, and let the
  other window draw its own lists and hand its keys to them first.
- **Try it with two screens of different scale,** and with the second one unplugged. A computer with one screen proves none of it.

If the user sells the app: how it is paid and who gets access belongs on the website, not in the app. The app only asks whether
this person may use it.

## Showing that something is going on

One place for all of it, a pill at the bottom above the bars, instead of one per page:

- **Nothing before 200 ms, then at least 600 ms.** What is over sooner only flickers, and what was seen has to be readable. Work
  that knows at its start that it has many steps shows itself at once.
- **Say how far it is when that is known:** "Deleting screenshots 12 of 40" or a percentage, with a ring that fills. A spinner
  only when nobody knows. Make the numbers as wide as they get, so that nothing moves, and tell the window only about steps
  that can be seen (200 for a whole ring), not about every file.
- **Deleting takes the things out of the list first** and the files after it, on another thread, without a lock while files go.
  Say the number at the end ("40 screenshots deleted").
- **The button that was pressed** gets a spinner in place of its icon after the same 200 ms, and takes no second press. It keeps its
  width and doesn't fade.
- **A page that loads** shows a spinner in its middle, after the same time, not an empty page.
- **Check it** with hundreds of made-up files in the real window, and take a picture while it runs.

## The top edge without a bar

- **Open the window** with `TitlebarOptions { appears_transparent: true, .. }` on Windows and the Mac and
  `WindowDecorations::Client` on Linux. A Linux desktop may keep its own bar all the same: look at
  `window.window_decorations()` each time it draws, and leave the own buttons away for `Decorations::Server`.
- **Mac:** `traffic_light_position` puts the lights in the middle of the header, and the header leaves about 96 px free for
  them, except on a full screen.
- **The whole header is `WindowControlArea::Drag`, and everything in it that can be pressed lies in an element with
  `.occlude()`.** Without that, Windows takes a press on it for the start of a move. On Linux call `start_window_move` at the
  first movement after a press, not at the press, or a double click never comes.
- **Maximize is `WindowControlArea::Max`,** so that Windows 11 shows its layouts there. GPUI makes a window large on Windows but
  doesn't bring it back: `ShowWindowAsync(SW_RESTORE)`.
- **A right click on the header opens nothing on Windows,** where `show_window_menu` does nothing. Post message `0x313` to the
  window with the place of the mouse on the screen.
- **The buttons:** the same height, roundness and grey as the other buttons of the header, red only for close and only under
  the mouse, paler while another window is in front. What can be pressed goes to the very corner, so the mouse only has to be
  thrown there. A thin line parts them from the page's own buttons, and only where the page has some. They lie over the
  dim layer of a dialog, and lists that open still lie over them.
- **`viewport_size` includes the shadow on Linux.** Take `gpui_component::window_paddings` and the line off before deciding what fits.
- **The size at the start** gets smaller by the height of the old bar on Windows (`AdjustWindowRectExForDpi`), or the window opens
  too high.
- **Check it** at every size down to the smallest: nothing lies under the buttons, nothing is cut off. On Windows ask the real
  window with `WM_NCHITTEST` after moving the pointer there, because GPUI answers with where the mouse was last. Then once with a
  real mouse: drag, drag from a button, double click, edges, right click, layouts.
