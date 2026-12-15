use super::{applications, config::View};
use crate::os::{process, Backend, Window};
use std::{
    collections::{HashMap, HashSet},
    fmt,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::Sender,
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

#[cfg(all(test, target_os = "linux"))]
mod gnome_tests;
#[cfg(all(test, target_os = "linux"))]
mod linux_matching_tests;
#[cfg(all(test, target_os = "linux"))]
mod x11_tests;

// Serialize view runs on a worker so rapid repeated clicks cannot spawn duplicates.
static VIEW_RUN: std::sync::Mutex<()> = std::sync::Mutex::new(());
mod matching;

/// Failure text of zones a launch was aborted before it placed them.
pub const ABORTED: &str = "Aborted";

/// One result of a workspace launch. `zone` indexes the launched workspace's zones; `None`
/// concerns the whole workspace.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub zone: Option<usize>,
    pub name: String,
    pub outcome: Outcome,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Not final: the zone's window is being searched for and placed.
    Placing,
    /// An already open window was moved into the zone.
    Arranged,
    /// A new window was opened and placed.
    Opened,
    Failed(String),
}

impl Outcome {
    /// Every outcome but `Placing` ends its zone.
    pub fn is_final(&self) -> bool {
        !matches!(self, Self::Placing)
    }
}

impl Report {
    fn view(error: String) -> Self {
        Self {
            zone: None,
            name: String::new(),
            outcome: Outcome::Failed(error),
        }
    }

    fn zone(index: usize, name: &str, outcome: Outcome) -> Self {
        Self {
            zone: Some(index),
            name: name.into(),
            outcome,
        }
    }

    pub fn is_success(&self) -> bool {
        !matches!(self.outcome, Outcome::Failed(_))
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match &self.outcome {
            Outcome::Placing => "placing…",
            Outcome::Arranged => "existing window arranged",
            Outcome::Opened => "positioned",
            Outcome::Failed(error) => error,
        };
        if self.zone.is_some() {
            write!(f, "{}: {text}", self.name)
        } else {
            f.write_str(text)
        }
    }
}

/// Every zone of the view ended as aborted.
fn aborted_reports(view: &View) -> Vec<Report> {
    view.zones
        .iter()
        .enumerate()
        .map(|(index, zone)| Report::zone(index, &zone.name, Outcome::Failed(ABORTED.into())))
        .collect()
}

