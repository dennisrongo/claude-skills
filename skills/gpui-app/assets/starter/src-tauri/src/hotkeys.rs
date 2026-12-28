use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use global_hotkey::hotkey::HotKey;

use crate::host::{AppHandle, Event};
use crate::settings::Hotkeys;
use crate::windows::{self, PageRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HotkeyProblem {
    pub action: &'static str,
    pub message: String,
}

#[derive(Clone, Copy)]
enum Action {
    Open,
    Settings,
}

/// What the keys that are taken now do, by their number.
static TAKEN: Mutex<Option<HashMap<u32, Action>>> = Mutex::new(None);

/// A new action needs a line here, a field in `settings::Hotkeys`, a row in `ui/settings.rs` and an arm in `pressed`.
fn bindings(keys: &Hotkeys) -> [(&'static str, &str, Action); 2] {
    [("open", &keys.open, Action::Open), ("settings", &keys.settings, Action::Settings)]
}

/// Problems that need no system call: unknown keys and one hotkey used twice.
pub fn check(keys: &Hotkeys) -> Vec<HotkeyProblem> {
    let mut seen: Vec<HotKey> = Vec::new();
    let mut problems = Vec::new();
    for (action, text, _) in bindings(keys) {
        if text.is_empty() {
            continue;
        }
        match text.parse::<HotKey>() {
            Ok(s) if seen.contains(&s) => problems.push(HotkeyProblem { action, message: "Already used by another action".into() }),
            Ok(s) => seen.push(s),
            Err(_) => problems.push(HotkeyProblem { action, message: "This key can't be used".into() }),
        }
    }
    problems
}

/// Waits for the thread of the windows, so this is never for that one.
pub fn register(app: &AppHandle, keys: &Hotkeys) -> Vec<HotkeyProblem> {
    let mut problems = check(keys);
    let wanted: Vec<_> = bindings(keys)
        .into_iter()
        .filter(|(action, text, _)| !text.is_empty() && !problems.iter().any(|p| p.action == *action))
        .filter_map(|(action, text, what)| Some((action, text.parse::<HotKey>().ok()?, what)))
        .collect();
    *TAKEN.lock().unwrap_or_else(PoisonError::into_inner) = Some(wanted.iter().map(|(_, key, what)| (key.id(), *what)).collect());
    let taken = app.ask(|tell| Event::Hotkeys(wanted.iter().map(|(_, key, _)| *key).collect(), tell)).unwrap_or_default();
    for (i, (action, ..)) in wanted.iter().enumerate() {
        if !taken.get(i).is_some_and(|yes| *yes) {
            problems.push(HotkeyProblem { action, message: "Another app is using this hotkey".into() });
        }
    }
    problems
}

/// Lets the settings page read a key press that is currently a hotkey.
pub fn suspend(app: &AppHandle) {
    app.ask(|tell| Event::Hotkeys(Vec::new(), tell));
}

/// Whether this key press is for one of the actions, which then begins.
pub fn pressed(app: &AppHandle, id: u32) -> bool {
    let what = TAKEN.lock().unwrap_or_else(PoisonError::into_inner).as_ref().and_then(|t| t.get(&id).copied());
    let Some(what) = what else { return false };
    if matches!(what, Action::Settings) {
        windows::ask_page(app, PageRequest::Settings);
    }
    windows::show_main(app);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_hotkeys_are_valid() {
        assert_eq!(check(&Hotkeys::default()), vec![]);
    }

    #[test]
    fn finds_duplicates_and_unknown_keys_but_allows_empty() {
        let found = |open: &str, settings: &str| check(&Hotkeys { open: open.into(), settings: settings.into() }).into_iter().map(|p| p.action).collect::<Vec<_>>();
        assert_eq!(found("Alt+Shift+KeyS", "Shift+Alt+S"), ["settings"]);
        assert_eq!(found("Alt+Nope", ""), ["open"]);
        assert!(found("", "").is_empty() && found("PrintScreen", "").is_empty());
    }
}
