// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Coalesced, Sense-compatible non-destructive wake coordinator for pending spoken-language work.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use serde_json::{Map, Value, json};
use solstone_core_callosum::{CallosumEnvelope, CallosumOneShotSender};
use solstone_core_journal_config::speech_language::{
    ReleaseCatalog, SpeechSelectionInput, catalog_with_optional_journal_pilots,
    read_journal_speech_pack_policy, resolve_speech_language,
};

use super::intent::{
    SpeechIntentRecord, claimant_id_for, hash_raw_file, hold_intent_shard_lock, list_intents,
    remove_intent_locked, segment_dir_for_unit, segment_is_tombstoned, source_is_analyzed,
    source_is_exhausted_failed,
};
use super::readiness::{HostSpeechReadiness, PackDemand};
use super::{
    HostedSpeechCapabilities, SpeechRouteDecision, active_speech_lane_from_config,
    evaluate_speech_route, pack_demand_for_language,
};
use crate::work_retry::{self, Unit};

/// Grouped Sense-compatible wake payload for one segment (`day`, optional `stream`, `segment`)
/// carrying all runnable audio filenames together so Sense's `SegmentKey` deduplication never
/// drops a second runnable source in the same segment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeechWakeEnvelope {
    pub day: String,
    /// `None` for direct/flat layout (`direct: true`), `Some(stream)` for named streams.
    pub stream: Option<String>,
    pub segment: String,
    pub files: Vec<String>,
}

impl SpeechWakeEnvelope {
    /// Convert into the exact `observe.observing` envelope accepted by Sense's dispatcher.
    pub fn to_callosum_envelope(&self) -> CallosumEnvelope {
        let mut extra = Map::from_iter([
            ("day".to_owned(), json!(self.day)),
            ("segment".to_owned(), json!(self.segment)),
            ("files".to_owned(), json!(self.files)),
            ("batch".to_owned(), json!(true)),
            ("source".to_owned(), json!("speech_wake")),
        ]);
        if let Some(stream) = &self.stream {
            extra.insert("stream".to_owned(), json!(stream));
        }
        CallosumEnvelope {
            tract: "observe".to_owned(),
            event: "observing".to_owned(),
            ts: None,
            extra,
        }
    }
}

/// Non-destructive wake sink receiving grouped `observe.observing` segment wakes.
pub trait SpeechWakeSink: Send + Sync {
    fn emit_wake(&self, envelope: &SpeechWakeEnvelope) -> Result<(), String>;
}

/// Production one-shot Callosum emitter to `health/callosum.sock`.
///
/// Emits `observe.observing` only for the specifically runnable raw filename(s); never invokes
/// destructive `sense --reprocess audio`.
pub struct CallosumSpeechWakeSink {
    sender: CallosumOneShotSender,
}

impl CallosumSpeechWakeSink {
    pub fn for_journal(journal_root: &Path) -> Self {
        Self::for_journal_with_timeout(journal_root, Duration::from_secs(2))
    }

    /// Construct a Callosum wake sink with a caller-bounded send timeout (for example `250 ms`
    /// when invoked from a host-installer callback so short transient bus stalls fail fast and
    /// retry asynchronously outside installer locks).
    pub fn for_journal_with_timeout(journal_root: &Path, timeout: Duration) -> Self {
        Self {
            sender: CallosumOneShotSender::new(
                journal_root.join("health").join("callosum.sock"),
                timeout,
            ),
        }
    }
}

impl SpeechWakeSink for CallosumSpeechWakeSink {
    fn emit_wake(&self, envelope: &SpeechWakeEnvelope) -> Result<(), String> {
        let mut line = serde_json::to_string(&envelope.to_callosum_envelope())
            .map_err(|error| error.to_string())?;
        line.push('\n');
        self.sender
            .send_line(&line)
            .map_err(|error| error.to_string())
    }
}

