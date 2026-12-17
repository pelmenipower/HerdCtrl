//! The editor window: owns the state, composes the regions and runs every action.
use super::{
    actions::{self, Action, ActionState, WorkspaceInfo},
    app_picker::AppPicker,
    app_tile,
    canvas::{self, Canvas},
    command_palette::{self, CommandPalette, PaletteResult},
    event_log::{self, EventLog, Level},
    footer::{self, FooterModel, FooterStatus},
    header::{self, HeaderModel, LaunchState},
    hotkey_input::Recorder,
    identify::{Event as IdentifyEvent, Identification},
    inspector,
    launch_run::{LaunchRun, ZoneState},
    layout,
    navigation::{self, NavModel, Page},
    pages::{self, DisplaysModel, SettingsModel},
    sequence,
    theme::{self, Appearance},
    workspace::{self, FirstRunModel, Hint, TitleModel},
    zone_editor::{self, EditorModel},
};
use crate::{
    core::{
        applications::{self, InstalledApp},
        config::{Config, View},
        icons::{self as app_icons, AppIcon},
        launcher::{self, Outcome, Report},
        monitor::{sort_for_display, Monitor},
        update,
    },
    os::{self, Backend},
    tray,
};
use eframe::egui::{self, Frame, Rect, Theme, Ui, UiBuilder, Vec2};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        atomic::AtomicBool,
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    time::{Duration, Instant},
};

mod dialogs;
mod run;

pub struct Dashboard {
    config: Config,
    path: PathBuf,
    monitors: Vec<Monitor>,
    /// Why the last display query failed, e.g. a missing GNOME extension.
    display_error: Option<String>,
    monitor_rx: Receiver<Result<Vec<Monitor>, String>>,
    monitor_tx: Sender<Result<Vec<Monitor>, String>>,
    /// Reports of the current launch; every launch gets a new channel, so late reports of an
    /// aborted or earlier run cannot land on this one.
    reports: Receiver<Report>,
    run: Option<LaunchRun>,
    /// Workspace of `run` as it was launched; any later change ends the display of the run.
    run_snapshot: Option<String>,
    /// Token of the running launch; set by Abort.
    cancel: Option<Arc<AtomicBool>>,
    /// Time, summary and success of the last finished launch, for the footer.
    last_launch: Option<(String, String, bool)>,
    events: EventLog,
    show_log: bool,
    page: Page,
    palette: Option<CommandPalette>,
    selected_view: usize,
    selected_zone: Option<usize>,
    canvas: Canvas,
    backend: Backend,
    dirty: bool,
    close_dialog: bool,
    applications: Vec<InstalledApp>,
    applications_rx: Receiver<Vec<InstalledApp>>,
    applications_tx: Sender<Vec<InstalledApp>>,
    applications_loading: bool,
    /// Textures of application icons by app id; emptied on Refresh.
    icon_textures: HashMap<String, egui::TextureHandle>,
    /// Icons of the current discovery run; every run gets a new channel.
    icons_rx: Receiver<Vec<(String, AppIcon)>>,
    app_picker: Option<AppPicker>,
    /// Expand and focus the custom command of the selected zone once.
    open_advanced: bool,
    /// Focus the display chooser of the selected zone once ("Reassign").
    focus_display: bool,
    /// Focus the workspace name once (new workspace, rename).
    focus_name: bool,
    /// The overlay inspector was closed; a new zone selection opens it again.
    inspector_dismissed: bool,
    identification: Identification,
    identify_return_focus: bool,
    /// Workspace waiting for the delete confirmation.
    confirm_delete: Option<usize>,
    /// (workspace, zone) waiting for the delete confirmation.
    confirm_delete_zone: Option<(usize, usize)>,
    /// Widget that had the focus at the end of the previous frame; egui drops the focus on
    /// Esc before `update` runs, so the Esc chain must look at the frame before.
    focus_last_frame: Option<egui::Id>,
    /// A click or selection in the card or the sequence happened this frame.
    work_clicked: bool,
    hotkey_recorder: Recorder,
    appearance: Appearance,
    system_theme: Option<Theme>,
    reduced_motion: bool,
    theme_rx: Receiver<(Option<Theme>, bool)>,
    tray_running: bool,
    tray_checked: Instant,
    autostart: bool,
    /// Newer release found by the tray, read from update.json.
    update: Option<update::Version>,
    /// `None` in tests: they never read the machine's update.json.
    update_checked: Option<Instant>,
    update_tx: Sender<Result<(), String>>,
    update_rx: Receiver<Result<(), String>>,
}

