use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::storage::{load_json, save_json, StorageError};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

/// An empty string means the action has no hotkey.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Hotkeys {
    pub open: String,
    pub settings: String,
}

impl Default for Hotkeys {
    fn default() -> Self {
        Self { open: "Alt+Shift+KeyO".into(), settings: String::new() }
    }
}

/// Starting with the computer is not in here: the entry of the system is the setting.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub theme: Theme,
    pub hotkeys: Hotkeys,
    /// The first page was read to its end.
    pub welcomed: bool,
    /// The new version that was shown already. The window about it opens by itself only once.
    pub offered_update: Option<String>,
    /// The version that ran last, to tell when there is a new one.
    pub last_version: Option<String>,
    /// Someone was told that the app stays next to the clock when its window closes.
    pub knows_it_stays: bool,
}

pub struct SettingsStore {
    path: PathBuf,
    current: Mutex<Settings>,
    /// The file has settings that nobody has read, so nothing may be written over them.
    unseen: bool,
}

impl SettingsStore {
    /// A file that makes no sense is kept under another name, so nothing in it is lost for good.
    pub fn open(path: PathBuf) -> Self {
        let mut found = load_json(&path);
        for _ in 0..5 {
            // A virus scanner or a backup lets go of it soon.
            if !matches!(found, Err(StorageError::File(_))) {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
            found = load_json(&path);
        }
        let mut unseen = false;
        let current = found.unwrap_or_else(|e| {
            log::error!("the settings could not be read, so the app starts with new ones: {e}");
            let kept = match e {
                StorageError::Content(_) => std::fs::rename(&path, path.with_extension("unreadable.json")).map_err(StorageError::from),
                other => Err(other),
            };
            if let Err(e) = kept {
                log::error!("nothing is saved until the next start, or the old settings would be gone: {e}");
                unseen = true;
            }
            None
        });
        Self { path, current: Mutex::new(current.unwrap_or_default()), unseen }
    }

    pub fn get(&self) -> Settings {
        self.current.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Nothing changes when it can't be saved.
    pub fn update(&self, change: impl FnOnce(&mut Settings)) -> Result<Settings, StorageError> {
        let mut current = self.current.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = current.clone();
        change(&mut next);
        if next != *current {
            if self.unseen {
                return Err(StorageError::Unseen);
            }
            save_json(&self.path, &next)?;
            *current = next.clone();
        }
        Ok(next)
    }

    /// Whether another version ran before this one.
    pub fn note_version(&self, version: &str) -> bool {
        let before = self.get().last_version;
        if before.as_deref() == Some(version) {
            return false;
        }
        if let Err(e) = self.update(|s| s.last_version = Some(version.into())) {
            log::error!("the version could not be noted: {e}");
            return false;
        }
        before.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_come_back_and_new_ones_get_their_default() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, r#"{"theme":"dark","unknown":1}"#).unwrap();
        let store = SettingsStore::open(path.clone());
        assert_eq!(store.get(), Settings { theme: Theme::Dark, ..Settings::default() });
        store.update(|s| s.hotkeys.open = String::new()).unwrap();
        assert_eq!(SettingsStore::open(path).get(), store.get());
    }

    #[test]
    fn a_file_that_cannot_be_read_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(SettingsStore::open(path).get(), Settings::default());
        assert_eq!(std::fs::read_to_string(dir.path().join("settings.unreadable.json")).unwrap(), "{ not json");
    }

    #[test]
    fn a_file_that_could_not_be_opened_is_never_written_over() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        // A folder can't be opened as a file, on any system.
        std::fs::create_dir(&path).unwrap();
        let store = SettingsStore::open(path.clone());
        std::fs::remove_dir(&path).unwrap();
        std::fs::write(&path, r#"{"theme":"dark"}"#).unwrap();
        assert!(matches!(store.update(|s| s.welcomed = true), Err(StorageError::Unseen)));
        assert_eq!(store.get(), Settings::default());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), r#"{"theme":"dark"}"#);
    }

    #[test]
    fn only_a_change_of_version_is_an_update() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::open(dir.path().join("settings.json"));
        assert!(!store.note_version("1.0.0"));
        assert!(!store.note_version("1.0.0"));
        assert!(store.note_version("1.1.0"));
    }
}
