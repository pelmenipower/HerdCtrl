//! Win32 side of the OS facade. Window and monitor control live in the submodules.
use std::{
    ffi::OsStr,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
};
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::{GENERIC_READ, GENERIC_WRITE},
        Storage::FileSystem::{
            CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
        },
        System::{
            Com::{
                CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
            },
            Console::{
                AttachConsole, GetStdHandle, SetStdHandle, ATTACH_PARENT_PROCESS, STD_ERROR_HANDLE,
                STD_HANDLE, STD_OUTPUT_HANDLE,
            },
        },
        UI::{
            HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2},
            Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LWIN, VK_RWIN},
            Shell::ShellExecuteW,
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
};

pub mod console;
pub mod desktop;
pub mod icons;
pub mod monitors;
pub mod process;
pub mod registry;
#[cfg(test)]
mod tests;

/// `CREATE_NO_WINDOW`: no console window for a console child of a GUI process.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Per-monitor DPI awareness v2 for this process. Errors are ignored (already set, e.g. by winit).
pub fn enable_dpi_awareness() {
    // SAFETY: plain process-wide setting without pointers.
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

/// Whether the process has a usable handle for `which`.
fn has_std_handle(which: STD_HANDLE) -> bool {
    // SAFETY: GetStdHandle only reads the process parameters.
    unsafe { GetStdHandle(which) }.is_ok_and(|handle| !handle.is_invalid() && !handle.0.is_null())
}

/// Attaches to the parent's console when stdout has no handle, so `--version`, `--help`
/// and usage errors are readable in a terminal. Never replaces a redirected handle.
pub fn attach_parent_console() {
    if has_std_handle(STD_OUTPUT_HANDLE) {
        return;
    }
    // SAFETY: no pointers; a failure (no parent console) is ignored.
    if unsafe { AttachConsole(ATTACH_PARENT_PROCESS) }.is_err() {
        return;
    }
    // Attaching does not always fill the standard handles of a GUI process; point the
    // missing ones at the console. The handles stay open for the life of the process.
    for which in [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
        if has_std_handle(which) {
            continue;
        }
        // SAFETY: a valid NUL-terminated name; no security attributes or template file.
        let console = unsafe {
            CreateFileW(
                w!("CONOUT$"),
                GENERIC_READ.0 | GENERIC_WRITE.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                None,
            )
        };
        if let Ok(console) = console {
            // SAFETY: `console` is a valid handle that this process keeps.
            let _ = unsafe { SetStdHandle(which, console) };
        }
    }
}

/// Keeps COM initialised on the current thread; never create one on the UI thread.
pub(crate) struct ComGuard(bool);

impl ComGuard {
    pub(crate) fn new() -> Self {
        // SAFETY: balanced by `CoUninitialize` in `Drop` when the call succeeded.
        let result =
            unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
        Self(result.is_ok())
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: pairs the successful `CoInitializeEx` of `new` on this thread.
            unsafe { CoUninitialize() };
        }
    }
}

/// Opens `url` in the default browser via `ShellExecuteW` on a new thread (COM per rule 6).
/// Returns at once; a failure is printed to stderr.
pub fn open_url(url: &str) {
    let url = url.to_string();
    std::thread::spawn(move || {
        let _com = ComGuard::new();
        let target = wide(&url);
        // SAFETY: `target` is NUL-terminated and outlives the call.
        let result = unsafe {
            ShellExecuteW(
                None,
                w!("open"),
                PCWSTR(target.as_ptr()),
                None,
                None,
                SW_SHOWNORMAL,
            )
        };
        // ShellExecuteW reports success with a value above 32.
        if result.0 as usize <= 32 {
            eprintln!(
                "HerdCtrl: cannot open {url} (ShellExecute error {})",
                result.0 as usize
            );
        }
    });
}

/// `GetAsyncKeyState(VK_LWIN) | GetAsyncKeyState(VK_RWIN)`, high bit.
pub fn super_held() -> bool {
    // SAFETY: reads the asynchronous key state; no pointers.
    unsafe { (GetAsyncKeyState(i32::from(VK_LWIN.0)) | GetAsyncKeyState(i32::from(VK_RWIN.0))) < 0 }
}

