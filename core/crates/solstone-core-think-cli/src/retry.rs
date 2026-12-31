// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Execute the selected failed unit. Permission is consumed by its owning
//! writer, never by discovery or this process-launch boundary.
use crate::{context::ThinkContext, dispatch::ModeResult, run_log::RunLogWriter};
use solstone_core_system::work_retry::{self, Unit};
use std::path::Path;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TransientSegmentState {
    Live,
    Stale,
    Unreadable(String),
}

/// What became of the recording a set-aside step was for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SetAsideRecording {
    /// It is there, or whether it is can't be told.
    Kept,
    /// The owner deleted it, and may recover it.
    Deleted,
    /// Its folder isn't in the journal, and nothing says it was deleted.
    Gone,
}

pub(crate) fn set_aside_recording(journal: &Path, unit: &Unit) -> SetAsideRecording {
    use solstone_core_segment::OwnerDeletionState::{Deleted, Live, Staged};
    if !matches!(unit, Unit::Segment { .. }) || !journal.join("chronicle").is_dir() {
        return SetAsideRecording::Kept;
    }
    let Ok(folder) = unit.segment_directory(journal) else {
        return SetAsideRecording::Kept;
    };
    match solstone_core_segment::owner_deletion_state(&folder) {
        Ok(Deleted | Staged) => SetAsideRecording::Deleted,
        Ok(Live)
            if std::fs::symlink_metadata(&folder)
                .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound) =>
        {
            SetAsideRecording::Gone
        }
        _ => SetAsideRecording::Kept,
    }
}

