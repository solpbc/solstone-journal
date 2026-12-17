// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Waiting for a Windows service run, and undoing a journal folder switch
//! whose journal did not start.
//!
//! Both are decisions over steps the caller performs, so every failure can be
//! driven here without a Task Scheduler.

/// What one look at the registered task says about the run being waited for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowsRunState {
    /// An instance is listed, or the task is queued or running.
    Present,
    /// No instance is listed and the task is ready or disabled.
    Absent,
    /// The task could not be read.
    Unknown,
}

/// How a wait for a service run to report ready finished.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowsRunWait<M> {
    Ready(M),
    /// The run ended without reporting ready.
    Ended,
    TimedOut,
}

/// Wait for a service run to report ready or to end, whichever is first.
///
/// 🔴 The installed forwarder relaunches a supervisor that dies up to ten
/// times, five seconds apart, then exits. For about a minute that run is
/// listed and will never be ready. Waiting on readiness alone kept a start
/// going for its full bound after the run had ended, and failed a stop that
/// only had to outlast it (measured on Windows 11).
///
/// Two readbacks in a row have to find the run gone, so a run the scheduler
/// has started but not listed yet is not taken for one that ended. A task that
/// cannot be read says nothing either way.
pub fn windows_wait_ready_or_ended<M>(
    ready: &mut dyn FnMut() -> Option<M>,
    run: &mut dyn FnMut() -> WindowsRunState,
    expired: &mut dyn FnMut() -> bool,
) -> WindowsRunWait<M> {
    let mut absent = 0;
    loop {
        if let Some(marker) = ready() {
            return WindowsRunWait::Ready(marker);
        }
        if expired() {
            return WindowsRunWait::TimedOut;
        }
        match run() {
            WindowsRunState::Present => absent = 0,
            WindowsRunState::Unknown => {}
            WindowsRunState::Absent => {
                absent += 1;
                if absent == 2 {
                    return WindowsRunWait::Ended;
                }
            }
        }
    }
}

/// The folder a switch moves between.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowsSwitchSide {
    /// The folder the journal ran from before the switch.
    Previous,
    /// The folder the switch moved to.
    Target,
}

/// What a saved record was read to name.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowsSwitchNamed {
    Side(WindowsSwitchSide),
    /// No task is registered, and none was before the switch.
    Absent,
    /// The task is on the third folder it was left on before the switch.
    Third,
    /// Neither folder: something else changed it.
    Elsewhere,
    Unreadable,
}

impl WindowsSwitchNamed {
    /// An absent registration is valid only when there was no task to restore.
    pub fn restored(records: [Self; 3]) -> bool {
        use WindowsSwitchSide::Previous;
        matches!(
            records,
            [
                Self::Side(Previous),
                Self::Side(Previous),
                Self::Side(Previous) | Self::Absent
            ]
        )
    }
}

/// The three saved records that together choose the journal folder, in the
/// order a switch writes them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowsSwitchRecord {
    Identity,
    Config,
    Task,
}

const SWITCH_RECORDS: [WindowsSwitchRecord; 3] = [
    WindowsSwitchRecord::Identity,
    WindowsSwitchRecord::Config,
    WindowsSwitchRecord::Task,
];

/// What became of the target folder's run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowsSwitchQuiesce {
    /// Nothing runs from the target folder, and nothing will start it.
    Ended,
    /// It reported ready after all: the target works, only slowly.
    Ready,
    /// The run did not end. Its task is disabled, so a restarted computer does
    /// not start it again.
    Running,
    /// The task was changed by another switch.
    Changed,
    /// The scheduler would not say, or would not disable the task.
    Unknown,
}

/// The steps [`windows_switch_undo`] drives.
pub struct WindowsSwitchUndoSteps<'a> {
    /// Wait for the target's run to end, and disable its task.
    pub quiesce: &'a mut dyn FnMut() -> WindowsSwitchQuiesce,
    /// Make a record that names the other side, or that the switch never moved,
    /// name this one. Return its readback, even if the operation failed.
    pub point: &'a mut dyn FnMut(WindowsSwitchRecord, WindowsSwitchSide) -> WindowsSwitchNamed,
    /// Read what a record names now.
    pub named: &'a mut dyn FnMut(WindowsSwitchRecord) -> WindowsSwitchNamed,
    /// Let the registered task start again.
    pub enable: &'a mut dyn FnMut(),
    /// Start the journal from the previous folder and say whether it is ready.
    pub start_previous: &'a mut dyn FnMut() -> bool,
}

