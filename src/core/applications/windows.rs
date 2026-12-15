//! Windows application discovery from Start menu shortcuts (`.lnk`) and packaged apps (Apps folder).
mod apps_folder;

use super::{Application, InstalledApp, Start};
use crate::core::icons::IconSource;
use crate::os::windows::{
    console::{self, ConsoleDelegation},
    wide, ComGuard,
};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};
use windows::{
    core::{Interface, PCWSTR},
    Win32::{
        Foundation::{HLOCAL, MAX_PATH},
        Storage::FileSystem::WIN32_FIND_DATAW,
        System::{
            Com::{CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER, STGM_READ},
            Environment::ExpandEnvironmentStringsW,
        },
        UI::Shell::{CommandLineToArgvW, IShellLinkW, ShellLink, SLGP_RAWPATH},
    },
};

const NO_TERMINAL: &str =
    "No default terminal is available. Choose a terminal application for this zone.";
const INFO_LEN: usize = 1024;
/// Windows Terminal itself: always hosted by its one process, whatever the setting.
const WINDOWS_TERMINAL: [&str; 2] = ["wt.exe", "windowsterminal.exe"];
/// Shells whose console window Windows 11 hands to the running Windows Terminal.
const DELEGATED_SHELLS: [&str; 3] = ["cmd.exe", "powershell.exe", "pwsh.exe"];
const CONSOLE_HOST_ID: &str = "console-host";
const CONSOLE_HOST_DESCRIPTION: &str = "Classic console window that HerdCtrl can place";

/// Whether a window of `file_name` (lower case) would belong to Windows Terminal. Pure.
fn opens_in_windows_terminal(file_name: &str, delegation: ConsoleDelegation) -> bool {
    WINDOWS_TERMINAL.contains(&file_name)
        || (delegation == ConsoleDelegation::WindowsTerminal
            && DELEGATED_SHELLS.contains(&file_name))
}

/// Start menu shortcuts and packaged apps, sorted. Blocking (file system, COM): workers only.
pub fn discover() -> Vec<InstalledApp> {
    discover_with(true)
}

/// Like `discover`; `packaged == false` skips the Apps folder.
pub fn discover_with(packaged: bool) -> Vec<InstalledApp> {
    let programs = |base: &str| {
        std::env::var_os(base)
            .filter(|value| !value.is_empty())
            .map(|dir| PathBuf::from(dir).join(r"Microsoft\Windows\Start Menu\Programs"))
    };
    // The user's menu comes first and masks the same relative path in the system menu.
    let roots: Vec<PathBuf> = ["APPDATA", "ProgramData"]
        .into_iter()
        .filter_map(programs)
        .collect();
    let delegation = console::console_delegation();
    let mut apps = discover_in(&roots, delegation);
    if packaged {
        apps.extend(apps_folder::discover());
    }
    list_console_host(&mut apps, console_host(std::env::var_os("WINDIR")));
    sort(&mut apps);
    apps
}

/// Sorted by lower-case name, then id.
fn sort(apps: &mut [InstalledApp]) {
    apps.sort_by_cached_key(|a| (a.application.name.to_lowercase(), a.application.id.clone()));
}

/// Shortcuts below `roots` (earlier roots win on the same relative path), sorted like Linux.
fn discover_in(roots: &[PathBuf], delegation: ConsoleDelegation) -> Vec<InstalledApp> {
    let _com = ComGuard::new();
    let mut seen = HashSet::new();
    let mut apps = Vec::new();
    for root in roots {
        let mut links = Vec::new();
        collect_links(root, &mut links);
        links.sort();
        for link in links {
            let Ok(relative) = link.strip_prefix(root) else {
                continue;
            };
            let id = link_id(relative);
            if !seen.insert(id.clone()) {
                continue;
            }
            if let Some(app) = prepare(&link, id, delegation) {
                apps.push(app);
            }
        }
    }
    sort(&mut apps);
    apps
}

fn collect_links(directory: &Path, links: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => collect_links(&path, links),
            Ok(kind) if kind.is_file() && has_extension(&path, "lnk") => links.push(path),
            _ => {}
        }
    }
}

fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension()
        .is_some_and(|found| found.eq_ignore_ascii_case(extension))
}

/// Relative link path in lower case with `/` separators and without `.lnk`.
fn link_id(relative: &Path) -> String {
    let text = relative.to_string_lossy().replace('\\', "/").to_lowercase();
    text.strip_suffix(".lnk").unwrap_or(&text).to_string()
}

