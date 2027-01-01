// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::context::{DispatchFailure, ThinkContext};
use crate::dispatch::{
    DrainOutcome, ModeResult, PendingUse, dispatch_direct, drain_with_deadline_observed,
    drain_with_failure_policy, merge_mode_result, runtime, use_log_blocking,
    use_log_failure_detail,
};
use crate::helpers;
use crate::run_log::RunLogWriter;
use jiff::Timestamp;
use serde_json::{Map, Value};
use solstone_core_facets::{
    ActivityRecordStoreError, AppendOutcome, DeclaredFacetInventory, PendingPhotoFacetSync,
    append_activity_record_checked, append_activity_record_checked_deferring_photo_sync,
    get_activity_record, observe_declared_facet_inventory,
};
use solstone_core_format::content::strava_body::STRAVA_STREAM;
use solstone_core_journal_io::{
    AtomicWriteOptions, DEFAULT_STREAM, FileLock, LockOptions, PathOrDay, atomic_replace,
    hold_lock, iter_segments,
};
use solstone_core_system::activity_state::{
    ActivityStateMachine, SHARED_ACTIVITY_STATE, activity_state_path,
};
use solstone_core_system_health::{
    FilesystemHealthLogSource, SEGMENT_FLOOR_TALENTS, SEGMENT_NONGATING_TALENTS,
    SEGMENT_RETRY_TRACKED_NONGATING_TALENTS, detect_segment_change, find_segment_dir,
    is_floor_talent_capped, lookup_segment_progress, newest_segment_input_ms,
    read_segment_data_state, read_segment_progress, resolve_predecessor, segment_fully_sensed,
    segment_thinking_is_current,
};
use solstone_core_talent_config::{TalentConfig, TalentFilter, get_output_path};

/// Port of `thinking.py:1382-2052`, with activity-state replay performed by
/// [`replay_activity_state`] after the segment's Sense projection is durable.
#[allow(
    clippy::too_many_arguments,
    reason = "The reference keeps segment mode, timeout, live, and skip controls distinct at this boundary."
)]
pub(crate) fn run(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    segment: &str,
    refresh: bool,
    stream: Option<&str>,
    max_concurrency: i64,
    timeout: Option<Duration>,
    live: bool,
    skip_talents: &[String],
) -> Result<ModeResult, String> {
    let current = if live {
        CurrentSegment::Skip
    } else {
        CurrentSegment::Rethink
    };
    run_with(
        context,
        log,
        segment,
        refresh,
        stream,
        max_concurrency,
        timeout,
        live,
        skip_talents,
        current,
    )
}

/// What a run does with a segment whose thinking already covers its input.
///
/// Live thinking and the day's segment repair select segments independently,
/// so after a late delivery each would otherwise think again what the other
/// has just thought.  The two schedulers skip; an explicit request re-thinks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CurrentSegment {
    Rethink,
    Skip,
}

/// How long a run waits for another run to finish thinking the same segment.
///
/// Longer than one segment's thinking deadline, so a waiter normally sees the
/// other run's finished work.
const SEGMENT_TURN_WAIT: Duration = Duration::from_secs(15 * 60);

/// Think one segment, then publish its saved outputs once its thinking covers
/// its input. Every way a segment is thought ends here, so a thought segment
/// is ready for its day's daily work without a separate repair.
#[allow(
    clippy::too_many_arguments,
    reason = "The reference keeps segment mode, timeout, live, and skip controls distinct at this boundary."
)]
pub(crate) fn run_with(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    segment: &str,
    refresh: bool,
    stream: Option<&str>,
    max_concurrency: i64,
    timeout: Option<Duration>,
    live: bool,
    skip_talents: &[String],
    current: CurrentSegment,
) -> Result<ModeResult, String> {
    // Whoever asks, a segment that is only a list of connections, transactions
    // or home records has nothing to think about.
    if resolve_segment_dir(
        context.locale(),
        &context.journal,
        &context.day,
        segment,
        stream,
    )?
    .is_some_and(|dir| solstone_core_segment::is_deterministic_dir(&dir))
    {
        return Ok(ModeResult::default());
    }
    let mut result = think(
        context,
        log,
        segment,
        refresh,
        stream,
        max_concurrency,
        timeout,
        live,
        skip_talents,
        current,
    )?;
    publish_if_thought(context, segment, stream, &mut result);
    Ok(result)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn retry_unmanaged_photo_observation_with(
    context: &ThinkContext,
    segment: &str,
    stream: Option<&str>,
    segment_dir: &std::path::Path,
    current: CurrentSegment,
    refresh: bool,
    wire: &dyn solstone_core_import_sources::image::WireClient,
    detector: &dyn solstone_core_import_sources::photo_faces::PhotoFaceDetector,
) -> Result<(), String> {
    use solstone_core_import_sources::image::{
        ImageImportError, retry_photo_observation_checked, settle_damaged_photo_observation,
    };
    use solstone_core_segment::photo_observation::{
        MAX_PHOTO_OBSERVATION_RETRIES, PhotoObservationResolution, PhotoObservationState,
        has_retryable_pixel_file, library_photo_has_outcome, library_photo_is_pending,
        photo_observation_needs_retry_at, read_photo_observation, resolve_photo_observation,
    };

    let Some(stream_name) = stream else {
        return Ok(());
    };
    if stream_name == solstone_core_segment::PHOTOS_SOURCE
        || library_photo_has_outcome(segment_dir)
        || library_photo_is_pending(segment_dir)
        || !segment_dir
            .join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME)
            .is_file()
    {
        return Ok(());
    }
    let Some(obs) = read_photo_observation(segment_dir) else {
        return Ok(());
    };
    if !obs.state.is_retryable() {
        return Ok(());
    }
    let exhausted = matches!(
        obs.state,
        PhotoObservationState::Pending | PhotoObservationState::TransientFailure
    ) && obs.retry_count >= MAX_PHOTO_OBSERVATION_RETRIES;
    if current == CurrentSegment::Skip
        && !refresh
        && (!photo_observation_needs_retry_at(&obs, Timestamp::now().as_second())
            || (!exhausted && !has_retryable_pixel_file(segment_dir, &obs)))
    {
        return Ok(());
    }
    if (context.cancel_checkpoint)() {
        return Err("thinking cancelled".into());
    }
    let outcome = retry_photo_observation_checked(
        &context.journal,
        &context.day,
        stream_name,
        segment,
        wire,
        detector,
        false,
        context.cancel_checkpoint.as_ref(),
    );
    if (context.cancel_checkpoint)() {
        return Err("thinking cancelled".into());
    }
    match outcome {
        Ok(Some(_)) => {}
        Ok(None) => {
            if matches!(
                resolve_photo_observation(&context.journal, &obs.reference()),
                PhotoObservationResolution::Replaced
            ) && let Err(error) = settle_damaged_photo_observation(
                &context.journal,
                &context.day,
                stream_name,
                segment,
                obs.observation_revision,
                &obs.source,
                "source image replaced",
                context.cancel_checkpoint.as_ref(),
            ) {
                log::warn!(
                    "unmanaged photo replaced settlement failed: day={} stream={} segment={} error={error}",
                    context.day,
                    stream_name,
                    segment
                );
            }
        }
        Err(ImageImportError::UndecodableSource { detail, .. }) => {
            let reason = format!("undecodable source image: {detail}");
            if let Err(error) = settle_damaged_photo_observation(
                &context.journal,
                &context.day,
                stream_name,
                segment,
                obs.observation_revision,
                &obs.source,
                &reason,
                context.cancel_checkpoint.as_ref(),
            ) {
                log::warn!(
                    "unmanaged photo undecodable settlement failed: day={} stream={} segment={} error={error}",
                    context.day,
                    stream_name,
                    segment
                );
            }
        }
        Err(error) => {
            log::warn!(
                "unmanaged photo observation retry failed: day={} stream={} segment={} error={error}",
                context.day,
                stream_name,
                segment
            );
        }
    }
    if (context.cancel_checkpoint)() {
        return Err("thinking cancelled".into());
    }
    Ok(())
}

/// After a run that succeeded, publish the segment's saved outputs if its
/// thinking now covers its input. A failed publication is the run's failure;
/// the segment stays owed and nothing is thought again to retry it.
pub(crate) fn publish_if_thought(
    context: &ThinkContext,
    segment: &str,
    stream: Option<&str>,
    result: &mut ModeResult,
) {
    if result.failed != 0 || result.timed_out {
        return;
    }
    let published = (|| {
        let Some(segment_dir) = resolve_segment_dir(
            context.locale(),
            &context.journal,
            &context.day,
            segment,
            stream,
        )?
        else {
            return Ok(());
        };
        let stream = stream.or_else(|| named_stream(&segment_dir, &context.day));
        // A Strava tile's earlier thinking is never published again.
        if stream == Some(STRAVA_STREAM)
            || !thinking_is_current(context, segment, stream, &segment_dir)
        {
            return Ok(());
        }
        publish_saved_outputs(context, &segment_dir)
    })();
    if let Err(error) = published {
        crate::dispatch::record_followup_failure(result, "publication", &error);
    }
}

/// Index a thought segment's saved outputs and record that they are
/// published. No model is called and no output is rewritten.
pub(crate) fn publish_saved_outputs(
    context: &ThinkContext,
    segment_dir: &std::path::Path,
) -> Result<(), String> {
    if (context.cancel_checkpoint)() {
        return Err("cancelled before publication".into());
    }
    // A deleted segment publishes nothing.
    if is_deleted_segment(segment_dir) {
        return Ok(());
    }
    // Taken so a run thinking this segment does not change it underneath.
    let _turn = segment_turn(context, segment_dir);
    let before = newest_segment_input_ms(segment_dir).map_err(|error| error.to_string())?;
    if solstone_core_system::segment_publication::is_current(&context.journal, segment_dir, before)?
    {
        return Ok(());
    }
    if (context.cancel_checkpoint)() {
        return Err("cancelled before publication".into());
    }
    solstone_core_system::segment_publication::publish_checked(
        &context.journal,
        segment_dir,
        before,
        |journal, path| context.index.enqueue_path(journal, path),
        &|| context.checkpoint(),
    )?;
    if before != newest_segment_input_ms(segment_dir).map_err(|error| error.to_string())? {
        return Err("segment input changed during publication".into());
    }
    Ok(())
}

#[allow(
    clippy::too_many_arguments,
    reason = "The reference keeps segment mode, timeout, live, and skip controls distinct at this boundary."
)]
fn think(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    segment: &str,
    refresh: bool,
    stream: Option<&str>,
    max_concurrency: i64,
    timeout: Option<Duration>,
    live: bool,
    skip_talents: &[String],
    current: CurrentSegment,
) -> Result<ModeResult, String> {
    let configs = solstone_core_talent_config::load_talent_configs_in(
        context.locale(),
        &context.talent_root,
        &context.apps_root,
        None,
        TalentFilter {
            r#type: None,
            schedule: Some("segment"),
            include_disabled: false,
        },
    )?;
    if configs.is_empty() {
        return Ok(ModeResult::default());
    }
    let by_name = configs
        .into_iter()
        .map(|config| (config.key.clone(), config))
        .collect::<BTreeMap<_, _>>();
    let Some(sense) = by_name.get("sense") else {
        log_skip(log, context, "sense", segment, "no_config", stream);
        return Ok(ModeResult {
            failed: 1,
            failed_names: vec!["sense (not_configured)".to_owned().into()],
            ..ModeResult::default()
        });
    };
    let Some(segment_dir) = resolve_segment_dir(
        context.locale(),
        &context.journal,
        &context.day,
        segment,
        stream,
    )?
    else {
        return Ok(ModeResult {
            failed: 1,
            failed_names: vec!["sense (missing_segment)".to_owned().into()],
            ..ModeResult::default()
        });
    };
    // A segment the owner deleted keeps only its tombstone. Nothing is thought
    // about it, and nothing, not even this run's turn, is written for it.
    if is_deleted_segment(&segment_dir) {
        log_skip(log, context, "*", segment, "deleted", stream);
        return Ok(ModeResult::default());
    }
    if segment_dir.join("glow.json").try_exists().unwrap_or(true)
        && solstone_core_segment::glow::load(&segment_dir).is_none()
    {
        log_skip(log, context, "*", segment, "unpublished_glow", stream);
        return Ok(ModeResult::default());
    }
    let stream = stream.or_else(|| named_stream(&segment_dir, &context.day));
    // Held to the end of the run, so a second run on this segment starts from
    // this one's finished work rather than beside it.
    let _turn = segment_turn(context, &segment_dir);
    if stream == Some(STRAVA_STREAM) {
        return end_body_data_sense(context, log, segment, stream);
    }
    let state = read_segment_data_state(
        &context.journal,
        &context.day,
        segment,
        stream,
        Timestamp::now(),
    );
    // A pending or rejected still contributes nothing to Think. Independent
    // recordings at this coordinate keep their own health and lifecycle.
    if solstone_core_segment::photo_observation::private_library_photo_segment(&segment_dir)
        && state.0.keys().all(|kind| kind == "image")
    {
        return Ok(ModeResult::default());
    }
    if !segment_fully_sensed(&state) {
        // A retryable failure is still owed media analysis, not empty input.
        log_skip(log, context, "sense", segment, "raw_media_pending", stream);
        return Ok(ModeResult::default());
    }
    // A live-only talent never runs from the day's repair, so the live run
    // that would be its one chance is never skipped.
    let live_only_talent = live
        && by_name
            .values()
            .any(|config| config.metadata.get("new_only").is_some_and(python_truthy));
    // Retry due unmanaged photo observations (non-`photos` streams; shared
    // Sense owns `photos`) before checking `already_thought`, so recovering a
    // transcript makes `thinking_is_current` false in the same pass.
    retry_unmanaged_photo_observation_with(
        context,
        segment,
        stream,
        &segment_dir,
        current,
        refresh,
        &solstone_core_import_sources::image::SystemWireClient,
        &solstone_core_import_sources::photo_faces::SystemPhotoFaceDetector,
    )?;
    if current == CurrentSegment::Skip
        && !refresh
        && !live_only_talent
        && thinking_is_current(context, segment, stream, &segment_dir)
    {
        log_skip(log, context, "*", segment, "already_thought", stream);
        return Ok(ModeResult::default());
    }
    let load = sense
        .metadata
        .get("load")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    // Source-derived, not measured: thinking.py:1507-1534 starts the Sense
    // lifecycle before the no-input gate so its terminal result remains visible.
    let _ = helpers::emit(
        &context.journal,
        context.now_ms,
        "started",
        segment_event(
            context,
            segment,
            stream,
            Map::from_iter([
                ("count".to_owned(), Value::from(1)),
                ("groups".to_owned(), Value::from(1)),
            ]),
        ),
    );
    // A routing retry rereads declarations against retained source, without another model call.
    let pending = solstone_core_system_health::read_pending_facet_routing(
        &FilesystemHealthLogSource::new(&context.journal),
        &context.day,
    )
    .map_err(|error| error.render(context.locale()))?;
    if pending.malformed_line_count != 0 {
        return Err(solstone_core_cli_copy::render_for(
            context.locale(),
            "journal.cli.think.routing.log.malformed",
            &[],
        ));
    }
    let key = solstone_core_system_health::SegmentIdentity {
        stream: stream.map(str::to_owned),
        segment: segment.to_owned(),
    };
    let routing_pending = if let Some(fingerprint) =
        pending.value.get(&key).and_then(Option::as_deref)
    {
        solstone_core_system::catchup::read_raw_input_fingerprint(&context.journal, &context.day)
            .map_err(|error| error.to_string())?
            == fingerprint
    } else {
        false
    };
    if routing_pending && !refresh {
        let raw = std::fs::read(segment_dir.join("talents/sense.json"))
            .map_err(|error| error.to_string())?;
        let retained: Value = serde_json::from_slice(&raw).map_err(|error| error.to_string())?;
        let sense = retained
            .as_object()
            .filter(|_| valid_activity_sense(&retained))
            .ok_or_else(|| {
                solstone_core_cli_copy::render_for(
                    context.locale(),
                    "journal.cli.think.routing.source.invalid",
                    &[],
                )
            })?;
        write_sense_and_change(context, log, segment, stream, &segment_dir, sense)?;
        return Ok(ModeResult::default());
    }
    // The transaction talent has typed input, even for a single short
    // merchant. It never feeds raw rows through the transcript renderer.
    let transaction = state.0.contains_key("transaction");
    if !transaction
        && solstone_core_talent_runtime::check_segment_has_no_input(
            &context.journal,
            &context.day,
            segment,
            stream,
            &load,
            Timestamp::now(),
        )
    {
        // Source-derived, not measured: thinking.py:1536-1584 writes a
        // schema-valid idle artifact and change record before terminalizing.
        let sense_json = empty_input_sense_output();
        let change =
            write_sense_and_change(context, log, segment, stream, &segment_dir, &sense_json)?;
        log_sense(log, context, segment, "idle", stream);
        log_change(
            log,
            context,
            segment,
            change["change_class"].as_str().unwrap_or("idle"),
            stream,
        );
        let _ = helpers::emit(
            &context.journal,
            context.now_ms,
            "completed",
            segment_event(
                context,
                segment,
                stream,
                Map::from_iter([
                    ("success".to_owned(), Value::from(0)),
                    ("failed".to_owned(), Value::from(0)),
                    ("density".to_owned(), Value::String("idle".to_owned())),
                ]),
            ),
        );
        log_skip(log, context, "*", segment, "density_idle", stream);
        complete(log, context, segment, stream, ModeResult::default());
        return Ok(ModeResult::default());
    }
    if !refresh && held_aside(context, &segment_dir, segment, stream, "sense")? {
        log_skip(log, context, "sense", segment, "set_aside", stream);
        return Ok(ModeResult::default());
    }
    // A silent segment whose screens describe carried over unchanged continues
    // its predecessor's Sense: asking the model again re-reads the same screen.
    if !transaction
        && !refresh
        && let Some(continued) = sense_continuation(context, segment, stream, &segment_dir)
    {
        let change = save_sense_and_change(
            context,
            log,
            segment,
            stream,
            &segment_dir,
            &continued,
            EarlierLists::Keep,
        )?;
        log_sense(
            log,
            context,
            segment,
            continued
                .get("density")
                .and_then(Value::as_str)
                .unwrap_or_default(),
            stream,
        );
        let change_class = change
            .get("change_class")
            .and_then(Value::as_str)
            .unwrap_or_default();
        log_change(log, context, segment, change_class, stream);
        if change_class == "redundant" {
            remove_ended_lists(
                context,
                log,
                segment,
                stream,
                &segment_dir,
                &continued,
                false,
            )?;
            log_skip(log, context, "sense", segment, "continuation", stream);
            log_skip(log, context, "*", segment, "change_redundant", stream);
            let result = ModeResult::default();
            complete(log, context, segment, stream, result.clone());
            return Ok(result);
        }
        // Something changed between the check and the write, so Sense runs.
    }
    let transaction_revision = transaction
        .then(|| {
            solstone_core_system::catchup::read_segment_input_fingerprint(
                &context.journal,
                &context.day,
                &segment_dir,
            )
            .map_err(|error| error.to_string())
        })
        .transpose()?;
    let runtime = runtime()?;
    let sense_use = match dispatch_agent(
        context,
        &runtime,
        sense,
        segment,
        refresh,
        stream,
        live,
        skip_talents,
        log,
    ) {
        // The reference continues to the persisted Sense artifact when a
        // dispatch was intentionally skipped (`thinking.py:1644-1708`).
        Ok(AgentDispatch::Skipped) => None,
        Ok(AgentDispatch::Pending(item)) => Some(item),
        Err(DispatchFailure::NotClaimed { use_id }) => {
            log_request_lost(log, context, "sense", segment, stream, &use_id);
            let result = ModeResult {
                failed: 1,
                failed_names: vec!["sense (request_lost)".to_owned().into()],
                ..ModeResult::default()
            };
            complete(log, context, segment, stream, result.clone());
            return Ok(result);
        }
        Err(DispatchFailure::Unavailable) => {
            log_skip(log, context, "sense", segment, "send_failed", stream);
            let result = ModeResult {
                failed: 1,
                failed_names: vec!["sense (send)".to_owned().into()],
                ..ModeResult::default()
            };
            complete(log, context, segment, stream, result.clone());
            return Ok(result);
        }
    };
    if let Some(sense_use) = sense_use.as_ref() {
        // Source-derived, not measured: thinking.py:1648-1675 records the
        // per-talent dispatch lifecycle before draining the Sense use.
        log_dispatch(log, context, segment, stream, sense_use);
    }
    // The saved result of a run that asked nothing may be one that was only
    // carried over, so it ends no earlier list.
    let earlier = if sense_use.is_some() {
        EarlierLists::End
    } else {
        EarlierLists::Keep
    };
    let mut sense_observed = Vec::new();
    let mut result = sense_use.map_or_else(ModeResult::default, |sense_use| {
        drain_with_deadline_observed(
            context,
            &runtime,
            vec![sense_use],
            timeout,
            &mut |item, outcome| {
                log_use_terminal(log, context, segment, stream, item, outcome.clone());
                sense_observed.push((item.use_id.clone(), outcome));
            },
        )
    });
    if result.failed != 0
        && let Some((use_id, outcome)) = sense_observed.first()
        && is_retryable_capacity_exhausted(&context.journal, use_id, outcome)
        && let Ok(AgentDispatch::Pending(retry_use)) = dispatch_agent(
            context,
            &runtime,
            sense,
            segment,
            refresh,
            stream,
            live,
            skip_talents,
            log,
        )
    {
        log_dispatch(log, context, segment, stream, &retry_use);
        let retry_result = drain_with_deadline_observed(
            context,
            &runtime,
            vec![retry_use],
            timeout,
            &mut |r_item, r_outcome| {
                log_use_terminal(log, context, segment, stream, r_item, r_outcome);
            },
        );
        result.timed_out |= retry_result.timed_out;
        if retry_result.failed == 0 && retry_result.success != 0 && !retry_result.timed_out {
            let prefix = "sense (";
            if let Some(pos) = result
                .failed_names
                .iter()
                .position(|n| n.source.starts_with(prefix) || n.source == "sense")
            {
                result.failed_names.remove(pos);
                result.failed = result.failed.saturating_sub(1);
            }
            result.success += retry_result.success;
            result.success_names.extend(retry_result.success_names);
        }
    }
    if result.failed != 0 {
        if let Some(before) = &transaction_revision
            && segment_dir.is_dir()
            && !is_deleted_segment(&segment_dir)
        {
            let claims = solstone_core_segment::output_attempt::OutputClaims::acquire(
                [segment_dir.join("transaction_rows.jsonl")],
                LockOptions::default(),
            )
            .map_err(|e| e.to_string())?;
            let _commit = claims.commit(&segment_dir).map_err(|e| e.to_string())?;
            if *before
                == solstone_core_system::catchup::read_segment_input_fingerprint(
                    &context.journal,
                    &context.day,
                    &segment_dir,
                )
                .map_err(|e| e.to_string())?
            {
                std::fs::create_dir_all(segment_dir.join("talents")).map_err(|e| e.to_string())?;
                replace_json_checked(
                    context,
                    &segment_dir.join("talents/transaction_failed"),
                    &Value::Bool(true),
                )?;
            }
        }
        result.provider_blocked = sense_observed.iter().any(|(use_id, outcome)| {
            matches!(outcome, DrainOutcome::Fail { .. })
                && use_log_blocking(&context.journal, use_id)
        });
        complete(log, context, segment, stream, result.clone());
        return Ok(result);
    }

    let sense_path = get_output_path(
        &context.day_dir,
        "sense",
        Some(segment),
        Some("json"),
        None,
        stream,
    );
    let sense_bytes = match std::fs::read(&sense_path) {
        Ok(bytes) => bytes,
        Err(_) => {
            let result = failed("sense (output_parse)");
            complete(log, context, segment, stream, result.clone());
            return Ok(result);
        }
    };
    let sense_json: Value = match serde_json::from_slice(&sense_bytes).ok() {
        Some(value) => value,
        None => {
            let result = failed("sense (output_parse)");
            complete(log, context, segment, stream, result.clone());
            return Ok(result);
        }
    };
    let Some(sense_object) = sense_json.as_object() else {
        let result = failed("sense (output_invalid)");
        complete(log, context, segment, stream, result.clone());
        return Ok(result);
    };
    if !sense_object.contains_key("density") || !sense_object.contains_key("content_type") {
        let result = failed("sense (output_invalid)");
        complete(log, context, segment, stream, result.clone());
        return Ok(result);
    }
    let Some(density) = sense_object.get("density").and_then(Value::as_str) else {
        return Ok(failed("sense (output_invalid)"));
    };
    let change = save_sense_and_change(
        context,
        log,
        segment,
        stream,
        &segment_dir,
        sense_object,
        earlier,
    )?;
    log_sense(log, context, segment, density, stream);
    let change_class = change
        .get("change_class")
        .and_then(Value::as_str)
        .unwrap_or_default();
    log_change(log, context, segment, change_class, stream);
    if !transaction && change_class == "redundant" && !refresh {
        log_skip(log, context, "*", segment, "change_redundant", stream);
        complete(log, context, segment, stream, result.clone());
        return Ok(result);
    }
    let mut total = result;
    let mut agents = if transaction {
        // Inline entity detection consumes the grounded Sense projection.
        // Screen, document and speech talents have no evidence here.
        for name in SEGMENT_FLOOR_TALENTS {
            log_skip(log, context, name, segment, "not_applicable", stream);
        }
        by_name.get("entities:detection").into_iter().collect()
    } else if density == "idle" && !refresh {
        // An idle segment keeps its Sense projection and activity-state update
        // but dispatches no further talents.
        log_skip(log, context, "*", segment, "density_idle", stream);
        Vec::new()
    } else {
        select_agents(
            context,
            log,
            &by_name,
            sense_object,
            &segment_dir,
            segment,
            stream,
            refresh,
        )?
    };
    let mut pending = Vec::new();
    for config in agents.drain(..) {
        // A talent that loads another talent's output waits for it to finish.
        if pending
            .iter()
            .any(|item: &PendingUse| loads_talent_output(config, &item.name))
        {
            drain_selected(
                context,
                &runtime,
                &mut pending,
                timeout,
                &mut total,
                &by_name,
                segment,
                refresh,
                stream,
                live,
                skip_talents,
                log,
            );
        }
        match dispatch_agent(
            context,
            &runtime,
            config,
            segment,
            refresh,
            stream,
            live,
            skip_talents,
            log,
        ) {
            Ok(AgentDispatch::Skipped) => {}
            Ok(AgentDispatch::Pending(item)) => {
                // Source-derived, not measured: thinking.py:1943-1956 logs
                // every accepted selected-agent dispatch before batch draining.
                log_dispatch(log, context, segment, stream, &item);
                pending.push(item);
            }
            Err(DispatchFailure::Unavailable) => {
                log_skip(log, context, &config.key, segment, "send_failed", stream);
                observe_nongating_hold(
                    context,
                    Some(&segment_dir),
                    segment,
                    stream,
                    &config.key,
                    "send_failed",
                );
                if !SEGMENT_NONGATING_TALENTS.contains(&config.key.as_str()) {
                    total.failed += 1;
                    total
                        .failed_names
                        .push(format!("{} (send)", config.key).into());
                } else {
                    total.nonblocking_failed_names.push(config.key.clone());
                }
            }
            Err(DispatchFailure::NotClaimed { use_id }) => {
                // Source-derived, not measured: thinking.py:1951-1960 treats
                // a selected talent's unclaimed request separately from send failure.
                log_request_lost(log, context, &config.key, segment, stream, &use_id);
                observe_nongating_hold(
                    context,
                    Some(&segment_dir),
                    segment,
                    stream,
                    &config.key,
                    "request_lost",
                );
                if !SEGMENT_NONGATING_TALENTS.contains(&config.key.as_str()) {
                    total.failed += 1;
                    total
                        .failed_names
                        .push(format!("{} (request_lost)", config.key).into());
                } else {
                    total.nonblocking_failed_names.push(config.key.clone());
                }
            }
        }
        if max_concurrency != 0 && pending.len() as i64 >= max_concurrency {
            drain_selected(
                context,
                &runtime,
                &mut pending,
                timeout,
                &mut total,
                &by_name,
                segment,
                refresh,
                stream,
                live,
                skip_talents,
                log,
            );
        }
    }
    // Source-derived, not measured: thinking.py:1994-2010 drains the final
    // partial selection batch; zero means one unlimited final batch.
    drain_selected(
        context,
        &runtime,
        &mut pending,
        timeout,
        &mut total,
        &by_name,
        segment,
        refresh,
        stream,
        live,
        skip_talents,
        log,
    );

    complete(log, context, segment, stream, total.clone());
    Ok(total)
}

/// Whether the owner deleted this segment: its directory keeps only its
/// tombstone, whatever else a late writer left beside it.
fn is_deleted_segment(segment_dir: &std::path::Path) -> bool {
    std::fs::symlink_metadata(segment_dir.join("tombstone.json")).is_ok()
}

/// Take this segment's thinking turn, shared by every process on this journal.
///
/// A turn that cannot be taken, whether it times out or its lock file cannot
/// be made, is not fatal: the run goes ahead unserialized, as every run did
/// before turns existed.
///
/// The turn is named from the segment directory found on disk, never from
/// caller input.
fn segment_turn(context: &ThinkContext, segment_dir: &std::path::Path) -> Option<FileLock> {
    let segment = segment_dir.file_name()?.to_str()?;
    let path = context
        .day_dir
        .join("health")
        .join("segment-think")
        .join(named_stream(segment_dir, &context.day).unwrap_or("_"))
        .join(segment);
    match hold_lock(
        &path,
        LockOptions {
            timeout: SEGMENT_TURN_WAIT,
            ..LockOptions::default()
        },
    ) {
        Ok(turn) => Some(turn),
        Err(error) => {
            log::warn!(
                "{}",
                solstone_core_cli_copy::display_for(
                    context.locale(),
                    "journal.cli.think.log.segment.turn",
                    [
                        ("day", &context.day),
                        ("segment", &segment),
                        (
                            "error",
                            &solstone_core_journal_io::cli_diagnostics::lock_detail(
                                context.locale(),
                                &error
                            )
                        )
                    ]
                )
            );
            None
        }
    }
}

/// Whether this segment's recorded thinking already covers its current input.
///
/// Anything unreadable answers no, so the segment is thought again.
fn thinking_is_current(
    context: &ThinkContext,
    segment: &str,
    stream: Option<&str>,
    segment_dir: &std::path::Path,
) -> bool {
    if segment_dir.join("transaction_rows.jsonl").is_file()
        && !segment_dir.join("transaction_summary.md").is_file()
    {
        return false;
    }
    let Ok(newest_input_ms) = newest_segment_input_ms(segment_dir) else {
        return false;
    };
    let Ok(progress) = read_segment_progress(
        &FilesystemHealthLogSource::new(&context.journal),
        &context.day,
    ) else {
        return false;
    };
    segment_thinking_is_current(
        lookup_segment_progress(&progress.value, stream.unwrap_or_default(), segment),
        newest_input_ms,
    )
}

#[allow(clippy::too_many_arguments)]
/// A held or transiently retrying talent reuses the verified Sense output. No
/// Sense rerun, activity replay, successful sibling or whole-day work is hidden
/// here. A held Sense is the segment's first step, so retrying it thinks the
/// segment again.
pub(crate) fn retry_talent(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    unit: &solstone_core_system::work_retry::Unit,
) -> Result<ModeResult, crate::dispatch::RunFailure> {
    let solstone_core_system::work_retry::Unit::Segment {
        segment,
        stream,
        talent,
        ..
    } = unit
    else {
        return Err("retry unit is not a segment talent".into());
    };
    let segment = segment.as_str();
    let stream = stream.as_str();
    let talent = talent.as_str();
    let is_tracked_nongating = SEGMENT_RETRY_TRACKED_NONGATING_TALENTS.contains(&talent);
    let is_automatic_transient = context.retry.is_none() && is_tracked_nongating;
    // A Strava tile is body data that no talent reads, and a segment that is
    // only a list or other deterministic record is never thought about. Work
    // held on one from before ends as the retry of finished work does:
    // accepted, its hold released, with no model call.
    let deterministic = resolve_segment_dir(
        context.locale(),
        &context.journal,
        &context.day,
        segment,
        Some(stream),
    )?
    .is_some_and(|dir| solstone_core_segment::is_deterministic_dir(&dir));
    if stream == STRAVA_STREAM || deterministic {
        if let Some((selected, _)) = &context.retry {
            solstone_core_system::work_retry::reconcile_accepted_checked(
                &context.journal,
                selected,
                &|| context.checkpoint(),
            )?;
        } else if is_automatic_transient {
            solstone_core_system::work_retry::dismiss_stale_transient_checked(
                &context.journal,
                unit,
                &|| context.checkpoint(),
            )?;
            return Ok(ModeResult::deferred_empty());
        }
        let why = if deterministic {
            "deterministic"
        } else {
            "body_data"
        };
        log_skip(log, context, talent, segment, why, Some(stream));
        return Ok(ModeResult::default());
    }
    if !SEGMENT_FLOOR_TALENTS.contains(&talent) && !is_tracked_nongating {
        // Finished elsewhere, or no longer selected: nothing is left to
        // retry, so the hold is released rather than retried every pass.
        let progress = read_segment_progress(
            &FilesystemHealthLogSource::new(&context.journal),
            &context.day,
        )
        .map_err(|error| context.failure(|locale| error.render(locale)))?;
        if progress.malformed_line_count != 0 {
            return Err(context.failure(|locale| {
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.think.health.progress.unreadable",
                    &[],
                )
            }));
        }
        let pending = solstone_core_system_health::segment_pending_talents(
            lookup_segment_progress(&progress.value, stream, segment),
        );
        if !pending.contains(talent) {
            if let Some((selected, _)) = &context.retry {
                solstone_core_system::work_retry::reconcile_accepted_checked(
                    &context.journal,
                    selected,
                    &|| context.checkpoint(),
                )?;
            }
            return Ok(ModeResult::default());
        }
    }
    if talent == "sense" {
        return run_with(
            context,
            log,
            segment,
            false,
            Some(stream),
            1,
            Some(crate::dispatch::DEFAULT_THINK_TIMEOUT),
            false,
            &[],
            CurrentSegment::Skip,
        )
        .map_err(Into::into);
    }
    let configs = solstone_core_talent_config::load_talent_configs_in(
        context.locale(),
        &context.talent_root,
        &context.apps_root,
        solstone_core_talent_config::read_talent_overrides_in(context.locale(), &context.journal)?
            .as_ref(),
        TalentFilter {
            r#type: None,
            schedule: Some("segment"),
            include_disabled: false,
        },
    )?;
    let Some(config) = configs.iter().find(|c| c.key == talent) else {
        if is_automatic_transient {
            solstone_core_system::work_retry::dismiss_stale_transient_checked(
                &context.journal,
                unit,
                &|| context.checkpoint(),
            )?;
            return Ok(ModeResult::deferred_empty());
        }
        return Err(context.failure(|locale| {
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.think.retry.talent.disabled",
                &[],
            )
        }));
    };
    let runtime = crate::dispatch::runtime()?;
    let item = match dispatch_agent(
        context,
        &runtime,
        config,
        segment,
        false,
        Some(stream),
        false,
        &[],
        log,
    ) {
        Ok(AgentDispatch::Pending(item)) => item,
        Ok(AgentDispatch::Skipped) => {
            if is_automatic_transient && context.checkpoint().is_ok() {
                match crate::retry::inspect_transient_segment(&context.journal, unit) {
                    crate::retry::TransientSegmentState::Stale => {
                        solstone_core_system::work_retry::dismiss_stale_transient_checked(
                            &context.journal,
                            unit,
                            &|| context.checkpoint(),
                        )?;
                        return Ok(ModeResult::deferred_empty());
                    }
                    crate::retry::TransientSegmentState::Unreadable(_) => {}
                    crate::retry::TransientSegmentState::Live => {
                        observe_nongating_hold_unit_with_fallback(context, unit, "talent_skipped");
                    }
                }
            }
            return Err(context.failure(|locale| {
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.think.retry.talent.skipped",
                    &[],
                )
            }));
        }
        Err(_) => {
            if is_automatic_transient && context.checkpoint().is_ok() {
                match crate::retry::inspect_transient_segment(&context.journal, unit) {
                    crate::retry::TransientSegmentState::Stale => {
                        solstone_core_system::work_retry::dismiss_stale_transient_checked(
                            &context.journal,
                            unit,
                            &|| context.checkpoint(),
                        )?;
                        return Ok(ModeResult::deferred_empty());
                    }
                    crate::retry::TransientSegmentState::Unreadable(_) => {}
                    crate::retry::TransientSegmentState::Live => {
                        observe_nongating_hold_unit_with_fallback(context, unit, "dispatch_failed");
                    }
                }
            }
            return Err(context.failure(|locale| {
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.think.retry.talent.dispatch",
                    &[],
                )
            }));
        }
    };
    let mut observed_outcome: Option<(String, DrainOutcome)> = None;
    let result = drain_with_deadline_observed(
        context,
        &runtime,
        vec![item],
        Some(crate::dispatch::DEFAULT_THINK_TIMEOUT),
        &mut |item, outcome| {
            observed_outcome = Some((item.use_id.clone(), outcome.clone()));
            log_use_terminal(log, context, segment, Some(stream), item, outcome);
        },
    );
    if result.failed != 0 && is_tracked_nongating {
        if let Some((use_id, DrainOutcome::Fail { state, .. })) = &observed_outcome {
            match classify_optional_failure(context, use_id, state) {
                OptionalFailure::Cancelled | OptionalFailure::ProviderWait => {}
                OptionalFailure::Busy => return Ok(ModeResult::deferred_empty()),
                OptionalFailure::Hold(reason) => {
                    if is_automatic_transient {
                        observe_nongating_hold_unit_with_fallback(context, unit, &reason);
                    }
                }
            }
        }
        return Ok(result);
    }
    if result.failed == 0 && !result.deferred_exit {
        let directory = find_segment_dir(&context.journal, &context.day, segment, Some(stream))
            .ok_or_else(|| {
                context.failure(|locale| {
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.think.retry.talent.segment.missing",
                        &[],
                    )
                })
            })?;
        publish_saved_outputs(context, &directory)?;
    }
    Ok(result)
}

#[allow(clippy::too_many_arguments)]
fn select_agents<'a>(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    by_name: &'a BTreeMap<String, TalentConfig>,
    sense: &Map<String, Value>,
    segment_dir: &std::path::Path,
    segment: &str,
    stream: Option<&str>,
    refresh: bool,
) -> Result<Vec<&'a TalentConfig>, String> {
    let mut selected = Vec::new();
    let source = FilesystemHealthLogSource::new(&context.journal);
    for name in SEGMENT_FLOOR_TALENTS {
        let Some(config) = by_name.get(*name) else {
            log_skip(log, context, name, segment, "no_config", stream);
            continue;
        };
        let unit = solstone_core_system::work_retry::Unit::Segment {
            day: context.day.clone(),
            stream: stream.unwrap_or(DEFAULT_STREAM).into(),
            segment: segment.into(),
            talent: (*name).into(),
            direct: segment_dir.parent() == Some(context.day_dir.as_path()),
        };
        let legacy = is_floor_talent_capped(&source, &context.day, stream, segment, name)
            .map_err(|e| e.to_string())?;
        if legacy.malformed_line_count != 0 {
            return Err("floor failure evidence is unreadable".into());
        }
        if legacy.value
            && solstone_core_system::work_retry::read(&context.journal, &unit.id()?)?.is_none()
        {
            let input = solstone_core_system::work_retry::input::current(&context.journal, &unit)?;
            solstone_core_system::work_retry::observe_held(
                &context.journal,
                &unit,
                "floor_failed",
                &input,
            )?;
        }
        if !refresh
            && solstone_core_system::work_retry::read(&context.journal, &unit.id()?)?
                .is_some_and(|r| r.held)
        {
            log_skip(log, context, name, segment, "capped", stream);
            continue;
        }
        selected.push(config);
    }
    if let Some(config) = by_name.get("entities:detection") {
        selected.push(config);
    } else {
        log_skip(
            log,
            context,
            "entities:detection",
            segment,
            "no_config",
            stream,
        );
    }
    let possible_names = solstone_core_talent_runtime::possible_names::TALENT;
    if let Some(reason) =
        solstone_core_talent_runtime::possible_names::transcript_skip_reason(segment_dir)
    {
        log_skip(log, context, possible_names, segment, reason, stream);
    } else if let Some(config) = by_name.get(possible_names) {
        selected.push(config);
    } else {
        log_skip(log, context, possible_names, segment, "no_config", stream);
    }
    let recommend = sense
        .get("recommend")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    if recommend.get("screen_record").is_some_and(python_truthy) {
        if let Some(config) = by_name.get("screen") {
            selected.push(config);
        } else {
            log_skip(log, context, "screen", segment, "no_config", stream);
        }
    } else {
        log_skip(log, context, "screen", segment, "not_recommended", stream);
    }
    if let Some(stream_name) = stream
        && (solstone_core_segment::is_screenshots_stream(&context.journal, stream_name)
            || stream_name == solstone_core_format::screenshots::SCREENSHOTS_SOURCE
            || solstone_core_format::screenshots::is_screenshots_stream_name(stream_name))
    {
        let now_ms = context.event_now_ms();
        for target_day in
            solstone_core_segment::visual_still::affected_days_for_segment(&context.day, segment)
        {
            let _ = solstone_core_segment::visual_still::mark_day_media_pending(
                &context.journal,
                &target_day,
                now_ms,
                true,
                "screenshot_sensed",
            );
        }
    }
    // Every segment with voice embeddings gets its speakers resolved: the owner's voice
    // and known voiceprints need no model.
    if has_audio_embeddings(segment_dir) {
        if let Some(config) = by_name.get("speaker_attribution") {
            selected.push(config);
        } else {
            log_skip(
                log,
                context,
                "speaker_attribution",
                segment,
                "no_config",
                stream,
            );
        }
    } else {
        log_skip(
            log,
            context,
            "speaker_attribution",
            segment,
            "no_audio_embeddings",
            stream,
        );
    }
    if !refresh {
        let mut kept = Vec::with_capacity(selected.len());
        for config in selected {
            let respect_hold = !SEGMENT_FLOOR_TALENTS.contains(&config.key.as_str())
                && (!SEGMENT_NONGATING_TALENTS.contains(&config.key.as_str())
                    || SEGMENT_RETRY_TRACKED_NONGATING_TALENTS.contains(&config.key.as_str()));
            if respect_hold && held_aside(context, segment_dir, segment, stream, &config.key)? {
                log_skip(log, context, &config.key, segment, "set_aside", stream);
            } else {
                kept.push(config);
            }
        }
        selected = kept;
    }
    Ok(selected)
}

/// The retry identity of one talent of this segment.
fn segment_talent_unit(
    context: &ThinkContext,
    segment_dir: &std::path::Path,
    segment: &str,
    stream: Option<&str>,
    talent: &str,
) -> solstone_core_system::work_retry::Unit {
    solstone_core_system::work_retry::Unit::Segment {
        day: context.day.clone(),
        stream: stream.unwrap_or(DEFAULT_STREAM).into(),
        segment: segment.into(),
        talent: talent.into(),
        direct: segment_dir.parent() == Some(context.day_dir.as_path()),
    }
}

/// A talent set aside after failing again and again on the same input waits
/// for its own retry: an ordinary run neither repeats nor abandons it.
fn held_aside(
    context: &ThinkContext,
    segment_dir: &std::path::Path,
    segment: &str,
    stream: Option<&str>,
    talent: &str,
) -> Result<bool, String> {
    let unit = segment_talent_unit(context, segment_dir, segment, stream, talent);
    if context
        .retry
        .as_ref()
        .is_some_and(|(selected, _)| selected == &unit)
    {
        return Ok(false);
    }
    Ok(
        solstone_core_system::work_retry::read(&context.journal, &unit.id()?)?
            .is_some_and(|record| record.held),
    )
}

fn has_audio_embeddings(segment_dir: &std::path::Path) -> bool {
    std::fs::read_dir(segment_dir).is_ok_and(|entries| {
        entries.flatten().any(|entry| {
            let path = entry.path();
            path.extension().and_then(|extension| extension.to_str()) == Some("npz")
                && path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .is_some_and(|stem| stem == "audio" || stem.ends_with("_audio"))
        })
    })
}

/// The use's last event marked terminal, when that event is an error. An error
/// with no mark is one Cortex wrote for a worker that never answered, so it
/// isn't the worker's own reason.
fn terminal_error(journal: &std::path::Path, use_id: &str) -> Option<Value> {
    solstone_core_cortex_client::read_use_events(journal, use_id)
        .ok()?
        .into_iter()
        .rev()
        .find(|event| event.get("terminal").and_then(Value::as_bool) == Some(true))
        .filter(|event| event.get("event").and_then(Value::as_str) == Some("error"))
}

fn error_reason_code(error: &Value) -> Option<&str> {
    error
        .get("reason_code")
        .and_then(Value::as_str)
        .filter(|code| !code.is_empty())
}

/// The local model was full and asked to be tried again. `state` is the drain's
/// own word for how the use ended: only a use that ended in an error counts.
fn is_retryable_capacity(state: &str, error: &Value) -> bool {
    state == "error"
        && error_reason_code(error) == Some("local_capacity_exhausted")
        && error.get("retryable").and_then(Value::as_bool) == Some(true)
}

fn is_retryable_capacity_exhausted(
    journal: &std::path::Path,
    use_id: &str,
    outcome: &DrainOutcome,
) -> bool {
    let DrainOutcome::Fail { state, .. } = outcome else {
        return false;
    };
    terminal_error(journal, use_id).is_some_and(|error| is_retryable_capacity(state, &error))
}

/// What a failed use of a retry-tracked optional talent means for its next try.
enum OptionalFailure {
    /// The worker said it was cancelled, or this run was stopped. Neither says
    /// anything about the work.
    Cancelled,
    /// Another writer has the unit or the entities it writes.
    Busy,
    /// The provider can't take the work now, and its own state says when to ask again.
    ProviderWait,
    /// Anything else, a use that ended without the worker's own reason
    /// included: set it aside under this reason.
    Hold(String),
}

/// The one set of rules for a first attempt, an immediate second attempt and a
/// targeted retry. Each caller decides what to do with the answer.
fn classify_optional_failure(context: &ThinkContext, use_id: &str, state: &str) -> OptionalFailure {
    let error = terminal_error(&context.journal, use_id);
    let reason = error.as_ref().and_then(error_reason_code);
    if reason == Some("cancelled") || context.checkpoint().is_err() {
        return OptionalFailure::Cancelled;
    }
    if matches!(reason, Some("trust_lock_busy" | "unit_claimed")) {
        return OptionalFailure::Busy;
    }
    if reason.is_some_and(solstone_core_talent_runtime::is_deferred_hold_reason)
        || error
            .as_ref()
            .is_some_and(|error| is_retryable_capacity(state, error))
    {
        return OptionalFailure::ProviderWait;
    }
    let fallback = if state == "timeout" {
        "timeout"
    } else {
        "worker_failed"
    };
    OptionalFailure::Hold(reason.unwrap_or(fallback).to_owned())
}

fn observe_nongating_hold_unit_with_fallback(
    context: &ThinkContext,
    unit: &solstone_core_system::work_retry::Unit,
    reason: &str,
) {
    let solstone_core_system::work_retry::Unit::Segment {
        segment, talent, ..
    } = unit
    else {
        return;
    };
    if !SEGMENT_RETRY_TRACKED_NONGATING_TALENTS.contains(&talent.as_str()) {
        return;
    }
    let unit_id = match unit.id() {
        Ok(id) => id,
        Err(error) => {
            log::warn!("unable to build retry id for {talent} on {segment}: {error}");
            return;
        }
    };
    let existing = solstone_core_system::work_retry::read(&context.journal, &unit_id)
        .ok()
        .flatten();
    if existing.as_ref().is_some_and(|record| record.held) {
        return;
    }
    let input = match solstone_core_system::work_retry::input::current(&context.journal, unit) {
        Ok(input) => input,
        Err(error) => match existing
            .map(|record| record.input)
            .filter(|i| !i.is_empty())
        {
            Some(fallback) => fallback,
            None => {
                log::warn!("unable to hash retry input for {talent} on {segment}: {error}");
                return;
            }
        },
    };
    if let Err(error) = solstone_core_system::work_retry::observe_held_checked(
        &context.journal,
        unit,
        reason,
        &input,
        &|| context.checkpoint(),
    ) {
        log::warn!("unable to record hold for {talent} on {segment}: {error}");
    }
}

/// Record a `work_retry` hold for a retry-tracked non-gating segment talent
/// (e.g. `entities:detection`) when dispatch, timeout, or worker crashes
/// prevent the worker itself from persisting the hold. Never overwrites an
/// existing held record whose worker-recorded reason is already durable.
fn observe_nongating_hold(
    context: &ThinkContext,
    segment_dir: Option<&std::path::Path>,
    segment: &str,
    stream: Option<&str>,
    talent: &str,
    reason: &str,
) {
    if !SEGMENT_RETRY_TRACKED_NONGATING_TALENTS.contains(&talent) {
        return;
    }
    let resolved;
    let dir = match segment_dir {
        Some(dir) => dir,
        None => match find_segment_dir(&context.journal, &context.day, segment, stream) {
            Some(dir) => {
                resolved = dir;
                &resolved
            }
            None => return,
        },
    };
    let unit = segment_talent_unit(context, dir, segment, stream, talent);
    observe_nongating_hold_unit_with_fallback(context, &unit, reason);
}

#[allow(clippy::too_many_arguments)]
fn drain_selected(
    context: &ThinkContext,
    runtime: &tokio::runtime::Runtime,
    pending: &mut Vec<PendingUse>,
    timeout: Option<Duration>,
    total: &mut ModeResult,
    by_name: &BTreeMap<String, TalentConfig>,
    segment: &str,
    refresh: bool,
    stream: Option<&str>,
    live: bool,
    skip_talents: &[String],
    log: &mut RunLogWriter,
) {
    if pending.is_empty() {
        return;
    }
    let blocks = |talent: &str| !SEGMENT_NONGATING_TALENTS.contains(&talent);
    let failure_blocks = |item: &PendingUse| blocks(&item.name);
    let mut observed_outcomes = Vec::new();
    let batch_result = drain_with_failure_policy(
        context,
        runtime,
        std::mem::take(pending),
        timeout,
        &mut |item, outcome| {
            log_use_terminal(log, context, segment, stream, item, outcome.clone());
            let label = crate::dispatch::item_label(&item.name, item.facet.as_deref());
            observed_outcomes.push((label, item.name.clone(), item.use_id.clone(), outcome));
        },
        &failure_blocks,
    );
    let mut retried_successes = Vec::new();
    let mut retried_failures_removed = Vec::new();
    let mut blocked = Vec::new();
    for (label, name, use_id, outcome) in observed_outcomes {
        if matches!(outcome, DrainOutcome::Fail { .. }) && blocks(&name) {
            blocked.push((label.clone(), use_id.clone()));
        }
        let mut effective_use_id = use_id.clone();
        let mut effective_outcome = outcome.clone();
        let mut retry_succeeded = false;
        if matches!(outcome, DrainOutcome::Fail { .. })
            && is_retryable_capacity_exhausted(&context.journal, &use_id, &outcome)
            && let Some(config) = by_name.get(&name)
            && let Ok(AgentDispatch::Pending(retry_use)) = dispatch_agent(
                context,
                runtime,
                config,
                segment,
                refresh,
                stream,
                live,
                skip_talents,
                log,
            )
        {
            log_dispatch(log, context, segment, stream, &retry_use);
            let retry_use_id = retry_use.use_id.clone();
            let mut retry_terminal: Option<DrainOutcome> = None;
            let retry_result = drain_with_failure_policy(
                context,
                runtime,
                vec![retry_use],
                timeout,
                &mut |r_item, r_outcome| {
                    retry_terminal = Some(r_outcome.clone());
                    log_use_terminal(log, context, segment, stream, r_item, r_outcome);
                },
                &failure_blocks,
            );
            total.timed_out |= retry_result.timed_out;
            if retry_result.failed == 0 && retry_result.success != 0 && !retry_result.timed_out {
                retry_succeeded = true;
                retried_failures_removed.push(label.clone());
                retried_successes.push(label);
            } else if let Some(r_outcome) = retry_terminal {
                effective_use_id = retry_use_id;
                effective_outcome = r_outcome;
            }
        }
        if !retry_succeeded
            && !blocks(&name)
            && matches!(effective_outcome, DrainOutcome::Fail { .. })
        {
            total.nonblocking_failed_names.push(name.clone());
        }
        if !retry_succeeded
            && SEGMENT_RETRY_TRACKED_NONGATING_TALENTS.contains(&name.as_str())
            && let DrainOutcome::Fail { state, .. } = effective_outcome
            && let OptionalFailure::Hold(reason) =
                classify_optional_failure(context, &effective_use_id, state)
        {
            observe_nongating_hold(context, None, segment, stream, &name, &reason);
        }
    }
    let mut final_result = batch_result;
    final_result.provider_blocked |= blocked.iter().any(|(label, use_id)| {
        !retried_failures_removed.contains(label) && use_log_blocking(&context.journal, use_id)
    });
    for failed_label in retried_failures_removed {
        let prefix = format!("{failed_label} (");
        if let Some(pos) = final_result
            .failed_names
            .iter()
            .position(|n| n.source.starts_with(&prefix) || n.source == failed_label)
        {
            final_result.failed_names.remove(pos);
            final_result.failed = final_result.failed.saturating_sub(1);
        }
    }
    for success_label in retried_successes {
        final_result.success += 1;
        final_result.success_names.push(success_label);
    }
    merge_mode_result(total, final_result);
}

enum AgentDispatch {
    Skipped,
    Pending(PendingUse),
}

/// An admitted from-scratch request is one owner cause, even when dispatch
/// retries internally. Its durable id prevents those retries minting a budget.
fn floor_retry_attempt(
    context: &ThinkContext,
    unit: &solstone_core_system::work_retry::Unit,
    refresh: bool,
) -> Result<Option<solstone_core_system::work_retry::Attempt>, String> {
    use solstone_core_system::{work_intent, work_retry};
    if let Some((selected, attempt)) = &context.retry
        && selected == unit
    {
        return Ok(Some(attempt.clone()));
    }
    if refresh
        && let Some(intent) = work_intent::read(&context.journal)?.get(&context.day)
        && intent.from_scratch
        && intent.state == work_intent::IntentState::Claimed
        && work_retry::read(&context.journal, &unit.id()?)?.is_some_and(|r| r.held)
    {
        work_retry::request_with_id(&context.journal, unit, &intent.id)?;
        let input = work_retry::input::current(&context.journal, unit)?;
        return Ok(work_retry::read(&context.journal, &unit.id()?)?
            .and_then(|r| r.permission(&input, work_retry::DECLARED_FIXES)));
    }
    Ok(None)
}

#[allow(clippy::too_many_arguments)]
fn dispatch_agent(
    context: &ThinkContext,
    runtime: &tokio::runtime::Runtime,
    config: &TalentConfig,
    segment: &str,
    refresh: bool,
    stream: Option<&str>,
    live: bool,
    skip_talents: &[String],
    log: &mut RunLogWriter,
) -> Result<AgentDispatch, DispatchFailure> {
    if skip_talents.iter().any(|name| name == &config.key) {
        // Source-derived, not measured: thinking.py:1412-1421 skips names
        // requested through `--skip-talents` without dispatching them.
        log_skip(
            log,
            context,
            &config.key,
            segment,
            "skip_talents_flag",
            stream,
        );
        return Ok(AgentDispatch::Skipped);
    }
    if config.metadata.get("new_only").is_some_and(python_truthy) && !live {
        // Source-derived, not measured: thinking.py:1423-1433 gates raw
        // Python-truthy `new_only` values on the live current-segment run.
        log_skip(
            log,
            context,
            &config.key,
            segment,
            "new_only_historical",
            stream,
        );
        return Ok(AgentDispatch::Skipped);
    }
    // A held talent's own retry carries its permission to the writer.
    let retry_target = context.retry.as_ref().is_some_and(|(selected, _)| {
        matches!(
            selected,
            solstone_core_system::work_retry::Unit::Segment { segment: held, talent, .. }
                if held == segment && talent == &config.key
        )
    });
    let retry_unit = if SEGMENT_FLOOR_TALENTS.contains(&config.key.as_str())
        || SEGMENT_RETRY_TRACKED_NONGATING_TALENTS.contains(&config.key.as_str())
        || retry_target
    {
        let directory = find_segment_dir(&context.journal, &context.day, segment, stream)
            .ok_or(DispatchFailure::Unavailable)?;
        Some(segment_talent_unit(
            context,
            &directory,
            segment,
            stream,
            &config.key,
        ))
    } else {
        None
    };
    let generate = config.metadata.get("type").and_then(Value::as_str) == Some("generate");
    let mut request = Map::from_iter([
        ("day".to_owned(), Value::String(context.day.clone())),
        ("segment".to_owned(), Value::String(segment.to_owned())),
        ("schedule".to_owned(), Value::String("segment".to_owned())),
    ]);
    if let Some(unit) = &retry_unit {
        request.insert(
            "_work_unit".into(),
            serde_json::to_value(unit).map_err(|_| DispatchFailure::Unavailable)?,
        );
        if let Some(attempt) =
            floor_retry_attempt(context, unit, refresh).map_err(|_| DispatchFailure::Unavailable)?
        {
            request.insert(
                "_work_retry".into(),
                serde_json::to_value(attempt).map_err(|_| DispatchFailure::Unavailable)?,
            );
        }
    }
    let output_format = if generate {
        let format = config
            .metadata
            .get("output")
            .and_then(Value::as_str)
            .unwrap_or("md");
        request.insert("output".to_owned(), Value::String(format.to_owned()));
        if refresh {
            request.insert("refresh".to_owned(), Value::Bool(true));
        }
        Some(format)
    } else if let Some(output) = config.metadata.get("output") {
        request.insert("output".to_owned(), output.clone());
        output.as_str()
    } else {
        None
    };
    if let Some(format) = output_format {
        let path = get_output_path(
            &context.day_dir,
            &config.key,
            Some(segment),
            Some(format),
            None,
            stream,
        );
        request.insert(
            "output_path".to_owned(),
            Value::String(path.to_string_lossy().to_string()),
        );
    }
    if let Some(stream) = stream {
        request.insert("stream".to_owned(), Value::String(stream.to_owned()));
    }
    // Source-derived, not measured: the flat cortex request keeps an explicit
    // talent provider/model override when frontmatter supplies either field.
    for field in ["provider", "model"] {
        if let Some(value) = config.metadata.get(field) {
            request.insert(field.to_owned(), value.clone());
        }
    }
    let mut env = Map::from_iter([
        ("SOL_DAY".to_owned(), Value::String(context.day.clone())),
        ("SOL_SEGMENT".to_owned(), Value::String(segment.to_owned())),
    ]);
    if let Some(stream) = stream {
        env.insert("SOL_STREAM".to_owned(), Value::String(stream.to_owned()));
    }
    request.insert("env".to_owned(), Value::Object(env));
    dispatch_direct(
        context,
        runtime,
        &config.key,
        if generate {
            String::new()
        } else {
            format!("Running scheduled task for {}.", context.day)
        },
        request,
        None,
    )
    .map(AgentDispatch::Pending)
}

/// Run selected repairs with the reference's bounded segment-level worker pool.
/// Workers share one invocation-owned log; the shared cortex allocator remains
/// locked, so equal-millisecond concurrent dispatches still receive unique use ids.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_repair_batch(
    context: &ThinkContext,
    log: &RunLogWriter,
    segments: Vec<(String, Option<String>)>,
    refresh: bool,
    max_concurrency: i64,
    segment_workers: usize,
    timeout: Option<Duration>,
    skip_talents: Vec<String>,
    current: CurrentSegment,
) -> Result<ModeResult, String> {
    if segments.is_empty() {
        return Ok(ModeResult::default());
    }
    let workers = segment_workers.clamp(1, segments.len());
    let queue = Arc::new(Mutex::new(VecDeque::from(segments)));
    let aggregate = Arc::new(Mutex::new(ModeResult::default()));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            let queue = Arc::clone(&queue);
            let aggregate = Arc::clone(&aggregate);
            let skip_talents = &skip_talents;
            let mut log = log.clone_for_shared_writes();
            scope.spawn(move || {
                loop {
                    // A provider that refused as blocking is unusable for now:
                    // the rest of the batch waits for the next run, which the
                    // task queue spaces out while thinking keeps failing.
                    if aggregate
                        .lock()
                        .expect("repair result lock")
                        .provider_blocked
                    {
                        break;
                    }
                    let Some((segment, stream)) =
                        queue.lock().expect("repair queue lock").pop_front()
                    else {
                        break;
                    };
                    match run_with(
                        context,
                        &mut log,
                        &segment,
                        refresh,
                        stream.as_deref(),
                        max_concurrency,
                        timeout,
                        false,
                        skip_talents,
                        current,
                    ) {
                        Ok(result) => {
                            merge(&mut aggregate.lock().expect("repair result lock"), result)
                        }
                        Err(error) => {
                            // Source-derived, not measured: thinking.py:677-682
                            // folds one worker exception into that segment's failure
                            // while the remaining repairs continue.
                            let mut aggregate = aggregate.lock().expect("repair result lock");
                            aggregate.failed += 1;
                            aggregate
                                .failed_names
                                .push(format!("{segment} ({error})").into());
                        }
                    }
                }
            });
        }
    });
    let left = queue.lock().expect("repair queue lock").len();
    let result = aggregate.lock().expect("repair result lock").clone();
    if result.provider_blocked && left != 0 {
        log::warn!("{}", provider_wait_warning(context.terminal_locale, left));
    }
    Ok(result)
}

fn provider_wait_warning(terminal_locale: Option<&str>, left: usize) -> String {
    use solstone_core_cli_copy::{ENGLISH, Value, render_for};

    match terminal_locale {
        Some(locale) => render_for(
            locale,
            "journal.cli.think.log.provider",
            &[("left", Value::Cardinal(left as i64))],
        ),
        None => render_for(
            ENGLISH,
            "journal.cli.think.log.provider.record",
            &[("left", Value::String(&left.to_string()))],
        ),
    }
}

#[cfg(test)]
#[test]
fn provider_warning_preserves_supervised_log_grammar() {
    use solstone_core_cli_copy::ENGLISH;
    assert_eq!(
        provider_wait_warning(None, 1),
        "thinking provider is unavailable; 1 segments wait for the next run"
    );
    assert_eq!(
        provider_wait_warning(Some(ENGLISH), 1),
        "thinking provider is unavailable; 1 segment waits for the next run"
    );
    assert_eq!(
        provider_wait_warning(None, 2),
        provider_wait_warning(Some(ENGLISH), 2)
    );
}

/// Run the maintained segment-batch operation through its activity-state tail.
///
/// Both the direct `--segments` surface and whole-day catchup use this seam so
/// durable Sense output is replayed exactly once after every completed repair
/// batch.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_repair_batch_with_activity(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    segments: Vec<(String, Option<String>)>,
    refresh: bool,
    max_concurrency: i64,
    segment_workers: usize,
    timeout: Option<Duration>,
    skip_talents: Vec<String>,
    no_activity_prompts: bool,
    current: CurrentSegment,
) -> Result<ModeResult, String> {
    let mut selected = std::collections::BTreeSet::new();
    for (segment, stream) in &segments {
        if let Some(dir) = resolve_segment_dir(
            context.locale(),
            &context.journal,
            &context.day,
            segment,
            stream.as_deref(),
        )? {
            selected.insert((
                segment.clone(),
                Some(
                    named_stream(&dir, &context.day)
                        .unwrap_or(DEFAULT_STREAM)
                        .to_owned(),
                ),
            ));
        }
    }
    let replay_segments = stream_day_segments(context, &selected)?;
    run_repair_batch(
        context,
        log,
        segments,
        refresh,
        max_concurrency,
        segment_workers,
        timeout,
        skip_talents,
        current,
    )
    .map(|mut result| {
        if let Err(error) = replay_activity_state_selected(
            context,
            log,
            &replay_segments,
            refresh,
            max_concurrency,
            no_activity_prompts,
            false,
            Some(&selected),
        ) {
            crate::dispatch::record_followup_failure(
                &mut result,
                "activity replay",
                &error.message,
            );
        }
        let streams = selected
            .iter()
            .filter_map(|(_, stream)| stream.clone())
            .collect::<BTreeSet<_>>();
        for stream in streams {
            if crate::settle::defers(Some(&stream), refresh)
                && let Err(error) = crate::settle::check(
                    context,
                    log,
                    &stream,
                    false,
                    no_activity_prompts,
                    max_concurrency,
                )
            {
                crate::dispatch::record_followup_failure(&mut result, "activity settle", &error);
            }
        }
        result
    })
}

/// Every segment of the streams `selected` names on the context's day, in
/// capture order, with the selection itself.
///
/// Rebuilding activity boundaries needs the whole stream: starting at a middle
/// segment would give part of an already published activity a new identity.
fn stream_day_segments(
    context: &ThinkContext,
    selected: &std::collections::BTreeSet<(String, Option<String>)>,
) -> Result<Vec<(String, Option<String>)>, String> {
    let streams = selected
        .iter()
        .map(|(_, stream)| stream.clone())
        .collect::<std::collections::BTreeSet<_>>();
    let mut segments = selected.iter().cloned().collect::<Vec<_>>();
    if !streams.is_empty() {
        for entry in iter_segments(&context.journal, PathOrDay::Day(&context.day))
            .map_err(|error| error.to_string())?
        {
            let stream = Some(stream_coordinate(entry.path(), &context.day));
            if streams.contains(&stream) {
                segments.push((entry.name().to_string_lossy().into_owned(), stream));
            }
        }
        segments.sort();
        segments.dedup();
    }
    Ok(segments)
}

/// The stream coordinate of a discovered segment directory: its named stream,
/// or the journal's name for the direct-under-day layout.
pub(crate) fn stream_coordinate(segment_dir: &std::path::Path, day: &str) -> String {
    named_stream(segment_dir, day)
        .unwrap_or(DEFAULT_STREAM)
        .to_owned()
}

/// Replay durable Sense output through the activity-state tail.
///
/// Live callers (`hydrate_existing`) advance each stream's saved state in
/// capture order (see [`advance_live_activity_state`]); a batch replay starts
/// every stream fresh and never writes state. Either way an activity that ends
/// is published, and its talent work recorded, before any talent runs: the
/// facets crate owns the append-only record, and `activity_work` owns resuming
/// talent work a stopped run left unfinished.
pub(crate) fn replay_activity_state(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    segments: &[(String, Option<String>)],
    refresh: bool,
    max_concurrency: i64,
    skip_activity_prompts: bool,
    hydrate_existing: bool,
) -> Result<(), String> {
    let mut errors = Vec::new();
    if hydrate_existing {
        let mut ordered = segments.to_vec();
        ordered.sort();
        errors.extend(ordered.into_iter().filter_map(|(segment, stream)| {
            advance_live_activity_state(
                context,
                log,
                &segment,
                stream.as_deref(),
                refresh,
                max_concurrency,
                skip_activity_prompts,
            )
            .err()
        }));
    } else if let Err(error) = replay_activity_state_selected(
        context,
        log,
        segments,
        refresh,
        max_concurrency,
        skip_activity_prompts,
        false,
        None,
    ) {
        errors.push(error.message);
    }
    // Write what has settled on each stream the replay touched.
    let streams = segments
        .iter()
        .filter_map(|(segment, stream)| {
            find_segment_dir(&context.journal, &context.day, segment, stream.as_deref())
                .map(|dir| stream_coordinate(&dir, &context.day))
        })
        .collect::<BTreeSet<_>>();
    for stream in streams {
        if crate::settle::defers(Some(&stream), refresh)
            && let Err(error) = crate::settle::check(
                context,
                log,
                &stream,
                false,
                skip_activity_prompts,
                max_concurrency,
            )
        {
            errors.push(error);
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

/// How long the live tail waits for an earlier segment of the same stream
/// that has arrived but has no Sense yet, counted from its arrival or from the
/// stream's latest Sense, whichever is newer. Deliveries land out of order (a
/// phone relays a watch's backlog newest first), and applying a newer segment
/// first would end or start activities at the wrong place; while the backlog
/// is still being thought, the wait goes on.
const LIVE_ORDER_WAIT_MS: i64 = 15 * 60 * 1000;

/// The longest one earlier segment can hold its stream back, however busy the
/// stream stays: a segment that never gets Sense must not hold it all day.
/// Past either limit the tail goes on, and the straggler is late evidence.
pub(crate) const LIVE_ORDER_HOLD_MS: i64 = 2 * 60 * 60 * 1000;

/// What the live tail does for one stream.
#[derive(Debug, PartialEq, Eq)]
enum LiveStep {
    /// Apply these segments to the saved state, in capture order.
    Advance(Vec<String>),
    /// The segment is not newer than the stream's saved one.
    Late,
}

pub(crate) fn modified_ms(path: &std::path::Path) -> Option<i64> {
    let modified = std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()?;
    i64::try_from(
        modified
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_millis(),
    )
    .ok()
}

/// A stream's segments on the context's day after `after`, in capture order,
/// each with when its Sense was written (`None` while it has none).
fn stream_segments_after(
    context: &ThinkContext,
    state_stream: Option<&str>,
    after: Option<&str>,
) -> Result<Vec<(String, std::path::PathBuf, Option<i64>)>, String> {
    let mut segments = iter_segments(&context.journal, PathOrDay::Day(&context.day))
        .map_err(|error| error.to_string())?
        .into_iter()
        .filter(|entry| named_stream(entry.path(), &context.day) == state_stream)
        .map(|entry| {
            let key = entry.name().to_string_lossy().into_owned();
            let sensed = modified_ms(&entry.path().join("talents/sense.json"));
            (key, entry.path().to_path_buf(), sensed)
        })
        .filter(|(key, _, _)| after.is_none_or(|after| key.as_str() > after))
        .collect::<Vec<_>>();
    segments.sort();
    Ok(segments)
}

/// Whether a segment without Sense is one that will get it: deleted segments,
/// transactions, and locations or stubs with nothing else in them never do.
fn gets_sense(
    context: &ThinkContext,
    stream: Option<&str>,
    key: &str,
    dir: &std::path::Path,
) -> bool {
    let now = Timestamp::from_millisecond(context.now_ms).unwrap_or_else(|_| Timestamp::now());
    !(is_deleted_segment(dir)
        || dir.join("transaction_rows.jsonl").is_file()
        || crate::settle::is_non_senseable_segment(
            &context.journal,
            &context.day,
            stream.unwrap_or(DEFAULT_STREAM),
            key,
            dir,
            now,
        ))
}

/// Decide, from a stream's hydrated state, which of its segments the live
/// tail applies now, in capture order: every segment after the saved one up to
/// this one that has Sense, and the later ones whose Sense was written before
/// this one's (they waited for it), stopping before a segment that arrived but
/// is still being thought (when `wait`). With no saved state, that starts at
/// the beginning of the day.
fn plan_live_step(
    context: &ThinkContext,
    machine: &ActivityStateMachine,
    segment: &str,
    state_stream: Option<&str>,
    wait: bool,
) -> Result<LiveStep, String> {
    let last = machine.last_segment_day().zip(machine.last_segment_key());
    if last.is_some_and(|last| (context.day.as_str(), segment) <= last) {
        return Ok(LiveStep::Late);
    }
    let after = last.filter(|last| last.0 == context.day).map(|last| last.1);
    let segments = stream_segments_after(context, state_stream, after)?;
    let own_sense = segments
        .iter()
        .find(|(key, _, _)| key == segment)
        .and_then(|(_, _, sensed)| *sensed);
    // Another held segment's recent Sense means its backlog is still moving;
    // this segment's own Sense, just written, says nothing about that.
    let latest_sense = segments
        .iter()
        .filter(|(key, _, _)| key != segment)
        .filter_map(|(_, _, sensed)| *sensed)
        .max();
    let within = |since: i64, limit: i64| context.now_ms.saturating_sub(since) < limit;
    let mut keys = Vec::new();
    for (key, path, sensed) in segments {
        if let Some(sensed) = sensed {
            // A later segment thought first is waiting for this one; one
            // thought since will apply itself.
            if key.as_str() <= segment || own_sense.is_none_or(|own| sensed < own) {
                keys.push(key);
            }
            continue;
        }
        if key == segment {
            keys.push(key);
            continue;
        }
        if wait && !gets_sense(context, state_stream, &key, &path) {
            continue;
        }
        let still_coming = newest_segment_input_ms(&path)
            .ok()
            .flatten()
            .is_some_and(|arrived| {
                within(arrived, LIVE_ORDER_HOLD_MS)
                    && within(
                        latest_sense.map_or(arrived, |latest| latest.max(arrived)),
                        LIVE_ORDER_WAIT_MS,
                    )
            });
        if wait && still_coming {
            break;
        }
    }
    Ok(LiveStep::Advance(keys))
}

/// The live activity tail for one thought segment.
///
/// In order, the segment (and any later ones of its stream that were waiting
/// for it) advances the saved state, after anything of the stream's previous
/// day that was still waiting. A late segment never rewinds it: it joins the
/// open activity it falls inside, and otherwise its stream's day is rebuilt in
/// capture order like a repair, which publishes a finished activity that holds
/// it only under an ID not already written. What a published activity already
/// holds stays as written.
fn advance_live_activity_state(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    segment: &str,
    stream: Option<&str>,
    refresh: bool,
    max_concurrency: i64,
    skip_activity_prompts: bool,
) -> Result<(), String> {
    let Some(segment_dir) = find_segment_dir(&context.journal, &context.day, segment, stream)
    else {
        return Ok(());
    };
    let state_stream = named_stream(&segment_dir, &context.day);
    // A workout is body data: no activity state follows Strava's tiles.
    if state_stream == Some(STRAVA_STREAM) || segment_dir.join("transaction_rows.jsonl").is_file() {
        return Ok(());
    }
    let coordinate = stream_coordinate(&segment_dir, &context.day);
    let mut errors = Vec::new();
    // A new day ends the previous day's activities; first apply what of that
    // day was still waiting for an earlier segment.
    let previous_day = {
        let _turn = state_turn(context, state_stream);
        let machine = ActivityStateMachine::hydrate(Some(&context.journal), state_stream);
        match machine.last_segment_day().zip(machine.last_segment_key()) {
            Some((day, last)) if day < context.day.as_str() => {
                let day_context = activity_context(context, day)?;
                let keys = stream_segments_after(&day_context, state_stream, Some(last))?
                    .into_iter()
                    .filter(|(_, _, sensed)| sensed.is_some())
                    .map(|(key, _, _)| (key, Some(coordinate.clone())))
                    .collect::<Vec<_>>();
                (!keys.is_empty()).then_some((day_context, keys))
            }
            _ => None,
        }
    };
    if let Some((day_context, keys)) = previous_day
        && let Err(failure) = replay_activity_state_selected(
            &day_context,
            log,
            &keys,
            refresh,
            max_concurrency,
            skip_activity_prompts,
            true,
            None,
        )
    {
        // Today's segments wait too: applying one would move the stream past
        // the activity that still has to be written.
        if failure.held {
            return Err(failure.message);
        }
        errors.push(failure.message);
    }
    let step = {
        let _turn = state_turn(context, state_stream);
        let mut machine = ActivityStateMachine::hydrate(Some(&context.journal), state_stream);
        let step = plan_live_step(context, &machine, segment, state_stream, true)?;
        if step == LiveStep::Late
            && join_open_activity(
                context,
                log,
                &mut machine,
                segment,
                &segment_dir,
                &coordinate,
            )?
        {
            match persist_activity_state(context, state_stream, &machine) {
                Ok(()) => log_routing_state(context, log, segment, Some(&coordinate), false)?,
                Err(error) => errors.push(solstone_core_cli_copy::display_for(
                    context.locale(),
                    "journal.cli.think.activity.state.segment",
                    [("segment", &(segment)), ("error", &(error))],
                )),
            }
            log::debug!(
                "{}",
                solstone_core_cli_copy::display_for(
                    context.locale(),
                    "journal.cli.think.log.activity.join",
                    [("day", &context.day), ("segment", &segment)]
                )
            );
            None
        } else {
            Some(step)
        }
    };
    let applied = match step {
        None => Ok(()),
        Some(LiveStep::Advance(keys)) => replay_activity_state_selected(
            context,
            log,
            &keys
                .into_iter()
                .map(|key| (key, Some(coordinate.clone())))
                .collect::<Vec<_>>(),
            refresh,
            max_concurrency,
            skip_activity_prompts,
            true,
            None,
        ),
        Some(LiveStep::Late) => {
            log::debug!(
                "{}",
                solstone_core_cli_copy::display_for(
                    context.locale(),
                    "journal.cli.think.log.activity.replay",
                    [("day", &context.day), ("segment", &segment)]
                )
            );
            let selected =
                std::collections::BTreeSet::from([(segment.to_owned(), Some(coordinate.clone()))]);
            replay_activity_state_selected(
                context,
                log,
                &stream_day_segments(context, &selected)?,
                refresh,
                max_concurrency,
                skip_activity_prompts,
                false,
                Some(&selected),
            )
        }
    };
    if let Err(failure) = applied {
        errors.push(failure.message);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

/// Add a late segment to the open activity it falls inside, if any.
fn join_open_activity(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    machine: &mut ActivityStateMachine,
    segment: &str,
    segment_dir: &std::path::Path,
    coordinate: &str,
) -> Result<bool, String> {
    let Ok(solstone_core_journal_io::durability::DurableRead::Present(mut sense)) =
        solstone_core_journal_io::durability::read_json_durable::<Value>(
            solstone_core_journal_io::durability::ArtifactId::SegmentSense,
            &segment_dir.join("talents/sense.json"),
        )
    else {
        return Ok(false);
    };
    if !valid_activity_sense(&sense) {
        return Ok(false);
    }
    let inventory =
        observe_declared_facet_inventory(&context.journal).map_err(|error| error.to_string())?;
    if let Some(object) = sense.as_object_mut() {
        let (facets, unreadable) = filter_declared_facets(
            object.get("facets"),
            &inventory,
            context,
            log,
            segment,
            Some(coordinate),
            true,
        )?;
        if unreadable {
            return Ok(false);
        }
        object.insert("facets".to_owned(), facets);
    }
    let scope = segment_coalesce_scope(&context.journal, segment_dir, Some(coordinate));
    Ok(machine.join_late_with_scope(&sense, segment, &context.day, &scope))
}

/// Activity work that failed, and whether some of it still has to be done.
#[derive(Debug)]
struct ActivityFailure {
    message: String,
    /// An ended activity is neither written nor marked to settle, so its stream
    /// must not go past the segment that ended it.
    held: bool,
}

/// Work that stopped partway says nothing about how far it got.
impl From<String> for ActivityFailure {
    fn from(message: String) -> Self {
        Self {
            message,
            held: true,
        }
    }
}

impl From<ActivityFailure> for String {
    fn from(failure: ActivityFailure) -> Self {
        failure.message
    }
}

/// Whether a facet is no longer one an activity can be filed under: deleted, or
/// its declaration is damaged. One that can't be read just now is still there.
fn facet_is_gone(journal: &std::path::Path, facet: &str) -> bool {
    observe_declared_facet_inventory(journal).is_ok_and(|inventory| {
        ![&inventory.enabled, &inventory.muted, &inventory.unreadable]
            .into_iter()
            .flatten()
            .any(|declared| declared == facet)
    })
}

#[allow(clippy::too_many_arguments)]
fn replay_activity_state_selected(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    segments: &[(String, Option<String>)],
    refresh: bool,
    max_concurrency: i64,
    skip_activity_prompts: bool,
    hydrate_existing: bool,
    selected: Option<&std::collections::BTreeSet<(String, Option<String>)>>,
) -> Result<(), ActivityFailure> {
    let mut errors = Vec::new();
    // Streams with an ended activity that could not be written. Their saved
    // state stays before the segment that ended it, so the next pass ends it
    // again. Nothing later is applied: the machine here has moved on.
    let mut held = BTreeSet::new();
    let mut resolved_routing = Vec::new();
    let mut ordered = segments.to_vec();
    ordered.sort();
    // One machine per stream on both paths: a segment advances only its own
    // stream's activities. The live path starts each from that stream's
    // snapshot, holding the stream's turn until its state is written back; a
    // batch replay starts each fresh and never writes one.
    let mut machines = BTreeMap::new();
    let mut turns = Vec::new();
    let mut talents = Vec::new();
    let mut backfill_cache = BackfillDefaultsCache::default();
    let mut photo_sync = (!hydrate_existing).then(|| FlushPhotoFacetSync {
        journal: &context.journal,
        pending: PendingPhotoFacetSync::default(),
    });
    let inventory =
        observe_declared_facet_inventory(&context.journal).map_err(|error| error.to_string())?;
    for (segment, stream) in ordered {
        let Some(segment_dir) =
            find_segment_dir(&context.journal, &context.day, &segment, stream.as_deref())
        else {
            continue;
        };
        let stream = stream.or_else(|| named_stream(&segment_dir, &context.day).map(str::to_owned));
        // The snapshot file is named from the directory the segment sits in,
        // never from the caller's stream argument, so it stays in the journal.
        let state_stream = named_stream(&segment_dir, &context.day);
        if state_stream == Some(STRAVA_STREAM)
            || segment_dir.join("transaction_rows.jsonl").is_file()
        {
            continue;
        }
        if held.contains(&stream) {
            continue;
        }
        let selected_coordinate =
            selected.is_none_or(|keys| keys.contains(&(segment.clone(), stream.clone())));
        let sense_path = segment_dir.join("talents/sense.json");
        let sense = match solstone_core_journal_io::durability::read_json_durable::<Value>(
            solstone_core_journal_io::durability::ArtifactId::SegmentSense,
            &sense_path,
        ) {
            Ok(solstone_core_journal_io::durability::DurableRead::Present(sense)) => sense,
            _ => continue,
        };
        if !valid_activity_sense(&sense) {
            continue;
        }
        let machine = match machines.entry(stream.clone()) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) if hydrate_existing => {
                turns.extend(state_turn(context, state_stream));
                context.checkpoint()?;
                let machine = ActivityStateMachine::hydrate(Some(&context.journal), state_stream);
                #[cfg(test)]
                state_probe::at(&context.journal, "hydrated");
                entry.insert(machine)
            }
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(ActivityStateMachine::default())
            }
        };
        // A direct re-think or late live delivery can revisit old evidence.
        // Compare under the stream's turn, before an idle input or day change
        // can end today's activities. Historical activity replay belongs to
        // the full-context repair path, which never writes live state.
        if hydrate_existing
            && machine
                .last_segment_day()
                .zip(machine.last_segment_key())
                .is_some_and(|last| (context.day.as_str(), segment.as_str()) <= last)
        {
            log::debug!(
                "{}",
                solstone_core_cli_copy::display_for(
                    context.locale(),
                    "journal.cli.think.log.activity.no.advance",
                    [("day", &context.day), ("segment", &segment)]
                )
            );
            continue;
        }
        // An activity that ends in the first segment of a new day belongs to
        // the day it ran on, so read that day before the update moves it.
        let routing_day = machine
            .last_segment_day()
            .unwrap_or(&context.day)
            .to_owned();
        let mut filtered_sense = sense.clone();
        let mut routing_unreadable = false;
        if let Some(obj) = filtered_sense.as_object_mut() {
            let filtered = filter_declared_facets(
                obj.get("facets"),
                &inventory,
                context,
                log,
                &segment,
                stream.as_deref(),
                selected_coordinate,
            )?;
            routing_unreadable = filtered.1;
            let merged = merge_folder_owner_facet(&segment_dir, filtered.0, &inventory);
            obj.insert("facets".to_owned(), merged);
        }
        let scope = segment_coalesce_scope(&context.journal, &segment_dir, stream.as_deref());
        let changes = machine.update_with_scope(
            &filtered_sense,
            &segment,
            &context.day,
            None,
            context.now_ms,
            &scope,
        );
        // Publish what ended before saving state that no longer holds it: a
        // run stopped in between leaves the activity open in the snapshot, so
        // the stream's next segment or flush ends it again and the append
        // finds it already there.
        // A live stream's activities are written once its evidence settles,
        // from its day's capture-order rebuild; here the days are only marked.
        let published =
            if crate::settle::defers_in(context, &routing_day, stream.as_deref(), refresh) {
                crate::settle::note(
                    context,
                    stream.as_deref().unwrap_or(DEFAULT_STREAM),
                    &[routing_day.as_str(), context.day.as_str()],
                )
                .map_err(ActivityFailure::from)
            } else {
                publish_ended_activities(
                    context,
                    log,
                    &segment,
                    &routing_day,
                    state_stream,
                    changes,
                    &selected_completed(machine, stream.as_deref(), selected),
                    refresh,
                    skip_activity_prompts,
                    &mut talents,
                    &mut backfill_cache,
                    photo_sync.as_mut().map(|guard| &mut guard.pending),
                )
            };
        #[cfg(test)]
        if hydrate_existing {
            state_probe::at(&context.journal, "published");
        }
        if hydrate_existing && published.as_ref().is_err_and(|failure| failure.held) {
            held.insert(stream.clone());
        } else if hydrate_existing
            && let Err(error) = persist_activity_state(context, state_stream, machine)
        {
            errors.push(solstone_core_cli_copy::display_for(
                context.locale(),
                "journal.cli.think.activity.state.segment",
                [("segment", &(segment)), ("error", &(error))],
            ));
        }
        if let Err(failure) = published {
            errors.push(failure.message);
        } else if selected_coordinate && !routing_unreadable {
            resolved_routing.push((segment.clone(), stream.clone()));
        }
        if selected_coordinate && routing_unreadable {
            errors.push(format!(
                "{segment}: facet declaration is unreadable; routing remains pending"
            ));
        }
    }
    if !hydrate_existing
        && let Err(error) = flush_replay_machines(
            context,
            log,
            machines,
            selected,
            refresh,
            skip_activity_prompts,
            &mut talents,
            &mut backfill_cache,
            photo_sync.as_mut().map(|guard| &mut guard.pending),
        )
    {
        errors.push(error);
    }
    // Flush deferred photo-segment facet coordinate syncs once per (facet, day)
    // before activity talents run. Dropping the guard on normal return is then
    // a no-op; on early `?` returns, Drop flushes already-appended rows.
    if let Some(guard) = photo_sync.as_mut() {
        guard.pending.flush(&context.journal);
    }
    // Talents can run for minutes; no other writer waits on them.
    drop(turns);
    if let Err(error) = run_activity_talents(context, log, talents, refresh, max_concurrency) {
        errors.push(error);
    }
    if errors.is_empty() {
        for (segment, stream) in resolved_routing {
            log_routing_state(context, log, &segment, stream.as_deref(), false)?;
        }
        Ok(())
    } else {
        Err(ActivityFailure {
            message: errors.join("; "),
            held: !held.is_empty(),
        })
    }
}

fn selected_completed(
    machine: &ActivityStateMachine,
    stream: Option<&str>,
    selected: Option<&std::collections::BTreeSet<(String, Option<String>)>>,
) -> Vec<Value> {
    machine
        .completed_activities()
        .into_iter()
        .filter(|record| {
            selected.is_none_or(|keys| {
                record
                    .get("segments")
                    .and_then(Value::as_array)
                    .is_some_and(|segments| {
                        segments.iter().filter_map(Value::as_str).any(|segment| {
                            keys.contains(&(segment.to_owned(), stream.map(str::to_owned)))
                        })
                    })
            })
        })
        .collect()
}

/// The predecessor's Sense, marked as continued, when this segment adds
/// nothing to it: the screen is unchanged against the true predecessor, every
/// monitor's description was carried from it whole, and neither segment holds
/// speech. Anything else, including a missing or partial predecessor Sense,
/// returns `None` and Sense runs.
fn sense_continuation(
    context: &ThinkContext,
    segment: &str,
    stream: Option<&str>,
    segment_dir: &std::path::Path,
) -> Option<Map<String, Value>> {
    let stream = stream.unwrap_or(DEFAULT_STREAM);
    let predecessor = resolve_predecessor(&context.journal, &context.day, Some(stream), segment)?;
    let previous_name = predecessor.get("segment")?.as_str()?.to_owned();
    let change = detect_segment_change(
        &context.journal,
        &context.day,
        Some(stream),
        segment,
        segment_dir,
        Some(predecessor),
        "",
    );
    if change.get("change_class").and_then(Value::as_str) != Some("redundant")
        || change["sensors"]["transcript"]["present"].as_bool() != Some(false)
        || !every_screen_carried_whole(segment_dir)
    {
        return None;
    }
    let previous_dir = iter_segments(&context.journal, PathOrDay::Day(&context.day))
        .ok()?
        .into_iter()
        .find_map(|entry| {
            (entry.stream().matches(stream) && entry.name().to_str() == Some(&previous_name))
                .then(|| entry.path().to_path_buf())
        })?;
    let read = |name: &str| -> Option<Value> {
        serde_json::from_slice(&std::fs::read(previous_dir.join("talents").join(name)).ok()?).ok()
    };
    // A predecessor that heard speech shaped its Sense around it, which this
    // silent segment cannot inherit.
    if read("change.json")?["sensors"]["transcript"]["present"].as_bool() != Some(false) {
        return None;
    }
    let previous = read("sense.json")?;
    if !valid_activity_sense(&previous) || previous.get("partial_input").is_some() {
        return None;
    }
    let mut continued = previous.as_object()?.clone();
    continued.insert("continuation_of".to_owned(), Value::String(previous_name));
    Some(continued)
}

/// Every screen in the segment holds exactly one row, carried unchanged from
/// the predecessor, so describe made no model call for any of them.
fn every_screen_carried_whole(segment_dir: &std::path::Path) -> bool {
    let Ok(entries) = std::fs::read_dir(segment_dir) else {
        return false;
    };
    let mut screens = 0;
    for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
        if !path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                solstone_core_format::content::segment_file_offers(
                    name,
                    solstone_core_format::content::SegmentReader::Talents,
                    Default::default(),
                )
                .iter()
                .any(|offer| {
                    offer.format
                        == solstone_core_format::content::FileFormat::Raw(
                            solstone_core_format::content::RawPerceptFamily::RawScreen,
                        )
                })
            })
        {
            continue;
        }
        screens += 1;
        let Ok(contents) = std::fs::read_to_string(&path) else {
            return false;
        };
        let rows = contents
            .lines()
            .skip(1)
            .filter(|line| !line.trim().is_empty())
            .map(serde_json::from_str::<Value>)
            .collect::<Result<Vec<_>, _>>();
        let Ok([row]) = rows.as_deref() else {
            return false;
        };
        if !row.get("carried_from").is_some_and(Value::is_object) {
            return false;
        }
    }
    screens > 0
}

/// A durable Sense projection can drive activity state once it says how
/// active the segment was and what kind of work it held; nothing else is
/// required.
pub(crate) fn valid_activity_sense(sense: &Value) -> bool {
    ["density", "content_type"]
        .into_iter()
        .all(|key| sense.get(key).is_some())
}

struct FlushPhotoFacetSync<'a> {
    journal: &'a std::path::Path,
    pending: PendingPhotoFacetSync,
}

impl Drop for FlushPhotoFacetSync<'_> {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.pending.flush(self.journal);
        }
    }
}

/// Close what a batch replay leaves open where nothing more will arrive: a
/// finite import stream, or any stream of a finished day. The current day's
/// ongoing streams stay open for live thinking and the idle flush.
#[allow(clippy::too_many_arguments)]
fn flush_replay_machines(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    mut machines: BTreeMap<Option<String>, ActivityStateMachine>,
    selected: Option<&std::collections::BTreeSet<(String, Option<String>)>>,
    refresh: bool,
    skip_activity_prompts: bool,
    talents: &mut Vec<EndedActivity>,
    backfill_cache: &mut BackfillDefaultsCache,
    mut pending_photo_sync: Option<&mut PendingPhotoFacetSync>,
) -> Result<(), String> {
    let mut errors = Vec::new();
    // The owner's today, not UTC's: west of UTC, UTC's date turns over in the
    // evening, and that would read the live day as finished.
    let now = Timestamp::from_millisecond(context.now_ms).unwrap_or_else(|_| Timestamp::now());
    let today = solstone_core_system::daily_coverage::local_day(&context.journal, now);
    for (stream, machine) in &mut machines {
        let Some(last_segment) = machine.last_segment_key().map(ToOwned::to_owned) else {
            continue;
        };
        let backfill_stream = stream.as_deref().is_some_and(|name| {
            name.starts_with("import.")
                || solstone_core_segment::is_backfill_stream(&context.journal, name)
        });
        if !backfill_stream && context.day >= today {
            continue;
        }
        let routing_day = machine
            .last_segment_day()
            .unwrap_or(&context.day)
            .to_owned();
        let changes = machine.close_active(&last_segment, context.now_ms);
        let published =
            if crate::settle::defers_in(context, &routing_day, stream.as_deref(), refresh) {
                crate::settle::note(
                    context,
                    stream.as_deref().unwrap_or(DEFAULT_STREAM),
                    &[routing_day.as_str()],
                )
                .map_err(ActivityFailure::from)
            } else {
                publish_ended_activities(
                    context,
                    log,
                    &last_segment,
                    &routing_day,
                    stream.as_deref().filter(|stream| *stream != DEFAULT_STREAM),
                    changes,
                    &selected_completed(machine, stream.as_deref(), selected),
                    refresh,
                    skip_activity_prompts,
                    talents,
                    backfill_cache,
                    pending_photo_sync.as_deref_mut(),
                )
            };
        if let Err(failure) = published {
            errors.push(failure.message);
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

/// Whether a segment file holds, or is, something that was spoken.
pub(crate) fn is_spoken_audio_file(name: &str) -> bool {
    name == "audio.jsonl" || name.ends_with("_audio.jsonl") || name.starts_with("audio.")
}

/// How a segment joins its stream's activities. What arrives from an import
/// or a syncing source is one item to an activity, unless it was spoken: a
/// recording runs on like any captured stream, and so does one chat, whose
/// messages are only its parts.
pub(crate) fn segment_coalesce_scope(
    journal: &std::path::Path,
    segment_dir: &std::path::Path,
    stream: Option<&str>,
) -> solstone_core_system::activity_state::CoalesceScope {
    use solstone_core_system::activity_state::CoalesceScope;
    if let Some(glow) = solstone_core_segment::glow::load(segment_dir) {
        return CoalesceScope::Session(glow.session_id.unwrap_or(glow.id));
    }
    if !stream.is_some_and(|name| solstone_core_segment::is_backfill_stream(journal, name)) {
        return CoalesceScope::ContinuousStream;
    }
    let spoken = std::fs::read_dir(segment_dir).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|entry| entry.file_name().to_str().is_some_and(is_spoken_audio_file))
    });
    let chat = stream.is_some_and(solstone_core_format::content::segment_items::chat_stream);
    if spoken || chat {
        CoalesceScope::ContinuousStream
    } else {
        CoalesceScope::DiscreteItem
    }
}

/// Whether `stream` holds the owner's email.
fn holds_email(journal: &std::path::Path, stream: &str) -> bool {
    stream.starts_with("import.email") || solstone_core_segment::is_email_stream(journal, stream)
}

/// The people one line of a written exchange names as taking part, each with
/// the address the line gives for them and how the line places them: who
/// wrote it and, in email, who it was written to and whose message it
/// answers. Copied (`cc`) recipients are bystanders and are left out.
fn written_line_people(line: &Value, email: bool) -> Vec<(String, Option<String>, &'static str)> {
    let text = |value: Option<&Value>| {
        value
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    };
    let address = |value: Option<&Value>| {
        text(value)
            .map(|s| s.to_lowercase())
            .filter(|s| s.contains('@'))
    };
    let mut people = Vec::new();
    // The name shown for a closed account is not anyone's.
    if line.get("speaker_role").and_then(Value::as_str) == Some("unknown") {
        return people;
    }
    if let Some(sender) = text(
        line.get("sender")
            .or_else(|| line.get("author"))
            .or_else(|| line.get("speaker")),
    ) {
        let from = line.get("email");
        let from = address(from).or_else(|| address(from.and_then(|v| v.get("from"))));
        people.push((
            sender,
            from,
            solstone_core_talent_runtime::participation::EXCHANGE_SENDER_CONTEXT,
        ));
    }
    if !email {
        return people;
    }
    let addresses = line
        .get("email")
        .and_then(|e| e.get("to_addresses"))
        .and_then(Value::as_array);
    for (index, label) in line
        .get("to")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let Some(label) = text(Some(label)) else {
            continue;
        };
        let to = address(addresses.and_then(|list| list.get(index)))
            .or_else(|| address(Some(&Value::String(label.clone()))));
        people.push((
            label,
            to,
            solstone_core_talent_runtime::participation::EXCHANGE_RECIPIENT_CONTEXT,
        ));
    }
    if let Some(reply) = line.get("reply_to").filter(|v| v.is_object()) {
        let from = address(reply.get("from"));
        if let Some(name) = text(reply.get("author")).or_else(|| from.clone()) {
            people.push((
                name,
                from,
                solstone_core_talent_runtime::participation::EXCHANGE_ANSWERED_CONTEXT,
            ));
        }
    }
    people
}

/// Every line of a segment's written exchange. Its first line is a header,
/// which names nobody.
fn written_exchange_lines(segment_dir: &std::path::Path) -> Vec<Value> {
    std::fs::read_to_string(segment_dir.join("conversation_transcript.jsonl"))
        .map(|text| {
            text.lines()
                .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// The account a synced email exchange was read from, which is the owner's
/// own address: the email source names it in the exchange's header.
fn exchange_account(lines: &[Value]) -> Option<String> {
    lines
        .first()?
        .get("email")?
        .get("account")?
        .as_str()
        .map(|account| account.trim().to_lowercase())
        .filter(|account| account.contains('@'))
}

/// Read owner email addresses from `config/email/account.json` (`account` and
/// `owner_aliases`), returning lowercased addresses containing `@`. Absent
/// config returns `Ok(Vec::new())`; unreadable, malformed, or non-object JSON
/// returns `Err` so strict callers fail closed.
fn read_email_owner_aliases_strict(journal: &std::path::Path) -> Result<Vec<String>, String> {
    let path = journal.join("config/email/account.json");
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let value = serde_json::from_slice::<Value>(&bytes)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    let Some(object) = value.as_object() else {
        return Err(format!("{}: expected JSON object", path.display()));
    };
    let mut out = BTreeSet::new();
    if let Some(account) = object.get("account").and_then(Value::as_str) {
        let lower = account.trim().to_lowercase();
        if lower.contains('@') {
            out.insert(lower);
        }
    }
    if let Some(aliases) = object.get("owner_aliases").and_then(Value::as_array) {
        for alias in aliases.iter().filter_map(Value::as_str) {
            let lower = alias.trim().to_lowercase();
            if lower.contains('@') {
                out.insert(lower);
            }
        }
    }
    Ok(out.into_iter().collect())
}

/// Read owner email addresses from `config/email/account.json` (`account` and
/// `owner_aliases`), returning lowercased addresses containing `@`.
fn read_email_owner_aliases(journal: &std::path::Path) -> Vec<String> {
    read_email_owner_aliases_strict(journal).unwrap_or_default()
}

/// Pass-scoped cache for [`populate_backfill_activity_defaults_with_cache`] so
/// replaying many historical activities reads the journal entity identities
/// lazily on first person candidate and at most once per pass (never re-reading
/// `entities/*/entity.json` per facet or on 0-person days).
type FacetCandidatesWithMeta = (
    Vec<solstone_core_entity_matching::EntityNameCandidate>,
    Vec<solstone_core_entity_matching::PoliteCandidateMeta>,
);

const BACKFILL_BUILTIN_OWNER_LABELS: &[&str] = &[
    "you",
    "me",
    "self",
    "user",
    "assistant",
    "system",
    "your agent",
];

#[derive(Default)]
struct BackfillDefaultsCache {
    loaded: bool,
    #[cfg(test)]
    entity_scan_count: usize,
    owner_names: BTreeSet<String>,
    /// Actual owner person names (configured `identity.name` plus single-principal
    /// `name` and `aka`), excluding built-in self-pronouns/role labels and emails,
    /// used for guarded Layer A polite owner recognition.
    owner_person_forms: Vec<String>,
    owner_emails: BTreeSet<String>,
    resolved_identities: Option<solstone_core_entity::ResolvedEntityIdentities>,
    /// Populated only when `every_journal_entity_with_resolved_identities` succeeds;
    /// `None` fails closed and disables polite matching / polite owner filtering.
    polite_guards: Option<solstone_core_entity_matching::PoliteGuards>,
    facet_candidates: BTreeMap<String, FacetCandidatesWithMeta>,
}

impl BackfillDefaultsCache {
    fn push_owner_person_form(&mut self, raw: &str) {
        let trimmed = raw.trim();
        let lowered = trimmed.to_lowercase();
        if trimmed.is_empty()
            || trimmed.contains('@')
            || BACKFILL_BUILTIN_OWNER_LABELS.contains(&lowered.as_str())
        {
            return;
        }
        if !self
            .owner_person_forms
            .iter()
            .any(|existing| existing == trimmed)
        {
            self.owner_person_forms.push(trimmed.to_owned());
        }
    }

    fn ensure_loaded(&mut self, journal: &std::path::Path) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        for builtin in BACKFILL_BUILTIN_OWNER_LABELS {
            self.owner_names.insert((*builtin).to_owned());
        }
        // Every configured owner name (`identity.name`, `identity.preferred`,
        // `identity.aliases`) counts before the journal has made an entity of
        // them, keeping `is_owner` in parity with `JournalOwner::actor` and
        // `PoliteGuards`.
        let owner_names_cfg = solstone_core_entity::journal_identity_names(journal);
        for name in &owner_names_cfg {
            let trimmed = name.trim();
            if !trimmed.is_empty() {
                self.owner_names.insert(trimmed.to_lowercase());
                self.push_owner_person_form(trimmed);
            }
        }
        #[cfg(test)]
        {
            self.entity_scan_count += 1;
        }
        if let Ok((_, resolved)) =
            solstone_core_entity::every_journal_entity_with_resolved_identities(journal)
        {
            // Derive the principal strictly from collision-winner entries via
            // `principal_from_live_entities` for exact parity with
            // `read_journal_principal`.
            let live_winners: Vec<(String, solstone_core_entity::JournalEntity)> = resolved
                .iter()
                .map(|(id, (dir, value))| {
                    (
                        dir.clone(),
                        solstone_core_entity::JournalEntity {
                            id: id.clone(),
                            value: value.clone(),
                        },
                    )
                })
                .collect();
            if let Some((_, principal)) =
                solstone_core_entity::principal_from_live_entities(&live_winners)
            {
                if let Some(name) = principal.value.get("name").and_then(Value::as_str) {
                    self.owner_names.insert(name.trim().to_lowercase());
                    self.push_owner_person_form(name);
                }
                if let Some(aka) = principal.value.get("aka").and_then(Value::as_array) {
                    for a in aka.iter().filter_map(Value::as_str) {
                        self.owner_names.insert(a.trim().to_lowercase());
                        self.push_owner_person_form(a);
                    }
                }
                if let Some(emails) = principal.value.get("emails").and_then(Value::as_array) {
                    for e in emails.iter().filter_map(Value::as_str) {
                        self.owner_emails.insert(e.trim().to_lowercase());
                    }
                }
            }
            self.polite_guards = Some(solstone_core_entity::polite_guards_from_resolved(
                &resolved,
                owner_names_cfg.iter().map(String::as_str),
            ));
            self.resolved_identities = Some(resolved);
        }
        for alias in read_email_owner_aliases(journal) {
            self.owner_names.insert(alias.clone());
            self.owner_emails.insert(alias);
        }
    }

    fn candidates_for_facet(
        &mut self,
        journal: &std::path::Path,
        facet: &str,
    ) -> &FacetCandidatesWithMeta {
        self.ensure_loaded(journal);
        if !self.facet_candidates.contains_key(facet) {
            let scoped = self
                .resolved_identities
                .as_ref()
                .and_then(|resolved| {
                    solstone_core_facets::list_scoped_facet_entities_with_identities(
                        journal, facet, true, true, resolved,
                    )
                    .ok()
                })
                .unwrap_or_default();
            let candidates = scoped
                .iter()
                .map(|e| solstone_core_entity_matching::EntityNameCandidate {
                    id: Some(e.entity_id.clone()),
                    name: e
                        .identity
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    aka: e
                        .identity
                        .get("aka")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect(),
                    emails: e
                        .identity
                        .get("emails")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(|s| s.trim().to_lowercase())
                        .collect(),
                })
                .collect();
            let meta = scoped
                .iter()
                .map(|e| {
                    solstone_core_entity_matching::PoliteCandidateMeta::typed(
                        e.identity.get("type").and_then(Value::as_str),
                        e.identity.get("is_principal").and_then(Value::as_bool) == Some(true),
                    )
                })
                .collect();
            self.facet_candidates
                .insert(facet.to_owned(), (candidates, meta));
        }
        self.facet_candidates
            .get(facet)
            .expect("facet candidates inserted above")
    }
}

#[cfg(test)]
fn populate_backfill_activity_defaults(
    journal: &std::path::Path,
    day: &str,
    facet: &str,
    stream: &str,
    record: &mut Map<String, Value>,
) {
    let mut cache = BackfillDefaultsCache::default();
    populate_backfill_activity_defaults_with_cache(journal, day, facet, stream, record, &mut cache);
}

fn populate_backfill_activity_defaults_with_cache(
    journal: &std::path::Path,
    day: &str,
    facet: &str,
    stream: &str,
    record: &mut Map<String, Value>,
    cache: &mut BackfillDefaultsCache,
) {
    let Some(segments) = record.get("segments").and_then(Value::as_array).map(|arr| {
        arr.iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect::<Vec<_>>()
    }) else {
        return;
    };
    if segments.is_empty() {
        return;
    }

    let needs_title = record
        .get("title")
        .and_then(Value::as_str)
        .is_none_or(|t| t.trim().is_empty());
    if needs_title {
        let fallback_desc = record
            .get("description")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.chars().take(120).collect::<String>())
            .unwrap_or_default();
        if !fallback_desc.is_empty() {
            record.insert("title".to_owned(), Value::String(fallback_desc));
        }
    }

    if record.contains_key("participation") {
        return;
    }

    // Collect candidate people from the activity's segments before touching the
    // journal entity store so 0-person backfill days perform zero entity scans.
    let is_email_stream = holds_email(journal, stream);
    // An assistant's side of an imported chat is not someone the owner met.
    let is_assistant_chat = ["import.chatgpt", "import.claude", "import.gemini"]
        .iter()
        .any(|prefix| stream.starts_with(prefix));

    struct RawParticipant {
        display: String,
        email: Option<String>,
        role: &'static str,
        src: &'static str,
        conf: f64,
        ctx: String,
    }

    let mut exchange_owner_emails = BTreeSet::new();
    let mut raw_people: Vec<RawParticipant> = Vec::new();

    for seg in &segments {
        let Some(seg_dir) = find_segment_dir(journal, day, seg, Some(stream)) else {
            continue;
        };
        let exchange_lines = written_exchange_lines(&seg_dir);
        if let Some(account) = exchange_account(&exchange_lines) {
            exchange_owner_emails.insert(account);
        }
        let has_image = seg_dir.join("image_transcript.md").is_file();
        let has_screenshot = seg_dir.join("screenshot_transcript.md").is_file();
        let is_real_photo = has_image && !has_screenshot;
        let mut is_spoken = false;

        // Who corresponded is read from an exchange's own record of who wrote
        // to whom, never from the text of a note or a document: a line that
        // looks like a mail header there is something the owner kept.
        if !is_assistant_chat {
            for line in &exchange_lines {
                for (name, address, placed) in written_line_people(line, is_email_stream) {
                    raw_people.push(RawParticipant {
                        display: name,
                        email: address,
                        role: "corresponded",
                        src: "transcript",
                        conf: 1.0,
                        ctx: placed.to_owned(),
                    });
                }
            }
        }

        let mut speaker_counts: BTreeMap<String, usize> = BTreeMap::new();
        for entry in std::fs::read_dir(&seg_dir).into_iter().flatten().flatten() {
            let fname_os = entry.file_name();
            let Some(fname) = fname_os.to_str().filter(|name| is_spoken_audio_file(name)) else {
                continue;
            };
            is_spoken = true;
            if !fname.ends_with(".jsonl") {
                continue;
            }
            for line in std::fs::read_to_string(entry.path())
                .unwrap_or_default()
                .lines()
            {
                if let Ok(val) = serde_json::from_str::<Value>(line)
                    && let Some(spk) = val
                        .get("speaker")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                {
                    *speaker_counts.entry(spk.to_owned()).or_default() += 1;
                }
            }
        }
        for (spk, count) in speaker_counts {
            let role = if count >= 2 { "attendee" } else { "heard" };
            let conf = if count >= 2 { 0.95 } else { 0.9 };
            raw_people.push(RawParticipant {
                display: spk,
                email: None,
                role,
                src: "speaker_label",
                conf,
                ctx: "Spoke in recorded conversation.".to_owned(),
            });
        }

        if let Ok(bytes) = std::fs::read(seg_dir.join("talents/sense.json"))
            && let Ok(sense) = serde_json::from_slice::<Value>(&bytes)
            && let Some(entities) = sense.get("entities").and_then(Value::as_array)
        {
            for ent in entities.iter().filter_map(Value::as_object) {
                if ent.get("type").and_then(Value::as_str) != Some("Person") {
                    continue;
                }
                let Some(name) = ent
                    .get("name")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                else {
                    continue;
                };
                let level = ent.get("level").and_then(Value::as_str).unwrap_or("medium");
                let ctx = ent
                    .get("context")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                if is_real_photo && level != "low" {
                    raw_people.push(RawParticipant {
                        display: name.to_owned(),
                        email: None,
                        role: "visible",
                        src: "screen",
                        conf: 0.9,
                        ctx,
                    });
                } else if !is_spoken {
                    let src = if has_screenshot || is_real_photo {
                        "screen"
                    } else {
                        "transcript"
                    };
                    raw_people.push(RawParticipant {
                        display: name.to_owned(),
                        email: None,
                        role: "mentioned",
                        src,
                        conf: 0.8,
                        ctx,
                    });
                }
            }
        }
    }

    if raw_people.is_empty() {
        return;
    }

    let _ = cache.candidates_for_facet(journal, facet);
    let owner_names = &cache.owner_names;
    let mut owner_emails = cache.owner_emails.clone();
    // The mailbox an exchange was synced from is the owner's, whether or not
    // the journal has that address on the owner's entity yet.
    owner_emails.extend(exchange_owner_emails);

    let (candidates, candidate_meta) = cache
        .facet_candidates
        .get(facet)
        .map_or((&[][..], &[][..]), |(c, m)| (c.as_slice(), m.as_slice()));
    // Everyone here took part, so a place of the same name is never them.
    let asked = if cache.polite_guards.is_some() {
        solstone_core_entity_matching::NameOf::PERSON
    } else {
        solstone_core_entity_matching::NameOf::PERSON.as_written()
    };
    let matcher = solstone_core_entity_matching::NameMatcher::with_explicit_polite_guards(
        candidates,
        candidate_meta,
        cache.polite_guards.clone().unwrap_or_default(),
    );

    let resolve_id = |name: &str, email: Option<&str>| -> Option<String> {
        if let Some(em) = email {
            let em_low = em.trim().to_lowercase();
            if let Some((cand, _)) = candidates
                .iter()
                .zip(candidate_meta)
                .find(|(c, meta)| !meta.is_place && c.emails.iter().any(|ce| ce == &em_low))
            {
                return cand.id.clone();
            }
        }
        match matcher.find_detailed_for(name, 90.0, asked) {
            solstone_core_entity_matching::EntityNameMatchOutcome::Matched {
                candidate_index,
                ..
            } => candidates[candidate_index].id.clone(),
            _ => None,
        }
    };

    let is_owner = |name: &str, email: Option<&str>| -> bool {
        let low = name.trim().to_lowercase();
        if low.is_empty() || owner_names.contains(&low) {
            return true;
        }
        if let Some(em) = email
            && owner_emails.contains(&em.trim().to_lowercase())
        {
            return true;
        }
        let Some(polite_guards) = cache.polite_guards.as_ref() else {
            return false;
        };
        let norm = solstone_core_entity_matching::normalize_resolution_query(name);
        let base = solstone_core_entity_matching::polite_base_normalized(&norm);
        !base.is_empty()
            && polite_guards.allows_polite_base(true, true, base)
            && cache.owner_person_forms.iter().any(|owner_form| {
                let owner_norm =
                    solstone_core_entity_matching::normalize_resolution_query(owner_form);
                owner_norm != norm
                    && solstone_core_entity_matching::polite_base_normalized(&owner_norm) == base
            })
    };

    struct ParticipantDraft {
        name: String,
        role: &'static str,
        source: &'static str,
        confidence: f64,
        context: String,
        entity_id: Option<String>,
        rank: u8,
    }

    let mut participants: BTreeMap<String, ParticipantDraft> = BTreeMap::new();
    for raw in raw_people {
        if is_owner(&raw.display, raw.email.as_deref()) {
            continue;
        }
        let rank = match raw.role {
            "attendee" => 5,
            "heard" => 4,
            "corresponded" => 3,
            "visible" => 2,
            _ => 1,
        };
        let key = raw.display.trim().to_lowercase();
        if key.is_empty() {
            continue;
        }
        let eid = resolve_id(&raw.display, raw.email.as_deref());
        match participants.get_mut(&key) {
            Some(existing) => {
                if rank > existing.rank {
                    *existing = ParticipantDraft {
                        name: raw.display,
                        role: raw.role,
                        source: raw.src,
                        confidence: raw.conf,
                        context: raw.ctx,
                        entity_id: eid.or_else(|| existing.entity_id.clone()),
                        rank,
                    };
                } else if existing.entity_id.is_none() && eid.is_some() {
                    existing.entity_id = eid;
                }
            }
            None => {
                participants.insert(
                    key,
                    ParticipantDraft {
                        name: raw.display,
                        role: raw.role,
                        source: raw.src,
                        confidence: raw.conf,
                        context: raw.ctx,
                        entity_id: eid,
                        rank,
                    },
                );
            }
        }
    }

    if !participants.is_empty() {
        let rows: Vec<Value> = participants
            .into_values()
            .map(|p| {
                serde_json::json!({
                    "name": p.name,
                    "role": p.role,
                    "source": p.source,
                    "confidence": p.confidence,
                    "context": p.context,
                    "entity_id": p.entity_id,
                })
            })
            .collect();
        record.insert("participation".to_owned(), Value::Array(rows));
    }
}

/// Fill in the activities an older day's history lacks.
///
/// Only streams that arrived as history are read: an import or a syncing
/// source. A stream captured live is never replayed here. Only thought, active
/// segments that no activity of the day holds are replayed, so every activity
/// this writes is new and every row the day already has stays as written.
pub(crate) fn ensure_historical_day_activities(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    max_concurrency: i64,
    skip_activity_prompts: bool,
) -> Result<(), String> {
    let inventory =
        observe_declared_facet_inventory(&context.journal).map_err(|error| error.to_string())?;
    let declared_facets: std::collections::BTreeSet<String> = inventory
        .enabled
        .iter()
        .chain(&inventory.muted)
        .cloned()
        .collect();
    // A row that names no stream may be an older record of any stream.
    let mut covered: std::collections::BTreeSet<(Option<String>, String)> =
        std::collections::BTreeSet::new();
    for facet in &declared_facets {
        if let Ok(rows) = solstone_core_facets::load_activity_records_readable(
            &context.journal,
            facet,
            &context.day,
            true,
        ) {
            for row in rows {
                let row_stream = row
                    .get("stream")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty() && *s != DEFAULT_STREAM)
                    .map(str::to_owned);
                if let Some(segs) = row.get("segments").and_then(Value::as_array) {
                    for seg in segs.iter().filter_map(Value::as_str) {
                        covered.insert((row_stream.clone(), seg.to_owned()));
                    }
                }
            }
        }
    }

    let segments =
        iter_segments(&context.journal, PathOrDay::Day(&context.day)).map_err(|e| e.to_string())?;
    let mut uncovered = Vec::new();
    for seg in segments {
        if solstone_core_segment::is_body_only_segment(&seg)
            || solstone_core_segment::is_calendar_segment(&context.journal, &seg)
            || solstone_core_segment::is_deterministic_segment(&seg)
            || seg.path().join("transaction_rows.jsonl").is_file()
            || is_deleted_segment(seg.path())
        {
            continue;
        }
        let Some(stream) = seg
            .stream()
            .directory()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty() && *s != DEFAULT_STREAM)
            .map(str::to_owned)
        else {
            continue;
        };
        if stream == STRAVA_STREAM
            || crate::planner::is_mcp_audit_segment(Some(&stream))
            || !solstone_core_segment::is_backfill_stream(&context.journal, &stream)
        {
            continue;
        }
        let Some(seg_key) = seg.name().to_str().map(str::to_owned) else {
            continue;
        };
        if covered.contains(&(Some(stream.clone()), seg_key.clone()))
            || covered.contains(&(None, seg_key.clone()))
        {
            continue;
        }
        let sense_path = seg.path().join("talents/sense.json");
        let Ok(solstone_core_journal_io::durability::DurableRead::Present(sense)) =
            solstone_core_journal_io::durability::read_json_durable::<Value>(
                solstone_core_journal_io::durability::ArtifactId::SegmentSense,
                &sense_path,
            )
        else {
            continue;
        };
        if !valid_activity_sense(&sense)
            || sense.get("density").and_then(Value::as_str) == Some("idle")
        {
            continue;
        }
        let has_declared_active_facet =
            sense
                .get("facets")
                .and_then(Value::as_array)
                .is_some_and(|arr| {
                    arr.iter().filter_map(Value::as_object).any(|obj| {
                        obj.get("level").and_then(Value::as_str) != Some("low")
                            && obj
                                .get("facet")
                                .and_then(Value::as_str)
                                .is_some_and(|f| declared_facets.contains(f))
                    })
                });
        if has_declared_active_facet {
            uncovered.push((seg_key, Some(stream)));
        }
    }

    if !uncovered.is_empty() {
        replay_activity_state_selected(
            context,
            log,
            &uncovered,
            false,
            max_concurrency,
            skip_activity_prompts,
            false,
            None,
        )?;
    }
    // What the day's people and places earn across history is not read here:
    // every day of a walk would read all of history again. Work discovery
    // reads it once, when the walk has ended.
    Ok(())
}

/// Mailbox names that belong to a role or a machine, never to one person.
const ROLE_MAILBOXES: [&str; 22] = [
    "automated",
    "billing",
    "bounce",
    "bounces",
    "donotreply",
    "hello",
    "help",
    "info",
    "mailer",
    "marketing",
    "news",
    "newsletter",
    "noreply",
    "notification",
    "notifications",
    "postmaster",
    "receipts",
    "reply",
    "sales",
    "support",
    "team",
    "updates",
];

/// Whether a sender is a mailing, a service or a shared mailbox rather than
/// one person: by what it calls itself, or by the mailbox it writes from.
fn is_bulk_or_automated_actor(name: &str, email: Option<&str>) -> bool {
    let lower_name = name.trim().to_ascii_lowercase();
    if lower_name.is_empty()
        || matches!(
            lower_name.as_str(),
            "substack" | "no-reply" | "noreply" | "mailer-daemon" | "notifications"
        )
        || lower_name.contains("newsletter")
        || lower_name.contains("do not reply")
    {
        return true;
    }
    let Some(address) = email.map(|e| e.trim().to_ascii_lowercase()) else {
        return false;
    };
    let (mailbox, domain) = address.split_once('@').unwrap_or((address.as_str(), ""));
    domain.ends_with("substack.com")
        || mailbox.contains("mailer-daemon")
        || mailbox
            .replace("no-reply", "noreply")
            .replace("do-not-reply", "donotreply")
            .split(['.', '-', '_', '+'])
            .any(|word| ROLE_MAILBOXES.contains(&word))
}

/// "Sarah from Acme", "Sam via LinkedIn": a service signing as a person. Only
/// a person's name is read this way; a project can be "Notes from Underground".
fn signs_as_a_service(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains(" from ") || lower.contains(" via ")
}

/// What the span consolidation reads, as a cheap stamp: it runs again only
/// when one of these files changed. The date is no part of it, so a new day
/// alone redoes nothing. What a moment's reading named isn't in it either: a
/// new reading that logs nothing is read with the next change.
fn backfill_span_fingerprint(
    journal: &std::path::Path,
    backfill_days: &[String],
    enabled_facets: &[String],
) -> Value {
    use sha2::{Digest, Sha256};

    let mut max_mtime_ns = 0_u128;
    let mut total_bytes = 0_u64;
    let mut stat_path = |p: &std::path::Path| {
        if let Ok(meta) = std::fs::metadata(p) {
            total_bytes = total_bytes.saturating_add(meta.len());
            if let Ok(modified) = meta.modified()
                && let Ok(dur) = modified.duration_since(std::time::UNIX_EPOCH)
            {
                max_mtime_ns = max_mtime_ns.max(dur.as_nanos());
            }
        }
    };
    let digest_path = |p: &std::path::Path| -> Value {
        match std::fs::read(p) {
            Ok(bytes) => Value::String(format!("{:x}", Sha256::digest(bytes))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Value::Null,
            Err(error) => Value::String(format!("err:{}", error.kind())),
        }
    };
    let journal_config_digest = digest_path(&journal.join("config/journal.json"));
    let email_account_digest = digest_path(&journal.join("config/email/account.json"));
    let retired_entities_digest =
        digest_path(&journal.join(solstone_core_entity::RETIRED_ENTITIES_FILE));
    stat_path(&journal.join("config/journal.json"));
    stat_path(&journal.join("config/email/account.json"));
    stat_path(&journal.join(solstone_core_entity::RETIRED_ENTITIES_FILE));
    for facet in enabled_facets {
        let facet_dir = journal.join("facets").join(facet);
        stat_path(&facet_dir.join(solstone_core_entity::hidden_names::HIDDEN_NAMES_FILE));
        stat_path(&solstone_core_facets::facet_declaration_file(&facet_dir));
    }
    for day in backfill_days {
        stat_path(&journal.join("chronicle").join(day));
        for facet in enabled_facets {
            stat_path(
                &journal
                    .join("facets")
                    .join(facet)
                    .join("activities")
                    .join(format!("{day}.jsonl")),
            );
            stat_path(
                &journal
                    .join("facets")
                    .join(facet)
                    .join("entities")
                    .join(format!("{day}.jsonl")),
            );
        }
    }
    serde_json::json!({
        "reading": SPAN_READING,
        "day_count": backfill_days.len(),
        "first_day": backfill_days.first(),
        "last_day": backfill_days.last(),
        "enabled_facets": enabled_facets,
        "total_bytes": total_bytes,
        "max_mtime_ns": max_mtime_ns.to_string(),
        "journal_config": journal_config_digest,
        "email_account": email_account_digest,
        "retired_entities": retired_entities_digest,
    })
}

/// A person is promoted once they took part on this many days of history. One
/// day's mail is one occasion, however many messages it held.
const SPAN_PERSON_MIN_DAYS: usize = 2;
/// A place the log kept on two days of history is saved, however far apart. One
/// it kept once is saved as it would have been then: it came up on another day
/// of the same week. See [`came_up_again_that_week`].
const SPAN_PLACE_MIN_DAYS: usize = solstone_core_facets::PLACE_MIN_DAYS;
/// A company or project is named in passing far more often than a person
/// takes part, so it needs more sightings, on more than one day.
const SPAN_ORGANIZATION_MIN_EPISODES: usize = 3;
const SPAN_ORGANIZATION_MIN_DAYS: usize = 2;
/// A tool shows up everywhere it is used; only a lasting one is kept.
const SPAN_TOOL_MIN_EPISODES: usize = 5;
const SPAN_TOOL_MIN_DAYS: usize = 3;
/// The most dated notes one consolidation gives an entity: its latest days.
const SPAN_NOTES_PER_ENTITY: usize = 24;
/// Raised when the same files are read to a different result, so that each
/// journal's history is read once more.
const SPAN_READING: u32 = 2;

/// Whether a refused entity write is the store saying no (the name or its
/// place is taken, or the entity is blocked, hidden, merged or deleted), which
/// is an answer and not a failure. Every refusal is named, so a new one has to
/// be placed here before it compiles.
fn entity_write_declined(error: &solstone_core_facets::FacetEntityWriteError) -> bool {
    use solstone_core_entity::EntityWriteError as Entity;
    use solstone_core_facets::FacetEntityWriteError as Facet;
    match error {
        Facet::EntityExists { .. }
        | Facet::EntityBlocked { .. }
        | Facet::EntityNotFound { .. }
        | Facet::AkaConflict { .. }
        | Facet::LabelTooLong
        | Facet::IdentityMapLoser { .. }
        | Facet::RelationshipOccupied { .. }
        | Facet::DetectedTypeNeeded { .. }
        | Facet::NameUnclear { .. } => true,
        Facet::EntityWrite(error) => match error {
            Entity::IdentityMerged { .. }
            | Entity::IdentityDeleted { .. }
            | Entity::EntityHidden { .. }
            | Entity::InvalidIdentity { .. }
            | Entity::CreateDestinationOccupied { .. } => true,
            Entity::PublicationRefused(_)
            | Entity::TrustLock(_)
            | Entity::Read(_)
            | Entity::InvalidOperationContext { .. }
            | Entity::AmbiguityRowInvalid { .. }
            | Entity::AmbiguityCountOverflow { .. }
            | Entity::ReconciliationRepairRequired { .. }
            | Entity::PreparedStageCollision { .. }
            | Entity::PreparedStage(_)
            | Entity::IdentityWrite(_)
            | Entity::VisibleEventWrite(_)
            | Entity::PreparedEventRemoval(_)
            | Entity::AmbiguityLock(_)
            | Entity::AmbiguityWrite(_)
            | Entity::AmbiguityChoiceNotFound { .. }
            | Entity::AmbiguityChoiceScopeMismatch { .. }
            | Entity::AmbiguityChoiceInvalid { .. }
            | Entity::CensusIncomplete { .. }
            | Entity::CacheRemovalAfterCommit(_)
            | Entity::SearchUpdateAfterCommit(_) => false,
        },
        Facet::TrustLock(_)
        | Facet::EntityTrustLock(_)
        | Facet::FacetStore(_)
        | Facet::FacetWrite(_)
        | Facet::EntityStore(_)
        | Facet::EntityLifecycle(_)
        | Facet::MoveConflict { .. }
        | Facet::LinkFolders(_)
        | Facet::SameFacet { .. }
        | Facet::HiddenUndecidable(_)
        | Facet::MutationRefused(_)
        | Facet::Io(_) => false,
    }
}

/// The name and address of each correspondent of one activity, read from the
/// activity's own written exchanges. A segment is read once in a run, however
/// many activities and facets hold it.
fn activity_addresses(
    journal: &std::path::Path,
    day: &str,
    activity: &Map<String, Value>,
    read: &mut BTreeMap<std::path::PathBuf, Vec<(String, String)>>,
) -> Vec<(String, String)> {
    let mut addresses = Vec::new();
    let Some(stream) = activity.get("stream").and_then(Value::as_str) else {
        return addresses;
    };
    let email = holds_email(journal, stream);
    for segment in activity
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        let Some(dir) = find_segment_dir(journal, day, segment, Some(stream)) else {
            continue;
        };
        let named = read.entry(dir).or_insert_with_key(|dir| {
            written_exchange_lines(dir)
                .iter()
                .flat_map(|line| written_line_people(line, email))
                .filter_map(|(name, address, _)| Some((name, address?)))
                .collect()
        });
        addresses.extend(named.iter().cloned());
    }
    addresses
}

/// The address an activity's exchanges give for `name`: under that name, or,
/// when a talent wrote the name another way, under the one name of the
/// exchange that is the same person.
fn correspondent_address(addresses: &[(String, String)], name: &str) -> Option<String> {
    let key = solstone_core_facets::hidden_names::hidden_name_key(name);
    if let Some((_, address)) = addresses
        .iter()
        .find(|(held, _)| solstone_core_facets::hidden_names::hidden_name_key(held) == key)
    {
        return Some(address.clone());
    }
    let close: BTreeSet<&String> = addresses
        .iter()
        .filter(|(held, _)| {
            solstone_core_talent_runtime::participation::same_correspondent(held, name)
        })
        .map(|(_, address)| address)
        .collect();
    match (close.len(), close.first()) {
        (1, Some(address)) => Some((*address).clone()),
        _ => None,
    }
}

/// The recording a detection row's origin names: its stream, when it sits in a
/// stream folder, and its folder under the day. A row holds
/// `day/stream/segment`, or `day/segment` with no stream folder. The older
/// `stream/segment` and a bare segment name no day.
fn row_recording<'a>(day: &str, origin: &'a str) -> (Option<&'a str>, &'a str) {
    let folder = origin
        .strip_prefix(day)
        .and_then(|rest| rest.strip_prefix('/'))
        .unwrap_or(origin);
    (folder.split_once('/').map(|(stream, _)| stream), folder)
}

/// One entity a recording's sense named, and how central it was there.
struct SenseNamed {
    kind: String,
    written: String,
    id: String,
    level: &'static str,
}

/// Whom and what a recording's sense named. One that can't be read says nothing.
fn sense_named(journal: &std::path::Path, day: &str, folder: &str) -> Vec<SenseNamed> {
    let sense = solstone_core_journal_io::contained_path(
        journal,
        &format!("chronicle/{day}/{folder}/talents/sense.json"),
    )
    .ok()
    .and_then(|path| std::fs::read(path).ok())
    .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    sense
        .as_ref()
        .and_then(|sense| sense.get("entities"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|row| {
            let name = row.get("name")?.as_str()?.trim();
            let said = row.get("level")?.as_str()?;
            let level = ["high", "medium", "low"]
                .into_iter()
                .find(|level| *level == said)?;
            Some(SenseNamed {
                kind: row
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                written: solstone_core_entity_matching::normalize_resolution_query(name),
                id: solstone_core_entity_matching::entity_slug(name),
                level,
            })
        })
        .collect()
}

/// How central a row's recordings found what it names: the highest level any of
/// them gives it. As detection takes a name's type, each recording answers for
/// the name as written before a name sharing its id, and for the row's type
/// before another that isn't apart from it.
fn most_central(
    journal: &std::path::Path,
    day: &str,
    folders: &[&str],
    name: &str,
    entity_type: &str,
    read: &mut BTreeMap<String, Vec<SenseNamed>>,
) -> Option<&'static str> {
    let written = solstone_core_entity_matching::normalize_resolution_query(name);
    let id = solstone_core_entity_matching::entity_slug(name);
    let closeness = |named: &SenseNamed| {
        let by_id = named.written != written;
        if by_id && named.id != id {
            return None;
        }
        let distance = solstone_core_entity_matching::type_distance(
            Some(entity_type),
            Some(named.kind.as_str()),
        )?;
        Some((by_id, distance))
    };
    let mut levels = Vec::new();
    for folder in folders {
        let named = read
            .entry(format!("{day}/{folder}"))
            .or_insert_with(|| sense_named(journal, day, folder));
        let Some(closest) = named.iter().filter_map(closeness).min() else {
            continue;
        };
        levels.extend(
            named
                .iter()
                .filter(|named| closeness(named) == Some(closest))
                .map(|named| named.level),
        );
    }
    ["high", "medium", "low"]
        .into_iter()
        .find(|level| levels.contains(level))
}

/// Deterministic span-aware entity promotion, dated observation seeding, and
/// speculative-facet aggregation across the closed days that hold only
/// imports and synced sources (`day < today` and
/// `day_holds_only_backfill_streams`): the days whose entity talents are
/// skipped once they are older than a week, so none falls between the two.
///
/// Work discovery calls it after the pass that finds a walk through older
/// days has ended, so a walk over many days reads the span once, at its end,
/// and a day that arrives alone is read on the pass after its own work.
///
/// It runs only when what it reads has changed. Whatever it could not write
/// is returned once and marked on the stamp, so the same refusal is not met
/// again on every call: the span is read again when its inputs change.
#[cfg(test)]
pub(crate) fn consolidate_historical_backfill_span(
    journal: &std::path::Path,
    now_ms: i64,
) -> Result<(), String> {
    consolidate_historical_backfill_span_until(journal, now_ms, &|| false)
}

/// [`consolidate_historical_backfill_span`], given up when `stopped` says so.
///
/// Work discovery runs this on its own thread, and a stop waits for that
/// thread. The read asks before each day of its longest scan and before each
/// facet, and a read that was stopped leaves no stamp, so it is made again.
pub(crate) fn consolidate_historical_backfill_span_until(
    journal: &std::path::Path,
    now_ms: i64,
    stopped: &dyn Fn() -> bool,
) -> Result<(), String> {
    let zone = solstone_core_journal_config::owner_zone(journal);
    let now = jiff::Timestamp::from_millisecond(now_ms).map_err(|error| error.to_string())?;
    let today_date = zone.to_datetime(now).date();
    let today_str = solstone_core_time::day_key(today_date);

    let mut past_days: Vec<String> = solstone_core_journal_io::day_dirs(journal)
        .map_err(|error| error.to_string())?
        .into_keys()
        .filter(|day| day.as_str() < today_str.as_str())
        .collect();
    // In day order: the listing has none, and the stamp and the notes kept
    // for an entity both depend on it.
    past_days.sort();
    let mixed_before_str = solstone_core_time::day_key(
        today_date
            - jiff::Span::new()
                .days(solstone_core_system::daily_coverage::CONTRACT_REOWE_CLOSED_DAYS),
    );
    let backfill_days = solstone_core_segment::classify_historical_backfill_days(
        journal,
        &past_days,
        &mixed_before_str,
    );
    if backfill_days.is_empty() || stopped() {
        return Ok(());
    }

    let day_names: Vec<String> = backfill_days.iter().map(|(d, _)| d.clone()).collect();
    let enabled_facets = observe_declared_facet_inventory(journal)
        .map_err(|error| error.to_string())?
        .enabled;
    let stamp_path = solstone_core_system::backfill_span_state::state_path(journal);
    // Taken before anything is read, so a change that lands during the run
    // is not stamped as read.
    let mut stamp = backfill_span_fingerprint(journal, &day_names, &enabled_facets);
    if let Ok(bytes) = std::fs::read(&stamp_path)
        && let Ok(mut saved) = serde_json::from_slice::<Value>(&bytes)
    {
        if let Some(saved) = saved.as_object_mut() {
            saved.remove(SPAN_FAILED);
        }
        if saved == stamp {
            return Ok(());
        }
    }

    #[cfg(test)]
    SPAN_READS.with(|reads| reads.set(reads.get() + 1));
    let failures = consolidate_span_days(
        journal,
        now_ms,
        &zone,
        today_date,
        &backfill_days,
        &enabled_facets,
        stopped,
    );
    // A read that was stopped is not a read: nothing is stamped.
    if stopped() {
        return Ok(());
    }
    if !failures.is_empty() {
        stamp[SPAN_FAILED] = Value::String(failures.join("; "));
    }
    std::fs::create_dir_all(journal.join("awareness")).map_err(|error| error.to_string())?;
    solstone_core_journal_io::write_text(
        &stamp_path,
        &stamp.to_string(),
        solstone_core_journal_io::AtomicWriteOptions::default(),
    )
    .map_err(|error| error.to_string())?;
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("; "))
    }
}

#[cfg(test)]
thread_local! {
    /// How many times this thread read the whole span.
    pub(crate) static SPAN_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The context an older version gave a correspondent it read from header-like
/// text. Nothing writes it now.
const HEADER_SCAN_CONTEXT: &str = "Corresponded in message.";

/// The stamp field that says the last read of these inputs could not write
/// everything, and what it could not.
const SPAN_FAILED: &str = solstone_core_system::backfill_span_state::FAILED_KEY;

/// A surname or a rearranged owner name is too weak to promote or to
/// identify the owner. Only an existing, unambiguous person can use it.
#[derive(Default)]
struct SpanOwnerForms {
    collided_ids: BTreeSet<String>,
    names: BTreeSet<(String, String)>,
    others: BTreeMap<String, BTreeSet<String>>,
}

impl SpanOwnerForms {
    fn given_first(folded: &str) -> std::borrow::Cow<'_, str> {
        if let Some((last, given)) = folded.split_once(',')
            && !last.trim().is_empty()
            && !given.trim().is_empty()
            && !given.contains(',')
        {
            return format!("{} {}", given.trim(), last.trim()).into();
        }
        folded.into()
    }

    fn add_owner(&mut self, name: &str) {
        let folded = solstone_core_entity_matching::normalize_resolution_query(name);
        if let Some((first, _, last)) =
            solstone_core_entity_matching::person_name_parts(&Self::given_first(&folded))
        {
            self.names.insert((first.to_owned(), last.to_owned()));
        }
    }

    fn is_variant(&self, folded: &str) -> bool {
        let name = Self::given_first(folded);
        // OCR can corrupt the middle word. Never use this relaxed
        // comparison to link two people or to suggest a merge.
        let mut words = name.split_whitespace();
        match (words.next(), words.next(), words.next(), words.next()) {
            (Some(last), None, _, _) => self.names.iter().any(|(_, b)| b == last),
            (Some(first), Some(last), None, _) | (Some(first), _, Some(last), None) => {
                self.names.iter().any(|(a, b)| a == first && b == last)
            }
            _ => false,
        }
    }

    fn known_as(&self, folded: &str, id: &str) -> bool {
        !self.collided_ids.contains(id)
            && self
                .others
                .get(folded)
                .is_some_and(|ids| ids.len() == 1 && ids.contains(id))
    }
}

/// The days of history each place came up on, by the id it would be saved with,
/// or `None` when it was stopped. On a day that is only partly history, only
/// the moments that arrived as history count.
fn places_through_history(
    journal: &std::path::Path,
    backfill_days: &[(String, bool)],
    stopped: &dyn Fn() -> bool,
) -> Result<Option<BTreeMap<String, BTreeSet<jiff::civil::Date>>>, String> {
    let mut found: BTreeMap<String, BTreeSet<jiff::civil::Date>> = BTreeMap::new();
    for (day, backfill_only) in backfill_days {
        if stopped() {
            return Ok(None);
        }
        let Some(date) = solstone_core_time::parse_day(day) else {
            continue;
        };
        let places = solstone_core_facets::places_that_came_up(journal, day, |segment| {
            *backfill_only
                || segment.record_identity().is_ok_and(|moment| {
                    solstone_core_segment::stream_arrived_as_history_on_day(
                        journal,
                        moment.stream,
                        day,
                    )
                })
        })
        .map_err(|error| error.to_string())?;
        for place in places {
            found.entry(place).or_default().insert(date);
        }
    }
    Ok(Some(found))
}

/// Whether a place the log kept on `kept` came up on another day less than a
/// week from one of those.
fn came_up_again_that_week(
    name: &str,
    kept: &BTreeSet<String>,
    came_up: &BTreeMap<String, BTreeSet<jiff::civil::Date>>,
) -> bool {
    let place = solstone_core_entity_matching::entity_id_for(
        name,
        Some(solstone_core_entity_matching::PLACE_TYPE),
    );
    let Some(days) = came_up.get(&place) else {
        return false;
    };
    kept.iter()
        .filter_map(|day| solstone_core_time::parse_day(day))
        .any(|kept| {
            days.iter().any(|day| {
                let apart = day.duration_since(kept).as_hours().abs() / 24;
                (1..solstone_core_facets::PLACE_WINDOW_DAYS).contains(&apart)
            })
        })
}

/// Read the span and write what it earns, returning what could not be written.
fn consolidate_span_days(
    journal: &std::path::Path,
    now_ms: i64,
    zone: &jiff::tz::TimeZone,
    today_date: jiff::civil::Date,
    backfill_days: &[(String, bool)],
    enabled_facets: &[String],
    stopped: &dyn Fn() -> bool,
) -> Vec<String> {
    let today_str = solstone_core_time::day_key(today_date);
    let today_str = today_str.as_str();
    let mut failures: Vec<String> = Vec::new();
    let mut read_addresses = BTreeMap::new();
    let mut read_named = BTreeMap::new();
    match solstone_core_facets::aggregate_speculative_facets_with_backfill_until(
        journal,
        today_date,
        solstone_core_facets::FACET_CANDIDATE_MIN_SEGMENTS,
        stopped,
    ) {
        Ok(None) => return failures,
        Ok(Some(candidates)) if candidates.is_empty() => {}
        Ok(Some(candidates)) => {
            if let Err(error) =
                solstone_core_facets::record_facet_candidates(journal, today_str, &candidates)
            {
                failures.push(format!("facet candidates: {error}"));
            }
        }
        Err(error) => failures.push(format!("facet candidates: {error}")),
    }

    let mut owner_forms = SpanOwnerForms::default();
    let mut owner_or_blocked = solstone_core_entity_matching::KindKeys::default();
    let mut polite_guards = solstone_core_entity_matching::PoliteGuards::new();
    // Read owner configs and entities/*/entity.json once across the entire
    // consolidation pass; without owner/blocked exclusions nobody can be
    // promoted safely, so fail closed before reading any facet.
    let mut resolved_identities = if enabled_facets.is_empty() {
        std::collections::HashMap::new()
    } else {
        let (owner_names, owner_emails) =
            match solstone_core_entity::journal_identity_names_and_emails(journal) {
                Ok(pair) => pair,
                Err(error) => {
                    failures.push(format!("journal config: {error}"));
                    return failures;
                }
            };
        for email in owner_emails {
            let owned = owner_or_blocked.of_any();
            owned.add_candidate(&solstone_core_entity_matching::EntityNameCandidate {
                id: None,
                name: email.clone(),
                aka: Vec::new(),
                emails: vec![email],
            });
        }
        let email_aliases = match read_email_owner_aliases_strict(journal) {
            Ok(aliases) => aliases,
            Err(error) => {
                failures.push(format!("email account config: {error}"));
                return failures;
            }
        };
        for alias in email_aliases {
            let owned = owner_or_blocked.of_any();
            owned.add_candidate(&solstone_core_entity_matching::EntityNameCandidate {
                id: None,
                name: alias.clone(),
                aka: Vec::new(),
                emails: vec![alias],
            });
        }
        match solstone_core_entity::every_journal_entity_with_resolved_identities(journal) {
            Ok((entities, resolved_identities)) => {
                // The flat list includes losers. An alias on one of them
                // cannot corroborate a match to the winner with the same ID.
                if entities.len() != resolved_identities.len() {
                    let mut seen = BTreeSet::new();
                    for entity in &entities {
                        if !seen.insert(&entity.id) {
                            owner_forms.collided_ids.insert(entity.id.clone());
                        }
                    }
                }
                polite_guards = solstone_core_entity::polite_guards_from_entities(
                    &entities,
                    owner_names.iter().map(String::as_str),
                );
                for name in owner_names {
                    owner_forms.add_owner(&name);
                    let candidate = solstone_core_entity_matching::EntityNameCandidate {
                        id: None,
                        name,
                        aka: Vec::new(),
                        emails: Vec::new(),
                    };
                    let person = owner_or_blocked.of(Some("Person"));
                    person.add_candidate_with_polite_filter(&candidate, |base| {
                        polite_guards.allows_polite_base(true, true, base)
                    });
                }
                for entity in entities {
                    if solstone_core_entity::is_admissible_person(&entity) {
                        let person = entity.resolution_entity();
                        for form in std::iter::once(&person.name).chain(&person.aka) {
                            if entity.is_principal() {
                                owner_forms.add_owner(form);
                            } else {
                                owner_forms
                                    .others
                                    .entry(
                                        solstone_core_entity_matching::normalize_resolution_query(
                                            form,
                                        ),
                                    )
                                    .or_default()
                                    .insert(entity.id.clone());
                            }
                        }
                    }
                    if entity.is_principal() || entity.is_blocked() {
                        let res = entity.resolution_entity();
                        let name = if res.name.is_empty() {
                            entity.id.clone()
                        } else {
                            res.name
                        };
                        let candidate = solstone_core_entity_matching::EntityNameCandidate {
                            id: res.id.or(Some(entity.id.clone())),
                            name,
                            aka: res.aka,
                            emails: res.emails,
                        };
                        let keys = owner_or_blocked.of(entity.entity_type());
                        if solstone_core_entity::entity_type_is_person(entity.entity_type()) {
                            let is_principal = entity.is_principal();
                            keys.add_candidate_with_polite_filter(&candidate, |base| {
                                polite_guards.allows_polite_base(true, is_principal, base)
                            });
                        } else {
                            keys.add_candidate_without_polite(&candidate);
                        }
                    }
                }
                owner_or_blocked
                    .of(Some("Person"))
                    .leave_to_others(&polite_guards);
                resolved_identities
            }
            Err(error) => {
                failures.push(format!("entities: {error}"));
                return failures;
            }
        }
    };

    #[derive(Default)]
    struct SpanCandidate {
        entity_type: String,
        names: BTreeMap<String, usize>,
        emails: BTreeSet<String>,
        /// Every day it was read as this type, which tells the type.
        read_on: BTreeSet<String>,
        /// What counts toward saving it: for a person or a tool, only where it
        /// was central.
        active_episodes: BTreeSet<(String, String)>,
        days: BTreeSet<String>,
        day_notes: BTreeMap<String, String>,
    }

    impl SpanCandidate {
        fn canonical_name(&self) -> Option<&String> {
            self.names
                .iter()
                .max_by_key(|(n, count)| (n.split_whitespace().count(), **count, n.len()))
                .map(|(n, _)| n)
        }

        /// Add what the same thing was called, came up on and had noted of it
        /// under another type.
        fn absorb(&mut self, other: Self) {
            for (written, count) in other.names {
                *self.names.entry(written).or_default() += count;
            }
            self.read_on.extend(other.read_on);
            self.active_episodes.extend(other.active_episodes);
            self.days.extend(other.days);
            for (day, note) in other.day_notes {
                self.day_notes.entry(day).or_insert(note);
            }
        }

        /// Whether this may be one thing read as several types: an agent, a pet
        /// or a character is a project or a tool on some days and a person on
        /// others. People do share a name with a company, and whoever writes
        /// from an address is a person.
        fn is_read_several_ways(&self) -> bool {
            self.emails.is_empty() && is_person_project_or_tool(&self.entity_type)
        }

        /// Whether what is saved as `name` is this, read as whichever type.
        fn has_name(&self, name: &str, entity_type: &str) -> bool {
            let written = solstone_core_entity_matching::normalize_resolution_query;
            self.is_read_several_ways()
                && is_person_project_or_tool(entity_type)
                && self
                    .canonical_name()
                    .is_some_and(|own| written(own) == written(name))
        }

        /// Whether an entity that its name finds is this.
        fn is(&self, found: &ActiveFacetTarget) -> bool {
            let kind = solstone_core_entity::canonical_entity_type;
            kind(Some(&found.entity_type)) == kind(Some(&self.entity_type))
                || self.has_name(&found.name, &found.entity_type)
        }

        /// The type to save this as: that of the entity in the journal that has
        /// its name, or its own when none does. `None` when two are as near,
        /// since nobody can say which it is.
        fn type_to_save(
            &self,
            journal: &solstone_core_entity::ResolvedEntityIdentities,
        ) -> Option<String> {
            let mut near = BTreeSet::new();
            for (_, identity) in journal.values() {
                let text = |key: &str| {
                    identity
                        .get(key)
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                };
                if self.has_name(text("name"), text("type")) {
                    let kind = solstone_core_entity::canonical_entity_type(Some(text("type")));
                    near.insert((
                        solstone_core_entity_matching::type_distance(
                            Some(&self.entity_type),
                            Some(kind),
                        ),
                        kind,
                    ));
                }
            }
            let mut near = near.into_iter();
            match (near.next(), near.next()) {
                (Some((nearest, _)), Some((next, _))) if nearest == next => None,
                (Some((_, kind)), _) => Some(kind.to_owned()),
                (None, _) => Some(self.entity_type.clone()),
            }
        }
    }

    fn is_person_project_or_tool(entity_type: &str) -> bool {
        matches!(
            solstone_core_entity::canonical_entity_type(Some(entity_type)),
            "Person" | "Project" | "Tool"
        )
    }

    #[derive(Clone)]
    struct ActiveFacetTarget {
        entity_id: String,
        entity_dir: String,
        relationship_dir: String,
        entity_type: String,
        name: String,
    }

    enum ActiveLookup {
        Absent,
        Unique(ActiveFacetTarget),
        Ambiguous,
    }

    /// Which entities answer to a name. A place's name never finds a person,
    /// nor a person's a place, and one that a person and a thing share is each
    /// one's own, so each side has its own keys.
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    enum Side {
        Person,
        Place,
        Other,
    }

    impl Side {
        fn of(entity_type: &str) -> Self {
            if solstone_core_entity::entity_type_is_person(Some(entity_type)) {
                Self::Person
            } else if solstone_core_entity::entity_type_is_place(Some(entity_type)) {
                Self::Place
            } else {
                Self::Other
            }
        }
    }

    type ActiveSlots = std::collections::HashMap<(Side, String), Option<ActiveFacetTarget>>;

    #[derive(Default)]
    struct ActiveFacetIndex {
        by_name: ActiveSlots,
        by_id: ActiveSlots,
        /// Each person's names, by id. Two people's names can have one id.
        people: std::collections::HashMap<String, Vec<String>>,
    }

    impl ActiveFacetIndex {
        fn insert_slot(map: &mut ActiveSlots, key: String, target: &ActiveFacetTarget) {
            if key.is_empty() {
                return;
            }
            match map.entry((Side::of(&target.entity_type), key)) {
                std::collections::hash_map::Entry::Vacant(slot) => {
                    slot.insert(Some(target.clone()));
                }
                std::collections::hash_map::Entry::Occupied(mut slot) => {
                    if let Some(existing) = slot.get()
                        && existing.entity_id != target.entity_id
                    {
                        slot.insert(None);
                    }
                }
            }
        }

        fn insert_name(&mut self, value: &str, target: &ActiveFacetTarget) {
            let key = solstone_core_entity_matching::normalize_resolution_query(value);
            Self::insert_slot(&mut self.by_name, key, target);
        }

        fn insert_email(&mut self, email: &str, target: &ActiveFacetTarget) {
            if email.contains('@') {
                self.insert_name(email, target);
            }
        }

        fn insert_entity(&mut self, target: &ActiveFacetTarget, identity: &Value) {
            Self::insert_slot(&mut self.by_id, target.entity_id.clone(), target);
            let written = solstone_core_entity_matching::normalize_resolution_query;
            Self::insert_slot(&mut self.by_id, written(&target.entity_id), target);
            if Side::of(&target.entity_type) == Side::Person {
                let names = solstone_core_entity::identity_names(identity);
                self.people
                    .insert(target.entity_id.clone(), names.map(str::to_owned).collect());
            }
            if let Some(name) = identity.get("name").and_then(Value::as_str) {
                self.insert_name(name, target);
            }
            for aka in identity
                .get("aka")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                self.insert_name(aka, target);
            }
            for email in identity
                .get("emails")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                self.insert_email(email, target);
            }
        }

        /// Whoever has the name, and only when nobody does, whoever holds an id
        /// it has: an entity keeps its id when it's renamed, and two names can
        /// share one. A person who holds it also has to be one the name can be.
        /// A name's own side comes before the other in each.
        fn lookup(&self, canonical_name: &str, entity_type: &str) -> ActiveLookup {
            use solstone_core_entity_matching::{NameSpelling, SpellingRelation};

            let written = solstone_core_entity_matching::normalize_resolution_query(canonical_name);
            let mut ids =
                solstone_core_entity_matching::ids_for_name(canonical_name, Some(entity_type));
            let names = [written.clone()];
            ids.push(written);
            // A company of a name both a person and a place have is the place's.
            let own_then_other: &[&[Side]] = match Side::of(entity_type) {
                Side::Person => &[&[Side::Person], &[Side::Other]],
                Side::Place => &[&[Side::Place, Side::Other]],
                Side::Other => &[&[Side::Other, Side::Place], &[Side::Person]],
            };
            for sides in own_then_other {
                match Self::lookup_among(&self.by_name, &names, sides, |_| true) {
                    ActiveLookup::Absent => {}
                    found => return found,
                }
            }
            let person =
                (Side::of(entity_type) == Side::Person).then(|| NameSpelling::new(canonical_name));
            let can_be = |target: &ActiveFacetTarget| {
                let (Some(person), Some(names)) = (&person, self.people.get(&target.entity_id))
                else {
                    return true;
                };
                person.to_id_holder(names.iter().map(String::as_str)) == SpellingRelation::Same
            };
            for sides in own_then_other {
                match Self::lookup_among(&self.by_id, &ids, sides, can_be) {
                    ActiveLookup::Absent => {}
                    found => return found,
                }
            }
            ActiveLookup::Absent
        }

        /// Who a correspondent is: whoever holds their address, whatever name they
        /// wrote under, or else whoever has their name.
        fn lookup_correspondent(&self, name: &str, address: &str) -> ActiveLookup {
            let named = self.lookup(name, "Person");
            let key = solstone_core_entity_matching::normalize_resolution_query(address);
            match (self.by_name.get(&(Side::Person, key)), named) {
                (None, named) => named,
                // Several people hold it: only the name can say which.
                (Some(None), ActiveLookup::Absent) => ActiveLookup::Ambiguous,
                (Some(None), named) => named,
                // One person's name and another's address. A thing of that name
                // wrote nothing, so there the address says who did.
                (Some(Some(holder)), ActiveLookup::Unique(target))
                    if target.entity_id != holder.entity_id
                        && Side::of(&target.entity_type) == Side::Person =>
                {
                    ActiveLookup::Ambiguous
                }
                (Some(Some(holder)), _) => ActiveLookup::Unique(holder.clone()),
            }
        }

        fn lookup_among(
            slots: &ActiveSlots,
            keys: &[String],
            sides: &[Side],
            can_be: impl Fn(&ActiveFacetTarget) -> bool,
        ) -> ActiveLookup {
            let mut found: Option<&ActiveFacetTarget> = None;
            for side in sides {
                for key in keys {
                    let Some(entry) = slots.get(&(*side, key.clone())) else {
                        continue;
                    };
                    let Some(target) = entry else {
                        return ActiveLookup::Ambiguous;
                    };
                    if !can_be(target) {
                        continue;
                    }
                    match found {
                        None => found = Some(target),
                        Some(prev) if prev.entity_id == target.entity_id => {}
                        Some(_) => return ActiveLookup::Ambiguous,
                    }
                }
            }
            match found {
                Some(target) => ActiveLookup::Unique(target.clone()),
                None => ActiveLookup::Absent,
            }
        }
    }

    // The history each place came up on. Read once, when a place needs it.
    let mut came_up: Option<BTreeMap<String, BTreeSet<jiff::civil::Date>>> = None;

    let normalized_emails_of = |identity: &Value| -> BTreeSet<String> {
        identity
            .get("emails")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .collect()
    };

    for facet in enabled_facets {
        if stopped() {
            return failures;
        }
        let hides = match solstone_core_facets::hidden_names::facet_hidden_keys(journal, facet) {
            Ok(hides) => hides,
            Err(error) => {
                failures.push(format!("{facet}: {error}"));
                continue;
            }
        };
        let scoped = match solstone_core_facets::list_scoped_facet_entities_with_identities(
            journal,
            facet,
            true,
            true,
            &resolved_identities,
        ) {
            Ok(scoped) => scoped,
            Err(error) => {
                failures.push(format!("{facet}: {error}"));
                continue;
            }
        };
        let mut detached_or_blocked = solstone_core_entity_matching::KindKeys::default();
        let mut active_index = ActiveFacetIndex::default();
        let mut claimed_by_entity: std::collections::HashMap<String, BTreeSet<String>> =
            std::collections::HashMap::new();
        for item in &scoped {
            let strings = |key: &str| -> Vec<String> {
                item.identity
                    .get(key)
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            };
            let item_name = item
                .identity
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let item_aka = strings("aka");
            let item_emails = strings("emails");
            if item.detached || item.blocked {
                let exclusion_name = if item_name.is_empty() {
                    item.entity_id.clone()
                } else {
                    item_name
                };
                let item_type = item
                    .identity
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim();
                let candidate = solstone_core_entity_matching::EntityNameCandidate {
                    id: Some(item.entity_id.clone()),
                    name: exclusion_name,
                    aka: item_aka,
                    emails: item_emails,
                };
                let keys = detached_or_blocked.of(Some(item_type));
                if solstone_core_entity::entity_type_is_person(Some(item_type)) {
                    let is_principal =
                        item.identity.get("is_principal").and_then(Value::as_bool) == Some(true);
                    keys.add_candidate_with_polite_filter(&candidate, |base| {
                        polite_guards.allows_polite_base(true, is_principal, base)
                    });
                } else {
                    keys.add_candidate_without_polite(&candidate);
                }
            } else if solstone_core_entity::is_placeholder_name_or_slug(&item.entity_id)
                || solstone_core_entity::is_placeholder_name_or_slug(&item_name)
            {
                // Legacy placeholder entities never receive span observations,
                // aliases, or emails, and never collide real lookups.
                continue;
            } else {
                let target = ActiveFacetTarget {
                    entity_id: item.entity_id.clone(),
                    entity_dir: item.entity_dir.clone(),
                    relationship_dir: item.relationship_dir.clone(),
                    entity_type: item
                        .identity
                        .get("type")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    name: item_name,
                };
                active_index.insert_entity(&target, &item.identity);
                claimed_by_entity
                    .entry(item.entity_id.clone())
                    .or_default()
                    .extend(normalized_emails_of(&item.identity));
            }
        }

        detached_or_blocked
            .of(Some("Person"))
            .leave_to_others(&polite_guards);

        // A person is one address where an exchange gives one, and one name
        // where none does: two senders who share a display name stay two.
        let mut groups: BTreeMap<(String, String), SpanCandidate> = BTreeMap::new();

        for (day, backfill_only) in backfill_days {
            if stopped() {
                return failures;
            }
            let activities = match solstone_core_facets::load_activity_records_strict(
                journal, facet, day, false,
            ) {
                Ok(activities) => activities,
                Err(error) => {
                    failures.push(format!("{facet} activities {day}: {error}"));
                    Vec::new()
                }
            };
            for act in activities {
                if !*backfill_only {
                    let historical =
                        act.get("stream")
                            .and_then(Value::as_str)
                            .is_some_and(|stream| {
                                solstone_core_segment::stream_arrived_as_history_on_day(
                                    journal, stream, day,
                                )
                            });
                    if !historical {
                        continue;
                    }
                }
                let act_id = act
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or("act")
                    .to_owned();
                let act_summary = act
                    .get("summary")
                    .or_else(|| act.get("title"))
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim()
                    .to_owned();
                let Some(parts) = act.get("participation").and_then(Value::as_array) else {
                    continue;
                };
                let addresses = activity_addresses(journal, day, &act, &mut read_addresses);
                for part in parts.iter().filter_map(Value::as_object) {
                    let Some(name) = part
                        .get("name")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                    else {
                        continue;
                    };
                    let role = part
                        .get("role")
                        .and_then(Value::as_str)
                        .unwrap_or("mentioned");
                    if !matches!(role, "corresponded" | "attendee" | "heard" | "visible") {
                        continue;
                    }
                    // What an older version read from a line that looked
                    // like a mail header, in a note or a document: it was
                    // never an exchange, and counts toward nobody.
                    if part.get("context").and_then(Value::as_str) == Some(HEADER_SCAN_CONTEXT) {
                        continue;
                    }
                    let name_key = solstone_core_facets::hidden_names::hidden_name_key(name);
                    let email = correspondent_address(&addresses, name);
                    let person = solstone_core_entity_matching::NameOf::PERSON;
                    if owner_or_blocked.cover(name, person)
                        || email
                            .as_deref()
                            .is_some_and(|em| owner_or_blocked.cover(em, person))
                        || hides.is_hidden_typed(name, Some("Person"))
                        || detached_or_blocked.cover(name, person)
                        // Someone taken out doesn't come back under another name.
                        || email.as_deref().is_some_and(|em| {
                            detached_or_blocked.cover(em, person)
                                && matches!(
                                    active_index.lookup_correspondent(name, em),
                                    ActiveLookup::Absent
                                )
                        })
                        || solstone_core_entity::is_placeholder_name_or_slug(name)
                        || solstone_core_entity::is_non_entity_person_label(name)
                        || signs_as_a_service(name)
                        || is_bulk_or_automated_actor(name, email.as_deref())
                    {
                        continue;
                    }
                    // An address can veto an observation on an owner-like
                    // spelling. Never group by it or add it to the identity.
                    let email = if owner_forms.is_variant(&name_key) {
                        let ActiveLookup::Unique(target) = active_index.lookup(name, "Person")
                        else {
                            continue;
                        };
                        if !owner_forms.known_as(&name_key, &target.entity_id)
                            || email.as_ref().is_some_and(|address| {
                                !claimed_by_entity
                                    .get(&target.entity_id)
                                    .is_some_and(|held| held.contains(address))
                            })
                        {
                            continue;
                        }
                        None
                    } else {
                        email
                    };
                    let person_key = match &email {
                        Some(address) => format!("<{address}>"),
                        None => name_key,
                    };
                    let entry = groups
                        .entry(("person".to_owned(), person_key))
                        .or_insert_with(|| SpanCandidate {
                            entity_type: "Person".to_owned(),
                            ..Default::default()
                        });
                    *entry.names.entry(name.to_owned()).or_default() += 1;
                    entry.emails.extend(email);
                    entry.read_on.insert(day.clone());
                    entry.active_episodes.insert((day.clone(), act_id.clone()));
                    entry.days.insert(day.clone());
                    let note = part
                        .get("context")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        // What the fill-in wrote for want of a context says
                        // nothing about the person.
                        .filter(|s| {
                            !s.is_empty()
                                && !s.starts_with("Corresponded in ")
                                && *s != "Spoke in recorded conversation."
                        })
                        .map(str::to_owned)
                        .unwrap_or_else(|| act_summary.clone());
                    if !note.is_empty() {
                        entry.day_notes.entry(day.clone()).or_insert(note);
                    }
                }
            }

            let detections =
                match solstone_core_facets::read_detected_entities_strict(journal, facet, day) {
                    Ok(detections) => detections,
                    Err(error) => {
                        failures.push(format!("{facet} entities {day}: {error}"));
                        Vec::new()
                    }
                };
            for (idx, det) in detections.iter().enumerate() {
                // The recordings behind the row. On a day that is only partly
                // history, only those that arrived as history count.
                let folders: Vec<&str> = det
                    .get("segments")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(|origin| row_recording(day, origin))
                    .filter(|(stream, _)| {
                        *backfill_only
                            || stream.is_some_and(|stream| {
                                solstone_core_segment::stream_arrived_as_history_on_day(
                                    journal, stream, day,
                                )
                            })
                    })
                    .map(|(_, folder)| folder)
                    .collect();
                if !*backfill_only && folders.is_empty() {
                    continue;
                }
                let Some(name) = det
                    .get("name")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                else {
                    continue;
                };
                let etype = det.get("type").and_then(Value::as_str).unwrap_or("Person");
                if !solstone_core_entity::is_saved_type(etype) {
                    continue;
                }
                let asked = solstone_core_entity_matching::NameOf::typed(Some(etype));
                if owner_or_blocked.cover(name, asked)
                    || hides.is_hidden_typed(name, Some(etype))
                    || detached_or_blocked.cover(name, asked)
                    || solstone_core_entity::is_placeholder_name_or_slug(name)
                    || (etype == "Person" && solstone_core_entity::is_non_entity_person_label(name))
                    || (etype == "Person" && signs_as_a_service(name))
                    || is_bulk_or_automated_actor(name, None)
                {
                    continue;
                }
                let name_key = solstone_core_facets::hidden_names::hidden_name_key(name);
                // A later attachment in this pass cannot retroactively
                // identify the subject of a surname-only observation.
                if etype == "Person"
                    && owner_forms.is_variant(&name_key)
                    && !matches!(active_index.lookup(name, etype), ActiveLookup::Unique(t) if owner_forms.known_as(&name_key, &t.entity_id))
                {
                    continue;
                }
                // How central it was is in each recording's sense, not on the
                // row. A place needs none.
                let qualifies_episode = etype == "Place" || {
                    let centrality = det
                        .get("centrality")
                        .or_else(|| det.get("level"))
                        .and_then(Value::as_str)
                        .or_else(|| {
                            most_central(journal, day, &folders, name, etype, &mut read_named)
                        })
                        .unwrap_or("medium");
                    match etype {
                        "Person" | "Tool" => centrality == "high",
                        "Company" | "Project" => matches!(centrality, "high" | "medium"),
                        _ => false,
                    }
                };
                let entry = groups
                    .entry((etype.to_ascii_lowercase(), name_key))
                    .or_insert_with(|| SpanCandidate {
                        entity_type: etype.to_owned(),
                        ..Default::default()
                    });
                *entry.names.entry(name.to_owned()).or_default() += 1;
                entry.read_on.insert(day.clone());
                if qualifies_episode {
                    entry
                        .active_episodes
                        .insert((day.clone(), format!("det_{idx}")));
                    entry.days.insert(day.clone());
                }
                // On a partly history day, a live recording may have written
                // the row's description. That is no note on the history.
                let noted = *backfill_only
                    || det
                        .get(solstone_core_facets::DESCRIBED_BY)
                        .and_then(Value::as_str)
                        .is_none_or(|by| {
                            by == solstone_core_facets::DESCRIBED_BY_OWNER
                                || folders.contains(&row_recording(day, by).1)
                        });
                if noted
                    && let Some(desc) = det
                        .get("description")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                {
                    entry.day_notes.insert(day.clone(), desc.to_owned());
                }
            }
        }

        // A business with an address is read as a company on some days and as
        // a place on others. The days count together, toward whichever it was
        // read as on more of them, and a tie is a place's.
        let read_both_ways: Vec<String> = groups
            .keys()
            .filter(|(kind, name)| {
                kind == "place" && groups.contains_key(&("company".to_owned(), name.clone()))
            })
            .map(|(_, name)| name.clone())
            .collect();
        for name in read_both_ways {
            let company = groups.remove(&("company".to_owned(), name.clone()));
            let place = groups.remove(&("place".to_owned(), name.clone()));
            let (Some(company), Some(place)) = (company, place) else {
                continue;
            };
            let (mut most, other) = if company.read_on.len() > place.read_on.len() {
                (company, place)
            } else {
                (place, company)
            };
            most.absorb(other);
            // A place counts however central it was, so one counts the days it
            // was read as a company too.
            if solstone_core_entity::entity_type_is_place(Some(&most.entity_type)) {
                most.days = most.read_on.clone();
            }
            groups.insert((most.entity_type.to_ascii_lowercase(), name), most);
        }

        // A person seen without an address is the one addressed person of
        // that name. Where two addresses carry the name, nothing says which
        // of them it was, and it stays apart from both.
        let mut addressed: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for ((kind, key), cand) in &groups {
            if kind == "person" && key.starts_with('<') {
                for name in cand.names.keys() {
                    addressed
                        .entry(solstone_core_facets::hidden_names::hidden_name_key(name))
                        .or_default()
                        .insert(key.clone());
                }
            }
        }
        for (name_key, keys) in addressed {
            if let (1, Some(key)) = (keys.len(), keys.first())
                && let Some(unaddressed) = groups.remove(&("person".to_owned(), name_key))
                && let Some(person) = groups.get_mut(&("person".to_owned(), key.clone()))
            {
                person.absorb(unaddressed);
            }
        }

        // One thing read as several types is whichever it was on the most days,
        // and only what counts toward that type saves it. Nobody can say when
        // two have as many. Where it is saved here already, each finds it below.
        let mut read_as: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for ((kind, name), cand) in &groups {
            if cand.is_read_several_ways() {
                read_as.entry(name.clone()).or_default().push(kind.clone());
            }
        }
        for (name, kinds) in read_as {
            let is_saved = |kind: &String| {
                let cand = &groups[&(kind.clone(), name.clone())];
                cand.canonical_name().is_some_and(|written| {
                    matches!(
                        active_index.lookup(written, &cand.entity_type),
                        ActiveLookup::Unique(target) if cand.is(&target)
                    )
                })
            };
            if kinds.len() < 2 || kinds.iter().any(is_saved) {
                continue;
            }
            let mut read: Vec<_> = kinds
                .into_iter()
                .filter_map(|kind| groups.remove(&(kind, name.clone())))
                .collect();
            read.sort_by_key(|cand| cand.read_on.len());
            let Some(mut most) = read.pop() else {
                continue;
            };
            if read
                .iter()
                .any(|other| other.read_on.len() == most.read_on.len())
            {
                continue;
            }
            for mut other in read {
                other.days.clear();
                other.active_episodes.clear();
                most.absorb(other);
            }
            groups.insert((most.entity_type.to_ascii_lowercase(), name), most);
        }

        for mut cand in groups.into_values() {
            let Some(canonical_name) = cand.canonical_name().cloned() else {
                continue;
            };
            // A day's note says what happened there, and a place coming up
            // doesn't show that anyone was there. It is saved without them, and
            // without a description.
            let is_place = solstone_core_entity::entity_type_is_place(Some(&cand.entity_type));
            if is_place {
                cand.day_notes.clear();
            }
            // Only a correspondent has an address, and never more than one.
            let lookup = match cand.emails.first() {
                Some(address) => active_index.lookup_correspondent(&canonical_name, address),
                None => active_index.lookup(&canonical_name, &cand.entity_type),
            };
            let meets_promotion = match cand.entity_type.as_str() {
                "Person" => cand.days.len() >= SPAN_PERSON_MIN_DAYS,
                "Company" | "Project" => {
                    cand.active_episodes.len() >= SPAN_ORGANIZATION_MIN_EPISODES
                        && cand.days.len() >= SPAN_ORGANIZATION_MIN_DAYS
                }
                "Place" if cand.days.len() >= SPAN_PLACE_MIN_DAYS => true,
                "Place" if !cand.days.is_empty() && matches!(lookup, ActiveLookup::Absent) => {
                    let came_up = match &mut came_up {
                        Some(came_up) => came_up,
                        unread => match places_through_history(journal, backfill_days, stopped) {
                            Ok(Some(found)) => unread.insert(found),
                            Ok(None) => return failures,
                            Err(error) => {
                                failures.push(format!("places: {error}"));
                                unread.insert(BTreeMap::new())
                            }
                        },
                    };
                    came_up_again_that_week(&canonical_name, &cand.days, came_up)
                }
                "Tool" => {
                    cand.active_episodes.len() >= SPAN_TOOL_MIN_EPISODES
                        && cand.days.len() >= SPAN_TOOL_MIN_DAYS
                }
                _ => false,
            };

            if cand.entity_type == "Person" {
                let key =
                    solstone_core_entity_matching::normalize_resolution_query(&canonical_name);
                if owner_forms.is_variant(&key)
                    && !matches!(&lookup, ActiveLookup::Unique(t) if owner_forms.known_as(&key, &t.entity_id))
                {
                    continue;
                }
            }
            let (target, fresh_identity) = match lookup {
                ActiveLookup::Ambiguous => continue,
                ActiveLookup::Unique(target) => {
                    if !cand.is(&target) {
                        continue;
                    }
                    (target, None)
                }
                ActiveLookup::Absent => {
                    if !meets_promotion {
                        continue;
                    }
                    let Some(entity_type) = cand.type_to_save(&resolved_identities) else {
                        continue;
                    };
                    let latest_desc =
                        cand.day_notes
                            .values()
                            .next_back()
                            .cloned()
                            .unwrap_or_else(|| {
                                if is_place {
                                    return String::new();
                                }
                                format!(
                                    "Recurring {} across journal history.",
                                    entity_type.to_ascii_lowercase()
                                )
                            });
                    match solstone_core_facets::create_or_attach_facet_entity(
                        journal,
                        facet,
                        &entity_type,
                        &canonical_name,
                        &latest_desc,
                    ) {
                        Ok(
                            solstone_core_facets::FacetEntityEnsureOutcome::Created {
                                entity_id,
                                entity_dir,
                                relationship_dir,
                                identity,
                                ..
                            }
                            | solstone_core_facets::FacetEntityEnsureOutcome::Attached {
                                entity_id,
                                entity_dir,
                                relationship_dir,
                                identity,
                                ..
                            },
                        ) => {
                            let target = ActiveFacetTarget {
                                entity_id: entity_id.clone(),
                                entity_dir: entity_dir.clone(),
                                relationship_dir,
                                entity_type: identity
                                    .get("type")
                                    .and_then(Value::as_str)
                                    .unwrap_or_default()
                                    .to_owned(),
                                name: identity
                                    .get("name")
                                    .and_then(Value::as_str)
                                    .unwrap_or_default()
                                    .to_owned(),
                            };
                            resolved_identities.insert(entity_id, (entity_dir, identity.clone()));
                            active_index.insert_entity(&target, &identity);
                            (target, Some(identity))
                        }
                        Ok(solstone_core_facets::FacetEntityEnsureOutcome::AlreadyAttached {
                            entity_id,
                            entity_dir,
                            relationship_dir,
                            identity,
                        }) => {
                            let target = ActiveFacetTarget {
                                entity_id: entity_id.clone(),
                                entity_dir: entity_dir.clone(),
                                relationship_dir,
                                entity_type: identity
                                    .get("type")
                                    .and_then(Value::as_str)
                                    .unwrap_or_default()
                                    .to_owned(),
                                name: identity
                                    .get("name")
                                    .and_then(Value::as_str)
                                    .unwrap_or_default()
                                    .to_owned(),
                            };
                            resolved_identities
                                .insert(entity_id.clone(), (entity_dir, identity.clone()));
                            active_index.insert_entity(&target, &identity);
                            claimed_by_entity
                                .entry(entity_id)
                                .or_insert_with(|| normalized_emails_of(&identity));
                            (target, Some(identity))
                        }
                        Ok(solstone_core_facets::FacetEntityEnsureOutcome::Declined) => continue,
                        Err(error) if entity_write_declined(&error) => continue,
                        Err(error) => {
                            failures.push(format!("{facet}: {error}"));
                            continue;
                        }
                    }
                }
            };

            // An entity is held by id in this facet. Where the one it holds,
            // from before or from this pass, writes from other addresses, this
            // is someone else of the same name or alias: they get no entity,
            // and nothing of theirs is added to the other's.
            if !cand.emails.is_empty()
                && claimed_by_entity
                    .get(&target.entity_id)
                    .is_some_and(|held| !held.is_empty() && held.is_disjoint(&cand.emails))
            {
                continue;
            }
            // Someone attached just now may write from a new address, and keeps the
            // ones they had: mail from those is theirs too.
            let held = claimed_by_entity
                .entry(target.entity_id.clone())
                .or_default();
            held.extend(cand.emails.iter().cloned());
            held.extend(fresh_identity.iter().flat_map(normalized_emails_of));

            let mut incoming = Vec::new();
            for (day, note) in cand
                .day_notes
                .iter()
                .rev()
                .take(SPAN_NOTES_PER_ENTITY)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
            {
                if solstone_core_facets::normalize_observation_content(note).is_empty() {
                    continue;
                }
                incoming.push(solstone_core_facets::IncomingObservationRow {
                    content: note.clone(),
                    observed_at: solstone_core_entity::journal_day_start_ms(day, zone)
                        .unwrap_or(now_ms),
                    source_day: Some(day.clone()),
                    relation: None,
                });
            }
            if !incoming.is_empty() {
                use solstone_core_facets::ObservationWriteError as Refused;
                match solstone_core_facets::apply_observation_change(
                    journal,
                    facet,
                    &target.relationship_dir,
                    solstone_core_facets::ObservationChange::AppendMany {
                        rows: incoming,
                        actor: "model",
                    },
                ) {
                    // An entity merged away or deleted takes no notes.
                    Ok(_) | Err(Refused::Retired { .. } | Refused::EmptyContent) => {}
                    Err(error) => failures.push(format!("{facet}: {error}")),
                }
            }

            let canonical_slug = solstone_core_entity_matching::entity_slug(&canonical_name);
            // A span is consolidated again each time its walk ends, and adding
            // a name reads every identity in the journal four times over: a
            // name the entity already holds (display name or alias) is left
            // alone.
            let current_identity = fresh_identity.or_else(|| {
                solstone_core_entity::read_entity_identity(journal, &target.entity_dir)
                    .ok()
                    .flatten()
                    .map(|identity| identity.value().clone())
            });
            let mut held_names: BTreeSet<String> = current_identity
                .as_ref()
                .map(|identity| {
                    identity
                        .get("name")
                        .and_then(Value::as_str)
                        .into_iter()
                        .chain(
                            identity
                                .get("aka")
                                .and_then(Value::as_array)
                                .into_iter()
                                .flatten()
                                .filter_map(Value::as_str),
                        )
                        .map(solstone_core_entity_matching::normalize_resolution_query)
                        .filter(|value| !value.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            for alias in cand.names.keys() {
                let alias_norm = solstone_core_entity_matching::normalize_resolution_query(alias);
                if alias != &canonical_name
                    && !held_names.contains(&alias_norm)
                    && alias.split_whitespace().count() >= 2
                    && solstone_core_entity_matching::entity_slug(alias) != canonical_slug
                {
                    match solstone_core_facets::add_entity_aka(
                        journal,
                        facet,
                        &target.entity_id,
                        alias,
                        serde_json::json!({}),
                        |_| Ok(()),
                    ) {
                        Ok(aliases) => {
                            held_names.insert(alias_norm);
                            active_index.insert_name(alias, &target);
                            if let Some((_, cached)) =
                                resolved_identities.get_mut(&target.entity_id)
                                && let Some(obj) = cached.as_object_mut()
                            {
                                obj.insert("aka".to_owned(), serde_json::json!(aliases));
                            }
                        }
                        Err(error) if entity_write_declined(&error) => {}
                        Err(error) => failures.push(format!("{facet}: {error}")),
                    }
                }
            }
            if cand.emails.is_empty() {
                continue;
            }
            let saved = (|| -> Result<Option<(Vec<String>, Value)>, String> {
                let _entity_trust = solstone_core_entity::hold_entity_trust_lock(journal)
                    .map_err(|error| error.to_string())?;
                let Some(snapshot) =
                    solstone_core_entity::read_entity_identity(journal, &target.entity_dir)
                        .map_err(|error| error.to_string())?
                else {
                    return Ok(None);
                };
                let mut updated = snapshot.value().clone();
                let Some(obj) = updated.as_object_mut() else {
                    return Ok(None);
                };
                let mut emails: BTreeSet<String> = obj
                    .get("emails")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(|s| s.trim().to_lowercase())
                    .collect();
                let added: Vec<String> = cand
                    .emails
                    .iter()
                    .filter(|email| emails.insert((*email).clone()))
                    .cloned()
                    .collect();
                if added.is_empty() {
                    return Ok(None);
                }
                obj.insert(
                    "emails".to_owned(),
                    Value::Array(emails.into_iter().map(Value::String).collect()),
                );
                use solstone_core_entity::EntityWriteError as Refused;
                match solstone_core_entity::save_entity_identity(
                    journal,
                    &target.entity_id,
                    &updated,
                    None,
                ) {
                    Ok(_) => Ok(Some((added, updated))),
                    Err(
                        Refused::EntityHidden { .. }
                        | Refused::IdentityMerged { .. }
                        | Refused::IdentityDeleted { .. },
                    ) => Ok(None),
                    Err(error) => Err(error.to_string()),
                }
            })();
            match saved {
                Ok(Some((added, updated))) => {
                    for email in &added {
                        active_index.insert_email(email, &target);
                    }
                    resolved_identities.insert(
                        target.entity_id.clone(),
                        (target.entity_dir.clone(), updated),
                    );
                }
                Ok(None) => {}
                Err(error) => failures.push(format!("{facet}: {error}")),
            }
        }
    }

    failures
}

/// End a stream's live activities after the supervisor's idle window.
///
/// Capture that simply stops (a locked screen, a sleeping machine) produces no
/// idle segment, so nothing else ends the last activity until capture resumes
/// or the day's run replays it. The close applies only while `segment` is
/// still the last one its stream's state machine saw: a newer segment owns the
/// activity from there, and a segment not yet thought about would reopen it.
pub(crate) fn close_idle_activities(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    segment: &str,
    stream: Option<&str>,
    max_concurrency: i64,
    skip_activity_prompts: bool,
) -> Result<(), String> {
    let Some(segment_dir) = resolve_segment_dir(
        context.locale(),
        &context.journal,
        &context.day,
        segment,
        stream,
    )?
    else {
        return Ok(());
    };
    let stream = named_stream(&segment_dir, &context.day);
    let mut talents = Vec::new();
    let mut errors = Vec::new();
    // Segments the live tail left waiting for an earlier one that never got
    // its Sense are applied first, so the stream's real last segment is the
    // one this flush closes.
    let waiting = {
        let _turn = state_turn(context, stream);
        let machine = ActivityStateMachine::hydrate(Some(&context.journal), stream);
        plan_live_step(context, &machine, segment, stream, false)
    };
    let waiting = waiting.unwrap_or_else(|error| {
        errors.push(error);
        LiveStep::Late
    });
    if let LiveStep::Advance(keys) = waiting
        && let Err(error) = replay_activity_state_selected(
            context,
            log,
            &keys
                .into_iter()
                .map(|key| (key, Some(stream_coordinate(&segment_dir, &context.day))))
                .collect::<Vec<_>>(),
            false,
            max_concurrency,
            skip_activity_prompts,
            true,
            None,
        )
    {
        errors.push(error.message);
    }
    // Whether `segment` is still the stream's last: only then is the stream idle.
    let mut idle = false;
    'close: {
        // The flush runs in its own queue partition, so a live segment on
        // this stream may be advancing the same state right now.
        let _turn = state_turn(context, stream);
        let mut machine = ActivityStateMachine::hydrate(Some(&context.journal), stream);
        #[cfg(test)]
        state_probe::at(&context.journal, "hydrated");
        if machine.last_segment_key() != Some(segment)
            || machine.last_segment_day() != Some(context.day.as_str())
        {
            break 'close;
        }
        idle = true;
        let changes = machine.close_active(segment, context.now_ms);
        if changes.is_empty() {
            break 'close;
        }
        let day = context.day.clone();
        let published = if crate::settle::defers(stream, false) {
            crate::settle::note(context, stream.unwrap_or(DEFAULT_STREAM), &[day.as_str()])
                .map_err(ActivityFailure::from)
        } else {
            let mut backfill_cache = BackfillDefaultsCache::default();
            publish_ended_activities(
                context,
                log,
                segment,
                &day,
                stream,
                changes,
                &machine.completed_activities(),
                false,
                skip_activity_prompts,
                &mut talents,
                &mut backfill_cache,
                None,
            )
        };
        let held = published.as_ref().is_err_and(|failure| failure.held);
        if let Err(failure) = published {
            errors.push(failure.message);
        }
        #[cfg(test)]
        state_probe::at(&context.journal, "published");
        // An activity that could not be written stays open in the saved state,
        // so the stream's next segment or flush ends it again.
        if !held && let Err(error) = persist_activity_state(context, stream, &machine) {
            errors.push(solstone_core_cli_copy::display_for(
                context.locale(),
                "journal.cli.think.activity.state",
                [("error", &(error))],
            ));
        }
    }
    if let Err(error) = run_activity_talents(context, log, talents, false, max_concurrency) {
        errors.push(error);
    }
    if crate::settle::defers(stream, false)
        && let Err(error) = crate::settle::check(
            context,
            log,
            stream.unwrap_or(DEFAULT_STREAM),
            idle,
            skip_activity_prompts,
            max_concurrency,
        )
    {
        errors.push(error);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

/// How long a writer waits for a stream's activity-state turn. A holder keeps
/// it only to read, advance, publish and save that state, never while a talent
/// runs.
const STATE_TURN_WAIT: Duration = Duration::from_secs(60);

/// Take one stream's activity-state turn, shared by every process on this
/// journal. Live segment thinking and the idle flush run in different queue
/// partitions; without the turn, either could write back a snapshot the other
/// had already replaced and lose what the other started or ended.
///
/// A turn that can't be taken, whether it times out or its lock file can't
/// be made, is not fatal: the step goes ahead unserialized, as every step did
/// before turns existed. Giving up would drop this segment's update for
/// certain; going ahead loses it only if the holder is still writing.
fn state_turn(context: &ThinkContext, stream: Option<&str>) -> Option<FileLock> {
    #[cfg(test)]
    state_probe::at(&context.journal, "turn");
    match hold_lock(
        activity_state_path(&context.journal, stream),
        LockOptions {
            timeout: STATE_TURN_WAIT,
            ..LockOptions::default()
        },
    ) {
        Ok(turn) => Some(turn),
        Err(error) => {
            #[cfg(test)]
            state_probe::at(&context.journal, "unguarded");
            log::warn!(
                "{}",
                solstone_core_cli_copy::display_for(
                    context.locale(),
                    "journal.cli.think.log.activity.turn",
                    [
                        ("stream", &stream.unwrap_or(DEFAULT_STREAM)),
                        (
                            "error",
                            &solstone_core_journal_io::cli_diagnostics::lock_detail(
                                context.locale(),
                                &error
                            )
                        )
                    ]
                )
            );
            None
        }
    }
}

/// A test's view of the points where one stream's live state is read and
/// guarded, so it can run a competing writer at an exact moment.
#[cfg(test)]
pub(crate) mod state_probe {
    use std::path::Path;
    use std::sync::{Arc, Mutex};

    type Probe = Arc<dyn Fn(&Path, &str) + Send + Sync>;

    static PROBE: Mutex<Option<Probe>> = Mutex::new(None);

    pub(crate) fn install(probe: Option<Probe>) {
        *PROBE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = probe;
    }

    pub(crate) fn at(journal: &Path, point: &str) {
        let probe = PROBE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone();
        if let Some(probe) = probe {
            probe(journal, point);
        }
    }
}

fn persist_activity_state(
    context: &ThinkContext,
    stream: Option<&str>,
    machine: &ActivityStateMachine,
) -> Result<(), String> {
    context.checkpoint()?;
    let path = activity_state_path(&context.journal, stream);
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    let bytes = serde_json::to_vec(&machine.snapshot()).map_err(|error| error.to_string())?;
    context.checkpoint()?;
    atomic_replace(&path, &bytes, AtomicWriteOptions::default())
        .map_err(|error| error.to_string())?;
    if machine.adopted_shared() {
        context.checkpoint()?;
        match std::fs::remove_file(context.journal.join(SHARED_ACTIVITY_STATE)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                return Err(error.to_string());
            }
            _ => {}
        }
    }
    Ok(())
}

/// A published activity whose talent work is recorded and still to run,
/// with the claim that keeps other runs off it until it does.
pub(crate) struct EndedActivity {
    day: String,
    facet: String,
    id: String,
    claim: Option<FileLock>,
}

impl EndedActivity {
    pub(crate) fn day(&self) -> &str {
        &self.day
    }
}

/// Append each ended activity's record and record its talent work, without
/// running any of it. Both writes are idempotent, so publishing an activity
/// again finds it already there.
#[allow(clippy::too_many_arguments)]
fn publish_ended_activities(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    segment: &str,
    routing_day: &str,
    stream: Option<&str>,
    changes: Vec<Value>,
    completed: &[Value],
    refresh: bool,
    skip_activity_prompts: bool,
    talents: &mut Vec<EndedActivity>,
    backfill_cache: &mut BackfillDefaultsCache,
    mut pending_photo_sync: Option<&mut PendingPhotoFacetSync>,
) -> Result<(), ActivityFailure> {
    let mut failures = Vec::new();
    let mut held = false;
    // Nothing can be written under a facet that is gone, so that activity is
    // reported and let go: waiting for it would stop its stream for good.
    let mut fail = |facet: &str, message: String| {
        held |= !facet_is_gone(&context.journal, facet);
        failures.push(message);
    };
    for change in changes {
        if change.get("state").and_then(Value::as_str) != Some("ended") {
            continue;
        }
        let Some(id) = change.get("id").and_then(Value::as_str) else {
            continue;
        };
        let Some(facet) = change.get("facet").and_then(Value::as_str) else {
            continue;
        };
        let Some(mut record) = completed.iter().rev().find_map(|record| {
            (record.get("id").and_then(Value::as_str) == Some(id)
                && record.get("facet").and_then(Value::as_str) == Some(facet))
            .then(|| record.as_object().cloned())
            .flatten()
        }) else {
            continue;
        };
        let coordinate = stream.unwrap_or(DEFAULT_STREAM);
        if crate::settle::keep_session_destination(
            &context.journal,
            routing_day,
            coordinate,
            &mut record,
        )? {
            let day_context = activity_context(context, routing_day)?;
            let last = record["segments"]
                .as_array()
                .and_then(|keys| keys.last())
                .and_then(Value::as_str)
                .unwrap_or(segment)
                .to_owned();
            let facet = record
                .get("facet")
                .and_then(Value::as_str)
                .unwrap_or(facet)
                .to_owned();
            if let Err(error) = crate::settle::publish(
                &day_context,
                log,
                coordinate,
                &last,
                &Value::Object(record),
                skip_activity_prompts,
                talents,
            ) {
                fail(&facet, error);
            }
            continue;
        }
        let destination = record
            .get("facet")
            .and_then(Value::as_str)
            .unwrap_or(facet)
            .to_owned();
        let facet = destination.as_str();
        log.log(
            "activity.detected",
            context.now_ms,
            activity_event(
                context,
                segment,
                routing_day,
                Map::from_iter([
                    ("activity".to_owned(), Value::String(id.to_owned())),
                    ("facet".to_owned(), Value::String(facet.to_owned())),
                    ("state".to_owned(), Value::String("ended".to_owned())),
                ]),
            ),
        );
        // The record names the stream its segments sit in, so whatever reads
        // them later finds this stream's and never another's with the same key.
        if let Some(stream) = stream {
            record.insert("stream".to_owned(), Value::String(stream.to_owned()));
            if solstone_core_segment::is_backfill_stream(&context.journal, stream) {
                populate_backfill_activity_defaults_with_cache(
                    &context.journal,
                    routing_day,
                    facet,
                    stream,
                    &mut record,
                    backfill_cache,
                );
            }
        }
        let written = match append_own_activity_with_photo_sync(
            context,
            facet,
            routing_day,
            &mut record,
            pending_photo_sync.as_deref_mut(),
        ) {
            Ok(OwnAppend::Written) => true,
            Ok(OwnAppend::AlreadyExists) => false,
            // Nothing was written, so there is nothing to publish or run.
            Ok(OwnAppend::Skipped) => continue,
            Err(error) => {
                log.log(
                    "activity.persist_failed",
                    context.now_ms,
                    activity_event(
                        context,
                        segment,
                        routing_day,
                        Map::from_iter([
                            ("activity".to_owned(), Value::String(id.to_owned())),
                            ("facet".to_owned(), Value::String(facet.to_owned())),
                            ("error".to_owned(), Value::String(error.to_string())),
                        ]),
                    ),
                );
                fail(facet, format!("{facet}/{id}: {error}"));
                continue;
            }
        };
        if let Err(failure) = record_publication(
            context,
            log,
            segment,
            routing_day,
            facet,
            &record,
            id,
            written,
            refresh,
            skip_activity_prompts,
            talents,
        ) {
            fail(facet, failure);
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(ActivityFailure {
            message: solstone_core_cli_copy::display_for(
                context.locale(),
                "journal.cli.think.activity.work.pending",
                [("failures", &(failures.join(", ")))],
            ),
            held,
        })
    }
}

/// Log a written activity and record its talent work, without running any
/// of it. Every publisher ends here once the record store holds the activity.
#[allow(clippy::too_many_arguments)]
pub(crate) fn record_publication(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    segment: &str,
    routing_day: &str,
    facet: &str,
    record: &Map<String, Value>,
    fallback_id: &str,
    written: bool,
    refresh: bool,
    skip_activity_prompts: bool,
    talents: &mut Vec<EndedActivity>,
) -> Result<(), String> {
    context.checkpoint()?;
    // The ID it was published under: its own when another stream's
    // activity already held the one its type and first segment make.
    let published_id = record
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or(fallback_id)
        .to_owned();
    let id = published_id.as_str();
    log.log(
        "activity.persisted",
        context.now_ms,
        activity_event(
            context,
            segment,
            routing_day,
            Map::from_iter([
                ("activity".to_owned(), Value::String(id.to_owned())),
                ("facet".to_owned(), Value::String(facet.to_owned())),
            ]),
        ),
    );
    if skip_activity_prompts {
        log.log(
            "activity.prompts_skipped",
            context.now_ms,
            activity_event(
                context,
                segment,
                routing_day,
                Map::from_iter([
                    ("activity".to_owned(), Value::String(id.to_owned())),
                    ("facet".to_owned(), Value::String(facet.to_owned())),
                    (
                        "reason".to_owned(),
                        Value::String("--no-activity-prompts".to_owned()),
                    ),
                ]),
            ),
        );
        return Ok(());
    }
    let (changed, _) = activity_input_changed(context, routing_day, facet, id, record);
    if !(written || refresh || changed) {
        log.log(
            "activity.unchanged",
            context.now_ms,
            activity_event(
                context,
                segment,
                routing_day,
                Map::from_iter([("activity".to_owned(), Value::String(id.to_owned()))]),
            ),
        );
        return Ok(());
    }
    let enqueued = activity_context(context, routing_day)
        .and_then(|day_context| crate::activity::enqueue(&day_context, id, facet, refresh));
    match enqueued {
        Ok(claim) => {
            talents.push(EndedActivity {
                day: routing_day.to_owned(),
                facet: facet.to_owned(),
                id: id.to_owned(),
                claim,
            });
            Ok(())
        }
        Err(error) => Err(format!("{facet}/{id}: {error}")),
    }
}

/// Record talent work again for a written activity whose input has changed
/// since its talents last ran, as publishing it again would.
pub(crate) fn rethink_if_input_changed(
    context: &ThinkContext,
    routing_day: &str,
    facet: &str,
    record: &Map<String, Value>,
    talents: &mut Vec<EndedActivity>,
) -> Result<(), String> {
    let Some(id) = record.get("id").and_then(Value::as_str) else {
        return Ok(());
    };
    let (changed, _) = activity_input_changed(context, routing_day, facet, id, record);
    if !changed {
        return Ok(());
    }
    let claim = activity_context(context, routing_day)
        .and_then(|day_context| crate::activity::enqueue(&day_context, id, facet, false))
        .map_err(|error| format!("{facet}/{id}: {error}"))?;
    talents.push(EndedActivity {
        day: routing_day.to_owned(),
        facet: facet.to_owned(),
        id: id.to_owned(),
        claim,
    });
    Ok(())
}

/// Record the talent work of a settled activity that has none: the check that
/// wrote the activity stopped before queuing it. Work already on record belongs
/// to its own retry.
pub(crate) fn queue_missing_talents(
    context: &ThinkContext,
    facet: &str,
    record: &Map<String, Value>,
    talents: &mut Vec<EndedActivity>,
) -> Result<(), String> {
    let Some(id) = record.get("id").and_then(Value::as_str) else {
        return Ok(());
    };
    // The work first: a run that ends in between has left its provenance.
    if !record.contains_key("settled_at")
        || crate::activity_work::has_work_record(context, facet, id)?
        || read_activity_provenance(context, &context.day, facet, id).is_some()
    {
        return Ok(());
    }
    let claim = crate::activity::enqueue(context, id, facet, false)
        .map_err(|error| format!("{facet}/{id}: {error}"))?;
    if claim.is_some() {
        talents.push(EndedActivity {
            day: context.day.clone(),
            facet: facet.to_owned(),
            id: id.to_owned(),
            claim,
        });
    }
    Ok(())
}

/// What appending an ended activity did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OwnAppend {
    Written,
    AlreadyExists,
    /// Not appended, and not an error: the activity is in a stream whose
    /// records thinking no longer writes.
    Skipped,
}

/// Append an ended activity, giving it its own ID when another stream's
/// activity already holds the one its type and first segment make.
///
/// An activity in Strava's stream is never appended. A Strava tile is body
/// data, so its record comes from the import and never from thinking; an
/// activity left open there from before is closed with no record.
///
/// Two streams starting the same type in the same facet on segments with the
/// same key (capture clients that align segments to the clock do this) would
/// otherwise share `{type}_{since}`, and the second would be dropped as
/// already written. The second takes `{type}_{stream}_{since}` instead. A held
/// record that names no stream may be an older record of this very stream, so
/// it is taken as the same activity, as before; a record of ours with no
/// stream sits directly under the day and takes that layout's name. The choice
/// holds on every later publish, because the first record stays where it is.
pub(crate) fn append_own_activity(
    context: &ThinkContext,
    facet: &str,
    day: &str,
    record: &mut Map<String, Value>,
) -> Result<OwnAppend, ActivityRecordStoreError> {
    append_own_activity_with_photo_sync(context, facet, day, record, None)
}

fn append_own_activity_with_photo_sync(
    context: &ThinkContext,
    facet: &str,
    day: &str,
    record: &mut Map<String, Value>,
    mut pending_photo_sync: Option<&mut PendingPhotoFacetSync>,
) -> Result<OwnAppend, ActivityRecordStoreError> {
    if record.get("stream").and_then(Value::as_str) == Some(STRAVA_STREAM) {
        return Ok(OwnAppend::Skipped);
    }
    let journal = &context.journal;
    // A run's activity can hold a segment that went to the trash while it was
    // open: it is published from the segments still in the journal, or not at
    // all. With every segment there it is published as it is.
    match solstone_core_system::activity_state::rederive(journal, day, record) {
        solstone_core_system::activity_state::Rederived::Unchanged => {}
        solstone_core_system::activity_state::Rederived::Changed(next) => *record = next,
        solstone_core_system::activity_state::Rederived::Removed => {
            return Ok(OwnAppend::Skipped);
        }
    }
    solstone_core_talent_runtime::participation::mark_visual_input(journal, day, record);
    let outcome = if let Some(pending) = pending_photo_sync.as_deref_mut() {
        append_activity_record_checked_deferring_photo_sync(
            journal,
            facet,
            day,
            record.clone(),
            pending,
            || context.checkpoint(),
        )?
    } else {
        append_activity_record_checked(journal, facet, day, record.clone(), || {
            context.checkpoint()
        })?
    };
    let own = |outcome: AppendOutcome| match outcome {
        AppendOutcome::Written(_) => OwnAppend::Written,
        AppendOutcome::AlreadyExists => OwnAppend::AlreadyExists,
    };
    if !matches!(outcome, AppendOutcome::AlreadyExists) {
        return Ok(own(outcome));
    }
    let outcome = own(outcome);
    let (Some(id), Some(activity)) = (
        record.get("id").and_then(Value::as_str),
        record.get("activity").and_then(Value::as_str),
    ) else {
        return Ok(outcome);
    };
    let stream = record
        .get("stream")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_STREAM);
    let Some(since) = id.strip_prefix(&format!("{activity}_")) else {
        return Ok(outcome);
    };
    let safe_name = !stream.is_empty()
        && !stream.starts_with('.')
        && stream
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if !safe_name {
        return Ok(outcome);
    }
    let held_by_another_stream = get_activity_record(journal, facet, day, id)?
        .and_then(|held| {
            held.get("stream")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .is_some_and(|held| held != stream);
    if !held_by_another_stream {
        return Ok(outcome);
    }
    let own_id = format!("{activity}_{stream}_{since}");
    record.insert("id".to_owned(), Value::String(own_id));
    let retry_outcome = if let Some(pending) = pending_photo_sync {
        append_activity_record_checked_deferring_photo_sync(
            journal,
            facet,
            day,
            record.clone(),
            pending,
            || context.checkpoint(),
        )
    } else {
        append_activity_record_checked(journal, facet, day, record.clone(), || context.checkpoint())
    };
    retry_outcome.map(own)
}

/// Run the talents of activities [`publish_ended_activities`] recorded. A run
/// stopped partway leaves the rest to the retry drain.
pub(crate) fn run_activity_talents(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    talents: Vec<EndedActivity>,
    refresh: bool,
    max_concurrency: i64,
) -> Result<(), String> {
    let mut failures = Vec::new();
    for EndedActivity {
        day,
        facet,
        id,
        claim,
    } in talents
    {
        let result = activity_context(context, &day).and_then(|day_context| {
            crate::activity::run_held(
                &day_context,
                log,
                &id,
                &facet,
                refresh,
                false,
                max_concurrency,
                claim,
            )
        });
        match result {
            Ok(result) if result.failed != 0 => {
                match crate::activity_work::has_persisted_disposition(
                    &context.journal,
                    &day,
                    &facet,
                    &id,
                ) {
                    Ok(true) => {}
                    Ok(false) => failures.extend(
                        result
                            .failed_names
                            .into_iter()
                            .map(|line| line.terminal.unwrap_or(line.source)),
                    ),
                    Err(error) => failures.push(format!("{facet}/{id}: {error}")),
                }
            }
            Ok(_) => {}
            Err(error) => failures.push(format!("{facet}/{id}: {error}")),
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(solstone_core_cli_copy::display_for(
            context.locale(),
            "journal.cli.think.activity.work.pending",
            [("failures", &(failures.join(", ")))],
        ))
    }
}

/// An activity's lifecycle event. An activity can end in a segment from the
/// next day; its events use the same source day as its record and talents,
/// and keep the triggering segment's day separately.
pub(crate) fn activity_event(
    context: &ThinkContext,
    segment: &str,
    routing_day: &str,
    fields: Map<String, Value>,
) -> Map<String, Value> {
    let mut event = segment_event(context, segment, None, fields);
    event.insert("day".to_owned(), Value::String(routing_day.to_owned()));
    event.insert("segment_day".to_owned(), Value::String(context.day.clone()));
    event
}

/// The context an activity's talents run in: the day its record is filed
/// under, with this run's boundaries and clock.
pub(crate) fn activity_context(context: &ThinkContext, day: &str) -> Result<ThinkContext, String> {
    if let Some(lease) = &context.rebuild
        && day != lease.day
    {
        solstone_core_system::work_intent::update_rebuild(
            &context.journal,
            &lease.day,
            &lease.id,
            &|| context.checkpoint(),
            |progress| {
                progress.activity_days.insert(day.to_owned());
                Ok(())
            },
        )?;
    }
    let mut day_context = context.clone();
    day_context.day = day.to_owned();
    day_context.day_dir = context.journal.join("chronicle").join(day);
    day_context.retry = None;
    Ok(day_context)
}

/// Whether an activity's input changed since its talents last ran: its input
/// fingerprint, or the speech view they were told who spoke by.
pub(crate) fn activity_input_changed(
    context: &ThinkContext,
    routing_day: &str,
    facet: &str,
    activity_id: &str,
    record: &Map<String, Value>,
) -> (bool, Option<String>) {
    let input_hash = compute_activity_input_hash(context, routing_day, record);
    let Some(input_hash) = input_hash else {
        return (true, None);
    };
    let stored = read_activity_provenance(context, routing_day, facet, activity_id);
    let stored = |key: &str| {
        stored
            .as_ref()
            .and_then(|value| value.get(key))
            .and_then(Value::as_str)
    };
    let changed = stored("input_hash") != Some(&input_hash)
        || speech_view_changed(
            stored("speech_view"),
            &current_speech_view(context, routing_day, record),
        );
    (changed, Some(input_hash))
}

/// An activity's speech view as it reads now: `None` when it holds no
/// speech, an error when it can't be read.
pub(crate) type SpeechView = std::io::Result<Option<String>>;

/// The speech view of an activity record filed under `day`.
pub(crate) fn current_speech_view(
    context: &ThinkContext,
    day: &str,
    record: &Map<String, Value>,
) -> SpeechView {
    // Names that can't be read leave the view unknown, never empty.
    let voices = context
        .voice_names()
        .map_err(|error| std::io::Error::other(error.to_owned()))?;
    solstone_core_transcripts::speech_view(&context.journal, day, record, voices)
}

/// Whether the speech view talents last read differs from the current one.
/// Only a view known on both sides can differ: one stored before views were
/// kept, or a current one that can't be read, is unchanged, so a transient
/// error never runs the talents again.
pub(crate) fn speech_view_changed(stored: Option<&str>, current: &SpeechView) -> bool {
    matches!((stored, current), (Some(stored), Ok(current)) if current.as_deref() != Some(stored))
}

/// An activity's input provenance, as written when its talents last ran.
pub(crate) fn read_activity_provenance(
    context: &ThinkContext,
    day: &str,
    facet: &str,
    activity_id: &str,
) -> Option<Value> {
    let path = activity_provenance_path(context, day, facet, activity_id);
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub(crate) fn compute_activity_input_hash(
    context: &ThinkContext,
    day: &str,
    record: &Map<String, Value>,
) -> Option<String> {
    solstone_core_system::work_retry::input::activity_hash(&context.journal, day, record)
}

pub(crate) fn activity_provenance_path(
    context: &ThinkContext,
    day: &str,
    facet: &str,
    activity_id: &str,
) -> std::path::PathBuf {
    solstone_core_system::activity_provenance::input_path(&context.journal, day, facet, activity_id)
}

/// Record what an activity's talents ran on: its input fingerprint and, when
/// known, the speech view they read.
pub(crate) fn write_activity_provenance(
    context: &ThinkContext,
    day: &str,
    facet: &str,
    activity_id: &str,
    input_hash: &str,
    speech_view: Option<&str>,
) -> Result<(), String> {
    context.checkpoint()?;
    let path = activity_provenance_path(context, day, facet, activity_id);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let mut provenance = serde_json::json!({"schema_version":1,"facet":facet,"activity_id":activity_id,"input_hash":input_hash});
    if let Some(view) = speech_view {
        provenance["speech_view"] = Value::String(view.to_owned());
    }
    let bytes = serde_json::to_vec(&provenance).map_err(|error| error.to_string())?;
    context.checkpoint()?;
    atomic_replace(&path, &bytes, AtomicWriteOptions::default()).map_err(|error| error.to_string())
}

fn log_use_terminal(
    log: &mut RunLogWriter,
    context: &ThinkContext,
    segment: &str,
    stream: Option<&str>,
    item: &PendingUse,
    outcome: DrainOutcome,
) {
    if let Err(error) = context.checkpoint() {
        log.remember_error(error);
        return;
    }
    let (event, state, carried_cause) = match &outcome {
        DrainOutcome::Finish => ("talent.complete", "finish", None),
        DrainOutcome::Fail { state, cause } => ("talent.fail", *state, cause.clone()),
    };
    let mut fields = segment_event(
        context,
        segment,
        stream,
        Map::from_iter([
            ("name".to_owned(), Value::String(item.name.clone())),
            ("use_id".to_owned(), Value::String(item.use_id.clone())),
            ("state".to_owned(), Value::String(state.to_owned())),
        ]),
    );
    // Segment mode dropped the cause that `log_daily_terminal` already records: the
    // durable record carried only `state`, so `wait_failed` and `error` reached an
    // operator with no way to tell a blocked runtime from a dead socket. The cause is
    // known here — `failure_cause` reads the same use log the daily path consults — so
    // record it under the same `reason_code` key rather than leaving the state to stand
    // in for a reason it does not carry.
    if matches!(outcome, DrainOutcome::Finish)
        && !SEGMENT_FLOOR_TALENTS.contains(&item.name.as_str())
        && let Some(directory) = find_segment_dir(&context.journal, &context.day, segment, stream)
    {
        // A held talent that finished, by its retry or after its input
        // changed, is no longer set aside. Floor talents settle in the writer.
        let unit = segment_talent_unit(context, &directory, segment, stream, &item.name);
        if let Ok(id) = unit.id()
            && solstone_core_system::work_retry::read(&context.journal, &id)
                .is_ok_and(|record| record.is_some_and(|record| record.held))
            && let Err(error) = solstone_core_system::work_retry::reconcile_accepted_checked(
                &context.journal,
                &unit,
                &|| context.checkpoint(),
            )
        {
            log::warn!(
                "{}",
                solstone_core_cli_copy::display_for(
                    context.locale(),
                    "journal.cli.think.log.held.release",
                    [
                        ("name", &item.name),
                        ("segment", &segment),
                        ("error", &error)
                    ]
                )
            );
            log.remember_diagnostic(solstone_core_cli_copy::Diagnostic::new(
                "journal.cli.think.log.reconciliation",
                [("error", &(error))],
            ));
            return;
        }
    }
    if let Some(reason_code) = carried_cause {
        fields.insert("reason_code".to_owned(), Value::String(reason_code));
        // Same gap as daily mode's log_daily_failure: reason_code alone drops whatever
        // else the worker's terminal error carried (e.g. schema_validation's per-field
        // violations).
        if let Some(detail) = use_log_failure_detail(&context.journal, &item.use_id) {
            fields.insert("detail".to_owned(), detail);
        }
    }
    log.log_checked(event, context.event_now_ms(), fields, &|| {
        context.checkpoint()
    });
}

fn log_dispatch(
    log: &mut RunLogWriter,
    context: &ThinkContext,
    segment: &str,
    stream: Option<&str>,
    item: &PendingUse,
) {
    let fields = segment_event(
        context,
        segment,
        stream,
        Map::from_iter([
            ("name".to_owned(), Value::String(item.name.clone())),
            ("use_id".to_owned(), Value::String(item.use_id.clone())),
        ]),
    );
    let event_ms = context.event_now_ms();
    write_dispatch_event(&context.journal, log, event_ms, fields);
}

pub(super) fn write_dispatch_event(
    journal: &std::path::Path,
    log: &mut RunLogWriter,
    event_ms: i64,
    fields: Map<String, Value>,
) -> bool {
    let emitted = helpers::emit(journal, event_ms, "talent_started", fields.clone());
    log.log("talent.dispatch", event_ms, fields);
    emitted
}

fn merge(into: &mut ModeResult, from: ModeResult) {
    merge_mode_result(into, from);
}

fn log_skip(
    log: &mut RunLogWriter,
    context: &ThinkContext,
    name: &str,
    segment: &str,
    reason: &str,
    stream: Option<&str>,
) {
    let mut fields = Map::from_iter([
        ("mode".to_owned(), Value::String("segment".to_owned())),
        ("day".to_owned(), Value::String(context.day.clone())),
        ("segment".to_owned(), Value::String(segment.to_owned())),
        ("name".to_owned(), Value::String(name.to_owned())),
        ("reason".to_owned(), Value::String(reason.to_owned())),
    ]);
    if let Some(stream) = stream {
        fields.insert("stream".to_owned(), Value::String(stream.to_owned()));
    }
    log.log("talent.skip", context.event_now_ms(), fields);
}
fn log_sense(
    log: &mut RunLogWriter,
    context: &ThinkContext,
    segment: &str,
    density: &str,
    stream: Option<&str>,
) {
    let mut fields = Map::from_iter([
        ("mode".to_owned(), Value::String("segment".to_owned())),
        ("day".to_owned(), Value::String(context.day.clone())),
        ("segment".to_owned(), Value::String(segment.to_owned())),
        ("density".to_owned(), Value::String(density.to_owned())),
    ]);
    if let Some(stream) = stream {
        fields.insert("stream".to_owned(), Value::String(stream.to_owned()));
    }
    log.log("sense.complete", context.event_now_ms(), fields);
}
fn log_change(
    log: &mut RunLogWriter,
    context: &ThinkContext,
    segment: &str,
    change: &str,
    stream: Option<&str>,
) {
    let mut fields = Map::from_iter([
        ("mode".to_owned(), Value::String("segment".to_owned())),
        ("day".to_owned(), Value::String(context.day.clone())),
        ("segment".to_owned(), Value::String(segment.to_owned())),
        ("change_class".to_owned(), Value::String(change.to_owned())),
    ]);
    if let Some(stream) = stream {
        fields.insert("stream".to_owned(), Value::String(stream.to_owned()));
    }
    log.log("sense.change_detect", context.event_now_ms(), fields);
}

pub(crate) fn empty_input_sense_output() -> Map<String, Value> {
    Map::from_iter([
        ("density".to_owned(), Value::String("idle".to_owned())),
        ("content_type".to_owned(), Value::String("idle".to_owned())),
        ("activity_summary".to_owned(), Value::String(String::new())),
        ("entities".to_owned(), Value::Array(Vec::new())),
        ("facets".to_owned(), Value::Array(Vec::new())),
        ("speculative_facet".to_owned(), Value::Null),
        ("meeting_detected".to_owned(), Value::Bool(false)),
        ("speakers".to_owned(), Value::Array(Vec::new())),
        (
            "recommend".to_owned(),
            serde_json::json!({"screen_record":false,"speaker_attribution":false}),
        ),
    ])
}

fn is_you_and_opener(text: &str) -> bool {
    let mut words = text.split_whitespace();
    matches!(
        (words.next(), words.next()),
        (Some(first), Some(second))
            if first.eq_ignore_ascii_case("you") && second.eq_ignore_ascii_case("and")
    )
}

fn strip_ascii_prefix_ws<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    if !text.get(..prefix.len())?.eq_ignore_ascii_case(prefix) {
        return None;
    }
    let rest = text.get(prefix.len()..)?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    Some(rest.trim_start())
}

fn normalize_sense_subject(text: &str) -> String {
    const REPORTED_SUBJECTS: [&str; 4] = ["the owner", "the user", "this person", "the person"];
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return text.to_owned();
    }
    if let Some(after_reported) = strip_ascii_prefix_ws(trimmed, "Reported that") {
        let targets_owner = REPORTED_SUBJECTS
            .iter()
            .any(|subject| strip_ascii_prefix_ws(after_reported, subject).is_some());
        if targets_owner {
            let normalized = solstone_core_system::activity_state::normalize_activity_description(
                after_reported,
            );
            if normalized != after_reported {
                return normalized;
            }
        }
        return text.to_owned();
    }
    if is_you_and_opener(trimmed) {
        return text.to_owned();
    }
    let normalized = solstone_core_system::activity_state::normalize_activity_description(trimmed);
    if normalized == trimmed {
        text.to_owned()
    } else {
        normalized
    }
}

fn normalize_sense_subjects(sense: &Map<String, Value>) -> Map<String, Value> {
    let mut normalized = sense.clone();
    if let Some(summary) = normalized
        .get("activity_summary")
        .and_then(Value::as_str)
        .map(normalize_sense_subject)
    {
        normalized.insert("activity_summary".to_owned(), Value::String(summary));
    }
    if let Some(Value::Array(facets)) = normalized.get_mut("facets") {
        for entry in facets {
            if let Some(object) = entry.as_object_mut()
                && let Some(activity) = object
                    .get("activity")
                    .and_then(Value::as_str)
                    .map(normalize_sense_subject)
            {
                object.insert("activity".to_owned(), Value::String(activity));
            }
        }
    }
    normalized
}

/// What saving a result does with the lists an earlier one left.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum EarlierLists {
    /// The result is the segment's own: a list it says is empty goes.
    End,
    /// The result may still be replaced by a run of Sense, so nothing goes yet.
    Keep,
}

/// Save a finished result and everything derived from it.
pub(crate) fn write_sense_and_change<W: std::io::Write>(
    context: &ThinkContext,
    log: &mut RunLogWriter<W>,
    segment_name: &str,
    stream: Option<&str>,
    segment: &std::path::Path,
    sense: &Map<String, Value>,
) -> Result<Value, String> {
    save_sense_and_change(
        context,
        log,
        segment_name,
        stream,
        segment,
        sense,
        EarlierLists::End,
    )
}

/// Remove what an earlier result listed and `sense` says is no longer there: the
/// people and things in `sense.md`, those detected from it, and the meeting's
/// speakers. A result without those fields says nothing about them.
fn remove_ended_lists<W: std::io::Write>(
    context: &ThinkContext,
    log: &mut RunLogWriter<W>,
    segment_name: &str,
    stream: Option<&str>,
    segment: &std::path::Path,
    sense: &Map<String, Value>,
    transaction: bool,
) -> Result<(), String> {
    let remove = |path: &std::path::Path| match std::fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.to_string()),
    };
    let talents = segment.join("talents");
    let no_entities = sense
        .get("entities")
        .and_then(Value::as_array)
        .is_some_and(Vec::is_empty);
    let sense_md = talents.join("sense.md");
    let receipt = sense_md.with_extension("md.display");
    if (transaction || no_entities)
        && [&sense_md, &receipt]
            .iter()
            .any(|path| std::fs::symlink_metadata(path).is_ok_and(|entry| entry.is_file()))
    {
        let publication =
            solstone_core_journal_io::hold_lock_checked(&receipt, LockOptions::default(), &|| {
                context.checkpoint()
            })
            .map_err(|error| error.to_string())?;
        context.checkpoint()?;
        // The list goes first: a receipt alone is never shown.
        let ended = remove(&sense_md)?;
        let receipt_removed =
            if std::fs::symlink_metadata(&receipt).is_ok_and(|entry| entry.is_file()) {
                remove(&receipt)
            } else {
                Ok(false)
            };
        drop(publication);
        // Before anything else can stop this run: the next one finds no list to
        // remove, so it would never tell Search.
        if ended {
            queue_removed_list(context, log, segment_name, stream, &sense_md);
        }
        receipt_removed?;
    }
    if sense
        .get("meeting_detected")
        .is_some_and(|met| !python_truthy(met))
    {
        context.checkpoint()?;
        remove(&talents.join("speakers.json"))?;
    }
    // A result carried over, or made from part of what was recorded, doesn't say
    // who is no longer there.
    if let Some(entities) = sense.get("entities").and_then(Value::as_array)
        && !sense.contains_key("continuation_of")
        && !sense.contains_key("partial_input")
    {
        fn text<'a>(row: &'a Value, key: &str) -> Option<&'a str> {
            row.get(key).and_then(Value::as_str)
        }
        let listed: Vec<_> = entities
            .iter()
            .filter_map(|row| Some((text(row, "type").unwrap_or_default(), text(row, "name")?)))
            .collect();
        // A look is saved with its change record last, and only then does a
        // detection start from it.
        let looked_before = talents.join("change.json").exists();
        context.checkpoint()?;
        solstone_core_facets::forget_segment_detections(
            &context.journal,
            &context.day,
            &solstone_core_journal_io::segment_origin(segment),
            &listed,
            looked_before,
        )
        .map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// Have Search drop a list that is gone. The ordinary publication path reads the
/// saved file, so it can't be used for one that was removed.
fn queue_removed_list<W: std::io::Write>(
    context: &ThinkContext,
    log: &mut RunLogWriter<W>,
    segment_name: &str,
    stream: Option<&str>,
    path: &std::path::Path,
) {
    use solstone_core_indexer_store::{SavedPublicationAttempt, SavedPublicationOutcome};
    let cause = context.index.enqueue_path(&context.journal, path).err();
    let attempt = SavedPublicationAttempt {
        path: solstone_core_journal_io::jsonl_integrity::journal_relative_path(
            &context.journal,
            path,
        )
        .unwrap_or_else(|| path.display().to_string()),
        outcome: if cause.is_none() {
            SavedPublicationOutcome::Queued
        } else {
            SavedPublicationOutcome::Failed
        },
        warnings: Vec::new(),
        cause,
    };
    log_index_enqueue(log, context, segment_name, stream, &attempt);
}

pub(crate) fn save_sense_and_change<W: std::io::Write>(
    context: &ThinkContext,
    log: &mut RunLogWriter<W>,
    segment_name: &str,
    stream: Option<&str>,
    segment: &std::path::Path,
    sense: &Map<String, Value>,
    earlier: EarlierLists,
) -> Result<Value, String> {
    if (context.cancel_checkpoint)() {
        return Err("thinking cancelled".into());
    }
    // Recheck the worker's exact result under the same exclusion as row
    // replacement. A sync may have invalidated it while Cortex was draining.
    let transaction = sense.get("content_type").and_then(Value::as_str) == Some("transactions");
    let claims = transaction
        .then(|| {
            solstone_core_segment::output_attempt::OutputClaims::acquire(
                [segment.join("transaction_rows.jsonl")],
                LockOptions::default(),
            )
        })
        .transpose()
        .map_err(|e| e.to_string())?;
    let _commit = claims
        .as_ref()
        .map(|claims| claims.commit(segment))
        .transpose()
        .map_err(|e| e.to_string())?;
    if transaction {
        let stored =
            std::fs::read(segment.join("talents/sense.json")).map_err(|e| e.to_string())?;
        if !segment.join("transaction_rows.jsonl").is_file()
            || !segment.join("transaction_summary.md").is_file()
            || serde_json::from_slice::<Map<String, Value>>(&stored)
                .as_ref()
                .ok()
                != Some(sense)
        {
            return Err("Transaction summary changed during facet assignment.".into());
        }
    }
    let mut sense = normalize_sense_subjects(sense);
    solstone_core_transcripts::ground_glow_quotes(segment, &mut sense);
    let sense = &sense;
    // Source-derived, not measured: sense_splitter.py:13-68 writes these
    // durable projections after both actual and no-input Sense completion.
    let talents = segment.join("talents");
    std::fs::create_dir_all(&talents).map_err(|error| error.to_string())?;

    let mut published = BTreeSet::new();
    let mut assignment_published = false;
    let result: Result<Value, String> = (|| {
        if !transaction {
            let activity_path = talents.join("activity.md");
            replace_document_checked(
                context,
                &activity_path,
                &solstone_core_format::content::partial_input_document(
                    solstone_core_format::stored_markdown::Document::plain(
                        sense
                            .get("activity_summary")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_owned(),
                    ),
                    sense,
                ),
            )?;
            published.insert(activity_path.clone());
        }

        let sense_json_path = talents.join("sense.json");
        replace_json_checked(context, &sense_json_path, &Value::Object(sense.clone()))?;
        published.insert(sense_json_path.clone());

        let inventory = observe_declared_facet_inventory(&context.journal)
            .map_err(|error| error.to_string())?;
        let (filtered_facets, _) = filter_declared_facets(
            sense.get("facets"),
            &inventory,
            context,
            log,
            segment_name,
            stream,
            true,
        )?;
        let merged_facets = merge_folder_owner_facet(segment, filtered_facets, &inventory);
        let facets_json_path = talents.join("facets.json");
        // If a prior assignment cannot be observed, conservatively refresh the
        // bounded dependency set after the new assignment has been saved.
        let previous_facets = std::fs::read(&facets_json_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        let assignment_changed = previous_facets.as_ref() != Some(&merged_facets);
        replace_json_checked(context, &facets_json_path, &merged_facets)?;
        published.insert(facets_json_path.clone());
        assignment_published = assignment_changed;

        let sense_json_path = talents.join("sense.json");
        replace_json_checked(context, &sense_json_path, &Value::Object(sense.clone()))?;
        published.insert(sense_json_path.clone());

        let density_json_path = talents.join("density.json");
        let mut density = serde_json::json!({"classification":sense["density"],"timestamp":solstone_core_time::utc_rfc3339(Timestamp::now())});
        if let Some(partial) = sense.get("partial_input").filter(|v| v.is_object()) {
            density["partial_input"] = partial.clone();
        }
        replace_json_checked(context, &density_json_path, &density)?;
        published.insert(density_json_path.clone());

        if !transaction
            && sense
                .get("entities")
                .and_then(Value::as_array)
                .is_some_and(|entities| !entities.is_empty())
        {
            use solstone_core_format::stored_markdown::{Document, Message};
            let mut document = Document::default();
            document.push_str("# ");
            document.push_message(Message::Entities);
            let mut has_entities = false;
            for entity in sense["entities"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_object)
            {
                document.push_str(if has_entities { "\n- " } else { "\n\n- " });
                let field = |key: &str| {
                    entity
                        .get(key)
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned()
                };
                document.push_message(Message::Entity {
                    kind: field("type"),
                    name: field("name"),
                    role: field("role"),
                    source: field("source"),
                    context: field("context"),
                });
                has_entities = true;
            }
            if has_entities {
                let sense_md_path = talents.join("sense.md");
                replace_document_checked(
                    context,
                    &sense_md_path,
                    &solstone_core_format::content::partial_input_document(document, sense),
                )?;
                published.insert(sense_md_path.clone());
            }
        }
        if sense.get("meeting_detected").is_some_and(python_truthy) {
            let speakers_json_path = talents.join("speakers.json");
            replace_json_checked(
                context,
                &speakers_json_path,
                &sense
                    .get("speakers")
                    .cloned()
                    .unwrap_or(Value::Array(Vec::new())),
            )?;
            published.insert(speakers_json_path.clone());
        }
        if earlier == EarlierLists::End {
            remove_ended_lists(
                context,
                log,
                segment_name,
                stream,
                segment,
                sense,
                transaction,
            )?;
        }
        let stream_resolved = Some(stream.unwrap_or(DEFAULT_STREAM));
        let predecessor = resolve_predecessor(
            &context.journal,
            &context.day,
            stream_resolved,
            segment_name,
        );
        let change = detect_segment_change(
            &context.journal,
            &context.day,
            stream_resolved,
            segment_name,
            segment,
            predecessor,
            &solstone_core_time::utc_rfc3339(Timestamp::now()),
        );
        let change_json_path = segment.join("talents/change.json");
        replace_json_checked(context, &change_json_path, &change)?;
        published.insert(change_json_path.clone());
        if transaction {
            published.insert(segment.join("transaction_summary.md"));
            published.insert(segment.join("transaction_rows.jsonl"));
            return Ok(change);
        }
        publish_segment_topics(
            context,
            log,
            segment_name,
            stream,
            segment,
            sense,
            &mut published,
        )?;
        publish_segment_objects(context, log, segment_name, stream, segment, &mut published);
        publish_terminal_screen_text(context, log, segment_name, stream, segment, &mut published);
        Ok(change)
    })();
    if assignment_published {
        collect_segment_assigned_text(context, log, segment_name, stream, segment, &mut published);
    }
    // Attempt each saved/dependent path once, including saves preceding an
    // ordinary publication error. Indexing never replaces that original error.
    for path in published {
        if (context.cancel_checkpoint)() {
            return Err("thinking cancelled".into());
        }
        let attempt = solstone_core_indexer_store::attempt_saved_publication(
            &context.journal,
            &path,
            |j, p| context.index.enqueue_path(j, p),
        );
        log_index_enqueue(log, context, segment_name, stream, &attempt);
    }
    result
}

fn collect_segment_assigned_text<W: std::io::Write>(
    context: &ThinkContext,
    log: &mut RunLogWriter<W>,
    segment_name: &str,
    stream: Option<&str>,
    segment: &std::path::Path,
    paths: &mut BTreeSet<std::path::PathBuf>,
) {
    // Only immediate segment and talent files can have SegmentAssigned scope.
    // Nested facet-owned outputs retain their independent classification.
    for directory in [segment.to_path_buf(), segment.join("talents")] {
        let entries = match std::fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) => {
                log_dependency_discovery_failure(
                    context,
                    log,
                    segment_name,
                    stream,
                    &directory,
                    &error,
                );
                continue;
            }
        };
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    log_dependency_discovery_failure(
                        context,
                        log,
                        segment_name,
                        stream,
                        &directory,
                        &error,
                    );
                    continue;
                }
            };
            let path = entry.path();
            let Some(rel) =
                solstone_core_format::paths::relative_to_journal(&context.journal, &path)
            else {
                continue;
            };
            if solstone_core_format::content::resolve_spec(&rel).is_some_and(|spec| {
                matches!(
                    spec.disposition,
                    solstone_core_format::content::IndexDisposition::Admitted {
                        basis: solstone_core_format::content::ScopeBasis::SegmentAssigned,
                        ..
                    }
                )
            }) {
                match path.metadata() {
                    Ok(metadata) if metadata.is_file() => {
                        paths.insert(path);
                    }
                    Ok(_) => {}
                    Err(error) => log_dependency_discovery_failure(
                        context,
                        log,
                        segment_name,
                        stream,
                        &path,
                        &error,
                    ),
                }
            }
        }
    }
}

fn log_dependency_discovery_failure<W: std::io::Write>(
    context: &ThinkContext,
    log: &mut RunLogWriter<W>,
    segment_name: &str,
    stream: Option<&str>,
    path: &std::path::Path,
    error: &std::io::Error,
) {
    log.log(
        "index.dependencies_failed",
        context.event_now_ms(),
        segment_event(
            context,
            segment_name,
            stream,
            Map::from_iter([
                ("path".to_owned(), Value::String(path.display().to_string())),
                ("cause".to_owned(), Value::String(error.to_string())),
            ]),
        ),
    );
}

fn publish_segment_topics<W: std::io::Write>(
    context: &ThinkContext,
    log: &mut RunLogWriter<W>,
    segment_name: &str,
    stream: Option<&str>,
    segment_dir: &std::path::Path,
    sense: &Map<String, Value>,
    published: &mut BTreeSet<std::path::PathBuf>,
) -> Result<(), String> {
    let eval = crate::topics::evaluate_topics(segment_dir, sense);

    for (unreadable_path, cause) in eval.unreadable {
        log.log(
            "sense.transcript_unreadable",
            context.event_now_ms(),
            segment_event(
                context,
                segment_name,
                stream,
                Map::from_iter([
                    (
                        "path".to_owned(),
                        Value::String(unreadable_path.display().to_string()),
                    ),
                    ("cause".to_owned(), Value::String(cause)),
                ]),
            ),
        );
    }

    log.log(
        "sense.quotes",
        context.event_now_ms(),
        segment_event(
            context,
            segment_name,
            stream,
            Map::from_iter([
                ("kept".to_owned(), Value::from(eval.kept_quotes)),
                ("dropped".to_owned(), Value::from(eval.dropped_quotes)),
            ]),
        ),
    );

    let topics_path = segment_dir.join("talents").join("topics.md");
    let markdown = eval.markdown;
    let file_exists = topics_path.exists();

    if markdown.is_some() || file_exists || sense.get("partial_input").is_some_and(Value::is_object)
    {
        let bytes = solstone_core_format::content::partial_input_document(
            markdown.unwrap_or_default(),
            sense,
        );
        use solstone_core_format::content::AdmittedCategory;
        use solstone_core_format::content::topics::{
            PROVENANCE_FILE, SENSE_INPUT_KINDS, parse_kinds, provenance,
        };
        let mut kinds = sense
            .get(SENSE_INPUT_KINDS)
            .and_then(Value::as_array)
            .and_then(|words| parse_kinds(words.iter().map(|word| word.as_str().unwrap_or(""))));
        // Verbatim quotes also depend on the speech reread by the publisher.
        if eval.kept_quotes > 0
            && let Some(kinds) = &mut kinds
        {
            kinds.insert(AdmittedCategory::Transcripts);
        }
        let publish = replace_json_checked(
            context,
            &topics_path.with_file_name(PROVENANCE_FILE),
            &provenance(&bytes, kinds.as_ref()),
        )
        .and_then(|()| replace_document_checked(context, &topics_path, &bytes));
        match publish {
            Ok(()) => {
                published.insert(topics_path);
            }
            Err(cause) => {
                log.log(
                    "sense.topics_failed",
                    context.event_now_ms(),
                    segment_event(
                        context,
                        segment_name,
                        stream,
                        Map::from_iter([
                            (
                                "path".to_owned(),
                                Value::String(topics_path.display().to_string()),
                            ),
                            ("cause".to_owned(), Value::String(cause.clone())),
                        ]),
                    ),
                );
                return Err(cause);
            }
        }
    }
    Ok(())
}

/// Publish `talents/objects.md`, emptying a previous one when nothing
/// qualifies now. Object detection is enrichment: a failed write is logged and
/// never fails the segment.
fn publish_segment_objects<W: std::io::Write>(
    context: &ThinkContext,
    log: &mut RunLogWriter<W>,
    segment_name: &str,
    stream: Option<&str>,
    segment_dir: &std::path::Path,
    published: &mut BTreeSet<std::path::PathBuf>,
) {
    let objects_path = segment_dir.join("talents").join("objects.md");
    let markdown = crate::objects::segment_objects_markdown(segment_dir);
    if markdown.is_none() && !objects_path.exists() {
        return;
    }
    match replace_document_checked(context, &objects_path, &markdown.unwrap_or_default()) {
        Ok(()) => {
            published.insert(objects_path);
        }
        Err(cause) => log.log(
            "sense.objects_failed",
            context.event_now_ms(),
            segment_event(
                context,
                segment_name,
                stream,
                Map::from_iter([
                    (
                        "path".to_owned(),
                        Value::String(objects_path.display().to_string()),
                    ),
                    ("cause".to_owned(), Value::String(cause)),
                ]),
            ),
        ),
    }
}

/// Publish a terminal-only segment's `talents/screen_text.md`, emptying a
/// previous one when its panes show nothing now. A segment with screen frames
/// is describe's, and is left alone. Like objects, this is enrichment: a failed
/// write is logged and never fails the segment.
fn publish_terminal_screen_text<W: std::io::Write>(
    context: &ThinkContext,
    log: &mut RunLogWriter<W>,
    segment_name: &str,
    stream: Option<&str>,
    segment_dir: &std::path::Path,
    published: &mut BTreeSet<std::path::PathBuf>,
) {
    use crate::terminal_screen_text::{TerminalScreenText, segment_terminal_screen_text};
    let TerminalScreenText::Record(markdown) = segment_terminal_screen_text(segment_dir) else {
        return;
    };
    let path = segment_dir.join("talents").join("screen_text.md");
    if markdown.is_none() && !path.exists() {
        return;
    }
    match replace_document_checked(context, &path, &markdown.unwrap_or_default()) {
        Ok(()) => {
            published.insert(path);
        }
        Err(cause) => log.log(
            "sense.screen_text_failed",
            context.event_now_ms(),
            segment_event(
                context,
                segment_name,
                stream,
                Map::from_iter([
                    ("path".to_owned(), Value::String(path.display().to_string())),
                    ("cause".to_owned(), Value::String(cause)),
                ]),
            ),
        ),
    }
}

fn log_index_enqueue<W: std::io::Write>(
    log: &mut RunLogWriter<W>,
    context: &ThinkContext,
    segment: &str,
    stream: Option<&str>,
    attempt: &solstone_core_indexer_store::SavedPublicationAttempt,
) {
    let fields = segment_event(
        context,
        segment,
        stream,
        Map::from_iter([
            ("path".to_owned(), Value::String(attempt.path.clone())),
            (
                "outcome".to_owned(),
                Value::String(attempt.outcome.as_str().to_owned()),
            ),
            (
                "warnings".to_owned(),
                Value::Array(
                    attempt
                        .warnings
                        .iter()
                        .cloned()
                        .map(Value::String)
                        .collect(),
                ),
            ),
            (
                "cause".to_owned(),
                attempt
                    .cause
                    .as_ref()
                    .map_or(Value::Null, |c| Value::String(c.clone())),
            ),
        ]),
    );
    log.log("index.enqueue", context.event_now_ms(), fields);
}

/// Locate the requested segment. With a stream the lookup is exact; without one
/// the request must name exactly one segment, because two streams sharing a
/// basename is a refusal, not a guess. A body window is never one of them: a
/// request that names no stream means the owner's capture.
fn resolve_segment_dir(
    locale: &str,
    journal: &std::path::Path,
    day: &str,
    segment: &str,
    stream: Option<&str>,
) -> Result<Option<std::path::PathBuf>, String> {
    if stream.is_some() {
        return Ok(find_segment_dir(journal, day, segment, stream));
    }
    let matches = iter_segments(journal, PathOrDay::Day(day))
        .map_err(|error| error.to_string())?
        .into_iter()
        .filter(|entry| {
            entry.name().to_str() == Some(segment)
                && !solstone_core_segment::is_body_only_segment(entry)
        })
        .map(|entry| entry.path().to_path_buf())
        .collect::<Vec<_>>();
    match matches.as_slice() {
        [] => Ok(None),
        [only] => Ok(Some(only.clone())),
        _ => Err(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.segment.ambiguous",
            &[
                ("day", solstone_core_cli_copy::Value::String(day)),
                ("segment", solstone_core_cli_copy::Value::String(segment)),
                (
                    "count",
                    solstone_core_cli_copy::Value::Cardinal(matches.len() as i64),
                ),
            ],
        )),
    }
}

/// The named stream a discovered segment directory sits under, or `None` for
/// the direct-under-day layout.
pub(crate) fn named_stream<'a>(segment_dir: &'a std::path::Path, day: &str) -> Option<&'a str> {
    let parent = segment_dir.parent()?.file_name()?.to_str()?;
    (parent != day).then_some(parent)
}

fn replace_document_checked(
    context: &ThinkContext,
    path: &std::path::Path,
    document: &solstone_core_format::stored_markdown::Document,
) -> Result<(), String> {
    let checkpoint = || context.checkpoint();
    let companion = path.with_extension("md.display");
    let _publication = solstone_core_journal_io::hold_lock_checked(
        &companion,
        LockOptions::default(),
        &checkpoint,
    )
    .map_err(|e| e.to_string())?;
    // Equal English can have different origins (a literal name and a numbered
    // speaker can both say "Speaker 2"). Retire the old identity before writing.
    // A non-file at the optional companion path is never a readable receipt.
    // Preserve it and still publish the primary Markdown.
    if std::fs::symlink_metadata(&companion).is_ok_and(|entry| !entry.file_type().is_file()) {
        return replace_text_checked(context, path, document);
    }
    match std::fs::remove_file(&companion) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.to_string()),
    }
    replace_text_checked(context, path, document)?;
    if let Err(error) = document.save_display_receipt(path) {
        log::warn!(
            "{}",
            solstone_core_cli_copy::display_for(
                context.locale(),
                "journal.cli.think.log.display.metadata",
                [("path", &path.display()), ("error", &error)]
            )
        );
    }
    Ok(())
}

fn replace_text_checked(
    context: &ThinkContext,
    path: &std::path::Path,
    text: &str,
) -> Result<(), String> {
    if (context.cancel_checkpoint)() {
        return Err("thinking cancelled".into());
    }
    replace_text(path, text)
}
fn replace_json_checked(
    context: &ThinkContext,
    path: &std::path::Path,
    value: &Value,
) -> Result<(), String> {
    let bytes = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    if (context.cancel_checkpoint)() {
        return Err("thinking cancelled".into());
    }
    atomic_replace(path, &bytes, AtomicWriteOptions::default()).map_err(|e| e.to_string())
}

fn replace_text(path: &std::path::Path, text: &str) -> Result<(), String> {
    atomic_replace(path, text.as_bytes(), AtomicWriteOptions::default())
        .map_err(|error| error.to_string())
}

fn segment_event(
    context: &ThinkContext,
    segment: &str,
    stream: Option<&str>,
    mut fields: Map<String, Value>,
) -> Map<String, Value> {
    fields.insert("mode".to_owned(), Value::String("segment".to_owned()));
    fields.insert("day".to_owned(), Value::String(context.day.clone()));
    fields.insert("segment".to_owned(), Value::String(segment.to_owned()));
    if let Some(stream) = stream {
        fields.insert("stream".to_owned(), Value::String(stream.to_owned()));
    }
    fields
}

fn log_request_lost(
    log: &mut RunLogWriter,
    context: &ThinkContext,
    name: &str,
    segment: &str,
    stream: Option<&str>,
    use_id: &str,
) {
    let mut fields = segment_event(
        context,
        segment,
        stream,
        Map::from_iter([
            ("name".to_owned(), Value::String(name.to_owned())),
            ("use_id".to_owned(), Value::String(use_id.to_owned())),
            ("state".to_owned(), Value::String("request_lost".to_owned())),
        ]),
    );
    log.log(
        "talent.fail",
        context.event_now_ms(),
        std::mem::take(&mut fields),
    );
}

/// A Strava tile is body data, so Sense never reads it: nothing is written under
/// its talents and no model is called. Such a run can still arrive, queued
/// before tiles counted as body data. A routing retry left pending for the tile
/// ends here as resolved, the way a routing retry ends one, so its day can read
/// complete, and the run ends as an idle one does, with no outputs.
fn end_body_data_sense(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    segment: &str,
    stream: Option<&str>,
) -> Result<ModeResult, String> {
    let pending = solstone_core_system_health::read_pending_facet_routing(
        &FilesystemHealthLogSource::new(&context.journal),
        &context.day,
    )
    .map_err(|error| error.to_string())?;
    let key = solstone_core_system_health::SegmentIdentity {
        stream: stream.map(str::to_owned),
        segment: segment.to_owned(),
    };
    if pending.value.contains_key(&key) {
        log_routing_state(context, log, segment, stream, false)?;
    }
    log_skip(log, context, "sense", segment, "body_data", stream);
    complete(log, context, segment, stream, ModeResult::default());
    Ok(ModeResult::default())
}

fn complete(
    log: &mut RunLogWriter,
    context: &ThinkContext,
    segment: &str,
    stream: Option<&str>,
    result: ModeResult,
) {
    let mut fields = segment_event(
        context,
        segment,
        stream,
        Map::from_iter([
            ("success".to_owned(), Value::from(result.success)),
            ("failed".to_owned(), Value::from(result.failed)),
            (
                "failed_names".to_owned(),
                Value::Array(
                    result
                        .failed_names
                        .into_iter()
                        .map(|line| Value::String(line.source))
                        .collect(),
                ),
            ),
        ]),
    );
    if !result.nonblocking_failed_names.is_empty() {
        fields.insert(
            "nonblocking_failed".into(),
            Value::from(result.nonblocking_failed_names.len()),
        );
        fields.insert(
            "nonblocking_failed_names".into(),
            Value::from(result.nonblocking_failed_names),
        );
    }
    log.log("completed", context.now_ms, fields.clone());
    let _ = helpers::emit(&context.journal, context.now_ms, "completed", fields);
}

/// Whether `config` reads `talent`'s output, as its `load.talents` declares.
fn loads_talent_output(config: &TalentConfig, talent: &str) -> bool {
    config
        .metadata
        .get("load")
        .and_then(|load| load.get("talents"))
        .and_then(Value::as_object)
        .and_then(|talents| talents.get(talent))
        .is_some_and(python_truthy)
}

fn python_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(value) => value.as_f64().is_some_and(|value| value != 0.0),
        Value::String(value) => !value.is_empty(),
        Value::Array(value) => !value.is_empty(),
        Value::Object(value) => !value.is_empty(),
    }
}

pub(crate) fn filter_declared_facets<W: std::io::Write>(
    facets_value: Option<&Value>,
    inventory: &DeclaredFacetInventory,
    context: &ThinkContext,
    log: &mut RunLogWriter<W>,
    segment: &str,
    stream: Option<&str>,
    record_disposition: bool,
) -> Result<(Value, bool), String> {
    let Some(array) = facets_value.and_then(Value::as_array) else {
        return Ok((Value::Array(Vec::new()), false));
    };
    let mut accepted = Vec::new();
    let mut unreadable = false;
    for entry in array {
        let facet = entry
            .get("facet")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if inventory
            .enabled
            .iter()
            .chain(&inventory.muted)
            .any(|slug| slug == facet)
        {
            accepted.push(entry.clone());
            continue;
        }
        let reason = if inventory.unreadable.iter().any(|slug| slug == facet) {
            unreadable = true;
            "declaration_unreadable"
        } else if inventory.malformed.iter().any(|slug| slug == facet) {
            "declaration_malformed"
        } else {
            "destination_missing"
        };
        if record_disposition {
            log.log(
                "facet.routing_rejected",
                context.event_now_ms(),
                segment_event(
                    context,
                    segment,
                    stream,
                    Map::from_iter([
                        ("facet".to_owned(), Value::String(facet.to_owned())),
                        ("reason_code".to_owned(), Value::String(reason.to_owned())),
                        (
                            "next_action".to_owned(),
                            Value::String(solstone_core_cli_copy::render_for(
                                solstone_core_cli_copy::ENGLISH,
                                "journal.cli.think.activity.routing",
                                &[],
                            )),
                        ),
                    ]),
                ),
            );
        }
    }
    if record_disposition && unreadable {
        log_routing_state(context, log, segment, stream, true)?;
    }
    if record_disposition {
        log.finish()?;
    }
    Ok((Value::Array(accepted), unreadable))
}

/// Union a watched folder's owner-chosen facet (when still declared) into a
/// segment's filtered facets list. Content processing may add other facets to a
/// folder segment and never removes the owner's.
pub(crate) fn merge_folder_owner_facet(
    segment_dir: &std::path::Path,
    facets_value: Value,
    inventory: &DeclaredFacetInventory,
) -> Value {
    let activity_path = segment_dir
        .join("talents")
        .join(solstone_core_format::folder::FOLDER_ACTIVITY_FILE);
    let Some(owner_facet) = std::fs::read(&activity_path)
        .ok()
        .and_then(|bytes| {
            serde_json::from_slice::<solstone_core_format::folder::StoredFolderActivity>(&bytes)
                .ok()
        })
        .and_then(|activity| activity.owner_facet)
        .filter(|slug| {
            inventory
                .enabled
                .iter()
                .chain(&inventory.muted)
                .any(|declared| declared == slug)
        })
    else {
        return facets_value;
    };
    let mut rows = match facets_value {
        Value::Array(rows) => rows,
        _ => Vec::new(),
    };
    let already_present = rows
        .iter()
        .any(|row| row.get("facet").and_then(Value::as_str) == Some(owner_facet.as_str()));
    if !already_present {
        rows.push(serde_json::json!({
            "facet": owner_facet,
            "level": "high",
        }));
    }
    Value::Array(rows)
}

fn log_routing_state<W: std::io::Write>(
    context: &ThinkContext,
    log: &mut RunLogWriter<W>,
    segment: &str,
    stream: Option<&str>,
    pending: bool,
) -> Result<(), String> {
    let mut fields = segment_event(
        context,
        segment,
        stream,
        Map::from_iter([(
            "reason_code".to_owned(),
            Value::String(
                if pending {
                    "declaration_unreadable"
                } else {
                    "routing_resolved"
                }
                .to_owned(),
            ),
        )]),
    );
    if pending {
        let fingerprint = solstone_core_system::catchup::read_raw_input_fingerprint(
            &context.journal,
            &context.day,
        )
        .map_err(|error| error.to_string())?;
        fields.insert("input_fingerprint".to_owned(), Value::String(fingerprint));
        // Direct repair of a previously certified day also needs a retry carrier.
        // Preserve an existing repair's active claim and backoff.
        if !solstone_core_system_health::read_segment_repair_attempted(
            &context.journal,
            &context.day,
        ) {
            use solstone_core_system::catchup::{
                SegmentRepairOutcome, record_segment_repair_attempt, record_segment_repair_outcome,
            };
            let now = context.event_now_ms() as f64 / 1000.0;
            record_segment_repair_attempt(&context.journal, &context.day, now);
            record_segment_repair_outcome(
                &context.journal,
                &context.day,
                SegmentRepairOutcome {
                    success: false,
                    timed_out: false,
                    timeout_seconds: None,
                    ended_at: now,
                    cleared: Some(0),
                    remaining: None,
                },
            );
        }
    }
    log.log(
        if pending {
            "facet.routing_pending"
        } else {
            "facet.routing_resolved"
        },
        context.event_now_ms(),
        fields,
    );
    log.finish()
}

fn failed(name: &str) -> ModeResult {
    ModeResult {
        failed: 1,
        failed_names: vec![name.to_owned().into()],
        ..ModeResult::default()
    }
}

#[cfg(test)]
mod activity_date_tests {
    use super::*;
    use serde_json::json;
    use solstone_core_journal_io::{JournalRoot, operational_log::fold_oplogs};

    #[test]
    fn midnight_activity_persistence_and_lifecycle_events_share_the_source_day() {
        let root = tempfile::tempdir().unwrap();
        let current = "20260907";
        let context = ThinkContext::new(
            root.path(),
            current.to_owned(),
            root.path().join("chronicle").join(current),
            1788758400000,
        )
        .unwrap();
        solstone_core_facets::create_facet(root.path(), "personal", "Personal", "", "", "", None)
            .unwrap();
        let mut log = RunLogWriter::open(root.path(), current, "segment");
        let activity = json!({"id":"terminal_233333_304", "facet":"personal", "source":"cogitate", "state":"ended"});
        let mut talents = Vec::new();
        let mut backfill_cache = BackfillDefaultsCache::default();
        publish_ended_activities(
            &context,
            &mut log,
            "000001_300",
            "20260906",
            None,
            vec![activity.clone()],
            &[activity],
            false,
            true,
            &mut talents,
            &mut backfill_cache,
            None,
        )
        .unwrap();
        assert!(talents.is_empty());
        log.finish().unwrap();
        drop(log);
        assert!(
            root.path()
                .join("facets/personal/activities/20260906.jsonl")
                .is_file()
        );
        assert!(
            !root
                .path()
                .join("facets/personal/activities/20260907.jsonl")
                .exists()
        );
        let rows = fold_oplogs(
            JournalRoot::open(root.path()).unwrap(),
            &[jiff::civil::date(2026, 9, 7)],
            |rows: &mut Vec<Value>, _, input| {
                let mut text = String::new();
                input.read_to_string(&mut text)?;
                rows.extend(
                    text.lines()
                        .map(|line| serde_json::from_str::<Value>(line).unwrap()),
                );
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(rows.len(), 3);
        for row in rows {
            assert_eq!(row["day"], "20260906");
            assert_eq!(row["segment_day"], current);
            assert_eq!(row["activity"], "terminal_233333_304");
        }
    }
}

#[cfg(test)]
#[test]
fn from_scratch_floor_retry_consumes_one_durable_owner_cause() {
    use solstone_core_system::{work_intent, work_retry};
    let root = tempfile::tempdir().unwrap();
    let day = "20260101";
    let unit = work_retry::Unit::Segment {
        day: day.into(),
        stream: "desktop".into(),
        segment: "120000_300".into(),
        talent: "documents".into(),
        direct: false,
    };
    let directory = unit.segment_directory(root.path()).unwrap();
    std::fs::create_dir_all(directory.join("talents")).unwrap();
    let sense = directory.join("talents/sense.json");
    std::fs::write(&sense, b"{}").unwrap();
    let context = ThinkContext::new(
        root.path(),
        day.into(),
        root.path().join("chronicle").join(day),
        1,
    )
    .unwrap();
    let input = work_retry::input::current(root.path(), &unit).unwrap();
    work_retry::observe_held(root.path(), &unit, "floor_failed", &input).unwrap();
    assert!(
        floor_retry_attempt(&context, &unit, true)
            .unwrap()
            .is_none()
    );
    for _ in 0..2 {
        let intent = work_intent::register(root.path(), day, true).unwrap();
        let _lease = work_intent::claim_from_scratch(root.path(), day, &intent.id).unwrap();
        assert!(
            floor_retry_attempt(&context, &unit, false)
                .unwrap()
                .is_none()
        );
        let attempt = floor_retry_attempt(&context, &unit, true).unwrap().unwrap();
        assert_eq!(attempt.cause, format!("owner:{}", intent.id));
        work_retry::consume(root.path(), &unit, &attempt, "floor_failed", &input, &[]).unwrap();
        work_retry::finish(root.path(), &unit, &attempt, Some("floor_failed")).unwrap();
        assert!(
            floor_retry_attempt(&context, &unit, true)
                .unwrap()
                .is_none()
        );
        work_intent::finish_from_scratch(root.path(), day, &intent.id, false).unwrap();
    }
}

#[cfg(test)]
#[test]
fn a_body_window_never_answers_a_segment_with_no_stream() {
    use solstone_core_segment::body_twins::{BODY_STREAM, Beside, lay};
    for beside in [
        Beside::Nothing,
        Beside::BodyWindow,
        Beside::DeletedBodyWindow,
        Beside::RetiredCard,
    ] {
        let root = tempfile::tempdir().unwrap();
        let twins = lay(root.path(), "20261010", "090000_300", &[], beside);
        let found = resolve_segment_dir(
            solstone_core_cli_copy::ENGLISH,
            root.path(),
            "20261010",
            "090000_300",
            None,
        );
        if beside == Beside::RetiredCard {
            // An older card isn't a body window: HEAD's answer, a refusal.
            assert!(found.is_err(), "{beside:?}: {found:?}");
        } else {
            assert_eq!(found, Ok(Some(twins.capture.clone())), "{beside:?}");
        }
        // A direct capture isn't refused or answered by a body window.
        std::fs::remove_dir_all(twins.capture.parent().unwrap()).unwrap();
        let direct = root.path().join("chronicle/20261010/090000_300");
        std::fs::create_dir_all(&direct).unwrap();
        let found = resolve_segment_dir(
            solstone_core_cli_copy::ENGLISH,
            root.path(),
            "20261010",
            "090000_300",
            None,
        );
        if beside == Beside::RetiredCard {
            assert!(found.is_err(), "{beside:?}: {found:?}");
        } else {
            assert_eq!(found, Ok(Some(direct.clone())), "{beside:?}");
        }
        // With no capture at all, a body window doesn't stand in.
        std::fs::remove_dir_all(&direct).unwrap();
        let found = resolve_segment_dir(
            solstone_core_cli_copy::ENGLISH,
            root.path(),
            "20261010",
            "090000_300",
            None,
        );
        match beside {
            Beside::RetiredCard => assert_eq!(found, Ok(twins.neighbour.clone()), "{beside:?}"),
            _ => assert_eq!(found, Ok(None), "{beside:?}"),
        }
        // Naming the body stream still reaches it.
        let named = resolve_segment_dir(
            solstone_core_cli_copy::ENGLISH,
            root.path(),
            "20261010",
            "090000_300",
            Some(BODY_STREAM),
        );
        assert_eq!(named, Ok(twins.neighbour.clone()), "{beside:?}");
    }
}

#[cfg(test)]
#[test]
fn a_held_talent_runs_only_in_its_own_retry() {
    use solstone_core_system::work_retry;
    let root = tempfile::tempdir().unwrap();
    let day = "20260101";
    let (segment, stream) = ("120000_300", Some("notes"));
    let directory = root
        .path()
        .join("chronicle")
        .join(day)
        .join("notes")
        .join(segment);
    std::fs::create_dir_all(directory.join("talents")).unwrap();
    std::fs::write(directory.join("talents/sense.json"), b"{}").unwrap();
    let mut context = ThinkContext::new(
        root.path(),
        day.into(),
        root.path().join("chronicle").join(day),
        1,
    )
    .unwrap();
    let screen = segment_talent_unit(&context, &directory, segment, stream, "screen");
    assert!(!held_aside(&context, &directory, segment, stream, "screen").unwrap());
    let input = work_retry::input::current(root.path(), &screen).unwrap();
    work_retry::observe_held(root.path(), &screen, "provider_request_rejected", &input).unwrap();
    // An ordinary run leaves it waiting, even once a cause to retry exists.
    assert!(held_aside(&context, &directory, segment, stream, "screen").unwrap());
    work_retry::request(root.path(), &screen).unwrap();
    assert!(held_aside(&context, &directory, segment, stream, "screen").unwrap());
    let attempt = work_retry::read(root.path(), &screen.id().unwrap())
        .unwrap()
        .unwrap()
        .permission(&input, work_retry::DECLARED_FIXES)
        .unwrap();
    context.retry = Some((screen.clone(), attempt.clone()));
    assert!(!held_aside(&context, &directory, segment, stream, "screen").unwrap());
    assert_eq!(
        floor_retry_attempt(&context, &screen, false).unwrap(),
        Some(attempt)
    );
    // Its siblings dispatch as usual inside that retry.
    let documents = segment_talent_unit(&context, &directory, segment, stream, "documents");
    assert!(
        floor_retry_attempt(&context, &documents, false)
            .unwrap()
            .is_none()
    );
}

#[cfg(test)]
const SPAN_NOW: i64 = 1_786_615_200_000;

/// One email of the owner's, written to each `(name, address)`, the way the
/// email source lands it.
#[cfg(test)]
fn span_exchange(segment_dir: &std::path::Path, to: &[(&str, &str)]) {
    std::fs::create_dir_all(segment_dir).unwrap();
    let (names, addresses): (Vec<&str>, Vec<&str>) = to.iter().copied().unzip();
    let line = serde_json::json!({
        "start": "00:00:00", "speaker": "You", "is_owner": true, "to": names, "text": "Body",
        "email": {"provider": "gmail", "to_addresses": addresses},
    });
    std::fs::write(
        segment_dir.join("conversation_transcript.jsonl"),
        format!("{}\n{line}\n", serde_json::json!({"source": "email"})),
    )
    .unwrap();
}

#[cfg(test)]
#[test]
fn consolidate_historical_backfill_span_promotes_multi_episode_entities_and_seeds_dated_observations()
 {
    let root = tempfile::tempdir().unwrap();
    let journal = root.path();
    std::fs::create_dir_all(journal.join("config")).unwrap();
    std::fs::write(
        journal.join("config/journal.json"),
        r#"{"identity":{"name":"Jordan Hale","preferred":"Jordan","timezone":"UTC"}}"#,
    )
    .unwrap();
    solstone_core_facets::create_facet(journal, "personal", "Personal", "Life", "", "", None)
        .unwrap();
    solstone_core_facets::create_facet(journal, "work", "Work", "Engineering", "", "", None)
        .unwrap();

    // Seed Samira Patel in `personal` across 2019 so `work` exercises cross-facet `Exists` attachment.
    for (day, act_id, summary) in [
        (
            "20190412",
            "act_p1",
            "Trail run and coffee catch-up with Samira Patel.",
        ),
        (
            "20191103",
            "act_p2",
            "Thanksgiving travel planning with Samira Patel.",
        ),
    ] {
        let seg = journal
            .join("chronicle")
            .join(day)
            .join("import.email/090000_0");
        std::fs::create_dir_all(&seg).unwrap();
        span_exchange(&seg, &[("Samira Patel", "samira.personal@example.com")]);
        let act_dir = journal.join("facets/personal/activities");
        std::fs::create_dir_all(&act_dir).unwrap();
        std::fs::write(
            act_dir.join(format!("{day}.jsonl")),
            format!(
                "{}\n",
                serde_json::json!({
                    "id": act_id,
                    "facet": "personal",
                    "activity": "email",
                    "stream": "import.email",
                    "segments": ["090000_0"],
                    "summary": summary,
                    "participation": [
                        {"name": "Samira Patel", "role": "corresponded", "source": "transcript", "confidence": 1.0, "context": summary}
                    ]
                })
            ),
        )
        .unwrap();
    }

    // Also include a 2020 deterministic transaction segment and verify 0-LLM boundary.
    let tx_seg = journal.join("chronicle/20200214/import.email/120000_0");
    std::fs::create_dir_all(&tx_seg).unwrap();
    std::fs::write(
        tx_seg.join("transaction_transcript.md"),
        "Order #4821 receipt: $42.00\n",
    )
    .unwrap();
    assert!(solstone_core_segment::day_holds_nothing_the_owner_did(
        journal, "20200214"
    ));

    for (day, act_id, summary, extra_person) in [
        (
            "20210510",
            "act_1",
            "Reviewed storage lease PR with Samira Patel.",
            ("Newsletter Bot", "noreply@substack.com"),
        ),
        (
            "20210819",
            "act_2",
            "Planned v1.2 chaos benchmark with Samira Patel.",
            ("One Off Bystander", "bystander@example.com"),
        ),
    ] {
        let seg = journal
            .join("chronicle")
            .join(day)
            .join("import.email/100000_0");
        std::fs::create_dir_all(&seg).unwrap();
        span_exchange(
            &seg,
            &[("Samira Patel", "samira@acme.example"), extra_person],
        );

        let act_dir = journal.join("facets/work/activities");
        std::fs::create_dir_all(&act_dir).unwrap();
        std::fs::write(
            act_dir.join(format!("{day}.jsonl")),
            format!(
                "{}\n",
                serde_json::json!({
                    "id": act_id,
                    "facet": "work",
                    "activity": "email",
                    "stream": "import.email",
                    "segments": ["100000_0"],
                    "summary": summary,
                    "participation": [
                        {"name": "Samira Patel", "role": "corresponded", "source": "transcript", "confidence": 1.0, "context": summary},
                        {"name": extra_person.0, "role": "mentioned", "source": "transcript", "confidence": 0.8, "context": "CC bystander"}
                    ]
                })
            ),
        )
        .unwrap();
    }

    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();

    let scoped = solstone_core_facets::list_scoped_facet_entities(journal, "work", false, false)
        .expect("scoped entities");
    let names: Vec<&str> = scoped
        .iter()
        .filter_map(|e| e.identity.get("name").and_then(Value::as_str))
        .collect();
    assert_eq!(names, vec!["Samira Patel"]);
    assert_eq!(
        scoped[0].identity["emails"],
        serde_json::json!(["samira.personal@example.com", "samira@acme.example"])
    );

    let scoped_personal =
        solstone_core_facets::list_scoped_facet_entities(journal, "personal", false, false)
            .expect("personal entities");
    assert_eq!(scoped_personal.len(), 1);
    assert_eq!(scoped_personal[0].entity_id, scoped[0].entity_id);

    // Re-running consolidation is idempotent and hits the watermark without duplicating observations.
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();

    let obs = solstone_core_facets::read_live_observations(
        journal,
        "work",
        &scoped[0].entity_dir,
        solstone_core_facets::ObservationReadQuery::default(),
    )
    .expect("observations");
    assert_eq!(obs.items.len(), 2);
    assert_eq!(obs.items[0].source_day.as_deref(), Some("20210819"));
    assert_eq!(obs.items[1].source_day.as_deref(), Some("20210510"));
}

#[cfg(test)]
fn span_journal() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("config")).unwrap();
    std::fs::write(
        root.path().join("config/journal.json"),
        r#"{"identity":{"name":"Jordan Hale","preferred":"Jordan","timezone":"UTC"}}"#,
    )
    .unwrap();
    solstone_core_facets::create_facet(root.path(), "work", "work", "", "", "", None).unwrap();
    root
}

/// One email of the owner's to `name` at `address`, and one activity over it
/// that names them as corresponded.
#[cfg(test)]
fn span_email(
    journal: &std::path::Path,
    day: &str,
    seg: &str,
    act: &str,
    name: &str,
    address: &str,
) {
    use std::io::Write;
    span_exchange(
        &journal
            .join("chronicle")
            .join(day)
            .join("import.email")
            .join(seg),
        &[(name, address)],
    );
    let acts = journal.join("facets/work/activities");
    std::fs::create_dir_all(&acts).unwrap();
    let row = serde_json::json!({
        "id": act, "facet": "work", "activity": "email", "stream": "import.email",
        "segments": [seg], "summary": format!("Mail {act}."),
        "participation": [{"name": name, "role": "corresponded", "source": "transcript",
            "confidence": 1.0, "context": "Corresponded in email."}]
    });
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(acts.join(format!("{day}.jsonl")))
        .unwrap();
    writeln!(file, "{row}").unwrap();
}

/// Each entity the facet holds: its name, type and addresses.
#[cfg(test)]
fn span_people(journal: &std::path::Path) -> Vec<(String, String, Value)> {
    solstone_core_facets::list_scoped_facet_entities(journal, "work", false, false)
        .unwrap()
        .iter()
        .map(|e| {
            (
                e.identity["name"].as_str().unwrap_or_default().to_owned(),
                e.identity["type"].as_str().unwrap_or_default().to_owned(),
                e.identity.get("emails").cloned().unwrap_or(Value::Null),
            )
        })
        .collect()
}

/// Every note the facet's entities hold, as written on disk.
#[cfg(test)]
fn span_notes(journal: &std::path::Path) -> String {
    solstone_core_facets::list_scoped_facet_entities(journal, "work", false, false)
        .unwrap()
        .iter()
        .map(|e| {
            std::fs::read_to_string(
                journal
                    .join("facets/work/entities")
                    .join(&e.entity_dir)
                    .join("observations.jsonl"),
            )
            .unwrap_or_default()
        })
        .collect()
}

#[cfg(test)]
#[test]
fn a_note_that_quotes_a_mail_header_records_no_correspondent() {
    let root = span_journal();
    let journal = root.path();
    std::fs::create_dir_all(journal.join("streams")).unwrap();
    std::fs::write(
        journal.join("streams/vault.json"),
        r#"{"name":"vault","kind":"observer","host":null,"platform":null,"created_at":0,"last_day":null,"last_segment":null,"seq":1,"source":"obsidian","cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#,
    )
    .unwrap();
    let seg = journal.join("chronicle/20210510/vault/100000_60");
    std::fs::create_dir_all(&seg).unwrap();
    // A synced note: the owner's own text, which pastes a fare alert.
    std::fs::write(
        seg.join("note_transcript.md"),
        "From: Skyline Air <deals@skyline.example>\nTo: Pat Lee <pat@example.org>\n\nTrip ideas, to read later.\n",
    )
    .unwrap();
    let mut record = serde_json::json!({"id":"a","title":"Trip ideas","segments":["100000_60"]})
        .as_object()
        .unwrap()
        .clone();
    populate_backfill_activity_defaults(journal, "20210510", "work", "vault", &mut record);
    assert!(!record.contains_key("participation"), "{record:?}");
}

#[cfg(test)]
#[test]
fn an_email_names_who_it_was_written_to_and_never_the_owner_or_a_copied_bystander() {
    let root = span_journal();
    let journal = root.path();
    let seg = journal.join("chronicle/20210510/import.email/100000_0");
    std::fs::create_dir_all(&seg).unwrap();
    let line = serde_json::json!({
        "speaker": "You", "is_owner": true, "text": "Body",
        "to": ["Jordan Hale", "Doe, Jane"], "cc": ["Casey Bystander"],
        "reply_to": {"author": "Sam Reyes", "from": "sam@example.com", "text": "Earlier."},
        "email": {"from": "jordan@hale.example", "to_addresses": ["jordan@hale.example", "jane@example.com"]},
    });
    std::fs::write(
        seg.join("conversation_transcript.jsonl"),
        format!("{line}\n"),
    )
    .unwrap();
    let mut record = serde_json::json!({"id":"a","title":"Mail","segments":["100000_0"]})
        .as_object()
        .unwrap()
        .clone();
    populate_backfill_activity_defaults(journal, "20210510", "work", "import.email", &mut record);
    let rows: Vec<(&str, &str, &str)> = record["participation"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["name"].as_str().unwrap(),
                p["role"].as_str().unwrap(),
                p["context"].as_str().unwrap(),
            )
        })
        .collect();
    // A "Last, First" recipient is one person: names come from the exchange's
    // own list of recipients, never from splitting a header line.
    assert_eq!(
        rows,
        vec![
            ("Doe, Jane", "corresponded", "Corresponded in email."),
            ("Sam Reyes", "corresponded", "Corresponded in email reply."),
        ]
    );
}

#[cfg(test)]
#[test]
fn an_imported_chat_runs_on_and_names_its_writers_but_not_a_closed_account() {
    use solstone_core_system::activity_state::CoalesceScope;
    let root = span_journal();
    let journal = root.path();
    for (stream, posts, closed) in [
        (
            "import.facebook_messenger.0123456789ab",
            "import.facebook",
            "Facebook user",
        ),
        (
            "import.linkedin_messages.0123456789ab",
            "import.linkedin",
            "LinkedIn Member",
        ),
    ] {
        let seg = journal.join(format!("chronicle/20210510/{stream}/100000_300"));
        std::fs::create_dir_all(&seg).unwrap();
        std::fs::write(
        seg.join("conversation_transcript.jsonl"),
        concat!(
            "{\"title\":\"Sam Reyes\"}\n",
            "{\"speaker\":\"Sam Reyes\",\"is_owner\":false,\"text\":\"Friday?\"}\n",
            "{\"speaker\":\"You\",\"is_owner\":true,\"text\":\"yes\"}\n",
            "{\"speaker\":\"CLOSED\",\"speaker_role\":\"unknown\",\"is_owner\":false,\"text\":\"me too\"}\n",
        )
        .replace("CLOSED", closed),
    )
    .unwrap();
        assert!(matches!(
            segment_coalesce_scope(journal, &seg, Some(stream)),
            CoalesceScope::ContinuousStream
        ));
        assert!(matches!(
            segment_coalesce_scope(journal, &seg, Some(posts)),
            CoalesceScope::DiscreteItem
        ));
        let mut record = serde_json::json!({"id":"a","title":"Chat","segments":["100000_300"]})
            .as_object()
            .unwrap()
            .clone();
        populate_backfill_activity_defaults(journal, "20210510", "work", stream, &mut record);
        let names: Vec<&str> = record["participation"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["Sam Reyes"]);
    }
}

#[cfg(test)]
#[test]
fn two_correspondents_who_share_a_name_are_counted_and_addressed_apart() {
    let root = span_journal();
    let journal = root.path();
    let (a, b) = ("chris.a@example.com", "chris.b@example.net");
    span_email(journal, "20210510", "100000_0", "act_1", "Chris Park", a);
    span_email(journal, "20210510", "110000_0", "act_2", "Chris Park", b);
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    // One mail each is nobody seen twice.
    assert_eq!(span_people(journal), vec![]);
    // The first of them writes again on another day: that one is a person,
    // and the other's address is no part of them.
    span_email(journal, "20210517", "100000_0", "act_3", "Chris Park", a);
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    let one = vec![(
        "Chris Park".to_owned(),
        "Person".to_owned(),
        serde_json::json!([a]),
    )];
    assert_eq!(span_people(journal), one);
    // Read again now that a Chris Park exists: the other sender is still not them.
    std::fs::remove_file(journal.join("awareness/backfill_span_state.json")).unwrap();
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(span_people(journal), one);
    // The other writes again too. The facet holds one person of a name, so
    // they get no entity, and nothing of theirs is added to the first's.
    span_email(journal, "20210524", "100000_0", "act_4", "Chris Park", b);
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(span_people(journal), one);
    assert!(!span_notes(journal).contains("act_2") && !span_notes(journal).contains("act_4"));
    // And again, now that both have earned it.
    std::fs::remove_file(journal.join("awareness/backfill_span_state.json")).unwrap();
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(span_people(journal), one);
    assert!(!span_notes(journal).contains("act_4"));
}

#[cfg(test)]
#[test]
fn a_span_read_again_leaves_a_person_whose_names_it_already_has_untouched() {
    fn files(dir: &std::path::Path) -> BTreeMap<std::path::PathBuf, Vec<u8>> {
        let mut found = BTreeMap::new();
        let mut dirs = vec![dir.to_path_buf()];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    dirs.push(path);
                } else {
                    found.insert(path.clone(), std::fs::read(path).unwrap());
                }
            }
        }
        found
    }
    // A person who wrote three times, the third time as `third`: how often the
    // journal's entities are listed when the span is read again from the start.
    let read_again = |third: &str| -> usize {
        let root = span_journal();
        let journal = root.path();
        let address = "samira@example.com";
        span_email(
            journal,
            "20210510",
            "100000_0",
            "act_1",
            "Samira Patel",
            address,
        );
        span_email(
            journal,
            "20210517",
            "100000_0",
            "act_2",
            "Samira Patel",
            address,
        );
        span_email(journal, "20210524", "100000_0", "act_3", third, address);
        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        let people =
            solstone_core_facets::list_scoped_facet_entities(journal, "work", false, false)
                .unwrap();
        assert_eq!(people.len(), 1);
        // Whichever name the person goes by, the other is kept beside it.
        let names: BTreeSet<&str> = std::iter::once(&people[0].identity["name"])
            .chain(people[0].identity["aka"].as_array().into_iter().flatten())
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(names, BTreeSet::from(["Samira Patel", third]));
        let entity = journal.join("entities").join(&people[0].entity_dir);
        let before = files(&entity);

        std::fs::remove_file(journal.join("awareness/backfill_span_state.json")).unwrap();
        solstone_core_entity::reset_test_counters();
        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        let listings = solstone_core_entity::entities_dir_listing_count();
        // The name is there, so nothing of the person is written.
        assert_eq!(files(&entity), before);
        listings
    };
    // A second name the person already has costs a read of the journal's
    // entities no more than having one name does.
    let one_name = read_again("Samira Patel");
    assert!(one_name > 0);
    assert_eq!(read_again("Samira K Patel"), one_name);
}

#[cfg(test)]
#[test]
fn two_recurring_correspondents_of_one_name_read_together_stay_apart() {
    let root = span_journal();
    let journal = root.path();
    let (a, b) = ("chris.a@example.com", "chris.b@example.net");
    span_email(journal, "20210510", "100000_0", "act_1", "Chris Park", a);
    span_email(journal, "20210510", "110000_0", "act_2", "Chris Park", b);
    span_email(journal, "20210517", "100000_0", "act_3", "Chris Park", a);
    span_email(journal, "20210517", "110000_0", "act_4", "Chris Park", b);
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    // Both earned it in one reading. One of them is the Chris Park the facet
    // holds; the other is not folded into them.
    assert_eq!(
        span_people(journal),
        vec![(
            "Chris Park".to_owned(),
            "Person".to_owned(),
            serde_json::json!([a]),
        )]
    );
    let notes = span_notes(journal);
    assert!(
        notes.contains("act_1") && notes.contains("act_3"),
        "{notes}"
    );
    assert!(
        !notes.contains("act_2") && !notes.contains("act_4"),
        "{notes}"
    );
}

#[cfg(test)]
#[test]
fn a_mailing_or_one_busy_day_makes_no_person() {
    let root = span_journal();
    let journal = root.path();
    // A service signing as a person, from a shared mailbox, week after week.
    for (day, act) in [("20210510", "act_1"), ("20210517", "act_2")] {
        span_email(
            journal,
            day,
            "100000_0",
            act,
            "Sarah from Acme",
            "hello@acme.example",
        );
        span_email(
            journal,
            day,
            "110000_0",
            &format!("{act}b"),
            "Lee Chen",
            "updates@shop.example",
        );
    }
    // A real person, but only ever on one day.
    span_email(
        journal,
        "20210601",
        "100000_0",
        "act_5",
        "Samira Patel",
        "samira@example.com",
    );
    span_email(
        journal,
        "20210601",
        "110000_0",
        "act_6",
        "Samira Patel",
        "samira@example.com",
    );
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(span_people(journal), vec![]);
    assert!(signs_as_a_service("Dana via LinkedIn"));
    assert!(!is_bulk_or_automated_actor("Notes from Underground", None));
    assert!(is_bulk_or_automated_actor(
        "Acme",
        Some("no-reply@acme.example")
    ));
    assert!(is_bulk_or_automated_actor(
        "Acme",
        Some("acme-notifications@mail.example")
    ));
    assert!(!is_bulk_or_automated_actor(
        "Samira Patel",
        Some("samira.patel@example.com")
    ));
    assert!(!is_bulk_or_automated_actor(
        "Teamo Reyes",
        Some("teamo@example.com")
    ));
}

#[cfg(test)]
#[test]
fn a_note_the_owner_removed_is_not_written_again() {
    let root = span_journal();
    let journal = root.path();
    for (day, act) in [("20210510", "act_1"), ("20210517", "act_2")] {
        span_email(
            journal,
            day,
            "100000_0",
            act,
            "Samira Patel",
            "samira@example.com",
        );
    }
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    let scoped =
        solstone_core_facets::list_scoped_facet_entities(journal, "work", false, false).unwrap();
    let live = || {
        solstone_core_facets::read_live_observations(
            journal,
            "work",
            &scoped[0].entity_dir,
            solstone_core_facets::ObservationReadQuery::default(),
        )
        .unwrap()
        .items
        .len()
    };
    assert_eq!(live(), 2);
    // Every note is retired, the way a removal leaves it on disk.
    let path = journal
        .join("facets/work/entities")
        .join(&scoped[0].entity_dir)
        .join("observations.jsonl");
    let retired = std::fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(|line| {
            let mut row: Value = serde_json::from_str(line).unwrap();
            row["retired"] = serde_json::json!({"at": 1, "by": "owner"});
            format!("{row}\n")
        })
        .collect::<String>();
    std::fs::write(&path, retired).unwrap();
    assert_eq!(live(), 0);
    // The same history read again, as after any change to it.
    std::fs::remove_file(journal.join("awareness/backfill_span_state.json")).unwrap();
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(live(), 0);
}

#[cfg(test)]
#[test]
fn a_note_the_owner_reworded_is_not_written_again_as_it_was() {
    let root = span_journal();
    let journal = root.path();
    for (day, act) in [("20210510", "act_1"), ("20210517", "act_2")] {
        span_email(
            journal,
            day,
            "100000_0",
            act,
            "Samira Patel",
            "samira@example.com",
        );
    }
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    let scoped =
        solstone_core_facets::list_scoped_facet_entities(journal, "work", false, false).unwrap();
    let path = journal
        .join("facets/work/entities")
        .join(&scoped[0].entity_dir)
        .join("observations.jsonl");
    // Each note reworded, the way an edit leaves it on disk: the new words,
    // and what it said before kept as its history.
    let reworded = std::fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(|line| {
            let mut row: Value = serde_json::from_str(line).unwrap();
            row["history"] = serde_json::json!([{
                "content": row["content"], "observed_at": row["observed_at"],
                "source_day": row["source_day"],
            }]);
            row["content"] = Value::String(format!("In my words, {}", row["id"]));
            format!("{row}\n")
        })
        .collect::<String>();
    std::fs::write(&path, reworded).unwrap();
    std::fs::remove_file(journal.join("awareness/backfill_span_state.json")).unwrap();
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    let live = solstone_core_facets::read_live_observations(
        journal,
        "work",
        &scoped[0].entity_dir,
        solstone_core_facets::ObservationReadQuery::default(),
    )
    .unwrap()
    .items;
    assert_eq!(live.len(), 2, "{live:?}");
}

#[cfg(test)]
#[test]
fn the_span_is_read_again_when_its_inputs_change_and_not_when_the_day_does() {
    let root = span_journal();
    let journal = root.path();
    for (day, act) in [("20210510", "act_1"), ("20210517", "act_2")] {
        span_email(
            journal,
            day,
            "100000_0",
            act,
            "Samira Patel",
            "samira@example.com",
        );
    }
    let stamp = journal.join("awareness/backfill_span_state.json");
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    let first = std::fs::read(&stamp).unwrap();
    let written = std::fs::metadata(&stamp).unwrap().modified().unwrap();
    consolidate_historical_backfill_span(journal, SPAN_NOW + 3 * 86_400_000).unwrap();
    assert_eq!(std::fs::read(&stamp).unwrap(), first);
    assert_eq!(
        std::fs::metadata(&stamp).unwrap().modified().unwrap(),
        written
    );

    // Hiding a name is a change to what the span may promote.
    let days = vec!["20210510".to_owned(), "20210517".to_owned()];
    let facets = vec!["work".to_owned()];
    let before = backfill_span_fingerprint(journal, &days, &facets);
    std::fs::write(
        journal.join("facets/work/hidden-names.json"),
        r#"{"names":["Samira Patel"]}"#,
    )
    .unwrap();
    assert_ne!(backfill_span_fingerprint(journal, &days, &facets), before);
}

#[cfg(test)]
#[test]
fn a_refusal_is_reported_once_and_the_span_is_tried_again_when_it_changes() {
    let root = span_journal();
    let journal = root.path();
    for (day, act) in [("20210510", "act_1"), ("20210517", "act_2")] {
        span_email(
            journal,
            day,
            "100000_0",
            act,
            "Samira Patel",
            "samira@example.com",
        );
    }
    // What the facet hides cannot be read, so nobody in it can be promoted.
    let hides = journal.join("facets/work/hidden-names.json");
    std::fs::write(&hides, "{").unwrap();
    let stamp = journal.join("awareness/backfill_span_state.json");
    let failed = || {
        serde_json::from_slice::<Value>(&std::fs::read(&stamp).unwrap()).unwrap()["failed"].clone()
    };
    assert!(consolidate_historical_backfill_span(journal, SPAN_NOW).is_err());
    assert!(failed().is_string());
    // Nothing it reads has changed: it is not read again, nor reported again.
    let written = std::fs::metadata(&stamp).unwrap().modified().unwrap();
    assert_eq!(
        consolidate_historical_backfill_span(journal, SPAN_NOW),
        Ok(())
    );
    assert_eq!(
        std::fs::metadata(&stamp).unwrap().modified().unwrap(),
        written
    );
    assert_eq!(span_people(journal), vec![]);
    // The file is put right, which is a change to what the span reads.
    std::fs::write(&hides, r#"{"names":[]}"#).unwrap();
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert!(failed().is_null());
    assert_eq!(span_people(journal).len(), 1);
}

#[cfg(test)]
#[test]
fn a_correspondent_an_older_version_read_from_header_like_text_counts_toward_nobody() {
    use std::io::Write;
    let root = span_journal();
    let journal = root.path();
    let acts = journal.join("facets/work/activities");
    std::fs::create_dir_all(&acts).unwrap();
    for (day, act) in [("20210510", "act_1"), ("20210517", "act_2")] {
        std::fs::create_dir_all(
            journal
                .join("chronicle")
                .join(day)
                .join("import.text/100000_0"),
        )
        .unwrap();
        let row = serde_json::json!({
            "id": act, "facet": "work", "activity": "note", "stream": "import.text",
            "segments": ["100000_0"], "summary": "Trip ideas.",
            "participation": [{"name": "Skyline Air", "role": "corresponded",
                "source": "transcript", "confidence": 1.0,
                "context": "Corresponded in message."}]
        });
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(acts.join(format!("{day}.jsonl")))
            .unwrap();
        writeln!(file, "{row}").unwrap();
    }
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(span_people(journal), vec![]);
}

#[cfg(test)]
#[test]
fn a_name_a_talent_shortened_still_finds_its_address() {
    let root = span_journal();
    let journal = root.path();
    for (day, act) in [("20210510", "act_1"), ("20210517", "act_2")] {
        span_email(
            journal,
            day,
            "100000_0",
            act,
            "Christopher Adams",
            "chris@example.com",
        );
    }
    // The participation talent later wrote the name its own way on one day.
    let path = journal.join("facets/work/activities/20210517.jsonl");
    let shortened = std::fs::read_to_string(&path)
        .unwrap()
        .replace("Christopher Adams", "Chris Adams");
    std::fs::write(&path, shortened).unwrap();
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    // One person, seen on two days, with the address the exchanges give.
    assert_eq!(
        span_people(journal),
        vec![(
            "Christopher Adams".to_owned(),
            "Person".to_owned(),
            serde_json::json!(["chris@example.com"]),
        )]
    );
}

#[cfg(test)]
#[test]
fn someone_a_note_to_self_only_names_is_mentioned_and_never_a_correspondent() {
    let root = span_journal();
    let journal = root.path();
    let seg = journal.join("chronicle/20210510/import.email/100000_0");
    std::fs::create_dir_all(seg.join("talents")).unwrap();
    let header = serde_json::json!({"source": "email", "email": {"account": "me@hale.example"}});
    let line = serde_json::json!({
        "speaker": "You", "is_owner": true, "text": "Ask Sam Reyes about the lease.",
        "to": ["me@hale.example"],
        "email": {"from": "me@hale.example", "to_addresses": ["me@hale.example"]},
    });
    std::fs::write(
        seg.join("conversation_transcript.jsonl"),
        format!("{header}\n{line}\n"),
    )
    .unwrap();
    std::fs::write(
        seg.join("talents/sense.json"),
        serde_json::json!({"entities": [
            {"type": "Person", "name": "Sam Reyes", "level": "high", "context": "Named in the note."}
        ]})
        .to_string(),
    )
    .unwrap();
    let mut record = serde_json::json!({"id":"a","title":"Mail","segments":["100000_0"]})
        .as_object()
        .unwrap()
        .clone();
    populate_backfill_activity_defaults(journal, "20210510", "work", "import.email", &mut record);
    let rows: Vec<(&str, &str)> = record["participation"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["name"].as_str().unwrap(), p["role"].as_str().unwrap()))
        .collect();
    // No message passed between the owner and the person the text names.
    assert_eq!(rows, vec![("Sam Reyes", "mentioned")]);
}

#[cfg(test)]
#[test]
fn the_mailbox_an_email_was_synced_from_is_the_owners() {
    let root = span_journal();
    let journal = root.path();
    let seg = journal.join("chronicle/20210510/import.email/100000_0");
    std::fs::create_dir_all(&seg).unwrap();
    // A note to self: the recipient's label is the bare address, and the
    // journal has no entity for the owner yet.
    let header = serde_json::json!({"source": "email", "email": {"account": "Me@Hale.example"}});
    let line = serde_json::json!({
        "speaker": "You", "is_owner": true, "text": "Body",
        "to": ["me@hale.example", "Sam Reyes"],
        "email": {"from": "me@hale.example", "to_addresses": ["me@hale.example", "sam@example.com"]},
    });
    std::fs::write(
        seg.join("conversation_transcript.jsonl"),
        format!("{header}\n{line}\n"),
    )
    .unwrap();
    let mut record = serde_json::json!({"id":"a","title":"Mail","segments":["100000_0"]})
        .as_object()
        .unwrap()
        .clone();
    populate_backfill_activity_defaults(journal, "20210510", "work", "import.email", &mut record);
    let names: Vec<&str> = record["participation"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["Sam Reyes"]);
}

#[cfg(test)]
#[test]
fn email_owner_aliases_are_excluded_in_defaults_and_span_consolidation_including_mixed_days() {
    let root = span_journal();
    let journal = root.path();

    // Secondary alias persisted by the email source under config/email/account.json.
    std::fs::create_dir_all(journal.join("config/email")).unwrap();
    std::fs::write(
        journal.join("config/email/account.json"),
        serde_json::json!({
            "provider": "gmail",
            "account": "me@hale.example",
            "mailbox": "[Gmail]/All Mail",
            "owner_aliases": ["me@hale.example", "alt@old-domain.example"],
            "connected_at": "2026-11-27T00:00:00Z"
        })
        .to_string(),
    )
    .unwrap();

    // 1. populate_backfill_activity_defaults excludes secondary alias even under another label.
    let seg = journal.join("chronicle/20210510/import.email/100000_0");
    std::fs::create_dir_all(&seg).unwrap();
    let header = serde_json::json!({"source": "email", "email": {"account": "me@hale.example"}});
    let line = serde_json::json!({
        "speaker": "You", "is_owner": true, "text": "Body",
        "to": ["J. Old Alias", "Sam Reyes"],
        "email": {"from": "me@hale.example", "to_addresses": ["alt@old-domain.example", "sam@example.com"]},
    });
    std::fs::write(
        seg.join("conversation_transcript.jsonl"),
        format!("{header}\n{line}\n"),
    )
    .unwrap();
    let mut record = serde_json::json!({"id":"a","title":"Mail","segments":["100000_0"]})
        .as_object()
        .unwrap()
        .clone();
    populate_backfill_activity_defaults(journal, "20210510", "work", "import.email", &mut record);
    let names: Vec<&str> = record["participation"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["Sam Reyes"]);

    // 2. Mixed closed live + historical email days: span consolidation promotes
    // recurring email correspondents on mixed days, excludes secondary owner aliases,
    // and never reads live-stream activities.
    for (day, act_id) in [("20210601", "act_m1"), ("20210602", "act_m2")] {
        // Live recording segment makes the day mixed (not backfill-only).
        let live = journal.join(format!("chronicle/{day}/default/090000_300"));
        std::fs::create_dir_all(&live).unwrap();
        std::fs::write(live.join("audio.jsonl"), "{}\n").unwrap();

        // Historical email segment on the same mixed day.
        span_email(
            journal,
            day,
            "140000_0",
            act_id,
            "Morgan Patel",
            "morgan@example.com",
        );

        // Append both a live-stream activity (must be ignored by span consolidation)
        // and an email activity addressing the owner's secondary alias (must be excluded).
        let acts_path = journal.join(format!("facets/work/activities/{day}.jsonl"));
        let mut content = std::fs::read_to_string(&acts_path).unwrap_or_default();
        content.push_str(&format!(
            "{}\n",
            serde_json::json!({
                "id": format!("live_{day}"),
                "stream": "default",
                "title": "Live meeting",
                "segments": ["090000_300"],
                "participation": [{"name": "Live Only Person", "role": "heard", "context": "Spoke live."}]
            })
        ));
        let alias_seg = journal.join(format!("chronicle/{day}/import.email/150000_0"));
        std::fs::create_dir_all(&alias_seg).unwrap();
        std::fs::write(
            alias_seg.join("conversation_transcript.jsonl"),
            format!(
                "{}\n{}\n",
                serde_json::json!({"source": "email", "email": {"account": "me@hale.example"}}),
                serde_json::json!({
                    "speaker": "You", "is_owner": true, "text": "Self note",
                    "to": ["J. Old Alias"],
                    "email": {"from": "me@hale.example", "to_addresses": ["alt@old-domain.example"]},
                })
            ),
        )
        .unwrap();
        content.push_str(&format!(
            "{}\n",
            serde_json::json!({
                "id": format!("alias_{day}"),
                "stream": "import.email",
                "title": "Self alias note",
                "segments": ["150000_0"],
                "participation": [{"name": "J. Old Alias", "role": "corresponded", "context": "Note to alias."}]
            })
        ));
        std::fs::write(&acts_path, content).unwrap();
    }

    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    let promoted: Vec<String> = span_people(journal)
        .into_iter()
        .map(|(name, _, _)| name)
        .collect();
    assert_eq!(
        promoted,
        vec!["Morgan Patel".to_owned()],
        "mixed-day email correspondent promoted while live-only person and owner alias stayed out"
    );
}

#[cfg(all(test, feature = "glow-dev"))]
#[test]
fn possible_names_follow_sense_for_a_published_glow_with_one_voice_clip() {
    use solstone_core_segment::glow::runs;
    use solstone_core_talent_runtime::possible_names::{TALENT, transcript_skip_reason};
    let day = "20260101";
    let (segment, stream) = ("120000_300", Some("lab_glow"));
    let pcm = [3u8; 3200];
    let select = |parts: &[(u64, &[u8])]| {
        let root = tempfile::tempdir().unwrap();
        let dir = runs::voice_fixture(root.path(), parts, &[], false);
        let header = serde_json::json!({"raw": "glow-0.gwav", "_solstone_processing": {
            "schema": "solstone.processing.v1", "handler": "transcribe",
            "state": "analyzed", "input_size": 3244}});
        let row =
            serde_json::json!({"start": "00:00:01", "speaker": 1, "text": "Liz, can you call"});
        for index in 0..parts.len() {
            std::fs::write(
                dir.join(format!("glow-{index}.gtext")),
                format!(
                    "{}\n{row}\n",
                    header
                        .to_string()
                        .replace("glow-0", &format!("glow-{index}"))
                ),
            )
            .unwrap();
        }
        let context = ThinkContext::new(
            root.path(),
            day.into(),
            root.path().join("chronicle").join(day),
            1,
        )
        .unwrap();
        let mut by_name = BTreeMap::new();
        by_name.insert(
            TALENT.to_owned(),
            TalentConfig {
                key: TALENT.to_owned(),
                file: root
                    .path()
                    .join("possible_names.md")
                    .to_string_lossy()
                    .into_owned(),
                metadata: Map::new(),
                body: String::new(),
            },
        );
        let mut log = RunLogWriter::open(&context.journal, &context.day, "test");
        let selected = select_agents(
            &context,
            &mut log,
            &by_name,
            &Map::new(),
            &dir,
            segment,
            stream,
            false,
        )
        .unwrap()
        .into_iter()
        .map(|config| config.key.clone())
        .collect::<Vec<_>>();
        (selected, transcript_skip_reason(&dir))
    };
    assert_eq!(select(&[(0, &pcm)]), (vec![TALENT.to_owned()], None));
    // Separate clips would need one file each: skipped, and countable.
    assert_eq!(
        select(&[(0, &pcm), (5000, &pcm)]),
        (vec![], Some("glow_voice_clips"))
    );
}

#[cfg(test)]
#[test]
fn retrying_work_held_on_a_list_of_connections_lets_it_go() {
    use solstone_core_system::work_retry;
    let root = tempfile::tempdir().unwrap();
    let day = "20230105";
    let (segment, stream) = ("120000_299", Some("import.linkedin"));
    let day_dir = root.path().join("chronicle").join(day);
    let directory = day_dir.join("import.linkedin").join(segment);
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(directory.join("connections_transcript.md"), "Theo Park").unwrap();
    let mut context = ThinkContext::new(root.path(), day.into(), day_dir, 1).unwrap();
    let unit = segment_talent_unit(&context, &directory, segment, stream, "sense");
    let id = unit.id().unwrap();
    let input = work_retry::input::current(root.path(), &unit).unwrap();
    work_retry::observe_held(root.path(), &unit, "send_failed", &input).unwrap();
    work_retry::request(root.path(), &unit).unwrap();
    let attempt = work_retry::read(root.path(), &id)
        .unwrap()
        .unwrap()
        .permission(&input, work_retry::DECLARED_FIXES)
        .unwrap();
    context.retry = Some((unit.clone(), attempt));
    let mut log = RunLogWriter::open(&context.journal, &context.day, "test");
    let result = retry_talent(&context, &mut log, &unit).unwrap();
    assert_eq!((result.success, result.failed), (0, 0));
    let left = work_retry::read(root.path(), &id).unwrap();
    assert!(left.is_none_or(|record| !record.held));
}

#[cfg(test)]
#[test]
fn held_entities_detection_is_set_aside_and_survives_retry_talent_guard() {
    use solstone_core_system::work_retry;
    let root = tempfile::tempdir().unwrap();
    let day = "20260101";
    let (segment, stream) = ("120000_300", Some("notes"));
    let directory = root
        .path()
        .join("chronicle")
        .join(day)
        .join("notes")
        .join(segment);
    std::fs::create_dir_all(directory.join("talents")).unwrap();
    std::fs::write(directory.join("talents/sense.json"), b"{}").unwrap();

    let context = ThinkContext::new(
        root.path(),
        day.into(),
        root.path().join("chronicle").join(day),
        1,
    )
    .unwrap();
    let unit = segment_talent_unit(&context, &directory, segment, stream, "entities:detection");
    let id = unit.id().unwrap();

    // Pre-worker dispatch failure records a hold immediately, and a second
    // observation never clobbers the durable worker/first reason.
    observe_nongating_hold(
        &context,
        Some(&directory),
        segment,
        stream,
        "entities:detection",
        "send_failed",
    );
    let first = work_retry::read(root.path(), &id).unwrap().unwrap();
    assert!(first.held);
    assert_eq!(first.reason, "send_failed");
    observe_nongating_hold(
        &context,
        Some(&directory),
        segment,
        stream,
        "entities:detection",
        "worker_failed",
    );
    assert_eq!(
        work_retry::read(root.path(), &id).unwrap().unwrap().reason,
        "send_failed"
    );

    // Ordinary selection sees the hold and skips it as set_aside.
    let mut by_name = BTreeMap::new();
    by_name.insert(
        "entities:detection".to_owned(),
        TalentConfig {
            key: "entities:detection".to_owned(),
            file: root
                .path()
                .join("entities_detection.md")
                .to_string_lossy()
                .into_owned(),
            metadata: Map::new(),
            body: String::new(),
        },
    );
    let mut log = RunLogWriter::open(&context.journal, &context.day, "test");
    let selected = select_agents(
        &context,
        &mut log,
        &by_name,
        &Map::new(),
        &directory,
        segment,
        stream,
        false,
    )
    .unwrap();
    assert!(
        selected.is_empty(),
        "held entities:detection must be set aside on ordinary pass"
    );

    // retry_talent must NOT release a held entities:detection unit merely because
    // segment_pending_talents excludes non-gating talents.
    let mut retry_ctx = context.clone();
    work_retry::request(root.path(), &unit).unwrap();
    let input = work_retry::input::current(root.path(), &unit).unwrap();
    let attempt = work_retry::read(root.path(), &id)
        .unwrap()
        .unwrap()
        .permission(&input, work_retry::DECLARED_FIXES)
        .unwrap();
    retry_ctx.retry = Some((unit.clone(), attempt));
    // With no talent config on disk, retry_talent fails at config lookup AFTER passing
    // the segment_pending_talents guard — proving the guard did not drop the hold!
    let err = retry_talent(&retry_ctx, &mut log, &unit)
        .expect_err("expected disabled/missing talent config error, not silent hold drop");
    assert!(!err.to_string().is_empty());
    assert!(
        work_retry::read(root.path(), &id).unwrap().unwrap().held,
        "retry_talent must keep the hold intact instead of dropping it via segment_pending_talents"
    );
}

#[cfg(test)]
#[test]
fn backfill_span_fingerprint_tracks_detected_entities_jsonl_and_consolidate_reports_unreadable_files()
 {
    let root = span_journal();
    let journal = root.path();
    for day in ["20210510", "20210517"] {
        std::fs::create_dir_all(
            journal
                .join("chronicle")
                .join(day)
                .join("import.email/100000_0"),
        )
        .unwrap();
    }
    let days = vec!["20210510".to_owned(), "20210517".to_owned()];
    let facets = vec!["work".to_owned()];

    // 1. Fingerprint detects writes/changes under facets/<facet>/entities/<day>.jsonl.
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(span_people(journal), vec![]);
    let before_fp = backfill_span_fingerprint(journal, &days, &facets);

    let entities_dir = journal.join("facets/work/entities");
    std::fs::create_dir_all(&entities_dir).unwrap();
    for day in ["20210510", "20210517"] {
        std::fs::write(
            entities_dir.join(format!("{day}.jsonl")),
            format!(
                "{}\n",
                serde_json::json!({
                    "id": "elena-vance",
                    "type": "Person",
                    "name": "Elena Vance",
                    "description": "Met on architecture review.",
                    "centrality": "high",
                    "segments": ["import.email/100000_0"]
                })
            ),
        )
        .unwrap();
    }
    assert_ne!(
        backfill_span_fingerprint(journal, &days, &facets),
        before_fp,
        "fingerprint must reflect facets/<facet>/entities/<day>.jsonl"
    );
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(
        span_people(journal)
            .into_iter()
            .map(|(name, _, _)| name)
            .collect::<Vec<_>>(),
        vec!["Elena Vance".to_owned()]
    );

    // 2. Corrupt detected-entity JSONL reports an error and persists `failed` in the stamp.
    let bad_entities = entities_dir.join("20210517.jsonl");
    std::fs::write(&bad_entities, "{not valid json\n").unwrap();
    let err = consolidate_historical_backfill_span(journal, SPAN_NOW)
        .expect_err("corrupt detected entities jsonl must fail consolidation");
    assert!(err.contains("work entities 20210517"), "err={err}");
    assert_eq!(
        solstone_core_system::backfill_span_state::read_failure(journal)
            .unwrap()
            .as_deref(),
        Some(err.as_str())
    );

    // Repair detected entities and verify corrupt activities JSONL also fails and persists.
    std::fs::write(&bad_entities, "").unwrap();
    let acts_dir = journal.join("facets/work/activities");
    std::fs::create_dir_all(&acts_dir).unwrap();
    let bad_acts = acts_dir.join("20210510.jsonl");
    std::fs::write(&bad_acts, "{broken activity row\n").unwrap();
    let act_err = consolidate_historical_backfill_span(journal, SPAN_NOW)
        .expect_err("corrupt activities jsonl must fail consolidation");
    assert!(
        act_err.contains("work activities 20210510"),
        "act_err={act_err}"
    );
    assert_eq!(
        solstone_core_system::backfill_span_state::read_failure(journal)
            .unwrap()
            .as_deref(),
        Some(act_err.as_str())
    );

    // Repair activities and confirm consolidation clears the persisted failure.
    std::fs::write(&bad_acts, "").unwrap();
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(
        solstone_core_system::backfill_span_state::read_failure(journal),
        Ok(None)
    );
}

/// One recording on `day`: what its sense named, as `(type, name, level)`, and
/// the detections filed from it. Static sense gives each entity a facet and its
/// detections carry the level; live sense and the model's answer do neither.
#[cfg(test)]
fn span_detect(
    journal: &std::path::Path,
    day: &str,
    stream: &str,
    segment: &str,
    static_shape: bool,
    named: &[(&str, &str, &str)],
) {
    let directory = journal
        .join("chronicle")
        .join(day)
        .join(stream)
        .join(segment);
    std::fs::create_dir_all(directory.join("talents")).unwrap();
    let entities: Vec<Value> = named
        .iter()
        .map(|(kind, name, level)| {
            let mut entity = serde_json::json!({
                "type": kind, "name": name, "level": level, "context": "Came up in notes."
            });
            if static_shape {
                entity["facet"] = "work".into();
            }
            entity
        })
        .collect();
    let sense = serde_json::json!({
        "facets": [{"facet": "work", "level": "high", "activity": "Notes."}],
        "entities": entities,
    });
    std::fs::write(directory.join("talents/sense.json"), sense.to_string()).unwrap();
    let detections: Vec<Value> = named
        .iter()
        .map(|(_, name, level)| {
            let mut detection = serde_json::json!({
                "name": name, "facet": "work", "description": format!("About {name}.")
            });
            if static_shape {
                detection["centrality"] = (*level).into();
            }
            detection
        })
        .collect();
    solstone_core_talent_runtime::entities::detection::apply_result(
        journal,
        &serde_json::json!({ "detections": detections }).to_string(),
        day,
        segment,
        Some(stream),
    )
    .unwrap();
}

/// The `(type, name)` of each entity the facet holds.
#[cfg(test)]
fn span_saved(journal: &std::path::Path) -> BTreeSet<(String, String)> {
    span_people(journal)
        .into_iter()
        .map(|(name, kind, _)| (kind, name))
        .collect()
}

#[cfg(test)]
fn span_kinds(named: &[(&str, &str)]) -> BTreeSet<(String, String)> {
    named
        .iter()
        .map(|(kind, name)| ((*kind).to_owned(), (*name).to_owned()))
        .collect()
}

#[cfg(test)]
#[test]
fn history_saves_the_named_only_person_and_tool_its_recordings_marked_central() {
    for static_shape in [true, false] {
        let root = span_journal();
        let journal = root.path();
        for (index, day) in ["20210510", "20210511", "20210512", "20210513", "20210514"]
            .into_iter()
            .enumerate()
        {
            let mut named = vec![
                ("Tool", "Obsidian", "high"),
                ("Tool", "Trello", "medium"),
                ("Company", "Fabrikam", "low"),
                ("Project", "Lighthouse", "medium"),
            ];
            if index < 2 {
                named.push(("Person", "Priya Raman", "high"));
                named.push(("Person", "Lee Park", "medium"));
                named.push(("Person", "Noor Haddad", "low"));
            }
            span_detect(
                journal,
                day,
                "import.chatgpt",
                "100000_0",
                static_shape,
                &named,
            );
        }

        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();

        assert_eq!(
            span_saved(journal),
            span_kinds(&[
                ("Person", "Priya Raman"),
                ("Project", "Lighthouse"),
                ("Tool", "Obsidian"),
            ]),
            "static_shape={static_shape}"
        );
    }
}

#[cfg(test)]
#[test]
fn a_level_is_read_for_the_rows_own_name_and_type() {
    let root = span_journal();
    let journal = root.path();
    for day in ["20210510", "20210511"] {
        // A friend who only came up, and a city of their name that mattered.
        span_detect(
            journal,
            day,
            "import.chatgpt",
            "100000_0",
            true,
            &[("Person", "Austin", "low"), ("Place", "Austin", "high")],
        );
        // The model's answer respells a name sense gave.
        span_detect(
            journal,
            day,
            "import.chatgpt",
            "110000_0",
            false,
            &[("Person", "Priya Raman", "low")],
        );
        std::fs::write(
            journal.join(format!(
                "chronicle/{day}/import.chatgpt/110000_0/talents/sense.json"
            )),
            serde_json::json!({
                "facets": [{"facet": "work", "level": "high", "activity": "Notes."}],
                "entities": [{"type": "Person", "name": "Pri\u{00fd}a Raman", "level": "high",
                    "context": "Came up in notes."}],
            })
            .to_string(),
        )
        .unwrap();
    }

    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();

    assert_eq!(
        span_saved(journal),
        span_kinds(&[("Person", "Priya Raman"), ("Place", "Austin")])
    );
}

#[cfg(test)]
#[test]
fn a_partly_history_day_counts_its_imported_recordings_and_only_them() {
    let root = span_journal();
    let journal = root.path();
    for day in ["20210601", "20210602"] {
        // A live recording makes the day only partly history.
        std::fs::create_dir_all(journal.join(format!("chronicle/{day}/default/090000_300")))
            .unwrap();
        std::fs::write(
            journal.join(format!("chronicle/{day}/default/090000_300/audio.jsonl")),
            "{}\n",
        )
        .unwrap();
        span_detect(
            journal,
            day,
            "default",
            "090000_300",
            false,
            &[
                ("Person", "Live Only", "high"),
                ("Person", "Noor Haddad", "high"),
            ],
        );
        span_detect(
            journal,
            day,
            "import.chatgpt",
            "140000_0",
            true,
            &[
                ("Person", "Morgan Patel", "high"),
                ("Person", "Noor Haddad", "low"),
            ],
        );
    }
    // A later live reading rewrites the first day's description.
    solstone_core_talent_runtime::entities::detection::apply_result(
        journal,
        &serde_json::json!({"detections": [
            {"name": "Morgan Patel", "facet": "work", "description": "Said while live."}
        ]})
        .to_string(),
        "20210601",
        "090000_300",
        Some("default"),
    )
    .unwrap();

    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();

    assert_eq!(
        span_saved(journal),
        span_kinds(&[("Person", "Morgan Patel")])
    );
    let notes = span_notes(journal);
    assert!(notes.contains("About Morgan Patel."), "{notes}");
    assert!(!notes.contains("Said while live."), "{notes}");
}

#[cfg(test)]
#[test]
fn a_company_only_named_in_passing_still_counts_its_days_toward_a_place() {
    let root = span_journal();
    let journal = root.path();
    let read = |day: &str, kind: &str, name: &str, level: &str| {
        span_detect(
            journal,
            day,
            "import.chatgpt",
            "100000_0",
            true,
            &[(kind, name, level)],
        );
    };
    // One day each way: a place, on both days.
    read("20210501", "Company", "Blue Door", "low");
    read("20210520", "Place", "Blue Door", "medium");
    // Read as a company more often than as a place, mostly in passing: still a
    // company, saved on the days that count toward one.
    for day in ["20210502", "20210503", "20210504"] {
        read(day, "Company", "Corner Press", "low");
    }
    read("20210505", "Company", "Corner Press", "high");
    read("20210511", "Place", "Corner Press", "medium");
    read("20210512", "Place", "Corner Press", "medium");

    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();

    assert_eq!(
        span_saved(journal),
        span_kinds(&[("Company", "Corner Press"), ("Place", "Blue Door")])
    );
}

#[test]
fn backfill_defaults_cache_is_lazy_single_scan_and_matches_principal_semantics() {
    let root = tempfile::tempdir().unwrap();
    let journal = root.path();
    for facet in ["work", "personal"] {
        solstone_core_facets::create_facet(journal, facet, facet, "", "", "", None).unwrap();
    }
    solstone_core_entity::save_entity_identity(
        journal,
        "owner",
        &serde_json::json!({
            "id": "owner",
            "name": "Alex Owner",
            "type": "Person",
            "is_principal": true,
            "emails": ["alex@example.com"],
        }),
        None,
    )
    .unwrap();
    solstone_core_entity::save_entity_identity(
        journal,
        "sam",
        &serde_json::json!({
            "id": "sam",
            "name": "Samira Patel",
            "type": "Person",
            "emails": ["sam@example.com"],
        }),
        None,
    )
    .unwrap();
    for facet in ["work", "personal"] {
        solstone_core_facets::save_facet_entity_link(journal, facet, "sam", "sam", &Map::new())
            .unwrap();
    }

    let day = "20260501";
    // 1. 0-person photo segment -> 0 scans.
    let photo_seg = journal.join("chronicle").join(day).join("photos/100000_0");
    std::fs::create_dir_all(photo_seg.join("talents")).unwrap();
    std::fs::write(
        photo_seg.join("image_transcript.md"),
        "A sunset over hills.\n",
    )
    .unwrap();
    std::fs::write(
        photo_seg.join("talents/sense.json"),
        r#"{"entities":[{"name":"Sunset","type":"Place","level":"high"}]}"#,
    )
    .unwrap();

    // 2. Assistant chat exchange -> 0 scans (written exchange lines ignored for assistant chats).
    let chat_seg = journal
        .join("chronicle")
        .join(day)
        .join("import.chatgpt/100100_0");
    std::fs::create_dir_all(&chat_seg).unwrap();
    std::fs::write(
        chat_seg.join("conversation_transcript.jsonl"),
        "{\"header\":true}\n{\"sender\":\"Samira Patel\",\"text\":\"hi\"}\n",
    )
    .unwrap();

    // 3. Spoken non-photo segment with `sense.json` Person and no audio speakers -> 0 scans.
    let spoken_seg = journal
        .join("chronicle")
        .join(day)
        .join("import.notes/100200_0");
    std::fs::create_dir_all(spoken_seg.join("talents")).unwrap();
    std::fs::write(spoken_seg.join("audio.jsonl"), "{}\n").unwrap();
    std::fs::write(
        spoken_seg.join("talents/sense.json"),
        r#"{"entities":[{"name":"Samira Patel","type":"Person","level":"high"}]}"#,
    )
    .unwrap();

    let mut cache = BackfillDefaultsCache::default();
    for (stream, seg) in [
        ("photos", "100000_0"),
        ("import.chatgpt", "100100_0"),
        ("import.notes", "100200_0"),
    ] {
        let mut rec = serde_json::json!({"segments": [seg], "description": "item"})
            .as_object()
            .unwrap()
            .clone();
        populate_backfill_activity_defaults_with_cache(
            journal, day, "work", stream, &mut rec, &mut cache,
        );
        assert!(rec.get("participation").is_none(), "stream={stream}");
    }
    assert_eq!(cache.entity_scan_count, 0);

    // 4. People-bearing segments across two facets -> exactly 1 entity scan total,
    // excluding principal and resolving Samira's entity_id in both facets.
    let photo_people = journal.join("chronicle").join(day).join("photos/100300_0");
    std::fs::create_dir_all(photo_people.join("talents")).unwrap();
    std::fs::write(photo_people.join("image_transcript.md"), "Two friends.\n").unwrap();
    std::fs::write(
        photo_people.join("talents/sense.json"),
        r#"{"entities":[{"name":"Alex Owner","type":"Person","level":"high"},{"name":"Samira Patel","type":"Person","level":"high"}]}"#,
    )
    .unwrap();
    for facet in ["work", "personal"] {
        let mut rec = serde_json::json!({"segments": ["100300_0"], "description": "photo"})
            .as_object()
            .unwrap()
            .clone();
        populate_backfill_activity_defaults_with_cache(
            journal, day, facet, "photos", &mut rec, &mut cache,
        );
        let parts = rec["participation"].as_array().unwrap();
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0]["name"], "Samira Patel");
        assert_eq!(parts[0]["entity_id"], "sam");
    }
    assert_eq!(cache.entity_scan_count, 1);

    // 5. Collision-loser folder with `is_principal: true` must not nullify the live winner principal.
    let loser_dir = journal.join("entities/z_owner_loser");
    std::fs::create_dir_all(&loser_dir).unwrap();
    std::fs::write(
        loser_dir.join("entity.json"),
        serde_json::to_vec(&serde_json::json!({
            "id": "owner",
            "name": "Loser Copy",
            "type": "Person",
            "is_principal": true,
        }))
        .unwrap(),
    )
    .unwrap();
    let mut rec_loser = serde_json::json!({"segments": ["100300_0"], "description": "photo"})
        .as_object()
        .unwrap()
        .clone();
    populate_backfill_activity_defaults(journal, day, "work", "photos", &mut rec_loser);
    let parts = rec_loser["participation"].as_array().unwrap();
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0]["name"], "Samira Patel");

    // 6. Non-bool truthy `"blocked": 1` on principal disqualifies it (matches `read_journal_principal`).
    std::fs::write(
        journal.join("entities/owner/entity.json"),
        serde_json::to_vec(&serde_json::json!({
            "id": "owner",
            "name": "Alex Owner",
            "type": "Person",
            "is_principal": true,
            "blocked": 1,
        }))
        .unwrap(),
    )
    .unwrap();
    let mut rec_blocked = serde_json::json!({"segments": ["100300_0"], "description": "photo"})
        .as_object()
        .unwrap()
        .clone();
    populate_backfill_activity_defaults(journal, day, "work", "photos", &mut rec_blocked);
    let names: Vec<&str> = rec_blocked["participation"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|p| p.get("name").and_then(Value::as_str))
        .collect();
    assert!(names.contains(&"Alex Owner"));

    // 7. Two live unblocked principals -> neither is treated as owner.
    std::fs::write(
        journal.join("entities/owner/entity.json"),
        serde_json::to_vec(&serde_json::json!({
            "id": "owner",
            "name": "Alex Owner",
            "type": "Person",
            "is_principal": true,
        }))
        .unwrap(),
    )
    .unwrap();
    solstone_core_entity::save_entity_identity(
        journal,
        "owner2",
        &serde_json::json!({
            "id": "owner2",
            "name": "Second Owner",
            "type": "Person",
            "is_principal": true,
        }),
        None,
    )
    .unwrap();
    let mut rec_two = serde_json::json!({"segments": ["100300_0"], "description": "photo"})
        .as_object()
        .unwrap()
        .clone();
    populate_backfill_activity_defaults(journal, day, "work", "photos", &mut rec_two);
    let names_two: Vec<&str> = rec_two["participation"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|p| p.get("name").and_then(Value::as_str))
        .collect();
    assert!(names_two.contains(&"Alex Owner"));
}

#[cfg(feature = "glow-dev")]
#[test]
fn visual_origins_camera_requires_a_verified_name_and_complete_voice() {
    use serde_json::json;
    use sha2::{Digest, Sha256};
    use solstone_core_format::content::{VISUAL_ORIGIN, ordinary_entries};
    let root = tempfile::tempdir().unwrap();
    let journal = root.path();
    let day = "20260101";
    let dir = solstone_core_segment::glow::fixture_frames(
        journal,
        &[
            ("rear", 10, b"book"),
            ("front", 30, b"sign"),
            ("voice", 50, b"clip"),
        ],
    );
    let read = |file: &str| {
        serde_json::from_str::<Value>(&std::fs::read_to_string(dir.join(file)).unwrap()).unwrap()
    };
    let mut manifest = read("glow.json");
    manifest["text"] = json!("Tessa");
    manifest["text_at_ms"] = json!(100);
    let bytes = manifest.to_string();
    let mut event = read("events.jsonl");
    let proof = event["files"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|p| p["written"] == "glow.json")
        .unwrap();
    proof["size"] = json!(bytes.len());
    proof["sha256"] = json!(format!("{:x}", Sha256::digest(bytes.as_bytes())));
    std::fs::write(dir.join("glow.json"), bytes).unwrap();
    std::fs::write(dir.join("events.jsonl"), event.to_string()).unwrap();
    let depict = |n: usize, state: &str, text: &str| {
        let header = json!({"raw":format!("glow-{n}.gframe"),"_solstone_processing":{"handler":"depict","state":state}});
        std::fs::write(
            dir.join(format!("glow-{n}.gtext")),
            format!("{header}\n{}\n", json!({"text":text})),
        )
        .unwrap();
    };
    depict(
        0,
        "analyzed",
        "A book by Mira Ellis, Suda, Tessa and Annette",
    );
    depict(1, "analyzed", "A sign for Hana");
    std::fs::create_dir_all(dir.join("talents")).unwrap();
    let names = ["Mira Ellis", "Suda", "Tessa", "Ann", "Hana", "Invented"];
    let entities = names.map(|name| json!({"name":name,"role":"mentioned","source":"screen"}));
    std::fs::write(
        dir.join("talents/sense.json"),
        json!({"entities":entities}).to_string(),
    )
    .unwrap();
    solstone_core_facets::create_facet(journal, "work", "Work", "", "", "", None).unwrap();
    let context = ThinkContext::new(
        journal,
        day.to_owned(),
        journal.join("chronicle").join(day),
        1788758400000,
    )
    .unwrap();
    let mut row=json!({"id":"reading_120000_60","activity":"reading","stream":"phone_glow_2","segments":["120000_60"]}).as_object().unwrap().clone();
    assert_eq!(
        append_own_activity(&context, "work", day, &mut row).unwrap(),
        OwnAppend::Written
    );
    let target = solstone_core_facets::observe_facet_write_identity(journal, "work").unwrap();
    let entries = names.map(
        |name| json!({"name":name,"role":"mentioned","source":"other","_visual_origin":"camera"}),
    );
    let apply = || {
        solstone_core_talent_runtime::participation::apply_result(
            journal,
            &json!({"participation":entries}).to_string(),
            "work",
            &target,
            day,
            &row,
        )
        .unwrap();
        let saved = get_activity_record(journal, "work", day, "reading_120000_60")
            .unwrap()
            .unwrap();
        let mut camera = Vec::new();
        for entry in saved["participation"].as_array().unwrap() {
            assert_eq!(entry["role"], "visible");
            assert_eq!(entry["source"], "screen");
            if entry[VISUAL_ORIGIN] == "camera" {
                camera.push(entry["name"].as_str().unwrap().to_owned())
            }
        }
        let entries = ordinary_entries("facets/work/activities/20260101.jsonl", &[saved]);
        (camera, entries)
    };
    let (pending, old) = apply();
    assert!(pending.is_empty());
    let voice = json!({"raw":"glow-2.gwav","_solstone_processing":{"handler":"transcribe","state":"analyzed"}});
    std::fs::write(
        dir.join("glow-2.gtext"),
        format!("{voice}\n{}\n", json!({"text":"Ask Suda"})),
    )
    .unwrap();
    let (camera, indexed) = apply();
    assert_eq!(camera, ["Mira Ellis", "Hana"]);
    assert_ne!(old, indexed);
    std::fs::remove_file(dir.join("glow-0.gframe")).unwrap();
    assert_eq!(apply().1, indexed);
    depict(1, "failed_final", "A sign for Hana");
    assert_eq!(apply().0, ["Mira Ellis"]);
    std::fs::write(dir.join("tmux_1_screen.jsonl"), "{}\n").unwrap();
    assert!(apply().0.is_empty());
}

#[test]
fn visual_origins_new_photos_require_every_segment_and_leave_existing_rows_alone() {
    use solstone_core_format::content::{
        Family, VISUAL_INPUT, VISUAL_ORIGIN, produce_chunks_by_shape,
    };
    let root = tempfile::tempdir().unwrap();
    let journal = root.path();
    let day = "20220423";
    let dir = journal.join("chronicle").join(day).join("import.image");
    for (key, file) in [
        ("120000_0", "image_transcript.md"),
        ("120001_0", "screenshot_transcript.md"),
    ] {
        let seg = dir.join(key);
        std::fs::create_dir_all(seg.join("talents")).unwrap();
        std::fs::write(seg.join(file), "A book").unwrap();
        std::fs::write(
            seg.join("talents/sense.json"),
            r#"{"entities":[{"name":"Mira Ellis","type":"Person","level":"high"}]}"#,
        )
        .unwrap();
    }
    solstone_core_facets::create_facet(journal, "work", "Work", "", "", "", None).unwrap();
    let context = ThinkContext::new(
        journal,
        day.to_owned(),
        journal.join("chronicle").join(day),
        1788758400000,
    )
    .unwrap();
    let mut row = serde_json::json!({"id":"photo_120000_0","activity":"photo","stream":"import.image","segments":["120000_0"]}).as_object().unwrap().clone();
    populate_backfill_activity_defaults(journal, day, "work", "import.image", &mut row);
    let render = |record| {
        produce_chunks_by_shape(Family::Activity, None, &[record]).chunks[0]
            .content
            .clone()
    };
    let old_text = render(row.clone());
    let mut old = row.clone();
    old.insert("id".into(), serde_json::json!("legacy"));
    let _ =
        solstone_core_facets::append_activity_record(journal, "work", day, old.clone()).unwrap();
    assert_eq!(
        append_own_activity(&context, "work", day, &mut old).unwrap(),
        OwnAppend::AlreadyExists
    );
    assert!(
        !get_activity_record(journal, "work", day, "legacy")
            .unwrap()
            .unwrap()
            .contains_key(VISUAL_INPUT)
    );
    assert_eq!(
        append_own_activity(&context, "work", day, &mut row).unwrap(),
        OwnAppend::Written
    );
    let saved = get_activity_record(journal, "work", day, "photo_120000_0")
        .unwrap()
        .unwrap();
    assert_eq!(saved["participation"][0][VISUAL_ORIGIN], "photo");
    assert_ne!(render(saved), old_text);
    for segments in [
        serde_json::json!(["120001_0"]),
        serde_json::json!(["120000_0", "120001_0"]),
        serde_json::json!(["120000_0", "missing"]),
    ] {
        row.insert("segments".into(), segments);
        solstone_core_talent_runtime::participation::mark_visual_input(journal, day, &mut row);
        assert!(!row.contains_key(VISUAL_INPUT));
        assert!(row["participation"][0].get(VISUAL_ORIGIN).is_none());
    }
}

#[test]
fn ensure_historical_day_activities_batches_photo_facet_sync_including_collision_and_cancel() {
    let root = tempfile::tempdir().unwrap();
    let journal = root.path();
    let day = "20220423";
    solstone_core_facets::create_facet(journal, "personal", "Personal", "", "", "", None).unwrap();
    std::fs::create_dir_all(journal.join("config")).unwrap();
    std::fs::write(
        journal.join("config/journal.json"),
        br#"{"faces":{"enabled":true,"photo_match_enabled":true}}"#,
    )
    .unwrap();
    // Register `photos` as a bound syncing backfill stream.
    let streams_dir = journal.join("health/streams");
    std::fs::create_dir_all(&streams_dir).unwrap();
    std::fs::write(
        streams_dir.join("photos.json"),
        r#"{"source":"photos","created_at":1700000000}"#,
    )
    .unwrap();

    // Seed one face-holding entity with `Source::Photo` rows for 4 photo segments.
    solstone_core_entity::save_entity_identity(
        journal,
        "person_a",
        &serde_json::json!({"id": "person_a", "name": "Person A", "type": "Person"}),
        None,
    )
    .unwrap();
    let encoder = solstone_core_entity::faceprints::Encoder {
        id: "synthetic".into(),
        sha256: "0".repeat(64),
        width: solstone_core_entity::faceprints::WIDTH,
    };
    let mut emb = vec![0.0_f32; solstone_core_entity::faceprints::WIDTH];
    emb[0] = 1.0;

    let segs = ["120000_0", "120001_0", "120002_0", "120003_0"];
    for (idx, seg) in segs.iter().enumerate() {
        let seg_dir = journal.join("chronicle").join(day).join("photos").join(seg);
        std::fs::create_dir_all(seg_dir.join("talents")).unwrap();
        std::fs::write(seg_dir.join("image_transcript.md"), "A moment.\n").unwrap();
        std::fs::write(
            seg_dir.join("talents/sense.json"),
            serde_json::json!({
                "density": "active",
                "content_type": "photo",
                "activity": "photography",
                "summary": format!("Photo {idx}"),
                "facets": [{"facet": "personal", "activity": "photography", "level": "high"}],
                "entities": [],
            })
            .to_string(),
        )
        .unwrap();
        let face = solstone_core_entity::faceprints::Face {
            embedding: emb.clone(),
            metadata: solstone_core_entity::faceprints::Metadata {
                schema_version: 1,
                key: solstone_core_entity::faceprints::FaceKey {
                    day: day.into(),
                    stream: "photos".into(),
                    stream_layout: "named".into(),
                    segment_key: (*seg).into(),
                    source_name: "original.jpg".into(),
                    frame_id: 0,
                    face_idx: idx,
                },
                activities: BTreeSet::new(),
                source: solstone_core_entity::faceprints::Source::Photo,
                label_text: None,
                quality: 0.9,
                det_score: 0.95,
                face_w: 64.0,
                category: "photo".into(),
                crop: None,
                added_at: "2026-11-01T00:00:00Z".into(),
                rejected: false,
            },
        };
        solstone_core_entity::faceprints::record_photo_faces(
            journal,
            &format!("chronicle/{day}/photos/{seg}"),
            &encoder,
            &BTreeMap::from([("person_a".into(), vec![face])]),
        )
        .unwrap();
    }

    // Seed a different-stream activity with the same bare ID (`photo_120000_0`)
    // so the first photo hits `append_own_activity`'s stream-ID collision retry path.
    let _ = solstone_core_facets::append_activity_record(
        journal,
        "personal",
        day,
        serde_json::json!({
            "id": "photo_120000_0",
            "activity": "photo",
            "stream": "screen",
            "segments": ["120000_0"],
        })
        .as_object()
        .unwrap()
        .clone(),
    )
    .unwrap();

    // Run with a cancellation checkpoint that fires once 2 photo rows have been
    // written (3 lines total in the day file). The cancelled run records the
    // error and still reaches the end-of-replay flush, which syncs the
    // already-appended photo rows.
    let day_file = journal
        .join("facets/personal/activities")
        .join(format!("{day}.jsonl"));
    let mut context = ThinkContext::new(
        journal,
        day.to_owned(),
        journal.join("chronicle").join(day),
        1788758400000,
    )
    .unwrap();
    context.cancel_checkpoint = std::sync::Arc::new(move || {
        std::fs::read_to_string(&day_file)
            .map(|text| text.lines().filter(|l| !l.trim().is_empty()).count() >= 3)
            .unwrap_or(false)
    });
    let mut log = RunLogWriter::open(journal, day, "segment");
    let _ = ensure_historical_day_activities(&context, &mut log, 1, true);
    log.finish().unwrap();

    let after_partial = solstone_core_entity::faceprints::load(journal, "person_a")
        .unwrap()
        .0
        .unwrap();
    let coords_for = |archive: &solstone_core_entity::faceprints::Archive, seg: &str| {
        archive
            .faces
            .iter()
            .find(|f| f.metadata.key.segment_key == seg)
            .unwrap()
            .metadata
            .activities
            .clone()
    };
    assert_eq!(
        coords_for(&after_partial, "120000_0"),
        BTreeSet::from([
            serde_json::to_string(&["personal", day, "photo_photos_120000_0"]).unwrap()
        ])
    );
    assert_eq!(
        coords_for(&after_partial, "120001_0"),
        BTreeSet::from([serde_json::to_string(&["personal", day, "photo_120001_0"]).unwrap()])
    );
    assert!(coords_for(&after_partial, "120002_0").is_empty());

    // Finish the remaining two photos cleanly without cancellation.
    let context_full = ThinkContext::new(
        journal,
        day.to_owned(),
        journal.join("chronicle").join(day),
        1788758400000,
    )
    .unwrap();
    let mut log2 = RunLogWriter::open(journal, day, "segment");
    ensure_historical_day_activities(&context_full, &mut log2, 1, true).unwrap();
    log2.finish().unwrap();

    let after_full = solstone_core_entity::faceprints::load(journal, "person_a")
        .unwrap()
        .0
        .unwrap();
    for (seg, expected_id) in [
        ("120000_0", "photo_photos_120000_0"),
        ("120001_0", "photo_120001_0"),
        ("120002_0", "photo_120002_0"),
        ("120003_0", "photo_120003_0"),
    ] {
        assert_eq!(
            coords_for(&after_full, seg),
            BTreeSet::from([serde_json::to_string(&["personal", day, expected_id]).unwrap()]),
            "seg={seg}"
        );
    }
}

#[test]
fn unmanaged_import_image_retry_runs_before_already_thought_honors_backoff_cap_and_cancel() {
    use sha2::{Digest, Sha256};
    use solstone_core_generate::{
        ClientError, GenerateRequest, GenerateResponse, GeneratedResponse,
    };
    use solstone_core_import_sources::image::WireClient;
    use solstone_core_import_sources::photo_faces::{
        DetectedPhotoFaces, PhotoFaceDetector, PhotoFaceError,
    };
    use solstone_core_segment::photo_observation::{
        PhotoObservationState, read_photo_observation, write_photo_observation,
    };
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    const PNG_RED: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90,
        0x77, 0x53, 0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8,
        0xcf, 0xc0, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00, 0xc9, 0xfe, 0x92, 0xef, 0x00, 0x00, 0x00,
        0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];
    const PNG_GREEN: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90,
        0x77, 0x53, 0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x60,
        0xf8, 0xcf, 0x00, 0x00, 0x02, 0x02, 0x01, 0x00, 0x7b, 0x09, 0x81, 0x78, 0x00, 0x00, 0x00,
        0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];

    struct CallbackWire<F: Fn() -> Result<GenerateResponse, ClientError> + Send + Sync> {
        calls: AtomicUsize,
        f: F,
    }
    impl<F: Fn() -> Result<GenerateResponse, ClientError> + Send + Sync> WireClient
        for CallbackWire<F>
    {
        fn execute(&self, _request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            (self.f)()
        }
    }
    struct NoopDetector;
    impl PhotoFaceDetector for NoopDetector {
        fn detect_photo(
            &self,
            _path: &std::path::Path,
            _journal: Option<&std::path::Path>,
            _with_crops: bool,
        ) -> Result<DetectedPhotoFaces, PhotoFaceError> {
            Err(PhotoFaceError::Failed("disabled".into()))
        }
    }
    let backdate = |path: &std::path::Path, secs: u64| {
        std::fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs))
            .unwrap();
    };
    let ready_resp = || {
        Ok(GenerateResponse::Generated(Box::new(GeneratedResponse {
            id: None,
            text: r#"{"description":"Fresh recovered caption.","visible_text":null,"belonging_class":"lived_moment"}"#.into(),
            model: "test-model".into(),
            usage: Value::Null,
            finish_reason: "stop".into(),
            thinking: None,
            schema_validation: None,
            input_budget: None,
            request_budget: None,
            inference: None,
            hints_applied: Vec::new(),
        })))
    };

    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path();
    let day = "20261125";
    let stream = "import.image";
    let seg = "120000_0";
    let seg_dir = journal.join("chronicle").join(day).join(stream).join(seg);
    std::fs::create_dir_all(&seg_dir).unwrap();
    let sha = format!("{:x}", Sha256::digest(PNG_RED));
    std::fs::write(seg_dir.join("original.png"), PNG_RED).unwrap();
    std::fs::write(
        seg_dir.join("image_transcript.md"),
        "# Photo\n\n> [image description]\n> unavailable — incomplete-json\n",
    )
    .unwrap();
    backdate(&seg_dir.join("original.png"), 1_000);
    backdate(&seg_dir.join("image_transcript.md"), 1_000);

    // Seed health progress log so thinking_is_current == true (input mtime 1_000_000 ms < sense_input_ms 2_000_000 ms).
    let health_dir = journal.join("chronicle").join(day).join("health");
    std::fs::create_dir_all(&health_dir).unwrap();
    let lines = [
        format!(
            r#"{{"event":"talent.dispatch","ts":2000000,"mode":"segment","day":"{day}","stream":"{stream}","segment":"{seg}","name":"sense","use_id":"s"}}"#
        ),
        format!(
            r#"{{"event":"sense.complete","ts":2000050,"mode":"segment","day":"{day}","stream":"{stream}","segment":"{seg}","density":"active"}}"#
        ),
        format!(
            r#"{{"event":"talent.complete","ts":2000050,"mode":"segment","day":"{day}","stream":"{stream}","segment":"{seg}","name":"sense","use_id":"s","state":"finish"}}"#
        ),
        format!(
            r#"{{"event":"talent.dispatch","ts":2000060,"mode":"segment","day":"{day}","stream":"{stream}","segment":"{seg}","name":"documents","use_id":"d"}}"#
        ),
        format!(
            r#"{{"event":"talent.complete","ts":2000090,"mode":"segment","day":"{day}","stream":"{stream}","segment":"{seg}","name":"documents","use_id":"d","state":"finish"}}"#
        ),
    ];
    std::fs::write(health_dir.join("run.jsonl"), lines.join("\n") + "\n").unwrap();

    let future_ts = jiff::Timestamp::from_second(Timestamp::now().as_second() + 3600)
        .unwrap()
        .to_string();
    let seed_obs =
        |dir: &std::path::Path, seg_key: &str, sha_val: &str, retries: u32, updated_at: &str| {
            std::fs::write(
                dir.join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME),
                serde_json::json!({
                    "schema": 1,
                    "observation_revision": 1,
                    "source": {
                        "day": day,
                        "stream": stream,
                        "segment": seg_key,
                        "artifact_selector": "original.png",
                        "source_sha256": sha_val
                    },
                    "time": {
                        "placed_at": "2026-11-25T12:00:00",
                        "precision": "second",
                        "provenance": "exif",
                        "time_source": "capture"
                    },
                    "state": "transient_failure",
                    "state_reason": "incomplete-json: ceiling",
                    "retry_count": retries,
                    "faces_checked": true,
                    "updated_at": updated_at
                })
                .to_string(),
            )
            .unwrap();
        };
    seed_obs(&seg_dir, seg, &sha, 1, &future_ts);

    let ctx = ThinkContext::new(
        journal,
        day.to_owned(),
        journal.join("chronicle").join(day),
        3_000_000,
    )
    .unwrap();
    assert!(thinking_is_current(&ctx, seg, Some(stream), &seg_dir));

    // 1. Not yet due under CurrentSegment::Skip => skipped (0 wire calls).
    let wire_skip = CallbackWire {
        calls: AtomicUsize::new(0),
        f: ready_resp,
    };
    retry_unmanaged_photo_observation_with(
        &ctx,
        seg,
        Some(stream),
        &seg_dir,
        CurrentSegment::Skip,
        false,
        &wire_skip,
        &NoopDetector,
    )
    .unwrap();
    assert_eq!(wire_skip.calls.load(Ordering::SeqCst), 0);

    // 2. Pre-cancelled under run_with (Skip with thinking_is_current == true, and Rethink) returns Err("thinking cancelled")
    //    with 0 wire calls and never enters publish_if_thought.
    seed_obs(&seg_dir, seg, &sha, 1, "2020-01-01T00:00:00Z");
    let mut cancelled_ctx = ThinkContext::new(
        journal,
        day.to_owned(),
        journal.join("chronicle").join(day),
        3_000_000,
    )
    .unwrap();
    cancelled_ctx.cancel_checkpoint = std::sync::Arc::new(|| true);
    let mut log = RunLogWriter::open(journal, day, "segment");
    for mode in [CurrentSegment::Skip, CurrentSegment::Rethink] {
        let err = run_with(
            &cancelled_ctx,
            &mut log,
            seg,
            false,
            Some(stream),
            1,
            Some(Duration::from_secs(10)),
            false,
            &[],
            mode,
        )
        .unwrap_err();
        assert_eq!(err, "thinking cancelled");
    }
    log.finish().unwrap();
    assert_eq!(
        read_photo_observation(&seg_dir).unwrap().state,
        PhotoObservationState::TransientFailure
    );

    // 3. Mid-flight cancel with replaced pixel file returns Err("thinking cancelled") and writes nothing (no damaged settlement).
    let cancel_flag = std::sync::Arc::new(AtomicBool::new(false));
    let mut mid_ctx = ThinkContext::new(
        journal,
        day.to_owned(),
        journal.join("chronicle").join(day),
        3_000_000,
    )
    .unwrap();
    let flag_reader = std::sync::Arc::clone(&cancel_flag);
    mid_ctx.cancel_checkpoint = std::sync::Arc::new(move || flag_reader.load(Ordering::SeqCst));
    let seg_dir_for_wire = seg_dir.clone();
    let mid_wire = CallbackWire {
        calls: AtomicUsize::new(0),
        f: move || {
            std::fs::write(seg_dir_for_wire.join("original.png"), PNG_GREEN).unwrap();
            cancel_flag.store(true, Ordering::SeqCst);
            ready_resp()
        },
    };
    let mid_err = retry_unmanaged_photo_observation_with(
        &mid_ctx,
        seg,
        Some(stream),
        &seg_dir,
        CurrentSegment::Skip,
        false,
        &mid_wire,
        &NoopDetector,
    )
    .unwrap_err();
    assert_eq!(mid_err, "thinking cancelled");
    assert_eq!(
        read_photo_observation(&seg_dir).unwrap().state,
        PhotoObservationState::TransientFailure
    );
    // Restore original bytes & backdate.
    std::fs::write(seg_dir.join("original.png"), PNG_RED).unwrap();
    backdate(&seg_dir.join("original.png"), 1_000);

    // 4. Due under CurrentSegment::Skip recovers to Ready and flips thinking_is_current to false.
    let wire_ok = CallbackWire {
        calls: AtomicUsize::new(0),
        f: ready_resp,
    };
    retry_unmanaged_photo_observation_with(
        &ctx,
        seg,
        Some(stream),
        &seg_dir,
        CurrentSegment::Skip,
        false,
        &wire_ok,
        &NoopDetector,
    )
    .unwrap();
    assert_eq!(wire_ok.calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        read_photo_observation(&seg_dir).unwrap().state,
        PhotoObservationState::Ready
    );
    assert!(!thinking_is_current(&ctx, seg, Some(stream), &seg_dir));

    // 5. Exhausted retry_count >= 6 settles to AnalysisUnavailable with 0 wire calls under both Skip and Rethink.
    for (idx, mode) in [CurrentSegment::Skip, CurrentSegment::Rethink]
        .into_iter()
        .enumerate()
    {
        let s = format!("12010{idx}_0");
        let d = journal.join("chronicle").join(day).join(stream).join(&s);
        std::fs::create_dir_all(&d).unwrap();
        seed_obs(&d, &s, &sha, 6, &future_ts);
        let zero_wire = CallbackWire {
            calls: AtomicUsize::new(0),
            f: ready_resp,
        };
        retry_unmanaged_photo_observation_with(
            &ctx,
            &s,
            Some(stream),
            &d,
            mode,
            false,
            &zero_wire,
            &NoopDetector,
        )
        .unwrap();
        assert_eq!(zero_wire.calls.load(Ordering::SeqCst), 0);
        assert_eq!(
            read_photo_observation(&d).unwrap().state,
            PhotoObservationState::AnalysisUnavailable
        );
    }

    // 6. Undecodable and Replaced pixels settle to AnalysisUnavailable; unsafe selector under Rethink runs 0 wire calls.
    let d_bad = journal
        .join("chronicle")
        .join(day)
        .join(stream)
        .join("120200_0");
    std::fs::create_dir_all(&d_bad).unwrap();
    std::fs::write(d_bad.join("original.png"), b"corrupt").unwrap();
    seed_obs(&d_bad, "120200_0", &sha, 1, "2020-01-01T00:00:00Z");
    let z1 = CallbackWire {
        calls: AtomicUsize::new(0),
        f: ready_resp,
    };
    retry_unmanaged_photo_observation_with(
        &ctx,
        "120200_0",
        Some(stream),
        &d_bad,
        CurrentSegment::Skip,
        false,
        &z1,
        &NoopDetector,
    )
    .unwrap();
    assert_eq!(z1.calls.load(Ordering::SeqCst), 0);
    assert_eq!(
        read_photo_observation(&d_bad).unwrap().state,
        PhotoObservationState::AnalysisUnavailable
    );

    let d_rep = journal
        .join("chronicle")
        .join(day)
        .join(stream)
        .join("120300_0");
    std::fs::create_dir_all(&d_rep).unwrap();
    std::fs::write(d_rep.join("original.png"), PNG_GREEN).unwrap();
    seed_obs(&d_rep, "120300_0", &sha, 1, "2020-01-01T00:00:00Z");
    let z2 = CallbackWire {
        calls: AtomicUsize::new(0),
        f: ready_resp,
    };
    retry_unmanaged_photo_observation_with(
        &ctx,
        "120300_0",
        Some(stream),
        &d_rep,
        CurrentSegment::Skip,
        false,
        &z2,
        &NoopDetector,
    )
    .unwrap();
    assert_eq!(z2.calls.load(Ordering::SeqCst), 0);
    assert_eq!(
        read_photo_observation(&d_rep).unwrap().state,
        PhotoObservationState::AnalysisUnavailable
    );

    let d_unsafe = journal
        .join("chronicle")
        .join(day)
        .join(stream)
        .join("120400_0");
    std::fs::create_dir_all(&d_unsafe).unwrap();
    seed_obs(&d_unsafe, "120400_0", &sha, 1, "2020-01-01T00:00:00Z");
    let mut uobs = read_photo_observation(&d_unsafe).unwrap();
    uobs.source.artifact_selector = "../outside.png".into();
    write_photo_observation(&d_unsafe, &uobs).unwrap();
    let z3 = CallbackWire {
        calls: AtomicUsize::new(0),
        f: ready_resp,
    };
    retry_unmanaged_photo_observation_with(
        &ctx,
        "120400_0",
        Some(stream),
        &d_unsafe,
        CurrentSegment::Rethink,
        false,
        &z3,
        &NoopDetector,
    )
    .unwrap();
    assert_eq!(z3.calls.load(Ordering::SeqCst), 0);
}

#[cfg(test)]
fn span_write_entity(journal: &std::path::Path, dir: &str, value: Value) {
    let path = journal.join("entities").join(dir).join("entity.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, serde_json::to_vec_pretty(&value).unwrap()).unwrap();
}

#[cfg(test)]
fn span_write_link(journal: &std::path::Path, facet: &str, folder: &str, value: Value) {
    let path = journal
        .join("facets")
        .join(facet)
        .join("entities")
        .join(folder)
        .join("entity.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, serde_json::to_vec_pretty(&value).unwrap()).unwrap();
}

#[cfg(test)]
fn span_entity_ids(journal: &std::path::Path) -> Vec<String> {
    let mut ids: Vec<String> = solstone_core_entity::live_journal_entities(journal)
        .unwrap()
        .into_iter()
        .map(|(_, e)| e.id)
        .collect();
    ids.sort();
    ids
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn span_email_in_facet(
    journal: &std::path::Path,
    facet: &str,
    day: &str,
    seg: &str,
    act: &str,
    name: &str,
    address: &str,
    summary: &str,
) {
    use std::io::Write;
    span_exchange(
        &journal
            .join("chronicle")
            .join(day)
            .join("import.email")
            .join(seg),
        &[(name, address)],
    );
    let acts = journal.join("facets").join(facet).join("activities");
    std::fs::create_dir_all(&acts).unwrap();
    let row = serde_json::json!({
        "id": act,
        "facet": facet,
        "activity": "email",
        "stream": "import.email",
        "segments": [seg],
        "summary": summary,
        "participation": [{
            "name": name,
            "role": "corresponded",
            "source": "transcript",
            "confidence": 1.0,
            "context": summary,
        }]
    });
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(acts.join(format!("{day}.jsonl")))
        .unwrap();
    writeln!(file, "{row}").unwrap();
}

#[cfg(test)]
#[test]
fn consolidation_attaches_existing_entity_by_alias_without_duplicate_or_self_alias() {
    let root = span_journal();
    let journal = root.path();
    solstone_core_facets::create_facet(journal, "personal", "personal", "", "", "", None).unwrap();
    // Mismatched entity directory (`sam_folder`) with effective id `s_chen`.
    span_write_entity(
        journal,
        "sam_folder",
        serde_json::json!({
            "id": "s_chen",
            "name": "Sam Chen",
            "type": "Person",
            "aka": ["Sammy C"],
            "emails": ["sammy.personal@example.com"],
        }),
    );
    span_write_link(
        journal,
        "personal",
        "s_chen",
        serde_json::json!({"entity_id": "s_chen", "description": "Friend"}),
    );

    // "Sammy C" appears twice and "Sam Chen" once under the same work email, so
    // "Sammy C" wins canonical_name and "Sam Chen" reaches the alias loop.
    span_email_in_facet(
        journal,
        "work",
        "20210510",
        "100000_0",
        "act_1",
        "Sammy C",
        "sammy.work@example.com",
        "Work note one.",
    );
    span_email_in_facet(
        journal,
        "work",
        "20210517",
        "100000_0",
        "act_2",
        "Sammy C",
        "sammy.work@example.com",
        "Work note two.",
    );
    span_email_in_facet(
        journal,
        "work",
        "20210524",
        "100000_0",
        "act_3",
        "Sam Chen",
        "sammy.work@example.com",
        "Work note three.",
    );

    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();

    assert_eq!(span_entity_ids(journal), vec!["s_chen"]);
    assert!(
        !journal.join("entities/s_chen").exists(),
        "must update existing folder entities/sam_folder, never create entities/s_chen"
    );
    let identity: Value = serde_json::from_slice(
        &std::fs::read(journal.join("entities/sam_folder/entity.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        identity["emails"],
        serde_json::json!(["sammy.personal@example.com", "sammy.work@example.com"])
    );
    assert_eq!(
        identity["aka"],
        serde_json::json!(["Sammy C"]),
        "entity's own display name must not be duplicated into aka"
    );
    let obs =
        std::fs::read_to_string(journal.join("facets/work/entities/s_chen/observations.jsonl"))
            .unwrap();
    assert!(obs.contains("Work note one."), "{obs}");
    assert!(obs.contains("Work note two."), "{obs}");
    assert!(obs.contains("Work note three."), "{obs}");
}

#[cfg(test)]
#[test]
fn consolidation_routes_existing_entity_by_bare_email_on_attach_and_when_already_attached() {
    let root = span_journal();
    let journal = root.path();
    solstone_core_facets::create_facet(journal, "personal", "personal", "", "", "", None).unwrap();
    span_write_entity(
        journal,
        "s_chen",
        serde_json::json!({
            "id": "s_chen",
            "name": "Sam Chen",
            "type": "Person",
            "emails": ["sammy@example.com"],
        }),
    );
    span_write_link(
        journal,
        "personal",
        "s_chen",
        serde_json::json!({"entity_id": "s_chen"}),
    );

    span_email_in_facet(
        journal,
        "work",
        "20210510",
        "100000_0",
        "act_1",
        "sammy@example.com",
        "sammy@example.com",
        "Bare email first.",
    );
    span_email_in_facet(
        journal,
        "work",
        "20210517",
        "100000_0",
        "act_2",
        "sammy@example.com",
        "sammy@example.com",
        "Bare email second.",
    );

    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(span_entity_ids(journal), vec!["s_chen"]);
    let obs_path = journal.join("facets/work/entities/s_chen/observations.jsonl");
    let obs = std::fs::read_to_string(&obs_path).unwrap();
    assert!(obs.contains("Bare email first."), "{obs}");
    assert!(obs.contains("Bare email second."), "{obs}");

    // Now s_chen is already attached in `work`; add a third bare-email day and
    // re-run consolidation after clearing the stamp to exercise the active index.
    span_email_in_facet(
        journal,
        "work",
        "20210524",
        "100000_0",
        "act_3",
        "sammy@example.com",
        "sammy@example.com",
        "Bare email third.",
    );
    std::fs::remove_file(journal.join("awareness/backfill_span_state.json")).unwrap();
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();

    assert_eq!(span_entity_ids(journal), vec!["s_chen"]);
    let obs = std::fs::read_to_string(&obs_path).unwrap();
    assert!(obs.contains("Bare email third."), "{obs}");
}

/// Mail on two days a week apart, from `name` at `address`, in the `work` facet.
#[cfg(test)]
fn span_two_mails(journal: &std::path::Path, seg: &str, name: &str, address: &str) {
    for day in ["20210510", "20210517"] {
        let act = format!("{seg}_{day}");
        span_email(journal, day, seg, &act, name, address);
    }
}

#[cfg(test)]
#[test]
fn a_correspondent_is_whoever_holds_the_address_they_write_from() {
    // Saved, then linked in `work` with `link`, with what they are and hold.
    let person = |journal: &std::path::Path, id: &str, name: &str, emails: &[&str], link: Value| {
        span_write_entity(
            journal,
            id,
            serde_json::json!({"id": id, "name": name, "type": "Person", "emails": emails}),
        );
        let mut row = serde_json::json!({"entity_id": id});
        row.as_object_mut()
            .unwrap()
            .extend(link.as_object().unwrap().clone());
        span_write_link(journal, "work", id, row);
    };
    let here = || serde_json::json!({});
    let gone = || serde_json::json!({"detached": true, "detached_by": "owner"});

    // Writing under another name, they are still one person.
    let root = span_journal();
    let journal = root.path();
    person(journal, "s_chen", "Sam Chen", &["sam@x.example"], here());
    span_two_mails(journal, "100000_0", "Samuel C. Chen", "sam@x.example");
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(span_entity_ids(journal), vec!["s_chen"]);
    let notes = span_notes(journal);
    assert!(notes.contains("Mail 100000_0_20210510."), "{notes}");

    // Someone the owner took out of the facet doesn't come back under another name.
    let root = span_journal();
    let journal = root.path();
    person(journal, "s_chen", "Sam Chen", &["sam@x.example"], gone());
    span_two_mails(journal, "100000_0", "Samuel C. Chen", "sam@x.example");
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(span_entity_ids(journal), vec!["s_chen"]);
    assert_eq!(span_people(journal), vec![]);

    // A second record of one person was taken out. The one kept still gets their mail.
    let root = span_journal();
    let journal = root.path();
    person(journal, "s_chen", "Sam Chen", &["sam@x.example"], gone());
    person(journal, "samuel", "Samuel Chen", &[], here());
    span_two_mails(journal, "100000_0", "Samuel Chen", "sam@x.example");
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(span_entity_ids(journal), vec!["s_chen", "samuel"]);
    let notes = span_notes(journal);
    assert!(notes.contains("Mail 100000_0_20210510."), "{notes}");

    // One person's name at another's address: it can't be told which of them wrote.
    let root = span_journal();
    let journal = root.path();
    person(journal, "s_chen", "Sam Chen", &["sam@x.example"], here());
    person(journal, "ana", "Ana Ruiz", &[], here());
    span_two_mails(journal, "100000_0", "Ana Ruiz", "sam@x.example");
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(span_entity_ids(journal), vec!["ana", "s_chen"]);
    assert_eq!(span_notes(journal), "");

    // Two people share an address, so their names say which one wrote.
    let root = span_journal();
    let journal = root.path();
    person(journal, "s_chen", "Sam Chen", &["home@x.example"], here());
    person(journal, "ana", "Ana Ruiz", &["home@x.example"], here());
    span_two_mails(journal, "100000_0", "Ana Ruiz", "home@x.example");
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(span_entity_ids(journal), vec!["ana", "s_chen"]);
    let ana = journal.join("facets/work/entities/ana/observations.jsonl");
    assert!(ana.exists());
    assert!(
        !journal
            .join("facets/work/entities/s_chen/observations.jsonl")
            .exists()
    );

    // A tool has the name they sign with. The address is still theirs.
    let root = span_journal();
    let journal = root.path();
    person(
        journal,
        "a_reed",
        "Atlas Reed",
        &["atlas@x.example"],
        here(),
    );
    span_write_entity(
        journal,
        "atlas",
        serde_json::json!({"id": "atlas", "name": "Atlas", "type": "Tool"}),
    );
    span_write_link(
        journal,
        "work",
        "atlas",
        serde_json::json!({"entity_id": "atlas"}),
    );
    span_two_mails(journal, "100000_0", "Atlas", "atlas@x.example");
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(span_entity_ids(journal), vec!["a_reed", "atlas"]);
    let theirs = journal.join("facets/work/entities/a_reed/observations.jsonl");
    assert!(theirs.exists());
    assert!(
        !journal
            .join("facets/work/entities/atlas/observations.jsonl")
            .exists()
    );

    // A company's address says nothing of who writes from it.
    let root = span_journal();
    let journal = root.path();
    span_write_entity(
        journal,
        "acme",
        serde_json::json!({"id": "acme", "name": "Acme", "type": "Company",
            "emails": ["ana@acme.example"]}),
    );
    span_write_link(
        journal,
        "work",
        "acme",
        serde_json::json!({"entity_id": "acme"}),
    );
    span_two_mails(journal, "100000_0", "Ana Ruiz", "ana@acme.example");
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(span_entity_ids(journal), vec!["acme", "ana_ruiz"]);
}

/// Someone saved elsewhere, attached here by mail from a new address, still owns the
/// address they were saved with. A stranger of the same name still gets nothing.
#[cfg(test)]
#[test]
fn someone_just_attached_still_gets_mail_from_the_address_they_had() {
    let root = span_journal();
    let journal = root.path();
    span_write_entity(
        journal,
        "s_chen",
        serde_json::json!({"id": "s_chen", "name": "Sam Chen", "type": "Person",
            "emails": ["sam@home.example"]}),
    );
    // The new address sorts first, so it is the one that attaches them.
    span_two_mails(journal, "100000_0", "Sam Chen", "a@work.example");
    span_two_mails(journal, "110000_0", "Sam Chen", "sam@home.example");
    span_two_mails(journal, "120000_0", "Sam Chen", "z@stranger.example");
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(
        span_people(journal),
        vec![(
            "Sam Chen".to_owned(),
            "Person".to_owned(),
            serde_json::json!(["a@work.example", "sam@home.example"]),
        )]
    );
    assert_eq!(span_entity_ids(journal), vec!["s_chen"]);
    let notes = span_notes(journal);
    assert!(notes.contains("Mail 100000_0_20210510."), "{notes}");
    assert!(notes.contains("Mail 110000_0_20210510."), "{notes}");
    assert!(!notes.contains("Mail 120000_0"), "{notes}");
}

#[cfg(test)]
#[test]
fn a_person_saved_with_no_type_still_gets_their_notes() {
    for kind in [
        serde_json::json!({}),
        serde_json::json!({"type": ""}),
        serde_json::json!({"type": "person"}),
    ] {
        let root = span_journal();
        let journal = root.path();
        let mut identity = serde_json::json!({"id": "s_chen", "name": "Sam Chen"});
        identity
            .as_object_mut()
            .unwrap()
            .extend(kind.as_object().unwrap().clone());
        span_write_entity(journal, "s_chen", identity);
        span_write_link(
            journal,
            "work",
            "s_chen",
            serde_json::json!({"entity_id": "s_chen"}),
        );
        span_two_mails(journal, "100000_0", "Sam Chen", "sam@x.example");
        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        assert_eq!(span_entity_ids(journal), vec!["s_chen"], "{kind}");
        let notes = span_notes(journal);
        assert!(notes.contains("Mail 100000_0_20210510."), "{kind}: {notes}");
    }
}

#[cfg(test)]
#[test]
fn consolidation_declines_ambiguous_alias_and_name_ties_without_duplicates() {
    // Case C: two entities sharing an alias (same case AND case-differing).
    for (aka_a, aka_b) in [("Sam", "Sam"), ("Sam", "sam")] {
        let root = span_journal();
        let journal = root.path();
        span_write_entity(
            journal,
            "s_chen",
            serde_json::json!({"id": "s_chen", "name": "Sam Chen", "type": "Person", "aka": [aka_a]}),
        );
        span_write_entity(
            journal,
            "s_lee",
            serde_json::json!({"id": "s_lee", "name": "Sam Lee", "type": "Person", "aka": [aka_b]}),
        );
        span_email(
            journal,
            "20210510",
            "100000_0",
            "act_1",
            "Sam",
            "sam@x.example",
        );
        span_email(
            journal,
            "20210517",
            "100000_0",
            "act_2",
            "Sam",
            "sam@x.example",
        );

        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        assert_eq!(span_entity_ids(journal), vec!["s_chen", "s_lee"]);
        assert_eq!(span_people(journal), vec![]);
    }

    // Case D: one entity's display name ties another entity's alias.
    let root = span_journal();
    let journal = root.path();
    span_write_entity(
        journal,
        "sam_one",
        serde_json::json!({"id": "sam_one", "name": "Sam", "type": "Person"}),
    );
    span_write_entity(
        journal,
        "s_chen",
        serde_json::json!({"id": "s_chen", "name": "Sam Chen", "type": "Person", "aka": ["Sam"]}),
    );
    span_email(
        journal,
        "20210510",
        "100000_0",
        "act_1",
        "Sam",
        "sam@x.example",
    );
    span_email(
        journal,
        "20210517",
        "100000_0",
        "act_2",
        "Sam",
        "sam@x.example",
    );

    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    assert_eq!(span_entity_ids(journal), vec!["s_chen", "sam_one"]);
    assert_eq!(span_people(journal), vec![]);
}

#[cfg(test)]
#[test]
fn consolidation_excludes_owner_aliases_owner_emails_and_nameless_blocked_or_detached_entities() {
    let root = span_journal();
    let journal = root.path();
    std::fs::write(
        journal.join("config/journal.json"),
        r#"{"identity":{"name":"Jordan Hale","preferred":"Jordan","aliases":["Jordy"],"email_addresses":["jordan@example.com"],"timezone":"UTC"}}"#,
    )
    .unwrap();
    // Nameless blocked entity holding an email address.
    span_write_entity(
        journal,
        "blocked_anon",
        serde_json::json!({
            "id": "blocked_anon",
            "name": "",
            "type": "Person",
            "blocked": true,
            "emails": ["blocked@example.com"],
        }),
    );
    // Nameless detached entity in `work` holding an alias.
    span_write_entity(
        journal,
        "detached_anon",
        serde_json::json!({
            "id": "detached_anon",
            "name": "",
            "type": "Person",
            "aka": ["Ghost Alias"],
        }),
    );
    span_write_link(
        journal,
        "work",
        "detached_anon",
        serde_json::json!({"entity_id": "detached_anon", "detached": true, "detached_by": "owner"}),
    );

    for (day, act_prefix) in [("20210510", "d1"), ("20210517", "d2")] {
        // Owner alias
        span_email(
            journal,
            day,
            "100000_0",
            &format!("{act_prefix}_alias"),
            "Jordy",
            "alt@example.com",
        );
        // Bare owner email
        span_email(
            journal,
            day,
            "110000_0",
            &format!("{act_prefix}_bare"),
            "jordan@example.com",
            "jordan@example.com",
        );
        // Display name paired with owner email
        span_email(
            journal,
            day,
            "120000_0",
            &format!("{act_prefix}_disp"),
            "Other Name",
            "jordan@example.com",
        );
        // Display name paired with nameless blocked entity's email
        span_email(
            journal,
            day,
            "130000_0",
            &format!("{act_prefix}_blk"),
            "Display Name",
            "blocked@example.com",
        );
        // Nameless detached entity's alias
        span_email(
            journal,
            day,
            "140000_0",
            &format!("{act_prefix}_det"),
            "Ghost Alias",
            "ghost@example.com",
        );
    }

    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();

    assert_eq!(
        span_entity_ids(journal),
        vec!["blocked_anon", "detached_anon"]
    );
    assert_eq!(span_people(journal), vec![]);
    let det_link: Value = serde_json::from_slice(
        &std::fs::read(journal.join("facets/work/entities/detached_anon/entity.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(det_link["detached"], true);
}

#[cfg(test)]
#[test]
fn consolidation_declines_cross_type_attach_and_separates_active_index_namespaces() {
    // 1. Cross-type: Company "Chase" unlinked/other-facet must not attach or duplicate on Person "Chase".
    {
        let root = span_journal();
        let journal = root.path();
        solstone_core_facets::create_facet(journal, "personal", "personal", "", "", "", None)
            .unwrap();
        span_write_entity(
            journal,
            "chase",
            serde_json::json!({"id": "chase", "name": "Chase", "type": "Company"}),
        );
        span_write_link(
            journal,
            "personal",
            "chase",
            serde_json::json!({"entity_id": "chase"}),
        );
        span_email(
            journal,
            "20210510",
            "100000_0",
            "act_1",
            "Chase",
            "chase@example.com",
        );
        span_email(
            journal,
            "20210517",
            "100000_0",
            "act_2",
            "Chase",
            "chase@example.com",
        );

        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        assert_eq!(span_entity_ids(journal), vec!["chase"]);
        assert_eq!(span_people(journal), vec![]);
    }

    // 2. Cross-type: Company "Chase" ALREADY attached in `work` must not take Person notes/emails.
    {
        let root = span_journal();
        let journal = root.path();
        span_write_entity(
            journal,
            "chase",
            serde_json::json!({"id": "chase", "name": "Chase", "type": "Company"}),
        );
        span_write_link(
            journal,
            "work",
            "chase",
            serde_json::json!({"entity_id": "chase"}),
        );
        span_email(
            journal,
            "20210510",
            "100000_0",
            "act_1",
            "Chase",
            "chase@example.com",
        );
        span_email(
            journal,
            "20210517",
            "100000_0",
            "act_2",
            "Chase",
            "chase@example.com",
        );

        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        assert_eq!(span_entity_ids(journal), vec!["chase"]);
        let company: Value = serde_json::from_slice(
            &std::fs::read(journal.join("entities/chase/entity.json")).unwrap(),
        )
        .unwrap();
        assert!(company.get("emails").is_none());
        assert!(
            !journal
                .join("facets/work/entities/chase/observations.jsonl")
                .exists()
        );
    }

    // 3. Cross-namespace active index: e1 (`id: "alice_1"`, `aka: ["sam_chen"]`) and
    //    e2 (`id: "s_chen"`, `name: "Sam Chen"`) in `work` — "Sam Chen" must route to e2.
    {
        let root = span_journal();
        let journal = root.path();
        span_write_entity(
            journal,
            "alice_1",
            serde_json::json!({"id": "alice_1", "name": "Alice", "type": "Person", "aka": ["sam_chen"]}),
        );
        span_write_entity(
            journal,
            "s_chen",
            serde_json::json!({"id": "s_chen", "name": "Sam Chen", "type": "Person"}),
        );
        span_write_link(
            journal,
            "work",
            "alice_1",
            serde_json::json!({"entity_id": "alice_1"}),
        );
        span_write_link(
            journal,
            "work",
            "s_chen",
            serde_json::json!({"entity_id": "s_chen"}),
        );

        span_email_in_facet(
            journal,
            "work",
            "20210510",
            "100000_0",
            "act_1",
            "Sam Chen",
            "sam@example.com",
            "Note for e2.",
        );
        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        let obs =
            std::fs::read_to_string(journal.join("facets/work/entities/s_chen/observations.jsonl"))
                .unwrap();
        assert!(obs.contains("Note for e2."), "{obs}");
        assert!(
            !journal
                .join("facets/work/entities/alice_1/observations.jsonl")
                .exists()
        );
    }

    // 4. Detached-by-alias regression control: s_chen detached in `work`, seen as "Sammy C".
    {
        let root = span_journal();
        let journal = root.path();
        span_write_entity(
            journal,
            "s_chen",
            serde_json::json!({"id": "s_chen", "name": "Sam Chen", "type": "Person", "aka": ["Sammy C"]}),
        );
        span_write_link(
            journal,
            "work",
            "s_chen",
            serde_json::json!({"entity_id": "s_chen", "detached": true, "detached_by": "owner"}),
        );
        span_email(
            journal,
            "20210510",
            "100000_0",
            "act_1",
            "Sammy C",
            "sammy@example.com",
        );
        span_email(
            journal,
            "20210517",
            "100000_0",
            "act_2",
            "Sammy C",
            "sammy@example.com",
        );

        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        assert_eq!(span_entity_ids(journal), vec!["s_chen"]);
        assert_eq!(span_people(journal), vec![]);
        let link: Value = serde_json::from_slice(
            &std::fs::read(journal.join("facets/work/entities/s_chen/entity.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(link["detached"], true);
    }
}

#[cfg(test)]
#[test]
fn consolidation_enforces_disjoint_email_guard_and_live_mid_loop_index_updates() {
    // 1. Cross-facet attach ordering 1: "Sammy C" <a_sammy@example.com> sorts before "Sam Chen" <z_other@example.com>.
    {
        let root = span_journal();
        let journal = root.path();
        solstone_core_facets::create_facet(journal, "personal", "personal", "", "", "", None)
            .unwrap();
        span_write_entity(
            journal,
            "s_chen",
            serde_json::json!({"id": "s_chen", "name": "Sam Chen", "type": "Person", "aka": ["Sammy C"]}),
        );
        span_write_link(
            journal,
            "personal",
            "s_chen",
            serde_json::json!({"entity_id": "s_chen"}),
        );
        for (day, idx) in [("20210510", "1"), ("20210517", "2")] {
            span_email_in_facet(
                journal,
                "work",
                day,
                "100000_0",
                &format!("a_{idx}"),
                "Sammy C",
                "a_sammy@example.com",
                &format!("Winner note {idx}."),
            );
            span_email_in_facet(
                journal,
                "work",
                day,
                "110000_0",
                &format!("z_{idx}"),
                "Sam Chen",
                "z_other@example.com",
                &format!("Loser note {idx}."),
            );
        }
        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        assert_eq!(span_entity_ids(journal), vec!["s_chen"]);
        let ent: Value = serde_json::from_slice(
            &std::fs::read(journal.join("entities/s_chen/entity.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(ent["emails"], serde_json::json!(["a_sammy@example.com"]));
        let obs =
            std::fs::read_to_string(journal.join("facets/work/entities/s_chen/observations.jsonl"))
                .unwrap();
        assert!(
            obs.contains("Winner note 1.") && !obs.contains("Loser note"),
            "{obs}"
        );
    }

    // 2. Cross-facet attach ordering 2: "Sam Chen" <a_other@example.com> sorts before "Sammy C" <z_sammy@example.com>.
    {
        let root = span_journal();
        let journal = root.path();
        solstone_core_facets::create_facet(journal, "personal", "personal", "", "", "", None)
            .unwrap();
        span_write_entity(
            journal,
            "s_chen",
            serde_json::json!({"id": "s_chen", "name": "Sam Chen", "type": "Person", "aka": ["Sammy C"]}),
        );
        span_write_link(
            journal,
            "personal",
            "s_chen",
            serde_json::json!({"entity_id": "s_chen"}),
        );
        for (day, idx) in [("20210510", "1"), ("20210517", "2")] {
            span_email_in_facet(
                journal,
                "work",
                day,
                "100000_0",
                &format!("a_{idx}"),
                "Sam Chen",
                "a_other@example.com",
                &format!("First note {idx}."),
            );
            span_email_in_facet(
                journal,
                "work",
                day,
                "110000_0",
                &format!("z_{idx}"),
                "Sammy C",
                "z_sammy@example.com",
                &format!("Second note {idx}."),
            );
        }
        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        assert_eq!(span_entity_ids(journal), vec!["s_chen"]);
        let ent: Value = serde_json::from_slice(
            &std::fs::read(journal.join("entities/s_chen/entity.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(ent["emails"], serde_json::json!(["a_other@example.com"]));
        let obs =
            std::fs::read_to_string(journal.join("facets/work/entities/s_chen/observations.jsonl"))
                .unwrap();
        assert!(
            obs.contains("First note 1.") && !obs.contains("Second note"),
            "{obs}"
        );
    }

    // 3. Already-attached in `work` with `emails: []`: "Sammy C" <a@example.com> vs "Sam Chen" <b@example.com>.
    {
        let root = span_journal();
        let journal = root.path();
        span_write_entity(
            journal,
            "s_chen",
            serde_json::json!({"id": "s_chen", "name": "Sam Chen", "type": "Person", "aka": ["Sammy C"], "emails": []}),
        );
        span_write_link(
            journal,
            "work",
            "s_chen",
            serde_json::json!({"entity_id": "s_chen"}),
        );
        span_email_in_facet(
            journal,
            "work",
            "20210510",
            "100000_0",
            "a1",
            "Sammy C",
            "a@example.com",
            "Kept note.",
        );
        span_email_in_facet(
            journal,
            "work",
            "20210510",
            "110000_0",
            "b1",
            "Sam Chen",
            "b@example.com",
            "Rejected note.",
        );
        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        let ent: Value = serde_json::from_slice(
            &std::fs::read(journal.join("entities/s_chen/entity.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(ent["emails"], serde_json::json!(["a@example.com"]));
        let obs =
            std::fs::read_to_string(journal.join("facets/work/entities/s_chen/observations.jsonl"))
                .unwrap();
        assert!(
            obs.contains("Kept note.") && !obs.contains("Rejected note."),
            "{obs}"
        );
    }

    // 4. Already-attached with mixed-case stored email `A@Example.com`, queried by id/slug ("sam_chen" / "Sam-Chen").
    {
        let root = span_journal();
        let journal = root.path();
        span_write_entity(
            journal,
            "sam_chen",
            serde_json::json!({"id": "sam_chen", "name": "Sam Chen", "type": "Person", "emails": ["A@Example.com"]}),
        );
        span_write_link(
            journal,
            "work",
            "sam_chen",
            serde_json::json!({"entity_id": "sam_chen"}),
        );
        span_email_in_facet(
            journal,
            "work",
            "20210510",
            "100000_0",
            "id_bad",
            "sam_chen",
            "b@example.com",
            "Disjoint by id.",
        );
        span_email_in_facet(
            journal,
            "work",
            "20210510",
            "110000_0",
            "slug_bad",
            "Sam-Chen",
            "c@example.com",
            "Disjoint by slug.",
        );
        span_email_in_facet(
            journal,
            "work",
            "20210517",
            "100000_0",
            "ok",
            "Sam-Chen",
            "a@example.com",
            "Matching mixed case.",
        );
        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        let ent: Value = serde_json::from_slice(
            &std::fs::read(journal.join("entities/sam_chen/entity.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(ent["emails"], serde_json::json!(["A@Example.com"]));
        let obs = std::fs::read_to_string(
            journal.join("facets/work/entities/sam_chen/observations.jsonl"),
        )
        .unwrap();
        assert!(obs.contains("Matching mixed case."), "{obs}");
        assert!(
            !obs.contains("Disjoint by id.") && !obs.contains("Disjoint by slug."),
            "{obs}"
        );
    }

    // 5. Single-facet live mid-loop alias and email index updates.
    {
        use std::io::Write;
        let root = span_journal();
        let journal = root.path();
        // Candidate 1 (<a@example.com>, 2 days): "Sam Chen" x2 + "Sammy C" x1 -> creates sam_chen,
        // adds alias "Sammy C" via add_entity_aka, and saves "a@example.com".
        span_email_in_facet(
            journal,
            "work",
            "20210510",
            "100000_0",
            "c1_1",
            "Sam Chen",
            "a@example.com",
            "C1 day 1.",
        );
        span_email_in_facet(
            journal,
            "work",
            "20210517",
            "100000_0",
            "c1_2",
            "Sam Chen",
            "a@example.com",
            "C1 day 2.",
        );
        span_email_in_facet(
            journal,
            "work",
            "20210517",
            "103000_0",
            "c1_3",
            "Sammy C",
            "a@example.com",
            "C1 alias.",
        );
        // Candidate 2 (<z@example.com>, 2 days): "Sammy C" -> prevents pre-loop unaddressed merge
        // of "Sammy C" AND must be rejected by the disjoint-email guard after C1 adds alias "Sammy C".
        span_email_in_facet(
            journal,
            "work",
            "20210510",
            "110000_0",
            "c2_1",
            "Sammy C",
            "z@example.com",
            "C2 rejected 1.",
        );
        span_email_in_facet(
            journal,
            "work",
            "20210517",
            "110000_0",
            "c2_2",
            "Sammy C",
            "z@example.com",
            "C2 rejected 2.",
        );
        // Candidate 3: 1-day unaddressed "Sammy C" (meets_promotion == false; only lands via live alias update).
        std::fs::create_dir_all(journal.join("chronicle/20210524/import.notes/100000_0")).unwrap();
        let acts_path = journal.join("facets/work/activities/20210524.jsonl");
        let mut acts = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&acts_path)
            .unwrap();
        writeln!(
            acts,
            "{}",
            serde_json::json!({
                "id": "c3_1",
                "facet": "work",
                "activity": "meeting",
                "stream": "import.notes",
                "segments": ["100000_0"],
                "summary": "C3 live alias note.",
                "participation": [{"name": "Sammy C", "role": "attendee", "context": "C3 live alias note."}]
            })
        )
        .unwrap();
        // Candidate 4: 1-day detected entity named "a@example.com" (meets_promotion == false;
        // only lands via live email index update).
        let det_dir = journal.join("facets/work/entities");
        std::fs::create_dir_all(&det_dir).unwrap();
        std::fs::write(
            det_dir.join("20210524.jsonl"),
            format!(
                "{}\n",
                serde_json::json!({
                    "id": "a-email",
                    "type": "Person",
                    "name": "a@example.com",
                    "description": "C4 live email note.",
                    "centrality": "high",
                    "segments": ["import.notes/100000_0"]
                })
            ),
        )
        .unwrap();

        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        assert_eq!(span_entity_ids(journal), vec!["sam_chen"]);
        let ent: Value = serde_json::from_slice(
            &std::fs::read(journal.join("entities/sam_chen/entity.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(ent["emails"], serde_json::json!(["a@example.com"]));
        let obs = std::fs::read_to_string(
            journal.join("facets/work/entities/sam_chen/observations.jsonl"),
        )
        .unwrap();
        assert!(
            obs.contains("C3 live alias note."),
            "live alias update missed: {obs}"
        );
        assert!(
            obs.contains("C4 live email note."),
            "live email update missed: {obs}"
        );
        assert!(
            !obs.contains("C2 rejected"),
            "disjoint candidate leaked: {obs}"
        );
    }
}

#[cfg(test)]
#[test]
fn consolidation_fails_closed_on_damaged_config_or_retired_files_and_recovers_via_content_digest() {
    let rewrite_same_len_same_mtime = |path: &std::path::Path, bad: &[u8], good: &[u8]| {
        assert_eq!(bad.len(), good.len(), "test requires identical byte length");
        let meta_before = std::fs::metadata(path).unwrap();
        let mtime = filetime::FileTime::from_last_modification_time(&meta_before);
        std::fs::write(path, good).unwrap();
        filetime::set_file_mtime(path, mtime).unwrap();
    };

    // 1. Malformed config/journal.json -> fails closed, same-length same-mtime repair recovers.
    {
        let root = span_journal();
        let journal = root.path();
        span_email(
            journal,
            "20210510",
            "100000_0",
            "act_1",
            "Elena Vance",
            "elena@example.com",
        );
        span_email(
            journal,
            "20210517",
            "100000_0",
            "act_2",
            "Elena Vance",
            "elena@example.com",
        );
        let cfg = journal.join("config/journal.json");
        let bad = br#"{broken   "#;
        let good = br#"{"a":1   }"#;
        std::fs::write(&cfg, bad).unwrap();
        assert!(consolidate_historical_backfill_span(journal, SPAN_NOW).is_err());
        assert!(
            solstone_core_system::backfill_span_state::read_failure(journal)
                .unwrap()
                .is_some()
        );
        assert_eq!(span_entity_ids(journal), Vec::<String>::new());

        let days = vec!["20210510".to_owned(), "20210517".to_owned()];
        let facets = vec!["work".to_owned()];
        let fp_bad = backfill_span_fingerprint(journal, &days, &facets);
        rewrite_same_len_same_mtime(&cfg, bad, good);
        assert_ne!(backfill_span_fingerprint(journal, &days, &facets), fp_bad);
        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        assert_eq!(
            solstone_core_system::backfill_span_state::read_failure(journal),
            Ok(None)
        );
        assert_eq!(span_entity_ids(journal), vec!["elena_vance"]);
    }

    // 2. Malformed AND non-object (`[]`, `null`) config/email/account.json -> fails closed, recovers.
    for bad in [
        br#"{bad"#.as_slice(),
        br#"[]  "#.as_slice(),
        br#"null"#.as_slice(),
    ] {
        let root = span_journal();
        let journal = root.path();
        span_email(
            journal,
            "20210510",
            "100000_0",
            "act_1",
            "Elena Vance",
            "elena@example.com",
        );
        span_email(
            journal,
            "20210517",
            "100000_0",
            "act_2",
            "Elena Vance",
            "elena@example.com",
        );
        let acct = journal.join("config/email/account.json");
        std::fs::create_dir_all(acct.parent().unwrap()).unwrap();
        let good = br#"{}  "#;
        std::fs::write(&acct, bad).unwrap();
        assert!(consolidate_historical_backfill_span(journal, SPAN_NOW).is_err());
        assert!(
            solstone_core_system::backfill_span_state::read_failure(journal)
                .unwrap()
                .is_some()
        );
        assert_eq!(span_entity_ids(journal), Vec::<String>::new());

        let days = vec!["20210510".to_owned(), "20210517".to_owned()];
        let facets = vec!["work".to_owned()];
        let fp_bad = backfill_span_fingerprint(journal, &days, &facets);
        rewrite_same_len_same_mtime(&acct, bad, good);
        assert_ne!(backfill_span_fingerprint(journal, &days, &facets), fp_bad);
        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        assert_eq!(
            solstone_core_system::backfill_span_state::read_failure(journal),
            Ok(None)
        );
        assert_eq!(span_entity_ids(journal), vec!["elena_vance"]);
    }

    // 3. 0-byte corrupt entities/retired.json -> fails closed; deleting it recovers.
    {
        let root = span_journal();
        let journal = root.path();
        span_email(
            journal,
            "20210510",
            "100000_0",
            "act_1",
            "Elena Vance",
            "elena@example.com",
        );
        span_email(
            journal,
            "20210517",
            "100000_0",
            "act_2",
            "Elena Vance",
            "elena@example.com",
        );
        let retired = journal.join("entities/retired.json");
        std::fs::create_dir_all(retired.parent().unwrap()).unwrap();
        std::fs::write(&retired, b"").unwrap();
        assert!(consolidate_historical_backfill_span(journal, SPAN_NOW).is_err());
        assert!(
            solstone_core_system::backfill_span_state::read_failure(journal)
                .unwrap()
                .is_some()
        );
        assert_eq!(span_entity_ids(journal), Vec::<String>::new());

        let days = vec!["20210510".to_owned(), "20210517".to_owned()];
        let facets = vec!["work".to_owned()];
        let fp_zero = backfill_span_fingerprint(journal, &days, &facets);
        std::fs::remove_file(&retired).unwrap();
        assert_ne!(backfill_span_fingerprint(journal, &days, &facets), fp_zero);
        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        assert_eq!(
            solstone_core_system::backfill_span_state::read_failure(journal),
            Ok(None)
        );
        assert_eq!(span_entity_ids(journal), vec!["elena_vance"]);
    }

    // 4. Malformed entities/retired.json -> same-length same-mtime repair recovers.
    {
        let root = span_journal();
        let journal = root.path();
        span_email(
            journal,
            "20210510",
            "100000_0",
            "act_1",
            "Elena Vance",
            "elena@example.com",
        );
        span_email(
            journal,
            "20210517",
            "100000_0",
            "act_2",
            "Elena Vance",
            "elena@example.com",
        );
        let retired = journal.join("entities/retired.json");
        std::fs::create_dir_all(retired.parent().unwrap()).unwrap();
        let bad = br#"{notjson  "#;
        let good = br#"{"ids":{}}"#;
        std::fs::write(&retired, bad).unwrap();
        assert!(consolidate_historical_backfill_span(journal, SPAN_NOW).is_err());
        assert!(
            solstone_core_system::backfill_span_state::read_failure(journal)
                .unwrap()
                .is_some()
        );
        assert_eq!(span_entity_ids(journal), Vec::<String>::new());

        let days = vec!["20210510".to_owned(), "20210517".to_owned()];
        let facets = vec!["work".to_owned()];
        let fp_bad = backfill_span_fingerprint(journal, &days, &facets);
        rewrite_same_len_same_mtime(&retired, bad, good);
        assert_ne!(backfill_span_fingerprint(journal, &days, &facets), fp_bad);
        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        assert_eq!(
            solstone_core_system::backfill_span_state::read_failure(journal),
            Ok(None)
        );
        assert_eq!(span_entity_ids(journal), vec!["elena_vance"]);
    }
}

#[cfg(test)]
mod transient_detection_retry_tests {
    use super::*;
    use crate::context::{CortexBoundary, DispatchFailure};
    use solstone_core_cortex_client::{
        CortexRequest, FinishFields, TimedOutUse, UseCompletion, UseEndState, WaitForUsesReport,
    };
    use solstone_core_system::work_retry::{self, Unit};
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    enum ScriptedOutcome {
        Finish,
        Error {
            reason_code: &'static str,
            retryable: bool,
        },
        Cancelled,
        Timeout,
        DispatchErr,
    }

    struct ScriptedRetryCortex {
        journal: PathBuf,
        outcome: Mutex<Option<ScriptedOutcome>>,
        dispatched: Mutex<Vec<String>>,
        simulate_worker_reconcile: Option<Unit>,
    }

    impl CortexBoundary for ScriptedRetryCortex {
        fn dispatch(
            &self,
            _runtime: &tokio::runtime::Runtime,
            request: &CortexRequest,
        ) -> Result<String, DispatchFailure> {
            self.dispatched.lock().unwrap().push(request.name.clone());
            let use_id = format!("use-{}", self.dispatched.lock().unwrap().len());
            if matches!(
                self.outcome.lock().unwrap().as_ref(),
                Some(ScriptedOutcome::DispatchErr)
            ) {
                return Err(DispatchFailure::Unavailable);
            }
            let detail_dir = self.journal.join("talents").join("entities--detection");
            std::fs::create_dir_all(&detail_dir).unwrap();
            let detail_path = detail_dir.join(format!("{use_id}.jsonl"));
            let req_line = serde_json::json!({"event": "request", "use_id": use_id});
            match self.outcome.lock().unwrap().as_ref() {
                Some(ScriptedOutcome::Finish) => {
                    std::fs::write(
                        &detail_path,
                        format!("{req_line}\n{{\"event\":\"finish\",\"terminal\":true}}\n"),
                    )
                    .unwrap();
                    if let Some(unit) = &self.simulate_worker_reconcile {
                        work_retry::reconcile_accepted_checked(&self.journal, unit, &|| Ok(()))
                            .unwrap();
                    }
                }
                Some(ScriptedOutcome::Error {
                    reason_code,
                    retryable,
                }) => {
                    let row = serde_json::json!({
                        "event": "error",
                        "terminal": true,
                        "reason_code": reason_code,
                        "retryable": retryable,
                        "error": reason_code,
                    });
                    std::fs::write(&detail_path, format!("{req_line}\n{row}\n")).unwrap();
                }
                Some(ScriptedOutcome::Cancelled) => {
                    let row = serde_json::json!({
                        "event": "error",
                        "terminal": true,
                        "reason_code": "cancelled",
                        "error": "cancelled",
                    });
                    std::fs::write(&detail_path, format!("{req_line}\n{row}\n")).unwrap();
                }
                Some(ScriptedOutcome::Timeout) | None | Some(ScriptedOutcome::DispatchErr) => {}
            }
            Ok(use_id)
        }

        fn dispatch_prepared(
            &self,
            runtime: &tokio::runtime::Runtime,
            request: &CortexRequest,
            _reserved: Option<&str>,
            _prepare: &mut (dyn FnMut(&str) -> std::io::Result<()> + Send),
        ) -> Result<String, DispatchFailure> {
            self.dispatch(runtime, request)
        }

        fn wait(
            &self,
            _runtime: &tokio::runtime::Runtime,
            use_ids: &[String],
            _deadline: Option<Duration>,
        ) -> Result<WaitForUsesReport, String> {
            let mut report = WaitForUsesReport::default();
            for uid in use_ids {
                match self.outcome.lock().unwrap().as_ref() {
                    Some(ScriptedOutcome::Finish) => {
                        report.completed.insert(
                            uid.clone(),
                            UseCompletion {
                                end_state: UseEndState::Finish,
                                finish_fields: FinishFields::default(),
                            },
                        );
                    }
                    Some(ScriptedOutcome::Error { .. }) | Some(ScriptedOutcome::Cancelled) => {
                        report.completed.insert(
                            uid.clone(),
                            UseCompletion {
                                end_state: UseEndState::Error,
                                finish_fields: FinishFields::default(),
                            },
                        );
                    }
                    Some(ScriptedOutcome::Timeout) => {
                        report.timed_out.push(TimedOutUse::GenuineTimeout {
                            use_id: uid.clone(),
                        });
                    }
                    _ => {}
                }
            }
            Ok(report)
        }
    }

    fn setup_retry_context(
        day: &str,
        stream: &str,
        segment: &str,
        direct: bool,
        install_talent: bool,
    ) -> (tempfile::TempDir, ThinkContext, Unit, PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path().join("journal");
        let talent_root = root.path().join("talent");
        let apps_root = root.path().join("apps");
        std::fs::create_dir_all(&talent_root).unwrap();
        std::fs::create_dir_all(&apps_root).unwrap();
        if install_talent {
            let tf = apps_root.join("entities/talent/detection.md");
            std::fs::create_dir_all(tf.parent().unwrap()).unwrap();
            std::fs::write(
                tf,
                "{\n\"type\":\"generate\",\"schedule\":\"segment\",\"priority\":10,\"output\":\"json\",\"max_output_tokens\":1024,\"hook\":{\"pre\":\"entities:detection\"}\n}\nprompt",
            )
            .unwrap();
        }
        let unit = Unit::Segment {
            day: day.into(),
            stream: stream.into(),
            segment: segment.into(),
            talent: "entities:detection".into(),
            direct,
        };
        let seg_dir = unit.segment_directory(&journal).unwrap();
        std::fs::create_dir_all(seg_dir.join("talents")).unwrap();
        std::fs::write(
            seg_dir.join("audio.jsonl"),
            "{\"start\":\"00:00:01\",\"text\":\"Synthetic note.\"}\n",
        )
        .unwrap();
        std::fs::write(
            seg_dir.join("talents/sense.json"),
            r#"{"density":"active","content_type":"work","facets":[{"facet":"work"}],"entities":[{"name":"Ada","context":"Design"}]}"#,
        )
        .unwrap();
        let mut ctx = ThinkContext::new(
            &journal,
            day.to_owned(),
            journal.join("chronicle").join(day),
            1_760_000_000_000,
        )
        .unwrap();
        ctx.talent_root = talent_root;
        ctx.apps_root = apps_root;
        (root, ctx, unit, seg_dir)
    }

    #[test]
    fn retry_run_transient_success_contention_refusals_timeout_cancel_stale_and_unreadable() {
        let now_ms = jiff::Timestamp::now().as_millisecond();
        let env = solstone_core_system::process::ChildLaunchContext::default();

        // 1. Clean recovery: executes ONLY entities:detection, publishes outputs, removes pure record.
        let (_r1, mut ctx1, unit1, _dir1) =
            setup_retry_context("20261209", "desktop", "090000_60", false, true);
        let id1 = unit1.id().unwrap();
        let input1 = work_retry::input::current(&ctx1.journal, &unit1).unwrap();
        work_retry::record_transient_retry_checked(
            &ctx1.journal,
            &unit1,
            &input1,
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        let cortex1 = Arc::new(ScriptedRetryCortex {
            journal: ctx1.journal.clone(),
            outcome: Mutex::new(Some(ScriptedOutcome::Finish)),
            dispatched: Mutex::new(Vec::new()),
            simulate_worker_reconcile: Some(unit1.clone()),
        });
        ctx1.cortex = cortex1.clone();
        let mut log1 = RunLogWriter::open(&ctx1.journal, "20261209", "retry");
        let res1 = crate::retry::run(&ctx1, &mut log1, &id1, "transient:1", &env).unwrap();
        assert_eq!(res1.failed, 0);
        assert!(!res1.deferred_exit);
        assert_eq!(crate::mode_outcome(res1).exit_code, 0);
        assert_eq!(
            *cortex1.dispatched.lock().unwrap(),
            vec!["entities:detection"]
        );
        assert!(work_retry::read(&ctx1.journal, &id1).unwrap().is_none());

        // 2. Local lock contention (trust_lock_busy & unit_claimed): EXIT_EMPTY (66), no hold.
        for lock_code in ["trust_lock_busy", "unit_claimed"] {
            let (_r, mut ctx, unit, _dir) =
                setup_retry_context("20261209", "desktop", "090100_60", false, true);
            let id = unit.id().unwrap();
            let input = work_retry::input::current(&ctx.journal, &unit).unwrap();
            work_retry::record_transient_retry_checked(
                &ctx.journal,
                &unit,
                &input,
                "trust_lock_busy",
                now_ms - 300_000,
                &|| Ok(()),
            )
            .unwrap();
            ctx.cortex = Arc::new(ScriptedRetryCortex {
                journal: ctx.journal.clone(),
                outcome: Mutex::new(Some(ScriptedOutcome::Error {
                    reason_code: lock_code,
                    retryable: false,
                })),
                dispatched: Mutex::new(Vec::new()),
                simulate_worker_reconcile: None,
            });
            let mut log = RunLogWriter::open(&ctx.journal, "20261209", "retry");
            let res = crate::retry::run(&ctx, &mut log, &id, "transient:1", &env).unwrap();
            assert!(res.deferred_exit, "{lock_code} must set deferred_exit");
            assert_eq!(res.failed, 0);
            assert_eq!(
                crate::mode_outcome(res).exit_code,
                solstone_core_system::process::EXIT_EMPTY
            );
            assert!(
                !work_retry::read(&ctx.journal, &id).unwrap().unwrap().held,
                "{lock_code} must not promote to held"
            );
        }

        // 3. Provider/attestation refusals (confidential_access_ended & retryable local_capacity_exhausted):
        //    skip hold, return failed > 0 (exit 1) so open ThinkingRecovery stays open.
        for (code, retryable) in [
            ("confidential_access_ended", false),
            ("local_capacity_exhausted", true),
        ] {
            let (_r, mut ctx, unit, _dir) =
                setup_retry_context("20261209", "desktop", "090200_60", false, true);
            let id = unit.id().unwrap();
            let input = work_retry::input::current(&ctx.journal, &unit).unwrap();
            work_retry::record_transient_retry_checked(
                &ctx.journal,
                &unit,
                &input,
                "trust_lock_busy",
                now_ms - 300_000,
                &|| Ok(()),
            )
            .unwrap();
            ctx.cortex = Arc::new(ScriptedRetryCortex {
                journal: ctx.journal.clone(),
                outcome: Mutex::new(Some(ScriptedOutcome::Error {
                    reason_code: code,
                    retryable,
                })),
                dispatched: Mutex::new(Vec::new()),
                simulate_worker_reconcile: None,
            });
            let mut log = RunLogWriter::open(&ctx.journal, "20261209", "retry");
            let res = crate::retry::run(&ctx, &mut log, &id, "transient:1", &env).unwrap();
            assert_eq!(res.failed, 1, "{code} must keep failed == 1");
            assert_eq!(crate::mode_outcome(res).exit_code, 1);
            assert!(
                !work_retry::read(&ctx.journal, &id).unwrap().unwrap().held,
                "{code} must not hold"
            );
        }

        // 4. Timeout/crash promotes automatic transient retry to held: true, next_retry_ms: None.
        let (_r4, mut ctx4, unit4, _dir4) =
            setup_retry_context("20261209", "desktop", "090300_60", false, true);
        let id4 = unit4.id().unwrap();
        let input4 = work_retry::input::current(&ctx4.journal, &unit4).unwrap();
        work_retry::record_transient_retry_checked(
            &ctx4.journal,
            &unit4,
            &input4,
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        ctx4.cortex = Arc::new(ScriptedRetryCortex {
            journal: ctx4.journal.clone(),
            outcome: Mutex::new(Some(ScriptedOutcome::Timeout)),
            dispatched: Mutex::new(Vec::new()),
            simulate_worker_reconcile: None,
        });
        let mut log4 = RunLogWriter::open(&ctx4.journal, "20261209", "retry");
        let res4 = crate::retry::run(&ctx4, &mut log4, &id4, "transient:1", &env).unwrap();
        assert_eq!(res4.failed, 1);
        let rec4 = work_retry::read(&ctx4.journal, &id4).unwrap().unwrap();
        assert!(rec4.held);
        assert_eq!(rec4.next_retry_ms, None);

        // 5. Cancelled run never holds.
        let (_r5, mut ctx5, unit5, _dir5) =
            setup_retry_context("20261209", "desktop", "090400_60", false, true);
        let id5 = unit5.id().unwrap();
        let input5 = work_retry::input::current(&ctx5.journal, &unit5).unwrap();
        work_retry::record_transient_retry_checked(
            &ctx5.journal,
            &unit5,
            &input5,
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        ctx5.cortex = Arc::new(ScriptedRetryCortex {
            journal: ctx5.journal.clone(),
            outcome: Mutex::new(Some(ScriptedOutcome::Cancelled)),
            dispatched: Mutex::new(Vec::new()),
            simulate_worker_reconcile: None,
        });
        let mut log5 = RunLogWriter::open(&ctx5.journal, "20261209", "retry");
        let _ = crate::retry::run(&ctx5, &mut log5, &id5, "transient:1", &env).unwrap();
        assert!(!work_retry::read(&ctx5.journal, &id5).unwrap().unwrap().held);

        // 6. Stale count or not-yet-due or non-tracked talent fails with segment.changed.
        let (_r6, ctx6, unit6, _dir6) =
            setup_retry_context("20261209", "desktop", "090500_60", false, true);
        let id6 = unit6.id().unwrap();
        let input6 = work_retry::input::current(&ctx6.journal, &unit6).unwrap();
        work_retry::record_transient_retry_checked(
            &ctx6.journal,
            &unit6,
            &input6,
            "trust_lock_busy",
            now_ms,
            &|| Ok(()),
        )
        .unwrap();
        let mut log6 = RunLogWriter::open(&ctx6.journal, "20261209", "retry");
        assert!(crate::retry::run(&ctx6, &mut log6, &id6, "transient:1", &env).is_err());

        // 6b. Held record with missing segment rejects transient:1 with Err (never returns deferred_empty).
        let (_r6b, ctx6b, unit6b, dir6b) =
            setup_retry_context("20261209", "desktop", "090550_60", false, true);
        let id6b = unit6b.id().unwrap();
        let input6b = work_retry::input::current(&ctx6b.journal, &unit6b).unwrap();
        work_retry::observe_held(&ctx6b.journal, &unit6b, "talent_stage_failed", &input6b).unwrap();
        std::fs::remove_dir_all(&dir6b).unwrap();
        let mut log6b = RunLogWriter::open(&ctx6b.journal, "20261209", "retry");
        assert!(crate::retry::run(&ctx6b, &mut log6b, &id6b, "transient:1", &env).is_err());
        assert!(
            work_retry::read(&ctx6b.journal, &id6b)
                .unwrap()
                .unwrap()
                .held
        );

        // 7. Disabled talent on automatic transient retry dismisses cleanly with EXIT_EMPTY.
        let (_r7, ctx7, unit7, _dir7) =
            setup_retry_context("20261209", "desktop", "090600_60", false, false);
        let id7 = unit7.id().unwrap();
        let input7 = work_retry::input::current(&ctx7.journal, &unit7).unwrap();
        work_retry::record_transient_retry_checked(
            &ctx7.journal,
            &unit7,
            &input7,
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        let mut log7 = RunLogWriter::open(&ctx7.journal, "20261209", "retry");
        let res7 = crate::retry::run(&ctx7, &mut log7, &id7, "transient:1", &env).unwrap();
        assert!(res7.deferred_exit);
        assert!(work_retry::read(&ctx7.journal, &id7).unwrap().is_none());

        // 8. Absent direct: true (_default) segment in retry_talent dismisses exact Unit::id()!
        let (_r8, ctx8, unit8, dir8) =
            setup_retry_context("20261209", "_default", "090700_60", true, true);
        let id8 = unit8.id().unwrap();
        let input8 = work_retry::input::current(&ctx8.journal, &unit8).unwrap();
        work_retry::record_transient_retry_checked(
            &ctx8.journal,
            &unit8,
            &input8,
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        std::fs::remove_dir_all(&dir8).unwrap();
        let mut log8 = RunLogWriter::open(&ctx8.journal, "20261209", "retry");
        let res8 = retry_talent(&ctx8, &mut log8, &unit8).unwrap();
        assert!(res8.deferred_exit);
        assert!(
            work_retry::read(&ctx8.journal, &id8).unwrap().is_none(),
            "retry_talent must dismiss exact direct: true Unit::id()"
        );

        // 9. dispatch_agent failure 3-state polarity in retry_talent:
        //    (a) Live -> promotes to held: true and returns Err.
        //    (b) Stale (sense.json disappeared) -> dismisses cleanly with EXIT_EMPTY.
        //    (c) Unreadable (OwnerDeletionState::Occupied) -> returns Err without holding or dismissing.
        let (_r9a, mut ctx9a, unit9a, _dir9a) =
            setup_retry_context("20261209", "desktop", "090800_60", false, true);
        let id9a = unit9a.id().unwrap();
        let input9a = work_retry::input::current(&ctx9a.journal, &unit9a).unwrap();
        work_retry::record_transient_retry_checked(
            &ctx9a.journal,
            &unit9a,
            &input9a,
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        ctx9a.cortex = Arc::new(ScriptedRetryCortex {
            journal: ctx9a.journal.clone(),
            outcome: Mutex::new(Some(ScriptedOutcome::DispatchErr)),
            dispatched: Mutex::new(Vec::new()),
            simulate_worker_reconcile: None,
        });
        let mut log9a = RunLogWriter::open(&ctx9a.journal, "20261209", "retry");
        assert!(retry_talent(&ctx9a, &mut log9a, &unit9a).is_err());
        assert!(
            work_retry::read(&ctx9a.journal, &id9a)
                .unwrap()
                .unwrap()
                .held
        );

        let (_r9b, mut ctx9b, unit9b, dir9b) =
            setup_retry_context("20261209", "desktop", "090900_60", false, true);
        let id9b = unit9b.id().unwrap();
        let input9b = work_retry::input::current(&ctx9b.journal, &unit9b).unwrap();
        work_retry::record_transient_retry_checked(
            &ctx9b.journal,
            &unit9b,
            &input9b,
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        std::fs::remove_file(dir9b.join("talents/sense.json")).unwrap();
        ctx9b.cortex = Arc::new(ScriptedRetryCortex {
            journal: ctx9b.journal.clone(),
            outcome: Mutex::new(Some(ScriptedOutcome::DispatchErr)),
            dispatched: Mutex::new(Vec::new()),
            simulate_worker_reconcile: None,
        });
        let mut log9b = RunLogWriter::open(&ctx9b.journal, "20261209", "retry");
        let res9b = retry_talent(&ctx9b, &mut log9b, &unit9b).unwrap();
        assert!(res9b.deferred_exit);
        assert!(work_retry::read(&ctx9b.journal, &id9b).unwrap().is_none());

        let (_r9c, mut ctx9c, unit9c, dir9c) =
            setup_retry_context("20261209", "desktop", "091000_60", false, true);
        let id9c = unit9c.id().unwrap();
        let input9c = work_retry::input::current(&ctx9c.journal, &unit9c).unwrap();
        work_retry::record_transient_retry_checked(
            &ctx9c.journal,
            &unit9c,
            &input9c,
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        std::fs::write(dir9c.parent().unwrap().join(".removing_091000_60"), b"bad").unwrap();
        ctx9c.cortex = Arc::new(ScriptedRetryCortex {
            journal: ctx9c.journal.clone(),
            outcome: Mutex::new(Some(ScriptedOutcome::DispatchErr)),
            dispatched: Mutex::new(Vec::new()),
            simulate_worker_reconcile: None,
        });
        let mut log9c = RunLogWriter::open(&ctx9c.journal, "20261209", "retry");
        assert!(retry_talent(&ctx9c, &mut log9c, &unit9c).is_err());
        let rec9c = work_retry::read(&ctx9c.journal, &id9c).unwrap().unwrap();
        assert!(
            !rec9c.held && rec9c.is_pending_transient_retry(),
            "Unreadable dispatch failure must neither hold nor dismiss"
        );
        // retry::run itself also propagates Err without dismissing on Unreadable.
        assert!(crate::retry::run(&ctx9c, &mut log9c, &id9c, "transient:1", &env).is_err());
        assert!(
            work_retry::read(&ctx9c.journal, &id9c)
                .unwrap()
                .unwrap()
                .is_pending_transient_retry()
        );
    }

    /// How the wait reports one use.
    #[derive(Clone, Copy)]
    enum End {
        Finish,
        Error,
        Timeout,
        Lost,
        WaitFails,
    }

    /// Uses that end one after another as written: the last line each use's log
    /// gets, if any, and how its wait ends. One dispatch too many panics.
    struct Attempts {
        journal: PathBuf,
        left: Mutex<VecDeque<(Option<Value>, End)>>,
        ends: Mutex<BTreeMap<String, End>>,
    }

    impl Attempts {
        fn install(
            ctx: &mut ThinkContext,
            attempts: impl IntoIterator<Item = (Option<Value>, End)>,
        ) -> Arc<Self> {
            let cortex = Arc::new(Self {
                journal: ctx.journal.clone(),
                left: Mutex::new(attempts.into_iter().collect()),
                ends: Mutex::default(),
            });
            ctx.cortex = cortex.clone();
            cortex
        }

        fn dispatched(&self) -> usize {
            self.ends.lock().unwrap().len()
        }
    }

    impl CortexBoundary for Attempts {
        fn dispatch(
            &self,
            _runtime: &tokio::runtime::Runtime,
            request: &CortexRequest,
        ) -> Result<String, DispatchFailure> {
            let (line, end) = self.left.lock().unwrap().pop_front().expect("one use left");
            let mut ends = self.ends.lock().unwrap();
            let use_id = format!("use-{}", ends.len() + 1);
            let logs = self
                .journal
                .join("talents")
                .join(request.name.replace(':', "--"));
            std::fs::create_dir_all(&logs).unwrap();
            let mut log = format!(
                "{}\n",
                serde_json::json!({"event":"request","use_id":use_id})
            );
            if let Some(line) = line {
                log.push_str(&format!("{line}\n"));
            }
            std::fs::write(logs.join(format!("{use_id}.jsonl")), log).unwrap();
            ends.insert(use_id.clone(), end);
            Ok(use_id)
        }

        fn dispatch_prepared(
            &self,
            _: &tokio::runtime::Runtime,
            _: &CortexRequest,
            _: Option<&str>,
            _: &mut (dyn FnMut(&str) -> std::io::Result<()> + Send),
        ) -> Result<String, DispatchFailure> {
            unreachable!("segment talents dispatch directly")
        }

        fn wait(
            &self,
            _runtime: &tokio::runtime::Runtime,
            use_ids: &[String],
            _deadline: Option<Duration>,
        ) -> Result<WaitForUsesReport, String> {
            let mut report = WaitForUsesReport::default();
            for use_id in use_ids.iter().cloned() {
                let end_state = match self.ends.lock().unwrap()[&use_id] {
                    End::Finish => UseEndState::Finish,
                    End::Error => UseEndState::Error,
                    End::Timeout => {
                        report
                            .timed_out
                            .push(TimedOutUse::GenuineTimeout { use_id });
                        continue;
                    }
                    End::Lost => {
                        report
                            .timed_out
                            .push(TimedOutUse::LostAtDeadline { use_id });
                        continue;
                    }
                    End::WaitFails => return Err("the wait failed".into()),
                };
                let finish_fields = FinishFields::default();
                report.completed.insert(
                    use_id,
                    UseCompletion {
                        end_state,
                        finish_fields,
                    },
                );
            }
            Ok(report)
        }
    }

    fn refusal(reason_code: &str, retryable: bool) -> Value {
        serde_json::json!({
            "event": "error", "terminal": true, "error": "refused",
            "reason_code": reason_code, "retryable": retryable,
        })
    }

    /// A segment whose entity detection is waiting for its scheduled retry.
    fn scheduled_detection() -> (tempfile::TempDir, ThinkContext, Unit) {
        let (root, ctx, unit, _) =
            setup_retry_context("20261209", "desktop", "090000_60", false, true);
        let input = work_retry::input::current(&ctx.journal, &unit).unwrap();
        work_retry::record_transient_retry_checked(
            &ctx.journal,
            &unit,
            &input,
            "trust_lock_busy",
            1_760_000_000_000,
            &|| Ok(()),
        )
        .unwrap();
        (root, ctx, unit)
    }

    fn held_reason(ctx: &ThinkContext, unit: &Unit) -> Option<String> {
        let record = work_retry::read(&ctx.journal, &unit.id().unwrap());
        record
            .unwrap()
            .filter(|record| record.held)
            .map(|record| record.reason)
    }

    /// The saved result may be one that was only carried over, or another run's.
    /// Only an answer of Sense ends what an earlier one listed.
    #[test]
    fn a_sense_that_failed_or_never_ran_leaves_the_earlier_lists() {
        for skipped in [true, false] {
            let (_root, mut ctx, _, dir) =
                setup_retry_context("20261209", "desktop", "090000_60", false, false);
            std::fs::write(
                ctx.talent_root.join("sense.md"),
                "{\n\"type\":\"generate\",\"schedule\":\"segment\",\"priority\":1,\"output\":\"json\",\"max_output_tokens\":1024\n}\nprompt",
            )
            .unwrap();
            let talents = dir.join("talents");
            let mut log = RunLogWriter::open(&ctx.journal, &ctx.day, "segment");
            let earlier = serde_json::json!({"density":"active","content_type":"meeting",
                "activity_summary":"Talked.","entities":[{"type":"Person","name":"Mina"}],
                "facets":[],"meeting_detected":true,"speakers":["Mina"]});
            write_sense_and_change(
                &ctx,
                &mut log,
                "090000_60",
                Some("desktop"),
                &dir,
                earlier.as_object().unwrap(),
            )
            .unwrap();
            let lists = ["sense.md", "speakers.json"].map(|name| talents.join(name));
            let kept = lists.clone().map(|path| std::fs::read(path).unwrap());
            std::fs::write(
                talents.join("sense.json"),
                r#"{"density":"active","content_type":"work","activity_summary":"Read.","entities":[],"facets":[],"meeting_detected":false}"#,
            )
            .unwrap();
            let attempts = if skipped {
                Vec::new()
            } else {
                vec![(Some(refusal("schema_invalid", false)), End::Error)]
            };
            let cortex = Attempts::install(&mut ctx, attempts);
            let skip = if skipped {
                vec!["sense".to_owned()]
            } else {
                Vec::new()
            };
            let result = run(
                &ctx,
                &mut log,
                "090000_60",
                false,
                Some("desktop"),
                1,
                None,
                false,
                &skip,
            )
            .unwrap();
            assert_eq!(cortex.dispatched(), usize::from(!skipped));
            assert_eq!(result.failed != 0, !skipped, "{result:?}");
            assert_eq!(
                lists.map(|path| std::fs::read(path).ok()),
                kept.map(Some),
                "skipped {skipped}"
            );
        }
    }

    /// Dispatch one selected talent and drain it, second attempt included.
    fn drain_one(ctx: &ThinkContext, talent: &str) -> ModeResult {
        let runtime = crate::dispatch::runtime().unwrap();
        let mut log = RunLogWriter::open(&ctx.journal, &ctx.day, "segment");
        let by_name = solstone_core_talent_config::load_talent_configs_in(
            ctx.locale(),
            &ctx.talent_root,
            &ctx.apps_root,
            None,
            TalentFilter {
                r#type: None,
                schedule: Some("segment"),
                include_disabled: false,
            },
        )
        .unwrap()
        .into_iter()
        .map(|config| (config.key.clone(), config))
        .collect::<BTreeMap<_, _>>();
        let Ok(AgentDispatch::Pending(item)) = dispatch_agent(
            ctx,
            &runtime,
            &by_name[talent],
            "090000_60",
            false,
            Some("desktop"),
            false,
            &[],
            &mut log,
        ) else {
            panic!("{talent} is dispatched");
        };
        let mut total = ModeResult::default();
        drain_selected(
            ctx,
            &runtime,
            &mut vec![item],
            Some(Duration::from_secs(10)),
            &mut total,
            &by_name,
            "090000_60",
            false,
            Some("desktop"),
            false,
            &[],
            &mut log,
        );
        total
    }

    /// An optional failure means the same on a first attempt, on the second one a
    /// full local model earns, and on a later targeted retry.
    #[test]
    fn an_optional_failure_is_judged_the_same_on_every_attempt() {
        enum Means {
            Busy,
            NotTheWork,
            Held(&'static str),
        }
        use Means::{Busy, Held, NotTheWork};
        let full = || (Some(refusal("local_capacity_exhausted", true)), End::Error);
        let unmarked = serde_json::json!({
            "event": "error", "error": "exited", "reason_code": "talent_exited_without_finish",
        });
        let rows = [
            (Some(refusal("trust_lock_busy", false)), End::Error, Busy),
            (Some(refusal("unit_claimed", false)), End::Error, Busy),
            (Some(refusal("cancelled", false)), End::Error, NotTheWork),
            (
                Some(refusal("confidential_access_ended", false)),
                End::Error,
                NotTheWork,
            ),
            (
                Some(refusal("attestation_failed", true)),
                End::Error,
                NotTheWork,
            ),
            (full().0, End::Error, NotTheWork),
            (
                Some(refusal("local_capacity_exhausted", false)),
                End::Error,
                Held("local_capacity_exhausted"),
            ),
            (full().0, End::WaitFails, Held("local_capacity_exhausted")),
            (
                Some(refusal("provider_response_invalid", true)),
                End::Error,
                Held("provider_response_invalid"),
            ),
            (None, End::Timeout, Held("timeout")),
            (None, End::Lost, Held("worker_failed")),
            (None, End::Error, Held("worker_failed")),
            (Some(unmarked), End::Error, Held("worker_failed")),
            (Some(refusal("", false)), End::Error, Held("worker_failed")),
        ];
        let mut wrong = Vec::new();
        for (index, (line, end, means)) in rows.into_iter().enumerate() {
            let held = match means {
                Held(reason) => Some(reason.to_owned()),
                Busy | NotTheWork => None,
            };
            // A model that is still full on the first attempt earns the second one.
            let full_again = line == full().0 && matches!(end, End::Error);
            for second in [false, true] {
                let (_root, mut ctx, unit) = scheduled_detection();
                let failure = (line.clone(), end);
                let attempts = if second || full_again {
                    vec![full(), failure]
                } else {
                    vec![failure]
                };
                let expected = attempts.len();
                let cortex = Attempts::install(&mut ctx, attempts);
                let total = drain_one(&ctx, "entities:detection");
                let seen = (
                    held_reason(&ctx, &unit),
                    cortex.dispatched(),
                    total.failed,
                    total.timed_out,
                    total.nonblocking_failed_names,
                );
                let want = (
                    held.clone(),
                    expected,
                    0,
                    false,
                    vec!["entities:detection".to_owned()],
                );
                if seen != want {
                    wrong.push(format!(
                        "row {index}, second={second}: {seen:?} not {want:?}"
                    ));
                }
            }
            let (_root, mut ctx, unit) = scheduled_detection();
            let cortex = Attempts::install(&mut ctx, [(line, end)]);
            let mut log = RunLogWriter::open(&ctx.journal, &ctx.day, "retry");
            let result = retry_talent(&ctx, &mut log, &unit).unwrap();
            let seen = (
                held_reason(&ctx, &unit),
                cortex.dispatched(),
                result.failed,
                result.deferred_exit,
            );
            let busy = matches!(means, Busy);
            let want = (held, 1, usize::from(!busy), busy);
            if seen != want {
                wrong.push(format!("row {index}, targeted: {seen:?} not {want:?}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn a_stopped_targeted_retry_is_not_put_off_as_busy() {
        let (_root, mut ctx, unit) = scheduled_detection();
        Attempts::install(
            &mut ctx,
            [(Some(refusal("unit_claimed", false)), End::Error)],
        );
        ctx.cancel_checkpoint = Arc::new(|| true);
        let mut log = RunLogWriter::open(&ctx.journal, &ctx.day, "retry");
        let result = retry_talent(&ctx, &mut log, &unit).unwrap();
        assert_eq!((result.failed, result.deferred_exit), (1, false));
        assert_eq!(held_reason(&ctx, &unit), None);
    }

    /// The worker can put a granted retry back on the schedule and then end
    /// without an answer. The schedule stands.
    #[test]
    fn a_granted_retry_that_ends_silently_leaves_the_schedule_alone() {
        let (_root, mut ctx, unit) = scheduled_detection();
        let input = work_retry::input::current(&ctx.journal, &unit).unwrap();
        let grant = work_retry::Attempt {
            cause: "owner:1".into(),
            input,
            reason: "worker_failed".into(),
        };
        ctx.retry = Some((unit.clone(), grant));
        Attempts::install(&mut ctx, [(None, End::Timeout)]);
        let mut log = RunLogWriter::open(&ctx.journal, &ctx.day, "retry");
        let result = retry_talent(&ctx, &mut log, &unit).unwrap();
        assert_eq!(result.failed, 1);
        let record = work_retry::read(&ctx.journal, &unit.id().unwrap()).unwrap();
        assert!(record.unwrap().is_pending_transient_retry());
    }

    #[test]
    fn a_required_talents_first_refusal_blocks_the_provider_unless_the_second_succeeds() {
        let mut blocking = refusal("local_capacity_exhausted", true);
        blocking["blocking"] = Value::Bool(true);
        let finish = serde_json::json!({"event":"finish","terminal":true});
        let failed = || (refusal("provider_response_invalid", false), End::Error);
        for (talent, (second, end), blocked) in [
            ("documents", failed(), true),
            ("documents", (finish, End::Finish), false),
            ("entities:detection", failed(), false),
        ] {
            let (_root, mut ctx, _unit) = scheduled_detection();
            std::fs::write(
                ctx.talent_root.join("documents.md"),
                "{\n\"type\":\"generate\",\"schedule\":\"segment\",\"priority\":10,\"output\":\"json\",\"max_output_tokens\":1024\n}\nprompt",
            )
            .unwrap();
            let attempts = [(Some(blocking.clone()), End::Error), (Some(second), end)];
            let cortex = Attempts::install(&mut ctx, attempts);
            let total = drain_one(&ctx, talent);
            assert_eq!(cortex.dispatched(), 2);
            assert_eq!(total.provider_blocked, blocked);
            assert_eq!(total.failed, usize::from(blocked));
        }
    }

    #[test]
    fn drain_selected_skips_hold_on_trust_lock_busy_unit_claimed_cancelled_and_deferrals() {
        let runtime = crate::dispatch::runtime().unwrap();
        let now_ms = jiff::Timestamp::now().as_millisecond();
        let cases = [
            ("trust_lock_busy", false, false),
            ("unit_claimed", false, false),
            ("cancelled", false, false),
            ("confidential_access_ended", false, false),
            ("local_capacity_exhausted", true, false),
            ("worker_failed", false, true),
        ];
        for (idx, (code, retryable, expect_held)) in cases.into_iter().enumerate() {
            let seg = format!("092{idx}00_60");
            let (_r, mut ctx, unit, _dir) =
                setup_retry_context("20261209", "desktop", &seg, false, true);
            let id = unit.id().unwrap();
            let input = work_retry::input::current(&ctx.journal, &unit).unwrap();
            work_retry::record_transient_retry_checked(
                &ctx.journal,
                &unit,
                &input,
                "trust_lock_busy",
                now_ms,
                &|| Ok(()),
            )
            .unwrap();
            let outcome = if code == "cancelled" {
                ScriptedOutcome::Cancelled
            } else {
                ScriptedOutcome::Error {
                    reason_code: code,
                    retryable,
                }
            };
            ctx.cortex = Arc::new(ScriptedRetryCortex {
                journal: ctx.journal.clone(),
                outcome: Mutex::new(Some(outcome)),
                dispatched: Mutex::new(Vec::new()),
                simulate_worker_reconcile: None,
            });
            let use_id = ctx
                .cortex
                .dispatch(
                    &runtime,
                    &CortexRequest {
                        name: "entities:detection".into(),
                        prompt: String::new(),
                        config: Map::new(),
                    },
                )
                .unwrap();
            let mut pending = vec![crate::dispatch::PendingUse {
                use_id,
                name: "entities:detection".into(),
                facet: None,
            }];
            let mut total = ModeResult::default();
            let by_name = BTreeMap::new();
            let mut log = RunLogWriter::open(&ctx.journal, "20261209", "segment");
            drain_selected(
                &ctx,
                &runtime,
                &mut pending,
                Some(Duration::from_secs(10)),
                &mut total,
                &by_name,
                &seg,
                false,
                Some("desktop"),
                false,
                &[],
                &mut log,
            );
            assert_eq!(total.failed, 0, "entities:detection remains non-gating");
            let rec = work_retry::read(&ctx.journal, &id).unwrap().unwrap();
            assert_eq!(
                rec.held, expect_held,
                "case code={code} retryable={retryable} expected held={expect_held}"
            );
        }
    }

    #[test]
    fn consolidate_historical_backfill_span_skips_placeholders_and_generic_roles_without_respawn() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        std::fs::create_dir_all(journal.join("config")).unwrap();
        std::fs::write(
            journal.join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Hale","preferred":"Jordan","timezone":"UTC"}}"#,
        )
        .unwrap();
        solstone_core_facets::create_facet(journal, "work", "Work", "Engineering", "", "", None)
            .unwrap();

        // Phase A: seed a pre-existing legacy `speaker_1` attached to `work` with alias "Voice A"
        // alongside a real Person "Voice A" so we verify legacy placeholders are excluded from
        // `active_index` (no observations/aliases/emails added, and no Ambiguous collision).
        std::fs::create_dir_all(journal.join("entities/speaker_1")).unwrap();
        std::fs::write(
            journal.join("entities/speaker_1/entity.json"),
            serde_json::json!({
                "id": "speaker_1",
                "name": "Speaker 1",
                "type": "Person",
                "aka": ["Voice A"],
                "emails": []
            })
            .to_string(),
        )
        .unwrap();
        std::fs::create_dir_all(journal.join("facets/work/entities/speaker_1")).unwrap();
        std::fs::write(
            journal.join("facets/work/entities/speaker_1/entity.json"),
            serde_json::json!({"entity_id": "speaker_1", "description": "legacy"}).to_string(),
        )
        .unwrap();

        std::fs::create_dir_all(journal.join("entities/voice_a")).unwrap();
        std::fs::write(
            journal.join("entities/voice_a/entity.json"),
            serde_json::json!({
                "id": "voice_a",
                "name": "Voice A",
                "type": "Person",
                "aka": [],
                "emails": []
            })
            .to_string(),
        )
        .unwrap();
        std::fs::create_dir_all(journal.join("facets/work/entities/voice_a")).unwrap();
        std::fs::write(
            journal.join("facets/work/entities/voice_a/entity.json"),
            serde_json::json!({"entity_id": "voice_a", "description": "Real contact"}).to_string(),
        )
        .unwrap();

        // Write historical activities (participation) and detections across 3 days so every
        // recurring candidate crosses SPAN_PERSON_MIN_DAYS (2) and SPAN_ORGANIZATION_MIN_EPISODES (3).
        for (day, act_id, note) in [
            ("20210510", "act_1", "Sprint review on release readiness."),
            ("20210512", "act_2", "Follow-up on release milestones."),
            ("20210514", "act_3", "Launch checklist sign-off."),
        ] {
            let seg = journal
                .join("chronicle")
                .join(day)
                .join("import.email/100000_0");
            std::fs::create_dir_all(&seg).unwrap();
            span_exchange(
                &seg,
                &[
                    ("Elena Park", "elena@example.com"),
                    ("Voice A", "voice.a@example.com"),
                ],
            );

            let act_dir = journal.join("facets/work/activities");
            std::fs::create_dir_all(&act_dir).unwrap();
            std::fs::write(
                act_dir.join(format!("{day}.jsonl")),
                format!(
                    "{}\n",
                    serde_json::json!({
                        "id": act_id,
                        "facet": "work",
                        "activity": "email",
                        "stream": "import.email",
                        "segments": ["100000_0"],
                        "summary": note,
                        "participation": [
                            {"name": "Speaker 1", "role": "heard", "source": "voice", "confidence": 0.9, "context": note},
                            {"name": "speaker_1", "role": "heard", "source": "voice", "confidence": 0.9, "context": note},
                            {"name": "Speaker 14", "role": "heard", "source": "voice", "confidence": 0.9, "context": note},
                            {"name": "woman", "role": "heard", "source": "transcript", "confidence": 0.9, "context": note},
                            {"name": "your agent", "role": "attendee", "source": "transcript", "confidence": 0.9, "context": note},
                            {"name": "someone", "role": "heard", "source": "transcript", "confidence": 0.9, "context": note},
                            {"name": "Voice A", "role": "corresponded", "source": "transcript", "confidence": 1.0, "context": note},
                            {"name": "Elena Park", "role": "corresponded", "source": "transcript", "confidence": 1.0, "context": note},
                            {"name": "Sara Guest", "role": "attendee", "source": "transcript", "confidence": 1.0, "context": note}
                        ]
                    })
                ),
            )
            .unwrap();

            let det_dir = journal.join("facets/work/entities");
            std::fs::create_dir_all(&det_dir).unwrap();
            std::fs::write(
                det_dir.join(format!("{day}.jsonl")),
                [
                    serde_json::json!({"name": "Speaker 1", "type": "Person", "centrality": "high", "description": note, "segments": ["import.email/100000_0"]}),
                    serde_json::json!({"name": "Speaker-14", "type": "Person", "centrality": "high", "description": note, "segments": ["import.email/100000_0"]}),
                    serde_json::json!({"name": "Unknown", "type": "Person", "centrality": "high", "description": note, "segments": ["import.email/100000_0"]}),
                    serde_json::json!({"name": "woman", "type": "Person", "centrality": "high", "description": note, "segments": ["import.email/100000_0"]}),
                    serde_json::json!({"name": "Guest", "type": "Project", "centrality": "high", "description": "Guest portal project.", "segments": ["import.email/100000_0"]}),
                ]
                .into_iter()
                .map(|row| row.to_string())
                .collect::<Vec<_>>()
                .join("\n")
                    + "\n",
            )
            .unwrap();
        }

        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();

        let scoped =
            solstone_core_facets::list_scoped_facet_entities(journal, "work", false, false)
                .expect("scoped entities");
        let ids: BTreeSet<&str> = scoped.iter().map(|e| e.entity_id.as_str()).collect();
        for expected in ["elena_park", "sara_guest", "voice_a", "guest"] {
            assert!(ids.contains(expected), "missing {expected} in {ids:?}");
        }
        for forbidden in ["speaker_14", "unknown", "woman", "your_agent", "someone"] {
            assert!(
                !ids.contains(forbidden),
                "unexpected {forbidden} in {ids:?}"
            );
        }
        // Legacy `speaker_1` must have received zero observations and zero emails.
        assert!(
            !journal
                .join("facets/work/entities/speaker_1/observations.jsonl")
                .exists(),
            "legacy speaker_1 must not accumulate span observations"
        );
        let legacy_speaker: Value = serde_json::from_str(
            &std::fs::read_to_string(journal.join("entities/speaker_1/entity.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(legacy_speaker["emails"], serde_json::json!([]));
        // Real `voice_a` must have received observations cleanly (no Ambiguous collision).
        assert!(
            journal
                .join("facets/work/entities/voice_a/observations.jsonl")
                .exists(),
            "real Voice A must receive span observations without colliding on legacy speaker_1"
        );

        // Phase B: delete legacy `speaker_1` and record RetiredState::Deleted in retired.json,
        // changing backfill_span_fingerprint so consolidate_historical_backfill_span re-runs.
        std::fs::remove_dir_all(journal.join("entities/speaker_1")).unwrap();
        std::fs::remove_dir_all(journal.join("facets/work/entities/speaker_1")).unwrap();
        std::fs::write(
            journal.join("entities/retired.json"),
            serde_json::json!({
                "ids": {
                    "speaker_1": {"state": "deleted", "dir": "speaker_1"}
                }
            })
            .to_string(),
        )
        .unwrap();

        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();

        assert!(
            !journal.join("entities/speaker_1").exists()
                && !journal.join("entities/speaker_1_2").exists(),
            "deleted speaker_1 must never respawn after retired.json digest churn"
        );
        assert!(
            !journal.join("facets/work/entities/speaker_1").exists()
                && !journal.join("facets/work/entities/speaker_1_2").exists(),
            "deleted speaker_1 must never re-link into work facet"
        );
    }
}

#[cfg(test)]
#[test]
fn person_forms_protect_span_observations_and_keep_known_people() {
    use serde_json::json;
    let root = span_journal();
    let j = root.path();
    span_write_entity(
        j,
        "owner",
        json!({"id":"owner","type":"Person","name":"Jordan Hale","aka":["Lake, Jo"],"is_principal":true}),
    );
    span_write_entity(
        j,
        "friend",
        json!({"id":"friend","type":"Person","name":"Jean Song","aka":["Lake"]}),
    );
    span_write_link(j, "work", "friend", json!({"entity_id":"friend"}));
    span_write_entity(
        j,
        "hale",
        json!({"id":"hale","type":"Person","name":"Cam Wood"}),
    );
    span_write_link(j, "work", "hale", json!({"entity_id":"hale"}));
    span_write_entity(
        j,
        "other",
        json!({"id":"other","type":"Person","name":"Eve Lee","aka":["Hale"]}),
    );
    for day in ["20210510", "20210512", "20210514"] {
        span_email(
            j,
            day,
            "100000_0",
            "a",
            "Jordan Ace Hale",
            "inferred@example.com",
        );
        let parts = [
            "Hale",
            "HALE, Jordan",
            "Jordyn Hale",
            "Lake",
            "Jordan A|ce Hale",
            "Jo Lake",
        ]
        .map(|name| json!({"name":name,"role":"heard","context":format!("{name} spoke {day}")}));
        let act = json!({"id":"speech","facet":"work","stream":"import.email","activity":"conversation","segments":["100000_0"],"participation":parts});
        use std::io::Write;
        writeln!(
            std::fs::OpenOptions::new()
                .append(true)
                .open(j.join(format!("facets/work/activities/{day}.jsonl")))
                .unwrap(),
            "{act}"
        )
        .unwrap();
        let rows = [
            "Hale, Jordan",
            "Jo Ann Lake",
            "Jordana Hale",
            "Robin Hale",
            "Jordan Smith",
            "Jo A8n Lake",
            "Robin Lake",
        ]
        .map(|name| {
            json!({"name":name, "type":"Person", "centrality":"high",
                "description":format!("{name} visited {day}"),
                "segments":["import.email/100000_0"]})
            .to_string()
        });
        std::fs::write(
            j.join(format!("facets/work/entities/{day}.jsonl")),
            rows.join("\n") + "\n",
        )
        .unwrap();
        if day != "20210510" {
            consolidate_historical_backfill_span(j, SPAN_NOW).unwrap();
            assert_eq!(
                span_entity_ids(j),
                vec![
                    "friend",
                    "hale",
                    "jordan_smith",
                    "jordana_hale",
                    "jordyn_hale",
                    "other",
                    "owner",
                    "robin_hale",
                    "robin_lake"
                ]
            );
            let notes =
                std::fs::read_to_string(j.join("facets/work/entities/friend/observations.jsonl"))
                    .unwrap();
            assert!(notes.contains(&format!("Lake spoke {day}")));
            assert!(
                !j.join("facets/work/entities/hale/observations.jsonl")
                    .exists()
            );
        }
    }
}

#[cfg(test)]
#[test]
fn a_span_files_nobody_under_someone_who_only_shares_their_id() {
    use serde_json::json;
    for (id, saved, name, theirs) in [
        ("shan_ben", "山本", "杉本", Some("shan_ben_2")),
        ("tran_thuy", "Trần Thủy", "Trần Thúy", None),
        ("jose", "José", "Jose", None),
        ("tanaka", "たなか", "Tanaka", None),
        // An older name of someone renamed since is still theirs.
        ("jane_smith", "Jane Doe", "Jane Smith", Some("jane_smith")),
    ] {
        let root = span_journal();
        let j = root.path();
        span_write_entity(j, id, json!({"id":id,"type":"Person","name":saved}));
        span_write_link(j, "work", id, json!({"entity_id":id}));
        for day in ["20210510", "20210512"] {
            span_email(j, day, "100000_0", "a", name, "someone@example.com");
        }
        consolidate_historical_backfill_span(j, SPAN_NOW).unwrap();
        let has_notes = |id: &str| {
            j.join("facets/work/entities")
                .join(id)
                .join("observations.jsonl")
                .exists()
        };
        assert_eq!(has_notes(id), theirs == Some(id), "{name} for {saved}");
        assert!(theirs.is_none_or(has_notes), "{name}");
        let ids = std::iter::once(id).chain(theirs).collect::<BTreeSet<_>>();
        assert_eq!(span_entity_ids(j), Vec::from_iter(ids), "{name}");
    }
}

#[cfg(test)]
#[test]
fn a_span_saves_someone_who_only_shares_the_id_of_the_owner_or_a_hidden_person() {
    use serde_json::json;
    let hide = |id: &str| json!({"entity_id":id,"detached":true,"detached_by":"hide"});
    for (role, facet) in [
        ("is_principal", "work"),
        ("blocked", "home"),
        ("blocked", "work"),
    ] {
        let root = span_journal();
        let j = root.path();
        solstone_core_facets::create_facet(j, "home", "home", "", "", "", None).unwrap();
        let mut held = json!({"id":"shan_ben","type":"Person","name":"山本"});
        held[role] = json!(true);
        span_write_entity(j, "shan_ben", held);
        if role == "blocked" {
            span_write_link(j, facet, "shan_ben", hide("shan_ben"));
        }
        for day in ["20210510", "20210512"] {
            span_email(j, day, "100000_0", "a", "杉本", "someone@example.com");
        }
        consolidate_historical_backfill_span(j, SPAN_NOW).unwrap();
        assert_eq!(
            span_entity_ids(j),
            ["shan_ben", "shan_ben_2"],
            "{role} {facet}"
        );
    }
    // Someone saved keeps their history though a hidden name reads like theirs.
    for (hidden, saved) in [("hung", "hung_2"), ("hung_2", "hung")] {
        let root = span_journal();
        let j = root.path();
        for (id, name) in [(hidden, "Hùng"), (saved, "Hung")] {
            let person = json!({"id":id,"type":"Person","name":name,"blocked":id == hidden});
            span_write_entity(j, id, person);
        }
        span_write_link(j, "work", hidden, hide(hidden));
        span_write_link(j, "work", saved, json!({"entity_id":saved}));
        for day in ["20210510", "20210512"] {
            span_email(j, day, "100000_0", "a", "Hung", "someone@example.com");
        }
        consolidate_historical_backfill_span(j, SPAN_NOW).unwrap();
        let notes = |id: &str| format!("facets/work/entities/{id}/observations.jsonl");
        assert!(j.join(notes(saved)).exists(), "{saved}");
        assert!(!j.join(notes(hidden)).exists(), "{hidden}");
    }
}

#[cfg(test)]
#[test]
fn person_forms_do_not_enrich_a_possible_middle_name_match() {
    use serde_json::json;
    let root = span_journal();
    let j = root.path();
    for (id, name, aka) in [
        ("short", "Dana Lee", "Dee Lee"),
        ("long", "Sara Joy Wu", "Sara Wu Lee"),
    ] {
        span_write_entity(
            j,
            id,
            json!({"id":id,"type":"Person","name":name,"aka":[aka]}),
        );
    }
    span_write_link(j, "work", "short", json!({"entity_id":"short"}));
    for day in ["20210510", "20210512"] {
        for (seg, name, email) in [
            ("100000_0", "Dee Ann Lee", "dee@example.com"),
            ("110000_0", "Sara Wu", "sara@example.com"),
            ("120000_0", "Dana Marie Lee", "dana@example.com"),
        ] {
            span_email(j, day, seg, seg, name, email);
        }
    }
    consolidate_historical_backfill_span(j, SPAN_NOW).unwrap();
    assert_eq!(span_entity_ids(j), vec!["long", "short"]);
    assert!(!j.join("facets/work/entities/long").exists());
    assert!(span_notes(j).is_empty());
    assert_eq!(span_people(j)[0].2, Value::Null);
}

#[cfg(test)]
#[test]
fn person_forms_reject_conflicting_addresses_and_collided_ids() {
    use serde_json::json;
    let root = span_journal();
    let j = root.path();
    for (dir, value) in [
        (
            "owner",
            json!({"id":"owner","name":"Jordan Hale","aka":["Jo Lake"],"is_principal":true,"type":"Person"}),
        ),
        (
            "hale",
            json!({"id":"hale","name":"Cam Wood","type":"Person"}),
        ),
        (
            "zzz",
            json!({"id":"hale","name":"Alex Grey","aka":["Hale"],"type":"Person"}),
        ),
        (
            "friend",
            json!({"id":"friend","name":"Jean Song","aka":["Lake"],"emails":["held@example.com"],"type":"Person"}),
        ),
    ] {
        span_write_entity(j, dir, value);
    }
    for id in ["hale", "friend"] {
        span_write_link(j, "work", id, json!({"entity_id":id}));
    }
    for day in ["20210510", "20210512"] {
        span_email(j, day, "100000_0", "a", "Lake", "someone@example.com");
        let detection = json!({"name":"Hale", "type":"Person", "centrality":"high",
            "description":"Hale spoke", "segments":["import.email/100000_0"]});
        std::fs::write(
            j.join(format!("facets/work/entities/{day}.jsonl")),
            format!("{detection}\n"),
        )
        .unwrap();
    }
    consolidate_historical_backfill_span(j, SPAN_NOW).unwrap();
    for id in ["friend", "hale"] {
        assert!(
            !j.join(format!("facets/work/entities/{id}/observations.jsonl"))
                .exists(),
            "{id}"
        );
    }
}

#[cfg(test)]
#[test]
fn person_forms_require_an_active_holder_before_grouping_detections() {
    use serde_json::json;
    let root = span_journal();
    let j = root.path();
    std::fs::create_dir_all(j.join("facets/work/entities")).unwrap();
    span_write_entity(
        j,
        "owner",
        json!({"id":"owner","name":"Jordan Hale","is_principal":true,"type":"Person"}),
    );
    span_write_entity(
        j,
        "alex",
        json!({"id":"alex","name":"Alex Grey","aka":["Hale"],"type":"Person"}),
    );
    for day in ["20210510", "20210512"] {
        span_email(j, day, "100000_0", "a", "Jordan Hale", "owner@example.com");
        let rows = ["Alex Grey", "Hale"].map(|name| {
            json!({"name":name, "type":"Person", "centrality":"high",
                "description":format!("{name} spoke {day}"),
                "segments":["import.email/100000_0"]})
            .to_string()
        });
        std::fs::write(
            j.join(format!("facets/work/entities/{day}.jsonl")),
            rows.join("\n") + "\n",
        )
        .unwrap();
    }
    consolidate_historical_backfill_span(j, SPAN_NOW).unwrap();
    let notes =
        std::fs::read_to_string(j.join("facets/work/entities/alex/observations.jsonl")).unwrap();
    assert!(notes.contains("Alex Grey spoke"));
    assert!(!notes.contains("Hale spoke"));
}

#[cfg(test)]
#[test]
fn entity_write_declined_treats_post_commit_cache_removal_as_non_declined() {
    let error = solstone_core_facets::FacetEntityWriteError::EntityWrite(
        solstone_core_entity::EntityWriteError::CacheRemovalAfterCommit(
            solstone_core_journal_io::PathError::Io {
                path: std::path::PathBuf::from("entities/.identity-map-cache.json"),
                source: std::io::Error::other("obstructed"),
            },
        ),
    );
    assert!(!entity_write_declined(&error));
}

#[cfg(test)]
#[test]
fn consolidate_span_owner_polite_exclusion_respects_colliding_colleague_guard() {
    use serde_json::json;

    // 1. Uncollided Korean principal: polite variant is excluded as owner, while
    //    other recurring people are promoted.
    let clean = tempfile::tempdir().unwrap();
    let c = clean.path();
    std::fs::create_dir_all(c.join("config")).unwrap();
    std::fs::write(
        c.join("config/journal.json"),
        r#"{"identity":{"name":"김서연","timezone":"UTC"}}"#,
    )
    .unwrap();
    solstone_core_facets::create_facet(c, "work", "work", "", "", "", None).unwrap();
    span_write_entity(
        c,
        "gim_seo_yeon",
        json!({"id":"gim_seo_yeon","name":"김서연","is_principal":true,"type":"Person"}),
    );
    std::fs::create_dir_all(c.join("facets/work/entities")).unwrap();
    for day in ["20210510", "20210512"] {
        span_email(c, day, "100000_0", "a", "박지은", "jieun@example.com");
        let rows = ["김서연님", "박지은"].map(|name| {
            json!({"name":name, "type":"Person", "centrality":"high",
                "description":format!("{name} spoke {day}"),
                "segments":["import.email/100000_0"]})
            .to_string()
        });
        std::fs::write(
            c.join(format!("facets/work/entities/{day}.jsonl")),
            rows.join("\n") + "\n",
        )
        .unwrap();
    }
    consolidate_historical_backfill_span(c, SPAN_NOW).unwrap();
    let clean_names: Vec<String> = solstone_core_entity::load_all_journal_entities(c)
        .unwrap()
        .into_iter()
        .filter_map(|e| {
            e.value
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .collect();
    assert!(clean_names.iter().any(|n| n == "김서연"), "{clean_names:?}");
    assert!(
        clean_names.iter().any(|n| n == "박지은"),
        "expected 박지은 promoted: {clean_names:?}"
    );
    assert!(
        !clean_names.iter().any(|n| n == "김서연님"),
        "uncollided owner polite form must be excluded: {clean_names:?}"
    );

    // 2. Colliding colleague ("김민수 과장"): principal polite exclusion is disabled so
    //    both "김민수님" and "김민수 과장님" are not dropped by owner_or_blocked.
    let guarded = tempfile::tempdir().unwrap();
    let g = guarded.path();
    std::fs::create_dir_all(g.join("config")).unwrap();
    std::fs::write(
        g.join("config/journal.json"),
        r#"{"identity":{"name":"김민수","timezone":"UTC"}}"#,
    )
    .unwrap();
    solstone_core_facets::create_facet(g, "work", "work", "", "", "", None).unwrap();
    span_write_entity(
        g,
        "gim_min_su",
        json!({"id":"gim_min_su","name":"김민수","is_principal":true,"type":"Person"}),
    );
    span_write_entity(
        g,
        "colleague",
        json!({"id":"colleague","name":"김민수 과장","type":"Person"}),
    );
    std::fs::create_dir_all(g.join("facets/work/entities")).unwrap();
    for day in ["20210510", "20210512"] {
        span_email(
            g,
            day,
            "100000_0",
            "a",
            "김민수님",
            "minsu.colleague@example.com",
        );
        let rows = ["김민수님", "김민수 과장님"].map(|name| {
            json!({"name":name, "type":"Person", "centrality":"high",
                "description":format!("{name} spoke {day}"),
                "segments":["import.email/100000_0"]})
            .to_string()
        });
        std::fs::write(
            g.join(format!("facets/work/entities/{day}.jsonl")),
            rows.join("\n") + "\n",
        )
        .unwrap();
    }
    consolidate_historical_backfill_span(g, SPAN_NOW).unwrap();
    let guarded_entities: Vec<String> = solstone_core_entity::load_all_journal_entities(g)
        .unwrap()
        .into_iter()
        .filter_map(|e| {
            e.value
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .collect();
    assert!(
        guarded_entities.iter().any(|n| n == "김민수님"),
        "colliding colleague must prevent owner exclusion of 김민수님: {guarded_entities:?}"
    );
    assert!(
        guarded_entities.iter().any(|n| n == "김민수 과장님"),
        "role-titled colleague 김민수 과장님 must not be owner-excluded: {guarded_entities:?}"
    );

    // 3. Blocked, hidden, detached, and principal Person entities with polite forms never
    //    suppress non-Person detections (Company / Project / Tool) sharing the base name.
    let cross = tempfile::tempdir().unwrap();
    let x = cross.path();
    std::fs::create_dir_all(x.join("config")).unwrap();
    std::fs::write(
        x.join("config/journal.json"),
        r#"{"identity":{"name":"渡辺さん","timezone":"UTC"}}"#,
    )
    .unwrap();
    solstone_core_facets::create_facet(x, "work", "work", "", "", "", None).unwrap();
    span_write_entity(
        x,
        "watanabe_san",
        json!({"id":"watanabe_san","name":"渡辺さん","is_principal":true,"type":"Person"}),
    );
    span_write_entity(
        x,
        "ling_mu_san",
        json!({"id":"ling_mu_san","name":"鈴木さん","type":"Person","blocked":true}),
    );
    span_write_entity(
        x,
        "sato_san",
        json!({"id":"sato_san","name":"佐藤さん","type":"Person"}),
    );
    std::fs::create_dir_all(x.join("facets/work/entities/sato_san")).unwrap();
    std::fs::write(
        x.join("facets/work/entities/sato_san/entity.json"),
        json!({"entity_id":"sato_san","detached":true,"detached_by":"hide"}).to_string(),
    )
    .unwrap();
    span_write_entity(
        x,
        "takahashi_san",
        json!({"id":"takahashi_san","name":"高橋さん","type":"Person"}),
    );
    std::fs::create_dir_all(x.join("facets/work/entities/takahashi_san")).unwrap();
    std::fs::write(
        x.join("facets/work/entities/takahashi_san/entity.json"),
        json!({"entity_id":"takahashi_san","detached":true}).to_string(),
    )
    .unwrap();
    for day in ["20210510", "20210511", "20210512", "20210513", "20210514"] {
        span_email(x, day, "100000_0", "a", "Sender", "sender@example.com");
        let rows = [
            ("Person", "鈴木"),
            ("Company", "鈴木"),
            ("Person", "佐藤"),
            ("Project", "佐藤"),
            ("Person", "高橋"),
            ("Tool", "高橋"),
            ("Person", "渡辺"),
            ("Company", "渡辺"),
        ]
        .map(|(etype, name)| {
            json!({"name":name, "type":etype, "centrality":"high",
                "description":format!("{etype} {name} on {day}"),
                "segments":["import.email/100000_0"]})
            .to_string()
        });
        std::fs::write(
            x.join(format!("facets/work/entities/{day}.jsonl")),
            rows.join("\n") + "\n",
        )
        .unwrap();
    }
    consolidate_historical_backfill_span(x, SPAN_NOW).unwrap();
    let cross_entities: std::collections::BTreeSet<(String, String)> =
        solstone_core_entity::load_all_journal_entities(x)
            .unwrap()
            .into_iter()
            .filter_map(|e| {
                Some((
                    e.value.get("type")?.as_str()?.to_owned(),
                    e.value.get("name")?.as_str()?.to_owned(),
                ))
            })
            .collect();
    for expected in [
        ("Company", "鈴木"),
        ("Project", "佐藤"),
        ("Tool", "高橋"),
        ("Company", "渡辺"),
    ] {
        assert!(
            cross_entities.contains(&(expected.0.to_owned(), expected.1.to_owned())),
            "expected {expected:?} promoted despite polite Person exclusion: {cross_entities:?}"
        );
    }
    for suppressed in [
        ("Person", "鈴木"),
        ("Person", "佐藤"),
        ("Person", "高橋"),
        ("Person", "渡辺"),
    ] {
        assert!(
            !cross_entities.contains(&(suppressed.0.to_owned(), suppressed.1.to_owned())),
            "expected {suppressed:?} suppressed by polite Person exclusion: {cross_entities:?}"
        );
    }

    // Blocked + facet-hidden (`detached_by: "hide"`) titled Person("山田", aka:["山田部長"])
    // alongside live Person("山田課長") must NOT exclude recurring Person("山田さん") in
    // span consolidation; similarly a hidden colleague Person("김민수님") alongside
    // principal Person("김민수") must NOT exclude recurring Person("김민수 씨").
    let guard_tmp = tempfile::tempdir().unwrap();
    let g = guard_tmp.path();
    solstone_core_facets::create_facet(g, "work", "Work", "", "", "", None).unwrap();
    span_write_entity(
        g,
        "yamada_bucho",
        json!({"id":"yamada_bucho","name":"山田","aka":["山田部長"],"type":"Person","blocked":true}),
    );
    std::fs::create_dir_all(g.join("facets/work/entities/yamada_bucho")).unwrap();
    std::fs::write(
        g.join("facets/work/entities/yamada_bucho/entity.json"),
        json!({"entity_id":"yamada_bucho","detached":true,"detached_by":"hide"}).to_string(),
    )
    .unwrap();
    span_write_entity(
        g,
        "yamada_kacho",
        json!({"id":"yamada_kacho","name":"山田課長","type":"Person"}),
    );
    span_write_entity(
        g,
        "kim_owner",
        json!({"id":"kim_owner","name":"김민수","type":"Person","is_principal":true}),
    );
    span_write_entity(
        g,
        "kim_colleague",
        json!({"id":"kim_colleague","name":"김민수님","type":"Person"}),
    );
    std::fs::create_dir_all(g.join("facets/work/entities/kim_colleague")).unwrap();
    std::fs::write(
        g.join("facets/work/entities/kim_colleague/entity.json"),
        json!({"entity_id":"kim_colleague","detached":true,"detached_by":"hide"}).to_string(),
    )
    .unwrap();
    for day in ["20210510", "20210511", "20210512", "20210513", "20210514"] {
        span_email(g, day, "100000_0", "a", "Sender", "sender@example.com");
        let rows = [("Person", "山田さん"), ("Person", "김민수 씨")].map(|(etype, name)| {
            json!({"name":name, "type":etype, "centrality":"high",
                "description":format!("{etype} {name} on {day}"),
                "segments":["import.email/100000_0"]})
            .to_string()
        });
        std::fs::write(
            g.join(format!("facets/work/entities/{day}.jsonl")),
            rows.join("\n") + "\n",
        )
        .unwrap();
    }
    consolidate_historical_backfill_span(g, SPAN_NOW).unwrap();
    let guard_entities: std::collections::BTreeSet<(String, String)> =
        solstone_core_entity::load_all_journal_entities(g)
            .unwrap()
            .into_iter()
            .filter_map(|e| {
                Some((
                    e.value.get("type")?.as_str()?.to_owned(),
                    e.value.get("name")?.as_str()?.to_owned(),
                ))
            })
            .collect();
    assert!(
        guard_entities.contains(&("Person".to_owned(), "山田さん".to_owned())),
        "conflicting blocked/hidden 山田部長 + 山田課長 must not exclude 山田さん: {guard_entities:?}"
    );
    assert!(
        guard_entities.contains(&("Person".to_owned(), "김민수 씨".to_owned())),
        "hidden colleague 김민수님 + principal 김민수 must not exclude 김민수 씨: {guard_entities:?}"
    );

    // Backfill defaults: polite owner mention (`김서연님`) must be filtered out
    // by `is_owner` even when a linked *blocked* colleague (`김서연 과장`) is
    // present in the facet, while a *live* colliding colleague (`김민수 과장`)
    // beside principal `김민수` must prevent `김민수님` from being filtered as
    // owner OR resolved onto the principal.
    let bf_tmp = tempfile::tempdir().unwrap();
    let bf = bf_tmp.path();
    solstone_core_facets::create_facet(bf, "work", "Work", "", "", "", None).unwrap();
    span_write_entity(
        bf,
        "kim_sy_owner",
        json!({"id":"kim_sy_owner","name":"김서연","type":"Person","is_principal":true}),
    );
    solstone_core_facets::save_facet_entity_link(
        bf,
        "work",
        "kim_sy_owner",
        "kim_sy_owner",
        &serde_json::Map::new(),
    )
    .unwrap();
    span_write_entity(
        bf,
        "kim_sy_blocked_mgr",
        json!({"id":"kim_sy_blocked_mgr","name":"김서연 과장","type":"Person","blocked":true}),
    );
    solstone_core_facets::save_facet_entity_link(
        bf,
        "work",
        "kim_sy_blocked_mgr",
        "kim_sy_blocked_mgr",
        &serde_json::Map::new(),
    )
    .unwrap();
    span_write_entity(
        bf,
        "suzuki",
        json!({"id":"suzuki","name":"鈴木","type":"Person"}),
    );
    solstone_core_facets::save_facet_entity_link(
        bf,
        "work",
        "suzuki",
        "suzuki",
        &serde_json::Map::new(),
    )
    .unwrap();
    let bf_seg = bf.join("chronicle/20210510/import.email/100000_0");
    std::fs::create_dir_all(&bf_seg).unwrap();
    let bf_line = json!({
        "speaker": "Sender",
        "is_owner": false,
        "text": "Hello",
        "to": ["김서연님", "鈴木さん"],
    });
    std::fs::write(
        bf_seg.join("conversation_transcript.jsonl"),
        format!("{bf_line}\n"),
    )
    .unwrap();
    let mut bf_rec = json!({"id":"a","title":"Mail","segments":["100000_0"]})
        .as_object()
        .unwrap()
        .clone();
    populate_backfill_activity_defaults(bf, "20210510", "work", "import.email", &mut bf_rec);
    let bf_parts = bf_rec["participation"].as_array().unwrap();
    assert!(
        !bf_parts
            .iter()
            .any(|p| p["name"] == "김서연님" || p["entity_id"] == "kim_sy_owner"),
        "polite owner mention must be filtered out even with a linked blocked colleague: {bf_parts:?}"
    );
    assert!(
        bf_parts
            .iter()
            .any(|p| p["name"] == "鈴木さん" && p["entity_id"] == "suzuki"),
        "polite colleague mention should still resolve in backfill defaults: {bf_parts:?}"
    );

    // Colliding *live* colleague (`김민수 과장`) beside principal (`김민수`):
    // `김민수님` must neither be swallowed by `is_owner` nor resolve onto principal.
    let col_tmp = tempfile::tempdir().unwrap();
    let col = col_tmp.path();
    solstone_core_facets::create_facet(col, "work", "Work", "", "", "", None).unwrap();
    span_write_entity(
        col,
        "kim_ms_owner",
        json!({"id":"kim_ms_owner","name":"김민수","type":"Person","is_principal":true}),
    );
    solstone_core_facets::save_facet_entity_link(
        col,
        "work",
        "kim_ms_owner",
        "kim_ms_owner",
        &serde_json::Map::new(),
    )
    .unwrap();
    span_write_entity(
        col,
        "kim_ms_mgr",
        json!({"id":"kim_ms_mgr","name":"김민수 과장","type":"Person"}),
    );
    solstone_core_facets::save_facet_entity_link(
        col,
        "work",
        "kim_ms_mgr",
        "kim_ms_mgr",
        &serde_json::Map::new(),
    )
    .unwrap();
    let col_seg = col.join("chronicle/20210510/import.email/100000_0");
    std::fs::create_dir_all(&col_seg).unwrap();
    let col_line = json!({
        "speaker": "Sender",
        "is_owner": false,
        "text": "Hello",
        "to": ["김민수님"],
    });
    std::fs::write(
        col_seg.join("conversation_transcript.jsonl"),
        format!("{col_line}\n"),
    )
    .unwrap();
    let mut col_rec = json!({"id":"a","title":"Mail","segments":["100000_0"]})
        .as_object()
        .unwrap()
        .clone();
    populate_backfill_activity_defaults(col, "20210510", "work", "import.email", &mut col_rec);
    let col_parts = col_rec["participation"].as_array().unwrap();
    let kim_part = col_parts
        .iter()
        .find(|p| p["name"] == "김민수님")
        .expect("colliding live colleague must keep 김민수님 out of is_owner");
    assert!(
        kim_part.get("entity_id").is_none() || kim_part["entity_id"].is_null(),
        "colliding live colleague must prevent 김민수님 from resolving onto principal: {kim_part:?}"
    );

    // Built-in self-pronouns (`you`, `me`) must NOT trigger polite owner
    // suppression for real participants named `You님`, `Youさん`, or `Meさん`,
    // and unreadable `entities/` must fail closed (disabling polite owner
    // filtering even when `config/journal.json` sets `identity.name`).
    let pro_tmp = tempfile::tempdir().unwrap();
    let pro = pro_tmp.path();
    solstone_core_facets::create_facet(pro, "work", "Work", "", "", "", None).unwrap();
    let pro_seg = pro.join("chronicle/20210510/import.email/100000_0");
    std::fs::create_dir_all(&pro_seg).unwrap();
    let pro_line = json!({
        "speaker": "Sender",
        "is_owner": false,
        "text": "Hello",
        "to": ["You님", "Youさん", "Meさん"],
    });
    std::fs::write(
        pro_seg.join("conversation_transcript.jsonl"),
        format!("{pro_line}\n"),
    )
    .unwrap();
    let mut pro_rec = json!({"id":"a","title":"Mail","segments":["100000_0"]})
        .as_object()
        .unwrap()
        .clone();
    populate_backfill_activity_defaults(pro, "20210510", "work", "import.email", &mut pro_rec);
    let pro_names: Vec<&str> = pro_rec["participation"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|p| p["name"].as_str())
        .collect();
    for expected in ["You님", "Youさん", "Meさん"] {
        assert!(
            pro_names.contains(&expected),
            "built-in self-pronoun must not suppress {expected} via polite matching: {pro_names:?}"
        );
    }

    #[cfg(unix)]
    {
        let err_tmp = tempfile::tempdir().unwrap();
        let outside_tmp = tempfile::tempdir().unwrap();
        let err = err_tmp.path();
        solstone_core_facets::create_facet(err, "work", "Work", "", "", "", None).unwrap();
        std::fs::create_dir_all(err.join("config")).unwrap();
        std::fs::write(
            err.join("config/journal.json"),
            json!({"identity":{"name":"김서연"}}).to_string(),
        )
        .unwrap();
        // Make `entities` fail containment so `every_journal_entity_with_resolved_identities` returns Err.
        std::os::unix::fs::symlink(outside_tmp.path(), err.join("entities")).unwrap();
        assert!(
            solstone_core_entity::every_journal_entity_with_resolved_identities(err).is_err(),
            "test precondition: symlink-escaped entities/ must return Err"
        );
        let err_seg = err.join("chronicle/20210510/import.email/100000_0");
        std::fs::create_dir_all(&err_seg).unwrap();
        let err_line = json!({
            "speaker": "Sender",
            "is_owner": false,
            "text": "Hello",
            "to": ["김서연님"],
        });
        std::fs::write(
            err_seg.join("conversation_transcript.jsonl"),
            format!("{err_line}\n"),
        )
        .unwrap();
        let mut err_rec = json!({"id":"a","title":"Mail","segments":["100000_0"]})
            .as_object()
            .unwrap()
            .clone();
        populate_backfill_activity_defaults(err, "20210510", "work", "import.email", &mut err_rec);
        let err_names: Vec<&str> = err_rec["participation"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| p["name"].as_str())
            .collect();
        assert!(
            err_names.contains(&"김서연님"),
            "unreadable entities/ must fail closed and disable polite owner filtering: {err_names:?}"
        );
    }

    // Configured `identity.preferred` and `identity.aliases` polite variants
    // must also be filtered as owner in backfill defaults, matching `JournalOwner::actor`.
    let pref_tmp = tempfile::tempdir().unwrap();
    let pref = pref_tmp.path();
    solstone_core_facets::create_facet(pref, "work", "Work", "", "", "", None).unwrap();
    std::fs::create_dir_all(pref.join("config")).unwrap();
    std::fs::write(
        pref.join("config/journal.json"),
        json!({
            "identity": {
                "name": "田中太郎",
                "preferred": "タロウ",
                "aliases": ["서연"]
            }
        })
        .to_string(),
    )
    .unwrap();
    let pref_seg = pref.join("chronicle/20210510/import.email/100000_0");
    std::fs::create_dir_all(&pref_seg).unwrap();
    let pref_line = json!({
        "speaker": "Sender",
        "is_owner": false,
        "text": "Hello",
        "to": ["タロウさん", "서연님", "鈴木さん"],
    });
    std::fs::write(
        pref_seg.join("conversation_transcript.jsonl"),
        format!("{pref_line}\n"),
    )
    .unwrap();
    let mut pref_rec = json!({"id":"a","title":"Mail","segments":["100000_0"]})
        .as_object()
        .unwrap()
        .clone();
    populate_backfill_activity_defaults(pref, "20210510", "work", "import.email", &mut pref_rec);
    let pref_names: Vec<&str> = pref_rec["participation"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|p| p["name"].as_str())
        .collect();
    assert!(
        !pref_names.contains(&"タロウさん") && !pref_names.contains(&"서연님"),
        "configured preferred/aliases polite variants must be filtered as owner: {pref_names:?}"
    );
    assert!(
        pref_names.contains(&"鈴木さん"),
        "unrelated participant must remain visible: {pref_names:?}"
    );
}

#[cfg(test)]
#[path = "segment_place_tests.rs"]
mod place_tests;
