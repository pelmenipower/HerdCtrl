//! Linux tray: StatusNotifierItem over ksni, notifications over D-Bus, X11 or GNOME
//! hotkeys, SIGTERM/SIGINT/SIGHUP stop and a `.desktop` autostart entry.
use super::{GlobalHotkeys, MenuEntry, MenuState, Message};
use crate::{
    core::config::Config,
    os::{gnome, Backend},
};
use ksni::{blocking::TrayMethods, menu::*, MenuItem};
use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, RecvTimeoutError, Sender},
    },
    time::Duration,
};

pub(super) enum Hotkeys {
    Gnome(gnome::hotkeys::Hotkeys),
    Global(GlobalHotkeys),
    Unavailable,
}

impl Hotkeys {
    pub(super) fn new(events: Sender<String>) -> Self {
        match Backend::detect() {
            Backend::Gnome => Self::Gnome(gnome::hotkeys::Hotkeys::new(events)),
            Backend::X11 => GlobalHotkeys::new(&events).map_or(Self::Unavailable, Self::Global),
            Backend::UnsupportedWayland => {
                let _ = events.send(
                    "Global hotkeys need GNOME 50 with the HerdCtrl extension, or an X11 session"
                        .into(),
                );
                Self::Unavailable
            }
        }
    }

    pub(super) fn configure(&mut self, config: &Config, notifier: &Notifier) {
        match self {
            Self::Gnome(hotkeys) => hotkeys.configure(&config.views),
            Self::Global(hotkeys) => hotkeys.configure(config, notifier),
            Self::Unavailable => {}
        }
    }

    pub(super) fn triggered(&self) -> Vec<usize> {
        match self {
            Self::Gnome(hotkeys) => {
                let mut result = Vec::new();
                while let Some(index) = hotkeys.take_trigger() {
                    result.push(index);
                }
                result
            }
            Self::Global(hotkeys) => hotkeys.triggered(),
            Self::Unavailable => Vec::new(),
        }
    }
}

/// Desktop notifications over the session bus; failures only go to stderr.
#[derive(Default)]
pub(super) struct Notifier(std::sync::OnceLock<Option<zbus::blocking::Connection>>);

impl Notifier {
    pub(super) fn show(&self, summary: &str, body: &str) {
        eprintln!("{summary}: {body}");
        let Some(connection) = self
            .0
            .get_or_init(|| zbus::blocking::Connection::session().ok())
        else {
            return;
        };
        let hints: HashMap<&str, zbus::zvariant::Value> = HashMap::new();
        let _ = connection.call_method(
            Some("org.freedesktop.Notifications"),
            "/org/freedesktop/Notifications",
            Some("org.freedesktop.Notifications"),
            "Notify",
            &(
                "HerdCtrl",
                0u32,
                "",
                summary,
                body,
                Vec::<&str>::new(),
                hints,
                6000i32,
            ),
        );
    }
}

struct KsniTray {
    state: MenuState,
    tx: Sender<Message>,
    icon: Vec<ksni::Icon>,
}

impl KsniTray {
    fn send(&self, message: Message) {
        let _ = self.tx.send(message);
    }
}

/// Underscores are mnemonic markers in D-Bus menus.
fn escape(label: &str) -> String {
    label.replace('_', "__")
}

impl ksni::Tray for KsniTray {
    fn id(&self) -> String {
        "herdctrl".into()
    }

    fn title(&self) -> String {
        "HerdCtrl".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        self.icon.clone()
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        self.send(Message::Edit);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        self.state
            .entries()
            .into_iter()
            .map(|entry| match entry {
                MenuEntry::Item {
                    label,
                    enabled,
                    message,
                } => StandardItem {
                    label: escape(&label),
                    enabled,
                    activate: Box::new(move |tray: &mut Self| {
                        if let Some(message) = message.clone() {
                            tray.send(message);
                        }
                    }),
                    ..Default::default()
                }
                .into(),
                MenuEntry::Check {
                    label,
                    checked,
                    enabled,
                    message,
                } => CheckmarkItem {
                    label: escape(&label),
                    checked,
                    enabled,
                    activate: Box::new(move |tray: &mut Self| tray.send(message.clone())),
                    ..Default::default()
                }
                .into(),
                MenuEntry::Separator => MenuItem::Separator,
            })
            .collect()
    }
}

/// The tray icon: a ksni service that rebuilds its menu from the `MenuState`.
pub(super) struct Icon(ksni::blocking::Handle<KsniTray>);

impl Icon {
    pub(super) fn spawn(
        state: MenuState,
        tx: Sender<Message>,
        _notifier: &Notifier,
    ) -> Result<Self, String> {
        KsniTray {
            state,
            tx,
            icon: icon(),
        }
        // Without a tray host (screen locked, AppIndicator extension off) wait for one to
        // appear instead of failing; ksni registers the icon when the watcher comes online.
        .assume_sni_available(true)
        .spawn()
        .map(Self)
        .map_err(|e| e.to_string())
    }

    pub(super) fn update(&self, change: impl FnOnce(&mut MenuState)) {
        self.0.update(|tray| change(&mut tray.state));
    }

    pub(super) fn shutdown(self) {
        self.0.shutdown().wait();
    }
}

fn icon() -> Vec<ksni::Icon> {
    let Ok(image) = eframe::icon_data::from_png_bytes(include_bytes!("../../assets/icon.png"))
    else {
        return Vec::new();
    };
    // StatusNotifierItem pixmaps are ARGB32 in network byte order.
    let data = image
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|[r, g, b, a]| [*a, *r, *g, *b])
        .collect();
    vec![ksni::Icon {
        width: image.width as i32,
        height: image.height as i32,
        data,
    }]
}

