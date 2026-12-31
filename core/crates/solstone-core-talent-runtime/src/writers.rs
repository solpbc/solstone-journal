// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

pub(crate) mod daily;
mod display_receipt;
pub use daily::{
    PreparedDailyAction, PreparedDailyPublication, prepare_daily_output, prepare_daily_publication,
    publish_daily_publication, required_artifact_receipts,
};
pub(crate) use daily::{
    bind_output_action, prepare_frozen_output_action, publish_daily_publication_cancellable,
};

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use solstone_core_format::content::ConsumedOriginal;
use solstone_core_journal_io::{AtomicWriteError, AtomicWriteOptions, atomic_replace, write_jsonl};

use crate::contract::{CommitDisposition, CommitPlan};
use crate::{ExecutionContext, PreparedTalent, StageError};

#[cfg(test)]
thread_local! {
    static TEST_INDEX_WARNINGS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[derive(Clone, Debug, PartialEq)]
pub enum WriteIntent {
    DayAccumulator {
        display: Option<Value>,
        day: String,
        agent: String,
        record: Map<String, Value>,
    },
    Story {
        destination_id: String,
        talent: String,
        facet: String,
        day: String,
        record_id: String,
        value: Value,
    },
    Participation {
        destination_id: String,
        output: String,
        facet: String,
        day: String,
        activity: Map<String, Value>,
    },
    EntityDetection {
        output: String,
        day: String,
        segment: String,
        stream: Option<String>,
    },
    EntitiesReview {
        output: String,
        facet: String,
        day: String,
    },
    EntitySuggest {
        output: String,
        facet: String,
        day: String,
    },
    EntityObserver {
        output: String,
        facet: String,
        day: String,
        served_ids: std::collections::BTreeSet<String>,
        shown_observation_ids: std::collections::BTreeMap<String, std::collections::BTreeSet<u64>>,
    },
    WeeklyReflection {
        publication: Box<crate::weekly_reflection::Publication>,
        start: String,
        markdown: solstone_core_format::stored_markdown::Document,
        document: String,
    },
    PossibleNames {
        segment_dir: PathBuf,
        sidecar: solstone_core_possible_names::Sidecar,
    },
    ActivityMedia(Box<crate::activity_media::ActivityMediaCommitPayload>),
    ExperienceCandidates {
        day: String,
        facet: String,
        output_path: String,
        output: String,
    },
    ExperiencesCommit {
        day: String,
        /// Facets whose untouched automatic Experiences this result replaces.
        examined_facets: Vec<String>,
        experiences: Vec<crate::experiences::detect::DetectedExperienceCommit>,
    },
    ExperienceCompose {
        /// The row the words were composed from.
        loaded: Box<solstone_core_facets::ExperienceRecord>,
        /// What the composer could not read, including known deletions.
        rewrite: solstone_core_facets::ExperienceRewrite,
        composed: Box<solstone_core_facets::ComposedExperienceUpdate>,
    },
}

pub fn write_output_if_configured(
    prepared: &PreparedTalent,
    context: &ExecutionContext,
    output: &str,
) -> Result<bool, String> {
    write_output_if_configured_cancellable(
        prepared,
        context,
        output,
        &solstone_core_generate::Cancellation::never(),
    )
}

pub(crate) fn check_cancellation(
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<(), String> {
    if cancellation.is_cancelled() {
        Err("cancelled".into())
    } else {
        Ok(())
    }
}

pub(crate) fn write_output_if_configured_cancellable(
    prepared: &PreparedTalent,
    context: &ExecutionContext,
    output: &str,
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<bool, String> {
    check_cancellation(cancellation)?;
    if let Some(input) = &prepared.transaction {
        return input.publish(&context.journal, output, cancellation);
    }
    let document = (!crate::partial_input::is_json(prepared)).then(|| {
        crate::partial_input::markdown_document(
            output,
            crate::partial_input::marker(prepared).as_ref(),
        )
    });
    let output = document.as_ref().map_or_else(
        || crate::partial_input::output(output, prepared),
        |document| document.to_string(),
    );
    // Persist the worker's own source kinds in the same atomic Sense result.
    // Routing retries and continuations carry it with the same result.
    let sense_output = (prepared.name == "sense")
        .then(|| serde_json::from_str::<serde_json::Map<String, Value>>(&output).ok())
        .flatten()
        .map(|mut sense| {
            use solstone_core_format::content::topics::{SENSE_INPUT_KINDS, kind_words};
            if let Some(segment) = prepared
                .config
                .get("output_path")
                .and_then(Value::as_str)
                .and_then(|path| Path::new(path).parent()?.parent())
            {
                solstone_core_transcripts::ground_glow_quotes(segment, &mut sense);
            }
            crate::sense_redaction::scrub_object(&mut sense);
            sense.remove(SENSE_INPUT_KINDS);
            if let Some(kinds) = &prepared.topic_input_kinds {
                sense.insert(
                    SENSE_INPUT_KINDS.to_owned(),
                    serde_json::json!(kind_words(kinds)),
                );
            }
            Value::Object(sense).to_string()
        });
    let output = sense_output.as_deref().unwrap_or(&output);
    let Some(path_str) = prepared.config.get("output_path").and_then(Value::as_str) else {
        return Ok(false);
    };
    let path = PathBuf::from(path_str);
    let write = |journal: &Path, path| {
        let sources = trusted_sources(prepared);
        if let Some(document) = document.as_ref().filter(|_| sense_output.is_none()) {
            write_markdown_with_sources_cancellable(journal, path, document, &sources, cancellation)
        } else {
            write_output_with_sources_cancellable(path, output, &sources, cancellation)
        }
        .map_err(|error| error.to_string())
    };
    let activity_owned = prepared.config.get("activity").is_some()
        || prepared.config.get("schedule").and_then(Value::as_str) == Some("activity")
        || prepared.config.get("destination_id").is_some();
    if activity_owned {
        let facet = prepared
            .config
            .get("facet")
            .and_then(Value::as_str)
            .ok_or("activity output is missing its destination facet")?;
        let expected = prepared
            .config
            .get("destination_id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .ok_or("activity output is missing its destination identity")?;
        let _guard =
            solstone_core_facets::hold_activity_enrichment(&context.journal, facet, expected)
                .map_err(|error| error.to_string())?;
        check_cancellation(cancellation)?;
        let directory = solstone_core_journal_io::contained_path(
            &context.journal,
            &format!("facets/{facet}/activities"),
        )
        .map_err(|error| error.to_string())?;
        let contained = solstone_core_journal_io::realpath_non_strict(&path)
            .map_err(|error| error.to_string())?;
        if !contained.starts_with(&directory) {
            return Err("activity output is outside its destination facet".to_owned());
        }
        let journal = solstone_core_journal_io::realpath_non_strict(&context.journal)
            .map_err(|error| error.to_string())?;
        return write(&journal, contained);
    }
    write(&context.journal, path)
}

fn trusted_sources(prepared: &PreparedTalent) -> Vec<ConsumedOriginal> {
    prepared
        .config
        .get("_memory_sources")
        .and_then(|value| serde_json::from_value(value.clone()).ok())
        .unwrap_or_default()
}

pub fn write_output(path: PathBuf, output: &str) -> Result<bool, std::io::Error> {
    write_output_cancellable(path, output, &solstone_core_generate::Cancellation::never())
}

fn write_output_cancellable(
    path: PathBuf,
    output: &str,
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<bool, std::io::Error> {
    check_cancellation(cancellation).map_err(std::io::Error::other)?;
    let bytes = output.as_bytes();
    if path.exists() && fs::read(&path)? == bytes {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        check_cancellation(cancellation).map_err(std::io::Error::other)?;
        fs::create_dir_all(parent)?;
    }
    check_cancellation(cancellation).map_err(std::io::Error::other)?;
    replace_output_bytes(&path, bytes)?;
    Ok(true)
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn write_output_with_sources(
    path: PathBuf,
    output: &str,
    sources: &[ConsumedOriginal],
) -> Result<bool, std::io::Error> {
    write_output_with_sources_cancellable(
        path,
        output,
        sources,
        &solstone_core_generate::Cancellation::never(),
    )
}

pub(crate) fn write_output_with_sources_cancellable(
    path: PathBuf,
    output: &str,
    sources: &[ConsumedOriginal],
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<bool, std::io::Error> {
    check_cancellation(cancellation).map_err(std::io::Error::other)?;
    let mut sidecar_name = path
        .file_name()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing filename"))?
        .to_os_string();
    sidecar_name.push(".sources.json");
    let sidecar = path.with_file_name(sidecar_name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let previous_sidecar = match fs::read(&sidecar) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    let next_sidecar = if sources.is_empty() {
        None
    } else {
        Some(serde_json::to_vec(sources).map_err(std::io::Error::other)?)
    };
    let sidecar_changed = previous_sidecar != next_sidecar;
    check_cancellation(cancellation).map_err(std::io::Error::other)?;
    if sidecar_changed {
        publish_sidecar(&sidecar, next_sidecar.as_deref())?;
    }
    match write_output_cancellable(path, output, cancellation) {
        Ok(changed) => Ok(changed || sidecar_changed),
        Err(body_error) => {
            if sidecar_changed {
                publish_sidecar(&sidecar, previous_sidecar.as_deref())?;
            }
            Err(body_error)
        }
    }
}

pub(crate) fn write_markdown_with_sources_cancellable(
    root: &Path,
    path: PathBuf,
    document: &solstone_core_format::stored_markdown::Document,
    sources: &[ConsumedOriginal],
    cancellation: &solstone_core_generate::Cancellation,
) -> std::io::Result<bool> {
    use solstone_core_format::stored_markdown::talent_receipt_path;
    let Some(receipt) = talent_receipt_path(root, &path) else {
        return write_output_with_sources_cancellable(path, document, sources, cancellation);
    };
    check_cancellation(cancellation).map_err(std::io::Error::other)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let _lock = solstone_core_journal_io::hold_lock(&path, Default::default())
        .map_err(std::io::Error::other)?;
    display_receipt::with_receipt(root, &receipt, document, || {
        write_output_with_sources_cancellable(path, document, sources, cancellation)
    })
}

fn publish_sidecar(path: &Path, bytes: Option<&[u8]>) -> Result<(), std::io::Error> {
    match bytes {
        Some(bytes) => replace_output_bytes(path, bytes),
        None => match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        },
    }
}

fn replace_output_bytes(path: &Path, bytes: &[u8]) -> Result<(), std::io::Error> {
    atomic_replace(path, bytes, AtomicWriteOptions::default()).map_err(|error| match error {
        #[cfg(windows)]
        AtomicWriteError::PublicationUncertain { .. } => std::io::Error::other(error),
        AtomicWriteError::Io { source, .. } => source,
    })
}

pub fn apply(
    plan: CommitPlan,
    context: &ExecutionContext,
) -> Result<CommitDisposition, StageError> {
    apply_with_sources(
        plan,
        context,
        &[],
        &solstone_core_generate::Cancellation::never(),
    )
}

pub(crate) fn apply_prepared(
    plan: CommitPlan,
    context: &ExecutionContext,
    prepared: &PreparedTalent,
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<CommitDisposition, StageError> {
    apply_with_sources(
        crate::partial_input::decorate(plan, prepared),
        context,
        &trusted_sources(prepared),
        cancellation,
    )
}

fn apply_with_sources(
    plan: CommitPlan,
    context: &ExecutionContext,
    sources: &[ConsumedOriginal],
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<CommitDisposition, StageError> {
    check_cancellation(cancellation)
        .map_err(|detail| StageError::new("cancel", "runtime", "publication", detail))?;
    match plan {
        CommitPlan::NoOutput => Ok(CommitDisposition::CommittedNoOutput),
        CommitPlan::Write(WriteIntent::DayAccumulator {
            day,
            agent,
            mut record,
            display,
        }) => {
            append_day_record_with_sources(
                &context.journal,
                &day,
                &agent,
                &mut record,
                display.as_ref(),
                sources,
                cancellation,
            )?;
            Ok(CommitDisposition::Written)
        }
        CommitPlan::Write(WriteIntent::Story {
            destination_id,
            talent,
            facet,
            day,
            record_id,
            value,
        }) => {
            crate::story::apply_story_cancellable(
                &context.journal,
                &talent,
                &facet,
                &destination_id,
                &day,
                &record_id,
                &value,
                cancellation,
            )
            .map_err(|detail| StageError::new("commit", "story", talent, detail))?;
            Ok(CommitDisposition::CommittedNoOutput)
        }
        CommitPlan::Write(WriteIntent::Participation {
            destination_id,
            output,
            facet,
            day,
            activity,
        }) => {
            crate::participation::apply_result_cancellable(
                &context.journal,
                &output,
                &facet,
                &destination_id,
                &day,
                &activity,
                cancellation,
            )
            .map_err(|detail| {
                StageError::new("write-intent", "participation", "participation", detail)
            })?;
            Ok(CommitDisposition::CommittedNoOutput)
        }
        CommitPlan::Write(WriteIntent::EntityDetection {
            output,
            day,
            segment,
            stream,
        }) => {
            crate::entities::detection::apply_result_cancellable_typed(
                &context.journal,
                &output,
                &day,
                &segment,
                stream.as_deref(),
                cancellation,
            )
            .map_err(|error| match error {
                crate::entities::detection::DetectionApplyError::TrustLockBusy(detail) => {
                    StageError::trust_lock_busy(
                        "write-intent",
                        "entities:detection",
                        "entities:detection",
                        detail,
                    )
                }
                crate::entities::detection::DetectionApplyError::Failed(detail) => StageError::new(
                    "write-intent",
                    "entities:detection",
                    "entities:detection",
                    detail,
                ),
            })?;
            Ok(CommitDisposition::CommittedNoOutput)
        }
        CommitPlan::Write(WriteIntent::EntitiesReview { output, facet, day }) => {
            crate::entities::review::apply_result_cancellable(
                &context.journal,
                &output,
                &facet,
                &day,
                cancellation,
            )
            .map_err(|detail| {
                StageError::new(
                    "write-intent",
                    "entities:entities_review",
                    "entities:entities_review",
                    detail,
                )
            })?;
            Ok(CommitDisposition::CommittedNoOutput)
        }
        CommitPlan::Write(WriteIntent::EntitySuggest { output, facet, day }) => {
            let path = context
                .journal
                .join("facets")
                .join(&facet)
                .join("entities")
                .join(format!("{day}_observer_suggestions.json"));
            write_output_with_sources_cancellable(
                path,
                &format!("{output}\n"),
                sources,
                cancellation,
            )
            .map_err(|e| {
                StageError::new(
                    "write-intent",
                    "entities:entity_suggest",
                    "entities:entity_suggest",
                    e.to_string(),
                )
            })?;
            Ok(CommitDisposition::CommittedNoOutput)
        }
        CommitPlan::Write(WriteIntent::EntityObserver {
            output,
            facet,
            day,
            served_ids,
            shown_observation_ids,
        }) => {
            crate::entities::observer::apply_result_cancellable(
                &context.journal,
                &output,
                &facet,
                &day,
                &served_ids,
                &shown_observation_ids,
                cancellation,
            )
            .map_err(|detail| {
                StageError::new(
                    "write-intent",
                    "entities:entity_observer",
                    "entities:entity_observer",
                    detail,
                )
            })?;
            Ok(CommitDisposition::CommittedNoOutput)
        }
        CommitPlan::Write(WriteIntent::WeeklyReflection {
            publication,
            start,
            markdown,
            document,
        }) => {
            crate::weekly_reflection::write_page_with_sources(
                &context.journal,
                &start,
                Some(&publication),
                &markdown,
                &document,
                sources,
                cancellation,
            )?;
            Ok(CommitDisposition::Written)
        }
        CommitPlan::Write(WriteIntent::PossibleNames {
            segment_dir,
            sidecar,
        }) => {
            crate::possible_names::apply_result(&context.journal, &segment_dir, &sidecar).map_err(
                |detail| {
                    StageError::new(
                        "write-intent",
                        "entities:possible_names",
                        crate::possible_names::TALENT,
                        detail,
                    )
                },
            )?;
            Ok(CommitDisposition::Written)
        }
        CommitPlan::Write(WriteIntent::ActivityMedia(payload)) => {
            crate::activity_media::apply_result(&context.journal, &payload).map_err(|detail| {
                StageError::new(
                    "write-intent",
                    "activity_media",
                    crate::activity_media::TALENT,
                    detail,
                )
            })?;
            Ok(CommitDisposition::Written)
        }
        CommitPlan::Write(WriteIntent::ExperienceCandidates {
            output_path,
            output,
            ..
        }) => {
            write_output_with_sources_cancellable(
                PathBuf::from(output_path),
                &output,
                sources,
                cancellation,
            )
            .map_err(|e| {
                StageError::new(
                    "write-intent",
                    "experiences_detect_facet",
                    "experiences_detect_facet",
                    e.to_string(),
                )
            })?;
            Ok(CommitDisposition::Written)
        }
        CommitPlan::Write(WriteIntent::ExperiencesCommit {
            day,
            examined_facets,
            experiences,
        }) => {
            let now_iso = solstone_core_time::utc_z(
                jiff::Timestamp::now(),
                solstone_core_time::Precision::Secs,
            );
            let committed = crate::experiences::detect::apply_detected_experiences(
                &context.journal,
                &day,
                &examined_facets,
                &experiences,
                &now_iso,
            )
            .map_err(|detail| {
                StageError::new(
                    "write-intent",
                    "experiences_detect",
                    "experiences_detect",
                    detail,
                )
            })?;
            Ok(if committed.written.is_empty() {
                CommitDisposition::CommittedNoOutput
            } else {
                CommitDisposition::Written
            })
        }
        CommitPlan::Write(WriteIntent::ExperienceCompose {
            loaded,
            rewrite,
            composed,
        }) => {
            let now_iso = solstone_core_time::utc_z(
                jiff::Timestamp::now(),
                solstone_core_time::Precision::Secs,
            );
            let written = solstone_core_facets::apply_partly_composed_experience(
                &context.journal,
                &loaded,
                &rewrite,
                *composed,
                &now_iso,
            )
            .map_err(|e| {
                StageError::new(
                    "write-intent",
                    "experience_compose",
                    "experience_compose",
                    e.to_string(),
                )
            })?;
            Ok(if written.is_some() {
                CommitDisposition::Written
            } else {
                // It changed while it was being composed: still owed, from
                // what it holds now.
                CommitDisposition::RejectedNoMutation
            })
        }
    }
}

pub fn append_day_record(
    journal: &std::path::Path,
    day: &str,
    agent: &str,
    record: &mut Map<String, Value>,
) -> Result<(), StageError> {
    append_day_record_with_sources(
        journal,
        day,
        agent,
        record,
        None,
        &[],
        &solstone_core_generate::Cancellation::never(),
    )
}

fn append_day_record_with_sources(
    journal: &std::path::Path,
    day: &str,
    agent: &str,
    record: &mut Map<String, Value>,
    display: Option<&Value>,
    sources: &[ConsumedOriginal],
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<(), StageError> {
    check_cancellation(cancellation).map_err(|detail| stage_error(agent, detail))?;
    record.insert(
        "sources".to_owned(),
        serde_json::to_value(sources).map_err(|error| stage_error(agent, error.to_string()))?,
    );
    if !record.contains_key("ts") {
        record.insert(
            "ts".to_owned(),
            Value::from(jiff::Timestamp::now().as_millisecond()),
        );
    }
    let path = journal
        .join("chronicle")
        .join(day)
        .join("talents")
        .join(format!("{agent}.jsonl"));
    // Every day accumulator is a read/replace: two talents finishing at once
    // would each rewrite the file without the other's row. The lock covers the
    // read, the durable heal inside it and the replace; Pulse's ordinal and
    // receipt belong to the same publication.
    let _accumulator_lock = solstone_core_journal_io::hold_or_reuse_lock_checked(
        &path,
        solstone_core_journal_io::LockOptions {
            mode: Some(0o600),
            ..Default::default()
        },
        &|| check_cancellation(cancellation),
    )
    .map_err(|error| stage_error(agent, error.to_string()))?;
    let mut records: Vec<Value> =
        solstone_core_journal_io::durability::read_jsonl_durable::<Value>(
            solstone_core_journal_io::durability::ArtifactId::TalentDayAccumulator,
            &path,
        )
        .map_err(|error| stage_error(agent, error.to_string()))?
        .records;
    let pulse_key = if agent == "pulse" {
        let key = records
            .iter()
            .filter(|value| value.is_object())
            .count()
            .to_string();
        solstone_core_format::talent_display::publish(journal, &path, &key, None)
            .map_err(|error| stage_error(agent, error.to_string()))?;
        Some(key)
    } else {
        None
    };
    records.push(Value::Object(record.clone()));
    check_cancellation(cancellation).map_err(|detail| stage_error(agent, detail))?;
    write_jsonl(&path, records, AtomicWriteOptions { mode: Some(0o600) })
        .map_err(|error| stage_error(agent, error.to_string()))?;
    if let (Some(key), Some(fields)) = (pulse_key, display) {
        let receipt = solstone_core_format::talent_display::pulse_receipt(record, fields);
        if let Err(error) =
            solstone_core_format::talent_display::publish(journal, &path, &key, Some(receipt))
        {
            log::warn!("could not publish Pulse display metadata: {error}");
        }
    }
    if let Err(error) = solstone_core_indexer_store::todo::enqueue_path(journal, &path) {
        index_warning(&format!(
            "talent accumulator search update could not be queued: {error}"
        ));
    }
    Ok(())
}

pub(crate) fn index_warning(message: &str) {
    log::warn!("{message}");
    #[cfg(test)]
    TEST_INDEX_WARNINGS.with(|warnings| warnings.set(warnings.get() + 1));
}

#[cfg(test)]
#[allow(dead_code)]
pub(crate) fn index_warning_count() -> usize {
    TEST_INDEX_WARNINGS.with(|warnings| warnings.get())
}

#[cfg(test)]
#[allow(dead_code)]
pub(crate) fn reset_index_warning_count() {
    TEST_INDEX_WARNINGS.with(|warnings| warnings.set(0));
}

fn stage_error(stage: &str, detail: String) -> StageError {
    StageError::new("write-intent", "day-accumulator", stage, detail)
}

#[cfg(test)]
mod tests {
    use std::fs;
    #[cfg(all(test, unix, feature = "full-tests"))]
    use std::io::Cursor;
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;

    #[cfg(unix)]
    use nix::fcntl::{Flock, FlockArg};
    use serde_json::json;
    #[cfg(all(test, feature = "full-tests"))]
    use solstone_core_format::agent_memory::{Coordinate, Origin, OriginKind, SourceKey};
    #[cfg(all(test, feature = "full-tests"))]
    use solstone_core_format::content::{ConsumedOriginal, project_talent_markdown};
    use solstone_core_journal_io::{MalformedPolicy, read_jsonl};

    use super::*;

    #[test]
    fn words_for_an_experience_that_has_changed_since_are_not_written() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        solstone_core_facets::create_facet(journal, "work", "Work", "", "", "", None).unwrap();
        write_row(journal, "Draft");
        let loaded =
            solstone_core_facets::get_experience(journal, "work", "20261214", "exp_20261214_one")
                .unwrap()
                .unwrap();
        let compose = || {
            apply(
                CommitPlan::Write(WriteIntent::ExperienceCompose {
                    loaded: Box::new(loaded.clone()),
                    rewrite: Default::default(),
                    composed: Box::new(solstone_core_facets::ComposedExperienceUpdate {
                        title: "Morning walk".into(),
                        summary: "Alex walked around the park.".into(),
                        locations: vec![],
                        entity_refs: vec![],
                        moments: vec![],
                        started_at: None,
                        ended_at: None,
                    }),
                }),
                &ExecutionContext {
                    journal: journal.into(),
                },
            )
            .unwrap()
        };
        write_row(journal, "Changed since");
        assert_eq!(compose(), CommitDisposition::RejectedNoMutation);
        write_row(journal, "Draft");
        assert_eq!(compose(), CommitDisposition::Written);
    }

    fn write_row(journal: &Path, title: &str) {
        let row = json!({"id": "exp_20261214_one", "primary_facet": "work",
            "anchor_day": "20261214", "started_at": "2026-12-14T09:00:00Z",
            "ended_at": "2026-12-14T09:30:00Z", "title": title});
        let days = journal.join("facets/work/experiences");
        fs::create_dir_all(&days).unwrap();
        fs::write(days.join("20261214.jsonl"), format!("{row}\n")).unwrap();
    }

    #[test]
    fn segment_runtime_replaces_whatever_its_output_file_holds() {
        let root = tempfile::tempdir().unwrap();
        let output = root
            .path()
            .join("chronicle/20261011/default/120000_60/talents/sense.json");
        fs::create_dir_all(output.parent().unwrap()).unwrap();
        fs::write(&output, "bytes from an earlier version").unwrap();
        let prepared = PreparedTalent::new(
            "sense".into(),
            json!({"schedule":"segment", "output_path":output})
                .as_object()
                .unwrap()
                .clone(),
        );
        let context = ExecutionContext {
            journal: root.path().into(),
        };
        write_output_if_configured(&prepared, &context, "generated result").unwrap();
        assert_eq!(fs::read_to_string(&output).unwrap(), "generated result");
        assert!(!output.with_file_name(".generated-outputs.json").exists());
    }

    #[cfg(all(test, feature = "full-tests"))]
    fn test_scratch_root() -> std::path::PathBuf {
        if cfg!(windows) {
            std::env::temp_dir()
        } else {
            std::path::PathBuf::from("/var/tmp")
        }
    }

    #[test]
    fn activity_commit_intents_fence_replacement_and_deletion_before_side_effects() {
        use crate::contract::{ParsedOutput, PrePostState};
        for hook in ["story", "participation"] {
            for transition in ["unchanged", "replaced", "deleted", "muted", "missing_row"] {
                let root = tempfile::tempdir().unwrap();
                let context = ExecutionContext {
                    journal: root.path().to_path_buf(),
                };
                solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None)
                    .unwrap();
                let id = solstone_core_facets::observe_facet_write_identity(root.path(), "work")
                    .unwrap();
                let row = json!({"id":"activity-1","activity":"work","segments":[]});
                let row_path = root.path().join("facets/work/activities/20260101.jsonl");
                fs::create_dir_all(row_path.parent().unwrap()).unwrap();
                // Historical rows without destination_id must still be fenced by preparation.
                fs::write(&row_path, format!("{row}\n")).unwrap();
                let prepared = PreparedTalent::new(
                    hook.to_owned(),
                    json!({
                        "facet":"work", "day":"20260101", "activity":row, "destination_id":id
                    })
                    .as_object()
                    .unwrap()
                    .clone(),
                );
                let state = PrePostState::None;
                let plan = if hook == "story" {
                    crate::story::commit(
                        ParsedOutput::Json(json!({"body":"updated", "topics":[], "confidence":1,
                        "relations":[]})),
                        &prepared,
                        &state,
                    )
                    .unwrap()
                } else {
                    crate::participation::commit(
                        ParsedOutput::Text(
                            json!({"participation":[{"name":"New Name","role":"mentioned"}]})
                                .to_string(),
                        ),
                        &prepared,
                        &state,
                    )
                    .unwrap()
                };
                match transition {
                    "replaced" => {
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
                        solstone_core_facets::create_facet(
                            root.path(),
                            "work",
                            "Replacement",
                            "",
                            "",
                            "",
                            None,
                        )
                        .unwrap();
                        fs::create_dir_all(row_path.parent().unwrap()).unwrap();
                        fs::write(&row_path, format!("{row}\n")).unwrap();
                    }
                    "deleted" => {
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
                    }
                    "muted" => {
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
                        solstone_core_facets::set_facet_muted(root.path(), "work", true).unwrap();
                    }
                    "missing_row" => {
                        fs::remove_file(&row_path).unwrap();
                    }
                    _ => {}
                }
                let before = fs::read(&row_path).ok();
                let result = apply(plan, &context);
                if transition == "unchanged" {
                    assert!(result.is_ok(), "{hook}: {result:?}");
                    assert_ne!(fs::read(&row_path).ok(), before);
                } else {
                    assert!(result.is_err(), "{hook} {transition}");
                    assert_eq!(fs::read(&row_path).ok(), before);
                    assert!(!root.path().join("entities").exists());
                    if transition == "deleted" {
                        assert!(!root.path().join("facets/work").exists());
                    }
                }
            }
        }
    }

    #[test]
    fn activity_raw_output_uses_context_root_and_holds_destination_lock() {
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path().join("facets/journal");
        solstone_core_facets::create_facet(&journal, "work", "Work", "", "", "", None).unwrap();
        let id = solstone_core_facets::observe_facet_write_identity(&journal, "work").unwrap();
        let path = journal.join("facets/work/activities/out.json");
        let mut prepared = PreparedTalent::new(
            "test".to_owned(),
            json!({
                "facet":"work", "activity":{"id":"a"}, "destination_id":id, "output_path":path
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let context = ExecutionContext {
            journal: journal.clone(),
        };
        assert!(write_output_if_configured(&prepared, &context, "first").unwrap());
        prepared.config.remove("destination_id");
        assert!(write_output_if_configured(&prepared, &context, "missing binding").is_err());
        prepared
            .config
            .insert("destination_id".to_owned(), json!(id));
        prepared.config.insert(
            "output_path".to_owned(),
            json!(journal.join("outside.json")),
        );
        assert!(write_output_if_configured(&prepared, &context, "wrong path").is_err());
        prepared
            .config
            .insert("output_path".to_owned(), json!(path));
        #[cfg(unix)]
        {
            let link = temp.path().join("journal-link");
            std::os::unix::fs::symlink(&journal, &link).unwrap();
            prepared.config.insert(
                "output_path".to_owned(),
                json!(link.join("facets/work/activities/20260101/a/out.json")),
            );
            assert!(
                write_output_if_configured(
                    &prepared,
                    &ExecutionContext { journal: link },
                    "through link"
                )
                .unwrap()
            );
            assert!(
                journal
                    .join("facets/work/activities/20260101/a/out.json")
                    .exists()
            );
        }
        prepared
            .config
            .insert("output_path".to_owned(), json!(path));
        let guard = solstone_core_facets::hold_activity_enrichment(&journal, "work", &id).unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            tx.send(()).unwrap();
            write_output_if_configured(&prepared, &context, "stale")
        });
        rx.recv().unwrap();
        // A journal keeps one enabled facet; the sibling lets "work" go.
        let _ =
            solstone_core_facets::create_facet(&journal, "personal", "Personal", "", "", "", None);
        solstone_core_facets::delete_facet(
            &solstone_core_removals::Removal::begin(
                &journal,
                solstone_core_removals::Action::FacetDelete,
                solstone_core_removals::Surface::Cli,
            ),
            "work",
        )
        .unwrap();
        // These tests recreate "work" to prove the fences against a replaced facet;
        // the store never reuses a name, so the retired record is dropped as a hand edit would.
        let _ = std::fs::remove_file(std::path::Path::new(&journal).join("facets/retired.json"));
        drop(guard);
        assert!(worker.join().unwrap().is_err());
        assert!(!journal.join("facets/work").exists());
    }

    #[cfg(unix)]
    fn reset_index_warnings() {
        TEST_INDEX_WARNINGS.with(|warnings| warnings.set(0));
    }

    #[cfg(unix)]
    fn index_warnings() -> usize {
        TEST_INDEX_WARNINGS.with(|warnings| warnings.get())
    }

    #[cfg(all(test, unix, feature = "full-tests"))]
    fn worker_events(bytes: &[u8]) -> Vec<Value> {
        std::str::from_utf8(bytes)
            .unwrap()
            .lines()
            .map(serde_json::from_str)
            .collect::<Result<_, _>>()
            .unwrap()
    }

    #[cfg(all(test, unix, feature = "full-tests"))]
    fn accumulator_worker_fixture(
        root: &tempfile::TempDir,
    ) -> (crate::prepare::RuntimePaths, ExecutionContext) {
        let talent_root = root.path().join("talent");
        let apps_root = root.path().join("apps");
        let templates_dir = root.path().join("templates");
        let journal = root.path().join("journal");
        fs::create_dir_all(&talent_root).unwrap();
        fs::create_dir_all(&apps_root).unwrap();
        fs::create_dir_all(&templates_dir).unwrap();
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            talent_root.join("pulse.md"),
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024, \"hook\":{\"pre\":\"pulse\",\"post\":\"pulse\"}, \"output\":\"json\", \"accumulate\":true, \"load\":{\"transcripts\":false}\n}\nfixture",
        )
        .unwrap();
        fs::write(
            journal.join("config/journal.json"),
            r#"{"providers":{"active":{"provider":"test","model":"test-model"}}}"#,
        )
        .unwrap();
        (
            crate::prepare::RuntimePaths {
                talent_root,
                apps_root,
                templates_dir,
            },
            ExecutionContext { journal },
        )
    }

    #[test]
    fn criterion_6_output_guard_is_atomic_and_bidirectional() {
        let root = tempfile::Builder::new()
            .prefix("solstone-talent-output-guard-")
            .tempdir_in("/var/tmp")
            .unwrap();
        let path = root.path().join("output.md");
        assert!(write_output(path.clone(), "one").unwrap());
        assert!(!write_output(path.clone(), "one").unwrap());
        assert_eq!(fs::read(path).unwrap(), b"one");
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn derivative_sidecars_preserve_consumed_sources_without_reading_body_lineage() {
        let root = tempfile::Builder::new()
            .prefix("solstone-talent-source-sidecars-")
            .tempdir_in(test_scratch_root())
            .unwrap();
        let talents = root.path().join("chronicle/20260102/talents");
        fs::create_dir_all(&talents).unwrap();
        let created_at = "2026-01-02T03:04:05Z".parse::<jiff::Timestamp>().unwrap();
        let consumed = |identity: &str, segment: &str, label: &str| {
            let source_key = SourceKey::from_verified_id(identity);
            let coordinate = Coordinate {
                day: "20260102".to_owned(),
                stream: format!("agent-memory-{}", source_key.component()),
                segment: segment.to_owned(),
            };
            ConsumedOriginal {
                origin: Origin {
                    kind: OriginKind::AgentMemory,
                    source_key,
                    creation_label: label.to_owned(),
                    created_at,
                    stream: coordinate.stream.clone(),
                    segment: coordinate.segment.clone(),
                    key: None,
                },
                coordinate,
            }
        };
        let original_a = consumed("source-a", "030405_1", "A");
        let original_b = consumed("source-b", "030406_1", "B");
        let forged = consumed("forged-source", "030407_1", "forged");

        write_output_with_sources(
            talents.join("first.md"),
            &serde_json::to_string(std::slice::from_ref(&forged)).unwrap(),
            std::slice::from_ref(&original_a),
        )
        .unwrap();
        let first_projections = project_talent_markdown(&talents, None).unwrap();
        assert_eq!(first_projections.len(), 1);
        let first = first_projections
            .into_iter()
            .find(|projection| projection.stem == "first")
            .unwrap();
        assert_eq!(first.sources, vec![original_a.clone()]);

        let mut second_sources = first.sources;
        second_sources.push(original_b.clone());
        write_output_with_sources(
            talents.join("second.md"),
            "Authored derivative",
            &second_sources,
        )
        .unwrap();
        let second = project_talent_markdown(&talents, None)
            .unwrap()
            .into_iter()
            .find(|projection| projection.stem == "second")
            .unwrap();
        assert_eq!(second.sources, vec![original_a, original_b]);
        assert!(!second.sources.contains(&forged));
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn source_sidecar_is_removed_when_body_write_fails() {
        let root = tempfile::Builder::new()
            .prefix("solstone-talent-sidecar-rollback-")
            .tempdir_in(test_scratch_root())
            .unwrap();
        let output = root.path().join("output.md");
        fs::create_dir_all(&output).unwrap();
        let sidecar = root.path().join("output.md.sources.json");
        let source_key = SourceKey::from_verified_id("rollback-source");
        let coordinate = Coordinate {
            day: "20260102".to_owned(),
            stream: format!("agent-memory-{}", source_key.component()),
            segment: "030405_1".to_owned(),
        };
        let source = ConsumedOriginal {
            origin: Origin {
                kind: OriginKind::AgentMemory,
                source_key,
                creation_label: "rollback test".to_owned(),
                created_at: "2026-01-02T03:04:05Z".parse::<jiff::Timestamp>().unwrap(),
                stream: coordinate.stream.clone(),
                segment: coordinate.segment.clone(),
                key: None,
            },
            coordinate,
        };

        assert!(write_output_with_sources(output, "body", &[source]).is_err());
        assert!(!sidecar.exists());
    }

    #[test]
    fn concurrent_pulse_writers_keep_each_receipt_at_its_own_ordinal() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("chronicle/20260101/talents/pulse.jsonl");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            path.with_extension("jsonl.display"),
            r#"{"0":{"old":true}}"#,
        )
        .unwrap();
        let start = std::sync::Barrier::new(8);
        std::thread::scope(|scope| {
            for n in 0..8 {
                let (root, start) = (root.path(), &start);
                scope.spawn(move || {
                    let mut row = Map::from_iter([("n".to_owned(), json!(n))]);
                    let fields = json!({"fallback":true});
                    start.wait();
                    append_day_record_with_sources(
                        root,
                        "20260101",
                        "pulse",
                        &mut row,
                        (n % 2 == 0).then_some(&fields),
                        &[],
                        &solstone_core_generate::Cancellation::never(),
                    )
                    .unwrap();
                });
            }
        });
        let rows: Vec<Map<String, Value>> =
            read_jsonl(&path, Vec::new(), MalformedPolicy::Skip).unwrap();
        assert_eq!(rows.len(), 8);
        let receipts = solstone_core_format::talent_display::read(root.path(), &path).unwrap();
        for (i, row) in rows.iter().enumerate() {
            let receipt = receipts.get(i.to_string());
            if row["n"].as_u64().unwrap() % 2 == 0 {
                assert_eq!(
                    receipt,
                    Some(&solstone_core_format::talent_display::pulse_receipt(
                        row,
                        &json!({"fallback":true})
                    ))
                );
            } else {
                assert!(receipt.is_none());
            }
        }
    }

    #[test]
    fn concurrent_writers_of_any_day_accumulator_keep_every_row() {
        let root = tempfile::tempdir().unwrap();
        let path = root
            .path()
            .join("chronicle/20260101/talents/activity.jsonl");
        let start = std::sync::Barrier::new(8);
        std::thread::scope(|scope| {
            for n in 0..8 {
                let (root, start) = (root.path(), &start);
                scope.spawn(move || {
                    let mut row = Map::from_iter([("n".to_owned(), json!(n))]);
                    start.wait();
                    append_day_record(root, "20260101", "activity", &mut row).unwrap();
                });
            }
        });
        let rows: Vec<Map<String, Value>> =
            read_jsonl(&path, Vec::new(), MalformedPolicy::Skip).unwrap();
        let mut seen = rows
            .iter()
            .map(|row| row["n"].as_u64().unwrap())
            .collect::<Vec<_>>();
        seen.sort_unstable();
        assert_eq!(seen, (0..8).collect::<Vec<_>>());
    }

    #[test]
    fn criterion_19_accumulator_stamps_preserves_and_drops_malformed() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("chronicle/20260101/talents/pulse.jsonl");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "bad\n{\"kept\":true}\n").unwrap();
        let mut record =
            Map::from_iter([("ts".to_owned(), json!(7)), ("new".to_owned(), json!(true))]);
        let result = append_day_record(root.path(), "20260101", "pulse", &mut record);
        // The index database is intentionally absent in this fixture; index failure is a warning.
        assert!(result.is_ok());
        let rows: Vec<Value> = read_jsonl(path, Vec::new(), MalformedPolicy::Skip).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1]["ts"], 7);
    }

    #[cfg(unix)]
    #[test]
    fn criterion_19_accumulator_is_atomic_unlocked_and_queues_without_sqlite() {
        let root = tempfile::tempdir().unwrap();
        let path = root
            .path()
            .join("chronicle/20260101/talents/nested/unrecognized.jsonl");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{\"kept\":true}\n").unwrap();
        let before_inode = fs::metadata(&path).unwrap().ino();
        let locked = std::fs::OpenOptions::new().read(true).open(&path).unwrap();
        let _lock = Flock::lock(locked, FlockArg::LockExclusiveNonblock).unwrap();
        // Queuing needs no writer admission, and leaves the database absent.
        reset_index_warnings();
        let mut record = Map::from_iter([("new".to_owned(), json!(true))]);
        append_day_record(root.path(), "20260101", "nested/unrecognized", &mut record).unwrap();
        assert_ne!(fs::metadata(&path).unwrap().ino(), before_inode);
        assert_eq!(index_warnings(), 0);
        assert!(!root.path().join("indexer/journal.sqlite").exists());
        assert!(!root.path().join("indexer/journal.sqlite.lock").exists());
    }

    #[test]
    fn a_day_accumulator_is_searchable_after_queuing_under_a_held_index_writer() {
        let root = tempfile::tempdir().unwrap();
        let lease = solstone_core_journal_io::hold_lock(
            solstone_core_indexer_store::db::db_path(root.path()),
            Default::default(),
        )
        .unwrap();
        let mut record = Map::from_iter([("summary".into(), json!("kestrel accumulator"))]);
        append_day_record(root.path(), "20260101", "pulse", &mut record).unwrap();
        assert_eq!(
            solstone_core_indexer_store::todo::inspect(root.path())
                .unwrap()
                .keys,
            ["20260101/talents/pulse.jsonl"]
        );
        assert!(!solstone_core_indexer_store::db::db_path(root.path()).exists());
        drop(lease);
        assert_eq!(
            solstone_core_indexer_store::todo::drain(root.path(), Default::default())
                .unwrap()
                .failed,
            0
        );
        let conn = solstone_core_indexer_store::open_index_reader(root.path()).unwrap();
        let count: i64 = conn
            .query_row(
                "SELECT count(*) FROM chunks WHERE chunks MATCH 'kestrel'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(count > 0);
        let check = solstone_core_indexer_store::scan::scan_journal(root.path(), false).unwrap();
        assert_eq!((check.indexed, check.removed), (0, 0));
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn criterion_19_index_failure_warns_once_and_worker_finishes() {
        let root = tempfile::tempdir().unwrap();
        let (paths, context) = accumulator_worker_fixture(&root);
        fs::write(context.journal.join("indexer"), b"not a directory").unwrap();
        let client =
            solstone_core_generate::OneShotClient::at_path(crate::test_support::one_shot_stub(
                root.path(),
                r#"{"title":"T","one_sentence":"S","full_details":"D","needs_you":[]}"#,
            ));
        reset_index_warnings();
        let mut output = Vec::new();
        crate::run_lines(
            Cursor::new(
                "{\"name\":\"pulse\",\"day\":\"20260101\",\"prompt\":\"hello\",\"cadence_window\":{\"since_ms\":0,\"segments\":[],\"activities\":[]}}\n",
            ),
            &mut output,
            &paths,
            &context,
            Ok(&client),
        );
        let events = worker_events(&output);
        assert!(events.iter().any(|event| event["event"] == "finish"));
        assert!(!events.iter().any(|event| event["event"] == "error"));
        assert_eq!(index_warnings(), 1);
    }

    #[test]
    fn story_commit_error_names_the_talent() {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("facets"), b"not a directory").unwrap();
        let error = apply(
            CommitPlan::Write(WriteIntent::Story {
                destination_id: "00000000-0000-4000-8000-000000000001".to_owned(),
                talent: "conversation".to_owned(),
                facet: "work".to_owned(),
                day: "20260101".to_owned(),
                record_id: "activity-1".to_owned(),
                value: json!({
                    "body":"body", "topics":[], "confidence":1,
                    "relations":[]
                }),
            }),
            &ExecutionContext {
                journal: root.path().to_owned(),
            },
        )
        .unwrap_err();
        assert_eq!(error.phase, "commit");
        assert_eq!(error.stage, "story");
        assert_eq!(error.talent, "conversation");
    }
}