/// Where an undone switch left the journal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowsSwitchUndo {
    /// The target became ready while its run was waited for. Nothing changed.
    TargetReady,
    /// All three records name the previous folder, and its journal runs.
    Running,
    /// The records are back. The previous folder's journal was stopped before
    /// the switch, and still is.
    Stopped,
    /// The records are back, but the previous folder's journal did not start
    /// either.
    NotStarted,
    /// All three records still name the target, because one of them could not be
    /// moved or the scheduler did not answer.
    Kept,
    /// All three records still name the target, whose run neither became
    /// ready nor ended.
    StillRunning,
    /// The observations that prevented a verified outcome. Keep them for
    /// diagnostics rather than asking the scheduler again after the decision.
    Unverified {
        records: [WindowsSwitchNamed; 3],
        running: bool,
    },
}

/// Undo a switch that failed after it began to move the records.
///
/// 🔴 Every side in the outcome comes from reading the records, never from
/// what a step reported. A Task Scheduler request that fails may still have
/// changed the task, and taking that failure for "unchanged" would put the
/// other two records on the other folder.
///
/// No record moves while the target may still run, or while something else
/// changed one of them or it cannot be read. A record that will not move sends
/// all three to the target, so one failure leaves them on one side.
///
/// A task the switch never moved is the exception, because the target cannot
/// hold it: the other two go back. One that was absent stays absent, since
/// registering it would start a journal its owner had not asked for.
pub fn windows_switch_undo(
    restart_previous: bool,
    steps: WindowsSwitchUndoSteps<'_>,
) -> WindowsSwitchUndo {
    use WindowsSwitchNamed::{Absent, Elsewhere, Side, Third, Unreadable};
    use WindowsSwitchSide::{Previous, Target};

    use WindowsSwitchQuiesce::{Changed, Ended, Ready, Running, Unknown};
    use WindowsSwitchUndo as Undo;

    let run = (steps.quiesce)();
    let mut records = SWITCH_RECORDS.map(&mut *steps.named);
    if run == Changed {
        records[WindowsSwitchRecord::Task as usize] = Elsewhere;
    }
    if run != Ended || records.contains(&Elsewhere) || records.contains(&Unreadable) {
        if !matches!(run, Running | Changed) {
            (steps.enable)();
        }
        if records == [Side(Target); 3] {
            match run {
                Ready => return Undo::TargetReady,
                Running => return Undo::StillRunning,
                Unknown => return Undo::Kept,
                _ => {}
            }
        }
        return Undo::Unverified {
            records,
            running: run == Running,
        };
    }

    for record in SWITCH_RECORDS {
        let at = record as usize;
        if matches!(records[at], Side(Previous) | Absent) {
            continue;
        }
        records[at] = (steps.point)(record, Previous);
        match records[at] {
            Side(Previous) => continue,
            Elsewhere | Third => return unsettled(records, steps.enable),
            _ => {}
        }

        // A failed write can still have landed. Only compensate while the
        // records still belong to this switch.
        records = SWITCH_RECORDS.map(&mut *steps.named);
        if !records.contains(&Elsewhere) && !records.contains(&Unreadable) {
            for moved in SWITCH_RECORDS.into_iter().rev() {
                if records[moved as usize] != Side(Target) {
                    let found = (steps.point)(moved, Target);
                    records[moved as usize] = found;
                    if matches!(found, Elsewhere | Unreadable) {
                        return unsettled(records, steps.enable);
                    }
                }
            }
            records = SWITCH_RECORDS.map(&mut *steps.named);
        }
        if records == [Side(Target); 3] {
            (steps.enable)();
            return Undo::Kept;
        }
        return unsettled(records, steps.enable);
    }

    // An earlier record can change while a later one is being written.
    let restored = SWITCH_RECORDS.map(&mut *steps.named);
    if !WindowsSwitchNamed::restored(restored) {
        return unsettled(restored, steps.enable);
    }
    if !restart_previous {
        return Undo::Stopped;
    }
    let started = (steps.start_previous)();
    let after = SWITCH_RECORDS.map(&mut *steps.named);
    if after != [Side(Previous); 3] {
        return unsettled(after, steps.enable);
    }
    if started {
        return Undo::Running;
    }
    (steps.enable)();
    Undo::NotStarted
}

