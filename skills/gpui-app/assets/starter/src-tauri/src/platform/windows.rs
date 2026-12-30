use std::io;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DwmSetWindowAttribute, DWMWA_CLOAKED, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTOPRIMARY};
use windows_sys::Win32::System::Registry::{
    RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_SZ, RRF_NOEXPAND, RRF_RT_ANY,
};
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC,
    VK_MENU, VK_PAUSE, VK_SCROLL, VK_SNAPSHOT,
};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, EnumWindows, GetForegroundWindow, GetShellWindow, GetWindow, GetWindowLongPtrW, GetWindowThreadProcessId, IsIconic, IsWindowVisible, MessageBoxW, PostMessageW, SetForegroundWindow, SetWindowPos, ShowWindow,
    SystemParametersInfoW, ASFW_ANY, GWL_EXSTYLE, GWL_STYLE, GW_OWNER, MB_ICONERROR, MB_OK, SPI_GETCLIENTAREAANIMATION, SWP_NOACTIVATE, SWP_NOZORDER, SW_HIDE, SW_MINIMIZE,
    SW_RESTORE, SW_SHOW, WA_ACTIVE, WM_ACTIVATE, WM_APP, WM_NCACTIVATE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
};

use crate::host::{AppHandle, Window};

/// A message of the system, for when there is no window that could show it. Waits until it was read.
pub fn complain(text: &str) {
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<_>>();
    unsafe { MessageBoxW(std::ptr::null_mut(), wide(text).as_ptr(), wide(crate::names::NAME).as_ptr(), MB_OK | MB_ICONERROR) };
}

/// A folder or a web address.
pub fn open(target: &str) -> Result<(), String> {
    Command::new("explorer").arg(target).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// In the text editor. Other programs may be set to open the file's own type.
pub fn open_text(path: &Path) -> Result<(), String> {
    Command::new("notepad").arg(path).spawn().map(|_| ()).map_err(|e| e.to_string())
}

pub fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    // The app's data folder belongs to this user.
    std::fs::write(path, bytes)
}

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// What was switched on or off in the Task Manager, which wins over `RUN`.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn read_value(root: HKEY, key: &str, name: &str) -> Option<Vec<u8>> {
    let (key, name) = (wide(key), wide(name));
    let mut data = vec![0u8; 1024];
    let mut size = data.len() as u32;
    let flags = RRF_RT_ANY | RRF_NOEXPAND;
    // SAFETY: both names end in a zero, and `size` is the size of `data`.
    let result = unsafe { RegGetValueW(root, key.as_ptr(), name.as_ptr(), flags, std::ptr::null_mut(), data.as_mut_ptr().cast(), &mut size) };
    if result != ERROR_SUCCESS {
        return None;
    }
    data.truncate(size as usize);
    Some(data)
}

fn read_text(root: HKEY, key: &str, name: &str) -> Option<String> {
    let units: Vec<u16> = read_value(root, key, name)?.as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)).collect();
    Some(String::from_utf16_lossy(&units).trim_end_matches('\0').to_string())
}

fn write_text(root: HKEY, key: &str, name: &str, text: &str) -> Result<(), String> {
    let (key, name, text) = (wide(key), wide(name), wide(text));
    // SAFETY: all three end in a zero, and the size counts the bytes of `text`.
    let result = unsafe { RegSetKeyValueW(root, key.as_ptr(), name.as_ptr(), REG_SZ, text.as_ptr().cast(), (text.len() * 2) as u32) };
    checked(result)
}

fn delete_value(root: HKEY, key: &str, name: &str) -> Result<(), String> {
    let (key, name) = (wide(key), wide(name));
    // SAFETY: both names end in a zero.
    match unsafe { RegDeleteKeyValueW(root, key.as_ptr(), name.as_ptr()) } {
        ERROR_FILE_NOT_FOUND => Ok(()),
        result => checked(result),
    }
}

