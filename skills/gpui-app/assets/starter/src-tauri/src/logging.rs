//! What went wrong is kept in `errors.json` for two weeks, newest first, so that it can be looked up later.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use log::{Level, LevelFilter, Log, Metadata, Record};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::storage::{load_json, save_json, StorageError};

const KEPT_FOR: Duration = Duration::from_secs(14 * 24 * 60 * 60);
const MOST: usize = 500;
/// The same thing again within this time isn't written, or a loop would keep the disk busy.
const REPEAT: Duration = Duration::from_secs(1);
const LONGEST: usize = 4000;

static FILE: Mutex<Option<PathBuf>> = Mutex::new(None);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    #[serde(with = "time::serde::rfc3339")]
    pub timestamp: OffsetDateTime,
    pub level: String,
    pub message: String,
    /// The part of the app.
    pub context: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stack: Option<String>,
    pub app_version: String,
    pub os_name: String,
    pub os_arch: String,
}

impl Entry {
    pub fn new(level: Level, message: &str, context: &str, stack: Option<&str>) -> Self {
        let short = |text: &str| text.chars().take(LONGEST).collect::<String>();
        Self {
            timestamp: OffsetDateTime::now_utc(),
            level: level.as_str().to_lowercase(),
            message: short(message),
            context: short(context),
            stack: stack.map(short),
            app_version: env!("CARGO_PKG_VERSION").into(),
            os_name: std::env::consts::OS.into(),
            os_arch: std::env::consts::ARCH.into(),
        }
    }
}

/// Without what is too old by now.
pub fn read(file: &Path) -> Vec<Entry> {
    // An unreadable log is no reason to stop writing one.
    let mut all: Vec<Entry> = load_json(file).ok().flatten().unwrap_or_default();
    let now = OffsetDateTime::now_utc();
    all.retain(|e| now - e.timestamp < KEPT_FOR);
    all
}

pub fn add(file: &Path, entry: Entry) -> Result<(), StorageError> {
    let mut all = read(file);
    if all.first().is_some_and(|e| e.message == entry.message && e.context == entry.context && entry.timestamp - e.timestamp < REPEAT) {
        return Ok(());
    }
    all.insert(0, entry);
    all.truncate(MOST);
    save_json(file, &all)
}

fn file() -> MutexGuard<'static, Option<PathBuf>> {
    FILE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn say(level: Level, context: &str, message: &str) {
    let now = OffsetDateTime::now_utc();
    // `eprintln!` would end the app when nobody reads the other side.
    let _ = writeln!(std::io::stderr().lock(), "{now} {level} {context}: {message}");
}

fn keep(entry: Entry) {
    if let Some(file) = file().as_ref() {
        // Not with `log`, which would end up here again.
        if let Err(e) = add(file, entry) {
            say(Level::Warn, "logging", &format!("the error log could not be written: {e}"));
        }
    }
}

/// From here on, what goes wrong is kept in this file too.
pub fn keep_in(path: PathBuf) {
    if path.exists() {
        // The old ones go even if nothing goes wrong any more.
        if let Err(e) = save_json(&path, &read(&path)) {
            say(Level::Warn, "logging", &format!("the error log could not be tidied: {e}"));
        }
    }
    *file() = Some(path);
}

/// The file, which exists afterwards.
pub fn file_to_show() -> Result<PathBuf, String> {
    let file = file();
    let path = file.as_ref().ok_or("There is no error log")?;
    if !path.exists() {
        save_json(path, &Vec::<Entry>::new()).map_err(|e| e.to_string())?;
    }
    Ok(path.clone())
}

pub fn count() -> usize {
    file().as_ref().map_or(0, |path| read(path).iter().filter(|e| e.level == "error").count())
}

struct Logger;

fn is_ours(about: &Metadata) -> bool {
    about.target().starts_with(env!("CARGO_CRATE_NAME"))
}

fn is_kept(about: &Metadata) -> bool {
    about.level() <= if is_ours(about) { Level::Warn } else { Level::Error }
}

impl Log for Logger {
    fn enabled(&self, about: &Metadata) -> bool {
        // GPUI Component looks for a font that nobody has, and GPUI complains about it at every start.
        about.level() <= if is_ours(about) { Level::Info } else if about.target() == "gpui::text_system" { Level::Error } else { Level::Warn }
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            let message = record.args().to_string();
            say(record.level(), record.target(), &message);
            if is_kept(record.metadata()) {
                keep(Entry::new(record.level(), &message, record.target(), None));
            }
        }
    }

    fn flush(&self) {}
}

pub fn init() {
    if log::set_logger(&Logger).is_ok() {
        log::set_max_level(LevelFilter::Info);
    }
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::error!("crashed: {info}");
        usual(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    const OURS: &str = module_path!();

    fn about(target: &str, level: Level) -> Metadata<'_> {
        Metadata::builder().target(target).level(level).build()
    }

    #[test]
    fn libraries_are_only_heard_when_something_is_wrong() {
        assert!(Logger.enabled(&about(OURS, Level::Info)) && Logger.enabled(&about("gpui", Level::Warn)));
        assert!(!Logger.enabled(&about("gpui", Level::Info)) && !Logger.enabled(&about(OURS, Level::Debug)));
    }

    #[test]
    fn only_what_went_wrong_is_kept() {
        assert!(is_kept(&about(OURS, Level::Warn)) && is_kept(&about("gpui", Level::Error)));
        assert!(!is_kept(&about(OURS, Level::Info)) && !is_kept(&about("gpui", Level::Warn)));
    }

    fn problem(message: &str, days_ago: i64) -> Entry {
        Entry { timestamp: OffsetDateTime::now_utc() - time::Duration::days(days_ago), ..Entry::new(Level::Error, message, "test", None) }
    }

    fn messages(file: &Path) -> Vec<String> {
        read(file).into_iter().map(|e| e.message).collect()
    }

    #[test]
    fn the_newest_comes_first_and_old_ones_go() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("errors.json");
        for (message, days) in [("ancient", 15), ("last week", 13), ("today", 0)] {
            add(&file, problem(message, days)).unwrap();
        }
        assert_eq!(messages(&file), ["today", "last week"]);
    }

    #[test]
    fn a_loop_of_problems_does_not_fill_the_log() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("errors.json");
        let again = problem("again", 0);
        for _ in 0..5 {
            add(&file, again.clone()).unwrap();
        }
        assert_eq!(messages(&file), ["again"]);
        save_json(&file, &(0..MOST).map(|i| problem(&i.to_string(), 0)).collect::<Vec<_>>()).unwrap();
        add(&file, problem("one more", 0)).unwrap();
        assert_eq!((messages(&file).len(), messages(&file)[0].as_str()), (MOST, "one more"));
    }

    #[test]
    fn a_damaged_log_starts_again() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("errors.json");
        std::fs::write(&file, "[{").unwrap();
        add(&file, problem("new", 0)).unwrap();
        assert_eq!(messages(&file), ["new"]);
    }
}
