// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Complete an interrupted publication from its original saved generation.
//! Refusal leaves the normal hold in place. This path never calls a provider.
use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Value, json};
use solstone_core_entity::{self as entity, ObservationRow, PreparedObservationBatch};
use solstone_core_journal_io::{self as io, DailyUnitRecord, DailyUnitStatus};
use solstone_core_system::daily_coverage::{self, UnitCoverage};

use crate::writers::{PreparedDailyAction as Action, PreparedDailyPublication, daily};
use crate::{ExecutionContext, PreparedTalent, RuntimeOutcome, daily_execution, daily_prepare};

/// Called only for past-day work admitted by the supervisor. A competing
/// executor or a changed record wins. Never fail other units on this day.
pub fn finish_interrupted(
    journal: &Path,
    unit: &UnitCoverage,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> bool {
    if io::read_only_locks_enabled()
        || !unit.state.is_owed()
        || !matches!(
            unit.owed_by.as_deref(),
            Some("conflict" | "unconfirmed_write")
        )
        || unit.identity.name == "daily_schedule"
        || checkpoint().is_err()
    {
        return false;
    }
    let Ok(_claim) = io::claim_daily_execution(journal, &unit.identity) else {
        return false;
    };
    let today = daily_coverage::local_day(journal, jiff::Timestamp::now());
    if unit.identity.day >= today {
        return false;
    }
    let context = ExecutionContext {
        journal: journal.into(),
    };
    let result = io::with_existing_daily_unit_authority(journal, &unit.identity, |authority| {
        let record = authority.record().expect("existing");
        if record.status.is_terminal_success()
            || !daily_coverage::left_by_automatic_run(
                record,
                &unit.evidence_revision,
                &unit.contract_digest,
                &today,
                journal,
            )
            || !(record.has_uncommitted_started_receipt()
                || record.resuming_publication()
                || daily_coverage::partial_observations(record))
        {
            return Ok(false);
        }
        let Some((prepared, stage)) = validated(journal, record) else {
            return Ok(false);
        };
        let Ok(generated) = daily_execution::retained_response(
            record.generated_result.as_ref().expect("validated"),
        ) else {
            return Ok(false);
        };
        if checkpoint().is_err() {
            return Ok(false);
        }
        // The execution claim excludes a live worker. Fence its delayed
        // terminal status and token on the first durable advance.
        let token = format!(
            "recovery-{}",
            record.packet_digest.as_deref().expect("validated")
        );
        let record = authority.record_mut().as_mut().expect("existing");
        record.lock_token = Some(token.clone());
        record.use_id = None;
        record.reason_code = Some("daily_publication_recovery".into());
        record.status = DailyUnitStatus::Unfinished;
        Ok(matches!(
            daily_execution::publish(
                authority,
                &token,
                &prepared,
                stage.as_ref(),
                &context,
                generated,
                false,
                &mut std::io::sink(),
                None,
                &solstone_core_generate::Cancellation::never(),
                Some(checkpoint),
            ),
            Ok(RuntimeOutcome::Finished { .. })
        ))
    });
    matches!(result, Ok(true))
}

fn validated(journal: &Path, record: &DailyUnitRecord) -> Option<daily_prepare::ThawedStage> {
    let packet = record.frozen_packet.as_ref()?;
    let identity = &record.identity;
    let token = record.lock_token.as_deref().filter(|s| !s.is_empty())?;
    // An Unfinished reservation with only an older token's prefix can
    // still be waiting for its worker to acquire the execution claim.
    if record.status == DailyUnitStatus::Unfinished
        && !record.resuming_publication()
        && record.receipts.last()?["token"] != token
    {
        return None;
    }
    if daily_prepare::packet_digest(packet) != record.packet_digest.as_deref()?
        || record.receipts.is_empty()
        || record.generated_result.is_none()
    {
        return None;
    }
    let (mut prepared, stage) = daily_prepare::thaw(packet).ok()?;
    prepared.config.remove(crate::INPUT_BUDGET_KEY);
    if let Some(budget) = record.generated_result.as_ref()?.get("input_budget") {
        prepared
            .config
            .insert(crate::INPUT_BUDGET_KEY.into(), budget.clone());
    }
    if prepared.name != identity.name
        || prepared.config.get("day")?.as_str()? != identity.day
        || prepared.config.get("facet").and_then(Value::as_str) != identity.facet.as_deref()
        || prepared.config.contains_key("skip_reason")
    {
        return None;
    }
    let plan: PreparedDailyPublication =
        serde_json::from_value(record.action_plan.clone()?).ok()?;
    if plan.no_output
        || record.receipts.len() > plan.actions.len()
        || !matches!(plan.actions.last(), Some(Action::Output { .. }))
        || serde_json::to_value(&plan).ok()? != *record.action_plan.as_ref()?
    {
        return None;
    }
    let response = record
        .generated_result
        .as_ref()?
        .get("response")?
        .as_str()?;
    use crate::{contract::CommitPlan, writers::WriteIntent};
    let (Action::Output { path, after, .. }, prior) = plan.actions.split_last()? else {
        return None;
    };
    if let Some((spec, state)) = stage.as_ref()
        && let Some(commit) = spec.commit
    {
        let parsed = (commit.parse)(response, &prepared, state).ok()?;
        let intent = (commit.commit)(parsed, &prepared, state).ok()?;
        let CommitPlan::Write(intent) = crate::partial_input::decorate(intent, &prepared) else {
            return None;
        };
        daily::validate_model_intent(&intent).ok()?;
        match intent {
            WriteIntent::EntityObserver { output, .. }
                if prepared.name == "entities:entity_observer" =>
            {
                let crate::contract::PrePostState::EntityObserver(snapshot) = state else {
                    return None;
                };
                // A committed receipt's ID hashes its action as the original
                // run published it, and the publisher never redoes it. Replay
                // would apply operation rules added since that run. The receipt
                // loop below still binds every receipt to its action.
                let committed = record
                    .receipts
                    .iter()
                    .zip(prior)
                    .enumerate()
                    .take_while(|(i, (receipt, action))| {
                        receipt["kind"] == "owner_action"
                            && receipt["state"] == "committed"
                            && daily::action_key(*i, action)
                                .is_ok_and(|key| receipt["action_id"] == key)
                    })
                    .count();
                crate::entities::observer::retained_plan_matches(
                    journal,
                    &identity.day,
                    snapshot,
                    &output,
                    &plan.actions,
                    committed,
                )?;
            }
            WriteIntent::EntitySuggest { output, .. }
                if prepared.name == "entities:entity_suggest"
                    && prior.is_empty()
                    && format!("{output}\n").as_bytes() == after => {}
            WriteIntent::ExperienceCandidates {
                output_path,
                output,
                ..
            } if prior.is_empty()
                && output.as_bytes() == after
                && daily::relative_output(journal, Path::new(&output_path)).ok()? == *path => {}
            // A review can adopt a folder even when its link already
            // matches. Neither it nor a multi-file experience has a
            // reproducible full after-image in these legacy records.
            _ => return None,
        }
    } else if !prior.is_empty()
        || prepared.name.starts_with("entities:")
        || crate::partial_input::output(response, &prepared).as_bytes() != after
        || daily::relative_output(
            journal,
            Path::new(prepared.config.get("output_path")?.as_str()?),
        )
        .ok()?
            != *path
    {
        return None;
    }
    let mut targets = BTreeSet::new();
    for (i, action) in plan.actions.iter().enumerate() {
        if let Some(receipt) = record.receipts.get(i) {
            if receipt["kind"] != "owner_action"
                || receipt["action_id"] != daily::action_key(i, action).ok()?
                || receipt["token"].as_str()?.is_empty()
            {
                return None;
            }
            match receipt["state"].as_str()? {
                "committed" => {}
                "started" if i + 1 == record.receipts.len() && receipt["token"] == token => {}
                _ => return None,
            }
        }
        daily::verify_frozen_facet(action, &prepared).ok()?;
        if let Some((facet, _)) = daily::action_facet(action)
            && Some(facet) != identity.facet.as_deref()
        {
            return None;
        }
        match action {
            Action::Observation { batch } if prepared.name == "entities:entity_observer" => {
                if !targets.insert(&batch.entity_dir)
                    || prepared
                        .config
                        .get("_daily_observation_before")?
                        .get(&batch.entity_id)?
                        != &json!(batch.before)
                {
                    return None;
                }
            }
            Action::Output {
                path,
                before,
                facet_identity,
                ..
            } if i + 1 == plan.actions.len() => {
                if io::contained_path(journal, path).ok()?
                    != io::realpath_non_strict(journal).ok()?.join(path)
                    || daily::relative_output(journal, &journal.join(path)).ok()? != *path
                    || (path.starts_with("facets/") && facet_identity.is_none())
                {
                    return None;
                }
                daily::verify_artifact_before(&prepared, path, before.as_deref()).ok()?;
                if !expected_output(&prepared, &identity.day, identity.facet.as_deref(), path) {
                    return None;
                }
            }
            _ => return None,
        }
    }
    Some((prepared, stage))
}

fn expected_output(prepared: &PreparedTalent, day: &str, facet: Option<&str>, path: &str) -> bool {
    let suffix = match prepared.name.as_str() {
        "entities:entity_suggest" => "observer_suggestions",
        "entities:entity_observer" => "observer_outcome",
        _ => {
            return !path.starts_with("facets/")
                || facet.is_some_and(|f| path.starts_with(&format!("facets/{f}/")));
        }
    };
    facet.is_some_and(|f| path == format!("facets/{f}/entities/{day}_{suffix}.json"))
}

// Called under the writer's facet + entity trust guard. The ordinary writer
// rechecks the relationship and the complete current image before replacing it.
// Keep the saved plan immutable so old receipt IDs still identify their action.
pub(crate) fn merge_batch(
    journal: &Path,
    batch: &PreparedObservationBatch,
    day: &str,
    unattempted: bool,
) -> Option<PreparedObservationBatch> {
    let current = solstone_core_facets::read_facet_entity_observations(
        journal,
        &batch.facet,
        &batch.entity_dir,
    )
    .ok()?;
    if current.as_deref() == Some(&batch.after) {
        return Some(batch.clone());
    }
    if current.is_none() && (!unattempted || batch.before.is_some()) {
        return None;
    }
    let before = rows(batch.before.as_deref().unwrap_or_default())?;
    let after = rows(&batch.after)?;
    let mut live = rows(current.as_deref().unwrap_or_default())?;
    if after.len() < before.len() {
        return None;
    }
    for (was, planned) in before.iter().zip(&after) {
        if was.id != planned.id {
            return None;
        }
        if was == planned {
            continue;
        }
        let at = live.iter().position(|r| r.id == was.id)?;
        if live[at] == *planned {
            continue;
        }
        // A quote, position or matching text alone does not prove ownership.
        if live[at] != *was
            || was.retired.is_some()
            || was.by.as_deref() != Some("model")
            || !is_model_change(was, planned, day)
            || entity::observation_protected(&live, planned, day)
        {
            return None;
        }
        live[at] = planned.clone();
    }
    for added in &after[before.len()..] {
        if added.by.as_deref() != Some("model")
            || added.source_day.as_deref() != Some(day)
            || !added.history.is_empty()
            || added.retired.is_some()
        {
            return None;
        }
        if live.iter().any(|row| {
            let mut expected = added.clone();
            expected.id = row.id;
            expected.raw_json = None;
            let mut actual = row.clone();
            actual.raw_json = None;
            expected == actual
        }) {
            continue;
        }
        // Absence cannot prove a started addition never landed. A later
        // different row occupying its reserved ID rules out an append in
        // the journal's append-only ID sequence. Never reuse that ID.
        if !unattempted
            && !live.iter().any(|row| {
                row.id == added.id
                    && row.observed_at > added.observed_at
                    && entity::same_observation_day(row.source_day.as_deref(), day) == Some(false)
            })
        {
            return None;
        }
        let mut fresh = added.clone();
        fresh.id = live
            .iter()
            .map(|r| r.id)
            .max()
            .unwrap_or(0)
            .checked_add(1)?;
        // Compare against every occupied ID, including the one the
        // original plan would have used.
        if entity::observation_protected(&live, &fresh, day) {
            return None;
        }
        live.push(fresh);
    }
    let after = entity::serialize_observation_rows(&live);
    // Parsing also projects duplicate rows as retired. A replacement must
    // leave every unrelated live note visible, including later owner notes.
    let projected = rows(&after)?;
    if projected.len() != live.len()
        || projected
            .iter()
            .zip(&live)
            .any(|(a, b)| a.retired != b.retired)
    {
        return None;
    }
    Some(PreparedObservationBatch {
        before: current,
        after,
        ..batch.clone()
    })
}

fn rows(text: &str) -> Option<Vec<ObservationRow>> {
    let rows = entity::parse_observation_content(text).ok()?.full_rows;
    let mut ids = BTreeSet::new();
    // Don't rewrite legacy implicit IDs or silently normalize unknown data.
    if rows.iter().any(|r| !ids.insert(r.id)) || entity::serialize_observation_rows(&rows) != text {
        return None;
    }
    Some(rows)
}

fn is_model_change(was: &ObservationRow, planned: &ObservationRow, day: &str) -> bool {
    if planned.retired.is_some() {
        return planned.retired.as_ref().is_some_and(|r| r.by == "model")
            && planned.content == was.content
            && planned.history == was.history;
    }
    planned.by.as_deref() == Some("model")
        && planned.source_day.as_deref() == Some(day)
        && planned.history.len() == was.history.len() + 1
        && planned.history.starts_with(&was.history)
        && planned.history.last().is_some_and(|h| {
            h.content == was.content
                && h.observed_at == was.observed_at
                && h.by == was.by
                && h.source_day == was.source_day
                && h.relation == was.relation
        })
}
