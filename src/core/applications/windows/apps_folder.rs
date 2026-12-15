//! Packaged (MSIX and Microsoft Store) apps from `shell:AppsFolder`.
use super::super::{Application, InstalledApp, Start};
use crate::core::icons::IconSource;
use crate::os::windows::{process::is_aumid, ComGuard};
use std::{collections::HashSet, path::PathBuf};
use windows::{
    core::{Interface, GUID, PWSTR},
    Win32::{
        Foundation::HANDLE,
        System::Com::CoTaskMemFree,
        UI::Shell::{
            BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, IShellItem2,
            PropertiesSystem::PROPERTYKEY, SHGetKnownFolderItem, KF_FLAG_DEFAULT,
            SIGDN_NORMALDISPLAY,
        },
    },
};

/// `System.AppUserModel.ID` (propkey.h).
const PKEY_APP_USER_MODEL_ID: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
    pid: 5,
};
/// `System.AppUserModel.PackageFullName`; not in the SDK headers, value from `PSGetPropertyKeyFromName`.
const PKEY_APP_USER_MODEL_PACKAGE_FULL_NAME: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
    pid: 21,
};

/// Packaged apps only; everything else comes from the Start menu. Empty when COM fails.
/// Blocking (COM): worker threads only.
pub(super) fn discover() -> Vec<InstalledApp> {
    let _com = ComGuard::new();
    let mut apps = Vec::new();
    let _ = enumerate(&mut apps);
    apps
}

/// Appends what it finds; stops at the first COM error and keeps what was collected.
fn enumerate(apps: &mut Vec<InstalledApp>) -> windows::core::Result<()> {
    // SAFETY: COM is initialised by the caller's `ComGuard`; every shell-allocated string goes
    // through `take`, and the batch buffer outlives each `Next` call.
    unsafe {
        let folder: IShellItem =
            SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, HANDLE::default())?;
        let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        let mut seen = HashSet::new();
        loop {
            let mut batch: [Option<IShellItem>; 16] = Default::default();
            let mut fetched = 0u32;
            let result = items.Next(&mut batch, Some(&mut fetched as *mut u32));
            if result.is_err() || fetched == 0 {
                return result;
            }
            for item in batch
                .iter_mut()
                .take(fetched as usize)
                .filter_map(Option::take)
            {
                let Ok(item2) = item.cast::<IShellItem2>() else {
                    continue;
                };
                let string = |key: &PROPERTYKEY| {
                    item2
                        .GetString(key)
                        .map(|text| take(text))
                        .unwrap_or_default()
                };
                let package = string(&PKEY_APP_USER_MODEL_PACKAGE_FULL_NAME);
                let aumid = string(&PKEY_APP_USER_MODEL_ID);
                if !packaged(&aumid, &package) {
                    continue;
                }
                let name = item
                    .GetDisplayName(SIGDN_NORMALDISPLAY)
                    .map(|text| take(text))
                    .unwrap_or_default();
                if name.is_empty() || !seen.insert(aumid.clone()) {
                    continue;
                }
                apps.push(app(aumid, name));
            }
        }
    }
}

/// Whether an Apps folder entry is a packaged app: it has a package and a plain AUMID.
fn packaged(aumid: &str, package_full_name: &str) -> bool {
    !package_full_name.is_empty() && is_aumid(aumid) && !hosts_foreign_windows(aumid)
}

/// Windows Terminal packages: one Windows Terminal process hosts every console window on
/// Windows 11, so its windows cannot be matched to a zone safely.
fn hosts_foreign_windows(aumid: &str) -> bool {
    let family = aumid.split('!').next().unwrap_or_default();
    [
        "Microsoft.WindowsTerminal_8wekyb3d8bbwe",
        "Microsoft.WindowsTerminalPreview_8wekyb3d8bbwe",
        "Microsoft.WindowsTerminalCanary_8wekyb3d8bbwe",
    ]
    .iter()
    .any(|terminal| family.eq_ignore_ascii_case(terminal))
}

/// The picker entry of a packaged app.
fn app(aumid: String, name: String) -> InstalledApp {
    let icon = Some(IconSource::Shell(format!(r"shell:AppsFolder\{aumid}")));
    InstalledApp {
        application: Application {
            id: aumid.clone(),
            name,
        },
        description: String::new(),
        argv: Vec::new(),
        directory: None,
        desktop_file: PathBuf::new(),
        is_terminal: false,
        terminal_exec: None,
        new_window_argv: None,
        start: Start::Activate(aumid),
        icon,
        opens_in_windows_terminal: false,
    }
}

/// The text of a shell-allocated string, which is freed.
///
/// # Safety
/// `text` is a valid string allocated with `CoTaskMemAlloc` and not used afterwards.
unsafe fn take(text: PWSTR) -> String {
    let value = text.to_string().unwrap_or_default();
    CoTaskMemFree(Some(text.0 as *const _));
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn packaged_needs_a_package_and_a_plain_aumid() {
        let notepad = "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App";
        assert!(packaged(
            notepad,
            "Microsoft.WindowsNotepad_11.2410.21.0_x64__8wekyb3d8bbwe"
        ));
        assert!(!packaged("Microsoft.VisualStudioCode", "x"));
        assert!(!packaged(notepad, ""));
        assert!(!packaged(
            r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\cmd.exe",
            ""
        ));
        assert!(!packaged("", "p"));
    }

    #[test]
    fn windows_terminal_packages_are_not_listed() {
        for aumid in [
            "Microsoft.WindowsTerminal_8wekyb3d8bbwe!App",
            "Microsoft.WindowsTerminalPreview_8wekyb3d8bbwe!App",
            "Microsoft.WindowsTerminalCanary_8wekyb3d8bbwe!App",
        ] {
            assert!(!packaged(aumid, "full"), "{aumid}");
        }
        for aumid in [
            "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App",
            "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
        ] {
            assert!(packaged(aumid, "full"), "{aumid}");
        }
    }

    #[test]
    fn packaged_entries_are_activated_by_their_aumid() {
        let aumid = "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App";
        let app = app(aumid.into(), "Notepad".into());
        assert_eq!(app.application.id, aumid);
        assert_eq!(app.application.name, "Notepad");
        assert!(app.description.is_empty() && app.argv.is_empty());
        assert!(app.directory.is_none() && app.desktop_file.as_os_str().is_empty());
        assert!(!app.is_terminal && app.terminal_exec.is_none() && app.new_window_argv.is_none());
        assert_eq!(app.start, Start::Activate(aumid.into()));
        assert_eq!(
            app.icon,
            Some(IconSource::Shell(format!(r"shell:AppsFolder\{aumid}")))
        );
    }

    #[test]
    #[ignore = "reads the real Apps folder"]
    fn windows_real_apps_folder_lists_packaged_apps() {
        for run in 1..=3 {
            let begin = Instant::now();
            let apps = discover();
            println!(
                "run {run}: {} packaged apps in {} ms",
                apps.len(),
                begin.elapsed().as_millis()
            );
        }
    }
}