/// Summary returned by [`SpeechWakeCoordinator::wake_runnable`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WakeReport {
    pub dispatched_segments: usize,
    pub dispatched_files: usize,
    pub coalesced_files: usize,
    pub pruned_intents: usize,
    pub waiting_files: usize,
    pub errors: Vec<String>,
}

type SegmentGroupKey = (String, Option<String>, String);
type CoalesceKey = (String, Option<String>, String, String, u64);

/// Coalesces duplicate readiness wakeups and prunes stale speech-intent records without inventing
/// a second generic queue.
#[derive(Default)]
pub struct SpeechWakeCoordinator {
    active: Mutex<BTreeSet<CoalesceKey>>,
}

impl SpeechWakeCoordinator {
    pub fn new() -> Self {
        Self::default()
    }

    /// Release one coalesced key after a unit settles (publishes or defers with exit 69) so a
    /// future readiness change can wake it again.
    pub fn mark_settled(
        &self,
        day: &str,
        stream: Option<&str>,
        segment: &str,
        raw_name: &str,
        correction_revision: u64,
    ) {
        let mut active = self.active.lock().expect("speech wake active lock");
        active.remove(&(
            day.to_owned(),
            stream.map(str::to_owned),
            segment.to_owned(),
            raw_name.to_owned(),
            correction_revision,
        ));
    }

    /// Release all tracked entries for a raw source across all revisions.
    pub fn mark_source_settled(
        &self,
        day: &str,
        stream: Option<&str>,
        segment: &str,
        raw_name: &str,
    ) {
        let mut active = self.active.lock().expect("speech wake active lock");
        active.retain(|(d, s, seg, raw, _)| {
            !(d == day && s.as_deref() == stream && seg == segment && raw == raw_name)
        });
    }

    /// Clear all coalesced wake keys (for example after a host restart or readiness reset).
    pub fn clear_active(&self) {
        self.active.lock().expect("speech wake active lock").clear();
    }

