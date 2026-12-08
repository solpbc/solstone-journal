// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Independent automatic activity media matching runner
//! (`solstone journal think --activity-media [--day YYYYMMDD] [--refresh] [--window-min N]`).
//!
//! Runs on dedicated queue partition `"media"` and never gates activity publication,
//! day close, briefings, or week pages.

use std::collections::BTreeMap;

use serde_json::{Map, Value};
use solstone_core_segment::visual_still::{
    DEFAULT_MAX_MEDIA_DAY_ATTEMPTS, clear_day_media_pending, record_media_day_failure,
};
use solstone_core_talent_config::TalentFilter;
use solstone_core_talent_runtime::activity_media::{
    D2_ENABLED, DEFAULT_WINDOW_MIN, POLICY_VERSION, TALENT, apply_deterministic_links,
    finalize_day_media, plan_day_media,
    provenance::{read_provenance, write_provenance},
};

use crate::context::{DispatchFailure, ThinkContext};
use crate::dispatch::{
    DEFAULT_THINK_TIMEOUT, DrainOutcome, ModeResult, PendingUse, dispatch,
    drain_with_deadline_observed, runtime, use_log_failure_detail,
};
use crate::run_log::RunLogWriter;

pub(crate) fn run(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    refresh: bool,
    window_min: Option<u32>,
) -> Result<ModeResult, String> {
    let win = window_min.unwrap_or(DEFAULT_WINDOW_MIN).clamp(1, 240);
    let now_ts = jiff::Timestamp::now();
    let now_iso = solstone_core_time::utc_z(now_ts, solstone_core_time::Precision::Secs);
    let now_ms = context.event_now_ms();

    let configs = solstone_core_talent_config::load_talent_configs_in(
        context.locale(),
        &context.talent_root,
        &context.apps_root,
        None,
        TalentFilter {
            r#type: None,
            schedule: None,
            include_disabled: false,
        },
    )?;
    let config = configs.into_iter().find(|c| c.key == TALENT);
    let installed_instruction = config
        .as_ref()
        .map(|c| c.body.trim().to_owned())
        .filter(|s| !s.is_empty());

    let plan = plan_day_media(
        &context.journal,
        &context.day,
        win,
        installed_instruction,
        None,
        D2_ENABLED,
        &now_iso,
    )?;

    // 1. Apply conservative zero-thought deterministic rules (D1, and D2 if enabled).
    if let Err(err) = apply_deterministic_links(&context.journal, &plan, refresh, &now_iso) {
        let _ = record_media_day_failure(
            &context.journal,
            &context.day,
            now_ms,
            DEFAULT_MAX_MEDIA_DAY_ATTEMPTS,
            &err,
        );
        return Err(err);
    }

    // 2. Partition clusters into fresh / terminal-failed vs due for Cortex dispatch.
    let prov = read_provenance(&context.journal, &context.day).unwrap_or_default();
    let mut due_clusters = Vec::new();
    let mut had_terminal_failure = false;
    for cluster in &plan.clusters {
        if !refresh
            && prov.cluster_is_fresh(
                POLICY_VERSION,
                &plan.prompt_sha,
                win,
                &cluster.cluster_key,
                &cluster.fingerprint,
            )
        {
            continue;
        }
        if !refresh
            && prov.cluster_is_terminal_failure(
                POLICY_VERSION,
                &plan.prompt_sha,
                win,
                &cluster.cluster_key,
                &cluster.fingerprint,
            )
        {
            had_terminal_failure = true;
            continue;
        }
        due_clusters.push(cluster);
    }

    let mut result = ModeResult::default();
    let mut any_cluster_failed = had_terminal_failure;
    let mut first_error: Option<String> = None;

    if !due_clusters.is_empty() {
        if solstone_core_journal_config::no_thinking_engine_chosen(&context.journal) {
            return Ok(result);
        }
        let Some(config) = config else {
            let err = "activity_media talent is not installed".to_owned();
            let _ = record_media_day_failure(
                &context.journal,
                &context.day,
                now_ms,
                DEFAULT_MAX_MEDIA_DAY_ATTEMPTS,
                &err,
            );
            return Err(err);
        };
        let rt = runtime()?;
        let mut pending: Vec<PendingUse> = Vec::new();
        let mut use_to_cluster = BTreeMap::<String, (String, String)>::new();

        for cluster in due_clusters {
            let mut extra = Map::new();
            extra.insert(
                "cluster_key".to_owned(),
                Value::String(cluster.cluster_key.clone()),
            );
            extra.insert("window_min".to_owned(), Value::from(u64::from(win)));
            match dispatch(context, &rt, &config, "media", None, refresh, extra) {
                Ok(item) => {
                    let mut fields = Map::new();
                    fields.insert("mode".to_owned(), Value::String("media".to_owned()));
                    fields.insert("day".to_owned(), Value::String(context.day.clone()));
                    fields.insert("name".to_owned(), Value::String(config.key.clone()));
                    fields.insert("use_id".to_owned(), Value::String(item.use_id.clone()));
                    fields.insert(
                        "stills".to_owned(),
                        Value::from(u64::try_from(cluster.stills.len()).unwrap_or(0)),
                    );
                    fields.insert(
                        "activities".to_owned(),
                        Value::from(u64::try_from(cluster.activities.len()).unwrap_or(0)),
                    );
                    log.log("talent.dispatch", context.event_now_ms(), fields);
                    use_to_cluster.insert(
                        item.use_id.clone(),
                        (cluster.cluster_key.clone(), cluster.fingerprint.clone()),
                    );
                    pending.push(item);
                }
                Err(DispatchFailure::NotClaimed { use_id }) => {
                    any_cluster_failed = true;
                    let msg = "request_lost".to_owned();
                    if first_error.is_none() {
                        first_error = Some(msg.clone());
                    }
                    let mut updated =
                        read_provenance(&context.journal, &context.day).unwrap_or_default();
                    updated.record_cluster_failure(
                        POLICY_VERSION,
                        &plan.prompt_sha,
                        win,
                        &cluster.cluster_key,
                        &cluster.fingerprint,
                        &msg,
                        &now_iso,
                    );
                    let _ = write_provenance(&context.journal, &context.day, &updated);
                    let mut fields = Map::new();
                    fields.insert("mode".to_owned(), Value::String("media".to_owned()));
                    fields.insert("day".to_owned(), Value::String(context.day.clone()));
                    fields.insert("name".to_owned(), Value::String(config.key.clone()));
                    fields.insert("use_id".to_owned(), Value::String(use_id));
                    fields.insert("state".to_owned(), Value::String(msg));
                    log.log("talent.fail", context.event_now_ms(), fields);
                    result.failed += 1;
                    result
                        .failed_names
                        .push(format!("{TALENT}:{}:request_lost", context.day).into());
                }
                Err(DispatchFailure::Unavailable) => {
                    any_cluster_failed = true;
                    let msg = "cortex_unavailable".to_owned();
                    if first_error.is_none() {
                        first_error = Some(msg.clone());
                    }
                    let mut updated =
                        read_provenance(&context.journal, &context.day).unwrap_or_default();
                    updated.record_cluster_failure(
                        POLICY_VERSION,
                        &plan.prompt_sha,
                        win,
                        &cluster.cluster_key,
                        &cluster.fingerprint,
                        &msg,
                        &now_iso,
                    );
                    let _ = write_provenance(&context.journal, &context.day, &updated);
                    result.failed += 1;
                    result
                        .failed_names
                        .push(format!("{TALENT}:{}:send", context.day).into());
                }
            }
        }

        if !pending.is_empty() {
            let drained = drain_with_deadline_observed(
                context,
                &rt,
                pending,
                Some(DEFAULT_THINK_TIMEOUT),
                &mut |item, outcome| {
                    let mut fields = Map::from_iter([
                        ("mode".to_owned(), Value::String("media".to_owned())),
                        ("day".to_owned(), Value::String(context.day.clone())),
                        ("name".to_owned(), Value::String(item.name.clone())),
                        ("use_id".to_owned(), Value::String(item.use_id.clone())),
                    ]);
                    match outcome {
                        DrainOutcome::Finish => {
                            log.log("talent.complete", context.event_now_ms(), fields);
                        }
                        DrainOutcome::Fail { state, cause } => {
                            any_cluster_failed = true;
                            let reason_code = cause.unwrap_or_else(|| state.to_owned());
                            if first_error.is_none() {
                                first_error = Some(reason_code.clone());
                            }
                            if let Some((ck, fp)) = use_to_cluster.get(&item.use_id) {
                                let mut updated = read_provenance(&context.journal, &context.day)
                                    .unwrap_or_default();
                                updated.record_cluster_failure(
                                    POLICY_VERSION,
                                    &plan.prompt_sha,
                                    win,
                                    ck,
                                    fp,
                                    &reason_code,
                                    &now_iso,
                                );
                                let _ = write_provenance(&context.journal, &context.day, &updated);
                            }
                            fields.insert("state".to_owned(), Value::String(state.to_owned()));
                            if let Some(detail) =
                                use_log_failure_detail(&context.journal, &item.use_id)
                            {
                                fields.insert("detail".to_owned(), detail);
                            }
                            fields.insert("reason_code".to_owned(), Value::String(reason_code));
                            log.log("talent.fail", context.event_now_ms(), fields);
                        }
                    }
                },
            );
            result.success += drained.success;
            result.success_names.extend(drained.success_names);
            result.failed += drained.failed;
            result.failed_names.extend(drained.failed_names);
            result.timed_out |= drained.timed_out;
        }
    }

    // 3. Finalize day: prune stale auto links ONLY if every cluster succeeded AND FTS5 was complete.
    let all_ok = !any_cluster_failed && result.failed == 0;
    let _ = finalize_day_media(&context.journal, &plan, all_ok, &now_iso);

    if all_ok && plan.discovery.fts_complete {
        let _ = clear_day_media_pending(&context.journal, &context.day);
    } else {
        let err = first_error
            .or_else(|| plan.discovery.fts_error.clone())
            .unwrap_or_else(|| "activity_media_incomplete".to_owned());
        let _ = record_media_day_failure(
            &context.journal,
            &context.day,
            now_ms,
            DEFAULT_MAX_MEDIA_DAY_ATTEMPTS,
            &err,
        );
    }

    Ok(result)
}
