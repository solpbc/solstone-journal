// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Per-source spoken-language segment projection and CAS pending-language retargeting.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::Arc;

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Map, Value, json};
use solstone_core_journal_config::speech_language::{
    ADDITIONAL_LANGUAGE_TAGS, CanonicalizeOutcome, PICKER_B_BASELINE_TAGS, ReleaseCatalog,
    SpeechSelectionInput, canonicalize_speech_language, catalog_with_optional_journal_pilots,
    explicit_transcribe_language, raw_identity_language, read_journal_speech_pack_policy,
    resolve_speech_language,
};
use solstone_core_processing_record::{MediaKind, media_kind, vocab};
use solstone_core_system::speech_routing::{
    CallosumSpeechWakeSink, DarkHostSpeechReadiness, HOSTED_SPEECH_V2_PROTOCOL, HostPackSnapshot,
    HostSpeechReadiness, HostedSpeechCapabilities, RetargetError, RetargetOutcome, RetargetRequest,
    SpeechIntentRecord, SpeechRouteDecision, SpeechWakeEnvelope, SpeechWakeSink,
    active_speech_lane_from_config, apply_portable_policy_to_snapshot, claimant_id_for,
    evaluate_speech_route, format_cas_revision, hash_raw_file, intent_dir_exists, is_safe_filename,
    list_intents, pack_demand_for_language, retarget_pending_source, segment_is_tombstoned,
    source_is_analyzed, source_is_exhausted_failed, unit_for_segment_raw,
};
use solstone_core_system::work_retry::Unit;

use crate::legacy_error_response;

/// Injectable spoken-language dependencies for transcript segment reads and pending retargeting.
pub(crate) struct SpeechWebDeps {
    pub(crate) catalog: ReleaseCatalog,
    pub(crate) readiness: Arc<dyn HostSpeechReadiness>,
    pub(crate) hosted_caps: HostedSpeechCapabilities,
    pub(crate) wake_sink: Arc<dyn SpeechWakeSink>,
    pub(crate) os: &'static str,
    pub(crate) arch: &'static str,
}

impl SpeechWebDeps {
    /// Strictly dark production dependencies: zero optional offers, read-only dark readiness,
    /// zero hosted additional admissions, non-destructive Callosum single-source wake sink.
    pub(crate) fn dark_production(journal_root: &Path) -> Self {
        Self::with_catalog_and_readiness(
            journal_root,
            ReleaseCatalog::default(),
            Arc::new(DarkHostSpeechReadiness),
        )
    }

    /// Injectable catalog and host readiness dependencies paired with the production non-destructive
    /// Callosum wake sink.
    pub(crate) fn with_catalog_and_readiness(
        journal_root: &Path,
        catalog: ReleaseCatalog,
        readiness: Arc<dyn HostSpeechReadiness>,
    ) -> Self {
        Self {
            catalog,
            readiness,
            hosted_caps: HostedSpeechCapabilities::production_default(),
            wake_sink: Arc::new(CallosumSpeechWakeSink::for_journal(journal_root)),
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
        }
    }
}

/// Discover segment-local physical audio files applying the exact same eligibility filters as
/// `segment_media::discover` (skipping markdown-only imports, private photos without independent
/// recordings, library/retained photo originals, and raw email attachments).
pub(crate) fn discover_eligible_audio_files(
    dir: &Path,
    stream: &str,
    markdown_only: bool,
) -> Vec<String> {
    if markdown_only {
        return Vec::new();
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let private_still = stream == solstone_core_segment::PHOTOS_SOURCE
        && solstone_core_segment::photo_observation::library_photo_is_private(dir);
    let is_email =
        solstone_core_format::content::segment_items::thinking_waits_for_attachments(stream);
    let mut names = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if private_still && !crate::segment_media::independent_recording(&path) {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.file_type().is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if solstone_core_segment::photo_observation::is_library_photo_original_filename(name)
            || solstone_core_segment::photo_observation::is_retained_original_filename(name)
        {
            continue;
        }
        if is_email && solstone_core_format::content::segment_items::is_raw_attachment_name_ci(name)
        {
            continue;
        }
        if path
            .extension()
            .and_then(|ext| ext.to_str())
            .and_then(media_kind)
            == Some(MediaKind::Audio)
        {
            names.push(name.to_owned());
        }
    }
    names.sort();
    names
}

fn stem_counts(names: &[String]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for name in names {
        if let Some(stem) = Path::new(name).file_stem().and_then(|s| s.to_str()) {
            *counts.entry(stem.to_owned()).or_insert(0) += 1;
        }
    }
    counts
}

fn read_first_jsonl_header(path: &Path) -> Option<Map<String, Value>> {
    let file = fs::File::open(path).ok()?;
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    if reader.read_line(&mut line).ok()? == 0 {
        return None;
    }
    serde_json::from_str::<Value>(&line)
        .ok()
        .and_then(|value| value.as_object().cloned())
}

fn jsonl_is_analyzed_without_raw(path: &Path, header: Option<&Map<String, Value>>) -> bool {
    if let Some(proc_rec) = header
        .and_then(|h| h.get("_solstone_processing"))
        .and_then(Value::as_object)
        && proc_rec.get("schema").and_then(Value::as_str) == Some(vocab::SCHEMA)
        && proc_rec.get("handler").and_then(Value::as_str) == Some(vocab::HANDLER_TRANSCRIBE)
    {
        return matches!(
            proc_rec.get("state").and_then(Value::as_str),
            Some("analyzed" | "empty")
        );
    }
    solstone_core_processing_record::jsonl_has_row_with_key(path, vocab::AUDIO_TRANSCRIPT_ROW_KEY)
}

fn autonym_for_tag(tag: &str) -> Option<&'static str> {
    match canonicalize_speech_language(tag) {
        CanonicalizeOutcome::Known { autonym, .. } => Some(autonym),
        CanonicalizeOutcome::Unsupported { .. } => None,
    }
}

fn build_published_provenance(header: Option<&Map<String, Value>>, fallback_tag: &str) -> Value {
    if let Some(prov) = header
        .and_then(|h| h.get("speech_provenance"))
        .and_then(Value::as_object)
        && let (Some(spoken_tag), Some(timing_precision), Some(profile_id)) = (
            prov.get("spoken_tag").and_then(Value::as_str),
            prov.get("timing_precision").and_then(Value::as_str),
            prov.get("profile_id").and_then(Value::as_str),
        )
    {
        return json!({
            "spoken_tag": spoken_tag,
            "spoken_autonym": autonym_for_tag(spoken_tag),
            "timing_precision": timing_precision,
            "profile_id": profile_id,
        });
    }
    let profile_id = header
        .and_then(|h| h.get("model"))
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("parakeet-tdt-0.6b-v3");
    json!({
        "spoken_tag": fallback_tag,
        "spoken_autonym": autonym_for_tag(fallback_tag),
        "timing_precision": "word_bounds",
        "profile_id": profile_id,
    })
}

