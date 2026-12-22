// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Speaker-attribution hook: matches each line's voice, writes the labels, and stops.
//!
//! No model is asked who spoke, so [`build`] always ends in a skip, never a prompt.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::Value;
use solstone_core_journal_io::SegmentLayout;
#[cfg(test)]
use solstone_core_speaker_resolve::admission::{
    admissible_person_pool, admissible_resolution_entities, saved_choice_excluded_by_admission,
};
use solstone_core_speaker_resolve::resolve::{
    RETIRED_VOICE_MODEL_REASON, ResolveOutcome, ResolveOutput,
};
use solstone_core_speaker_resolve::voiceprint_accumulation::{
    AccumulationEmbedding, AccumulationLabel, AccumulationRequest,
};

use crate::contract::PrePostState;
use crate::{ExecutionContext, PreparedTalent, RuntimeOutcome};

fn fields(prepared: &PreparedTalent) -> Option<(&str, SegmentLayout, &str, &str)> {
    let day = prepared.config.get("day")?.as_str()?;
    let segment = prepared.config.get("segment")?.as_str()?;
    let stream = prepared
        .config
        .get("stream")
        .and_then(Value::as_str)
        .filter(|stream| !stream.is_empty())
        .unwrap_or(solstone_core_journal_io::DEFAULT_STREAM);
    let layout =
        if let Some(layout_str) = prepared.config.get("stream_layout").and_then(Value::as_str) {
            match layout_str {
                "direct" => SegmentLayout::Direct,
                "named" => SegmentLayout::Named,
                _ => return None,
            }
        } else if stream == solstone_core_journal_io::DEFAULT_STREAM {
            SegmentLayout::Direct
        } else {
            SegmentLayout::Named
        };
    (!day.is_empty() && !segment.is_empty()).then_some((day, layout, segment, stream))
}

fn skipped(prepared: &PreparedTalent, reason: impl Into<String>) -> RuntimeOutcome {
    RuntimeOutcome::Skipped {
        stage: "speaker_attribution".to_owned(),
        talent: prepared.name.clone(),
        reason: reason.into(),
    }
}

fn segment_dir(
    journal: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    layout: SegmentLayout,
    create: bool,
) -> Result<PathBuf, String> {
    segment_dir_in(
        solstone_core_cli_copy::ENGLISH,
        journal,
        day,
        stream,
        segment,
        layout,
        create,
    )
}

fn segment_dir_in(
    locale: &str,
    journal: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    layout: SegmentLayout,
    create: bool,
) -> Result<PathBuf, String> {
    if create {
        let resolved = solstone_core_speaker_resolve::segment_catalog::resolve_exact(
            journal, day, stream, segment, layout,
        )
        .map_err(|error| error.to_string())?;
        match resolved {
            Some(path) => Ok(path),
            None => {
                let day_dir =
                    solstone_core_journal_io::day_path(journal, day, true).map_err(|error| {
                        match error {
                            solstone_core_journal_io::PathError::InvalidRelativePath { .. } => {
                                solstone_core_cli_copy::render_for(
                                    locale,
                                    "journal.cli.talent.path.day",
                                    &[],
                                )
                            }
                            _ => solstone_core_talent_cli::preview::path_detail(locale, &error),
                        }
                    })?;
                let rel = match layout {
                    SegmentLayout::Direct => {
                        if stream != "_default" {
                            return Err(solstone_core_cli_copy::display_for(
                                locale,
                                "journal.cli.talent.hook.stream.layout",
                                [("stream", &(stream))],
                            ));
                        }
                        segment.to_owned()
                    }
                    SegmentLayout::Named => format!("{stream}/{segment}"),
                };
                let contained =
                    solstone_core_journal_io::contained_path(&day_dir, &rel).map_err(|error| {
                        solstone_core_talent_cli::preview::path_detail(locale, &error)
                    })?;
                std::fs::create_dir_all(&contained).map_err(|error| error.to_string())?;
                Ok(contained)
            }
        }
    } else {
        if let Ok(Some(resolved)) = solstone_core_speaker_resolve::segment_catalog::resolve_exact(
            journal, day, stream, segment, layout,
        ) {
            return Ok(resolved);
        }
        let day_dir =
            solstone_core_journal_io::day_path(journal, day, false).map_err(
                |error| match error {
                    solstone_core_journal_io::PathError::InvalidRelativePath { .. } => {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.talent.path.day",
                            &[],
                        )
                    }
                    _ => solstone_core_talent_cli::preview::path_detail(locale, &error),
                },
            )?;
        let rel = match layout {
            SegmentLayout::Direct => {
                if stream != "_default" {
                    return Err(solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.talent.hook.stream.layout",
                        [("stream", &(stream))],
                    ));
                }
                segment.to_owned()
            }
            SegmentLayout::Named => format!("{stream}/{segment}"),
        };
        let contained = solstone_core_journal_io::contained_path(&day_dir, &rel)
            .map_err(|error| solstone_core_talent_cli::preview::path_detail(locale, &error))?;
        Ok(contained)
    }
}