fn checked(result: u32) -> Result<(), String> {
    if result == ERROR_SUCCESS { Ok(()) } else { Err(std::io::Error::from_raw_os_error(result as i32).to_string()) }
}

/// The first byte is odd for a program that was switched off.
fn is_approved(entry: Option<Vec<u8>>) -> bool {
    entry.is_none_or(|e| e.first().is_none_or(|b| b & 1 == 0))
}

pub fn starts_with_system(app: &AppHandle) -> bool {
    let name = &app.name();
    read_value(HKEY_CURRENT_USER, RUN, name).is_some() && is_approved(read_value(HKEY_CURRENT_USER, APPROVED, name))
}

pub fn start_with_system(app: &AppHandle, on: bool) -> Result<(), String> {
    let name = &app.name();
    if on {
        let program = std::env::current_exe().map_err(|e| e.to_string())?;
        write_text(HKEY_CURRENT_USER, RUN, name, &format!("\"{}\" --minimized", program.display()))?;
    } else {
        delete_value(HKEY_CURRENT_USER, RUN, name)?;
    }
    delete_value(HKEY_CURRENT_USER, APPROVED, name)
}

pub fn system_name() -> String {
    const KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let read = |name: &str| read_text(HKEY_LOCAL_MACHINE, KEY, name).unwrap_or_default();
    name_of(&read("ProductName"), &read("CurrentBuildNumber"))
}

fn name_of(product: &str, build: &str) -> String {
    // Windows 11 still calls itself Windows 10 there.
    let newer = build.parse::<u32>().is_ok_and(|b| b >= 22000);
    let product = if newer { product.replacen("Windows 10", "Windows 11", 1) } else { product.to_string() };
    format!("{} (10.0.{build})", if product.is_empty() { "Windows" } else { &product })
}

/// A key that is held now, and that no window hears of.
pub fn quiet_key() -> Option<&'static str> {
    [(VK_SNAPSHOT, "printscreen"), (VK_PAUSE, "pause"), (VK_SCROLL, "scrolllock")].into_iter().find(|(key, _)| unsafe { GetAsyncKeyState(i32::from(*key)) } < 0).map(|(_, name)| name)
}

/// The person turned animations off for the whole system.
pub fn less_motion() -> bool {
    let mut on = 1i32;
    // SAFETY: the call writes one BOOL to the place it is given.
    let read = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
    read != 0 && on == 0
}

/// The copy that was started a moment ago may come to the front, and passes that on to the app that runs already.
pub fn let_others_show() {
    // SAFETY: only takes a number.
    unsafe { AllowSetForegroundWindow(ASFW_ANY) };
}

/// GPUI heard that the main window is in front.
static TOLD: AtomicBool = AtomicBool::new(false);

/// Our own message: look whether GPUI heard it.
const IN_FRONT: u32 = WM_APP + 0x2a1;

/// A window can become the active one of its program before Windows lets it come to the front, such as when it starts while
/// another app is in use. Windows does not say it again then, and GPUI would tell a screen reader that nothing in the
/// window has the keyboard.
unsafe extern "system" fn tells_front(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
    // SAFETY: the calls only take the handle of a window that is there, and pass on what this was given.
    unsafe {
        let front = || GetForegroundWindow() == hwnd;
        match message {
            WM_ACTIVATE => TOLD.store(w & 0xffff != 0 && front(), Ordering::Relaxed),
            // Not at once: this can come while GPUI is at work, and mostly WM_ACTIVATE is right behind it.
            WM_NCACTIVATE if w != 0 => {
                PostMessageW(hwnd, IN_FRONT, 0, 0);
            }
            IN_FRONT => {
                if front() && !TOLD.swap(true, Ordering::Relaxed) {
                    DefSubclassProc(hwnd, WM_ACTIVATE, WA_ACTIVE as WPARAM, 0);
                }
                return 0;
            }
            _ => {}
        }
        DefSubclassProc(hwnd, message, w, l)
    }
}

