// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::sync::Arc;

use solstone_core_backup::Destination;
use solstone_core_backup_runtime::{BackupServices, restore::MobileRestoreIdentity};
use solstone_core_journal_io::JournalRoot;

use crate::{BackupWebDeps, operation::Terminal};

/// The embedding host owns admitted-work drain and reusable service resumption.
pub trait EmbeddedRestoreLifecycle: Send + Sync {
    fn drain(&self, root: &Arc<JournalRoot>) -> Result<Box<dyn PausedRestore>, String>;
}

/// An owned paused attempt. Drop releases its process hold without resuming;
/// the durable restore record remains authoritative after failure or unwind.
pub trait PausedRestore: Send {
    fn resume(self: Box<Self>, cancelled: &dyn Fn() -> bool) -> Result<(), String>;
}

#[derive(Clone)]
pub(crate) enum RestoreHost {
    Desktop(Option<Arc<dyn EmbeddedRestoreLifecycle>>),
    Embedded(Option<Arc<dyn EmbeddedRestoreLifecycle>>),
}

pub(crate) fn run(
    deps: &BackupWebDeps,
    services: &BackupServices<'_>,
    destination: Destination,
    key: &str,
    identity: MobileRestoreIdentity,
) -> Terminal {
    match &deps.restore_host {
        RestoreHost::Desktop(_) => {
            crate::map_restore(solstone_core_backup_runtime::restore_journal(
                &deps.journal_root,
                services,
                deps.restore_recorder.as_ref(),
                destination,
                key,
            ))
        }
        RestoreHost::Embedded(None) => Terminal::error("destination_admission_failed"),
        RestoreHost::Embedded(Some(host)) => {
            let root = match deps.retained_root() {
                Ok(root) => root,
                Err(_) => return Terminal::error("destination_admission_failed"),
            };
            let mut paused = None;
            let outcome = solstone_core_backup_runtime::restore::restore_mobile_latest_journal(
                root.clone(),
                services,
                deps.restore_recorder.as_ref(),
                destination,
                key,
                identity,
                &mut || {
                    if paused.is_some() {
                        return Err("restore attempt has already drained".into());
                    }
                    paused = Some(host.drain(&root)?);
                    Ok(())
                },
            );
            let ready =
                outcome.resume_unchanged || matches!(outcome.status.as_str(), "ok" | "degraded");
            if ready
                && services
                    .runner
                    .cancellation()
                    .is_some_and(|stop| stop.is_cancelled())
            {
                drop(paused);
                return Terminal::error("restore_failed");
            }
            if ready {
                let Some(attempt) = paused.take() else {
                    return Terminal::error("destination_admission_failed");
                };
                if attempt
                    .resume(&|| {
                        services
                            .runner
                            .cancellation()
                            .is_some_and(|stop| stop.is_cancelled())
                    })
                    .is_err()
                {
                    return Terminal::error("destination_admission_failed");
                }
            }
            drop(paused);
            crate::map_restore(outcome)
        }
    }
}

