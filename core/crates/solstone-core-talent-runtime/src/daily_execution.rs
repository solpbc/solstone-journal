// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Execute the packet reserved by daily admission and resume its publication.

use solstone_core_cli_copy::MessageDetail;
use std::io::Write;

use serde_json::{Map, Value, json};
#[cfg(all(test, unix))]
use solstone_core_generate::OneShotClient;
use solstone_core_journal_io::{
    AcceptedDailyResult, DailyUnitAuthority, DailyUnitIdentity, DailyUnitRecord, DailyUnitStatus,
    with_daily_unit_authority,
};

use crate::contract::{CommitDisposition, CommitPlan, PrePostState, StageSpec};
use crate::writers::PreparedDailyPublication;
use crate::{ExecutionContext, PreparedTalent, RuntimeOutcome, StageError};

fn failure(name: &str, error: impl Into<MessageDetail>) -> StageError {
    StageError::new("write", "daily_publication", name, error)
}

fn same_kind_family(
    prev_kind: Option<&str>,
    prev_detail: Option<&str>,
    next_kind: Option<&str>,
) -> bool {
    if prev_kind == next_kind {
        return true;
    }
    match (prev_kind, next_kind) {
        (
            Some("merge_proposal_preparation" | "merge_proposals_changed"),
            Some("merge_proposal_preparation" | "merge_proposals_changed"),
        ) => true,
        (None, Some("calendar_changed")) => {
            prev_detail.is_some_and(|d| d.contains("calendar changed after prompt preparation"))
        }
        _ => false,
    }
}

fn apply_stage_failure(record: &mut DailyUnitRecord, error: &StageError) {
    let prev_kind = record.owner_conflict_kind.as_deref();
    // Only unstamped, historical records can carry the retired calendar
    // writer's conflict without its kind. A new opaque diagnostic may contain
    // those same English words.
    let prev_detail = record
        .error_detail
        .as_deref()
        .filter(|_| record.error_copy.is_none());
    let next_kind = error.owner_conflict_kind();
    let reason = error.reason_code();

    let kind_changed = !same_kind_family(prev_kind, prev_detail, next_kind);
    let reason_changed = record.reason_code.as_deref() != Some(reason);

    record.status = if error.phase == "conflict" {
        DailyUnitStatus::Conflicting
    } else {
        DailyUnitStatus::Failed
    };
    record.error_detail = Some(error.to_string());
    record.error_copy = Some(solstone_core_journal_io::daily_error::stage_copy(
        record.use_id.as_deref(),
        error.phase,
        error.stage,
        &error.talent,
        &error.detail,
        error.detail_copy.as_ref(),
    ));
    if kind_changed || reason_changed {
        record.failure_count = 0;
    }
    record.reason_code = Some(reason.to_owned());
    record.owner_conflict_kind = next_kind.map(str::to_owned);
    if error.phase == "conflict" {
        record.failure_count = record.failure_count.saturating_add(1);
    }
}

pub(crate) fn retained_response(
    value: &Value,
) -> Result<crate::GeneratedTalentResponse, MessageDetail> {
    let response = value
        .get("response")
        .and_then(Value::as_str)
        .ok_or_else(|| MessageDetail::message("journal.cli.talent.daily.response.malformed", []))?;
    let optional = |key| {
        value
            .get(key)
            .filter(|v| !v.is_null())
            .cloned()
            .map(Box::new)
    };
    Ok((response.to_owned(), optional("usage"), optional("degraded")))
}

fn finished(record: &DailyUnitRecord) -> Result<RuntimeOutcome, MessageDetail> {
    let accepted = record
        .accepted
        .as_ref()
        .ok_or_else(|| MessageDetail::message("journal.cli.talent.daily.accepted.result", []))?;
    let result = accepted
        .generated_result
        .as_ref()
        .ok_or_else(|| MessageDetail::message("journal.cli.talent.daily.accepted.response", []))?;
    let (response, usage, degraded) = retained_response(result)?;
    let output = result
        .get("output")
        .and_then(Value::as_str)
        .unwrap_or(&response)
        .to_owned();
    Ok(RuntimeOutcome::Finished {
        output,
        disposition: if accepted.status == DailyUnitStatus::CommittedNoOutput {
            CommitDisposition::CommittedNoOutput
        } else {
            CommitDisposition::Written
        },
        usage,
        degraded,
        output_changed: None,
    })
}

#[cfg(all(test, unix))]
pub(crate) fn execute(
    request: Map<String, Value>,
    context: &ExecutionContext,
    generate: &dyn solstone_core_generate::GenerateExecutor,
    writer: &mut impl Write,
) -> RuntimeOutcome {
    execute_with_paths(
        request,
        context,
        generate,
        writer,
        None,
        &solstone_core_generate::Cancellation::never(),
    )
}