static STOP: AtomicBool = AtomicBool::new(false);

extern "C" fn request_stop(_signal: libc::c_int) {
    // Only an atomic store: everything else is unsafe inside a signal handler.
    STOP.store(true, Ordering::Relaxed);
}

/// SIGTERM, SIGINT and SIGHUP end the run loop through the normal shutdown.
fn handle_stop_signals() -> Result<(), String> {
    // SAFETY: the handler only stores to a lock-free atomic; the sigaction struct is
    // zeroed and fully set up before use. SA_RESTART keeps other threads' blocking
    // calls (zbus, global-hotkey, ksni) from failing with EINTR.
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = request_stop as extern "C" fn(libc::c_int) as libc::sighandler_t;
        action.sa_flags = libc::SA_RESTART;
        libc::sigemptyset(&mut action.sa_mask);
        for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
            if libc::sigaction(signal, &action, std::ptr::null_mut()) != 0 {
                return Err(std::io::Error::last_os_error().to_string());
            }
        }
    }
    Ok(())
}

pub(super) fn stop_requested() -> bool {
    STOP.load(Ordering::Relaxed)
}

/// Signal handlers need no name; `event` is the Windows stop event.
pub(super) fn install_stop(_event: &str) -> Result<(), String> {
    handle_stop_signals()
}

/// Waits at most 100 ms for the next message.
pub(super) fn idle(rx: &Receiver<Message>) -> Option<Message> {
    match rx.recv_timeout(Duration::from_millis(100)) {
        Ok(message) => Some(message),
        Err(RecvTimeoutError::Timeout) => None,
        Err(RecvTimeoutError::Disconnected) => unreachable!("the run loop holds a sender"),
    }
}

pub fn autostart_enabled() -> bool {
    autostart_path().is_ok_and(|path| path.exists())
}

fn autostart_path() -> Result<PathBuf, String> {
    let config = Config::path()?;
    let base = config
        .parent()
        .and_then(|p| p.parent())
        .ok_or("Invalid configuration path")?;
    Ok(base.join("autostart/herdctrl.desktop"))
}

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    let path = autostart_path()?;
    if !enabled {
        return match fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    }
    let executable = super::executable()?;
    let executable = executable.to_str().ok_or("Executable path is not UTF-8")?;
    fs::create_dir_all(path.parent().ok_or("Invalid autostart path")?)
        .map_err(|e| e.to_string())?;
    fs::write(&path, autostart_entry(executable)).map_err(|e| e.to_string())
}

fn autostart_entry(executable: &str) -> String {
    // Desktop Entry Exec quoting: escape ", `, $ and \ inside double quotes.
    let mut quoted = String::from('"');
    for ch in executable.chars() {
        if matches!(ch, '"' | '`' | '$' | '\\') {
            quoted.push('\\');
        }
        quoted.push(ch);
    }
    quoted.push('"');
    format!(
        "[Desktop Entry]\nType=Application\nName=HerdCtrl\nComment=Global hotkeys for HerdCtrl workspaces\nExec={quoted} --tray\nNoDisplay=true\nX-GNOME-Autostart-enabled=true\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::update;
    use std::sync::mpsc;

    #[test]
    fn escapes_menu_mnemonics() {
        assert_eq!(escape("dev_setup   Super+D"), "dev__setup   Super+D");
        let (tx, _rx) = mpsc::channel();
        let tray = KsniTray {
            state: MenuState {
                views: vec!["dev_setup".into()],
                autostart: false,
                update: Some(update::Version(0, 2, 0)),
                update_check: crate::tray::UpdateCheck::On,
            },
            tx,
            icon: Vec::new(),
        };
        use ksni::Tray as _;
        let labels: Vec<String> = tray
            .menu()
            .into_iter()
            .filter_map(|item| match item {
                MenuItem::Standard(i) => Some(i.label),
                MenuItem::Checkmark(i) => Some(i.label),
                _ => None,
            })
            .collect();
        assert_eq!(labels[0], "dev__setup");
        assert_eq!(labels.len(), 6);
    }

    #[test]
    fn menu_clicks_send_their_message() {
        let (tx, rx) = mpsc::channel();
        let mut tray = KsniTray {
            state: MenuState {
                views: vec!["a".into()],
                autostart: false,
                update: None,
                update_check: crate::tray::UpdateCheck::Off,
            },
            tx,
            icon: Vec::new(),
        };
        use ksni::Tray as _;
        for item in tray.menu() {
            match item {
                MenuItem::Standard(i) if i.label == "a" => (i.activate)(&mut tray),
                MenuItem::Checkmark(i) if i.label == "Start at login" => (i.activate)(&mut tray),
                _ => {}
            }
        }
        assert_eq!(rx.try_recv(), Ok(Message::Launch(0)));
        assert_eq!(rx.try_recv(), Ok(Message::Autostart(true)));
    }

    #[test]
    fn quotes_autostart_exec() {
        let entry = autostart_entry("/home/a b/$x/herd\"ctrl");
        assert!(entry.contains("Exec=\"/home/a b/\\$x/herd\\\"ctrl\" --tray\n"));
    }

    #[test]
    fn stop_signal_sets_flag() {
        handle_stop_signals().unwrap();
        // SAFETY: raising a signal whose handler was just installed.
        assert_eq!(unsafe { libc::raise(libc::SIGHUP) }, 0);
        assert!(stop_requested());
        STOP.store(false, Ordering::Relaxed);
        for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
            // SAFETY: restoring the default disposition.
            unsafe { libc::signal(signal, libc::SIG_DFL) };
        }
    }
}