fn lookup_detail(locale: &str, error: &solstone_core_journal_io::ExactLookupError) -> String {
    use solstone_core_journal_io::ExactLookupError;
    use solstone_core_journal_io::name_admission::{NameAdmissionReason, escape_name, escape_path};
    match error {
        ExactLookupError::InvalidComponent { candidate, reason } => {
            let candidate = escape_name(candidate);
            match reason {
                NameAdmissionReason::Empty => solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.talent.hook.lookup.empty",
                    [("candidate", &(candidate))],
                ),
                NameAdmissionReason::DotComponent => solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.talent.hook.lookup.dotcomponent",
                    [("candidate", &(candidate))],
                ),
                NameAdmissionReason::RootOrPrefix => solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.talent.hook.lookup.rootorprefix",
                    [("candidate", &(candidate))],
                ),
                NameAdmissionReason::Separator => solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.talent.hook.lookup.separator",
                    [("candidate", &(candidate))],
                ),
                NameAdmissionReason::Control => solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.talent.hook.lookup.control",
                    [("candidate", &(candidate))],
                ),
                _ => error.to_string(),
            }
        }
        ExactLookupError::WrongKind { path, kind } => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.talent.hook.lookup.kind",
            [
                ("path", &(escape_path(path))),
                ("kind", &(format!("{kind:?}"))),
            ],
        ),
        ExactLookupError::Containment(error) => solstone_core_talent_cli::preview::path_detail(
            locale,
            &solstone_core_journal_io::PathError::Escape(error.clone()),
        ),
        ExactLookupError::LayoutMismatch { stream } => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.talent.hook.lookup.layout",
            [("stream", &(format!("{stream:?}")))],
        ),
        ExactLookupError::Io { .. } => error.to_string(),
    }
}

fn resolve_detail(
    locale: &str,
    error: &solstone_core_speaker_resolve::resolve::ResolveError,
) -> String {
    use solstone_core_entity::{EntityLifecycleError, EntityResolutionError};
    use solstone_core_speaker_resolve::{evidence::EvidenceError, resolve::ResolveError};
    use solstone_core_talent_cli::preview::{path_detail, settings_detail};
    match error {
        ResolveError::Transcript(
            solstone_core_speaker_id::transcript::TranscriptError::InvalidUtf8,
        ) => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.talent.hook.transcript.bytes",
            &[],
        ),
        ResolveError::EntityStore(error)
        | ResolveError::EntityLifecycle(EntityLifecycleError::Store(error))
        | ResolveError::Evidence(EvidenceError::Entity(error))
        | ResolveError::Resolution(EntityResolutionError::Read(error)) => {
            crate::entity_read_detail(locale, error)
        }
        ResolveError::Path(error) | ResolveError::Evidence(EvidenceError::Path(error)) => {
            path_detail(locale, error)
        }
        ResolveError::ExactLookup(error)
        | ResolveError::Evidence(EvidenceError::ExactLookup(error)) => lookup_detail(locale, error),
        ResolveError::Evidence(EvidenceError::Config(error)) => settings_detail(locale, error),
        ResolveError::Resolution(EntityResolutionError::ResolvedChoiceEntityAbsent {
            ambiguity_id,
            entity_id,
        }) => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.talent.hook.resolution.absent",
            [
                ("ambiguity", &(ambiguity_id)),
                ("entity", &(format!("{entity_id:?}"))),
            ],
        ),
        ResolveError::Resolution(EntityResolutionError::ResolvedChoiceEntityBlocked {
            ambiguity_id,
            entity_id,
        }) => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.talent.hook.resolution.hidden",
            [
                ("ambiguity", &(ambiguity_id)),
                ("entity", &(format!("{entity_id:?}"))),
            ],
        ),
        _ => error.to_string(),
    }
}

fn label_values(output: &ResolveOutput) -> Vec<Value> {
    solstone_core_speaker_resolve::backfill::labels_json(output)
}

fn has_embeddings(segment: &Path) -> bool {
    std::fs::read_dir(segment)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .any(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|extension| extension == "npz")
        })
}

