//! Editor actions with labels, shortcuts and icons.

use super::hotkey_input;
use super::icons::Icon;
use super::theme::Appearance;
use eframe::egui;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    NewWorkspace,
    DuplicateWorkspace,
    RenameWorkspace,
    DeleteWorkspace,
    SelectWorkspace(usize),
    Launch,
    Abort,
    RetryFailed,
    Save,
    DrawZone,
    AlignEdges,
    Identify,
    RefreshDisplays,
    DeleteZone,
    ChooseApplication,
    ReassignZone(usize),
    RecordHotkey,
    ToggleEventLog,
    ShowWorkspace,
    ShowDisplays,
    ShowSettings,
    ToggleSnap,
    ToggleAutostart,
    SetAppearance(Appearance),
    StartTray,
    UpdateNow,
    ReleaseNotes,
    OpenPalette,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorkspaceInfo {
    pub name: String,
    pub hotkey: String,
}

/// What labels and availability of actions depend on.
#[derive(Clone, Debug, Default)]
pub struct ActionState {
    pub workspaces: Vec<WorkspaceInfo>,
    pub selected: Option<usize>,
    pub zones: usize,
    pub zone_selected: Option<usize>,
    pub launch_blocker: Option<&'static str>,
    pub running: bool,
    pub failed: usize,
    pub dirty: bool,
    pub has_monitors: bool,
    pub identifying: bool,
    pub drawing: bool,
    pub snap: bool,
    pub autostart: bool,
    pub tray_running: bool,
    pub update: bool,
    pub log_open: bool,
    pub appearance: Appearance,
}

impl ActionState {
    fn selected_name(&self) -> Option<&str> {
        self.workspaces
            .get(self.selected?)
            .map(|workspace| workspace.name.as_str())
    }
}

impl Action {
    pub fn label(&self, s: &ActionState) -> String {
        match *self {
            Self::Launch => match s.selected_name() {
                Some(name) => format!("Launch {name}"),
                None => "Launch".into(),
            },
            Self::Abort => "Abort launch".into(),
            Self::RetryFailed if s.failed == 0 => "Retry failed".into(),
            Self::RetryFailed => format!("Retry {} failed", s.failed),
            Self::Save => "Save".into(),
            Self::NewWorkspace => "New workspace".into(),
            Self::DuplicateWorkspace => "Duplicate workspace".into(),
            Self::RenameWorkspace => "Rename workspace".into(),
            Self::DeleteWorkspace => "Delete workspace…".into(),
            Self::RecordHotkey => "Record hotkey".into(),
            Self::SelectWorkspace(i) => match s.workspaces.get(i) {
                Some(workspace) => format!("Switch to {}", workspace.name),
                None => format!("Switch to workspace {}", i + 1),
            },
            Self::DrawZone if s.drawing => "Stop drawing".into(),
            Self::DrawZone => "Draw zone".into(),
            Self::AlignEdges => "Align edges".into(),
            Self::ChooseApplication => "Choose application…".into(),
            Self::DeleteZone => "Delete zone…".into(),
            Self::Identify if s.identifying => "Hide display numbers".into(),
            Self::Identify => "Identify displays".into(),
            Self::RefreshDisplays => "Refresh displays".into(),
            Self::ToggleEventLog if s.log_open => "Hide event log".into(),
            Self::ToggleEventLog => "Show event log".into(),
            Self::ShowWorkspace => "Show workspace".into(),
            Self::ShowDisplays => "Show displays".into(),
            Self::ShowSettings => "Show settings".into(),
            Self::ToggleSnap if s.snap => "Turn off snap to edges".into(),
            Self::ToggleSnap => "Turn on snap to edges".into(),
            Self::ToggleAutostart if s.autostart => "Turn off start at login".into(),
            Self::ToggleAutostart => "Turn on start at login".into(),
            Self::SetAppearance(Appearance::System) => "Use system appearance".into(),
            Self::SetAppearance(Appearance::Dark) => "Use dark appearance".into(),
            Self::SetAppearance(Appearance::Light) => "Use light appearance".into(),
            Self::StartTray => "Start tray".into(),
            Self::UpdateNow => "Update now".into(),
            Self::ReleaseNotes => "What's new".into(),
            Self::OpenPalette => "Search actions".into(),
            Self::ReassignZone(i) => format!("Reassign zone {}", i + 1),
        }
    }

