//! Background tray process: owns the global hotkeys and launches workspaces without
//! an editor window, so no renderer or GUI state stays resident.
use crate::{
    core::{
        config::Config,
        launcher::{self, Report},
        update::{self, State},
    },
    os::SUPER_LABEL,
};
use global_hotkey::{hotkey::HotKey, GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::AtomicBool,
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    thread,
    time::{Duration, Instant, SystemTime},
};

const TRAY_LOCK: &str = "tray";
pub const EDITOR_LOCK: &str = "editor";

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use self::windows as platform;
pub use platform::{autostart_enabled, set_autostart};
use platform::{idle, install_stop, stop_requested, Hotkeys, Icon, Notifier};

#[derive(Clone, Debug, PartialEq)]
enum Message {
    Launch(usize),
    Edit,
    Autostart(bool),
    Quit,
    /// Result of the one-shot `fetch_latest` thread.
    Checked(Result<update::Version, String>),
    /// The "Check for updates daily" checkmark.
    UpdateCheck(bool),
    /// The "Update to X…" item.
    Update,
    /// The updater thread could not open a terminal.
    UpdaterFailed(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum UpdateCheck {
    On,
    Off,
    /// `HERDCTRL_NO_UPDATE_CHECK` is set or `update.json` is invalid.
    Unavailable,
}

/// One tray menu row, the same on every platform.
#[derive(Clone, Debug, PartialEq)]
enum MenuEntry {
    /// `message: None` only for the disabled "No workspaces yet" row.
    Item {
        label: String,
        enabled: bool,
        message: Option<Message>,
    },
    Check {
        label: String,
        checked: bool,
        enabled: bool,
        message: Message,
    },
    Separator,
}

/// What the tray icon shows; the platform icon keeps one and rebuilds its menu from it.
#[derive(Clone, Debug, PartialEq)]
struct MenuState {
    /// Unescaped labels, indexed like `Config::views`.
    views: Vec<String>,
    autostart: bool,
    update: Option<update::Version>,
    update_check: UpdateCheck,
}

impl MenuState {
    fn entries(&self) -> Vec<MenuEntry> {
        menu_entries(&self.views, self.update, self.update_check, self.autostart)
    }
}

/// Rows in the order of the tray menu; platforms only translate them.
fn menu_entries(
    views: &[String],
    update: Option<update::Version>,
    check: UpdateCheck,
    autostart: bool,
) -> Vec<MenuEntry> {
    let mut entries: Vec<MenuEntry> = views
        .iter()
        .enumerate()
        .map(|(index, label)| MenuEntry::Item {
            label: label.clone(),
            enabled: true,
            message: Some(Message::Launch(index)),
        })
        .collect();
    if entries.is_empty() {
        entries.push(MenuEntry::Item {
            label: "No workspaces yet".into(),
            enabled: false,
            message: None,
        });
    }
    entries.push(MenuEntry::Separator);
    if let Some(version) = update {
        entries.push(MenuEntry::Item {
            label: update_label(version),
            enabled: true,
            message: Some(Message::Update),
        });
    }
    entries.extend([
        MenuEntry::Item {
            label: "Edit workspaces…".into(),
            enabled: true,
            message: Some(Message::Edit),
        },
        MenuEntry::Check {
            label: "Start at login".into(),
            checked: autostart,
            enabled: true,
            message: Message::Autostart(!autostart),
        },
        MenuEntry::Check {
            label: "Check for updates daily".into(),
            checked: check == UpdateCheck::On,
            enabled: check != UpdateCheck::Unavailable,
            message: Message::UpdateCheck(check != UpdateCheck::On),
        },
        MenuEntry::Separator,
        MenuEntry::Item {
            label: "Quit HerdCtrl".into(),
            enabled: true,
            message: Some(Message::Quit),
        },
    ]);
    entries
}

fn update_label(version: update::Version) -> String {
    format!("Update to {version}…")
}

/// The version to announce: available and not announced yet.
fn pending_notice(state: &State, available: Option<update::Version>) -> Option<update::Version> {
    available.filter(|v| state.notified.as_deref() != Some(v.to_string().as_str()))
}

/// A check may start: allowed, idle, past the back-off, and forced or due.
fn should_check(
    state: &State,
    running: bool,
    now: Instant,
    not_before: Instant,
    force: bool,
    unix_now: u64,
) -> bool {
    state.enabled && !running && now >= not_before && (force || update::due(state, unix_now))
}

/// Update bookkeeping owned by the run loop: the only writer of `update.json`.
struct Updates {
    path: Option<PathBuf>,
    /// `None` while checks are unavailable.
    state: Option<State>,
    running: bool,
    force: bool,
    not_before: Instant,
}

impl Updates {
    fn new(notifier: &Notifier) -> Self {
        // No file access at all when disabled by the environment.
        if update::disabled_by_env() {
            return Self::with_path(Err(String::new())).0;
        }
        let (updates, problem) = Self::with_path(State::path());
        if let Some(problem) = problem {
            notifier.show("Update check is off until re-enabled", &problem);
        }
        updates
    }

    /// Loads `update.json`; an invalid file leaves the checks off but clickable.
    fn with_path(path: Result<PathBuf, String>) -> (Self, Option<String>) {
        let mut updates = Self {
            path: None,
            state: None,
            running: false,
            force: false,
            not_before: Instant::now() + Duration::from_secs(60),
        };
        let path = match path {
            Ok(path) => path,
            Err(e) => return (updates, Some(e)),
        };
        updates.path = Some(path.clone());
        match State::load(&path) {
            Ok(state) => (updates.with_state(state), None),
            Err(e) => (updates, Some(e)),
        }
    }

    fn with_state(mut self, state: State) -> Self {
        self.state = Some(state);
        self
    }

    fn check(&self) -> UpdateCheck {
        match &self.state {
            // Invalid file: unchecked but active; a click writes a new file.
            None if self.path.is_some() => UpdateCheck::Off,
            None => UpdateCheck::Unavailable,
            Some(state) if state.enabled => UpdateCheck::On,
            Some(_) => UpdateCheck::Off,
        }
    }

    fn available(&self) -> Option<update::Version> {
        update::available(self.state.as_ref()?)
    }

    fn save(&self, notifier: &Notifier) {
        if let (Some(path), Some(state)) = (&self.path, &self.state) {
            if let Err(e) = state.store(path) {
                notifier.show("Update check setting not saved", &e);
            }
        }
    }

    /// Announces a version once, then remembers it.
    fn notify(&mut self, notifier: &Notifier) {
        let Some(state) = &self.state else { return };
        let Some(version) = pending_notice(state, self.available()) else {
            return;
        };
        notifier.show(
            &format!("HerdCtrl {version} is available"),
            "Update from the tray menu, or run herdctrl-update in a terminal.",
        );
        if let Some(state) = &mut self.state {
            state.notified = Some(version.to_string());
        }
        self.save(notifier);
    }

    fn start_check(&mut self, tx: &Sender<Message>) {
        self.running = true;
        self.force = false;
        let tx = tx.clone();
        thread::spawn(move || {
            let _ = tx.send(Message::Checked(update::fetch_latest()));
        });
    }

    /// Returns whether the result changed the state (worth saving and announcing).
    fn finish_check(&mut self, result: Result<update::Version, String>) -> bool {
        self.running = false;
        match result {
            Ok(version) => {
                if let Some(state) = &mut self.state {
                    state.checked_at = update::now();
                    state.latest = Some(version.to_string());
                }
                true
            }
            Err(e) => {
                eprintln!("Update check failed: {e}");
                self.not_before = Instant::now() + Duration::from_secs(3600);
                false
            }
        }
    }

    fn set_enabled(&mut self, enabled: bool, notifier: &Notifier) {
        if self.state.is_none() && self.path.is_some() {
            // Deliberately replaces the invalid file.
            self.state = Some(State {
                enabled,
                ..State::default()
            });
        }
        let Some(state) = &mut self.state else { return };
        state.enabled = enabled;
        if enabled {
            self.force = true;
            self.not_before = Instant::now();
        }
        self.save(notifier);
    }
}

/// FNV-1a, 64 bit: stable across Rust toolchains, unlike DefaultHasher.
fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// "herdctrl-{kind}-{:016x}.lock" over the bytes of the layouts path.
fn lock_name(kind: &str, config: &Path) -> String {
    format!(
        "herdctrl-{kind}-{:016x}.lock",
        fnv1a64(config.as_os_str().as_encoded_bytes())
    )
}

/// `Local\herdctrl-tray-<16 hex>`: the tray lock name without `.lock`.
fn stop_event_name(config: &Path) -> String {
    let lock = lock_name(TRAY_LOCK, config);
    format!(r"Local\{}", lock.trim_end_matches(".lock"))
}

/// Takes an exclusive per-session lock, or returns `None` if another process holds it.
/// Locks are per layouts file, so a separate configuration gets its own tray.
pub fn lock(kind: &str) -> Result<Option<File>, String> {
    let directory = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let name = lock_name(kind, &Config::path()?);
    let file = File::create(directory.join(name)).map_err(|e| e.to_string())?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(fs::TryLockError::WouldBlock) => Ok(None),
        Err(fs::TryLockError::Error(e)) => Err(e.to_string()),
    }
}

/// True while a tray process holds this layouts file's lock.
pub fn is_running() -> bool {
    matches!(lock(TRAY_LOCK), Ok(None))
}

/// Starts the tray process unless one is already running in this session.
pub fn ensure_running() -> Result<(), String> {
    if lock(TRAY_LOCK)?.is_none() {
        return Ok(());
    }
    spawn_self(&["--tray"])
}

/// The running binary may have been rebuilt; start the file that is there now.
fn executable() -> Result<PathBuf, String> {
    let path = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(path
        .to_str()
        .and_then(|s| s.strip_suffix(" (deleted)"))
        .map(PathBuf::from)
        .unwrap_or(path))
}

fn spawn_self(args: &[&str]) -> Result<(), String> {
    let mut child = crate::os::child_env::clean(&mut Command::new(executable()?))
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    thread::spawn(move || child.wait());
    Ok(())
}

pub fn run() -> Result<(), String> {
    let Some(_lock) = lock(TRAY_LOCK)? else {
        eprintln!("HerdCtrl is already running in the tray");
        return Ok(());
    };
    let path = Config::path()?;
    if let Err(e) = install_stop(&stop_event_name(&path)) {
        eprintln!("HerdCtrl: stop handler not installed: {e}");
    }
    let (tx, rx) = mpsc::channel();
    let (events, event_rx) = mpsc::channel();
    let (launches, launch_rx) = mpsc::channel();
    let mut hotkeys = Hotkeys::new(events.clone());
    let notifier = Notifier::default();
    let mut updates = Updates::new(&notifier);
    updates.notify(&notifier);
    // The loop keeps its own sender, so hotkeys keep running even if the icon fails.
    let icon = Icon::spawn(
        MenuState {
            views: Vec::new(),
            autostart: autostart_enabled(),
            update: updates.available(),
            update_check: updates.check(),
        },
        tx.clone(),
        &notifier,
    )
    .map_err(|e| notifier.show("Tray icon unavailable", &e))
    .ok();
    let mut config = Config::default();
    let mut stamp = None;
    let mut next_check = Instant::now();
    let mut autostart = autostart_enabled();
    loop {
        if stop_requested() {
            break;
        }
        if Instant::now() >= next_check {
            next_check = Instant::now() + Duration::from_secs(1);
            // The editor can toggle start at login too; keep the checkmark in step.
            let enabled = autostart_enabled();
            if enabled != autostart {
                autostart = enabled;
                if let Some(icon) = &icon {
                    icon.update(|state| state.autostart = enabled);
                }
            }
            if let Some(state) = &updates.state {
                if should_check(
                    state,
                    updates.running,
                    Instant::now(),
                    updates.not_before,
                    updates.force,
                    update::now(),
                ) {
                    updates.start_check(&tx);
                }
            }
            let current = modified(&path);
            if current != stamp {
                stamp = current;
                match Config::load(&path) {
                    Ok(loaded) => {
                        config = loaded;
                        hotkeys.configure(&config, &notifier);
                        let views = view_labels(&config);
                        if let Some(icon) = &icon {
                            icon.update(|state| state.views = views);
                        }
                    }
                    Err(e) => notifier.show("Workspaces could not be loaded", &e),
                }
            }
        }
        match idle(&rx) {
            Some(Message::Launch(index)) => launch(&config, index, &launches),
            Some(Message::Edit) => match lock(EDITOR_LOCK) {
                Ok(Some(_)) => {
                    if let Err(e) = spawn_self(&[]) {
                        notifier.show("Editor could not start", &e);
                    }
                }
                Ok(None) => notifier.show("HerdCtrl", "The workspace editor is already open"),
                Err(e) => notifier.show("Editor could not start", &e),
            },
            Some(Message::Autostart(enabled)) => {
                if let Err(e) = set_autostart(enabled) {
                    notifier.show("Start at login could not be changed", &e);
                }
                autostart = autostart_enabled();
                if let Some(icon) = &icon {
                    icon.update(|state| state.autostart = autostart);
                }
            }
            Some(Message::Checked(result)) => {
                if updates.finish_check(result) {
                    updates.save(&notifier);
                    updates.notify(&notifier);
                }
                refresh_update(&icon, &updates);
            }
            Some(Message::UpdateCheck(enabled)) => {
                updates.set_enabled(enabled, &notifier);
                refresh_update(&icon, &updates);
            }
            Some(Message::Update) => {
                let tx = tx.clone();
                // Application discovery and terminal detection block.
                thread::spawn(move || {
                    if let Err(e) = update::launch_updater() {
                        let _ = tx.send(Message::UpdaterFailed(e));
                    }
                });
            }
            Some(Message::UpdaterFailed(e)) => notifier.show("Updater could not start", &e),
            Some(Message::Quit) => break,
            None => {}
        }
        if stop_requested() {
            break;
        }
        for index in hotkeys.triggered() {
            launch(&config, index, &launches);
        }
        report(&event_rx, &launch_rx, &notifier);
    }
    // Dropping the hotkeys releases every grab before the tray disappears.
    drop(hotkeys);
    if let Some(icon) = icon {
        icon.shutdown();
    }
    Ok(())
}

fn refresh_update(icon: &Option<Icon>, updates: &Updates) {
    let (update, check) = (updates.available(), updates.check());
    if let Some(icon) = icon {
        icon.update(|state| {
            state.update = update;
            state.update_check = check;
        });
    }
}

fn launch(config: &Config, index: usize, events: &Sender<Report>) {
    if let Some(view) = config.views.get(index) {
        // The tray never aborts a launch, so its token stays unset.
        launcher::launch(
            view.clone(),
            events.clone(),
            Arc::new(AtomicBool::new(false)),
        );
    }
}

/// Successful placements stay quiet; anything else needs the user's attention.
fn report(events: &Receiver<String>, launches: &Receiver<Report>, notifier: &Notifier) {
    while let Ok(message) = events.try_recv() {
        notifier.show("HerdCtrl", &message);
    }
    while let Ok(report) = launches.try_recv() {
        // Placing is progress, not a result.
        if !report.outcome.is_final() {
            continue;
        }
        eprintln!("{report}");
        if !report.is_success() {
            notifier.show("HerdCtrl", &report.to_string());
        }
    }
}

fn modified(path: &PathBuf) -> Option<(SystemTime, u64)> {
    let metadata = fs::metadata(path).ok()?;
    Some((metadata.modified().ok()?, metadata.len()))
}

/// global-hotkey bindings, shared by X11 and Windows. The manager must live on the thread
/// that serves its events (the tray thread) and is dropped there.
struct GlobalHotkeys {
    manager: GlobalHotKeyManager,
    bindings: Vec<(HotKey, usize)>,
}

impl GlobalHotkeys {
    /// Err → sends "Global hotkeys unavailable: {e}" on `events`, returns None.
    fn new(events: &Sender<String>) -> Option<Self> {
        match GlobalHotKeyManager::new() {
            Ok(manager) => Some(Self {
                manager,
                bindings: Vec::new(),
            }),
            Err(e) => {
                let _ = events.send(format!("Global hotkeys unavailable: {e}"));
                None
            }
        }
    }