/// Shared 3-state inspection for pending transient segment retries across
/// discovery, preflight (`still_owed`), `retry::run`, and `retry_talent`.
///
/// Calls `owner_deletion_state` first so ancestor-file errors on Windows are
/// caught before `symlink_metadata` `NotFound` checks, rejects symlinks and
/// non-directories as `Unreadable`, and treats `OwnerDeletionState::Occupied`
/// as `Unreadable` so IO/corruption never causes silent dismissal.
pub(crate) fn inspect_transient_segment(journal: &Path, unit: &Unit) -> TransientSegmentState {
    let segment_dir = match unit.segment_directory(journal) {
        Ok(dir) => dir,
        Err(error) => return TransientSegmentState::Unreadable(error),
    };
    match solstone_core_segment::owner_deletion_state(&segment_dir) {
        Ok(solstone_core_segment::OwnerDeletionState::Live) => {}
        Ok(
            solstone_core_segment::OwnerDeletionState::Deleted
            | solstone_core_segment::OwnerDeletionState::Staged,
        ) => return TransientSegmentState::Stale,
        Ok(solstone_core_segment::OwnerDeletionState::Occupied) => {
            return TransientSegmentState::Unreadable(format!(
                "segment deletion marker occupied: {}",
                segment_dir.display()
            ));
        }
        Err(error) => return TransientSegmentState::Unreadable(error.to_string()),
    }
    match std::fs::symlink_metadata(&segment_dir) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => {
            return TransientSegmentState::Unreadable(format!(
                "segment path is not a directory: {}",
                segment_dir.display()
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return TransientSegmentState::Stale;
        }
        Err(error) => return TransientSegmentState::Unreadable(error.to_string()),
    }
    let talents_dir = segment_dir.join("talents");
    match std::fs::symlink_metadata(&talents_dir) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => {
            return TransientSegmentState::Unreadable(format!(
                "talents path is not a directory: {}",
                talents_dir.display()
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return TransientSegmentState::Stale;
        }
        Err(error) => return TransientSegmentState::Unreadable(error.to_string()),
    }
    let sense_path = talents_dir.join("sense.json");
    match std::fs::symlink_metadata(&sense_path) {
        Ok(meta) if meta.is_file() => TransientSegmentState::Live,
        Ok(_) => TransientSegmentState::Unreadable(format!(
            "sense output is not a regular file: {}",
            sense_path.display()
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => TransientSegmentState::Stale,
        Err(error) => TransientSegmentState::Unreadable(error.to_string()),
    }
}

pub(crate) fn is_transient_retry_unit(unit: &Unit) -> bool {
    matches!(
        unit,
        Unit::Segment { talent, .. }
            if solstone_core_system_health::SEGMENT_RETRY_TRACKED_NONGATING_TALENTS
                .contains(&talent.as_str())
    )
}

pub(crate) fn run(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    id: &str,
    cause: &str,
    environment: &solstone_core_system::process::ChildLaunchContext,
) -> Result<ModeResult, crate::dispatch::RunFailure> {
    let read = || {
        work_retry::read_typed(&context.journal, id)
            .map_err(|error| context.failure(|locale| error.render(locale)))
    };
    let record = read()?.ok_or_else(|| {
        context.failure(|locale| {
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.think.retry.evidence.missing",
                &[],
            )
        })
    })?;
    if record.unit.day() != context.day
        && !matches!(&record.unit, Unit::Daily { talent, .. } if talent == "daily_schedule")
    {
        return Err(context.failure(|locale| {
            solstone_core_cli_copy::render_for(locale, "journal.cli.think.retry.day.mismatch", &[])
        }));
    }
    match &record.unit {
        Unit::Raw { output, .. } => {
            let output = record
                .unit
                .segment_directory(&context.journal)?
                .join(output);
            let evidence =
                work_retry::raw::inspect_output_typed(&context.journal, &output, &|| Ok(()))
                    .map_err(|error| context.failure(|locale| error.render(locale)))?
                    .ok_or_else(|| {
                        context.failure(|locale| {
                            solstone_core_cli_copy::render_for(
                                locale,
                                "journal.cli.think.retry.raw.released",
                                &[],
                            )
                        })
                    })?;
            let attempt = record
                .permission(&evidence.input, work_retry::DECLARED_FIXES)
                .filter(|a| a.cause == cause && a.reason == evidence.reason)
                .ok_or_else(|| {
                    context.failure(|locale| {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.think.retry.permission.changed",
                            &[],
                        )
                    })
                })?;
            let execution = solstone_core_sense::batch::retry_file_in(
                context.terminal_locale,
                &context.journal,
                &record.unit,
                &attempt,
                environment,
                Duration::from_secs(1800),
                context.sense_executor.clone(),
            )
            .map_err(|e| context.failure(|locale| e.render(locale)));
            if matches!(
                execution,
                Ok(solstone_core_sense::batch::RetryOutcome::CameraBlocked)
            ) {
                context.checkpoint()?;
                // An unused grant alone is not a deferral. Require the writer's
                // new release and the same live input and permission.
                let restored = read()?.is_some_and(|after| {
                    after.attempt.is_none()
                        && after.camera_retry_after_ms.is_some()
                        && after.camera_retry_after_ms != record.camera_retry_after_ms
                });
                if restored
                    && work_retry::raw::waiting_context(
                        &context.journal,
                        &output,
                        "depict",
                        &work_retry::raw::RetryContext {
                            unit_id: id.to_owned(),
                            attempt: attempt.clone(),
                        },
                    )
                {
                    context.checkpoint()?;
                    return Ok(ModeResult::deferred_empty());
                }
                return Err(context.failure(|locale| {
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.think.retry.permission.changed",
                        &[],
                    )
                }));
            }
            let terminal = work_retry::raw::finish_output_typed(
                &context.journal,
                &record.unit,
                &attempt,
                &|| {
                    if (context.cancel_checkpoint)() {
                        Err("thinking cancelled".into())
                    } else {
                        Ok(())
                    }
                },
            );
            execution?;
            terminal.map_err(|error| context.failure(|locale| error.render(locale)))?;
            Ok(ModeResult::default())
        }
        Unit::Daily { .. } => {
            let input = work_retry::daily::observe_with_roots_checked(
                &context.journal,
                &record.unit,
                &context.talent_root,
                &context.apps_root,
                work_retry::daily::EndedDeferral::Keep,
                &|| context.checkpoint(),
            )?
            .ok_or_else(|| {
                context.failure(|locale| {
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.think.retry.daily.released",
                        &[],
                    )
                })
            })?;
            let attempt = read()?
                .ok_or_else(|| {
                    context.failure(|locale| {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.think.retry.daily.missing",
                            &[],
                        )
                    })
                })?
                .permission(&input, work_retry::DECLARED_FIXES)
                .filter(|a| a.cause == cause)
                .ok_or_else(|| {
                    context.failure(|locale| {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.think.retry.daily.changed",
                            &[],
                        )
                    })
                })?;
            let mut retry_context = context.clone();
            retry_context.retry = Some((record.unit.clone(), attempt.clone()));
            let result = crate::daily::run(&retry_context, log, None, false, 1)?;
            let current = read()?.ok_or_else(|| {
                context.failure(|locale| {
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.think.retry.daily.missing",
                        &[],
                    )
                })
            })?;
            if current.attempt.as_ref() != Some(&attempt) && current.held {
                return Err(context.failure(|locale| {
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.think.retry.daily.unused",
                        &[],
                    )
                }));
            }
            let daily = solstone_core_journal_io::load_daily_unit_record(
                &context.journal,
                &work_retry::daily::identity(&record.unit)?,
            )
            .map_err(|e| e.to_string())?
            .ok_or_else(|| {
                context.failure(|locale| {
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.think.retry.daily.terminal.missing",
                        &[],
                    )
                })
            })?;
            if daily.status == solstone_core_journal_io::DailyUnitStatus::Unfinished {
                return Err(context.failure(|locale| {
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.think.retry.daily.unresolved",
                        &[],
                    )
                }));
            }
            let remaining = (!daily.status.is_terminal_success())
                .then(|| daily.reason_code.as_deref().unwrap_or("daily_failed"));
            work_retry::finish_checked(
                &context.journal,
                &record.unit,
                &attempt,
                remaining,
                &|| context.checkpoint(),
            )?;
            Ok(result)
        }
        Unit::Activity {
            facet, activity, ..
        } => {
            let input = crate::activity_work::held_input_in(
                context.terminal_locale,
                &context.journal,
                &record.unit,
            )?
            .ok_or_else(|| {
                context.failure(|locale| {
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.think.retry.activity.released",
                        &[],
                    )
                })
            })?;
            let attempt = record
                .permission(&input, work_retry::DECLARED_FIXES)
                .filter(|a| a.cause == cause)
                .ok_or_else(|| {
                    context.failure(|locale| {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.think.retry.activity.changed",
                            &[],
                        )
                    })
                })?;
            let mut retry_context = context.clone();
            retry_context.retry = Some((record.unit.clone(), attempt));
            crate::activity::run(&retry_context, log, activity, facet, false, false, 1)
                .map_err(Into::into)
        }
        Unit::Segment { .. } => {
            if let Some(expected_count) = work_retry::parse_transient_retry_cause(cause) {
                if !is_transient_retry_unit(&record.unit) || !record.is_pending_transient_retry() {
                    return Err(context.failure(|locale| {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.think.retry.segment.changed",
                            &[],
                        )
                    }));
                }
                match inspect_transient_segment(&context.journal, &record.unit) {
                    TransientSegmentState::Live => {}
                    TransientSegmentState::Stale => {
                        work_retry::dismiss_stale_transient_checked(
                            &context.journal,
                            &record.unit,
                            &|| context.checkpoint(),
                        )?;
                        return Ok(ModeResult::deferred_empty());
                    }
                    TransientSegmentState::Unreadable(error) => {
                        return Err(error.into());
                    }
                }
                let now_ms = jiff::Timestamp::now().as_millisecond();
                if record.pending_retry_due(now_ms) != Some(expected_count) {
                    return Err(context.failure(|locale| {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.think.retry.segment.changed",
                            &[],
                        )
                    }));
                }
                let mut retry_context = context.clone();
                retry_context.retry = None;
                return crate::segment::retry_talent(&retry_context, log, &record.unit);
            }
            let input = work_retry::input::current(&context.journal, &record.unit)?;
            let attempt = record
                .permission(&input, work_retry::DECLARED_FIXES)
                .filter(|a| a.cause == cause)
                .ok_or_else(|| {
                    context.failure(|locale| {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.think.retry.segment.changed",
                            &[],
                        )
                    })
                })?;
            let mut retry_context = context.clone();
            retry_context.retry = Some((record.unit.clone(), attempt));
            crate::segment::retry_talent(&retry_context, log, &record.unit)
        }
    }
}
