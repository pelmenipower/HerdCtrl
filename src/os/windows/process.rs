//! Process inspection through Toolhelp snapshots and `QueryFullProcessImageNameW`.
use crate::os::process::Identity;
use std::{
    collections::{HashMap, HashSet},
    ffi::{OsStr, OsString},
    fs,
    io::{self, Read},
    os::windows::{ffi::OsStrExt, process::ExitStatusExt},
    path::{Path, PathBuf},
    process::{Command, ExitStatus},
    sync::Mutex,
};
use windows::{
    core::{PCWSTR, PWSTR},
    Win32::{
        Foundation::{CloseHandle, FILETIME, HANDLE},
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
                TH32CS_SNAPPROCESS,
            },
            Threading::{
                CreateProcessW, GetExitCodeProcess, GetProcessTimes, OpenProcess,
                QueryFullProcessImageNameW, WaitForSingleObject, CREATE_UNICODE_ENVIRONMENT,
                INFINITE, PROCESS_INFORMATION, PROCESS_NAME_WIN32,
                PROCESS_QUERY_LIMITED_INFORMATION, STARTUPINFOW,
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

/// Process creation time (FILETIME ticks) per PID, remembered so that the time of a process
/// that has exited since (e.g. a launcher's root) can still be compared with its children's.
static CREATION_TIMES: Mutex<Option<HashMap<u32, u64>>> = Mutex::new(None);

/// Creation time of `pid`: read live (and remembered), else the remembered value.
fn creation_time(pid: u32) -> Option<u64> {
    // SAFETY: the handle is closed before returning; the FILETIMEs are valid out-pointers.
    let live = unsafe {
        OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
            .ok()
            .and_then(|handle| {
                let mut created = FILETIME::default();
                let mut unused = [FILETIME::default(); 3];
                let result = GetProcessTimes(
                    handle,
                    &mut created,
                    &mut unused[0],
                    &mut unused[1],
                    &mut unused[2],
                );
                let _ = CloseHandle(handle);
                result.ok().map(|()| {
                    (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime)
                })
            })
    };
    let mut times = CREATION_TIMES
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let times = times.get_or_insert_with(HashMap::new);
    match live {
        Some(time) => {
            if times.len() > 4096 {
                times.clear();
            }
            times.insert(pid, time);
            Some(time)
        }
        None => times.get(&pid).copied(),
    }
}

/// `creation_time` read at most once per PID for one scan.
fn memoized() -> impl FnMut(u32) -> Option<u64> {
    let mut seen: HashMap<u32, Option<u64>> = HashMap::new();
    move |pid| *seen.entry(pid).or_insert_with(|| creation_time(pid))
}

/// Whether `parent` really started `child`. Windows reuses PIDs, and Toolhelp still reports the
/// PID of a parent that has exited, so the child must not be older than its parent. A time
/// that is unknown cannot be proven, so the edge is dropped.
fn edge_valid(created: &mut dyn FnMut(u32) -> Option<u64>, child: u32, parent: u32) -> bool {
    match (created(child), created(parent)) {
        (Some(child), Some(parent)) => child >= parent,
        _ => false,
    }
}

/// Adds `root` and everything below it to `known` (fixpoint; keeps earlier entries).
fn collect_descendants(
    processes: &[(u32, u32)],
    root: u32,
    created: &mut dyn FnMut(u32) -> Option<u64>,
    known: &mut HashSet<u32>,
) {
    known.insert(root);
    loop {
        let before = known.len();
        for &(pid, parent) in processes {
            if !known.contains(&pid) && known.contains(&parent) && edge_valid(created, pid, parent)
            {
                known.insert(pid);
            }
        }
        if known.len() == before {
            break;
        }
    }
}

/// Whether `pid` or one of up to 64 ancestors is in `ancestors`.
fn ancestor_in(
    processes: &[(u32, u32)],
    created: &mut dyn FnMut(u32) -> Option<u64>,
    pid: u32,
    ancestors: &HashSet<u32>,
) -> bool {
    let mut current = pid;
    for _ in 0..64 {
        if ancestors.contains(&current) {
            return true;
        }
        // PID 0 is the idle process; a reused parent PID can also point at itself.
        match processes.iter().find(|&&(p, _)| p == current) {
            Some(&(_, parent))
                if parent != 0 && parent != current && edge_valid(created, current, parent) =>
            {
                current = parent
            }
            _ => return false,
        }
    }
    false
}

pub fn descendants(root: u32, known: &mut HashSet<u32>) {
    // Remember the root's creation time while it is certainly alive.
    let _ = creation_time(root);
    collect_descendants(&snapshot(), root, &mut memoized(), known);
}

pub fn has_ancestor(pid: u32, ancestors: &HashSet<u32>) -> bool {
    if ancestors.contains(&pid) {
        return true;
    }
    ancestor_in(&snapshot(), &mut memoized(), pid, ancestors)
}

/// A program started with `CreateProcessW`; the handle is closed on drop.
pub struct ConsoleChild {
    process: isize,
    pid: u32,
}

impl ConsoleChild {
    pub fn id(&self) -> u32 {
        self.pid
    }

    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        let handle = HANDLE(self.process as *mut _);
        let mut code = 0u32;
        // SAFETY: `handle` is the process handle this value owns until it is dropped.
        unsafe {
            if WaitForSingleObject(handle, INFINITE).0 != 0 {
                return Err(io::Error::last_os_error());
            }
            GetExitCodeProcess(handle, &mut code).map_err(|_| io::Error::last_os_error())?;
        }
        Ok(ExitStatus::from_raw(code))
    }
}

impl Drop for ConsoleChild {
    fn drop(&mut self) {
        // SAFETY: closes the handle this value owns, once.
        let _ = unsafe { CloseHandle(HANDLE(self.process as *mut _)) };
    }
}

/// `"<program>"` followed by the arguments joined with spaces. A console host hands the rest of
/// its command line to the client unchanged, so the arguments are used as they are.
fn console_command_line(program: &OsStr, args: &[&OsStr]) -> OsString {
    let mut line = OsString::from("\"");
    line.push(program);
    line.push("\"");
    for arg in args {
        line.push(" ");
        line.push(arg);
    }
    line
}

/// The environment block of a child: `base` with `changes` applied (`None` removes), sorted by
/// upper-cased name, each entry and the block NUL-terminated.
fn environment_block(
    base: impl Iterator<Item = (OsString, OsString)>,
    changes: &[(&OsStr, Option<&OsStr>)],
) -> Vec<u16> {
    let key = |name: &OsStr| name.to_string_lossy().to_uppercase();
    let mut entries: Vec<(String, OsString, OsString)> = base
        .map(|(name, value)| (key(&name), name, value))
        .collect();
    for (name, value) in changes {
        let upper = key(name);
        entries.retain(|(existing, _, _)| *existing != upper);
        if let Some(value) = value {
            entries.push((upper, (*name).to_os_string(), (*value).to_os_string()));
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let mut block = Vec::new();
    for (_, name, value) in &entries {
        block.extend(name.encode_wide());
        block.push(u16::from(b'='));
        block.extend(value.encode_wide());
        block.push(0);
    }
    if block.is_empty() {
        block.push(0);
    }
    block.push(0);
    block
}

/// Starts `command` through `CreateProcessW` without `STARTF_USESTDHANDLES`. `std`'s `spawn`
/// always sets it, and a console host takes such handles as VT input and output and then runs
/// without a window. No handle is inherited.
pub fn spawn_console(command: &Command) -> io::Result<ConsoleChild> {
    let args: Vec<&OsStr> = command.get_args().collect();
    let mut line: Vec<u16> = console_command_line(command.get_program(), &args)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let changes: Vec<(&OsStr, Option<&OsStr>)> = command.get_envs().collect();
    let environment = environment_block(std::env::vars_os(), &changes);
    let directory: Option<Vec<u16>> = command.get_current_dir().map(|dir| {
        dir.as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    });
    let startup = STARTUPINFOW {
        cb: std::mem::size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut info = PROCESS_INFORMATION::default();
    // SAFETY: the command line and block are NUL-terminated and outlive the call; the command
    // line buffer is writable as the API requires; no handle is inherited.
    let result = unsafe {
        CreateProcessW(
            PCWSTR::null(),
            PWSTR(line.as_mut_ptr()),
            None,
            None,
            false,
            CREATE_UNICODE_ENVIRONMENT,
            Some(environment.as_ptr().cast()),
            directory
                .as_ref()
                .map_or(PCWSTR::null(), |dir| PCWSTR(dir.as_ptr())),
            &startup,
            &mut info,
        )
    };
    if result.is_err() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the thread handle is not needed; the process handle moves into the child.
    unsafe {
        let _ = CloseHandle(info.hThread);
    }
    Ok(ConsoleChild {
        process: info.hProcess.0 as isize,
        pid: info.dwProcessId,
    })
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
        collect_descendants(&processes, 2, &mut |pid| Some(u64::from(pid)), &mut known);
        assert_eq!(known, set(&[50, 2, 3, 4]));
    }

    #[test]
    fn stale_parent_edges_are_dropped() {
        // PID 2 was reused: process 3 (created at 5) is older than the new 2 (created at 10).
        let mut times = |pid: u32| match pid {
            2 => Some(10),
            3 => Some(5),
            4 => Some(12),
            5 => Some(13),
            6 => None,
            _ => Some(1),
        };
        let processes = [(3, 2), (4, 2), (5, 4), (6, 2)];
        let mut known = HashSet::new();
        collect_descendants(&processes, 2, &mut times, &mut known);
        // 3 is older than its parent, 6 has no readable time.
        assert_eq!(known, set(&[2, 4, 5]));
        assert!(ancestor_in(&processes, &mut times, 5, &set(&[2])));
        assert!(!ancestor_in(&processes, &mut times, 3, &set(&[2])));
        assert!(!ancestor_in(&processes, &mut times, 6, &set(&[2])));
    }

    #[test]
    fn console_command_line_quotes_only_the_program() {
        let line = console_command_line(
            OsStr::new(r"C:\Windows\System32\conhost.exe"),
            &[OsStr::new(r#"cmd.exe /D /S /C "echo a b""#)],
        );
        assert_eq!(
            line,
            OsString::from(r#""C:\Windows\System32\conhost.exe" cmd.exe /D /S /C "echo a b""#)
        );
    }

    #[test]
    fn environment_block_applies_changes_sorted_and_double_terminated() {
        let base = [("b", "1"), ("Path", "x"), ("DROP", "y")]
            .map(|(name, value)| (OsString::from(name), OsString::from(value)));
        let block = environment_block(
            base.into_iter(),
            &[
                (OsStr::new("drop"), None),
                (OsStr::new("A"), Some(OsStr::new("2"))),
                (OsStr::new("PATH"), Some(OsStr::new("z"))),
            ],
        );
        assert_eq!(String::from_utf16(&block).unwrap(), "A=2\0b=1\0PATH=z\0\0");
        assert_eq!(environment_block(std::iter::empty(), &[]), [0, 0]);
    }

    #[test]
    fn ancestors_are_found_within_the_chain_and_cycles_end() {
        let processes = [(4, 3), (3, 2), (2, 1), (1, 0), (7, 7), (8, 9), (9, 8)];
        // A larger PID is newer here, so every child is younger than its parent.
        let mut created = |pid: u32| Some(u64::from(pid));
        assert!(ancestor_in(&processes, &mut created, 4, &set(&[2])));
        assert!(ancestor_in(&processes, &mut created, 4, &set(&[4])));
        assert!(!ancestor_in(&processes, &mut created, 4, &set(&[5])));
        assert!(!ancestor_in(&processes, &mut created, 7, &set(&[5])));
        assert!(!ancestor_in(&processes, &mut created, 8, &set(&[5])));
        assert!(!ancestor_in(&processes, &mut created, 99, &set(&[5])));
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
