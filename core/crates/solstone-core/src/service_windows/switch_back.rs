// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Going back to the previous journal folder when a switch fails after it began
//! to move the saved records, above all when the new folder's journal does not
//! start. `windows_switch_undo` decides; this module performs its steps.

use WindowsSwitchNamed::{Absent, Elsewhere, Side, Third, Unreadable};
use WindowsSwitchSide::{Previous, Target};
use solstone_core_service_unit::{
    WindowsSwitchNamed, WindowsSwitchQuiesce, WindowsSwitchRecord, WindowsSwitchSide,
    WindowsSwitchUndo, WindowsSwitchUndoSteps, windows_switch_undo,
};
use solstone_core_setup::user_config::{
    CleanupConfigError, cleanup_journal_from_toml, default_journal,
};

use super::*;

/// How long a target run that is not ready may take to end. Its forwarder
/// relaunches a supervisor that dies ten times, five seconds apart, so this
/// covers attempts of about twenty seconds each.
const RUN_END_TIMEOUT: Duration = Duration::from_secs(300);

/// How often a record that did not move is tried again, a second apart: another
/// program may hold its file for a moment.
const MOVE_ATTEMPTS: usize = 3;

/// The contexts and settings on either side of a journal folder change.
pub(super) struct FolderSwitch {
    pub(super) previous: ServiceContext,
    pub(super) target: ServiceContext,
    pub(super) previous_binding: InstallationBinding,
    pub(super) target_token: JournalToken,
    pub(super) root_token: RootToken,
    pub(super) home: PathBuf,
    pub(super) config_path: PathBuf,
    pub(super) config_before: Option<Vec<u8>>,
    pub(super) config_switched: Vec<u8>,
    pub(super) registered: bool,
    /// The folder the task named before the switch, if one was registered.
    pub(super) task_before: Option<String>,
    pub(super) restart_previous: bool,
}

impl FolderSwitch {
    pub(super) fn config_failed(
        &self,
        error: std::io::Error,
        rollback: Result<(), IdentityError>,
        was_running: bool,
    ) -> ExitCode {
        let code = task_error(error);
        if let Err(error) = &rollback {
            let _ = task_error(error);
        }
        let records = [
            WindowsSwitchRecord::Identity,
            WindowsSwitchRecord::Config,
            WindowsSwitchRecord::Task,
        ]
        .map(|record| self.named(record));
        if rollback.is_ok() && records[0] == Side(Previous) && records[2] == Side(Previous) {
            restore_old_run_intent(&self.previous, was_running, self.restart_previous);
        }
        if rollback.is_ok() && WindowsSwitchNamed::restored(records) {
            return code;
        }
        self.report(WindowsSwitchUndo::Unverified {
            records,
            running: false,
        })
    }

    pub(super) fn undo(&self) -> ExitCode {
        let outcome = windows_switch_undo(
            self.restart_previous,
            WindowsSwitchUndoSteps {
                quiesce: &mut || self.quiesce(),
                point: &mut |record, side| self.point(record, side),
                named: &mut |record| self.named(record),
                enable: &mut || self.enable(),
                start_previous: &mut || start_task(&self.previous).is_ok(),
            },
        );
        self.report(outcome)
    }

