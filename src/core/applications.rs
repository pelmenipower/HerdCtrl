//! Installed desktop applications. Discovery and launch preparation run on workers.
use super::config::Application;
use std::{path::PathBuf, process::Command};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use self::windows as platform;

// Callers: launcher/matching.rs, update.rs.
pub use crate::os::process::executable_path;
pub use platform::{default_terminal, discover};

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

    fn command_for(&self, argv: &[String]) -> Command {
        let mut command = Command::new(&argv[0]);
        command.args(&argv[1..]);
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
