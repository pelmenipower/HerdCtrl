//! Process facade: what the launcher needs to know about and start on every platform.
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    process::Command,
};

#[cfg(target_os = "linux")]
use super::linux as platform;
#[cfg(windows)]
use super::windows::process as platform;

/// What a running process reveals about which application it is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Identity {
    pub executable: Option<PathBuf>,
    /// The running binary was deleted or replaced (Linux only; always false on Windows).
    pub executable_replaced: bool,
    /// `GIO_LAUNCHED_DESKTOP_FILE` (Linux only).
    pub desktop_file: Option<PathBuf>,
    /// `HERDCTRL_TERMINAL_COMMAND` (Linux only).
    pub terminal_command: Option<String>,
    /// AppUserModelID of a packaged process (Windows; `None` for unpackaged processes and on Linux).
    #[allow(dead_code)] // W1 only: T4 removes it.
    pub aumid: Option<String>,
}

/// Adds `root` and every process descending from it to `known`; keeps earlier entries.
pub fn descendants(root: u32, known: &mut HashSet<u32>) {
    platform::descendants(root, known)
}

/// Whether `pid` or one of up to 64 ancestors is in `ancestors`.
pub fn has_ancestor(pid: u32, ancestors: &HashSet<u32>) -> bool {
    platform::has_ancestor(pid, ancestors)
}

pub fn identity(pid: u32) -> Identity {
    platform::identity(pid)
}

/// The argv of a running process. Windows: always `None` in stage 1.
pub fn command_line(pid: u32) -> Option<Vec<String>> {
    #[cfg(target_os = "linux")]
    return platform::command_line(pid);
    #[cfg(windows)]
    return {
        let _ = pid;
        None
    };
}

/// The absolute path `program` runs as (PATH search, Windows also PATHEXT).
pub fn executable_path(program: &str) -> Option<PathBuf> {
    platform::executable_path(program)
}

/// A native executable that names an application, not a shared interpreter or launcher.
pub fn identifies_app(path: &Path) -> bool {
    platform::identifies_app(path)
}

/// Whether two executable paths name the same file. Linux: `a == b`.
/// Windows: equal after stripping `\\?\` (and `\\?\UNC\` → `\\`), ignoring case.
pub fn same_executable(a: &Path, b: &Path) -> bool {
    #[cfg(target_os = "linux")]
    return a == b;
    #[cfg(windows)]
    return super::windows::same_executable(a, b);
}

/// `script` through the platform shell, without a terminal window.
/// Linux: `sh -c <script>`. Windows: `cmd.exe` + raw arg `/D /S /C "<script>"`, CREATE_NO_WINDOW.
pub fn shell_command(script: &str) -> Command {
    #[cfg(target_os = "linux")]
    return {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        command
    };
    #[cfg(windows)]
    return super::windows::shell_command(script);
}

/// Appends "run `script` through the platform shell" to a terminal's command line.
/// Linux: args `["sh", "-c", script]`. Windows: raw arg `cmd.exe /D /S /C "<script>"`.
pub fn append_shell(command: &mut Command, script: &str) {
    #[cfg(target_os = "linux")]
    {
        command.args(["sh", "-c", script]);
    }
    #[cfg(windows)]
    super::windows::append_shell(command, script);
}

/// Stdio for launched programs. Linux: stdin/stdout/stderr = null (as today).
/// Windows: unchanged (inherit). A GUI-subsystem parent has no std handles, so a
/// console program gets the handles of its own new console instead of NUL.
pub fn quiet(command: &mut Command) -> &mut Command {
    #[cfg(target_os = "linux")]
    {
        use std::process::Stdio;
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
    }
    #[cfg(windows)]
    command
}

/// A started program: its PID and a blocking wait for its exit.
pub enum Child {
    Std(std::process::Child),
    #[cfg(windows)]
    Handle(platform::ProcessHandle),
}

impl Child {
    pub fn id(&self) -> u32 {
        match self {
            Self::Std(child) => child.id(),
            #[cfg(windows)]
            Self::Handle(child) => child.id(),
        }
    }

