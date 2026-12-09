//! Progress of one launch as the dashboard shows it: a status per zone of the launched workspace.
#![allow(dead_code)] // design-v1: wired in T12
use crate::core::launcher::{self, Outcome, Report};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub enum ZoneState {
    Waiting,
    Placing,
    Placed { reused: bool, after: Duration },
    Failed(String),
}

impl ZoneState {
    /// Placed or Failed; nothing changes a final state.
    pub fn is_final(&self) -> bool {
        matches!(self, Self::Placed { .. } | Self::Failed(_))
    }

    pub fn is_aborted(&self) -> bool {
        matches!(self, Self::Failed(error) if error == launcher::ABORTED)
    }

    pub fn word(&self) -> &'static str {
        match self {
            Self::Waiting => "Waiting",
            Self::Placing => "Placing",
            Self::Placed { .. } => "Placed",
            Self::Failed(_) if self.is_aborted() => "Aborted",
            Self::Failed(_) => "Failed",
        }
    }
}

pub struct LaunchRun {
    pub view: usize,
    /// State per zone index of the workspace; `None` for zones this run did not launch.
    pub states: Vec<Option<ZoneState>>,
    pub finished: Option<Duration>,
    /// For each launched zone, its index in the workspace; a retry launches only some zones.
    launched: Vec<usize>,
    started: Instant,
    aborted: bool,
}

impl LaunchRun {
    pub fn new(view: usize, zone_count: usize, launched: Vec<usize>) -> Self {
        let mut states = vec![None; zone_count];
        for &index in &launched {
            if let Some(state) = states.get_mut(index) {
                *state = Some(ZoneState::Waiting);
            }
        }
        Self {
            view,
            states,
            finished: None,
            launched,
            started: Instant::now(),
            aborted: false,
        }
    }

    /// Placing only moves on from Waiting; the first final report per zone wins, so late
    /// reports of an aborted or finished zone change nothing.
    pub fn apply(&mut self, report: &Report) {
        let elapsed = self.started.elapsed();
        match (&report.outcome, report.zone) {
            (Outcome::Placing, Some(zone)) => {
                if let Some(slot) = self.slot(zone) {
                    if matches!(slot, Some(ZoneState::Waiting)) {
                        *slot = Some(ZoneState::Placing);
                    }
                }
            }
            (Outcome::Placing, None) => {}
            (outcome, Some(zone)) => {
                let state = final_state(outcome, elapsed);
                if let Some(slot) = self.slot(zone) {
                    if slot.as_ref().is_some_and(|state| !state.is_final()) {
                        *slot = Some(state);
                    }
                }
            }
            // A workspace-wide failure ends every zone that is still open.
            (outcome @ Outcome::Failed(_), None) => {
                let state = final_state(outcome, elapsed);
                for slot in self.states.iter_mut().flatten() {
                    if !slot.is_final() {
                        *slot = state.clone();
                    }
                }
            }
            (_, None) => {}
        }
        if self.finished.is_none() && self.pending() == 0 {
            self.finished = Some(elapsed);
        }
    }

    fn slot(&mut self, zone: usize) -> Option<&mut Option<ZoneState>> {
        let index = *self.launched.get(zone)?;
        self.states.get_mut(index)
    }

    /// Ends every open zone as aborted. Programs that already started keep running.
    pub fn abort(&mut self) {
        for slot in self.states.iter_mut().flatten() {
            if !slot.is_final() {
                *slot = ZoneState::Failed(launcher::ABORTED.into());
            }
        }
        self.aborted = true;
        let elapsed = self.started.elapsed();
        self.finished.get_or_insert(elapsed);
    }

    pub fn is_running(&self) -> bool {
        self.finished.is_none()
    }

    pub fn pending(&self) -> usize {
        self.states
            .iter()
            .flatten()
            .filter(|state| !state.is_final())
            .count()
    }

    pub fn placing(&self) -> bool {
        self.states
            .iter()
            .flatten()
            .any(|state| *state == ZoneState::Placing)
    }

    pub fn done(&self) -> usize {
        self.total() - self.pending()
    }

    pub fn placed(&self) -> usize {
        self.states
            .iter()
            .flatten()
            .filter(|state| matches!(state, ZoneState::Placed { .. }))
            .count()
    }

