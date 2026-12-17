//! Runs every action of the editor. Header, navigation, toolbar, footer, palette and shortcuts
//! only produce `Action`s; the state changes happen here.
use super::*;
use crate::ui::hotkey_input;
use global_hotkey::hotkey::HotKey;
use std::sync::atomic::Ordering;

/// Tooltip text for actions that are not possible during a launch (K12).
const WAIT_FOR_LAUNCH: &str = "Wait for the launch to finish or abort it";

impl Dashboard {
    pub(super) fn run(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::NewWorkspace => self.new_view(),
            Action::DuplicateWorkspace => {
                if let Some(index) = self.config.duplicate_view(self.selected_view) {
                    self.select_view(index);
                    self.dirty = true;
                }
            }
            Action::RenameWorkspace => {
                if self.selected_view < self.config.views.len() {
                    self.page = Page::Workspace;
                    self.focus_name = true;
                }
            }
            Action::DeleteWorkspace => {
                if self.is_running() {
                    self.events.push(Level::Info, WAIT_FOR_LAUNCH);
                } else if self.selected_view < self.config.views.len() {
                    self.confirm_delete = Some(self.selected_view);
                }
            }
            Action::SelectWorkspace(index) => {
                if index < self.config.views.len() {
                    if index != self.selected_view {
                        self.select_view(index);
                    }
                    self.page = Page::Workspace;
                }
            }
            Action::Launch => {
                if self.launch_blocker().is_none() && !self.is_running() {
                    self.launch(self.selected_view, None);
                }
            }
            Action::Abort => self.abort(),
            Action::RetryFailed => {
                if let Some(run) = self.run.as_ref().filter(|run| !run.is_running()) {
                    let (view, zones) = (run.view, run.failed());
                    self.launch(view, Some(zones));
                }
            }
            Action::Save => self.save(),
            Action::DrawZone => {
                self.page = Page::Workspace;
                self.canvas.drawing = !self.canvas.drawing;
            }
            Action::AlignEdges => {
                if let Some(view) = self.config.views.get_mut(self.selected_view) {
                    self.dirty |= self.canvas.align(view);
                }
            }
            Action::Identify => {
                if self.identification.active() {
                    self.identification.stop();
                } else {
                    self.identify_return_focus =
                        ctx.input(|input| input.viewport().focused.unwrap_or(false));
                    self.identification
                        .start(self.backend, self.monitors.clone());
                }
            }
            Action::RefreshDisplays => {
                self.identification.stop();
                self.refresh();
            }
            Action::DeleteZone => {
                if let Some(zone) = self.valid_zone() {
                    self.request_delete_zone(zone);
                }
            }
            Action::ChooseApplication => {
                if let Some(zone) = self.valid_zone() {
                    self.app_picker = Some(AppPicker::new(self.selected_view, zone));
                }
            }
            Action::ReassignZone(zone) => {
                self.selected_zone = Some(zone);
                self.page = Page::Workspace;
                self.inspector_dismissed = false;
                self.focus_display = true;
            }
            Action::RecordHotkey => {
                if self.selected_view < self.config.views.len() {
                    self.page = Page::Workspace;
                    self.hotkey_recorder.start();
                }
            }
            Action::ToggleEventLog => self.show_log = !self.show_log,
            Action::ShowWorkspace => self.page = Page::Workspace,
            Action::ShowDisplays => self.page = Page::Displays,
            Action::ShowSettings => self.page = Page::Settings,
            Action::ToggleSnap => self.canvas.snap_enabled = !self.canvas.snap_enabled,
            Action::ToggleAutostart => self.set_autostart(!self.autostart),
            Action::SetAppearance(appearance) => {
                self.appearance = appearance;
                ctx.set_theme(appearance.theme(self.system_theme));
                // Tests never write the user's ui.json.
                let stored = if cfg!(test) {
                    Ok(())
                } else {
                    theme::store_appearance(appearance)
                };
                if let Err(e) = stored {
                    self.events
                        .push(Level::Err, format!("Appearance not saved: {e}"));
                }
            }
            Action::StartTray => {
                // Tests never start a real tray.
                let started = if cfg!(test) {
                    Ok(())
                } else {
                    tray::ensure_running()
                };
                if let Err(e) = started {
                    self.events
                        .push(Level::Err, format!("Tray could not start: {e}"));
                }
                self.tray_checked = Instant::now() - Duration::from_secs(10);
            }
            Action::UpdateNow => {
                // launch_updater blocks (app scan, terminal probe): worker only.
                if !cfg!(test) {
                    let tx = self.update_tx.clone();
                    std::thread::spawn(move || {
                        let _ = tx.send(update::launch_updater());
                    });
                }
            }
            Action::ReleaseNotes => {
                if let (Some(version), false) = (self.update, cfg!(test)) {
                    if let Err(e) = update::open_release_notes(version) {
                        self.events
                            .push(Level::Err, format!("Release notes could not open: {e}"));
                    }
                }
            }
            Action::OpenPalette => {
                self.palette = match self.palette {
                    Some(_) => None,
                    None => Some(CommandPalette::new()),
                };
            }
        }
    }

    fn set_autostart(&mut self, enabled: bool) {
        // Tests never touch the user's autostart entry.
        let result = if cfg!(test) {
            Ok(())
        } else {
            tray::set_autostart(enabled)
        };
        match result {
            Ok(()) => self.autostart = enabled,
            Err(e) => self
                .events
                .push(Level::Err, format!("Start at login not changed: {e}")),
        }
    }

    pub(super) fn select_view(&mut self, index: usize) {
        self.selected_view = index;
        self.selected_zone = self
            .config
            .views
            .get(index)
            .and_then(|view| (!view.zones.is_empty()).then_some(0));
        self.inspector_dismissed = false;
        self.hotkey_recorder = Recorder::default();
        self.app_picker = None;
        reset_canvas(&mut self.canvas);
    }

    fn new_view(&mut self) {
        self.config.views.push(View {
            name: format!("Workspace {}", self.config.views.len() + 1),
            hotkey: String::new(),
            zones: Vec::new(),
        });
        self.select_view(self.config.views.len() - 1);
        self.page = Page::Workspace;
        self.canvas.drawing = true;
        self.focus_name = true;
        self.dirty = true;
    }

    pub(super) fn delete_view(&mut self, index: usize) {
        if index >= self.config.views.len() {
            return;
        }
        self.config.views.remove(index);
        self.run = None;
        self.select_view(selection_after_removal(index, self.config.views.len()));
        self.dirty = true;
    }

    /// Asks before a zone goes; not possible while a launch runs, because its states are
    /// indexed by zone.
    pub(super) fn request_delete_zone(&mut self, zone: usize) {
        if self.is_running() {
            self.events.push(Level::Info, WAIT_FOR_LAUNCH);
        } else {
            self.confirm_delete_zone = Some((self.selected_view, zone));
        }
    }

    pub(super) fn delete_zone(&mut self, view_index: usize, zone: usize) {
        let Some(view) = self.config.views.get_mut(view_index) else {
            return;
        };
        if zone >= view.zones.len() {
            return;
        }
        view.zones.remove(zone);
        self.selected_zone = None;
        self.dirty = true;
        self.run = None;
        if self
            .app_picker
            .as_ref()
            .is_some_and(|picker| picker.view == view_index)
        {
            self.app_picker = None;
        }
        reset_canvas(&mut self.canvas);
    }

    /// Starts `zones` of workspace `view` (all when `None`) with a new channel and token.
    fn launch(&mut self, view: usize, zones: Option<Vec<usize>>) {
        let Some(source) = self.config.views.get(view) else {
            return;
        };
        let launched = zones.unwrap_or_else(|| (0..source.zones.len()).collect());
        if launched.is_empty() {
            return;
        }
        let mut subset = source.clone();
        subset.zones = launched
            .iter()
            .filter_map(|index| source.zones.get(*index).cloned())
            .collect();
        let count = subset.zones.len();
        self.events.push(
            Level::Run,
            format!(
                "Launching {} · {count} zone{}",
                source.name,
                if count == 1 { "" } else { "s" }
            ),
        );
        self.run = Some(LaunchRun::new(view, source.zones.len(), launched));
        self.run_snapshot = Some(fingerprint(source));
        // A new channel and token per launch: reports and an abort of an earlier run
        // cannot reach this one.
        let (tx, rx) = mpsc::channel();
        self.reports = rx;
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel = Some(cancel.clone());
        launcher::launch(subset, tx, cancel);
    }

    /// Stops waiting for windows. Started programs keep running and nothing is moved afterwards.
    fn abort(&mut self) {
        if let Some(cancel) = self.cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        if self.run.as_ref().is_some_and(LaunchRun::is_running) {
            if let Some(run) = &mut self.run {
                run.abort();
            }
            self.events.push(
                Level::Info,
                "Launch aborted. Started programs keep running.",
            );
            self.finish_run();
        }
    }

    /// Records the end of a launch for the footer and the event log.
    pub(super) fn finish_run(&mut self) {
        let Some(run) = &self.run else {
            return;
        };
        let (summary, ok) = (run.summary(), run.failed().is_empty());
        self.events
            .push(if ok { Level::Ok } else { Level::Err }, summary.clone());
        self.last_launch = Some((os::clock::local_hms(), summary, ok));
    }

    pub(super) fn save(&mut self) {
        for view in &self.config.views {
            if !view.hotkey.trim().is_empty() && view.hotkey.parse::<HotKey>().is_err() {
                self.events.push(
                    Level::Err,
                    format!(
                        "Invalid hotkey for {}. Example: Super+Shift+KeyD",
                        view.name
                    ),
                );
                self.show_log = true;
                return;
            }
            if !view.hotkey.trim().is_empty() && !hotkey_input::has_modifier(&view.hotkey) {
                self.events.push(
                    Level::Err,
                    format!(
                        "Hotkey for {} needs at least one modifier ({}, Ctrl, Alt or Shift)",
                        view.name,
                        os::SUPER_LABEL
                    ),
                );
                self.show_log = true;
                return;
            }
        }
        match self.config.save(&self.path) {
            Ok(()) => {
                self.dirty = false;
                // The tray reloads the file and rebinds the hotkeys; restart it if it was quit.
                // Tests never start a real tray for the user's workspaces.
                let tray = if cfg!(test) {
                    Ok(())
                } else {
                    tray::ensure_running()
                };
                match tray {
                    Ok(()) => self.events.push(
                        Level::Info,
                        "Workspaces saved. The tray applies the hotkeys.",
                    ),
                    Err(e) => {
                        self.events.push(
                            Level::Err,
                            format!(
                                "Workspaces saved, but the tray could not start, so hotkeys are inactive: {e}"
                            ),
                        );
                        self.show_log = true;
                    }
                }
                self.tray_checked = Instant::now() - Duration::from_secs(10);
            }
            Err(e) => {
                self.events.push(Level::Err, format!("Save failed: {e}"));
                self.show_log = true;
            }
        }
    }
}
