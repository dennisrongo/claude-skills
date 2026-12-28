//! Puts the commit and the build date into the program, for the About page, and the icon and the version into the one for
//! Windows.
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok().filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
    let mut sha = git(&["rev-parse", "--short=7", "HEAD"]).unwrap_or_default();
    if !sha.is_empty() && git(&["status", "--porcelain", "--untracked-files=no"]).is_some_and(|s| !s.is_empty()) {
        sha.push_str("+changes");
    }
    println!("cargo:rustc-env=APP_COMMIT={sha}");
    println!("cargo:rustc-env=APP_BUILT_AT={}", SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()));
    // A path that doesn't exist would make every build start over.
    for path in ["../.git/HEAD", "../.git/index"] {
        if Path::new(path).exists() {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    for path in ["app.rc", "icons/icon.ico", "src", "assets"] {
        println!("cargo:rerun-if-changed={path}");
    }
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        assert!(Path::new("icons/icon.ico").exists(), "there is no icon yet: run `npm run icons` first");
        let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
        let numbers = version.split(['-', '+']).next().unwrap_or_default().replace('.', ",");
        let parts = format!("VERSION_PARTS={numbers},0");
        let text = format!("VERSION_TEXT=\"{version}\"");
        embed_resource::compile("app.rc", [parts, text]).manifest_required().expect("the icon and the version go into the program");
    }
}
