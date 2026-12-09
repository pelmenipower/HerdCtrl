//! Linux application icons: PNG files from the icon theme, `hicolor` and `pixmaps`.
#![allow(dead_code)] // W1 only: T2/T3 replace this file.
use crate::core::icons::{AppIcon, IconSource};

/// Stub until T3.
pub(crate) struct Lookup;

impl Lookup {
    pub(crate) fn current() -> Self {
        Self
    }

    pub(crate) fn load(&self, _: &IconSource) -> Option<AppIcon> {
        None
    }
}
