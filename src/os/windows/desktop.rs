//! Top-level window listing and placement through Win32. Windows are identified by
//! handle and PID, never by title.
use crate::os::Window;
use std::ffi::c_void;
use windows::Win32::{
    Foundation::{BOOL, E_ACCESSDENIED, HWND, LPARAM, RECT},
    Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS},
    UI::WindowsAndMessaging::{
        EnumChildWindows, EnumWindows, GetClassNameW, GetWindow, GetWindowPlacement, GetWindowRect,
        GetWindowThreadProcessId, IsHungAppWindow, IsIconic, IsWindow, IsWindowVisible, IsZoomed,
        SetWindowPlacement, SetWindowPos, GW_OWNER, SET_WINDOW_POS_FLAGS, SWP_NOACTIVATE,
        SWP_NOOWNERZORDER, SWP_NOZORDER, SW_SHOWNOACTIVATE, WINDOWPLACEMENT,
    },
};

const GONE: &str = "Window disappeared or its process changed";
const ADMIN: &str =
    "The window belongs to a program running as administrator; HerdCtrl cannot move it";
const HUNG: &str = "The window is not responding; HerdCtrl did not move it";

/// visible && !owner_visible && !cloaked. `owner_visible`: an owner exists and is visible.
pub fn is_candidate(visible: bool, owner_visible: bool, cloaked: bool) -> bool {
    visible && !owner_visible && !cloaked
}

/// Outer window rect (x, y, w, h) whose DWM frame equals `zone`. Invisible borders are
/// `frame - window` per side, clamped to >= 0.
pub fn outer_rect(zone: (i32, i32, u32, u32), window: RECT, frame: RECT) -> (i32, i32, i32, i32) {
    let left = (frame.left - window.left).max(0);
    let top = (frame.top - window.top).max(0);
    let right = (window.right - frame.right).max(0);
    let bottom = (window.bottom - frame.bottom).max(0);
    let (x, y, w, h) = zone;
    (
        x - left,
        y - top,
        i32::try_from(w).unwrap_or(i32::MAX) + left + right,
        i32::try_from(h).unwrap_or(i32::MAX) + top + bottom,
    )
}

fn handle(raw: usize) -> HWND {
    HWND(raw as *mut c_void)
}

fn pid_of(hwnd: HWND) -> u32 {
    let mut pid = 0u32;
    // SAFETY: `pid` outlives the call; an invalid handle yields 0.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    pid
}

fn class_of(hwnd: HWND) -> String {
    let mut buffer = [0u16; 128];
    // SAFETY: the buffer is valid for its length.
    let len = unsafe { GetClassNameW(hwnd, &mut buffer) };
    String::from_utf16_lossy(&buffer[..usize::try_from(len).unwrap_or(0)])
}

fn is_cloaked(hwnd: HWND) -> bool {
    let mut cloaked = 0u32;
    // SAFETY: the out buffer is a u32 of the size passed.
    let result = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&mut cloaked as *mut u32).cast(),
            size_of::<u32>() as u32,
        )
    };
    result.is_ok() && cloaked != 0
}

/// The visible frame of `hwnd` without the invisible resize borders.
pub(crate) fn frame_bounds(hwnd: HWND) -> Result<RECT, String> {
    let mut rect = RECT::default();
    // SAFETY: the out buffer is a RECT of the size passed.
    unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&mut rect as *mut RECT).cast(),
            size_of::<RECT>() as u32,
        )
    }
    .map_err(|error| format!("Cannot read the window frame: {error}"))?;
    Ok(rect)
}

fn window_rect(hwnd: HWND) -> Result<RECT, String> {
    let mut rect = RECT::default();
    // SAFETY: `rect` is a valid out pointer.
    unsafe { GetWindowRect(hwnd, &mut rect) }
        .map_err(|error| format!("Cannot read the window rectangle: {error}"))?;
    Ok(rect)
}

/// For a UWP frame host the PID of its `Windows.UI.Core.CoreWindow` child; else the owner's.
fn effective_pid(hwnd: HWND) -> u32 {
    let host = pid_of(hwnd);
    if class_of(hwnd) != "ApplicationFrameWindow" {
        return host;
    }
    struct Search {
        host: u32,
        found: Option<u32>,
    }
    unsafe extern "system" fn visit(child: HWND, state: LPARAM) -> BOOL {
        // SAFETY: `state` is the `&mut Search` passed below, alive for the whole call.
        let search = unsafe { &mut *(state.0 as *mut Search) };
        let pid = pid_of(child);
        if pid != search.host && class_of(child) == "Windows.UI.Core.CoreWindow" {
            search.found = Some(pid);
            return BOOL(0);
        }
        BOOL(1)
    }
    let mut search = Search { host, found: None };
    // SAFETY: the callback only touches `search`, which outlives the synchronous call.
    unsafe {
        let _ = EnumChildWindows(
            hwnd,
            Some(visit),
            LPARAM(&mut search as *mut Search as isize),
        );
    }
    search.found.unwrap_or(host)
}

fn candidate(hwnd: HWND) -> bool {
    // SAFETY: plain queries on a handle; stale handles just report false/error.
    let visible = unsafe { IsWindowVisible(hwnd) }.as_bool();
    let owner_visible = unsafe { GetWindow(hwnd, GW_OWNER) }
        .is_ok_and(|owner| !owner.is_invalid() && unsafe { IsWindowVisible(owner) }.as_bool());
    is_candidate(visible, owner_visible, visible && is_cloaked(hwnd))
}

