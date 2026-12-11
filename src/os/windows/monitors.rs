//! Monitor enumeration through `EnumDisplayMonitors`, in physical pixels (the process is DPI aware).
use crate::core::monitor::{Area, Monitor};
use windows::Win32::Foundation::{BOOL, LPARAM, RECT, TRUE};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO, MONITORINFOEXW,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

pub fn monitors() -> Result<Vec<Monitor>, String> {
    let mut found: Vec<Monitor> = Vec::new();
    // SAFETY: the callback only runs during this call and `found` outlives it.
    let ok = unsafe {
        EnumDisplayMonitors(
            HDC::default(),
            None,
            Some(collect),
            LPARAM(&mut found as *mut Vec<Monitor> as isize),
        )
    };
    if !ok.as_bool() {
        return Err("Could not list displays".into());
    }
    if found.is_empty() {
        return Err("No active displays found".into());
    }
    Ok(found)
}

unsafe extern "system" fn collect(handle: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    let found = &mut *(data.0 as *mut Vec<Monitor>);
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(handle, &mut info as *mut MONITORINFOEXW as *mut MONITORINFO).as_bool() {
        let (mut dpi_x, mut dpi_y) = (0, 0);
        if GetDpiForMonitor(handle, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y).is_err() {
            dpi_x = 0;
        }
        let end = info
            .szDevice
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(info.szDevice.len());
        let device = String::from_utf16_lossy(&info.szDevice[..end]);
        found.push(monitor_from_info(
            info.monitorInfo.rcMonitor,
            info.monitorInfo.rcWork,
            dpi_x,
            &device,
        ));
    }
    TRUE
}

/// `device` like `\\.\DISPLAY1` (prefix stripped); `dpi == 0` means scale 1.0.
pub fn monitor_from_info(rect: RECT, work: RECT, dpi: u32, device: &str) -> Monitor {
    let extent = |low: i32, high: i32| (i64::from(high) - i64::from(low)).max(0) as u32;
    Monitor {
        name: device.strip_prefix(r"\\.\").unwrap_or(device).to_string(),
        x: rect.left,
        y: rect.top,
        width: extent(rect.left, rect.right),
        height: extent(rect.top, rect.bottom),
        scale: if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 },
        work_area: Some(Area {
            x: work.left,
            y: work.top,
            width: extent(work.left, work.right),
            height: extent(work.top, work.bottom),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn keeps_negative_offsets_and_strips_the_device_prefix() {
        let m = monitor_from_info(
            rect(-2560, -200, 0, 1240),
            rect(-2560, -200, 0, 1200),
            96,
            r"\\.\DISPLAY2",
        );
        assert_eq!((m.x, m.y, m.width, m.height), (-2560, -200, 2560, 1440));
        assert_eq!(m.name, "DISPLAY2");
        assert_eq!(m.scale, 1.0);
        assert_eq!(
            m.work_area,
            Some(Area {
                x: -2560,
                y: -200,
                width: 2560,
                height: 1400
            })
        );
    }

    #[test]
    fn name_without_prefix_is_kept() {
        let r = rect(0, 0, 10, 10);
        assert_eq!(monitor_from_info(r, r, 96, "DISPLAY1").name, "DISPLAY1");
    }

    #[test]
    fn taskbar_left_and_top_shrink_the_work_area_from_the_origin() {
        let left = monitor_from_info(
            rect(0, 0, 1920, 1080),
            rect(48, 0, 1920, 1080),
            96,
            r"\\.\DISPLAY1",
        );
        let area = left.work_area.unwrap();
        assert_eq!(
            (area.x, area.y, area.width, area.height),
            (48, 0, 1872, 1080)
        );
        assert_eq!(left.usable(), area);
        let top = monitor_from_info(
            rect(1920, 0, 3840, 1080),
            rect(1920, 40, 3840, 1080),
            96,
            r"\\.\DISPLAY2",
        );
        let area = top.work_area.unwrap();
        assert_eq!(
            (area.x, area.y, area.width, area.height),
            (1920, 40, 1920, 1040)
        );
        assert_eq!(top.usable(), area);
    }

    #[test]
    fn scale_is_dpi_over_96() {
        let r = rect(0, 0, 1920, 1080);
        for (dpi, scale) in [(96, 1.0), (120, 1.25), (144, 1.5), (192, 2.0), (0, 1.0)] {
            assert_eq!(monitor_from_info(r, r, dpi, "DISPLAY1").scale, scale);
        }
    }

    /// Read-only check on this machine: `cargo test --locked -- --ignored --nocapture lists_real`.
    #[test]
    #[ignore]
    fn lists_real_monitors() {
        crate::os::windows::enable_dpi_awareness();
        let list = monitors().expect("monitors");
        for m in &list {
            println!("{m:?}");
        }
        assert!(!list.is_empty());
    }
}