    /// "Workspace", "Launch", "Zone", "Displays", "View" or "Settings".
    pub fn group(&self) -> &'static str {
        match self {
            Self::NewWorkspace
            | Self::DuplicateWorkspace
            | Self::RenameWorkspace
            | Self::DeleteWorkspace
            | Self::SelectWorkspace(_)
            | Self::Save
            | Self::RecordHotkey => "Workspace",
            Self::Launch | Self::Abort | Self::RetryFailed => "Launch",
            Self::DrawZone
            | Self::AlignEdges
            | Self::DeleteZone
            | Self::ChooseApplication
            | Self::ReassignZone(_) => "Zone",
            Self::Identify | Self::RefreshDisplays => "Displays",
            Self::ToggleEventLog
            | Self::ShowWorkspace
            | Self::ShowDisplays
            | Self::ShowSettings
            | Self::OpenPalette => "View",
            Self::ToggleSnap
            | Self::ToggleAutostart
            | Self::SetAppearance(_)
            | Self::StartTray
            | Self::UpdateNow
            | Self::ReleaseNotes => "Settings",
        }
    }

    pub fn icon(&self) -> Icon {
        match self {
            Self::NewWorkspace => Icon::Plus,
            Self::DuplicateWorkspace => Icon::Duplicate,
            Self::RenameWorkspace => Icon::Edit,
            Self::DeleteWorkspace | Self::DeleteZone => Icon::Trash,
            Self::SelectWorkspace(_) | Self::ShowWorkspace => Icon::Workspace,
            Self::Launch => Icon::Play,
            Self::Abort => Icon::Stop,
            Self::RetryFailed | Self::RefreshDisplays => Icon::Refresh,
            Self::Save => Icon::Check,
            Self::DrawZone => Icon::DrawZone,
            Self::AlignEdges => Icon::AlignEdges,
            Self::Identify => Icon::Identify,
            Self::ChooseApplication => Icon::Window,
            Self::ReassignZone(_) => Icon::Zone,
            Self::RecordHotkey => Icon::Hotkey,
            Self::ToggleEventLog => Icon::Log,
            Self::ShowDisplays => Icon::Monitors,
            Self::ShowSettings => Icon::Settings,
            Self::ToggleSnap => Icon::Snap,
            Self::ToggleAutostart => Icon::Power,
            Self::SetAppearance(_) => Icon::Theme,
            Self::StartTray => Icon::Tray,
            Self::UpdateNow | Self::ReleaseNotes => Icon::Info,
            Self::OpenPalette => Icon::Search,
        }
    }

    pub fn shortcut(&self) -> Option<Shortcut> {
        let ctrl = |key| Some(Shortcut { ctrl: true, key });
        match *self {
            Self::OpenPalette => ctrl(egui::Key::K),
            Self::Save => ctrl(egui::Key::S),
            Self::Launch => ctrl(egui::Key::Enter),
            Self::Abort => Some(Shortcut {
                ctrl: false,
                key: egui::Key::Escape,
            }),
            Self::NewWorkspace => ctrl(egui::Key::N),
            Self::DrawZone => ctrl(egui::Key::D),
            Self::ToggleEventLog => ctrl(egui::Key::L),
            Self::ShowSettings => ctrl(egui::Key::Comma),
            Self::SelectWorkspace(i) if i < 9 => ctrl(NUMBER_KEYS[i]),
            Self::DeleteZone => Some(Shortcut {
                ctrl: false,
                key: egui::Key::Delete,
            }),
            _ => None,
        }
    }

    /// Global hotkey as chip parts, only for `SelectWorkspace(i)` with a hotkey set.
    pub fn global_hotkey(&self, s: &ActionState) -> Option<Vec<String>> {
        let Self::SelectWorkspace(i) = *self else {
            return None;
        };
        let parts = hotkey_input::parts(&s.workspaces.get(i)?.hotkey);
        (!parts.is_empty()).then_some(parts)
    }

    pub fn enabled(&self, s: &ActionState) -> bool {
        match *self {
            Self::Launch => s.selected.is_some() && s.launch_blocker.is_none() && !s.running,
            Self::Abort => s.running,
            Self::RetryFailed => s.failed > 0 && !s.running,
            Self::Save => s.dirty,
            Self::DuplicateWorkspace
            | Self::RenameWorkspace
            | Self::DeleteWorkspace
            | Self::RecordHotkey => s.selected.is_some(),
            Self::SelectWorkspace(i) => i < s.workspaces.len(),
            Self::DrawZone => s.drawing || (s.selected.is_some() && s.has_monitors),
            Self::AlignEdges => s.zones > 0,
            Self::DeleteZone => s.zone_selected.is_some() && !s.running,
            Self::ChooseApplication | Self::ReassignZone(_) => s.zone_selected.is_some(),
            Self::Identify => s.has_monitors || s.identifying,
            Self::StartTray => !s.tray_running,
            Self::UpdateNow | Self::ReleaseNotes => s.update,
            Self::SetAppearance(appearance) => s.appearance != appearance,
            Self::NewWorkspace
            | Self::RefreshDisplays
            | Self::ToggleEventLog
            | Self::ShowWorkspace
            | Self::ShowDisplays
            | Self::ShowSettings
            | Self::ToggleSnap
            | Self::ToggleAutostart
            | Self::OpenPalette => true,
        }
    }
}