    pub fn total(&self) -> usize {
        self.states.iter().flatten().count()
    }

    /// Zone indices that failed, aborted ones included.
    pub fn failed(&self) -> Vec<usize> {
        self.states
            .iter()
            .enumerate()
            .filter(|(_, state)| matches!(state, Some(ZoneState::Failed(_))))
            .map(|(index, _)| index)
            .collect()
    }

    pub fn aborted_count(&self) -> usize {
        self.states
            .iter()
            .flatten()
            .filter(|state| state.is_aborted())
            .count()
    }

    pub fn elapsed(&self) -> Duration {
        self.finished.unwrap_or_else(|| self.started.elapsed())
    }

    pub fn age(&self) -> Duration {
        self.started.elapsed()
    }

    pub fn state(&self, index: usize) -> Option<&ZoneState> {
        self.states.get(index)?.as_ref()
    }

    /// "6 of 6 placed in 5.0 s", "4 of 6 placed, 2 failed in 7.3 s",
    /// "3 of 6 placed, 1 failed, 2 aborted in 2.1 s".
    pub fn summary(&self) -> String {
        let aborted = self.aborted_count();
        let failed = self.failed().len() - aborted;
        let mut text = format!("{} of {} placed", self.placed(), self.total());
        if failed > 0 {
            text.push_str(&format!(", {failed} failed"));
        }
        if aborted > 0 {
            text.push_str(&format!(", {aborted} aborted"));
        }
        format!("{text} in {:.1} s", self.elapsed().as_secs_f32())
    }
}

fn final_state(outcome: &Outcome, elapsed: Duration) -> ZoneState {
    match outcome {
        Outcome::Placing => ZoneState::Placing,
        Outcome::Arranged | Outcome::Opened => ZoneState::Placed {
            reused: *outcome == Outcome::Arranged,
            after: elapsed,
        },
        Outcome::Failed(error) => ZoneState::Failed(error.clone()),
    }
}

pub fn describe(state: &ZoneState) -> String {
    state.word().to_string()
}

