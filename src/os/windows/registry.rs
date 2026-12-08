//! Per-user registry access (HKCU only). Blocking but cheap; the tray and the theme read
//! single values.
// The Run-key helpers are first used by the Windows tray's autostart (next wave); T7 drops this.
#![allow(dead_code)]
use super::wide;
use windows::{
    core::PCWSTR,
    Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_PATH_NOT_FOUND, WIN32_ERROR},
        System::Registry::{
            RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER,
            REG_ROUTINE_FLAGS, REG_SZ, RRF_RT_REG_BINARY, RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
        },
    },
};

pub const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub const STARTUP_APPROVED_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
pub const PERSONALIZE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
/// Set only by tests and isolated runs: a key below HKCU (e.g. `Software\HerdCtrlTest\abc`)
/// that the Run and StartupApproved keys are moved under.
pub const ROOT_ENV: &str = "HERDCTRL_REGISTRY_ROOT";

/// `RUN_KEY` / `STARTUP_APPROVED_KEY`, prefixed with `<root>\` when ROOT_ENV is a non-empty value.
pub fn autostart_key(key: &str) -> String {
    key_under(std::env::var(ROOT_ENV).ok().as_deref(), key)
}

fn key_under(root: Option<&str>, key: &str) -> String {
    match root.map(|root| root.trim_matches('\\')) {
        Some(root) if !root.is_empty() => format!(r"{root}\{key}"),
        _ => key.to_string(),
    }
}

fn check(code: WIN32_ERROR, what: &str) -> Result<bool, String> {
    if code.is_ok() {
        Ok(true)
    } else if code == ERROR_FILE_NOT_FOUND || code == ERROR_PATH_NOT_FOUND {
        Ok(false)
    } else {
        Err(format!(
            "{what}: {}",
            std::io::Error::from_raw_os_error(code.0 as i32)
        ))
    }
}

/// The raw data of a value; `None` when the key or value does not exist.
fn read_raw(key: &str, value: &str, flags: REG_ROUTINE_FLAGS) -> Result<Option<Vec<u8>>, String> {
    let (key_w, value_w) = (wide(key), wide(value));
    let (key_p, value_p) = (PCWSTR(key_w.as_ptr()), PCWSTR(value_w.as_ptr()));
    let what = format!("Registry value {key}\\{value}");
    let mut size = 0u32;
    // SAFETY: the wide strings are NUL-terminated and outlive the calls; the buffer is
    // `size` bytes long as reported by the previous call.
    unsafe {
        let code = RegGetValueW(
            HKEY_CURRENT_USER,
            key_p,
            value_p,
            flags,
            None,
            None,
            Some(&mut size),
        );
        if !check(code, &what)? {
            return Ok(None);
        }
        // The value can grow between the two calls; retry with the size it reports.
        for _ in 0..4 {
            let mut data = vec![0u8; size as usize];
            let code = RegGetValueW(
                HKEY_CURRENT_USER,
                key_p,
                value_p,
                flags,
                None,
                Some(data.as_mut_ptr().cast()),
                Some(&mut size),
            );
            if code == ERROR_MORE_DATA {
                continue;
            }
            if !check(code, &what)? {
                return Ok(None);
            }
            data.truncate(size as usize);
            return Ok(Some(data));
        }
    }
    Err(format!("{what}: the value keeps changing"))
}

/// UTF-16 bytes of a REG_SZ up to the first NUL.
fn decode_string(data: &[u8]) -> String {
    let units: Vec<u16> = data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .take_while(|unit| *unit != 0)
        .collect();
    String::from_utf16_lossy(&units)
}

/// All below HKCU. A missing key or value is Ok(None) / Ok(()).
pub fn read_string(key: &str, value: &str) -> Result<Option<String>, String> {
    Ok(read_raw(key, value, RRF_RT_REG_SZ)?.map(|data| decode_string(&data)))
}

pub fn read_binary(key: &str, value: &str) -> Result<Option<Vec<u8>>, String> {
    read_raw(key, value, RRF_RT_REG_BINARY)
}

pub fn read_dword(key: &str, value: &str) -> Result<Option<u32>, String> {
    Ok(read_raw(key, value, RRF_RT_REG_DWORD)?
        .and_then(|data| <[u8; 4]>::try_from(data.as_slice()).ok())
        .map(u32::from_le_bytes))
}

/// REG_SZ, creates the key (RegSetKeyValueW).
pub fn write_string(key: &str, value: &str, data: &str) -> Result<(), String> {
    let (key_w, value_w, data_w) = (wide(key), wide(value), wide(data));
    let size = u32::try_from(data_w.len() * 2).map_err(|_| "Registry value is too long")?;
    // SAFETY: all strings are NUL-terminated and `size` covers the data with its NUL.
    let code = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key_w.as_ptr()),
            PCWSTR(value_w.as_ptr()),
            REG_SZ.0,
            Some(data_w.as_ptr().cast()),
            size,
        )
    };
    if code.is_ok() {
        Ok(())
    } else {
        Err(format!(
            "Registry value {key}\\{value} could not be written: {}",
            std::io::Error::from_raw_os_error(code.0 as i32)
        ))
    }
}

