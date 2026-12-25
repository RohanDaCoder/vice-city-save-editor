//! `vcse update`: semver-driven check against GitHub releases.

use vcse_update::check_update;

/// The repository releases are published to.
const REPO: &str = "RohanDaCoder/vice-city-save-editor";

/// Runs the `update` command. Best-effort by design: it never fails the
/// process, it only prints.
pub fn run() {
    let user_agent = format!(
        "vcse/{} (+https://github.com/{REPO})",
        env!("CARGO_PKG_VERSION")
    );
    let current = env!("CARGO_PKG_VERSION");
    println!("vcse {current} — checking {REPO} for releases…");

    match check_update(REPO, current, &user_agent) {
        Ok(Some(update)) => {
            println!(
                "a new version is available: {} ({})",
                update.version, update.name
            );
            println!("download it at {}", update.html_url);
        }
        Ok(None) => println!("you are up to date ({current})"),
        Err(err) => {
            eprintln!("warning: {err}");
            eprintln!("update checks are best-effort; continuing");
        }
    }
}
