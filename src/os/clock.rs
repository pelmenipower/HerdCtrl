//! Local wall-clock time for the event log.
#![allow(dead_code)] // design-v1: wired in T12

/// "HH:MM:SS" with zero padding.
pub(crate) fn format_hms(h: u32, m: u32, s: u32) -> String {
    format!("{h:02}:{m:02}:{s:02}")
}

/// UTC time of day from the system clock; the fallback when the local time is unavailable.
fn utc_hms() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let day = secs % 86_400;
    format_hms(
        (day / 3600) as u32,
        (day % 3600 / 60) as u32,
        (day % 60) as u32,
    )
}

/// Local time as "HH:MM:SS". Not blocking; any error falls back to UTC.
pub fn local_hms() -> String {
    local_parts()
        .map(|(h, m, s)| format_hms(h, m, s))
        .unwrap_or_else(utc_hms)
}

#[cfg(windows)]
fn local_parts() -> Option<(u32, u32, u32)> {
    use windows::Win32::System::SystemInformation::GetLocalTime;
    // SAFETY: GetLocalTime has no preconditions.
    let t = unsafe { GetLocalTime() };
    Some((t.wHour as u32, t.wMinute as u32, t.wSecond as u32))
}

#[cfg(target_os = "linux")]
fn local_parts() -> Option<(u32, u32, u32)> {
    // SAFETY: `tm` is zeroed plain data; localtime_r only writes into it.
    unsafe {
        let now: libc::time_t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now, &mut tm).is_null() {
            return None;
        }
        Some((tm.tm_hour as u32, tm.tm_min as u32, tm.tm_sec as u32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_with_zero_padding() {
        assert_eq!(format_hms(7, 5, 9), "07:05:09");
        assert_eq!(format_hms(23, 59, 0), "23:59:00");
    }

    #[test]
    fn local_time_has_hms_shape() {
        for s in [local_hms(), utc_hms()] {
            let b = s.as_bytes();
            assert_eq!(b.len(), 8, "{s}");
            assert!(b[2] == b':' && b[5] == b':');
            assert!(s.chars().filter(|c| *c != ':').all(|c| c.is_ascii_digit()));
        }
    }
}