    /// Scan portable speech-intent records, prune stale entries (deleted, tombstoned, already
    /// analyzed, or raw bytes replaced), withdraw obsolete claimant demands, and emit grouped
    /// Sense-compatible wakes for every currently runnable pending recording.
    ///
    /// Avoids hashing raw audio files on unchanged wait states: checks file presence, tombstone,
    /// terminal proof, and exact byte length first, hashing only when a source is runnable or its
    /// size diverged.
    #[allow(clippy::too_many_arguments)]
    pub fn wake_runnable(
        &self,
        journal_root: &Path,
        config: Option<&Map<String, Value>>,
        catalog: &ReleaseCatalog,
        readiness: &dyn HostSpeechReadiness,
        hosted_caps: &HostedSpeechCapabilities,
        sink: &dyn SpeechWakeSink,
        os: &str,
        arch: &str,
    ) -> WakeReport {
        let (records, errors) = list_intents(journal_root);
        let mut report = WakeReport {
            errors,
            ..WakeReport::default()
        };
        if records.is_empty() {
            return report;
        }
        let effective_catalog = catalog_with_optional_journal_pilots(catalog, config);
        let catalog = &effective_catalog;
        let active_lane = active_speech_lane_from_config(config, os, arch);
        let policy = config
            .map(read_journal_speech_pack_policy)
            .unwrap_or_default();
        let mut grouped: BTreeMap<SegmentGroupKey, Vec<(String, u64)>> = BTreeMap::new();

        for record in records {
            let Ok(unit_id) = record.unit_id() else {
                report
                    .errors
                    .push("skipped speech intent with invalid unit id".to_owned());
                continue;
            };
            let Some(segment_dir) = segment_dir_for_unit(journal_root, &record.unit) else {
                continue;
            };
            let raw_path = segment_dir.join(&record.raw_name);
            let demand = pack_demand_for_language(catalog, &record.language);
            let claimant = claimant_id_for(journal_root, &unit_id);

            // 1. Cheap metadata/proof check before any hashing or readiness dispatch.
            let raw_meta = fs::symlink_metadata(&raw_path).ok();
            let raw_is_regular = raw_meta.as_ref().is_some_and(|m| m.file_type().is_file());
            let tombstoned = segment_is_tombstoned(&segment_dir);

            let stale_reason = if tombstoned || !raw_is_regular {
                Some("missing_or_tombstoned")
            } else {
                let live_size = raw_meta.as_ref().map(|m| m.len()).unwrap_or(0);
                if source_is_analyzed(&segment_dir, &record.raw_name, live_size) {
                    Some("already_analyzed")
                } else if live_size != record.input_size {
                    Some("size_changed")
                } else if source_is_exhausted_failed(&segment_dir, &record.raw_name, live_size) {
                    match classify_owner_retry_state(
                        journal_root,
                        &segment_dir,
                        &record.raw_name,
                        &unit_id,
                        &record.input_sha256,
                    ) {
                        OwnerRetryState::Active => None,
                        OwnerRetryState::Inactive => Some("exhausted_failed"),
                        OwnerRetryState::ReadError(detail) => {
                            report.errors.push(format!(
                                "skipped speech intent pruning on retry read error: {detail}"
                            ));
                            continue;
                        }
                    }
                } else {
                    None
                }
            };

            if stale_reason.is_some() {
                if self.prune_intent_checked(
                    journal_root,
                    &record,
                    &unit_id,
                    demand.as_ref(),
                    &claimant,
                    readiness,
                ) {
                    report.pruned_intents += 1;
                }
                continue;
            }

            // 2. Evaluate readiness via read-only probe before hashing the raw file.
            let resolved = resolve_speech_language(SpeechSelectionInput {
                catalog: Some(catalog),
                existing_bound_intent: Some((record.language.as_str(), record.origin)),
                ..Default::default()
            });
            let route = evaluate_speech_route(
                catalog,
                &resolved,
                active_lane,
                os,
                arch,
                &policy,
                readiness,
                hosted_caps,
                true,
            );
            let runnable = matches!(
                route,
                SpeechRouteDecision::BaselineLocal
                    | SpeechRouteDecision::BaselineConfidential
                    | SpeechRouteDecision::AdditionalLocal { .. }
                    | SpeechRouteDecision::HostedAdditional { .. }
            );
            if !runnable {
                report.waiting_files += 1;
                continue;
            }

            // 3. Only hash the raw file once the unit is actually runnable.
            let digest = match hash_raw_file(&raw_path) {
                Ok(digest) => digest,
                Err(_) => {
                    if self.prune_intent_checked(
                        journal_root,
                        &record,
                        &unit_id,
                        demand.as_ref(),
                        &claimant,
                        readiness,
                    ) {
                        report.pruned_intents += 1;
                    }
                    continue;
                }
            };
            if digest.sha256 != record.input_sha256 || digest.size != record.input_size {
                if self.prune_intent_checked(
                    journal_root,
                    &record,
                    &unit_id,
                    demand.as_ref(),
                    &claimant,
                    readiness,
                ) {
                    report.pruned_intents += 1;
                }
                continue;
            }

            let Unit::Raw {
                day,
                stream,
                segment,
                direct,
                ..
            } = &record.unit
            else {
                continue;
            };
            let wire_stream = (!*direct).then(|| stream.clone());
            let coalesce_key = (
                day.clone(),
                wire_stream.clone(),
                segment.clone(),
                record.raw_name.clone(),
                record.correction_revision,
            );
            let inserted = {
                let mut active = self.active.lock().expect("speech wake active lock");
                active.insert(coalesce_key)
            };
            if !inserted {
                report.coalesced_files += 1;
                continue;
            }
            grouped
                .entry((day.clone(), wire_stream, segment.clone()))
                .or_default()
                .push((record.raw_name.clone(), record.correction_revision));
        }

        for ((day, stream, segment), entries) in grouped {
            let files: Vec<String> = entries.iter().map(|(f, _)| f.clone()).collect();
            let envelope = SpeechWakeEnvelope {
                day: day.clone(),
                stream: stream.clone(),
                segment: segment.clone(),
                files: files.clone(),
            };
            match sink.emit_wake(&envelope) {
                Ok(()) => {
                    report.dispatched_segments += 1;
                    report.dispatched_files += files.len();
                }
                Err(error) => {
                    // Release coalescing keys so a failed wake can retry later.
                    for (raw_name, rev) in entries {
                        self.mark_settled(&day, stream.as_deref(), &segment, &raw_name, rev);
                    }
                    report.errors.push(error);
                }
            }
        }
        report
    }

