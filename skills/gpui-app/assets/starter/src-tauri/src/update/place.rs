//! Puts a new version where the old one is and starts it, on each system in its own way.

use super::Problem;
use crate::names;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
#[cfg(unix)]
use std::{os::unix::process::CommandExt, process::Stdio};

/// The installer that has just started this app needs a moment to end.
const STILL_IN_USE: Duration = Duration::from_secs(60);

fn mark() -> String {
    format!("{}-update-", names::SLUG)
}

/// On Windows the installer still runs when the app ends, so nobody removes it then. On a Mac an update that was cut off
/// leaves its folder. Looks once, at the start: what is there
/// now can't belong to an update that this app is installing. Blocks.
pub fn remove_old_installers() {
    let mut old = old_installers(&std::env::temp_dir());
    for wait in [Duration::ZERO, STILL_IN_USE] {
        if old.is_empty() {
            return;
        }
        std::thread::sleep(wait);
        old.retain(|path| if path.is_dir() { std::fs::remove_dir_all(path) } else { std::fs::remove_file(path) }.is_err());
    }
}

/// Real files and folders with a name that only an update gives. Others can write to the temporary folder too.
fn old_installers(temporary: &Path) -> Vec<PathBuf> {
    let ours = |name: &str| {
        let number = name.strip_prefix(&mark())?;
        let number = number.strip_suffix(".exe").unwrap_or(number);
        (!number.is_empty() && number.chars().all(|c| c.is_ascii_hexdigit())).then_some(())
    };
    let Ok(entries) = std::fs::read_dir(temporary) else { return Vec::new() };
    let old = entries.flatten().filter(|e| e.file_type().is_ok_and(|kind| !kind.is_symlink()) && e.file_name().to_str().and_then(ours).is_some());
    old.map(|entry| entry.path()).collect()
}

/// The way this copy came here decides which file is the right one for it. Nothing for a copy that nobody installed.
#[cfg(target_os = "linux")]
pub fn kind() -> &'static str {
    if std::env::var_os("APPIMAGE").is_some() {
        "-appimage"
    } else if std::env::current_exe().is_ok_and(|own| own.starts_with("/usr/bin")) {
        "-deb"
    } else {
        ""
    }
}

#[cfg(not(target_os = "linux"))]
pub fn kind() -> &'static str {
    ""
}

/// The installer closes what is open and starts the app again. It has to know that this is an update, or it puts back the
/// shortcuts that someone has deleted.
#[cfg(windows)]
pub fn put(bytes: &[u8]) -> Result<(), Problem> {
    let installer = std::env::temp_dir().join(format!("{}{}.exe", mark(), std::process::id()));
    std::fs::write(&installer, bytes).map_err(|_| Problem::Failed)?;
    Command::new(&installer).args(["/P", "/UPDATE", "/R"]).spawn().map(|_| ()).map_err(|_| Problem::Refused)
}

#[cfg(target_os = "macos")]
pub fn put(bytes: &[u8]) -> Result<(), Problem> {
    let own = std::env::current_exe().map_err(failed)?;
    let app = own.ancestors().find(|p| p.extension().is_some_and(|e| e == "app")).ok_or(Problem::Loose)?;
    let room = Room::new()?;
    let packed = room.0.join("new.tar.gz");
    std::fs::write(&packed, bytes).map_err(failed)?;
    let unpacked = Command::new("/usr/bin/tar").arg("-xzf").arg(&packed).arg("-C").arg(&room.0).status().map_err(failed)?;
    let new = std::fs::read_dir(&room.0).map_err(failed)?.flatten().map(|f| f.path()).find(|p| p.extension().is_some_and(|e| e == "app"));
    let new = new.filter(|_| unpacked.success()).ok_or(Problem::Failed)?;
    swap(&new, app).or_else(|e| if e.kind() == std::io::ErrorKind::PermissionDenied { swap_as_admin(&new, app, &room.0) } else { Err(failed(e)) })?;
    start_after_us(Command::new("/usr/bin/open").arg("-n").arg(app))
}

/// macOS asks for the name and password of someone who may do it. The old app comes back if the new one can't go there.
#[cfg(target_os = "macos")]
fn swap_as_admin(new: &Path, app: &Path, room: &Path) -> Result<(), Problem> {
    let done = swap_script(" with administrator privileges").args([new, app, &room.join("old.app")]).status().map_err(failed)?;
    done.success().then_some(()).ok_or(Problem::Refused)
}