    fn configure(&mut self, config: &Config, notifier: &Notifier) {
        for (key, _) in self.bindings.drain(..) {
            let _ = self.manager.unregister(key);
        }
        for (index, view) in config.views.iter().enumerate() {
            if view.hotkey.trim().is_empty() {
                continue;
            }
            match view.hotkey.parse::<HotKey>() {
                Ok(key) if key.mods.is_empty() => notifier.show(
                    "HerdCtrl",
                    &format!(
                        "{} hotkey needs at least one modifier ({SUPER_LABEL}, Ctrl, Alt or Shift)",
                        view.name
                    ),
                ),
                Ok(key) => match self.manager.register(key) {
                    Ok(()) => self.bindings.push((key, index)),
                    Err(e) => notifier.show(
                        "HerdCtrl",
                        &format!("{} hotkey unavailable: {e}", view.name),
                    ),
                },
                Err(e) => notifier.show("HerdCtrl", &format!("{} hotkey invalid: {e}", view.name)),
            }
        }
    }

    fn triggered(&self) -> Vec<usize> {
        let mut result = Vec::new();
        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.state == HotKeyState::Pressed {
                result.extend(
                    self.bindings
                        .iter()
                        .filter(|(key, _)| key.id() == event.id)
                        .map(|(_, index)| *index),
                );
            }
        }
        result
    }
}

