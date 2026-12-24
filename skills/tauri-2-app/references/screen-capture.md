# Screenshots: capturing the screen and picking an area

For an app that takes screenshots with `xcap` (Windows, macOS, X11) and the desktop portal (`ashpd`, Wayland). Seen working on Windows with mixed scales and on X11. The macOS and Wayland parts come from documentation and a build that compiles, so check them in the real app.

## Picking an area on a frozen picture

- Capture every monitor first, then show each picture in its own borderless, always-on-top window. Nothing moves while the user picks, menus and tooltips stay in the picture, and the overlay is never in it.
- Build the overlay windows a moment after the start and only hide them later. Building them at the hotkey costs a few hundred milliseconds each. Create them on demand for a monitor plugged in since. Guard "find it or build it" with a mutex (never on the main thread): a hotkey pressed while the windows are still being prepared otherwise builds the same label twice, and the second page stays forever. That happens most when the app opens with the computer.
- Show an overlay only when its page reports that the picture is drawn, or an empty window flashes. Keep a time limit (1.5 s) after which it is shown anyway: macOS suspends the page of a window hidden for about five minutes, and such a page never reports. Also set `background_throttling(BackgroundThrottlingPolicy::Disabled)` on the overlays and `"backgroundThrottling": "disabled"` on a main window that works while hidden; both need macOS 14.
- Send selections as fractions of the monitor (0 to 1) and crop the captured picture in Rust. Then no display scale enters the calculation. `xcap` reports pixels on Windows and points on macOS, so match its monitors to Tauri's by comparing both ways.
- With mixed display scales, moving a window to another monitor resizes it. Set position and size, show it, then set both again.
- Send the frozen picture as eight PNG strips (RGB, `CompressionType::Fast`, `FilterType::Up`), encoded on scoped threads and returned as raw `tauri::ipc::Response` bytes. The page turns them into `ImageBitmap`s and draws them on one canvas. WebView2 takes in only about 130 MB per second, so a 32 MB BMP of a 4K screen needed 250 ms to arrive; the strips are 2.6 MB and take 6 ms to encode. With three screens, the last overlay came up after 200 to 320 ms instead of 560 to 820 ms.
- Pass the session id with every request, so an old picture is never shown.
- Capture each monitor on its own thread and list the windows at the same time. `xcap::Monitor` isn't `Sync` on Windows, so each thread looks its monitor up again by index.
- Only one overlay has the keyboard. Register Escape as a global shortcut while the overlays are open and unregister it when they close.
- A second hotkey while the overlays are open must do nothing (one `AtomicBool`), and every way out has to clear it.
- Hide your own window about 200 ms before a capture started from it; the system fades windows out.

## Per system

- **macOS**: without Screen Recording permission the capture succeeds and shows only the wallpaper. Ask `CGPreflightScreenCaptureAccess` first, and tell the user that the app has to be opened again after they allow it.
- **Wayland**: the app can't grab the screen or receive global hotkeys. Use the portal's screenshot dialog, accept `<app> --capture region` through the single-instance plugin, and show that command in Settings for a shortcut in the desktop's own settings.
- **Linux**: clipboard contents belong to the process that set them. Keep one `arboard::Clipboard` alive in the app state.

## The editor

- Draw the preview and the export with the same canvas code, at different scales. WebKit has no `ctx.filter`, so blur the pixels yourself (three box blurs are close to a Gaussian).
- Read the picture's pixels once, not during a drag. `getImageData` on a canvas that lives on the graphics card made frames of 40 to 75 ms, and now and then froze the page for seconds. Draw the picture several times smaller into a canvas with `willReadFrequently: true` and derive everything from that: one blurred or pixelated copy of the whole picture per strength, with each cover cut out of it. Moving a cover is then only a `drawImage`.
- Reading the full 4K picture for that copy, and averaging it in JavaScript, took about 90 ms on every open; drawing it reduced takes 17 ms and no pixel differs by more than 2 levels of 255. If the size doesn't divide evenly, fill the last row and column completely, or the original shows through a cover there.
- Keep the original file and save the edit as data beside it, so covers can be moved later.
- Colors picked from the picture are computed after the covers are applied, or a hidden part shows up in the background. Limit the second hue of a gradient to about 70° from the first; opposite hues mix to grey in the middle.
- After a click, focus stays on the toolbar button, so Enter presses it again instead of applying the crop. Move focus off it when the user starts on the canvas, and let Enter apply unless focus is inside the floating controls.
- Say in the interface or README that blur and pixelation can sometimes be reversed, and offer a solid cover.

## Checking it

- Never look at the user's own screen for this. Open a borderless window with a pattern whose pixels encode their position, one per monitor, drag over it with real input, and compare the saved file pixel by pixel. That proves the scale and the offset at once.
- Open overlays only after the computer has had no input for 20 s (`GetLastInputInfo`), and close them at once. One that stayed up for a second while its user was working took their click as a selection and replaced what was on their clipboard.
- Compare speed with the previous build by running old and new in turns: `msiexec /a <old.msi> /qn TARGETDIR=<scratch>` unpacks it without installing. Another build running on the computer doubles every number, so figures from different moments prove nothing. Reset the test picture before each round; covers saved by the last round make the next open slower.
- Open the test picture by its id, never as the first in the list. A new capture by the user moves it, and the check then edits theirs.
- Check the first seconds too: press the hotkey when the first overlay page exists, and count the pages afterwards. There must be one per monitor.
- Close every overlay at the end of a check, also after a failure. One left open looks like a frozen computer, and what the user then picks lands in the history and on the clipboard.
- `document.visibilityState` stays `"visible"` in a hidden WebView2 window. Ask Rust whether a window is shown.
- Checks overwrite the clipboard. Save what was on it, and put it back only if it still holds your test picture.
