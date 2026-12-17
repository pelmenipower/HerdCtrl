//! Command palette opened with Ctrl K.

use super::actions::{self, Action, ActionState};
use super::theme::{self, Role};
use eframe::egui::{self, Align, Layout, Rect, Sense, UiBuilder, Vec2};

const ROW_HEIGHT: f32 = 32.0;
const MAX_ROWS: f32 = 10.0;
const ICON_SIZE: f32 = 16.0;
const DISABLED_OPACITY: f32 = 0.4;

pub struct CommandPalette {
    pub query: String,
    highlighted: usize,
    focus_pending: bool,
}

impl CommandPalette {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            highlighted: 0,
            focus_pending: true,
        }
    }
}

impl Default for CommandPalette {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteResult {
    Run(Action),
    Close,
}

/// Actions matching `query`, best first. Every word must be part of "{label} {group}";
/// rank 0 when each word is a whole label word, rank 1 when each is a label word prefix,
/// else rank 2. Stable within a rank; an empty query keeps everything.
pub fn filter(query: &str, candidates: &[Action], s: &ActionState) -> Vec<Action> {
    let query = query.to_lowercase();
    let words: Vec<&str> = query.split_whitespace().collect();
    if words.is_empty() {
        return candidates.to_vec();
    }
    let mut ranked: Vec<(u8, Action)> = candidates
        .iter()
        .filter_map(|action| {
            let label = action.label(s).to_lowercase();
            let haystack = format!("{label} {}", action.group().to_lowercase());
            if !words.iter().all(|word| haystack.contains(word)) {
                return None;
            }
            let label_words: Vec<&str> = label
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| !w.is_empty())
                .collect();
            let rank = if words.iter().all(|w| label_words.contains(w)) {
                0
            } else if words
                .iter()
                .all(|w| label_words.iter().any(|l| l.starts_with(w)))
            {
                1
            } else {
                2
            };
            Some((rank, *action))
        })
        .collect();
    ranked.sort_by_key(|(rank, _)| *rank);
    ranked.into_iter().map(|(_, action)| action).collect()
}

/// First enabled row, or the first row when none is enabled.
fn first_enabled(results: &[Action], s: &ActionState) -> usize {
    results.iter().position(|a| a.enabled(s)).unwrap_or(0)
}

/// Removes and reports a plain key press (no Ctrl or Alt) so the text field never sees it.
fn take_key(ctx: &egui::Context, key: egui::Key) -> bool {
    ctx.input_mut(|input| {
        let found = input.events.iter().position(|event| {
            matches!(event, egui::Event::Key { key: k, pressed: true, modifiers, .. }
                if *k == key && !modifiers.command && !modifiers.alt)
        });
        found.map(|index| input.events.remove(index)).is_some()
    })
}

/// True when Ctrl K was pressed this frame (and is removed).
fn take_toggle(ctx: &egui::Context) -> bool {
    ctx.input_mut(|input| {
        let found = input.events.iter().position(|event| {
            matches!(event, egui::Event::Key { key: egui::Key::K, pressed: true, modifiers, .. }
                if modifiers.command && !modifiers.shift && !modifiers.alt)
        });
        found.map(|index| input.events.remove(index)).is_some()
    })
}

