use serde::Deserialize;
use std::sync::{Arc, Mutex};
use std::thread;
use ureq::tls::{TlsConfig, TlsProvider};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/cihatksm/custom-discord-rpc-app/releases/latest";

#[derive(Clone, Debug, PartialEq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate { latest: String },
    Available { latest: String, url: String },
    Error(String),
}

/// Checks the GitHub Releases API in the background for a newer version.
#[derive(Clone)]
pub struct UpdateChecker {
    status: Arc<Mutex<UpdateStatus>>,
}

impl UpdateChecker {
    pub fn new() -> Self {
        Self {
            status: Arc::new(Mutex::new(UpdateStatus::Idle)),
        }
    }

    pub fn status(&self) -> UpdateStatus {
        self.status
            .lock()
            .map(|status| status.clone())
            .unwrap_or(UpdateStatus::Idle)
    }

    pub fn check(&self) {
        {
            let Ok(mut guard) = self.status.lock() else {
                return;
            };
            if *guard == UpdateStatus::Checking {
                return;
            }
            *guard = UpdateStatus::Checking;
        }

        let status = Arc::clone(&self.status);
        thread::spawn(move || {
            let result = fetch_latest_release();
            if let Ok(mut guard) = status.lock() {
                *guard = result;
            }
        });
    }
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
}

fn fetch_latest_release() -> UpdateStatus {
    let tls = TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        .build();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .tls_config(tls)
        .build()
        .into();

    let response = agent
        .get(LATEST_RELEASE_API)
        .header(
            "User-Agent",
            concat!("custom-discord-rpc/", env!("CARGO_PKG_VERSION")),
        )
        .header("Accept", "application/vnd.github+json")
        .call();

    let mut response =
        match response {
            Ok(response) => response,
            Err(err) => {
                return UpdateStatus::Error(format!("Could not check for updates: {err}"));
            }
        };

    let text = match response.body_mut().read_to_string() {
        Ok(text) => text,
        Err(err) => {
            return UpdateStatus::Error(format!("Could not read response: {err}"));
        }
    };

    let release: GithubRelease = match serde_json::from_str(&text) {
        Ok(release) => release,
        Err(err) => {
            return UpdateStatus::Error(format!("Could not parse release data: {err}"));
        }
    };

    if is_newer_version(&release.tag_name, CURRENT_VERSION) {
        UpdateStatus::Available {
            latest: release.tag_name,
            url: release.html_url,
        }
    } else {
        UpdateStatus::UpToDate {
            latest: release.tag_name,
        }
    }
}

fn parse_version(version: &str) -> Option<(u64, u64, u64)> {
    let trimmed = version.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split('-').next().unwrap_or(trimmed);
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_comparison() {
        assert!(is_newer_version("v0.2.0", "0.1.0"));
        assert!(is_newer_version("0.1.1", "0.1.0"));
        assert!(is_newer_version("1.0.0", "0.9.9"));
        assert!(!is_newer_version("v0.1.0", "0.1.0"));
        assert!(!is_newer_version("0.0.9", "0.1.0"));
        assert!(!is_newer_version("invalid", "0.1.0"));
    }

    #[test]
    fn parses_prerelease_and_prefix() {
        assert_eq!(parse_version("v1.2.3-beta.1"), Some((1, 2, 3)));
        assert_eq!(parse_version("v0.2"), Some((0, 2, 0)));
    }

    #[test]
    #[ignore = "requires network access"]
    fn live_release_check_succeeds() {
        let status = fetch_latest_release();
        assert!(
            matches!(
                status,
                UpdateStatus::UpToDate { .. } | UpdateStatus::Available { .. }
            ),
            "{status:?}"
        );
    }
}
