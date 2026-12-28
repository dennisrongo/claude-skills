use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use dispatch2::{run_on_main, DispatchQueue};
use gpui::{Menu, MenuItem};
use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSView, NSWindow, NSWindowStyleMask, NSWorkspace};
use objc2_foundation::NSProcessInfo;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use crate::host::{AppHandle, Window};
use crate::windows;

/// A message of the system, for when there is no window that could show it. Waits until it was read.
pub fn complain(text: &str) {
    let script = ["on run what", "display alert (item 1 of what) message (item 2 of what)", "end run"];
    let _ = Command::new("/usr/bin/osascript").args(script.iter().flat_map(|line| ["-e", line])).args([crate::names::NAME, text]).status();
}

/// A folder or a web address.
pub fn open(target: &str) -> Result<(), String> {
    open_with(&[target])
}

/// In the text editor. Other programs may be set to open the file's own type.
pub fn open_text(path: &Path) -> Result<(), String> {
    open_with(&["-t", &path.to_string_lossy()])
}

fn open_with(args: &[&str]) -> Result<(), String> {
    Command::new("open").args(args).spawn().map(|_| ()).map_err(|e| e.to_string())
}

gpui::actions!({{snake}}, [About, Settings, Quit, Hide, HideOthers, ShowAll, Minimize, Close]);

/// The system's own Quit would end the app before the last change is saved.
pub fn set_app_menu(app: &AppHandle, cx: &mut gpui::App) {
    let page = |app: &AppHandle, page: fn() -> windows::PageRequest| {
        let app = app.clone();
        move |cx: &mut gpui::App| {
            let _ = &cx;
            windows::ask_page(&app, page());
            windows::show_main(&app);
        }
    };
    let (about, settings, own) = (page(app, || windows::PageRequest::About), page(app, || windows::PageRequest::Settings), app.clone());
    cx.on_action(move |_: &About, cx| about(cx));
    cx.on_action(move |_: &Settings, cx| settings(cx));
    cx.on_action(move |_: &Quit, _| windows::quit(&own));
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    cx.on_action(|_: &Minimize, _| front_window(|w| w.performMiniaturize(None)));
    cx.on_action(|_: &Close, _| front_window(|w| w.performClose(None)));
    let key = |keys: &str, action: Box<dyn gpui::Action>, cx: &gpui::App| gpui::KeyBinding::load(keys, action, None, false, None, cx).ok();
    let keys: Vec<_> = [
        key("cmd-q", Box::new(Quit), cx),
        key("cmd-,", Box::new(Settings), cx),
        key("cmd-h", Box::new(Hide), cx),
        key("alt-cmd-h", Box::new(HideOthers), cx),
        key("cmd-m", Box::new(Minimize), cx),
        key("cmd-w", Box::new(Close), cx),
    ]
    .into_iter()
    .flatten()
    .collect();
    cx.bind_keys(keys);
    cx.set_menus([
        Menu::new("{{name}}").items([
            MenuItem::action("About {{name}}", About),
            MenuItem::separator(),
            MenuItem::action("Settings…", Settings),
            MenuItem::separator(),
            MenuItem::action("Hide {{name}}", Hide),
            MenuItem::action("Hide Others", HideOthers),
            MenuItem::action("Show All", ShowAll),
            MenuItem::separator(),
            MenuItem::action("Quit {{name}}", Quit),
        ]),
        Menu::new("Window").items([MenuItem::action("Minimize", Minimize), MenuItem::action("Close", Close)]),
    ]);
}

/// After the work that GPUI is in the middle of, because the system tells it at once what happens to its window.
fn front_window(work: fn(&NSWindow)) {
    on_main(move |main| {
        if let Some(window) = NSApplication::sharedApplication(main).keyWindow() {
            work(&window);
        }
    });
}

/// Later, on the main thread.
fn on_main(work: impl FnOnce(MainThreadMarker) + Send + 'static) {
    DispatchQueue::main().exec_async(move || work(MainThreadMarker::new().expect("the main queue runs on the main thread")));
}

/// The icon, and whether it is a black template that the system recolours.
pub fn tray_icon() -> (&'static [u8], bool) {
    (include_bytes!("../../icons/tray-template.png"), true)
}

/// A program started from the disk image or from Downloads runs in a place where nothing can be written. Another drive is
/// under /Volumes too, but an app can live there.
pub fn runs_from_download(program: &Path) -> bool {
    let Ok(path) = CString::new(program.as_os_str().as_bytes()) else { return false };
    // SAFETY: the path ends with a zero, and the answer is only read after the system has filled it in.
    unsafe {
        let mut drive: libc::statfs = std::mem::zeroed();
        libc::statfs(path.as_ptr(), &mut drive) == 0 && drive.f_flags & libc::MNT_RDONLY as u32 != 0
    }
}

fn autostart_file(app: &AppHandle) -> Result<PathBuf, String> {
    let home = dirs::home_dir().ok_or("there is no home folder")?;
    Ok(home.join("Library/LaunchAgents").join(format!("{}.plist", app.name())))
}

