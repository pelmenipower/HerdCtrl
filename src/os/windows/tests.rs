//! Opt-in Win32 integration tests (windows_*). Each one creates its own top-level window on
//! its own thread and only ever moves that window.
use super::desktop::{frame_bounds, position, windows};
use crate::os::Window;
use std::{sync::mpsc, thread::JoinHandle, time::Duration};
use windows::{
    core::w,
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DispatchMessageW, GetForegroundWindow, GetMessageW,
            IsIconic, IsWindow, IsZoomed, PostMessageW, PostQuitMessage, RegisterClassW,
            ShowWindow, TranslateMessage, MSG, SW_MAXIMIZE, SW_SHOWNOACTIVATE, WM_CLOSE,
            WM_DESTROY, WNDCLASSW, WS_OVERLAPPEDWINDOW,
        },
    },
};

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_DESTROY {
        // SAFETY: ends the message loop of the owning thread.
        unsafe { PostQuitMessage(0) };
        return LRESULT(0);
    }
    // SAFETY: default handling of the message just received.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// A visible test window with a message loop on its own thread; closed on drop.
struct TestWindow {
    hwnd: isize,
    thread: Option<JoinHandle<()>>,
}

impl TestWindow {
    fn new() -> Self {
        super::enable_dpi_awareness();
        let (send, receive) = mpsc::channel();
        let thread = std::thread::spawn(move || {
            // SAFETY: standard window creation; the class and window live on this thread.
            unsafe {
                let instance = GetModuleHandleW(None).unwrap();
                let class = WNDCLASSW {
                    lpfnWndProc: Some(proc),
                    hInstance: instance.into(),
                    lpszClassName: w!("HerdCtrlTestWindow"),
                    ..Default::default()
                };
                RegisterClassW(&class);
                let hwnd = CreateWindowExW(
                    Default::default(),
                    w!("HerdCtrlTestWindow"),
                    w!("HerdCtrl test window"),
                    WS_OVERLAPPEDWINDOW,
                    200,
                    200,
                    500,
                    400,
                    None,
                    None,
                    instance,
                    None,
                )
                .unwrap();
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                send.send(hwnd.0 as isize).unwrap();
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        });
        let hwnd = receive.recv_timeout(Duration::from_secs(5)).unwrap();
        Self {
            hwnd,
            thread: Some(thread),
        }
    }

    fn handle(&self) -> HWND {
        HWND(self.hwnd as *mut _)
    }

    fn window(&self, pid: u32) -> Window {
        Window {
            id: self.hwnd.to_string(),
            pid,
        }
    }
}

impl Drop for TestWindow {
    fn drop(&mut self) {
        // SAFETY: posts to our own window; harmless if it is already gone.
        let _ = unsafe { PostMessageW(self.handle(), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn frame(hwnd: HWND) -> (i32, i32, i32, i32) {
    let r = frame_bounds(hwnd).unwrap();
    (r.left, r.top, r.right - r.left, r.bottom - r.top)
}

#[test]
#[ignore = "opens a real window; run with --ignored --test-threads=1"]
fn windows_lists_the_test_window_with_its_pid() {
    let test = TestWindow::new();
    let listed = windows().unwrap();
    let found = listed.iter().find(|w| w.id == test.hwnd.to_string());
    assert_eq!(found.map(|w| w.pid), Some(std::process::id()));
}

#[test]
#[ignore = "opens a real window; run with --ignored --test-threads=1"]
fn windows_position_hits_the_zone_exactly() {
    let test = TestWindow::new();
    let window = test.window(std::process::id());
    for zone in [(300, 250, 640u32, 360u32), (120, 90, 801, 455)] {
        position(&window, zone).unwrap();
        let (x, y, w, h) = frame(test.handle());
        println!("zone {zone:?} -> frame {:?}", (x, y, w, h));
        assert_eq!((x, y, w, h), (zone.0, zone.1, zone.2 as i32, zone.3 as i32));
    }
}

#[test]
#[ignore = "opens a real window; run with --ignored --test-threads=1"]
fn windows_position_refuses_changed_pid_and_vanished_window() {
    let test = TestWindow::new();
    let wrong = test.window(std::process::id().wrapping_add(1));
    let before = frame(test.handle());
    let error = position(&wrong, (0, 0, 300, 300)).unwrap_err();
    assert_eq!(error, "Window disappeared or its process changed");
    assert_eq!(frame(test.handle()), before, "window must not move");

    let gone = test.window(std::process::id());
    drop(test);
    let error = position(&gone, (0, 0, 300, 300)).unwrap_err();
    assert_eq!(error, "Window disappeared or its process changed");
}

#[test]
#[ignore = "opens a real window; run with --ignored --test-threads=1"]
fn windows_maximized_window_is_restored_first() {
    let test = TestWindow::new();
    // SAFETY: our own window.
    let _ = unsafe { ShowWindow(test.handle(), SW_MAXIMIZE) };
    std::thread::sleep(Duration::from_millis(300));
    assert!(unsafe { IsZoomed(test.handle()) }.as_bool());
    // SAFETY: plain query.
    let foreground = unsafe { GetForegroundWindow() };
    let window = test.window(std::process::id());
    position(&window, (300, 250, 640, 360)).unwrap();
    assert!(!unsafe { IsZoomed(test.handle()) }.as_bool());
    assert!(!unsafe { IsIconic(test.handle()) }.as_bool());
    assert_eq!(unsafe { GetForegroundWindow() }, foreground);
    assert_eq!(frame(test.handle()), (300, 250, 640, 360));
    assert!(unsafe { IsWindow(test.handle()) }.as_bool());
}