/// What a window of the app can be told, from any thread. The system passes it on to the thread of the windows and waits
/// until it is done there. A handle is only a number, and every call refuses one of a window that is gone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NativeWindow(isize);

impl NativeWindow {
    pub fn of(window: &gpui::Window) -> Option<Self> {
        match HasWindowHandle::window_handle(window).ok()?.as_raw() {
            RawWindowHandle::Win32(handle) => Some(Self(handle.hwnd.get())),
            _ => None,
        }
    }

    fn hwnd(self) -> HWND {
        self.0 as HWND
    }

    /// For the main window, as soon as it is there: a screen reader hears where the keyboard is however the window came to
    /// the front.
    pub fn follow_front(self) {
        // SAFETY: the window belongs to this thread, and the function it is given stays until the app ends.
        unsafe {
            TOLD.store(GetForegroundWindow() == self.hwnd(), Ordering::Relaxed);
            SetWindowSubclass(self.hwnd(), Some(tells_front), 2, 0);
        }
    }

    /// In the middle of the first screen, with this much room inside. GPUI only gives a window that starts hidden its place
    /// when it is shown by GPUI itself.
    pub fn settle(self, width: f64, height: f64) {
        // SAFETY: every structure lives through its call and knows its size, and the others only take the handle.
        unsafe {
            let screen = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
            let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..std::mem::zeroed() };
            let (mut dpi, mut same) = (96, 96);
            if GetMonitorInfoW(screen, &mut info) == 0 || GetDpiForMonitor(screen, MDT_EFFECTIVE_DPI, &mut dpi, &mut same) < 0 {
                return;
            }
            let scale = f64::from(dpi) / 96.0;
            let mut frame = RECT { left: 0, top: 0, right: (width * scale) as i32, bottom: (height * scale) as i32 };
            let (style, more) = (GetWindowLongPtrW(self.hwnd(), GWL_STYLE) as u32, GetWindowLongPtrW(self.hwnd(), GWL_EXSTYLE) as u32);
            AdjustWindowRectExForDpi(&mut frame, style, 0, more, dpi);
            let free = info.rcWork;
            let (w, h) = ((frame.right - frame.left).min(free.right - free.left), (frame.bottom - frame.top).min(free.bottom - free.top));
            let (x, y) = (free.left + (free.right - free.left - w) / 2, free.top + (free.bottom - free.top - h) / 2);
            SetWindowPos(self.hwnd(), std::ptr::null_mut(), x, y, w, h, SWP_NOACTIVATE | SWP_NOZORDER);
        }
    }

    /// The title bar.
    pub fn dark(self, on: bool) {
        let value = u32::from(on);
        // SAFETY: the attribute is four bytes that live through the call.
        unsafe { DwmSetWindowAttribute(self.hwnd(), DWMWA_USE_IMMERSIVE_DARK_MODE as u32, (&raw const value).cast(), size_of::<u32>() as u32) };
    }

    pub fn is_visible(self) -> bool {
        // SAFETY: a handle that is no longer valid only gives 0. The same goes for the calls below.
        unsafe { IsWindowVisible(self.hwnd()) != 0 }
    }

    fn command(self, what: i32) {
        // SAFETY: see `is_visible`.
        unsafe { ShowWindow(self.hwnd(), what) };
    }
}

impl Window {
    pub fn show(&self) {
        self.native.command(SW_SHOW);
    }

    /// Windows leaves the keyboard with a hidden window when no other one asks for it, and what is typed then gets lost.
    pub fn hide(&self) {
        self.native.command(SW_HIDE);
        // SAFETY: takes nothing, and a handle that is no longer valid is refused.
        unsafe {
            if GetForegroundWindow() == self.native.hwnd() {
                SetForegroundWindow(next());
            }
        }
    }

    pub fn is_visible(&self) -> bool {
        self.native.is_visible()
    }

    pub fn minimize(&self) {
        self.native.command(SW_MINIMIZE);
    }

