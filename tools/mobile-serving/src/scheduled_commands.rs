// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Closed scheduled commands for the foreground host.
//!
//! Each arm calls the writer the desktop command already uses. This module
//! does not own a second scheduler, ledger, or publication schema.

use std::io::{BufRead, BufReader, ErrorKind};
use std::sync::Arc;
use std::time::Instant;

use jiff::{Timestamp, ZonedDateTime};
use serde_json::{Value, json};
use solstone_core_journal_io::JournalRoot;
use solstone_core_journal_io::operational_log::{
    OplogFormat, OplogWriter, create_oplog_at_checked, fold_oplogs,
};
use solstone_core_maintenance::EmbeddedBackupRoutine;
use solstone_core_speaker_resolve::candidate_tracker::{
    CandidateTracker, SpeakerPoolCatchUp, backfill_speaker_pool_checked,
};
use solstone_core_speaker_resolve::discovery_helper::DiscoveryHelperError;
use solstone_core_speaker_resolve::discovery_scan::{
    DiscoveryRefresh, DiscoveryRefreshError, labels_as_i64, refresh_discovery_with_cluster_checked,
};

type StopCheckpoint = Arc<dyn Fn() -> Result<(), String> + Send + Sync>;

#[cfg(all(test, feature = "full-tests"))]
pub(super) type OffloadReceivingHook = Arc<
    dyn Fn(&JournalRoot, &solstone_core_backup_web::maintenance::PlannedOffloadOutcome, &str)
        + Send
        + Sync,
>;
#[cfg(all(test, feature = "full-tests"))]
pub(super) static OFFLOAD_RECEIVING_HOOK: std::sync::Mutex<Option<OffloadReceivingHook>> =
    std::sync::Mutex::new(None);

#[cfg(all(test, feature = "full-tests"))]
#[derive(Clone)]
pub(super) struct OffloadRetirementFault {
    pub root: std::path::PathBuf,
    pub primitive: solstone_core_journal_io::media::MediaPrimitive,
    pub fired: Arc<std::sync::atomic::AtomicBool>,
}
#[cfg(all(test, feature = "full-tests"))]
pub(super) static OFFLOAD_RETIREMENT_FAULT: std::sync::Mutex<Option<OffloadRetirementFault>> =
    std::sync::Mutex::new(None);

use super::HostedCommand;

const HEARTBEAT_RECENCY_MS: i64 = 12 * 3_600_000;
const DISCOVERY_MIN_CLUSTER_SIZE: usize = 5;
const DISCOVERY_MIN_SAMPLES: usize = 3;

/// Native journals can finish segment work without a whole-day pass. Reuse
/// the shared scheduler and saved-summary writer instead of waiting for one.
pub(super) fn register_stats_schedule(
    root: Arc<JournalRoot>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    solstone_core_system::schedule::mutate_schedule_entries_at_root_checked(
        root,
        checkpoint,
        |raw| {
            let changed = !raw.contains_key("journal-stats");
            if changed {
                raw.insert("journal-stats".into(), json!({
                    "cmd": solstone_core_system::partition::canonical_journal_command(["journal-stats"]),
                    "every": "5m", "enabled": true, "max_runtime": "10m"
                }));
            }
            solstone_core_system::schedule::ScheduleMutation { changed, value: () }
        },
    ).map_err(|error| error.to_string())
}

fn journal_stats(hosted: &HostedCommand, checkpoint: &StopCheckpoint) -> i32 {
    let deadline = Instant::now() + std::time::Duration::from_secs(600);
    let admit = || {
        checkpoint()?;
        if Instant::now() >= deadline {
            Err("summary deadline".to_owned())
        } else {
            Ok(())
        }
    };
    let result = solstone_core_journal_stats_cli::run_cli_with_cache_checked(
        &["--scheduled-report".into()],
        &hosted.journal,
        Timestamp::now(),
        &hosted.talent_root,
        &hosted.apps_root,
        &solstone_core_journal_stats_cli::FilesystemBacklogViewReader,
        &solstone_core_journal_stats_cli::FilesystemDocumentWriter,
        &solstone_core_journal_stats_cli::FilesystemDayCacheWriter,
        &admit,
    );
    if result.exit_code != 0 {
        log::warn!("foreground summary: {}", result.stderr);
    }
    result.exit_code
}