struct Shortcut {
    target: String,
    arguments: String,
    directory: String,
    description: String,
}

fn text(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

/// `%VAR%` references expanded; the input unchanged on failure.
fn expand_env(value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }
    let source = wide(value);
    // SAFETY: `source` is NUL-terminated; the size query passes no buffer.
    let needed = unsafe { ExpandEnvironmentStringsW(PCWSTR(source.as_ptr()), None) } as usize;
    if needed == 0 {
        return value.to_string();
    }
    let mut buffer = vec![0u16; needed];
    // SAFETY: `buffer` holds `needed` units, the size the first call reported.
    let written =
        unsafe { ExpandEnvironmentStringsW(PCWSTR(source.as_ptr()), Some(&mut buffer)) } as usize;
    if written == 0 || written > needed {
        return value.to_string();
    }
    text(&buffer)
}

/// Resolves one `.lnk`; needs COM initialised on this thread.
fn resolve(link: &Path) -> Option<Shortcut> {
    // SAFETY: COM is initialised by the caller's `ComGuard`; all buffers outlive the calls.
    unsafe {
        let shell: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let file: IPersistFile = shell.cast().ok()?;
        file.Load(PCWSTR(wide(&link.to_string_lossy()).as_ptr()), STGM_READ)
            .ok()?;
        let mut path = vec![0u16; 2048];
        let mut find = WIN32_FIND_DATAW::default();
        shell
            .GetPath(&mut path, &mut find, SLGP_RAWPATH.0 as u32)
            .ok()?;
        let mut arguments = vec![0u16; 32768];
        let mut directory = vec![0u16; MAX_PATH as usize * 4];
        let mut description = vec![0u16; INFO_LEN];
        let _ = shell.GetArguments(&mut arguments);
        let _ = shell.GetWorkingDirectory(&mut directory);
        let _ = shell.GetDescription(&mut description);
        Some(Shortcut {
            target: expand_env(&text(&path)),
            arguments: expand_env(&text(&arguments)),
            directory: expand_env(&text(&directory)),
            description: text(&description),
        })
    }
}

fn prepare(link: &Path, id: String, delegation: ConsoleDelegation) -> Option<InstalledApp> {
    let name = link.file_stem()?.to_string_lossy().into_owned();
    if name.to_lowercase().contains("uninstall") {
        return None;
    }
    let shortcut = resolve(link)?;
    let target = Path::new(&shortcut.target);
    let file_name = target.file_name()?.to_string_lossy().to_lowercase();
    // Empty targets are MSIX/Store apps; URL shortcuts are `.url` files and never listed.
    if shortcut.target.is_empty()
        || !has_extension(target, "exe")
        || file_name.starts_with("unins")
        || !target.is_file()
    {
        return None;
    }
    let mut argv = vec![shortcut.target.clone()];
    argv.extend(split_command_line(&shortcut.arguments));
    let is_terminal = TERMINALS.contains(&file_name.as_str());
    Some(InstalledApp {
        application: Application { id, name },
        description: shortcut.description,
        argv,
        directory: (!shortcut.directory.is_empty()).then(|| PathBuf::from(&shortcut.directory)),
        desktop_file: link.to_path_buf(),
        is_terminal,
        terminal_exec: is_terminal
            .then(|| known_exec_arg(&shortcut.target))
            .flatten(),
        new_window_argv: None,
        start: Start::Spawn,
        icon: Some(IconSource::Shell(link.to_string_lossy().into_owned())),
        opens_in_windows_terminal: opens_in_windows_terminal(&file_name, delegation),
    })
}

/// Splits `text` by the Windows rules (`CommandLineToArgvW`).
fn split_command_line(text: &str) -> Vec<String> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    // The first token follows program-name rules (no `\"` escapes); a dummy keeps them off the real ones.
    let line = wide(&format!("x {text}"));
    let mut count = 0;
    // SAFETY: `line` is NUL-terminated; the returned block is freed with `LocalFree` below.
    let list = unsafe { CommandLineToArgvW(PCWSTR(line.as_ptr()), &mut count) };
    if list.is_null() {
        return Vec::new();
    }
    // SAFETY: `list` points to `count` valid PWSTR entries until it is freed.
    let args = unsafe { std::slice::from_raw_parts(list, count.max(0) as usize) }
        .iter()
        .skip(1)
        .map(|arg| unsafe { arg.to_string() }.unwrap_or_default())
        .collect();
    // SAFETY: the block came from `CommandLineToArgvW`, which documents `LocalFree`.
    unsafe {
        windows::Win32::Foundation::LocalFree(HLOCAL(list as _));
    }
    args
}

