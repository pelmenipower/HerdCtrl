//! Process inspection through Toolhelp snapshots and `QueryFullProcessImageNameW`.
use crate::os::process::Identity;
use std::{
    collections::HashSet,
    ffi::{OsStr, OsString},
    fs,
    io::Read,
    path::{Path, PathBuf},
};
use windows::{
    core::PWSTR,
    Win32::{
        Foundation::CloseHandle,
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
                TH32CS_SNAPPROCESS,
            },
            Threading::{
                OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
                PROCESS_QUERY_LIMITED_INFORMATION,
            },
        },
    },
};

/// Default when `PATHEXT` is unset or empty.
const DEFAULT_PATHEXT: &str = ".COM;.EXE;.BAT;.CMD";

/// Programs that run other programs and so say nothing about which application is running.
const LAUNCHERS: [&str; 15] = [
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "wscript.exe",
    "cscript.exe",
    "java.exe",
    "javaw.exe",
    "python.exe",
    "pythonw.exe",
    "py.exe",
    "pyw.exe",
    "node.exe",
    "rundll32.exe",
    "explorer.exe",
    "wt.exe",
];

/// `(pid, parent pid)` of every process; empty when the snapshot fails.
fn snapshot() -> Vec<(u32, u32)> {
    let mut processes = Vec::new();
    // SAFETY: the snapshot handle is closed below; `entry` has its size set before use.
    unsafe {
        let Ok(handle) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return processes;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut next = Process32FirstW(handle, &mut entry).is_ok();
        while next {
            processes.push((entry.th32ProcessID, entry.th32ParentProcessID));
            next = Process32NextW(handle, &mut entry).is_ok();
        }
        let _ = CloseHandle(handle);
    }
    processes
}

/// Adds `root` and everything below it to `known` (fixpoint; keeps earlier entries).
fn collect_descendants(processes: &[(u32, u32)], root: u32, known: &mut HashSet<u32>) {
    known.insert(root);
    loop {
        let before = known.len();
        for &(pid, parent) in processes {
            if known.contains(&parent) {
                known.insert(pid);
            }
        }
        if known.len() == before {
            break;
        }
    }
}

/// Whether `pid` or one of up to 64 ancestors is in `ancestors`.
fn ancestor_in(processes: &[(u32, u32)], pid: u32, ancestors: &HashSet<u32>) -> bool {
    let mut current = pid;
    for _ in 0..64 {
        if ancestors.contains(&current) {
            return true;
        }
        // PID 0 is the idle process; a reused parent PID can also point at itself.
        match processes.iter().find(|&&(p, _)| p == current) {
            Some(&(_, parent)) if parent != 0 && parent != current => current = parent,
            _ => return false,
        }
    }
    false
}

pub fn descendants(root: u32, known: &mut HashSet<u32>) {
    collect_descendants(&snapshot(), root, known);
}

pub fn has_ancestor(pid: u32, ancestors: &HashSet<u32>) -> bool {
    if ancestors.contains(&pid) {
        return true;
    }
    ancestor_in(&snapshot(), pid, ancestors)
}

/// Only `executable` is filled in; the other fields stay at their defaults.
pub fn identity(pid: u32) -> Identity {
    Identity {
        executable: image_path(pid),
        ..Identity::default()
    }
}

fn image_path(pid: u32) -> Option<PathBuf> {
    // SAFETY: the handle is closed before returning; the buffer and its length match.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buffer = vec![0u16; 32768];
        let mut length = buffer.len() as u32;
        let result = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(handle);
        result.ok()?;
        let text = String::from_utf16_lossy(&buffer[..length as usize]);
        Some(PathBuf::from(text))
    }
}

/// Splits `PATHEXT` (default when empty) into extensions with a leading dot.
fn pathext_list(pathext: Option<&OsStr>) -> Vec<String> {
    let text = pathext
        .map(|value| value.to_string_lossy().into_owned())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_PATHEXT.to_string());
    text.split(';')
        .map(str::trim)
        .filter(|ext| !ext.is_empty())
        .map(|ext| {
            if ext.starts_with('.') {
                ext.to_string()
            } else {
                format!(".{ext}")
            }
        })
        .collect()
}

/// A file (not a directory); `symlink_metadata` because App Execution Aliases cannot be opened.
fn is_file_entry(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| !meta.is_dir())
}

/// `base` as is when it has an extension, otherwise `base` plus each `PATHEXT` entry.
fn probe(base: &Path, extensions: &[String]) -> Option<PathBuf> {
    if base.extension().is_some() {
        return is_file_entry(base).then(|| base.to_path_buf());
    }
    extensions.iter().find_map(|ext| {
        let mut name = OsString::from(base.as_os_str());
        name.push(ext);
        let candidate = PathBuf::from(name);
        is_file_entry(&candidate).then_some(candidate)
    })
}

/// Path search over `dirs`; a name with a separator or drive is checked directly.
fn find_executable(program: &str, dirs: &[PathBuf], extensions: &[String]) -> Option<PathBuf> {
    let program = program.trim().trim_matches('"');
    if program.is_empty() {
        return None;
    }
    let direct = program.contains(['\\', '/']) || program.as_bytes().get(1) == Some(&b':');
    let found = if direct {
        probe(Path::new(program), extensions)
    } else {
        dirs.iter()
            .find_map(|dir| probe(&dir.join(program), extensions))
    }?;
    std::path::absolute(found).ok()
}