const NUMBER_KEYS: [egui::Key; 9] = [
    egui::Key::Num1,
    egui::Key::Num2,
    egui::Key::Num3,
    egui::Key::Num4,
    egui::Key::Num5,
    egui::Key::Num6,
    egui::Key::Num7,
    egui::Key::Num8,
    egui::Key::Num9,
];

/// Palette list in fixed order, without `OpenPalette` and `ReassignZone`.
pub fn all(s: &ActionState) -> Vec<Action> {
    use Action::*;
    let mut list = vec![
        Launch,
        Abort,
        RetryFailed,
        Save,
        NewWorkspace,
        DuplicateWorkspace,
        RenameWorkspace,
        DeleteWorkspace,
        RecordHotkey,
    ];
    list.extend((0..s.workspaces.len()).map(SelectWorkspace));
    list.extend([
        DrawZone,
        AlignEdges,
        ChooseApplication,
        DeleteZone,
        Identify,
        RefreshDisplays,
        ToggleEventLog,
        ShowWorkspace,
        ShowDisplays,
        ShowSettings,
        ToggleSnap,
        ToggleAutostart,
        SetAppearance(Appearance::System),
        SetAppearance(Appearance::Dark),
        SetAppearance(Appearance::Light),
        StartTray,
        UpdateNow,
        ReleaseNotes,
    ]);
    list
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortcut {
    pub ctrl: bool,
    pub key: egui::Key,
}

impl Shortcut {
    /// `["Ctrl", "K"]`; `Comma` is ",", `Escape` is "Esc", digits are "1".."9".
    pub fn parts(&self) -> Vec<String> {
        let key = match self.key {
            egui::Key::Comma => ",".to_string(),
            egui::Key::Enter => "Enter".to_string(),
            egui::Key::Escape => "Esc".to_string(),
            egui::Key::Delete => "Delete".to_string(),
            other => other.name().to_string(),
        };
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".to_string());
        }
        parts.push(key);
        parts
    }
}