/// Executable names (lower case) treated as terminal emulators or shells.
const TERMINALS: [&str; 8] = [
    "wt.exe",
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "alacritty.exe",
    "wezterm-gui.exe",
    "mintty.exe",
    "conemu64.exe",
];

/// Arguments that make a terminal run a command line, keyed by executable name.
fn known_exec_arg(program: &str) -> Option<Vec<String>> {
    let name = Path::new(program).file_name()?.to_str()?.to_lowercase();
    let args: &[&str] = match name.as_str() {
        "wt.exe" => &["-w", "new"],
        "cmd.exe" => &["/C"],
        "powershell.exe" | "pwsh.exe" => &["-NoLogo", "-Command"],
        "alacritty.exe" | "mintty.exe" => &["-e"],
        // `--always-new-process`: a running WezTerm GUI would otherwise own the new window.
        "wezterm-gui.exe" => &["start", "--always-new-process", "--"],
        "conemu64.exe" => &["-nosingle", "-run"],
        _ => return None,
    };
    Some(args.iter().map(|arg| arg.to_string()).collect())
}

/// Terminal emulators found in the Start menu. Shells (`cmd`, PowerShell) are not preferred, and
/// neither is `wt.exe`: it opens windows in an already running Windows Terminal that is not a
/// descendant of the launcher, so such a window can be neither matched by PID nor placed.
fn choose_terminal(apps: &[InstalledApp]) -> Option<&InstalledApp> {
    const PREFERRED: [&str; 4] = [
        "alacritty.exe",
        "wezterm-gui.exe",
        "mintty.exe",
        "conemu64.exe",
    ];
    PREFERRED.iter().find_map(|wanted| {
        apps.iter().find(|app| {
            app.is_terminal
                && app.terminal_exec.is_some()
                && app.argv.first().is_some_and(|program| {
                    Path::new(program)
                        .file_name()
                        .is_some_and(|name| name.eq_ignore_ascii_case(wanted))
                })
        })
    })
}

fn synthetic(
    id: &str,
    name: &str,
    program: PathBuf,
    exec: &[&str],
    opens_in_windows_terminal: bool,
) -> InstalledApp {
    InstalledApp {
        application: Application {
            id: id.into(),
            name: name.into(),
        },
        description: String::new(),
        argv: vec![program.to_string_lossy().into_owned()],
        directory: None,
        desktop_file: PathBuf::new(),
        is_terminal: true,
        terminal_exec: Some(exec.iter().map(|arg| arg.to_string()).collect()),
        new_window_argv: None,
        start: Start::Spawn,
        icon: None,
        opens_in_windows_terminal,
    }
}

/// The listed Console Host: `conhost.exe` without arguments (R6), its shell icon.
fn console_host_app(conhost: PathBuf) -> InstalledApp {
    let icon = Some(IconSource::Shell(conhost.to_string_lossy().into_owned()));
    InstalledApp {
        description: CONSOLE_HOST_DESCRIPTION.into(),
        icon,
        ..synthetic(CONSOLE_HOST_ID, "Console Host", conhost, &[], false)
    }
}

/// Appends Console Host unless `conhost` is `None` or an entry already has its id.
fn list_console_host(apps: &mut Vec<InstalledApp>, conhost: Option<PathBuf>) {
    if let Some(conhost) = conhost {
        if !apps.iter().any(|app| app.application.id == CONSOLE_HOST_ID) {
            apps.push(console_host_app(conhost));
        }
    }
}

/// The last resort: `%ComSpec%` with `/C`, flagged like a shortcut to the same program.
fn command_prompt(comspec: PathBuf, delegation: ConsoleDelegation) -> InstalledApp {
    let file_name = comspec
        .file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    synthetic(
        "command-prompt",
        "Command Prompt",
        comspec,
        &["/C"],
        opens_in_windows_terminal(&file_name, delegation),
    )
}

/// `conhost.exe` below `windir`, if present. It takes the command line directly and opens a
/// `ConsoleWindowClass` window whose console client is a descendant of the launcher.
fn console_host(windir: Option<std::ffi::OsString>) -> Option<PathBuf> {
    windir
        .filter(|dir| !dir.is_empty())
        .map(|dir| PathBuf::from(dir).join(r"System32\conhost.exe"))
        .filter(|path| path.is_file())
}

