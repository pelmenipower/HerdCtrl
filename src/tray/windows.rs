//! Windows tray: a hidden top-level window owns the notification-area icon (version 4
//! callbacks), the popup menu and the balloon notifications. `idle` pumps every message of
//! the thread, which also serves the hidden window of `global-hotkey`. Stopping works
//! through the named event `Local\herdctrl-tray-<fnv16>`, `WM_ENDSESSION` and console Ctrl.
use super::{GlobalHotkeys, MenuEntry, MenuState, Message};
use crate::{
    core::config::Config,
    os::windows::{
        registry::{self, autostart_key, RUN_KEY, STARTUP_APPROVED_KEY},
        wide,
    },
};
use std::{
    cell::RefCell,
    sync::{
        atomic::{AtomicBool, AtomicIsize, Ordering},
        mpsc::{Receiver, Sender},
    },
    time::Duration,
};
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::{BOOL, HANDLE, HWND, LPARAM, LRESULT, POINT, WAIT_OBJECT_0, WPARAM},
        System::{
            Console::SetConsoleCtrlHandler,
            LibraryLoader::GetModuleHandleW,
            Threading::{CreateEventW, ResetEvent, WaitForSingleObject},
        },
        UI::{
            Shell::{
                Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP,
                NIIF_LARGE_ICON, NIIF_USER, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION,
                NIN_SELECT, NOTIFYICONDATAW, NOTIFYICON_VERSION_4,
            },
            WindowsAndMessaging::{
                AppendMenuW, CreateIcon, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
                DestroyIcon, DestroyMenu, DestroyWindow, DispatchMessageW, GetCursorPos,
                GetSystemMetrics, MsgWaitForMultipleObjectsEx, PeekMessageW, PostMessageW,
                RegisterClassExW, RegisterWindowMessageW, SetForegroundWindow, TrackPopupMenuEx,
                TranslateMessage, HICON, MF_CHECKED, MF_GRAYED, MF_SEPARATOR, MF_STRING,
                MWMO_INPUTAVAILABLE, PM_REMOVE, QS_ALLINPUT, SM_CXSMICON, TPM_NONOTIFY,
                TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_APP, WM_CONTEXTMENU, WM_ENDSESSION, WM_NULL,
                WM_QUERYENDSESSION, WNDCLASSEXW, WS_EX_TOOLWINDOW, WS_POPUP,
            },
        },
    },
};

/// `NIN_SELECT | NINF_KEY`: Enter or Space on the focused icon (not in the bindings).
const NIN_KEYSELECT: u32 = NIN_SELECT | 1;
/// Callback message of the notification-area icon.
const WM_TRAY: u32 = WM_APP + 1;
/// Value name below `Run` and `StartupApproved\Run`.
const AUTOSTART_VALUE: &str = "HerdCtrl";
/// Limits of `NOTIFYICONDATAW` in UTF-16 units, without the NUL.
const TIP_MAX: usize = 127;
const INFO_TITLE_MAX: usize = 63;
const INFO_MAX: usize = 255;

/// The tray's state, reachable from the window procedure of the same thread.
struct Tray {
    hwnd: isize,
    icon: isize,
    state: MenuState,
    tx: Sender<Message>,
    taskbar_created: u32,
}

thread_local! {
    static TRAY: RefCell<Option<Tray>> = const { RefCell::new(None) };
}

fn hwnd_of(raw: isize) -> HWND {
    HWND(raw as *mut _)
}

/// Fills `target` with `text` cut to `max` UTF-16 units at a character boundary; the
/// array keeps its NUL terminator.
fn fill_utf16(target: &mut [u16], text: &str, max: usize) {
    let mut used = 0;
    for ch in text.chars() {
        let len = ch.len_utf16();
        if used + len > max {
            break;
        }
        ch.encode_utf16(&mut target[used..used + len]);
        used += len;
    }
}

/// `&` starts an accelerator in a menu string; a literal one is doubled.
fn menu_text(label: &str) -> String {
    label.replace('&', "&&")
}

/// The message of the row chosen by `TrackPopupMenuEx` (id = index + 1; 0 = nothing).
fn chosen_message(entries: &[MenuEntry], id: usize) -> Option<Message> {
    match entries.get(id.checked_sub(1)?)? {
        MenuEntry::Item { message, .. } => message.clone(),
        MenuEntry::Check { message, .. } => Some(message.clone()),
        MenuEntry::Separator => None,
    }
}

