//! Status line shown in the top bar.

/// What the status line currently says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// Nothing to report.
    Idle,
    /// A short informational message (green).
    Info(String),
    /// A failure the user must see (red).
    Error(String),
}