pub fn default_terminal(apps: &[InstalledApp]) -> Result<InstalledApp, String> {
    if let Some(app) = choose_terminal(apps) {
        return Ok(app.clone());
    }
    if let Some(conhost) = console_host(std::env::var_os("WINDIR")) {
        return Ok(console_host_app(conhost));
    }
    let comspec = std::env::var_os("ComSpec")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows\System32\cmd.exe"));
    if comspec.as_os_str().is_empty() {
        return Err(NO_TERMINAL.into());
    }
    Ok(command_prompt(comspec, console::console_delegation()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    struct Dir(PathBuf);
    impl Dir {
        fn new(tag: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("herdctrl-apps-{tag}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Writes a `.lnk` via COM (the caller holds a `ComGuard`).
    fn make_link(path: &Path, target: &str, args: &str, dir: &str, description: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        // SAFETY: COM is initialised by the test; the wide buffers outlive each call.
        unsafe {
            let shell: IShellLinkW =
                CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            if !target.is_empty() {
                shell.SetPath(PCWSTR(wide(target).as_ptr())).unwrap();
            }
            shell.SetArguments(PCWSTR(wide(args).as_ptr())).unwrap();
            shell
                .SetWorkingDirectory(PCWSTR(wide(dir).as_ptr()))
                .unwrap();
            shell
                .SetDescription(PCWSTR(wide(description).as_ptr()))
                .unwrap();
            let file: IPersistFile = shell.cast().unwrap();
            file.Save(PCWSTR(wide(&path.to_string_lossy()).as_ptr()), true)
                .unwrap();
        }
    }

    fn exe() -> String {
        std::env::current_exe()
            .unwrap()
            .to_string_lossy()
            .into_owned()
    }

    #[test]
    fn split_command_line_follows_windows_rules() {
        assert_eq!(split_command_line(r#""a b" c"#), ["a b", "c"]);
        assert_eq!(split_command_line(r#"a\"b c"#), ["a\"b", "c"]);
        assert_eq!(split_command_line(r#""q\"x" y"#), ["q\"x", "y"]);
        assert!(split_command_line("  ").is_empty());
    }

    #[test]
    fn known_terminals_get_program_arguments() {
        assert_eq!(
            known_exec_arg(r"C:\x\WT.exe"),
            Some(vec!["-w".into(), "new".into()])
        );
        assert_eq!(known_exec_arg("cmd.exe"), Some(vec!["/C".into()]));
        assert_eq!(
            known_exec_arg("wezterm-gui.exe"),
            Some(vec![
                "start".into(),
                "--always-new-process".into(),
                "--".into()
            ])
        );
        assert_eq!(
            known_exec_arg("ConEmu64.exe"),
            Some(vec!["-nosingle".into(), "-run".into()])
        );
        assert_eq!(known_exec_arg("notepad.exe"), None);
    }

    #[test]
    fn links_are_read_filtered_and_masked_by_the_user_entry() {
        let _com = ComGuard::new();
        let user = Dir::new("user");
        let system = Dir::new("system");
        let me = exe();
        let work = std::env::temp_dir().to_string_lossy().into_owned();
        make_link(
            &user.0.join("Tools").join("Demo.lnk"),
            &me,
            r#""a b" c"#,
            &work,
            "User demo",
        );
        make_link(
            &system.0.join("Tools").join("Demo.lnk"),
            &me,
            "",
            "",
            "System",
        );
        make_link(&system.0.join("Other.lnk"), &me, "", "", "");
        // Filtered: uninstaller target, uninstall name, no target, not an .exe.
        let unins = system.0.join("unins000.exe");
        fs::write(&unins, b"x").unwrap();
        make_link(
            &system.0.join("Remove.lnk"),
            &unins.to_string_lossy(),
            "",
            "",
            "",
        );
        make_link(&system.0.join("Uninstall Demo.lnk"), &me, "", "", "");
        make_link(&system.0.join("Store.lnk"), "", "", "", "");
        let doc = system.0.join("readme.txt");
        fs::write(&doc, b"x").unwrap();
        make_link(
            &system.0.join("Doc.lnk"),
            &doc.to_string_lossy(),
            "",
            "",
            "",
        );
        fs::write(
            system.0.join("Site.url"),
            "[InternetShortcut]\nURL=https://x\n",
        )
        .unwrap();

        let apps = discover_in(
            &[user.0.clone(), system.0.clone()],
            ConsoleDelegation::ConsoleHost,
        );
        let ids: Vec<_> = apps.iter().map(|a| a.application.id.as_str()).collect();
        assert_eq!(ids, ["tools/demo", "other"]);
        let demo = &apps[0];
        assert_eq!(demo.application.name, "Demo");
        assert_eq!(demo.description, "User demo");
        assert_eq!(demo.argv, [me.as_str(), "a b", "c"]);
        assert_eq!(demo.directory, Some(PathBuf::from(&work)));
        assert_eq!(demo.desktop_file, user.0.join("Tools").join("Demo.lnk"));
        assert!(!demo.is_terminal && demo.new_window_argv.is_none());
        assert_eq!(apps[1].directory, None);
    }

    #[test]
    fn shells_are_terminals_and_default_terminal_always_answers() {
        let _com = ComGuard::new();
        let dir = Dir::new("term");
        let cmd = std::env::var("ComSpec").unwrap_or(r"C:\Windows\System32\cmd.exe".into());
        make_link(&dir.0.join("Command Prompt.lnk"), &cmd, "", "", "");
        let apps = discover_in(std::slice::from_ref(&dir.0), ConsoleDelegation::ConsoleHost);
        assert_eq!(apps.len(), 1);
        assert!(apps[0].is_terminal && !apps[0].opens_in_windows_terminal);
        assert_eq!(apps[0].terminal_exec, Some(vec!["/C".into()]));
        assert!(choose_terminal(&apps).is_none());
        let terminal = default_terminal(&apps).unwrap();
        assert!(terminal.is_terminal && terminal.terminal_exec.is_some());
        assert_eq!(terminal.application.id, "console-host");
        assert_eq!(terminal.terminal_exec, Some(vec![]));
        assert!(!terminal.opens_in_windows_terminal);
        assert!(terminal.argv[0].to_lowercase().ends_with("conhost.exe"));
    }

    /// A Start menu holding fake terminals with the given executable names.
    fn menu_with(
        tag: &str,
        names: &[&str],
        delegation: ConsoleDelegation,
    ) -> (Dir, Vec<InstalledApp>) {
        let dir = Dir::new(tag);
        for name in names {
            let exe = dir.0.join("bin").join(name);
            fs::create_dir_all(exe.parent().unwrap()).unwrap();
            fs::write(&exe, b"x").unwrap();
            make_link(
                &dir.0.join(format!("{name}.lnk")),
                &exe.to_string_lossy(),
                "",
                "",
                "",
            );
        }
        let apps = discover_in(std::slice::from_ref(&dir.0), delegation);
        (dir, apps)
    }

    #[test]
    fn an_emulator_in_the_start_menu_beats_windows_terminal() {
        let _com = ComGuard::new();
        let (_dir, apps) = menu_with(
            "emulator",
            &["wt.exe", "alacritty.exe"],
            ConsoleDelegation::ConsoleHost,
        );
        assert_eq!(apps.len(), 2);
        let terminal = default_terminal(&apps).unwrap();
        assert!(terminal.argv[0].ends_with("alacritty.exe"));
        assert_eq!(terminal.terminal_exec, Some(vec!["-e".into()]));
    }

    #[test]
    fn windows_terminal_alone_is_not_the_default() {
        let _com = ComGuard::new();
        let (_dir, apps) = menu_with("wtonly", &["wt.exe"], ConsoleDelegation::ConsoleHost);
        assert!(apps[0].is_terminal && choose_terminal(&apps).is_none());
        assert_eq!(
            default_terminal(&apps).unwrap().application.id,
            "console-host"
        );
    }

    #[test]
    fn console_host_needs_the_file_and_falls_back_to_cmd() {
        assert!(console_host(None).is_none());
        assert!(console_host(Some(std::ffi::OsString::new())).is_none());
        let missing = Dir::new("nowindir");
        assert!(console_host(Some(missing.0.clone().into_os_string())).is_none());
        let found = Dir::new("windir");
        fs::create_dir_all(found.0.join("System32")).unwrap();
        fs::write(found.0.join(r"System32\conhost.exe"), b"x").unwrap();
        assert!(console_host(Some(found.0.clone().into_os_string())).is_some());
    }

    #[test]
    fn console_host_gets_the_shell_line_directly() {
        let conhost = synthetic(
            "console-host",
            "Console Host",
            PathBuf::from("conhost.exe"),
            &[],
            false,
        );
        let command = conhost.terminal_command("echo a;b").unwrap();
        let args: Vec<_> = command.get_args().map(|a| a.to_string_lossy()).collect();
        assert_eq!(args, [r#"cmd.exe /D /S /C "echo a;b""#]);
        assert_eq!(conhost.icon, None);
    }

    #[test]
    fn links_carry_their_shell_icon() {
        let _lock = crate::os::windows::icons::SHELL_TEST
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _com = ComGuard::new();
        let dir = Dir::new("icon");
        let link = dir.0.join("Demo.lnk");
        make_link(&link, &exe(), "", "", "");
        let apps = discover_in(std::slice::from_ref(&dir.0), ConsoleDelegation::ConsoleHost);
        let path = link.to_string_lossy().into_owned();
        assert_eq!(apps[0].icon, Some(IconSource::Shell(path.clone())));
        let icon = crate::os::windows::icons::shell_icon(&path, 48).unwrap();
        assert!((1..=256).contains(&icon.width()) && (1..=256).contains(&icon.height()));
        assert!(icon.rgba().as_chunks::<4>().0.iter().any(|p| p[3] > 0));
    }

    #[test]
    fn opens_in_windows_terminal_depends_on_program_and_setting() {
        use ConsoleDelegation::{ConsoleHost, WindowsTerminal};
        let table = [
            ("wt.exe", true, true),
            ("windowsterminal.exe", true, true),
            ("cmd.exe", false, true),
            ("powershell.exe", false, true),
            ("pwsh.exe", false, true),
            ("alacritty.exe", false, false),
            ("conhost.exe", false, false),
            ("notepad.exe", false, false),
        ];
        for (name, with_host, with_terminal) in table {
            assert_eq!(
                opens_in_windows_terminal(name, ConsoleHost),
                with_host,
                "{name}"
            );
            assert_eq!(
                opens_in_windows_terminal(name, WindowsTerminal),
                with_terminal,
                "{name}"
            );
        }
    }

    #[test]
    fn delegated_shells_are_flagged_in_the_start_menu() {
        let _com = ComGuard::new();
        let names = ["cmd.exe", "alacritty.exe", "wt.exe"];
        let flagged = |delegation| {
            let (_dir, apps) = menu_with("delegated", &names, delegation);
            let mut flagged: Vec<String> = apps
                .iter()
                .filter(|app| app.opens_in_windows_terminal)
                .map(|app| {
                    Path::new(&app.argv[0])
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .into_owned()
                })
                .collect();
            flagged.sort();
            flagged
        };
        assert_eq!(
            flagged(ConsoleDelegation::WindowsTerminal),
            ["cmd.exe", "wt.exe"]
        );
        assert_eq!(flagged(ConsoleDelegation::ConsoleHost), ["wt.exe"]);
    }

    #[test]
    fn console_host_is_listed_once() {
        let path = r"C:\Windows\System32\conhost.exe";
        let mut apps = Vec::new();
        list_console_host(&mut apps, None);
        assert!(apps.is_empty());
        list_console_host(&mut apps, Some(PathBuf::from(path)));
        assert_eq!(apps.len(), 1);
        let host = &apps[0];
        assert_eq!(host.application.id, "console-host");
        assert_eq!(host.application.name, "Console Host");
        assert_eq!(
            host.description,
            "Classic console window that HerdCtrl can place"
        );
        assert!(host.is_terminal);
        assert_eq!(host.terminal_exec, Some(vec![]));
        assert_eq!(host.argv, [path]);
        assert_eq!(host.icon, Some(IconSource::Shell(path.into())));
        assert!(!host.opens_in_windows_terminal);
        list_console_host(&mut apps, Some(PathBuf::from(path)));
        assert_eq!(apps.len(), 1);
    }

    #[test]
    fn command_prompt_is_flagged_only_when_delegated() {
        let cmd = || PathBuf::from(r"C:\Windows\System32\cmd.exe");
        let delegated = command_prompt(cmd(), ConsoleDelegation::WindowsTerminal);
        assert!(delegated.opens_in_windows_terminal);
        assert_eq!(delegated.application.id, "command-prompt");
        assert_eq!(delegated.terminal_exec, Some(vec!["/C".into()]));
        let classic = command_prompt(cmd(), ConsoleDelegation::ConsoleHost);
        assert!(!classic.opens_in_windows_terminal);
    }

    #[test]
    #[ignore = "reads the real Start menu"]
    fn windows_real_start_menu_is_readable() {
        println!("{} Start menu applications", discover().len());
    }
}
