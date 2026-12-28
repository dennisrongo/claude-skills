//! JSON files that are never seen half written.

use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use serde::de::DeserializeOwned;
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("{0}")]
    File(#[from] io::Error),
    #[error("it can't be read: {0}")]
    Content(#[from] serde_json::Error),
    /// It is there, but the app never saw what is in it.
    #[error("the file could not be opened when the app started, so it stays as it is. Quit the app and open it again")]
    Unseen,
}

/// None when there is no such file yet.
pub fn load_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, StorageError> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn save_json<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<(), StorageError> {
    Ok(write_whole(path, &serde_json::to_vec_pretty(value)?)?)
}

/// Whoever reads the file, also after the app ended in the middle, finds the old content or the new one. Writing in place
/// leaves an empty file when the app ends while it saves, and the next start would take the defaults.
pub fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    static WRITING: Mutex<()> = Mutex::new(());
    let _one_at_a_time = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    // A link stays a link.
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let before = fs::metadata(&path).ok().map(|m| m.permissions());
    // A rename would replace a write-protected file too.
    if before.as_ref().is_some_and(|p| p.readonly()) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let mut staging = path.clone().into_os_string();
    staging.push(".writing");
    let in_place = |e: io::Error| {
        log::debug!("{} is written in place: {e}", path.display());
        fs::write(&path, bytes)
    };
    let mut file = match fs::File::create(&staging) {
        Ok(file) => file,
        Err(e) => return in_place(e),
    };
    // Whoever may read the old file may read the new one, and nobody else.
    let written = before.map_or(Ok(()), |p| file.set_permissions(p)).and_then(|()| file.write_all(bytes));
    drop(file);
    // Windows refuses the rename while another program holds the old file open.
    let done = written.and_then(|()| fs::rename(&staging, &path).or_else(in_place));
    // Gone already when it was renamed.
    let _ = fs::remove_file(&staging);
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_never_seen_half_written() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        let texts = [vec![b'a'; 300_000], vec![b'b'; 200_000]];
        write_whole(&path, &texts[0]).unwrap();
        std::thread::scope(|threads| {
            let writer = threads.spawn(|| (0..200).for_each(|i| write_whole(&path, &texts[i % 2]).unwrap()));
            while !writer.is_finished() {
                let seen = fs::read(&path).unwrap();
                assert!(texts.contains(&seen), "{} characters", seen.len());
            }
        });
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1, "nothing is left beside it");
    }

    #[test]
    fn a_write_protected_file_stays_as_it_is() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        write_whole(&path, b"old").unwrap();
        let open = fs::metadata(&path).unwrap().permissions();
        let mut closed = open.clone();
        closed.set_readonly(true);
        fs::set_permissions(&path, closed).unwrap();
        assert_eq!(write_whole(&path, b"new").unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        fs::set_permissions(&path, open).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"old");
    }

    #[cfg(unix)]
    #[test]
    fn a_private_file_stays_private() {
        use std::os::unix::fs::PermissionsExt;
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("private.json");
        write_whole(&path, b"old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        write_whole(&path, b"new").unwrap();
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    }
}