/// Launches the view on a worker. Setting `cancel` ends the launch at the next checkpoint:
/// nothing is started or moved after that and every open zone reports `ABORTED`. Programs
/// that already started are never ended.
pub fn launch(view: View, events: Sender<Report>, cancel: Arc<AtomicBool>) {
    let backend = Backend::detect();
    thread::spawn(move || {
        let _view_run = VIEW_RUN.lock().unwrap_or_else(|error| error.into_inner());
        let cancel = &*cancel;
        let abort_all = |events: &Sender<Report>| {
            for report in aborted_reports(&view) {
                let _ = events.send(report);
            }
        };
        if cancel.load(Ordering::Relaxed) {
            abort_all(&events);
            return;
        }
        let apps = if view
            .zones
            .iter()
            .any(|zone| zone.application.is_some() || zone.run_in_terminal)
        {
            let packaged = view.zones.iter().any(|zone| {
                zone.application
                    .as_ref()
                    .is_some_and(|app| applications::is_packaged_id(&app.id))
            });
            applications::discover_for_launch(packaged)
        } else {
            Vec::new()
        };
        if cancel.load(Ordering::Relaxed) {
            abort_all(&events);
            return;
        }
        let monitors = match backend.monitors() {
            Ok(monitors) => monitors,
            Err(error) => {
                let _ = events.send(Report::view(error));
                return;
            }
        };
        if cancel.load(Ordering::Relaxed) {
            abort_all(&events);
            return;
        }
        let windows = match backend.windows() {
            Ok(windows) => windows,
            Err(error) => {
                let _ = events.send(Report::view(error));
                return;
            }
        };
        if cancel.load(Ordering::Relaxed) {
            abort_all(&events);
            return;
        }
        let initial: HashSet<_> = windows.iter().map(|window| window.id.clone()).collect();
        let claimed = std::sync::Mutex::new(HashSet::new());
        let roots = std::sync::Mutex::new(HashMap::new());
        let selections: Vec<_> = view
            .zones
            .iter()
            .map(|zone| select_app(zone, &apps))
            .collect();
        let app_locks: HashMap<String, std::sync::Mutex<()>> = app_lock_keys(
            selections
                .iter()
                .map(|selection| selection.as_ref().ok()?.as_ref())
                .map(|app| app.map(|app| app.application.id.as_str())),
        )
        .into_iter()
        .map(|key| (key, std::sync::Mutex::new(())))
        .collect();
        let run = Run {
            backend,
            initial: &initial,
            claimed: &claimed,
            roots: &roots,
            cancel,
        };
        thread::scope(|scope| {
            for (index, (zone, selection)) in view.zones.into_iter().zip(selections).enumerate() {
                let Some(monitor) = monitors
                    .iter()
                    .find(|monitor| monitor.name == zone.monitor)
                    .cloned()
                else {
                    let _ = events.send(Report::zone(
                        index,
                        &zone.name,
                        Outcome::Failed(format!("display {} is disconnected", zone.monitor)),
                    ));
                    continue;
                };
                let selected_app = match selection {
                    Ok(app) => app,
                    Err(error) => {
                        let _ =
                            events.send(Report::zone(index, &zone.name, Outcome::Failed(error)));
                        continue;
                    }
                };
                let script = script(&zone);
                if !script.trim().is_empty()
                    && selected_app.as_ref().is_some_and(|app| !app.is_terminal)
                {
                    let _ = events.send(Report::zone(
                        index,
                        &zone.name,
                        Outcome::Failed(
                            "choose a terminal application to run a terminal program".into(),
                        ),
                    ));
                    continue;
                }
                if let Some(error) = selected_app.as_ref().and_then(windows_terminal_block) {
                    let _ = events.send(Report::zone(index, &zone.name, Outcome::Failed(error)));
                    continue;
                }
                let matcher = selected_app
                    .as_ref()
                    .map(|app| matching::AppMatcher::new(app, script));
                let reused = matcher.as_ref().and_then(|matcher| {
                    let mut claimed = claimed.lock().unwrap_or_else(|error| error.into_inner());
                    matching::reserve(
                        windows
                            .iter()
                            .filter(|window| matcher.reusable(window, &windows))
                            .cloned(),
                        &mut claimed,
                    )
                });
                let app_lock = selected_app
                    .as_ref()
                    .and_then(|app| app_locks.get(&app.application.id));
                let events = events.clone();
                scope.spawn(move || {
                    let bounds = zone.bounds.pixels(&monitor);
                    if let Some(window) = reused {
                        if cancel.load(Ordering::Relaxed) {
                            let _ = events.send(Report::zone(
                                index,
                                &zone.name,
                                Outcome::Failed(ABORTED.into()),
                            ));
                            return;
                        }
                        let _ = events.send(Report::zone(index, &zone.name, Outcome::Placing));
                        let outcome = match backend.position(&window, &monitor, bounds) {
                            Ok(()) => Outcome::Arranged,
                            Err(error) => Outcome::Failed(error),
                        };
                        let _ = events.send(Report::zone(index, &zone.name, outcome));
                        return;
                    }
                    let placed = {
                        let _guard = app_lock
                            .map(|lock| lock.lock().unwrap_or_else(|error| error.into_inner()));
                        // Checked under the lock, before anything is started.
                        if cancel.load(Ordering::Relaxed) {
                            Err(ABORTED.to_string())
                        } else {
                            launch_new(
                                index,
                                &zone,
                                selected_app.as_ref(),
                                matcher.as_ref(),
                                &monitor,
                                run,
                                &|| {
                                    let _ = events.send(Report::zone(
                                        index,
                                        &zone.name,
                                        Outcome::Placing,
                                    ));
                                },
                            )
                        }
                    };
                    match placed {
                        Ok(window) => {
                            let _ = events.send(Report::zone(index, &zone.name, Outcome::Opened));
                            settle(cancel, &SETTLE_MS, || {
                                backend.position(&window, &monitor, bounds).is_ok()
                            });
                        }
                        Err(error) => {
                            let _ = events.send(Report::zone(
                                index,
                                &zone.name,
                                Outcome::Failed(error),
                            ));
                        }
                    }
                });
            }
        });
    });
}