impl Dashboard {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        config: Config,
        path: PathBuf,
        tray_error: Option<String>,
    ) -> Self {
        let mut app = Self::with_parts(&cc.egui_ctx, config, path, tray_error);
        let (theme_tx, theme_rx) = mpsc::channel();
        // Both queries can block (D-Bus on Linux), so they run on a worker.
        std::thread::spawn(move || {
            let _ = theme_tx.send((theme::system_theme(), os::accessibility::reduced_motion()));
        });
        app.theme_rx = theme_rx;
        app.update = load_update();
        app.update_checked = Some(Instant::now());
        app.refresh();
        app.refresh_applications(&cc.egui_ctx);
        app
    }

    /// Builds the editor state without starting display, application or theme workers.
    fn with_parts(
        ctx: &egui::Context,
        config: Config,
        path: PathBuf,
        tray_error: Option<String>,
    ) -> Self {
        theme::install(ctx);
        let appearance = theme::load_appearance();
        ctx.set_theme(appearance.theme(None));
        let (_, theme_rx) = mpsc::channel();
        let (_, reports) = mpsc::channel();
        let (monitor_tx, monitor_rx) = mpsc::channel();
        let (applications_tx, applications_rx) = mpsc::channel();
        let (_, icons_rx) = mpsc::channel();
        let (update_tx, update_rx) = mpsc::channel();
        let selected_zone = config
            .views
            .first()
            .and_then(|view| (!view.zones.is_empty()).then_some(0));
        let mut events = EventLog::default();
        events.push(Level::Info, "Ready");
        if let Some(e) = tray_error {
            events.push(Level::Err, format!("Tray could not start: {e}"));
        }
        Self {
            config,
            path,
            monitors: Vec::new(),
            display_error: None,
            monitor_rx,
            monitor_tx,
            reports,
            run: None,
            run_snapshot: None,
            cancel: None,
            last_launch: None,
            events,
            show_log: false,
            page: Page::Workspace,
            palette: None,
            backend: Backend::detect(),
            selected_view: 0,
            selected_zone,
            canvas: Canvas::default(),
            dirty: false,
            close_dialog: false,
            applications: Vec::new(),
            applications_rx,
            applications_tx,
            applications_loading: false,
            icon_textures: HashMap::new(),
            icons_rx,
            app_picker: None,
            open_advanced: false,
            focus_display: false,
            focus_name: false,
            inspector_dismissed: false,
            identification: Identification::default(),
            identify_return_focus: false,
            confirm_delete: None,
            confirm_delete_zone: None,
            focus_last_frame: None,
            work_clicked: false,
            hotkey_recorder: Recorder::default(),
            appearance,
            system_theme: None,
            reduced_motion: false,
            theme_rx,
            tray_running: tray::is_running(),
            tray_checked: Instant::now(),
            autostart: tray::autostart_enabled(),
            update: None,
            update_checked: None,
            update_tx,
            update_rx,
        }
    }

    fn refresh(&self) {
        let tx = self.monitor_tx.clone();
        let backend = self.backend;
        std::thread::spawn(move || {
            let _ = tx.send(backend.monitors());
        });
    }

    /// Starts discovery; the same worker loads the icons after sending the list.
    fn refresh_applications(&mut self, ctx: &egui::Context) {
        self.applications_loading = true;
        let tx = self.applications_tx.clone();
        let icons_tx = self.reset_icons();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let apps = applications::discover();
            let _ = tx.send(apps.clone());
            ctx.request_repaint();
            app_icons::load_all(&apps, |batch| {
                // An empty batch only asks whether the receiver is still there.
                let probe = batch.is_empty();
                let sent = icons_tx.send(batch).is_ok();
                if !probe {
                    ctx.request_repaint();
                }
                sent
            });
        });
    }

    /// Drops all icon textures and starts a new icon channel; a worker of an earlier run stops
    /// before its next icon because its receiver is gone.
    fn reset_icons(&mut self) -> Sender<Vec<(String, AppIcon)>> {
        self.icon_textures.clear();
        let (tx, rx) = mpsc::channel();
        self.icons_rx = rx;
        tx
    }

    fn is_running(&self) -> bool {
        self.run.as_ref().is_some_and(LaunchRun::is_running)
    }

    /// The zone shown in the inspector: the selection, if it still exists.
    fn valid_zone(&self) -> Option<usize> {
        let view = self.config.views.get(self.selected_view)?;
        self.selected_zone.filter(|index| *index < view.zones.len())
    }

    /// Why the selected workspace cannot launch, if it cannot.
    fn launch_blocker(&self) -> Option<&'static str> {
        let Some(view) = self.config.views.get(self.selected_view) else {
            return Some("Create a workspace first");
        };
        if self.monitors.is_empty() {
            Some("No displays available")
        } else if view.zones.is_empty() {
            Some("Draw a zone first")
        } else if view
            .zones
            .iter()
            .any(|zone| zone.application.is_none() && zone.command.trim().is_empty())
        {
            Some("Choose an application for each zone")
        } else {
            None
        }
    }

    /// Failed zones of the finished run of the selected workspace.
    fn retry_count(&self) -> usize {
        self.run
            .as_ref()
            .filter(|run| run.view == self.selected_view && !run.is_running())
            .map_or(0, |run| run.failed().len())
    }

    fn action_state(&self) -> ActionState {
        ActionState {
            workspaces: self
                .config
                .views
                .iter()
                .map(|view| WorkspaceInfo {
                    name: view.name.clone(),
                    hotkey: view.hotkey.clone(),
                })
                .collect(),
            selected: (self.selected_view < self.config.views.len()).then_some(self.selected_view),
            zones: self
                .config
                .views
                .get(self.selected_view)
                .map_or(0, |view| view.zones.len()),
            zone_selected: self.valid_zone(),
            launch_blocker: self.launch_blocker(),
            running: self.is_running(),
            failed: self.retry_count(),
            dirty: self.dirty,
            has_monitors: !self.monitors.is_empty(),
            identifying: self.identification.active(),
            drawing: self.canvas.drawing,
            snap: self.canvas.snap_enabled,
            autostart: self.autostart,
            tray_running: self.tray_running,
            update: self.update.is_some(),
            log_open: self.show_log,
            appearance: self.appearance,
        }
    }

    /// Whether the inspector wants to be open; below 1100 px a closed overlay stays closed
    /// until a zone is selected again.
    fn inspector_wanted(&self, window_width: f32) -> bool {
        self.page == Page::Workspace
            && self.valid_zone().is_some()
            && (window_width >= layout::OVERLAY_BELOW || !self.inspector_dismissed)
    }

    fn poll(&mut self, ctx: &egui::Context) {
        while let Some(event) = self.identification.poll() {
            match event {
                IdentifyEvent::Shown(labels) => {
                    if self.identify_return_focus {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    }
                    self.identify_return_focus = false;
                    self.events.push(
                        Level::Info,
                        format!(
                            "Display numbers shown for 5 seconds: {}",
                            labels
                                .iter()
                                .map(|label| format!("{} · {}", label.number, label.monitor))
                                .collect::<Vec<_>>()
                                .join(", ")
                        ),
                    );
                }
                IdentifyEvent::Finished(Ok(())) => {}
                IdentifyEvent::Finished(Err(error)) => self
                    .events
                    .push(Level::Err, format!("Could not identify displays: {error}")),
            }
        }
        while let Ok(applications) = self.applications_rx.try_recv() {
            self.applications = applications;
            self.applications_loading = false;
        }
        while let Ok(batch) = self.icons_rx.try_recv() {
            for (id, icon) in batch {
                let texture = ctx.load_texture(
                    format!("app-icon:{id}"),
                    app_tile::color_image(&icon),
                    egui::TextureOptions::LINEAR,
                );
                self.icon_textures.insert(id, texture);
            }
        }
        while let Ok(result) = self.monitor_rx.try_recv() {
            match result {
                Ok(mut monitors) => {
                    sort_for_display(&mut monitors);
                    self.monitors = monitors;
                    self.display_error = None;
                }
                Err(e) => {
                    self.monitors.clear();
                    self.events.push(Level::Err, e.clone());
                    self.display_error = Some(e);
                }
            }
        }
        while let Ok(report) = self.reports.try_recv() {
            self.apply_report(&report);
        }
        if self.cancel.is_some() && self.run.as_ref().is_some_and(|run| !run.is_running()) {
            self.cancel = None;
            self.finish_run();
        }
        while let Ok((system, reduced)) = self.theme_rx.try_recv() {
            self.system_theme = system;
            self.reduced_motion = reduced;
            theme::set_reduced_motion(ctx, reduced);
            ctx.set_theme(self.appearance.theme(self.system_theme));
        }
        if self.tray_checked.elapsed() > Duration::from_secs(2) {
            self.tray_checked = Instant::now();
            self.tray_running = tray::is_running();
            self.autostart = tray::autostart_enabled();
        }
        while let Ok(result) = self.update_rx.try_recv() {
            match result {
                Ok(()) => self
                    .events
                    .push(Level::Info, "Updater opened in a terminal"),
                Err(e) => self
                    .events
                    .push(Level::Err, format!("Updater could not start: {e}")),
            }
        }
        if self
            .update_checked
            .is_some_and(|at| at.elapsed() > Duration::from_secs(60))
        {
            self.update_checked = Some(Instant::now());
            self.update = load_update();
        }
        self.forget_changed_run();
    }

    /// Updates the run and writes the report to the event log. Only reports that change a
    /// zone are logged; an aborted zone has no entry of its own.
    fn apply_report(&mut self, report: &Report) {
        // Late reports of a deleted or forgotten run change nothing and are not logged.
        let Some(run) = &mut self.run else {
            return;
        };
        let before = Some(run.states.clone());
        run.apply(report);
        let (zone, after) = match (&before, &self.run) {
            (Some(before), Some(run)) => {
                let changed = before.iter().zip(&run.states).find(|(a, b)| a != b);
                if changed.is_none() {
                    return;
                }
                (
                    changed.and_then(|(_, state)| state.clone()),
                    Some(run.elapsed()),
                )
            }
            _ => (None, None),
        };
        let name = &report.name;
        let (level, text) = match (&report.outcome, report.zone) {
            (Outcome::Placing, _) => (Level::Run, format!("{name} placing…")),
            (Outcome::Arranged, _) => (
                Level::Ok,
                format!("{name} placed (window was already open)"),
            ),
            (Outcome::Opened, _) => {
                let seconds = match zone {
                    Some(ZoneState::Placed { after, .. }) => after,
                    _ => after.unwrap_or_default(),
                }
                .as_secs_f32();
                (Level::Ok, format!("{name} placed in {seconds:.1} s"))
            }
            (Outcome::Failed(e), _) if e == launcher::ABORTED => return,
            (Outcome::Failed(e), Some(_)) => (Level::Err, format!("{name}: {e}")),
            (Outcome::Failed(e), None) => (Level::Err, e.clone()),
        };
        self.events.push(level, text);
    }

    /// Ends the display of a finished run once its workspace is edited (K12).
    fn forget_changed_run(&mut self) {
        let Some(run) = self.run.as_ref().filter(|run| !run.is_running()) else {
            return;
        };
        let Some(snapshot) = &self.run_snapshot else {
            return;
        };
        let current = self.config.views.get(run.view).map(fingerprint);
        if current.as_ref() != Some(snapshot) {
            self.run = None;
            self.run_snapshot = None;
        }
    }

    fn escape(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let overlay = ctx.screen_rect().width() < layout::OVERLAY_BELOW;
        let state = EscapeState {
            recording: self.hotkey_recorder.is_recording(),
            palette: self.palette.is_some(),
            modal: self.close_dialog
                || self.confirm_delete.is_some()
                || self.confirm_delete_zone.is_some()
                || self.app_picker.is_some(),
            focused: self.focus_last_frame.is_some(),
            dragging: ctx.dragged_id().is_some(),
            overlay: overlay && self.inspector_wanted(ctx.screen_rect().width()),
            running: self.is_running(),
        };
        let target = escape_target(&state);
        if target != EscapeTarget::Nothing
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            match target {
                EscapeTarget::Dismiss => self.inspector_dismissed = true,
                EscapeTarget::Abort => actions.push(Action::Abort),
                EscapeTarget::Nothing => {}
            }
        }
    }
}