fn unsettled(records: [WindowsSwitchNamed; 3], enable: &mut dyn FnMut()) -> WindowsSwitchUndo {
    enable();
    WindowsSwitchUndo::Unverified {
        records,
        running: false,
    }
}

#[cfg(test)]
mod tests {
    use super::WindowsSwitchNamed::{Absent, Elsewhere, Side, Third, Unreadable};
    use super::WindowsSwitchRecord::{Config, Identity, Task};
    use super::WindowsSwitchSide::{Previous, Target};
    use super::*;
    use std::cell::RefCell;

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Step {
        Quiesce,
        Point(WindowsSwitchRecord, WindowsSwitchSide),
        Enable,
        StartPrevious,
    }

    /// How a move goes wrong.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Fault {
        ChangesNothing,
        ConcurrentChange(WindowsSwitchRecord),
        /// It moves, and then this many reads of it fail.
        LeavesItUnreadable(u32),
    }

    /// An installation after a failed start: every record names the target and
    /// its task is enabled.
    struct Installation {
        named: [WindowsSwitchNamed; 3],
        enabled: bool,
        quiesced: WindowsSwitchQuiesce,
        previous_starts: bool,
        unreadable: [u32; 3],
        faults: Vec<(WindowsSwitchRecord, WindowsSwitchSide, Fault)>,
        steps: Vec<Step>,
    }

    impl Installation {
        fn after_a_failed_start() -> Self {
            Self {
                named: [Side(Target); 3],
                enabled: true,
                quiesced: WindowsSwitchQuiesce::Ended,
                previous_starts: true,
                unreadable: [0; 3],
                faults: Vec::new(),
                steps: Vec::new(),
            }
        }

        fn failing(faults: &[(WindowsSwitchRecord, WindowsSwitchSide, Fault)]) -> Self {
            Self {
                faults: faults.to_vec(),
                ..Self::after_a_failed_start()
            }
        }

        fn moved(&self) -> bool {
            self.steps
                .iter()
                .any(|step| matches!(step, Step::Point(..)))
        }

        fn undo(self, restart_previous: bool) -> (WindowsSwitchUndo, Self) {
            let state = RefCell::new(self);
            let outcome = windows_switch_undo(
                restart_previous,
                WindowsSwitchUndoSteps {
                    quiesce: &mut || {
                        let mut state = state.borrow_mut();
                        state.steps.push(Step::Quiesce);
                        // Only the target's own task is disabled.
                        if !matches!(
                            state.quiesced,
                            WindowsSwitchQuiesce::Ready | WindowsSwitchQuiesce::Changed
                        ) && state.named[Task as usize] == Side(Target)
                        {
                            state.enabled = false;
                        }
                        state.quiesced
                    },
                    point: &mut |record, side| {
                        let mut state = state.borrow_mut();
                        state.steps.push(Step::Point(record, side));
                        let fault = state
                            .faults
                            .iter()
                            .find(|(at, to, _)| *at == record && *to == side)
                            .map(|(_, _, fault)| *fault);
                        // Only a record that reads as movable is written.
                        let at = record as usize;
                        if state.unreadable[at] > 0
                            || !matches!(state.named[at], Side(_) | Absent | Third)
                            || fault == Some(Fault::ChangesNothing)
                        {
                            return state.named[at];
                        }
                        // A new registration is enabled.
                        state.enabled |= state.named[at] == Absent;
                        state.named[at] = Side(side);
                        if let Some(Fault::ConcurrentChange(changed)) = fault {
                            state.named[changed as usize] = Elsewhere;
                        }
                        if let Some(Fault::LeavesItUnreadable(reads)) = fault {
                            state.unreadable[at] = reads - 1;
                            return Unreadable;
                        }
                        state.named[at]
                    },
                    named: &mut |record| {
                        let mut state = state.borrow_mut();
                        let at = record as usize;
                        if state.unreadable[at] > 0 {
                            state.unreadable[at] -= 1;
                            return Unreadable;
                        }
                        state.named[at]
                    },
                    enable: &mut || {
                        let mut state = state.borrow_mut();
                        state.steps.push(Step::Enable);
                        state.enabled = true;
                    },
                    start_previous: &mut || {
                        let mut state = state.borrow_mut();
                        state.steps.push(Step::StartPrevious);
                        state.enabled |= state.previous_starts;
                        state.previous_starts
                    },
                },
            );
            (outcome, state.into_inner())
        }
    }

    #[test]
    fn a_failed_start_puts_every_record_back_and_starts_the_previous_journal() {
        let (outcome, after) = Installation::after_a_failed_start().undo(true);
        assert_eq!(outcome, WindowsSwitchUndo::Running);
        assert_eq!(after.named, [Side(Previous); 3]);
        assert!(after.enabled);
        assert_eq!(
            after.steps,
            [
                Step::Quiesce,
                Step::Point(Identity, Previous),
                Step::Point(Config, Previous),
                Step::Point(Task, Previous),
                Step::StartPrevious,
            ]
        );
    }

    #[test]
    fn a_journal_its_owner_had_stopped_is_put_back_stopped() {
        let (outcome, after) = Installation::after_a_failed_start().undo(false);
        assert_eq!(outcome, WindowsSwitchUndo::Stopped);
        assert_eq!(after.named, [Side(Previous); 3]);
        assert!(!after.enabled);
        assert!(!after.steps.contains(&Step::StartPrevious));
    }

    #[test]
    fn a_previous_journal_that_does_not_start_either_keeps_its_records_and_may_try_again() {
        let mut installation = Installation::after_a_failed_start();
        installation.previous_starts = false;
        let (outcome, after) = installation.undo(true);
        assert_eq!(outcome, WindowsSwitchUndo::NotStarted);
        assert_eq!(after.named, [Side(Previous); 3]);
        assert!(after.enabled);
    }

    #[test]
    fn a_target_that_turns_out_to_work_is_left_alone() {
        let mut installation = Installation::after_a_failed_start();
        installation.quiesced = WindowsSwitchQuiesce::Ready;
        installation.enabled = false;
        let (outcome, after) = installation.undo(true);
        assert_eq!(outcome, WindowsSwitchUndo::TargetReady);
        assert!(!after.moved());
        assert!(after.enabled);
    }

    #[test]
    fn a_target_run_that_does_not_end_moves_no_record_and_is_not_started_again() {
        let mut installation = Installation::after_a_failed_start();
        installation.quiesced = WindowsSwitchQuiesce::Running;
        let (outcome, after) = installation.undo(true);
        assert_eq!(outcome, WindowsSwitchUndo::StillRunning);
        assert!(!after.moved());
        assert!(!after.enabled);
    }

    #[test]
    fn a_record_that_names_neither_folder_or_cannot_be_read_moves_nothing() {
        for quiesced in [
            WindowsSwitchQuiesce::Ended,
            WindowsSwitchQuiesce::Running,
            WindowsSwitchQuiesce::Unknown,
            WindowsSwitchQuiesce::Ready,
        ] {
            for record in SWITCH_RECORDS {
                for named in [Elsewhere, Unreadable] {
                    let mut installation = Installation::after_a_failed_start();
                    installation.quiesced = quiesced;
                    installation.named[record as usize] = named;
                    let (outcome, after) = installation.undo(true);
                    assert_eq!(
                        outcome,
                        WindowsSwitchUndo::Unverified {
                            records: after.named,
                            running: quiesced == WindowsSwitchQuiesce::Running,
                        }
                    );
                    assert!(!after.moved(), "{record:?}");
                    // Enabling it would start a target that still runs again.
                    if record != Task {
                        assert_eq!(after.enabled, quiesced != WindowsSwitchQuiesce::Running);
                    }
                }
            }
        }
    }

    #[test]
    fn a_change_during_restore_or_compensation_stops_further_writes() {
        for (faults, last) in [
            (
                vec![(Identity, Previous, Fault::ConcurrentChange(Identity))],
                Step::Point(Identity, Previous),
            ),
            (
                vec![(Task, Previous, Fault::ConcurrentChange(Config))],
                Step::Point(Task, Previous),
            ),
            (
                vec![
                    (Task, Previous, Fault::ChangesNothing),
                    (Config, Target, Fault::ConcurrentChange(Config)),
                ],
                Step::Point(Config, Target),
            ),
            (
                vec![
                    (Task, Previous, Fault::ChangesNothing),
                    (Identity, Target, Fault::ConcurrentChange(Identity)),
                ],
                Step::Point(Identity, Target),
            ),
        ] {
            let (outcome, after) = Installation::failing(&faults).undo(true);
            assert!(after.named.contains(&Elsewhere));
            assert_eq!(
                outcome,
                WindowsSwitchUndo::Unverified {
                    records: after.named,
                    running: false
                }
            );
            assert!(after.steps.ends_with(&[last, Step::Enable]));
        }
    }

    #[test]
    fn an_observed_task_change_is_not_forgotten_if_target_reappears() {
        let mut installation = Installation::after_a_failed_start();
        installation.quiesced = WindowsSwitchQuiesce::Changed;
        let (outcome, after) = installation.undo(true);
        assert_eq!(
            outcome,
            WindowsSwitchUndo::Unverified {
                records: [Side(Target), Side(Target), Elsewhere],
                running: false
            }
        );
        assert_eq!(after.steps, [Step::Quiesce]);
    }

    #[test]
    fn a_running_target_with_split_settings_stays_disabled() {
        let mut installation = Installation::after_a_failed_start();
        installation.quiesced = WindowsSwitchQuiesce::Running;
        installation.named[Config as usize] = Side(Previous);
        let (outcome, after) = installation.undo(true);
        assert_eq!(
            outcome,
            WindowsSwitchUndo::Unverified {
                records: after.named,
                running: true
            }
        );
        assert_eq!(after.steps, [Step::Quiesce]);
        assert!(!after.enabled);
    }

    #[test]
    fn a_scheduler_that_does_not_answer_moves_no_record_and_claims_no_run() {
        let mut installation = Installation::after_a_failed_start();
        installation.quiesced = WindowsSwitchQuiesce::Unknown;
        let (outcome, after) = installation.undo(true);
        assert_eq!(outcome, WindowsSwitchUndo::Kept);
        assert!(!after.moved());
        assert!(after.enabled);

        let mut installation = Installation::after_a_failed_start();
        installation.quiesced = WindowsSwitchQuiesce::Unknown;
        installation.named[Task as usize] = Side(Previous);
        let (outcome, after) = installation.undo(true);
        assert!(matches!(
            outcome,
            WindowsSwitchUndo::Unverified { running: false, .. }
        ));
        assert!(!after.moved());
    }

    #[test]
    fn a_task_that_was_never_registered_stays_absent_while_the_other_records_go_back() {
        let never_registered = |faults: &[_]| {
            let mut installation = Installation::failing(faults);
            installation.named[Task as usize] = Absent;
            installation.enabled = false;
            installation
        };
        let (outcome, after) = never_registered(&[]).undo(false);
        assert_eq!(outcome, WindowsSwitchUndo::Stopped);
        assert_eq!(after.named, [Side(Previous), Side(Previous), Absent]);
        assert!(!after.enabled);

        // With another record stuck on the target, it has to name the target.
        let stuck = (Identity, Previous, Fault::ChangesNothing);
        let (outcome, after) = never_registered(&[stuck]).undo(false);
        assert_eq!(outcome, WindowsSwitchUndo::Kept);
        assert_eq!(after.named, [Side(Target); 3]);
        let refused = (Task, Target, Fault::ChangesNothing);
        let (outcome, _) = never_registered(&[stuck, refused]).undo(false);
        assert!(matches!(
            outcome,
            WindowsSwitchUndo::Unverified { running: false, .. }
        ));
    }

    #[test]
    fn a_task_left_on_a_third_folder_is_settled_or_reported() {
        let left = |faults: &[_]| {
            let mut installation = Installation::failing(faults);
            installation.named[Task as usize] = Third;
            installation
        };
        let (outcome, after) = left(&[]).undo(true);
        assert_eq!(outcome, WindowsSwitchUndo::Running);
        assert_eq!(after.named, [Side(Previous); 3]);

        let refused = (Task, Previous, Fault::ChangesNothing);
        for restart_previous in [false, true] {
            let (outcome, after) = left(&[refused]).undo(restart_previous);
            assert!(matches!(
                outcome,
                WindowsSwitchUndo::Unverified { running: false, .. }
            ));
            assert_eq!(after.named, [Side(Previous), Side(Previous), Third]);
            assert!(!after.steps.contains(&Step::StartPrevious));
        }
    }

    #[test]
    fn a_registration_that_failed_or_only_seemed_to_goes_back_from_wherever_the_task_is() {
        for task in [Previous, Target] {
            let mut installation = Installation::after_a_failed_start();
            installation.named[Task as usize] = Side(task);
            let (outcome, after) = installation.undo(true);
            assert_eq!(outcome, WindowsSwitchUndo::Running, "{task:?}");
            assert_eq!(after.named, [Side(Previous); 3], "{task:?}");
            assert_eq!(
                after.steps.contains(&Step::Point(Task, Previous)),
                task == Target
            );
        }
    }

    #[test]
    fn one_record_that_will_not_move_leaves_all_three_on_the_target() {
        for record in SWITCH_RECORDS {
            let (outcome, after) =
                Installation::failing(&[(record, Previous, Fault::ChangesNothing)]).undo(true);
            assert_eq!(outcome, WindowsSwitchUndo::Kept, "{record:?}");
            assert_eq!(after.named, [Side(Target); 3], "{record:?}");
            assert!(after.enabled, "{record:?}");
            assert!(!after.steps.contains(&Step::StartPrevious), "{record:?}");
        }
    }

    #[test]
    fn a_record_that_cannot_be_read_after_a_move_is_never_claimed_to_be_back() {
        for record in SWITCH_RECORDS {
            let once = (record, Previous, Fault::LeavesItUnreadable(1));
            let (outcome, after) = Installation::failing(&[once]).undo(true);
            assert_eq!(outcome, WindowsSwitchUndo::Kept, "{record:?}");
            assert_eq!(after.named, [Side(Target); 3], "{record:?}");

            let always = (record, Previous, Fault::LeavesItUnreadable(u32::MAX));
            let (outcome, after) = Installation::failing(&[always]).undo(true);
            assert!(matches!(
                outcome,
                WindowsSwitchUndo::Unverified { running: false, .. }
            ));
            assert!(!after.steps.contains(&Step::StartPrevious), "{record:?}");
        }
    }

    #[test]
    fn a_second_failure_while_going_back_is_never_reported_as_settled() {
        for (index, record) in SWITCH_RECORDS.into_iter().enumerate() {
            for stuck in &SWITCH_RECORDS[..index] {
                let (outcome, after) = Installation::failing(&[
                    (record, Previous, Fault::ChangesNothing),
                    (*stuck, Target, Fault::ChangesNothing),
                ])
                .undo(true);
                assert!(matches!(
                    outcome,
                    WindowsSwitchUndo::Unverified { running: false, .. }
                ));
                assert!(!after.steps.contains(&Step::StartPrevious));
            }
        }
    }

    /// Plays one readback per turn; the wait expires when they run out.
    fn wait(turns: &[(Option<u32>, WindowsRunState)]) -> WindowsRunWait<u32> {
        let turn = RefCell::new(0);
        windows_wait_ready_or_ended(
            &mut || turns.get(*turn.borrow()).and_then(|(marker, _)| *marker),
            &mut || {
                let state = turns[*turn.borrow()].1;
                *turn.borrow_mut() += 1;
                state
            },
            &mut || *turn.borrow() >= turns.len(),
        )
    }

    #[test]
    fn a_run_that_reports_ready_is_ready() {
        use WindowsRunState::{Absent, Present};
        assert_eq!(
            wait(&[(None, Present), (Some(7), Present)]),
            WindowsRunWait::Ready(7)
        );
        // Readiness is read before the task, so it wins over an old readback.
        assert_eq!(
            wait(&[(None, Absent), (Some(7), Absent)]),
            WindowsRunWait::Ready(7)
        );
    }

    #[test]
    fn a_run_that_is_gone_twice_in_a_row_has_ended() {
        use WindowsRunState::{Absent, Present, Unknown};
        assert_eq!(
            wait(&[(None, Present), (None, Absent), (None, Absent)]),
            WindowsRunWait::Ended
        );
        assert_eq!(
            wait(&[(None, Absent), (None, Unknown), (None, Absent)]),
            WindowsRunWait::Ended
        );
    }

    #[test]
    fn a_run_that_was_only_missing_once_or_cannot_be_read_has_not_ended() {
        use WindowsRunState::{Absent, Present, Unknown};
        assert_eq!(
            wait(&[(None, Absent), (None, Present), (None, Absent)]),
            WindowsRunWait::TimedOut
        );
        assert_eq!(
            wait(&[(None, Unknown), (None, Unknown), (None, Unknown)]),
            WindowsRunWait::TimedOut
        );
    }
}