/// Test helpers: a launch nobody aborts, and the next final report (skips `Placing`).
#[cfg(all(test, target_os = "linux"))]
fn launch_open(view: View, events: Sender<Report>) {
    launch(view, events, Arc::new(AtomicBool::new(false)));
}

#[cfg(all(test, target_os = "linux"))]
fn recv_final(events: &std::sync::mpsc::Receiver<Report>, timeout: Duration) -> Report {
    loop {
        let report = events.recv_timeout(timeout).unwrap();
        if report.outcome.is_final() {
            return report;
        }
    }
}

#[derive(Clone, Copy)]
struct Run<'a> {
    backend: Backend,
    initial: &'a HashSet<String>,
    claimed: &'a std::sync::Mutex<HashSet<String>>,
    roots: &'a std::sync::Mutex<HashMap<usize, u32>>,
    cancel: &'a AtomicBool,
}

struct RootGuard<'a> {
    roots: &'a std::sync::Mutex<HashMap<usize, u32>>,
    index: usize,
}

impl Drop for RootGuard<'_> {
    fn drop(&mut self) {
        self.roots
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .remove(&self.index);
    }
}

fn script(zone: &super::config::Zone) -> &str {
    if zone.run_in_terminal {
        &zone.command
    } else {
        &zone.terminal_command
    }
}

/// Why a zone with this app must not start: its window would belong to Windows Terminal.
const WINDOWS_TERMINAL_MESSAGE: &str = "Windows Terminal would host this window, which HerdCtrl cannot place. Nothing was started. Choose Console Host for this zone, or set Terminal to Windows Console Host under For developers in Windows Settings.";

/// Why a zone must not start: its window would belong to Windows Terminal. Pure.
fn windows_terminal_block(app: &applications::InstalledApp) -> Option<String> {
    app.opens_in_windows_terminal
        .then(|| WINDOWS_TERMINAL_MESSAGE.to_string())
}

fn select_app(
    zone: &super::config::Zone,
    apps: &[applications::InstalledApp],
) -> Result<Option<applications::InstalledApp>, String> {
    if let Some(selected) = &zone.application {
        apps.iter()
            .find(|app| app.application.id == selected.id)
            .cloned()
            .ok_or_else(|| {
                format!(
                    "{} is no longer available. Choose another application for this zone.",
                    selected.name
                )
            })
            .map(Some)
    } else if zone.run_in_terminal {
        applications::default_terminal(apps).map(Some)
    } else {
        Ok(None)
    }
}

/// Application ids whose launches must not overlap. Terminal servers can open every window of
/// all their zones inside one process, so script zones need the same lock as plain ones.
fn app_lock_keys<'a>(apps: impl IntoIterator<Item = Option<&'a str>>) -> HashSet<String> {
    apps.into_iter().flatten().map(str::to_string).collect()
}

/// Pauses before re-applying the placement of a newly opened window.
const SETTLE_MS: [u64; 3] = [250, 500, 1000];

/// Freshly started apps (e.g. Ptyxis with restore-window-size, Zen) may apply
/// their saved size or position after the window first appears, overriding
/// the zone. Re-apply it a few times; stop once `position` fails (the window is
/// gone) or the launch is aborted, so nothing moves after an abort.
fn settle(cancel: &AtomicBool, pauses: &[u64], mut position: impl FnMut() -> bool) {
    for pause in pauses {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        thread::sleep(Duration::from_millis(*pause));
        if cancel.load(Ordering::Relaxed) || !position() {
            return;
        }
    }
}

