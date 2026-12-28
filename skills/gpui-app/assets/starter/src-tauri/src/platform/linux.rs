use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use x11rb::connection::Connection;
use x11rb::errors::ReplyOrIdError;
use x11rb::protocol::xproto::*;
use x11rb::rust_connection::RustConnection;

use crate::host::{AppHandle, Window};

/// A message of the system, for when there is no window that could show it. Which of these programs there is depends on
/// the desktop.
pub fn complain(text: &str) {
    let name = crate::names::NAME;
    for (program, args) in [("zenity", &["--error", "--no-markup", "--title", name, "--text"][..]), ("kdialog", &["--title", name, "--error"]), ("xmessage", &["-center"]), ("notify-send", &[name])] {
        if Command::new(program).args(args).arg(text).status().is_ok_and(|it| it.success()) {
            break;
        }
    }
}

/// GNOME shows no tray icons without an extension. A window hidden there could not be opened again.
pub fn tray_is_visible() -> bool {
    answer_soon(|| {
        let bus = zbus::blocking::Connection::session()?;
        let watcher = zbus::blocking::Proxy::new(
            &bus,
            "org.kde.StatusNotifierWatcher",
            "/StatusNotifierWatcher",
            "org.kde.StatusNotifierWatcher",
        )?;
        watcher.get_property("IsStatusNotifierHostRegistered")
    })
}

/// What another program says. One that doesn't answer said no.
fn answer_soon(ask: impl FnOnce() -> zbus::Result<bool> + Send + 'static) -> bool {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(ask().unwrap_or(false));
    });
    rx.recv_timeout(Duration::from_secs(1)).unwrap_or(false)
}

/// A folder or a web address.
pub fn open(target: &str) -> Result<(), String> {
    Command::new("xdg-open").arg(target).spawn().map(|_| ()).map_err(|e| e.to_string())
}

pub fn open_text(path: &Path) -> Result<(), String> {
    open(&path.to_string_lossy())
}

fn autostart_file(app: &AppHandle) -> Result<PathBuf, String> {
    let folder = dirs::config_dir().ok_or("this computer has no folder for settings")?;
    Ok(folder.join("autostart").join(format!("{}.desktop", app.name())))
}