pub(super) fn run(
    hosted: &HostedCommand,
    args: &[String],
    checkpoint: &StopCheckpoint,
    reference: &str,
) -> i32 {
    match args {
        [command] if command == "journal-stats" => journal_stats(hosted, checkpoint),
        [command, verb] if command == "indexer" && verb == "drain" => {
            match solstone_core_indexer_store::todo::drain_with_checkpoint(
                &hosted.journal,
                Default::default(),
                checkpoint.as_ref(),
            ) {
                Ok(report) if !report.timed_out && report.failed == 0 => 0,
                Ok(_) => 1,
                Err(error) => {
                    log::warn!("foreground search update: {error}");
                    1
                }
            }
        }
        [command, verb] if command == "indexer" && verb == "--rescan" => {
            match solstone_core_indexer_store::scan::scan_journal_with_checkpoint(
                &hosted.journal,
                false,
                checkpoint.as_ref(),
            ) {
                Ok(report) if report.failed == 0 => 0,
                Ok(_) => 1,
                Err(error) => {
                    log::warn!("foreground search check: {error}");
                    1
                }
            }
        }
        [command] if command == "heartbeat" => heartbeat(hosted, checkpoint),
        [command] if command == "facet-candidates" => facet_candidates(hosted, checkpoint),
        [command, verb] if command == "brain" && verb == "refresh" => {
            brain_refresh(hosted, checkpoint)
        }
        [command, flag] if command == "indexer" && flag == "--rebuild-edges" => {
            rebuild_edges(hosted, checkpoint)
        }
        [command, verb, id] if command == "maintenance" && verb == "run" => {
            maintenance(hosted, id, checkpoint, reference)
        }
        _ => 1,
    }
}

fn stopped(checkpoint: &StopCheckpoint) -> bool {
    checkpoint().is_err()
}

fn heartbeat(hosted: &HostedCommand, checkpoint: &StopCheckpoint) -> i32 {
    if stopped(checkpoint) {
        return 1;
    }
    let now = ZonedDateTime::now();
    if heartbeat_recent(&hosted.journal, &now) {
        return 0;
    }
    if stopped(checkpoint) {
        return 1;
    }
    let started = Instant::now();
    let Ok(root) = JournalRoot::open(&hosted.journal) else {
        return 1;
    };
    let mut log = match create_oplog_at_checked(
        root,
        "heartbeat",
        "pass",
        OplogFormat::Jsonl,
        &now,
        checkpoint.as_ref(),
    ) {
        Ok(log) => log,
        Err(error) => {
            log::warn!("foreground heartbeat oplog: {error}");
            return 1;
        }
    };
    let pass = write_heartbeat_record(
        &mut log,
        &json!({
            "data_source_errors": [],
            "escalated_targets": [],
            "event": "pass",
            "fired": [],
            "ts": Timestamp::now().as_millisecond(),
        }),
        checkpoint.as_ref(),
    );
    if pass
        .as_ref()
        .is_err_and(|error| error.kind() == ErrorKind::Interrupted)
    {
        return 1;
    }
    let outcome = if pass.is_ok() { "success" } else { "error" };
    let recorded = write_heartbeat_record(
        &mut log,
        &json!({
            "duration_seconds": started.elapsed().as_secs(),
            "event": "pass.outcome",
            "outcome": outcome,
            "ts": Timestamp::now().as_millisecond(),
        }),
        checkpoint.as_ref(),
    );
    if pass.is_err() || recorded.is_err() {
        1
    } else {
        0
    }
}

fn heartbeat_recent(journal: &std::path::Path, now: &ZonedDateTime) -> bool {
    let today = now.date();
    let Ok(previous) = today.yesterday() else {
        return false;
    };
    let Ok(root) = JournalRoot::open(journal) else {
        return false;
    };
    let newest = fold_oplogs(
        root,
        &[previous, today],
        |newest: &mut Option<i64>, entry, input| {
            if entry.name().source().display_slug() != "heartbeat"
                || entry.name().run().display_slug() != "pass"
                || entry.name().format() != OplogFormat::Jsonl
            {
                return Ok(());
            }
            for line in BufReader::new(input).lines() {
                let line = line?;
                let Ok(Value::Object(row)) = serde_json::from_str(&line) else {
                    continue;
                };
                if row.get("event").and_then(Value::as_str) != Some("pass.outcome")
                    || row.get("outcome").and_then(Value::as_str) != Some("success")
                    || row
                        .get("duration_seconds")
                        .and_then(Value::as_u64)
                        .is_none()
                {
                    continue;
                }
                let Some(ts) = row.get("ts").and_then(Value::as_i64) else {
                    continue;
                };
                *newest = Some(newest.map_or(ts, |current| current.max(ts)));
            }
            Ok(())
        },
    )
    .ok()
    .flatten();
    newest.is_some_and(|ts| {
        now.timestamp().as_millisecond().saturating_sub(ts) < HEARTBEAT_RECENCY_MS
    })
}