/// Polls until `poll` yields the window, fails, `deadline` passes or the launch is aborted;
/// sleeps 80 ms between calls. An abort before a call returns `ABORTED` without calling `poll`.
fn wait_for_window(
    cancel: &AtomicBool,
    deadline: Instant,
    mut poll: impl FnMut() -> Result<Option<Window>, String>,
    timeout: impl FnOnce() -> String,
) -> Result<Window, String> {
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(ABORTED.into());
        }
        if let Some(window) = poll()? {
            return Ok(window);
        }
        if Instant::now() >= deadline {
            return Err(timeout());
        }
        if cancel.load(Ordering::Relaxed) {
            return Err(ABORTED.into());
        }
        thread::sleep(Duration::from_millis(80));
    }
}

/// The AUMID to activate instead of spawning: a packaged app without a terminal program.
fn activation<'a>(app: Option<&'a applications::InstalledApp>, script: &str) -> Option<&'a str> {
    match app.map(|app| &app.start) {
        Some(applications::Start::Activate(aumid)) if script.trim().is_empty() => Some(aumid),
        _ => None,
    }
}

/// Processes whose new windows belong to this zone. An activated root can be an app that ran long
/// before the launch, so only the process itself counts then, never programs it started earlier.
fn own_processes(root: u32, activated: bool, known: &mut HashSet<u32>) {
    if activated {
        known.insert(root);
    } else {
        process::descendants(root, known);
    }
}

/// Timeout text for an app that is running but opened no second window.
fn single_instance_message(name: &str) -> String {
    format!("{name} is already running and offers no way to open a second window, so none opened. Open another window manually, then launch the workspace again.")
}