    pub fn unminimize(&self) {
        if self.is_minimized() {
            self.native.command(SW_RESTORE);
        }
    }

    pub fn is_minimized(&self) -> bool {
        // SAFETY: see `is_visible`.
        unsafe { IsIconic(self.native.hwnd()) != 0 }
    }

    /// Windows only lets the program that got the last key press come to the front. So it gets one that does nothing.
    pub fn set_focus(&self) {
        let hwnd = self.native.hwnd();
        // SAFETY: the pointer, the count and the size describe the same array.
        unsafe {
            if GetForegroundWindow() == hwnd {
                return;
            }
            let scan = MapVirtualKeyW(VK_MENU.into(), MAPVK_VK_TO_VSC) as u16;
            let key = |flags| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_MENU, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 } } };
            let keys = [key(KEYEVENTF_EXTENDEDKEY), key(KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP)];
            SendInput(2, keys.as_ptr(), size_of::<INPUT>() as i32);
            SetForegroundWindow(hwnd);
        }
    }
}

/// The window that someone was in before this app: the highest one that is no overlay and belongs to a program with a
/// taskbar button. The desktop, when there is none.
fn next() -> HWND {
    unsafe extern "system" fn one(hwnd: HWND, found: LPARAM) -> i32 {
        // SAFETY: Windows gives a valid window, `found` is the place that `next` holds on to, and the size is the one of the number.
        unsafe {
            let (mut id, mut cloaked) = (0, 0u32);
            GetWindowThreadProcessId(hwnd, &mut id);
            let more = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
            let used = id != std::process::id() && IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 && more & (WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) == 0 && GetWindow(hwnd, GW_OWNER).is_null();
            // On another desktop, or an app that Windows holds ready.
            if !used || (DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED as u32, (&raw mut cloaked).cast(), 4) == 0 && cloaked != 0) {
                return 1;
            }
            *(found as *mut isize) = hwnd as isize;
        }
        0
    }
    let mut found = 0isize;
    // SAFETY: the function and the place it writes to stay until the call is over.
    unsafe {
        EnumWindows(Some(one), (&raw mut found) as LPARAM);
        if found == 0 { GetShellWindow() } else { found as HWND }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_has_the_name_people_know() {
        assert_eq!(name_of("Windows 10 Home", "26300"), "Windows 11 Home (10.0.26300)");
        assert_eq!(name_of("Windows 10 Pro", "19045"), "Windows 10 Pro (10.0.19045)");
        // "Windows Server 2025 ..." on the computers that test on GitHub.
        let name = system_name();
        assert!(name.starts_with("Windows 1") || name.starts_with("Windows Server "), "{name}");
    }

    #[test]
    fn the_task_manager_has_the_last_word() {
        assert!(is_approved(None) && is_approved(Some(vec![2, 0, 0, 0])) && is_approved(Some(vec![6, 0, 0, 0])));
        assert!(!is_approved(Some(vec![3, 0, 0, 0, 1, 2, 3, 4])));
    }

    #[test]
    fn a_registry_value_is_written_read_and_removed() {
        const KEY: &str = r"Software\{{slug}} tests";
        write_text(HKEY_CURRENT_USER, KEY, "Größe", "\"C:\\Übung\\a b.exe\" --minimized").unwrap();
        assert_eq!(read_text(HKEY_CURRENT_USER, KEY, "Größe").as_deref(), Some("\"C:\\Übung\\a b.exe\" --minimized"));
        delete_value(HKEY_CURRENT_USER, KEY, "Größe").unwrap();
        assert_eq!(read_value(HKEY_CURRENT_USER, KEY, "Größe"), None);
        delete_value(HKEY_CURRENT_USER, KEY, "Größe").unwrap();
        let key = wide(KEY);
        // SAFETY: the name ends in a zero, and the key is this test's own.
        unsafe { windows_sys::Win32::System::Registry::RegDeleteKeyW(HKEY_CURRENT_USER, key.as_ptr()) };
    }
}
