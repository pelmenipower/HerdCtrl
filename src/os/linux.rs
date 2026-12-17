use super::{process::Identity, Window};
use crate::core::monitor::Monitor;
use std::{
    collections::HashSet,
    ffi::OsString,
    fs,
    io::Read,
    os::unix::{
        ffi::{OsStrExt, OsStringExt},
        fs::PermissionsExt,
    },
    path::{Path, PathBuf},
    process::Command,
};

pub fn output(program: &str, args: &[&str]) -> Result<String, String> {
    let result = Command::new("timeout")
        .args(["2s", program])
        .args(args)
        .output()
        .map_err(|e| format!("Cannot run {program}: {e}"))?;
    if !result.status.success() {
        return Err(format!(
            "{program}: {}",
            String::from_utf8_lossy(&result.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&result.stdout).into_owned())
}

pub fn monitors() -> Result<Vec<Monitor>, String> {
    if std::env::var("XDG_SESSION_TYPE").is_ok_and(|v| v == "wayland") {
        return Err("HerdCtrl requires an X11 session; Wayland is not supported yet".into());
    }
    parse_monitors(&output("xrandr", &["--verbose"])?)
}

pub fn parse_monitors(raw: &str) -> Result<Vec<Monitor>, String> {
    let mut monitors: Vec<Monitor> = Vec::new();
    let mut active = None;
    for line in raw.lines() {
        if !line.starts_with(char::is_whitespace) {
            active = None;
            let fields: Vec<_> = line.split_whitespace().collect();
            if fields.get(1) != Some(&"connected") {
                continue;
            }
            for field in &fields[2..] {
                if let Some((width, height, x, y)) = geometry(field) {
                    monitors.push(Monitor {
                        name: fields[0].into(),
                        width,
                        height,
                        x,
                        y,
                        scale: 1.0,
                        work_area: None,
                    });
                    active = Some(monitors.len() - 1);
                    break;
                }
            }
        } else if let (Some(index), Some(values)) = (active, line.trim().strip_prefix("Transform:"))
        {
            if let Some(scale) = values
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<f32>().ok())
            {
                if scale.is_finite() && scale > 0.0 {
                    monitors[index].scale = scale;
                }
            }
        }
    }
    if monitors.is_empty() {
        Err("No active X11 displays found".into())
    } else {
        Ok(monitors)
    }
}

fn geometry(value: &str) -> Option<(u32, u32, i32, i32)> {
    let (width, rest) = value.split_once('x')?;
    let offset = rest.find(['+', '-'])?;
    let (height, coords) = rest.split_at(offset);
    let second = coords[1..].find(['+', '-'])? + 1;
    Some((
        width.parse().ok()?,
        height.parse().ok()?,
        coords[..second].parse().ok()?,
        coords[second..].parse().ok()?,
    ))
}

pub fn parse_windows(raw: &str) -> Vec<Window> {
    raw.lines()
        .filter_map(|line| {
            let fields: Vec<_> = line.split_whitespace().collect();
            Some(Window {
                id: fields.first()?.to_string(),
                pid: fields.get(2)?.parse().ok()?,
            })
        })
        .collect()
}

pub fn windows() -> Result<Vec<Window>, String> {
    Ok(parse_windows(&output("wmctrl", &["-lp"])?))
}

fn parent_in_stat(stat: &str) -> Option<u32> {
    stat.rsplit_once(") ")?
        .1
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}

pub fn parent(pid: u32) -> Option<u32> {
    parent_in_stat(&std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?)
}

pub fn has_ancestor(pid: u32, ancestors: &HashSet<u32>) -> bool {
    let mut current = pid;
    for _ in 0..64 {
        if ancestors.contains(&current) {
            return true;
        }
        if current <= 1 {
            return false;
        }
        match parent(current) {
            Some(next) => current = next,
            None => return false,
        }
    }
    false
}

pub fn descendants(root: u32, known: &mut HashSet<u32>) {
    known.insert(root);
    // Retain observed descendants even after the launcher shell exits.
    if let Ok(entries) = std::fs::read_dir("/proc") {
        let processes: Vec<_> = entries
            .flatten()
            .filter_map(|entry| {
                let pid: u32 = entry.file_name().to_str()?.parse().ok()?;
                let stat = std::fs::read_to_string(entry.path().join("stat")).ok()?;
                Some((pid, parent_in_stat(&stat)?))
            })
            .collect();
        loop {
            let before = known.len();
            for &(pid, parent) in &processes {
                if known.contains(&parent) {
                    known.insert(pid);
                }
            }
            if known.len() == before {
                break;
            }
        }
    }
}

pub fn position(id: &str, (x, y, width, height): (i32, i32, u32, u32)) -> Result<(), String> {
    output(
        "wmctrl",
        &[
            "-ir",
            id,
            "-b",
            "remove,maximized_vert,maximized_horz,fullscreen",
        ],
    )?;
    output(
        "wmctrl",
        &["-ir", id, "-e", &format!("0,{x},{y},{width},{height}")],
    )?;
    Ok(())
}

pub fn executable_path(program: &str) -> Option<PathBuf> {
    let runnable = |path: PathBuf| {
        fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    };
    if program.contains('/') {
        let path = PathBuf::from(program);
        return runnable(path.clone())
            .then(|| fs::canonicalize(path).ok())
            .flatten();
    }
    std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths)
            .map(|p| p.join(program))
            .find(|p| runnable(p.clone()))
            .and_then(|p| fs::canonicalize(p).ok())
    })
}

