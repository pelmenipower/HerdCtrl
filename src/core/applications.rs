//! Installed desktop applications. Discovery and launch preparation run on workers.
use super::config::Application;
use super::icons::IconSource;
use std::{path::PathBuf, process::Command};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub(super) mod linux_icons;
#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use self::windows as platform;

// Callers: launcher/matching.rs, update.rs.
pub use crate::os::process::executable_path;
pub use platform::{default_terminal, discover};

/// How a listed application starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Start {
    /// `argv` through `process::spawn` (every Linux app, Windows Start menu shortcuts).
    Spawn,
    /// A packaged Windows app, activated through the shell by its AppUserModelID; `argv` is empty.
    #[cfg_attr(not(windows), allow(dead_code))] // Linux never lists packaged apps.
    Activate(String),
}

/// Applications a launch needs. `packaged`: also list packaged Windows apps (Apps folder,
/// about 0.4 s); Linux ignores it. Blocking: worker threads only.
pub fn discover_for_launch(packaged: bool) -> Vec<InstalledApp> {
    #[cfg(windows)]
    {
        platform::discover_with(packaged)
    }
    #[cfg(not(windows))]
    {
        let _ = packaged;
        platform::discover()
    }
}

/// Whether `id` names a packaged app: AppUserModelIDs contain `!`. A link id can too (`yahoo!`
/// from `Yahoo!.lnk`); that only costs an extra Apps-folder read at launch.
pub fn is_packaged_id(id: &str) -> bool {
    id.contains('!')
}

#[derive(Clone, Debug)]
pub struct InstalledApp {
    pub application: Application,
    pub description: String,
    pub argv: Vec<String>,
    pub directory: Option<PathBuf>,
    pub desktop_file: PathBuf,
    pub is_terminal: bool,
    pub terminal_exec: Option<Vec<String>>,
    pub new_window_argv: Option<Vec<String>>,
    pub start: Start,
    /// The icon to show in the picker and inspector; `None` keeps the letter tile.
    pub icon: Option<IconSource>,
    /// The app's windows open inside the running Windows Terminal process (Windows 11 default
    /// terminal, or Windows Terminal itself), so HerdCtrl can neither match nor place them.
    /// Always false on Linux.
    pub opens_in_windows_terminal: bool,
}

impl InstalledApp {
    pub fn command(&self) -> Command {
        self.command_for(&self.argv)
    }

    pub fn new_window_command(&self) -> Option<Command> {
        self.new_window_argv
            .as_deref()
            .map(|argv| self.command_for(argv))
    }

    /// An empty `argv` (packaged apps) yields a command with an empty program that fails to spawn.
    fn command_for(&self, argv: &[String]) -> Command {
        let mut command = Command::new(argv.first().map_or("", String::as_str));
        command.args(argv.get(1..).unwrap_or_default());
        command.env("GIO_LAUNCHED_DESKTOP_FILE", &self.desktop_file);
        command.env_remove("HERDCTRL_TERMINAL_COMMAND");
        crate::os::child_env::clean(&mut command);
        if let Some(directory) = &self.directory {
            command.current_dir(directory);
        }
        command
    }

    pub fn terminal_command(&self, script: &str) -> Result<Command, String> {
        if !self.is_terminal {
            return Err("Choose a terminal application to run a terminal program".into());
        }
        let separator = self.terminal_exec.as_ref().ok_or_else(|| {
            format!(
                "{} does not describe how to run a program. Choose another terminal application.",
                self.application.name
            )
        })?;
        let mut command = self.command();
        command.args(separator);
        crate::os::process::append_shell(&mut command, script);
        command.env("HERDCTRL_TERMINAL_COMMAND", script);
        Ok(command)
    }

    pub fn matches(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        self.application.name.to_lowercase().contains(&query)
            || self.description.to_lowercase().contains(&query)
            || self.application.id.to_lowercase().contains(&query)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(terminal_exec: Option<Vec<String>>) -> InstalledApp {
        InstalledApp {
            application: Application {
                id: "term".into(),
                name: "Term".into(),
            },
            description: String::new(),
            argv: vec!["term".into(), "--flag".into()],
            directory: None,
            desktop_file: PathBuf::new(),
            is_terminal: true,
            terminal_exec,
            new_window_argv: None,
            start: Start::Spawn,
            icon: None,
            opens_in_windows_terminal: false,
        }
    }

    #[test]
    fn an_empty_argv_builds_a_command_instead_of_panicking() {
        let mut packaged = app(None);
        packaged.argv = vec![];
        packaged.start = Start::Activate("Vendor.App_abc!App".into());
        let command = packaged.command();
        assert!(command.get_program().is_empty());
        assert_eq!(command.get_args().count(), 0);
        assert!(packaged.new_window_command().is_none());
    }

    #[test]
    fn packaged_ids_contain_a_bang() {
        assert!(is_packaged_id("Microsoft.WindowsNotepad_8wekyb3d8bbwe!App"));
        for id in ["tools/demo", "org.gnome.Ptyxis", "console-host"] {
            assert!(!is_packaged_id(id), "{id}");
        }
    }

    #[test]
    fn terminal_command_appends_the_shell_and_marks_the_script() {
        let command = app(Some(vec!["-e".into()]))
            .terminal_command("echo hi")
            .unwrap();
        let args: Vec<_> = command.get_args().map(|a| a.to_string_lossy()).collect();
        assert_eq!(&args[..2], ["--flag", "-e"]);
        #[cfg(target_os = "linux")]
        assert_eq!(&args[2..], ["sh", "-c", "echo hi"]);
        #[cfg(windows)]
        assert_eq!(&args[2..], [r#"cmd.exe /D /S /C "echo hi""#]);
        assert!(command
            .get_envs()
            .any(|(name, value)| name == "HERDCTRL_TERMINAL_COMMAND"
                && value == Some(std::ffi::OsStr::new("echo hi"))));
    }

    #[test]
    fn terminal_command_needs_a_terminal_that_describes_how_to_run_programs() {
        assert!(app(None).terminal_command("x").is_err());
        let mut plain = app(Some(vec![]));
        plain.is_terminal = false;
        assert_eq!(
            plain.terminal_command("x").unwrap_err(),
            "Choose a terminal application to run a terminal program"
        );
    }
}
