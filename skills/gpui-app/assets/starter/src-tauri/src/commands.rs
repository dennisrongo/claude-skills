//! What the pages ask for. Everything here may take time, so the window calls it from another thread (`ui/work.rs`).

use crate::host::AppHandle;
use crate::hotkeys::{self, HotkeyProblem};
use crate::settings::Settings;
use crate::{platform, AppState};

#[derive(Debug, Clone)]
pub struct SettingsView {
    pub settings: Settings,
    pub hotkey_problems: Vec<HotkeyProblem>,
    pub autostart: bool,
}

pub fn settings_view(app: &AppHandle) -> SettingsView {
    let state = app.state::<AppState>();
    let hotkey_problems = state.hotkey_problems.lock().unwrap().clone();
    SettingsView { settings: state.settings.get(), hotkey_problems, autostart: platform::starts_with_system(app) }
}

/// What the pages don't show stays as it is, because it may have changed since they read it.
pub fn save_settings(app: &AppHandle, settings: Settings) -> Result<SettingsView, String> {
    let state = app.state::<AppState>();
    let before = state.settings.get();
    let keep = |s: &mut Settings| *s = Settings { last_version: s.last_version.take(), knows_it_stays: s.knows_it_stays, ..settings };
    let saved = state.settings.update(keep).map_err(|e| format!("The settings could not be saved: {e}"))?;
    if saved.hotkeys != before.hotkeys {
        *state.hotkey_problems.lock().unwrap() = hotkeys::register(app, &saved.hotkeys);
    }
    Ok(settings_view(app))
}

/// Keys that are hotkeys never reach the window, so they are off while it reads a new one.
pub fn suspend_hotkeys(app: &AppHandle, suspended: bool) {
    let state = app.state::<AppState>();
    if suspended {
        hotkeys::suspend(app);
    } else {
        *state.hotkey_problems.lock().unwrap() = hotkeys::register(app, &state.settings.get().hotkeys);
    }
}

pub fn set_autostart(app: &AppHandle, on: bool) -> Result<SettingsView, String> {
    platform::start_with_system(app, on).map_err(|e| format!("This could not be changed: {e}"))?;
    Ok(settings_view(app))
}

pub fn copy_text(app: &AppHandle, text: String) {
    app.tell(crate::host::Event::Run(Box::new(move |cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string(text)))));
}