/// Floating panel below `anchor`: a search field and up to 10 rows. Returns what the user chose.
pub fn show(
    ctx: &egui::Context,
    palette: &mut CommandPalette,
    anchor: Rect,
    s: &ActionState,
) -> Option<PaletteResult> {
    let p = theme::palette(ctx);
    let candidates = actions::all(s);
    let mut results = filter(&palette.query, &candidates, s);
    let first_frame = palette.focus_pending;
    if first_frame {
        palette.highlighted = first_enabled(&results, s);
    }
    let mut result = None;
    let mut moved = false;

    if take_toggle(ctx) || take_key(ctx, egui::Key::Escape) {
        return Some(PaletteResult::Close);
    }
    if take_key(ctx, egui::Key::ArrowDown) {
        palette.highlighted = (palette.highlighted + 1).min(results.len().saturating_sub(1));
        moved = true;
    }
    if take_key(ctx, egui::Key::ArrowUp) {
        palette.highlighted = palette.highlighted.saturating_sub(1);
        moved = true;
    }
    if take_key(ctx, egui::Key::Enter) {
        if let Some(action) = results.get(palette.highlighted) {
            if action.enabled(s) {
                result = Some(PaletteResult::Run(*action));
            }
        }
    }

    let width = anchor.width().clamp(320.0, 480.0);
    let area = egui::Area::new(egui::Id::new("command-palette"))
        .order(egui::Order::Foreground)
        .fixed_pos(anchor.left_bottom() + Vec2::new(0.0, theme::tokens::SPACE[1]))
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(p.bg_surface)
                .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                .corner_radius(theme::tokens::RADIUS_PANEL)
                .inner_margin(egui::Margin::same(theme::tokens::SPACE[3] as i8))
                .show(ui, |ui| {
                    ui.set_width(width - 16.0);
                    ui.spacing_mut().item_spacing.y = theme::tokens::SPACE[1];
                    let before = palette.query.clone();
                    let field = theme::text_field(ui, &mut palette.query, "Search actions…", false);
                    if palette.focus_pending {
                        field.request_focus();
                        palette.focus_pending = false;
                    }
                    if palette.query != before {
                        results = filter(&palette.query, &candidates, s);
                        palette.highlighted = first_enabled(&results, s);
                    }
                    if results.is_empty() {
                        ui.add_space(4.0);
                        ui.label(theme::text(Role::Body, "No matching action").color(p.text_muted));
                        return;
                    }
                    egui::ScrollArea::vertical()
                        .max_height(ROW_HEIGHT * MAX_ROWS)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            for (index, action) in results.iter().enumerate() {
                                let clicked = row(
                                    ui,
                                    *action,
                                    s,
                                    index == palette.highlighted,
                                    moved && index == palette.highlighted,
                                );
                                if clicked && action.enabled(s) {
                                    result = Some(PaletteResult::Run(*action));
                                }
                            }
                        });
                })
        });

    if result.is_none() && !first_frame {
        let clicked_outside = ctx.input(|input| {
            input.pointer.primary_pressed()
                && input
                    .pointer
                    .interact_pos()
                    .is_some_and(|pos| !area.response.rect.contains(pos) && !anchor.contains(pos))
        });
        if clicked_outside {
            result = Some(PaletteResult::Close);
        }
    }
    result
}

