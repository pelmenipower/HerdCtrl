//! Process inspection (filled in by a later wave).
use crate::os::process::Identity;
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

pub fn descendants(root: u32, known: &mut HashSet<u32>) {
    known.insert(root);
}

pub fn has_ancestor(pid: u32, ancestors: &HashSet<u32>) -> bool {
    ancestors.contains(&pid)
}

/// Only `executable` is filled in; the other fields stay at their defaults.
pub fn identity(_pid: u32) -> Identity {
    Identity::default()
}

pub fn executable_path(_program: &str) -> Option<PathBuf> {
    None
}

pub fn identifies_app(_path: &Path) -> bool {
    false
}