pub fn identity(pid: u32) -> Identity {
    let directory = PathBuf::from(format!("/proc/{pid}"));
    let environment = fs::read(directory.join("environ")).unwrap_or_default();
    let variable = |key: &[u8]| {
        environment
            .split(|byte| *byte == 0)
            .find_map(|item| item.strip_prefix(key))
    };
    let executable = fs::read_link(directory.join("exe")).ok();
    Identity {
        executable_replaced: executable
            .as_ref()
            .is_some_and(|path| path.as_os_str().as_bytes().ends_with(b" (deleted)")),
        executable,
        desktop_file: variable(b"GIO_LAUNCHED_DESKTOP_FILE=")
            .map(|value| PathBuf::from(OsString::from_vec(value.to_vec())))
            .and_then(|path| fs::canonicalize(path).ok()),
        terminal_command: variable(b"HERDCTRL_TERMINAL_COMMAND=")
            .and_then(|value| String::from_utf8(value.to_vec()).ok()),
        aumid: None,
    }
}

pub fn command_line(pid: u32) -> Option<Vec<String>> {
    let raw = fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    Some(
        raw.split(|byte| *byte == 0)
            .filter(|arg| !arg.is_empty())
            .map(|arg| String::from_utf8_lossy(arg).into_owned())
            .collect(),
    )
}

pub fn identifies_app(path: &Path) -> bool {
    let mut magic = [0; 4];
    if !fs::File::open(path).is_ok_and(|mut file| file.read_exact(&mut magic).is_ok())
        || magic != *b"\x7fELF"
    {
        return false;
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    ![
        "sh",
        "dash",
        "bash",
        "zsh",
        "fish",
        "env",
        "node",
        "nodejs",
        "java",
        "ruby",
        "perl",
        "flatpak",
        "snap",
        "xdg-terminal-exec",
    ]
    .contains(&name.as_ref())
        && !name.starts_with("python")
}

/// Asks the X server (the editor runs on X11 or XWayland) whether Super is held.
pub fn super_held() -> bool {
    use x11_dl::xlib;
    let Ok(xlib) = xlib::Xlib::open() else {
        return false;
    };
    // SAFETY: a private, short-lived display connection; every out-pointer is a valid local.
    unsafe {
        let display = (xlib.XOpenDisplay)(std::ptr::null());
        if display.is_null() {
            return false;
        }
        let root = (xlib.XDefaultRootWindow)(display);
        let (mut root_return, mut child) = (0, 0);
        let (mut root_x, mut root_y, mut x, mut y) = (0, 0, 0, 0);
        let mut mask = 0;
        (xlib.XQueryPointer)(
            display,
            root,
            &mut root_return,
            &mut child,
            &mut root_x,
            &mut root_y,
            &mut x,
            &mut y,
            &mut mask,
        );
        (xlib.XCloseDisplay)(display);
        mask & xlib::Mod4Mask != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_active_displays_offsets_and_transform() {
        let raw = "DP-1 connected primary 2560x1440-2560+0 (normal)\n\tTransform: 1.250000 0.000000 0.000000\nHDMI-1 connected 1920x1080+0-200 (normal)\nDP-2 disconnected (normal)\n";
        let result = parse_monitors(raw).unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!((result[0].x, result[1].y), (-2560, -200));
        assert_eq!(result[0].scale, 1.25);
        assert!(parse_monitors("DP-1 disconnected").is_err());
    }
    #[test]
    fn process_ancestry_follows_parent_chain() {
        let me = std::process::id();
        let parent = parent(me).unwrap();
        assert!(has_ancestor(me, &HashSet::from([parent])));
        assert!(has_ancestor(me, &HashSet::from([me])));
        assert!(!has_ancestor(me, &HashSet::from([u32::MAX])));
        assert_eq!(parent_in_stat("1 (a b) S 42 1 1 0"), Some(42));
    }
    #[test]
    fn parses_window_pid_without_matching_titles() {
        let windows = parse_windows("0x01200003 0 123 host Terminal title with spaces\ninvalid");
        assert_eq!(windows.len(), 1);
        assert_eq!(windows[0].pid, 123);
    }
}
