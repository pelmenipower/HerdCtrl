//! Monitor enumeration (filled in by a later wave).
use crate::core::monitor::Monitor;

pub fn monitors() -> Result<Vec<Monitor>, String> {
    Err("Monitors are not implemented on this platform yet".into())
}
