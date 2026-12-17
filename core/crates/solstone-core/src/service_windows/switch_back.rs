// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Going back to the previous journal folder when a switch fails after it began
//! to move the saved records, above all when the new folder's journal does not
//! start. `windows_switch_undo` decides; this module performs its steps.

use solstone_core_service_unit::{
    WindowsSwitchNamed, WindowsSwitchQuiesce, WindowsSwitchRecord, WindowsSwitchSide,
    WindowsSwitchUndo, WindowsSwitchUndoSteps, windows_switch_undo,
};
use solstone_core_setup::user_config::cleanup_journal_from_toml;

use super::*;

/// How long a target run that is not ready may take to end. Its forwarder
/// relaunches a supervisor that dies ten times, five seconds apart, so this
/// covers attempts of about twenty seconds each.
const RUN_END_TIMEOUT: Duration = Duration::from_secs(300);

/// How often a record that did not move is tried again, a second apart: another
/// program may hold its file for a moment.
const MOVE_ATTEMPTS: usize = 3;

/// A switch that moved the identity record and `config.toml` to `target`, and
/// then failed to register or start its journal.
pub(super) struct FailedSwitch {
    pub(super) previous: ServiceContext,
    pub(super) target: ServiceContext,
    pub(super) previous_binding: InstallationBinding,
    pub(super) target_token: JournalToken,
    pub(super) root_token: RootToken,
    pub(super) home: PathBuf,
    pub(super) config_path: PathBuf,
    pub(super) config_before: Option<Vec<u8>>,
    pub(super) config_switched: Option<Vec<u8>>,
    /// The folder the task named before the switch, if one was registered.
    pub(super) task_before: Option<String>,
    pub(super) restart_previous: bool,
}