pub fn start_with_system(app: &AppHandle, on: bool) -> Result<(), String> {
    let file = autostart_file(app)?;
    if !on {
        return match std::fs::remove_file(&file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    }
    let program = std::env::current_exe().map_err(|e| e.to_string())?;
    if runs_from_download(&program) {
        return Err("Move {{name}} to your Applications folder first, then open it from there".into());
    }
    let entry = autostart_entry(&app.name(), &app.identifier(), &program.to_string_lossy());
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    std::fs::write(&file, entry).map_err(|e| e.to_string())
}

pub fn starts_with_system(app: &AppHandle) -> bool {
    autostart_file(app).is_ok_and(|f| f.exists())
}

/// The identifier lets the system settings show the app's name and icon.
fn autostart_entry(name: &str, identifier: &str, program: &str) -> String {
    let safe = |text: &str| text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>Label</key>
	<string>{}</string>
	<key>AssociatedBundleIdentifiers</key>
	<string>{}</string>
	<key>ProgramArguments</key>
	<array>
		<string>{}</string>
		<string>--minimized</string>
	</array>
	<key>RunAtLoad</key>
	<true/>
</dict>
</plist>
"#,
        safe(name),
        safe(identifier),
        safe(program),
    )
}

pub fn system_name() -> String {
    let v = NSProcessInfo::processInfo().operatingSystemVersion();
    format!("macOS {}.{}.{}", v.majorVersion, v.minorVersion, v.patchVersion)
}

/// The person turned animations off for the whole system.
pub fn less_motion() -> bool {
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}

pub fn hide_window(window: &Window) {
    let left = window.native.with(|w, _| {
        let full = w.styleMask().contains(NSWindowStyleMask::FullScreen);
        if full {
            w.toggleFullScreen(None);
        }
        full
    });
    if left == Some(true) {
        // Hiding a full-screen window leaves a black screen behind until the exit animation is over.
        std::thread::sleep(std::time::Duration::from_millis(1000));
    }
    window.hide();
}

/// What a window of the app can be told, from any thread. All of it happens on the main thread, and whoever asked waits until
/// it is done there. This is the address of the view that GPUI draws in, and windows of the app stay until it ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NativeWindow(usize);

impl NativeWindow {
    pub fn of(window: &gpui::Window) -> Option<Self> {
        match HasWindowHandle::window_handle(window).ok()?.as_raw() {
            RawWindowHandle::AppKit(handle) => Some(Self(handle.ns_view.as_ptr() as usize)),
            _ => None,
        }
    }

    fn with<R: Send>(self, work: impl FnOnce(&NSWindow, MainThreadMarker) -> R + Send) -> Option<R> {
        run_on_main(move |main| {
            // SAFETY: no window of the app is ever closed, so the view is still there, and this is the main thread.
            let view = unsafe { &*(self.0 as *const NSView) };
            view.window().map(|window| work(&window, main))
        })
    }

    /// GPUI already tells the title bar.
    pub fn dark(self, _on: bool) {}
}

impl Window {
    pub fn show(&self) {
        self.native.with(|w, _| w.makeKeyAndOrderFront(None));
    }

    pub fn hide(&self) {
        self.native.with(|w, _| w.orderOut(None));
    }

    pub fn is_visible(&self) -> bool {
        self.native.with(|w, _| w.isVisible()).unwrap_or(false)
    }

    pub fn minimize(&self) {
        self.native.with(|w, _| w.miniaturize(None));
    }

    pub fn unminimize(&self) {
        self.native.with(|w, _| {
            if w.isMiniaturized() {
                w.deminiaturize(None);
            }
        });
    }

    pub fn is_minimized(&self) -> bool {
        self.native.with(|w, _| w.isMiniaturized()).unwrap_or(false)
    }

    pub fn set_focus(&self) {
        self.native.with(|w, main| {
            // The newer call only asks, and a hotkey is no reason for the system to say yes.
            #[allow(deprecated)]
            NSApplication::sharedApplication(main).activateIgnoringOtherApps(true);
            w.makeKeyAndOrderFront(None);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_accepts_the_entry_and_reads_the_path_back() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("entry.plist");
        std::fs::write(&file, autostart_entry("{{name}}", "com.example.app", "/Applications/A & <B>/x")).unwrap();
        let out = Command::new("plutil").args(["-extract", "ProgramArguments", "json", "-o", "-"]).arg(&file).output().unwrap();
        let read: Vec<String> = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(read, ["/Applications/A & <B>/x", "--minimized"]);
    }

    #[test]
    fn only_where_nothing_can_be_written_an_app_is_loose() {
        let dir = tempfile::tempdir().unwrap();
        assert!(runs_from_download(Path::new("/bin/ls")));
        assert!(!runs_from_download(dir.path()));
        assert!(!runs_from_download(Path::new("/Applications")));
    }

    #[test]
    fn the_system_says_which_one_it_is() {
        assert!(system_name().starts_with("macOS 1") || system_name().starts_with("macOS 2"), "{}", system_name());
    }
}