/// `app` can't be the name of anything in it: there it is short for the word "application". What the script did counts, not
/// whether the old app could be removed.
#[cfg(target_os = "macos")]
fn swap_script(allowed: &str) -> Command {
    let script = format!(r#"on run argv
set {{newApp, ownApp, oldApp}} to {{quoted form of item 1 of argv, quoted form of item 2 of argv, quoted form of item 3 of argv}}
do shell script "/bin/mv " & ownApp & " " & oldApp & " && {{ /bin/mv " & newApp & " " & ownApp & " || {{ /bin/mv " & oldApp & " " & ownApp & "; exit 1; }}; }} && {{ /bin/rm -rf " & oldApp & " || true; }}"{allowed}
end run"#);
    let mut run = Command::new("/usr/bin/osascript");
    run.args(["-e", &script]);
    run
}

#[cfg(target_os = "linux")]
pub fn put(bytes: &[u8]) -> Result<(), Problem> {
    use std::os::unix::fs::PermissionsExt;
    if let Some(own) = std::env::var_os("APPIMAGE").map(PathBuf::from) {
        let new = own.with_extension("new");
        let ready = std::fs::write(&new, bytes).and_then(|()| std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755))).and_then(|()| std::fs::rename(&new, &own));
        ready.map_err(|e| {
            let _ = std::fs::remove_file(&new);
            if e.kind() == std::io::ErrorKind::PermissionDenied { Problem::Refused } else { failed(e) }
        })?;
        return start_after_us(&mut Command::new(own));
    }
    // The program is not at its old place any more once the package is in.
    let own = std::env::current_exe().map_err(failed)?;
    let room = Room::new()?;
    let package = room.0.join(format!("{}.deb", names::SLUG));
    std::fs::write(&package, bytes).map_err(failed)?;
    let done = Command::new("pkexec").args(["dpkg", "-i"]).arg(&package).status().map_err(|_| Problem::Refused)?;
    match done.code() {
        Some(0) => start_after_us(&mut Command::new(own)),
        // Nobody could be asked, or the answer was no.
        Some(126 | 127) => Err(Problem::Refused),
        _ => Err(Problem::Failed),
    }
}

#[cfg(unix)]
fn failed(e: std::io::Error) -> Problem {
    log::warn!("update: {e}");
    Problem::Failed
}

/// A folder that only this person can write to, gone when it is dropped.
#[cfg(unix)]
struct Room(PathBuf);

#[cfg(unix)]
impl Room {
    fn new() -> Result<Self, Problem> {
        use std::os::unix::fs::DirBuilderExt;
        let mut name = [0; 8];
        getrandom::fill(&mut name).map_err(|_| Problem::Failed)?;
        let folder = std::env::temp_dir().join(format!("{}{:016x}", mark(), u64::from_ne_bytes(name)));
        std::fs::DirBuilder::new().mode(0o700).create(&folder).map_err(failed)?;
        Ok(Self(folder))
    }
}