/// One 32 high row; true when clicked.
fn row(
    ui: &mut egui::Ui,
    action: Action,
    s: &ActionState,
    highlighted: bool,
    scroll: bool,
) -> bool {
    let p = theme::palette(ui.ctx());
    let enabled = action.enabled(s);
    let label = action.label(s);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_HEIGHT), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label.clone())
    });
    if scroll {
        ui.scroll_to_rect(rect, None);
    }
    if highlighted || (enabled && response.hovered()) {
        ui.painter()
            .rect_filled(rect, theme::tokens::RADIUS_CONTROL, p.bg_raised);
        if highlighted {
            // Gold mark on the left: the highlight does not rest on the chips' ground alone.
            ui.painter().rect_filled(
                Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
                theme::tokens::RADIUS_CONTROL,
                p.accent,
            );
        }
    }
    let inner = rect.shrink2(Vec2::new(8.0, 0.0));
    let mut left = ui.new_child(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let mut right = ui.new_child(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::right_to_left(Align::Center)),
    );
    if !enabled {
        left.set_opacity(DISABLED_OPACITY);
        right.set_opacity(DISABLED_OPACITY);
    }
    left.spacing_mut().item_spacing.x = 8.0;
    action.icon().ui(&mut left, ICON_SIZE, p.text_muted);
    left.label(theme::text(Role::Body, label).color(p.text_primary));
    left.label(theme::text(Role::Body, action.group()).color(p.text_muted));
    right.spacing_mut().item_spacing.x = 4.0;
    if let Some(shortcut) = action.shortcut() {
        theme::hotkey_chip(&mut right, &shortcut.parts());
    }
    if let Some(parts) = action.global_hotkey(s) {
        theme::hotkey_chip(&mut right, &parts);
    }
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::actions::WorkspaceInfo;
    use crate::ui::theme::Appearance;
    use egui_kittest::{kittest::Queryable, Harness};

    fn state() -> ActionState {
        ActionState {
            workspaces: vec![
                WorkspaceInfo {
                    name: "Dev".into(),
                    hotkey: "Ctrl+Shift+KeyD".into(),
                },
                WorkspaceInfo {
                    name: "Mail".into(),
                    hotkey: String::new(),
                },
            ],
            selected: Some(0),
            zones: 1,
            has_monitors: true,
            appearance: Appearance::System,
            ..Default::default()
        }
    }

    fn labels(query: &str, s: &ActionState) -> Vec<String> {
        filter(query, &actions::all(s), s)
            .iter()
            .map(|a| a.label(s))
            .collect()
    }

    #[test]
    fn empty_query_keeps_every_action_in_order() {
        let s = state();
        assert_eq!(filter("", &actions::all(&s), &s), actions::all(&s));
        assert_eq!(filter("   ", &actions::all(&s), &s), actions::all(&s));
    }

    #[test]
    fn log_finds_the_event_log_before_start_at_login() {
        let s = state();
        let found = labels("log", &s);
        assert_eq!(found[0], "Show event log");
        let login = found
            .iter()
            .position(|l| l == "Turn on start at login")
            .unwrap();
        assert!(login > 0);
    }

    #[test]
    fn every_word_must_match_label_or_group() {
        let s = state();
        assert_eq!(labels("show log", &s), ["Show event log"]);
        assert_eq!(labels("event show", &s), ["Show event log"]);
        // The group counts too: "zone" finds the zone actions.
        assert!(labels("zone draw", &s).contains(&"Draw zone".to_string()));
        assert!(labels("settings", &s).contains(&"Update now".to_string()));
    }

    #[test]
    fn whole_words_rank_before_prefixes_before_substrings() {
        let s = state();
        assert_eq!(
            labels("log", &s),
            ["Show event log", "Turn on start at login"]
        );
        // Both are substrings only: the list order decides.
        assert_eq!(
            labels("og", &s),
            ["Show event log", "Turn on start at login"]
        );
        // Prefix of "workspace" in the label ranks before a match through the group only.
        let found = labels("wor", &s);
        assert_eq!(found[0], "New workspace");
        let position = |label: &str| found.iter().position(|l| l == label).unwrap();
        assert!(position("Show workspace") < position("Save"));
        assert!(position("Show workspace") < position("Record hotkey"));
    }

    #[test]
    fn no_match_is_empty_and_disabled_actions_stay_listed() {
        let s = state();
        assert!(labels("zzzz", &s).is_empty());
        assert!(labels("abort", &s).contains(&"Abort launch".to_string()));
    }

    struct Fixture {
        palette: CommandPalette,
        state: ActionState,
        result: Option<PaletteResult>,
    }

    fn harness<'a>(state: ActionState) -> Harness<'a, Fixture> {
        let mut installed = false;
        let mut harness = Harness::builder()
            .with_size(Vec2::new(800.0, 600.0))
            .build_state(
                move |ctx, f: &mut Fixture| {
                    if !installed {
                        theme::install(ctx);
                        installed = true;
                        return;
                    }
                    let anchor =
                        Rect::from_min_size(egui::pos2(100.0, 20.0), Vec2::new(400.0, 36.0));
                    if let Some(result) = show(ctx, &mut f.palette, anchor, &f.state) {
                        f.result = Some(result);
                    }
                },
                Fixture {
                    palette: CommandPalette::new(),
                    state,
                    result: None,
                },
            );
        harness.run_steps(3);
        harness
    }

    #[test]
    fn typing_log_and_enter_runs_the_event_log_action() {
        let mut harness = harness(state());
        harness
            .get_by_role(egui::accesskit::Role::TextInput)
            .type_text("log");
        harness.run_steps(2);
        harness.press_key(egui::Key::Enter);
        harness.run_steps(2);
        assert_eq!(
            harness.state().result,
            Some(PaletteResult::Run(Action::ToggleEventLog))
        );
    }

    #[test]
    fn arrows_move_the_highlight_and_enter_runs_it() {
        let mut harness = harness(state());
        // Launch is the first enabled row; Abort and RetryFailed are disabled, Save too.
        harness.press_key(egui::Key::ArrowDown);
        harness.run_steps(2);
        harness.press_key(egui::Key::Enter);
        harness.run_steps(2);
        // The highlight moved to the very next row (Abort), which is disabled: nothing runs.
        assert_eq!(harness.state().result, None);
        harness.press_key(egui::Key::ArrowUp);
        harness.run_steps(2);
        harness.press_key(egui::Key::Enter);
        harness.run_steps(2);
        assert_eq!(
            harness.state().result,
            Some(PaletteResult::Run(Action::Launch))
        );
    }

    #[test]
    fn enter_on_a_disabled_row_does_nothing() {
        let mut s = state();
        s.selected = None;
        let mut harness = harness(s);
        harness
            .get_by_role(egui::accesskit::Role::TextInput)
            .type_text("abort");
        harness.run_steps(2);
        harness.press_key(egui::Key::Enter);
        harness.run_steps(2);
        assert_eq!(harness.state().result, None);
    }

    #[test]
    fn escape_closes_without_running_anything() {
        let mut harness = harness(state());
        harness.press_key(egui::Key::Escape);
        harness.run_steps(2);
        assert_eq!(harness.state().result, Some(PaletteResult::Close));
    }

    #[test]
    fn ctrl_k_closes_an_open_palette() {
        let mut harness = harness(state());
        harness.press_key_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
        harness.run_steps(2);
        assert_eq!(harness.state().result, Some(PaletteResult::Close));
    }
}