pub fn delete_value(key: &str, value: &str) -> Result<(), String> {
    let (key_w, value_w) = (wide(key), wide(value));
    // SAFETY: both strings are NUL-terminated and outlive the call.
    let code = unsafe {
        RegDeleteKeyValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key_w.as_ptr()),
            PCWSTR(value_w.as_ptr()),
        )
    };
    check(code, &format!("Registry value {key}\\{value}")).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Registry::{RegDeleteTreeW, REG_BINARY};

    #[test]
    fn root_moves_the_autostart_keys() {
        assert_eq!(key_under(None, RUN_KEY), RUN_KEY);
        assert_eq!(key_under(Some(""), RUN_KEY), RUN_KEY);
        assert_eq!(key_under(Some("\\"), RUN_KEY), RUN_KEY);
        assert_eq!(
            key_under(Some(r"Software\HerdCtrlTest\abc"), RUN_KEY),
            format!(r"Software\HerdCtrlTest\abc\{RUN_KEY}")
        );
        assert_eq!(
            key_under(Some(r"Software\HerdCtrlTest\abc\"), STARTUP_APPROVED_KEY),
            format!(r"Software\HerdCtrlTest\abc\{STARTUP_APPROVED_KEY}")
        );
    }

    #[test]
    fn decodes_strings_up_to_the_first_nul() {
        let data: Vec<u8> = "C:\\a b\0junk\0"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert_eq!(decode_string(&data), "C:\\a b");
        assert_eq!(decode_string(&[]), "");
    }

    /// A test key below HKCU, removed with its subtree on drop.
    struct TestKey(String);

    impl TestKey {
        fn new(name: &str) -> Self {
            let unique = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            Self(format!(
                r"Software\HerdCtrlTest\{name}-{}-{unique}",
                std::process::id()
            ))
        }
    }

    impl Drop for TestKey {
        fn drop(&mut self) {
            let key = wide(&self.0);
            // SAFETY: NUL-terminated key below HKCU that only this test created.
            unsafe {
                let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(key.as_ptr()));
            }
        }
    }

    #[test]
    fn strings_roundtrip_and_missing_values_are_none() {
        let key = TestKey::new("string");
        assert_eq!(read_string(&key.0, "HerdCtrl"), Ok(None));
        assert_eq!(delete_value(&key.0, "HerdCtrl"), Ok(()));
        let text = "\"C:\\Program Files\\HerdCtrl\\herdctrl.exe\" --tray";
        write_string(&key.0, "HerdCtrl", text).unwrap();
        assert_eq!(
            read_string(&key.0, "HerdCtrl").unwrap().as_deref(),
            Some(text)
        );
        write_string(&key.0, "HerdCtrl", "").unwrap();
        assert_eq!(
            read_string(&key.0, "HerdCtrl").unwrap().as_deref(),
            Some("")
        );
        delete_value(&key.0, "HerdCtrl").unwrap();
        assert_eq!(read_string(&key.0, "HerdCtrl"), Ok(None));
    }

    #[test]
    fn binary_and_dword_values_are_read_by_type() {
        let key = TestKey::new("typed");
        let key_w = wide(&key.0);
        let value_w = wide("Data");
        let bytes = [0x02u8, 0, 0, 0, 1, 2];
        // SAFETY: NUL-terminated names, `bytes` is 6 bytes long.
        let code = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                PCWSTR(key_w.as_ptr()),
                PCWSTR(value_w.as_ptr()),
                REG_BINARY.0,
                Some(bytes.as_ptr().cast()),
                bytes.len() as u32,
            )
        };
        assert!(code.is_ok());
        assert_eq!(read_binary(&key.0, "Data").unwrap().unwrap(), bytes);
        // The wrong type is an error, not a silent default.
        assert!(read_dword(&key.0, "Data").is_err());
        assert_eq!(read_dword(&key.0, "Missing"), Ok(None));
        let value_w = wide("Light");
        let dword = 1u32.to_le_bytes();
        // SAFETY: as above with a 4-byte REG_DWORD.
        let code = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                PCWSTR(key_w.as_ptr()),
                PCWSTR(value_w.as_ptr()),
                windows::Win32::System::Registry::REG_DWORD.0,
                Some(dword.as_ptr().cast()),
                4,
            )
        };
        assert!(code.is_ok());
        assert_eq!(read_dword(&key.0, "Light"), Ok(Some(1)));
    }
}