/// What a plain Esc press does when nothing else claims it (B9). Recorder, palette, modals,
/// focused widgets and drags handle Esc themselves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EscapeTarget {
    Nothing,
    /// Close the overlay inspector.
    Dismiss,
    /// Abort the running launch.
    Abort,
}

#[derive(Clone, Copy, Debug, Default)]
struct EscapeState {
    recording: bool,
    palette: bool,
    modal: bool,
    focused: bool,
    dragging: bool,
    overlay: bool,
    running: bool,
}

fn escape_target(state: &EscapeState) -> EscapeTarget {
    if state.recording || state.palette || state.modal || state.focused || state.dragging {
        EscapeTarget::Nothing
    } else if state.overlay {
        EscapeTarget::Dismiss
    } else if state.running {
        EscapeTarget::Abort
    } else {
        EscapeTarget::Nothing
    }
}

/// Zones whose display is not connected, grouped by display name in zone order.
fn missing_displays(view: &View, monitors: &[Monitor]) -> Vec<(String, Vec<usize>)> {
    let mut missing: Vec<(String, Vec<usize>)> = Vec::new();
    if monitors.is_empty() {
        return missing;
    }
    for (index, zone) in view.zones.iter().enumerate() {
        if monitors.iter().any(|monitor| monitor.name == zone.monitor) {
            continue;
        }
        match missing.iter_mut().find(|(name, _)| *name == zone.monitor) {
            Some((_, zones)) => zones.push(index),
            None => missing.push((zone.monitor.clone(), vec![index])),
        }
    }
    missing
}