fn write_heartbeat_record(
    log: &mut OplogWriter,
    record: &Value,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> std::io::Result<()> {
    let mut bytes = serde_json::to_vec(record).map_err(std::io::Error::other)?;
    bytes.push(b'\n');
    log.append_bytes_checked(&bytes, checkpoint)
}

fn facet_candidates(hosted: &HostedCommand, checkpoint: &StopCheckpoint) -> i32 {
    if stopped(checkpoint) {
        return 1;
    }
    let zone = solstone_core_journal_config::owner_zone(&hosted.journal);
    let today = Timestamp::now().to_zoned_datetime(zone).date();
    let day = today.strftime("%Y%m%d").to_string();
    let candidates = match solstone_core_facets::aggregate_speculative_facets(
        &hosted.journal,
        today,
        solstone_core_facets::FACET_CANDIDATE_MIN_SEGMENTS,
    ) {
        Ok(candidates) => candidates,
        Err(error) => {
            log::warn!("foreground facet candidates: {error}");
            return 1;
        }
    };
    if candidates.is_empty() {
        return 0;
    }
    if stopped(checkpoint) {
        return 1;
    }
    let admit = || checkpoint();
    match solstone_core_facets::record_facet_candidates_checked(
        &hosted.journal,
        &day,
        &candidates,
        &admit,
    ) {
        Ok(_) => 0,
        Err(error) => {
            log::warn!("foreground facet candidates: {error}");
            1
        }
    }
}

fn brain_refresh(hosted: &HostedCommand, checkpoint: &StopCheckpoint) -> i32 {
    let host_cancelled = &hosted.cancelled;
    let cancelled = || host_cancelled() || checkpoint().is_err();
    if cancelled() {
        return 2;
    }
    crate::brain::run_scheduled(
        &hosted.root,
        &cancelled,
        hosted.generator.observation.as_ref(),
    )
}

fn rebuild_edges(hosted: &HostedCommand, checkpoint: &StopCheckpoint) -> i32 {
    if stopped(checkpoint) {
        return 1;
    }
    let admit = || checkpoint();
    match solstone_core_indexer_store::scan::rebuild_edges_with_checkpoint(&hosted.journal, &admit)
    {
        Ok(report) if report.failed == 0 => 0,
        Ok(_) => 1,
        Err(error) => {
            log::warn!("foreground edge rebuild: {error}");
            1
        }
    }
}

fn maintenance(
    hosted: &HostedCommand,
    id: &str,
    checkpoint: &StopCheckpoint,
    reference: &str,
) -> i32 {
    match id {
        "speakers:discover-voices" => discover_voices(hosted, checkpoint),
        "speakers:candidate-pair-suggestions" => candidate_pairs(hosted, checkpoint),
        "speakers:name-variants" => name_variants(hosted, checkpoint),
        "speakers:consolidate-pool" => consolidate_pool(hosted, checkpoint),
        "speakers:backfill-pool" => backfill_pool(hosted, checkpoint),
        "speakers:backfill-labels" => backfill_labels(hosted, checkpoint),
        "backup:run" => backup(hosted, EmbeddedBackupRoutine::Run, checkpoint),
        "backup:verify" => backup(hosted, EmbeddedBackupRoutine::Verify, checkpoint),
        "backup:prune" => backup(hosted, EmbeddedBackupRoutine::Prune, checkpoint),
        "backup:offload" => offload(hosted, checkpoint, reference),
        "health:mark-raw" | "health:prune-logs" => health(hosted, id, checkpoint),
        "trash:erase" => {
            let outcome = solstone_core_maintenance::bodies::trash::erase(&[], &hosted.journal);
            if !outcome.stdout.is_empty() {
                log::info!("{}", outcome.stdout.trim_end());
            }
            if !outcome.stderr.is_empty() {
                log::warn!("{}", outcome.stderr.trim_end());
            }
            outcome.exit_code
        }
        "retention:owner-voice-originals" => {
            let services = solstone_core_maintenance::HealthServices {
                now: Timestamp::now(),
                zone: solstone_core_journal_config::owner_zone(&hosted.journal),
            };
            let outcome =
                solstone_core_maintenance::bodies::retention::owner_voice_originals_checked(
                    &[],
                    &hosted.journal,
                    &services,
                    checkpoint.as_ref(),
                );
            if !outcome.stdout.is_empty() {
                log::info!("{}", outcome.stdout.trim_end());
            }
            if !outcome.stderr.is_empty() {
                log::warn!("{}", outcome.stderr.trim_end());
            }
            outcome.exit_code
        }
        _ => 1,
    }
}

fn discover_voices(hosted: &HostedCommand, checkpoint: &StopCheckpoint) -> i32 {
    if stopped(checkpoint) {
        return 1;
    }
    let admit = || checkpoint();
    match refresh_discovery_with_cluster_checked(&hosted.journal, cluster_embeddings, &admit) {
        Ok(DiscoveryRefresh::IdentityInvalid | DiscoveryRefresh::NoConfirmedOwner) => 0,
        Ok(DiscoveryRefresh::Refreshed { .. }) => 0,
        Err(DiscoveryRefreshError::Helper(_)) => 2,
        Err(error) => {
            log::warn!("foreground speaker discovery: {error}");
            1
        }
    }
}

fn cluster_embeddings(rows: Vec<Vec<f32>>) -> Result<Vec<i64>, DiscoveryHelperError> {
    let cols = rows.first().map(Vec::len).unwrap_or(0);
    if rows.iter().any(|row| row.len() != cols) {
        return Err(DiscoveryHelperError {
            stage: "cluster",
            reason: "ragged embeddings".into(),
        });
    }
    let flat = rows.iter().flatten().copied().collect::<Vec<_>>();
    solstone_core_speakers::discovery::cluster_embeddings(
        &flat,
        rows.len(),
        cols,
        DISCOVERY_MIN_CLUSTER_SIZE,
        DISCOVERY_MIN_SAMPLES,
    )
    .map(|labels| labels_as_i64(&labels))
    .map_err(|error| DiscoveryHelperError {
        stage: "cluster",
        reason: error.to_string(),
    })
}

fn candidate_pairs(hosted: &HostedCommand, checkpoint: &StopCheckpoint) -> i32 {
    if stopped(checkpoint) {
        return 1;
    }
    let admit = || checkpoint();
    match solstone_core_speaker_resolve::candidate_pair_suggestions::refresh_candidate_pair_suggestions_checked(
        &hosted.journal,
        &admit,
    ) {
        Ok(_) => 0,
        Err(error) => {
            log::warn!("foreground speaker candidate pairs: {error}");
            1
        }
    }
}

fn name_variants(hosted: &HostedCommand, checkpoint: &StopCheckpoint) -> i32 {
    if stopped(checkpoint) {
        return 1;
    }
    let scan =
        match solstone_core_speaker_resolve::name_variant_scan::detect_name_variant_candidates(
            &hosted.journal,
        ) {
            Ok(scan) => scan,
            Err(error) => {
                log::warn!("foreground speaker name variants: {error}");
                return 1;
            }
        };
    for candidate in &scan.candidates {
        if stopped(checkpoint) {
            return 1;
        }
        let admit = || checkpoint();
        if let Err(error) =
            solstone_core_speaker_resolve::speaker_review_candidates::record_name_variant_candidate_checked(
                &hosted.journal,
                candidate,
                &admit,
            )
        {
            log::warn!("foreground speaker name variants: {error}");
            return 1;
        }
    }
    0
}

fn consolidate_pool(hosted: &HostedCommand, checkpoint: &StopCheckpoint) -> i32 {
    if stopped(checkpoint) {
        return 1;
    }
    let admit = || checkpoint();
    match CandidateTracker::new(&hosted.journal).consolidate_dense_candidates_checked(&admit) {
        Ok(_) => 0,
        Err(error) => {
            log::warn!("foreground speaker pool consolidation: {error}");
            1
        }
    }
}

/// Name the speakers, without the model, in audio that has no speaker labels yet.
fn backfill_labels(hosted: &HostedCommand, checkpoint: &StopCheckpoint) -> i32 {
    if stopped(checkpoint) {
        return 1;
    }
    let request = solstone_core_speaker_resolve::backfill_coordinator::StartBackfillRequest {
        operation_id: None,
        commit: true,
        reattribute: false,
        accumulation: false,
        now_ms: Timestamp::now().as_millisecond(),
    };
    match solstone_core_speaker_resolve::backfill_coordinator::run_backfill_blocking_checked(
        &hosted.journal,
        &request,
        checkpoint,
    ) {
        Ok(_) => 0,
        Err(error) => {
            log::warn!("foreground speaker label backfill: {error}");
            1
        }
    }
}

fn backfill_pool(hosted: &HostedCommand, checkpoint: &StopCheckpoint) -> i32 {
    if stopped(checkpoint) {
        return 1;
    }
    let admit = || checkpoint();
    match backfill_speaker_pool_checked(&hosted.journal, &admit) {
        SpeakerPoolCatchUp::Refuse(refusal) => {
            log::warn!("foreground speaker pool backfill: {refusal}");
            1
        }
        SpeakerPoolCatchUp::Done(value) => {
            if value.get("busy").and_then(Value::as_bool) == Some(true) {
                return super::UNCOMPLETED_HOLD_EXIT;
            }
            if stopped(checkpoint) {
                return 1;
            }
            match solstone_core_speaker_resolve::owner_voice::refresh_owner_voice_checked(
                &hosted.journal,
                checkpoint,
            ) {
                Ok(_) => 0,
                Err(error) => {
                    log::warn!("foreground owner voice: {error}");
                    1
                }
            }
        }
    }
}

fn health(hosted: &HostedCommand, id: &str, checkpoint: &StopCheckpoint) -> i32 {
    if stopped(checkpoint) {
        return 1;
    }
    let services = solstone_core_maintenance::HealthServices {
        now: Timestamp::now(),
        zone: solstone_core_journal_config::owner_zone(&hosted.journal),
    };
    let admit = || checkpoint();
    solstone_core_maintenance::bodies::health::run_checked(
        id,
        &[],
        &hosted.journal,
        &services,
        &admit,
    )
    .exit_code
}

fn backup(
    hosted: &HostedCommand,
    routine: EmbeddedBackupRoutine,
    checkpoint: &StopCheckpoint,
) -> i32 {
    if stopped(checkpoint) {
        return 1;
    }
    let reference = format!("scheduled-{}", crate::backup::routine_label(routine));
    let outcome = crate::backup::settle_embedded_backup(
        &hosted.root,
        routine,
        &hosted.backup,
        &reference,
        checkpoint,
    );
    crate::backup::log_backup_outcome(&outcome);
    let _publication = crate::backup::report_scheduled_terminal(&hosted.root, &outcome);
    crate::backup::outcome_exit(&outcome)
}

fn offload(hosted: &HostedCommand, checkpoint: &StopCheckpoint, reference: &str) -> i32 {
    if stopped(checkpoint) {
        crate::execution::offload_receiving::record_refusal(
            &hosted.root,
            reference,
            "task_cancelled",
        );
        return 1;
    }
    #[cfg(target_os = "ios")]
    let Some(root) = hosted.backup.runner.ios_journal_root().map(Arc::clone) else {
        crate::execution::offload_receiving::record_refusal(
            &hosted.root,
            reference,
            "journal_binding_unavailable",
        );
        return 1;
    };
    #[cfg(not(target_os = "ios"))]
    let root = Arc::clone(&hosted.root);
    let leaf = || {
        solstone_core_backup_web::maintenance::run_planned_offload(
            Arc::clone(&root),
            &hosted.backup,
            Arc::clone(checkpoint),
        )
    };
    #[cfg(all(test, feature = "full-tests"))]
    let outcome = {
        let fault = OFFLOAD_RETIREMENT_FAULT
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
            .filter(|fault| fault.root == root.canonical_path());
        match fault {
            Some(fault) => {
                let (outcome, fired) = solstone_core_journal_io::media::run_with_media_hook(
                    fault.primitive,
                    || {
                        Err(std::io::Error::other(
                            "offload receiving retirement control",
                        ))
                    },
                    leaf,
                );
                fault
                    .fired
                    .store(fired, std::sync::atomic::Ordering::Release);
                outcome
            }
            None => leaf(),
        }
    };
    #[cfg(not(all(test, feature = "full-tests")))]
    let outcome = leaf();
    #[cfg(all(test, feature = "full-tests"))]
    {
        let hook = OFFLOAD_RECEIVING_HOOK
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone();
        if let Some(hook) = hook {
            hook(&root, &outcome, reference);
        }
    }
    let exit_code = crate::backup::offload_outcome_exit(&outcome);
    log::info!(
        "event=scheduled_offload disposition={:?} generation={:?} reason={:?} report_present={} exit_code={}",
        outcome.disposition(),
        outcome.generation(),
        outcome.reason(),
        outcome.report().is_some(),
        exit_code,
    );
    let _publication = crate::backup::report_scheduled_offload_terminal(&root, &outcome, reference);
    exit_code
}