pub(crate) fn execute_with_paths(
    request: Map<String, Value>,
    context: &ExecutionContext,
    generate: &dyn solstone_core_generate::GenerateExecutor,
    writer: &mut impl Write,
    paths: Option<&crate::prepare::RuntimePaths>,
    cancellation: &solstone_core_generate::Cancellation,
) -> RuntimeOutcome {
    let name = request
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("daily");
    let Some(token) = request
        .get("lock_token")
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty())
    else {
        return RuntimeOutcome::StageFailed(failure(
            name,
            MessageDetail::message("journal.cli.talent.daily.attempt.token", []),
        ));
    };
    let Some(day) = request.get("day").and_then(Value::as_str) else {
        return RuntimeOutcome::StageFailed(failure(
            name,
            MessageDetail::message("journal.cli.talent.daily.attempt.day", []),
        ));
    };
    if day.len() != 8 || solstone_core_time::parse_day(day).is_none() {
        return RuntimeOutcome::StageFailed(failure(
            name,
            MessageDetail::message("journal.cli.talent.daily.attempt.day.invalid", []),
        ));
    }
    let facet = request
        .get("facet")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let identity = DailyUnitIdentity::new(day, name, facet);
    let _execution =
        match solstone_core_journal_io::claim_daily_execution(&context.journal, &identity) {
            Ok(claim) => claim,
            Err(error) => return RuntimeOutcome::StageFailed(failure(name, error.to_string())),
        };
    let record = match with_daily_unit_authority(&context.journal, &identity, |authority| {
        authority.require_token(token)?;
        Ok(authority.record().expect("token requires record").clone())
    }) {
        Ok(record) => record,
        Err(error) => return RuntimeOutcome::StageFailed(failure(name, error.to_string())),
    };
    for (key, expected) in [
        ("evidence_revision", record.evidence_revision.as_str()),
        ("contract_digest", record.contract_digest.as_str()),
    ] {
        if request
            .get(key)
            .is_some_and(|v| v.as_str() != Some(expected))
        {
            return RuntimeOutcome::StageFailed(failure(
                name,
                MessageDetail::message(
                    "journal.cli.talent.daily.attempt.mismatch",
                    [("key", &key)],
                ),
            ));
        }
    }
    let Some(packet) = record.frozen_packet.as_ref() else {
        return RuntimeOutcome::StageFailed(failure(
            name,
            MessageDetail::message("journal.cli.talent.daily.packet.absent", []),
        ));
    };
    if record.packet_digest.as_deref() != Some(crate::daily_prepare::packet_digest(packet).as_str())
    {
        return RuntimeOutcome::StageFailed(failure(
            name,
            MessageDetail::message("journal.cli.talent.daily.packet.digest", []),
        ));
    }
    let (mut prepared, stage) = match crate::daily_prepare::thaw(packet) {
        Ok(value) => value,
        Err(error) => return RuntimeOutcome::StageFailed(failure(name, error)),
    };
    if prepared.name != name {
        return RuntimeOutcome::StageFailed(failure(
            name,
            MessageDetail::message("journal.cli.talent.daily.packet.talent", []),
        ));
    }
    // The owner's logging choice is read when the unit runs, never frozen into
    // its packet, so turning it on reaches daily talents already prepared.
    prepared.log_generate_input = crate::prepare::logs_talent_requests(&context.journal);
    if (name != "daily_schedule" && prepared.config.get("day").and_then(Value::as_str) != Some(day))
        || prepared.config.get("facet").and_then(Value::as_str)
            != request.get("facet").and_then(Value::as_str)
    {
        return RuntimeOutcome::StageFailed(failure(
            name,
            MessageDetail::message("journal.cli.talent.daily.packet.scope", []),
        ));
    }
    prepared
        .config
        .insert("lock_token".to_owned(), json!(token));
    if let Some(use_id) = record.use_id.as_ref() {
        prepared.config.insert("use_id".to_owned(), json!(use_id));
    }
    crate::emit_start(writer, &prepared);
    if record.status.is_terminal_success()
        && record.is_reusable_for(&record.evidence_revision, &record.contract_digest)
    {
        return finished(&record)
            .unwrap_or_else(|error| RuntimeOutcome::StageFailed(failure(name, error)));
    }
    // Refuse a stale receipt-free packet before spending a model call or retry
    // permission. The final check repeats under the source admission guard.
    let ready = with_daily_unit_authority(&context.journal, &identity, |authority| {
        authority.require_token(token)?;
        let record = authority.record().expect("token requires record");
        if crate::daily_location::has_owner_actions(record) {
            return Ok(None);
        }
        let freshness = crate::daily_location::daily_location_freshness(
            &context.journal,
            name,
            day,
            record.frozen_packet.as_ref(),
        );
        match freshness {
            Ok(
                crate::daily_location::DailyLocationFreshness::Reuse
                | crate::daily_location::DailyLocationFreshness::NotApplicable,
            ) => Ok(None),
            Ok(crate::daily_location::DailyLocationFreshness::Stale) => {
                let record = authority.record_mut().as_mut().expect("authority");
                record.frozen_packet = None;
                record.packet_digest = None;
                record.generated_result = None;
                record.action_plan = None;
                authority.checkpoint()?;
                Ok(Some("daily location stale"))
            }
            _ => Ok(Some("daily location unreadable")),
        }
    });
    match ready {
        Ok(None) => {}
        Ok(Some(reason)) => {
            return RuntimeOutcome::Skipped {
                stage: "daily".into(),
                talent: name.into(),
                reason: reason.into(),
            };
        }
        Err(error) => return RuntimeOutcome::StageFailed(failure(name, error.to_string())),
    }
    if let Some(value) = request.get("_work_retry") {
        let permission = (|| -> Result<(), MessageDetail> {
            use solstone_core_system::work_retry::{self, Attempt, Unit};
            let (unit, attempt): (Unit, Attempt) =
                serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
            if work_retry::daily::identity(&unit)? != identity {
                return Err(MessageDetail::message(
                    "journal.cli.talent.daily.retry.scope",
                    [],
                ));
            }
            let evidence = match paths {
                Some(paths) => work_retry::daily::evidence_with_roots(
                    &context.journal,
                    &unit,
                    &paths.talent_root,
                    &paths.apps_root,
                )?,
                None => work_retry::daily::evidence(&context.journal, &unit)?,
            };
            let input = evidence.retry_revision_under(work_retry::daily::INPUT_CONTRACT);
            work_retry::consume_checked(
                &context.journal,
                &unit,
                &attempt,
                &attempt.reason,
                &input,
                work_retry::DECLARED_FIXES,
                &|| {
                    if cancellation.is_cancelled() {
                        Err(solstone_core_cli_copy::render_for(
                            solstone_core_cli_copy::ENGLISH,
                            "journal.cli.think.cancelled",
                            &[],
                        ))
                    } else {
                        Ok(())
                    }
                },
            )
            .map_err(MessageDetail::from)
        })();
        if let Err(error) = permission {
            return RuntimeOutcome::StageFailed(failure(name, error));
        }
    }
    let skip = prepared
        .config
        .get("skip_reason")
        .and_then(Value::as_str)
        .is_some();
    let pre_unavailable = stage.as_ref().and_then(|(spec, state)| {
        spec.unavailable_before_generate
            .and_then(|u| (u.select)(state))
    });
    let generated = if let Some(value) = record.generated_result.as_ref() {
        match retained_response(value) {
            Ok(value) => value,
            Err(error) => return RuntimeOutcome::StageFailed(failure(name, error)),
        }
    } else if skip || pre_unavailable.is_some() {
        (String::new(), None, None)
    } else {
        let talent_type = prepared
            .config
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("generate");
        if talent_type != "generate" && !talent_type.is_empty() {
            return RuntimeOutcome::StageFailed(failure(
                name,
                MessageDetail::message("journal.cli.talent.daily.type", [("kind", &talent_type)]),
            ));
        }
        match crate::generate_response(&mut prepared, generate, writer) {
            Ok((response, usage, degraded)) => (response, usage, degraded),
            Err(_) if cancellation.is_cancelled() => return RuntimeOutcome::Cancelled,
            Err(outcome) => return outcome,
        }
    };
    if cancellation.is_cancelled() {
        return RuntimeOutcome::Cancelled;
    }
    // Model execution holds no publication lock. The check below is repeated
    // while holding the authority through every actual owner write and receipt.
    let first_publication = !crate::daily_location::has_owner_actions(&record);
    let needs_admission = first_publication
        && match crate::daily_location::location_applies(&context.journal, name, day) {
            Ok(applies) => applies,
            Err(_) => {
                return RuntimeOutcome::Skipped {
                    stage: "daily".into(),
                    talent: name.into(),
                    reason: "daily location unreadable".into(),
                };
            }
        };
    let mut admission = if needs_admission {
        match solstone_core_journal_io::hold_daily_location_admission(&context.journal) {
            Ok(lock) => Some(lock),
            Err(_) => {
                return RuntimeOutcome::Skipped {
                    stage: "daily".into(),
                    talent: name.into(),
                    reason: "daily location admission unavailable".into(),
                };
            }
        }
    } else {
        None
    };
    let result = with_daily_unit_authority(&context.journal, &identity, |authority| {
        if cancellation.is_cancelled() {
            return Ok(Ok(RuntimeOutcome::Cancelled));
        }
        authority.require_token(token)?;
        let stored_packet = authority
            .record()
            .and_then(|record| record.frozen_packet.clone());
        let recovering = authority
            .record()
            .is_some_and(crate::daily_location::has_owner_actions);
        let freshness = if recovering {
            Ok(crate::daily_location::DailyLocationFreshness::NotApplicable)
        } else if crate::daily_location::location_applies(&context.journal, name, day)
            .unwrap_or(true)
            && admission.is_none()
        {
            Err("first publication requires location admission".into())
        } else {
            crate::daily_location::publication_location_freshness(
                &context.journal,
                name,
                day,
                stored_packet.as_ref(),
            )
        };
        match freshness {
            Err(_) | Ok(crate::daily_location::DailyLocationFreshness::Unreadable) => {
                return Ok(Ok(RuntimeOutcome::Skipped {
                    stage: "daily".to_owned(),
                    talent: name.to_owned(),
                    reason: "daily location unreadable".to_owned(),
                }));
            }
            Ok(crate::daily_location::DailyLocationFreshness::Stale) => {
                let record = authority.record_mut().as_mut().expect("authority");
                let receipt = record
                    .receipts
                    .iter()
                    .any(|item| item.get("kind").and_then(Value::as_str) == Some("owner_action"));
                if !receipt {
                    record.frozen_packet = None;
                    record.packet_digest = None;
                    record.generated_result = None;
                    record.action_plan = None;
                    authority.checkpoint()?;
                }
                return Ok(Ok(RuntimeOutcome::Skipped {
                    stage: "daily".to_owned(),
                    talent: name.to_owned(),
                    reason: "daily location stale".to_owned(),
                }));
            }
            Ok(
                crate::daily_location::DailyLocationFreshness::Reuse
                | crate::daily_location::DailyLocationFreshness::NotApplicable,
            ) => {}
        }
        let usage = generated.1.clone();
        let degraded = generated.2.clone();
        let outcome = publish(
            authority,
            token,
            &prepared,
            stage.as_ref(),
            context,
            generated,
            skip,
            writer,
            admission.take(),
            cancellation,
            None,
        );
        Ok(match outcome {
            Ok(outcome) => Ok(outcome),
            Err(mut error) => {
                if cancellation.is_cancelled() {
                    return Ok(Ok(RuntimeOutcome::Cancelled));
                }
                let record = authority.record_mut().as_mut().expect("authority");
                // Rejected model output has no actions to recover. Keep valid
                // results for owner preparation/I/O recovery, but allow the
                // normal bounded retry to replace an unusable model response.
                if matches!(error.phase, "parse" | "commit") && record.action_plan.is_none() {
                    record.generated_result = None;
                    error.stage = "daily_output_validation";
                }
                // A facet's merge proposals are rewritten by other days'
                // reviews of that facet, so a proposal
                // that changed after preparation is stale input, not an owner
                // decision (accepted or dismissed proposals never conflict).
                // Reusing the prompt and response can only conflict again, so the
                // next attempt prepares a fresh prompt. A saved plan is cleared
                // only when no owner-action receipts have landed.
                let stale_preparation = matches!(
                    error.owner_conflict_kind(),
                    Some("merge_proposal_preparation" | "merge_proposals_changed")
                );
                let receipt_free = !record
                    .receipts
                    .iter()
                    .any(|r| r.get("kind").and_then(Value::as_str) == Some("owner_action"));
                if error.phase == "conflict" && stale_preparation && receipt_free {
                    record.generated_result = None;
                    record.frozen_packet = None;
                    record.packet_digest = None;
                    record.action_plan = None;
                }

                apply_stage_failure(record, &error);
                authority.checkpoint()?;
                if error.usage.is_none() {
                    error.usage = usage;
                }
                if error.degraded.is_none() {
                    error.degraded = degraded;
                }
                Err(error)
            }
        })
    });
    match result {
        Ok(Ok(outcome)) => {
            if matches!(outcome, RuntimeOutcome::Finished { .. })
                && let Some(value) = request.get("_work_retry")
            {
                let permission: Result<
                    (
                        solstone_core_system::work_retry::Unit,
                        solstone_core_system::work_retry::Attempt,
                    ),
                    _,
                > = serde_json::from_value(value.clone());
                if let Ok((unit, attempt)) = permission
                    && let Err(error) = solstone_core_system::work_retry::finish(
                        &context.journal,
                        &unit,
                        &attempt,
                        None,
                    )
                {
                    return RuntimeOutcome::StageFailed(failure(name, error.to_string()));
                }
            }
            outcome
        }
        Ok(Err(error)) => RuntimeOutcome::StageFailed(error),
        Err(error) => RuntimeOutcome::StageFailed(failure(name, error.to_string())),
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn publish(
    authority: &mut DailyUnitAuthority,
    token: &str,
    prepared: &PreparedTalent,
    stage: Option<&(&'static StageSpec, PrePostState)>,
    context: &ExecutionContext,
    generated: crate::GeneratedTalentResponse,
    skip: bool,
    writer: &mut (impl Write + ?Sized),
    mut admission: Option<solstone_core_journal_io::FileLock>,
    cancellation: &solstone_core_generate::Cancellation,
    recover: Option<&dyn Fn() -> Result<(), String>>,
) -> Result<RuntimeOutcome, StageError> {
    if cancellation.is_cancelled() {
        return Ok(RuntimeOutcome::Cancelled);
    }
    let name = &prepared.name;
    let record = authority.record().expect("checked publication authority");
    if record.status.is_terminal_success()
        && record.is_reusable_for(&record.evidence_revision, &record.contract_digest)
    {
        return finished(record).map_err(|e| failure(name, e));
    }
    let mut prepared = prepared.clone();
    let retained_budget = record
        .generated_result
        .as_ref()
        .and_then(|v| v.get("input_budget"))
        .cloned();
    if record.generated_result.is_some() {
        prepared.config.remove(crate::INPUT_BUDGET_KEY);
        if let Some(budget) = retained_budget {
            prepared
                .config
                .insert(crate::INPUT_BUDGET_KEY.into(), budget);
        }
    }
    let prepared = &prepared;
    let (response, usage, degraded) = if let Some(value) = record.generated_result.as_ref() {
        retained_response(value).map_err(|e| failure(name, e))?
    } else {
        let value = json!({"response":generated.0,"usage":generated.1,"degraded":generated.2,"input_budget":prepared.config.get(crate::INPUT_BUDGET_KEY)});
        authority
            .record_mut()
            .as_mut()
            .expect("authority")
            .generated_result = Some(value);
        authority
            .checkpoint()
            .map_err(|e| failure(name, e.to_string()))?;
        generated
    };
    let publication: PreparedDailyPublication =
        if let Some(plan) = authority.record().and_then(|r| r.action_plan.as_ref()) {
            serde_json::from_value(plan.clone()).map_err(|e| failure(name, e.to_string()))?
        } else {
            let publication = if skip {
                crate::writers::prepare_daily_publication(CommitPlan::NoOutput, prepared, context)?
            } else if let Some((spec, state)) = stage {
                if let Some((ubg, reason)) = spec
                    .unavailable_before_generate
                    .and_then(|ubg| (ubg.select)(state).map(|r| (ubg, r)))
                {
                    let plan = (ubg.commit)(reason, prepared, state)?;
                    crate::writers::prepare_daily_publication(plan, prepared, context)?
                } else if let Some(commit) = spec.commit {
                    let parsed = (commit.parse)(&response, prepared, state)?;
                    let plan = (commit.commit)(parsed, prepared, state)?;
                    crate::writers::prepare_daily_publication(plan, prepared, context)?
                } else {
                    crate::writers::prepare_daily_output(prepared, &response, context)?
                }
            } else {
                crate::writers::prepare_daily_output(prepared, &response, context)?
            };
            authority
                .record_mut()
                .as_mut()
                .expect("authority")
                .action_plan =
                Some(serde_json::to_value(&publication).map_err(|e| failure(name, e.to_string()))?);
            authority
                .checkpoint()
                .map_err(|e| failure(name, e.to_string()))?;
            publication
        };
    let mut changed_paths = Vec::new();
    let configured_output = !skip && stage.is_none_or(|(spec, _)| spec.commit.is_none());
    let display = (configured_output && !crate::partial_input::is_json(prepared)).then(|| {
        crate::partial_input::markdown_document(
            &response,
            crate::partial_input::marker(prepared).as_ref(),
        )
    });
    let publication_result = crate::writers::publish_daily_publication_cancellable(
        authority,
        token,
        &publication,
        context,
        &mut changed_paths,
        admission.take(),
        cancellation,
        display.as_ref(),
        recover,
    );
    // This branch is the configured writer, as in preparation above. Derive
    // ownership from the stage contract rather than adding it to retained plans.
    let output_changed = if configured_output {
        // Confirming a previous save must also close the crash window
        // between its atomic rename and its search hint. The retained
        // configured plan is a single output and the enqueue deduplicates.
        if recover.is_some()
            && publication_result.is_ok()
            && changed_paths.is_empty()
            && let [crate::writers::PreparedDailyAction::Output { path, .. }] =
                publication.actions.as_slice()
        {
            changed_paths.push(path.clone());
        }
        for rel in &changed_paths {
            let full = context.journal.join(rel);
            let attempt = solstone_core_indexer_store::attempt_saved_publication(
                &context.journal,
                &full,
                |j, p| {
                    solstone_core_indexer_store::todo::enqueue_path(j, p).map_err(|e| e.to_string())
                },
            );
            if recover.is_some()
                && attempt.outcome == solstone_core_indexer_store::SavedPublicationOutcome::Failed
            {
                return Err(failure(name, attempt.cause.unwrap_or_default()));
            }
            crate::emit_index_enqueue(writer, &attempt);
        }
        Some(!changed_paths.is_empty())
    } else {
        None
    };
    if cancellation.is_cancelled() {
        return Ok(RuntimeOutcome::Cancelled);
    }
    let disposition = publication_result?;
    let output = if let Some((spec, state)) = stage {
        if let Some(override_output) = spec.output_override {
            override_output(&response, prepared, state)?
        } else {
            response.clone()
        }
    } else {
        response.clone()
    };
    if cancellation.is_cancelled() {
        return Ok(RuntimeOutcome::Cancelled);
    }
    if let Some(check) = recover {
        check().map_err(|e| failure(name, e))?;
    }
    let record = authority.record_mut().as_mut().expect("authority");
    if recover.is_some() {
        record.lock_token = None;
        record.use_id = None;
        record.owner_conflict_kind = None;
    }
    let status = if publication.no_output {
        DailyUnitStatus::CommittedNoOutput
    } else {
        DailyUnitStatus::Committed
    };
    let mut receipts = record.receipts.clone();
    receipts.extend(crate::writers::required_artifact_receipts(&publication));
    let output = crate::partial_input::output(&output, prepared);
    let degraded = crate::partial_input::degraded(prepared, degraded);
    let retained = json!({"response":response,"usage":usage,"degraded":degraded,"output":output,"input_budget":prepared.config.get(crate::INPUT_BUDGET_KEY)});
    record.generated_result = Some(retained.clone());
    record.status = status;
    record.reason_code = None;
    record.error_detail = None;
    record.error_copy = None;
    record.updated_at_ms = jiff::Timestamp::now().as_millisecond();
    record.accepted = Some(AcceptedDailyResult {
        evidence_revision: record.evidence_revision.clone(),
        contract_digest: record.contract_digest.clone(),
        status,
        packet_digest: record.packet_digest.clone(),
        generated_result: Some(retained),
        receipts,
        committed_at_ms: record.updated_at_ms,
    });
    authority
        .checkpoint()
        .map_err(|e| failure(name, e.to_string()))?;
    Ok(RuntimeOutcome::Finished {
        output,
        disposition,
        usage,
        degraded,
        output_changed,
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use solstone_core_journal_io::{load_daily_unit_record, save_daily_unit_record};
    use std::fs;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;
    #[cfg(all(test, feature = "full-tests"))]
    use std::time::{Duration, Instant};

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn saved_daily_output_is_indexed_before_later_publication_or_override_error() {
        fn fail_override(
            _: &str,
            prepared: &PreparedTalent,
            _: &PrePostState,
        ) -> Result<String, StageError> {
            Err(StageError::new(
                "output_override",
                "test",
                &prepared.name,
                "later override failed",
            ))
        }
        static FAILING_OVERRIDE: StageSpec = StageSpec {
            stage: crate::contract::StageId::Documents,
            gate: None,
            build: None,
            prompt_override: None,
            commit: None,
            unavailable_commit: None,
            unavailable_before_generate: None,
            writes_as_intent: None,
            output_override: Some(fail_override),
        };
        for mode in ["later_action", "override", "override_index_error"] {
            let root = tempfile::tempdir().unwrap();
            let context = ExecutionContext {
                journal: root.path().to_path_buf(),
            };
            let relative = "chronicle/20260101/talents/plain.md";
            let path = context.journal.join(relative);
            let identity = DailyUnitIdentity::new("20260101", "plain", None);
            let prepared = PreparedTalent::new(
                "plain".into(),
                json!({"day":"20260101", "output_path":path})
                    .as_object()
                    .unwrap()
                    .clone(),
            );
            let mut actions = vec![json!({"owner":"output", "path":relative,
                "facet_identity":null, "before":null, "after":b"saved daily searchable text".to_vec()})];
            if mode == "later_action" {
                let blocked = "chronicle/20260101/talents/blocked.md";
                fs::create_dir_all(context.journal.join(blocked)).unwrap();
                actions.push(json!({"owner":"output", "path":blocked,
                    "facet_identity":null, "before":null, "after":b"blocked output".to_vec()}));
            }
            if mode == "override_index_error" {
                fs::write(context.journal.join("indexer"), b"not a directory").unwrap();
            }
            let stage = (mode != "later_action").then_some((&FAILING_OVERRIDE, PrePostState::None));
            let mut events = Vec::new();
            let lease = (mode != "override_index_error").then(|| {
                solstone_core_journal_io::hold_lock(
                    solstone_core_indexer_store::db::db_path(&context.journal),
                    Default::default(),
                )
                .unwrap()
            });
            with_daily_unit_authority(&context.journal, &identity, |authority| {
                let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
                record.lock_token = Some("attempt".into());
                record.generated_result =
                    Some(json!({"response":"retained response", "usage":null, "degraded":null}));
                // The pre-existing retained plan shape carries no derived-index ownership flag.
                record.action_plan = Some(json!({"actions":actions, "no_output":false}));
                *authority.record_mut() = Some(record);
                authority.checkpoint()?;
                let result = publish(
                    authority,
                    "attempt",
                    &prepared,
                    stage.as_ref(),
                    &context,
                    ("unused generated response".into(), None, None),
                    false,
                    &mut events,
                    None,
                    &solstone_core_generate::Cancellation::never(),
                    None,
                );
                let error = result.unwrap_err();
                if mode != "later_action" {
                    assert_eq!(error.phase, "output_override");
                    assert_eq!(error.detail, "later override failed");
                } else {
                    assert_eq!(error.phase, "publication");
                }
                Ok(())
            })
            .unwrap();
            drop(lease);
            assert_eq!(
                fs::read_to_string(&path).unwrap(),
                "saved daily searchable text"
            );
            let attempts: Vec<Value> = String::from_utf8(events)
                .unwrap()
                .lines()
                .map(|line| serde_json::from_str(line).unwrap())
                .collect();
            assert_eq!(attempts.len(), 1, "{mode}: {attempts:?}");
            assert_eq!(attempts[0]["event"], "index.enqueue");
            assert_eq!(attempts[0]["path"], "20260101/talents/plain.md");
            if mode == "override_index_error" {
                assert_eq!(attempts[0]["outcome"], "failed");
                assert!(
                    attempts[0]["cause"]
                        .as_str()
                        .is_some_and(|cause| !cause.is_empty())
                );
            } else {
                assert_eq!(attempts[0]["outcome"], "queued");
                assert_eq!(
                    solstone_core_indexer_store::todo::inspect(&context.journal)
                        .unwrap()
                        .keys,
                    ["20260101/talents/plain.md"]
                );
                solstone_core_indexer_store::todo::drain(&context.journal, Default::default())
                    .unwrap();
                let results = solstone_core_indexer_query::search(
                    &context.journal,
                    solstone_core_indexer_query::OwnerBoundary,
                    &solstone_core_indexer_query::SearchRequest::new(
                        "saved daily searchable",
                        Default::default(),
                    ),
                    jiff::civil::date(2026, 1, 1),
                )
                .unwrap();
                assert_eq!(results.results.len(), 1);
                assert!(
                    results.results[0]
                        .text
                        .contains("saved daily searchable text")
                );
                let check =
                    solstone_core_indexer_store::scan::scan_journal(&context.journal, false)
                        .unwrap();
                assert_eq!((check.indexed, check.removed), (0, 0));
            }
        }
    }

    fn fixture(
        root: &Path,
        retained: bool,
    ) -> (ExecutionContext, DailyUnitIdentity, Map<String, Value>) {
        let context = ExecutionContext {
            journal: root.join("journal"),
        };
        fs::create_dir_all(&context.journal).unwrap();
        let identity = DailyUnitIdentity::new("20260101", "morning_briefing", None);
        // The serialized admission boundary is the subject: execution must not
        // require any talent files, index, or source inputs to rebuild this.
        let packet = json!({
            "version":1,
            "prepared":{"name":"morning_briefing","config":{
                "day":"20260101", "type":"generate", "max_output_tokens":1024, "prompt":"frozen source evidence",
                "model":"test-model", "provider":"test",
                "hook":{"pre":"morning_briefing"},
                "output_path":context.journal.join("chronicle/20260101/talents/morning_briefing.md"),
                "_daily_artifact_before":{"chronicle/20260101/talents/morning_briefing.md":null},
            }},
            "hook":"morning_briefing",
            "state":{"MorningBriefing":{"values":{},"activities":[],"initial_gaps":[],"counts":{},"generated":"","model":""}},
        });
        let mut record = DailyUnitRecord::new(identity.clone(), "E", "contract");
        record.lock_token = Some("attempt-1".to_owned());
        record.use_id = Some("attempt-1".to_owned());
        record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
        record.frozen_packet = Some(packet);
        if retained {
            record.generated_result = Some(
                json!({"response":"retained evidence result","usage":{"input_tokens":12},"degraded":null}),
            );
        }
        save_daily_unit_record(&context.journal, &record).unwrap();
        (context, identity, json!({"name":"morning_briefing","day":"20260101","lock_token":"attempt-1","evidence_revision":"E","contract_digest":"contract"}).as_object().unwrap().clone())
    }

    const BRIEFING: &str = "chronicle/20260101/talents/morning_briefing.json";

    fn briefing_reply(model: &str) -> String {
        json!({
            "metadata": {"generated":"2026-01-02T03:00:00","model":model,"sources":{"segments":0},"gaps":[],"coverage_preamble":"All there."},
            "yesterday": ["Searchable blueberry breakfast"],
            "needs_attention": [],
        })
        .to_string()
    }

    /// A day's briefing that has its reply and isn't published yet. Its request
    /// was prepared for `model` and called it `asked`.
    fn replied_briefing(
        root: &Path,
        asked: &str,
        model: &str,
        reply: &str,
    ) -> (ExecutionContext, DailyUnitIdentity, Map<String, Value>) {
        let (context, identity, request) = fixture(root, true);
        let mut record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        let packet = record.frozen_packet.as_mut().unwrap();
        let config = &mut packet["prepared"]["config"];
        config["output"] = json!("json");
        config["output_path"] = json!(context.journal.join(BRIEFING));
        config["_daily_artifact_before"] = json!({(BRIEFING):null});
        config["model"] = json!(model);
        let metadata = json!({"generated":"2026-01-02T03:00:00","model":asked,"sources":{"segments":0},"gaps":[],"coverage_preamble":"All there."});
        config["briefing_metadata"] = json!(format!("{metadata:#}"));
        record.packet_digest = Some(crate::daily_prepare::packet_digest(packet));
        record.generated_result.as_mut().unwrap()["response"] = json!(reply);
        save_daily_unit_record(&context.journal, &record).unwrap();
        (context, identity, request)
    }

    #[test]
    fn a_new_briefing_stamps_metadata_in_code_and_reads_back_through_home() {
        use solstone_core_generate::{ClientError, ContentPart, GenerateRequest, GenerateResponse};
        let root = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(root.path(), false);
        solstone_core_facets::create_facet(&context.journal, "work", "Work", "", "", "", None)
            .unwrap();
        fs::create_dir_all(context.journal.join("facets/work/activities")).unwrap();
        fs::write(
            context.journal.join("facets/work/activities/20260101.jsonl"),
            format!(
                "{}\n{}\n",
                json!({"id":"a1","title":"Design chat","segments":["090000_600"],"story":{"body":"You met with Alice to review designs."}}),
                json!({"id":"a2","title":"Quick note","segments":["110000_300"]}),
            ),
        )
        .unwrap();
        let src_talent =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone/talent");
        let talent_root = root.path().join("talent");
        let apps_root = root.path().join("apps");
        let templates_dir = root.path().join("templates");
        for dir in [&talent_root, &apps_root, &templates_dir] {
            fs::create_dir_all(dir).unwrap();
        }
        for file in ["morning_briefing.md", "morning_briefing.schema.json"] {
            fs::copy(src_talent.join(file), talent_root.join(file)).unwrap();
        }
        fs::create_dir_all(context.journal.join("config")).unwrap();
        fs::write(
            context.journal.join("config/journal.json"),
            r#"{"identity":{"timezone":"UTC"},"providers":{"active":{"provider":"local","model":"prepared-model"}}}"#,
        )
        .unwrap();
        let prepared = crate::prepare::prepare(
            json!({"name":"morning_briefing","day":"20260101"})
                .as_object()
                .unwrap()
                .clone(),
            &crate::prepare::RuntimePaths {
                talent_root,
                apps_root,
                templates_dir,
            },
            &context,
            crate::prepare::PrepareMode::Execute,
        )
        .unwrap();
        let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
        let mut record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
        record.frozen_packet = Some(packet);
        save_daily_unit_record(&context.journal, &record).unwrap();

        let generate = |asked: &GenerateRequest| -> Result<GenerateResponse, ClientError> {
            let text = asked
                .contents
                .iter()
                .filter_map(|part| match part {
                    ContentPart::Text { text } => Some(text.as_str()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert!(text.contains("Thursday, January 1, 2026"), "{text}");
            assert!(
                text.contains("You met with Alice to review designs."),
                "{text}"
            );
            assert!(!text.contains("needs_attention"), "{text}");
            assert!(!text.contains("coverage_preamble"), "{text}");
            let reply = json!({"yesterday": ["You met with Alice to review designs."]});
            let response =
                crate::test_support::generated_response_value(&reply.to_string(), Value::Null);
            Ok(solstone_core_generate::decode_one_shot_response(&response.to_string()).unwrap())
        };
        let RuntimeOutcome::Finished { output, .. } =
            execute(request, &context, &generate, &mut Vec::new())
        else {
            panic!("the daily summary was not published")
        };
        let saved = fs::read_to_string(context.journal.join(BRIEFING)).unwrap();
        assert_eq!(saved, output);
        let saved: Value = serde_json::from_str(&saved).unwrap();
        assert_eq!(saved["metadata"]["model"], "prepared-model");
        assert!(saved["metadata"]["generated"].as_str().is_some());
        assert_eq!(
            saved["yesterday"],
            json!(["You met with Alice to review designs."])
        );
        assert!(saved.get("needs_attention").is_none());

        // End-to-end read-back through Home + "how this was written" counts.
        let home = solstone_core_home::HomeContext::with_zone(
            &context.journal,
            "2026-01-02T09:00:00Z".parse().unwrap(),
            jiff::tz::TimeZone::UTC,
        );
        let loaded = solstone_core_home::readers::load_briefing(&home, "20260102")
            .expect("Home loads new schema daily summary");
        assert_eq!(loaded["yesterday"], saved["yesterday"]);
        let payload = solstone_core_home::pulse::briefing_payload(&home);
        assert_eq!(payload["exists"], json!(true));
        assert_eq!(
            payload["sections"]["yesterday"],
            json!("- You met with Alice to review designs.")
        );
        assert!(payload["sections"].get("needs_attention").is_none());
        let read = solstone_core_home::account_run::run_read(
            &context.journal,
            "morning_briefing",
            "20260101",
            "attempt-1",
        )
        .expect("how-this-was-written counts available");
        assert_eq!(read["activities"], json!(2));
        assert_eq!(read["stories"], json!(1));
        assert_eq!(read["incomplete"], json!(false));
    }

    #[test]
    fn a_resumed_briefing_names_the_model_it_was_prepared_for() {
        let long = "m".repeat(300);
        for (model, clipped, saved) in [
            ("test-model", false, "test-model"),
            ("test-model", true, "test-model"),
            (&long, false, &long[..120]),
        ] {
            let root = tempfile::tempdir().unwrap();
            let reply = briefing_reply("solstone");
            let (context, identity, request) =
                replied_briefing(root.path(), "solstone", model, &reply);
            // The settings moved on while the briefing waited.
            fs::create_dir_all(context.journal.join("config")).unwrap();
            fs::write(
                context.journal.join("config/journal.json"),
                r#"{"providers":{"active":{"provider":"test","model":"newer-model"}}}"#,
            )
            .unwrap();
            let mut expected: Value = serde_json::from_str(&briefing_reply(saved)).unwrap();
            if clipped {
                let mut record = load_daily_unit_record(&context.journal, &identity)
                    .unwrap()
                    .unwrap();
                record.generated_result.as_mut().unwrap()["input_budget"] =
                    json!({"clipped":true,"dropped_entries":2,"dropped_chars":30});
                save_daily_unit_record(&context.journal, &record).unwrap();
                expected["partial_input"] = json!({"dropped_entries":2,"dropped_chars":30});
            }
            let absent_generate = OneShotClient::at_path(root.path().join("not-installed"));
            let RuntimeOutcome::Finished { output, .. } =
                execute(request, &context, &absent_generate, &mut Vec::new())
            else {
                panic!("the briefing was not published")
            };
            assert_eq!(output, expected.to_string());
            assert_eq!(
                fs::read_to_string(context.journal.join(BRIEFING)).unwrap(),
                output
            );
            let record = load_daily_unit_record(&context.journal, &identity)
                .unwrap()
                .unwrap();
            let retained = record.generated_result.unwrap();
            assert_eq!(retained["output"], output);
            assert_eq!(retained["response"], reply);
        }
    }

    #[test]
    fn interrupted_output_requires_a_matching_after_image_and_a_complete_checkpoint() {
        check_interrupted_briefing(
            "solstone",
            &briefing_reply("solstone"),
            &briefing_reply("test-model"),
        );
        // A request frozen before every briefing asked for the same name. Its
        // reply is saved as it came, spacing and wrong name included.
        let older = briefing_reply("another-model").replace(":", ": ");
        check_interrupted_briefing("test-model", &older, &older);
    }

    fn check_interrupted_briefing(asked: &str, reply: &str, saved: &str) {
        use crate::daily_recovery::finish_interrupted;
        use crate::writers::daily;
        use solstone_core_journal_io as io;
        use solstone_core_system::daily_coverage::{CoverageState, UnitCoverage};
        let relative = BRIEFING;
        let published = tempfile::tempdir().unwrap();
        let (context, _, request) = replied_briefing(published.path(), asked, "test-model", reply);
        let absent_generate = OneShotClient::at_path(published.path().join("not-installed"));
        let outcome = execute(request, &context, &absent_generate, &mut Vec::new());
        assert!(
            matches!(outcome, RuntimeOutcome::Finished { .. }),
            "{outcome:?}"
        );
        let after = fs::read(context.journal.join(relative)).unwrap();
        assert_eq!(std::str::from_utf8(&after).unwrap(), saved);

        let root = tempfile::tempdir().unwrap();
        let (context, id, _) = replied_briefing(root.path(), asked, "test-model", reply);
        let journal = &context.journal;
        let target = journal.join(relative);
        let mut record = io::observe_daily_unit_record(journal, &id)
            .unwrap()
            .unwrap();
        let action = daily::bind_output_action(journal, &target, after.clone(), true).unwrap();
        record.receipts.push(json!({"kind":"owner_action","action_id":daily::action_key(0,&action).unwrap(),"token":"attempt-1","state":"started"}));
        record.action_plan = Some(json!({"actions":[action],"no_output":false}));
        io::save_daily_unit_record(journal, &record).unwrap();
        let unit = UnitCoverage {
            identity: id.clone(),
            evidence_revision: "E".into(),
            contract_digest: "contract".into(),
            state: CoverageState::Outstanding,
            reason_code: None,
            earlier_version: None,
            owed_by: Some("unconfirmed_write".into()),
        };
        assert!(!finish_interrupted(journal, &unit, &|| Ok(())));
        assert!(!target.exists());
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(&target, b"my edit").unwrap();
        assert!(!finish_interrupted(journal, &unit, &|| Ok(())));
        assert_eq!(fs::read(&target).unwrap(), b"my edit");
        fs::write(&target, &after).unwrap();
        let file = io::daily_unit_record_path(journal, &id);
        let original = fs::read(&file).unwrap();
        let mut raw: Value = serde_json::from_slice(&original).unwrap();
        raw["future_field"] = json!("preserve");
        fs::write(&file, raw.to_string()).unwrap();
        assert!(!finish_interrupted(journal, &unit, &|| Ok(())));
        assert_eq!(fs::read_to_string(&file).unwrap(), raw.to_string());
        fs::write(&file, &original).unwrap();
        assert!(
            solstone_core_indexer_store::todo::inspect(journal)
                .unwrap()
                .keys
                .is_empty()
        );
        assert!(finish_interrupted(journal, &unit, &|| Ok(())));
        assert_eq!(
            solstone_core_indexer_store::todo::inspect(journal)
                .unwrap()
                .keys,
            ["20260101/talents/morning_briefing.json"]
        );
        #[cfg(feature = "full-tests")]
        {
            solstone_core_indexer_store::todo::drain(journal, Default::default()).unwrap();
            let hits = solstone_core_indexer_query::search(
                journal,
                solstone_core_indexer_query::OwnerBoundary,
                &solstone_core_indexer_query::SearchRequest::new("blueberry", Default::default()),
                jiff::civil::date(2026, 1, 1),
            )
            .unwrap();
            assert!(hits.results.iter().any(|r| r.text.contains("blueberry")));
        }
        let recovered = io::observe_daily_unit_record(journal, &id)
            .unwrap()
            .unwrap();
        assert!(recovered.is_reusable_for("E", "contract"));
        assert_eq!(fs::read(&target).unwrap(), after);
    }

    fn observer_fixture(root: &Path) -> (ExecutionContext, PreparedTalent, DailyUnitIdentity) {
        observer_fixture_noted_by(root, "owner")
    }

    /// The observer fixture with Ada's one note written by `actor`. A daily model
    /// update never overwrites an owner-written note, so a test that needs the
    /// observer's replace to land seeds a model-written note.
    fn observer_fixture_noted_by(
        root: &Path,
        actor: &'static str,
    ) -> (ExecutionContext, PreparedTalent, DailyUnitIdentity) {
        let context = ExecutionContext {
            journal: root.join("journal"),
        };
        solstone_core_facets::create_facet(&context.journal, "work", "Work", "", "", "", None)
            .unwrap();
        solstone_core_facets::attach_or_reactivate_entity(
            &context.journal,
            "work",
            "Person",
            "Ada",
            "Engineer",
        )
        .unwrap();
        solstone_core_facets::save_detected_entity(
            &context.journal,
            "work",
            "20260910",
            "Person",
            "Ada",
            "Discussed preferences",
        )
        .unwrap();
        if actor == "owner" {
            solstone_core_facets::add_observation(
                &context.journal,
                "work",
                "ada",
                "Prefers concise updates",
                Some("20260909"),
                None,
            )
            .unwrap();
        } else {
            solstone_core_facets::apply_observation_change(
                &context.journal,
                "work",
                "ada",
                solstone_core_facets::ObservationChange::Append {
                    content: "Prefers concise updates".to_owned(),
                    source_day: Some("20260909".to_owned()),
                    relation: None,
                    actor,
                },
            )
            .unwrap();
        }
        let sugg_dir = context.journal.join("facets/work/entities");
        std::fs::create_dir_all(&sugg_dir).unwrap();
        std::fs::write(
            sugg_dir.join("20260910_observer_suggestions.json"),
            json!({
                "facet": "work",
                "day": "20260910",
                "entities": [
                    {
                        "entity_id": "ada",
                        "suggestions": [
                            {"content": "Prefers concise updates"}
                        ]
                    }
                ]
            })
            .to_string(),
        )
        .unwrap();
        let prepared = PreparedTalent::new("entities:entity_observer".into(), json!({"day":"20260910", "facet":"work", "type":"generate", "max_output_tokens":1024, "prompt":"$observer_context", "model":"test-model", "provider":"test", "hook":{"pre":"entities:entity_observer", "post":"entities:entity_observer"}}).as_object().unwrap().clone());
        let identity = DailyUnitIdentity::new("20260910", &prepared.name, Some("work".into()));
        (context, prepared, identity)
    }

    fn observer_output(id: u64, quote: &str, content: &str) -> String {
        json!({"entities":[{"entity_id":"ada", "decisions":[{"op":"replace", "target_id":id, "target_quote":quote, "content":content}]}]}).to_string()
    }

    fn observer_request(token: &str) -> Map<String, Value> {
        json!({"name":"entities:entity_observer", "day":"20260910", "facet":"work", "lock_token":token}).as_object().unwrap().clone()
    }

    #[test]
    fn recovery_does_not_duplicate_an_owner_addition_at_the_planned_id() {
        for day in ["20260910", "2026-09-10"] {
            let root = tempfile::tempdir().unwrap();
            let (context, _, _) = observer_fixture(root.path());
            let journal = &context.journal;
            let batch = solstone_core_facets::prepare_observation_batch(
                journal,
                "work",
                "ada",
                &[json!({"op":"add","content":"Weekly notes"})],
                Some("20260910"),
            )
            .unwrap();
            solstone_core_facets::add_observation(
                journal,
                "work",
                "ada",
                "weekly notes!",
                Some(day),
                None,
            )
            .unwrap();
            assert!(
                crate::daily_recovery::merge_batch(journal, &batch, "20260910", true).is_none()
            );
        }
    }

    #[test]
    fn recovery_trusts_committed_batches_built_under_older_operation_rules() {
        use crate::daily_recovery::finish_interrupted;
        use crate::writers::{PreparedDailyAction as Action, daily};
        use solstone_core_entity::{HistoryEntry, parse_observation_content};
        use solstone_core_facets::ObservationChange;
        use solstone_core_journal_io as io;
        use solstone_core_system::daily_coverage::{CoverageState, UnitCoverage};
        for scenario in ["recover", "tampered_committed", "diverged_started"] {
            let root = tempfile::tempdir().unwrap();
            let (context, prepared, id) = observer_fixture_noted_by(root.path(), "model");
            let journal = &context.journal;
            let append = |entity: &str, content: &str, day: &str| {
                solstone_core_facets::apply_observation_change(
                    journal,
                    "work",
                    entity,
                    ObservationChange::Append {
                        content: content.to_owned(),
                        source_day: Some(day.to_owned()),
                        relation: None,
                        actor: "model",
                    },
                )
                .unwrap();
            };
            // A note from a later day than the unit's, which current rules
            // never replace in place.
            append("ada", "Ships on Fridays", "20260912");
            solstone_core_facets::attach_or_reactivate_entity(
                journal, "work", "Person", "Bob", "Designer",
            )
            .unwrap();
            fs::write(
                journal.join("facets/work/entities/20260910_observer_suggestions.json"),
                json!({"facet":"work","day":"20260910","entities":[
                    {"entity_id":"ada","suggestions":[{"content":"Ships on Thursdays"}]},
                    {"entity_id":"bob","suggestions":[{"content":"Likes sketches"}]},
                ]})
                .to_string(),
            )
            .unwrap();
            let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
            let replace = json!({"op":"replace","target_id":2,"target_quote":"Ships on Fridays","content":"Ships on Thursdays"});
            let add = json!({"op":"add","content":"Likes sketches"});
            let response = json!({"entities":[
                {"entity_id":"ada","decisions":[replace]},
                {"entity_id":"bob","decisions":[add]},
            ]})
            .to_string();
            // Rebuild the replacement the way the journal applied it before
            // a replacement from an earlier day became an addition.
            let mut ada = solstone_core_facets::prepare_observation_batch(
                journal,
                "work",
                "ada",
                &[replace],
                Some("20260910"),
            )
            .unwrap();
            assert_eq!((ada.counts.add, ada.counts.replace), (1, 0));
            let mut rows = parse_observation_content(ada.before.as_deref().unwrap())
                .unwrap()
                .full_rows;
            let row = &mut rows[1];
            row.history.push(HistoryEntry {
                content: row.content.clone(),
                observed_at: row.observed_at,
                source_day: row.source_day.clone(),
                relation: row.relation.clone(),
                by: row.by.clone(),
            });
            row.content = "Ships on Thursdays".into();
            row.source_day = Some("20260910".into());
            row.observed_at += 1;
            row.raw_json = None;
            ada.after = solstone_core_entity::serialize_observation_rows(&rows);
            ada.counts = Default::default();
            (ada.counts.replace, ada.counts.update) = (1, 1);
            let mut bob = solstone_core_facets::prepare_observation_batch(
                journal,
                "work",
                "bob",
                &[add],
                Some("20260910"),
            )
            .unwrap();
            assert!(bob.before.is_none());
            if scenario == "diverged_started" {
                // The batch still to be written must match today's rules.
                bob.after = bob.after.replace("Likes sketches", "Likes paintings");
            }
            // The first batch landed. The second started, then a later note
            // from another day took the ID it planned.
            solstone_core_facets::publish_observation_batch(journal, &ada, true, || Ok(()))
                .unwrap();
            append("bob", "Prefers mornings", "20260915");
            let ada_path = journal.join("facets/work/entities/ada/observations.jsonl");
            let bob_path = journal.join("facets/work/entities/bob/observations.jsonl");
            let planned = parse_observation_content(&bob.after).unwrap().full_rows;
            let mut occupant = parse_observation_content(&fs::read_to_string(&bob_path).unwrap())
                .unwrap()
                .full_rows;
            occupant[0].observed_at = planned[0].observed_at + 1_000;
            occupant[0].raw_json = None;
            fs::write(
                &bob_path,
                solstone_core_entity::serialize_observation_rows(&occupant),
            )
            .unwrap();
            let ada_bytes = fs::read(&ada_path).unwrap();
            let bob_text = fs::read_to_string(&bob_path).unwrap();
            let output = journal.join("facets/work/entities/20260910_observer_outcome.json");
            let outcome = format!(
                "{}\n",
                json!({"add":1,"refused":0,"relation_unresolved":0,"replace":1,"skip":0,"unselected":0,"served_ids":["ada","bob"],"error":null,"ts":10})
            );
            let actions = vec![
                Action::Observation { batch: ada.clone() },
                Action::Observation { batch: bob },
                daily::bind_output_action(journal, &output, outcome.as_bytes().to_vec(), true)
                    .unwrap(),
            ];
            let mut record = DailyUnitRecord::new(id.clone(), "E", "C");
            record.generated_result = Some(json!({"response":response}));
            record.lock_token = Some("old".into());
            record.use_id = Some("old".into());
            record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
            record.frozen_packet = Some(packet);
            for (i, state) in ["committed", "started"].into_iter().enumerate() {
                record.receipts.push(json!({"kind":"owner_action","action_id":daily::action_key(i,&actions[i]).unwrap(),"token":"old","state":state}));
            }
            record.action_plan = Some(json!({"actions":actions,"no_output":false}));
            if scenario == "tampered_committed" {
                // A committed receipt proves only the batch it hashed.
                record.action_plan.as_mut().unwrap()["actions"][0]["batch"]["counts"]["add"] =
                    json!(1);
            }
            io::save_daily_unit_record(journal, &record).unwrap();
            let unit = UnitCoverage {
                identity: id.clone(),
                evidence_revision: "E".into(),
                contract_digest: "C".into(),
                state: CoverageState::Outstanding,
                reason_code: None,
                earlier_version: None,
                owed_by: Some("unconfirmed_write".into()),
            };
            if scenario != "recover" {
                assert!(!finish_interrupted(journal, &unit, &|| Ok(())));
                assert_eq!(
                    io::observe_daily_unit_record(journal, &id).unwrap(),
                    Some(record)
                );
                assert_eq!(fs::read_to_string(&bob_path).unwrap(), bob_text);
                assert!(!output.exists());
                continue;
            }
            assert!(finish_interrupted(journal, &unit, &|| Ok(())));
            assert_eq!(fs::read(&ada_path).unwrap(), ada_bytes);
            let before = parse_observation_content(&bob_text).unwrap().full_rows;
            let after = parse_observation_content(&fs::read_to_string(&bob_path).unwrap())
                .unwrap()
                .full_rows;
            assert_eq!(after.len(), 2);
            assert_eq!(after[0], before[0]);
            assert_eq!(
                (after[1].id, after[1].content.as_str()),
                (2, "Likes sketches")
            );
            assert_eq!(after[1].source_day.as_deref(), Some("20260910"));
            assert_eq!(fs::read(&output).unwrap(), outcome.as_bytes());
            let saved = io::observe_daily_unit_record(journal, &id)
                .unwrap()
                .unwrap();
            assert!(saved.is_reusable_for("E", "C"));
            let settled = fs::read(&bob_path).unwrap();
            assert!(!finish_interrupted(journal, &unit, &|| Ok(())));
            assert_eq!(fs::read(&bob_path).unwrap(), settled);
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn recovery_preserves_later_owner_rows_and_stops_on_conflict() {
        use crate::daily_recovery::finish_interrupted;
        use crate::writers::{PreparedDailyAction as Action, daily};
        use solstone_core_journal_io as io;
        use solstone_core_system::daily_coverage::{CoverageState, UnitCoverage};
        for scenario in [
            "sibling",
            "duplicate",
            "edit",
            "deleted",
            "already",
            "bad_token",
            "no_op",
            "lost_acceptance",
            "mismatch",
            "invalid",
            "bad_outcome",
            "output_unavailable",
            "hidden",
            "import",
        ] {
            let root = tempfile::tempdir().unwrap();
            let (context, prepared, id) = observer_fixture_noted_by(
                root.path(),
                if scenario == "import" {
                    "import"
                } else {
                    "model"
                },
            );
            let journal = &context.journal;
            let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
            let response = if scenario == "no_op" {
                json!({"entities":[{"entity_id":"ada","decisions":[]}]}).to_string()
            } else {
                observer_output(1, "Prefers concise updates", "Prefers concise weekly notes")
            };
            let ops = if scenario == "no_op" {
                vec![]
            } else {
                vec![
                    json!({"op":"replace","target_id":1,"target_quote":"Prefers concise updates","content":"Prefers concise weekly notes"}),
                ]
            };
            let batch = solstone_core_facets::prepare_observation_batch(
                journal,
                "work",
                "ada",
                &ops,
                Some("20260910"),
            )
            .unwrap();
            let path = journal.join("facets/work/entities/ada/observations.jsonl");
            let output = journal.join("facets/work/entities/20260910_observer_outcome.json");
            let mut record = DailyUnitRecord::new(id.clone(), "E", "C");
            record.generated_result = Some(json!({"response":response}));
            record.lock_token = Some("old".into());
            record.use_id = Some("old".into());
            record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
            record.frozen_packet = Some(packet);
            let outcome = format!(
                "{}\n",
                json!({"add":0,"refused":0,"relation_unresolved":0,"replace":usize::from(scenario!="no_op"),"skip":0,"unselected":0,"served_ids":["ada"],"error":null,"ts":10})
            );
            let actions = vec![
                Action::Observation {
                    batch: batch.clone(),
                },
                daily::bind_output_action(journal, &output, outcome.as_bytes().to_vec(), true)
                    .unwrap(),
            ];
            record.receipts.push(json!({"kind":"owner_action","action_id":daily::action_key(0,&actions[0]).unwrap(),"token":if scenario=="bad_token" {"other"} else {"old"},"state":"started"}));
            record.action_plan = Some(json!({"actions":actions,"no_output":false}));
            if scenario == "mismatch" {
                record.generated_result.as_mut().unwrap()["response"] = json!(observer_output(
                    1,
                    "Prefers concise updates",
                    "Prefers concise daily notes"
                ));
            }
            if scenario == "bad_outcome" {
                record.action_plan.as_mut().unwrap()["actions"][1]["after"] = json!(b"{}\n");
            }
            if scenario == "invalid" {
                record.generated_result.as_mut().unwrap()["response"] = json!("{}");
            }
            io::save_daily_unit_record(journal, &record).unwrap();
            let mut unit = UnitCoverage {
                identity: id.clone(),
                evidence_revision: "later".into(),
                contract_digest: "other".into(),
                state: CoverageState::Outstanding,
                reason_code: None,
                earlier_version: None,
                owed_by: Some("unconfirmed_write".into()),
            };
            if scenario == "already" {
                solstone_core_facets::publish_observation_batch(journal, &batch, true, || Ok(()))
                    .unwrap();
            }
            if scenario == "deleted" {
                fs::remove_file(&path).unwrap();
            } else if scenario == "hidden" {
                let old = fs::read_to_string(&path).unwrap();
                let hidden = json!({"id":2,"content":"Prefers concise weekly notes","observed_at":20,"source_day":"2026-09-10","by":"model","retired":{"at":21,"by":"owner"}});
                fs::write(&path, format!("{old}{hidden}\n")).unwrap();
            } else if scenario == "edit" {
                solstone_core_entity::edit_observation_by_owner(
                    journal,
                    "work",
                    "ada",
                    1,
                    "Prefers concise updates but monthly",
                )
                .unwrap()
                .unwrap();
            } else {
                let note = if scenario == "duplicate" {
                    "prefers concise weekly notes!"
                } else {
                    "Later note"
                };
                solstone_core_facets::add_observation(
                    journal,
                    "work",
                    "ada",
                    note,
                    Some("20260910"),
                    None,
                )
                .unwrap();
            }
            if scenario == "already" {
                // Simulate a stop after the data rename but before search.
                fs::rename(
                    journal.join("indexer/todo"),
                    journal.join("indexer/previous"),
                )
                .unwrap();
            }
            let original = fs::read(&path).ok();
            if matches!(
                scenario,
                "edit"
                    | "duplicate"
                    | "deleted"
                    | "bad_token"
                    | "mismatch"
                    | "invalid"
                    | "bad_outcome"
                    | "hidden"
                    | "import"
            ) {
                assert!(
                    !finish_interrupted(journal, &unit, &|| Ok(())),
                    "{scenario}"
                );
                assert_eq!(
                    io::observe_daily_unit_record(journal, &id).unwrap(),
                    Some(record)
                );
                assert_eq!(fs::read(&path).ok(), original);
                assert!(!output.exists());
                continue;
            }
            if scenario == "output_unavailable" {
                fs::create_dir(&output).unwrap();
                assert!(!finish_interrupted(journal, &unit, &|| Ok(())));
                let mid = io::observe_daily_unit_record(journal, &id)
                    .unwrap()
                    .unwrap();
                assert!(mid.resuming_publication());
                assert_eq!(mid.receipts.len(), 1);
                assert!(!mid.has_uncommitted_started_receipt());
                fs::remove_dir(&output).unwrap();
            }
            if scenario == "lost_acceptance" {
                assert!(!finish_interrupted(
                    journal,
                    &unit,
                    &|| if output.exists() {
                        Err("stopped".into())
                    } else {
                        Ok(())
                    }
                ));
                let mid = io::observe_daily_unit_record(journal, &id)
                    .unwrap()
                    .unwrap();
                assert!(mid.resuming_publication() && mid.has_uncommitted_started_receipt());
                assert!(mid.accepted.is_none() && mid.use_id.is_none());
                assert_ne!(mid.lock_token, record.lock_token);
                unit.owed_by = Some("conflict".into());
            }
            assert!(finish_interrupted(journal, &unit, &|| Ok(())), "{scenario}");
            if scenario == "already" {
                let keys = fs::read_dir(journal.join("indexer/todo"))
                    .unwrap()
                    .map(|item| {
                        let bytes = fs::read(item.unwrap().path()).unwrap();
                        serde_json::from_slice::<Value>(&bytes).unwrap()["key"]
                            .as_str()
                            .unwrap()
                            .to_string()
                    })
                    .collect::<Vec<_>>();
                assert!(keys.iter().any(|k| k == "@entity-search"), "{keys:?}");
                assert!(
                    keys.iter()
                        .any(|k| k == "facets/work/entities/ada/observations.jsonl"),
                    "{keys:?}"
                );
                assert_eq!(fs::read(&path).unwrap(), original.clone().unwrap());
            }
            assert_eq!(fs::read(&output).unwrap(), outcome.as_bytes());
            let saved = io::observe_daily_unit_record(journal, &id)
                .unwrap()
                .unwrap();
            assert!(saved.is_reusable_for("E", "C"));
            assert!(!saved.is_reusable_for("later", "other"));
            assert_eq!(saved.action_plan, record.action_plan);
            let actual = fs::read_to_string(&path).unwrap();
            let parsed = solstone_core_entity::parse_observation_content(&actual).unwrap();
            assert_eq!(parsed.live_count(), 2);
            assert_eq!(parsed.full_rows[1].content, "Later note");
            if scenario == "no_op" {
                assert_eq!(actual.as_bytes(), original.unwrap());
            } else {
                assert_eq!(parsed.full_rows[0].content, "Prefers concise weekly notes");
                assert_eq!(parsed.full_rows[0].history.len(), 1);
            }
            assert!(!finish_interrupted(journal, &unit, &|| Ok(())));
            assert_eq!(actual, fs::read_to_string(&path).unwrap());
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn invalid_frozen_observer_reference_regenerates_and_preserves_prior_acceptance() {
        let root = tempfile::tempdir().unwrap();
        let (context, prepared, identity) = observer_fixture_noted_by(root.path(), "model");
        let keep = observer_output(1, "Prefers concise updates", "Prefers concise updates");
        let good = observer_output(
            1,
            "Prefers concise updates",
            "Prefers concise weekly updates",
        );
        let stub = crate::test_support::sequenced_one_shot_stub(
            root.path(),
            &[
                crate::test_support::generated_response_value(&keep, Value::Null),
                crate::test_support::generated_response_value(&good, Value::Null),
            ],
        );
        let generate = OneShotClient::at_path(stub.clone());
        let mut record = DailyUnitRecord::new(identity.clone(), "E1", "C");
        let packet = crate::daily_prepare::freeze(prepared.clone(), &context).unwrap();
        record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
        record.frozen_packet = Some(packet);
        record.lock_token = Some("first".into());
        save_daily_unit_record(&context.journal, &record).unwrap();
        let first = execute(
            observer_request("first"),
            &context,
            &generate,
            &mut Vec::new(),
        );
        assert!(
            matches!(first, RuntimeOutcome::Finished { .. }),
            "{first:?}"
        );
        let prior = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap()
            .accepted
            .unwrap();
        let before =
            solstone_core_facets::read_facet_entity_observations(&context.journal, "work", "ada")
                .unwrap();
        let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
        let mut record = DailyUnitRecord::new(identity.clone(), "E2", "C");
        record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
        record.frozen_packet = Some(packet.clone());
        record.lock_token = Some("bad".into());
        record.use_id = Some("bad".into());
        record.accepted = Some(prior.clone());
        record.generated_result = Some(json!({"response":"{invalid_json"}));
        save_daily_unit_record(&context.journal, &record).unwrap();
        let bad = execute(
            observer_request("bad"),
            &context,
            &OneShotClient::at_path(root.path().join("no-model")),
            &mut Vec::new(),
        );
        let RuntimeOutcome::StageFailed(error) = bad else {
            panic!("{bad:?}")
        };
        assert_eq!(error.phase, "parse", "{error:?}");
        let failed = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(failed.reason_code.as_deref(), Some("schema_invalid"));
        assert!(failed.generated_result.is_none());
        assert!(failed.action_plan.is_none());
        assert!(failed.receipts.is_empty());
        assert_eq!(
            serde_json::to_value(&failed.accepted).unwrap(),
            serde_json::to_value(Some(&prior)).unwrap()
        );
        assert_eq!(
            solstone_core_facets::read_facet_entity_observations(&context.journal, "work", "ada")
                .unwrap(),
            before
        );
        assert_eq!(
            fs::read_to_string(stub.with_extension("sh.count"))
                .unwrap()
                .trim(),
            "1"
        );
        with_daily_unit_authority(&context.journal, &identity, |authority| {
            let current = authority.record_mut().as_mut().unwrap();
            current.lock_token = Some("retry".into());
            current.use_id = Some("retry".into());
            authority.checkpoint()
        })
        .unwrap();
        let retry = execute(
            observer_request("retry"),
            &context,
            &generate,
            &mut Vec::new(),
        );
        assert!(
            matches!(retry, RuntimeOutcome::Finished { .. }),
            "{retry:?}"
        );
        let accepted = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert!(accepted.is_reusable_for("E2", "C"));
        assert_eq!(accepted.frozen_packet.as_ref(), Some(&packet));
        assert_eq!(
            fs::read_to_string(stub.with_extension("sh.count"))
                .unwrap()
                .trim(),
            "2"
        );
        assert_eq!(
            solstone_core_facets::read_live_observations(
                &context.journal,
                "work",
                "ada",
                Default::default()
            )
            .unwrap()
            .items[0]
                .content,
            "Prefers concise weekly updates"
        );
    }

    #[test]
    fn owner_observation_drift_retains_even_an_invalid_model_response() {
        for (quote, changed_entity) in [
            ("Prefers concise updates", "ada"),
            ("\"Prefers concise updates\"", "ada"),
            ("\"Prefers concise updates\"", "grace"),
        ] {
            let root = tempfile::tempdir().unwrap();
            let (context, prepared, identity) = observer_fixture(root.path());
            if changed_entity == "grace" {
                solstone_core_facets::attach_or_reactivate_entity(
                    &context.journal,
                    "work",
                    "Person",
                    "Grace",
                    "Engineer",
                )
                .unwrap();
                solstone_core_facets::save_detected_entity(
                    &context.journal,
                    "work",
                    "20260910",
                    "Person",
                    "Grace",
                    "Discussed preferences",
                )
                .unwrap();
                solstone_core_facets::add_observation(
                    &context.journal,
                    "work",
                    "grace",
                    "Prefers concise updates",
                    None,
                    None,
                )
                .unwrap();
                let sugg_path = context
                    .journal
                    .join("facets/work/entities/20260910_observer_suggestions.json");
                std::fs::write(
                    &sugg_path,
                    json!({
                        "facet": "work",
                        "day": "20260910",
                        "entities": [
                            {
                                "entity_id": "ada",
                                "suggestions": [{"content": "Prefers concise updates"}]
                            },
                            {
                                "entity_id": "grace",
                                "suggestions": [{"content": "Prefers concise updates"}]
                            }
                        ]
                    })
                    .to_string(),
                )
                .unwrap();
            }
            let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
            let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
            record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
            record.frozen_packet = Some(packet);
            record.lock_token = Some("attempt".into());
            let mut output: Value = serde_json::from_str(&observer_output(
                1,
                quote,
                "Prefers concise monthly updates",
            ))
            .unwrap();
            if changed_entity == "grace" {
                let mut later = output["entities"][0].clone();
                later["entity_id"] = json!("grace");
                later["decisions"][0]["target_id"] = json!(1);
                later["decisions"][0]["target_quote"] = json!("Prefers concise updates");
                output["entities"].as_array_mut().unwrap().push(later);
            }
            let response = json!({"response":output.to_string()});
            record.generated_result = Some(response.clone());
            save_daily_unit_record(&context.journal, &record).unwrap();
            solstone_core_facets::add_observation(
                &context.journal,
                "work",
                changed_entity,
                "Owner correction",
                None,
                None,
            )
            .unwrap();
            let before = solstone_core_facets::read_facet_entity_observations(
                &context.journal,
                "work",
                changed_entity,
            )
            .unwrap();
            let model = OneShotClient::at_path(root.path().join("no-model"));
            for _ in 0..2 {
                let outcome = execute(
                    observer_request("attempt"),
                    &context,
                    &model,
                    &mut Vec::new(),
                );
                let RuntimeOutcome::StageFailed(error) = outcome else {
                    panic!("{outcome:?}")
                };
                assert_eq!(error.phase, "conflict", "{error:?}");
                let failed = load_daily_unit_record(&context.journal, &identity)
                    .unwrap()
                    .unwrap();
                assert_eq!(failed.status, DailyUnitStatus::Conflicting);
                assert_eq!(failed.reason_code.as_deref(), Some("daily_owner_conflict"));
                assert_eq!(failed.generated_result.as_ref(), Some(&response));
                assert!(failed.action_plan.is_none());
                assert!(failed.receipts.is_empty());
                assert_eq!(
                    solstone_core_facets::read_facet_entity_observations(
                        &context.journal,
                        "work",
                        changed_entity
                    )
                    .unwrap(),
                    before
                );
            }
        }
    }

    #[test]
    fn frozen_observer_owner_guards_precede_invalid_model_references() {
        for changed_owner in ["outcome", "facet"] {
            let root = tempfile::tempdir().unwrap();
            let (context, prepared, identity) = observer_fixture(root.path());
            let before = solstone_core_facets::read_facet_entity_observations(
                &context.journal,
                "work",
                "ada",
            )
            .unwrap();
            let old_facet_id =
                solstone_core_facets::facet_write_identity(&context.journal, "work").unwrap();
            let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
            let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
            record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
            record.frozen_packet = Some(packet);
            record.lock_token = Some("attempt".into());
            let response = json!({"response":observer_output(
                1, "\"Prefers concise updates\"", "Must not replace owner memory",
            )});
            record.generated_result = Some(response.clone());
            save_daily_unit_record(&context.journal, &record).unwrap();
            let outcome_path = context
                .journal
                .join("facets/work/entities/20260910_observer_outcome.json");
            if changed_owner == "outcome" {
                std::fs::write(&outcome_path, "Owner outcome correction\n").unwrap();
            } else {
                // A journal keeps one enabled facet; the sibling lets "work" go.
                let _ = solstone_core_facets::create_facet(
                    &context.journal,
                    "personal",
                    "Personal",
                    "",
                    "",
                    "",
                    None,
                );
                solstone_core_facets::delete_facet(
                    &solstone_core_removals::Removal::begin(
                        &context.journal,
                        solstone_core_removals::Action::FacetDelete,
                        solstone_core_removals::Surface::Cli,
                    ),
                    "work",
                )
                .unwrap();
                // These tests recreate "work" to prove the fences against a replaced facet;
                // the store never reuses a name, so the retired record is dropped as a hand edit would.
                let _ = std::fs::remove_file(
                    std::path::Path::new(&context.journal).join("facets/retired.json"),
                );
                observer_fixture(root.path());
                assert_ne!(
                    solstone_core_facets::facet_write_identity(&context.journal, "work").unwrap(),
                    old_facet_id,
                );
                std::fs::write(
                    context
                        .journal
                        .join("facets/work/entities/ada/observations.jsonl"),
                    before.as_deref().unwrap_or_default(),
                )
                .unwrap();
            }
            assert_eq!(
                solstone_core_facets::read_facet_entity_observations(
                    &context.journal,
                    "work",
                    "ada"
                )
                .unwrap(),
                before,
                "The observation snapshot must remain unchanged",
            );
            let owner_outcome = std::fs::read(&outcome_path).ok();
            let model = OneShotClient::at_path(root.path().join("no-model"));
            for _ in 0..2 {
                let outcome = execute(
                    observer_request("attempt"),
                    &context,
                    &model,
                    &mut Vec::new(),
                );
                let RuntimeOutcome::StageFailed(error) = outcome else {
                    panic!("{outcome:?}")
                };
                assert_eq!(error.phase, "conflict", "{changed_owner}: {error:?}");
                assert!(
                    error.detail.contains(if changed_owner == "outcome" {
                        "required artifact changed"
                    } else {
                        "owning facet changed"
                    }),
                    "{error:?}"
                );
                let failed = load_daily_unit_record(&context.journal, &identity)
                    .unwrap()
                    .unwrap();
                assert_eq!(failed.status, DailyUnitStatus::Conflicting);
                assert_eq!(failed.reason_code.as_deref(), Some("daily_owner_conflict"));
                assert_eq!(failed.generated_result.as_ref(), Some(&response));
                assert!(failed.action_plan.is_none());
                assert!(failed.receipts.is_empty());
                assert_eq!(std::fs::read(&outcome_path).ok(), owner_outcome);
                assert_eq!(
                    solstone_core_facets::read_facet_entity_observations(
                        &context.journal,
                        "work",
                        "ada"
                    )
                    .unwrap(),
                    before,
                );
            }
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn retained_response_publishes_without_model_or_live_preparation() {
        let root = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(root.path(), true);
        let absent_generate = OneShotClient::at_path(root.path().join("not-installed"));
        let outcome = execute(request.clone(), &context, &absent_generate, &mut Vec::new());
        assert!(
            matches!(outcome, RuntimeOutcome::Finished { .. }),
            "{outcome:?}"
        );
        let output = context
            .journal
            .join("chronicle/20260101/talents/morning_briefing.md");
        assert_eq!(
            fs::read_to_string(&output).unwrap(),
            "retained evidence result"
        );
        let accepted = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert!(accepted.action_plan.is_some());
        assert!(accepted.is_reusable_for("E", "contract"));
        assert!(
            accepted
                .accepted
                .as_ref()
                .unwrap()
                .receipts
                .iter()
                .any(|r| r["kind"] == "required_artifact")
        );
        let unchanged = fs::read(&output).unwrap();
        let outcome = execute(request, &context, &absent_generate, &mut Vec::new());
        assert!(matches!(outcome, RuntimeOutcome::Finished { .. }));
        assert_eq!(fs::read(output).unwrap(), unchanged);

        // Positive control: without a retained response the absent model really
        // fails, so the passing case above did not silently skip publication.
        let fresh = tempfile::tempdir().unwrap();
        let (fresh_context, _, fresh_request) = fixture(fresh.path(), false);
        let outcome = execute(
            fresh_request,
            &fresh_context,
            &absent_generate,
            &mut Vec::new(),
        );
        assert!(!matches!(outcome, RuntimeOutcome::Finished { .. }));
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn scheduled_briefing_keeps_model_attention_and_ignores_retired_packet_rows() {
        let root = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(root.path(), false);
        let mut record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        let mut packet = record.frozen_packet.take().unwrap();
        packet["state"]["MorningBriefing"]["values"] = json!({"briefing_open_loop_rows":[
            {"owed":true,"voice":false,"row":{"text":"what you owe: send report; still open for 90 days","source_id":"sol://owed/1"}},
            {"owed":false,"voice":false,"row":{"text":"what you're waiting on: Pat to send estimate; still open for 40 days","source_id":"sol://waiting/1"}}
        ]});
        record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
        record.frozen_packet = Some(packet);
        save_daily_unit_record(&context.journal, &record).unwrap();
        let model_output = json!({"needs_attention":[
            {"text":"Prepare for today's meeting","source_id":"sol://calendar/meeting"},
            {"text":"Yesterday's audio is still processing","source_id":"sol://chronicle/20251231/audio"}
        ]});
        let stub = crate::test_support::one_shot_stub(root.path(), &model_output.to_string());
        let outcome = execute(
            request,
            &context,
            &OneShotClient::at_path(stub),
            &mut Vec::new(),
        );
        let RuntimeOutcome::Finished { output, .. } = outcome else {
            panic!("expected a published briefing: {outcome:?}")
        };
        let saved = fs::read_to_string(
            context
                .journal
                .join("chronicle/20260101/talents/morning_briefing.md"),
        )
        .unwrap();
        assert_eq!(saved, output);
        let saved: Value = serde_json::from_str(&saved).unwrap();
        let sources = saved["needs_attention"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["source_id"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            sources,
            ["sol://calendar/meeting", "sol://chronicle/20251231/audio"]
        );
        assert_eq!(saved, model_output);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn scheduled_briefing_rejects_attention_overflow_after_normal_schema_retry() {
        let root = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(root.path(), false);
        let mut record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        let mut packet = record.frozen_packet.take().unwrap();
        let schema = json!({"type":"object","required":["needs_attention"],"properties":{
            "needs_attention":{"type":"array","maxItems":12,"items":{"type":"object",
                "required":["text","source_id"],"properties":{"text":{"type":"string"},"source_id":{"type":"string"}}}}
        }});
        packet["prepared"]["config"]["json_schema"] = schema.clone();
        record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
        record.frozen_packet = Some(packet);
        save_daily_unit_record(&context.journal, &record).unwrap();
        let raw = json!({"needs_attention":vec![json!({"text":"Prepare for today's meeting","source_id":"sol://calendar/meeting"});13]}).to_string();
        let validation =
            solstone_core_generate_wire::validate_schema_with_annotations(&raw, &schema);
        assert_eq!(validation.validation["valid"], false);
        let stub = crate::test_support::one_shot_stub_with_schema_validation(
            root.path(),
            &raw,
            validation.validation,
        );
        let mut events = Vec::new();
        let outcome = execute(
            request,
            &context,
            &OneShotClient::at_path(stub),
            &mut events,
        );
        assert!(
            matches!(outcome, RuntimeOutcome::SchemaValidationFailed { .. }),
            "{outcome:?}"
        );
        let attempts = std::str::from_utf8(&events)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .filter(|event| event["event"] == "generate_attempt")
            .collect::<Vec<_>>();
        assert_eq!(attempts.len(), 2);
        assert_eq!(attempts[0]["status"], "retry_eligible");
        assert_eq!(attempts[0]["retry"], true);
        assert_eq!(attempts[1]["status"], "exhausted");
        assert_eq!(attempts[1]["retry"], false);
        let rejected = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert!(rejected.accepted.is_none());
        assert!(
            !context
                .journal
                .join("chronicle/20260101/talents/morning_briefing.md")
                .exists()
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn rejected_model_response_can_be_regenerated_before_any_owner_action() {
        let root = tempfile::tempdir().unwrap();
        let context = ExecutionContext {
            journal: root.path().join("journal"),
        };
        fs::create_dir_all(&context.journal).unwrap();
        solstone_core_facets::create_facet(&context.journal, "work", "Work", "", "", "", None)
            .unwrap();
        for (day, name) in [
            ("20260101", "Marcus Feldhaus"),
            ("20260102", "Marcus Feldhans"),
        ] {
            // A pair is asked only when both names are saved entities.
            let id = solstone_core_entity_matching::entity_slug(name);
            solstone_core_entity::save_entity_identity(
                &context.journal,
                &id,
                &json!({"id": id, "name": name, "type": "Person"}),
                None,
            )
            .unwrap();
            solstone_core_facets::upsert_detection_segment(
                &context.journal,
                "work",
                day,
                "090000_300",
                &[solstone_core_facets::DetectedEntityInput {
                    entity_type: "Person".to_owned(),
                    name: name.to_owned(),
                    description: "Collaborator.".to_owned(),
                }],
            )
            .unwrap();
        }
        let identity =
            DailyUnitIdentity::new("20260108", "entities:entities_review", Some("work".into()));
        let prepared = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day":"20260108", "facet":"work", "type":"generate", "max_output_tokens":1024,
                "prompt":"frozen review evidence", "model":"test-model", "provider":"test",
                "hook":{"pre":"entities:entities_review", "post":"entities:entities_review"}
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
        let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
        record.lock_token = Some("attempt".to_owned());
        record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
        record.frozen_packet = Some(packet);
        record.generated_result =
            Some(json!({"response":"malformed review", "usage":{"input_tokens":12}}));
        save_daily_unit_record(&context.journal, &record).unwrap();
        let request = json!({"name":"entities:entities_review","day":"20260108","facet":"work","lock_token":"attempt"})
            .as_object()
            .unwrap()
            .clone();
        let outcome = execute(
            request.clone(),
            &context,
            &OneShotClient::at_path(root.path().join("no-model")),
            &mut Vec::new(),
        );
        let RuntimeOutcome::StageFailed(error) = outcome else {
            panic!("expected rejected model output")
        };
        assert_eq!(error.phase, "parse");
        assert_eq!(error.usage.unwrap()["input_tokens"], 12);
        let failed = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert!(failed.generated_result.is_none());
        assert!(failed.action_plan.is_none());
        assert!(failed.accepted.is_none());
        assert!(failed.receipts.is_empty());
        let stub =
            crate::test_support::one_shot_stub(root.path(), r#"{"promotions":[],"merges":[]}"#);
        let outcome = execute(
            request,
            &context,
            &OneShotClient::at_path(stub),
            &mut Vec::new(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::Finished { .. }),
            "{outcome:?}"
        );
        assert!(
            load_daily_unit_record(&context.journal, &identity)
                .unwrap()
                .unwrap()
                .is_reusable_for("E", "C")
        );
    }

    #[test]
    fn retained_prepared_plan_resumes_without_replanning_owner_state() {
        let root = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(root.path(), true);
        with_daily_unit_authority(&context.journal, &identity, |authority| {
            let packet = authority.record().unwrap().frozen_packet.as_ref().unwrap();
            let (prepared, _) = crate::daily_prepare::thaw(packet).unwrap();
            let publication = crate::writers::prepare_daily_output(
                &prepared,
                "retained evidence result",
                &context,
            )
            .unwrap();
            authority.record_mut().as_mut().unwrap().action_plan =
                Some(serde_json::to_value(publication).unwrap());
            authority.checkpoint()
        })
        .unwrap();
        let output = context
            .journal
            .join("chronicle/20260101/talents/morning_briefing.md");
        fs::create_dir_all(output.parent().unwrap()).unwrap();
        fs::write(&output, "intervening owner correction").unwrap();
        let outcome = execute(
            request,
            &context,
            &OneShotClient::at_path(root.path().join("no-model")),
            &mut Vec::new(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::StageFailed(_)),
            "{outcome:?}"
        );
        assert_eq!(
            fs::read_to_string(output).unwrap(),
            "intervening owner correction"
        );
        let record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert!(record.accepted.is_none());
        assert_eq!(record.status, DailyUnitStatus::Conflicting);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn replaced_worker_finishes_generation_but_cannot_reach_owner_write() {
        let root = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(root.path(), false);
        use solstone_core_journal_io::cortex_use::{
            admit_active_use, complete_active_use, create_or_admit_cortex_namespace,
        };
        let namespace = create_or_admit_cortex_namespace(
            solstone_core_journal_io::JournalRoot::open(&context.journal).unwrap(),
        )
        .unwrap();
        let use_id = "1789400000001";
        let admitted = admit_active_use(
            &namespace,
            "morning_briefing",
            use_id,
            b"{\"event\":\"request\",\"name\":\"morning_briefing\",\"day\":\"20260101\"}\n",
        )
        .unwrap();
        with_daily_unit_authority(&context.journal, &identity, |authority| {
            authority.record_mut().as_mut().unwrap().use_id = Some(use_id.to_owned());
            authority.checkpoint()
        })
        .unwrap();
        let started = root.path().join("model-started");
        let release = root.path().join("model-release");
        let stub = crate::test_support::one_shot_stub(root.path(), "old response");
        let body = fs::read_to_string(&stub).unwrap();
        let barrier = format!(
            "cat >/dev/null\ntouch '{}'\nattempt=0\nwhile [ ! -f '{}' ]; do\n attempt=$((attempt+1))\n [ \"$attempt\" -lt 500 ] || exit 93\n sleep 0.01\ndone\n",
            started.display(),
            release.display()
        );
        assert!(body.contains("cat >/dev/null\n"));
        fs::write(&stub, body.replacen("cat >/dev/null\n", &barrier, 1)).unwrap();
        let worker_context = context.clone();
        let worker = std::thread::spawn(move || {
            execute(
                request,
                &worker_context,
                &OneShotClient::at_path(stub),
                &mut Vec::new(),
            )
        });
        let deadline = Instant::now() + Duration::from_secs(5);
        while !started.exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(started.exists(), "old worker did not reach model barrier");
        assert!(
            solstone_core_journal_io::claim_daily_execution(&context.journal, &identity).is_err(),
            "another cause must not replace the reservation during model execution"
        );
        // Cortex can terminalize a timed-out use while its model child survives.
        // Closing that use must not confer authority on the surviving worker.
        let active = context
            .journal
            .join(format!("talents/morning_briefing/{use_id}_active.jsonl"));
        std::fs::OpenOptions::new()
            .append(true)
            .open(&active)
            .unwrap()
            .write_all(b"{\"event\":\"error\",\"reason_code\":\"talent_timeout\"}\n")
            .unwrap();
        complete_active_use(&namespace, "morning_briefing", use_id, admitted.identity()).unwrap();
        assert!(!active.exists());
        assert!(
            context
                .journal
                .join(format!("talents/morning_briefing/{use_id}.jsonl"))
                .is_file()
        );
        with_daily_unit_authority(&context.journal, &identity, |authority| {
            authority.require_token("attempt-1")?;
            let record = authority.record_mut().as_mut().unwrap();
            record.lock_token = Some("replacement-2".to_owned());
            record.evidence_revision = "E2".to_owned();
            authority.checkpoint()
        })
        .unwrap();
        fs::write(release, b"continue").unwrap();
        let outcome = worker.join().unwrap();
        assert!(
            matches!(outcome, RuntimeOutcome::StageFailed(_)),
            "{outcome:?}"
        );
        assert!(
            !context
                .journal
                .join("chronicle/20260101/talents/morning_briefing.md")
                .exists()
        );
        let record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(record.lock_token.as_deref(), Some("replacement-2"));
        assert!(record.generated_result.is_none());
        assert!(record.accepted.is_none());
    }
    #[test]
    fn daily_parse_failure_terminal_and_persisted_counter_use_the_same_cause() {
        for (previous, expected_count) in [("schema_invalid", 2), ("no_output", 0)] {
            let root = tempfile::tempdir().unwrap();
            let context = ExecutionContext {
                journal: root.path().join("journal"),
            };
            solstone_core_facets::create_facet(&context.journal, "work", "Work", "", "", "", None)
                .unwrap();
            for (day, name) in [
                ("20260101", "Marcus Feldhaus"),
                ("20260102", "Marcus Feldhans"),
            ] {
                // A pair is asked only when both names are saved entities.
                let id = solstone_core_entity_matching::entity_slug(name);
                solstone_core_entity::save_entity_identity(
                    &context.journal,
                    &id,
                    &json!({"id": id, "name": name, "type": "Person"}),
                    None,
                )
                .unwrap();
                solstone_core_facets::upsert_detection_segment(
                    &context.journal,
                    "work",
                    day,
                    "090000_300",
                    &[solstone_core_facets::DetectedEntityInput {
                        entity_type: "Person".to_owned(),
                        name: name.to_owned(),
                        description: "Collaborator.".to_owned(),
                    }],
                )
                .unwrap();
            }
            let prepared = PreparedTalent::new(
                "entities:entities_review".to_owned(),
                json!({
                    "day":"20260108", "facet":"work", "type":"generate", "max_output_tokens":1024,
                    "prompt":"review", "model":"test-model", "provider":"test",
                    "hook":{"pre":"entities:entities_review", "post":"entities:entities_review"},
                })
                .as_object()
                .unwrap()
                .clone(),
            );
            let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
            let mut record = DailyUnitRecord::new(
                DailyUnitIdentity::new("20260108", "entities:entities_review", Some("work".into())),
                "E",
                "contract",
            );
            record.lock_token = Some("attempt-1".to_owned());
            record.use_id = Some("attempt-1".to_owned());
            record.reason_code = Some(previous.to_owned());
            record.failure_count = 2;
            record.generated_result =
                Some(json!({"response":"invalid json","usage":null,"degraded":null}));
            record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
            record.frozen_packet = Some(packet);
            save_daily_unit_record(&context.journal, &record).unwrap();
            let request = json!({"name":"entities:entities_review","day":"20260108","facet":"work","lock_token":record.lock_token});
            let generate = OneShotClient::at_path(root.path().join("absent-generate"));
            let paths = crate::prepare::RuntimePaths {
                talent_root: root.path().join("absent-talents"),
                apps_root: root.path().join("absent-apps"),
                templates_dir: root.path().join("absent-templates"),
            };
            let mut wire = Vec::new();
            crate::run_lines(
                std::io::Cursor::new(format!("{request}\n")),
                &mut wire,
                &paths,
                &context,
                Ok(&generate),
            );
            let wire_text = String::from_utf8(wire).unwrap();
            let terminal: Value = wire_text
                .lines()
                .map(|line| serde_json::from_str::<Value>(line).unwrap())
                .find(|row| row["terminal"] == true)
                .unwrap_or_else(|| panic!("{wire_text}"));
            assert_eq!(terminal["reason_code"], "schema_invalid");
            let after = load_daily_unit_record(&context.journal, &record.identity)
                .unwrap()
                .unwrap();
            assert_eq!(after.reason_code.as_deref(), Some("schema_invalid"));
            assert_eq!(after.failure_count, expected_count);
            assert!(after.generated_result.is_none());
        }
    }

    #[test]
    fn a_review_merge_proposal_conflict_retries_from_a_fresh_prompt() {
        let root = tempfile::tempdir().unwrap();
        let context = ExecutionContext {
            journal: root.path().join("journal"),
        };
        fs::create_dir_all(&context.journal).unwrap();
        solstone_core_facets::create_facet(&context.journal, "work", "Work", "", "", "", None)
            .unwrap();
        for (day, name) in [
            ("20260101", "Marcus Feldhaus"),
            ("20260102", "Marcus Feldhans"),
        ] {
            // A pair is asked only when both names are saved entities.
            let id = solstone_core_entity_matching::entity_slug(name);
            solstone_core_entity::save_entity_identity(
                &context.journal,
                &id,
                &json!({"id": id, "name": name, "type": "Person"}),
                None,
            )
            .unwrap();
            solstone_core_facets::upsert_detection_segment(
                &context.journal,
                "work",
                day,
                "090000_300",
                &[solstone_core_facets::DetectedEntityInput {
                    entity_type: "Person".to_owned(),
                    name: name.to_owned(),
                    description: "Recurring collaborator.".to_owned(),
                }],
            )
            .unwrap();
        }
        let source = solstone_core_entity_matching::entity_slug("Marcus Feldhaus");
        let target = solstone_core_entity_matching::entity_slug("Marcus Feldhans");
        // Publishes a merge proposal as another day's review of the facet does.
        let propose = |day: &str, summary: &str| {
            let proposal = json!({"facet":"work", "day":day, "source":"Marcus Feldhaus", "source_slug":source,
                "target":"Marcus Feldhans", "target_slug":target, "summary":summary});
            let batch =
                solstone_core_entity::prepare_merge_proposals(&context.journal, &[proposal])
                    .unwrap();
            solstone_core_entity::publish_merge_proposals(
                &context.journal,
                &batch,
                true,
                || Ok(()),
                || Ok(()),
            )
            .unwrap();
        };
        propose("20260105", "first");
        let prepared = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day":"20260108", "facet":"work", "type":"generate", "max_output_tokens":1024,
                "prompt":"review", "model":"test-model", "provider":"test",
                "hook":{"pre":"entities:entities_review", "post":"entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
        assert_eq!(
            packet["prepared"]["config"]["_daily_review_inputs"]["prior"]
                .as_array()
                .map(Vec::len),
            Some(1)
        );
        let identity =
            DailyUnitIdentity::new("20260108", "entities:entities_review", Some("work".into()));
        let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
        record.lock_token = Some("attempt".to_owned());
        record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
        record.frozen_packet = Some(packet);
        record.generated_result = Some(json!({"response":json!({"promotions":[],
            "merges":[{"source":"Marcus Feldhaus", "canonical":"Marcus Feldhans", "evidence":"same person"}]})
        .to_string()}));
        save_daily_unit_record(&context.journal, &record).unwrap();
        // Another day's review resurfaces the same proposal while this one ran.
        propose("20260106", "second");
        let outcome = execute(
            json!({"name":"entities:entities_review","day":"20260108","facet":"work","lock_token":"attempt"})
                .as_object()
                .unwrap()
                .clone(),
            &context,
            &OneShotClient::at_path(root.path().join("no-model")),
            &mut Vec::new(),
        );
        let RuntimeOutcome::StageFailed(error) = outcome else {
            panic!("expected a merge proposal conflict, got {outcome:?}")
        };
        assert_eq!(error.phase, "conflict", "{error}");
        assert_eq!(
            error.owner_conflict_kind(),
            Some("merge_proposal_preparation")
        );
        let record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(record.status, DailyUnitStatus::Conflicting);
        assert_eq!(record.failure_count, 1);
        assert!(record.frozen_packet.is_none());
        assert!(record.generated_result.is_none());
        assert!(record.packet_digest.is_none());
    }

    #[test]
    fn only_a_legacy_calendar_conflict_uses_the_old_english_fallback() {
        let identity = DailyUnitIdentity::new("20260910", "daily_schedule", None);
        let mut record = DailyUnitRecord::new(identity, "E", "C");
        let old_words = "conflict: calendar changed after prompt preparation";
        let foreign = StageError::new("conflict", "daily", "daily", old_words);
        let next = StageError::new("conflict", "daily", "daily", old_words)
            .with_owner_conflict_kind("calendar_changed");
        apply_stage_failure(&mut record, &foreign);
        let mut legacy = record.clone();
        legacy.error_copy = None;
        apply_stage_failure(&mut legacy, &next);
        assert_eq!(legacy.failure_count, 2);
        apply_stage_failure(&mut record, &next);
        assert_eq!(record.failure_count, 1);
    }

    #[test]
    fn every_owner_conflict_counts_toward_its_retry_budget() {
        let identity =
            DailyUnitIdentity::new("20260910", "entities:entities_review", Some("work".into()));
        let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
        let conflict = StageError::new(
            "conflict",
            "daily",
            "daily",
            "conflict: merge proposals changed after prompt preparation",
        )
        .with_identity(&identity);
        apply_stage_failure(&mut record, &conflict);
        apply_stage_failure(&mut record, &conflict);
        assert_eq!(record.status, DailyUnitStatus::Conflicting);
        assert_eq!(record.failure_count, 2);
    }

    #[test]
    fn review_conflict_retry_budget_resets_on_kind_or_evidence_change() {
        let identity =
            DailyUnitIdentity::new("20260910", "entities:entities_review", Some("work".into()));
        let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
        let alias = StageError::owner_conflict(
            &identity,
            "daily_publication",
            solstone_core_entity::ReviewOwnerConflictKind::AliasClaimed,
            "alias",
        );
        apply_stage_failure(&mut record, &alias);
        assert_eq!(record.failure_count, 1);
        assert_eq!(record.owner_conflict_kind.as_deref(), Some("alias_claimed"));
        apply_stage_failure(&mut record, &alias);
        assert_eq!(record.failure_count, 2);

        let moved = StageError::owner_conflict(
            &identity,
            "daily_publication",
            solstone_core_entity::ReviewOwnerConflictKind::IdentityChanged,
            "identity",
        );
        apply_stage_failure(&mut record, &moved);
        assert_eq!(
            record.failure_count, 1,
            "a distinct later conflict kind must not inherit exhaustion"
        );
        assert_eq!(
            record.owner_conflict_kind.as_deref(),
            Some("identity_changed")
        );

        record = DailyUnitRecord::new(identity.clone(), "E2", "C2");
        apply_stage_failure(&mut record, &alias);
        assert_eq!(record.failure_count, 1);
        assert_eq!(record.evidence_revision, "E2");

        let failed = StageError::new(
            "publication",
            "daily_publication",
            "entities:entities_review",
            "read failed",
        )
        .with_identity(&identity);
        apply_stage_failure(&mut record, &failed);
        assert_eq!(record.failure_count, 0);
        assert_eq!(record.reason_code.as_deref(), Some("talent_stage_failed"));
        assert_eq!(record.owner_conflict_kind.as_deref(), None);
    }

    #[test]
    fn merge_proposal_conflict_family_shares_retry_budget() {
        let identity =
            DailyUnitIdentity::new("20260910", "entities:entities_review", Some("work".into()));
        let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
        let prep = StageError::owner_conflict(
            &identity,
            "daily_publication",
            solstone_core_entity::ReviewOwnerConflictKind::MergeProposalPreparation,
            "preparation changed",
        );
        apply_stage_failure(&mut record, &prep);
        assert_eq!(record.failure_count, 1);
        assert_eq!(
            record.owner_conflict_kind.as_deref(),
            Some("merge_proposal_preparation")
        );
        let changed = StageError::owner_conflict(
            &identity,
            "daily_publication",
            solstone_core_entity::ReviewOwnerConflictKind::MergeProposalsChanged,
            "candidates changed",
        );
        apply_stage_failure(&mut record, &changed);
        assert_eq!(
            record.failure_count, 2,
            "merge proposal conflict family must share one retry budget"
        );
        assert_eq!(
            record.owner_conflict_kind.as_deref(),
            Some("merge_proposals_changed")
        );
    }

    #[test]
    fn stale_preparation_clearing_and_retained_receipt_rules() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path().join("journal");
        let context = ExecutionContext {
            journal: journal.clone(),
        };
        fs::create_dir_all(&journal).unwrap();
        solstone_core_facets::create_facet(&journal, "work", "Work", "", "", "", None).unwrap();

        // Helpers for review merge proposals
        for (day, name) in [
            ("20260101", "Marcus Feldhaus"),
            ("20260102", "Marcus Feldhans"),
        ] {
            // A pair is asked only when both names are saved entities.
            let id = solstone_core_entity_matching::entity_slug(name);
            solstone_core_entity::save_entity_identity(
                &journal,
                &id,
                &json!({"id": id, "name": name, "type": "Person"}),
                None,
            )
            .unwrap();
            solstone_core_facets::upsert_detection_segment(
                &journal,
                "work",
                day,
                "090000_300",
                &[solstone_core_facets::DetectedEntityInput {
                    entity_type: "Person".to_owned(),
                    name: name.to_owned(),
                    description: "Collaborator.".to_owned(),
                }],
            )
            .unwrap();
        }
        let source_slug = solstone_core_entity_matching::entity_slug("Marcus Feldhaus");
        let target_slug = solstone_core_entity_matching::entity_slug("Marcus Feldhans");
        let propose = |day: &str, summary: &str| {
            let proposal = json!({"facet":"work", "day":day, "source":"Marcus Feldhaus", "source_slug":source_slug,
                "target":"Marcus Feldhans", "target_slug":target_slug, "summary":summary});
            let batch =
                solstone_core_entity::prepare_merge_proposals(&journal, &[proposal]).unwrap();
            solstone_core_entity::publish_merge_proposals(
                &journal,
                &batch,
                true,
                || Ok(()),
                || Ok(()),
            )
            .unwrap();
        };

        // 1a. Receipt-free action_plan is cleared for merge_proposal_preparation
        propose("20260105", "first");
        let review_prep = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day":"20260108", "facet":"work", "type":"generate", "max_output_tokens":1024,
                "prompt":"review", "model":"test-model", "provider":"test",
                "hook":{"pre":"entities:entities_review", "post":"entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let review_packet = crate::daily_prepare::freeze(review_prep, &context).unwrap();
        let review_identity =
            DailyUnitIdentity::new("20260108", "entities:entities_review", Some("work".into()));
        let mut review_record = DailyUnitRecord::new(review_identity.clone(), "E", "C");
        review_record.lock_token = Some("attempt-rev".to_owned());
        review_record.packet_digest = Some(crate::daily_prepare::packet_digest(&review_packet));
        review_record.frozen_packet = Some(review_packet);
        review_record.generated_result = Some(json!({"response":json!({"promotions":[],
            "merges":[{"source":"Marcus Feldhaus", "canonical":"Marcus Feldhans", "evidence":"same person"}]})
        .to_string()}));
        save_daily_unit_record(&journal, &review_record).unwrap();
        propose("20260106", "second"); // conflict

        let outcome = execute(
            json!({"name":"entities:entities_review","day":"20260108","facet":"work","lock_token":"attempt-rev"})
                .as_object()
                .unwrap()
                .clone(),
            &context,
            &OneShotClient::at_path(root.path().join("no-model")),
            &mut Vec::new(),
        );
        let RuntimeOutcome::StageFailed(err) = outcome else {
            panic!("expected StageFailed, got {outcome:?}");
        };
        assert_eq!(
            err.owner_conflict_kind(),
            Some("merge_proposal_preparation")
        );
        let loaded_rev = load_daily_unit_record(&journal, &review_identity)
            .unwrap()
            .unwrap();
        assert!(loaded_rev.action_plan.is_none());
        assert!(loaded_rev.frozen_packet.is_none());
        assert!(loaded_rev.generated_result.is_none());

        // 1b. Receipt-free action_plan is cleared for merge_proposals_changed (with pre-existing action_plan)
        for (day, name) in [
            ("20260103", "Marcus Feldhaus"),
            ("20260104", "Marcus Feldhans"),
        ] {
            // A pair is asked only when both names are saved entities.
            let id = solstone_core_entity_matching::entity_slug(name);
            solstone_core_entity::save_entity_identity(
                &journal,
                &id,
                &json!({"id": id, "name": name, "type": "Person"}),
                None,
            )
            .unwrap();
            solstone_core_facets::upsert_detection_segment(
                &journal,
                "work",
                day,
                "090000_300",
                &[solstone_core_facets::DetectedEntityInput {
                    entity_type: "Person".to_owned(),
                    name: name.to_owned(),
                    description: "Collaborator.".to_owned(),
                }],
            )
            .unwrap();
        }
        let review_prep2 = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day":"20260109", "facet":"work", "type":"generate", "max_output_tokens":1024,
                "prompt":"review", "model":"test-model", "provider":"test",
                "hook":{"pre":"entities:entities_review", "post":"entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let review_packet2 = crate::daily_prepare::freeze(review_prep2, &context).unwrap();
        let (thawed_prep2, thawed_stage2) = crate::daily_prepare::thaw(&review_packet2).unwrap();
        let (spec2, state2) = thawed_stage2.unwrap();
        let commit2 = spec2.commit.unwrap();
        let parsed2 = (commit2.parse)(
            &json!({"promotions":[], "merges":[{"source":"Marcus Feldhaus", "canonical":"Marcus Feldhans", "evidence":"same"}]}).to_string(),
            &thawed_prep2,
            &state2,
        )
        .unwrap();
        let plan2 = (commit2.commit)(parsed2, &thawed_prep2, &state2).unwrap();
        let pub_plan2 =
            crate::writers::prepare_daily_publication(plan2, &thawed_prep2, &context).unwrap();

        let review_identity2 =
            DailyUnitIdentity::new("20260109", "entities:entities_review", Some("work".into()));
        let mut review_record2 = DailyUnitRecord::new(review_identity2.clone(), "E", "C");
        review_record2.lock_token = Some("attempt-rev2".to_owned());
        review_record2.packet_digest = Some(crate::daily_prepare::packet_digest(&review_packet2));
        review_record2.frozen_packet = Some(review_packet2);
        review_record2.generated_result = Some(json!({"response":"{}"}));
        review_record2.action_plan = Some(serde_json::to_value(&pub_plan2).unwrap());
        save_daily_unit_record(&journal, &review_record2).unwrap();
        propose("20260107", "third"); // candidate list changes, causing publish_merge_proposals to fail

        let outcome2 = execute(
            json!({"name":"entities:entities_review","day":"20260109","facet":"work","lock_token":"attempt-rev2"})
                .as_object()
                .unwrap()
                .clone(),
            &context,
            &OneShotClient::at_path(root.path().join("no-model")),
            &mut Vec::new(),
        );
        let RuntimeOutcome::StageFailed(err2) = outcome2 else {
            panic!("expected StageFailed, got {outcome2:?}");
        };
        assert_eq!(err2.owner_conflict_kind(), Some("merge_proposals_changed"));
        let loaded_rev2 = load_daily_unit_record(&journal, &review_identity2)
            .unwrap()
            .unwrap();
        assert!(loaded_rev2.action_plan.is_none());
        assert!(loaded_rev2.frozen_packet.is_none());

        // 2. Conflict whose detail is "conflict: owning facet changed after prompt preparation"
        // and whose kind is absent keeps the plan
        let obs_root = tempfile::tempdir().unwrap();
        let (obs_context, obs_prepared, obs_identity) = observer_fixture(obs_root.path());
        let mut obs_packet = crate::daily_prepare::freeze(obs_prepared, &obs_context).unwrap();
        obs_packet["prepared"]["config"]["_daily_facet_ids"]["work"] =
            json!("11111111-2222-4333-8444-555555555555");
        let mut obs_record = DailyUnitRecord::new(obs_identity.clone(), "E", "C");
        obs_record.lock_token = Some("attempt-obs".to_owned());
        obs_record.packet_digest = Some(crate::daily_prepare::packet_digest(&obs_packet));
        obs_record.frozen_packet = Some(obs_packet);
        let obs_out = observer_output(1, "Prefers concise updates", "Prefers concise updates");
        obs_record.generated_result = Some(json!({"response": obs_out}));
        save_daily_unit_record(&obs_context.journal, &obs_record).unwrap();

        let outcome = execute(
            json!({"name":"entities:entity_observer","day":"20260910","facet":"work","lock_token":"attempt-obs"})
                .as_object()
                .unwrap()
                .clone(),
            &obs_context,
            &OneShotClient::at_path(obs_root.path().join("no-model")),
            &mut Vec::new(),
        );
        let RuntimeOutcome::StageFailed(err) = outcome else {
            panic!("expected StageFailed, got {outcome:?}");
        };
        assert!(
            err.detail
                .contains("conflict: owning facet changed after prompt preparation")
        );
        assert_eq!(err.owner_conflict_kind(), None);
        let loaded_obs = load_daily_unit_record(&obs_context.journal, &obs_identity)
            .unwrap()
            .unwrap();
        assert!(
            loaded_obs.frozen_packet.is_some(),
            "facet conflict with absent kind must keep frozen packet"
        );

        // 3. Current-attempt owner_action receipt keeps plan and packet, while receipts only on accepted do not.
        // Also: started receipt without a commit does not take the fresh-prep path.
        let review_for =
            |day: &str| {
                let prepared = PreparedTalent::new("entities:entities_review".to_owned(), json!({
                    "day":day, "facet":"work", "type":"generate", "max_output_tokens":1024,
                    "prompt":"review", "model":"test-model", "provider":"test",
                    "hook":{"pre":"entities:entities_review", "post":"entities:entities_review"},
                })
                .as_object()
                .unwrap()
                .clone());
                crate::daily_prepare::freeze(prepared, &context).unwrap()
            };
        let merge_response = json!({"response":json!({"promotions":[],
            "merges":[{"source":"Marcus Feldhaus", "canonical":"Marcus Feldhans", "evidence":"same person"}]})
        .to_string()});

        // 3a. Receipts sit only on accepted -> does clear plan and packet
        let packet_acc = review_for("20260110");
        let id_acc =
            DailyUnitIdentity::new("20260110", "entities:entities_review", Some("work".into()));
        let mut rec_acc = DailyUnitRecord::new(id_acc.clone(), "E", "C");
        rec_acc.lock_token = Some("attempt-acc".to_owned());
        rec_acc.packet_digest = Some(crate::daily_prepare::packet_digest(&packet_acc));
        rec_acc.frozen_packet = Some(packet_acc);
        rec_acc.generated_result = Some(merge_response.clone());
        rec_acc.accepted = Some(AcceptedDailyResult {
            evidence_revision: "E0".into(),
            contract_digest: "C0".into(),
            status: DailyUnitStatus::Committed,
            packet_digest: Some("a".repeat(64)),
            generated_result: Some(json!({"response": "old", "output": "old"})),
            receipts: vec![
                json!({"kind": "owner_action", "action_id": "0:old", "token": "old", "state": "committed"}),
            ],
            committed_at_ms: 1,
        });
        save_daily_unit_record(&journal, &rec_acc).unwrap();
        propose("20260108", "conflict-acc"); // trigger a proposal conflict

        let outcome = execute(
            json!({"name":"entities:entities_review","day":"20260110","facet":"work","lock_token":"attempt-acc"})
                .as_object()
                .unwrap()
                .clone(),
            &context,
            &OneShotClient::at_path(root.path().join("no-model")),
            &mut Vec::new(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::StageFailed(_)),
            "{outcome:?}"
        );
        let loaded_acc = load_daily_unit_record(&journal, &id_acc).unwrap().unwrap();
        assert!(loaded_acc.action_plan.is_none());
        assert!(loaded_acc.frozen_packet.is_none());

        // 3b. Current-attempt owner_action receipt (started) -> keeps plan and packet (no fresh-prep path)
        let packet_cur = review_for("20260111");
        let id_cur =
            DailyUnitIdentity::new("20260111", "entities:entities_review", Some("work".into()));
        let mut rec_cur = DailyUnitRecord::new(id_cur.clone(), "E", "C");
        rec_cur.lock_token = Some("attempt-cur".to_owned());
        rec_cur.packet_digest = Some(crate::daily_prepare::packet_digest(&packet_cur));
        rec_cur.frozen_packet = Some(packet_cur);
        rec_cur.generated_result = Some(merge_response);
        rec_cur.action_plan = Some(json!({"actions": []}));
        rec_cur.receipts.push(json!({"kind": "owner_action", "action_id": "0:cur", "token": "attempt-cur", "state": "started"}));
        save_daily_unit_record(&journal, &rec_cur).unwrap();
        propose("20260109", "conflict-cur"); // trigger a proposal conflict

        let outcome = execute(
            json!({"name":"entities:entities_review","day":"20260111","facet":"work","lock_token":"attempt-cur"})
                .as_object()
                .unwrap()
                .clone(),
            &context,
            &OneShotClient::at_path(root.path().join("no-model")),
            &mut Vec::new(),
        );
        assert!(matches!(outcome, RuntimeOutcome::StageFailed(_)));
        let loaded_cur = load_daily_unit_record(&journal, &id_cur).unwrap().unwrap();
        assert!(loaded_cur.action_plan.is_some());
        assert!(
            loaded_cur.frozen_packet.is_some(),
            "started receipt keeps frozen packet"
        );
    }

    #[test]
    fn a_second_prepared_grant_conflicts_before_write_and_the_runner_keeps_the_plan() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path().join("journal");
        let context = ExecutionContext {
            journal: journal.clone(),
        };
        fs::create_dir_all(&journal).unwrap();
        solstone_core_facets::create_facet(&journal, "work", "Work", "", "", "", None).unwrap();
        fs::create_dir_all(journal.join("config")).unwrap();
        // "Jo" is not yet one of the owner's names, so both plans can still
        // name Jo as a new person.
        fs::write(
            journal.join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera"}}"#,
        )
        .unwrap();

        for (day, name) in [
            ("20260106", "Jordan Rivera"),
            ("20260107", "Jordan Rivera"),
            ("20260106", "Sam Lee"),
            ("20260107", "Sam Lee"),
            ("20260106", "Jo"),
            ("20260107", "Jo"),
        ] {
            solstone_core_facets::upsert_detection_segment(
                &journal,
                "work",
                day,
                "090000_300",
                &[solstone_core_facets::DetectedEntityInput {
                    entity_type: "Person".to_owned(),
                    name: name.to_owned(),
                    description: "Collaborator.".to_owned(),
                }],
            )
            .unwrap();
        }

        // Plan A: new Person Jordan Rivera (the grant)
        let prep_a = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day":"20260108", "facet":"work", "type":"generate", "max_output_tokens":1024,
                "prompt":"review", "model":"test-model", "provider":"test",
                "hook":{"pre":"entities:entities_review", "post":"entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let packet_a = crate::daily_prepare::freeze(prep_a, &context).unwrap();
        let (thawed_prep_a, thawed_stage_a) = crate::daily_prepare::thaw(&packet_a).unwrap();
        let (spec_a, state_a) = thawed_stage_a.unwrap();
        let commit_a = spec_a.commit.unwrap();
        let parsed_a = (commit_a.parse)(
            &json!({
                "promotions": [{
                    "name": "Jordan Rivera",
                    "description": "Owner full name.",
                    "promote": true,
                    "aliases": []
                }],
                "merges": []
            })
            .to_string(),
            &thawed_prep_a,
            &state_a,
        )
        .unwrap();
        let plan_a = (commit_a.commit)(parsed_a, &thawed_prep_a, &state_a).unwrap();
        let pub_plan_a =
            crate::writers::prepare_daily_publication(plan_a, &thawed_prep_a, &context).unwrap();

        // Plan B: Sam Lee, then Jo (whose frozen identity after has is_principal)
        let prep_b = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day":"20260108", "facet":"work", "type":"generate", "max_output_tokens":1024,
                "prompt":"review", "model":"test-model", "provider":"test",
                "hook":{"pre":"entities:entities_review", "post":"entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let packet_b = crate::daily_prepare::freeze(prep_b, &context).unwrap();
        let (thawed_prep_b, thawed_stage_b) = crate::daily_prepare::thaw(&packet_b).unwrap();
        let (spec_b, state_b) = thawed_stage_b.unwrap();
        let commit_b = spec_b.commit.unwrap();
        let parsed_b = (commit_b.parse)(
            &json!({
                "promotions": [
                    {
                        "name": "Sam Lee",
                        "description": "Coworker.",
                        "promote": true,
                        "aliases": []
                    },
                    {
                        "name": "Jo",
                        "description": "Owner preferred name.",
                        "promote": true,
                        "aliases": []
                    }
                ],
                "merges": []
            })
            .to_string(),
            &thawed_prep_b,
            &state_b,
        )
        .unwrap();
        let plan_b = (commit_b.commit)(parsed_b, &thawed_prep_b, &state_b).unwrap();
        // The owner adds Jo to their names after both plans were prepared.
        fs::write(
            journal.join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera","preferred":"Jo","aliases":["Jordy"]}}"#,
        )
        .unwrap();
        let pub_plan_b =
            crate::writers::prepare_daily_publication(plan_b, &thawed_prep_b, &context).unwrap();
        let frozen_plan_b = serde_json::to_value(&pub_plan_b).unwrap();

        let jo_identity_action = frozen_plan_b["actions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| {
                a.get("owner").and_then(Value::as_str) == Some("identity")
                    && a.get("change")
                        .and_then(|c| c.get("entity_id"))
                        .and_then(Value::as_str)
                        == Some("jo")
            })
            .expect("frozen plan B must contain jo identity action");
        assert!(jo_identity_action["change"]["before"].is_null());
        assert_eq!(
            jo_identity_action["change"]["after"]["is_principal"],
            json!(true)
        );

        // Publish plan A through publish_identity_change / the attachment publisher
        for action in &pub_plan_a.actions {
            match action {
                crate::writers::PreparedDailyAction::Identity { change, .. } => {
                    solstone_core_entity::publish_identity_change(
                        &journal,
                        change,
                        true,
                        || Ok(()),
                        || Ok(()),
                    )
                    .unwrap();
                }
                crate::writers::PreparedDailyAction::Attachment { change } => {
                    solstone_core_facets::publish_review_attachment(
                        &journal,
                        change,
                        true,
                        || Ok(()),
                        || Ok(()),
                    )
                    .unwrap();
                }
                _ => {}
            }
        }

        // Store plan B as the daily unit's action_plan with generated_result and the frozen packet
        let identity_b =
            DailyUnitIdentity::new("20260108", "entities:entities_review", Some("work".into()));
        let mut record_b = DailyUnitRecord::new(identity_b.clone(), "E", "C");
        record_b.lock_token = Some("attempt-b".to_owned());
        record_b.packet_digest = Some(crate::daily_prepare::packet_digest(&packet_b));
        record_b.frozen_packet = Some(packet_b);
        record_b.generated_result = Some(json!({"response":"{}"}));
        record_b.action_plan = Some(frozen_plan_b.clone());
        save_daily_unit_record(&journal, &record_b).unwrap();

        let outcome = execute(
            json!({"name":"entities:entities_review","day":"20260108","facet":"work","lock_token":"attempt-b"})
                .as_object()
                .unwrap()
                .clone(),
            &context,
            &OneShotClient::at_path(root.path().join("no-model")),
            &mut Vec::new(),
        );

        let RuntimeOutcome::StageFailed(err) = outcome else {
            panic!("expected StageFailed, got {outcome:?}");
        };
        assert_eq!(err.phase, "conflict");
        assert_eq!(err.reason_code(), "daily_owner_conflict");
        assert_eq!(err.owner_conflict_kind(), Some("principal_grant_refused"));

        assert!(!journal.join("entities/jo/entity.json").exists());
        assert!(!journal.join("entities/jo/history").exists());

        let loaded_b = load_daily_unit_record(&journal, &identity_b)
            .unwrap()
            .unwrap();
        assert!(!loaded_b.has_uncommitted_started_receipt());

        // Sam Lee's owner-action receipt is committed, Sam is not principal, Sam has 1 history event
        let sam_receipt = loaded_b.receipts.iter().find(|r| {
            r.get("kind") == Some(&Value::String("owner_action".into()))
                && r.get("state") == Some(&Value::String("committed".into()))
        });
        assert!(sam_receipt.is_some());
        let sam_identity = solstone_core_entity::read_entity_identity(&journal, "sam_lee")
            .unwrap()
            .unwrap();
        assert_ne!(
            sam_identity.value().get("is_principal"),
            Some(&Value::Bool(true))
        );
        let sam_events = journal.join("entities/sam_lee/history/events");
        let sam_history_count = fs::read_dir(sam_events)
            .unwrap()
            .filter_map(Result::ok)
            .count();
        assert_eq!(sam_history_count, 1);

        assert_eq!(loaded_b.action_plan, Some(frozen_plan_b.clone()));
        assert!(loaded_b.generated_result.is_some());
        assert!(loaded_b.frozen_packet.is_some());

        let principals = solstone_core_entity::load_all_journal_entities(&journal)
            .unwrap()
            .into_iter()
            .filter(|e| e.is_principal() && solstone_core_entity::is_admissible_person(e))
            .collect::<Vec<_>>();
        assert_eq!(principals.len(), 1);
        assert_eq!(principals[0].id, "jordan_rivera");

        // Call execute again
        let outcome2 = execute(
            json!({"name":"entities:entities_review","day":"20260108","facet":"work","lock_token":"attempt-b"})
                .as_object()
                .unwrap()
                .clone(),
            &context,
            &OneShotClient::at_path(root.path().join("no-model")),
            &mut Vec::new(),
        );
        assert!(matches!(outcome2, RuntimeOutcome::StageFailed(_)));
        let sam_history_count2 = fs::read_dir(journal.join("entities/sam_lee/history/events"))
            .unwrap()
            .filter_map(Result::ok)
            .count();
        assert_eq!(sam_history_count2, 1);
        assert!(!journal.join("entities/jo/entity.json").exists());
        let principals2 = solstone_core_entity::load_all_journal_entities(&journal)
            .unwrap()
            .into_iter()
            .filter(|e| e.is_principal() && solstone_core_entity::is_admissible_person(e))
            .collect::<Vec<_>>();
        assert_eq!(principals2.len(), 1);
        let loaded_b2 = load_daily_unit_record(&journal, &identity_b)
            .unwrap()
            .unwrap();
        assert_eq!(loaded_b2.action_plan, Some(frozen_plan_b));
    }

    #[test]
    fn a_new_preparation_after_that_conflict_saves_the_other_owner_name_as_no_one() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path().join("journal");
        let context = ExecutionContext {
            journal: journal.clone(),
        };
        fs::create_dir_all(&journal).unwrap();
        solstone_core_facets::create_facet(&journal, "work", "Work", "", "", "", None).unwrap();
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera"}}"#,
        )
        .unwrap();

        for (day, name) in [
            ("20260106", "Jordan Rivera"),
            ("20260107", "Jordan Rivera"),
            ("20260106", "Jo"),
            ("20260107", "Jo"),
        ] {
            solstone_core_facets::upsert_detection_segment(
                &journal,
                "work",
                day,
                "090000_300",
                &[solstone_core_facets::DetectedEntityInput {
                    entity_type: "Person".to_owned(),
                    name: name.to_owned(),
                    description: "Collaborator.".to_owned(),
                }],
            )
            .unwrap();
        }

        // Before creating any person, prepare a Jo-only promotion
        let prep_orig = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day":"20260108", "facet":"work", "type":"generate", "max_output_tokens":1024,
                "prompt":"review", "model":"test-model", "provider":"test",
                "hook":{"pre":"entities:entities_review", "post":"entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let packet_orig = crate::daily_prepare::freeze(prep_orig, &context).unwrap();
        let (thawed_prep_orig, thawed_stage_orig) =
            crate::daily_prepare::thaw(&packet_orig).unwrap();
        let (spec_orig, state_orig) = thawed_stage_orig.unwrap();
        let commit_orig = spec_orig.commit.unwrap();
        let parsed_orig = (commit_orig.parse)(
            &json!({
                "promotions": [{
                    "name": "Jo",
                    "description": "Owner preferred name.",
                    "promote": true,
                    "aliases": []
                }],
                "merges": []
            })
            .to_string(),
            &thawed_prep_orig,
            &state_orig,
        )
        .unwrap();
        let plan_orig = (commit_orig.commit)(parsed_orig, &thawed_prep_orig, &state_orig).unwrap();
        // The owner adds Jo to their names after the plan was prepared.
        fs::write(
            journal.join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera","preferred":"Jo","aliases":["Jordy"]}}"#,
        )
        .unwrap();
        let pub_plan_orig =
            crate::writers::prepare_daily_publication(plan_orig, &thawed_prep_orig, &context)
                .unwrap();

        let jo_id_action = pub_plan_orig
            .actions
            .iter()
            .find_map(|a| match a {
                crate::writers::PreparedDailyAction::Identity { change, .. }
                    if change.entity_id == "jo" =>
                {
                    Some(change)
                }
                _ => None,
            })
            .expect("original plan must contain jo identity action");
        assert!(jo_id_action.before.is_none());
        assert_eq!(
            jo_id_action.after.get("is_principal"),
            Some(&Value::Bool(true))
        );

        let frozen_plan = serde_json::to_value(&pub_plan_orig).unwrap();

        // Save it on the daily-unit record
        let identity =
            DailyUnitIdentity::new("20260108", "entities:entities_review", Some("work".into()));
        let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
        record.lock_token = Some("attempt-conflicted".to_owned());
        record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet_orig));
        record.frozen_packet = Some(packet_orig);
        record.generated_result = Some(json!({"response":"{}"}));
        record.action_plan = Some(frozen_plan.clone());
        save_daily_unit_record(&journal, &record).unwrap();

        // Only after that plan is saved, create Jordan Rivera so Jordan is the principal
        solstone_core_facets::attach_or_reactivate_entity_for_owner(
            &journal,
            "work",
            "Person",
            "Jordan Rivera",
            "Owner.",
        )
        .unwrap();

        // Call execute once
        let outcome = execute(
            json!({"name":"entities:entities_review","day":"20260108","facet":"work","lock_token":"attempt-conflicted"})
                .as_object()
                .unwrap()
                .clone(),
            &context,
            &OneShotClient::at_path(root.path().join("no-model")),
            &mut Vec::new(),
        );

        let RuntimeOutcome::StageFailed(err) = outcome else {
            panic!("expected StageFailed, got {outcome:?}");
        };
        assert_eq!(err.phase, "conflict");
        assert_eq!(err.reason_code(), "daily_owner_conflict");
        assert_eq!(err.owner_conflict_kind(), Some("principal_grant_refused"));
        assert!(!journal.join("entities/jo/entity.json").exists());

        let loaded_rec1 = load_daily_unit_record(&journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(loaded_rec1.action_plan, Some(frozen_plan.clone()));

        // A fresh preparation knows Jo is the owner, and the owner is already
        // in this facet, so there is no one to review and nothing to save as Jo.
        let prep_new = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day":"20260108", "facet":"work", "type":"generate", "max_output_tokens":1024,
                "prompt":"review", "model":"test-model", "provider":"test",
                "hook":{"pre":"entities:entities_review", "post":"entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let packet_new = crate::daily_prepare::freeze(prep_new, &context).unwrap();
        let (thawed_prep_new, _) = crate::daily_prepare::thaw(&packet_new).unwrap();
        assert_eq!(
            thawed_prep_new.config.get("skip_reason"),
            Some(&json!("no_candidates"))
        );
        assert!(!journal.join("entities/jo/entity.json").exists());

        let principals = solstone_core_entity::load_all_journal_entities(&journal)
            .unwrap()
            .into_iter()
            .filter(|e| e.is_principal() && solstone_core_entity::is_admissible_person(e))
            .collect::<Vec<_>>();
        assert_eq!(principals.len(), 1);
        assert_eq!(principals[0].id, "jordan_rivera");

        let loaded_rec2 = load_daily_unit_record(&journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(loaded_rec2.action_plan, Some(frozen_plan));
    }

    /// Publishes one retained review response for people detected on two days.
    fn publish_review_batch(
        root: &Path,
        names: &[&str],
        promotions: Value,
    ) -> (ExecutionContext, RuntimeOutcome, DailyUnitRecord) {
        let context = ExecutionContext {
            journal: root.join("journal"),
        };
        fs::create_dir_all(&context.journal).unwrap();
        solstone_core_facets::create_facet(&context.journal, "work", "Work", "", "", "", None)
            .unwrap();
        let detected = names
            .iter()
            .map(|name| solstone_core_facets::DetectedEntityInput {
                entity_type: "Person".to_owned(),
                name: (*name).to_owned(),
                description: "Collaborator.".to_owned(),
            })
            .collect::<Vec<_>>();
        for day in ["20260106", "20260107"] {
            solstone_core_facets::upsert_detection_segment(
                &context.journal,
                "work",
                day,
                "090000_300",
                &detected,
            )
            .unwrap();
        }
        let prepared = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day":"20260108", "facet":"work", "type":"generate", "max_output_tokens":1024,
                "prompt":"review", "model":"test-model", "provider":"test",
                "hook":{"pre":"entities:entities_review", "post":"entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
        let identity =
            DailyUnitIdentity::new("20260108", "entities:entities_review", Some("work".into()));
        let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
        record.lock_token = Some("attempt".to_owned());
        record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
        record.frozen_packet = Some(packet);
        record.generated_result =
            Some(json!({"response":json!({"promotions":promotions,"merges":[]}).to_string()}));
        save_daily_unit_record(&context.journal, &record).unwrap();
        let outcome = execute(
            json!({"name":"entities:entities_review","day":"20260108","facet":"work","lock_token":"attempt"})
                .as_object()
                .unwrap()
                .clone(),
            &context,
            &OneShotClient::at_path(root.join("no-model")),
            &mut Vec::new(),
        );
        let record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        (context, outcome, record)
    }

    fn assert_every_action_committed(outcome: &RuntimeOutcome, record: &DailyUnitRecord) {
        assert!(
            matches!(outcome, RuntimeOutcome::Finished { .. }),
            "expected the batch to publish, got {outcome:?}"
        );
        assert_eq!(record.status, DailyUnitStatus::Committed);
        let plan: PreparedDailyPublication =
            serde_json::from_value(record.action_plan.clone().unwrap()).unwrap();
        let owner_actions = record
            .receipts
            .iter()
            .filter(|receipt| receipt["kind"] == "owner_action")
            .collect::<Vec<_>>();
        assert_eq!(owner_actions.len(), plan.actions.len());
        assert!(
            owner_actions
                .iter()
                .all(|receipt| receipt["state"] == "committed")
        );
    }

    fn aliases_of(journal: &Path, entity_id: &str) -> Vec<String> {
        solstone_core_entity::read_entity_identity(journal, entity_id)
            .unwrap()
            .unwrap()
            .value()
            .get("aka")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn recovery_refuses_an_unproven_review_even_when_the_link_matches() {
        use solstone_core_system::daily_coverage::{CoverageState, UnitCoverage};
        let root = tempfile::tempdir().unwrap();
        let (context, outcome, mut record) = publish_review_batch(
            root.path(),
            &["Ali"],
            json!([{"name":"Ali","description":"Designer.","promote":true,"aliases":[]}]),
        );
        assert_every_action_committed(&outcome, &record);
        let plan: PreparedDailyPublication =
            serde_json::from_value(record.action_plan.clone().unwrap()).unwrap();
        let link = plan
            .actions
            .iter()
            .position(|a| matches!(a, crate::writers::PreparedDailyAction::Attachment { .. }))
            .unwrap();
        record.receipts.truncate(link + 1);
        record.receipts[link]["state"] = json!("started");
        record.lock_token = Some("attempt".into());
        record.accepted = None;
        record.status = DailyUnitStatus::Unfinished;
        record.generated_result =
            Some(json!({"response":json!({"promotions":[],"merges":[]}).to_string()}));
        let unit = UnitCoverage {
            identity: record.identity.clone(),
            evidence_revision: "E".into(),
            contract_digest: "C".into(),
            state: CoverageState::Outstanding,
            reason_code: None,
            earlier_version: None,
            owed_by: Some("unconfirmed_write".into()),
        };
        save_daily_unit_record(&context.journal, &record).unwrap();
        assert!(!crate::daily_recovery::finish_interrupted(
            &context.journal,
            &unit,
            &|| Ok(())
        ));
        assert_eq!(
            load_daily_unit_record(&context.journal, &unit.identity).unwrap(),
            Some(record)
        );
    }

    #[test]
    fn a_later_promotion_skips_an_alias_an_earlier_promotion_names() {
        let root = tempfile::tempdir().unwrap();
        let (context, outcome, record) = publish_review_batch(
            root.path(),
            &["Ali", "Alice Smith"],
            json!([
                {"name":"Ali", "description":"Designer.", "promote":true, "aliases":[]},
                {"name":"Alice Smith", "description":"Engineer.", "promote":true,
                    "aliases":["Ali", "Ally"]},
            ]),
        );
        assert_every_action_committed(&outcome, &record);
        let attached = solstone_core_facets::list_scoped_facet_entities(
            &context.journal,
            "work",
            false,
            false,
        )
        .unwrap()
        .into_iter()
        .map(|entity| entity.entity_id)
        .collect::<std::collections::BTreeSet<_>>();
        assert!(attached.contains("ali") && attached.contains("alice_smith"));
        assert_eq!(aliases_of(&context.journal, "alice_smith"), ["Ally"]);
    }

    #[test]
    fn two_promotions_sharing_an_alias_give_it_to_the_first() {
        let root = tempfile::tempdir().unwrap();
        let (context, outcome, record) = publish_review_batch(
            root.path(),
            &["Alice Smith", "Alan Shore"],
            json!([
                {"name":"Alice Smith", "description":"Engineer.", "promote":true,
                    "aliases":["AS"]},
                {"name":"Alan Shore", "description":"Counsel.", "promote":true,
                    "aliases":["as", "Shore"]},
            ]),
        );
        assert_every_action_committed(&outcome, &record);
        assert_eq!(aliases_of(&context.journal, "alice_smith"), ["AS"]);
        assert_eq!(aliases_of(&context.journal, "alan_shore"), ["Shore"]);
    }

    struct ClearPublicationBarrier;
    impl Drop for ClearPublicationBarrier {
        fn drop(&mut self) {
            crate::daily_location::set_publication_location_barrier(None);
        }
    }

    fn write_location_bytes(journal: &Path, bytes: &[u8]) -> std::path::PathBuf {
        let path = journal.join("chronicle/20260101/phone/120000_1/location.jsonl");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        path
    }

    fn activate_location(journal: &Path) {
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            r#"{"identity":{"timezone":"UTC"},"daily_inputs":{"location":{"location-words-1":"20260101"}}}"#,
        )
        .unwrap();
    }

    fn stamp_fingerprint(journal: &Path, identity: &DailyUnitIdentity, failure_count: u32) {
        let mut record = load_daily_unit_record(journal, identity).unwrap().unwrap();
        let fingerprint =
            solstone_core_location::daily_location_fingerprint(journal, "20260101").unwrap();
        let packet = record.frozen_packet.as_mut().unwrap();
        packet["prepared"]["config"]["_daily_location_fingerprint"] = json!(fingerprint);
        record.packet_digest = Some(crate::daily_prepare::packet_digest(packet));
        record.failure_count = failure_count;
        save_daily_unit_record(journal, &record).unwrap();
    }

    #[test]
    fn retained_clipped_generation_resumes_and_reuses_partial_publication() {
        let root = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(root.path(), true);
        let mut record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        record.generated_result.as_mut().unwrap()["input_budget"] =
            json!({"clipped":true,"dropped_entries":2,"dropped_chars":700});
        save_daily_unit_record(&context.journal, &record).unwrap();
        let no_generate = |_: &solstone_core_generate::GenerateRequest| -> Result<
            solstone_core_generate::GenerateResponse,
            solstone_core_generate::ClientError,
        > { panic!("retained output must not regenerate") };
        for _ in 0..2 {
            let outcome = execute(request.clone(), &context, &no_generate, &mut Vec::new());
            let RuntimeOutcome::Finished {
                output, degraded, ..
            } = outcome
            else {
                panic!("{outcome:?}");
            };
            assert!(output.contains("Left out:"));
            assert_eq!(degraded.unwrap()["reason"], "partial_input");
        }
        let saved = fs::read_to_string(
            context
                .journal
                .join("chronicle/20260101/talents/morning_briefing.md"),
        )
        .unwrap();
        assert!(saved.contains("Left out:"));
        let path = context
            .journal
            .join("chronicle/20260101/talents/morning_briefing.md");
        let receipt =
            solstone_core_format::stored_markdown::talent_receipt_path(&context.journal, &path)
                .unwrap();
        let metadata: Value = serde_json::from_slice(&fs::read(receipt).unwrap()).unwrap();
        assert_eq!(metadata["spans"].as_array().unwrap().len(), 1);
        let source = solstone_core_format::stored_markdown::project_talent_output(
            &context.journal,
            &path,
            &saved,
            "en-XA",
        )
        .expect("the retained generation supplied the clipped-input span");
        let notice = solstone_core_format::stored_markdown::Message::PartialInput;
        let (body, _) = saved.rsplit_once(&notice.render("en-US")).unwrap();
        assert_eq!(source, format!("{body}{}\n", notice.render("en-XA")));

        let record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(
            record.generated_result.as_ref().unwrap()["input_budget"]["dropped_entries"],
            2
        );
    }

    #[test]
    fn receipt_free_matching_fingerprint_resumes_stored_bytes() {
        let root = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(root.path(), true);
        activate_location(&context.journal);
        stamp_fingerprint(&context.journal, &identity, 4);
        let before = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(
            crate::daily_location::daily_location_freshness(
                &context.journal,
                "morning_briefing",
                "20260101",
                before.frozen_packet.as_ref(),
            ),
            Ok(crate::daily_location::DailyLocationFreshness::Reuse)
        );
        let stored = before.frozen_packet.clone();
        let generated = before.generated_result.clone();
        let outcome = execute(
            request,
            &context,
            &OneShotClient::at_path(root.path().join("no-model")),
            &mut Vec::new(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::Finished { .. }),
            "{outcome:?}"
        );
        let record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(record.failure_count, 4);
        assert_ne!(record.status, DailyUnitStatus::Capped);
        assert_eq!(record.status, DailyUnitStatus::Committed);
        assert_eq!(record.frozen_packet, stored);
        assert!(record.generated_result.is_some());
        assert_eq!(
            record
                .generated_result
                .as_ref()
                .and_then(|value| value.get("response")),
            generated.as_ref().and_then(|value| value.get("response"))
        );
        let output = fs::read_to_string(
            context
                .journal
                .join("chronicle/20260101/talents/morning_briefing.md"),
        )
        .unwrap();
        assert!(output.contains("retained evidence result"));
        assert!(record.receipts.iter().any(|receipt| {
            receipt["kind"] == "owner_action" && receipt["state"] == "committed"
        }));
    }

    #[test]
    fn fingerprint_change_before_dispatch_during_generation_and_before_saved_response_refuses_without_spending_failure_count()
     {
        let _barrier = ClearPublicationBarrier;
        let during = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(during.path(), true);
        activate_location(&context.journal);
        let path = write_location_bytes(&context.journal, b"one\n");
        stamp_fingerprint(&context.journal, &identity, 4);
        crate::daily_location::set_publication_location_barrier(Some(Box::new(move || {
            fs::write(&path, b"two\n").unwrap();
        })));
        let outcome = execute(
            request,
            &context,
            &OneShotClient::at_path(during.path().join("no-model")),
            &mut Vec::new(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::Skipped { .. }),
            "{outcome:?}"
        );
        let record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(record.failure_count, 4);
        assert_eq!(record.status, DailyUnitStatus::Unfinished);
        assert!(record.frozen_packet.is_none());
        assert!(record.packet_digest.is_none());
        assert!(record.generated_result.is_none());
        assert!(record.action_plan.is_none());
        assert!(
            !record
                .receipts
                .iter()
                .any(|receipt| receipt["kind"] == "owner_action")
        );
        crate::daily_location::set_publication_location_barrier(None);

        let saved = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(saved.path(), true);
        activate_location(&context.journal);
        write_location_bytes(&context.journal, b"one\n");
        stamp_fingerprint(&context.journal, &identity, 4);
        write_location_bytes(&context.journal, b"two\n");
        let outcome = execute(
            request,
            &context,
            &OneShotClient::at_path(saved.path().join("no-model")),
            &mut Vec::new(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::Skipped { .. }),
            "{outcome:?}"
        );
        let record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(record.failure_count, 4);
        assert_ne!(record.status, DailyUnitStatus::Capped);
        assert!(record.frozen_packet.is_none());
        assert!(record.generated_result.is_none());
    }

    #[test]
    fn entities_review_prewrite_conflict_still_reprepares() {
        let root = tempfile::tempdir().unwrap();
        let context = ExecutionContext {
            journal: root.path().join("journal"),
        };
        fs::create_dir_all(&context.journal).unwrap();
        activate_location(&context.journal);
        solstone_core_facets::create_facet(&context.journal, "work", "Work", "", "", "", None)
            .unwrap();
        for (day, name) in [
            ("20260101", "Marcus Feldhaus"),
            ("20260102", "Marcus Feldhans"),
        ] {
            // A pair is asked only when both names are saved entities.
            let id = solstone_core_entity_matching::entity_slug(name);
            solstone_core_entity::save_entity_identity(
                &context.journal,
                &id,
                &json!({"id": id, "name": name, "type": "Person"}),
                None,
            )
            .unwrap();
            solstone_core_facets::upsert_detection_segment(
                &context.journal,
                "work",
                day,
                "090000_300",
                &[solstone_core_facets::DetectedEntityInput {
                    entity_type: "Person".to_owned(),
                    name: name.to_owned(),
                    description: "Recurring collaborator.".to_owned(),
                }],
            )
            .unwrap();
        }
        let source = solstone_core_entity_matching::entity_slug("Marcus Feldhaus");
        let target = solstone_core_entity_matching::entity_slug("Marcus Feldhans");
        let propose = |day: &str, summary: &str| {
            let proposal = json!({"facet":"work", "day":day, "source":"Marcus Feldhaus", "source_slug":source,
                "target":"Marcus Feldhans", "target_slug":target, "summary":summary});
            let batch =
                solstone_core_entity::prepare_merge_proposals(&context.journal, &[proposal])
                    .unwrap();
            solstone_core_entity::publish_merge_proposals(
                &context.journal,
                &batch,
                true,
                || Ok(()),
                || Ok(()),
            )
            .unwrap();
        };
        propose("20260105", "first");
        let location = context
            .journal
            .join("chronicle/20260108/phone/120000_1/location.jsonl");
        fs::create_dir_all(location.parent().unwrap()).unwrap();
        fs::write(&location, b"before\n").unwrap();
        let prepared = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day":"20260108", "facet":"work", "type":"generate", "max_output_tokens":1024,
                "prompt":"review", "model":"test-model", "provider":"test",
                "hook":{"pre":"entities:entities_review", "post":"entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
        assert!(
            packet["prepared"]["config"]
                .get("_daily_location_fingerprint")
                .is_none()
        );
        let identity =
            DailyUnitIdentity::new("20260108", "entities:entities_review", Some("work".into()));
        let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
        record.lock_token = Some("attempt".to_owned());
        record.packet_digest = Some(crate::daily_prepare::packet_digest(&packet));
        record.frozen_packet = Some(packet);
        record.failure_count = 0;
        record.generated_result = Some(json!({"response":json!({"promotions":[],
            "merges":[{"source":"Marcus Feldhaus", "canonical":"Marcus Feldhans", "evidence":"same person"}]})
        .to_string()}));
        save_daily_unit_record(&context.journal, &record).unwrap();
        fs::write(&location, b"after\n").unwrap();
        propose("20260106", "second");
        let outcome = execute(
            json!({"name":"entities:entities_review","day":"20260108","facet":"work","lock_token":"attempt"})
                .as_object()
                .unwrap()
                .clone(),
            &context,
            &OneShotClient::at_path(root.path().join("no-model")),
            &mut Vec::new(),
        );
        let RuntimeOutcome::StageFailed(error) = outcome else {
            panic!("expected a merge proposal conflict, got {outcome:?}")
        };
        assert_eq!(error.phase, "conflict");
        assert_eq!(
            error.owner_conflict_kind(),
            Some("merge_proposal_preparation")
        );
        let record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(record.failure_count, 1);
        assert_ne!(record.status, DailyUnitStatus::Capped);
        assert!(record.frozen_packet.is_none());
        assert!(record.generated_result.is_none());
    }

    #[test]
    fn unreadable_place_store_accuracy_record_and_segment_listing_leave_failure_count() {
        let places = tempfile::tempdir().unwrap();
        let (context, identity, _) = fixture(places.path(), true);
        activate_location(&context.journal);
        stamp_fingerprint(&context.journal, &identity, 4);
        fs::create_dir_all(context.journal.join("solstone/apps/map")).unwrap();
        fs::write(context.journal.join("solstone/apps/map/places.json"), b"{").unwrap();
        let (outcome, record) = {
            let request =
                json!({"name":"morning_briefing","day":"20260101","lock_token":"attempt-1"})
                    .as_object()
                    .unwrap()
                    .clone();
            let outcome = execute(
                request,
                &context,
                &OneShotClient::at_path(places.path().join("no-model")),
                &mut Vec::new(),
            );
            let record = load_daily_unit_record(&context.journal, &identity)
                .unwrap()
                .unwrap();
            (outcome, record)
        };
        assert!(
            matches!(outcome, RuntimeOutcome::Skipped { .. }),
            "{outcome:?}"
        );
        assert_eq!(record.failure_count, 4);
        assert!(record.frozen_packet.is_some());
        assert_eq!(record.status, DailyUnitStatus::Unfinished);

        let accuracy = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(accuracy.path(), true);
        activate_location(&context.journal);
        stamp_fingerprint(&context.journal, &identity, 4);
        let installed = context
            .journal
            .join("cache/location/accuracy/installed.json");
        fs::create_dir_all(installed.parent().unwrap()).unwrap();
        fs::write(&installed, b"{").unwrap();
        let outcome = execute(
            request,
            &context,
            &OneShotClient::at_path(accuracy.path().join("no-model")),
            &mut Vec::new(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::Skipped { .. }),
            "{outcome:?}"
        );
        let record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(record.failure_count, 4);
        assert!(record.frozen_packet.is_some());
        assert!(record.generated_result.is_some());

        let listing = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(listing.path(), true);
        activate_location(&context.journal);
        stamp_fingerprint(&context.journal, &identity, 4);
        let odd = context
            .journal
            .join("chronicle/20260101")
            .join(std::ffi::OsStr::from_bytes(&[0xff]));
        // APFS refuses a name that is not UTF-8 (EILSEQ), so this sub-case runs
        // only where the filesystem stores the raw bytes, as Linux does.
        match fs::create_dir_all(&odd) {
            Err(error) if error.raw_os_error() == Some(nix::libc::EILSEQ) => return,
            created => created.unwrap(),
        }
        fs::write(odd.join("location.jsonl"), b"bytes").unwrap();
        let outcome = execute(
            request,
            &context,
            &OneShotClient::at_path(listing.path().join("no-model")),
            &mut Vec::new(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::Skipped { .. }),
            "{outcome:?}"
        );
        let record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(record.failure_count, 4);
        assert_ne!(record.status, DailyUnitStatus::Capped);
        assert!(record.frozen_packet.is_some());
        assert!(record.generated_result.is_some());
    }

    #[test]
    fn deleting_location_jsonl_with_stream_updated_unmoved_is_stale() {
        let root = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(root.path(), true);
        activate_location(&context.journal);
        let location = write_location_bytes(&context.journal, b"present\n");
        stamp_fingerprint(&context.journal, &identity, 4);
        let marker = context
            .journal
            .join("chronicle/20260101/health/stream.updated");
        fs::create_dir_all(marker.parent().unwrap()).unwrap();
        fs::write(&marker, b"{\"generation\":7}").unwrap();
        fs::remove_file(&location).unwrap();
        let outcome = execute(
            request,
            &context,
            &OneShotClient::at_path(root.path().join("no-model")),
            &mut Vec::new(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::Skipped { .. }),
            "{outcome:?}"
        );
        assert_eq!(fs::read(&marker).unwrap(), b"{\"generation\":7}");
        let record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(record.failure_count, 4);
        assert_eq!(record.status, DailyUnitStatus::Unfinished);
        assert!(record.frozen_packet.is_none());
        assert!(record.generated_result.is_none());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn publication_holds_the_admission_guard_until_the_started_receipt() {
        let _barrier = ClearPublicationBarrier;
        let held = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(held.path(), true);
        activate_location(&context.journal);
        stamp_fingerprint(&context.journal, &identity, 4);
        let (sender, receiver) = std::sync::mpsc::channel();
        let journal = context.journal.clone();
        crate::daily_location::set_publication_location_barrier(Some(Box::new(move || {
            let error = solstone_core_journal_io::hold_lock(
                journal.join("health").join("daily-location-admission"),
                solstone_core_journal_io::LockOptions {
                    timeout: std::time::Duration::from_millis(50),
                    ..solstone_core_journal_io::LockOptions::default()
                },
            );
            let timed_out = matches!(
                error,
                Err(solstone_core_journal_io::LockError::Timeout(timeout))
                    if timeout.timeout == std::time::Duration::from_millis(50)
            );
            sender.send(timed_out).unwrap();
        })));
        let outcome = execute(
            request,
            &context,
            &OneShotClient::at_path(held.path().join("no-model")),
            &mut Vec::new(),
        );
        assert!(receiver.recv().unwrap());
        assert!(
            matches!(outcome, RuntimeOutcome::Finished { .. }),
            "{outcome:?}"
        );
        let record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(record.failure_count, 4);
        assert!(record.receipts.iter().any(|receipt| {
            receipt["kind"] == "owner_action" && receipt["state"] == "committed"
        }));
        assert!(
            !record
                .receipts
                .iter()
                .any(|receipt| receipt["kind"] == "owner_action" && receipt["state"] == "started")
        );
        assert!(
            context
                .journal
                .join("chronicle/20260101/talents/morning_briefing.md")
                .is_file()
        );
        crate::daily_location::set_publication_location_barrier(None);

        let changed = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(changed.path(), true);
        activate_location(&context.journal);
        let path = write_location_bytes(&context.journal, b"one\n");
        stamp_fingerprint(&context.journal, &identity, 4);
        crate::daily_location::set_publication_location_barrier(Some(Box::new(move || {
            fs::write(&path, b"two\n").unwrap();
        })));
        let outcome = execute(
            request,
            &context,
            &OneShotClient::at_path(changed.path().join("no-model")),
            &mut Vec::new(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::Skipped { .. }),
            "{outcome:?}"
        );
        let record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(record.failure_count, 4);
        assert_ne!(record.status, DailyUnitStatus::Capped);
        assert!(
            !record
                .receipts
                .iter()
                .any(|receipt| receipt["kind"] == "owner_action")
        );
        assert!(record.frozen_packet.is_none());
        assert!(record.generated_result.is_none());
    }
    #[test]
    fn a_frozen_daily_talent_logs_its_request_when_the_owner_turns_logging_on() {
        use solstone_core_generate::{
            ClientError, GenerateExecutor, GenerateRequest, GenerateResponse,
        };
        use std::sync::Mutex;
        #[derive(Default)]
        struct Capture(Mutex<Vec<GenerateRequest>>);
        impl GenerateExecutor for Capture {
            fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
                self.0.lock().unwrap().push(request.clone());
                Ok(solstone_core_generate::decode_one_shot_response(
                    &crate::test_support::generated_response_value(
                        r#"{"needs_attention":[]}"#,
                        Value::Null,
                    )
                    .to_string(),
                )
                .unwrap())
            }
        }
        for enabled in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let (context, _, request) = fixture(root.path(), false);
            fs::create_dir_all(context.journal.join("config")).unwrap();
            fs::write(
                context.journal.join("config/journal.json"),
                json!({"debug":{"log_talent_requests":enabled}}).to_string(),
            )
            .unwrap();
            let capture = Capture::default();
            let mut output = Vec::new();
            execute(request, &context, &capture, &mut output);
            let sent = capture.0.lock().unwrap();
            assert_eq!(sent.len(), 1, "the frozen briefing reached the model");
            let logged: Vec<Value> = output
                .split(|byte| *byte == b'\n')
                .filter_map(|line| serde_json::from_slice::<Value>(line).ok())
                .filter(|event| event["event"] == "generate_input")
                .collect();
            if !enabled {
                assert!(logged.is_empty(), "{logged:?}");
                continue;
            }
            assert_eq!(logged.len(), 1);
            let replayed =
                solstone_core_generate::decode_one_shot_request(&logged[0]["input"].to_string())
                    .unwrap();
            assert_eq!(replayed, sent[0]);
        }
    }

    #[test]
    fn stale_before_generation_does_not_call_the_model() {
        let root = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(root.path(), false);
        activate_location(&context.journal);
        stamp_fingerprint(&context.journal, &identity, 4);
        write_location_bytes(&context.journal, b"late arrival\n");
        let outcome = execute(
            request,
            &context,
            &OneShotClient::at_path(root.path().join("must-not-be-called")),
            &mut Vec::new(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::Skipped { .. }),
            "{outcome:?}"
        );
        let record = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert!(record.generated_result.is_none());
        assert!(record.frozen_packet.is_none());
        assert_eq!(record.failure_count, 4);
    }

    #[test]
    fn owner_action_recovery_ignores_deleted_and_unreadable_location_without_replay() {
        for state in ["committed", "started"] {
            let root = tempfile::tempdir().unwrap();
            let (context, identity, request) = fixture(root.path(), true);
            activate_location(&context.journal);
            let raw = write_location_bytes(&context.journal, b"present\n");
            stamp_fingerprint(&context.journal, &identity, 4);
            let client = OneShotClient::at_path(root.path().join("must-not-be-called"));
            let first = execute(request.clone(), &context, &client, &mut Vec::new());
            assert!(
                matches!(first, RuntimeOutcome::Finished { .. }),
                "{first:?}"
            );
            let mut before = load_daily_unit_record(&context.journal, &identity)
                .unwrap()
                .unwrap();
            before.status = DailyUnitStatus::Unfinished;
            before.accepted = None;
            for receipt in &mut before.receipts {
                if receipt["kind"] == "owner_action" {
                    receipt["state"] = json!(state);
                }
            }
            save_daily_unit_record(&context.journal, &before).unwrap();
            fs::remove_file(raw).unwrap();
            let accuracy = solstone_core_location::accuracy::accuracy_root(&context.journal);
            fs::create_dir_all(&accuracy).unwrap();
            fs::write(accuracy.join("installed.json"), b"{").unwrap();
            let output = context
                .journal
                .join("chronicle/20260101/talents/morning_briefing.md");
            let bytes = fs::read(&output).unwrap();
            let recovered = execute(request, &context, &client, &mut Vec::new());
            assert!(
                matches!(recovered, RuntimeOutcome::Finished { .. }),
                "{state}: {recovered:?}"
            );
            let after = load_daily_unit_record(&context.journal, &identity)
                .unwrap()
                .unwrap();
            assert_eq!(after.frozen_packet, before.frozen_packet);
            assert_eq!(after.packet_digest, before.packet_digest);
            assert_eq!(after.action_plan, before.action_plan);
            assert_eq!(
                after.generated_result.as_ref().unwrap()["response"],
                before.generated_result.as_ref().unwrap()["response"]
            );
            assert_eq!(fs::read(output).unwrap(), bytes);
            assert!(!after.has_uncommitted_started_receipt());
        }
    }

    #[test]
    fn moved_named_place_refuses_saved_response_without_raw_changes() {
        use solstone_core_location::places::{Place, PlaceStore};
        let root = tempfile::tempdir().unwrap();
        let (context, identity, request) = fixture(root.path(), true);
        activate_location(&context.journal);
        write_location_bytes(&context.journal, b"{\"schema\":\"solstone.location.segment/1\",\"source\":\"location\",\"kind\":\"location\",\"accuracy\":\"full\"}\n{\"schema\":\"solstone.location.visit/1\",\"arrival\":\"2026-01-01T12:00:00Z\",\"departure\":\"2026-01-01T13:00:00Z\",\"lat\":39.7527,\"lon\":-105.0001,\"h_acc\":25}\n");
        PlaceStore {
            version: 1,
            places: vec![Place {
                id: "same".into(),
                latitude: 39.7527,
                longitude: -105.0001,
                name: Some("Studio".into()),
                alias: None,
                hidden: false,
                days: Vec::new(),
                dormant: false,
            }],
        }
        .write(&context.journal)
        .unwrap();
        stamp_fingerprint(&context.journal, &identity, 4);
        PlaceStore::update(&context.journal, |store| store.places[0].latitude += 1.0).unwrap();
        let outcome = execute(
            request,
            &context,
            &OneShotClient::at_path(root.path().join("no-model")),
            &mut Vec::new(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::Skipped { .. }),
            "{outcome:?}"
        );
        let after = load_daily_unit_record(&context.journal, &identity)
            .unwrap()
            .unwrap();
        assert!(after.frozen_packet.is_none());
        assert!(after.receipts.is_empty());
        assert_eq!(after.failure_count, 4);
    }
    #[test]
    fn unusable_advertised_accuracy_pack_refuses_and_restoration_publishes() {
        use sha2::{Digest, Sha256};
        for broken in ["missing", "truncated", "unreadable", "same-size-corruption"] {
            let root = tempfile::tempdir().unwrap();
            let (context, identity, request) = fixture(root.path(), true);
            activate_location(&context.journal);
            let bytes = fs::read(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../solstone-core-location/fixtures/accuracy/venues.slpk"),
            )
            .unwrap();
            let accuracy = solstone_core_location::accuracy::accuracy_root(&context.journal);
            let pack = accuracy.join("test/venues.slpk");
            fs::create_dir_all(pack.parent().unwrap()).unwrap();
            fs::write(&pack, &bytes).unwrap();
            fs::write(accuracy.join("installed.json"), serde_json::to_vec(&json!({"version":"test","files":[{"file":"venues.slpk","sha256":format!("{:x}", Sha256::digest(&bytes)),"size_bytes":bytes.len()}]})).unwrap()).unwrap();
            stamp_fingerprint(&context.journal, &identity, 4);
            let before = load_daily_unit_record(&context.journal, &identity)
                .unwrap()
                .unwrap();
            match broken {
                "missing" => fs::remove_file(&pack).unwrap(),
                "truncated" => fs::write(&pack, &bytes[..12]).unwrap(),
                "same-size-corruption" => {
                    let mut corrupt = bytes.clone();
                    *corrupt.last_mut().unwrap() ^= 1;
                    fs::write(&pack, corrupt).unwrap();
                }
                _ => {
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        fs::set_permissions(&pack, fs::Permissions::from_mode(0o000)).unwrap();
                    }
                    #[cfg(not(unix))]
                    {
                        fs::remove_file(&pack).unwrap();
                        fs::create_dir(&pack).unwrap();
                    }
                }
            }
            let client = OneShotClient::at_path(root.path().join("no-model"));
            let refused = execute(request.clone(), &context, &client, &mut Vec::new());
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if pack.exists() {
                    fs::set_permissions(&pack, fs::Permissions::from_mode(0o600)).unwrap();
                }
            }
            #[cfg(not(unix))]
            {
                if pack.is_dir() {
                    fs::remove_dir(&pack).unwrap();
                }
            }
            assert!(
                matches!(refused, RuntimeOutcome::Skipped { .. }),
                "{broken}: {refused:?}"
            );
            let after = load_daily_unit_record(&context.journal, &identity)
                .unwrap()
                .unwrap();
            assert_eq!(
                after, before,
                "unreadability retains pending bytes and allowances"
            );
            fs::write(&pack, &bytes).unwrap();
            let restored = execute(request, &context, &client, &mut Vec::new());
            assert!(
                matches!(restored, RuntimeOutcome::Finished { .. }),
                "{broken}: {restored:?}"
            );
        }
    }
}
