// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use solstone_core_cli_copy::MessageDetail;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_journal_io::{
    AtomicWriteOptions, DailyUnitAuthority, FileLock, LockOptions, atomic_replace, hold_lock,
};

use super::WriteIntent;
use crate::contract::{CommitDisposition, CommitPlan};
use crate::{ExecutionContext, PreparedTalent, StageError};
use solstone_core_entity::{ReviewOwnerConflictKind, ReviewOwnerError};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreparedDailyPublication {
    pub actions: Vec<PreparedDailyAction>,
    pub no_output: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "owner", rename_all = "snake_case")]
pub enum PreparedDailyAction {
    Observation {
        batch: solstone_core_facets::PreparedObservationBatch,
    },
    Identity {
        facet: String,
        facet_id: String,
        change: solstone_core_entity::PreparedIdentityChange,
    },
    Attachment {
        change: solstone_core_facets::PreparedReviewAttachment,
    },
    Aliases {
        facet: String,
        facet_id: String,
        change: solstone_core_entity::PreparedIdentityChange,
    },
    MergeProposals {
        facet: String,
        facet_id: String,
        batch: solstone_core_entity::PreparedMergeProposals,
    },
    Output {
        path: String,
        facet_identity: Option<(String, String)>,
        before: Option<Vec<u8>>,
        after: Vec<u8>,
    },
    ExperiencesCommit {
        day: String,
        examined_facets: Vec<String>,
        experiences: Vec<crate::experiences::detect::DetectedExperienceCommit>,
    },
}

fn error(detail: impl Into<MessageDetail>) -> StageError {
    let cause = detail.into();
    let phase = match cause.catalog_fields().map(|(id, _)| id) {
        Some(
            "journal.cli.talent.daily.observer.entity.gone"
            | "journal.cli.talent.daily.observer.conflict"
            | "journal.cli.talent.daily.observer.changed"
            | "journal.cli.talent.daily.maintenance.changed",
        ) => "conflict",
        Some(
            "journal.cli.talent.daily.observer.validation"
            | "journal.cli.talent.daily.validation.observer",
        ) => "parse",
        Some(_) => "publication",
        None => {
            // Older owner APIs return reason prefixes as their error contract.
            let legacy = cause.to_string();
            if legacy.starts_with("conflict:") {
                "conflict"
            } else if legacy.starts_with("validation:") {
                "parse"
            } else {
                "publication"
            }
        }
    };
    StageError::new(phase, "daily", "daily", cause)
}

fn daily_owner_error(err: ReviewOwnerError) -> StageError {
    if err.kind().is_some() {
        StageError::new("conflict", "daily", "daily", err.into_message())
    } else {
        error(err.into_message())
    }
}