impl Drop for GlobalHotkeys {
    fn drop(&mut self) {
        for (key, _) in self.bindings.drain(..) {
            let _ = self.manager.unregister(key);
        }
    }
}

/// "name   hotkey" per view, no platform escaping.
fn view_labels(config: &Config) -> Vec<String> {
    config
        .views
        .iter()
        .map(|view| match shortcut_label(&view.hotkey) {
            Some(hotkey) => format!("{}   {hotkey}", view.name),
            None => view.name.clone(),
        })
        .collect()
}

/// `Super+Shift+KeyD` → `<SUPER_LABEL>+Shift+D`.
fn shortcut_label(hotkey: &str) -> Option<String> {
    let hotkey = hotkey.trim();
    if hotkey.is_empty() {
        return None;
    }
    Some(
        hotkey
            .split('+')
            .map(|part| match part {
                "Super" => SUPER_LABEL,
                _ => part
                    .strip_prefix("Key")
                    .or_else(|| part.strip_prefix("Digit"))
                    .filter(|rest| rest.len() == 1)
                    .unwrap_or(part),
            })
            .collect::<Vec<_>>()
            .join("+"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_hotkeys_readably() {
        assert_eq!(
            shortcut_label("Super+Shift+KeyD").as_deref(),
            Some(format!("{SUPER_LABEL}+Shift+D").as_str())
        );
        assert_eq!(
            shortcut_label("Control+Digit1").as_deref(),
            Some("Control+1")
        );
        assert_eq!(shortcut_label("Alt+F10").as_deref(), Some("Alt+F10"));
        assert_eq!(shortcut_label(" "), None);
    }

    #[test]
    fn view_labels_are_not_escaped() {
        let mut config = Config::default();
        config.views.push(crate::core::config::View {
            name: "dev_setup & co".into(),
            hotkey: "Super+KeyD".into(),
            zones: Vec::new(),
        });
        config.views.push(crate::core::config::View {
            name: "plain".into(),
            hotkey: String::new(),
            zones: Vec::new(),
        });
        assert_eq!(
            view_labels(&config),
            [format!("dev_setup & co   {SUPER_LABEL}+D"), "plain".into()]
        );
    }

    fn menu_labels(update: Option<update::Version>, check: UpdateCheck) -> Vec<(String, bool)> {
        menu_entries(&[], update, check, false)
            .into_iter()
            .filter_map(|entry| match entry {
                MenuEntry::Item { label, enabled, .. }
                | MenuEntry::Check { label, enabled, .. } => Some((label, enabled)),
                MenuEntry::Separator => None,
            })
            .collect()
    }

    #[test]
    fn menu_with_update_and_check() {
        let labels = menu_labels(Some(update::Version(0, 2, 0)), UpdateCheck::On);
        let names: Vec<_> = labels.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(
            names,
            [
                "No workspaces yet",
                "Update to 0.2.0…",
                "Edit workspaces…",
                "Start at login",
                "Check for updates daily",
                "Quit HerdCtrl"
            ]
        );
        assert!(!labels[0].1);
        assert!(labels[4].1);
    }

    #[test]
    fn menu_unavailable_greys_checkmark() {
        let labels = menu_labels(None, UpdateCheck::Unavailable);
        assert_eq!(labels.len(), 5);
        assert_eq!(labels[3], ("Check for updates daily".to_string(), false));
    }

    #[test]
    fn menu_rows_carry_their_messages() {
        let views = vec!["a".to_string(), "b".to_string()];
        let entries = menu_entries(&views, None, UpdateCheck::Off, true);
        assert_eq!(
            entries,
            [
                MenuEntry::Item {
                    label: "a".into(),
                    enabled: true,
                    message: Some(Message::Launch(0))
                },
                MenuEntry::Item {
                    label: "b".into(),
                    enabled: true,
                    message: Some(Message::Launch(1))
                },
                MenuEntry::Separator,
                MenuEntry::Item {
                    label: "Edit workspaces…".into(),
                    enabled: true,
                    message: Some(Message::Edit)
                },
                MenuEntry::Check {
                    label: "Start at login".into(),
                    checked: true,
                    enabled: true,
                    message: Message::Autostart(false)
                },
                MenuEntry::Check {
                    label: "Check for updates daily".into(),
                    checked: false,
                    enabled: true,
                    message: Message::UpdateCheck(true)
                },
                MenuEntry::Separator,
                MenuEntry::Item {
                    label: "Quit HerdCtrl".into(),
                    enabled: true,
                    message: Some(Message::Quit)
                },
            ]
        );
        let on = menu_entries(&[], Some(update::Version(1, 0, 0)), UpdateCheck::On, false);
        assert!(on.contains(&MenuEntry::Item {
            label: "Update to 1.0.0…".into(),
            enabled: true,
            message: Some(Message::Update)
        }));
        assert!(on.iter().any(|entry| matches!(
            entry,
            MenuEntry::Check {
                checked: true,
                message: Message::UpdateCheck(false),
                ..
            }
        )));
    }

    #[test]
    fn notice_once_per_version() {
        let v = update::Version(0, 2, 0);
        let mut state = State::default();
        assert_eq!(pending_notice(&state, Some(v)), Some(v));
        state.notified = Some("0.2.0".into());
        assert_eq!(pending_notice(&state, Some(v)), None);
        assert_eq!(pending_notice(&state, None), None);
    }

    #[test]
    fn check_planning() {
        let now = Instant::now();
        let mut state = State::default();
        assert!(should_check(&state, false, now, now, false, 1_000_000));
        assert!(!should_check(&state, true, now, now, false, 1_000_000));
        let later = now + Duration::from_secs(5);
        assert!(!should_check(&state, false, now, later, true, 1_000_000));
        state.checked_at = 1_000_000;
        assert!(!should_check(&state, false, now, now, false, 1_000_100));
        assert!(should_check(&state, false, now, now, true, 1_000_100));
        state.enabled = false;
        assert!(!should_check(&state, false, now, now, true, 9_000_000));
    }

    fn temp_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("herdctrl-tray-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("update.json")
    }

    #[test]
    fn invalid_update_file_is_off_but_active_and_replaced_on_click() {
        let path = temp_path("invalid");
        std::fs::write(&path, "{not json").unwrap();
        let (mut updates, problem) = Updates::with_path(Ok(path.clone()));
        assert!(problem.is_some());
        assert_eq!(updates.check(), UpdateCheck::Off);
        // No save without a state: the invalid file stays.
        updates.save(&Notifier::default());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{not json");
        updates.set_enabled(true, &Notifier::default());
        assert_eq!(updates.check(), UpdateCheck::On);
        assert_eq!(State::load(&path).unwrap(), State::default());
    }

    #[test]
    fn missing_path_is_unavailable() {
        let (updates, problem) = Updates::with_path(Err("x".into()));
        assert!(problem.is_some());
        assert_eq!(updates.check(), UpdateCheck::Unavailable);
    }

    #[test]
    fn failed_check_changes_nothing() {
        let (updates, _) = Updates::with_path(Ok(temp_path("fail")));
        let mut updates = updates;
        assert!(!updates.finish_check(Err("offline".into())));
        assert_eq!(updates.state.as_ref().unwrap().checked_at, 0);
        assert!(updates.finish_check(Ok(update::Version::parse("1.2.3").unwrap())));
        assert_eq!(
            updates.state.as_ref().unwrap().latest.as_deref(),
            Some("1.2.3")
        );
    }

    #[test]
    fn fnv1a_vectors() {
        assert_eq!(fnv1a64(b""), 0xcbf29ce484222325);
        assert_eq!(fnv1a64(b"a"), 0xaf63dc4c8601ec8c);
        assert_eq!(
            lock_name("tray", Path::new("/home/u/.config/herdctrl/layouts.json")),
            "herdctrl-tray-b7fc927f20e81cf5.lock"
        );
        assert_eq!(
            lock_name(
                "tray",
                Path::new(r"C:\Users\u\AppData\Local\herdctrl\layouts.json")
            ),
            "herdctrl-tray-ccdc360177fa2db2.lock"
        );
    }

    #[test]
    fn stop_event_is_the_tray_lock_name_without_the_extension() {
        assert_eq!(
            stop_event_name(Path::new(r"C:\Users\u\AppData\Local\herdctrl\layouts.json")),
            r"Local\herdctrl-tray-ccdc360177fa2db2"
        );
    }
}