/// The hint lines above the map.
fn workspace_hints(
    view: &View,
    monitors: &[Monitor],
    display_error: Option<&str>,
    feedback: Option<&str>,
) -> Vec<Hint> {
    let mut hints = Vec::new();
    if let Some(error) = display_error {
        hints.push(Hint::DisplayError(error.to_string()));
    }
    for (display, zones) in missing_displays(view, monitors) {
        hints.push(Hint::MissingDisplay { display, zones });
    }
    if canvas::has_overlaps(view) {
        hints.push(Hint::Overlap);
    }
    if let Some(text) = feedback {
        hints.push(Hint::Feedback(text.to_string()));
    }
    hints
}

/// Index of the workspace to select after removing the one at `removed`: the previous one, or 0.
fn selection_after_removal(removed: usize, remaining: usize) -> usize {
    if remaining == 0 {
        0
    } else {
        removed.saturating_sub(1).min(remaining - 1)
    }
}

/// Drops in-progress canvas state but keeps the user's snapping preference.
fn reset_canvas(canvas: &mut Canvas) {
    let snap_enabled = canvas.snap_enabled;
    *canvas = Canvas::default();
    canvas.snap_enabled = snap_enabled;
}

/// A workspace as text, to tell whether it changed since a launch.
fn fingerprint(view: &View) -> String {
    serde_json::to_string(view).unwrap_or_default()
}

