# Optional parts

Not in the starter, because many apps don't need them. Look up the current documentation of a crate before using it, add only
what was asked for, run `npm run licenses` after it, and give each part a test. What a part sends over the internet
goes into the privacy sentence on the About page.

| Part | Build it like this | Easy to get wrong |
|------|--------------------|-------------------|
| **Secrets** (API keys, a login) | The system's own store, through the crate `keyring`. The settings file only says that there is one | A Linux desktop may have no store. Then say so and ask again at the next start; don't write the secret into a file. Never log it |
| **Database** | `rusqlite` with `bundled`, in the data folder, opened once in `AppState`. Numbered migrations in one transaction each. Copy the file before a migration | Never on the window's thread. A newer version's file must not be opened by an older app: check the number and say so |
| **Sign-in** | The website decides who has access. The app keeps a token in the system's store, asks again once a day, and goes on for some days without internet | A check only in the app can be edited away. Let the website sign the answer and check it in the app with the public half of the key |
| **License for some computers** | Send a hash of the machine's id with the app's name in it, and the computer's name, at sign-in. Signing out gives the place back | Changing how the hash is made turns every computer into a new one. Show the person their computers on the website, with a way to remove one |
| **Overlay or small window** | A second window: no title bar, `focus: false`, `WindowKind::PopUp`, `inactive_frame_interval: None` | Place it in real pixels of the screen it is on, not scaled ones, when screens have different scales. Keep it inside the visible area, and remember the place as a part of the screen, not as a number. Read "A window beside the main one" below |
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
- **Try it with two screens of different scale,** and with the second one unplugged. A computer with one screen proves none of it.

If the user sells the app: how it is paid and who gets access belongs on the website, not in the app. The app only asks whether
this person may use it.
