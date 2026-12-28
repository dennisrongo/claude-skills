//! Hotkeys, the way a person presses and reads them.

use gpui::Keystroke;

pub const MAC: bool = cfg!(target_os = "macos");

#[derive(Debug, PartialEq)]
pub enum Reading {
    Hotkey(String),
    Waiting(Vec<&'static str>),
    Problem(&'static str),
}

/// Keys by the name the system gives them, by what they write, and by what they write with Shift.
const SIGNS: [(&str, &str, &str); 21] = [
    ("Digit1", "1", "!"), ("Digit2", "2", "@"), ("Digit3", "3", "#"), ("Digit4", "4", "$"), ("Digit5", "5", "%"), ("Digit6", "6", "^"), ("Digit7", "7", "&"), ("Digit8", "8", "*"), ("Digit9", "9", "("), ("Digit0", "0", ")"),
    ("Backquote", "`", "~"), ("Backslash", "\\", "|"), ("BracketLeft", "[", "{"), ("BracketRight", "]", "}"), ("Comma", ",", "<"), ("Period", ".", ">"), ("Slash", "/", "?"), ("Semicolon", ";", ":"), ("Quote", "'", "\""),
    ("Minus", "-", "_"), ("Equal", "=", "+"),
];
const NAMED: [(&str, &str); 18] = [
    ("up", "ArrowUp"), ("down", "ArrowDown"), ("left", "ArrowLeft"), ("right", "ArrowRight"), ("printscreen", "PrintScreen"), ("pause", "Pause"), ("scrolllock", "ScrollLock"), ("insert", "Insert"), ("delete", "Delete"),
    ("home", "Home"), ("end", "End"), ("pageup", "PageUp"), ("pagedown", "PageDown"), ("space", "Space"), ("tab", "Tab"), ("enter", "Enter"), ("backspace", "Backspace"), ("menu", ""),
];

fn code(key: &str) -> Option<String> {
    let mut letters = key.chars();
    if let (Some(letter), None) = (letters.next(), letters.next()) {
        if letter.is_ascii_alphabetic() {
            return Some(format!("Key{}", letter.to_ascii_uppercase()));
        }
        return SIGNS.iter().find(|(_, plain, shifted)| key == *plain || key == *shifted).map(|(code, _, _)| (*code).into());
    }
    if key.strip_prefix('f').and_then(|n| n.parse::<u8>().ok()).is_some_and(|n| (1..=24).contains(&n)) {
        return Some(key.to_uppercase());
    }
    NAMED.iter().find(|(name, _)| *name == key).map(|(_, code)| (*code).into()).filter(|code: &String| !code.is_empty())
}

fn held(m: gpui::Modifiers) -> Vec<&'static str> {
    [(m.control, "Control"), (m.alt, "Alt"), (m.shift, "Shift"), (m.platform, "Super")].into_iter().filter(|(on, _)| *on).map(|(_, name)| name).collect()
}

/// While only these keys are down.
pub fn waiting(m: gpui::Modifiers) -> Reading {
    Reading::Waiting(held(m))
}

/// Reads one key press as a hotkey. Shift alone isn't enough, or typing a capital would count as one.
pub fn read_hotkey(e: &Keystroke) -> Reading {
    let mods = held(e.modifiers);
    if e.key.is_empty() || matches!(e.key.as_str(), "shift" | "control" | "alt" | "platform") {
        return Reading::Waiting(mods);
    }
    let Some(code) = code(&e.key) else { return Reading::Problem("This key can't be used") };
    let alone = matches!(code.as_str(), "PrintScreen" | "Pause" | "ScrollLock" | "Insert") || (code.starts_with('F') && code.len() > 1);
    if !alone && !e.modifiers.control && !e.modifiers.alt && !e.modifiers.platform {
        return Reading::Problem(if MAC { "Add ⌘, ⌃ or ⌥" } else { "Add Ctrl or Alt" });
    }
    Reading::Hotkey(mods.into_iter().chain([code.as_str()]).collect::<Vec<_>>().join("+"))
}

pub fn hotkey_parts(hotkey: &str) -> Vec<String> {
    parts(hotkey, MAC)
}

fn parts(hotkey: &str, mac: bool) -> Vec<String> {
    let own = |part: &str| -> Option<&'static str> {
        Some(match (part, mac) {
            ("Control", true) => "⌃",
            ("Alt", true) => "⌥",
            ("Shift", true) => "⇧",
            ("Super", true) => "⌘",
            ("Control", false) => "Ctrl",
            ("Super", false) => "Win",
            ("ArrowUp", _) => "↑",
            ("ArrowDown", _) => "↓",
            ("ArrowLeft", _) => "←",
            ("ArrowRight", _) => "→",
            ("PrintScreen", _) => "Print Screen",
            ("PageUp", _) => "Page Up",
            ("PageDown", _) => "Page Down",
            _ => return SIGNS.iter().find(|(code, _, _)| *code == part).map(|(_, plain, _)| *plain),
        })
    };
    let named = |part: &str| own(part).map(String::from).unwrap_or_else(|| match (part.strip_prefix("Key"), part.strip_prefix("Numpad")) {
        (Some(letter), _) => letter.into(),
        (_, Some(key)) => format!("Num {key}"),
        _ => part.into(),
    });
    hotkey.split('+').filter(|p| !p.is_empty()).map(named).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Modifiers;

    fn press(key: &str, modifiers: Modifiers) -> Reading {
        read_hotkey(&Keystroke { modifiers, key: key.into(), key_char: None })
    }

    const NONE: Modifiers = Modifiers { control: false, alt: false, shift: false, platform: false, function: false };
    const ALT_SHIFT: Modifiers = Modifiers { alt: true, shift: true, ..NONE };

    #[test]
    fn a_hotkey_is_read_the_way_it_is_registered() {
        let hotkey = |text: &str| Reading::Hotkey(text.into());
        assert_eq!(press("s", ALT_SHIFT), hotkey("Alt+Shift+KeyS"));
        assert_eq!(press("$", ALT_SHIFT), hotkey("Alt+Shift+Digit4"));
        assert_eq!(press("4", Modifiers { platform: true, ..NONE }), hotkey("Super+Digit4"));
        assert_eq!(press("printscreen", NONE), hotkey("PrintScreen"));
        assert_eq!(press("f9", NONE), hotkey("F9"));
        for text in ["Alt+Shift+KeyS", "Super+Digit4", "PrintScreen", "F9", "Control+ArrowUp", "Alt+BracketLeft"] {
            assert!(text.parse::<global_hotkey::hotkey::HotKey>().is_ok(), "{text}");
        }
    }

    #[test]
    fn keys_that_would_get_in_the_way_of_typing_are_refused() {
        for (key, with) in [("s", NONE), ("s", Modifiers { shift: true, ..NONE }), ("enter", NONE), ("mediaselect", ALT_SHIFT)] {
            assert!(matches!(press(key, with), Reading::Problem(_)), "{key}");
        }
    }

    #[test]
    fn it_waits_while_only_modifiers_are_down() {
        assert_eq!(press("shift", ALT_SHIFT), Reading::Waiting(vec!["Alt", "Shift"]));
        assert_eq!(waiting(ALT_SHIFT), Reading::Waiting(vec!["Alt", "Shift"]));
    }

    #[test]
    fn hotkeys_are_shown_the_way_each_system_writes_them() {
        assert_eq!(parts("Control+Alt+KeyS", false), ["Ctrl", "Alt", "S"]);
        assert_eq!(parts("Super+Shift+Digit4", true), ["⌘", "⇧", "4"]);
        assert!(parts("", false).is_empty());
    }
}