/// A child `Ui` that fills `rect`, clipped to it.
fn region(ui: &mut Ui, rect: Rect, id: &'static str) -> Ui {
    let mut child = ui.new_child(UiBuilder::new().id_salt(id).max_rect(rect));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child
}

impl eframe::App for Dashboard {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ui(ctx);
    }
}

impl Dashboard {
    fn ui(&mut self, ctx: &egui::Context) {
        ctx.request_repaint_after(Duration::from_millis(100));
        self.poll(ctx);
        if self.run.as_ref().is_some_and(LaunchRun::placing) && !self.reduced_motion {
            // The placing pulse.
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        if self.dirty && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.close_dialog = true;
        }
        if !self.config.views.is_empty() {
            self.selected_view = self.selected_view.min(self.config.views.len() - 1);
        }
        if self.valid_zone().is_none() {
            self.selected_zone = None;
        }
        self.work_clicked = false;
        let mut actions = Vec::new();
        let modal_open = self.close_dialog
            || self.confirm_delete.is_some()
            || self.confirm_delete_zone.is_some()
            || self.app_picker.is_some();
        if !self.hotkey_recorder.is_recording() && !modal_open {
            if let Some(action) = actions::shortcut_action(ctx, &self.action_state()) {
                actions.push(action);
            }
        }
        self.escape(ctx, &mut actions);

        let p = theme::palette(ctx);
        let motion = theme::motion(ctx);
        let screen = ctx.screen_rect();
        let inspector_open = theme::animate(
            ctx,
            egui::Id::new("inspector-open"),
            self.inspector_wanted(screen.width()),
            motion.panel,
        );
        let log_open = theme::animate(ctx, egui::Id::new("log-open"), self.show_log, motion.panel);
        let regions = layout::regions(
            screen,
            inspector_open,
            log_open,
            event_log::wanted_height(&self.events),
        );
        let mut anchor = None;
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(p.bg_base))
            .show(ctx, |ui| {
                // Created in tab order: header, navigation, work area, inspector, log, footer.
                let header = header::show(
                    &mut region(ui, regions.header, "header"),
                    &HeaderModel {
                        tray_running: self.tray_running,
                        dirty: self.dirty,
                        update: self.update,
                        launch: match self.run.as_ref().filter(|run| run.is_running()) {
                            Some(run) => LaunchState::Running {
                                done: run.done(),
                                total: run.total(),
                            },
                            None => match self.launch_blocker() {
                                Some(reason) => LaunchState::Blocked(reason),
                                None => LaunchState::Ready,
                            },
                        },
                    },
                );
                anchor = Some(header.palette_anchor);
                actions.extend(header.actions);
                actions.extend(navigation::show(
                    &mut region(ui, regions.nav, "navigation"),
                    &NavModel {
                        workspaces: &self.config.views,
                        selected: self.selected_view,
                        page: self.page,
                    },
                ));
                self.work(ui, regions.work, &mut actions);
                if let Some(rect) = regions.inspector {
                    self.inspector(ui, rect, regions.inspector_overlay);
                }
                if let Some(rect) = regions.log {
                    event_log::show(&mut region(ui, rect, "log"), &self.events);
                }
                actions.extend(footer::show(
                    &mut region(ui, regions.footer, "footer"),
                    &self.footer_model(),
                ));
            });
        let state = self.action_state();
        if let (Some(palette), Some(anchor)) = (&mut self.palette, anchor) {
            match command_palette::show(ctx, palette, anchor, &state) {
                Some(PaletteResult::Run(action)) => {
                    self.palette = None;
                    actions.push(action);
                }
                Some(PaletteResult::Close) => self.palette = None,
                None => {}
            }
        }
        self.show_delete_workspace_dialog(ctx);
        self.show_delete_zone_dialog(ctx);
        self.show_close_dialog(ctx);
        self.show_app_picker(ctx);
        for action in actions {
            self.run(action, ctx);
        }
        self.focus_last_frame = ctx.memory(|memory| memory.focused());
    }

    fn footer_model(&self) -> FooterModel {
        let running = self.run.as_ref().filter(|run| run.is_running());
        let status = if let Some(run) = running {
            FooterStatus::Running {
                name: self
                    .config
                    .views
                    .get(run.view)
                    .map(|view| view.name.clone())
                    .unwrap_or_default(),
                done: run.done(),
                total: run.total(),
            }
        } else if self.dirty {
            FooterStatus::Unsaved
        } else if let Some((time, summary, ok)) = &self.last_launch {
            FooterStatus::Last {
                time: time.clone(),
                summary: summary.clone(),
                ok: *ok,
            }
        } else {
            FooterStatus::Ready
        };
        FooterModel {
            status,
            log_open: self.show_log,
            retry: self.retry_count(),
        }
    }

    /// The page in the work area.
    fn work(&mut self, ui: &mut Ui, rect: Rect, actions: &mut Vec<Action>) {
        let mut child = region(ui, rect, "work");
        match self.page {
            Page::Displays => actions.extend(pages::displays(
                &mut child,
                &DisplaysModel {
                    backend: self.backend,
                    monitors: &self.monitors,
                    display_error: self.display_error.as_deref(),
                    identifying: self.identification.active(),
                },
            )),
            Page::Settings => actions.extend(pages::settings(
                &mut child,
                &SettingsModel {
                    appearance: self.appearance,
                    snap: self.canvas.snap_enabled,
                    autostart: self.autostart,
                    layouts_path: &self.path,
                    version: &crate::cli::version_line(),
                    reduced_motion: self.reduced_motion,
                },
            )),
            Page::Workspace => self.workspace_page(&mut child, rect, actions),
        }
    }

    fn workspace_page(&mut self, ui: &mut Ui, rect: Rect, actions: &mut Vec<Action>) {
        let p = theme::palette(ui.ctx());
        ui.painter().rect_filled(rect, 0.0, p.bg_base);
        let index = self.selected_view;
        if self.config.views.get(index).is_none() {
            actions.extend(workspace::first_run(
                ui,
                &FirstRunModel {
                    backend: self.backend,
                    connected: self.display_error.is_none() && self.backend.supported(),
                    autostart: self.autostart,
                },
            ));
            return;
        }
        let hints = workspace_hints(
            &self.config.views[index],
            &self.monitors,
            self.display_error.as_deref(),
            self.canvas.feedback.as_deref(),
        );
        let reserved = self.monitors.iter().any(|monitor| {
            monitor
                .work_area
                .is_some_and(|area| area.width < monitor.width || area.height < monitor.height)
        });
        let mut body = ui.new_child(
            UiBuilder::new()
                .id_salt("workspace")
                .max_rect(rect.shrink2(Vec2::new(24.0, 16.0))),
        );
        body.set_clip_rect(rect.intersect(ui.clip_rect()));
        body.spacing_mut().item_spacing.y = 8.0;
        let selected_before = self.selected_zone;
        let focus_name = std::mem::take(&mut self.focus_name);
        let identifying = self.identification.active();
        let view = &mut self.config.views[index];
        let title = workspace::title_row(
            &mut body,
            TitleModel {
                name: &mut view.name,
                hotkey: &mut view.hotkey,
                recorder: &mut self.hotkey_recorder,
                focus_name,
                drawing: self.canvas.drawing,
                has_zones: !view.zones.is_empty(),
                has_monitors: !self.monitors.is_empty(),
                identifying,
            },
        );
        self.dirty |= title.changed;
        actions.extend(title.actions);
        actions.extend(workspace::hints(&mut body, &hints));

        let rest = body.available_rect_before_wrap();
        let zones = view.zones.len();
        // An empty workspace gets room for its call to action instead of the table.
        let (mut map, table) = workspace::split(rest, if zones == 0 { 3 } else { zones });
        let legend = reserved.then(|| {
            let line = Rect::from_min_max(egui::pos2(map.min.x, map.max.y - 22.0), map.max);
            map.max.y -= 22.0;
            line
        });
        self.canvas.status = match self.run.as_ref().filter(|run| run.view == index) {
            Some(run) => run.states.clone(),
            None => Vec::new(),
        };
        let mut map_ui = region(&mut body, map, "map");
        let previous_zones = view.zones.len();
        self.dirty |= self
            .canvas
            .show(&mut map_ui, &self.monitors, view, &mut self.selected_zone);
        let added_zone = (view.zones.len() > previous_zones).then(|| view.zones.len() - 1);
        if let Some(line) = legend {
            let mut legend_ui = region(&mut body, line, "map-legend");
            legend_ui.label(
                theme::text(theme::Role::Body, self.backend.reserved_area_hint())
                    .color(p.text_muted),
            );
        }
        let mut table_ui = region(&mut body, table, "sequence");
        let mut delete = self.canvas.delete_request.take();
        if zones == 0 {
            actions.extend(workspace::empty_zones(&mut table_ui));
        } else {
            let states: &[Option<ZoneState>] = match self.run.as_ref() {
                Some(run) if run.view == index => &run.states,
                _ => &[],
            };
            let reorder = !self.run.as_ref().is_some_and(LaunchRun::is_running);
            let output = sequence::show(
                &mut table_ui,
                index,
                &mut view.zones,
                &mut self.selected_zone,
                states,
                &self.monitors,
                reorder,
            );
            self.dirty |= output.changed;
            delete = delete.or(output.delete);
        }
        // A selection, or a click on the selected zone, opens a dismissed inspector again.
        let clicked_work = ui.ctx().input(|input| {
            input.pointer.primary_pressed()
                && input
                    .pointer
                    .interact_pos()
                    .is_some_and(|pos| map.contains(pos) || table.contains(pos))
        });
        if self.selected_zone.is_some() && (self.selected_zone != selected_before || clicked_work) {
            self.inspector_dismissed = false;
            // The same click must not count as "outside" for the overlay inspector.
            self.work_clicked = true;
        }
        if let Some(index) = added_zone {
            self.app_picker = Some(AppPicker::new(self.selected_view, index));
        }
        if let Some(zone) = delete {
            self.request_delete_zone(zone);
        }
    }

    fn inspector(&mut self, ui: &mut Ui, rect: Rect, overlay: bool) {
        let index = self.selected_view;
        let zone = self.valid_zone();
        let mut outcome = None;
        let outside = inspector::show(ui, rect, overlay, |ui| {
            let Some(zone_index) = zone else {
                return;
            };
            let Some(view) = self.config.views.get_mut(index) else {
                return;
            };
            outcome = Some(zone_editor::edit(
                ui,
                EditorModel {
                    view: index,
                    index: zone_index,
                    zone: &mut view.zones[zone_index],
                    monitors: &self.monitors,
                    applications: &self.applications,
                    applications_loading: self.applications_loading,
                    open_advanced: std::mem::take(&mut self.open_advanced),
                    focus_display: std::mem::take(&mut self.focus_display),
                    overlay,
                    icons: &self.icon_textures,
                },
            ));
        });
        if outside && !self.work_clicked {
            self.inspector_dismissed = true;
        }
        let Some(outcome) = outcome else {
            return;
        };
        self.dirty |= outcome.changed;
        if outcome.close {
            self.inspector_dismissed = true;
        }
        if outcome.choose_application {
            if let Some(zone) = zone {
                self.app_picker = Some(AppPicker::new(index, zone));
            }
        }
        if outcome.delete {
            if let Some(zone) = zone {
                self.request_delete_zone(zone);
            }
        }
    }
}

