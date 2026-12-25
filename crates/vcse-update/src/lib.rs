//! # vcse-update
//!
//! Checks GitHub Releases for a newer version of the editor using semantic
//! versioning. Used by both the CLI (`vcse update`) and the GUI banner.
//!
//! The check is best-effort: any network, DNS, TLS or parse failure returns
//! an [`UpdateError`] and callers are expected to degrade silently. Results
//! are cached for an hour in a small file under the system temp directory so
//! repeated invocations do not hammer the API.

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// Errors that can occur during an update check. Never fatal by design.
#[derive(Debug)]
pub enum UpdateError {
    /// Network or HTTP failure (offline, DNS, TLS, timeout, status code).
    Network(String),
    /// The response body could not be parsed.
    Parse(String),
    /// The cache file could not be read or written (non-fatal).
    Cache(String),
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UpdateError::Network(detail) => write!(f, "update check failed: {detail}"),
            UpdateError::Parse(detail) => {
                write!(f, "update check failed to parse response: {detail}")
            }
            UpdateError::Cache(detail) => write!(f, "update cache error: {detail}"),
        }
    }
}

impl std::error::Error for UpdateError {}

/// A newer release found on GitHub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailableUpdate {
    /// The new version (from the release tag, `v` prefix stripped).
    pub version: String,
    /// Human-readable release name.
    pub name: String,
    /// URL of the release page.
    pub html_url: String,
    /// Whether the user dismissed this version already (cache state).
    pub cached: bool,
}

/// How long a cached result stays fresh.
const CACHE_TTL: Duration = Duration::from_secs(60 * 60);

/// Checks for a newer release of `repo` (e.g. `"RohanDaCoder/vice-city-save-editor"`)
/// than `current_version` (e.g. `"0.1.0"`).
pub fn check_update(
    repo: &str,
    current_version: &str,
    user_agent: &str,
) -> Result<Option<AvailableUpdate>, UpdateError> {
    check_update_with_cache(repo, current_version, user_agent, Some(&cache_path(repo)))
}

/// Cache-free variant used by tests and `--no-cache` runs.
pub fn check_update_nocache(
    repo: &str,
    current_version: &str,
    user_agent: &str,
) -> Result<Option<AvailableUpdate>, UpdateError> {
    check_update_with_cache(repo, current_version, user_agent, None)
}

fn check_update_with_cache(
    repo: &str,
    current_version: &str,
    user_agent: &str,
    cache_file: Option<&std::path::Path>,
) -> Result<Option<AvailableUpdate>, UpdateError> {
    if let Some(path) = cache_file {
        if let Some(update) = read_cache(path, current_version)? {
            return Ok(Some(update));
        }
    }

    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let config = ureq::config::Config::builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let mut response = agent
        .get(&url)
        .header("User-Agent", user_agent)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|err| UpdateError::Network(err.to_string()))?;
    let body = response
        .body_mut()
        .read_to_string()
        .map_err(|err| UpdateError::Network(err.to_string()))?;

    let update = parse_latest_release(&body, current_version).map_err(UpdateError::Parse)?;
    if let (Some(path), Some(update)) = (cache_file, &update) {
        let _ = write_cache(path, update);
    }
    Ok(update)
}

fn parse_latest_release(
    body: &str,
    current_version: &str,
) -> Result<Option<AvailableUpdate>, String> {
    let value: serde_json::Value = serde_json::from_str(body).map_err(|err| err.to_string())?;
    let tag = value
        .get("tag_name")
        .and_then(serde_json::Value::as_str)
        .ok_or("release has no tag_name")?;
    let version = tag.trim_start_matches('v');
    let current = semver::Version::parse(current_version)
        .map_err(|err| format!("bad current version {current_version}: {err}"))?;
    let latest = semver::Version::parse(version)
        .map_err(|err| format!("release tag {tag:?} is not semantic: {err}"))?;
    if latest <= current {
        return Ok(None);
    }
    Ok(Some(AvailableUpdate {
        version: version.to_string(),
        name: value
            .get("name")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(version)
            .to_string(),
        html_url: value
            .get("html_url")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(&format!("https://github.com/releases/{version}"))
            .to_string(),
        cached: false,
    }))
}