fn launch_new(
    index: usize,
    zone: &super::config::Zone,
    app: Option<&applications::InstalledApp>,
    matcher: Option<&matching::AppMatcher>,
    monitor: &super::monitor::Monitor,
    run: Run,
    placing: &dyn Fn(),
) -> Result<Window, String> {
    let script = script(zone);
    // Checked under the app lock so a same-app zone that just launched is already visible.
    let app_running = match matcher {
        Some(matcher) if script.trim().is_empty() => run
            .backend
            .windows()?
            .iter()
            .any(|window| matcher.owns_pid(window.pid)),
        _ => false,
    };
    let activated = activation(app, script);
    // Set when the app is running but offers no New Window action, so no second window can open.
    let mut single_instance = None;
    let started = match activated {
        Some(aumid) => {
            if app_running {
                single_instance = app.map(|app| app.application.name.as_str());
            }
            process::activate(aumid)
        }
        None => {
            let mut command = if let Some(app) = app {
                if !script.trim().is_empty() {
                    app.terminal_command(script)?
                } else if let Some(command) =
                    app_running.then(|| app.new_window_command()).flatten()
                {
                    command
                } else {
                    if app_running {
                        single_instance = Some(app.application.name.as_str());
                    }
                    app.command()
                }
            } else if !zone.command.trim().is_empty() {
                let mut command = process::shell_command(&zone.command);
                crate::os::child_env::clean(&mut command);
                command
            } else {
                return Err("Choose an application for this zone before launching".into());
            };
            process::spawn(&mut command)
        }
    };
    let child = started.map_err(|error| format!("Could not start application: {error}"))?;
    let pid = child.id();
    run.roots
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .insert(index, pid);
    let _root = RootGuard {
        roots: run.roots,
        index,
    };
    let (exit_tx, exit_rx) = std::sync::mpsc::channel();
    // An activated app may be a process that ran before the launch: its exit is not this zone's
    // error. Its handle stays open until the search ends, so its PID cannot be reused meanwhile.
    let _activated_process = if activated.is_some() {
        drop(exit_tx);
        Some(child)
    } else {
        let mut child = child;
        thread::spawn(move || {
            if let Ok(status) = child.wait() {
                let _ = exit_tx.send(status);
            }
        });
        None
    };
    let delay_end = Instant::now() + Duration::from_millis(zone.delay_ms);
    let deadline = delay_end + Duration::from_secs(5);
    let mut pids = HashSet::new();
    let mut placing_sent = false;
    wait_for_window(
        run.cancel,
        deadline,
        || {
            own_processes(pid, activated.is_some(), &mut pids);
            if Instant::now() >= delay_end {
                if !placing_sent {
                    placing_sent = true;
                    placing();
                }
                let windows = run.backend.windows()?;
                let mut claimed = run
                    .claimed
                    .lock()
                    .unwrap_or_else(|error| error.into_inner());
                let other_roots: HashSet<u32> = run
                    .roots
                    .lock()
                    .unwrap_or_else(|error| error.into_inner())
                    .iter()
                    .filter(|(zone, _)| **zone != index)
                    .map(|(_, root)| *root)
                    .collect();
                let mut windows_per_pid: HashMap<u32, usize> = HashMap::new();
                for window in &windows {
                    *windows_per_pid.entry(window.pid).or_default() += 1;
                }
                let weak = |window: &Window| {
                    matcher.is_some_and(|matcher| matcher.owns_pid(window.pid))
                        && !process::has_ancestor(window.pid, &other_roots)
                        && script_matches(
                            process::identity(window.pid).terminal_command.as_deref(),
                            script,
                            windows_per_pid
                                .get(&window.pid)
                                .is_some_and(|count| *count > 1),
                        )
                };
                let window = pick(windows, run.initial, &pids, weak, &mut claimed);
                drop(claimed);
                if let Some(window) = window {
                    // Nothing moves once the launch is aborted.
                    if run.cancel.load(Ordering::Relaxed) {
                        return Err(ABORTED.into());
                    }
                    return run
                        .backend
                        .position(&window, monitor, zone.bounds.pixels(monitor))
                        .map(|()| Some(window));
                }
            }
            if let Ok(status) = exit_rx.try_recv() {
                if !status.success() {
                    return Err(format!("Program exited with {status}. For terminal programs, enable Run in terminal or choose a terminal application."));
                }
            }
            Ok(None)
        },
        || {
            if let Some(name) = single_instance {
                return single_instance_message(name);
            }
            match app {
                Some(app) => format!("No new {} window appeared within 5 s.", app.application.name),
                None => "No new window belonging to this process appeared within 5 s. Select a terminal application for terminal programs.".into(),
            }
        },
    )
}

/// Whether a fresh window of the app may be this zone's window. A window of a shared server
/// process cannot carry its own terminal marker, so the app lock is what keeps it unambiguous.
fn script_matches(marker: Option<&str>, script: &str, shared_process: bool) -> bool {
    script.trim().is_empty() || shared_process || marker == Some(script)
}

fn pick(
    windows: Vec<Window>,
    initial: &HashSet<String>,
    own: &HashSet<u32>,
    weak: impl Fn(&Window) -> bool,
    claimed: &mut HashSet<String>,
) -> Option<Window> {
    let fresh: Vec<_> = windows
        .into_iter()
        .filter(|window| !initial.contains(&window.id) && !claimed.contains(&window.id))
        .collect();
    let strong: Vec<_> = fresh
        .iter()
        .filter(|window| own.contains(&window.pid))
        .cloned()
        .collect();
    let tier = if strong.is_empty() {
        fresh.into_iter().filter(|window| weak(window)).collect()
    } else {
        strong
    };
    matching::reserve(tier, claimed)
}

#[cfg(test)]
mod tests {
    fn installed_app() -> applications::InstalledApp {
        applications::InstalledApp {
            application: super::super::config::Application {
                id: "example".into(),
                name: "Example".into(),
            },
            description: String::new(),
            argv: vec![],
            directory: None,
            desktop_file: Default::default(),
            is_terminal: false,
            terminal_exec: None,
            new_window_argv: None,
            start: applications::Start::Spawn,
            icon: None,
            opens_in_windows_terminal: false,
        }
    }

