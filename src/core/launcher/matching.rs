use crate::{
    core::applications::{executable_path, InstalledApp, Start},
    os::{
        process::{self, Identity},
        Window,
    },
};
use std::{collections::HashSet, fs, path::PathBuf};

pub(super) struct AppMatcher {
    executable: Option<PathBuf>,
    pub(super) desktop_file: Option<PathBuf>,
    /// Packaged apps: their AppUserModelID, which alone then decides ownership.
    aumid: Option<String>,
    is_terminal: bool,
    terminal_command: String,
}

impl AppMatcher {
    pub fn new(app: &InstalledApp, terminal_command: &str) -> Self {
        // Shared interpreters/launchers alone cannot identify an application.
        let program = app
            .argv
            .first()
            .and_then(|program| executable_path(program));
        let executable = program.filter(|path| process::identifies_app(path));
        Self {
            executable,
            desktop_file: fs::canonicalize(&app.desktop_file).ok(),
            aumid: match &app.start {
                Start::Activate(aumid) => Some(aumid.clone()),
                Start::Spawn => None,
            },
            is_terminal: app.is_terminal,
            terminal_command: terminal_command.into(),
        }
    }

    pub fn owns(&self, identity: &Identity) -> bool {
        if let Some(expected) = &self.aumid {
            return identity
                .aumid
                .as_deref()
                .is_some_and(|actual| actual.eq_ignore_ascii_case(expected));
        }
        match (&self.executable, &identity.executable) {
            (Some(expected), Some(actual)) if process::same_executable(expected, actual) => true,
            // A replaced binary no longer names the app; its desktop launch marker still does.
            (Some(_), Some(_)) if !identity.executable_replaced => false,
            _ => self
                .desktop_file
                .as_ref()
                .is_some_and(|file| identity.desktop_file.as_ref() == Some(file)),
        }
    }

    pub fn reusable(&self, window: &Window, windows: &[Window]) -> bool {
        let identity = process::identity(window.pid);
        if !self.owns(&identity) {
            return false;
        }
        if !self.is_terminal {
            return true;
        }
        if self.terminal_command.is_empty() {
            return identity.terminal_command.is_none();
        }
        if windows
            .iter()
            .filter(|candidate| candidate.pid == window.pid)
            .count()
            != 1
        {
            return false;
        }
        if let Some(command) = identity.terminal_command {
            return command == self.terminal_command;
        }
        // With a shared multi-window terminal PID, descendants cannot identify a specific window.
        terminal_descendant(window.pid, &self.terminal_command)
    }

    pub fn owns_pid(&self, pid: u32) -> bool {
        self.owns(&process::identity(pid))
    }
}

fn terminal_descendant(pid: u32, command: &str) -> bool {
    // Complex shell programs need a HerdCtrl-owned terminal marker; never guess from a title.
    if command.contains(['|', '&', ';', '$', '`', '<', '>', '\n']) {
        return false;
    }
    let Some(arguments) = shlex::split(command).filter(|args| !args.is_empty()) else {
        return false;
    };
    let Some(executable) = executable_path(&arguments[0]) else {
        return false;
    };
    let mut descendants = HashSet::new();
    process::descendants(pid, &mut descendants);
    descendants
        .into_iter()
        .filter(|child| *child != pid)
        .any(|child| {
            let same = process::identity(child)
                .executable
                .is_some_and(|actual| process::same_executable(&actual, &executable));
            if !same {
                return false;
            }
            let Some(args) = process::command_line(child) else {
                return false;
            };
            args.len() == arguments.len() && args[1..] == arguments[1..]
        })
}

pub(super) fn reserve(
    windows: impl IntoIterator<Item = Window>,
    claimed: &mut HashSet<String>,
) -> Option<Window> {
    let mut windows: Vec<_> = windows.into_iter().collect();
    windows.sort_by_key(|window| {
        (
            window
                .id
                .parse::<u64>()
                .ok()
                .or_else(|| u64::from_str_radix(window.id.trim_start_matches("0x"), 16).ok()),
            window.id.clone(),
        )
    });
    windows
        .into_iter()
        .find(|window| claimed.insert(window.id.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reservations_hand_out_each_window_once_in_id_order() {
        let windows = vec![
            Window {
                id: "2".into(),
                pid: 123,
            },
            Window {
                id: "1".into(),
                pid: 123,
            },
        ];
        let mut claimed = HashSet::new();
        assert_eq!(reserve(windows.clone(), &mut claimed).unwrap().id, "1");
        assert_eq!(reserve(windows.clone(), &mut claimed).unwrap().id, "2");
        assert!(reserve(windows, &mut claimed).is_none());
    }

    fn app(argv: Vec<String>, start: Start) -> InstalledApp {
        InstalledApp {
            application: crate::core::config::Application {
                id: "example".into(),
                name: "Example".into(),
            },
            description: String::new(),
            argv,
            directory: None,
            desktop_file: PathBuf::new(),
            is_terminal: false,
            terminal_exec: None,
            new_window_argv: None,
            start,
            icon: None,
            opens_in_windows_terminal: false,
        }
    }

    #[test]
    fn owns_matches_the_aumid_before_the_executable() {
        let exe = std::env::current_exe().unwrap();
        let spawned = AppMatcher::new(
            &app(vec![exe.to_string_lossy().into_owned()], Start::Spawn),
            "",
        );
        let mut identity = process::identity(std::process::id());
        assert!(spawned.owns(&identity));
        identity.aumid = Some("Vendor.Other_abc!App".into());
        assert!(spawned.owns(&identity));

        let packaged = AppMatcher::new(
            &app(vec![], Start::Activate("Vendor.App_abc!App".into())),
            "",
        );
        let own = |aumid: Option<&str>| Identity {
            executable: Some(exe.clone()),
            aumid: aumid.map(Into::into),
            ..Identity::default()
        };
        assert!(packaged.owns(&own(Some("vendor.app_ABC!app"))));
        assert!(!packaged.owns(&own(Some("Vendor.Other_abc!App"))));
        assert!(!packaged.owns(&own(None)));
    }
}
