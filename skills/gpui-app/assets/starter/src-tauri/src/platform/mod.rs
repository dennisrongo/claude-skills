//! Each system has one file with the same functions. No other module checks the OS.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(target_os = "macos")]
pub use macos::*;
#[cfg(target_os = "windows")]
pub use windows::*;

#[cfg(not(target_os = "linux"))]
pub fn tray_is_visible() -> bool {
    true
}

#[cfg(not(target_os = "macos"))]
mod not_macos {
    use crate::host::Window;

    pub fn hide_window(window: &Window) {
        window.hide();
    }

    pub fn runs_from_download(_program: &std::path::Path) -> bool {
        false
    }

    /// The icon, and whether it is a black template that the system recolours.
    pub fn tray_icon() -> (&'static [u8], bool) {
        (include_bytes!("../../icons/32x32.png"), false)
    }

    /// Only macOS has one that belongs to the app and not to a window.
    pub fn set_app_menu(_app: &crate::host::AppHandle, _cx: &mut gpui::App) {}
}
#[cfg(not(target_os = "macos"))]
pub use not_macos::*;

#[cfg(not(target_os = "windows"))]
mod unix {
    use std::io::{self, Write};
    use std::os::unix::fs::OpenOptionsExt;
    use std::path::Path;

    pub fn let_others_show() {}

    /// Elsewhere every key arrives.
    pub fn quiet_key() -> Option<&'static str> {
        None
    }

    /// For a file that no other user of this computer may read.
    pub fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
        // An old file would keep its own permissions.
        match std::fs::remove_file(path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)?.write_all(bytes)
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn a_private_file_is_only_for_its_owner() {
            use std::os::unix::fs::PermissionsExt;
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("a");
            std::fs::write(&file, "old").unwrap();
            super::write_private(&file, b"new").unwrap();
            assert_eq!(std::fs::read(&file).unwrap(), b"new");
            assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
        }
    }
}
#[cfg(not(target_os = "windows"))]
pub use unix::*;
