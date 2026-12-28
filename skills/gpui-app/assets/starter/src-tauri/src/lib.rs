mod about;
mod commands;
mod host;
mod hotkeys;
mod links;
mod logging;
mod names;
mod platform;
mod settings;
mod single;
mod storage;
mod tray;
mod ui;
mod update;
mod windows;

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use host::{AppHandle, Event};
use settings::SettingsStore;
use update::Updates;
use windows::PageRequest;

/// Given by the entry that starts the app with the computer.
const HIDDEN: &str = "--minimized";

pub(crate) struct AppState {
    settings: SettingsStore,
    requests: Mutex<Vec<PageRequest>>,
    hotkey_problems: Mutex<Vec<hotkeys::HotkeyProblem>>,
    start_hidden: bool,
}

/// What has to be there before the first window.
fn setup(app: &AppHandle, args: &[String]) {
    app.manage(Updates::new());
    let settings = SettingsStore::open(app.data_dir().join("settings.json"));
    let updated = settings.note_version(env!("CARGO_PKG_VERSION"));
    let mut requests = Vec::from_iter(links::asked(args));
    if updated {
        requests.push(PageRequest::Updated);
    }
    app.manage(AppState {
        settings,
        // After an update the installer passes on the old arguments, and a hidden start would look like a crash.
        start_hidden: requests.is_empty() && args.iter().any(|a| a == HIDDEN),
        requests: Mutex::new(requests),
        hotkey_problems: Mutex::default(),
    });
}

/// Everything that waits for the windows or for files, once there is a main window.
fn work(app: &AppHandle) {
    let state = app.state::<AppState>();
    let problems = hotkeys::register(app, &state.settings.get().hotkeys);
    if !problems.is_empty() {
        *state.hotkey_problems.lock().unwrap() = problems;
        app.tell(Event::SettingsChanged);
    }
    update::remove_old_installers();
}

fn data_dir() -> Option<PathBuf> {
    names::for_tests(names::DATA).map(PathBuf::from).or_else(|| dirs::data_dir().map(|d| d.join(names::IDENTIFIER)))
}

/// Returns the exit code.
pub fn run() -> i32 {
    logging::init();
    let Some(dir) = data_dir() else {
        log::error!("this computer has no folder for app data");
        return 1;
    };
    match open(dir) {
        Ok(()) => 0,
        Err(e) => {
            log::error!("the app could not start: {e}");
            1
        }
    }
}

fn open(dir: PathBuf) -> std::io::Result<()> {
    std::fs::create_dir_all(&dir)?;
    logging::keep_in(dir.join("errors.json"));
    let args: Vec<String> = std::env::args().collect();
    let Some(first) = single::first(Path::new(&dir), &args) else { return Ok(()) };
    // A copy with a data folder of its own is an app of its own too, so it runs next to the installed one.
    let copy = names::for_tests(names::DATA).map(|_| names::for_tests(names::COPY).unwrap_or_else(|| "test".into()));
    let app = AppHandle::new(dir, copy);
    setup(&app, &args);
    let host = app.clone();
    ui::run(app, move || {
        let app = host.clone();
        first.listen(move |args| {
            if let Some(page) = links::asked(&args) {
                windows::open_page(&app, page);
            } else if !args.iter().any(|a| a == HIDDEN) {
                windows::show_main(&app);
            }
        });
        std::thread::spawn(move || work(&host));
    });
    Ok(())
}