pub fn windows() -> Result<Vec<Window>, String> {
    unsafe extern "system" fn visit(hwnd: HWND, state: LPARAM) -> BOOL {
        // SAFETY: `state` is the `&mut Vec` passed below, alive for the whole call.
        let list = unsafe { &mut *(state.0 as *mut Vec<Window>) };
        if candidate(hwnd) {
            list.push(Window {
                id: (hwnd.0 as usize).to_string(),
                pid: effective_pid(hwnd),
            });
        }
        BOOL(1)
    }
    let mut list: Vec<Window> = Vec::new();
    // SAFETY: the callback only touches `list`, which outlives the synchronous call.
    unsafe { EnumWindows(Some(visit), LPARAM(&mut list as *mut Vec<Window> as isize)) }
        .map_err(|error| format!("Cannot list windows: {error}"))?;
    Ok(list)
}

/// `IsWindow` plus PID check; run immediately before every `SetWindowPos`.
fn verify(hwnd: HWND, pid: u32) -> Result<(), String> {
    // SAFETY: plain query.
    if !unsafe { IsWindow(hwnd) }.as_bool() || effective_pid(hwnd) != pid {
        return Err(GONE.into());
    }
    Ok(())
}

fn place(hwnd: HWND, zone: (i32, i32, u32, u32)) -> Result<(), String> {
    let (x, y, w, h) = outer_rect(zone, window_rect(hwnd)?, frame_bounds(hwnd)?);
    let flags: SET_WINDOW_POS_FLAGS = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER;
    // SAFETY: plain call on a handle verified just before.
    unsafe { SetWindowPos(hwnd, None, x, y, w, h, flags) }.map_err(|error| {
        if error.code() == E_ACCESSDENIED {
            ADMIN.to_string()
        } else {
            format!("Cannot move the window: {error}")
        }
    })
}

/// Whether the frame differs from the zone by more than 1 px on any edge.
fn off_zone(frame: RECT, zone: (i32, i32, u32, u32)) -> bool {
    let (x, y, w, h) = zone;
    let right = x.saturating_add(i32::try_from(w).unwrap_or(i32::MAX));
    let bottom = y.saturating_add(i32::try_from(h).unwrap_or(i32::MAX));
    [
        (frame.left, x),
        (frame.top, y),
        (frame.right, right),
        (frame.bottom, bottom),
    ]
    .iter()
    .any(|(a, b)| (a - b).abs() > 1)
}

pub fn position(window: &Window, bounds: (i32, i32, u32, u32)) -> Result<(), String> {
    let hwnd = handle(window.id.parse::<usize>().map_err(|_| GONE.to_string())?);
    verify(hwnd, window.pid)?;
    // SAFETY: plain query; a hung thread would block the calls below, so check first.
    if unsafe { IsHungAppWindow(hwnd) }.as_bool() {
        return Err(HUNG.into());
    }
    // SAFETY: plain queries.
    if unsafe { IsIconic(hwnd) }.as_bool() || unsafe { IsZoomed(hwnd) }.as_bool() {
        // Restore without activating (SW_RESTORE would steal the focus).
        let mut placement = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        // SAFETY: `placement` is a valid, sized struct.
        if unsafe { GetWindowPlacement(hwnd, &mut placement) }.is_ok() {
            placement.showCmd = SW_SHOWNOACTIVATE.0 as u32;
            verify(hwnd, window.pid)?;
            // SAFETY: `placement` was filled by GetWindowPlacement.
            let _ = unsafe { SetWindowPlacement(hwnd, &placement) };
        }
    }
    verify(hwnd, window.pid)?;
    place(hwnd, bounds)?;
    // A DPI change on another monitor makes the app rescale; correct once if the frame drifted.
    if frame_bounds(hwnd).is_ok_and(|frame| off_zone(frame, bounds)) {
        verify(hwnd, window.pid)?;
        place(hwnd, bounds)?;
    }
    Ok(())
}

#[cfg(test)]
mod unit_tests {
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
    fn candidate_needs_visible_unowned_uncloaked() {
        assert!(is_candidate(true, false, false));
        assert!(!is_candidate(false, false, false));
        assert!(!is_candidate(true, true, false));
        assert!(!is_candidate(true, false, true));
    }

    #[test]
    fn outer_rect_adds_invisible_borders_at_100_percent() {
        let window = rect(100, 100, 500, 400);
        let frame = rect(107, 100, 493, 393);
        assert_eq!(
            outer_rect((200, 50, 300, 200), window, frame),
            (193, 50, 314, 207)
        );
    }

    #[test]
    fn outer_rect_adds_eleven_pixels_at_150_percent() {
        let window = rect(0, 0, 400, 300);
        let frame = rect(11, 0, 389, 289);
        assert_eq!(
            outer_rect((0, 0, 100, 100), window, frame),
            (-11, 0, 122, 111)
        );
    }

    #[test]
    fn outer_rect_leaves_borderless_windows_alone() {
        let same = rect(10, 10, 110, 110);
        assert_eq!(outer_rect((5, 6, 70, 80), same, same), (5, 6, 70, 80));
    }

    #[test]
    fn outer_rect_handles_asymmetric_borders_and_clamps_negatives() {
        let window = rect(0, 0, 100, 100);
        assert_eq!(
            outer_rect((0, 0, 50, 50), window, rect(3, 1, 95, 90)),
            (-3, -1, 50 + 3 + 5, 50 + 1 + 10)
        );
        // A frame larger than the window yields no negative border.
        assert_eq!(
            outer_rect((0, 0, 50, 50), window, rect(-2, -2, 102, 102)),
            (0, 0, 50, 50)
        );
    }

    #[test]
    fn off_zone_tolerates_one_pixel() {
        let frame = rect(10, 10, 110, 60);
        assert!(!off_zone(frame, (10, 10, 100, 50)));
        assert!(!off_zone(frame, (11, 9, 99, 51)));
        assert!(off_zone(frame, (12, 10, 100, 50)));
    }
}
