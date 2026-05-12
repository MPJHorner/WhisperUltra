//! In-app update checker.
//!
//! Polls `GET https://api.github.com/repos/{REPO_SLUG}/releases/latest` on
//! startup and then once every 24 hours. If the newest tag is greater
//! than [`crate::version::VERSION`], we surface a [`WorkerEvent::UpdateAvailable`]
//! to the GUI which renders an unobtrusive banner with a "Download" button.
//!
//! The download itself is a click — we don't do silent .app replacement (yet)
//! because notarised auto-update needs a Developer ID + Sparkle-style EdDSA
//! signing setup. This file is structured so swapping in Sparkle later is a
//! drop-in.

use std::time::Duration;

use crossbeam_channel::Sender;
use serde::Deserialize;

use crate::version::{REPO_SLUG, VERSION};
use crate::WorkerEvent;

const POLL_INTERVAL: Duration = Duration::from_secs(60 * 60 * 24);
const USER_AGENT: &str = concat!("WhisperUltra/", env!("CARGO_PKG_VERSION"));

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

pub fn run(tx: Sender<WorkerEvent>) {
    loop {
        match check_once() {
            Ok(Some((tag, url))) => {
                let _ = tx.send(WorkerEvent::UpdateAvailable { version: tag, url });
            }
            Ok(None) => {}
            Err(e) => tracing::debug!("update check failed: {e}"),
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}

fn check_once() -> anyhow::Result<Option<(String, String)>> {
    let url = format!("https://api.github.com/repos/{REPO_SLUG}/releases/latest");
    let body: GhRelease = ureq::get(&url)
        .set("User-Agent", USER_AGENT)
        .set("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(10))
        .call()?
        .into_json()?;

    if body.draft || body.prerelease {
        return Ok(None);
    }
    let latest = body.tag_name.trim_start_matches('v');
    if is_newer(latest, VERSION) {
        Ok(Some((body.tag_name, body.html_url)))
    } else {
        Ok(None)
    }
}

/// Compare two semver-ish strings. Non-parseable strings sort lexicographically.
fn is_newer(remote: &str, local: &str) -> bool {
    match (
        semver::Version::parse(remote),
        semver::Version::parse(local),
    ) {
        (Ok(r), Ok(l)) => r > l,
        _ => remote > local,
    }
}

#[cfg(test)]
mod tests {
    use super::is_newer;

    #[test]
    fn semver_compare() {
        assert!(is_newer("0.1.1", "0.1.0"));
        assert!(is_newer("1.0.0", "0.99.99"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.2.0"));
    }
}