/// Box-filters RGBA (`width` x `height`) down to `size` x `size` and returns BGRA.
fn scale_to_bgra(rgba: &[u8], width: usize, height: usize, size: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let (x0, x1) = (
                x * width / size,
                ((x + 1) * width / size).max(x * width / size + 1),
            );
            let (y0, y1) = (
                y * height / size,
                ((y + 1) * height / size).max(y * height / size + 1),
            );
            let (mut r, mut g, mut b, mut a, mut n) = (0u64, 0u64, 0u64, 0u64, 0u64);
            for sy in y0..y1.min(height) {
                for sx in x0..x1.min(width) {
                    let p = &rgba[(sy * width + sx) * 4..][..4];
                    let alpha = u64::from(p[3]);
                    // Weight colors by alpha so transparent pixels do not darken edges.
                    r += u64::from(p[0]) * alpha;
                    g += u64::from(p[1]) * alpha;
                    b += u64::from(p[2]) * alpha;
                    a += alpha;
                    n += 1;
                }
            }
            let color = |sum: u64| sum.checked_div(a).unwrap_or(0) as u8;
            out.extend([
                color(b),
                color(g),
                color(r),
                a.checked_div(n).unwrap_or(0) as u8,
            ]);
        }
    }
    out
}

/// The tray icon in the small-icon size of the system, from the embedded PNG.
fn create_icon() -> Option<HICON> {
    let image = eframe::icon_data::from_png_bytes(include_bytes!("../../assets/icon.png")).ok()?;
    // SAFETY: plain metric query.
    let size = usize::try_from(unsafe { GetSystemMetrics(SM_CXSMICON) })
        .ok()
        .filter(|size| *size > 0)
        .unwrap_or(16);
    let xor = scale_to_bgra(
        &image.rgba,
        image.width as usize,
        image.height as usize,
        size,
    );
    // The AND mask is ignored for 32-bit icons with alpha.
    let and = vec![0u8; size.div_ceil(16) * 2 * size];
    // SAFETY: both buffers match the stated size and outlive the call, which copies them.
    unsafe {
        let module = GetModuleHandleW(None).ok()?;
        CreateIcon(
            module,
            size as i32,
            size as i32,
            1,
            32,
            and.as_ptr(),
            xor.as_ptr(),
        )
    }
    .ok()
}

fn icon_data(
    tray: &Tray,
    flags: windows::Win32::UI::Shell::NOTIFY_ICON_DATA_FLAGS,
) -> NOTIFYICONDATAW {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd_of(tray.hwnd),
        uID: 1,
        uFlags: flags,
        uCallbackMessage: WM_TRAY,
        hIcon: HICON(tray.icon as *mut _),
        ..Default::default()
    };
    fill_utf16(&mut data.szTip, "HerdCtrl", TIP_MAX);
    data
}

/// `NIM_ADD` and the version switch; also used again after `TaskbarCreated`.
fn add_icon(tray: &Tray) -> bool {
    let mut data = icon_data(tray, NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP);
    data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
    // SAFETY: `data` is fully initialized and lives across both calls.
    unsafe {
        Shell_NotifyIconW(NIM_ADD, &data).as_bool()
            && Shell_NotifyIconW(NIM_SETVERSION, &data).as_bool()
    }
}

fn delete_icon(tray: &Tray) {
    let data = icon_data(tray, NIF_ICON);
    // SAFETY: `data` is fully initialized.
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &data);
    }
}

#[derive(Default)]
pub(super) struct Notifier(());

impl Notifier {
    /// Always prints too; the balloon needs the icon of this thread.
    pub(super) fn show(&self, summary: &str, body: &str) {
        eprintln!("{summary}: {body}");
        TRAY.with(|tray| {
            let tray = tray.borrow();
            let Some(tray) = tray.as_ref() else { return };
            let mut data = icon_data(tray, NIF_INFO);
            fill_utf16(&mut data.szInfoTitle, summary, INFO_TITLE_MAX);
            fill_utf16(&mut data.szInfo, body, INFO_MAX);
            data.dwInfoFlags = NIIF_USER | NIIF_LARGE_ICON;
            data.hBalloonIcon = HICON(tray.icon as *mut _);
            // SAFETY: `data` is fully initialized.
            unsafe {
                let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
            }
        });
    }
}