pub fn executable_path(program: &str) -> Option<PathBuf> {
    let dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).collect())
        .unwrap_or_default();
    let extensions = pathext_list(std::env::var_os("PATHEXT").as_deref());
    find_executable(program, &dirs, &extensions)
}

/// PE magic `MZ` and not one of the shared launchers.
pub fn identifies_app(path: &Path) -> bool {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if LAUNCHERS.contains(&name.as_str()) {
        return false;
    }
    let mut magic = [0u8; 2];
    fs::File::open(path)
        .and_then(|mut file| file.read_exact(&mut magic))
        .is_ok()
        && &magic == b"MZ"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(pids: &[u32]) -> HashSet<u32> {
        pids.iter().copied().collect()
    }

    #[test]
    fn descendants_follow_parents_to_a_fixpoint_and_keep_known() {
        // Children listed before their parents.
        let processes = [(4, 3), (3, 2), (2, 1), (9, 8), (1, 0)];
        let mut known = set(&[50]);
        collect_descendants(&processes, 2, &mut known);
        assert_eq!(known, set(&[50, 2, 3, 4]));
    }

    #[test]
    fn ancestors_are_found_within_the_chain_and_cycles_end() {
        let processes = [(4, 3), (3, 2), (2, 1), (1, 0), (7, 7), (8, 9), (9, 8)];
        assert!(ancestor_in(&processes, 4, &set(&[2])));
        assert!(ancestor_in(&processes, 4, &set(&[4])));
        assert!(!ancestor_in(&processes, 4, &set(&[5])));
        assert!(!ancestor_in(&processes, 7, &set(&[5])));
        assert!(!ancestor_in(&processes, 8, &set(&[5])));
        assert!(!ancestor_in(&processes, 99, &set(&[5])));
    }

    #[test]
    fn pathext_defaults_and_normalizes() {
        assert_eq!(
            pathext_list(None),
            [".COM", ".EXE", ".BAT", ".CMD"].map(String::from)
        );
        assert_eq!(pathext_list(Some(OsStr::new(" "))).len(), 4);
        assert_eq!(
            pathext_list(Some(OsStr::new(".Exe;;cmd"))),
            [".Exe", ".cmd"].map(String::from)
        );
    }

    #[test]
    fn executable_search_uses_pathext_case_insensitively_without_canonicalize() {
        let dir = std::env::temp_dir().join(format!("herdctrl-t5-{}", std::process::id()));
        let other = dir.join("other");
        fs::create_dir_all(&other).unwrap();
        fs::write(dir.join("Tool.EXE"), b"MZ").unwrap();
        fs::write(dir.join("script.cmd"), b"@echo").unwrap();
        fs::create_dir_all(dir.join("folder.exe")).unwrap();
        let dirs = [other.clone(), dir.clone()];
        let exts = pathext_list(Some(OsStr::new(".exe;.CMD")));

        let tool = find_executable("tool", &dirs, &exts).unwrap();
        assert!(tool
            .to_string_lossy()
            .eq_ignore_ascii_case(&dir.join("Tool.EXE").to_string_lossy()));
        assert!(!tool.to_string_lossy().starts_with(r"\\?\"));
        assert!(find_executable("SCRIPT", &dirs, &exts).is_some());
        // A name with an extension is not expanded.
        assert!(find_executable("script.cmd", &dirs, &exts).is_some());
        assert!(find_executable("tool.cmd", &dirs, &exts).is_none());
        // Directories do not count; unknown names do not match.
        assert!(find_executable("folder", &dirs, &exts).is_none());
        assert!(find_executable("missing", &dirs, &exts).is_none());
        // A path is checked directly, with PATHEXT.
        let direct = dir.join("tool");
        assert!(find_executable(direct.to_str().unwrap(), &[], &exts).is_some());
        assert!(find_executable("", &dirs, &exts).is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn identifies_app_needs_mz_and_no_launcher_name() {
        let dir = std::env::temp_dir().join(format!("herdctrl-t5m-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let app = dir.join("App.exe");
        let launcher = dir.join("Python.EXE");
        let text = dir.join("notes.exe");
        fs::write(&app, b"MZ\x90\x00").unwrap();
        fs::write(&launcher, b"MZ\x90\x00").unwrap();
        fs::write(&text, b"#!/bin/sh").unwrap();
        assert!(identifies_app(&app));
        assert!(!identifies_app(&launcher));
        assert!(!identifies_app(&text));
        assert!(!identifies_app(&dir.join("missing.exe")));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn identity_of_this_process_is_its_executable() {
        let identity = identity(std::process::id());
        let expected = std::env::current_exe().unwrap();
        assert!(crate::os::windows::same_executable(
            &identity.executable.unwrap(),
            &expected
        ));
        assert!(!identity.executable_replaced);
    }

    #[test]
    #[ignore = "starts a child process"]
    fn windows_descendants_finds_a_started_child() {
        let mut child = std::process::Command::new("cmd")
            .args(["/C", "timeout", "/T", "30", "/NOBREAK"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let mut known = HashSet::new();
        descendants(std::process::id(), &mut known);
        let found = known.contains(&child.id());
        let ancestor = has_ancestor(child.id(), &set(&[std::process::id()]));
        let _ = child.kill();
        let _ = child.wait();
        assert!(found, "child not among descendants");
        assert!(ancestor, "own pid not an ancestor of the child");
    }
}