fn try_accumulate(
    journal: &Path,
    day: &str,
    layout: SegmentLayout,
    segment: &str,
    stream: &str,
    output: &ResolveOutput,
    cancellation: &solstone_core_generate::Cancellation,
) {
    let Some(source) = output.source.as_deref() else {
        return;
    };
    let result = (|| {
        let dir = segment_dir(journal, day, stream, segment, layout, false)?;
        let Some(embeddings) = solstone_core_speaker_id::embeddings::load_embeddings_file(
            &dir.join(format!("{source}.npz")),
        )
        .map_err(|error| error.to_string())?
        else {
            return Ok(());
        };
        accumulate_with_embeddings(
            journal,
            day,
            layout,
            segment,
            stream,
            output,
            embeddings
                .statements
                .into_iter()
                .map(|(sentence_id, values)| AccumulationEmbedding {
                    sentence_id,
                    values,
                })
                .collect(),
            cancellation,
        )
    })();
    // Preserve solstone/talent/speaker_attribution.py:73-79,204-210: flywheel failures warn only.
    if let Err(error) = result {
        log::warn!("voiceprint accumulation failed: {error}");
    }
}

#[allow(clippy::too_many_arguments)]
fn accumulate_with_embeddings(
    journal: &Path,
    day: &str,
    layout: SegmentLayout,
    segment: &str,
    stream: &str,
    output: &ResolveOutput,
    embeddings: Vec<AccumulationEmbedding>,
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<(), String> {
    let Some(source) = output.source.as_deref() else {
        return Ok(());
    };
    let entity_ids = output
        .labels
        .iter()
        .filter_map(|label| label.speaker.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let request = AccumulationRequest {
        journal_root: journal.to_owned(),
        day: day.to_owned(),
        stream_layout: layout,
        stream: stream.to_owned(),
        segment_key: segment.to_owned(),
        source: source.to_owned(),
        now_ms: jiff::Timestamp::now().as_millisecond(),
        encoder: solstone_core_entity::EncoderIdentity {
            id: "unresolved".to_owned(),
            sha256: "0".repeat(64),
            width: 256,
        },
        labels: output
            .labels
            .iter()
            .map(|label| AccumulationLabel {
                sentence_id: label.sentence_id,
                speaker: label.speaker.clone(),
                confidence: label.confidence.clone(),
                method: label.method.clone(),
            })
            .collect(),
        embeddings,
        entity_ids,
    };
    solstone_core_speaker_resolve::voiceprint_accumulation::accumulate_voiceprints_checked(
        &request,
        &|| crate::writers::check_cancellation(cancellation),
    )
    .map(|_| ())
    .map_err(|error| error.to_string())
}

fn is_dry_run(prepared: &PreparedTalent) -> bool {
    // Only this stage honors DRY_RUN_KEY; it is not a general per-stage dry-run flag.
    prepared
        .config
        .get(crate::DRY_RUN_KEY)
        .is_some_and(|value| value == &Value::Bool(true))
}

pub fn build(
    prepared: &mut PreparedTalent,
    context: &ExecutionContext,
) -> Result<PrePostState, RuntimeOutcome> {
    build_cancellable(
        prepared,
        context,
        &solstone_core_generate::Cancellation::never(),
    )
}

pub(crate) fn build_cancellable(
    prepared: &mut PreparedTalent,
    context: &ExecutionContext,
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<PrePostState, RuntimeOutcome> {
    if cancellation.is_cancelled() {
        return Err(RuntimeOutcome::Cancelled);
    }
    let Some((day, layout, segment, stream)) = fields(prepared) else {
        return Err(skipped(prepared, "no_segment_context"));
    };
    let dry_run = is_dry_run(prepared);
    // Preserve solstone/talent/speaker_attribution.py:40: this lookup creates a first-run segment
    // unless preview/dry-run asked for a read-only pass.
    let segment_dir = segment_dir_in(
        prepared.skip_locale(),
        &context.journal,
        day,
        stream,
        segment,
        layout,
        !dry_run,
    )
    .map_err(|error| skipped(prepared, error))?;
    let resolved = match solstone_core_speaker_resolve::resolve::resolve(
        &context.journal,
        day,
        stream,
        segment,
        layout,
        dry_run,
        jiff::Timestamp::now().as_millisecond(),
    ) {
        Ok(resolved) => resolved,
        Err(error) => {
            let reason = resolve_detail(prepared.skip_locale(), &error);
            if !dry_run && has_embeddings(&segment_dir) {
                solstone_core_speaker_id::labels::write_stub_labels_checked(
                    &segment_dir,
                    &reason,
                    &|| crate::writers::check_cancellation(cancellation),
                )
                .map_err(|error| skipped(prepared, error.to_string()))?;
            }
            return Err(skipped(prepared, reason));
        }
    };
    // Every non-resolved outcome used to report `no_embeddings`, so a broken owner
    // identity and a segment holding a perfectly good `audio.npz` produced the same
    // sentence. Name the outcome that actually occurred: only `Empty` is about
    // missing embeddings, and the other two are separately actionable.
    let resolved = match resolved {
        ResolveOutcome::Resolved(resolved) => resolved,
        outcome => {
            let reason = match outcome {
                ResolveOutcome::SegmentMissing => "no_segment",
                ResolveOutcome::IdentityInvalid => "identity_invalid",
                ResolveOutcome::NoOwnerCentroid => "no_owner_centroid",
                ResolveOutcome::Empty { .. } => "no_embeddings",
                ResolveOutcome::RetiredVoiceModel { .. } => RETIRED_VOICE_MODEL_REASON,
                ResolveOutcome::Resolved(_) => unreachable!("matched above"),
            };
            if !dry_run && has_embeddings(&segment_dir) {
                let checkpoint = || crate::writers::check_cancellation(cancellation);
                // A retired-model clear must never write hand labels away
                // because the current file could not be read.
                let written = if reason == RETIRED_VOICE_MODEL_REASON {
                    solstone_core_speaker_id::labels::write_stub_labels_strict_checked(
                        &segment_dir,
                        reason,
                        &checkpoint,
                    )
                } else {
                    solstone_core_speaker_id::labels::write_stub_labels_checked(
                        &segment_dir,
                        reason,
                        &checkpoint,
                    )
                };
                written.map_err(|error| skipped(prepared, error.to_string()))?;
            }
            return Err(skipped(prepared, reason));
        }
    };
    if resolved.labels.is_empty() {
        let reason = "no_embeddings";
        if !dry_run && has_embeddings(&segment_dir) {
            solstone_core_speaker_id::labels::write_stub_labels_checked(
                &segment_dir,
                reason,
                &|| crate::writers::check_cancellation(cancellation),
            )
            .map_err(|error| skipped(prepared, error.to_string()))?;
        }
        return Err(skipped(prepared, reason));
    }
    if !dry_run {
        solstone_core_speaker_id::labels::write_full_labels_checked(
            &segment_dir,
            label_values(&resolved),
            &solstone_core_speaker_resolve::backfill::metadata_json(&resolved),
            &|| crate::writers::check_cancellation(cancellation),
        )
        .map_err(|error| skipped(prepared, error.to_string()))?;
        try_accumulate(
            &context.journal,
            day,
            layout,
            segment,
            stream,
            &resolved,
            cancellation,
        );
    }
    // A line no voice matched stays unnamed: a guess from the words has no
    // voice behind it.
    Err(skipped(prepared, "voices_matched"))
}

#[cfg(test)]
pub(crate) mod tests {
    use serde_json::{Map, json};
    use std::io::{Cursor, Write};

    use solstone_core_npy::write_npy;
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    use super::*;

    #[test]
    fn segment_path_preserves_create_and_read_only_polarities() {
        // Derived from solstone/talent/speaker_attribution.py:40,200 and solstone/think/utils.py:389.
        let root = tempfile::tempdir().unwrap();
        let read_only = segment_dir(
            root.path(),
            "20260101",
            "main",
            "090000_300",
            solstone_core_journal_io::SegmentLayout::Named,
            false,
        )
        .unwrap();
        assert!(!read_only.exists());
        let created = segment_dir(
            root.path(),
            "20260101",
            "main",
            "090000_300",
            solstone_core_journal_io::SegmentLayout::Named,
            true,
        )
        .unwrap();
        assert!(created.is_dir());
    }

    #[test]
    fn direct_record_creation_does_not_create_a_named_default_tree() {
        let root = tempfile::tempdir().unwrap();
        let expected = root
            .path()
            .canonicalize()
            .unwrap()
            .join("chronicle/20260101/090000_300");
        assert_eq!(
            segment_dir(
                root.path(),
                "20260101",
                "_default",
                "090000_300",
                solstone_core_journal_io::SegmentLayout::Direct,
                false,
            )
            .unwrap(),
            expected
        );
        assert!(!expected.exists());
        let mut prepared = PreparedTalent::new(
            "speaker_attribution".to_owned(),
            Map::from_iter([
                ("day".to_owned(), Value::String("20260101".to_owned())),
                ("segment".to_owned(), Value::String("090000_300".to_owned())),
            ]),
        );
        let _ = build(
            &mut prepared,
            &ExecutionContext {
                journal: root.path().to_owned(),
            },
        );
        assert!(expected.is_dir());
        assert!(!root.path().join("chronicle/20260101/_default").exists());
        assert!(
            segment_dir(
                root.path(),
                "20260101",
                "_default",
                "../outside",
                solstone_core_journal_io::SegmentLayout::Direct,
                true,
            )
            .is_err()
        );
        assert!(!root.path().join("chronicle/outside").exists());
    }

    #[test]
    fn criterion_7_build_writes_unless_dry_run() {
        let root = tempfile::tempdir().unwrap();
        let mut prepared = PreparedTalent::new(
            "speaker_attribution".to_owned(),
            Map::from_iter([
                ("day".to_owned(), Value::String("20260101".to_owned())),
                ("segment".to_owned(), Value::String("090000_300".to_owned())),
                ("stream".to_owned(), Value::String("main".to_owned())),
            ]),
        );
        let _ = build(
            &mut prepared,
            &ExecutionContext {
                journal: root.path().to_owned(),
            },
        );
        assert!(
            root.path()
                .join("chronicle/20260101/main/090000_300")
                .is_dir(),
            "a real pre-step must create the segment directory"
        );

        let preview = tempfile::tempdir().unwrap();
        let mut dry = prepared;
        dry.config
            .insert(crate::DRY_RUN_KEY.to_owned(), Value::Bool(true));
        let _ = build(
            &mut dry,
            &ExecutionContext {
                journal: preview.path().to_owned(),
            },
        );
        assert!(
            !preview
                .path()
                .join("chronicle/20260101/main/090000_300")
                .exists(),
            "preview dry-run must not create the segment directory"
        );
    }

    #[test]
    fn missing_context_skips_generation() {
        // Derived from solstone/talent/speaker_attribution.py:37.
        let root = tempfile::tempdir().unwrap();
        let mut prepared = PreparedTalent::new("speaker_attribution".to_owned(), Map::new());
        let outcome = build(
            &mut prepared,
            &ExecutionContext {
                journal: root.path().to_owned(),
            },
        )
        .unwrap_err();
        assert!(
            matches!(outcome, RuntimeOutcome::Skipped { reason, .. } if reason == "no_segment_context")
        );
    }

    #[test]
    fn embeddings_gate_writes_a_stub_before_skipping() {
        // Derived from solstone/talent/speaker_attribution.py:45-58.
        let root = tempfile::tempdir().unwrap();
        let segment = segment_dir(
            root.path(),
            "20260101",
            "main",
            "090000_300",
            solstone_core_journal_io::SegmentLayout::Named,
            true,
        )
        .unwrap();
        std::fs::write(segment.join("transcript.npz"), "fixture").unwrap();
        let mut prepared = PreparedTalent::new(
            "speaker_attribution".to_owned(),
            Map::from_iter([
                ("day".to_owned(), Value::String("20260101".to_owned())),
                ("segment".to_owned(), Value::String("090000_300".to_owned())),
                ("stream".to_owned(), Value::String("main".to_owned())),
            ]),
        );
        let outcome = build(
            &mut prepared,
            &ExecutionContext {
                journal: root.path().to_owned(),
            },
        )
        .unwrap_err();
        // This fixture writes no owner identity at all, so the honest reason names
        // that rather than blaming absent embeddings.
        let RuntimeOutcome::Skipped { reason, .. } = outcome else {
            panic!("expected a skip, got {outcome:?}");
        };
        assert_eq!(reason, "identity_invalid");
        assert_eq!(
            serde_json::from_str::<Value>(
                &std::fs::read_to_string(segment.join("talents/speaker_labels.json")).unwrap(),
            )
            .unwrap()["reason"],
            "identity_invalid"
        );
    }

    pub(crate) fn write_statement_embeddings(path: &Path, ids: &[i32], values: &[Vec<f32>]) {
        let flat = values.iter().flatten().copied().collect::<Vec<_>>();
        let f32_bytes = flat
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect::<Vec<_>>();
        let i32_bytes = ids
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect::<Vec<_>>();
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        writer
            .start_file("embeddings.npy", options)
            .expect("member");
        writer
            .write_all(&write_npy(
                "<f4",
                &format!("({}, 256)", values.len()),
                &f32_bytes,
            ))
            .expect("embeddings");
        writer
            .start_file("statement_ids.npy", options)
            .expect("member");
        writer
            .write_all(&write_npy("<i4", &format!("({},)", ids.len()), &i32_bytes))
            .expect("ids");
        writer.start_file("encoder.npy", options).expect("member");
        writer
            .write_all(&solstone_core_npy::write_npy(
                "<U22",
                "()",
                &"wespeaker-resnet34-256"
                    .chars()
                    .flat_map(|c| u32::from(c).to_le_bytes())
                    .collect::<Vec<_>>(),
            ))
            .expect("encoder");
        std::fs::write(path, writer.finish().expect("archive").into_inner()).expect("npz");
    }

    const DAY: &str = "20260102";
    const KEY: &str = "090000_300";

    fn vector(x: f32, y: f32, z: f32) -> Vec<f32> {
        let mut values = vec![0.0; 256];
        values[0] = x;
        values[1] = y;
        values[2] = z;
        values
    }

    /// The owner, and Ada with one voice sample she was given by hand, in a
    /// recording that lists Ada and Bo. Each line is one entry of `voices`.
    fn spoken(root: &Path, voices: &[Vec<f32>]) -> PathBuf {
        for (id, name, owner) in [
            ("owner", "Owner", true),
            ("ada", "Ada", false),
            ("bo", "Bo", false),
        ] {
            let entity = root.join("entities").join(id);
            std::fs::create_dir_all(&entity).unwrap();
            std::fs::write(
                entity.join("entity.json"),
                json!({"id": id, "name": name, "type": "Person", "is_principal": owner})
                    .to_string(),
            )
            .unwrap();
        }
        solstone_core_speaker_resolve::owner_centroid::write_owner_centroid(
            root,
            "owner",
            &solstone_core_speaker_resolve::owner_centroid::OwnerCentroidWriteInput {
                centroid: vector(1.0, 0.0, 0.0),
                cluster_size: 30,
                timestamp: "2026-01-01T12:00:00Z".to_owned(),
                evidence_tier: "high".to_owned(),
            },
        )
        .unwrap();
        let earlier = root.join("chronicle/20260101/main/080000_300/talents");
        std::fs::create_dir_all(&earlier).unwrap();
        std::fs::write(
            earlier.join("speaker_labels.json"),
            json!({"labels": [{"sentence_id": 1, "speaker": "ada", "method": "user_assigned"}],
                   "candidate_evidence": [{"entity_id": "ada", "sources": ["speakers"]}]})
            .to_string(),
        )
        .unwrap();
        solstone_core_entity::save_voiceprints_batch(
            root,
            "ada",
            &[solstone_core_entity::VoiceprintItem {
                embedding: vector(0.0, 1.0, 0.0),
                metadata: json!({"day": "20260101", "stream": "main", "stream_layout": "named",
                                 "segment_key": "080000_300", "source": "audio",
                                 "sentence_id": 1,
                                 "added_at": jiff::Timestamp::now().as_millisecond()}),
            }],
            &solstone_core_entity::EncoderIdentity {
                id: "unresolved".to_owned(),
                sha256: "0".repeat(64),
                width: 256,
            },
        )
        .unwrap();
        let segment = root.join("chronicle").join(DAY).join("main").join(KEY);
        std::fs::create_dir_all(segment.join("talents")).unwrap();
        std::fs::write(segment.join("talents/speakers.json"), r#"["Ada", "Bo"]"#).unwrap();
        let ids = (1..=voices.len() as i32).collect::<Vec<_>>();
        write_statement_embeddings(&segment.join("audio.npz"), &ids, voices);
        let mut lines = vec![json!({"raw": "audio.flac"}).to_string()];
        lines.extend(ids.iter().map(|id| {
            json!({"start": format!("09:00:{id:02}"), "sentence_id": id, "text": "The beds go in on Saturday."})
                .to_string()
        }));
        std::fs::write(segment.join("audio.jsonl"), lines.join("\n") + "\n").unwrap();
        segment
    }

    /// Runs the talent as the journal ships it, with a model that must not be asked.
    fn run_shipped(root: &Path) -> RuntimeOutcome {
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            json!({"providers": {"active": {"provider": "test", "model": "test-model"}}})
                .to_string(),
        )
        .unwrap();
        let payload = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone");
        let request =
            json!({"name": "speaker_attribution", "day": DAY, "segment": KEY, "stream": "main"});
        let model =
            |_: &solstone_core_generate::GenerateRequest| panic!("a model was asked who spoke");
        crate::execute_request(
            request.as_object().unwrap().clone(),
            &crate::prepare::RuntimePaths {
                talent_root: payload.join("talent"),
                templates_dir: payload.join("think/templates"),
                apps_root: payload.join("apps"),
            },
            &ExecutionContext {
                journal: root.to_owned(),
            },
            &model,
            &mut Vec::new(),
            &solstone_core_generate::Cancellation::never(),
        )
    }

    /// `[line, name, suggestion, confidence, method]` for each saved label.
    fn saved_lines(segment: &Path) -> Vec<Value> {
        let saved: Value = serde_json::from_slice(
            &std::fs::read(segment.join("talents/speaker_labels.json")).unwrap(),
        )
        .unwrap();
        let rows = saved["labels"].as_array().unwrap();
        rows.iter()
            .map(|row| {
                json!([
                    row["sentence_id"],
                    row["speaker"],
                    row["candidate"],
                    row["confidence"],
                    row["method"]
                ])
            })
            .collect()
    }

    #[test]
    fn the_shipped_talent_labels_a_recording_and_asks_no_model() {
        let owner = vector(1.0, 0.0, 0.0);
        let ada = vector(0.0, 1.0, 0.0);
        let near_ada = vector(0.0, 0.3, 0.954);
        let stranger = vector(0.0, 0.0, 1.0);
        for (voices, expected) in [
            (
                vec![owner.clone(), ada.clone()],
                vec![
                    json!([1, "owner", null, "high", "owner_centroid"]),
                    json!([2, "ada", null, "high", "acoustic"]),
                ],
            ),
            (
                vec![owner, ada, near_ada, stranger],
                vec![
                    json!([1, "owner", null, "high", "owner_centroid"]),
                    json!([2, "ada", null, "high", "acoustic"]),
                    json!([3, null, "ada", "medium", "acoustic"]),
                    json!([4, null, null, null, null]),
                ],
            ),
        ] {
            let root = tempfile::tempdir().unwrap();
            let segment = spoken(root.path(), &voices);
            let outcome = run_shipped(root.path());
            assert!(
                matches!(&outcome, RuntimeOutcome::Skipped { reason, .. } if reason == "voices_matched"),
                "{outcome:?}"
            );
            assert_eq!(saved_lines(&segment), expected);
        }
    }

    #[test]
    fn only_a_matched_line_trains_a_voice() {
        let root = tempfile::tempdir().unwrap();
        spoken(
            root.path(),
            &[vector(0.0, 1.0, 0.0), vector(0.0, 0.3, 0.954)],
        );
        run_shipped(root.path());
        let archive =
            solstone_core_entity::load_entity_voiceprints_file(root.path(), "ada").unwrap();
        let trained = archive
            .metadata
            .iter()
            .map(|row| serde_json::from_str::<Value>(row).unwrap())
            .filter(|row| row["day"] == DAY)
            .map(|row| row["sentence_id"].clone())
            .collect::<Vec<_>>();
        assert_eq!(trained, [json!(1)], "a suggestion must not train a voice");
    }

    #[test]
    fn speaker_attribution_lane_admission_and_resolution_cases() {
        let root = tempfile::tempdir().unwrap();
        let person = solstone_core_entity::JournalEntity {
            id: "helen_trent".to_owned(),
            value: json!({
                "id": "helen_trent",
                "name": "Helen Trent",
                "type": "Person",
                "aka": ["Hel Trent"],
                "blocked": false
            }),
        };

        let non_person = solstone_core_entity::JournalEntity {
            id: "laser_cutter_tool".to_owned(),
            value: json!({
                "id": "laser_cutter_tool",
                "name": "Laser Cutter Tool",
                "type": "Tool",
                "aka": ["LCutter"],
                "blocked": false
            }),
        };

        let all_entities = vec![&person, &non_person];
        let unblocked = vec![&person, &non_person];
        let pool = admissible_person_pool(&unblocked);
        assert_eq!(pool.len(), 1);
        assert_eq!(pool[0].id, "helen_trent");

        let resolution_entities = admissible_resolution_entities(&pool);
        let scope = json!({"kind": "journal"});

        // 1. Person exact resolves
        let res1 = solstone_core_entity::record_entity_resolution(
            root.path(),
            "Helen Trent",
            &resolution_entities,
            scope.clone(),
            json!({"lane": "talent.speaker_attribution", "day": "20260101"}),
            0.85,
            false,
        )
        .unwrap();
        assert_eq!(
            res1.outcome,
            solstone_core_entity::EntityResolutionOutcome::Resolved
        );

        // 2. Person alias resolves
        let res2 = solstone_core_entity::record_entity_resolution(
            root.path(),
            "Hel Trent",
            &resolution_entities,
            scope.clone(),
            json!({"lane": "talent.speaker_attribution", "day": "20260101"}),
            0.85,
            false,
        )
        .unwrap();
        assert_eq!(
            res2.outcome,
            solstone_core_entity::EntityResolutionOutcome::Resolved
        );

        // 3. Saved Person choice
        let obs3 = solstone_core_entity::AmbiguityObservation {
            scope: scope.clone(),
            query: "Helen".to_owned(),
            normalized_query: "helen".to_owned(),
            observed_tier: 5,
            ranked_candidates: vec![
                json!({"id": "helen_trent", "name": "Helen Trent", "tier": 5, "score": 80.0}),
            ],
            origin: json!({"lane": "segment", "day": "20260804", "segment_id": "s1"}),
        };
        solstone_core_entity::record_ambiguity_observation(root.path(), &obs3).unwrap();

        let choice_req = solstone_core_entity::AmbiguityChoiceRequest {
            scope: scope.clone(),
            query: "Helen".to_owned(),
            entity_id: "helen_trent".to_owned(),
            origin: None,
        };
        let eligible = vec![solstone_core_entity::AmbiguityChoiceEntity {
            id: "helen_trent".to_owned(),
            blocked: false,
        }];
        solstone_core_entity::record_ambiguity_choice(root.path(), &choice_req, &eligible).unwrap();
        let excluded_person =
            saved_choice_excluded_by_admission(root.path(), &scope, "Helen", &all_entities)
                .unwrap();
        assert!(!excluded_person);

        // 4. Non-Person exact does not resolve in Person pool
        let res4 = solstone_core_entity::record_entity_resolution(
            root.path(),
            "Laser Cutter Tool",
            &resolution_entities,
            scope.clone(),
            json!({"lane": "talent.speaker_attribution", "day": "20260101"}),
            0.85,
            false,
        )
        .unwrap();
        assert_ne!(
            res4.outcome,
            solstone_core_entity::EntityResolutionOutcome::Resolved
        );

        // 5. Non-Person alias does not resolve in Person pool
        let res5 = solstone_core_entity::record_entity_resolution(
            root.path(),
            "LCutter",
            &resolution_entities,
            scope.clone(),
            json!({"lane": "talent.speaker_attribution", "day": "20260101"}),
            0.85,
            false,
        )
        .unwrap();
        assert_ne!(
            res5.outcome,
            solstone_core_entity::EntityResolutionOutcome::Resolved
        );

        // 6. Saved Non-Person choice is excluded by admission
        let obs6 = solstone_core_entity::AmbiguityObservation {
            scope: scope.clone(),
            query: "Cutter".to_owned(),
            normalized_query: "cutter".to_owned(),
            observed_tier: 5,
            ranked_candidates: vec![
                json!({"id": "laser_cutter_tool", "name": "Laser Cutter Tool", "tier": 5, "score": 80.0}),
            ],
            origin: json!({"lane": "segment", "day": "20260804", "segment_id": "s1"}),
        };
        solstone_core_entity::record_ambiguity_observation(root.path(), &obs6).unwrap();

        let tool_choice = solstone_core_entity::AmbiguityChoiceRequest {
            scope: scope.clone(),
            query: "Cutter".to_owned(),
            entity_id: "laser_cutter_tool".to_owned(),
            origin: None,
        };
        let tool_eligible = vec![solstone_core_entity::AmbiguityChoiceEntity {
            id: "laser_cutter_tool".to_owned(),
            blocked: false,
        }];
        solstone_core_entity::record_ambiguity_choice(root.path(), &tool_choice, &tool_eligible)
            .unwrap();
        let excluded_tool =
            saved_choice_excluded_by_admission(root.path(), &scope, "Cutter", &all_entities)
                .unwrap();
        assert!(excluded_tool);
    }

    #[test]
    fn exact_tool_match_on_participation_lane_resolves_and_is_not_set_aside() {
        let root = tempfile::tempdir().unwrap();
        let tool = solstone_core_entity::JournalEntity {
            id: "quantum_bench_tool".to_owned(),
            value: json!({
                "id": "quantum_bench_tool",
                "name": "Quantum Bench Tool",
                "type": "Tool",
                "aka": [],
                "blocked": false
            }),
        };

        let resolution_entities = vec![tool.resolution_entity()];
        let scope = json!({"kind": "journal"});

        let res = solstone_core_entity::record_entity_resolution(
            root.path(),
            "Quantum Bench Tool",
            &resolution_entities,
            scope,
            json!({"lane": "talent.participation", "facet": "work"}),
            0.85,
            false,
        )
        .unwrap();
        assert_eq!(
            res.outcome,
            solstone_core_entity::EntityResolutionOutcome::Resolved
        );
        assert_eq!(res.entity_index, Some(0));
    }
}