    #[test]
    fn only_apps_hosted_by_windows_terminal_are_blocked() {
        let mut app = installed_app();
        assert_eq!(windows_terminal_block(&app), None);
        app.opens_in_windows_terminal = true;
        assert_eq!(
            windows_terminal_block(&app).as_deref(),
            Some("Windows Terminal would host this window, which HerdCtrl cannot place. Nothing was started. Choose Console Host for this zone, or set Terminal to Windows Console Host under For developers in Windows Settings.")
        );
    }

    #[test]
    fn only_packaged_apps_without_a_program_are_activated() {
        let mut app = installed_app();
        assert_eq!(activation(Some(&app), ""), None);
        app.start = applications::Start::Activate("Vendor.App_abc!App".into());
        assert_eq!(activation(Some(&app), ""), Some("Vendor.App_abc!App"));
        assert_eq!(
            activation(
                Some(&app),
                "  
"
            ),
            Some("Vendor.App_abc!App")
        );
        assert_eq!(activation(Some(&app), "htop"), None);
        assert_eq!(activation(None, ""), None);
    }

    #[test]
    fn an_activated_root_owns_only_itself() {
        let mut known = HashSet::from([1]);
        own_processes(4242, true, &mut known);
        assert_eq!(known, HashSet::from([1, 4242]));
    }

    #[test]
    fn single_instance_message_names_the_app() {
        assert_eq!(
            single_instance_message("Editor"),
            "Editor is already running and offers no way to open a second window, so none opened. Open another window manually, then launch the workspace again."
        );
    }

    use super::*;
    use std::cell::Cell;

    fn window(id: &str, pid: u32) -> Window {
        Window { id: id.into(), pid }
    }

    fn later() -> Instant {
        Instant::now() + Duration::from_secs(5)
    }

    #[test]
    fn abort_ends_waiting_zones_without_killing() {
        // Aborted before the first poll: nothing is polled.
        let cancel = AtomicBool::new(true);
        let polls = Cell::new(0);
        let result = wait_for_window(
            &cancel,
            later(),
            || {
                polls.set(polls.get() + 1);
                Ok(None)
            },
            || "timeout".into(),
        );
        assert_eq!(result.unwrap_err(), ABORTED);
        assert_eq!(polls.get(), 0);
        // Aborted while waiting: the loop ends after the current poll.
        let cancel = AtomicBool::new(false);
        let result = wait_for_window(
            &cancel,
            later(),
            || {
                polls.set(polls.get() + 1);
                cancel.store(true, Ordering::Relaxed);
                Ok(None)
            },
            || "timeout".into(),
        );
        assert_eq!(result.unwrap_err(), ABORTED);
        assert_eq!(polls.get(), 1);
    }

    #[test]
    fn wait_for_window_returns_the_window_errors_and_the_timeout() {
        let cancel = AtomicBool::new(false);
        let mut calls = 0;
        let found = wait_for_window(
            &cancel,
            later(),
            || {
                calls += 1;
                Ok((calls == 2).then(|| window("w", 1)))
            },
            || "timeout".into(),
        );
        assert_eq!(found.unwrap().id, "w");
        let failed = wait_for_window(&cancel, later(), || Err("boom".into()), || "t".into());
        assert_eq!(failed.unwrap_err(), "boom");
        let expired = wait_for_window(&cancel, Instant::now(), || Ok(None), || "t".into());
        assert_eq!(expired.unwrap_err(), "t");
    }

    #[test]
    fn settle_moves_nothing_after_an_abort() {
        let moves = Cell::new(0);
        let cancel = AtomicBool::new(true);
        settle(&cancel, &[0, 0], || {
            moves.set(moves.get() + 1);
            true
        });
        assert_eq!(moves.get(), 0);
        // Aborted during a pause: the pending move is skipped too.
        let cancel = AtomicBool::new(false);
        settle(&cancel, &[0, 0, 0], || {
            moves.set(moves.get() + 1);
            cancel.store(true, Ordering::Relaxed);
            true
        });
        assert_eq!(moves.get(), 1);
        // Without abort every pause re-applies the placement, until the window is gone.
        let cancel = AtomicBool::new(false);
        moves.set(0);
        settle(&cancel, &[0, 0, 0], || {
            moves.set(moves.get() + 1);
            moves.get() < 2
        });
        assert_eq!(moves.get(), 2);
    }