    fn prune_intent_checked(
        &self,
        journal_root: &Path,
        record: &SpeechIntentRecord,
        unit_id: &str,
        demand: Option<&PackDemand>,
        claimant: &str,
        readiness: &dyn HostSpeechReadiness,
    ) -> bool {
        let Ok(lock) = hold_intent_shard_lock(journal_root, unit_id) else {
            return false;
        };
        let removed = remove_intent_locked(journal_root, &lock, unit_id).unwrap_or(false);
        drop(lock);
        if removed {
            if let Some(demand) = demand {
                readiness.withdraw_demand(demand, claimant);
            }
            if let Unit::Raw {
                day,
                stream,
                segment,
                direct,
                ..
            } = &record.unit
            {
                let wire_stream = (!*direct).then_some(stream.as_str());
                self.mark_source_settled(day, wire_stream, segment, &record.raw_name);
            }
        }
        removed
    }

    /// Emit one immediate non-destructive wake for a single retargeted pending audio source.
    pub fn wake_single_source(
        &self,
        record: &SpeechIntentRecord,
        sink: &dyn SpeechWakeSink,
    ) -> Result<bool, String> {
        let Unit::Raw {
            day,
            stream,
            segment,
            direct,
            ..
        } = &record.unit
        else {
            return Ok(false);
        };
        let wire_stream = (!*direct).then(|| stream.clone());
        let coalesce_key = (
            day.clone(),
            wire_stream.clone(),
            segment.clone(),
            record.raw_name.clone(),
            record.correction_revision,
        );
        let inserted = {
            let mut active = self.active.lock().expect("speech wake active lock");
            active.insert(coalesce_key)
        };
        if !inserted {
            return Ok(false);
        }
        let envelope = SpeechWakeEnvelope {
            day: day.clone(),
            stream: wire_stream.clone(),
            segment: segment.clone(),
            files: vec![record.raw_name.clone()],
        };
        match sink.emit_wake(&envelope) {
            Ok(()) => Ok(true),
            Err(error) => {
                self.mark_settled(
                    day,
                    wire_stream.as_deref(),
                    segment,
                    &record.raw_name,
                    record.correction_revision,
                );
                Err(error)
            }
        }
    }
}

enum OwnerRetryState {
    Active,
    Inactive,
    ReadError(String),
}

fn classify_owner_retry_state(
    journal_root: &Path,
    segment_dir: &Path,
    raw_name: &str,
    unit_id: &str,
    input_sha256: &str,
) -> OwnerRetryState {
    let output_path = segment_dir.join(Path::new(raw_name).with_extension("jsonl"));
    match work_retry::raw::context_for_output(
        journal_root,
        &output_path,
        solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
    ) {
        Ok(Some(_)) => return OwnerRetryState::Active,
        Err(detail) => return OwnerRetryState::ReadError(detail),
        Ok(None) => {}
    }
    match work_retry::read(journal_root, unit_id) {
        Ok(Some(rec))
            if rec.held
                && rec
                    .attempt
                    .as_ref()
                    .is_some_and(|attempt| attempt.input == input_sha256) =>
        {
            OwnerRetryState::Active
        }
        Ok(_) => OwnerRetryState::Inactive,
        Err(detail) => OwnerRetryState::ReadError(detail),
    }
}