    fn report(&self, outcome: WindowsSwitchUndo) -> ExitCode {
        // One line, printed last: it is the one the journal app shows.
        match outcome {
            WindowsSwitchUndo::TargetReady => {
                if let Err(error) =
                    sign_in_resume::clear(&self.target.owner.path(), &self.target.guard.id.as_hex())
                {
                    log::warn!("could not clear the sign-in resume: {error}");
                }
                println!(
                    "{}",
                    crate::host_text("journal.cli.host.windows.service.your.journal.is.ready")
                );
                ExitCode::SUCCESS
            }
            WindowsSwitchUndo::Running => {
                self.say("journal.cli.host.windows.service.switch.returned.running")
            }
            WindowsSwitchUndo::Stopped => {
                self.say("journal.cli.host.windows.service.switch.returned.stopped")
            }
            WindowsSwitchUndo::NotStarted => {
                self.say("journal.cli.host.windows.service.switch.returned.not.started")
            }
            WindowsSwitchUndo::Kept => self.say("journal.cli.host.windows.service.switch.stayed"),
            WindowsSwitchUndo::StillRunning => task_error(still_running(&self.target.journal)),
            WindowsSwitchUndo::Unverified { records, running } => {
                let detail = ["identity", "config.toml", "task"]
                    .into_iter()
                    .zip(records)
                    .map(|(name, record)| match record {
                        Side(side) => format!("{name}: {}", self.context(side).journal.display()),
                        Absent => format!("{name}: none"),
                        Third => format!(
                            "{name}: {}",
                            self.task_before.as_deref().unwrap_or_default()
                        ),
                        Elsewhere => format!("{name}: changed"),
                        Unreadable => format!("{name}: unreadable"),
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
                let _ = task_error(crate::host_display(
                    "journal.cli.host.windows.service.switch.rollback.failed",
                    [("error", &detail)],
                ));
                task_error_with_code(
                    recovery_message(
                        records,
                        running,
                        &self.target.journal,
                        &self.previous.journal,
                    ),
                    post_update_drift_exit_code(),
                )
            }
        }
    }

    fn say(&self, message: &str) -> ExitCode {
        task_error(crate::host_display(
            message,
            [
                ("target", &self.target.journal.display()),
                ("previous", &self.previous.journal.display()),
            ],
        ))
    }

    fn context(&self, side: WindowsSwitchSide) -> &ServiceContext {
        match side {
            WindowsSwitchSide::Previous => &self.previous,
            WindowsSwitchSide::Target => &self.target,
        }
    }

    fn token(&self, side: WindowsSwitchSide) -> &JournalToken {
        match side {
            WindowsSwitchSide::Previous => &self.previous_binding.journal_token,
            WindowsSwitchSide::Target => &self.target_token,
        }
    }

    fn token_named(&self, token: &JournalToken) -> WindowsSwitchNamed {
        [WindowsSwitchSide::Previous, WindowsSwitchSide::Target]
            .into_iter()
            .find(|side| self.token(*side) == token)
            .map_or(WindowsSwitchNamed::Elsewhere, WindowsSwitchNamed::Side)
    }

    /// The task stays enabled while its run is waited for, so a sign-out or a
    /// crash in those minutes leaves it able to start. It is disabled once
    /// nothing runs, and then looked at again in case a trigger came first.
    ///
    /// A scheduler request that fails says nothing about the run, so it is made
    /// again rather than reported as a run that did not end.
    fn quiesce(&self) -> WindowsSwitchQuiesce {
        let deadline = Instant::now() + RUN_END_TIMEOUT;
        let mut refused = None;
        while Instant::now() < deadline + STOP_TIMEOUT {
            let Some(now) = self.inspect() else {
                std::thread::sleep(READY_WAIT_SLICE);
                continue;
            };
            // Not the target's task (the registration may never have landed),
            // so nothing of the target's runs and there is nothing to disable.
            if let Some(outcome) = task_quiescence(self.task_named(&now), !now.instances.is_empty())
            {
                return outcome;
            }
            if now.state == Some(TASK_STATE_DISABLED) && now.instances.is_empty() {
                return WindowsSwitchQuiesce::Ended;
            }
            let waited = wait_ready_or_ended(&self.target, true, deadline);
            if matches!(waited, WindowsRunWait::Ready(_)) {
                return WindowsSwitchQuiesce::Ready;
            }
            let Some(before) = self.inspect() else {
                std::thread::sleep(READY_WAIT_SLICE);
                continue;
            };
            if let Some(outcome) =
                task_quiescence(self.task_named(&before), !before.instances.is_empty())
            {
                return outcome;
            }
            match self.disable(&before, &mut refused) {
                Some(now) if self.task_named(&now) == Elsewhere => {
                    return WindowsSwitchQuiesce::Changed;
                }
                Some(now) if now.instances.is_empty() => {}
                Some(_) if matches!(waited, WindowsRunWait::TimedOut) => {
                    return WindowsSwitchQuiesce::Running;
                }
                _ => std::thread::sleep(READY_WAIT_SLICE),
            }
        }
        log::warn!(
            "could not disable the new folder's service task: {}",
            refused.as_deref().unwrap_or("the scheduler did not answer")
        );
        WindowsSwitchQuiesce::Unknown
    }

    /// Asked again until the bound, so a refusal is not printed each time.
    fn disable(&self, before: &Snapshot, refused: &mut Option<String>) -> Option<Snapshot> {
        task_scheduler::execute_until(
            &self.target.scheduler,
            &self.target.sid,
            &self.target.guard.id.as_hex(),
            Operation::SetEnabled {
                before,
                enabled: false,
            },
            Instant::now() + STOP_TIMEOUT,
        )
        .map_err(|error| *refused = Some(error))
        .ok()
        .filter(|after| {
            after
                .validation_xml
                .as_deref()
                .and_then(|xml| parse_windows_task_xml(xml).ok())
                .is_some_and(|task| !task.enabled)
        })
    }

    fn inspect(&self) -> Option<Snapshot> {
        // A worker that failed is replaced by the next request.
        (0..2).find_map(|_| {
            task_scheduler::execute_until(
                &self.target.scheduler,
                &self.target.sid,
                &self.target.guard.id.as_hex(),
                Operation::Inspect,
                Instant::now() + STOP_TIMEOUT,
            )
            .ok()
        })
    }

    fn task_named(&self, task: &Snapshot) -> WindowsSwitchNamed {
        let before = self.task_before.as_deref();
        if !task.present {
            return missing_task(before, self.registered);
        }
        let Some(definition) = task
            .validation_xml
            .as_deref()
            .and_then(|xml| parse_windows_task_xml(xml).ok())
        else {
            return WindowsSwitchNamed::Unreadable;
        };
        let ctx = &self.target;
        let legacy = ctx.public_solstone_exe.with_file_name("journal.exe");
        // Classify ownership independently of whether a run is active.
        // The scheduler must still prove the task idle before a retarget.
        match validate_task_definition_for_install(
            &definition,
            &ctx.sid,
            ctx.public_solstone_exe.to_str().unwrap_or_default(),
            legacy.to_str().unwrap_or_default(),
            ctx.journal.to_str().unwrap_or_default(),
            &ctx.guard,
            0,
        ) {
            Ok(false) => return Side(Target),
            Err(_) => return Elsewhere,
            Ok(true) => {}
        }
        if definition.action.guard == self.previous.guard
            && Some(definition.working_directory.as_str()) == self.previous.journal.to_str()
        {
            return Side(Previous);
        }
        if !self.registered && before == Some(definition.working_directory.as_str()) {
            Third
        } else {
            Elsewhere
        }
    }

    fn config_named(&self, config: Option<&[u8]>) -> WindowsSwitchNamed {
        match config_token(config, &self.home) {
            Some(token) => self.token_named(&token),
            None => Unreadable,
        }
    }

    fn named(&self, record: WindowsSwitchRecord) -> WindowsSwitchNamed {
        match record {
            WindowsSwitchRecord::Identity => {
                load_installation_binding(&self.target.owner, &self.root_token)
                    .map_or(WindowsSwitchNamed::Unreadable, |binding| {
                        self.token_named(&binding.journal_token)
                    })
            }
            WindowsSwitchRecord::Config => snapshot_user_config(&self.config_path)
                .map_or(WindowsSwitchNamed::Unreadable, |config| {
                    self.config_named(config.as_deref())
                }),
            WindowsSwitchRecord::Task => self
                .inspect()
                .map_or(WindowsSwitchNamed::Unreadable, |task| {
                    self.task_named(&task)
                }),
        }
    }

    fn point(&self, record: WindowsSwitchRecord, side: WindowsSwitchSide) -> WindowsSwitchNamed {
        let mut after = Unreadable;
        for attempt in 0..MOVE_ATTEMPTS {
            if attempt > 0 {
                std::thread::sleep(Duration::from_secs(1));
            }
            after = self
                .point_once(record, side)
                .unwrap_or_else(|| self.named(record));
            if after == Side(side) || after == Elsewhere {
                break;
            }
        }
        after
    }

    /// Check the same input the writer uses. A refusal returns the observation
    /// that stopped the move. Otherwise the caller reads the record back.
    fn point_once(
        &self,
        record: WindowsSwitchRecord,
        side: WindowsSwitchSide,
    ) -> Option<WindowsSwitchNamed> {
        match record {
            WindowsSwitchRecord::Identity => {
                let other = if side == Previous { Target } else { Previous };
                let moved = admit_journal_move(
                    &self.home,
                    self.target.owner.clone(),
                    self.root_token.clone(),
                    &self.previous_binding,
                    self.token(other).clone(),
                )
                .and_then(|mut admission| {
                    if admission.binding().id != self.previous_binding.id
                        || admission.binding().generation != self.previous_binding.generation
                    {
                        return Ok(Some(Elsewhere));
                    }
                    let found = self.token_named(&admission.binding().journal_token);
                    if found != Side(other) {
                        return Ok(Some(found));
                    }
                    admission.retarget_journal(self.token(side).clone())?;
                    Ok(None)
                });
                match moved {
                    Ok(found) => return found,
                    Err(error) => {
                        let _ = task_error(error);
                    }
                }
            }
            WindowsSwitchRecord::Config => match self.point_config(side) {
                Ok(found) => return found,
                Err(error) => {
                    let _ = task_error(format!("config.toml: {error}"));
                }
            },
            WindowsSwitchRecord::Task => {
                let before = self.inspect()?;
                let found = self.task_named(&before);
                if found == Side(side) || matches!(found, Elsewhere | Unreadable) {
                    return Some(found);
                }
                let _ = install_task_from_snapshot(
                    self.context(side),
                    None,
                    None,
                    before,
                    Instant::now() + STOP_TIMEOUT,
                );
            }
        }
        None
    }

    fn point_config(&self, side: WindowsSwitchSide) -> std::io::Result<Option<WindowsSwitchNamed>> {
        let current = snapshot_user_config(&self.config_path)?;
        let found = self.config_named(current.as_deref());
        if found == Side(side) || matches!(found, Elsewhere | Unreadable) {
            return Ok(Some(found));
        }
        let journal = self
            .context(side)
            .journal
            .to_str()
            .ok_or_else(|| std::io::Error::other("the journal path is not valid text"))?;
        let next = rollback_config(
            current.as_deref(),
            &self.config_switched,
            self.config_before.as_deref(),
            journal,
            &self.home,
        )?;
        restore_user_config(&self.config_path, next.as_deref())?;
        Ok(None)
    }

    fn enable(&self) {
        if let Some(now) = self.inspect()
            && let Side(side) = self.task_named(&now)
        {
            let ctx = self.context(side);
            if set_task_enabled(ctx, &now, true, Instant::now() + STOP_TIMEOUT).is_err() {
                let _ = prepare_sign_in_resume(ctx);
            }
        }
    }
}

fn task_quiescence(task: WindowsSwitchNamed, active: bool) -> Option<WindowsSwitchQuiesce> {
    use WindowsSwitchQuiesce::{Changed, Ended, Unknown};
    match task {
        Side(Target) => None,
        Elsewhere => Some(Changed),
        Unreadable => Some(Unknown),
        _ if active => Some(Unknown),
        _ => Some(Ended),
    }
}

fn missing_task(before: Option<&str>, registered: bool) -> WindowsSwitchNamed {
    if before.is_none() && !registered {
        Absent
    } else {
        Elsewhere
    }
}

fn config_token(bytes: Option<&[u8]>, home: &Path) -> Option<JournalToken> {
    let path = config_folder(bytes)
        .ok()?
        .unwrap_or_else(|| default_journal(home));
    journal_token_from_path(&path).ok()
}

pub(super) fn config_error(error: std::io::Error) -> ExitCode {
    task_error_with_code(
        crate::host_display(
            "journal.cli.host.windows.service.switch.config.unreadable",
            [("error", &error)],
        ),
        post_update_drift_exit_code(),
    )
}

pub(super) fn prepare_switch(
    same_binding: bool,
    original: Option<&[u8]>,
    before: Option<&[u8]>,
    target: &str,
) -> Result<Vec<u8>, ExitCode> {
    if !same_binding
        || (before != original
            && config_folder(before).map_err(config_error)?
                != config_folder(original).map_err(config_error)?)
    {
        return Err(task_error_with_code(
            crate::host_text("journal.cli.host.windows.service.switch.changed"),
            post_update_drift_exit_code(),
        ));
    }
    config_with_journal(before, target).map_err(config_error)
}

fn config_folder(bytes: Option<&[u8]>) -> std::io::Result<Option<PathBuf>> {
    let text = std::str::from_utf8(bytes.unwrap_or_default()).map_err(std::io::Error::other)?;
    match cleanup_journal_from_toml(text) {
        Ok(path) => Ok(Some(path)),
        Err(CleanupConfigError::MissingJournal) => Ok(None),
        Err(error) => Err(std::io::Error::other(error)),
    }
}

/// Restore exact bytes only when they really select the requested folder.
/// Otherwise keep all current settings and change just the journal entry.
fn rollback_config(
    current: Option<&[u8]>,
    switched: &[u8],
    before: Option<&[u8]>,
    journal: &str,
    home: &Path,
) -> std::io::Result<Option<Vec<u8>>> {
    if current == Some(switched)
        && config_token(before, home)
            .is_some_and(|token| Some(token) == journal_token_from_path(Path::new(journal)).ok())
    {
        return Ok(before.map(<[u8]>::to_vec));
    }
    config_with_journal(current, journal).map(Some)
}

fn still_running(target: &Path) -> String {
    crate::host_display(
        "journal.cli.host.windows.service.switch.restart",
        [("target", &target.display())],
    )
}

fn recovery_message(
    records: [WindowsSwitchNamed; 3],
    running: bool,
    target: &Path,
    previous: &Path,
) -> String {
    let advice = if records.contains(&Elsewhere) {
        crate::host_text("journal.cli.host.windows.service.switch.changed")
    } else {
        crate::host_display(
            "journal.cli.host.windows.service.switch.check.folder",
            [
                ("target", &target.display()),
                ("previous", &previous.display()),
            ],
        )
    };
    if running {
        format!("{} {advice}", still_running(target))
    } else {
        advice
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_task_must_be_recognized_before_moving_any_record() {
        use WindowsSwitchQuiesce::{Changed, Ended, Unknown};
        assert_eq!(task_quiescence(Unreadable, false), Some(Unknown));
        assert_eq!(task_quiescence(Side(Target), true), None);
        assert_eq!(task_quiescence(Third, true), Some(Unknown));
        assert_eq!(task_quiescence(Third, false), Some(Ended));
        assert_eq!(
            task_quiescence(missing_task(None, false), false),
            Some(Ended)
        );
        assert_eq!(
            task_quiescence(missing_task(None, true), false),
            Some(Changed)
        );
        assert_eq!(
            task_quiescence(missing_task(Some("a"), false), false),
            Some(Changed)
        );
    }

    #[test]
    fn a_switch_preserves_edits_on_either_side_of_the_write() {
        let home = Path::new(r"C:\owner");
        let original = br"journal = 'C:\a'";
        let edited = br"journal = 'C:\a'
other = 1";
        let changed = br"journal = 'C:\c'";
        for (same_binding, current) in [(false, original), (true, changed)] {
            assert_eq!(
                prepare_switch(same_binding, Some(original), Some(current), r"C:\b"),
                Err(ExitCode::from(2))
            );
        }
        let switched = prepare_switch(true, Some(original), Some(edited), r"C:\b").unwrap();
        let restore = |now: &[u8], before: &[u8]| {
            rollback_config(Some(now), &switched, Some(before), r"C:\a", home)
                .unwrap()
                .unwrap()
        };
        assert_eq!(restore(&switched, edited), edited);
        let later = config_with_journal(Some(b"other = 2"), r"C:\b").unwrap();
        let restored = restore(&later, edited);
        assert!(
            std::str::from_utf8(&restored)
                .unwrap()
                .contains("other = 2")
        );
        assert_eq!(
            config_folder(Some(&restored)).unwrap(),
            Some(PathBuf::from(r"C:\a"))
        );
        // Original bytes naming a third folder are not a restoration to A.
        let split = prepare_switch(true, Some(changed), Some(changed), r"C:\b").unwrap();
        let restored = rollback_config(Some(&split), &split, Some(changed), r"C:\a", home).unwrap();
        assert_eq!(
            config_folder(restored.as_deref()).unwrap(),
            Some(PathBuf::from(r"C:\a"))
        );
    }

    #[test]
    fn a_failed_config_write_needs_the_task_back_too() {
        let previous = Side(Previous);
        assert!(!WindowsSwitchNamed::restored([previous, previous, Third]));
        assert!(!WindowsSwitchNamed::restored([
            previous, Unreadable, previous
        ]));
        assert!(WindowsSwitchNamed::restored([previous, previous, Absent]));
        assert!(WindowsSwitchNamed::restored([previous; 3]));
    }

    #[test]
    fn only_a_verified_default_can_restore_an_absent_journal_setting() {
        let home = Path::new(r"C:\owner");
        for before in [None, Some(b"other = 1".as_slice())] {
            let switched = config_with_journal(before, r"C:\b").unwrap();
            let restored = rollback_config(
                Some(&switched),
                &switched,
                before,
                r"C:\owner\journal",
                home,
            )
            .unwrap();
            assert_eq!(restored.as_deref(), before);
            let fallback = rollback_config(before, &switched, before, r"C:\b", home).unwrap();
            assert_eq!(
                config_folder(fallback.as_deref()).unwrap(),
                Some(PathBuf::from(r"C:\b"))
            );
        }
    }
}