    #[test]
    fn an_aborted_launch_reports_every_zone_aborted() {
        let zone = |name: &str| super::super::config::Zone {
            name: name.into(),
            monitor: "DP-1".into(),
            command: String::new(),
            application: None,
            terminal_command: String::new(),
            run_in_terminal: false,
            delay_ms: 0,
            bounds: super::super::monitor::Bounds::default(),
        };
        let view = View {
            name: "w".into(),
            hotkey: String::new(),
            zones: vec![zone("a"), zone("b")],
        };
        let reports = aborted_reports(&view);
        assert_eq!(reports.len(), 2);
        assert_eq!(reports[1].zone, Some(1));
        assert_eq!(reports[1].name, "b");
        assert_eq!(reports[1].outcome, Outcome::Failed(ABORTED.into()));
    }

    #[test]
    fn only_placing_is_not_final() {
        assert!(!Outcome::Placing.is_final());
        for outcome in [
            Outcome::Arranged,
            Outcome::Opened,
            Outcome::Failed("x".into()),
        ] {
            assert!(outcome.is_final());
        }
        let report = Report::zone(0, "Zen", Outcome::Placing);
        assert!(report.is_success());
        assert_eq!(report.to_string(), "Zen: placing…");
    }

    #[test]
    fn every_selected_app_gets_a_lock_key() {
        let keys = app_lock_keys([Some("a"), Some("a"), Some("b"), None, Some("c")]);
        assert_eq!(
            keys,
            HashSet::from(["a".to_string(), "b".to_string(), "c".to_string()])
        );
    }

    #[test]
    fn script_matches_marker_or_shared_process() {
        // Empty scripts never need a marker.
        assert!(script_matches(None, "", false));
        assert!(script_matches(Some("htop"), " ", false));
        // A matching marker always passes.
        assert!(script_matches(Some("htop"), "htop", false));
        // Without a marker or a shared process the window is rejected.
        assert!(!script_matches(None, "htop", false));
        assert!(!script_matches(Some("top"), "htop", false));
        // A shared server process cannot identify its window, so the serialized launch decides.
        assert!(script_matches(None, "htop", true));
        assert!(script_matches(Some("top"), "htop", true));
    }

    #[test]
    fn pick_prefers_own_tree_and_ignores_existing_or_claimed_windows() {
        let existing = HashSet::from(["old".to_string()]);
        let own = HashSet::from([124]);
        let windows = || {
            vec![
                window("old", 124),
                window("unrelated", 999),
                window("weak", 200),
                window("child", 124),
            ]
        };
        let mut claimed = HashSet::new();
        let weak = |window: &Window| window.pid == 200;
        let picked = pick(windows(), &existing, &own, weak, &mut claimed).unwrap();
        assert_eq!(picked.id, "child");
        assert!(pick(windows(), &existing, &own, weak, &mut claimed)
            .is_some_and(|window| window.id == "weak"));
        assert!(pick(windows(), &existing, &own, weak, &mut claimed).is_none());
    }

    #[test]
    fn pick_uses_weak_matches_only_without_own_windows() {
        let own = HashSet::from([124]);
        let windows = vec![window("weak", 200), window("rejected", 201)];
        let mut claimed = HashSet::new();
        let picked = pick(
            windows,
            &HashSet::new(),
            &own,
            |window| window.id == "weak",
            &mut claimed,
        );
        assert_eq!(picked.map(|window| window.id), Some("weak".into()));
        let mut claimed = HashSet::new();
        let picked = pick(
            vec![window("weak", 200), window("child", 124)],
            &HashSet::new(),
            &own,
            |_| false,
            &mut claimed,
        );
        assert_eq!(picked.map(|window| window.id), Some("child".into()));
    }
}