#[cfg(test)]
mod interactions;
#[cfg(test)]
mod snapshots;

/// Newer release from update.json; an unreadable file counts as no update.
fn load_update() -> Option<update::Version> {
    let path = update::State::path().ok()?;
    update::available(&update::State::load(&path).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::config::Zone;

    fn escape(f: impl FnOnce(&mut EscapeState)) -> EscapeTarget {
        let mut state = EscapeState::default();
        f(&mut state);
        escape_target(&state)
    }

    #[test]
    fn escape_goes_to_the_innermost_claim_before_it_aborts() {
        assert_eq!(escape(|_| {}), EscapeTarget::Nothing);
        assert_eq!(escape(|s| s.running = true), EscapeTarget::Abort);
        assert_eq!(escape(|s| s.overlay = true), EscapeTarget::Dismiss);
        assert_eq!(
            escape(|s| {
                s.overlay = true;
                s.running = true;
            }),
            EscapeTarget::Dismiss
        );
        for claim in [
            |s: &mut EscapeState| s.recording = true,
            |s: &mut EscapeState| s.palette = true,
            |s: &mut EscapeState| s.modal = true,
            |s: &mut EscapeState| s.focused = true,
            |s: &mut EscapeState| s.dragging = true,
        ] {
            assert_eq!(
                escape(|s| {
                    s.overlay = true;
                    s.running = true;
                    claim(s);
                }),
                EscapeTarget::Nothing
            );
        }
    }

    fn view(monitors: &[&str]) -> View {
        let zone = |monitor: &str| -> Zone {
            serde_json::from_value(serde_json::json!({
                "name": "Z", "monitor": monitor,
                "bounds": {"x": 0.0, "y": 0.0, "width": 1.0, "height": 1.0}
            }))
            .unwrap()
        };
        View {
            name: "W".into(),
            hotkey: String::new(),
            zones: monitors.iter().map(|name| zone(name)).collect(),
        }
    }

    fn display(name: &str) -> Monitor {
        Monitor {
            name: name.into(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            scale: 1.0,
            work_area: None,
        }
    }

    #[test]
    fn missing_displays_group_zones_per_display() {
        let workspace = view(&["DP-1", "DP-9", "DP-8", "DP-9"]);
        assert_eq!(
            missing_displays(&workspace, &[display("DP-1")]),
            vec![
                ("DP-9".to_string(), vec![1, 3]),
                ("DP-8".to_string(), vec![2])
            ]
        );
        // Without any display nothing is "missing": the display error says it.
        assert!(missing_displays(&workspace, &[]).is_empty());
    }

    #[test]
    fn hints_list_error_missing_display_overlap_and_feedback_in_that_order() {
        // Both zones sit on DP-9 over each other.
        let workspace = view(&["DP-9", "DP-9"]);
        let hints = workspace_hints(
            &workspace,
            &[display("DP-1")],
            Some("No bridge"),
            Some("Hi"),
        );
        assert_eq!(
            hints,
            vec![
                Hint::DisplayError("No bridge".into()),
                Hint::MissingDisplay {
                    display: "DP-9".into(),
                    zones: vec![0, 1]
                },
                Hint::Overlap,
                Hint::Feedback("Hi".into()),
            ]
        );
        assert!(workspace_hints(&view(&[]), &[], None, None).is_empty());
    }

    #[test]
    fn selects_previous_workspace_after_removal() {
        assert_eq!(selection_after_removal(0, 0), 0);
        assert_eq!(selection_after_removal(0, 3), 0);
        assert_eq!(selection_after_removal(1, 1), 0);
        assert_eq!(selection_after_removal(2, 3), 1);
        assert_eq!(selection_after_removal(3, 3), 2);
    }
}
