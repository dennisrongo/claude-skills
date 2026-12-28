//! A new version of the app: look for it, fetch it, put it in place. Only a build with `{{ENV}}_UPDATES_ADDRESS` set has an
//! address to ask, so every other build has no updates. The window decides when; nothing installs by itself.

mod place;

pub use place::remove_old_installers;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use base64::prelude::{Engine, BASE64_STANDARD};
use minisign_verify::{PublicKey, Signature};
use serde::Deserialize;

use crate::host::{runtime, AppHandle};
use crate::{names, platform, tray};

/// The installers are signed with the other half of the key in here.
const CONFIG: &str = include_str!("../tauri.conf.json");
/// Ten times what the app needs.
const MOST: u64 = 1 << 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    Offline,
    /// What arrived is not what we signed.
    Damaged,
    /// The computer asked for permission and did not get it.
    Refused,
    /// The app runs from a place where it can't be replaced.
    Loose,
    Failed,
}

impl From<reqwest::Error> for Problem {
    fn from(e: reqwest::Error) -> Self {
        log::warn!("update: {e}");
        Self::Offline
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub version: String,
    pub notes: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Progress {
    pub done: u64,
    pub total: Option<u64>,
}

#[derive(Clone, Deserialize)]
struct Offer {
    signature: String,
    url: String,
}

#[derive(Deserialize)]
struct Latest {
    version: String,
    #[serde(default)]
    notes: String,
    platforms: HashMap<String, Offer>,
}

struct Source {
    address: String,
    key: String,
    client: reqwest::Client,
}

#[derive(Default)]
pub struct Updates {
    source: Option<Source>,
    found: Mutex<Option<(String, Offer)>>,
    ready: Mutex<Option<Vec<u8>>>,
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

fn trusted_key() -> Option<String> {
    let config: serde_json::Value = serde_json::from_str(CONFIG).ok()?;
    config["plugins"]["updater"]["pubkey"].as_str().filter(|key| !key.is_empty()).map(Into::into)
}

impl Updates {
    pub fn new() -> Arc<Self> {
        // Tests bring their own server and key.
        let address = names::for_tests(names::UPDATES).or_else(|| names::UPDATES_ADDRESS.map(Into::into)).filter(|a: &String| !a.is_empty());
        let source = address.zip(names::for_tests(names::UPDATES_KEY).or_else(trusted_key)).and_then(|(address, key)| {
            // An error means that one is there already. A newer kind would be a second library for the same.
            #[allow(deprecated)]
            let _ = rustls::crypto::ring::default_provider().install_default();
            let client = reqwest::Client::builder().connect_timeout(Duration::from_secs(15)).read_timeout(Duration::from_secs(30)).build();
            Some(Source { address, key, client: client.inspect_err(|e| log::error!("no updates: {e}")).ok()? })
        });
        Arc::new(Self { source, ..Self::default() })
    }

    pub fn available(&self) -> bool {
        self.source.is_some()
    }

    async fn check(&self) -> Result<Option<Found>, Problem> {
        let Some(source) = &self.source else { return Ok(None) };
        let text = source.client.get(&source.address).send().await?.error_for_status()?.text().await?;
        let latest: Latest = serde_json::from_str(&text).map_err(|e| {
            log::warn!("update: the list can't be read: {e}");
            Problem::Failed
        })?;
        let system = format!("{}-{}{}", std::env::consts::OS.replace("macos", "darwin"), std::env::consts::ARCH, place::kind());
        // A version can be out for one system before the others.
        let offer = latest.platforms.get(&system).filter(|_| is_newer(&latest.version, env!("CARGO_PKG_VERSION"))).cloned();
        let found = offer.as_ref().map(|_| Found { version: latest.version.clone(), notes: latest.notes });
        *lock(&self.found) = offer.map(|offer| (latest.version, offer));
        Ok(found)
    }

    async fn download(&self, progress: &(dyn Fn(Progress) + Sync)) -> Result<(), Problem> {
        let source = self.source.as_ref().ok_or(Problem::Failed)?;
        let (version, offer) = lock(&self.found).clone().ok_or(Problem::Failed)?;
        let mut answer = source.client.get(&offer.url).send().await?.error_for_status()?;
        let total = answer.content_length();
        let (mut bytes, mut told) = (Vec::new(), 0);
        while let Some(more) = answer.chunk().await? {
            bytes.extend_from_slice(&more);
            let done = bytes.len() as u64;
            if done > MOST {
                return Err(Problem::Damaged);
            }
            // About a hundred messages for the whole file, not one for every piece.
            if done - told >= total.unwrap_or(100 << 20) / 100 {
                told = done;
                progress(Progress { done, total });
            }
        }
        proven(&source.key, &offer.signature, &version, &bytes)?;
        *lock(&self.ready) = Some(bytes);
        Ok(())
    }
}

fn is_newer(offered: &str, own: &str) -> bool {
    let read = |v: &str| semver::Version::parse(v.trim_start_matches('v'));
    matches!((read(offered), read(own)), (Ok(offered), Ok(own)) if offered > own)
}

/// Both the key and the signature are files of minisign, written as one line. The version is signed too, or an old update
/// with a known fault could be offered under a new number.
fn proven(key: &str, signature: &str, version: &str, bytes: &[u8]) -> Result<(), Problem> {
    let text = |line: &str| BASE64_STANDARD.decode(line.trim()).ok().and_then(|bytes| String::from_utf8(bytes).ok()).ok_or(Problem::Damaged);
    let key = PublicKey::decode(&text(key)?).map_err(|_| Problem::Damaged)?;
    let signature = Signature::decode(&text(signature)?).map_err(|_| Problem::Damaged)?;
    key.verify(bytes, &signature, true).map_err(|_| Problem::Damaged)?;
    let signed = signature.trusted_comment().split('\t').find_map(|part| part.strip_prefix("version:"));
    if signed == Some(version) { Ok(()) } else { Err(Problem::Damaged) }
}

fn updates(app: &AppHandle) -> &'static Arc<Updates> {
    app.state::<Arc<Updates>>().inner()
}

pub fn check(app: &AppHandle) -> Result<Option<Found>, Problem> {
    let found = runtime::block_on(updates(app).check())?;
    tray::show_update(app, found.as_ref().map(|f| f.version.as_str()));
    Ok(found)
}

pub fn download(app: &AppHandle, progress: &(dyn Fn(Progress) + Sync)) -> Result<(), Problem> {
    if std::env::current_exe().is_ok_and(|path| platform::runs_from_download(&path.to_string_lossy())) {
        return Err(Problem::Loose);
    }
    runtime::block_on(updates(app).download(progress))
}

/// Everything must be saved before this: the app ends here and the new one starts.
pub fn install(app: &AppHandle) -> Result<(), Problem> {
    let ready = lock(&updates(app).ready);
    let bytes = ready.as_ref().ok_or(Problem::Failed)?;
    place::put(bytes)?;
    app.exit();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_higher_version_is_new() {
        assert!(is_newer("0.2.0", "0.1.9") && is_newer("v0.10.0", "0.9.0"));
        assert!(!is_newer("0.1.0", "0.1.0") && !is_newer("0.0.9", "0.1.0") && !is_newer("new", "0.1.0"));
    }

    #[test]
    fn nothing_unsigned_is_installed() {
        // Made for this test. The key of the app is not there before its first release.
        const KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDFGRTVBNDBEQTMwOEUyNkYKUldSdjRnaWpEYVRsSC9UOXlydmN5SHBUVmJydHh2OHpmZDVaZFN5NDZEaUlMOWdCdi91bkVNeVoK";
        const SIGNATURE: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVSdjRnaWpEYVRsSHdDeVJiN1pkTWRRdWRGOXNZTUc0ZHREdzM5aC9WS1pYWDNGZDJ6UlJLTFduM1hjZDFvWjJPZTNMdEJoYjdnM01weXhwZEpEVlFGcGkrSVBMdEhxV1FNPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk4NDExMDUzCWZpbGU6bmV3CXZlcnNpb246MS4wLjAKaU51S2IxTnhET05VaVZZS3A5dG9CUXIrWTY0c3ViYTMwcHNQMnRWei90bFg2bmVKM2QvUXdGcXNCZUZwbUJYNGQ5akFnRjF4TkVYYWcxaTA5WGltRGc9PQo=";
        assert_eq!(proven(KEY, SIGNATURE, "1.0.0", b"new"), Ok(()));
        assert_eq!(proven(KEY, SIGNATURE, "1.0.0", b"other"), Err(Problem::Damaged));
        assert_eq!(proven(KEY, SIGNATURE, "2.0.0", b"new"), Err(Problem::Damaged));
        for signature in ["", "bm90IGEgc2lnbmF0dXJl", KEY] {
            assert_eq!(proven(KEY, signature, "1.0.0", b"new"), Err(Problem::Damaged), "{signature}");
        }
    }
}
