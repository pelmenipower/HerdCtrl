//! Windows 11's default-terminal setting: who draws a new console window.
use super::registry;
use windows::Win32::{Foundation::NTSTATUS, System::SystemInformation::OSVERSIONINFOW};

#[link(name = "ntdll", kind = "raw-dylib")]
extern "system" {
    /// The real OS version. `GetVersionExW` reports 6.2.9200 without a compatibility manifest.
    fn RtlGetVersion(info: *mut OSVERSIONINFOW) -> NTSTATUS;
}

/// Who draws a new console window: Windows 11's default-terminal setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsoleDelegation {
    /// A console program gets its own `conhost.exe` window (Windows 10, or Windows 11 set to
    /// Windows Console Host). HerdCtrl can match and place it.
    ConsoleHost,
    /// Windows 11 hands the window to the running Windows Terminal ("Let Windows decide" or
    /// Windows Terminal chosen). Not a descendant of the launcher: neither matched nor placed.
    WindowsTerminal,
}

/// `DelegationConsole` value of "Windows Console Host".
const CONSOLE_HOST_CLSID: &str = "{B23D10C0-E52E-411E-9D5B-C09FDF709C7D}";
/// Below HKCU. `%%Startup` is the literal key name; never pass it through `format!`.
const STARTUP_KEY: &str = r"Console\%%Startup";
const FIRST_WINDOWS_11_BUILD: u32 = 22000;

/// Reads `HKCU\Console\%%Startup\DelegationConsole` and the OS build. Blocking (registry, one
/// ntdll call): worker threads only.
pub fn console_delegation() -> ConsoleDelegation {
    let value = registry::read_string(STARTUP_KEY, "DelegationConsole")
        .ok()
        .flatten();
    classify(value.as_deref(), is_windows_11())
}

/// Pure: Windows 10 never delegates; on Windows 11 only the console-host CLSID keeps conhost.
/// A missing value, a read error and the zero GUID all mean "Let Windows decide", which is
/// Windows Terminal.
fn classify(delegation_console: Option<&str>, windows_11: bool) -> ConsoleDelegation {
    match delegation_console {
        _ if !windows_11 => ConsoleDelegation::ConsoleHost,
        Some(clsid) if clsid.trim().eq_ignore_ascii_case(CONSOLE_HOST_CLSID) => {
            ConsoleDelegation::ConsoleHost
        }
        _ => ConsoleDelegation::WindowsTerminal,
    }
}

/// The OS build number, `None` if `RtlGetVersion` fails.
fn windows_build() -> Option<u32> {
    let mut info = OSVERSIONINFOW {
        dwOSVersionInfoSize: std::mem::size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is a valid, writable OSVERSIONINFOW with its size set, as the API requires.
    let status = unsafe { RtlGetVersion(&mut info) };
    status.is_ok().then_some(info.dwBuildNumber)
}

/// Pure: build 22000 and later is Windows 11. An unknown build counts as Windows 11, so the
/// hint errs on the side of warning and the launcher on the side of starting nothing.
fn is_windows_11_build(build: Option<u32>) -> bool {
    build.is_none_or(|build| build >= FIRST_WINDOWS_11_BUILD)
}

fn is_windows_11() -> bool {
    is_windows_11_build(windows_build())
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOWS_TERMINAL_CLSID: &str = "{2EACA947-7F5F-4CFA-BA87-8F7FBEEFBE69}";
    const ZERO_GUID: &str = "{00000000-0000-0000-0000-000000000000}";

    #[test]
    fn classify_follows_the_delegation_setting() {
        use ConsoleDelegation::{ConsoleHost, WindowsTerminal};
        let table: [(Option<&str>, bool, ConsoleDelegation); 12] = [
            (None, false, ConsoleHost),
            (Some(CONSOLE_HOST_CLSID), false, ConsoleHost),
            (Some(WINDOWS_TERMINAL_CLSID), false, ConsoleHost),
            (None, true, WindowsTerminal),
            (Some(""), true, WindowsTerminal),
            (Some(ZERO_GUID), true, WindowsTerminal),
            (Some(WINDOWS_TERMINAL_CLSID), true, WindowsTerminal),
            (Some(CONSOLE_HOST_CLSID), true, ConsoleHost),
            (
                Some("{b23d10c0-e52e-411e-9d5b-c09fdf709c7d}"),
                true,
                ConsoleHost,
            ),
            (
                Some("  {B23D10C0-E52E-411E-9D5B-C09FDF709C7D}\n"),
                true,
                ConsoleHost,
            ),
            (Some("garbage"), true, WindowsTerminal),
            (Some(""), false, ConsoleHost),
        ];
        for (value, windows_11, expected) in table {
            assert_eq!(
                classify(value, windows_11),
                expected,
                "{value:?} {windows_11}"
            );
        }
    }

    #[test]
    fn windows_11_starts_at_build_22000() {
        let table = [
            (None, true),
            (Some(19045), false),
            (Some(21999), false),
            (Some(22000), true),
            (Some(26100), true),
        ];
        for (build, expected) in table {
            assert_eq!(is_windows_11_build(build), expected, "{build:?}");
        }
    }

    #[test]
    fn the_os_build_is_readable() {
        assert!(windows_build().is_some_and(|build| build > 0));
    }

    #[test]
    fn the_startup_key_keeps_its_literal_percent_signs() {
        assert_eq!(STARTUP_KEY, "Console\\%%Startup");
    }
}