fn cache_path(repo: &str) -> PathBuf {
    let safe: String = repo
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    std::env::temp_dir().join(format!("vcse-update-{safe}.json"))
}

fn read_cache(
    path: &std::path::Path,
    current_version: &str,
) -> Result<Option<AvailableUpdate>, UpdateError> {
    let Ok(meta) = std::fs::metadata(path) else {
        return Ok(None);
    };
    let fresh = meta
        .modified()
        .ok()
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_some_and(|age| age < CACHE_TTL);
    if !fresh {
        return Ok(None);
    }
    let body = std::fs::read_to_string(path).map_err(|err| UpdateError::Cache(err.to_string()))?;
    // Reuse the release parser: the cache stores a release-shaped body.
    parse_latest_release(&body, current_version)
        .map(|update| {
            update.map(|mut u| {
                u.cached = true;
                u
            })
        })
        .map_err(UpdateError::Cache)
}

fn write_cache(path: &std::path::Path, update: &AvailableUpdate) -> Result<(), UpdateError> {
    let body = format!(
        "{{\"tag_name\": \"v{version}\", \"name\": {name:?}, \"html_url\": {url:?}}}",
        version = update.version,
        name = update.name,
        url = update.html_url
    );
    std::fs::write(path, body).map_err(|err| UpdateError::Cache(err.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release_body(tag: &str) -> String {
        format!(
            "{{\"tag_name\": \"{tag}\", \"name\": \"Release {tag}\", \"html_url\": \"https://github.com/example/releases/tag/{tag}\"}}"
        )
    }

    #[test]
    fn detects_newer_version() {
        let update = parse_latest_release(&release_body("v0.2.0"), "0.1.0")
            .unwrap()
            .expect("update expected");
        assert_eq!(update.version, "0.2.0");
        assert_eq!(
            update.html_url,
            "https://github.com/example/releases/tag/v0.2.0"
        );
    }

    #[test]
    fn ignores_same_or_older_version() {
        assert!(parse_latest_release(&release_body("v0.1.0"), "0.1.0")
            .unwrap()
            .is_none());
        assert!(parse_latest_release(&release_body("v0.0.9"), "0.1.0")
            .unwrap()
            .is_none());
    }

    #[test]
    fn semver_precedence_is_respected() {
        assert!(parse_latest_release(&release_body("v0.2.0-rc.1"), "0.1.0")
            .unwrap()
            .is_some());
        assert!(parse_latest_release(&release_body("v0.1.0-rc.1"), "0.1.0")
            .unwrap()
            .is_none());
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_latest_release("not json", "0.1.0").is_err());
        assert!(parse_latest_release("{\"tag_name\": 42}", "0.1.0").is_err());
    }

    #[test]
    fn cache_round_trip() {
        let dir = std::env::temp_dir().join("vcse-update-tests");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cache.json");
        let update = AvailableUpdate {
            version: "9.9.9".into(),
            name: "Big Release".into(),
            html_url: "https://example.com".into(),
            cached: false,
        };
        write_cache(&path, &update).unwrap();
        let loaded = read_cache(&path, "0.1.0").unwrap().expect("cached update");
        assert!(loaded.cached);
        assert_eq!(loaded.version, "9.9.9");
        assert_eq!(loaded.name, "Big Release");
    }

    #[test]
    fn parses_real_release_payload() {
        // Snapshot of the live v0.1.0 release response from the GitHub API,
        // captured on 2026-12-25.
        let body = include_str!("../tests/fixtures/v0.1.0-release.json");
        // Running 0.1.0 against the v0.1.0 release: up to date.
        assert!(parse_latest_release(body, "0.1.0").unwrap().is_none());
        // Anything older is offered the update.
        let update = parse_latest_release(body, "0.0.9")
            .unwrap()
            .expect("update expected");
        assert_eq!(update.version, "0.1.0");
        assert_eq!(
            update.html_url,
            "https://github.com/RohanDaCoder/vice-city-save-editor/releases/tag/v0.1.0"
        );
    }
}
