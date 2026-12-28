//! What the app is called. Everything else asks here, and `tauri.conf.json` has the same names for the installers.

pub const NAME: &str = "{{name}}";
/// The program, and the start of the names of its files.
pub const SLUG: &str = "{{slug}}";
/// The data folder, the bundle on a Mac and the notifications go by it. Changing it later loses everyone's settings.
pub const IDENTIFIER: &str = "{{identifier}}";
pub const COPYRIGHT: &str = "© {{year}} {{company}}. All rights reserved.";
pub const TAGLINE: &str = "{{description}}";
pub const WEBSITE: &str = "{{website}}";
/// Links that open the app: `{{scheme}}://settings`.
pub const SCHEME: &str = "{{scheme}}";

/// For debug builds: a data folder of its own, which makes this copy run beside the installed app.
pub const DATA: &str = "{{ENV}}_DATA";
/// Tells several such copies apart.
pub const COPY: &str = "{{ENV}}_COPY";
/// For debug builds: the port on which a check drives the window.
pub const DRIVE: &str = "{{ENV}}_DRIVE";
/// For debug builds: another list of versions, and the key that they are signed with.
pub const UPDATES: &str = "{{ENV}}_UPDATES";
pub const UPDATES_KEY: &str = "{{ENV}}_UPDATES_KEY";
/// `scripts/release.mjs` builds the real address in. Without it the app has no updates.
pub const UPDATES_ADDRESS: Option<&str> = option_env!("{{ENV}}_UPDATES_ADDRESS");

/// What only a debug build listens to, so that nobody can point an installed app somewhere else.
pub fn for_tests(name: &str) -> Option<String> {
    if cfg!(debug_assertions) { std::env::var(name).ok().filter(|value| !value.is_empty()) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_installers_have_the_same_names_as_the_app() {
        let config: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!((&config["productName"], &config["identifier"]), (&NAME.into(), &IDENTIFIER.into()));
        assert_eq!(config["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(config["plugins"]["deep-link"]["desktop"]["schemes"][0], SCHEME);
        assert!(include_str!("../Info.plist").contains(&format!("<string>{IDENTIFIER}</string>")));
    }
}