/// Handle to the icon owned by this thread's `TRAY`.
pub(super) struct Icon(());

impl Icon {
    /// Must run on the tray thread, which also runs `idle`.
    pub(super) fn spawn(
        state: MenuState,
        tx: Sender<Message>,
        _notifier: &Notifier,
    ) -> Result<Self, String> {
        let icon = create_icon().ok_or("The tray icon image could not be created")?;
        match create_window() {
            Ok(hwnd) => {
                let tray = Tray {
                    hwnd: hwnd.0 as isize,
                    icon: icon.0 as isize,
                    state,
                    tx,
                    // SAFETY: NUL-terminated literal.
                    taskbar_created: unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) },
                };
                // Without a notification area yet, `TaskbarCreated` adds the icon later.
                if !add_icon(&tray) {
                    eprintln!("HerdCtrl: the notification area is not ready; waiting for it");
                }
                TRAY.with(|slot| *slot.borrow_mut() = Some(tray));
                Ok(Self(()))
            }
            Err(e) => {
                // SAFETY: the icon was created above and is not shared.
                unsafe {
                    let _ = DestroyIcon(icon);
                }
                Err(e)
            }
        }
    }

    pub(super) fn update(&self, change: impl FnOnce(&mut MenuState)) {
        TRAY.with(|tray| {
            if let Some(tray) = tray.borrow_mut().as_mut() {
                change(&mut tray.state);
            }
        });
    }

    pub(super) fn shutdown(self) {
        if let Some(tray) = TRAY.with(|tray| tray.borrow_mut().take()) {
            delete_icon(&tray);
            // SAFETY: both handles belong to this thread and are no longer used.
            unsafe {
                let _ = DestroyWindow(hwnd_of(tray.hwnd));
                let _ = DestroyIcon(HICON(tray.icon as *mut _));
            }
        }
    }
}

