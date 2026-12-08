//! Top-level window listing and placement (filled in by a later wave).
use crate::os::Window;

pub fn windows() -> Result<Vec<Window>, String> {
    Err("Window control is not implemented on this platform yet".into())
}

pub fn position(_window: &Window, _bounds: (i32, i32, u32, u32)) -> Result<(), String> {
    Err("Window control is not implemented on this platform yet".into())
}
