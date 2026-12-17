//! Drives the real editor with simulated pointer and keyboard input; no GPU needed.
use super::snapshots::{dashboard, harness, harness_sized, report};
use super::*;
use egui_kittest::kittest::Queryable;

fn temp_layouts(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!(
        "herdctrl-ui-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    directory.join("layouts.json")
}

#[test]
fn new_workspace_adds_and_starts_drawing() {
    let mut harness = harness(dashboard(PathBuf::new()), Theme::Dark);
    harness.get_by_label("New workspace").click();
    harness.run_steps(2);
    let state = harness.state();
    assert_eq!(state.config.views.len(), 3);
    assert_eq!(state.selected_view, 2);
    assert_eq!(state.config.views[2].name, "Workspace 3");
    assert!(state.canvas.drawing);
    assert!(state.dirty);
}

#[test]
fn ctrl_s_saves_and_clears_the_unsaved_state() {
    let path = temp_layouts("save");
    let mut harness = harness(dashboard(path.clone()), Theme::Light);
    harness.state_mut().config.views[0].name = "Desk".into();
    harness.state_mut().dirty = true;
    harness.run_steps(1);
    harness.press_key_modifiers(egui::Modifiers::COMMAND, egui::Key::S);
    harness.run_steps(2);
    assert!(!harness.state().dirty);
    let saved = Config::load(&path).unwrap();
    assert_eq!(saved.views[0].name, "Desk");
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn delete_workspace_goes_through_more_and_a_confirmation() {
    let mut harness = harness(dashboard(PathBuf::new()), Theme::Dark);
    harness.get_by_label("More").click();
    harness.run_steps(2);
    harness.get_by_label("Delete workspace…").click();
    harness.run_steps(2);
    assert_eq!(harness.state().confirm_delete, Some(0));
    assert_eq!(
        harness.state().config.views.len(),
        2,
        "not before confirming"
    );
    harness.get_by_label("Delete workspace").click();
    harness.run_steps(2);
    let state = harness.state();
    assert_eq!(state.config.views.len(), 1);
    assert_eq!(state.config.views[0].name, "Writing");
    assert!(state.dirty);
}

#[test]
fn picker_moves_with_arrow_keys_and_chooses_with_enter() {
    let mut start = dashboard(PathBuf::new());
    // Zone 1 holds Zen; the picker lists apps used in workspaces first, Zen at the top.
    start.app_picker = Some(AppPicker::new(0, 0));
    let mut harness = harness(start, Theme::Dark);
    harness.press_key(egui::Key::ArrowDown);
    harness.run_steps(1);
    harness.press_key(egui::Key::Enter);
    harness.run_steps(2);
    let state = harness.state();
    assert!(state.app_picker.is_none());
    let chosen = state.config.views[0].zones[0].application.as_ref().unwrap();
    assert_eq!(chosen.id, "org.gnome.Ptyxis");
    assert!(state.dirty);
}

#[test]
fn ctrl_k_log_enter_opens_the_event_log() {
    let mut harness = harness(dashboard(PathBuf::new()), Theme::Dark);
    assert!(!harness.state().show_log);
    harness.press_key_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    harness.run_steps(3);
    assert!(harness.state().palette.is_some());
    harness
        .input_mut()
        .events
        .push(egui::Event::Text("log".into()));
    harness.run_steps(2);
    harness.press_key(egui::Key::Enter);
    harness.run_steps(3);
    let state = harness.state();
    assert!(state.show_log);
    assert!(state.palette.is_none());
}

#[test]
fn escape_closes_the_palette_without_aborting() {
    let mut start = dashboard(PathBuf::new());
    start.run = Some(LaunchRun::new(0, 5, (0..5).collect()));
    start.cancel = Some(Arc::new(AtomicBool::new(false)));
    start.palette = Some(CommandPalette::new());
    let mut harness = harness(start, Theme::Dark);
    harness.press_key(egui::Key::Escape);
    harness.run_steps(3);
    let state = harness.state();
    assert!(state.palette.is_none());
    assert!(state.run.as_ref().unwrap().is_running(), "not aborted");
    assert!(!state
        .cancel
        .as_ref()
        .unwrap()
        .load(std::sync::atomic::Ordering::Relaxed));
}

#[test]
fn abort_marks_open_zones_aborted_and_shows_launch_again() {
    let mut start = dashboard(PathBuf::new());
    let mut run = LaunchRun::new(0, 5, (0..5).collect());
    run.apply(&Report {
        zone: Some(0),
        name: "Zone 1".into(),
        outcome: Outcome::Arranged,
    });
    start.run = Some(run);
    let token = Arc::new(AtomicBool::new(false));
    start.cancel = Some(token.clone());
    let mut harness = harness(start, Theme::Dark);
    harness.get_by_label("Abort · 1 / 5").click();
    harness.run_steps(3);
    let state = harness.state();
    let run = state.run.as_ref().unwrap();
    assert!(!run.is_running());
    assert_eq!(run.aborted_count(), 4);
    assert!(token.load(std::sync::atomic::Ordering::Relaxed));
    assert!(state.last_launch.is_some());
    harness.get_by_label("Launch");
}

#[test]
fn escape_aborts_a_running_launch_when_nothing_else_claims_it() {
    let mut start = dashboard(PathBuf::new());
    start.run = Some(LaunchRun::new(0, 5, (0..5).collect()));
    let mut harness = harness(start, Theme::Dark);
    harness.press_key(egui::Key::Escape);
    harness.run_steps(3);
    assert!(!harness.state().run.as_ref().unwrap().is_running());
}

#[test]
fn arrow_right_moves_the_focused_zone_by_one_percent() {
    let mut start = dashboard(PathBuf::new());
    start.canvas.snap_enabled = false;
    let mut harness = harness(start, Theme::Dark);
    harness
        .get_all_by_label("Zone 2 · Ptyxis")
        .next()
        .unwrap()
        .focus();
    harness.run_steps(3);
    harness.press_key(egui::Key::ArrowRight);
    harness.run_steps(2);
    let x = harness.state().config.views[0].zones[1].bounds.x;
    assert!((x - 0.01).abs() < 0.001, "x = {x}");
    assert!(harness.state().dirty);
}

#[test]
fn delete_zone_asks_first() {
    let mut harness = harness(dashboard(PathBuf::new()), Theme::Dark);
    harness
        .get_all_by_label("Zone 2 · Ptyxis")
        .next()
        .unwrap()
        .focus();
    harness.run_steps(3);
    harness.press_key(egui::Key::Delete);
    harness.run_steps(3);
    assert_eq!(harness.state().confirm_delete_zone, Some((0, 1)));
    assert_eq!(harness.state().config.views[0].zones.len(), 5);
    harness.get_by_label("Delete zone").click();
    harness.run_steps(3);
    let state = harness.state();
    assert_eq!(state.config.views[0].zones.len(), 4);
    assert!(state.dirty);
    assert!(state.confirm_delete_zone.is_none());
}

#[test]
fn inspector_is_an_overlay_below_1100() {
    let mut docked = harness(dashboard(PathBuf::new()), Theme::Dark);
    assert!(docked.query_by_label("Close").is_none());
    let mut overlay = harness_sized(
        dashboard(PathBuf::new()),
        Theme::Dark,
        Vec2::new(960.0, 600.0),
    );
    overlay.run_steps(2);
    overlay.get_by_label("Close").click();
    overlay.run_steps(3);
    assert!(overlay.state().inspector_dismissed);
    assert!(overlay.query_by_label("Close").is_none());
    docked.run_steps(1);
}

#[test]
fn escape_closes_the_overlay_inspector() {
    let mut harness = harness_sized(
        dashboard(PathBuf::new()),
        Theme::Dark,
        Vec2::new(960.0, 600.0),
    );
    harness.press_key(egui::Key::Escape);
    harness.run_steps(3);
    assert!(harness.state().inspector_dismissed);
}

#[test]
fn displays_and_settings_switch_the_page() {
    let mut harness = harness(dashboard(PathBuf::new()), Theme::Dark);
    harness.get_by_label("Displays").click();
    harness.run_steps(2);
    assert_eq!(harness.state().page, Page::Displays);
    harness.get_by_label("Settings").click();
    harness.run_steps(2);
    assert_eq!(harness.state().page, Page::Settings);
}

#[test]
fn a_finished_run_disappears_when_the_workspace_changes() {
    let mut start = dashboard(PathBuf::new());
    let mut run = LaunchRun::new(0, 5, (0..5).collect());
    run.abort();
    start.run_snapshot = Some(fingerprint(&start.config.views[0]));
    start.run = Some(run);
    let mut harness = harness(start, Theme::Dark);
    harness.run_steps(2);
    assert!(harness.state().run.is_some());
    harness.state_mut().config.views[0].name = "Other".into();
    harness.run_steps(2);
    assert!(harness.state().run.is_none());
}

#[test]
fn the_first_tab_stop_is_in_the_header() {
    let mut harness = harness(dashboard(PathBuf::new()), Theme::Dark);
    harness.press_key(egui::Key::Tab);
    harness.run_steps(2);
    let focused = harness.ctx.memory(|memory| memory.focused());
    assert!(focused.is_some());
    assert!(harness.get_by_label("Search actions").is_focused());
}

fn running_dashboard(token: &Arc<AtomicBool>) -> Dashboard {
    let mut start = dashboard(PathBuf::new());
    start.run = Some(LaunchRun::new(0, 5, (0..5).collect()));
    start.cancel = Some(token.clone());
    start
}

#[test]
fn escape_on_a_focused_zone_releases_focus_without_aborting() {
    let token = Arc::new(AtomicBool::new(false));
    let mut harness = harness(running_dashboard(&token), Theme::Dark);
    harness
        .get_all_by_label("Zone 2 · Ptyxis")
        .next()
        .unwrap()
        .focus();
    harness.run_steps(3);
    harness.press_key(egui::Key::Escape);
    harness.run_steps(3);
    assert!(harness.state().run.as_ref().unwrap().is_running());
    assert!(!token.load(std::sync::atomic::Ordering::Relaxed));
    harness.press_key(egui::Key::Escape);
    harness.run_steps(3);
    assert!(!harness.state().run.as_ref().unwrap().is_running());
    assert!(token.load(std::sync::atomic::Ordering::Relaxed));
}

#[test]
fn shortcuts_do_nothing_while_a_dialog_is_open() {
    let mut start = dashboard(PathBuf::new());
    start.confirm_delete_zone = Some((0, 2));
    let mut harness = harness(start, Theme::Dark);
    harness.press_key_modifiers(egui::Modifiers::COMMAND, egui::Key::Num2);
    harness.run_steps(3);
    assert_eq!(harness.state().selected_view, 0);
    harness.get_by_label("Delete zone").click();
    harness.run_steps(3);
    let state = harness.state();
    assert_eq!(state.config.views[0].zones.len(), 4);
    assert_eq!(state.config.views[0].zones[2].name, "Browser docs");
    assert_eq!(state.config.views[1].zones.len(), 1);
}

#[test]
fn a_dialog_deletes_the_zone_of_its_own_workspace() {
    let mut start = dashboard(PathBuf::new());
    start.confirm_delete_zone = Some((0, 2));
    start.selected_view = 1;
    start.selected_zone = None;
    let mut harness = harness(start, Theme::Dark);
    harness.get_by_label("Delete zone").click();
    harness.run_steps(3);
    assert_eq!(harness.state().config.views[0].zones.len(), 4);
    assert_eq!(harness.state().config.views[1].zones.len(), 1);
}

#[test]
fn selecting_another_zone_keeps_the_overlay_open() {
    let mut start = dashboard(PathBuf::new());
    start.selected_zone = Some(1);
    let mut harness = harness_sized(start, Theme::Dark, Vec2::new(960.0, 600.0));
    harness.run_steps(2);
    harness
        .get_all_by_label("Zone 1 · Zen Browser")
        .next()
        .unwrap()
        .click();
    harness.run_steps(3);
    assert_eq!(harness.state().selected_zone, Some(0));
    assert!(!harness.state().inspector_dismissed);
    harness.get_by_label("Close");
}

#[test]
fn late_reports_without_a_run_are_not_logged() {
    let mut start = dashboard(PathBuf::new());
    let before = start.events.len();
    start.apply_report(&report(0, Outcome::Opened));
    assert_eq!(start.events.len(), before);
}

#[test]
fn tab_reaches_the_navigation_before_the_zones() {
    let mut harness = harness(dashboard(PathBuf::new()), Theme::Dark);
    let (mut nav, mut zone) = (None, None);
    for step in 0..60 {
        harness.press_key(egui::Key::Tab);
        harness.run_steps(2);
        if nav.is_none() && harness.get_by_label("Writing").is_focused() {
            nav = Some(step);
        }
        if zone.is_none()
            && harness
                .get_all_by_label("Zone 1 · Zen Browser")
                .any(|node| node.is_focused())
        {
            zone = Some(step);
        }
    }
    let nav = nav.expect("navigation entry reachable by Tab");
    assert!(
        zone.is_none_or(|zone| nav < zone),
        "nav {nav}, zone {zone:?}"
    );
}

#[test]
fn every_sequence_row_is_reachable_with_many_zones() {
    let mut start = dashboard(PathBuf::new());
    let zone = start.config.views[0].zones[0].clone();
    for number in 6..=12 {
        let mut next = zone.clone();
        next.name = format!("Extra {number}");
        start.config.views[0].zones.push(next);
    }
    start.selected_zone = Some(0);
    let mut harness = harness_sized(start, Theme::Dark, Vec2::new(960.0, 600.0));
    harness.run_steps(3);
    harness
        .get_all_by_label("Zone 12 · Zen Browser")
        .next()
        .unwrap()
        .click();
    harness.run_steps(3);
    assert_eq!(harness.state().selected_zone, Some(11));
}

fn zen_batch() -> Vec<(String, AppIcon)> {
    let icon = AppIcon::new(2, 2, vec![255; 16]).unwrap();
    vec![("zen".to_string(), icon)]
}

#[test]
fn icons_from_the_worker_become_textures() {
    let mut start = dashboard(PathBuf::new());
    let (tx, rx) = mpsc::channel();
    tx.send(zen_batch()).unwrap();
    start.icons_rx = rx;
    let harness = harness(start, Theme::Dark);
    assert_eq!(harness.state().icon_textures["zen"].size(), [2, 2]);
}

#[test]
fn refresh_drops_textures_and_stops_the_old_worker() {
    let mut start = dashboard(PathBuf::new());
    let (old, rx) = mpsc::channel();
    old.send(zen_batch()).unwrap();
    start.icons_rx = rx;
    let mut harness = harness(start, Theme::Dark);
    assert!(harness.state().icon_textures.contains_key("zen"));
    let new = harness.state_mut().reset_icons();
    assert!(harness.state().icon_textures.is_empty());
    assert!(old.send(zen_batch()).is_err());
    assert!(new.send(zen_batch()).is_ok());
}