/// "just now", "3 min ago", "2 h ago".
pub fn ago(age: Duration) -> String {
    match age.as_secs() {
        0..=59 => "just now".into(),
        60..=3599 => format!("{} min ago", age.as_secs() / 60),
        _ => format!("{} h ago", age.as_secs() / 3600),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(zone: Option<usize>, outcome: Outcome) -> Report {
        Report {
            zone,
            name: String::new(),
            outcome,
        }
    }

    #[test]
    fn tracks_zones_until_every_launched_zone_reported() {
        let mut run = LaunchRun::new(0, 3, vec![0, 1, 2]);
        assert_eq!((run.pending(), run.total(), run.done()), (3, 3, 0));
        assert!(run.is_running());
        run.apply(&report(Some(1), Outcome::Placing));
        assert!(run.placing());
        assert_eq!(run.state(1), Some(&ZoneState::Placing));
        run.apply(&report(Some(0), Outcome::Arranged));
        run.apply(&report(Some(2), Outcome::Failed("No window".into())));
        assert!(run.finished.is_none());
        run.apply(&report(Some(1), Outcome::Opened));
        assert!(run.finished.is_some() && !run.is_running());
        assert_eq!((run.placed(), run.failed(), run.done()), (2, vec![2], 3));
        assert!(matches!(
            run.state(0),
            Some(ZoneState::Placed { reused: true, .. })
        ));
        assert!(matches!(
            run.state(1),
            Some(ZoneState::Placed { reused: false, .. })
        ));
    }

    #[test]
    fn placing_only_follows_waiting() {
        let mut run = LaunchRun::new(0, 1, vec![0]);
        run.apply(&report(Some(0), Outcome::Opened));
        run.apply(&report(Some(0), Outcome::Placing));
        assert!(matches!(run.state(0), Some(ZoneState::Placed { .. })));
    }

    #[test]
    fn the_first_final_report_wins() {
        let mut run = LaunchRun::new(0, 2, vec![0, 1]);
        run.apply(&report(Some(0), Outcome::Failed("No window".into())));
        run.apply(&report(Some(0), Outcome::Opened));
        assert_eq!(run.state(0), Some(&ZoneState::Failed("No window".into())));
        run.apply(&report(Some(1), Outcome::Opened));
        run.apply(&report(Some(1), Outcome::Failed("late".into())));
        assert!(matches!(run.state(1), Some(ZoneState::Placed { .. })));
    }

    #[test]
    fn retry_maps_reports_back_to_workspace_zones() {
        let mut run = LaunchRun::new(4, 5, vec![3]);
        assert_eq!(run.total(), 1);
        assert_eq!(run.state(0), None);
        run.apply(&report(Some(0), Outcome::Opened));
        assert!(matches!(run.states[3], Some(ZoneState::Placed { .. })));
        assert_eq!(run.placed(), 1);
    }

    #[test]
    fn workspace_failure_ends_open_zones_only() {
        let mut run = LaunchRun::new(0, 3, vec![0, 1, 2]);
        run.apply(&report(Some(0), Outcome::Arranged));
        run.apply(&report(Some(1), Outcome::Placing));
        run.apply(&report(
            None,
            Outcome::Failed("GNOME bridge unavailable".into()),
        ));
        assert!(matches!(run.states[0], Some(ZoneState::Placed { .. })));
        let failed = Some(ZoneState::Failed("GNOME bridge unavailable".into()));
        assert_eq!(run.states[1], failed);
        assert_eq!(run.states[2], failed);
        assert!(run.finished.is_some());
        assert_eq!(ago(Duration::from_secs(150)), "2 min ago");
    }

    #[test]
    fn abort_ends_open_zones_and_ignores_late_reports() {
        let mut run = LaunchRun::new(0, 3, vec![0, 1, 2]);
        run.apply(&report(Some(0), Outcome::Opened));
        run.apply(&report(Some(1), Outcome::Placing));
        run.abort();
        assert!(run.aborted && !run.is_running());
        assert!(matches!(run.states[0], Some(ZoneState::Placed { .. })));
        for index in [1, 2] {
            assert!(run.state(index).unwrap().is_aborted());
            assert_eq!(run.state(index).unwrap().word(), "Aborted");
        }
        assert_eq!(run.aborted_count(), 2);
        assert_eq!(run.failed(), vec![1, 2]);
        assert_eq!(run.pending(), 0);
        run.apply(&report(Some(1), Outcome::Opened));
        run.apply(&report(Some(2), Outcome::Placing));
        assert!(run.state(1).unwrap().is_aborted());
        assert!(run.state(2).unwrap().is_aborted());
        assert!(!run.placing());
    }

    #[test]
    fn words_name_each_state() {
        assert_eq!(ZoneState::Waiting.word(), "Waiting");
        assert_eq!(ZoneState::Placing.word(), "Placing");
        let placed = ZoneState::Placed {
            reused: false,
            after: Duration::ZERO,
        };
        assert_eq!(describe(&placed), "Placed");
        assert_eq!(ZoneState::Failed("x".into()).word(), "Failed");
        assert!(placed.is_final() && !ZoneState::Placing.is_final());
    }

    #[test]
    fn summaries_follow_the_wording() {
        let run_with = |opened: usize, failed: usize, aborted: usize| {
            let total = opened + failed + aborted;
            let mut run = LaunchRun::new(0, total, (0..total).collect());
            for zone in 0..opened {
                run.apply(&report(Some(zone), Outcome::Opened));
            }
            for zone in opened..opened + failed {
                run.apply(&report(Some(zone), Outcome::Failed("x".into())));
            }
            run.abort();
            run.finished = Some(Duration::from_millis(5040));
            run
        };
        assert_eq!(run_with(6, 0, 0).summary(), "6 of 6 placed in 5.0 s");
        assert_eq!(
            run_with(4, 2, 0).summary(),
            "4 of 6 placed, 2 failed in 5.0 s"
        );
        assert_eq!(
            run_with(3, 0, 3).summary(),
            "3 of 6 placed, 3 aborted in 5.0 s"
        );
        assert_eq!(
            run_with(3, 1, 2).summary(),
            "3 of 6 placed, 1 failed, 2 aborted in 5.0 s"
        );
    }
}