/// Consumes at most one Ctrl shortcut of this frame and returns its action when enabled.
/// Matches key events exactly (Ctrl without Shift or Alt). Esc and Delete are not handled here.
pub fn shortcut_action(ctx: &egui::Context, s: &ActionState) -> Option<Action> {
    let mut candidates = all(s);
    candidates.push(Action::OpenPalette);
    ctx.input_mut(|input| {
        let (index, action) = input.events.iter().enumerate().find_map(|(index, event)| {
            let egui::Event::Key {
                key,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } = event
            else {
                return None;
            };
            if !modifiers.command || modifiers.shift || modifiers.alt {
                return None;
            }
            let action = candidates.iter().copied().find(|action| {
                action
                    .shortcut()
                    .is_some_and(|shortcut| shortcut.ctrl && shortcut.key == *key)
            })?;
            action.enabled(s).then_some((index, action))
        })?;
        input.events.remove(index);
        Some(action)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> ActionState {
        ActionState {
            workspaces: vec![
                WorkspaceInfo {
                    name: "Dev".into(),
                    hotkey: "Super+Alt+KeyD".into(),
                },
                WorkspaceInfo {
                    name: "Mail".into(),
                    hotkey: String::new(),
                },
            ],
            selected: Some(0),
            zones: 2,
            has_monitors: true,
            ..Default::default()
        }
    }

    #[test]
    fn all_lists_in_the_fixed_order_without_palette_and_reassign() {
        let list = all(&state());
        assert_eq!(list[0], Action::Launch);
        assert_eq!(list[9], Action::SelectWorkspace(0));
        assert_eq!(list[10], Action::SelectWorkspace(1));
        assert_eq!(list[11], Action::DrawZone);
        assert_eq!(*list.last().unwrap(), Action::ReleaseNotes);
        assert!(!list.contains(&Action::OpenPalette));
        assert!(!list.iter().any(|a| matches!(a, Action::ReassignZone(_))));
        assert_eq!(list.len(), 9 + 2 + 18);
    }

    #[test]
    fn labels_follow_the_state() {
        let mut s = state();
        assert_eq!(Action::Launch.label(&s), "Launch Dev");
        assert_eq!(Action::SelectWorkspace(1).label(&s), "Switch to Mail");
        assert_eq!(Action::DrawZone.label(&s), "Draw zone");
        assert_eq!(Action::ToggleEventLog.label(&s), "Show event log");
        assert_eq!(Action::ReassignZone(1).label(&s), "Reassign zone 2");
        s.selected = None;
        s.drawing = true;
        s.log_open = true;
        s.failed = 3;
        assert_eq!(Action::Launch.label(&s), "Launch");
        assert_eq!(Action::DrawZone.label(&s), "Stop drawing");
        assert_eq!(Action::ToggleEventLog.label(&s), "Hide event log");
        assert_eq!(Action::RetryFailed.label(&s), "Retry 3 failed");
        s.failed = 0;
        assert_eq!(Action::RetryFailed.label(&s), "Retry failed");
    }

    #[test]
    fn availability_follows_the_state() {
        let mut s = state();
        assert!(Action::Launch.enabled(&s));
        assert!(!Action::Abort.enabled(&s));
        assert!(!Action::Save.enabled(&s));
        assert!(!Action::DeleteZone.enabled(&s));
        assert!(!Action::UpdateNow.enabled(&s));
        assert!(!Action::SetAppearance(Appearance::System).enabled(&s));
        assert!(Action::SetAppearance(Appearance::Dark).enabled(&s));
        s.running = true;
        s.zone_selected = Some(0);
        s.failed = 1;
        assert!(!Action::Launch.enabled(&s));
        assert!(Action::Abort.enabled(&s));
        assert!(!Action::RetryFailed.enabled(&s));
        assert!(!Action::DeleteZone.enabled(&s));
        assert!(Action::ChooseApplication.enabled(&s));
        s.running = false;
        s.launch_blocker = Some("No zones");
        assert!(!Action::Launch.enabled(&s));
    }

    #[test]
    fn shortcut_chips_read_like_the_design() {
        assert_eq!(
            Action::OpenPalette.shortcut().unwrap().parts(),
            ["Ctrl", "K"]
        );
        assert_eq!(
            Action::ShowSettings.shortcut().unwrap().parts(),
            ["Ctrl", ","]
        );
        assert_eq!(
            Action::Launch.shortcut().unwrap().parts(),
            ["Ctrl", "Enter"]
        );
        assert_eq!(Action::Abort.shortcut().unwrap().parts(), ["Esc"]);
        assert_eq!(Action::DeleteZone.shortcut().unwrap().parts(), ["Delete"]);
        assert_eq!(
            Action::SelectWorkspace(2).shortcut().unwrap().parts(),
            ["Ctrl", "3"]
        );
        assert_eq!(Action::SelectWorkspace(9).shortcut(), None);
    }

    #[test]
    fn global_hotkey_uses_the_platform_super_label() {
        let s = state();
        assert_eq!(
            Action::SelectWorkspace(0).global_hotkey(&s),
            Some(vec![
                crate::os::SUPER_LABEL.to_string(),
                "Alt".into(),
                "D".into()
            ])
        );
        assert_eq!(Action::SelectWorkspace(1).global_hotkey(&s), None);
        assert_eq!(Action::Launch.global_hotkey(&s), None);
    }

    fn consume(modifiers: egui::Modifiers, key: egui::Key, s: &ActionState) -> Option<Action> {
        let ctx = egui::Context::default();
        let mut found = None;
        let input = egui::RawInput {
            events: vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| found = shortcut_action(ctx, s));
        found
    }

    #[test]
    fn shortcut_action_needs_exactly_ctrl_and_an_enabled_action() {
        let mut s = state();
        let ctrl = egui::Modifiers::COMMAND;
        assert_eq!(consume(ctrl, egui::Key::K, &s), Some(Action::OpenPalette));
        assert_eq!(consume(ctrl, egui::Key::N, &s), Some(Action::NewWorkspace));
        assert_eq!(
            consume(ctrl, egui::Key::Num2, &s),
            Some(Action::SelectWorkspace(1))
        );
        assert_eq!(consume(ctrl, egui::Key::Num3, &s), None);
        // Save is disabled while nothing changed.
        assert_eq!(consume(ctrl, egui::Key::S, &s), None);
        s.dirty = true;
        assert_eq!(consume(ctrl, egui::Key::S, &s), Some(Action::Save));
        let shifted = egui::Modifiers {
            shift: true,
            ..ctrl
        };
        assert_eq!(consume(shifted, egui::Key::S, &s), None);
        assert_eq!(consume(egui::Modifiers::NONE, egui::Key::S, &s), None);
        assert_eq!(consume(egui::Modifiers::NONE, egui::Key::Escape, &s), None);
        assert_eq!(consume(egui::Modifiers::NONE, egui::Key::Delete, &s), None);
    }
}
