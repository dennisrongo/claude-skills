use crate::platform;

/// Every open-source part in the app. `npm run licenses` writes it.
pub const LICENSES: &str = include_str!("../assets/licenses.json");
/// What the app may be used for. The installer shows the same text.
pub const TERMS: &str = include_str!("../../LICENSE.txt");

#[derive(Debug, Clone)]
pub struct AppInfo {
    pub version: &'static str,
    /// Empty when built outside a git checkout.
    pub commit: &'static str,
    /// Seconds since 1970. The window turns them into a date where the reader is.
    pub built_at: &'static str,
    pub debug: bool,
    pub system: String,
    pub arch: &'static str,
    pub data_dir: String,
}

pub fn app_info(data_dir: String) -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        commit: env!("APP_COMMIT"),
        built_at: env!("APP_BUILT_AT"),
        debug: cfg!(debug_assertions),
        system: platform::system_name(),
        arch: std::env::consts::ARCH,
        data_dir,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_build_knows_what_it_is() {
        let info = app_info("somewhere".into());
        assert!(!info.version.is_empty());
        assert!(info.built_at.parse::<i64>().unwrap() > 1_700_000_000);
        assert!(!info.system.trim().is_empty());
    }

    #[test]
    fn the_terms_protect_the_app_and_keep_their_exceptions() {
        for words in ["reverse engineer, decompile or disassemble", "Some laws give you rights", "open-source parts"] {
            assert!(TERMS.contains(words), "{words}");
        }
    }
}
