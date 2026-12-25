//! Best-effort update check, run once in the background at startup.

use std::sync::mpsc::{self, Receiver};

use eframe::egui;
use vcse_update::{check_update, AvailableUpdate};

/// Repository whose releases are checked.
const REPO: &str = "RohanDaCoder/vice-city-save-editor";

/// Outcome of the background update check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateState {
    /// The check is still running.
    Pending,
    /// No newer release exists.
    UpToDate,
    /// The check failed (offline, API error). Never fatal.
    Failed(String),
    /// A newer release exists and can be downloaded.
    Available {
        /// The new version string, e.g. "0.2.0".
        version: String,
        /// Release page URL.
        url: String,
        /// Whether the user dismissed the banner.
        dismissed: bool,
    },
}

/// What the background thread reports back.
pub type UpdateReply = Result<Option<AvailableUpdate>, String>;

/// Spawns the one-shot update check and returns its reply channel. The
/// thread also nudges `ctx` to repaint once the reply is ready.
pub fn spawn_update_check(ctx: &egui::Context) -> Receiver<UpdateReply> {
    let (sender, receiver) = mpsc::channel();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let user_agent = format!(
            "vcse-gui/{} (+https://github.com/{REPO})",
            env!("CARGO_PKG_VERSION")
        );
        let reply = check_update(REPO, env!("CARGO_PKG_VERSION"), &user_agent)
            .map_err(|err| err.to_string());
        let _ = sender.send(reply);
        ctx.request_repaint();
    });
    receiver
}