pub(crate) fn run_provisional(
    deps: &BackupWebDeps,
    services: &BackupServices<'_>,
    root: Arc<JournalRoot>,
    destination: Destination,
    key: &str,
    grant: &solstone_core_backup::HostedBinding,
) -> Terminal {
    use solstone_core_backup_runtime::restore::{
        MobileSelection, list_journal_backups_with_access, restore_hosted_with_confirmation,
    };
    let host = match &deps.restore_host {
        RestoreHost::Desktop(Some(host)) | RestoreHost::Embedded(Some(host)) => host,
        _ => return Terminal::error("destination_admission_failed"),
    };
    let catalog = match list_journal_backups_with_access(services, &destination, key, true) {
        Ok(items) => items,
        Err(reason) => return Terminal::error(reason),
    };
    let Some(latest) = catalog.first() else {
        return Terminal::error("journal_snapshot_not_found");
    };
    let latest_time = match latest.time.parse::<jiff::Timestamp>() {
        Ok(time) => time,
        Err(_) => return Terminal::error("snapshot_catalog_invalid"),
    };
    if catalog
        .get(1)
        .is_some_and(|item| item.time.parse::<jiff::Timestamp>().ok() == Some(latest_time))
    {
        return Terminal::error("snapshot_selection_ambiguous");
    }
    let selection = MobileSelection {
        snapshot_id: latest.id.clone(),
        subtree: latest.subtree.clone(),
    };
    let recorded_selection = selection.clone();
    let mut paused = None;
    let mut drain = || {
        if paused.is_some() {
            return Err("destination_admission_failed".to_owned());
        }
        paused = Some(host.drain(&root)?);
        Ok(())
    };
    let outcome = restore_hosted_with_confirmation(
        root.clone(),
        services,
        deps.restore_recorder.as_ref(),
        destination,
        key,
        MobileRestoreIdentity::Hosted {
            account_id: grant.account_id.clone(),
            instance_id: grant.instance_id.clone(),
            bucket: grant.bucket.clone(),
            prefix: grant.prefix.clone(),
        },
        Some(selection),
        &mut drain,
        &|newer| crate::hosted_transfer::remember(&root, grant, &recorded_selection, newer),
        &|_| crate::hosted_transfer::confirm(deps, &root, grant, services, key),
    );
    if outcome.resume_unchanged || matches!(outcome.status.as_str(), "ok" | "degraded") {
        let cancelled = || {
            services
                .runner
                .cancellation()
                .is_some_and(|stop| stop.is_cancelled())
        };
        if cancelled() || paused.is_none_or(|attempt| attempt.resume(&cancelled).is_err()) {
            return Terminal::error("destination_admission_failed");
        }
        if !outcome.resume_unchanged
            && let Err(reason) = crate::hosted_transfer::forget(&root)
        {
            return Terminal::error(reason);
        }
    }
    crate::map_restore(outcome)
}

/// Complete hosted mode publication without reopening the restored target.
pub(crate) fn finish_hosted_mode(
    deps: &BackupWebDeps,
    root: Arc<JournalRoot>,
    mut terminal: Terminal,
) -> Terminal {
    use solstone_core_backup_runtime::ToolRunner;
    use solstone_core_journal_config_write::{BoundConfigOutcome, DirectoryFlush};
    use solstone_core_journal_io::whole_journal_restore::begin_target_use_bound;
    let runner = super::lifetime_runner(deps);
    let checkpoint = || {
        if runner
            .cancellation()
            .is_some_and(|stop| stop.is_cancelled())
        {
            return Err("restore stopped".into());
        }
        root.revalidate_canonical_binding()
            .map_err(|e| e.to_string())
    };
    let admitted = begin_target_use_bound(root.clone());
    let publication = match admitted {
        Ok(_admitted) => {
            match solstone_core_backup::set_mode_at_root_checked(&root, "operated", &checkpoint) {
                Ok(BoundConfigOutcome::Unchanged) => {
                    serde_json::json!({"state":"unchanged","confirmed":true})
                }
                Ok(BoundConfigOutcome::Published(p)) => serde_json::json!({
                    "state":"published",
                    "confirmed":p.durability_uncertainty.is_none() && p.observation_uncertainty.is_none()
                        && p.confirmation_refusal.is_none(),
                    "directory_flush":match p.directory_flush { DirectoryFlush::Synced => "synced", DirectoryFlush::Failed => "failed", DirectoryFlush::Unavailable => "unavailable" },
                    "durability_uncertain":p.durability_uncertainty.is_some(),
                    "observation_uncertain":p.observation_uncertainty.is_some(),
                    "confirmation_refused":p.confirmation_refusal.is_some(),
                }),
                Err(_) => serde_json::json!({"state":"refused","confirmed":false}),
            }
        }
        Err(_) => serde_json::json!({"state":"refused","confirmed":false}),
    };
    let restore_outcome = serde_json::json!({
        "phase":terminal.phase,
        "reason_code":terminal.reason_code,
        "recording_failure":terminal.recording_failure,
        "report":terminal.report.take(),
    });
    if publication["confirmed"] != true || checkpoint().is_err() {
        terminal.phase = "error".into();
        terminal.reason_code = Some("configuration_unconfirmed".into());
    }
    terminal.report = Some(serde_json::json!({
        "restore_outcome":restore_outcome,
        "configuration_publication":publication,
    }));
    terminal
}
