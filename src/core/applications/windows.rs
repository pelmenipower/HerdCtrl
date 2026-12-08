//! Windows application discovery (filled in by a later wave).
use super::InstalledApp;

/// Blocking (file system, COM on Windows): worker threads only.
pub fn discover() -> Vec<InstalledApp> {
    Vec::new()
}

pub fn default_terminal(_apps: &[InstalledApp]) -> Result<InstalledApp, String> {
    Err("No default terminal is available. Choose a terminal application for this zone.".into())
}
