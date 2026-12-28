//! What happens to the main window as a whole.

use std::time::Duration;

use crate::host::{AppHandle, Event, Window};
use crate::{names, platform, AppState};

pub const MAIN: &str = "main";
const QUIT_PATIENCE: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq)]
pub enum PageRequest {
    Home,
    Settings,
    About,
    /// Look for a new version.
    Updates,
    /// This version runs for the first time after another one.
    Updated,
    /// Save what is left, then end the app.
    Quit,
}

pub fn main(app: &AppHandle) -> Option<Window> {
    app.window(MAIN)
}

pub fn show_main(app: &AppHandle) {
    app.aside(|app| {
        let Some(w) = main(app) else { return };
        w.show();
        w.unminimize();
        w.set_focus();
    });
}

/// Requests wait in a queue, because the page may not be there yet.
pub fn ask_page(app: &AppHandle, request: PageRequest) {
    app.state::<AppState>().requests.lock().unwrap().push(request);
    app.tell(Event::PageRequest);
}

pub fn open_page(app: &AppHandle, page: PageRequest) {
    ask_page(app, page);
    show_main(app);
}

/// The page may still be saving the last change, so it ends the app itself.
pub fn quit(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        if let Some(w) = main(&app) {
            platform::hide_window(&w);
        }
        ask_page(&app, PageRequest::Quit);
        std::thread::sleep(QUIT_PATIENCE);
        log::warn!("the page did not answer, so the app ends without it");
        app.exit();
    });
}

/// The X keeps the app running, since the hotkeys only work while it does.
pub fn close_main(app: &AppHandle) {
    app.aside(|app| {
        let Some(w) = main(app) else { return };
        if platform::tray_is_visible() {
            platform::hide_window(&w);
            tell_it_stays(app);
        } else if w.is_minimized() {
            quit(app);
        } else {
            // Without an icon nobody could get a hidden window back.
            w.minimize();
        }
    });
}

/// Someone who closes the window the first time may think that the app has ended.
fn tell_it_stays(app: &AppHandle) {
    let settings = &app.state::<AppState>().settings;
    if settings.get().knows_it_stays {
        return;
    }
    let place = if cfg!(target_os = "macos") { "menu bar at the top of the screen" } else { "taskbar, next to the clock" };
    app.tell(Event::Notify(format!("{} keeps running, so your shortcuts still work. Its icon is in the {place}.", names::NAME)));
    if let Err(e) = settings.update(|s| s.knows_it_stays = true) {
        log::warn!("it was not remembered that this was told: {e}");
    }
}