impl FailedSwitch {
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
            WindowsSwitchUndo::StillRunning => {
                self.say("journal.cli.host.windows.service.switch.still.starting")
            }
            WindowsSwitchUndo::Unverified => {
                let detail = [
                    ("identity", WindowsSwitchRecord::Identity),
                    ("config.toml", WindowsSwitchRecord::Config),
                    ("task", WindowsSwitchRecord::Task),
                ]
                .map(|(name, record)| match self.named(record) {
                    WindowsSwitchNamed::Side(side) => {
                        format!("{name}: {}", self.context(side).journal.display())
                    }
                    WindowsSwitchNamed::Absent => format!("{name}: none"),
                    WindowsSwitchNamed::Third => {
                        format!(
                            "{name}: {}",
                            self.task_before.as_deref().unwrap_or_default()
                        )
                    }
                    WindowsSwitchNamed::Elsewhere => {
                        format!("{name}: changed")
                    }
                    WindowsSwitchNamed::Unreadable => format!("{name}: unreadable"),
                })
                .join("; ");
                let _ = task_error(crate::host_display(
                    "journal.cli.host.windows.service.switch.rollback.failed",
                    [("error", &detail)],
                ));
                let command = format!(
                    "solstone journal setup --journal \"{}\" --accept-existing-journal",
                    self.previous.journal.display()
                );
                let _ = task_error(crate::host_display(
                    "journal.cli.host.windows.service.switch.unsettled",
                    [
                        ("target", &self.target.journal.display()),
                        ("previous", &self.previous.journal.display()),
                        ("command", &command),
                    ],
                ));
                post_update_drift_exit_code()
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
            if self.task_named(&now) != WindowsSwitchNamed::Side(WindowsSwitchSide::Target) {
                return WindowsSwitchQuiesce::Ended;
            }
            if now.state == Some(TASK_STATE_DISABLED) && now.instances.is_empty() {
                return WindowsSwitchQuiesce::Ended;
            }
            let waited = wait_ready_or_ended(&self.target, true, deadline);
            if matches!(waited, WindowsRunWait::Ready(_)) {
                return WindowsSwitchQuiesce::Ready;
            }
            match self.disable(&mut refused) {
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
    fn disable(&self, refused: &mut Option<String>) -> Option<Snapshot> {
        let before = self.inspect().filter(|now| {
            self.task_named(now) == WindowsSwitchNamed::Side(WindowsSwitchSide::Target)
        })?;
        task_scheduler::execute_until(
            &self.target.scheduler,
            &self.target.sid,
            &self.target.guard.id.as_hex(),
            Operation::SetEnabled {
                before: &before,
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
            return match before {
                None => WindowsSwitchNamed::Absent,
                Some(_) => WindowsSwitchNamed::Elsewhere,
            };
        }
        let Some(definition) = task
            .validation_xml
            .as_deref()
            .and_then(|xml| parse_windows_task_xml(xml).ok())
        else {
            return WindowsSwitchNamed::Unreadable;
        };
        [WindowsSwitchSide::Previous, WindowsSwitchSide::Target]
            .into_iter()
            .find(|side| {
                let ctx = self.context(*side);
                definition.action.guard == ctx.guard
                    && definition.action.journal == definition.working_directory
                    && Some(definition.working_directory.as_str()) == ctx.journal.to_str()
            })
            .map_or_else(
                || {
                    if before == Some(definition.working_directory.as_str()) {
                        WindowsSwitchNamed::Third
                    } else {
                        WindowsSwitchNamed::Elsewhere
                    }
                },
                WindowsSwitchNamed::Side,
            )
    }

    fn config_named(&self, config: Option<&[u8]>) -> WindowsSwitchNamed {
        // The switch's own bytes first: a file that already named the target
        // before the switch is the same on both sides.
        if self.config_switched.is_some() && config == self.config_switched.as_deref() {
            return WindowsSwitchNamed::Side(WindowsSwitchSide::Target);
        }
        if config == self.config_before.as_deref() {
            return WindowsSwitchNamed::Side(WindowsSwitchSide::Previous);
        }
        let Some(config) = config else {
            return WindowsSwitchNamed::Elsewhere;
        };
        std::str::from_utf8(config)
            .ok()
            .and_then(|text| cleanup_journal_from_toml(text).ok())
            .and_then(|journal| journal_token_from_path(&journal).ok())
            .map_or(WindowsSwitchNamed::Unreadable, |token| {
                self.token_named(&token)
            })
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

    fn point(&self, record: WindowsSwitchRecord, side: WindowsSwitchSide) {
        for attempt in 0..MOVE_ATTEMPTS {
            if attempt > 0 {
                std::thread::sleep(Duration::from_secs(1));
            }
            self.point_once(record, side);
            if self.named(record) == WindowsSwitchNamed::Side(side) {
                return;
            }
        }
    }

    /// Move a record only from the other side or from where the switch found it,
    /// so a change made by something else meanwhile is not written over.
    fn point_once(&self, record: WindowsSwitchRecord, side: WindowsSwitchSide) {
        let other = match side {
            WindowsSwitchSide::Previous => WindowsSwitchSide::Target,
            WindowsSwitchSide::Target => WindowsSwitchSide::Previous,
        };
        let named = self.named(record);
        if !matches!(
            named,
            WindowsSwitchNamed::Absent | WindowsSwitchNamed::Third
        ) && named != WindowsSwitchNamed::Side(other)
        {
            return;
        }
        match record {
            WindowsSwitchRecord::Identity => {
                let moved = admit_journal_move(
                    &self.home,
                    self.target.owner.clone(),
                    self.root_token.clone(),
                    &self.previous_binding,
                    self.token(other).clone(),
                )
                .and_then(|mut admission| {
                    if admission.binding().journal_token == *self.token(other) {
                        admission.retarget_journal(self.token(side).clone())
                    } else {
                        Ok(())
                    }
                });
                if let Err(error) = moved {
                    let _ = task_error(error);
                }
            }
            WindowsSwitchRecord::Config => {
                if let Err(error) = self.point_config(side) {
                    let _ = task_error(format!("config.toml: {error}"));
                }
            }
            // It reports its own failure.
            WindowsSwitchRecord::Task => {
                let _ = install_task_detailed(self.context(side), None, None);
            }
        }
    }

    /// The exact bytes when nothing else changed the file, otherwise only the
    /// journal entry, so a setting saved meanwhile is kept.
    fn point_config(&self, side: WindowsSwitchSide) -> std::io::Result<()> {
        let (from, to) = match side {
            WindowsSwitchSide::Previous => (&self.config_switched, &self.config_before),
            WindowsSwitchSide::Target => (&self.config_before, &self.config_switched),
        };
        if from != to && snapshot_user_config(&self.config_path)? == *from {
            return restore_user_config(&self.config_path, to.as_deref());
        }
        let journal = self
            .context(side)
            .journal
            .to_str()
            .ok_or_else(|| std::io::Error::other("the journal path is not valid text"))?;
        write_user_config(&self.config_path, journal).map(|_| ())
    }

    fn enable(&self) {
        if let WindowsSwitchNamed::Side(side) = self.named(WindowsSwitchRecord::Task) {
            restore_old_run_intent(self.context(side), true, true);
        }
    }
}