/// NUL-terminated UTF-16.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// `\\?\C:\x` → `C:\x`, `\\?\UNC\s\x` → `\\s\x`, anything else unchanged.
pub fn strip_verbatim(path: &Path) -> PathBuf {
    let Some(text) = path.to_str() else {
        return path.to_path_buf();
    };
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{rest}"))
    } else if let Some(rest) = text.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        path.to_path_buf()
    }
}

/// Equal after stripping verbatim prefixes, ignoring case.
pub fn same_executable(a: &Path, b: &Path) -> bool {
    let key = |path: &Path| strip_verbatim(path).to_string_lossy().to_lowercase();
    key(a) == key(b)
}

/// `cmd.exe /D /S /C "<script>"`: `/S` removes exactly the outer quotes, `/D` skips AutoRun.
fn cmd_arguments(script: &str) -> String {
    format!(r#"/D /S /C "{script}""#)
}

/// `script` through `cmd.exe`, without a console window. The script is passed raw because
/// Rust's MSVC-style quoting (`\"`) is not understood by `cmd.exe`.
pub fn shell_command(script: &str) -> Command {
    let mut command = Command::new("cmd.exe");
    command
        .raw_arg(cmd_arguments(script))
        .creation_flags(CREATE_NO_WINDOW);
    command
}

/// Appends "run `script` through `cmd.exe`" to a terminal's command line.
/// Windows Terminal (`wt.exe`) splits its command line at `;`, so it is escaped there.
pub fn append_shell(command: &mut Command, script: &str) {
    let script = if file_name_is(command.get_program(), "wt.exe") {
        script.replace(';', r"\;")
    } else {
        script.to_string()
    };
    command.raw_arg(format!("cmd.exe {}", cmd_arguments(&script)));
}

fn file_name_is(program: &OsStr, name: &str) -> bool {
    Path::new(program)
        .file_name()
        .is_some_and(|file| file.eq_ignore_ascii_case(name))
}

/// Whether `program` is the console host (`conhost.exe`), which must not get std handles.
pub fn is_console_host(program: &OsStr) -> bool {
    file_name_is(program, "conhost.exe")
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn wide_is_nul_terminated_utf16() {
        assert_eq!(wide("a\u{e9}"), [97, 233, 0]);
        assert_eq!(wide(""), [0]);
    }

    #[test]
    fn strip_verbatim_handles_drive_unc_and_plain_paths() {
        let strip = |text: &str| strip_verbatim(Path::new(text));
        assert_eq!(strip(r"\\?\C:\x"), Path::new(r"C:\x"));
        assert_eq!(strip(r"\\?\UNC\s\x"), Path::new(r"\\s\x"));
        assert_eq!(strip(r"C:\x"), Path::new(r"C:\x"));
        assert_eq!(strip(r"\\s\x"), Path::new(r"\\s\x"));
    }

    #[test]
    fn console_host_is_recognised_by_file_name() {
        assert!(is_console_host(OsStr::new(
            r"C:\Windows\System32\ConHost.EXE"
        )));
        assert!(is_console_host(OsStr::new("conhost.exe")));
        assert!(!is_console_host(OsStr::new("wt.exe")));
        assert!(!is_console_host(OsStr::new(r"C:\conhost.exe\x.exe")));
    }

    #[test]
    fn append_shell_escapes_semicolons_for_windows_terminal_only() {
        let args = |program: &str| {
            let mut command = Command::new(program);
            append_shell(&mut command, "a ; b");
            command
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(args(r"C:\x\WT.EXE"), [r#"cmd.exe /D /S /C "a \; b""#]);
        assert_eq!(args("conhost.exe"), [r#"cmd.exe /D /S /C "a ; b""#]);
    }

    #[test]
    fn cmd_arguments_wrap_the_script_in_one_pair_of_quotes() {
        assert_eq!(cmd_arguments(r#""a b" c"#), r#"/D /S /C ""a b" c""#);
    }
}