/// A hidden top-level window, never shown: message-only windows get no broadcasts
/// (`TaskbarCreated`, `WM_ENDSESSION`).
fn create_window() -> Result<HWND, String> {
    // SAFETY: the class name is a NUL-terminated literal; the window procedure matches the
    // required signature.
    unsafe {
        let module = GetModuleHandleW(None).map_err(|e| e.to_string())?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(window_proc),
            hInstance: module.into(),
            lpszClassName: w!("HerdCtrlTray"),
            ..Default::default()
        };
        // Zero also means "already registered"; creating the window then still works.
        RegisterClassExW(&class);
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("HerdCtrlTray"),
            w!("HerdCtrl tray"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            module,
            None,
        )
        .map_err(|e| e.to_string())
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let taskbar_created = TRAY.with(|tray| tray.borrow().as_ref().map(|t| t.taskbar_created));
    if Some(message) == taskbar_created {
        TRAY.with(|tray| {
            if let Some(tray) = tray.borrow().as_ref() {
                add_icon(tray);
            }
        });
        return LRESULT(0);
    }
    match message {
        WM_TRAY => {
            match (lparam.0 as u32) & 0xFFFF {
                NIN_SELECT | NIN_KEYSELECT => send(Message::Edit),
                WM_CONTEXTMENU => show_menu(hwnd),
                _ => {}
            }
            LRESULT(0)
        }
        WM_QUERYENDSESSION => LRESULT(1),
        WM_ENDSESSION => {
            if wparam.0 != 0 {
                // The process may end right after this returns.
                TRAY.with(|tray| {
                    if let Some(tray) = tray.borrow().as_ref() {
                        delete_icon(tray);
                    }
                });
                STOP.store(true, Ordering::Relaxed);
            }
            LRESULT(0)
        }
        // SAFETY: forwards the arguments of this very call.
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

fn send(message: Message) {
    TRAY.with(|tray| {
        if let Some(tray) = tray.borrow().as_ref() {
            let _ = tray.tx.send(message);
        }
    });
}

/// Builds the menu from the current state and runs it at the cursor.
fn show_menu(hwnd: HWND) {
    // The borrow ends before the menu loop, which dispatches messages itself.
    let Some(entries) = TRAY.with(|tray| tray.borrow().as_ref().map(|t| t.state.entries())) else {
        return;
    };
    // SAFETY: the menu and all strings are valid for the calls; the menu is destroyed here.
    let chosen = unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        for (index, entry) in entries.iter().enumerate() {
            let id = index + 1;
            let _ = match entry {
                MenuEntry::Separator => AppendMenuW(menu, MF_SEPARATOR, id, PCWSTR::null()),
                MenuEntry::Item { label, enabled, .. } => {
                    let text = wide(&menu_text(label));
                    let flags = if *enabled {
                        MF_STRING
                    } else {
                        MF_STRING | MF_GRAYED
                    };
                    AppendMenuW(menu, flags, id, PCWSTR(text.as_ptr()))
                }
                MenuEntry::Check {
                    label,
                    checked,
                    enabled,
                    ..
                } => {
                    let text = wide(&menu_text(label));
                    let mut flags = MF_STRING;
                    if *checked {
                        flags |= MF_CHECKED;
                    }
                    if !*enabled {
                        flags |= MF_GRAYED;
                    }
                    AppendMenuW(menu, flags, id, PCWSTR(text.as_ptr()))
                }
            };
        }
        let mut point = POINT::default();
        let _ = GetCursorPos(&mut point);
        // Without the foreground the menu would not close on an outside click.
        let _ = SetForegroundWindow(hwnd);
        let id = TrackPopupMenuEx(
            menu,
            (TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY).0,
            point.x,
            point.y,
            hwnd,
            None,
        );
        let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        id.0
    };
    if let Some(message) = chosen_message(&entries, usize::try_from(chosen).unwrap_or(0)) {
        send(message);
    }
}

pub(super) struct Hotkeys(Option<GlobalHotkeys>);

impl Hotkeys {
    /// Must run on the tray thread, which also pumps the window messages.
    pub(super) fn new(events: Sender<String>) -> Self {
        Self(GlobalHotkeys::new(&events))
    }

    pub(super) fn configure(&mut self, config: &Config, notifier: &Notifier) {
        if let Some(hotkeys) = &mut self.0 {
            hotkeys.configure(config, notifier);
        }
    }

    pub(super) fn triggered(&self) -> Vec<usize> {
        self.0
            .as_ref()
            .map_or_else(Vec::new, GlobalHotkeys::triggered)
    }
}

static STOP: AtomicBool = AtomicBool::new(false);
/// The stop event as a raw handle (`HANDLE` is not `Sync`); 0 = not installed.
static STOP_EVENT: AtomicIsize = AtomicIsize::new(0);

unsafe extern "system" fn console_ctrl(_event: u32) -> BOOL {
    // Only an atomic store; the tray loop notices within its poll interval.
    STOP.store(true, Ordering::Relaxed);
    BOOL(1)
}

/// Creates the named stop event (manual reset, cleared) and the console Ctrl handler.
pub(super) fn install_stop(event: &str) -> Result<(), String> {
    let name = wide(event);
    // SAFETY: the name is NUL-terminated; the handler has the required signature.
    unsafe {
        let handle =
            CreateEventW(None, true, false, PCWSTR(name.as_ptr())).map_err(|e| e.to_string())?;
        // An installer may have left the event set.
        let _ = ResetEvent(handle);
        STOP_EVENT.store(handle.0 as isize, Ordering::Relaxed);
        SetConsoleCtrlHandler(Some(console_ctrl), true).map_err(|e| e.to_string())
    }
}

pub(super) fn stop_requested() -> bool {
    if STOP.load(Ordering::Relaxed) {
        return true;
    }
    let raw = STOP_EVENT.load(Ordering::Relaxed);
    // SAFETY: the handle stays open for the life of the process.
    raw != 0 && unsafe { WaitForSingleObject(HANDLE(raw as *mut _), 0) } == WAIT_OBJECT_0
}

/// Dispatches every pending message of this thread (tray window, hotkey window).
fn pump() {
    let mut message = Default::default();
    // SAFETY: `message` is a valid out parameter.
    while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
        // SAFETY: the message was just returned by PeekMessageW.
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

/// Waits up to 100 ms for a window message, the stop event or a channel message.
pub(super) fn idle(rx: &Receiver<Message>) -> Option<Message> {
    pump();
    if let Ok(message) = rx.try_recv() {
        return Some(message);
    }
    let raw = STOP_EVENT.load(Ordering::Relaxed);
    let events = [HANDLE(raw as *mut _)];
    let handles = (raw != 0).then_some(&events[..]);
    // SAFETY: the handle stays open for the life of the process.
    unsafe {
        MsgWaitForMultipleObjectsEx(
            handles,
            Duration::from_millis(100).as_millis() as u32,
            QS_ALLINPUT,
            MWMO_INPUTAVAILABLE,
        );
    }
    pump();
    rx.try_recv().ok()
}

/// Enabled when the Run value starts the tray and Task Manager or Settings has not
/// switched it off (`StartupApproved`: first byte even = on, odd = off).
pub(super) fn enabled_from_registry(run: Option<&str>, approved: Option<&[u8]>) -> bool {
    run.is_some_and(|command| command.contains("--tray"))
        && approved.is_none_or(|bytes| bytes.first().is_none_or(|first| first % 2 == 0))
}

pub fn autostart_enabled() -> bool {
    let run = registry::read_string(&autostart_key(RUN_KEY), AUTOSTART_VALUE);
    let approved = registry::read_binary(&autostart_key(STARTUP_APPROVED_KEY), AUTOSTART_VALUE);
    match (run, approved) {
        (Ok(run), Ok(approved)) => enabled_from_registry(run.as_deref(), approved.as_deref()),
        _ => false,
    }
}

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    let (run, approved) = (autostart_key(RUN_KEY), autostart_key(STARTUP_APPROVED_KEY));
    if !enabled {
        registry::delete_value(&run, AUTOSTART_VALUE)?;
        return registry::delete_value(&approved, AUTOSTART_VALUE);
    }
    let executable = super::executable()?;
    let executable = executable.to_str().ok_or("Executable path is not UTF-8")?;
    registry::write_string(&run, AUTOSTART_VALUE, &format!("\"{executable}\" --tray"))?;
    // A switch-off in Settings would otherwise keep the entry disabled.
    registry::delete_value(&approved, AUTOSTART_VALUE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Threading::{OpenEventW, SetEvent, EVENT_MODIFY_STATE};

    #[test]
    fn autostart_needs_a_tray_command_and_approval() {
        let run = Some("\"C:\\h\\herdctrl.exe\" --tray");
        assert!(!enabled_from_registry(None, None));
        assert!(!enabled_from_registry(
            Some("\"C:\\h\\herdctrl.exe\""),
            None
        ));
        assert!(enabled_from_registry(run, None));
        assert!(enabled_from_registry(run, Some(&[])));
        assert!(enabled_from_registry(run, Some(&[0x02, 0, 0, 0])));
        assert!(!enabled_from_registry(run, Some(&[0x03, 0, 0, 0])));
        assert!(enabled_from_registry(run, Some(&[0x06, 0, 0, 0])));
        assert!(!enabled_from_registry(None, Some(&[0x02])));
    }

    #[test]
    fn menu_text_doubles_ampersands() {
        assert_eq!(menu_text("dev & co"), "dev && co");
        assert_eq!(menu_text("a&&b"), "a&&&&b");
        assert_eq!(menu_text("plain"), "plain");
    }

    #[test]
    fn chosen_id_maps_to_the_row_message() {
        let entries = vec![
            MenuEntry::Item {
                label: "a".into(),
                enabled: true,
                message: Some(Message::Launch(0)),
            },
            MenuEntry::Separator,
            MenuEntry::Check {
                label: "c".into(),
                checked: false,
                enabled: true,
                message: Message::Autostart(true),
            },
            MenuEntry::Item {
                label: "off".into(),
                enabled: false,
                message: None,
            },
        ];
        assert_eq!(chosen_message(&entries, 0), None);
        assert_eq!(chosen_message(&entries, 1), Some(Message::Launch(0)));
        assert_eq!(chosen_message(&entries, 2), None);
        assert_eq!(chosen_message(&entries, 3), Some(Message::Autostart(true)));
        assert_eq!(chosen_message(&entries, 4), None);
        assert_eq!(chosen_message(&entries, 9), None);
    }

    #[test]
    fn notification_text_is_cut_at_a_character_boundary() {
        let mut title = [0u16; 64];
        fill_utf16(&mut title, &"a".repeat(100), INFO_TITLE_MAX);
        assert_eq!(title.iter().position(|u| *u == 0), Some(63));
        // A surrogate pair that would straddle the limit is dropped whole.
        let mut small = [0u16; 4];
        fill_utf16(&mut small, "ab\u{1F600}", 3);
        assert_eq!(small, [97, 98, 0, 0]);
        let mut tip = [0u16; 128];
        fill_utf16(&mut tip, "HerdCtrl", TIP_MAX);
        assert_eq!(String::from_utf16_lossy(&tip[..8]), "HerdCtrl");
        assert_eq!(tip[8], 0);
    }

    #[test]
    fn scaling_keeps_alpha_and_swaps_to_bgra() {
        // 2x2: opaque red, transparent, transparent, opaque red -> 1x1.
        let rgba = [255, 0, 0, 255, 9, 9, 9, 0, 9, 9, 9, 0, 255, 0, 0, 255];
        assert_eq!(scale_to_bgra(&rgba, 2, 2, 1), [0, 0, 255, 127]);
        // Same size: only the channel order changes.
        assert_eq!(scale_to_bgra(&[1, 2, 3, 4], 1, 1, 1), [3, 2, 1, 4]);
    }

    #[test]
    fn stop_event_sets_stop_requested() {
        let name = format!(r"Local\herdctrl-tray-test-{}", std::process::id());
        install_stop(&name).unwrap();
        assert!(!stop_requested());
        let wide_name = wide(&name);
        // SAFETY: NUL-terminated name; the handle is used and closed here.
        unsafe {
            let event = OpenEventW(EVENT_MODIFY_STATE, false, PCWSTR(wide_name.as_ptr())).unwrap();
            SetEvent(event).unwrap();
            let _ = windows::Win32::Foundation::CloseHandle(event);
        }
        assert!(stop_requested());
        let raw = STOP_EVENT.swap(0, Ordering::Relaxed);
        assert!(!STOP.load(Ordering::Relaxed));
        assert_ne!(raw, 0);
    }

    #[test]
    fn autostart_roundtrip_uses_the_isolated_root() {
        // Only with an isolated root; never touches the real Run key.
        let root = format!(r"Software\HerdCtrlTest\tray-{}", std::process::id());
        let _guard = IsolatedRoot::new(&root);
        let run = autostart_key(RUN_KEY);
        let approved = autostart_key(STARTUP_APPROVED_KEY);
        assert!(run.starts_with(&root));
        assert!(!autostart_enabled());
        set_autostart(true).unwrap();
        assert!(autostart_enabled());
        let command = registry::read_string(&run, AUTOSTART_VALUE)
            .unwrap()
            .unwrap();
        assert!(command.starts_with('"') && command.ends_with("\" --tray"));
        // A switch-off in Settings is cleared by turning it on again.
        registry::write_string(&approved, AUTOSTART_VALUE, "").unwrap();
        set_autostart(true).unwrap();
        assert_eq!(registry::read_binary(&approved, AUTOSTART_VALUE), Ok(None));
        set_autostart(false).unwrap();
        assert!(!autostart_enabled());
        assert_eq!(registry::read_string(&run, AUTOSTART_VALUE), Ok(None));
    }

    /// Points the registry root at a test key; on drop (also after a panic) deletes the key
    /// and restores the earlier value of the variable.
    struct IsolatedRoot {
        root: String,
        previous: Option<std::ffi::OsString>,
    }

    impl IsolatedRoot {
        fn new(root: &str) -> Self {
            let previous = std::env::var_os(registry::ROOT_ENV);
            std::env::set_var(registry::ROOT_ENV, root);
            Self {
                root: root.to_string(),
                previous,
            }
        }
    }

    impl Drop for IsolatedRoot {
        fn drop(&mut self) {
            let key = wide(&self.root);
            // SAFETY: NUL-terminated key below HKCU that only this test created.
            unsafe {
                let _ = windows::Win32::System::Registry::RegDeleteTreeW(
                    windows::Win32::System::Registry::HKEY_CURRENT_USER,
                    PCWSTR(key.as_ptr()),
                );
            }
            match &self.previous {
                Some(value) => std::env::set_var(registry::ROOT_ENV, value),
                None => std::env::remove_var(registry::ROOT_ENV),
            }
        }
    }
}