fn read_optional(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

fn normalize_relative_output(relative: &Path) -> Result<String, MessageDetail> {
    if relative
        .components()
        .any(|part| !matches!(part, std::path::Component::Normal(_)))
        || relative.as_os_str().is_empty()
    {
        return Err(MessageDetail::message(
            "journal.cli.talent.daily.output.path",
            [],
        ));
    }
    Ok(relative.to_string_lossy().replace('\\', "/"))
}

pub(crate) fn relative_output(root: &Path, path: &Path) -> Result<String, MessageDetail> {
    if let Ok(relative) = path.strip_prefix(root) {
        return normalize_relative_output(relative);
    }
    // Canonicalized paths from `contained_path` carry a verbatim `\\?\` prefix on
    // Windows (or resolved symlink parents on Unix); compare both in canonical form.
    let canonical_root = solstone_core_journal_io::realpath_non_strict(root)
        .map_err(|_| MessageDetail::message("journal.cli.talent.daily.output.outside", []))?;
    let canonical_path = solstone_core_journal_io::realpath_non_strict(path)
        .map_err(|_| MessageDetail::message("journal.cli.talent.daily.output.outside", []))?;
    let relative = canonical_path
        .strip_prefix(&canonical_root)
        .map_err(|_| MessageDetail::message("journal.cli.talent.daily.output.outside", []))?;
    normalize_relative_output(relative)
}

pub(crate) fn action_facet(action: &PreparedDailyAction) -> Option<(&str, &str)> {
    match action {
        PreparedDailyAction::Observation { batch } => Some((&batch.facet, &batch.facet_id)),
        PreparedDailyAction::Attachment { change } => Some((&change.facet, &change.facet_id)),
        PreparedDailyAction::Identity {
            facet, facet_id, ..
        }
        | PreparedDailyAction::Aliases {
            facet, facet_id, ..
        }
        | PreparedDailyAction::MergeProposals {
            facet, facet_id, ..
        } => Some((facet, facet_id)),
        PreparedDailyAction::Output { facet_identity, .. } => facet_identity
            .as_ref()
            .map(|(facet, id)| (facet.as_str(), id.as_str())),
        PreparedDailyAction::ExperiencesCommit { .. } => None,
    }
}

pub(crate) fn verify_frozen_facet(
    action: &PreparedDailyAction,
    prepared: &PreparedTalent,
) -> Result<(), ReviewOwnerError> {
    if let Some((facet, id)) = action_facet(action) {
        let expected = prepared
            .config
            .get("_daily_facet_ids")
            .and_then(|map| map.get(facet))
            .and_then(Value::as_str)
            .ok_or_else(|| MessageDetail::message("journal.cli.talent.daily.facet.identity", []))?;
        if id != expected {
            return Err(ReviewOwnerError::conflict_message(
                ReviewOwnerConflictKind::OwningFacetChanged,
                MessageDetail::message("journal.cli.talent.daily.facet.changed", []),
            ));
        }
    }
    Ok(())
}

pub(crate) fn bind_output_action(
    root: &Path,
    path: &Path,
    after: Vec<u8>,
    observe_identity: bool,
) -> Result<PreparedDailyAction, ReviewOwnerError> {
    let path_string = relative_output(root, path)?;
    let facet_identity = if let Some(rest) = path_string.strip_prefix("facets/") {
        let facet = rest
            .split('/')
            .next()
            .ok_or_else(|| MessageDetail::message("journal.cli.talent.daily.facet.path", []))?;
        let _guard = solstone_core_facets::hold_facet_trust_lock(root)
            .map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
        let id = if observe_identity {
            solstone_core_facets::observe_facet_write_identity(root, facet)?
        } else {
            solstone_core_facets::facet_write_identity(root, facet)?
        };
        Some((facet.to_owned(), id))
    } else {
        None
    };
    Ok(PreparedDailyAction::Output {
        path: path_string,
        facet_identity,
        before: read_optional(path)?,
        after,
    })
}

pub(crate) fn prepare_frozen_output_action(
    root: &Path,
    path: &Path,
    after: Vec<u8>,
    prepared: &PreparedTalent,
) -> Result<PreparedDailyAction, ReviewOwnerError> {
    let action = bind_output_action(
        root,
        path,
        after,
        prepared.name == "entities:entities_review",
    )?;
    let PreparedDailyAction::Output { path, before, .. } = &action else {
        unreachable!()
    };
    verify_artifact_before(prepared, path, before.as_deref())?;
    verify_frozen_facet(&action, prepared)?;
    Ok(action)
}

pub(crate) fn verify_artifact_before(
    prepared: &PreparedTalent,
    path: &str,
    actual: Option<&[u8]>,
) -> Result<(), ReviewOwnerError> {
    let expected = prepared
        .config
        .get("_daily_artifact_before")
        .and_then(Value::as_object)
        .and_then(|map| map.get(path))
        .ok_or_else(|| MessageDetail::message("journal.cli.talent.daily.artifact.snapshot", []))?;
    let expected: Option<Vec<u8>> = serde_json::from_value(expected.clone()).map_err(|e| {
        MessageDetail::message(
            "journal.cli.talent.daily.artifact.snapshot.invalid",
            [("error", &e)],
        )
    })?;
    if expected.as_deref() != actual {
        return Err(ReviewOwnerError::conflict_message(
            ReviewOwnerConflictKind::ArtifactBeforeChanged,
            MessageDetail::message("journal.cli.talent.daily.artifact.before", []),
        ));
    }
    Ok(())
}

pub fn prepare_daily_output(
    prepared: &PreparedTalent,
    output: &str,
    context: &ExecutionContext,
) -> Result<PreparedDailyPublication, StageError> {
    let Some(path) = prepared.config.get("output_path").and_then(Value::as_str) else {
        return Ok(PreparedDailyPublication {
            actions: Vec::new(),
            no_output: true,
        });
    };
    let output = crate::partial_input::output(output, prepared);
    let action = prepare_frozen_output_action(
        &context.journal,
        Path::new(path),
        output.as_bytes().to_vec(),
        prepared,
    )
    .map_err(daily_owner_error)?;
    Ok(PreparedDailyPublication {
        actions: vec![action],
        no_output: false,
    })
}

pub(crate) fn validate_model_intent(intent: &WriteIntent) -> Result<(), StageError> {
    let (output, shape) = match intent {
        WriteIntent::EntitySuggest { output, .. } => (output, "suggest"),
        WriteIntent::EntityObserver { output, .. } => (output, "observer"),
        WriteIntent::EntitiesReview { output, .. } => (output, "review"),
        _ => return Ok(()),
    };
    let invalid = |id| StageError::new("parse", "daily", "daily", MessageDetail::message(id, []));
    let value: Value = serde_json::from_str(output).map_err(|e| {
        StageError::new(
            "parse",
            "daily",
            "daily",
            MessageDetail::message(
                "journal.cli.talent.daily.validation.json",
                [("shape", &shape), ("error", &e)],
            ),
        )
    })?;
    match shape {
        "suggest" => {
            if !value.get("entities").is_some_and(Value::is_array) {
                return Err(invalid("journal.cli.talent.daily.validation.suggest"));
            }
        }
        "observer" => {
            if !value.get("entities").is_some_and(Value::is_array) {
                return Err(invalid("journal.cli.talent.daily.validation.observer"));
            }
        }
        "review" => {
            let promotions = value
                .get("promotions")
                .and_then(Value::as_array)
                .ok_or_else(|| invalid("journal.cli.talent.daily.validation.promotions"))?;
            if !value.get("merges").is_some_and(Value::is_array) {
                return Err(invalid("journal.cli.talent.daily.validation.merges"));
            }
            if promotions.iter().any(|row| {
                row.get("promote").and_then(Value::as_bool) == Some(true)
                    && !row.get("aliases").is_some_and(Value::is_array)
            }) {
                return Err(invalid("journal.cli.talent.daily.validation.aliases"));
            }
        }
        _ => unreachable!(),
    }
    Ok(())
}

pub fn prepare_daily_publication(
    plan: CommitPlan,
    prepared: &PreparedTalent,
    context: &ExecutionContext,
) -> Result<PreparedDailyPublication, StageError> {
    let plan = crate::partial_input::decorate(plan, prepared);
    let root = &context.journal;
    let mut actions = Vec::new();
    if let CommitPlan::Write(intent) = &plan {
        validate_model_intent(intent)?;
    }
    match plan {
        CommitPlan::NoOutput => {}
        CommitPlan::Write(WriteIntent::EntitySuggest { output, facet, day }) => {
            let path = root
                .join("facets")
                .join(&facet)
                .join("entities")
                .join(format!("{day}_observer_suggestions.json"));
            actions.push(
                prepare_frozen_output_action(
                    root,
                    &path,
                    format!("{output}\n").into_bytes(),
                    prepared,
                )
                .map_err(daily_owner_error)?,
            );
        }
        CommitPlan::Write(WriteIntent::EntityObserver {
            output,
            facet,
            day,
            served_ids,
            shown_observation_ids,
        }) => {
            let _trust = solstone_core_facets::hold_facet_trust_lock(root)
                .map_err(|e| error(e.to_string()))?;
            let path = root
                .join("facets")
                .join(&facet)
                .join("entities")
                .join(format!("{day}_observer_outcome.json"));
            // Owner drift must be classified before retryable model-reference errors.
            prepare_frozen_output_action(root, &path, Vec::new(), prepared)
                .map_err(daily_owner_error)?;
            let (batches, outcome) = crate::entities::observer::prepare_publication(
                root,
                &output,
                &facet,
                &day,
                &served_ids,
                &shown_observation_ids,
                prepared,
            )
            .map_err(error)?;
            actions.extend(
                batches
                    .into_iter()
                    .map(|batch| PreparedDailyAction::Observation { batch }),
            );
            actions.push(
                prepare_frozen_output_action(
                    root,
                    &path,
                    format!("{outcome}\n").into_bytes(),
                    prepared,
                )
                .map_err(daily_owner_error)?,
            );
        }
        CommitPlan::Write(WriteIntent::EntitiesReview { output, facet, day }) => {
            let identity = solstone_core_journal_io::DailyUnitIdentity::new(
                &day,
                "entities:entities_review",
                Some(facet.clone()),
            );
            actions.extend(
                crate::entities::review::prepare_publication(root, &output, &facet, &day, prepared)
                    .map_err(|e| review_owner_error(&identity, e))?,
            );
        }
        CommitPlan::Write(WriteIntent::ExperienceCandidates {
            output_path,
            output,
            ..
        }) => {
            actions.push(
                prepare_frozen_output_action(
                    root,
                    &PathBuf::from(output_path),
                    output.into_bytes(),
                    prepared,
                )
                .map_err(daily_owner_error)?,
            );
        }
        CommitPlan::Write(WriteIntent::ExperiencesCommit {
            day,
            examined_facets,
            experiences,
        }) => {
            actions.push(PreparedDailyAction::ExperiencesCommit {
                day,
                examined_facets,
                experiences,
            });
        }
        CommitPlan::Write(_) => {
            return Err(error(MessageDetail::message(
                "journal.cli.talent.daily.write.contract",
                [("talent", &prepared.name)],
            )));
        }
    }
    let is_review = prepared.name == "entities:entities_review";
    let review_identity = is_review.then(|| {
        let facet = prepared
            .config
            .get("facet")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
        let day = prepared
            .config
            .get("day")
            .and_then(Value::as_str)
            .unwrap_or_default();
        solstone_core_journal_io::DailyUnitIdentity::new(day, "entities:entities_review", facet)
    });
    for action in &actions {
        verify_frozen_facet(action, prepared).map_err(|e| {
            if let Some(id) = &review_identity {
                review_owner_error(id, e)
            } else {
                daily_owner_error(e)
            }
        })?;
    }
    // A detection that made nothing but replaced what earlier ones made still
    // reads as no output.
    let no_output = actions.iter().all(|action| {
        matches!(
            action,
            PreparedDailyAction::ExperiencesCommit { experiences, .. } if experiences.is_empty()
        )
    });
    Ok(PreparedDailyPublication { no_output, actions })
}

/// Required replacement files are checked when deciding currentness. Domain
/// writes deliberately have only historical action receipts.
pub fn required_artifact_receipts(publication: &PreparedDailyPublication) -> Vec<Value> {
    publication
        .actions
        .iter()
        .filter_map(|action| {
            let (path, bytes) = match action {
                PreparedDailyAction::Output { path, after, .. } => (path.clone(), after.as_slice()),
                _ => return None,
            };
            Some(json!({
                "kind": "required_artifact",
                "path": path,
                "sha256": format!("{:x}", Sha256::digest(bytes))
            }))
        })
        .collect()
}

/// The caller checkpointed generated_result and this entire typed plan before
/// entry. Each action starts durably, commits under its owner's lock, then
/// checkpoints the receipt while both owner and unit authority remain held.
pub(crate) fn review_owner_error(
    identity: &solstone_core_journal_io::DailyUnitIdentity,
    error: ReviewOwnerError,
) -> StageError {
    let kind = error.kind();
    let detail = error.into_message();
    match kind {
        Some(kind) => StageError::owner_conflict(identity, "daily_publication", kind, detail),
        None => StageError::new("publication", "daily_publication", &identity.name, detail)
            .with_identity(identity),
    }
}

pub fn publish_daily_publication(
    authority: &mut DailyUnitAuthority,
    token: &str,
    publication: &PreparedDailyPublication,
    context: &ExecutionContext,
    changed_paths: &mut Vec<String>,
    admission: Option<FileLock>,
) -> Result<CommitDisposition, StageError> {
    publish_daily_publication_cancellable(
        authority,
        token,
        publication,
        context,
        changed_paths,
        admission,
        &solstone_core_generate::Cancellation::never(),
        None,
        None,
    )
}

pub(crate) fn action_key(
    index: usize,
    action: &PreparedDailyAction,
) -> Result<String, serde_json::Error> {
    Ok(format!(
        "{index}:{:x}",
        Sha256::digest(serde_json::to_vec(action)?)
    ))
}

fn checkpoint_start(
    auth: &mut DailyUnitAuthority,
    action_id: &str,
    token: &str,
) -> Result<bool, String> {
    let receipts = &mut auth
        .record_mut()
        .as_mut()
        .ok_or_else(|| {
            MessageDetail::message("journal.cli.talent.daily.publication.record", []).to_string()
        })?
        .receipts;
    if receipts
        .iter()
        .any(|item| item["kind"] == "owner_action" && item["action_id"] == action_id)
    {
        return Ok(false);
    }
    receipts.push(json!({
        "kind": "owner_action",
        "action_id": action_id,
        "token": token,
        "state": "started"
    }));
    if let Err(error) = auth.checkpoint() {
        // Publication failed before the write. The outer failure
        // checkpoint must not persist this tentative start.
        auth.record_mut()
            .as_mut()
            .expect("held record")
            .receipts
            .pop();
        return Err(error.to_string());
    }
    Ok(true)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn publish_daily_publication_cancellable(
    authority: &mut DailyUnitAuthority,
    token: &str,
    publication: &PreparedDailyPublication,
    context: &ExecutionContext,
    changed_paths: &mut Vec<String>,
    admission: Option<FileLock>,
    cancellation: &solstone_core_generate::Cancellation,
    display: Option<&solstone_core_format::stored_markdown::Document>,
    recover: Option<&dyn Fn() -> Result<(), String>>,
) -> Result<CommitDisposition, StageError> {
    super::check_cancellation(cancellation).map_err(error)?;
    let record = authority.record().cloned().ok_or_else(|| {
        error(MessageDetail::message(
            "journal.cli.talent.daily.publication.record",
            [],
        ))
    })?;
    let is_review = record.identity.name == "entities:entities_review";
    let make_error = |detail: MessageDetail| -> StageError {
        if is_review {
            review_owner_error(&record.identity, detail.into())
        } else {
            error(detail)
        }
    };
    let make_review = |err: ReviewOwnerError| -> StageError {
        if is_review {
            review_owner_error(&record.identity, err)
        } else {
            daily_owner_error(err)
        }
    };

    authority
        .require_token(token)
        .map_err(|e| make_error(e.to_string().into()))?;
    let serialized =
        serde_json::to_value(publication).map_err(|e| make_error(e.to_string().into()))?;
    if record.generated_result.is_none() || record.action_plan.as_ref() != Some(&serialized) {
        return Err(make_error(MessageDetail::message(
            "journal.cli.talent.daily.publication.plan",
            [],
        )));
    }
    // Do not trust an in-memory assignment: checkpoint is required at entry,
    // before even the first start marker or owner action.
    // Recovery verified the saved plan under this authority. Its rotated
    // token should only be persisted when it actually advances the record.
    if recover.is_none() {
        authority
            .checkpoint()
            .map_err(|e| make_error(e.to_string().into()))?;
    }
    let admission = std::cell::RefCell::new(admission);
    for (index, action) in publication.actions.iter().enumerate() {
        super::check_cancellation(cancellation).map_err(error)?;
        authority
            .require_token(token)
            .map_err(|e| make_error(e.to_string().into()))?;
        let action_id = action_key(index, action).map_err(|e| make_error(e.to_string().into()))?;
        let prior =
            authority.record().unwrap().receipts.iter().find(|receipt| {
                receipt["kind"] == "owner_action" && receipt["action_id"] == action_id
            });
        if prior.is_some_and(|receipt| receipt["state"] == "committed") {
            continue;
        }
        if let Some(check) = recover {
            check().map_err(|e| make_error(e.into()))?;
        }
        let allow_before = prior.is_none();
        let auth_cell = std::cell::RefCell::new(&mut *authority);
        let start = || -> Result<(), String> {
            super::check_cancellation(cancellation)?;
            let mut auth = auth_cell.borrow_mut();
            auth.require_token(token).map_err(|e| e.to_string())?;
            if let Some(check) = recover {
                check()?;
            }
            if checkpoint_start(&mut auth, &action_id, token)? {
                drop(admission.borrow_mut().take());
            }
            super::check_cancellation(cancellation)
        };
        let receipt = || -> Result<(), String> {
            let mut auth = auth_cell.borrow_mut();
            auth.require_token(token).map_err(|e| e.to_string())?;
            let receipts = &mut auth
                .record_mut()
                .as_mut()
                .ok_or_else(|| {
                    MessageDetail::message("journal.cli.talent.daily.publication.record", [])
                        .to_string()
                })?
                .receipts;
            if let Some(prior) = receipts
                .iter_mut()
                .find(|item| item["kind"] == "owner_action" && item["action_id"] == action_id)
            {
                prior["state"] = Value::String("committed".into());
            } else {
                receipts.push(json!({
                    "kind": "owner_action",
                    "action_id": action_id,
                    "token": token,
                    "state": "committed"
                }));
            }
            // In recovery the final receipt and acceptance are atomic.
            if recover.is_some() && index + 1 == publication.actions.len() {
                return Ok(());
            }
            auth.checkpoint().map_err(|e| e.to_string())
        };
        // Only a display receipt or a multi-file experience can mutate
        // outside publish_output's locked, changed-body callback.
        if allow_before
            && !is_review
            && match action {
                PreparedDailyAction::Output { after, .. } => {
                    display.is_some_and(|doc| doc.as_bytes() == after)
                }
                PreparedDailyAction::ExperiencesCommit { .. } => true,
                _ => false,
            }
        {
            start().map_err(|e| make_error(e.into()))?;
        }
        let _facet_guard = if let Some((facet, id)) = action_facet(action) {
            let guard = solstone_core_facets::hold_facet_trust_lock(&context.journal)
                .map_err(|e| make_error(e.to_string().into()))?;
            if is_review || recover.is_some() {
                solstone_core_facets::require_observed_facet_write_identity(
                    &context.journal,
                    facet,
                    id,
                )
                .map_err(|error| make_review(error.into_review_owner_error()))?;
            } else {
                solstone_core_facets::require_facet_write_identity(&context.journal, facet, id)
                    .map_err(|error| make_error(error.to_string().into()))?;
            }
            Some(guard)
        } else {
            None
        };
        super::check_cancellation(cancellation).map_err(error)?;
        match action {
            PreparedDailyAction::Observation { batch } => {
                let merged;
                let batch = if recover.is_some() {
                    if batch.before.as_deref() == Some(&batch.after) {
                        receipt().map_err(|e| make_error(e.into()))?;
                        continue;
                    }
                    merged = crate::daily_recovery::merge_batch(
                        &context.journal,
                        batch,
                        &record.identity.day,
                        allow_before,
                    )
                    .ok_or_else(|| {
                        make_error(MessageDetail::message(
                            "journal.cli.talent.daily.observer.changed",
                            [],
                        ))
                    })?;
                    &merged
                } else {
                    batch
                };
                solstone_core_facets::publish_observation_batch_checked(
                    &context.journal,
                    batch,
                    allow_before || recover.is_some(),
                    || {
                        if let Some(check) = recover {
                            check()?;
                        }
                        super::check_cancellation(cancellation)
                    },
                    start,
                    || {
                        if recover.is_some() && !allow_before {
                            // The atomic replacement can outlive its process
                            // before either search hint gets queued. Both
                            // enqueues are create-only and deduplicate.
                            use solstone_core_indexer_store::todo;
                            let journal = &context.journal;
                            let path = solstone_core_entity::facet_entity_observations_path(
                                journal,
                                &batch.facet,
                                &batch.entity_dir,
                            )
                            .map_err(|e| e.to_string())?;
                            todo::enqueue_path(journal, &path).map_err(|e| e.to_string())?;
                            todo::enqueue_token(journal, todo::Token::EntitySearch)
                                .map_err(|e| e.to_string())?;
                        }
                        receipt()
                    },
                )
                .map_err(|e| make_error(e.into()))?
            }
            PreparedDailyAction::Identity { change, .. } => {
                solstone_core_entity::publish_identity_change(
                    &context.journal,
                    change,
                    allow_before,
                    start,
                    receipt,
                )
                .map_err(make_review)?
            }
            PreparedDailyAction::Attachment { change } => {
                solstone_core_facets::publish_review_attachment(
                    &context.journal,
                    change,
                    allow_before,
                    start,
                    receipt,
                )
                .map_err(make_review)?
            }
            PreparedDailyAction::Aliases { facet, change, .. } => {
                solstone_core_facets::publish_review_aliases(
                    &context.journal,
                    facet,
                    change,
                    allow_before,
                    start,
                    receipt,
                )
                .map_err(make_review)?
            }
            PreparedDailyAction::MergeProposals { batch, .. } => {
                solstone_core_entity::publish_merge_proposals(
                    &context.journal,
                    batch,
                    allow_before,
                    start,
                    receipt,
                )
                .map_err(make_review)?
            }
            PreparedDailyAction::Output {
                path,
                before,
                after,
                ..
            } => {
                publish_output(
                    &context.journal,
                    path,
                    before,
                    after,
                    display.filter(|doc| doc.as_bytes() == after),
                    allow_before,
                    start,
                    receipt,
                    || changed_paths.push(path.clone()),
                )
                .map_err(make_review)?;
            }
            PreparedDailyAction::ExperiencesCommit {
                day,
                examined_facets,
                experiences,
            } => {
                let now_iso = solstone_core_time::utc_z(
                    jiff::Timestamp::now(),
                    solstone_core_time::Precision::Secs,
                );
                let committed = crate::experiences::detect::apply_detected_experiences(
                    &context.journal,
                    day,
                    examined_facets,
                    experiences,
                    &now_iso,
                )
                .map_err(|e| make_error(e.into()))?;
                for (_, _, _, rel_path) in committed.written {
                    changed_paths.push(rel_path);
                }
                receipt().map_err(|e| make_error(e.into()))?;
            }
        }
    }
    let disposition = if publication.no_output {
        CommitDisposition::CommittedNoOutput
    } else {
        CommitDisposition::Written
    };
    Ok(disposition)
}

#[allow(clippy::too_many_arguments)]
fn publish_output(
    root: &Path,
    relative: &str,
    before: &Option<Vec<u8>>,
    after: &[u8],
    display: Option<&solstone_core_format::stored_markdown::Document>,
    allow_before: bool,
    start: impl FnOnce() -> Result<(), String>,
    receipt: impl FnOnce() -> Result<(), String>,
    published: impl FnOnce(),
) -> Result<(), ReviewOwnerError> {
    let path = root.join(relative);
    relative_output(root, &path)?;
    let _lock = hold_lock(&path, LockOptions::default())
        .map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
    let current = read_optional(&path).map_err(ReviewOwnerError::failed)?;
    let changed = current.as_deref() != Some(after);
    if changed && (!allow_before || &current != before) {
        return Err(ReviewOwnerError::conflict_message(
            ReviewOwnerConflictKind::OutputArtifactChanged,
            MessageDetail::message("journal.cli.talent.daily.artifact.changed", []),
        ));
    }
    if changed {
        start().map_err(ReviewOwnerError::failed)?;
    }
    let write = || -> std::io::Result<bool> {
        if changed {
            atomic_replace(&path, after, AtomicWriteOptions { mode: Some(0o600) })
                .map_err(std::io::Error::other)?;
        }
        Ok(changed)
    };
    let changed = if let Some((document, receipt_path)) = display.zip(
        solstone_core_format::stored_markdown::talent_receipt_path(root, &path),
    ) {
        super::display_receipt::with_receipt(root, &receipt_path, document, write)
    } else {
        write()
    }
    .map_err(|error| ReviewOwnerError::failed(error.to_string()))?;
    if changed {
        published();
    }
    receipt().map_err(ReviewOwnerError::failed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_journal_io::{DailyUnitIdentity, DailyUnitRecord, with_daily_unit_authority};

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn saved_output_is_reported_even_when_receipt_fails() {
        let root = tempfile::tempdir().unwrap();
        let mut saved = Vec::new();
        let result = publish_output(
            root.path(),
            "saved.md",
            &None,
            b"saved before receipt failed",
            None,
            true,
            || Ok(()),
            || Err("receipt write failed".into()),
            || saved.push("saved.md"),
        );
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("receipt write failed")
        );
        assert_eq!(saved, ["saved.md"]);
        assert_eq!(
            std::fs::read(root.path().join("saved.md")).unwrap(),
            b"saved before receipt failed"
        );
    }

    fn fixture() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::attach_or_reactivate_entity(
            root.path(),
            "work",
            "Person",
            "Ada",
            "Engineer",
        )
        .unwrap();
        root
    }

    #[test]
    fn observation_batch_recovers_drop_without_reinterpreting_shifted_indices() {
        let root = fixture();
        solstone_core_facets::write_facet_entity_observations(
            root.path(),
            "work",
            "ada",
            "{\"content\":\"Works at Acme\", \"observed_at\":1}\n{\"content\":\"Works at Acme part-time\", \"observed_at\":2}\n",
        )
        .unwrap();
        let batch = solstone_core_facets::prepare_observation_batch(
            root.path(),
            "work",
            "ada",
            &[json!({"op":"drop", "target_id":1, "target_quote":"Works at Acme"})],
            Some("20260910"),
        )
        .unwrap();
        assert!(
            solstone_core_facets::publish_observation_batch(root.path(), &batch, true, || Err(
                "receipt write failed".into()
            ))
            .is_err()
        );
        solstone_core_facets::publish_observation_batch(root.path(), &batch, false, || Ok(()))
            .unwrap();
        let rows = solstone_core_facets::read_live_observations(
            root.path(),
            "work",
            "ada",
            Default::default(),
        )
        .unwrap()
        .items;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].content, "Works at Acme part-time");
    }

    #[test]
    fn observation_add_and_quote_preserving_owner_edit_are_not_replayed() {
        let root = fixture();
        let add = solstone_core_facets::prepare_observation_batch(
            root.path(),
            "work",
            "ada",
            &[json!({"op":"add", "content":"Prefers concise updates"})],
            Some("20260910"),
        )
        .unwrap();
        assert!(
            solstone_core_facets::publish_observation_batch(root.path(), &add, true, || Err(
                "interrupt".into()
            ))
            .is_err()
        );
        std::fs::remove_file(
            root.path()
                .join("facets/work/entities/ada/observations.jsonl"),
        )
        .unwrap();
        assert!(
            solstone_core_facets::publish_observation_batch(root.path(), &add, false, || Ok(()))
                .is_err()
        );
        assert!(
            !root
                .path()
                .join("facets/work/entities/ada/observations.jsonl")
                .exists()
        );
        solstone_core_facets::add_observation(
            root.path(),
            "work",
            "ada",
            "Prefers concise updates",
            None,
            None,
        )
        .unwrap();
        let update = solstone_core_facets::prepare_observation_batch(root.path(), "work", "ada", &[json!({"op":"update", "target_id":1, "target_quote":"Prefers concise updates", "content":"Prefers concise updates; monthly"})], Some("20260910")).unwrap();
        assert!(
            solstone_core_facets::publish_observation_batch(root.path(), &update, true, || Err(
                "interrupt".into()
            ))
            .is_err()
        );
        solstone_core_facets::write_facet_entity_observations(
            root.path(),
            "work",
            "ada",
            "{\"content\":\"Prefers concise updates; weekly\", \"observed_at\":99}\n",
        )
        .unwrap();
        assert!(
            solstone_core_facets::publish_observation_batch(root.path(), &update, false, || Ok(()))
                .is_err()
        );
        let rows = solstone_core_facets::read_live_observations(
            root.path(),
            "work",
            "ada",
            Default::default(),
        )
        .unwrap()
        .items;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].content, "Prefers concise updates; weekly");
    }

    #[test]
    fn committed_action_receipt_preserves_later_owner_deletion() {
        let root = fixture();
        let batch = solstone_core_facets::prepare_observation_batch(
            root.path(),
            "work",
            "ada",
            &[json!({"op":"add", "content":"One retained fact"})],
            Some("20260910"),
        )
        .unwrap();
        let plan = PreparedDailyPublication {
            actions: vec![PreparedDailyAction::Observation { batch }],
            no_output: false,
        };
        let identity =
            DailyUnitIdentity::new("20260910", "entities:entity_observer", Some("work".into()));
        let context = ExecutionContext {
            journal: root.path().into(),
        };
        with_daily_unit_authority(root.path(), &identity, |authority| {
            let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
            record.lock_token = Some("attempt".into());
            record.generated_result = Some(json!({"output":"retained"}));
            record.action_plan = Some(serde_json::to_value(&plan).unwrap());
            *authority.record_mut() = Some(record);
            authority.checkpoint()?;
            publish_daily_publication(authority, "attempt", &plan, &context, &mut Vec::new(), None)
                .unwrap();
            Ok(())
        })
        .unwrap();
        // A journal keeps one enabled facet; the sibling lets "work" go.
        let _ = solstone_core_facets::create_facet(
            root.path(),
            "personal",
            "Personal",
            "",
            "",
            "",
            None,
        );
        solstone_core_facets::delete_facet(
            &solstone_core_removals::Removal::begin(
                root.path(),
                solstone_core_removals::Action::FacetDelete,
                solstone_core_removals::Surface::Cli,
            ),
            "work",
        )
        .unwrap();
        // These tests recreate "work" to prove the fences against a replaced facet;
        // the store never reuses a name, so the retired record is dropped as a hand edit would.
        let _ = std::fs::remove_file(std::path::Path::new(root.path()).join("facets/retired.json"));
        with_daily_unit_authority(root.path(), &identity, |authority| {
            // A retry has a fresh publication fence but retains the same plan
            // and the historical receipts of its completed owner actions.
            authority.record_mut().as_mut().unwrap().lock_token = Some("replacement".into());
            authority.checkpoint()?;
            assert!(
                publish_daily_publication(
                    authority,
                    "attempt",
                    &plan,
                    &context,
                    &mut Vec::new(),
                    None
                )
                .is_err()
            );
            publish_daily_publication(
                authority,
                "replacement",
                &plan,
                &context,
                &mut Vec::new(),
                None,
            )
            .unwrap();
            Ok(())
        })
        .unwrap();
        assert!(
            !root
                .path()
                .join("facets/work/entities/ada/observations.jsonl")
                .exists()
        );
    }

    #[test]
    fn principal_identity_with_a_lost_commit_receipt_resumes_the_exact_plan() {
        let root = fixture();
        let journal = root.path();
        std::fs::create_dir_all(journal.join("config")).unwrap();
        std::fs::write(
            journal.join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera","preferred":"Jo","aliases":["Jordy"]}}"#,
        )
        .unwrap();
        let promotion = solstone_core_facets::prepare_review_promotion(
            journal,
            "work",
            "Person",
            "Jordan Rivera",
            "Owner",
            &["Captain".into()],
            false,
            &Default::default(),
        )
        .unwrap();
        let change = promotion.identity.unwrap();
        assert_eq!(change.after["is_principal"], true);
        let facet_id = solstone_core_facets::facet_write_identity(journal, "work").unwrap();
        let action = PreparedDailyAction::Identity {
            facet: "work".into(),
            facet_id: facet_id.clone(),
            change: change.clone(),
        };
        let action_id = format!(
            "0:{:x}",
            Sha256::digest(serde_json::to_vec(&action).unwrap())
        );
        let plan = PreparedDailyPublication {
            actions: vec![
                action,
                PreparedDailyAction::Attachment {
                    change: promotion.attachment,
                },
                PreparedDailyAction::Aliases {
                    facet: "work".into(),
                    facet_id,
                    change: promotion.aliases.unwrap(),
                },
            ],
            no_output: false,
        };
        let identity =
            DailyUnitIdentity::new("20260910", "entities:entities_review", Some("work".into()));
        let context = ExecutionContext {
            journal: journal.into(),
        };
        with_daily_unit_authority(journal, &identity, |authority| {
            let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
            record.lock_token = Some("interrupted".into());
            record.generated_result = Some(json!({"output":"retained"}));
            record.action_plan = Some(serde_json::to_value(&plan).unwrap());
            record.receipts.push(json!({"kind":"owner_action", "action_id":action_id, "token":"interrupted", "state":"started"}));
            *authority.record_mut() = Some(record);
            authority.checkpoint()
        }).unwrap();
        // The identity write succeeds, but the callback loses the commit receipt.
        assert!(
            solstone_core_entity::publish_identity_change(
                journal,
                &change,
                true,
                || Ok(()),
                || Err("simulated lost receipt".into()),
            )
            .is_err()
        );
        let history_before =
            solstone_core_entity::read_visible_history(journal, "jordan_rivera").unwrap();
        assert!(!history_before.is_empty());
        // A resumed action must recognize its exact after-state even if settings are unreadable.
        std::fs::write(journal.join("config/journal.json"), b"not-json").unwrap();
        with_daily_unit_authority(journal, &identity, |authority| {
            authority.record_mut().as_mut().unwrap().lock_token = Some("replacement".into());
            authority.checkpoint()?;
            publish_daily_publication(
                authority,
                "replacement",
                &plan,
                &context,
                &mut Vec::new(),
                None,
            )
            .unwrap();
            let record = authority.record().unwrap();
            assert_eq!(
                record.action_plan.as_ref(),
                Some(&serde_json::to_value(&plan).unwrap())
            );
            assert_eq!(record.receipts.len(), 3);
            assert!(
                record
                    .receipts
                    .iter()
                    .all(|receipt| receipt["state"] == "committed")
            );
            assert!(!record.has_uncommitted_started_receipt());
            Ok(())
        })
        .unwrap();
        let owner = solstone_core_entity::read_entity_identity(journal, "jordan_rivera")
            .unwrap()
            .unwrap();
        assert_eq!(owner.value()["is_principal"], true);
        assert_eq!(owner.value()["aka"], json!(["Captain"]));
        assert!(
            solstone_core_facets::list_scoped_facet_entities(journal, "work", false, false)
                .unwrap()
                .iter()
                .any(|entity| entity.entity_id == "jordan_rivera")
        );
        // Only the remaining alias edit added a history entry; identity replay added none.
        let history_after =
            solstone_core_entity::read_visible_history(journal, "jordan_rivera").unwrap();
        assert!(history_after.starts_with(&history_before));
        assert_eq!(history_after.len(), history_before.len() + 1);
        let history_finished = history_after;
        with_daily_unit_authority(journal, &identity, |authority| {
            publish_daily_publication(
                authority,
                "replacement",
                &plan,
                &context,
                &mut Vec::new(),
                None,
            )
            .unwrap();
            Ok(())
        })
        .unwrap();
        assert_eq!(
            solstone_core_entity::read_visible_history(journal, "jordan_rivera").unwrap(),
            history_finished
        );
        // Restore settings for the real downstream owner resolver, without changing the identity.
        std::fs::write(
            journal.join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera","preferred":"Jo","aliases":["Jordy"]}}"#,
        )
        .unwrap();
        let resolved = crate::JournalOwner::load(journal).unwrap();
        assert_eq!(resolved.id.as_deref(), Some("jordan_rivera"));
        for name in ["Jordan Rivera", "Jo", "Jordy"] {
            assert_eq!(resolved.actor(name), crate::NamedActor::Owner);
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn failed_start_cannot_leak_into_the_failure_checkpoint() {
        let root = fixture();
        let journal = root.path();
        let identity =
            DailyUnitIdentity::new("20260910", "entities:entity_observer", Some("work".into()));
        let path = solstone_core_journal_io::daily_unit_record_path(journal, &identity);
        let read = || {
            solstone_core_journal_io::observe_daily_unit_record(journal, &identity)
                .unwrap()
                .unwrap()
        };
        with_daily_unit_authority(journal, &identity, |authority| {
            let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
            record.lock_token = Some("attempt".into());
            *authority.record_mut() = Some(record);
            // Block the atomic rename, then let the caller save the failure.
            std::fs::create_dir(&path).unwrap();
            assert!(checkpoint_start(authority, "0:abc", "attempt").is_err());
            std::fs::remove_dir(&path).unwrap();
            authority.checkpoint()?;
            assert!(read().receipts.is_empty());
            assert!(checkpoint_start(authority, "0:abc", "attempt").unwrap());
            assert!(read().has_uncommitted_started_receipt());
            assert!(!checkpoint_start(authority, "0:abc", "attempt").unwrap());
            assert_eq!(read().receipts.len(), 1);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn observation_start_is_required_only_for_a_real_write() {
        let root = fixture();
        let batch = solstone_core_facets::prepare_observation_batch(
            root.path(),
            "work",
            "ada",
            &[json!({"op":"add", "content":"A note"})],
            Some("20260910"),
        )
        .unwrap();
        let commits = std::cell::Cell::new(0);
        let attempt = || {
            solstone_core_facets::publish_observation_batch_checked(
                root.path(),
                &batch,
                true,
                || Ok(()),
                || Err("start failed".into()),
                || {
                    commits.set(commits.get() + 1);
                    Ok(())
                },
            )
        };
        assert_eq!(attempt(), Err("start failed".into()));
        assert_eq!(commits.get(), 0);
        let path = root
            .path()
            .join("facets/work/entities/ada/observations.jsonl");
        assert!(!path.exists());
        solstone_core_facets::publish_observation_batch(root.path(), &batch, true, || Ok(()))
            .unwrap();
        let written = std::fs::read(&path).unwrap();
        attempt().unwrap();
        assert_eq!(commits.get(), 1);
        assert_eq!(std::fs::read(path).unwrap(), written);
    }

    #[test]
    fn refused_observation_does_not_leave_a_false_start_or_replay_the_prefix() {
        let root = fixture();
        let journal = root.path();
        let batch = solstone_core_facets::prepare_observation_batch(
            journal,
            "work",
            "ada",
            &[json!({"op":"add", "content":"First note"})],
            Some("20260910"),
        )
        .unwrap();
        let mut next = batch.clone();
        next.after = batch.after.replace("First note", "Second note");
        // Both batches expect absence. Once the first lands, the second must refuse.
        let plan = PreparedDailyPublication {
            actions: vec![
                PreparedDailyAction::Observation { batch },
                PreparedDailyAction::Observation { batch: next },
                PreparedDailyAction::Output {
                    path: "outcome.json".into(),
                    facet_identity: None,
                    before: None,
                    after: b"{}".to_vec(),
                },
            ],
            no_output: false,
        };
        let identity =
            DailyUnitIdentity::new("20260910", "entities:entity_observer", Some("work".into()));
        let context = ExecutionContext {
            journal: journal.into(),
        };
        with_daily_unit_authority(journal, &identity, |authority| {
            let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
            record.lock_token = Some("attempt".into());
            record.generated_result = Some(json!({"output":"retained"}));
            record.action_plan = Some(serde_json::to_value(&plan).unwrap());
            *authority.record_mut() = Some(record);
            let err = publish_daily_publication(
                authority,
                "attempt",
                &plan,
                &context,
                &mut Vec::new(),
                None,
            )
            .unwrap_err();
            assert_eq!(err.phase, "conflict");
            authority.checkpoint()
        })
        .unwrap();
        let saved = solstone_core_journal_io::observe_daily_unit_record(journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(saved.receipts.len(), 1);
        assert_eq!(saved.receipts[0]["state"], "committed");
        let path = journal.join("facets/work/entities/ada/observations.jsonl");
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .contains("First note")
        );
        assert!(!journal.join("outcome.json").exists());
        // Stop as soon as a new start is durable. The committed first
        // action must stay deleted and the second must not yet have written.
        std::fs::remove_file(&path).unwrap();
        let started = || {
            solstone_core_journal_io::observe_daily_unit_record(journal, &identity)
                .unwrap()
                .unwrap()
                .has_uncommitted_started_receipt()
        };
        with_daily_unit_authority(journal, &identity, |authority| {
            publish_daily_publication_cancellable(
                authority,
                "attempt",
                &plan,
                &context,
                &mut Vec::new(),
                None,
                &solstone_core_generate::Cancellation::from_fn(&started),
                None,
                None,
            )
            .unwrap_err();
            Ok(())
        })
        .unwrap();
        assert!(started());
        assert!(!path.exists());
        assert!(!journal.join("outcome.json").exists());
        let saved = solstone_core_journal_io::observe_daily_unit_record(journal, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(saved.receipts.len(), 2);
        assert_eq!(saved.receipts[0]["state"], "committed");
        assert_eq!(saved.receipts[1]["state"], "started");
    }

    #[test]
    fn durable_start_before_owner_write_is_visibly_ambiguous_on_restart() {
        let root = fixture();
        let batch = solstone_core_facets::prepare_observation_batch(
            root.path(),
            "work",
            "ada",
            &[json!({"op":"add", "content":"Must not resurrect"})],
            Some("20260910"),
        )
        .unwrap();
        let action = PreparedDailyAction::Observation { batch };
        let id = format!(
            "0:{:x}",
            Sha256::digest(serde_json::to_vec(&action).unwrap())
        );
        let plan = PreparedDailyPublication {
            actions: vec![action],
            no_output: false,
        };
        let identity =
            DailyUnitIdentity::new("20260910", "entities:entity_observer", Some("work".into()));
        let context = ExecutionContext {
            journal: root.path().into(),
        };
        with_daily_unit_authority(root.path(), &identity, |authority| {
            let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
            record.lock_token = Some("replacement".into());
            record.generated_result = Some(json!({"output":"retained"}));
            record.action_plan = Some(serde_json::to_value(&plan).unwrap());
            record.receipts.push(json!({"kind":"owner_action", "action_id":id, "token":"interrupted", "state":"started"}));
            *authority.record_mut() = Some(record);
            authority.checkpoint()
        }).unwrap();
        with_daily_unit_authority(root.path(), &identity, |authority| {
            let error = publish_daily_publication(
                authority,
                "replacement",
                &plan,
                &context,
                &mut Vec::new(),
                None,
            )
            .unwrap_err();
            assert_eq!(error.phase, "conflict");
            Ok(())
        })
        .unwrap();
        // The same observable state also results from an owner deleting an
        // unreceipted first write. It cannot safely authorize another append.
        assert!(
            !root
                .path()
                .join("facets/work/entities/ada/observations.jsonl")
                .exists()
        );
    }

    #[test]
    fn review_live_shaped_alias_refusal_keeps_prior_commits_and_no_uncommitted_started() {
        let root = fixture();
        let journal = root.path();
        let identity =
            DailyUnitIdentity::new("20260910", "entities:entities_review", Some("work".into()));
        let context = ExecutionContext {
            journal: journal.into(),
        };
        let facet_id = solstone_core_facets::facet_write_identity(journal, "work").unwrap();

        // 1. Setup claimant entity with alias "Late Claim" attached to "work"
        let claimant_identity = json!({
            "id": "late_claimant",
            "name": "Other",
            "type": "Person",
            "aka": ["Late Claim"]
        });
        solstone_core_entity::save_entity_identity(
            journal,
            "late_claimant",
            &claimant_identity,
            None,
        )
        .unwrap();
        solstone_core_facets::save_facet_entity_link(
            journal,
            "work",
            "late_claimant",
            "late_claimant",
            &Default::default(),
        )
        .unwrap();

        // 2. Action 0: Identity change for target (creates target entity)
        let target_identity = json!({"id":"target","name":"Target","type":"Person","aka":[]});
        let id_change = solstone_core_entity::PreparedIdentityChange {
            entity_id: "target".into(),
            entity_dir: "target".into(),
            before: None,
            after: target_identity.clone(),
        };
        let action_0 = PreparedDailyAction::Identity {
            facet: "work".into(),
            facet_id: facet_id.clone(),
            change: id_change,
        };

        // 3. Action 1: Attachment for target to "work"
        let att_change = solstone_core_facets::PreparedReviewAttachment {
            facet: "work".into(),
            facet_id: facet_id.clone(),
            relationship_dir: "target".into(),
            entity_id: "target".into(),
            before: None,
            after: json!({"entity_id":"target","type":"Person"}),
            adopt_folder: None,
        };
        let action_1 = PreparedDailyAction::Attachment { change: att_change };

        // 4. Action 2: Aliases change for target trying to claim "Late Claim" (which claimant owns)
        let mut target_with_alias = target_identity.clone();
        target_with_alias["aka"] = json!(["Late Claim"]);
        let alias_id_change = solstone_core_entity::PreparedIdentityChange {
            entity_id: "target".into(),
            entity_dir: "target".into(),
            before: Some(target_identity.clone()),
            after: target_with_alias,
        };
        let action_2 = PreparedDailyAction::Aliases {
            facet: "work".into(),
            facet_id: facet_id.clone(),
            change: alias_id_change,
        };

        // 5. Action 3: Output action for outcome json
        let outcome_path = journal.join("facets/work/entities/20260910_review_outcome.json");
        let action_3 = PreparedDailyAction::Output {
            path: "facets/work/entities/20260910_review_outcome.json".into(),
            facet_identity: None,
            before: None,
            after: b"{\"outcome\":\"ok\"}\n".to_vec(),
        };

        let plan = PreparedDailyPublication {
            actions: vec![action_0, action_1, action_2, action_3],
            no_output: false,
        };

        with_daily_unit_authority(journal, &identity, |authority| {
            let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
            record.lock_token = Some("attempt-1".into());
            record.generated_result = Some(json!({"output":"retained"}));
            record.action_plan = Some(serde_json::to_value(&plan).unwrap());
            *authority.record_mut() = Some(record);
            authority.checkpoint()?;

            let err = publish_daily_publication(
                authority,
                "attempt-1",
                &plan,
                &context,
                &mut Vec::new(),
                None,
            )
            .unwrap_err();
            assert_eq!(err.talent, "entities:entities_review");
            assert_eq!(err.day(), "20260910");
            assert_eq!(err.facet(), Some("work"));
            assert_eq!(err.phase, "conflict");
            assert_eq!(err.owner_conflict_kind(), Some("alias_claimed"));

            let binding = authority.record();
            let current_record = binding.as_ref().unwrap();
            assert!(!current_record.has_uncommitted_started_receipt());
            // Must have exactly 2 committed receipts (actions 0 and 1), and NO receipt for action 2 or 3
            assert_eq!(current_record.receipts.len(), 2);
            assert_eq!(current_record.receipts[0]["state"], "committed");
            assert_eq!(current_record.receipts[1]["state"], "committed");

            // Identity and attachment created by actions 0 and 1 remain committed
            assert!(
                solstone_core_entity::read_entity_identity(journal, "target")
                    .unwrap()
                    .is_some()
            );
            assert!(
                solstone_core_facets::read_facet_entity_link(journal, "work", "target")
                    .unwrap()
                    .is_some()
            );

            // Outcome file was never written
            assert!(!outcome_path.exists());
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn review_post_start_injected_fault_leaves_started_and_refuses_replay() {
        let root = fixture();
        let journal = root.path();
        let identity =
            DailyUnitIdentity::new("20260910", "entities:entities_review", Some("work".into()));
        let context = ExecutionContext {
            journal: journal.into(),
        };

        let facet_id = solstone_core_facets::facet_write_identity(journal, "work").unwrap();
        let target_identity = json!({"id":"target2","name":"Target2","type":"Person","aka":[]});
        let id_change = solstone_core_entity::PreparedIdentityChange {
            entity_id: "target2".into(),
            entity_dir: "target2".into(),
            before: None,
            after: target_identity.clone(),
        };
        let action = PreparedDailyAction::Identity {
            facet: "work".into(),
            facet_id,
            change: id_change,
        };
        let plan = PreparedDailyPublication {
            actions: vec![action],
            no_output: false,
        };

        // Simulate a crash right after start() was called for an action:
        let action_bytes = serde_json::to_vec(&plan.actions[0]).unwrap();
        let id = format!("0:{:x}", Sha256::digest(&action_bytes));
        with_daily_unit_authority(journal, &identity, |authority| {
            let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
            record.lock_token = Some("interrupted-token".into());
            record.generated_result = Some(json!({"output":"retained"}));
            record.action_plan = Some(serde_json::to_value(&plan).unwrap());
            record.receipts.push(json!({"kind":"owner_action", "action_id":id, "token":"interrupted-token", "state":"started"}));
            *authority.record_mut() = Some(record);
            authority.checkpoint()
        }).unwrap();

        // Restart with new worker attempt must refuse replay due to ambiguous uncommitted started receipt
        with_daily_unit_authority(journal, &identity, |authority| {
            let binding = authority.record();
            let record = binding.as_ref().unwrap();
            assert!(record.has_uncommitted_started_receipt());
            let err = publish_daily_publication(
                authority,
                "interrupted-token",
                &plan,
                &context,
                &mut Vec::new(),
                None,
            )
            .unwrap_err();
            assert_eq!(err.phase, "conflict");
            assert_eq!(err.talent, "entities:entities_review");
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn malformed_model_output_is_distinct_from_owner_preparation_failure() {
        let root = fixture();
        let context = ExecutionContext {
            journal: root.path().into(),
        };
        let prepared = PreparedTalent::new("entities:entities_review".into(), Default::default());
        let error = prepare_daily_publication(
            CommitPlan::Write(WriteIntent::EntitiesReview {
                output: "not-json".into(),
                facet: "work".into(),
                day: "20260910".into(),
            }),
            &prepared,
            &context,
        )
        .unwrap_err();
        assert_eq!(error.phase, "parse");
        let error = prepare_daily_publication(
            CommitPlan::Write(WriteIntent::EntitiesReview {
                output: r#"{"promotions":[],"merges":[]}"#.into(),
                facet: "work".into(),
                day: "20260910".into(),
            }),
            &prepared,
            &context,
        )
        .unwrap_err();
        assert_eq!(error.phase, "publication");
    }

    #[test]
    fn observer_quote_preserving_edit_during_generation_is_not_adopted() {
        let root = fixture();
        solstone_core_facets::write_facet_entity_observations(
            root.path(),
            "work",
            "ada",
            "{\"content\":\"Prefers concise updates\", \"observed_at\":1}\n",
        )
        .unwrap();
        let prior =
            solstone_core_facets::read_facet_entity_observations(root.path(), "work", "ada")
                .unwrap();
        let mut prepared =
            PreparedTalent::new("entities:entity_observer".into(), Default::default());
        prepared
            .config
            .insert("_daily_observation_before".into(), json!({"ada":prior}));
        prepared.config.insert(
            "_daily_artifact_before".into(),
            json!({"facets/work/entities/20260910_observer_outcome.json":null}),
        );
        prepared.config.insert(
            "_daily_facet_ids".into(),
            json!({"work":solstone_core_facets::facet_write_identity(root.path(), "work").unwrap()}),
        );
        prepared.config.insert("_daily_observer_resolution".into(), json!({"entities":[{"id":"ada", "name":"Ada", "aka":[], "emails":[], "blocked":false}], "choices":[]}));
        solstone_core_facets::write_facet_entity_observations(
            root.path(),
            "work",
            "ada",
            "{\"content\":\"Prefers concise updates; weekly\", \"observed_at\":2}\n",
        )
        .unwrap();
        let context = ExecutionContext {
            journal: root.path().into(),
        };
        let output = json!({"entities":[{"entity_id":"ada", "decisions":[{"op":"replace", "target_id":1, "target_quote":"Prefers concise updates", "content":"Prefers concise updates; monthly"}]}]}).to_string();
        let failure = prepare_daily_publication(
            CommitPlan::Write(WriteIntent::EntityObserver {
                output,
                facet: "work".into(),
                day: "20260910".into(),
                served_ids: std::collections::BTreeSet::from(["ada".into()]),
                shown_observation_ids: std::collections::BTreeMap::from([(
                    "ada".into(),
                    std::collections::BTreeSet::from([1]),
                )]),
            }),
            &prepared,
            &context,
        )
        .unwrap_err();
        assert_eq!(failure.phase, "conflict");
        let rows = solstone_core_facets::read_live_observations(
            root.path(),
            "work",
            "ada",
            Default::default(),
        )
        .unwrap()
        .items;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].content, "Prefers concise updates; weekly");
    }

    #[test]
    fn promotion_resumes_frozen_aliases_after_attachment() {
        let root = fixture();
        let plan = solstone_core_facets::prepare_review_promotion(
            root.path(),
            "work",
            "Person",
            "Grace Hopper",
            "Engineer",
            &["Amazing Grace".into()],
            false,
            &Default::default(),
        )
        .unwrap();
        solstone_core_entity::publish_identity_change(
            root.path(),
            plan.identity.as_ref().unwrap(),
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();
        assert!(
            solstone_core_facets::publish_review_attachment(
                root.path(),
                &plan.attachment,
                true,
                || Ok(()),
                || Err("interrupt".into())
            )
            .is_err()
        );
        // No eligibility rebuild here: attachment has already changed that set.
        solstone_core_facets::publish_review_attachment(
            root.path(),
            &plan.attachment,
            false,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();
        solstone_core_facets::publish_review_aliases(
            root.path(),
            "work",
            plan.aliases.as_ref().unwrap(),
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();
        let identity = solstone_core_entity::read_entity_identity(root.path(), "grace_hopper")
            .unwrap()
            .unwrap();
        assert_eq!(identity.value()["aka"], json!(["Amazing Grace"]));
    }

    #[test]
    fn a_promotion_of_a_deleted_name_takes_the_next_id_and_resolves_a_re_added_name() {
        let root = fixture();
        solstone_core_entity::record_deleted_entity(root.path(), "bob", "bob").unwrap();
        // With no live "Bob", the plan creates Bob under the next free id, so
        // the new entity never inherits what still names the deleted one.
        let plan = solstone_core_facets::prepare_review_promotion(
            root.path(),
            "work",
            "Person",
            "Bob",
            "A friend",
            &[],
            false,
            &Default::default(),
        )
        .unwrap();
        let create = plan.identity.as_ref().expect("a new identity");
        assert_eq!(create.entity_id, "bob_2");
        assert!(
            solstone_core_entity::retired_state(root.path(), &create.entity_id)
                .unwrap()
                .is_none()
        );
        // The owner adds "Bob" again, in another facet: the name resolves to
        // the new entity, and nothing retired is created.
        solstone_core_facets::create_facet(root.path(), "home", "Home", "", "", "", None).unwrap();
        solstone_core_facets::attach_or_reactivate_entity_for_owner(
            root.path(),
            "home",
            "Person",
            "Bob",
            "",
        )
        .unwrap();
        let plan = solstone_core_facets::prepare_review_promotion(
            root.path(),
            "work",
            "Person",
            "Bob",
            "A friend",
            &[],
            false,
            &Default::default(),
        )
        .unwrap();
        if let Some(change) = plan.identity.as_ref() {
            assert_eq!(change.entity_id, "bob_2");
            assert!(
                solstone_core_entity::retired_state(root.path(), &change.entity_id)
                    .unwrap()
                    .is_none()
            );
        }
        assert!(format!("{:?}", plan.attachment).contains("bob_2"));
    }

    #[test]
    fn prepared_merge_proposals_preserve_owner_decisions() {
        let root = fixture();
        let proposal = json!({"facet":"work", "day":"20260910", "source":"Ada", "source_slug":"ada", "target":"Ada Lovelace", "target_slug":"ada-lovelace", "summary":"Name variant"});
        let batch = solstone_core_entity::prepare_merge_proposals(
            root.path(),
            std::slice::from_ref(&proposal),
        )
        .unwrap();
        solstone_core_entity::publish_merge_proposals(
            root.path(),
            &batch,
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();
        solstone_core_entity::dismiss_merge_candidate(root.path(), "work", "ada", "ada-lovelace")
            .unwrap();
        assert!(
            solstone_core_entity::publish_merge_proposals(
                root.path(),
                &batch,
                false,
                || Ok(()),
                || Ok(())
            )
            .is_err()
        );
        let later =
            solstone_core_entity::prepare_merge_proposals(root.path(), &[proposal]).unwrap();
        solstone_core_entity::publish_merge_proposals(
            root.path(),
            &later,
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();
        assert_eq!(
            solstone_core_entity::load_merge_candidates(root.path(), Some("work"), None).unwrap()
                [0]["status"],
            "dismissed"
        );
    }

    #[test]
    fn sibling_days_merge_proposals_preserve_unrelated_and_dismissed_rows() {
        let root = fixture();
        let proposal1 = json!({
            "facet": "work",
            "day": "20260910",
            "source": "Ada",
            "source_slug": "ada",
            "target": "Ada Lovelace",
            "target_slug": "ada-lovelace",
            "summary": "Name variant"
        });
        // 1. Prepare one batch
        let batch1 = solstone_core_entity::prepare_merge_proposals(
            root.path(),
            std::slice::from_ref(&proposal1),
        )
        .unwrap();

        // 2. Two later publishes add unrelated open row and accepted/dismissed row
        let proposal2 = json!({
            "facet": "work",
            "day": "20260911",
            "source": "Charles",
            "source_slug": "charles",
            "target": "Charles Babbage",
            "target_slug": "charles-babbage",
            "summary": "Sibling day variant"
        });
        let batch2 = solstone_core_entity::prepare_merge_proposals(
            root.path(),
            std::slice::from_ref(&proposal2),
        )
        .unwrap();
        solstone_core_entity::publish_merge_proposals(
            root.path(),
            &batch2,
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();

        let proposal3 = json!({
            "facet": "work",
            "day": "20260912",
            "source": "Grace",
            "source_slug": "grace",
            "target": "Grace Hopper",
            "target_slug": "grace-hopper",
            "summary": "Another sibling day variant"
        });
        let batch3 = solstone_core_entity::prepare_merge_proposals(
            root.path(),
            std::slice::from_ref(&proposal3),
        )
        .unwrap();
        solstone_core_entity::publish_merge_proposals(
            root.path(),
            &batch3,
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();
        solstone_core_entity::dismiss_merge_candidate(root.path(), "work", "grace", "grace-hopper")
            .unwrap();

        // 3. Publishing first batch keeps them
        solstone_core_entity::publish_merge_proposals(
            root.path(),
            &batch1,
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();

        let candidates =
            solstone_core_entity::load_merge_candidates(root.path(), Some("work"), None).unwrap();
        let ada = candidates
            .iter()
            .find(|c| c["source_slug"] == "ada")
            .unwrap();
        assert_eq!(ada["status"], "open");
        let charles = candidates
            .iter()
            .find(|c| c["source_slug"] == "charles")
            .unwrap();
        assert_eq!(charles["status"], "open");
        let grace = candidates
            .iter()
            .find(|c| c["source_slug"] == "grace")
            .unwrap();
        assert_eq!(grace["status"], "dismissed");

        // 4. Preparing again does not reopen accepted/dismissed row
        let prep_again = solstone_core_entity::prepare_merge_proposals(
            root.path(),
            &[proposal1.clone(), proposal3.clone()],
        )
        .unwrap();
        solstone_core_entity::publish_merge_proposals(
            root.path(),
            &prep_again,
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();

        let candidates2 =
            solstone_core_entity::load_merge_candidates(root.path(), Some("work"), None).unwrap();
        let grace_after = candidates2
            .iter()
            .find(|c| c["source_slug"] == "grace")
            .unwrap();
        assert_eq!(grace_after["status"], "dismissed");
    }

    #[test]
    fn legacy_facet_admission_assigns_identity_once_and_rejects_malformed_ids() {
        let root = fixture();
        let path = root.path().join("facets/work/facet.json");
        let mut value: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        value.as_object_mut().unwrap().remove("id");
        value["unknown_owner_field"] = json!({"keep":true});
        std::fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
        assert!(solstone_core_facets::facet_write_identity(root.path(), "work").is_err());
        let id = solstone_core_facets::ensure_daily_facet_id(root.path(), "work").unwrap();
        assert!(solstone_core_journal_io::is_uuid_v4(&id));
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(
            solstone_core_facets::ensure_daily_facet_id(root.path(), "work").unwrap(),
            id
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        let mut adopted: Value = serde_json::from_slice(&bytes).unwrap();
        adopted.as_object_mut().unwrap().remove("id");
        assert_eq!(adopted, value);
        value["id"] = json!("malformed");
        let malformed = serde_json::to_vec(&value).unwrap();
        std::fs::write(&path, &malformed).unwrap();
        assert!(solstone_core_facets::ensure_daily_facet_id(root.path(), "work").is_err());
        assert_eq!(std::fs::read(&path).unwrap(), malformed);
    }

    #[test]
    fn observation_absent_file_plan_cannot_write_after_detach_or_facet_replacement() {
        for mutation in ["detach", "delete", "replace"] {
            let root = fixture();
            let batch = solstone_core_facets::prepare_observation_batch(
                root.path(),
                "work",
                "ada",
                &[json!({"op":"add", "content":"Must not recreate memory"})],
                Some("20260910"),
            )
            .unwrap();
            assert!(batch.before.is_none());
            if mutation == "detach" {
                solstone_core_facets::detach_facet_entity(root.path(), "work", &batch.entity_id)
                    .unwrap();
            } else {
                // A journal keeps one enabled facet; the sibling lets "work" go.
                let _ = solstone_core_facets::create_facet(
                    root.path(),
                    "personal",
                    "Personal",
                    "",
                    "",
                    "",
                    None,
                );
                solstone_core_facets::delete_facet(
                    &solstone_core_removals::Removal::begin(
                        root.path(),
                        solstone_core_removals::Action::FacetDelete,
                        solstone_core_removals::Surface::Cli,
                    ),
                    "work",
                )
                .unwrap();
                // These tests recreate "work" to prove the fences against a replaced facet;
                // the store never reuses a name, so the retired record is dropped as a hand edit would.
                let _ = std::fs::remove_file(
                    std::path::Path::new(root.path()).join("facets/retired.json"),
                );
                if mutation == "replace" {
                    solstone_core_facets::create_facet(
                        root.path(),
                        "work",
                        "Work",
                        "",
                        "",
                        "",
                        None,
                    )
                    .unwrap();
                    solstone_core_facets::attach_or_reactivate_entity(
                        root.path(),
                        "work",
                        "Person",
                        "Ada",
                        "Engineer",
                    )
                    .unwrap();
                }
            }
            let failure =
                solstone_core_facets::publish_observation_batch(root.path(), &batch, true, || {
                    Ok(())
                })
                .unwrap_err();
            assert!(failure.starts_with("conflict:"), "{mutation}: {failure}");
            assert!(
                !root
                    .path()
                    .join("facets/work/entities/ada/observations.jsonl")
                    .exists()
            );
        }
    }

    #[test]
    fn retained_facet_actions_cannot_recreate_deleted_owner_paths() {
        for kind in ["output", "identity", "attachment", "aliases", "proposals"] {
            let root = fixture();
            let facet_id = solstone_core_facets::facet_write_identity(root.path(), "work").unwrap();
            let action = match kind {
                "output" => bind_output_action(root.path(), &root.path().join("facets/work/entities/20260910_review_outcome.json"), b"result".to_vec(), false).unwrap(),
                "proposals" => PreparedDailyAction::MergeProposals { facet:"work".into(), facet_id, batch:solstone_core_entity::prepare_merge_proposals(root.path(), &[json!({"facet":"work", "day":"20260910", "source":"Ada", "source_slug":"ada", "target":"Grace", "target_slug":"grace", "summary":"Variant"})]).unwrap() },
                _ => {
                    let promotion = solstone_core_facets::prepare_review_promotion(root.path(), "work", "Person", "Grace Hopper", "Engineer", &["Amazing Grace".into()], false, &Default::default()).unwrap();
                    match kind {
                        "identity" => PreparedDailyAction::Identity { facet:"work".into(), facet_id, change:promotion.identity.unwrap() },
                        "attachment" => PreparedDailyAction::Attachment { change:promotion.attachment },
                        _ => PreparedDailyAction::Aliases { facet:"work".into(), facet_id, change:promotion.aliases.unwrap() },
                    }
                },
            };
            let publication = PreparedDailyPublication {
                actions: vec![action],
                no_output: false,
            };
            let identity =
                DailyUnitIdentity::new("20260910", "entities:entities_review", Some("work".into()));
            with_daily_unit_authority(root.path(), &identity, |authority| {
                let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
                record.lock_token = Some("attempt".into());
                record.generated_result = Some(json!({"output":"retained"}));
                record.action_plan = Some(serde_json::to_value(&publication).unwrap());
                *authority.record_mut() = Some(record);
                authority.checkpoint()
            })
            .unwrap();
            // A journal keeps one enabled facet; the sibling lets "work" go.
            let _ = solstone_core_facets::create_facet(
                root.path(),
                "personal",
                "Personal",
                "",
                "",
                "",
                None,
            );
            solstone_core_facets::delete_facet(
                &solstone_core_removals::Removal::begin(
                    root.path(),
                    solstone_core_removals::Action::FacetDelete,
                    solstone_core_removals::Surface::Cli,
                ),
                "work",
            )
            .unwrap();
            // These tests recreate "work" to prove the fences against a replaced facet;
            // the store never reuses a name, so the retired record is dropped as a hand edit would.
            let _ =
                std::fs::remove_file(std::path::Path::new(root.path()).join("facets/retired.json"));
            with_daily_unit_authority(root.path(), &identity, |authority| {
                let error = publish_daily_publication(
                    authority,
                    "attempt",
                    &publication,
                    &ExecutionContext {
                        journal: root.path().into(),
                    },
                    &mut Vec::new(),
                    None,
                )
                .unwrap_err();
                assert_eq!(error.phase, "conflict", "{kind}: {error:?}");
                Ok(())
            })
            .unwrap();
            assert!(!root.path().join("facets/work").exists(), "{kind}");
            assert!(
                solstone_core_entity::read_entity_identity(root.path(), "grace_hopper")
                    .unwrap()
                    .is_none()
            );
        }
    }

    fn set_relation_test_alias(root: &Path, id: &str, aliases: &[&str]) {
        let mut identity = solstone_core_entity::read_entity_identity(root, id)
            .unwrap()
            .unwrap()
            .value()
            .clone();
        identity["aka"] = json!(aliases);
        let operation = solstone_core_entity::EntityOperationContext {
            kind: solstone_core_entity::EntityOperationKind::Update,
            caller: json!({"name":"owner"}),
            actor: json!({"name":"owner"}),
            metadata: json!({}),
        };
        solstone_core_entity::save_entity_identity(root, id, &identity, Some(&operation)).unwrap();
    }

    fn relation_test_prepared(
        root: &Path,
    ) -> (PreparedTalent, crate::entities::observer::ObserverState) {
        for name in ["Alpha", "Beta"] {
            solstone_core_facets::attach_or_reactivate_entity(
                root, "work", "Person", name, "Engineer",
            )
            .unwrap();
        }
        set_relation_test_alias(root, "alpha", &["Grace"]);
        let sugg_dir = root.join("facets/work/entities");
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
                            {"content": "Works on Project X"}
                        ]
                    }
                ]
            })
            .to_string(),
        )
        .unwrap();
        let mut prepared = PreparedTalent::new(
            "entities:entity_observer".into(),
            json!({"facet":"work", "day":"20260910"})
                .as_object()
                .unwrap()
                .clone(),
        );
        let state = crate::entities::observer::build(
            &mut prepared,
            &ExecutionContext {
                journal: root.into(),
            },
        )
        .unwrap();
        let crate::contract::PrePostState::EntityObserver(state) = state else {
            panic!("observer state")
        };
        assert!(state.served_ids.contains("ada"));
        (prepared, state)
    }

    fn relation_test_output() -> String {
        json!({"entities":[{"entity_id":"ada", "decisions":[{"op":"add", "content":"Collaborates with Grace", "relation":{"kind":"works-with", "target_name":"Grace", "note":"project"}}]}]}).to_string()
    }

    #[test]
    fn observer_retained_relation_keeps_id() {
        let root = fixture();
        let (prepared, state) = relation_test_prepared(root.path());
        let (batches, _) = crate::entities::observer::prepare_publication(
            root.path(),
            &relation_test_output(),
            "work",
            "20260910",
            &state.served_ids,
            &state.shown_observation_ids,
            &prepared,
        )
        .unwrap();
        assert_eq!(batches.len(), 1);
        solstone_core_facets::publish_observation_batch(root.path(), &batches[0], true, || Ok(()))
            .unwrap();
        let rows = solstone_core_facets::read_live_observations(
            root.path(),
            "work",
            "ada",
            Default::default(),
        )
        .unwrap()
        .items;
        assert_eq!(
            rows[0].relation.as_ref().unwrap()["target_entity_id"],
            "alpha"
        );
        assert!(
            !root
                .path()
                .join("facets/work/entities/beta/observations.jsonl")
                .exists()
        );
    }

    #[test]
    fn identity_publisher_refuses_changed_identity_before_start() {
        let root = fixture();
        let journal = root.path();
        let identity =
            DailyUnitIdentity::new("20260910", "entities:entities_review", Some("work".into()));
        let context = ExecutionContext {
            journal: journal.into(),
        };
        let facet_id = solstone_core_facets::facet_write_identity(journal, "work").unwrap();
        let before = json!({"id":"ada","name":"Ada","type":"Person"});
        let after = json!({"id":"ada","name":"Ada Lovelace","type":"Person"});
        solstone_core_entity::save_entity_identity(journal, "ada", &before, None).unwrap();
        let action = PreparedDailyAction::Identity {
            facet: "work".into(),
            facet_id,
            change: solstone_core_entity::PreparedIdentityChange {
                entity_id: "ada".into(),
                entity_dir: "ada".into(),
                before: Some(before),
                after,
            },
        };
        let plan = PreparedDailyPublication {
            actions: vec![action],
            no_output: false,
        };
        solstone_core_entity::save_entity_identity(
            journal,
            "ada",
            &json!({"id":"ada","name":"Owner edit","type":"Person"}),
            None,
        )
        .unwrap();
        with_daily_unit_authority(journal, &identity, |authority| {
            let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
            record.lock_token = Some("attempt-1".into());
            record.generated_result = Some(json!({"output":"retained"}));
            record.action_plan = Some(serde_json::to_value(&plan).unwrap());
            *authority.record_mut() = Some(record);
            authority.checkpoint()?;
            let err = publish_daily_publication(
                authority,
                "attempt-1",
                &plan,
                &context,
                &mut Vec::new(),
                None,
            )
            .unwrap_err();
            assert_eq!(err.phase, "conflict");
            assert_eq!(err.talent, "entities:entities_review");
            assert_eq!(err.day(), "20260910");
            assert_eq!(err.facet(), Some("work"));
            assert_eq!(err.owner_conflict_kind(), Some("identity_changed"));
            let binding = authority.record();
            let current = binding.as_ref().unwrap();
            assert!(
                !current.has_uncommitted_started_receipt(),
                "pre-write identity refusal must not leave a started receipt"
            );
            assert!(current.receipts.is_empty());
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn every_review_owner_conflict_kind_is_carried_with_identity() {
        let identity =
            DailyUnitIdentity::new("20260910", "entities:entities_review", Some("work".into()));
        for kind in solstone_core_entity::ReviewOwnerConflictKind::ALL {
            let err = StageError::owner_conflict(&identity, "daily_publication", *kind, "detail");
            assert_eq!(err.phase, "conflict");
            assert_eq!(err.talent, "entities:entities_review");
            assert_eq!(err.day(), "20260910");
            assert_eq!(err.facet(), Some("work"));
            assert_eq!(err.owner_conflict_kind(), Some(kind.as_str()));
            assert_eq!(err.reason_code(), "daily_owner_conflict");
        }
    }

    #[test]
    fn output_noop_commits_without_started_receipt() {
        let root = fixture();
        let journal = root.path();
        let identity =
            DailyUnitIdentity::new("20260910", "entities:entities_review", Some("work".into()));
        let context = ExecutionContext {
            journal: journal.into(),
        };
        let path = journal.join("facets/work/entities/20260910_review_outcome.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"{\"ok\":true}\n").unwrap();
        let plan = PreparedDailyPublication {
            actions: vec![PreparedDailyAction::Output {
                path: "facets/work/entities/20260910_review_outcome.json".into(),
                facet_identity: None,
                before: Some(b"{\"ok\":true}\n".to_vec()),
                after: b"{\"ok\":true}\n".to_vec(),
            }],
            no_output: false,
        };
        with_daily_unit_authority(journal, &identity, |authority| {
            let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
            record.lock_token = Some("noop".into());
            record.generated_result = Some(json!({"output":"retained"}));
            record.action_plan = Some(serde_json::to_value(&plan).unwrap());
            *authority.record_mut() = Some(record);
            authority.checkpoint()?;
            publish_daily_publication(authority, "noop", &plan, &context, &mut Vec::new(), None)
                .unwrap();
            let binding = authority.record();
            let current = binding.as_ref().unwrap();
            assert!(!current.has_uncommitted_started_receipt());
            assert_eq!(current.receipts.len(), 1);
            assert_eq!(current.receipts[0]["state"], "committed");
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn attachment_noop_does_not_call_started() {
        let root = fixture();
        let journal = root.path();
        let promotion = solstone_core_facets::prepare_review_promotion(
            journal,
            "work",
            "Person",
            "Ada",
            "Engineer",
            &[],
            false,
            &Default::default(),
        )
        .unwrap();
        solstone_core_facets::publish_review_attachment(
            journal,
            &promotion.attachment,
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();
        let mut started = false;
        solstone_core_facets::publish_review_attachment(
            journal,
            &promotion.attachment,
            true,
            || {
                started = true;
                Ok(())
            },
            || Ok(()),
        )
        .unwrap();
        assert!(!started, "attachment no-op must not checkpoint started");
    }

    #[test]
    fn missing_facet_identity_is_typed_conflict_on_prepare_and_attachment() {
        let root = tempfile::tempdir().unwrap();
        let error = solstone_core_facets::prepare_review_promotion(
            root.path(),
            "missing",
            "Person",
            "Ada",
            "Engineer",
            &[],
            false,
            &Default::default(),
        )
        .unwrap_err();
        assert_eq!(
            error.kind(),
            Some(solstone_core_entity::ReviewOwnerConflictKind::OwningFacetChanged)
        );
        let journal = fixture();
        let promotion = solstone_core_facets::prepare_review_promotion(
            journal.path(),
            "work",
            "Person",
            "Ada",
            "Engineer",
            &[],
            false,
            &Default::default(),
        )
        .unwrap();
        // A journal keeps one enabled facet; the sibling lets "work" go.
        let _ = solstone_core_facets::create_facet(
            journal.path(),
            "personal",
            "Personal",
            "",
            "",
            "",
            None,
        );
        solstone_core_facets::delete_facet(
            &solstone_core_removals::Removal::begin(
                journal.path(),
                solstone_core_removals::Action::FacetDelete,
                solstone_core_removals::Surface::Cli,
            ),
            "work",
        )
        .unwrap();
        // These tests recreate "work" to prove the fences against a replaced facet;
        // the store never reuses a name, so the retired record is dropped as a hand edit would.
        let _ =
            std::fs::remove_file(std::path::Path::new(journal.path()).join("facets/retired.json"));
        let error = solstone_core_facets::publish_review_attachment(
            journal.path(),
            &promotion.attachment,
            true,
            || unreachable!("absent facet must refuse before start"),
            || unreachable!("absent facet must refuse before receipt"),
        )
        .unwrap_err();
        assert_eq!(
            error.kind(),
            Some(solstone_core_entity::ReviewOwnerConflictKind::OwningFacetChanged)
        );
        let journal = fixture();
        let identity =
            DailyUnitIdentity::new("20260910", "entities:entities_review", Some("work".into()));
        let context = ExecutionContext {
            journal: journal.path().into(),
        };
        let facet_id = solstone_core_facets::facet_write_identity(journal.path(), "work").unwrap();
        let current = solstone_core_entity::read_entity_identity(journal.path(), "ada")
            .unwrap()
            .unwrap()
            .value()
            .clone();
        let plan = PreparedDailyPublication {
            actions: vec![PreparedDailyAction::Identity {
                facet: "work".into(),
                facet_id,
                change: solstone_core_entity::PreparedIdentityChange {
                    entity_id: "ada".into(),
                    entity_dir: "ada".into(),
                    before: Some(current.clone()),
                    after: current.clone(),
                },
            }],
            no_output: false,
        };
        // A journal keeps one enabled facet; the sibling lets "work" go.
        let _ = solstone_core_facets::create_facet(
            journal.path(),
            "personal",
            "Personal",
            "",
            "",
            "",
            None,
        );
        solstone_core_facets::delete_facet(
            &solstone_core_removals::Removal::begin(
                journal.path(),
                solstone_core_removals::Action::FacetDelete,
                solstone_core_removals::Surface::Cli,
            ),
            "work",
        )
        .unwrap();
        // These tests recreate "work" to prove the fences against a replaced facet;
        // the store never reuses a name, so the retired record is dropped as a hand edit would.
        let _ =
            std::fs::remove_file(std::path::Path::new(journal.path()).join("facets/retired.json"));
        with_daily_unit_authority(journal.path(), &identity, |authority| {
            let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
            record.lock_token = Some("guard".into());
            record.generated_result = Some(json!({"output":"retained"}));
            record.action_plan = Some(serde_json::to_value(&plan).unwrap());
            *authority.record_mut() = Some(record);
            authority.checkpoint()?;
            let error = publish_daily_publication(
                authority,
                "guard",
                &plan,
                &context,
                &mut Vec::new(),
                None,
            )
            .unwrap_err();
            assert_eq!(error.owner_conflict_kind(), Some("owning_facet_changed"));
            assert!(
                !authority
                    .record()
                    .as_ref()
                    .unwrap()
                    .has_uncommitted_started_receipt()
            );
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn malformed_facet_identity_is_failed_publication_without_started_or_mutation() {
        let root = fixture();
        let journal = root.path();
        let path = journal.join("facets/work/facet.json");
        let original = std::fs::read(&path).unwrap();
        std::fs::write(&path, b"{").unwrap();
        let error = solstone_core_facets::prepare_review_promotion(
            journal,
            "work",
            "Person",
            "Ada",
            "Engineer",
            &[],
            false,
            &Default::default(),
        )
        .unwrap_err();
        assert!(
            matches!(error, solstone_core_entity::ReviewOwnerError::Failed { .. }),
            "{error:?}"
        );
        assert_eq!(error.kind(), None);
        assert_eq!(std::fs::read(&path).unwrap(), b"{");

        std::fs::write(&path, &original).unwrap();
        let identity =
            DailyUnitIdentity::new("20260910", "entities:entities_review", Some("work".into()));
        let context = ExecutionContext {
            journal: journal.into(),
        };
        let facet_id = solstone_core_facets::observe_facet_write_identity(journal, "work").unwrap();
        let current = solstone_core_entity::read_entity_identity(journal, "ada")
            .unwrap()
            .unwrap()
            .value()
            .clone();
        let plan = PreparedDailyPublication {
            actions: vec![PreparedDailyAction::Identity {
                facet: "work".into(),
                facet_id,
                change: solstone_core_entity::PreparedIdentityChange {
                    entity_id: "ada".into(),
                    entity_dir: "ada".into(),
                    before: Some(current.clone()),
                    after: current,
                },
            }],
            no_output: false,
        };
        std::fs::write(&path, b"{").unwrap();
        with_daily_unit_authority(journal, &identity, |authority| {
            let mut record = DailyUnitRecord::new(identity.clone(), "E", "C");
            record.lock_token = Some("malformed".into());
            record.generated_result = Some(json!({"output":"retained"}));
            record.action_plan = Some(serde_json::to_value(&plan).unwrap());
            *authority.record_mut() = Some(record);
            authority.checkpoint()?;
            let error = publish_daily_publication(
                authority,
                "malformed",
                &plan,
                &context,
                &mut Vec::new(),
                None,
            )
            .unwrap_err();
            assert_eq!(error.phase, "publication");
            assert_eq!(error.reason_code(), "talent_stage_failed");
            assert_eq!(error.owner_conflict_kind(), None);
            assert!(
                !authority
                    .record()
                    .as_ref()
                    .unwrap()
                    .has_uncommitted_started_receipt()
            );
            Ok(())
        })
        .unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"{");
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        let error = solstone_core_facets::prepare_review_promotion(
            journal,
            "work",
            "Person",
            "Ada",
            "Engineer",
            &[],
            false,
            &Default::default(),
        )
        .unwrap_err();

        assert!(
            matches!(error, solstone_core_entity::ReviewOwnerError::Failed { .. }),
            "{error:?}"
        );
        assert!(path.is_dir());
    }

    #[test]
    fn review_frozen_output_helper_observes_malformed_facet_without_repair() {
        let root = fixture();
        let journal = root.path();
        let path = journal.join("facets/work/facet.json");
        std::fs::write(&path, b"{").unwrap();
        let prepared = PreparedTalent::new(
            "entities:entities_review".into(),
            json!({
                "day":"20260910",
                "facet":"work",
                "_daily_artifact_before": {},
                "_daily_facet_ids": {"work":"ignored"}
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let error = prepare_frozen_output_action(
            journal,
            &journal.join("facets/work/entities/20260910_review_outcome.json"),
            b"{}\n".to_vec(),
            &prepared,
        )
        .unwrap_err();
        assert!(
            matches!(error, ReviewOwnerError::Failed { .. }),
            "{error:?}"
        );
        assert_eq!(error.kind(), None);
        assert_eq!(std::fs::read(&path).unwrap(), b"{");
        assert_eq!(
            std::fs::read_dir(path.parent().unwrap())
                .unwrap()
                .filter_map(Result::ok)
                .filter(|entry| entry.file_name().to_string_lossy().contains("wedged"))
                .count(),
            0
        );
    }

    #[test]
    fn merge_proposal_noop_does_not_call_started() {
        let root = fixture();
        let proposal = json!({"facet":"work", "day":"20260910", "source":"Ada", "source_slug":"ada", "target":"Ada Lovelace", "target_slug":"ada-lovelace", "summary":"Name variant"});
        let batch = solstone_core_entity::prepare_merge_proposals(
            root.path(),
            std::slice::from_ref(&proposal),
        )
        .unwrap();
        solstone_core_entity::publish_merge_proposals(
            root.path(),
            &batch,
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();
        let mut started = false;
        solstone_core_entity::publish_merge_proposals(
            root.path(),
            &batch,
            true,
            || {
                started = true;
                Ok(())
            },
            || Ok(()),
        )
        .unwrap();
        assert!(!started, "merge no-op must not checkpoint started");
    }

    #[test]
    fn relative_output_accepts_contained_path_for_non_canonical_root() {
        let root = fixture();
        let rel = "chronicle/20261016/health/experience-candidates/home.json";
        let contained = solstone_core_journal_io::contained_path(root.path(), rel).unwrap();
        assert_eq!(relative_output(root.path(), &contained).unwrap(), rel);

        #[cfg(unix)]
        {
            let parent = tempfile::tempdir().unwrap();
            let alias = parent.path().join("journal-link");
            std::os::unix::fs::symlink(root.path(), &alias).unwrap();
            let alias_contained = solstone_core_journal_io::contained_path(&alias, rel).unwrap();
            assert_eq!(relative_output(&alias, &alias_contained).unwrap(), rel);
        }

        let outside = tempfile::tempdir().unwrap();
        let escaped = outside.path().join("escape.json");
        assert!(relative_output(root.path(), &escaped).is_err());
    }
}