/// Build the additive per-source `audio_speech` segment projection.
///
/// Returns `None` on dark baseline segments with zero speech intents and zero additional-language
/// provenance so all frozen transcripts corpus digests stay byte-identical.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_segment_audio_speech(
    root: &Path,
    dir: &Path,
    day: &str,
    stream: &str,
    key: &str,
    markdown_only: bool,
    speech: &SpeechWebDeps,
) -> Option<Value> {
    let direct = stream == solstone_core_journal_io::DEFAULT_STREAM;
    let physical_audio = discover_eligible_audio_files(dir, stream, markdown_only);
    let physical_stems = stem_counts(&physical_audio);

    // Collect durable per-source intents targeting THIS segment (including purged originals).
    let mut segment_intents: BTreeMap<String, SpeechIntentRecord> = BTreeMap::new();
    if intent_dir_exists(root) {
        let (all_intents, _) = list_intents(root);
        for record in all_intents {
            if let Unit::Raw {
                day: rec_day,
                stream: rec_stream,
                segment: rec_seg,
                direct: rec_direct,
                ..
            } = &record.unit
                && rec_day == day
                && rec_stream == stream
                && rec_seg == key
                && *rec_direct == direct
            {
                segment_intents.insert(record.raw_name.clone(), record);
            }
        }
    }

    // Inspect audio transcript `.jsonl` headers for `speech_provenance` and purged-source records.
    let mut jsonl_headers_by_stem: BTreeMap<String, (std::path::PathBuf, Map<String, Value>)> =
        BTreeMap::new();
    let mut purged_analyzed_sources: BTreeSet<String> = BTreeSet::new();
    let mut has_any_explicit_provenance = false;
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !name.ends_with(".jsonl") || !path.is_file() {
                continue;
            }
            let stem = name.trim_end_matches(".jsonl").to_owned();
            let Some(header) = read_first_jsonl_header(&path) else {
                continue;
            };
            let is_transcribe_header = header
                .get("_solstone_processing")
                .and_then(Value::as_object)
                .and_then(|p| p.get("handler"))
                .and_then(Value::as_str)
                == Some(vocab::HANDLER_TRANSCRIBE);
            let raw_name_opt = header
                .get("raw")
                .and_then(Value::as_str)
                .filter(|raw| {
                    is_safe_filename(raw)
                        && Path::new(raw)
                            .extension()
                            .and_then(|e| e.to_str())
                            .and_then(media_kind)
                            == Some(MediaKind::Audio)
                })
                .map(str::to_owned);
            let is_audio_jsonl =
                is_transcribe_header || raw_name_opt.is_some() || name.ends_with("audio.jsonl");
            if !is_audio_jsonl {
                continue;
            }
            if header
                .get("speech_provenance")
                .is_some_and(Value::is_object)
            {
                has_any_explicit_provenance = true;
            }
            if let Some(raw_name) = raw_name_opt
                && !physical_audio.contains(&raw_name)
                && jsonl_is_analyzed_without_raw(&path, Some(&header))
            {
                purged_analyzed_sources.insert(raw_name);
            }
            jsonl_headers_by_stem.insert(stem, (path, header));
        }
    }

    // Strictly omit `audio_speech` on dark baseline segments with zero intents and zero
    // additional-language provenance (avoiding extra config I/O when no pilot/GA offer exists).
    if !speech.catalog.has_any_pilot_or_available_offer()
        && segment_intents.is_empty()
        && !has_any_explicit_provenance
    {
        return None;
    }

    let config_map = solstone_core_journal_config::read_journal_config(root)
        .ok()
        .and_then(|read| read.config);
    let effective_catalog =
        catalog_with_optional_journal_pilots(&speech.catalog, config_map.as_ref());
    if !effective_catalog.has_any_additional_offer()
        && segment_intents.is_empty()
        && !has_any_explicit_provenance
    {
        return None;
    }

    let mut all_sources: BTreeSet<String> = BTreeSet::new();
    for name in &physical_audio {
        all_sources.insert(name.clone());
    }
    for name in segment_intents.keys() {
        all_sources.insert(name.clone());
    }
    for name in &purged_analyzed_sources {
        all_sources.insert(name.clone());
    }
    if all_sources.is_empty() {
        return None;
    }

    let active_lane = active_speech_lane_from_config(config_map.as_ref(), speech.os, speech.arch);
    let explicit_lang = config_map.as_ref().and_then(explicit_transcribe_language);
    let raw_journal_lang = config_map.as_ref().and_then(raw_identity_language);
    let policy = config_map
        .as_ref()
        .map(read_journal_speech_pack_policy)
        .unwrap_or_default();
    let retention_seg_rel = solstone_core_retention::layout::segment_rel(day, stream, key);
    let tombstoned = segment_is_tombstoned(dir);

    // Build selectable Picker Variant B retarget options (5 packaged European autonyms +
    // selectable additional languages).
    let mut retarget_options = Vec::new();
    for baseline_tag in PICKER_B_BASELINE_TAGS {
        let Some(avail) =
            effective_catalog.evaluate(baseline_tag, speech.os, speech.arch, active_lane, true)
        else {
            continue;
        };
        retarget_options.push(json!({
            "tag": avail.tag,
            "autonym": avail.autonym,
            "tier": "baseline",
            "offer_state": "baseline",
            "model_bytes": 0,
            "runtime_bytes": 0,
            "notices_bytes": 0,
            "incremental_bytes": 0,
            "total_bytes_complete": true,
        }));
    }
    for tag in ADDITIONAL_LANGUAGE_TAGS {
        let hosted_admits = effective_catalog.offer_for(tag).is_some_and(|offer| {
            speech.hosted_caps.is_offered_by_any_admitted_profile(
                tag,
                offer.profile_id,
                HOSTED_SPEECH_V2_PROTOCOL,
            )
        });
        let Some(avail) =
            effective_catalog.evaluate(tag, speech.os, speech.arch, active_lane, hosted_admits)
        else {
            continue;
        };
        if !avail.is_selectable() {
            continue;
        }
        let snapshot = pack_demand_for_language(&effective_catalog, tag)
            .map(|demand| speech.readiness.probe(&demand))
            .unwrap_or_else(|| HostPackSnapshot::dark_unsupported(avail.model_bytes));
        let transfer = snapshot.transfer.normalized();
        retarget_options.push(json!({
            "tag": avail.tag,
            "autonym": avail.autonym,
            "tier": avail.route_tier.as_str(),
            "offer_state": avail.offer_state.as_str(),
            "model_bytes": transfer.model_bytes.or(avail.model_bytes),
            "runtime_bytes": transfer.runtime_bytes,
            "notices_bytes": transfer.notices_bytes,
            "incremental_bytes": transfer.incremental_bytes,
            "total_bytes_complete": transfer.total_bytes_complete,
        }));
    }

    let mut sources_json = Vec::new();
    let mut first_pending: Option<String> = None;
    let mut first_missing: Option<String> = None;
    let mut first_any: Option<String> = None;

    for source_id in all_sources {
        let Ok(unit) = unit_for_segment_raw(day, stream, key, &source_id, direct) else {
            continue;
        };
        let Ok(unit_id) = unit.id() else {
            continue;
        };
        let stem = Path::new(&source_id)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let stem_collides = physical_stems.get(stem).copied().unwrap_or(0) > 1;
        let raw_path = dir.join(&source_id);
        let live_meta = fs::symlink_metadata(&raw_path)
            .ok()
            .filter(|m| m.file_type().is_file());
        let retained_playback_available = live_meta.is_none()
            && solstone_core_import::audio_originals::retained_playback(root, dir, &source_id)
                .is_some();
        let original_available = live_meta.is_some() || retained_playback_available;
        let in_trash = !original_available
            && solstone_core_retention::original_trash::in_trash(
                root,
                &retention_seg_rel,
                &source_id,
            );
        let audio_file = original_available
            .then(|| crate::segment_media::audio_url(day, stream, key, &source_id));
        let intent = segment_intents.get(&source_id);
        let jsonl_entry = jsonl_headers_by_stem.get(stem);

        let state = if let Some(meta) = &live_meta {
            let live_size = meta.len();
            if source_is_analyzed(dir, &source_id, live_size) {
                "analyzed"
            } else if source_is_exhausted_failed(dir, &source_id, live_size) {
                "failed"
            } else {
                "pending"
            }
        } else if let Some((jsonl_path, header)) = jsonl_entry
            && jsonl_is_analyzed_without_raw(jsonl_path, Some(header))
        {
            "analyzed"
        } else {
            "missing_original"
        };

        let cas_revision = if live_meta.is_some() {
            hash_raw_file(&raw_path).ok().map(|digest| {
                let rev = intent
                    .filter(|rec| {
                        rec.input_sha256 == digest.sha256 && rec.input_size == digest.size
                    })
                    .map(|rec| rec.correction_revision)
                    .unwrap_or(0);
                format_cas_revision(&unit_id, rev, &digest.sha256)
            })
        } else {
            None
        };

        let resolved = resolve_speech_language(SpeechSelectionInput {
            existing_bound_intent: intent.map(|rec| (rec.language.as_str(), rec.origin)),
            explicit_transcribe_language: explicit_lang,
            raw_configured_journal_language: raw_journal_lang,
            ..Default::default()
        });

        let (bound_tag, bound_autonym, bound_origin, bound_rev) = if let Some(rec) = intent {
            (
                rec.language.clone(),
                resolved.autonym(),
                rec.origin.as_str(),
                rec.correction_revision,
            )
        } else if state == "analyzed"
            && let Some(prov_tag) = jsonl_entry
                .and_then(|(_, h)| h.get("speech_provenance"))
                .and_then(Value::as_object)
                .and_then(|p| p.get("spoken_tag"))
                .and_then(Value::as_str)
        {
            (
                prov_tag.to_owned(),
                autonym_for_tag(prov_tag),
                resolved.origin().as_str(),
                0,
            )
        } else {
            (
                resolved.tag_str().to_owned(),
                resolved.autonym(),
                resolved.origin().as_str(),
                0,
            )
        };

        let wait_json = if state == "missing_original" {
            let model_bytes = effective_catalog
                .offer_for(&bound_tag)
                .and_then(|offer| offer.model_bytes);
            json!({
                "state": "missing_original",
                "tone": "attention",
                "lane": active_lane.as_str(),
                "model_bytes": model_bytes,
                "runtime_bytes": null,
                "notices_bytes": null,
                "incremental_bytes": null,
                "bytes_received": null,
                "bytes_total": null,
                "total_bytes_complete": false,
                "resumable_bytes": 0,
                "free_space_bytes": null,
                "required_space_bytes": null,
                "reason_code": if in_trash { "original_in_trash" } else { "raw_media_not_available" },
                "next_action": "none",
            })
        } else if state == "pending" {
            match evaluate_speech_route(
                &effective_catalog,
                &resolved,
                active_lane,
                speech.os,
                speech.arch,
                &policy,
                speech.readiness.as_ref(),
                &speech.hosted_caps,
                intent.is_some(),
            ) {
                SpeechRouteDecision::Wait(wait) => {
                    let offer_model = effective_catalog
                        .offer_for(&bound_tag)
                        .and_then(|offer| offer.model_bytes);
                    let raw_snapshot = wait
                        .demand
                        .as_ref()
                        .map(|demand| speech.readiness.probe(demand))
                        .unwrap_or_else(|| HostPackSnapshot::dark_unsupported(offer_model));
                    let snapshot =
                        apply_portable_policy_to_snapshot(&bound_tag, &policy, raw_snapshot);
                    let transfer = snapshot.transfer.normalized();
                    let reason = snapshot.reason_code.as_deref().unwrap_or(wait.reason_code);
                    let local_eligible = effective_catalog
                        .evaluate(&bound_tag, speech.os, speech.arch, active_lane, false)
                        .is_some_and(|avail| avail.is_optional_local_eligible());
                    json!({
                        "state": wait.state.as_str(),
                        "tone": wait.state.tone(),
                        "lane": active_lane.as_str(),
                        "model_bytes": transfer.model_bytes.or(offer_model),
                        "runtime_bytes": transfer.runtime_bytes,
                        "notices_bytes": transfer.notices_bytes,
                        "incremental_bytes": transfer.incremental_bytes,
                        "bytes_received": transfer.bytes_received,
                        "bytes_total": transfer.bytes_total,
                        "total_bytes_complete": transfer.total_bytes_complete,
                        "resumable_bytes": transfer.resumable_bytes,
                        "free_space_bytes": transfer.free_space_bytes,
                        "required_space_bytes": transfer.required_space_bytes,
                        "reason_code": reason,
                        "next_action": wait.state.next_action(local_eligible),
                    })
                }
                _ => Value::Null,
            }
        } else {
            Value::Null
        };

        let published_provenance = if state == "analyzed" {
            build_published_provenance(jsonl_entry.map(|(_, h)| h), &bound_tag)
        } else {
            Value::Null
        };

        let retarget_allowed = state == "pending"
            && live_meta.is_some()
            && !stem_collides
            && !tombstoned
            && (effective_catalog.has_any_additional_offer() || intent.is_some());

        if first_any.is_none() {
            first_any = Some(source_id.clone());
        }
        if state == "pending" && first_pending.is_none() {
            first_pending = Some(source_id.clone());
        }
        if state == "missing_original" && first_missing.is_none() {
            first_missing = Some(source_id.clone());
        }

        sources_json.push(json!({
            "source_id": source_id,
            "unit_id": unit_id,
            "audio_file": audio_file,
            "original_available": original_available,
            "in_trash": in_trash,
            "state": state,
            "cas_revision": cas_revision,
            "bound_language": {
                "tag": bound_tag,
                "autonym": bound_autonym,
                "origin": bound_origin,
                "correction_revision": bound_rev,
            },
            "wait": wait_json,
            "retarget_allowed": retarget_allowed,
            "published_provenance": published_provenance,
        }));
    }

    if sources_json.is_empty() {
        return None;
    }

    let journal_default = resolve_speech_language(SpeechSelectionInput {
        explicit_transcribe_language: explicit_lang,
        raw_configured_journal_language: raw_journal_lang,
        ..Default::default()
    });
    let primary_source_id = first_pending.or(first_missing).or(first_any);
    Some(json!({
        "schema_version": 1,
        "primary_source_id": primary_source_id,
        "default_language": {
            "tag": journal_default.tag_str(),
            "autonym": journal_default.autonym(),
        },
        "sources": sources_json,
        "retarget_options": retarget_options,
    }))
}