pub fn start_with_system(app: &AppHandle, on: bool) -> Result<(), String> {
    let file = autostart_file(app)?;
    if !on {
        return match std::fs::remove_file(&file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    }
    // An AppImage runs from a folder that is gone afterwards, and says itself where it is.
    let program = std::env::var_os("APPIMAGE").map(PathBuf::from).map_or_else(std::env::current_exe, Ok).map_err(|e| e.to_string())?;
    let entry = autostart_entry(&app.name(), &program.to_string_lossy());
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    std::fs::write(&file, entry).map_err(|e| e.to_string())
}

/// Some desktops switch an entry off by changing it, and leave the file there.
pub fn starts_with_system(app: &AppHandle) -> bool {
    let entry = autostart_file(app).ok().and_then(|f| std::fs::read_to_string(f).ok());
    entry.is_some_and(|e| is_on(&e))
}

fn is_on(entry: &str) -> bool {
    !entry.lines().map(|l| l.replace(' ', "")).any(|l| l == "Hidden=true" || l == "X-GNOME-Autostart-enabled=false")
}

fn autostart_entry(name: &str, program: &str) -> String {
    // With `TryExec` the desktop skips the entry once the program is gone.
    let plain = program.replace('\\', r"\\");
    format!("[Desktop Entry]\nType=Application\nName={name}\nTryExec={plain}\nExec={} --minimized\nTerminal=false\n", quoted(program))
}

/// The file format takes one layer of backslashes away, and the command line in it another one.
fn quoted(word: &str) -> String {
    let mut out = String::from('"');
    for c in word.chars() {
        match c {
            '\\' => out.push_str(r"\\\\"),
            '"' | '`' | '$' => out.extend(['\\', '\\', c]),
            '%' => out.push_str("%%"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn system_name() -> String {
    std::fs::read_to_string("/etc/os-release").ok().and_then(|text| pretty_name(&text)).unwrap_or_else(|| "Linux".into())
}

/// The person turned animations off for the whole desktop. Asked once, as the desktop may take its time.
pub fn less_motion() -> bool {
    static LESS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *LESS.get_or_init(|| {
        answer_soon(|| {
            let bus = zbus::blocking::Connection::session()?;
            let desktop = zbus::blocking::Proxy::new(&bus, "org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop", "org.freedesktop.portal.Settings")?;
            let on: zbus::zvariant::OwnedValue = desktop.call("ReadOne", &("org.gnome.desktop.interface", "enable-animations"))?;
            Ok(!bool::try_from(on)?)
        })
    })
}

fn pretty_name(os_release: &str) -> Option<String> {
    let value = os_release.lines().find_map(|l| l.strip_prefix("PRETTY_NAME="))?;
    Some(value.trim().trim_matches(['"', '\'']).to_string()).filter(|v| !v.is_empty())
}

x11rb::atom_manager! {
    Atoms: AtomsCookie {
        WM_CHANGE_STATE,
        WM_STATE,
        _NET_ACTIVE_WINDOW,
    }
}

const ICONIC: u32 = 3;
/// The source of a request that stands for the person. Others may only make the window blink.
const PERSON: u32 = 2;

fn for_window_managers() -> EventMask {
    EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY
}

struct Server {
    c: RustConnection,
    root: u32,
    atoms: Atoms,
}

impl Server {
    fn open() -> Result<Self, String> {
        let open = |c: RustConnection, number: usize| -> Result<Self, ReplyOrIdError> {
            let atoms = Atoms::new(&c)?.reply()?;
            let root = c.setup().roots[number].root;
            Ok(Self { c, root, atoms })
        };
        let (c, number) = x11rb::connect(None).map_err(|e| e.to_string())?;
        open(c, number).map_err(|e| e.to_string())
    }

    fn get() -> Option<&'static Self> {
        static SERVER: OnceLock<Option<Server>> = OnceLock::new();
        SERVER.get_or_init(|| Self::open().inspect_err(|e| log::error!("no connection for windows: {e}")).ok()).as_ref()
    }

    /// Asks the window manager for something.
    fn request(&self, window: u32, what: Atom, data: [u32; 5]) -> Answer {
        self.c.send_event(false, self.root, for_window_managers(), ClientMessageEvent::new(32, window, what, data))?;
        Ok(())
    }

    fn numbers(&self, window: u32, name: Atom) -> Vec<u32> {
        let reply = || self.c.get_property(false, window, name, AtomEnum::ANY, 0, 64).ok()?.reply().ok()?.value32().map(|v| v.collect());
        reply().unwrap_or_default()
    }
}

type Answer = Result<(), ReplyOrIdError>;

/// What a window of the app can be told, from any thread. Desktops with Wayland understand it as well: they run X11 for apps
/// like this one. Windows of the app stay until it ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NativeWindow(u32);

impl NativeWindow {
    pub fn of(window: &gpui::Window) -> Option<Self> {
        match HasWindowHandle::window_handle(window).ok()?.as_raw() {
            RawWindowHandle::Xcb(handle) => Some(Self(handle.window.get())),
            RawWindowHandle::Xlib(handle) => Some(Self(handle.window as u32)),
            _ => None,
        }
    }

    fn with<R>(self, work: impl FnOnce(&Server, u32) -> Result<R, ReplyOrIdError>) -> Option<R> {
        let server = Server::get()?;
        let done = work(server, self.0).and_then(|done| server.c.flush().map(|_| done).map_err(Into::into));
        done.inspect_err(|e| log::warn!("a window did not do what it was told: {e}")).ok()
    }

    /// The desktop paints the title bar.
    pub fn dark(self, _on: bool) {}

    pub fn hide(self) {
        self.with(|s, w| {
            s.c.unmap_window(w)?;
            // Only this tells a window manager about one that is minimized.
            let gone = UnmapNotifyEvent { response_type: UNMAP_NOTIFY_EVENT, sequence: 0, event: s.root, window: w, from_configure: false };
            s.c.send_event(false, s.root, for_window_managers(), gone)?;
            Ok(())
        });
    }
}

impl Window {
    pub fn show(&self) {
        self.native.with(|s, w| {
            s.c.map_window(w)?;
            Ok(())
        });
    }

    pub fn hide(&self) {
        self.native.hide();
    }

    pub fn is_visible(&self) -> bool {
        self.is_minimized() || self.native.with(|s, w| Ok(s.c.get_window_attributes(w)?.reply()?.map_state != MapState::UNMAPPED)).unwrap_or(false)
    }

    pub fn minimize(&self) {
        self.native.with(|s, w| s.request(w, s.atoms.WM_CHANGE_STATE, [ICONIC, 0, 0, 0, 0]));
    }

    pub fn unminimize(&self) {
        if self.is_minimized() {
            self.show();
        }
    }

    pub fn is_minimized(&self) -> bool {
        self.native.with(|s, w| Ok(s.numbers(w, s.atoms.WM_STATE).first() == Some(&ICONIC))).unwrap_or(false)
    }

    pub fn set_focus(&self) {
        self.native.with(|s, w| s.request(w, s.atoms._NET_ACTIVE_WINDOW, [PERSON, x11rb::CURRENT_TIME, 0, 0, 0]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_entry_starts_the_program_whatever_its_path() {
        let exec = |p: &str| autostart_entry("{{name}}", p).lines().find_map(|l| l.strip_prefix("Exec=")).unwrap().to_string();
        assert_eq!(exec("/usr/bin/app"), r#""/usr/bin/app" --minimized"#);
        assert_eq!(exec("/home/a b/100%/$x.AppImage"), r#""/home/a b/100%%/\\$x.AppImage" --minimized"#);
    }

    #[test]
    fn an_entry_switched_off_by_the_desktop_counts_as_off() {
        let entry = autostart_entry("{{name}}", "/usr/bin/app");
        assert!(is_on(&entry));
        assert!(!is_on(&format!("{entry}Hidden=true\n")) && !is_on(&format!("{entry}X-GNOME-Autostart-enabled=false\n")));
    }

    #[test]
    fn the_system_is_named_as_it_names_itself() {
        assert_eq!(pretty_name("ID=ubuntu\nPRETTY_NAME=\"Ubuntu 24.04.3 LTS\"\n").as_deref(), Some("Ubuntu 24.04.3 LTS"));
        assert_eq!(pretty_name("ID=x\n"), None);
    }
}