    pub fn wait(&mut self) -> std::io::Result<std::process::ExitStatus> {
        match self {
            Self::Std(child) => child.wait(),
            #[cfg(windows)]
            Self::Handle(child) => child.wait(),
        }
    }
}

/// Starts `command` quietly (see `quiet`). Windows: a console host (`conhost.exe`) starts
/// through `CreateProcessW` without std handles, otherwise it opens no window.
pub fn spawn(command: &mut Command) -> std::io::Result<Child> {
    #[cfg(windows)]
    if super::windows::is_console_host(command.get_program()) {
        return platform::spawn_console(command).map(Child::Handle);
    }
    quiet(command).spawn().map(Child::Std)
}

/// Starts the packaged app `aumid` through the shell's activation manager and returns the process
/// the shell reports (an already running app reports its existing process). Blocking (COM,
/// out-of-process call): worker threads only. Linux: always `ErrorKind::Unsupported`.
#[allow(dead_code)] // W1 only: T4 removes it.
pub fn activate(aumid: &str) -> std::io::Result<Child> {
    #[cfg(windows)]
    return platform::activate(aumid).map(Child::Handle);
    #[cfg(target_os = "linux")]
    return {
        let _ = aumid;
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "packaged apps start only on Windows",
        ))
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    #[cfg(target_os = "linux")]
    #[test]
    fn activate_is_unsupported_on_linux() {
        let error = activate("Vendor.App_abc!App").err().unwrap();
        assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
    }

    #[test]
    fn same_executable_follows_the_platform_rules() {
        assert!(same_executable(
            Path::new("/usr/bin/a"),
            Path::new("/usr/bin/a")
        ));
        assert!(!same_executable(
            Path::new("/usr/bin/a"),
            Path::new("/usr/bin/b")
        ));
        #[cfg(target_os = "linux")]
        assert!(!same_executable(
            Path::new("/usr/bin/a"),
            Path::new("/usr/bin/A")
        ));
        #[cfg(windows)]
        {
            assert!(same_executable(
                Path::new(r"\\?\C:\Apps\Tool.EXE"),
                Path::new(r"c:\apps\tool.exe")
            ));
            assert!(same_executable(
                Path::new(r"\\?\UNC\srv\share\x.exe"),
                Path::new(r"\\SRV\share\X.exe")
            ));
            assert!(!same_executable(
                Path::new(r"C:\Apps\Tool.exe"),
                Path::new(r"C:\Apps\Other.exe")
            ));
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn shell_command_runs_sh_c_and_append_shell_adds_the_same_arguments() {
        let command = shell_command("echo a b");
        assert_eq!(command.get_program(), OsStr::new("sh"));
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            [OsStr::new("-c"), OsStr::new("echo a b")]
        );
        let mut terminal = Command::new("term");
        append_shell(&mut terminal, "echo a b");
        assert_eq!(
            terminal.get_args().collect::<Vec<_>>(),
            [OsStr::new("sh"), OsStr::new("-c"), OsStr::new("echo a b")]
        );
    }

    #[cfg(windows)]
    #[test]
    fn shell_command_passes_the_script_to_cmd_without_msvc_quoting() {
        let command = shell_command(r#""C:\Program Files\x\x.exe" --flag"#);
        assert_eq!(command.get_program(), OsStr::new("cmd.exe"));
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            [OsStr::new(
                r#"/D /S /C ""C:\Program Files\x\x.exe" --flag""#
            )]
        );
        let mut terminal = Command::new("alacritty.exe");
        append_shell(&mut terminal, "echo hi");
        assert_eq!(
            terminal.get_args().collect::<Vec<_>>(),
            [OsStr::new(r#"cmd.exe /D /S /C "echo hi""#)]
        );
    }

    #[cfg(windows)]
    #[test]
    fn shell_command_keeps_inner_quotes_when_run() {
        let output = shell_command(r#"echo "a b""#).output().unwrap();
        assert!(output.status.success());
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), r#""a b""#);
    }

    #[test]
    fn quiet_returns_the_command_it_was_given() {
        let mut command = Command::new("x");
        quiet(&mut command).arg("y");
        assert_eq!(command.get_args().count(), 1);
    }
}