/// Handle `POST /app/transcripts/api/segment/{day}/{stream}/{key}/reprocess` with
/// `intent: "retarget_pending_language"`.
///
/// Runs all disk I/O, hashing, shard locking, and non-destructive single-source wake dispatch on
/// the blocking pool, never acquiring `OutputClaims` and never invoking `sense --reprocess audio`.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn handle_retarget_pending_language(
    journal_root: std::path::PathBuf,
    segment_dir: std::path::PathBuf,
    day: String,
    stream: String,
    key: String,
    modality: String,
    request: Map<String, Value>,
    speech: Arc<SpeechWebDeps>,
) -> Response {
    if modality != "audio" {
        return legacy_error_response(
            "invalid_request_value",
            "Pending spoken-language retargeting applies only to audio sources.",
            "modality must be 'audio' when intent is 'retarget_pending_language'",
            StatusCode::BAD_REQUEST,
        );
    }
    let Some(language) = request
        .get("language")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
    else {
        return legacy_error_response(
            "invalid_request_value",
            "A spoken language tag is required.",
            "language must be a non-empty string",
            StatusCode::BAD_REQUEST,
        );
    };
    let Some(expected_revision) = request
        .get("expected_revision")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
    else {
        return legacy_error_response(
            "invalid_request_value",
            "A current source revision is required to change the pending spoken language.",
            "expected_revision must be a non-empty string",
            StatusCode::BAD_REQUEST,
        );
    };
    let explicit_source_id = match request.get("source_id") {
        None | Some(Value::Null) => None,
        Some(Value::String(raw)) if is_safe_filename(raw) => Some(raw.clone()),
        Some(_) => {
            return legacy_error_response(
                "invalid_request_value",
                "That audio source name is not valid.",
                "source_id must be a single safe segment-local filename",
                StatusCode::BAD_REQUEST,
            );
        }
    };

    let result = tokio::task::spawn_blocking(move || {
        match execute_retarget_blocking(
            &journal_root,
            &segment_dir,
            &day,
            &stream,
            &key,
            explicit_source_id.as_deref(),
            &language,
            &expected_revision,
            &speech,
        ) {
            Ok(payload) => (StatusCode::OK, Json(payload)).into_response(),
            Err(response) => response,
        }
    })
    .await;

    match result {
        Ok(response) => response,
        Err(error) => legacy_error_response(
            "internal_error",
            "That language change couldn't finish.",
            error.to_string(),
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

#[allow(clippy::too_many_arguments, clippy::result_large_err)]
fn execute_retarget_blocking(
    journal_root: &Path,
    segment_dir: &Path,
    day: &str,
    stream: &str,
    key: &str,
    explicit_source_id: Option<&str>,
    language: &str,
    expected_revision: &str,
    speech: &SpeechWebDeps,
) -> Result<Value, Response> {
    let direct = stream == solstone_core_journal_io::DEFAULT_STREAM;
    let md_only =
        crate::segment_media::markdown_only(journal_root, segment_dir, stream).unwrap_or(false);
    let physical_audio = discover_eligible_audio_files(segment_dir, stream, md_only);
    let stems = stem_counts(&physical_audio);

    let source_id = match explicit_source_id {
        Some(explicit) => {
            if !physical_audio.iter().any(|name| name == explicit) {
                return Err(legacy_error_response(
                    "raw_media_not_available",
                    "The original audio recording is no longer available.",
                    format!(
                        "audio source '{explicit}' is not an eligible audio file in this segment"
                    ),
                    StatusCode::CONFLICT,
                ));
            }
            let stem = Path::new(explicit)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            if stems.get(stem).copied().unwrap_or(0) > 1 {
                return Err(legacy_error_response(
                    "ambiguous_source",
                    "More than one audio file in this recording shares the same transcript stem.",
                    format!("audio source '{explicit}' collides with a sibling file stem"),
                    StatusCode::CONFLICT,
                ));
            }
            explicit.to_owned()
        }
        None => match physical_audio.as_slice() {
            [single] => single.clone(),
            [] => {
                return Err(legacy_error_response(
                    "raw_media_not_available",
                    "The original audio recording is no longer available.",
                    "no eligible physical audio file is present in this segment",
                    StatusCode::CONFLICT,
                ));
            }
            _ => {
                return Err(legacy_error_response(
                    "ambiguous_source",
                    "Choose which audio recording in this segment to update.",
                    "segment contains multiple audio sources; specify source_id",
                    StatusCode::CONFLICT,
                ));
            }
        },
    };

    let config_map = solstone_core_journal_config::read_journal_config(journal_root)
        .ok()
        .and_then(|read| read.config);
    let effective_catalog =
        catalog_with_optional_journal_pilots(&speech.catalog, config_map.as_ref());
    let active_lane = active_speech_lane_from_config(config_map.as_ref(), speech.os, speech.arch);
    let hosted_admits_language = match canonicalize_speech_language(language) {
        CanonicalizeOutcome::Known {
            canonical,
            is_baseline: true,
            ..
        } => {
            let _ = canonical;
            true
        }
        CanonicalizeOutcome::Known { canonical, .. } => {
            effective_catalog.offer_for(canonical).is_some_and(|offer| {
                speech.hosted_caps.is_offered_by_any_admitted_profile(
                    canonical,
                    offer.profile_id,
                    HOSTED_SPEECH_V2_PROTOCOL,
                )
            })
        }
        CanonicalizeOutcome::Unsupported { .. } => false,
    };

    let outcome = retarget_pending_source(
        journal_root,
        &effective_catalog,
        RetargetRequest {
            day,
            stream,
            segment: key,
            raw_name: &source_id,
            direct,
            requested_language: language,
            expected_revision,
            os: speech.os,
            arch: speech.arch,
            active_lane,
            hosted_admits_language,
        },
    )
    .map_err(map_retarget_error)?;

    let record = outcome.record().clone();
    let idempotent_replay = outcome.is_idempotent_replay();
    let cas_revision = record.cas_revision().map_err(|error| {
        legacy_error_response(
            "internal_error",
            "That language change couldn't finish.",
            error.to_string(),
            StatusCode::INTERNAL_SERVER_ERROR,
        )
    })?;

    if let RetargetOutcome::Updated {
        previous_language,
        unit_id,
        ..
    } = outcome
    {
        let claimant_id = claimant_id_for(journal_root, &unit_id);
        let old_demand = previous_language
            .as_deref()
            .and_then(|lang| pack_demand_for_language(&effective_catalog, lang));
        let new_demand = pack_demand_for_language(&effective_catalog, &record.language);
        if let Some(old_d) = old_demand
            && Some(&old_d) != new_demand.as_ref()
        {
            speech.readiness.withdraw_demand(&old_d, &claimant_id);
        }

        let policy = config_map
            .as_ref()
            .map(read_journal_speech_pack_policy)
            .unwrap_or_default();
        let resolved = resolve_speech_language(SpeechSelectionInput {
            existing_bound_intent: Some((&record.language, record.origin)),
            ..Default::default()
        });
        match evaluate_speech_route(
            &effective_catalog,
            &resolved,
            active_lane,
            speech.os,
            speech.arch,
            &policy,
            speech.readiness.as_ref(),
            &speech.hosted_caps,
            true,
        ) {
            SpeechRouteDecision::Wait(wait) => {
                if wait.eligible_for_local_demand
                    && let Some(demand) = wait.demand.as_ref()
                {
                    let _ = speech.readiness.ensure_demand(demand, &claimant_id);
                }
            }
            SpeechRouteDecision::BaselineLocal
            | SpeechRouteDecision::BaselineConfidential
            | SpeechRouteDecision::AdditionalLocal { .. }
            | SpeechRouteDecision::HostedAdditional { .. } => {
                // Non-destructive single-source wake: never deletes sibling transcripts.
                let envelope = SpeechWakeEnvelope {
                    day: day.to_owned(),
                    stream: (!direct).then(|| stream.to_owned()),
                    segment: key.to_owned(),
                    files: vec![source_id.clone()],
                };
                if let Err(error) = speech.wake_sink.emit_wake(&envelope) {
                    log::warn!(
                        target: "solstone::transcripts_web",
                        "failed to emit single-source speech wake for {day}/{stream}/{key}/{source_id}: {error}"
                    );
                }
            }
        }
    }

    Ok(json!({
        "status": "retargeted",
        "idempotent_replay": idempotent_replay,
        "source_id": source_id,
        "cas_revision": cas_revision,
        "bound_language": {
            "tag": record.language,
            "autonym": autonym_for_tag(&record.language),
            "origin": record.origin.as_str(),
            "correction_revision": record.correction_revision,
        },
    }))
}

fn map_retarget_error(error: RetargetError) -> Response {
    match error {
        RetargetError::UnsupportedLanguage => legacy_error_response(
            "unsupported_language",
            "That spoken language isn't available for this recording.",
            error.to_string(),
            StatusCode::BAD_REQUEST,
        ),
        RetargetError::InvalidSource => legacy_error_response(
            "invalid_request_value",
            "That audio source name is not valid.",
            error.to_string(),
            StatusCode::BAD_REQUEST,
        ),
        RetargetError::AlreadyAnalyzed => legacy_error_response(
            "already_analyzed",
            "This audio recording is already transcribed.",
            error.to_string(),
            StatusCode::CONFLICT,
        ),
        RetargetError::ExhaustedFailure => legacy_error_response(
            "invalid_operation_for_state",
            "That action isn't available for a recording whose retries are exhausted.",
            error.to_string(),
            StatusCode::CONFLICT,
        ),
        RetargetError::RawMediaNotAvailable => legacy_error_response(
            "raw_media_not_available",
            "The original audio recording is no longer available.",
            error.to_string(),
            StatusCode::CONFLICT,
        ),
        RetargetError::RevisionMismatch => legacy_error_response(
            "revision_mismatch",
            "That audio recording changed before your language change could be saved.",
            error.to_string(),
            StatusCode::CONFLICT,
        ),
        RetargetError::Intent(inner) => legacy_error_response(
            "internal_error",
            "That language change couldn't finish.",
            inner.to_string(),
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use jiff::Timestamp;
    use serde_json::{Value, json};
    use solstone_core_journal_config::speech_language::{
        PERKUTUT_0_6B_EXT2_MODEL_BYTES, PilotAdmission, ReleaseCatalog, SpeechLanguageOrigin,
    };
    use solstone_core_system::speech_routing::{
        GenerationLease, HostPackReadinessState, HostPackSnapshot, HostSpeechReadiness,
        HostedSpeechCapabilities, MeteredConnectionState, PackDemand, PackTransferEstimate,
        PackUpdateStatus, SpeechWakeEnvelope, SpeechWakeSink, bind_intent_at_admission,
        hash_raw_file, unit_for_segment_raw,
    };
    use tower::ServiceExt;

    use super::SpeechWebDeps;
    use crate::reprocess::{SenseChild, SenseRequest, SenseSpawner};
    use crate::{Clock, router_with_speech_deps};

    struct CountingSenseSpawner(Arc<AtomicUsize>);
    impl SenseSpawner for CountingSenseSpawner {
        fn spawn(
            &self,
            _request: &SenseRequest,
            #[cfg(windows)] _context: Option<&crate::SenseLaunchContext>,
        ) -> Result<Box<dyn SenseChild>, String> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Err("sense spawner must never be invoked by pending retargeting".to_owned())
        }
    }

    struct RecordingWakeSink(Arc<Mutex<Vec<SpeechWakeEnvelope>>>);
    impl SpeechWakeSink for RecordingWakeSink {
        fn emit_wake(&self, envelope: &SpeechWakeEnvelope) -> Result<(), String> {
            self.0.lock().unwrap().push(envelope.clone());
            Ok(())
        }
    }

    struct FakeReadiness {
        state: HostPackReadinessState,
        ensure_calls: Arc<Mutex<Vec<(String, PackDemand)>>>,
        withdraw_calls: Arc<Mutex<Vec<(String, PackDemand)>>>,
    }
    impl FakeReadiness {
        fn new(state: HostPackReadinessState) -> Self {
            Self {
                state,
                ensure_calls: Arc::new(Mutex::new(Vec::new())),
                withdraw_calls: Arc::new(Mutex::new(Vec::new())),
            }
        }
    }
    impl HostSpeechReadiness for FakeReadiness {
        fn probe(&self, _demand: &PackDemand) -> HostPackSnapshot {
            HostPackSnapshot {
                state: self.state,
                usable_generation: None,
                predecessor_usable: false,
                update_status: PackUpdateStatus::None,
                upgrade_error_code: None,
                metered_connection: MeteredConnectionState::Unmetered,
                metered_detection_supported: true,
                transfer: PackTransferEstimate::partial_model_only(Some(660_678_093)),
                disk_used_bytes: 0,
                reclaimable_bytes: 0,
                peak_install_bytes: Some(1_400_000_000),
                shared_with_other_languages: false,
                shared_with_other_journals: false,
                rollback_available: false,
                notices_available: false,
                operation_id: None,
                operation_epoch: 0,
                claim_epoch: None,
                reason_code: (self.state == HostPackReadinessState::OfflineRetrying)
                    .then(|| "offline".to_owned()),
            }
        }
        fn ensure_demand(&self, demand: &PackDemand, claimant_id: &str) -> HostPackSnapshot {
            self.ensure_calls
                .lock()
                .unwrap()
                .push((claimant_id.to_owned(), demand.clone()));
            self.probe(demand)
        }
        fn withdraw_demand(&self, demand: &PackDemand, claimant_id: &str) {
            self.withdraw_calls
                .lock()
                .unwrap()
                .push((claimant_id.to_owned(), demand.clone()));
        }
        fn acquire_generation_lease(
            &self,
            demand: &PackDemand,
        ) -> Result<GenerationLease, HostPackSnapshot> {
            Err(self.probe(demand))
        }
    }

    fn dummy_shell() -> axum::response::Response {
        axum::response::IntoResponse::into_response(StatusCode::OK)
    }

    async fn read_json(resp: axum::response::Response) -> Value {
        let bytes = to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[test]
    fn enrolled_indonesian_pending_source_names_its_language_and_pack() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let (day, stream, key) = ("20260812", "field", "120000_60");
        let segment = root.join("chronicle").join(day).join(stream).join(key);
        std::fs::create_dir_all(&segment).unwrap();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config").join("journal.json"),
            json!({"identity": {"language": "id-ID"}, "transcribe": {"pilots": ["id", "th"]}})
                .to_string(),
        )
        .unwrap();
        let raw = "mic_audio.wav";
        let path = segment.join(raw);
        std::fs::write(&path, b"RIFF").unwrap();
        let digest = hash_raw_file(&path).unwrap();
        let unit = unit_for_segment_raw(day, stream, key, raw, false).unwrap();
        bind_intent_at_admission(
            root,
            &unit,
            raw,
            &digest.sha256,
            digest.size,
            "id",
            SpeechLanguageOrigin::ExplicitSetting,
        )
        .unwrap();
        let mut speech = SpeechWebDeps::dark_production(root);
        speech.os = "linux";
        speech.arch = "x86_64";
        let result =
            super::build_segment_audio_speech(root, &segment, day, stream, key, false, &speech)
                .unwrap();
        assert_eq!(result["default_language"]["tag"], "id");
        assert_eq!(result["default_language"]["autonym"], "Bahasa Indonesia");
        let source = &result["sources"][0];
        assert_eq!(source["bound_language"]["tag"], "id");
        assert_eq!(source["bound_language"]["autonym"], "Bahasa Indonesia");
        assert_eq!(
            source["wait"]["model_bytes"],
            PERKUTUT_0_6B_EXT2_MODEL_BYTES
        );
        let choices = result["retarget_options"].as_array().unwrap();
        assert!(choices.iter().any(|choice| choice["tag"] == "id"));
        assert!(choices.iter().any(|choice| choice["tag"] == "th"));
    }

    #[test]
    fn a_waiting_korean_recording_says_what_it_waits_for_and_can_change_language() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let (day, stream, key) = ("20260812", "field", "120000_60");
        let segment = root.join("chronicle").join(day).join(stream).join(key);
        std::fs::create_dir_all(&segment).unwrap();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config").join("journal.json"),
            json!({"identity": {"language": "ko"}}).to_string(),
        )
        .unwrap();
        let raw = "mic_audio.wav";
        let path = segment.join(raw);
        std::fs::write(&path, b"RIFF").unwrap();
        let digest = hash_raw_file(&path).unwrap();
        let unit = unit_for_segment_raw(day, stream, key, raw, false).unwrap();
        bind_intent_at_admission(
            root,
            &unit,
            raw,
            &digest.sha256,
            digest.size,
            "ko",
            SpeechLanguageOrigin::JournalFollow,
        )
        .unwrap();
        let mut speech = SpeechWebDeps::dark_production(root);
        speech.os = "linux";
        speech.arch = "x86_64";
        let result =
            super::build_segment_audio_speech(root, &segment, day, stream, key, false, &speech)
                .unwrap();
        let source = &result["sources"][0];
        assert_eq!(source["bound_language"]["autonym"], "한국어");
        assert_eq!(source["state"], "pending");
        assert_eq!(source["wait"]["state"], "not_offered_yet");
        assert_eq!(source["wait"]["next_action"], "none");
        assert_eq!(source["retarget_allowed"], true);
        let choices = result["retarget_options"].as_array().unwrap();
        assert!(choices.iter().any(|choice| choice["tag"] == "en-US"));
        assert!(choices.iter().all(|choice| choice["tag"] != "ko"));
    }

    #[tokio::test]
    async fn multi_source_retarget_is_cas_safe_idempotent_non_destructive_and_unit_bound() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let day = "20260812";
        let stream = "field";
        let key = "120000_60";
        let seg_dir = root.join("chronicle").join(day).join(stream).join(key);
        std::fs::create_dir_all(&seg_dir).unwrap();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config").join("journal.json"),
            json!({"identity": {"language": "te"}}).to_string(),
        )
        .unwrap();

        // Identical audio bytes across two distinct physical mics in the same segment.
        let identical_audio = b"RIFF-identical-bytes-0123456789";
        let mic_a = seg_dir.join("mic_a_audio.wav");
        let mic_b = seg_dir.join("mic_b_audio.wav");
        std::fs::write(&mic_a, identical_audio).unwrap();
        std::fs::write(&mic_b, identical_audio).unwrap();

        // mic_a is already analyzed; mic_b is pending and waiting on Telugu pack.
        let mic_a_jsonl_path = seg_dir.join("mic_a_audio.jsonl");
        let mic_a_jsonl_bytes = format!(
            "{}\n{}\n",
            json!({
                "raw": "mic_a_audio.wav",
                "model": "parakeet-tdt-0.6b-v3",
                "_solstone_processing": {
                    "schema": solstone_core_processing_record::vocab::SCHEMA,
                    "handler": solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
                    "state": solstone_core_processing_record::vocab::STATE_ANALYZED,
                    "input_size": identical_audio.len()
                }
            }),
            json!({"start": "00:00:00", "text": "already transcribed"})
        );
        std::fs::write(&mic_a_jsonl_path, &mic_a_jsonl_bytes).unwrap();

        let digest_b = hash_raw_file(&mic_b).unwrap();
        let unit_b = unit_for_segment_raw(day, stream, key, "mic_b_audio.wav", false).unwrap();
        bind_intent_at_admission(
            root,
            &unit_b,
            "mic_b_audio.wav",
            &digest_b.sha256,
            digest_b.size,
            "te",
            SpeechLanguageOrigin::ExplicitSetting,
        )
        .unwrap();

        let sense_spawns = Arc::new(AtomicUsize::new(0));
        let wakes = Arc::new(Mutex::new(Vec::new()));
        let readiness = Arc::new(FakeReadiness::new(HostPackReadinessState::OfflineRetrying));
        let withdraw_calls = Arc::clone(&readiness.withdraw_calls);

        let app = router_with_speech_deps(
            root.to_path_buf(),
            Clock::fixed(Timestamp::UNIX_EPOCH),
            dummy_shell,
            Arc::new(CountingSenseSpawner(Arc::clone(&sense_spawns))),
            Arc::new(SpeechWebDeps {
                catalog: ReleaseCatalog::with_telugu_local_pilot(PilotAdmission::Enrolled),
                readiness,
                hosted_caps: HostedSpeechCapabilities::production_default(),
                wake_sink: Arc::new(RecordingWakeSink(Arc::clone(&wakes))),
                os: "linux",
                arch: "x86_64",
            }),
        );

        // 1. GET segment returns distinct per-source tokens and playback URLs despite equal bytes.
        let get_resp = app
            .clone()
            .oneshot(
                Request::get(format!("/app/transcripts/api/segment/{day}/{stream}/{key}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(get_resp.status(), StatusCode::OK);
        let seg = read_json(get_resp).await;
        let audio_speech = &seg["audio_speech"];
        assert_eq!(audio_speech["schema_version"], 1);
        let retarget_tags: Vec<&str> = audio_speech["retarget_options"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| o["tag"].as_str().unwrap())
            .collect();
        assert_eq!(
            retarget_tags,
            vec!["en-US", "de", "es-419", "fr", "it", "pt", "te"]
        );
        assert_eq!(audio_speech["default_language"]["tag"], "te");
        assert_eq!(audio_speech["default_language"]["autonym"], "తెలుగు");
        assert_eq!(audio_speech["primary_source_id"], "mic_b_audio.wav");
        let sources = audio_speech["sources"].as_array().unwrap();
        assert_eq!(sources.len(), 2);
        let src_a = sources
            .iter()
            .find(|s| s["source_id"] == "mic_a_audio.wav")
            .unwrap();
        let src_b = sources
            .iter()
            .find(|s| s["source_id"] == "mic_b_audio.wav")
            .unwrap();
        assert_ne!(src_a["unit_id"], src_b["unit_id"]);
        assert_ne!(src_a["cas_revision"], src_b["cas_revision"]);
        assert_eq!(
            src_a["audio_file"],
            "/app/transcripts/api/serve_file/20260812/field/120000_60/mic_a_audio.wav"
        );
        assert_eq!(src_a["state"], "analyzed");
        assert_eq!(src_a["retarget_allowed"], false);
        assert_eq!(src_b["state"], "pending");
        assert_eq!(src_b["retarget_allowed"], true);
        assert_eq!(src_b["wait"]["state"], "offline_retrying");
        assert!(src_b["wait"]["incremental_bytes"].is_null());
        assert!(src_b["wait"]["bytes_total"].is_null());
        let rev_a = src_a["cas_revision"].as_str().unwrap().to_owned();
        let rev_b0 = src_b["cas_revision"].as_str().unwrap().to_owned();

        let post_uri = format!("/app/transcripts/api/segment/{day}/{stream}/{key}/reprocess");

        // 2. Omitting source_id on multi-source segment returns 409 ambiguous_source.
        let ambig = app
            .clone()
            .oneshot(
                Request::post(&post_uri)
                    .body(Body::from(
                        json!({
                            "modality": "audio",
                            "intent": "retarget_pending_language",
                            "language": "en-US",
                            "expected_revision": rev_b0
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ambig.status(), StatusCode::CONFLICT);
        assert_eq!(read_json(ambig).await["reason_code"], "ambiguous_source");

        // 3. Targeting already-analyzed mic_a returns 409 already_analyzed.
        let analyzed_err = app
            .clone()
            .oneshot(
                Request::post(&post_uri)
                    .body(Body::from(
                        json!({
                            "modality": "audio",
                            "intent": "retarget_pending_language",
                            "source_id": "mic_a_audio.wav",
                            "language": "en-US",
                            "expected_revision": rev_a
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(analyzed_err.status(), StatusCode::CONFLICT);
        assert_eq!(
            read_json(analyzed_err).await["reason_code"],
            "already_analyzed"
        );

        // 4. Retargeting pending mic_b -> en-US succeeds, withdraws mic_b's Telugu demand,
        //    emits ONE single-source wake for mic_b only, never spawns SenseSpawner, and leaves
        //    mic_a_audio.jsonl byte-identical.
        let ok1 = app
            .clone()
            .oneshot(
                Request::post(&post_uri)
                    .body(Body::from(
                        json!({
                            "modality": "audio",
                            "intent": "retarget_pending_language",
                            "source_id": "mic_b_audio.wav",
                            "language": "en-US",
                            "expected_revision": rev_b0
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ok1.status(), StatusCode::OK);
        let ok1_body = read_json(ok1).await;
        assert_eq!(ok1_body["status"], "retargeted");
        assert_eq!(ok1_body["idempotent_replay"], false);
        assert_eq!(ok1_body["source_id"], "mic_b_audio.wav");
        assert_eq!(ok1_body["bound_language"]["tag"], "en-US");
        assert_eq!(ok1_body["bound_language"]["origin"], "owner_correction");
        assert_eq!(ok1_body["bound_language"]["correction_revision"], 1);
        let rev_b1 = ok1_body["cas_revision"].as_str().unwrap().to_owned();
        assert_ne!(rev_b1, rev_b0);
        assert_eq!(sense_spawns.load(Ordering::SeqCst), 0);
        assert_eq!(
            std::fs::read_to_string(&mic_a_jsonl_path).unwrap(),
            mic_a_jsonl_bytes
        );
        assert_eq!(withdraw_calls.lock().unwrap().len(), 1);
        let emitted = wakes.lock().unwrap().clone();
        assert_eq!(emitted.len(), 1);
        assert_eq!(emitted[0].files, vec!["mic_b_audio.wav".to_owned()]);
        assert_eq!(emitted[0].stream.as_deref(), Some("field"));

        // 5. Immediate exact duplicate replay returns 200 idempotent_replay:true without another wake.
        let dup = app
            .clone()
            .oneshot(
                Request::post(&post_uri)
                    .body(Body::from(
                        json!({
                            "modality": "audio",
                            "intent": "retarget_pending_language",
                            "source_id": "mic_b_audio.wav",
                            "language": "en-US",
                            "expected_revision": rev_b0
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(dup.status(), StatusCode::OK);
        let dup_body = read_json(dup).await;
        assert_eq!(dup_body["idempotent_replay"], true);
        assert_eq!(dup_body["cas_revision"], rev_b1);
        assert_eq!(wakes.lock().unwrap().len(), 1);

        // 6. Stale competing language request against rev_b0 returns 409 revision_mismatch.
        let stale = app
            .clone()
            .oneshot(
                Request::post(&post_uri)
                    .body(Body::from(
                        json!({
                            "modality": "audio",
                            "intent": "retarget_pending_language",
                            "source_id": "mic_b_audio.wav",
                            "language": "te",
                            "expected_revision": rev_b0
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(stale.status(), StatusCode::CONFLICT);
        assert_eq!(read_json(stale).await["reason_code"], "revision_mismatch");

        // 7. Second edit (rev 1 -> 2 back to te), followed by delayed duplicate of rev 0 -> 409!
        let ok2 = app
            .clone()
            .oneshot(
                Request::post(&post_uri)
                    .body(Body::from(
                        json!({
                            "modality": "audio",
                            "intent": "retarget_pending_language",
                            "source_id": "mic_b_audio.wav",
                            "language": "te",
                            "expected_revision": rev_b1
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ok2.status(), StatusCode::OK);
        assert_eq!(
            read_json(ok2).await["bound_language"]["correction_revision"],
            2
        );

        let delayed_dup = app
            .clone()
            .oneshot(
                Request::post(&post_uri)
                    .body(Body::from(
                        json!({
                            "modality": "audio",
                            "intent": "retarget_pending_language",
                            "source_id": "mic_b_audio.wav",
                            "language": "en-US",
                            "expected_revision": rev_b0
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(delayed_dup.status(), StatusCode::CONFLICT);
        assert_eq!(
            read_json(delayed_dup).await["reason_code"],
            "revision_mismatch"
        );

        // 8. Unknown intent & non-audio modality return 400 invalid_request_value.
        let bad_intent = app
            .clone()
            .oneshot(
                Request::post(&post_uri)
                    .body(Body::from(
                        json!({"modality": "audio", "intent": "unknown_intent"}).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_intent.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            read_json(bad_intent).await["reason_code"],
            "invalid_request_value"
        );

        let bad_mod = app
            .oneshot(
                Request::post(&post_uri)
                    .body(Body::from(
                        json!({
                            "modality": "screen",
                            "intent": "retarget_pending_language",
                            "language": "en-US",
                            "expected_revision": rev_b1
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_mod.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            read_json(bad_mod).await["reason_code"],
            "invalid_request_value"
        );
    }

    #[tokio::test]
    async fn purged_waiting_source_and_colliding_stems_surface_truthfully() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let day = "20260812";
        let stream = "field";
        let key = "130000_60";
        let seg_dir = root.join("chronicle").join(day).join(stream).join(key);
        std::fs::create_dir_all(&seg_dir).unwrap();

        // Bind an intent for a source whose raw audio file is then purged from disk.
        let ghost = seg_dir.join("ghost_audio.wav");
        std::fs::write(&ghost, b"temporary-bytes").unwrap();
        let digest = hash_raw_file(&ghost).unwrap();
        let unit = unit_for_segment_raw(day, stream, key, "ghost_audio.wav", false).unwrap();
        bind_intent_at_admission(
            root,
            &unit,
            "ghost_audio.wav",
            &digest.sha256,
            digest.size,
            "te",
            SpeechLanguageOrigin::ExplicitSetting,
        )
        .unwrap();
        std::fs::remove_file(&ghost).unwrap();

        // Add colliding same-stem files in the same segment.
        std::fs::write(seg_dir.join("dup_audio.wav"), b"wav-bytes").unwrap();
        std::fs::write(seg_dir.join("dup_audio.opus"), b"opus-bytes").unwrap();

        let app = router_with_speech_deps(
            root.to_path_buf(),
            Clock::fixed(Timestamp::UNIX_EPOCH),
            dummy_shell,
            Arc::new(CountingSenseSpawner(Arc::new(AtomicUsize::new(0)))),
            Arc::new(SpeechWebDeps {
                catalog: ReleaseCatalog::with_telugu_local_pilot(PilotAdmission::Enrolled),
                readiness: Arc::new(FakeReadiness::new(HostPackReadinessState::NotInstalledAuto)),
                hosted_caps: HostedSpeechCapabilities::production_default(),
                wake_sink: Arc::new(RecordingWakeSink(Arc::new(Mutex::new(Vec::new())))),
                os: "linux",
                arch: "x86_64",
            }),
        );

        let get_resp = app
            .clone()
            .oneshot(
                Request::get(format!("/app/transcripts/api/segment/{day}/{stream}/{key}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(get_resp.status(), StatusCode::OK);
        let seg = read_json(get_resp).await;
        let sources = seg["audio_speech"]["sources"].as_array().unwrap();

        let ghost_src = sources
            .iter()
            .find(|s| s["source_id"] == "ghost_audio.wav")
            .expect("purged waiting source remains visible in sources[]");
        assert_eq!(ghost_src["original_available"], false);
        assert_eq!(ghost_src["state"], "missing_original");
        assert_eq!(ghost_src["wait"]["state"], "missing_original");
        assert_eq!(ghost_src["retarget_allowed"], false);

        let dup_wav = sources
            .iter()
            .find(|s| s["source_id"] == "dup_audio.wav")
            .expect("colliding wav visible on GET");
        assert_eq!(dup_wav["retarget_allowed"], false);
        let dup_rev = dup_wav["cas_revision"].as_str().unwrap().to_owned();

        let post_uri = format!("/app/transcripts/api/segment/{day}/{stream}/{key}/reprocess");
        let collide_resp = app
            .clone()
            .oneshot(
                Request::post(&post_uri)
                    .body(Body::from(
                        json!({
                            "modality": "audio",
                            "intent": "retarget_pending_language",
                            "source_id": "dup_audio.wav",
                            "language": "en-US",
                            "expected_revision": dup_rev
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(collide_resp.status(), StatusCode::CONFLICT);
        assert_eq!(
            read_json(collide_resp).await["reason_code"],
            "ambiguous_source"
        );

        let purged_resp = app
            .clone()
            .oneshot(
                Request::post(&post_uri)
                    .body(Body::from(
                        json!({
                            "modality": "audio",
                            "intent": "retarget_pending_language",
                            "source_id": "ghost_audio.wav",
                            "language": "en-US",
                            "expected_revision": "v1:deadbeef:0:0000"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(purged_resp.status(), StatusCode::CONFLICT);
        assert_eq!(
            read_json(purged_resp).await["reason_code"],
            "raw_media_not_available"
        );

        // Non-audio files present in the segment must also be rejected with zero intent created.
        std::fs::write(seg_dir.join("notes.txt"), b"not an audio recording").unwrap();
        let non_audio_resp = app
            .oneshot(
                Request::post(&post_uri)
                    .body(Body::from(
                        json!({
                            "modality": "audio",
                            "intent": "retarget_pending_language",
                            "source_id": "notes.txt",
                            "language": "en-US",
                            "expected_revision": "v1:deadbeef:0:0000"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(non_audio_resp.status(), StatusCode::CONFLICT);
        assert_eq!(
            read_json(non_audio_resp).await["reason_code"],
            "raw_media_not_available"
        );
        assert!(
            !solstone_core_system::speech_routing::list_intents(root)
                .0
                .iter()
                .any(|rec| rec.raw_name == "notes.txt")
        );
    }

    #[tokio::test]
    async fn retained_import_original_exposes_playable_audio_file_without_segment_raw() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            json!({
                "identity": {"language": "en-US"},
                "transcribe": {"language": "hi", "pilots": ["hi"]}
            })
            .to_string(),
        )
        .unwrap();

        let day = "20261209";
        let stream = "import.audio";
        let key = "120000_49";
        let seg_dir = root.join("chronicle").join(day).join(stream).join(key);
        std::fs::create_dir_all(&seg_dir).unwrap();
        // Segment-local imported_audio.wav has been released after analysis; playback resolves
        // through the retained import original reference just like segment.rs and serve_file.rs.
        let header = json!({
            "raw": "imported_audio.wav",
            "backend": "additional-local:indic-600m-ext2-r1-hi",
            "_solstone_processing": {
                "schema": "solstone.processing.v1",
                "state": "analyzed",
                "handler": "transcribe"
            },
            "speech_provenance": {
                "spoken_tag": "hi",
                "timing_precision": "token_starts",
                "profile_id": "indic-600m-ext2-r1-hi"
            }
        });
        std::fs::write(
            seg_dir.join("imported_audio.jsonl"),
            format!("{header}\n{{\"start\":\"12:00:00\",\"text\":\"कोयल\"}}\n"),
        )
        .unwrap();
        std::fs::write(
            seg_dir.join("imported_audio.original-audio.json"),
            json!({
                "import_id": "20261209_120000",
                "relative": "clip.wav",
                "offset_ms": 0
            })
            .to_string(),
        )
        .unwrap();
        let retained_dir = root.join("imports/20261209_120000/originals");
        std::fs::create_dir_all(&retained_dir).unwrap();
        let retained_file = retained_dir.join("clip.wav");
        std::fs::write(&retained_file, b"RIFFfakewav").unwrap();

        let speech = Arc::new(SpeechWebDeps {
            catalog: ReleaseCatalog::default(),
            readiness: Arc::new(FakeReadiness::new(HostPackReadinessState::Ready)),
            hosted_caps: HostedSpeechCapabilities::production_default(),
            wake_sink: Arc::new(RecordingWakeSink(Arc::new(Mutex::new(Vec::new())))),
            os: "linux",
            arch: "x86_64",
        });
        let app = router_with_speech_deps(
            root.to_path_buf(),
            Clock::fixed(Timestamp::UNIX_EPOCH),
            dummy_shell,
            Arc::new(CountingSenseSpawner(Arc::new(AtomicUsize::new(0)))),
            Arc::clone(&speech),
        );

        let expected_url =
            "/app/transcripts/api/serve_file/20261209/import.audio/120000_49/imported_audio.wav";
        let resp = app
            .clone()
            .oneshot(
                Request::get(format!("/app/transcripts/api/segment/{day}/{stream}/{key}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let seg = read_json(resp).await;
        assert_eq!(seg["audio_file"], expected_url);
        let sources = seg["audio_speech"]["sources"].as_array().unwrap();
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0]["source_id"], "imported_audio.wav");
        assert_eq!(sources[0]["state"], "analyzed");
        assert_eq!(sources[0]["original_available"], true);
        assert_eq!(sources[0]["in_trash"], false);
        assert_eq!(sources[0]["audio_file"], expected_url);
        assert_eq!(sources[0]["retarget_allowed"], false);
        assert!(sources[0]["cas_revision"].is_null());

        // The projected audio_file URL is directly playable through serve_file.
        let play_resp = app
            .clone()
            .oneshot(Request::get(expected_url).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(play_resp.status(), StatusCode::OK);

        // Removing the retained original reverts cleanly to original_available:false / audio_file:null.
        std::fs::remove_file(&retained_file).unwrap();
        let resp_missing = app
            .oneshot(
                Request::get(format!("/app/transcripts/api/segment/{day}/{stream}/{key}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp_missing.status(), StatusCode::OK);
        let seg_missing = read_json(resp_missing).await;
        let m_sources = seg_missing["audio_speech"]["sources"].as_array().unwrap();
        assert_eq!(m_sources[0]["state"], "analyzed");
        assert_eq!(m_sources[0]["original_available"], false);
        assert!(m_sources[0]["audio_file"].is_null());
    }
}