#[cfg(unix)]
impl Drop for Room {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A name beside the app that nothing has. What an update that was cut off left there goes, if this person may remove it.
#[cfg(any(target_os = "macos", all(test, unix)))]
fn free(app: &Path, what: &str) -> PathBuf {
    let names = std::iter::once(what.to_owned()).chain((1..).map(|n| format!("{what}{n}")));
    let mut paths = names.map(|name| app.with_extension(name));
    paths.find(|path| {
        let _ = std::fs::remove_dir_all(path);
        std::fs::symlink_metadata(path).is_err()
    }).unwrap_or_default()
}

/// The old app stands beside the new one for a moment, so there is always one of them.
#[cfg(any(target_os = "macos", all(test, unix)))]
fn swap(new: &Path, app: &Path) -> std::io::Result<()> {
    let (old, beside) = (free(app, "old"), free(app, "new"));
    // The download can be on another disk, and then it can only be copied.
    if std::fs::rename(new, &beside).is_err() {
        let copied = Command::new("/bin/cp").arg("-Rp").arg(new).arg(&beside).output()?;
        if !copied.status.success() {
            let _ = std::fs::remove_dir_all(&beside);
            let said = String::from_utf8_lossy(&copied.stderr).into_owned();
            let kind = if said.contains("ermission denied") || said.contains("not permitted") { std::io::ErrorKind::PermissionDenied } else { std::io::ErrorKind::Other };
            return Err(std::io::Error::new(kind, said));
        }
    }
    let done = std::fs::rename(app, &old).and_then(|()| std::fs::rename(&beside, app).inspect_err(|_| drop(std::fs::rename(&old, app))));
    if done.is_err() && !new.exists() {
        // Someone who is allowed to may still put it there (`swap_as_admin`).
        let _ = std::fs::rename(&beside, new);
    }
    let _ = std::fs::remove_dir_all(if done.is_ok() { &old } else { &beside });
    done
}

/// Only one copy of the app can be open, so the new one waits until this one is gone.
#[cfg(unix)]
fn start_after_us(next: &mut Command) -> Result<(), Problem> {
    // The system lets go of it when this process ends, however it ends.
    std::mem::forget(start_when_dropped(next).map_err(failed)?);
    Ok(())
}

/// Not by asking whether the process is there: one that has ended still is, until the program that started it has looked.
#[cfg(unix)]
fn start_when_dropped(next: &Command) -> std::io::Result<std::process::ChildStdin> {
    let mut wait = Command::new("/bin/sh");
    wait.args(["-c", r#"read -r _; sleep 0.2; exec "$@" </dev/null"#, "sh"]).arg(next.get_program()).args(next.get_args());
    wait.stdin(Stdio::piped()).process_group(0).spawn()?.stdin.take().ok_or_else(|| std::io::Error::other("no pipe"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_our_own_installers_are_old() {
        let dir = tempfile::tempdir().unwrap();
        let file = format!("{}4711.exe", mark());
        std::fs::create_dir(dir.path().join(format!("{}00c0ffee", mark()))).unwrap();
        std::fs::write(dir.path().join(&file), "").unwrap();
        for other in [format!("{}notes.txt", mark()), mark(), "other-update-1.exe".into()] {
            std::fs::write(dir.path().join(other), "").unwrap();
        }
        let mut found = old_installers(dir.path());
        found.sort();
        assert_eq!(found, [dir.path().join(format!("{}00c0ffee", mark())), dir.path().join(file)]);
    }
}

#[cfg(all(test, unix))]
mod swap_tests {
    use super::*;

    #[test]
    fn the_new_app_starts_when_the_old_one_is_gone() {
        let dir = tempfile::tempdir().unwrap();
        let there = dir.path().join("it's here");
        let old = start_when_dropped(Command::new("/usr/bin/touch").arg(&there)).unwrap();
        std::thread::sleep(Duration::from_millis(600));
        assert!(!there.exists());
        drop(old);
        let until = std::time::Instant::now() + Duration::from_secs(10);
        while !there.exists() {
            assert!(std::time::Instant::now() < until);
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn app(at: &Path, version: &str) {
        std::fs::create_dir_all(at.join("Contents")).unwrap();
        std::fs::write(at.join("Contents/version"), version).unwrap();
    }

    fn version(at: &Path) -> String {
        std::fs::read_to_string(at.join("Contents/version")).unwrap()
    }

    #[test]
    fn a_new_app_takes_the_place_of_the_old_one() {
        let (from, to) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (new, own) = (from.path().join("App.app"), to.path().join("App.app"));
        app(&new, "2");
        app(&own, "1");
        // Left behind by an update that was cut off.
        app(&to.path().join("App.new"), "0");
        swap(&new, &own).unwrap();
        assert_eq!(version(&own), "2");
        assert_eq!(std::fs::read_dir(to.path()).unwrap().count(), 1);
    }

    #[test]
    fn the_old_app_stays_when_there_is_no_new_one() {
        let to = tempfile::tempdir().unwrap();
        let own = to.path().join("App.app");
        app(&own, "1");
        assert!(swap(&to.path().join("nothing.app"), &own).is_err());
        assert_eq!(version(&own), "1");
        assert_eq!(std::fs::read_dir(to.path()).unwrap().count(), 1);
    }

    /// The one that asks for a password, without the password.
    #[cfg(target_os = "macos")]
    #[test]
    fn someone_who_may_can_put_the_new_app_there() {
        let (from, to) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (new, own, old) = (from.path().join("It's new.app"), to.path().join("An App.app"), from.path().join("old.app"));
        app(&new, "2");
        app(&own, "1");
        assert!(swap_script("").args([&new, &own, &old]).status().unwrap().success());
        assert_eq!(version(&own), "2");
        assert!(!new.exists() && !old.exists());
        // Without a new one, the old one comes back.
        assert!(!swap_script("").args([&new, &own, &old]).status().unwrap().success());
        assert_eq!(version(&own), "2");
    }

    #[test]
    fn what_can_not_be_removed_does_not_stop_the_next_update() {
        use std::os::unix::fs::PermissionsExt;
        let (from, to) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (new, own, left) = (from.path().join("App.app"), to.path().join("App.app"), to.path().join("App.old"));
        app(&new, "2");
        app(&own, "1");
        app(&left, "0");
        let allow = |mode| std::fs::set_permissions(left.join("Contents"), std::fs::Permissions::from_mode(mode)).unwrap();
        allow(0o500);
        let done = swap(&new, &own);
        allow(0o700);
        done.unwrap();
        assert_eq!(version(&own), "2");
    }

    #[test]
    fn what_could_not_be_put_there_can_be_tried_again() {
        let (from, to) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (new, own) = (from.path().join("App.app"), to.path().join("App.app"));
        app(&new, "2");
        // There is nothing at its place that could step aside, so the swap fails halfway.
        assert!(swap(&new, &own).is_err());
        assert_eq!(version(&new), "2");
        assert_eq!(std::fs::read_dir(to.path()).unwrap().count(), 0);
    }
}
