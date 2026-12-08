//! Windows tray. Stub until the real icon, notifications and autostart land: the hotkeys
//! already work, everything else reports that it is not implemented yet.
use super::{GlobalHotkeys, MenuState, Message};
use crate::core::config::Config;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, Sender},
    },
    time::Duration,
};

#[derive(Default)]
pub(super) struct Notifier(());

impl Notifier {
    pub(super) fn show(&self, summary: &str, body: &str) {
        eprintln!("{summary}: {body}");
    }
}

/// Never constructed while `spawn` fails; the real icon replaces this.
#[allow(dead_code)]
pub(super) struct Icon;

impl Icon {
    pub(super) fn spawn(
        state: MenuState,
        _tx: Sender<Message>,
        _notifier: &Notifier,
    ) -> Result<Self, String> {
        let _ = state.entries();
        Err("Tray icon is not implemented on this platform yet".into())
    }

    #[allow(dead_code)]
    pub(super) fn update(&self, _change: impl FnOnce(&mut MenuState)) {}

    #[allow(dead_code)]
    pub(super) fn shutdown(self) {}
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

pub(super) fn install_stop(_event: &str) -> Result<(), String> {
    Ok(())
}

pub(super) fn stop_requested() -> bool {
    STOP.load(Ordering::Relaxed)
}

pub(super) fn idle(rx: &Receiver<Message>) -> Option<Message> {
    rx.recv_timeout(Duration::from_millis(100)).ok()
}

pub fn autostart_enabled() -> bool {
    false
}

pub fn set_autostart(_enabled: bool) -> Result<(), String> {
    Err("Start at login is not implemented on this platform yet".into())
}
