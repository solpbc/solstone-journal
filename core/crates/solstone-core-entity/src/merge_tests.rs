// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use super::store::merge::commit_entity_merge_with_injector as commit_entity_merge_with_injector_with_encoder;
use super::store::merge::merge_facets;
use super::store::merge::merge_voiceprints as merge_voiceprints_with_encoder;
use super::store::merge::{dedupe_akas, dedupe_emails};
use super::store::voiceprints::{read_voiceprints_npz, write_voiceprints_npz};
use crate::{
    EncoderIdentity, EntityLifecycleError, EntityMergeError, EntityMergeOptions,
    commit_entity_merge as commit_entity_merge_with_encoder, guard_restore_does_not_cross_merge,
    hold_entity_trust_lock, preview_entity_merge, read_entity_identity, read_visible_history,
    save_entity_identity,
};
#[cfg(all(test, feature = "full-tests"))]
use crate::{EntityTrustLockError, EntityWriteError, LockError};
use serde_json::{Value, json};
use solstone_core_journal_io::{LockOptions, hold_lock};
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
#[cfg(all(test, feature = "full-tests"))]
use std::time::Duration;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

type MergeInjector<'a> = &'a (dyn Fn(&str, usize) -> bool + 'static);

fn test_encoder() -> EncoderIdentity {
    EncoderIdentity {
        id: "test-encoder".to_owned(),
        sha256: "0000000000000000000000000000000000000000000000000000000000000000".to_owned(),
        width: 256,
    }
}

fn merge_voiceprints(
    journal: &std::path::Path,
    source_id: &str,
    target_id: &str,
) -> Result<super::store::merge::VoiceprintMergeStats, EntityMergeError> {
    merge_voiceprints_with_encoder(
        journal,
        source_id,
        target_id,
        &test_encoder(),
        LockOptions::default(),
    )
}

fn commit_entity_merge(
    journal: &std::path::Path,
    source_id: &str,
    target_id: &str,
    options: EntityMergeOptions,
) -> Result<crate::EntityMergeReport, EntityMergeError> {
    commit_entity_merge_with_encoder(journal, source_id, target_id, options, &test_encoder())
}

fn commit_entity_merge_with_injector(
    journal: &std::path::Path,
    source_id: &str,
    target_id: &str,
    options: EntityMergeOptions,
    injector: Option<MergeInjector<'_>>,
) -> Result<crate::EntityMergeReport, EntityMergeError> {
    commit_entity_merge_with_injector_with_encoder(
        journal,
        source_id,
        target_id,
        options,
        &test_encoder(),
        injector,
    )
}

fn voiceprint_journal() -> PathBuf {
    // A retained fixture must stay unique when a later process reuses a PID.
    let path = tempfile::Builder::new()
        .prefix("solstone-voiceprint-")
        .tempdir()
        .unwrap()
        .keep();
    fs::canonicalize(path).unwrap()
}

#[cfg(unix)]
#[test]
fn merge_accepts_an_aliased_journal_root_and_records_the_merged_id() {
    let journal = voiceprint_journal();
    let alias = journal.with_extension("alias");
    std::os::unix::fs::symlink(&journal, &alias).unwrap();
    for id in ["source", "target"] {
        save_entity_identity(&journal, id, &json!({"id":id,"name":id}), None).unwrap();
        let facet = journal.join(format!("facets/work/entities/{id}"));
        fs::create_dir_all(&facet).unwrap();
        fs::write(
            facet.join("entity.json"),
            json!({"entity_id":id}).to_string(),
        )
        .unwrap();
        fs::write(
            facet.join("observations.jsonl"),
            json!({"content":id}).to_string(),
        )
        .unwrap();
    }
    let merged =
        commit_entity_merge(&alias, "source", "target", EntityMergeOptions::default()).unwrap();
    assert!(!journal.join("entities/source").exists());
    let crate::RetiredEntities::Loaded(retired) = crate::read_retired_entities(&journal) else {
        panic!("merged id recorded");
    };
    assert_eq!(retired["source"].successor, "target");
    assert_eq!(retired["source"].dir, "source");
    assert_eq!(
        retired["source"].merge_id.as_deref(),
        Some(merged.merge_id.as_str())
    );
    // A merge is permanent: the merged id is never created again.
    assert!(matches!(
        save_entity_identity(&journal, "source", &json!({"id":"source","name":"source"}), None),
        Err(crate::EntityWriteError::IdentityMerged { successor, .. }) if successor == "target"
    ));
    fs::remove_file(alias).unwrap();
    fs::remove_dir_all(journal).unwrap();
}

#[cfg(unix)]
#[test]
fn source_namespace_sync_failure_keeps_uncommitted_recovery_and_retry_succeeds() {
    for relative in [".", "entities", "entities/target/history/events", "logs"] {
        let journal = voiceprint_journal();
        for id in ["source", "target"] {
            save_entity_identity(&journal, id, &json!({"id":id,"name":id}), None).unwrap();
        }
        let error = super::store::with_source_sync_failure(relative, || {
            commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
        })
        .unwrap_err();
        assert!(
            error.to_string().contains("source directory sync failure"),
            "{relative}: {error}"
        );
        let state: serde_json::Value = serde_json::from_slice(
            &fs::read(journal.join("health/entity-merge-recovery/state.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(state["source_committed"], false);
        assert_ne!(state["finished"], true);
        assert!(
            journal
                .join("health/entity-merge-recovery/00000000.json")
                .is_file()
        );
        assert!(!journal.join("entities/source").exists());
        commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
        assert!(!journal.join("health/entity-merge-recovery").exists());
        fs::remove_dir_all(journal).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn an_interrupted_merge_is_settled_before_its_candidate_is_accepted() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(&journal, id, &json!({"id":id,"name":id}), None).unwrap();
    }
    crate::record_merge_candidate(
        &journal, "work", "20260101", "source", "source", "target", "target", "evidence", None,
        None, None,
    )
    .unwrap();
    super::store::with_source_sync_failure(".", || {
        commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
    })
    .unwrap_err();
    // The merge wrote its record entry and removed the source, then stopped
    // before its commit was durable: it reads like a merge that stands.
    let record: serde_json::Value =
        serde_json::from_slice(&fs::read(journal.join("entities/retired.json")).unwrap()).unwrap();
    let merge_id = record["ids"]["source"]["merge_id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(record["ids"]["source"]["state"], "merged");
    assert!(!journal.join("entities/source").exists());
    assert!(journal.join("health/entity-merge-recovery").exists());

    let refused = crate::accept_merge_candidate(&journal, "work", "source", "target", &merge_id);
    assert!(
        matches!(
            &refused,
            Err(crate::EntityReviewCandidateError::NoActiveRecordedMerge)
        ),
        "{refused:?}"
    );
    assert!(journal.join("entities/source/entity.json").is_file());
    assert!(!journal.join("health/entity-merge-recovery").exists());
    let candidates = crate::load_merge_candidates(&journal, None, None).unwrap();
    assert!(candidates.iter().all(|row| row["status"] != "accepted"));
    fs::remove_dir_all(journal).unwrap();
}

#[cfg(unix)]
#[test]
fn restored_sources_keep_before_images_when_namespace_sync_fails() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(&journal, id, &json!({"id":id,"name":id}), None).unwrap();
    }
    let before = solstone_core_journal_io::capture_snapshot(&journal, "entities/source").unwrap();
    let error = super::store::with_source_sync_failure("entities/source", || {
        commit_entity_merge_with_injector(
            &journal,
            "source",
            "target",
            EntityMergeOptions::default(),
            Some(&|phase, _| phase == "cleanup"),
        )
    })
    .unwrap_err();
    assert!(
        error.to_string().contains("source directory sync failure"),
        "{error}"
    );
    assert_eq!(
        solstone_core_journal_io::capture_snapshot(&journal, "entities/source").unwrap(),
        before
    );
    let state: serde_json::Value = serde_json::from_slice(
        &fs::read(journal.join("health/entity-merge-recovery/state.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(state["source_committed"], false);
    assert_ne!(state["finished"], true);
    assert!(
        journal
            .join("health/entity-merge-recovery/00000000.json")
            .is_file()
    );
    fs::remove_dir_all(journal).unwrap();
}
fn row(value: f32) -> Vec<f32> {
    vec![value; 256]
}
fn metadata(key: &str) -> String {
    format!(r#"{{"day":"d","segment_key":"s","source":"x","sentence_id":"{key}"}}"#)
}
fn write_voiceprints(
    journal: &std::path::Path,
    id: &str,
    rows: Vec<Vec<f32>>,
    metadata: Vec<String>,
) {
    write_voiceprints_with_identity(journal, id, rows, metadata, &test_encoder(), true);
}

fn seed_self_resolving_identity(journal: &Path, id: &str) {
    let path = journal.join(format!("entities/{id}/entity.json"));
    if path.exists() {
        return;
    }
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, format!(r#"{{"id":"{id}"}}"#)).unwrap();
}

fn write_voiceprints_at(
    journal: &Path,
    directory: &str,
    rows: Vec<Vec<f32>>,
    metadata: Vec<String>,
    identity: &EncoderIdentity,
) {
    let path = journal.join(format!("entities/{directory}/voiceprints.npz"));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let embeddings = rows.into_iter().flatten().collect::<Vec<_>>();
    let bytes = write_voiceprints_npz(
        &embeddings,
        &metadata,
        &super::store::voiceprints::VoiceprintEnvelope::default(),
        identity,
    )
    .unwrap();
    fs::write(path, bytes).unwrap();
}

fn write_voiceprints_with_identity(
    journal: &std::path::Path,
    id: &str,
    rows: Vec<Vec<f32>>,
    metadata: Vec<String>,
    identity: &EncoderIdentity,
    legacy: bool,
) {
    seed_self_resolving_identity(journal, id);
    let path = journal.join(format!("entities/{id}/voiceprints.npz"));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let embeddings = rows.into_iter().flatten().collect::<Vec<_>>();
    let bytes = write_voiceprints_npz(
        &embeddings,
        &metadata,
        &super::store::voiceprints::VoiceprintEnvelope::default(),
        identity,
    )
    .unwrap();
    fs::write(
        path,
        if legacy {
            rewrite_member(&bytes, "envelope.npy", None)
        } else {
            bytes
        },
    )
    .unwrap();
}

fn rewrite_member(archive: &[u8], name: &str, replacement: Option<&[u8]>) -> Vec<u8> {
    let mut source = ZipArchive::new(Cursor::new(archive)).unwrap();
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let mut found = false;
    for index in 0..source.len() {
        let mut member = source.by_index(index).unwrap();
        let member_name = member.name().unwrap().into_owned();
        let mut bytes = Vec::new();
        member.read_to_end(&mut bytes).unwrap();
        if member_name == name {
            found = true;
            if let Some(replacement) = replacement {
                writer.start_file(member_name, options).unwrap();
                writer.write_all(replacement).unwrap();
            }
        } else {
            writer.start_file(member_name, options).unwrap();
            writer.write_all(&bytes).unwrap();
        }
    }
    if !found && let Some(replacement) = replacement {
        writer.start_file(name, options).unwrap();
        writer.write_all(replacement).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn envelope_npy(identity: &EncoderIdentity, version: u32) -> Vec<u8> {
    let serialized = json!({
        "format": "solstone-voiceprint-envelope",
        "version": version,
        "encoder": identity.id,
        "encoder_sha256": identity.sha256,
        "width": identity.width,
    })
    .to_string();
    let width = serialized.chars().count();
    let mut payload = Vec::new();
    for character in serialized.chars() {
        payload.extend_from_slice(&(character as u32).to_le_bytes());
    }
    let mut header = format!("{{'descr': '<U{width}', 'fortran_order': False, 'shape': (1,), }}");
    let padding = (64 - ((10 + header.len() + 1) % 64)) % 64;
    header.push_str(&" ".repeat(padding));
    header.push('\n');
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"\x93NUMPY");
    bytes.extend_from_slice(&[1, 0]);
    bytes.extend_from_slice(&(header.len() as u16).to_le_bytes());
    bytes.extend_from_slice(header.as_bytes());
    bytes.extend_from_slice(&payload);
    bytes
}
fn read_rows(journal: &std::path::Path, id: &str) -> super::store::voiceprints::VoiceprintArchive {
    read_voiceprints_npz(&fs::read(journal.join(format!("entities/{id}/voiceprints.npz"))).unwrap())
        .unwrap()
}

#[test]
fn voiceprints_copy_source_when_target_is_missing() {
    let journal = voiceprint_journal();
    write_voiceprints(&journal, "source", vec![row(2.0)], vec![metadata("1")]);
    seed_self_resolving_identity(&journal, "target");
    assert_eq!(
        merge_voiceprints(&journal, "source", "target")
            .unwrap()
            .added,
        1
    );
    let target = read_rows(&journal, "target");
    assert_eq!(target.metadata, vec![metadata("1")]);
    assert_eq!(target.envelope.encoder, Some(test_encoder()));
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn voiceprint_merge_carries_matching_known_identity_and_refuses_mismatch() {
    let journal = voiceprint_journal();
    let source = EncoderIdentity {
        id: "source".to_owned(),
        sha256: "1111111111111111111111111111111111111111111111111111111111111111".to_owned(),
        width: 256,
    };
    let target = EncoderIdentity {
        id: "target".to_owned(),
        sha256: "2222222222222222222222222222222222222222222222222222222222222222".to_owned(),
        width: 256,
    };
    write_voiceprints_with_identity(
        &journal,
        "source",
        vec![row(2.0)],
        vec![metadata("1")],
        &source,
        false,
    );
    write_voiceprints_with_identity(
        &journal,
        "target",
        vec![row(3.0)],
        vec![metadata("2")],
        &target,
        false,
    );
    let error = merge_voiceprints(&journal, "source", "target").unwrap_err();
    assert!(matches!(
        error,
        EntityMergeError::VoiceprintEncoderMismatch {
            source_entity_id,
            target_entity_id,
            source_encoder_id,
            target_encoder_id,
        } if source_entity_id == "source"
            && target_entity_id == "target"
            && source_encoder_id == "source"
            && target_encoder_id == "target"
    ));
    fs::remove_dir_all(&journal).unwrap();

    let journal = voiceprint_journal();
    write_voiceprints_with_identity(
        &journal,
        "source",
        vec![row(2.0)],
        vec![metadata("1")],
        &source,
        false,
    );
    write_voiceprints_with_identity(
        &journal,
        "target",
        vec![row(3.0)],
        vec![metadata("2")],
        &source,
        false,
    );
    merge_voiceprints(&journal, "source", "target").unwrap();
    assert_eq!(read_rows(&journal, "target").envelope.encoder, Some(source));
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn commit_preflights_voiceprint_encoder_mismatch() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    let source = EncoderIdentity {
        id: "source".to_owned(),
        sha256: "1111111111111111111111111111111111111111111111111111111111111111".to_owned(),
        width: 256,
    };
    let target = EncoderIdentity {
        id: "target".to_owned(),
        sha256: "2222222222222222222222222222222222222222222222222222222222222222".to_owned(),
        width: 256,
    };
    write_voiceprints_with_identity(
        &journal,
        "source",
        vec![row(2.0)],
        vec![metadata("1")],
        &source,
        false,
    );
    write_voiceprints_with_identity(
        &journal,
        "target",
        vec![row(3.0)],
        vec![metadata("2")],
        &target,
        false,
    );

    let error = commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
        .unwrap_err();

    assert!(matches!(
        error,
        EntityMergeError::VoiceprintEncoderMismatch {
            source_entity_id,
            target_entity_id,
            source_encoder_id,
            target_encoder_id,
        } if source_entity_id == "source"
            && target_entity_id == "target"
            && source_encoder_id == "source"
            && target_encoder_id == "target"
    ));
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn voiceprint_merge_refuses_unknown_or_future_members_and_merges_negative_twin() {
    let journal = voiceprint_journal();
    write_voiceprints(&journal, "source", vec![row(2.0)], vec![metadata("1")]);
    seed_self_resolving_identity(&journal, "target");
    let source_path = journal.join("entities/source/voiceprints.npz");
    let unknown = rewrite_member(&fs::read(&source_path).unwrap(), "future.npy", Some(b"x"));
    fs::write(&source_path, unknown).unwrap();
    assert!(matches!(
        merge_voiceprints(&journal, "source", "target"),
        Err(EntityMergeError::Refused(message)) if message.contains("unrecognized member")
    ));
    fs::remove_dir_all(&journal).unwrap();

    let journal = voiceprint_journal();
    write_voiceprints(&journal, "source", vec![row(2.0)], vec![metadata("1")]);
    seed_self_resolving_identity(&journal, "target");
    let source_path = journal.join("entities/source/voiceprints.npz");
    let future = rewrite_member(
        &fs::read(&source_path).unwrap(),
        "envelope.npy",
        Some(&envelope_npy(&test_encoder(), 2)),
    );
    fs::write(&source_path, future).unwrap();
    assert!(matches!(
        merge_voiceprints(&journal, "source", "target"),
        Err(EntityMergeError::Refused(message)) if message.contains("version 2")
    ));
    fs::remove_dir_all(&journal).unwrap();

    let journal = voiceprint_journal();
    write_voiceprints(&journal, "source", vec![row(2.0)], vec![metadata("1")]);
    seed_self_resolving_identity(&journal, "target");
    assert_eq!(
        merge_voiceprints(&journal, "source", "target")
            .unwrap()
            .added,
        1
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn voiceprints_append_without_overlap() {
    let journal = voiceprint_journal();
    write_voiceprints(&journal, "source", vec![row(2.0)], vec![metadata("2")]);
    write_voiceprints(&journal, "target", vec![row(3.0)], vec![metadata("1")]);
    assert_eq!(
        merge_voiceprints(&journal, "source", "target")
            .unwrap()
            .target_total,
        2
    );
    assert_eq!(
        read_rows(&journal, "target").metadata,
        vec![metadata("1"), metadata("2")]
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn voiceprints_skip_shared_target_key() {
    let journal = voiceprint_journal();
    write_voiceprints(&journal, "source", vec![row(2.0)], vec![metadata("1")]);
    write_voiceprints(&journal, "target", vec![row(3.0)], vec![metadata("1")]);
    let stats = merge_voiceprints(&journal, "source", "target").unwrap();
    assert_eq!(
        (stats.added, stats.skipped_duplicate, stats.target_total),
        (0, 1, 1)
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn voiceprints_skip_internal_duplicate_key() {
    let journal = voiceprint_journal();
    seed_self_resolving_identity(&journal, "target");
    write_voiceprints(
        &journal,
        "source",
        vec![row(2.0), row(3.0)],
        vec![metadata("1"), metadata("1")],
    );
    let stats = merge_voiceprints(&journal, "source", "target").unwrap();
    assert_eq!((stats.added, stats.skipped_duplicate), (1, 1));
    fs::remove_dir_all(journal).unwrap();
}

/// One line's saved sample, plus what its row says beyond the line itself.
fn sample(extra: Value) -> String {
    let mut row =
        json!({"day":"20260808","segment_key":"120000_300","source":"audio","sentence_id":7});
    let extra = extra.as_object().unwrap().clone();
    row.as_object_mut().unwrap().extend(extra);
    row.to_string()
}

/// The samples a person has after a merge, and how many were duplicates. The
/// preview has to promise the same counts.
fn merged_samples(source: &[&str], target: &[&str]) -> (Vec<String>, usize) {
    let journal = voiceprint_journal();
    for (id, samples) in [("source", source), ("target", target)] {
        save_entity_identity(&journal, id, &json!({"id":id,"name":id}), None).unwrap();
        write_voiceprints(
            &journal,
            id,
            samples.iter().map(|_| row(2.0)).collect(),
            samples.iter().map(ToString::to_string).collect(),
        );
    }
    let preview =
        preview_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    let stats = merge_voiceprints(&journal, "source", "target").unwrap();
    assert_eq!(
        (preview.voiceprints_added, preview.voiceprints_target_total),
        (stats.added, stats.target_total)
    );
    let samples = read_rows(&journal, "target").metadata;
    fs::remove_dir_all(journal).unwrap();
    (samples, stats.skipped_duplicate)
}

#[test]
fn merging_keeps_the_same_line_from_two_devices() {
    let phone = json!({"stream":"phone","stream_layout":"named"});
    let laptop = json!({"stream":"laptop","stream_layout":"named"});
    for (source, target) in [
        (phone.clone(), laptop.clone()),
        (json!({"stream":"phone"}), laptop.clone()),
        (phone.clone(), json!({"stream":"laptop"})),
        (json!({"stream":"phone"}), json!({"stream":"laptop"})),
        // A row that never named a device is a direct recording's.
        (json!({}), laptop),
        (phone, json!({})),
        (
            json!({"stream":"_default","stream_layout":"direct"}),
            json!({"stream":"_default","stream_layout":"named"}),
        ),
    ] {
        let (source, target) = (sample(source), sample(target));
        assert_eq!(
            merged_samples(&[&source], &[&target]),
            (vec![target, source], 0)
        );
    }
}

#[test]
fn merging_reads_a_sample_the_same_with_and_without_its_layout() {
    for (source, target) in [
        (
            json!({"stream":"phone"}),
            json!({"stream":"phone","stream_layout":"named"}),
        ),
        (
            json!({}),
            json!({"stream":"_default","stream_layout":"direct"}),
        ),
        (
            json!({"stream":"phone","stream_layout":null}),
            json!({"stream":"phone"}),
        ),
        (
            json!({"stream":"phone","sentence_id":7.0}),
            json!({"stream":"phone"}),
        ),
    ] {
        let (source, target) = (sample(source), sample(target));
        assert_eq!(merged_samples(&[&source], &[&target]), (vec![target], 1));
    }
}

#[test]
fn merging_keeps_a_sample_whose_address_cannot_be_read() {
    let known = sample(json!({"stream":"phone","stream_layout":"named"}));
    for odd in [
        sample(json!({"stream":"phone","stream_layout":"stacked"})),
        sample(json!({"stream":"phone","stream_layout":2})),
        sample(json!({"stream":"phone","sentence_id":[7]})),
        json!("not a row").to_string(),
    ] {
        assert_eq!(
            merged_samples(&[&odd, &odd], &[&known]),
            (vec![known.clone(), odd.clone()], 1)
        );
        assert_eq!(
            merged_samples(&[&known, &odd], &[&odd]),
            (vec![odd, known.clone()], 1)
        );
    }
    // Two rows that can't be read are still two samples.
    let [phone, laptop] = ["phone", "laptop"]
        .map(|stream| sample(json!({"stream":stream,"stream_layout":"stacked"})));
    assert_eq!(
        merged_samples(&[&phone], &[&laptop]),
        (vec![laptop, phone], 0)
    );
}

#[test]
fn voiceprints_do_nothing_without_source_file() {
    let journal = voiceprint_journal();
    seed_self_resolving_identity(&journal, "source");
    write_voiceprints(&journal, "target", vec![row(3.0)], vec![metadata("1")]);
    assert_eq!(
        merge_voiceprints(&journal, "source", "target")
            .unwrap()
            .target_total,
        1
    );
    assert_eq!(read_rows(&journal, "target").metadata, vec![metadata("1")]);
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn voiceprints_skip_degenerate_rows_without_duplicate_count() {
    let journal = voiceprint_journal();
    write_voiceprints(&journal, "source", vec![row(0.0)], vec![metadata("1")]);
    seed_self_resolving_identity(&journal, "target");
    let stats = merge_voiceprints(&journal, "source", "target").unwrap();
    assert_eq!(
        (stats.added, stats.skipped_duplicate, stats.target_total),
        (0, 0, 0)
    );
    assert!(!journal.join("entities/target/voiceprints.npz").exists());
    fs::remove_dir_all(journal).unwrap();
}

fn seed_identity_at(journal: &Path, directory: &str, effective_id: &str) {
    let path = journal.join(format!("entities/{directory}/entity.json"));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, format!(r#"{{"id":"{effective_id}"}}"#)).unwrap();
}

#[cfg(all(test, feature = "full-tests"))]
fn short_lock_options(timeout: Duration) -> LockOptions {
    LockOptions {
        timeout,
        ..LockOptions::default()
    }
}

#[test]
fn merge_voiceprints_reads_remapped_source_archive() {
    let journal = voiceprint_journal();
    seed_identity_at(&journal, "dir-s", "source");
    write_voiceprints_at(
        &journal,
        "dir-s",
        vec![row(2.0)],
        vec![metadata("1")],
        &test_encoder(),
    );
    seed_self_resolving_identity(&journal, "target");
    assert_eq!(
        merge_voiceprints(&journal, "source", "target")
            .unwrap()
            .added,
        1
    );
    assert_eq!(read_rows(&journal, "target").metadata, vec![metadata("1")]);
    assert!(!journal.join("entities/source/voiceprints.npz").exists());
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merge_voiceprints_writes_remapped_target_archive() {
    let journal = voiceprint_journal();
    write_voiceprints(&journal, "source", vec![row(2.0)], vec![metadata("S")]);
    seed_identity_at(&journal, "dir-t", "target");
    write_voiceprints_at(
        &journal,
        "dir-t",
        vec![row(3.0)],
        vec![metadata("U")],
        &test_encoder(),
    );
    let resolved = journal.join("entities/dir-t/voiceprints.npz");
    let unresolved = journal.join("entities/target/voiceprints.npz");
    assert!(!unresolved.exists());
    let stats = merge_voiceprints(&journal, "source", "target").unwrap();
    assert_eq!(stats.added, 1);
    let archive = read_voiceprints_npz(&fs::read(&resolved).unwrap()).unwrap();
    assert_eq!(archive.metadata, vec![metadata("U"), metadata("S")]);
    assert!(archive.embeddings[..256].iter().all(|value| *value == 3.0));
    assert!(!unresolved.exists());
    fs::remove_dir_all(journal).unwrap();
}

#[cfg(all(test, feature = "full-tests"))]
#[test]
fn merge_voiceprints_times_out_on_resolved_target_lock() {
    let journal = voiceprint_journal();
    write_voiceprints(&journal, "source", vec![row(2.0)], vec![metadata("S")]);
    seed_identity_at(&journal, "dir-t", "target");
    write_voiceprints_at(
        &journal,
        "dir-t",
        vec![row(3.0)],
        vec![metadata("U")],
        &test_encoder(),
    );
    let resolved = journal.join("entities/dir-t/voiceprints.npz");
    let before = fs::read(&resolved).unwrap();
    let _lock = hold_lock(&resolved, short_lock_options(Duration::from_millis(100))).unwrap();
    let error = merge_voiceprints_with_encoder(
        &journal,
        "source",
        "target",
        &test_encoder(),
        short_lock_options(Duration::from_millis(200)),
    )
    .unwrap_err();
    assert!(matches!(
        error,
        EntityMergeError::Write(EntityWriteError::TrustLock(EntityTrustLockError::Lock(
            LockError::Timeout(_)
        )))
    ));
    assert_eq!(fs::read(&resolved).unwrap(), before);
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merge_voiceprints_ignores_unresolved_target_lock() {
    let journal = voiceprint_journal();
    write_voiceprints(&journal, "source", vec![row(2.0)], vec![metadata("S")]);
    seed_identity_at(&journal, "dir-t", "target");
    write_voiceprints_at(
        &journal,
        "dir-t",
        vec![row(3.0)],
        vec![metadata("U")],
        &test_encoder(),
    );
    let unresolved = journal.join("entities/target/voiceprints.npz");
    let _lock = hold_lock(&unresolved, LockOptions::default()).unwrap();
    assert_eq!(
        merge_voiceprints(&journal, "source", "target")
            .unwrap()
            .added,
        1
    );
    let archive =
        read_voiceprints_npz(&fs::read(journal.join("entities/dir-t/voiceprints.npz")).unwrap())
            .unwrap();
    assert_eq!(archive.metadata, vec![metadata("U"), metadata("S")]);
    assert!(!unresolved.exists());
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merge_voiceprints_requires_identity_map_entry() {
    let journal = voiceprint_journal();
    write_voiceprints_at(
        &journal,
        "source",
        vec![row(2.0)],
        vec![metadata("1")],
        &test_encoder(),
    );
    let error = merge_voiceprints(&journal, "source", "target").unwrap_err();
    assert!(matches!(
        error,
        EntityMergeError::Lifecycle(EntityLifecycleError::EntityNotFound { entity_id, .. })
            if entity_id == "source"
    ));
    assert!(!journal.join("entities/target/voiceprints.npz").exists());
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merge_voiceprints_takes_lock_before_skipping_write() {
    let journal = voiceprint_journal();
    write_voiceprints(&journal, "source", vec![row(2.0)], vec![metadata("1")]);
    write_voiceprints(&journal, "target", vec![row(3.0)], vec![metadata("1")]);
    let target_path = journal.join("entities/target/voiceprints.npz");
    let before = fs::read(&target_path).unwrap();
    let stats = merge_voiceprints(&journal, "source", "target").unwrap();
    assert_eq!(stats.added, 0);
    assert_eq!(fs::read(&target_path).unwrap(), before);
    assert!(
        journal
            .join("entities/target/voiceprints.npz.lock")
            .exists()
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn facets_move_relationship_and_observations() {
    let journal = voiceprint_journal();
    let dir = journal.join("facets/work/entities/source");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("entity.json"),
        br#"{"entity_id":"source","attached_at":"2026-01-01"}"#,
    )
    .unwrap();
    fs::write(
        dir.join("observations.jsonl"),
        b"{\"content\":\"note\",\"observed_at\":\"x\"}\n",
    )
    .unwrap();
    assert_eq!(
        merge_facets(&journal, "source", "target", None, None)
            .unwrap()
            .moved_count,
        1
    );
    // The link now lives in the folder named by the target's id; the source
    // folder is left for cleanup to remove.
    let relationship: serde_json::Value = serde_json::from_slice(
        &fs::read(journal.join("facets/work/entities/target/entity.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(relationship["entity_id"], "target");
    assert_eq!(relationship["attached_at"], "2026-01-01");
    assert!(
        fs::read_to_string(journal.join("facets/work/entities/target/observations.jsonl"))
            .unwrap()
            .contains("\"content\":\"note\"")
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn committed_merge_moves_and_folds_facet_links() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id": id, "name": id, "aka": [], "emails": []}),
            None,
        )
        .unwrap();
    }
    let moved = journal.join("facets/moved/entities/source");
    fs::create_dir_all(&moved).unwrap();
    fs::write(
        moved.join("entity.json"),
        br#"{"entity_id":"source","description":"moved"}"#,
    )
    .unwrap();

    let source_merged = journal.join("facets/merged/entities/source");
    let target_merged = journal.join("facets/merged/entities/target");
    fs::create_dir_all(&source_merged).unwrap();
    fs::create_dir_all(&target_merged).unwrap();
    fs::write(
        source_merged.join("entity.json"),
        br#"{"entity_id":"source","attached_at":"2026-01-01"}"#,
    )
    .unwrap();
    let target_before = json!({
        "entity_id": "target",
        "attached_at": "2026-02-01",
        "description": "target description"
    });
    fs::write(
        target_merged.join("entity.json"),
        serde_json::to_vec(&target_before).unwrap(),
    )
    .unwrap();

    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    let moved_link: serde_json::Value = serde_json::from_slice(
        &fs::read(journal.join("facets/moved/entities/target/entity.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(moved_link["entity_id"], "target");
    assert_eq!(moved_link["description"], "moved");
    assert!(!journal.join("facets/moved/entities/source").exists());
    assert!(!journal.join("facets/merged/entities/source").exists());
    let merged_link: serde_json::Value =
        serde_json::from_slice(&fs::read(target_merged.join("entity.json")).unwrap()).unwrap();
    assert_eq!(merged_link["description"], target_before["description"]);
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn committed_merge_carries_aliases_emails_and_fields_to_the_target() {
    let journal = voiceprint_journal();
    let source = json!({
        "id": "source",
        "name": "Source",
        "aka": ["New Alias", "Existing Alias"],
        "emails": ["new@example.test", "existing@example.test"],
        "title": "Engineer"
    });
    let target = json!({
        "id": "target",
        "name": "Target",
        "aka": ["Existing Alias"],
        "emails": ["existing@example.test"]
    });
    save_entity_identity(&journal, "source", &source, None).unwrap();
    save_entity_identity(&journal, "target", &target, None).unwrap();

    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    let merged = read_entity_identity(&journal, "target")
        .unwrap()
        .unwrap()
        .value()
        .clone();
    let aka = merged["aka"].as_array().unwrap();
    assert!(aka.contains(&json!("New Alias")));
    assert!(aka.contains(&json!("Existing Alias")));
    let emails = merged["emails"].as_array().unwrap();
    assert!(emails.contains(&json!("new@example.test")));
    assert!(emails.contains(&json!("existing@example.test")));
    assert_eq!(merged["title"], "Engineer");
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn email_dedup_keeps_first_seen_order() {
    assert_eq!(
        dedupe_emails(
            &["z@example.test".to_owned()],
            &["a@example.test".to_owned()]
        ),
        ["z@example.test", "a@example.test"]
    );
}

#[test]
fn alias_dedup_sorts_by_lowercase() {
    assert_eq!(
        dedupe_akas(&["Zulu".to_owned(), "alpha".to_owned()]),
        ["alpha", "Zulu"]
    );
}

#[test]
fn dedup_keeps_first_case_variant_and_does_not_normalize() {
    assert_eq!(
        dedupe_akas(&[
            "Jane".to_owned(),
            "jane".to_owned(),
            " Jane".to_owned(),
            "Straße".to_owned(),
            "STRASSE".to_owned(),
            "İ".to_owned(),
            "i".to_owned(),
            "ẞ".to_owned(),
            "ß".to_owned()
        ]),
        [" Jane", "i", "İ", "Jane", "STRASSE", "Straße", "ẞ"]
    );
}

#[test]
fn dedup_survives_strasse_case_variants() {
    assert_eq!(
        dedupe_akas(&["Straße".to_owned(), "STRASSE".to_owned()]),
        ["STRASSE", "Straße"]
    );
    assert_eq!(
        dedupe_emails(&["Straße".to_owned()], &["STRASSE".to_owned()]),
        ["Straße", "STRASSE"]
    );
}

#[test]
fn dedup_survives_dotted_i_variants() {
    assert_eq!(
        dedupe_akas(&["İstanbul".to_owned(), "istanbul".to_owned()]),
        ["istanbul", "İstanbul"]
    );
    assert_eq!(
        dedupe_emails(&["İstanbul".to_owned()], &["istanbul".to_owned()]),
        ["İstanbul", "istanbul"]
    );
}

#[test]
fn dedup_survives_nfc_nfd_variants() {
    assert_eq!(
        dedupe_akas(&["café".to_owned(), "cafe\u{301}".to_owned()]),
        ["cafe\u{301}", "café"]
    );
    assert_eq!(
        dedupe_emails(&["café".to_owned()], &["cafe\u{301}".to_owned()]),
        ["café", "cafe\u{301}"]
    );
}

#[test]
fn dedup_collapses_sharp_s_variants() {
    assert_eq!(dedupe_akas(&["ẞ".to_owned(), "ß".to_owned()]), ["ẞ"]);
    assert_eq!(dedupe_emails(&["ẞ".to_owned()], &["ß".to_owned()]), ["ẞ"]);
}

#[test]
fn dedup_does_not_collapse_whitespace_padded_variants() {
    assert_eq!(
        dedupe_akas(&[" Jane".to_owned(), "Jane".to_owned()]),
        [" Jane", "Jane"]
    );
    assert_eq!(
        dedupe_emails(&[" Jane".to_owned()], &["Jane".to_owned()]),
        [" Jane", "Jane"]
    );
}

#[test]
fn observation_dedup_prefers_target_entries() {
    assert_eq!(
        crate::archive_dedupe_observations(
            &[json!({"content":"one","observed_at":"x"})],
            &[json!({"content":"one","observed_at":"x"})]
        ),
        [json!({"content":"one","observed_at":"x"})]
    );
}

#[test]
fn commit_cleanup_removes_touched_source_facet_and_discovery_cache() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    let source = journal.join("facets/work/entities/source");
    let target = journal.join("facets/work/entities/target");
    fs::create_dir_all(&source).unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::write(source.join("entity.json"), br#"{"entity_id":"source"}"#).unwrap();
    fs::write(target.join("entity.json"), br#"{"entity_id":"target"}"#).unwrap();
    let discovery = journal.join("awareness/discovery_clusters.json");
    fs::create_dir_all(discovery.parent().unwrap()).unwrap();
    fs::write(&discovery, b"{}").unwrap();
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert!(!source.exists());
    assert!(!discovery.exists());
    fs::remove_dir_all(journal).unwrap();
}

fn commit_segment_merge(journal: &std::path::Path) {
    for id in ["source", "target"] {
        save_entity_identity(
            journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    commit_entity_merge(journal, "source", "target", EntityMergeOptions::default()).unwrap();
}

#[test]
fn commit_rewrites_segment_speaker_labels() {
    let journal = voiceprint_journal();
    let path = journal.join("chronicle/20260102/080000_300/talents/speaker_labels.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, br#"{"labels":[{"speaker":"source"},{"speaker":null,"candidate":"source","confidence":"medium"}]}"#).unwrap();
    commit_segment_merge(&journal);
    let value: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(value["labels"][0]["speaker"], "target");
    assert_eq!(
        value["labels"][1],
        json!({"speaker": null, "candidate": "target", "confidence": "medium"})
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn commit_rewrites_segment_speaker_corrections() {
    let journal = voiceprint_journal();
    let path = journal.join("chronicle/20260102/080000_300/talents/speaker_corrections.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        br#"{"corrections":[{"original_speaker":"source","corrected_speaker":"other"}]}"#,
    )
    .unwrap();
    commit_segment_merge(&journal);
    let value: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(value["corrections"][0]["original_speaker"], "target");
    fs::remove_dir_all(journal).unwrap();
}

fn owner_line_labels(speaker: &str) -> String {
    format!(
        r#"{{"version":1,"entries":[{{"source":"audio","sentence_id":1,"start":"00:00:01","text_sha256":"{}","speaker":"{speaker}","set_at":"2026-10-31T12:00:00Z"}}]}}"#,
        "a".repeat(64)
    )
}

#[test]
fn commit_rewrites_owner_line_labels_and_rollback_restores_them() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(&journal, id, &json!({"id":id,"name":id}), None).unwrap();
    }
    // The labels file names someone else, so only the owner's answer names the id.
    let talents = journal.join("chronicle/20260102/080000_300/talents");
    fs::create_dir_all(&talents).unwrap();
    fs::write(
        talents.join("speaker_labels.json"),
        br#"{"labels":[{"speaker":"other"}]}"#,
    )
    .unwrap();
    let path = talents.join("owner_line_labels.json");
    fs::write(&path, owner_line_labels("source")).unwrap();
    let before = fs::read(&path).unwrap();
    assert!(
        commit_entity_merge_with_injector(
            &journal,
            "source",
            "target",
            EntityMergeOptions::default(),
            Some(&|phase, artifact_index| phase == "segments" && artifact_index == 0)
        )
        .is_err()
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(value["entries"][0]["speaker"], "target");
    assert_eq!(value["entries"][0]["set_at"], "2026-10-31T12:00:00Z");
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn commit_rewrites_corrections_even_when_the_labels_name_someone_else() {
    let journal = voiceprint_journal();
    let talents = journal.join("chronicle/20260102/080000_300/talents");
    fs::create_dir_all(&talents).unwrap();
    fs::write(
        talents.join("speaker_labels.json"),
        br#"{"labels":[{"speaker":"other"}]}"#,
    )
    .unwrap();
    let path = talents.join("speaker_corrections.json");
    fs::write(
        &path,
        br#"{"corrections":[{"original_speaker":"source","corrected_speaker":"other"}]}"#,
    )
    .unwrap();
    commit_segment_merge(&journal);
    let value: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(value["corrections"][0]["original_speaker"], "target");
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn a_damaged_owner_line_labels_file_naming_the_id_refuses_the_merge() {
    for damaged in [
        r#"{"version":1,"entries":[{"speaker":"source"}"#.to_owned(),
        r#"{"version":1,"entries":{"speaker":"source"}}"#.to_owned(),
    ] {
        let journal = voiceprint_journal();
        for id in ["source", "target"] {
            save_entity_identity(&journal, id, &json!({"id":id,"name":id}), None).unwrap();
        }
        let path = journal.join("chronicle/20260102/080000_300/talents/owner_line_labels.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, &damaged).unwrap();
        assert!(matches!(
            commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()),
            Err(EntityMergeError::Failed { .. } | EntityMergeError::Refused(_))
        ));
        assert_eq!(fs::read(&path).unwrap(), damaged.as_bytes());
        assert!(journal.join("entities/source/entity.json").is_file());
        fs::remove_dir_all(journal).unwrap();
    }
}

#[test]
fn a_merged_activity_names_the_survivor_by_name_and_once() {
    let journal = voiceprint_journal();
    save_entity_identity(
        &journal,
        "dvd",
        &json!({"id":"dvd","name":"dvd","aka":["Dave V"],"emails":[]}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &journal,
        "david_van_duzer",
        &json!({"id":"david_van_duzer","name":"David Van Duzer","aka":[],"emails":[]}),
        None,
    )
    .unwrap();
    let named = journal.join("facets/work/activities/20260102.jsonl");
    let untouched = journal.join("facets/work/activities/20260103.jsonl");
    fs::create_dir_all(named.parent().unwrap()).unwrap();
    fs::write(
        &named,
        concat!(
            "{\"id\":\"a\",\"active_entities\":[\"dvd\"]}\n",
            "{\"id\":\"b\",\"active_entities\":[\"David Van Duzer\",\"DVD\",\"Ann\"]}\n",
            "{\"id\":\"c\",\"active_entities\":[\"Dvd\",\"Ann\"]}\n",
        ),
    )
    .unwrap();
    // An aka is not matched: another entity can go by the same word.
    let ann = b"{\"id\":\"d\",\"active_entities\":[\"Dave V\",\"Ann\",\"ann\"]}\n";
    fs::write(&untouched, ann).unwrap();
    let report = commit_entity_merge(
        &journal,
        "dvd",
        "david_van_duzer",
        EntityMergeOptions::default(),
    )
    .unwrap();
    let rows = fs::read_to_string(&named)
        .unwrap()
        .lines()
        .map(|line| {
            serde_json::from_str::<serde_json::Value>(line).unwrap()["active_entities"].clone()
        })
        .collect::<Vec<_>>();
    assert_eq!(
        rows,
        vec![
            json!(["David Van Duzer"]),
            json!(["David Van Duzer", "Ann"]),
            json!(["David Van Duzer", "Ann"]),
        ]
    );
    assert_eq!(fs::read(&untouched).unwrap(), ann);
    assert_eq!(report.counts["activities"]["records_rewritten"], 3);
    assert_eq!(report.counts["activities"]["files_rewritten"], 1);
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn commit_rewrites_activity_entity_references() {
    let journal = voiceprint_journal();
    let path = journal.join("facets/work/activities/20260102.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        b"{\"id\":\"activity\",\"active_entities\":[\"source\"],\"relations\":[{\"from_entity_id\":\"source\",\"to_entity_id\":\"someone-else\"}],\"commitments\":[{\"owner_entity_id\":\"source\"}],\"closures\":[{\"owner_entity_id\":\"source\"}],\"decisions\":[{\"owner_entity_id\":\"source\"}],\"edits\":[{\"actor\":\"owner:ledger_close\",\"at\":\"2026-01-01T00:00:00Z\"}]}\n",
    )
    .unwrap();
    commit_segment_merge(&journal);
    let row: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(row["active_entities"][0], "target");
    assert_eq!(row["relations"][0]["from_entity_id"], "target");
    assert_eq!(row["relations"][0]["to_entity_id"], "someone-else");
    assert_eq!(row["commitments"][0]["owner_entity_id"], "source");
    assert_eq!(row["closures"][0]["owner_entity_id"], "source");
    assert_eq!(row["decisions"][0]["owner_entity_id"], "source");
    assert_eq!(row["edits"][0]["actor"], "owner:ledger_close");
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn commit_remaps_other_entity_observation_relation() {
    let journal = voiceprint_journal();
    let path = journal.join("facets/work/entities/other/observations.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, b"{\"relation\":{\"target_entity_id\":\"source\"}}\n").unwrap();
    commit_segment_merge(&journal);
    let row: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(row["relation"]["target_entity_id"], "target");
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn commit_writes_one_merge_event_and_keeps_no_private_copy() {
    let journal = voiceprint_journal();
    commit_segment_merge(&journal);
    let merge_id = fs::read_to_string(journal.join("logs/entity-merges.jsonl"))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .next_back()
        .unwrap()["merge_id"]
        .as_str()
        .unwrap()
        .to_owned();
    let merges = read_visible_history(&journal, "target")
        .unwrap()
        .into_iter()
        .filter(|event| event.value()["kind"] == "merge")
        .collect::<Vec<_>>();
    assert_eq!(merges.len(), 1);
    assert_eq!(
        merges[0].value()["operation"]["merge_id"],
        merge_id.as_str()
    );
    assert!(!journal.join("entities/target/history/private").exists());
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn commit_records_audit_counts() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    write_voiceprints(&journal, "source", vec![row(2.0)], vec![metadata("count")]);
    let facet = journal.join("facets/work/entities/source");
    fs::create_dir_all(&facet).unwrap();
    fs::write(facet.join("entity.json"), br#"{"entity_id":"source"}"#).unwrap();
    fs::write(
        facet.join("observations.jsonl"),
        b"{\"content\":\"source observation\",\"observed_at\":\"2026-01-01\"}\n",
    )
    .unwrap();
    let target_facet = journal.join("facets/work/entities/target");
    fs::create_dir_all(&target_facet).unwrap();
    fs::write(
        target_facet.join("entity.json"),
        br#"{"entity_id":"target"}"#,
    )
    .unwrap();
    fs::write(
        target_facet.join("observations.jsonl"),
        b"{\"content\":\"target observation\",\"observed_at\":\"2026-01-01\"}\n",
    )
    .unwrap();
    let activity = journal.join("facets/work/activities/20260102.jsonl");
    fs::create_dir_all(activity.parent().unwrap()).unwrap();
    fs::write(&activity, b"{\"active_entities\":[\"source\"]}\n").unwrap();
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    let audit: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(journal.join("logs/entity-merges.jsonl")).unwrap(),
    )
    .unwrap();
    assert!(audit["ts"].as_u64().is_some());
    assert_eq!(audit["source_display_name"], "source");
    assert_eq!(audit["target_display_name"], "target");
    assert_eq!(audit["principal_transferred"], false);
    assert_eq!(audit["caller"], serde_json::Value::Null);
    assert!(audit.get("kind").is_none());
    assert!(audit["counts"]["facets"]["merged"].as_u64().unwrap() > 0);
    assert_eq!(audit["counts"]["facets"]["observations_appended"], 1);
    assert!(audit["counts"]["voiceprints"]["added"].as_u64().unwrap() > 0);
    assert!(
        audit["counts"]["activities"]["records_rewritten"]
            .as_u64()
            .unwrap()
            > 0
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn facets_phase_injection_rolls_back_and_retry_succeeds() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    let sources = [
        journal.join("facets/work/entities/source"),
        journal.join("facets/personal/entities/source"),
    ];
    for source in &sources {
        fs::create_dir_all(source).unwrap();
        fs::write(source.join("entity.json"), br#"{"entity_id":"source"}"#).unwrap();
    }
    let result = commit_entity_merge_with_injector(
        &journal,
        "source",
        "target",
        EntityMergeOptions::default(),
        Some(&|phase: &str, artifact_index| phase == "facets" && artifact_index == 0),
    );
    assert!(result.is_err());
    assert!(sources.iter().all(|source| source.exists()));
    assert!(journal.join("entities/source").exists());
    assert!(!journal.join("facets/work/entities/target").exists());
    assert!(!journal.join("facets/personal/entities/target").exists());
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert!(sources.iter().all(|source| !source.exists()));
    for facet in ["work", "personal"] {
        let link: serde_json::Value = serde_json::from_slice(
            &fs::read(journal.join(format!("facets/{facet}/entities/target/entity.json"))).unwrap(),
        )
        .unwrap();
        assert_eq!(link["entity_id"], "target");
    }
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn voiceprints_phase_injection_rolls_back_and_retry_succeeds() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    write_voiceprints(&journal, "source", vec![row(2.0)], vec![metadata("inject")]);
    assert!(
        commit_entity_merge_with_injector(
            &journal,
            "source",
            "target",
            EntityMergeOptions::default(),
            Some(&|phase, artifact_index| phase == "voiceprints" && artifact_index == 0)
        )
        .is_err()
    );
    assert!(!journal.join("entities/target/voiceprints.npz").exists());
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert_eq!(
        read_rows(&journal, "target").metadata,
        vec![metadata("inject")]
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn segments_phase_injection_rolls_back_and_retry_succeeds() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    let paths = [
        journal.join("chronicle/20260102/080000_300/talents/speaker_labels.json"),
        journal.join("chronicle/20260102/090000_300/talents/speaker_labels.json"),
    ];
    for path in &paths {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, br#"{"labels":[{"speaker":"source"}]}"#).unwrap();
    }
    assert!(
        commit_entity_merge_with_injector(
            &journal,
            "source",
            "target",
            EntityMergeOptions::default(),
            Some(&|phase, artifact_index| phase == "segments" && artifact_index == 0)
        )
        .is_err()
    );
    for path in &paths {
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&fs::read(path).unwrap()).unwrap()["labels"]
                [0]["speaker"],
            "source"
        );
    }
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    for path in &paths {
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&fs::read(path).unwrap()).unwrap()["labels"]
                [0]["speaker"],
            "target"
        );
    }
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn activities_phase_injection_rolls_back_and_retry_succeeds() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    let paths = [
        journal.join("facets/work/activities/20260102.jsonl"),
        journal.join("facets/work/activities/20260103.jsonl"),
    ];
    for path in &paths {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"{\"active_entities\":[\"source\"]}\n").unwrap();
    }
    assert!(
        commit_entity_merge_with_injector(
            &journal,
            "source",
            "target",
            EntityMergeOptions::default(),
            Some(&|phase, artifact_index| phase == "activities" && artifact_index == 0)
        )
        .is_err()
    );
    for path in &paths {
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&fs::read_to_string(path).unwrap()).unwrap()
                ["active_entities"][0],
            "source"
        );
    }
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    for path in &paths {
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&fs::read_to_string(path).unwrap()).unwrap()
                ["active_entities"][0],
            "target"
        );
    }
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn observation_relations_phase_injection_rolls_back_and_retry_succeeds() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    let paths = [
        journal.join("facets/work/entities/other-one/observations.jsonl"),
        journal.join("facets/work/entities/other-two/observations.jsonl"),
    ];
    for path in &paths {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"{\"relation\":{\"target_entity_id\":\"source\"}}\n").unwrap();
    }
    assert!(
        commit_entity_merge_with_injector(
            &journal,
            "source",
            "target",
            EntityMergeOptions::default(),
            Some(
                &|phase, artifact_index| phase == "observation relation remap"
                    && artifact_index == 0
            )
        )
        .is_err()
    );
    for path in &paths {
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&fs::read_to_string(path).unwrap()).unwrap()
                ["relation"]["target_entity_id"],
            "source"
        );
    }
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    for path in &paths {
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&fs::read_to_string(path).unwrap()).unwrap()
                ["relation"]["target_entity_id"],
            "target"
        );
    }
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn cleanup_phase_injection_rolls_back_and_retry_succeeds() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    let source = journal.join("facets/work/entities/source");
    let target = journal.join("facets/work/entities/target");
    fs::create_dir_all(&source).unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::write(source.join("entity.json"), br#"{"entity_id":"source"}"#).unwrap();
    fs::write(target.join("entity.json"), br#"{"entity_id":"target"}"#).unwrap();
    let discovery = journal.join("awareness/discovery_clusters.json");
    fs::create_dir_all(discovery.parent().unwrap()).unwrap();
    fs::write(&discovery, b"{}").unwrap();
    assert!(
        commit_entity_merge_with_injector(
            &journal,
            "source",
            "target",
            EntityMergeOptions::default(),
            Some(&|phase, artifact_index| phase == "cleanup" && artifact_index == 0)
        )
        .is_err()
    );
    assert!(source.exists());
    assert!(discovery.exists());
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert!(!source.exists());
    assert!(!discovery.exists());
    fs::remove_dir_all(journal).unwrap();
}

/// A copy that a merge before this build kept for undo.
fn seed_old_merge_copies(journal: &Path, id: &str) -> Vec<u8> {
    let private = journal.join(format!("entities/{id}/history/private"));
    fs::create_dir_all(&private).unwrap();
    let copy =
        br#"{"schema_version":1,"merge_id":"em_old","source_id":"earlier","target_id":"source"}"#
            .to_vec();
    fs::write(private.join("em_old.json"), &copy).unwrap();
    copy
}

#[test]
fn merging_away_an_entity_that_holds_old_merge_copies_carries_none_to_the_target() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    let copy = seed_old_merge_copies(&journal, "source");

    // A failure after cleanup puts the source back with its copies.
    assert!(
        commit_entity_merge_with_injector(
            &journal,
            "source",
            "target",
            EntityMergeOptions::default(),
            Some(&|phase, artifact_index| phase == "cleanup" && artifact_index == 0)
        )
        .is_err()
    );
    assert_eq!(
        fs::read(journal.join("entities/source/history/private/em_old.json")).unwrap(),
        copy
    );

    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert!(!journal.join("entities/source").exists());
    assert!(!journal.join("entities/target/history/private").exists());
    let events = read_visible_history(&journal, "target").unwrap();
    assert!(events.iter().all(|event| {
        event.value()["operation"]
            .get("rebased_from_entity_id")
            .is_none()
    }));
    assert_eq!(
        events
            .iter()
            .filter(|event| event.value()["kind"] == "merge")
            .count(),
        1
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merging_into_an_entity_that_holds_old_merge_copies_leaves_them() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    let copy = seed_old_merge_copies(&journal, "target");
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    let private = journal.join("entities/target/history/private");
    assert_eq!(fs::read(private.join("em_old.json")).unwrap(), copy);
    assert_eq!(fs::read_dir(&private).unwrap().count(), 1);
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn history_phase_injection_rolls_back_and_retry_succeeds() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    let before = read_visible_history(&journal, "target").unwrap();
    assert!(
        commit_entity_merge_with_injector(
            &journal,
            "source",
            "target",
            EntityMergeOptions::default(),
            Some(&|phase, artifact_index| phase == "history" && artifact_index == 0)
        )
        .is_err()
    );
    let after = read_visible_history(&journal, "target").unwrap();
    assert_eq!(after.len(), before.len());
    assert!(after.iter().all(|event| event.value()["kind"] != "merge"));
    assert!(journal.join("entities/source").exists());
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert!(
        read_visible_history(&journal, "target")
            .unwrap()
            .iter()
            .any(|event| event.value()["kind"] == "merge")
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn a_crash_after_commit_keeps_the_merge_and_recovery_removes_the_discovery_cache() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    let obs_dir = journal.join("facets/work/entities/source");
    fs::create_dir_all(&obs_dir).unwrap();
    fs::write(obs_dir.join("entity.json"), br#"{"entity_id":"source"}"#).unwrap();
    fs::write(
        obs_dir.join("observations.jsonl"),
        json!({"id":1,"content":"worked with other","ts":100,"relation":{"kind":"works-at","target_entity_id":"other"},"created_at":100,"updated_at":100,"source":"manual"}).to_string() + "\n",
    )
    .unwrap();
    let target_facet = journal.join("facets/work/entities/target");
    fs::create_dir_all(&target_facet).unwrap();
    fs::write(
        target_facet.join("entity.json"),
        br#"{"entity_id":"target"}"#,
    )
    .unwrap();
    let discovery = journal.join("awareness/discovery_clusters.json");
    fs::create_dir_all(discovery.parent().unwrap()).unwrap();
    fs::write(&discovery, b"{}").unwrap();
    assert!(
        commit_entity_merge_with_injector(
            &journal,
            "source",
            "target",
            EntityMergeOptions::default(),
            Some(&|phase, artifact_index| phase == "discovery cache" && artifact_index == 0)
        )
        .is_err()
    );
    assert!(!journal.join("entities/source").exists());
    assert!(
        journal
            .join("health/entity-merge-recovery/state.json")
            .exists()
    );
    assert!(discovery.exists());
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert!(!journal.join("health/entity-merge-recovery").exists());
    assert!(!discovery.exists());
    // Connections recorded under the merged id read as the survivor's.
    let resolved = crate::read_identity_map(&journal).unwrap().resolved;
    assert_eq!(
        crate::entity_edge_aliases(&journal, |id| resolved.get(id).map(String::as_str)),
        vec![crate::EntityEdgeAlias {
            raw: "source".to_owned(),
            canonical: "target".to_owned(),
            name: Some("target".to_owned()),
        }]
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn audit_phase_injection_rolls_back_and_retry_succeeds() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    let error = commit_entity_merge_with_injector(
        &journal,
        "source",
        "target",
        EntityMergeOptions::default(),
        Some(&|phase, artifact_index| phase == "audit" && artifact_index == 0),
    )
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        "entity merge failed during audit: injected failure after audit artifact 0"
    );
    let merge_id = match error {
        crate::EntityMergeError::Failed { report, .. } => report.merge_id,
        _ => panic!("expected injected merge failure"),
    };
    let audit = journal.join("logs/entity-merges.jsonl");
    assert!(
        !audit.exists()
            || !fs::read_to_string(&audit)
                .unwrap()
                .lines()
                .any(
                    |line| serde_json::from_str::<serde_json::Value>(line).unwrap()["merge_id"]
                        == merge_id
                )
    );
    assert!(journal.join("entities/source").exists());
    let report =
        commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert!(fs::read_to_string(audit).unwrap().lines().any(|line| {
        serde_json::from_str::<serde_json::Value>(line).unwrap()["merge_id"] == report.merge_id
    }));
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merge_refuses_blocked_source() {
    let journal = voiceprint_journal();
    save_entity_identity(
        &journal,
        "source",
        &json!({"id":"source","name":"source","aka":[],"emails":[],"blocked":true}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &journal,
        "target",
        &json!({"id":"target","name":"target","aka":[],"emails":[]}),
        None,
    )
    .unwrap();
    assert_eq!(
        commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
            .unwrap_err()
            .to_string(),
        "can't merge something that's hidden. unhide it first."
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merge_refuses_blocked_target() {
    let journal = voiceprint_journal();
    save_entity_identity(
        &journal,
        "source",
        &json!({"id":"source","name":"source","aka":[],"emails":[]}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &journal,
        "target",
        &json!({"id":"target","name":"target","aka":[],"emails":[],"blocked":true}),
        None,
    )
    .unwrap();
    assert_eq!(
        commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
            .unwrap_err()
            .to_string(),
        "can't merge into something that's hidden. unhide it first."
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merge_refuses_same_entity() {
    let journal = voiceprint_journal();
    save_entity_identity(
        &journal,
        "source",
        &json!({"id":"source","name":"source","aka":[],"emails":[]}),
        None,
    )
    .unwrap();
    assert_eq!(
        commit_entity_merge(&journal, "source", "source", EntityMergeOptions::default())
            .unwrap_err()
            .to_string(),
        "Source and target must be different entities."
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merge_refuses_two_principal_entities() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"type":"Person","aka":[],"emails":[],"is_principal":true}),
            None,
        )
        .unwrap();
    }
    assert_eq!(
        commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
            .unwrap_err()
            .to_string(),
        "can't merge these: both are marked as you."
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn committed_merge_arms_the_restore_guard() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    let events = read_visible_history(&journal, "target").unwrap();
    let merge = events
        .iter()
        .find(|event| event.value()["kind"] == "merge")
        .unwrap();
    assert_eq!(
        guard_restore_does_not_cross_merge(merge, &events)
            .unwrap_err()
            .to_string(),
        "that version is a merge, and a merge can't be restored or undone"
    );
    let earlier = events
        .iter()
        .find(|event| event.value()["kind"] != "merge")
        .unwrap();
    assert_eq!(
        guard_restore_does_not_cross_merge(earlier, &events)
            .unwrap_err()
            .to_string(),
        "that version is from before a merge, and a merge can't be undone"
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merge_transfers_principal_from_source_to_target() {
    let journal = voiceprint_journal();
    save_entity_identity(
        &journal,
        "source",
        &json!({"id":"source","name":"source","type":"Person","aka":[],"emails":[],"is_principal":true}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &journal,
        "target",
        &json!({"id":"target","name":"target","type":"Person","aka":[],"emails":[]}),
        None,
    )
    .unwrap();
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert_eq!(
        read_entity_identity(&journal, "target")
            .unwrap()
            .unwrap()
            .value()["is_principal"],
        true
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merge_refuses_to_move_a_persons_speaker_evidence_onto_a_non_person() {
    let journal = voiceprint_journal();
    save_entity_identity(
        &journal,
        "source",
        &json!({"id":"source","name":"Alex","type":"Person","aka":[],"emails":[]}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &journal,
        "target",
        &json!({"id":"target","name":"Terminal","type":"Tool","aka":[],"emails":[]}),
        None,
    )
    .unwrap();
    let labels = journal.join("chronicle/20260102/080000_300/talents/speaker_labels.json");
    fs::create_dir_all(labels.parent().unwrap()).unwrap();
    let label_bytes =
        json!({"labels":[{"sentence_id":1,"speaker":"source","confidence":"high"}]}).to_string();
    fs::write(&labels, &label_bytes).unwrap();

    assert_eq!(
        commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
            .unwrap_err()
            .to_string(),
        "can't merge a person into something that isn't a person."
    );
    assert_eq!(fs::read_to_string(&labels).unwrap(), label_bytes);
    assert!(read_entity_identity(&journal, "source").unwrap().is_some());
    assert!(!journal.join("entities/target/voiceprints.npz").exists());
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merge_refuses_to_move_the_principal_onto_a_non_person() {
    let journal = voiceprint_journal();
    save_entity_identity(
        &journal,
        "source",
        &json!({"id":"source","name":"source","type":"Person","aka":[],"emails":[],"is_principal":true}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &journal,
        "target",
        &json!({"id":"target","name":"target","type":"Project","aka":[],"emails":[]}),
        None,
    )
    .unwrap();
    assert_eq!(
        commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
            .unwrap_err()
            .to_string(),
        "can't merge you into something that isn't a person."
    );
    assert_eq!(
        read_entity_identity(&journal, "source")
            .unwrap()
            .unwrap()
            .value()["is_principal"],
        true
    );
    fs::remove_dir_all(journal).unwrap();
}

/// An entity with no saved type is a person. A person only goes into a person,
/// a place never into one, and whoever is left is saved as `Person`, which a
/// voice needs. The owner's own entity goes only into one already saved so.
#[test]
fn a_merge_goes_by_what_the_two_are() {
    let blank = "";
    for (you, from, into, left) in [
        (false, "Place", "Person", None),
        (false, "Place", blank, None),
        (false, "Person", "Place", None),
        (false, blank, "Place", None),
        (false, blank, "Company", None),
        (false, blank, "Tool", None),
        (true, "Person", blank, None),
        (true, "Person", "person", None),
        (true, "Person", "Person", Some("Person")),
        (false, "Person", blank, Some("Person")),
        (false, blank, blank, Some("Person")),
        (false, blank, "Person", Some("Person")),
        (false, "Person", "person", Some("Person")),
        (false, "Company", "Person", Some("Person")),
        (false, "Company", blank, Some("Company")),
        (false, "Organization", "Company", Some("Company")),
        (false, "Tool", "Place", Some("Place")),
    ] {
        let case = format!("{from:?} into {into:?}, you: {you}");
        let journal = voiceprint_journal();
        for (id, kind) in [("source", from), ("target", into)] {
            let mut identity = json!({"id": id, "name": id, "aka": [], "emails": []});
            if !kind.is_empty() {
                identity["type"] = json!(kind);
            }
            if you && id == "source" {
                identity["is_principal"] = json!(true);
            }
            save_entity_identity(&journal, id, &identity, None).unwrap();
        }
        let options = EntityMergeOptions::default();
        let previewed = preview_entity_merge(&journal, "source", "target", options);
        assert_eq!(previewed.is_ok(), left.is_some(), "{case}");
        let merged = commit_entity_merge(&journal, "source", "target", options);
        assert_eq!(merged.is_ok(), left.is_some(), "{case}");
        let target = read_entity_identity(&journal, "target").unwrap().unwrap();
        if let Some(left) = left {
            assert_eq!(target.value()["type"], left, "{case}");
        }
        fs::remove_dir_all(journal).unwrap();
    }
}

#[test]
fn merge_fills_missing_target_scalars_from_source() {
    let journal = voiceprint_journal();
    save_entity_identity(
        &journal,
        "source",
        &json!({"id":"source","name":"source","aka":[],"emails":[],"title":"Engineer"}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &journal,
        "target",
        &json!({"id":"target","name":"target","aka":[],"emails":[]}),
        None,
    )
    .unwrap();
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert_eq!(
        read_entity_identity(&journal, "target")
            .unwrap()
            .unwrap()
            .value()["title"],
        "Engineer"
    );
    fs::remove_dir_all(journal).unwrap();

    let journal = voiceprint_journal();
    save_entity_identity(
        &journal,
        "source",
        &json!({"id":"source","name":"source","aka":[],"emails":[],"title":"Engineer"}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &journal,
        "target",
        &json!({"id":"target","name":"target","aka":[],"emails":[],"title":"Director"}),
        None,
    )
    .unwrap();
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert_eq!(
        read_entity_identity(&journal, "target")
            .unwrap()
            .unwrap()
            .value()["title"],
        "Director"
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merge_never_overwrites_target_name() {
    let journal = voiceprint_journal();
    save_entity_identity(
        &journal,
        "source",
        &json!({"id":"source","name":"Source Name","aka":[],"emails":[]}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &journal,
        "target",
        &json!({"id":"target","name":"Target Name","aka":[],"emails":[]}),
        None,
    )
    .unwrap();
    commit_entity_merge(
        &journal,
        "source",
        "target",
        EntityMergeOptions {
            keep_source_as_aka: true,
        },
    )
    .unwrap();
    let target = read_entity_identity(&journal, "target").unwrap().unwrap();
    assert_eq!(target.value()["name"], "Target Name");
    assert!(
        target.value()["aka"]
            .as_array()
            .unwrap()
            .contains(&json!("Source Name"))
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merge_refuses_when_third_entity_names_source_in_aka() {
    let journal = voiceprint_journal();
    save_entity_identity(
        &journal,
        "source",
        &json!({"id":"source","name":"Source Name","aka":[],"emails":[]}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &journal,
        "target",
        &json!({"id":"target","name":"Target Name","aka":[],"emails":[]}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &journal,
        "third",
        &json!({"id":"third","name":"Third","aka":["source"],"emails":[]}),
        None,
    )
    .unwrap();
    assert_eq!(
        commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
            .unwrap_err()
            .to_string(),
        "Cannot merge 'source': referenced in aka lists of entity ids: third"
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn preview_does_not_take_trust_lock_or_touch_index() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    let index = journal.join("indexer/journal.sqlite");
    assert!(!index.exists());
    preview_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert!(!index.exists());
    drop(hold_entity_trust_lock(&journal).unwrap());
    fs::remove_dir_all(journal).unwrap();
}

fn write_divergent_identity(journal: &Path, entity_dir: &str, entity_id: &str) {
    save_entity_identity(
        journal,
        entity_dir,
        &json!({"id": entity_id, "name": entity_id, "aka": [], "emails": []}),
        None,
    )
    .unwrap();
}

fn write_facet_link(
    journal: &Path,
    facet: &str,
    relationship_dir: &str,
    entity_id: &str,
    body: &str,
) {
    let dir = journal.join(format!("facets/{facet}/entities/{relationship_dir}"));
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("entity.json"),
        format!(r#"{{"entity_id":"{entity_id}"}}"#),
    )
    .unwrap();
    fs::write(dir.join("observations.jsonl"), body).unwrap();
}

#[test]
fn merge_facets_follows_relationship_directories() {
    let journal = voiceprint_journal();
    write_divergent_identity(&journal, "src-dir", "src-id");
    write_divergent_identity(&journal, "tgt-dir", "tgt-id");
    write_facet_link(
        &journal,
        "work",
        "src-rel",
        "src-id",
        "{\"content\":\"source\"}\n",
    );
    write_facet_link(
        &journal,
        "work",
        "tgt-rel",
        "tgt-id",
        "{\"content\":\"target\"}\n",
    );
    write_divergent_identity(&journal, "c-dir", "c-id");
    write_facet_link(
        &journal,
        "work",
        "src-id",
        "c-id",
        "{\"content\":\"collision\"}\n",
    );

    let stats = merge_facets(&journal, "src-id", "tgt-id", None, None).unwrap();
    assert_eq!(stats.merged_count, 1);
    assert_eq!(
        stats.removed_source_dirs,
        vec!["facets/work/entities/src-rel".to_owned()]
    );
    // The target's legacy folder is renamed to its id and the source folds in;
    // the folder named `src-id`, which links another entity, is untouched.
    let merged =
        fs::read_to_string(journal.join("facets/work/entities/tgt-id/observations.jsonl")).unwrap();
    assert!(merged.contains("source"));
    assert!(merged.contains("target"));
    assert!(!journal.join("facets/work/entities/tgt-rel").exists());
    assert_eq!(
        fs::read_to_string(journal.join("facets/work/entities/src-id/observations.jsonl")).unwrap(),
        "{\"content\":\"collision\"}\n"
    );
    fs::remove_dir_all(journal).unwrap();
}

fn remapped_commit_journal() -> PathBuf {
    let journal = voiceprint_journal();
    seed_identity_at(&journal, "dir-s", "source");
    seed_identity_at(&journal, "dir-t", "target");
    write_voiceprints_at(
        &journal,
        "dir-s",
        vec![row(2.0)],
        vec![metadata("S")],
        &test_encoder(),
    );
    write_voiceprints_at(
        &journal,
        "dir-t",
        vec![row(3.0)],
        vec![metadata("U")],
        &test_encoder(),
    );
    journal
}

#[test]
fn commit_entity_merge_reads_remapped_source_archive() {
    let journal = remapped_commit_journal();
    let report =
        commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert_eq!(report.source_id, "source");
    assert_eq!(report.target_id, "target");
    let archive =
        read_voiceprints_npz(&fs::read(journal.join("entities/dir-t/voiceprints.npz")).unwrap())
            .unwrap();
    assert_eq!(archive.metadata, vec![metadata("U"), metadata("S")]);
    assert!(!journal.join("entities/source/voiceprints.npz").exists());
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn commit_entity_merge_writes_remapped_target_archive() {
    let journal = remapped_commit_journal();
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert!(journal.join("entities/dir-t/voiceprints.npz").is_file());
    assert!(!journal.join("entities/target/voiceprints.npz").exists());
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn commit_entity_merge_cleans_up_the_resolved_source_directory() {
    let journal = remapped_commit_journal();
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert!(!journal.join("entities/dir-s").exists());
    assert!(!journal.join("entities/source").exists());
    assert!(journal.join("entities/dir-t/entity.json").is_file());
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn remapped_voiceprints_phase_injection_rolls_back_resolved_directories() {
    let journal = remapped_commit_journal();
    let source_before = fs::read(journal.join("entities/dir-s/voiceprints.npz")).unwrap();
    let target_before = fs::read(journal.join("entities/dir-t/voiceprints.npz")).unwrap();
    assert!(
        commit_entity_merge_with_injector(
            &journal,
            "source",
            "target",
            EntityMergeOptions::default(),
            Some(&|phase, artifact_index| phase == "voiceprints" && artifact_index == 0)
        )
        .is_err()
    );
    assert_eq!(
        fs::read(journal.join("entities/dir-s/voiceprints.npz")).unwrap(),
        source_before
    );
    assert_eq!(
        fs::read(journal.join("entities/dir-t/voiceprints.npz")).unwrap(),
        target_before
    );
    assert!(journal.join("entities/dir-s").exists());
    assert!(!journal.join("entities/source").exists());
    assert!(!journal.join("entities/target").exists());
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn entity_crate_does_not_depend_on_facets() {
    let manifest = include_str!("../Cargo.toml");
    assert!(
        !manifest.contains("solstone-core-facets"),
        "solstone-core-entity must not gain a solstone-core-facets dependency"
    );
}

#[test]
fn merge_facets_relinks_when_target_has_no_relationship_dir() {
    let journal = voiceprint_journal();
    write_divergent_identity(&journal, "src-dir", "src-id");
    write_divergent_identity(&journal, "tgt-dir", "tgt-id");
    write_facet_link(
        &journal,
        "work",
        "src-rel",
        "src-id",
        "{\"content\":\"kept\"}\n",
    );

    let stats = merge_facets(&journal, "src-id", "tgt-id", None, None).unwrap();
    assert_eq!(stats.moved_count, 1);
    let link: serde_json::Value = serde_json::from_slice(
        &fs::read(journal.join("facets/work/entities/tgt-id/entity.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(link["entity_id"], "tgt-id");
    assert!(
        fs::read_to_string(journal.join("facets/work/entities/tgt-id/observations.jsonl"))
            .unwrap()
            .contains("\"content\":\"kept\"")
    );
    assert_eq!(
        stats.removed_source_dirs,
        vec!["facets/work/entities/src-rel".to_owned()]
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn malformed_recovery_journal_leaves_source_untouched() {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(&journal, id, &json!({"id":id,"name":id}), None).unwrap();
    }
    let root = journal.join("health/entity-merge-recovery");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("state.json"), "{broken").unwrap();
    let entities = solstone_core_journal_io::capture_snapshot(&journal, "entities").unwrap();
    assert!(
        commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).is_err()
    );
    assert_eq!(
        solstone_core_journal_io::capture_snapshot(&journal, "entities").unwrap(),
        entities
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn a_failed_merge_leaves_the_merged_id_record_exactly_as_it_was() {
    let journal = voiceprint_journal();
    two_entities(&journal);
    let result = commit_entity_merge_with_injector(
        &journal,
        "source",
        "target",
        EntityMergeOptions::default(),
        Some(&|phase: &str, artifact_index| phase == "audit" && artifact_index == 0),
    );
    assert!(result.is_err());
    assert!(journal.join("entities/source").exists());
    assert!(!journal.join("entities/retired.json").exists());
    // The id is still live and can be written as before.
    save_entity_identity(
        &journal,
        "source",
        &json!({"id":"source","name":"source","aka":["again"],"emails":[]}),
        None,
    )
    .unwrap();
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn a_damaged_merged_id_record_refuses_the_merge_and_is_left_untouched() {
    let journal = voiceprint_journal();
    two_entities(&journal);
    let record = journal.join("entities/retired.json");
    fs::write(&record, b"{not json").unwrap();
    // The preview says so too, rather than offering a merge that can't be made.
    for error in [
        preview_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
            .unwrap_err(),
        commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
            .unwrap_err(),
    ] {
        assert!(
            error.to_string().contains("entities/retired.json"),
            "{error}"
        );
    }
    assert_eq!(fs::read(&record).unwrap(), b"{not json");
    assert!(journal.join("entities/source").exists());
    // No id may be created while the record can't be checked.
    assert!(
        save_entity_identity(
            &journal,
            "fresh",
            &json!({"id":"fresh","name":"fresh"}),
            None
        )
        .is_err()
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn a_merge_logged_before_the_record_existed_still_blocks_the_id() {
    let journal = voiceprint_journal();
    save_entity_identity(
        &journal,
        "target",
        &json!({"id":"target","name":"target"}),
        None,
    )
    .unwrap();
    fs::create_dir_all(journal.join("logs")).unwrap();
    fs::write(
        journal.join("logs/entity-merges.jsonl"),
        "{\"ts\":1,\"source_id\":\"old\",\"target_id\":\"target\"}\n",
    )
    .unwrap();
    assert!(matches!(
        save_entity_identity(&journal, "old", &json!({"id":"old","name":"old"}), None),
        Err(crate::EntityWriteError::IdentityMerged { successor, .. }) if successor == "target"
    ));
    // A merged id that is live again keeps working: the guard only stops creation.
    fs::create_dir_all(journal.join("entities/live_again")).unwrap();
    fs::write(
        journal.join("entities/live_again/entity.json"),
        br#"{"id":"live_again","name":"Live Again"}"#,
    )
    .unwrap();
    fs::write(
        journal.join("logs/entity-merges.jsonl"),
        "{\"ts\":1,\"source_id\":\"live_again\",\"target_id\":\"target\"}\n",
    )
    .unwrap();
    save_entity_identity(
        &journal,
        "live_again",
        &json!({"id":"live_again","name":"Live Again","aka":["still here"]}),
        None,
    )
    .unwrap();
    assert_eq!(crate::merged_away(&journal, "live_again").unwrap(), None);
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn a_merged_name_gets_no_new_observation_link() {
    let journal = voiceprint_journal();
    two_entities(&journal);
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    let error = crate::record_observation_ops_strict(
        &journal,
        "work",
        "source",
        &[json!({"op":"add","content":"about the merged name"})],
        None,
    )
    .unwrap_err();
    assert!(
        matches!(&error, crate::ObservationWriteError::Retired { entity_id } if entity_id == "source"),
        "{error}"
    );
    assert!(!journal.join("facets/work/entities/source").exists());
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn a_deleted_name_is_never_created_again_and_takes_no_notes() {
    let journal = voiceprint_journal();
    two_entities(&journal);
    crate::record_deleted_entity(&journal, "source", "source").unwrap();
    fs::remove_dir_all(journal.join("entities/source")).unwrap();

    let error = save_entity_identity(
        &journal,
        "source",
        &json!({"id":"source","name":"source"}),
        None,
    )
    .unwrap_err();
    assert!(
        matches!(error, crate::EntityWriteError::IdentityDeleted { .. }),
        "{error}"
    );
    assert!(!journal.join("entities/source").exists());

    let error = crate::record_observation_ops_strict(
        &journal,
        "work",
        "source",
        &[json!({"op":"add","content":"about the deleted name"})],
        None,
    )
    .unwrap_err();
    assert!(
        matches!(error, crate::ObservationWriteError::Retired { .. }),
        "{error}"
    );
    assert!(!journal.join("facets/work/entities/source").exists());
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn a_folder_whose_link_names_a_deleted_entity_takes_no_notes() {
    let journal = voiceprint_journal();
    two_entities(&journal);
    // A link left behind in another folder, naming the deleted entity.
    let folder = journal.join("facets/work/entities/old_folder");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("entity.json"), br#"{"entity_id":"source"}"#).unwrap();
    crate::record_deleted_entity(&journal, "source", "source").unwrap();
    fs::remove_dir_all(journal.join("entities/source")).unwrap();

    for query in ["source", "old_folder"] {
        let error = crate::record_observation_ops_strict(
            &journal,
            "work",
            query,
            &[json!({"op":"add","content":"about the deleted entity"})],
            None,
        )
        .unwrap_err();
        assert!(
            matches!(error, crate::ObservationWriteError::Retired { .. }),
            "{query}: {error}"
        );
    }
    assert!(!folder.join("observations.jsonl").exists());
    // A live entity still takes notes.
    crate::record_observation_ops_strict(
        &journal,
        "work",
        "target",
        &[json!({"op":"add","content":"about the live entity"})],
        None,
    )
    .unwrap();
    fs::remove_dir_all(journal).unwrap();
}

fn two_entities(journal: &std::path::Path) {
    for id in ["source", "target"] {
        save_entity_identity(
            journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
}

fn facet_tree(journal: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(dir: &Path, root: &Path, files: &mut Vec<(String, Vec<u8>)>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, root, files);
            } else if path.extension().is_none_or(|extension| extension != "lock") {
                files.push((
                    path.strip_prefix(root).unwrap().display().to_string(),
                    fs::read(&path).unwrap(),
                ));
            }
        }
    }
    let mut files = Vec::new();
    walk(&journal.join("facets"), journal, &mut files);
    files.sort();
    files
}

fn two_source_folders_journal(target_linked: bool) -> PathBuf {
    let journal = voiceprint_journal();
    for id in ["source", "target"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    write_facet_link(
        &journal,
        "work",
        "source",
        "source",
        "{\"id\":1,\"content\":\"first folder\",\"observed_at\":1}\n{\"id\":2,\"content\":\"owner retired this\",\"observed_at\":2,\"retired\":{\"at\":3,\"by\":\"owner\"}}\n",
    );
    write_facet_link(
        &journal,
        "work",
        "a_second_folder",
        "source",
        "{\"id\":1,\"content\":\"second folder\",\"observed_at\":4,\"by\":\"owner\"}\n",
    );
    if target_linked {
        write_facet_link(
            &journal,
            "work",
            "target",
            "target",
            "{\"id\":1,\"content\":\"target note\",\"observed_at\":5}\n",
        );
    }
    journal
}

#[test]
fn a_merge_folds_every_source_folder_into_the_targets_one_folder() {
    for target_linked in [false, true] {
        let journal = two_source_folders_journal(target_linked);
        commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
        let entities = journal.join("facets/work/entities");
        let mut folders: Vec<String> = fs::read_dir(&entities)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        folders.sort();
        assert_eq!(folders, vec!["target"], "target linked: {target_linked}");
        let link: serde_json::Value =
            serde_json::from_slice(&fs::read(entities.join("target/entity.json")).unwrap())
                .unwrap();
        assert_eq!(link["entity_id"], "target");
        let text = fs::read_to_string(entities.join("target/observations.jsonl")).unwrap();
        let rows: Vec<serde_json::Value> = text
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let mut ids: Vec<u64> = rows.iter().map(|row| row["id"].as_u64().unwrap()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), rows.len(), "ids stay unique: {text}");
        for content in ["first folder", "owner retired this", "second folder"] {
            assert!(text.contains(content), "{content} kept: {text}");
        }
        let retired = rows
            .iter()
            .find(|row| row["content"] == "owner retired this")
            .unwrap();
        assert_eq!(retired["retired"]["by"], "owner");
        let second = rows
            .iter()
            .find(|row| row["content"] == "second folder")
            .unwrap();
        assert_eq!(second["by"], "owner");
        fs::remove_dir_all(journal).unwrap();
    }
}

#[test]
fn a_failed_merge_restores_every_folder_it_touched() {
    for target_linked in [false, true] {
        let journal = two_source_folders_journal(target_linked);
        let before = facet_tree(&journal);
        let result = commit_entity_merge_with_injector(
            &journal,
            "source",
            "target",
            EntityMergeOptions::default(),
            Some(&|phase: &str, artifact_index| phase == "facets" && artifact_index == 0),
        );
        assert!(result.is_err());
        assert_eq!(
            facet_tree(&journal),
            before,
            "target linked: {target_linked}"
        );
        fs::remove_dir_all(journal).unwrap();
    }
}

#[test]
fn a_merge_whose_link_cant_join_the_target_is_refused_before_anything_changes() {
    let journal = voiceprint_journal();
    for id in ["source", "target", "other"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":id,"aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    write_facet_link(
        &journal,
        "work",
        "source",
        "source",
        "{\"id\":1,\"content\":\"about source\",\"observed_at\":1}\n",
    );
    // The folder the target's link belongs in holds another entity's link.
    write_facet_link(
        &journal,
        "work",
        "target",
        "other",
        "{\"id\":1,\"content\":\"about other\",\"observed_at\":1}\n",
    );
    let before = facet_tree(&journal);
    let preview = preview_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
        .unwrap_err();
    assert!(
        preview.to_string().contains("journal facet doctor"),
        "{preview}"
    );
    let error = commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
        .unwrap_err();
    assert!(
        matches!(error, EntityMergeError::Refused(_)),
        "refused, not rolled back: {error:?}"
    );
    assert_eq!(facet_tree(&journal), before);
    assert!(journal.join("entities/source").exists());
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn a_merge_never_folds_away_the_targets_own_link() {
    let journal = voiceprint_journal();
    save_entity_identity(
        &journal,
        "target",
        &json!({"id":"target","name":"target","aka":[],"emails":[]}),
        None,
    )
    .unwrap();
    // A damaged source whose identity file writes the target's id.
    write_divergent_identity(&journal, "source", "source");
    fs::write(
        journal.join("entities/source/entity.json"),
        serde_json::to_vec(&json!({"id":"target","name":"source"})).unwrap(),
    )
    .unwrap();
    write_facet_link(
        &journal,
        "work",
        "target",
        "target",
        "{\"id\":1,\"content\":\"the target's own\",\"observed_at\":1}\n",
    );
    let folders =
        super::store::merge::source_link_folders_for_test(&journal, "work", "source", "target");
    assert!(!folders.contains(&"target".to_owned()), "{folders:?}");
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merging_a_duplicate_whose_link_sits_in_the_targets_folder_relinks_it_in_place() {
    let journal = voiceprint_journal();
    for id in ["bob", "bob_2"] {
        save_entity_identity(
            &journal,
            id,
            &json!({"id":id,"name":"Bob","aka":[],"emails":[]}),
            None,
        )
        .unwrap();
    }
    // Older builds put bob_2's link in the folder named by the name's slug.
    write_facet_link(
        &journal,
        "work",
        "bob",
        "bob_2",
        "{\"id\":1,\"content\":\"about the second bob\",\"observed_at\":1}\n",
    );
    preview_entity_merge(&journal, "bob_2", "bob", EntityMergeOptions::default()).unwrap();
    commit_entity_merge(&journal, "bob_2", "bob", EntityMergeOptions::default()).unwrap();
    let link: serde_json::Value = serde_json::from_slice(
        &fs::read(journal.join("facets/work/entities/bob/entity.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(link["entity_id"], "bob");
    assert!(
        fs::read_to_string(journal.join("facets/work/entities/bob/observations.jsonl"))
            .unwrap()
            .contains("about the second bob")
    );
}

#[test]
fn a_merge_whose_source_folders_cant_combine_is_refused_before_anything_changes() {
    let journal = two_source_folders_journal(false);
    fs::write(journal.join("facets/work/entities/source/notes.md"), "one").unwrap();
    fs::write(
        journal.join("facets/work/entities/a_second_folder/notes.md"),
        "two",
    )
    .unwrap();
    let before = facet_tree(&journal);
    assert!(
        preview_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).is_err()
    );
    let error = commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
        .unwrap_err();
    assert!(matches!(error, EntityMergeError::Refused(_)), "{error:?}");
    assert_eq!(facet_tree(&journal), before);
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merge_carries_the_owner_voice_the_earlier_created_at_and_fills_an_empty_array() {
    let journal = voiceprint_journal();
    save_entity_identity(
        &journal,
        "source",
        &json!({"id":"source","name":"source","type":"Person","aka":[],"emails":[],"is_principal":true,"created_at":1000,"roles":["friend"]}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &journal,
        "target",
        &json!({"id":"target","name":"target","type":"Person","aka":[],"emails":[],"created_at":5000,"roles":[]}),
        None,
    )
    .unwrap();
    fs::write(journal.join("entities/source/owner_centroid.npz"), b"voice").unwrap();
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert_eq!(
        fs::read(journal.join("entities/target/owner_centroid.npz")).unwrap(),
        b"voice"
    );
    let identity = read_entity_identity(&journal, "target").unwrap().unwrap();
    assert_eq!(identity.value()["created_at"], 1000);
    assert_eq!(identity.value()["roles"], json!(["friend"]));
    // An owner's answer that chose the one merged away now names the survivor.
    assert_eq!(
        crate::answered_or_survivor(&journal, "source", |id| (id == "target")
            .then(|| id.to_owned())),
        Some("target".to_owned())
    );
    fs::remove_dir_all(journal).unwrap();
}

#[test]
fn merge_preview_counts_real_additions_and_preserves_cross_facet_moment_coordinates() {
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path();
    for id in ["source", "target"] {
        save_entity_identity(
            journal,
            id,
            &json!({"id":id,"name":id,"type":"Person"}),
            None,
        )
        .unwrap();
    }
    write_voiceprints(journal, "target", vec![row(1.)], vec![metadata("shared")]);
    write_voiceprints(
        journal,
        "source",
        vec![row(1.), row(2.), row(0.)],
        vec![metadata("shared"), metadata("new"), metadata("zero")],
    );
    for facet in ["work", "redhat"] {
        let path = journal.join(format!("facets/{facet}/activities/20261112.jsonl"));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path,json!({"id":"browser", "stream":"screen", "segments":["120000_300"],"level_avg":1,"active_entities":["source"]}).to_string()).unwrap();
    }
    let link = journal.join("facets/work/entities/source");
    fs::create_dir_all(&link).unwrap();
    fs::write(link.join("entity.json"), br#"{"entity_id":"source"}"#).unwrap();
    fs::write(
        link.join("observations.jsonl"),
        br#"{"content":"a note","observed_at":"2026-11-12"}"#,
    )
    .unwrap();
    let talents = journal.join("chronicle/20261112/mic/120000_300/talents");
    fs::create_dir_all(&talents).unwrap();
    fs::write(
        talents.join("speaker_labels.json"),
        br#"{"labels":[{"speaker":"source"},{"speaker":"target"}]}"#,
    )
    .unwrap();
    let preview =
        preview_entity_merge(journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert_eq!(preview.voiceprints_added, 1);
    assert_eq!(preview.voiceprints_target_total, 2);
    assert_eq!(preview.notes_on_source, 1);
    assert_eq!(preview.speaker_labels, 1);
    assert_eq!(preview.activity_records, 2);
    assert_eq!(read_rows(journal, "target").rows, 1);
    commit_entity_merge(journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert_eq!(
        read_rows(journal, "target").rows,
        preview.voiceprints_target_total
    );
    for facet in ["work", "redhat"] {
        let row: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(journal.join(format!("facets/{facet}/activities/20261112.jsonl")))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(row["stream"], "screen");
        assert_eq!(row["segments"], json!(["120000_300"]));
        assert_eq!(row["level_avg"], 1);
        assert_eq!(row["active_entities"], json!(["target"]));
    }
}

#[test]
fn commit_merge_rewrites_participation_names_dedups_drops_self_edges_and_enqueues_todo() {
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path();
    save_entity_identity(
        journal,
        "ada_short",
        &json!({"id":"ada_short","name":"Ada","type":"Person","aka":[],"emails":[]}),
        None,
    )
    .unwrap();
    save_entity_identity(
        journal,
        "ada_full",
        &json!({"id":"ada_full","name":"Ada Lovelace","type":"Person","aka":[],"emails":[]}),
        None,
    )
    .unwrap();
    save_entity_identity(
        journal,
        "atlas",
        &json!({"id":"atlas","name":"Atlas","type":"Project","aka":[],"emails":[]}),
        None,
    )
    .unwrap();

    let act_path = journal.join("facets/work/activities/20261112.jsonl");
    fs::create_dir_all(act_path.parent().unwrap()).unwrap();
    let untouched_path = journal.join("facets/personal/activities/20261112.jsonl");
    fs::create_dir_all(untouched_path.parent().unwrap()).unwrap();
    fs::write(
        &untouched_path,
        format!("{}\n", json!({"id":"other","participation":[{"name":"Grace","entity_id":"grace","role":"attendee"}]})),
    )
    .unwrap();
    let record = json!({
        "id": "m1",
        "stream": "talk",
        "segments": ["090000_300"],
        "active_entities": ["ada_short", "ada_full", "atlas"],
        "participation": [
            {"name": "Ada", "entity_id": "ada_short", "role": "mentioned", "context": "brought up roadmap", "confidence": 0.9},
            {"name": "Ada Lovelace", "entity_id": "ada_full", "role": "attendee", "context": "", "confidence": 0.7},
            {"name": "Grace Hopper", "entity_id": "grace", "role": "heard"}
        ],
        "relations": [
            {"from": "Ada", "from_entity_id": "ada_short", "to": "Ada Lovelace", "to_entity_id": "ada_full", "kind": "met"},
            {"from": "Ada", "from_entity_id": "ada_short", "to": "Atlas", "to_entity_id": "atlas", "kind": "leads"},
            {"from": "Atlas", "from_entity_id": "atlas", "to": "Ada", "to_entity_id": "ada_short", "kind": "owned_by"}
        ]
    });
    fs::write(&act_path, format!("{record}\n")).unwrap();

    let report = commit_entity_merge(
        journal,
        "ada_short",
        "ada_full",
        EntityMergeOptions::default(),
    )
    .unwrap();
    assert_eq!(report.counts["activities"]["records_rewritten"], 1);
    assert_eq!(report.counts["activities"]["files_rewritten"], 1);

    let updated: serde_json::Value =
        serde_json::from_str(fs::read_to_string(&act_path).unwrap().trim()).unwrap();
    assert_eq!(
        updated["active_entities"],
        json!(["Ada Lovelace", "ada_full", "atlas"])
    );
    let participation = updated["participation"].as_array().unwrap();
    assert_eq!(participation.len(), 2);
    assert_eq!(participation[0]["entity_id"], "ada_full");
    assert_eq!(participation[0]["name"], "Ada Lovelace");
    assert_eq!(participation[0]["role"], "attendee");
    assert_eq!(participation[0]["context"], "brought up roadmap");
    assert_eq!(participation[1]["entity_id"], "grace");

    let relations = updated["relations"].as_array().unwrap();
    assert_eq!(relations.len(), 2);
    assert_eq!(relations[0]["from"], "Ada Lovelace");
    assert_eq!(relations[0]["from_entity_id"], "ada_full");
    assert_eq!(relations[0]["to"], "Atlas");
    assert_eq!(relations[1]["to"], "Ada Lovelace");
    assert_eq!(relations[1]["to_entity_id"], "ada_full");

    // Rewritten activity file is enqueued in indexer/todo after commit, while untouched files are not.
    let todo_entries = solstone_core_indexer_todo::entry_paths(&journal.join("indexer/todo"))
        .unwrap()
        .into_iter()
        .map(|p| {
            serde_json::from_str::<solstone_core_indexer_todo::Entry>(
                &fs::read_to_string(p).unwrap(),
            )
            .unwrap()
            .key
        })
        .collect::<Vec<_>>();
    assert!(
        todo_entries.contains(&"facets/work/activities/20261112.jsonl".to_owned()),
        "expected rewritten activity path in indexer/todo, got {todo_entries:?}"
    );
    assert!(!todo_entries.contains(&"facets/personal/activities/20261112.jsonl".to_owned()));
}

#[test]
fn commit_entity_merge_rewrites_experience_entity_refs_and_enqueues_reindex() {
    let journal = voiceprint_journal();
    save_entity_identity(
        &journal,
        "ada_short",
        &json!({"id": "ada_short", "name": "Ada", "type": "Person"}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &journal,
        "ada_full",
        &json!({"id": "ada_full", "name": "Ada Lovelace", "type": "Person"}),
        None,
    )
    .unwrap();
    let exp_path = journal.join("facets/work/experiences/20261112.jsonl");
    fs::create_dir_all(exp_path.parent().unwrap()).unwrap();
    let exp = json!({
        "id": "exp_001",
        "primary_facet": "work",
        "anchor_day": "20261112",
        "started_at": "2026-11-12 09:00",
        "ended_at": "2026-11-12 10:00",
        "membership_source": "auto",
        "hidden": false,
        "title": "Design review",
        "summary": "Review with Ada.",
        "entity_refs": ["ada_short", "ada_full", "grace"],
        "activities": [{"day": "20261112", "stream": "talk", "id": "m1"}],
        "moments": []
    });
    // What a share still shows while the owner hasn't reviewed the new words.
    let mut waiting = exp.clone();
    waiting["id"] = json!("exp_002");
    waiting["entity_refs"] = json!(["grace"]);
    waiting["journal_additions"] = json!([
        {"revision": 1},
        {"revision": 2, "rewrote_words": true, "prior": {
            "started_at": "2026-11-12 09:00", "ended_at": "2026-11-12 10:00",
            "entity_refs": ["ada_short", "ada_full", "grace"]}},
    ]);
    fs::write(&exp_path, format!("{exp}\n{waiting}\n")).unwrap();

    commit_entity_merge(
        &journal,
        "ada_short",
        "ada_full",
        EntityMergeOptions::default(),
    )
    .unwrap();

    let saved = fs::read_to_string(&exp_path).unwrap();
    let updated: Vec<serde_json::Value> = saved
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(updated[0]["entity_refs"], json!(["ada_full", "grace"]));
    waiting["journal_additions"][1]["prior"]["entity_refs"] = json!(["ada_full", "grace"]);
    assert_eq!(updated[1], waiting);

    let todo_entries = solstone_core_indexer_todo::entry_paths(&journal.join("indexer/todo"))
        .unwrap()
        .into_iter()
        .map(|p| {
            serde_json::from_str::<solstone_core_indexer_todo::Entry>(
                &fs::read_to_string(p).unwrap(),
            )
            .unwrap()
            .key
        })
        .collect::<Vec<_>>();
    assert!(
        todo_entries.contains(&"facets/work/experiences/20261112.jsonl".to_owned()),
        "expected rewritten experience path in indexer/todo, got {todo_entries:?}"
    );
    fs::remove_dir_all(journal).unwrap();
}

const ALEX: &str = "Alex Reed";
const RIVER: &str = "River Swift";

fn person(journal: &Path, id: &str, name: &str, aka: &[&str]) {
    save_entity_identity(
        journal,
        id,
        &json!({"id":id,"name":name,"type":"Person","aka":aka,"emails":[]}),
        None,
    )
    .unwrap();
}

/// `id` was merged into `into` before, or deleted when there is none.
fn retired(journal: &Path, id: &str, into: Option<&str>, name: &str) {
    let entry = match into {
        Some(into) => json!({"state":"merged","dir":id,"successor":into,"name":name}),
        None => json!({"state":"deleted","dir":id}),
    };
    fs::write(
        journal.join("entities/retired.json"),
        json!({"ids":{id:entry}}).to_string(),
    )
    .unwrap();
}

fn logged(journal: &Path, line: &str) {
    fs::create_dir_all(journal.join("logs")).unwrap();
    fs::write(
        journal.join("logs/entity-merges.jsonl"),
        format!("{line}\n"),
    )
    .unwrap();
}

/// One activity: what it names, and the people and relations with their ids.
fn activity(active: &[&str], people: &[(&str, &str)], relations: &[(&str, &str)]) -> Value {
    json!({
        "id": "meeting",
        "active_entities": active,
        "participation": people
            .iter()
            .map(|(name, id)| json!({"name":name,"role":"attendee","entity_id":id}))
            .collect::<Vec<_>>(),
        "relations": relations
            .iter()
            .map(|(name, id)| json!({"kind":"helped","from":name,"from_entity_id":id,"to":"Bo"}))
            .collect::<Vec<_>>(),
    })
}

/// Merge an Alex Reed whose id is `source` into River Swift, in a journal with
/// `others`, and give what the activity names after it.
fn names_after_merge(source: &str, others: impl Fn(&Path), record: &Value) -> Vec<String> {
    let journal = voiceprint_journal();
    person(&journal, source, ALEX, &[]);
    person(&journal, "river_swift", RIVER, &[]);
    others(&journal);
    let path = journal.join("facets/work/activities/20260102.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let before = format!("{record}\n");
    fs::write(&path, &before).unwrap();
    let preview = preview_entity_merge(
        &journal,
        source,
        "river_swift",
        EntityMergeOptions::default(),
    )
    .unwrap();
    commit_entity_merge(
        &journal,
        source,
        "river_swift",
        EntityMergeOptions::default(),
    )
    .unwrap();
    let after = fs::read_to_string(&path).unwrap();
    // The owner is told of the records that change, and of no other.
    assert_eq!(preview.activity_records, usize::from(before != after));
    let row: Value = serde_json::from_str(&after).unwrap();
    fs::remove_dir_all(journal).unwrap();
    serde_json::from_value(row["active_entities"].clone()).unwrap()
}

#[test]
fn merging_someone_leaves_the_meetings_of_another_with_their_name() {
    let namesake = |journal: &Path| person(journal, "alex_reed_2", ALEX, &[]);
    for (active, people, expected) in [
        (&[ALEX][..], &[(ALEX, "alex_reed")][..], &[RIVER][..]),
        // Only the other Alex Reed was there.
        (&[ALEX], &[(ALEX, "alex_reed_2")], &[ALEX]),
        // Both were, however the other is written.
        (
            &[ALEX, "Bo"],
            &[(ALEX, "alex_reed"), (ALEX, "alex_reed_2")],
            &[ALEX, RIVER, "Bo"],
        ),
        (
            &[ALEX],
            &[(ALEX, "alex_reed"), ("Alex", "alex_reed_2")],
            &[ALEX, RIVER],
        ),
        (
            &[RIVER, ALEX],
            &[(ALEX, "alex_reed"), (ALEX, "alex_reed_2")],
            &[RIVER, ALEX],
        ),
        // Nothing says which of the two.
        (&[ALEX], &[], &[ALEX]),
        (&[ALEX], &[("Bo", "bo")], &[ALEX]),
        // An id the journal never held says nothing.
        (&[ALEX], &[(ALEX, "somebody")], &[ALEX]),
    ] {
        assert_eq!(
            names_after_merge("alex_reed", namesake, &activity(active, people, &[])),
            expected,
            "{active:?} {people:?}"
        );
    }
    // A relation says as much as the list of people.
    assert_eq!(
        names_after_merge(
            "alex_reed",
            namesake,
            &activity(&[ALEX], &[], &[(ALEX, "alex_reed_2")])
        ),
        [ALEX]
    );
}

#[test]
fn merging_someone_renames_what_only_they_can_be_meant_by() {
    type Setup = fn(&Path);
    let cases: &[(&str, Setup, &str)] = &[
        ("nobody else", |_| (), RIVER),
        (
            "somebody with another name",
            |journal| person(journal, "alexandra_reed", "Alexandra Reed", &[]),
            RIVER,
        ),
        (
            "somebody whose name has changed since",
            |journal| person(journal, "alex_reed_2", "Alex Stone", &[]),
            ALEX,
        ),
        (
            "an alias in other case",
            |journal| person(journal, "sam_cole", "Sam Cole", &["alex reed"]),
            ALEX,
        ),
        (
            "somebody hidden",
            |journal| {
                person(journal, "alex_reed_2", ALEX, &[]);
                let path = journal.join("entities/alex_reed_2/entity.json");
                let mut hidden: Value =
                    serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
                hidden["blocked"] = json!(true);
                fs::write(path, hidden.to_string()).unwrap();
            },
            ALEX,
        ),
        (
            "a folder that can't be read",
            |journal| {
                fs::create_dir_all(journal.join("entities/broken")).unwrap();
                fs::write(journal.join("entities/broken/entity.json"), "{not json").unwrap();
            },
            ALEX,
        ),
        (
            "a folder that holds nobody",
            |journal| fs::create_dir_all(journal.join("entities/left")).unwrap(),
            RIVER,
        ),
        (
            "merged into somebody else",
            |journal| {
                person(journal, "sam_cole", "Sam Cole", &[]);
                retired(journal, "alex_reed_2", Some("sam_cole"), ALEX);
            },
            ALEX,
        ),
        (
            "merged into somebody else, only in the log",
            |journal| {
                person(journal, "sam_cole", "Sam Cole", &[]);
                logged(
                    journal,
                    r#"{"source_id":"a_reed","source_display_name":"Alex Reed","target_id":"sam_cole"}"#,
                );
            },
            ALEX,
        ),
        (
            "merged into somebody else, named only in the log",
            |journal| {
                person(journal, "sam_cole", "Sam Cole", &[]);
                fs::write(
                    journal.join("entities/retired.json"),
                    r#"{"ids":{"a_reed":{"state":"merged","dir":"a_reed","successor":"sam_cole"}}}"#,
                )
                .unwrap();
                logged(
                    journal,
                    r#"{"source_id":"a_reed","source_display_name":"Alex Reed","target_id":"sam_cole"}"#,
                );
            },
            ALEX,
        ),
        (
            "merged into somebody else after their name changed",
            |journal| {
                person(journal, "sam_cole", "Sam Cole", &[]);
                retired(journal, "alex_reed_2", Some("sam_cole"), "Alex Stone");
            },
            ALEX,
        ),
        (
            "somebody else merged, by another name",
            |journal| {
                person(journal, "sam_cole", "Sam Cole", &[]);
                retired(journal, "lex", Some("sam_cole"), "Lex");
            },
            RIVER,
        ),
        (
            "merged into them",
            |journal| retired(journal, "alex_reed_2", Some("alex_reed"), ALEX),
            RIVER,
        ),
        (
            "merged into the survivor",
            |journal| retired(journal, "alex_reed_2", Some("river_swift"), ALEX),
            RIVER,
        ),
        (
            "deleted",
            |journal| retired(journal, "alex_reed_2", None, ALEX),
            ALEX,
        ),
        (
            "somebody else deleted",
            |journal| retired(journal, "alex_reeder", None, ""),
            RIVER,
        ),
        (
            "a damaged line about the name",
            |journal| logged(journal, r#"{"source_id":"alex_reed_2","target"#),
            ALEX,
        ),
        (
            "a log that isn't text",
            |journal| {
                logged(journal, "");
                fs::write(journal.join("logs/entity-merges.jsonl"), b"\xff\n").unwrap();
            },
            ALEX,
        ),
        (
            "a damaged line about somebody else",
            |journal| logged(journal, r#"{"source_id":"lex","target"#),
            RIVER,
        ),
    ];
    for (case, others, expected) in cases {
        assert_eq!(
            names_after_merge("alex_reed", others, &activity(&[ALEX], &[], &[])),
            [*expected],
            "{case}"
        );
    }
}

#[test]
fn merging_someone_reads_earlier_merges_and_ids_made_from_a_name() {
    // One Alex Reed was merged into the other, whose meetings are now theirs.
    let folded = |journal: &Path| {
        person(journal, "alex_reed_3", ALEX, &[]);
        retired(journal, "alex_reed_2", Some("alex_reed"), ALEX);
    };
    let record = activity(&[ALEX], &[(ALEX, "alex_reed_2")], &[]);
    assert_eq!(names_after_merge("alex_reed", folded, &record), [RIVER]);

    // Or into the survivor, so that a meeting of theirs is the survivor's.
    let joined = |journal: &Path| {
        person(journal, "alex_reed_3", ALEX, &[]);
        retired(journal, "alex_reed_2", Some("river_swift"), ALEX);
    };
    assert_eq!(names_after_merge("alex_reed", joined, &record), [RIVER]);

    // The log still holds a merge that was undone. A living person is
    // themselves, so their meeting doesn't become the survivor's too.
    let undone = |journal: &Path| {
        person(journal, "alex_reed_2", ALEX, &[]);
        person(journal, "alex_west", "Alex West", &[]);
        logged(
            journal,
            r#"{"source_id":"alex_west","target_id":"alex_reed"}"#,
        );
    };
    let record = activity(&[ALEX, "Alex West"], &[("Alex West", "alex_west")], &[]);
    assert_eq!(
        names_after_merge("alex_reed", undone, &record),
        [ALEX, "Alex West"]
    );

    // The first Alex Reed has another name now, and kept the id made from it.
    let renamed = |journal: &Path| person(journal, "alex_reed", "Alex Stone", &[]);
    for (word, expected) in [(ALEX, ALEX), ("alex_reed_2", RIVER)] {
        assert_eq!(
            names_after_merge("alex_reed_2", renamed, &activity(&[word], &[], &[])),
            [expected]
        );
    }
    // An id is one person's, whoever has the next one.
    let next = |journal: &Path| person(journal, "alex_reed_2", "Alex Stone", &[]);
    let record = activity(&["alex_reed"], &[], &[]);
    assert_eq!(names_after_merge("alex_reed", next, &record), [RIVER]);

    // Somebody whose alias is the word is there under their own name.
    let alias = |journal: &Path| person(journal, "sam_cole", "Sam Cole", &["alex reed"]);
    let record = activity(
        &[ALEX, "Sam Cole"],
        &[(ALEX, "alex_reed"), ("Sam Cole", "sam_cole")],
        &[],
    );
    assert_eq!(
        names_after_merge("alex_reed", alias, &record),
        [RIVER, "Sam Cole"]
    );

    // A detection makes the id from the name, so the id of a deleted Alex Reed
    // beside the living one's is no second person.
    let deleted = |journal: &Path| retired(journal, "alex_reed", None, ALEX);
    let record = activity(&[ALEX], &[(ALEX, "alex_reed_2")], &[(ALEX, "alex_reed")]);
    assert_eq!(names_after_merge("alex_reed_2", deleted, &record), [RIVER]);
}

#[test]
fn merging_two_people_of_one_name_keeps_the_name() {
    let journal = voiceprint_journal();
    person(&journal, "alex_reed", ALEX, &[]);
    person(&journal, "alex_reed_2", ALEX, &[]);
    let path = journal.join("facets/work/activities/20260102.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let record = activity(&[ALEX], &[(ALEX, "alex_reed_2")], &[]);
    fs::write(&path, format!("{record}\n")).unwrap();
    commit_entity_merge(
        &journal,
        "alex_reed_2",
        "alex_reed",
        EntityMergeOptions::default(),
    )
    .unwrap();
    let row: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(row["active_entities"], json!([ALEX]));
    assert_eq!(row["participation"][0]["entity_id"], "alex_reed");
    fs::remove_dir_all(journal).unwrap();
}

fn temp_two_entities() -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let journal = fs::canonicalize(temp.path()).unwrap();
    two_entities(&journal);
    (temp, journal)
}

fn write_rel(journal: &Path, rel: &str, body: &str) -> PathBuf {
    let path = journal.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, body).unwrap();
    path
}

fn read_json_line(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

fn todo_path_keys(journal: &Path) -> Vec<String> {
    let todo_dir = journal.join("indexer/todo");
    if !todo_dir.is_dir() {
        return Vec::new();
    }
    let mut keys: Vec<String> = solstone_core_indexer_todo::entry_paths(&todo_dir)
        .unwrap()
        .into_iter()
        .filter_map(|path| {
            let entry: solstone_core_indexer_todo::Entry =
                serde_json::from_str(&fs::read_to_string(path).ok()?).ok()?;
            (entry.kind == "path").then_some(entry.key)
        })
        .collect();
    keys.sort();
    keys
}

fn has_lock_files(root: &Path) -> bool {
    let Ok(entries) = fs::read_dir(root) else {
        return false;
    };
    entries.map(Result::unwrap).any(|entry| {
        let path = entry.path();
        if path.is_dir() {
            has_lock_files(&path)
        } else {
            path.extension().and_then(|s| s.to_str()) == Some("lock")
        }
    })
}

fn custom_encoder(id: &str, fill: char) -> EncoderIdentity {
    EncoderIdentity {
        id: id.to_owned(),
        sha256: std::iter::repeat_n(fill, 64).collect(),
        width: 256,
    }
}

#[test]
fn merge_mixed_activity_and_experience_files_counts_bystanders_and_preview_lock_absence() {
    let temp = tempfile::tempdir().unwrap();
    let journal = fs::canonicalize(temp.path()).unwrap();
    person(&journal, "alex_reed", ALEX, &[]);
    person(&journal, "river_swift", RIVER, &[]);
    person(&journal, "alex_reed_2", ALEX, &[]);
    write_voiceprints(&journal, "alex_reed", vec![row(2.0)], vec![metadata("vp1")]);

    let bystander_act = activity(&[ALEX], &[(ALEX, "alex_reed_2")], &[]);
    let row_multi = activity(&[ALEX], &[(ALEX, "alex_reed")], &[(ALEX, "alex_reed")]);
    let row_part = json!({"id":"m2","participation":[{"name":ALEX,"role":"attendee","entity_id":"alex_reed"}]});
    let exp_1 = json!({"id":"e1","entity_refs":["alex_reed","river_swift"]});
    let exp_2 = json!({"id":"e2","entity_refs":["alex_reed","other"]});
    let exp_bystander = json!({"id":"e3","entity_refs":["alex_reed_2"]});

    let alpha_act = write_rel(
        &journal,
        "facets/alpha/activities/20260102.jsonl",
        &format!("{row_multi}\n{row_part}\n{bystander_act}\n"),
    );
    let alpha_exp = write_rel(
        &journal,
        "facets/alpha/experiences/20260102.jsonl",
        &format!("{exp_1}\n{exp_2}\n{exp_bystander}\n"),
    );
    write_rel(
        &journal,
        "facets/beta/activities/20260105.jsonl",
        &format!("{row_part}\n"),
    );
    write_rel(
        &journal,
        "facets/gamma/experiences/20260106.jsonl",
        &format!("{exp_2}\n"),
    );

    let unchanged = [
        (
            write_rel(
                &journal,
                "facets/alpha/activities/20260103.jsonl",
                &format!("{bystander_act}\n"),
            ),
            format!("{bystander_act}\n"),
        ),
        (
            write_rel(
                &journal,
                "facets/alpha/experiences/20260103.jsonl",
                &format!("{exp_bystander}\n"),
            ),
            format!("{exp_bystander}\n"),
        ),
        (
            write_rel(
                &journal,
                "facets/alpha/activities/notes.txt",
                "alex_reed ignored\n",
            ),
            "alex_reed ignored\n".to_owned(),
        ),
        (
            write_rel(
                &journal,
                "facets/alpha/experiences/readme.md",
                "alex_reed ignored\n",
            ),
            "alex_reed ignored\n".to_owned(),
        ),
        (
            write_rel(
                &journal,
                "facets/alpha/activities/nested/20260104.jsonl",
                &format!("{row_part}\n"),
            ),
            format!("{row_part}\n"),
        ),
        (
            write_rel(
                &journal,
                "facets/alpha/experiences/nested/20260104.jsonl",
                &format!("{exp_1}\n"),
            ),
            format!("{exp_1}\n"),
        ),
    ];

    let preview = preview_entity_merge(
        &journal,
        "alex_reed",
        "river_swift",
        EntityMergeOptions::default(),
    )
    .unwrap();
    assert_eq!(preview.activity_records, 6);
    assert!(!has_lock_files(&journal.join("facets")));
    assert!(!has_lock_files(&journal.join("entities")));

    let report = commit_entity_merge(
        &journal,
        "alex_reed",
        "river_swift",
        EntityMergeOptions::default(),
    )
    .unwrap();
    let counts = &report.counts["activities"];
    let scanned = counts["files_scanned"].as_u64().unwrap();
    let files = counts["files_rewritten"].as_u64().unwrap();
    let records = counts["records_rewritten"].as_u64().unwrap();
    let fields = counts["fields_rewritten"].as_u64().unwrap();
    // alpha_act: 5 + 2 = 7, alpha_exp: 1 + 1 = 2, beta_act: 2, gamma_exp: 1 => 12.
    assert_eq!((scanned, files, records, fields), (6, 4, 6, 12));
    assert_eq!(records, preview.activity_records as u64);
    assert!(scanned > files && records > files && fields > records);
    assert_eq!(
        todo_path_keys(&journal),
        vec![
            "facets/alpha/activities/20260102.jsonl",
            "facets/alpha/experiences/20260102.jsonl",
            "facets/beta/activities/20260105.jsonl",
            "facets/gamma/experiences/20260106.jsonl",
        ]
    );
    for (path, before) in &unchanged {
        assert_eq!(fs::read_to_string(path).unwrap(), *before);
    }
    let act_rows: Vec<Value> = fs::read_to_string(&alpha_act)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(act_rows[0]["active_entities"], json!([RIVER]));
    assert_eq!(act_rows[2], bystander_act);
    let exp_rows: Vec<Value> = fs::read_to_string(&alpha_exp)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(exp_rows[0]["entity_refs"], json!(["river_swift"]));
    assert_eq!(exp_rows[1]["entity_refs"], json!(["river_swift", "other"]));
    assert_eq!(exp_rows[2], exp_bystander);
}

#[test]
fn merge_malformed_activity_or_experience_refuses_preview_and_commit() {
    for kind in ["activities", "experiences"] {
        let (_temp, journal) = temp_two_entities();
        let damaged = write_rel(
            &journal,
            &format!("facets/work/{kind}/20260102.jsonl"),
            "{not json\n",
        );
        assert!(matches!(
            preview_entity_merge(&journal, "source", "target", EntityMergeOptions::default()),
            Err(EntityMergeError::Refused(_))
        ));
        assert!(
            commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
                .is_err()
        );
        assert_eq!(fs::read_to_string(&damaged).unwrap(), "{not json\n");
        assert!(journal.join("entities/source/entity.json").is_file());
    }
}

#[test]
fn merge_activity_only_injection_and_write_failure_rollback_in_both_kinds() {
    let act_body = "{\"id\":\"a1\",\"active_entities\":[\"source\"]}\n";
    let exp_body = "{\"id\":\"e1\",\"entity_refs\":[\"source\"]}\n";

    // Negative control: experiences-only journal must not invoke activity failure injection.
    {
        let (_temp, journal) = temp_two_entities();
        let exp = write_rel(&journal, "facets/work/experiences/20260102.jsonl", exp_body);
        let report = commit_entity_merge_with_injector(
            &journal,
            "source",
            "target",
            EntityMergeOptions::default(),
            Some(&|phase, _| phase == "activities"),
        )
        .unwrap();
        assert_eq!(report.counts["activities"]["files_rewritten"], 1);
        assert_eq!(read_json_line(&exp)["entity_refs"], json!(["target"]));
    }

    // Ordinal proof: alpha/experiences precedes beta/activities.
    // Firing at ("activities", 1) succeeds because experiences do not advance the ordinal.
    {
        let (_temp, journal) = temp_two_entities();
        write_rel(
            &journal,
            "facets/alpha/experiences/20260102.jsonl",
            exp_body,
        );
        write_rel(&journal, "facets/beta/activities/20260102.jsonl", act_body);
        commit_entity_merge_with_injector(
            &journal,
            "source",
            "target",
            EntityMergeOptions::default(),
            Some(&|phase, idx| phase == "activities" && idx == 1),
        )
        .unwrap();
    }

    // Firing at ("activities", 0) observes alpha/experiences already rewritten, rolls back both,
    // queues just what it put back, and retry succeeds.
    {
        let (_temp, journal) = temp_two_entities();
        let alpha_exp = write_rel(
            &journal,
            "facets/alpha/experiences/20260102.jsonl",
            exp_body,
        );
        let beta_act = write_rel(&journal, "facets/beta/activities/20260102.jsonl", act_body);
        let exp_for_hook = alpha_exp.clone();
        let err = commit_entity_merge_with_injector(
            &journal,
            "source",
            "target",
            EntityMergeOptions::default(),
            Some(&move |phase, idx| {
                if phase == "activities" && idx == 0 {
                    assert_eq!(
                        read_json_line(&exp_for_hook)["entity_refs"],
                        json!(["target"])
                    );
                    return true;
                }
                false
            }),
        );
        assert!(err.is_err());
        assert_eq!(fs::read_to_string(&alpha_exp).unwrap(), exp_body);
        assert_eq!(fs::read_to_string(&beta_act).unwrap(), act_body);
        assert!(journal.join("entities/source/entity.json").is_file());
        assert_eq!(
            todo_path_keys(&journal),
            [
                "facets/alpha/experiences/20260102.jsonl",
                "facets/beta/activities/20260102.jsonl",
            ]
        );

        commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
        assert_eq!(read_json_line(&alpha_exp)["entity_refs"], json!(["target"]));
        assert_eq!(
            read_json_line(&beta_act)["active_entities"],
            json!(["target"])
        );
    }

    // Write failures in activities and separately in experiences roll back all prior rewrites in
    // both kinds, queue just what they put back, and retry cleanly.
    for fail_suffix in [
        "facets/beta/activities/20260102.jsonl",
        "facets/beta/experiences/20260102.jsonl",
    ] {
        let (_temp, journal) = temp_two_entities();
        let files = [
            (
                write_rel(&journal, "facets/alpha/activities/20260102.jsonl", act_body),
                act_body,
            ),
            (
                write_rel(
                    &journal,
                    "facets/alpha/experiences/20260102.jsonl",
                    exp_body,
                ),
                exp_body,
            ),
            (
                write_rel(&journal, "facets/beta/activities/20260102.jsonl", act_body),
                act_body,
            ),
            (
                write_rel(&journal, "facets/beta/experiences/20260102.jsonl", exp_body),
                exp_body,
            ),
        ];
        let target_fail = solstone_core_journal_io::contained_path(&journal, fail_suffix).unwrap();
        let failed = super::store::merge::test_hooks::with_write_failure_hook(
            move |path| path == target_fail,
            || commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()),
        );
        assert!(failed.is_err(), "{fail_suffix}");
        for (path, before) in &files {
            assert_eq!(fs::read_to_string(path).unwrap(), *before, "{fail_suffix}");
        }
        assert!(journal.join("entities/source/entity.json").is_file());
        let queued = todo_path_keys(&journal);
        assert!(
            queued.iter().any(|key| key == fail_suffix)
                && queued
                    .iter()
                    .all(|key| files.iter().any(|(path, _)| *path == journal.join(key))),
            "{fail_suffix}: {queued:?}"
        );

        commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
        assert_eq!(todo_path_keys(&journal).len(), 4);
    }

    // Malformed later experience file after earlier rewrites rolls back both kinds, queues just
    // what it put back, and retry succeeds once repaired.
    {
        let (_temp, journal) = temp_two_entities();
        let act = write_rel(&journal, "facets/alpha/activities/20260102.jsonl", act_body);
        let exp_good = write_rel(
            &journal,
            "facets/alpha/experiences/20260102.jsonl",
            exp_body,
        );
        let exp_bad = write_rel(
            &journal,
            "facets/alpha/experiences/20260103.jsonl",
            "{corrupt\n",
        );
        assert!(
            commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
                .is_err()
        );
        assert_eq!(fs::read_to_string(&act).unwrap(), act_body);
        assert_eq!(fs::read_to_string(&exp_good).unwrap(), exp_body);
        assert!(journal.join("entities/source/entity.json").is_file());
        assert_eq!(
            todo_path_keys(&journal),
            [
                "facets/alpha/activities/20260102.jsonl",
                "facets/alpha/experiences/20260102.jsonl",
            ]
        );

        fs::remove_file(&exp_bad).unwrap();
        commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
        assert_eq!(todo_path_keys(&journal).len(), 2);
    }
}

#[test]
fn merge_continues_after_postcommit_search_enqueue_failure_without_rollback() {
    let act_body = "{\"id\":\"a1\",\"active_entities\":[\"source\"]}\n";
    let exp_body = "{\"id\":\"e1\",\"entity_refs\":[\"source\"]}\n";

    // Single obstructed path target: merge commits, obstructed file stays untouched, remaining
    // rewritten path is still enqueued.
    {
        let (_temp, journal) = temp_two_entities();
        write_rel(&journal, "facets/work/activities/20260102.jsonl", act_body);
        write_rel(&journal, "facets/work/experiences/20260102.jsonl", exp_body);
        let obstructed_name = solstone_core_indexer_todo::Entry {
            key: "facets/work/activities/20260102.jsonl".to_owned(),
            kind: "path".to_owned(),
            enqueued_ms: 0,
            attempts: 0,
            not_before_ms: 0,
        }
        .filename();
        let obstructed = write_rel(
            &journal,
            &format!("indexer/todo/{obstructed_name}"),
            "{not json",
        );

        let report =
            commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
                .unwrap();
        assert_eq!(report.counts["activities"]["files_rewritten"], 2);
        assert!(!journal.join("entities/source").exists());
        assert!(!journal.join("health/entity-merge-recovery").exists());
        assert_eq!(fs::read_to_string(&obstructed).unwrap(), "{not json");
        assert_eq!(
            todo_path_keys(&journal),
            vec!["facets/work/experiences/20260102.jsonl"]
        );
    }

    // Wholesale indexer/todo obstruction staged after "history" (before commit_source) fails all
    // post-commit enqueue_path calls while committing cleanly without rollback.
    {
        let (_temp, journal) = temp_two_entities();
        let act = write_rel(&journal, "facets/work/activities/20260102.jsonl", act_body);
        let exp = write_rel(&journal, "facets/work/experiences/20260102.jsonl", exp_body);
        let todo_path = journal.join("indexer/todo");
        let todo_for_hook = todo_path.clone();
        let report = commit_entity_merge_with_injector(
            &journal,
            "source",
            "target",
            EntityMergeOptions::default(),
            Some(&move |phase, idx| {
                if phase == "audit" && idx == 0 {
                    if todo_for_hook.is_dir() {
                        fs::remove_dir_all(&todo_for_hook).unwrap();
                    }
                    fs::create_dir_all(todo_for_hook.parent().unwrap()).unwrap();
                    fs::write(&todo_for_hook, b"blocked").unwrap();
                }
                false
            }),
        )
        .unwrap();
        assert_eq!(report.counts["activities"]["files_rewritten"], 2);
        assert!(!journal.join("entities/source").exists());
        assert!(!journal.join("health/entity-merge-recovery").exists());
        assert!(todo_path.is_file());
        assert_eq!(read_json_line(&act)["active_entities"], json!(["target"]));
        assert_eq!(read_json_line(&exp)["entity_refs"], json!(["target"]));
    }
}

#[test]
fn voiceprint_merge_zero_energy_reserves_key_and_preserves_target_extra_and_normalization() {
    // Zero-energy then duplicate non-zero: absent target and pre-existing legacy v0 target.
    for has_target in [false, true] {
        let (_temp, journal) = temp_two_entities();
        let target_path = journal.join("entities/target/voiceprints.npz");
        let before = has_target.then(|| {
            write_voiceprints(
                &journal,
                "target",
                vec![row(3.0)],
                vec![metadata("existing")],
            );
            fs::read(&target_path).unwrap()
        });
        write_voiceprints(
            &journal,
            "source",
            vec![row(0.0), row(2.0)],
            vec![metadata("k"), metadata("k")],
        );
        let expected_total = usize::from(has_target);
        let preview =
            preview_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
                .unwrap();
        assert_eq!(
            (preview.voiceprints_added, preview.voiceprints_target_total),
            (0, expected_total)
        );
        assert!(!has_lock_files(&journal.join("entities")));

        let stats = merge_voiceprints(&journal, "source", "target").unwrap();
        assert_eq!(
            (stats.added, stats.skipped_duplicate, stats.target_total),
            (0, 1, expected_total)
        );
        if let Some(before) = before {
            assert_eq!(fs::read(&target_path).unwrap(), before);
            assert!(
                journal
                    .join("entities/target/voiceprints.npz.lock")
                    .exists()
            );
        } else {
            assert!(!target_path.exists());
        }
    }

    // Reverse order (non-zero then zero) plus target.envelope.extra and non-unit existing target.
    let (_temp, journal) = temp_two_entities();
    let mut extra = serde_json::Map::new();
    extra.insert("origin_note".to_owned(), json!("keep-me"));
    let envelope = super::store::voiceprints::VoiceprintEnvelope {
        version: 1,
        encoder: Some(test_encoder()),
        extra,
    };
    let target_bytes = write_voiceprints_npz(
        &row(3.0),
        &[metadata("existing")],
        &envelope,
        &test_encoder(),
    )
    .unwrap();
    fs::write(
        journal.join("entities/target/voiceprints.npz"),
        target_bytes,
    )
    .unwrap();
    write_voiceprints(
        &journal,
        "source",
        vec![row(2.0), row(0.0)],
        vec![metadata("k"), metadata("k")],
    );
    let preview =
        preview_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    let stats = merge_voiceprints(&journal, "source", "target").unwrap();
    assert_eq!(
        (preview.voiceprints_added, preview.voiceprints_target_total),
        (1, 2)
    );
    assert_eq!(
        (stats.added, stats.skipped_duplicate, stats.target_total),
        (1, 1, 2)
    );
    let archive = read_rows(&journal, "target");
    assert_eq!(
        archive.envelope.extra.get("origin_note"),
        Some(&json!("keep-me"))
    );
    assert!(archive.embeddings[..256].iter().all(|v| *v == 3.0));
    let expected_unit = 1.0_f32 / (256.0_f32).sqrt();
    assert!(
        archive.embeddings[256..512]
            .iter()
            .all(|v| (*v - expected_unit).abs() < 1e-6)
    );
}

#[test]
fn voiceprint_merge_encoder_precedence_and_mismatch_parity() {
    let target_enc = custom_encoder("target-enc", '1');
    let source_enc = custom_encoder("source-enc", '2');
    let fallback_enc = custom_encoder("fallback-enc", '3');

    // Mismatch refuses in both preview and commit without touching target.
    {
        let (_temp, journal) = temp_two_entities();
        write_voiceprints_with_identity(
            &journal,
            "source",
            vec![row(2.0)],
            vec![metadata("s")],
            &source_enc,
            false,
        );
        write_voiceprints_with_identity(
            &journal,
            "target",
            vec![row(3.0)],
            vec![metadata("t")],
            &target_enc,
            false,
        );
        let target_path = journal.join("entities/target/voiceprints.npz");
        let before = fs::read(&target_path).unwrap();
        for err in [
            preview_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
                .unwrap_err(),
            merge_voiceprints_with_encoder(
                &journal,
                "source",
                "target",
                &fallback_enc,
                LockOptions::default(),
            )
            .unwrap_err(),
        ] {
            assert!(matches!(
                err,
                EntityMergeError::VoiceprintEncoderMismatch { source_encoder_id, target_encoder_id, .. }
                    if source_encoder_id == "source-enc" && target_encoder_id == "target-enc"
            ));
        }
        assert_eq!(fs::read(&target_path).unwrap(), before);
    }

    // Precedence: target > source > fallback.
    for (case, target_setup, source_setup, expected) in [
        (
            "target_over_legacy_source",
            Some((&target_enc, false)),
            (&fallback_enc, true),
            &target_enc,
        ),
        (
            "source_over_legacy_target",
            Some((&fallback_enc, true)),
            (&source_enc, false),
            &source_enc,
        ),
        (
            "source_when_target_missing",
            None,
            (&source_enc, false),
            &source_enc,
        ),
        (
            "fallback_when_both_legacy",
            Some((&target_enc, true)),
            (&source_enc, true),
            &fallback_enc,
        ),
    ] {
        let (_temp, journal) = temp_two_entities();
        if let Some((enc, legacy)) = target_setup {
            write_voiceprints_with_identity(
                &journal,
                "target",
                vec![row(3.0)],
                vec![metadata("t")],
                enc,
                legacy,
            );
        }
        write_voiceprints_with_identity(
            &journal,
            "source",
            vec![row(2.0)],
            vec![metadata("s")],
            source_setup.0,
            source_setup.1,
        );
        merge_voiceprints_with_encoder(
            &journal,
            "source",
            "target",
            &fallback_enc,
            LockOptions::default(),
        )
        .unwrap();
        assert_eq!(
            read_rows(&journal, "target").envelope.encoder.as_ref(),
            Some(expected),
            "{case}"
        );
    }
}

#[test]
fn voiceprint_merge_refuses_damaged_unrecognized_and_future_archives_with_or_without_source() {
    for damage in ["corrupt", "unrecognized", "future_version"] {
        for placement in ["source_only", "target_with_source", "target_without_source"] {
            let (_temp, journal) = temp_two_entities();
            if placement != "target_without_source" {
                write_voiceprints(&journal, "source", vec![row(2.0)], vec![metadata("s")]);
            }
            write_voiceprints(&journal, "target", vec![row(3.0)], vec![metadata("t")]);
            let victim = if placement == "source_only" {
                "source"
            } else {
                "target"
            };
            let victim_path = journal.join(format!("entities/{victim}/voiceprints.npz"));
            let damaged = match damage {
                "corrupt" => b"not a zip".to_vec(),
                "unrecognized" => {
                    rewrite_member(&fs::read(&victim_path).unwrap(), "future.npy", Some(b"x"))
                }
                "future_version" => rewrite_member(
                    &fs::read(&victim_path).unwrap(),
                    "envelope.npy",
                    Some(&envelope_npy(&test_encoder(), 2)),
                ),
                _ => unreachable!(),
            };
            fs::write(&victim_path, &damaged).unwrap();
            let target_path = journal.join("entities/target/voiceprints.npz");
            let before = fs::read(&target_path).unwrap();
            assert!(
                matches!(
                    preview_entity_merge(
                        &journal,
                        "source",
                        "target",
                        EntityMergeOptions::default()
                    ),
                    Err(EntityMergeError::Refused(_))
                ),
                "{damage}/{placement}: preview"
            );
            assert!(
                matches!(
                    merge_voiceprints(&journal, "source", "target"),
                    Err(EntityMergeError::Refused(_))
                ),
                "{damage}/{placement}: commit"
            );
            assert_eq!(
                fs::read(&target_path).unwrap(),
                before,
                "{damage}/{placement}"
            );
        }
    }
}

#[test]
fn voiceprint_merge_preview_commit_parity_for_missing_and_noop_archives() {
    for (case, src_key, tgt_key, expected) in [
        ("both_missing", None, None, (0, 0, 0)),
        (
            "missing_source_legacy_v0_target",
            None,
            Some("t"),
            (0, 0, 1),
        ),
        ("missing_target_valid_source", Some("s"), None, (1, 0, 1)),
        (
            "all_duplicate_legacy_v0_target",
            Some("shared"),
            Some("shared"),
            (0, 1, 1),
        ),
    ] {
        let (_temp, journal) = temp_two_entities();
        let target_path = journal.join("entities/target/voiceprints.npz");
        if let Some(k) = src_key {
            write_voiceprints(&journal, "source", vec![row(2.0)], vec![metadata(k)]);
        }
        let before = tgt_key.map(|k| {
            write_voiceprints(&journal, "target", vec![row(3.0)], vec![metadata(k)]);
            fs::read(&target_path).unwrap()
        });
        let preview =
            preview_entity_merge(&journal, "source", "target", EntityMergeOptions::default())
                .unwrap();
        let stats = merge_voiceprints(&journal, "source", "target").unwrap();
        assert_eq!(
            (preview.voiceprints_added, preview.voiceprints_target_total),
            (expected.0, expected.2),
            "{case}"
        );
        assert_eq!(
            (stats.added, stats.skipped_duplicate, stats.target_total),
            expected,
            "{case}"
        );
        match (before, expected.0) {
            (Some(bytes), 0) => assert_eq!(fs::read(&target_path).unwrap(), bytes, "{case}"),
            (None, 0) => assert!(!target_path.exists(), "{case}"),
            (None, 1) => {
                let unit = 1.0_f32 / (256.0_f32).sqrt();
                assert!(
                    read_rows(&journal, "target")
                        .embeddings
                        .iter()
                        .all(|v| (*v - unit).abs() < 1e-6),
                    "{case}"
                );
            }
            _ => unreachable!(),
        }
    }
}

/// Two people to merge. The one going is noted in two facets, once in a folder
/// with an older name. The survivor is noted in one of them, in two folders. A
/// bystander's note in a third facet is about the one going.
fn noted_in_three_facets() -> (tempfile::TempDir, PathBuf) {
    let (temp, journal) = temp_two_entities();
    let note = |text: &str| json!({"id":1,"content":text,"observed_at":1,"source_day":"20260102"});
    let about = |text: &str| {
        let mut row = note(text);
        row["relation"] = json!({"kind":"knows","target_entity_id":"source"});
        row
    };
    for (facet, folder, id, row) in [
        ("work", "source", "source", note("one")),
        ("work", "target", "target", note("two")),
        ("work", "target_old", "target", note("five")),
        ("home", "older_name", "source", note("three")),
        ("club", "bystander", "bystander", about("four")),
    ] {
        let dir = format!("facets/{facet}/entities/{folder}");
        write_rel(
            &journal,
            &format!("{dir}/entity.json"),
            &json!({"entity_id":id}).to_string(),
        );
        write_rel(
            &journal,
            &format!("{dir}/observations.jsonl"),
            &format!("{row}\n"),
        );
    }
    let _ = fs::remove_dir_all(journal.join("indexer/todo"));
    (temp, journal)
}

/// Whether what is queued for the index covers `rel`, by name or by a folder
/// above it, which the index reads whole.
fn queued(journal: &Path, rel: &str) -> bool {
    todo_path_keys(journal)
        .iter()
        .any(|key| rel == key || rel.starts_with(&format!("{key}/")))
}

/// Every notes file a merge of `noted_in_three_facets` removes, rewrites or
/// moves.
const MERGED_NOTES: [&str; 6] = [
    "facets/work/entities/source/observations.jsonl",
    "facets/work/entities/target/observations.jsonl",
    "facets/work/entities/target_old/observations.jsonl",
    "facets/home/entities/older_name/observations.jsonl",
    "facets/home/entities/target/observations.jsonl",
    "facets/club/entities/bystander/observations.jsonl",
];

fn missing_from_queue(journal: &Path) -> Vec<&'static str> {
    MERGED_NOTES
        .into_iter()
        .filter(|rel| !queued(journal, rel))
        .collect()
}

#[test]
fn a_merge_queues_every_notes_file_it_removed_rewrote_or_moved() {
    let (_temp, journal) = noted_in_three_facets();
    commit_entity_merge(&journal, "source", "target", EntityMergeOptions::default()).unwrap();
    assert_eq!(missing_from_queue(&journal), Vec::<&str>::new());
}

#[test]
fn a_merge_stopped_once_it_was_saved_is_queued_when_it_is_settled() {
    let (_temp, journal) = noted_in_three_facets();
    let activity = "facets/work/activities/20260102.jsonl";
    write_rel(
        &journal,
        activity,
        "{\"id\":\"a1\",\"active_entities\":[\"source\"]}\n",
    );
    commit_entity_merge_with_injector(
        &journal,
        "source",
        "target",
        EntityMergeOptions::default(),
        Some(&|phase, _| phase == "discovery cache"),
    )
    .unwrap_err();
    // The process stopped after the merge was saved and before it queued anything.
    fs::remove_dir_all(journal.join("indexer/todo")).unwrap();
    assert!(crate::entity_merge_recovery_pending(&journal));

    crate::recover_interrupted_entity_merge(&journal).unwrap();
    assert!(!crate::entity_merge_recovery_pending(&journal));
    let mut missing = missing_from_queue(&journal);
    if !queued(&journal, activity) {
        missing.push(activity);
    }
    assert_eq!(missing, Vec::<&str>::new());
}

/// The index can catch up with a merge that then fails.
#[test]
fn a_merge_put_back_is_queued_whole_again() {
    let (_temp, journal) = noted_in_three_facets();
    let before = facet_tree(&journal);
    let todo = journal.join("indexer/todo");
    commit_entity_merge_with_injector(
        &journal,
        "source",
        "target",
        EntityMergeOptions::default(),
        Some(&move |phase, _| {
            if phase == "audit" {
                fs::remove_dir_all(&todo).unwrap();
            }
            phase == "audit"
        }),
    )
    .unwrap_err();
    assert_eq!(facet_tree(&journal), before);
    assert_eq!(missing_from_queue(&journal), Vec::<&str>::new());
    assert!(
        solstone_core_indexer_todo::inspect(&journal)
            .unwrap()
            .keys
            .contains(&"@entity-search".to_owned())
    );
}

/// One saved question, as the journal keeps it.
fn question(query: &str, candidates: &[&str], more: Value) -> Value {
    let candidates: Vec<_> = candidates
        .iter()
        .map(|id| json!({"id": id, "name": id, "tier": 6, "score": 90.0}))
        .collect();
    let mut row = json!({
        "schema_version": 1, "ambiguity_id": crate::ambiguity_id(&format!("journal|{query}")),
        "scope": {"kind": "journal"}, "normalized_query": query, "original_query": query,
        "latest_query": query, "first_seen": "2026-01-01T00:00:00Z",
        "last_seen": "2026-01-01T00:00:00Z", "observed_tier": 6, "status": "open",
        "ranked_candidates": candidates, "origins": [{"lane": "speaker"}],
        "origin_keys": ["speaker"], "occurrence_count": 1, "audit": {"prior_choices": []},
    });
    let fields = row.as_object_mut().unwrap();
    fields.extend(more.as_object().unwrap().clone());
    row
}

#[test]
fn a_merge_carries_saved_answers_and_questions_to_the_survivor() {
    let brought_back = |keys: &[&str]| {
        let released: Vec<_> = keys
            .iter()
            .map(|key| {
                let reason = key.split(':').next().unwrap();
                json!({"reason": reason, "evidence_key": key, "at": "2026-01-01T00:00:00Z"})
            })
            .collect();
        json!({"review": {"suppression": null, "history": [], "released": released}})
    };
    let answered =
        |id: &str| json!({"status":"resolved","resolved_entity_id":id,"resolved_at":"2026-01-02"});
    let before = [
        question("al", &["alex", "bo"], answered("alex")),
        question("reed", &["bo", "alex", "river"], json!({})),
        question("swift", &["river", "alex"], answered("bo")),
        question(
            "sandy",
            &["alex", "bo"],
            brought_back(&["stale:alex,bo", "placeholder:alex"]),
        ),
        question("jo", &["bo"], json!({})),
        question("alx", &["alex"], {
            let mut chosen = answered("alex");
            chosen["review"] = json!({"suppression": null, "history": [], "released": [],
                "choice": {"kind":"automatic","reason":"typo","entity_id":"alex","at":"2026-01-02"}});
            chosen
        }),
    ];
    let seed = |text: &str| {
        let journal = voiceprint_journal();
        person(&journal, "alex", ALEX, &[]);
        person(&journal, "river", RIVER, &[]);
        person(&journal, "bo", "Bo Lane", &[]);
        let file = journal.join("entities/ambiguities.jsonl");
        fs::write(&file, text).unwrap();
        (journal, file)
    };
    let text: String = before.iter().map(|row| format!("{row}\n")).collect();

    let (journal, file) = seed(&text);
    commit_entity_merge(&journal, "alex", "river", EntityMergeOptions::default()).unwrap();
    let after = crate::read_ambiguities(&journal, solstone_core_journal_io::MalformedPolicy::Raise)
        .unwrap();
    let ids = |row: &Value| -> Vec<String> {
        row["ranked_candidates"]
            .as_array()
            .unwrap()
            .iter()
            .map(|candidate| candidate["id"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(after[0]["resolved_entity_id"], "river");
    assert_eq!(ids(&after[0]), ["river", "bo"]);
    assert_eq!(after[0]["ranked_candidates"][0]["name"], RIVER);
    assert_eq!(ids(&after[1]), ["bo", "river"]);
    assert_eq!(ids(&after[2]), ["river"]);
    assert_eq!(after[2]["resolved_entity_id"], "bo");
    let released = &after[3]["review"]["released"];
    assert_eq!(released[0]["evidence_key"], "stale:bo,river");
    assert_eq!(released[1]["evidence_key"], "placeholder:alex");
    assert_eq!(after[4], before[4]);
    assert_eq!(after[5]["review"]["choice"]["entity_id"], "river");
    assert!(fs::metadata(&file).unwrap().is_file());
    fs::remove_dir_all(journal).unwrap();

    // A merge that fails later leaves every answer as it was.
    let (journal, file) = seed(&text);
    commit_entity_merge_with_injector(
        &journal,
        "alex",
        "river",
        EntityMergeOptions::default(),
        Some(&|phase, _| phase == "audit"),
    )
    .unwrap_err();
    assert_eq!(fs::read_to_string(&file).unwrap(), text);
    fs::remove_dir_all(journal).unwrap();

    // Answers that can't be read don't stop a merge: they follow it when used.
    let damaged = format!("{text}{{broken\n");
    let (journal, file) = seed(&damaged);
    commit_entity_merge(&journal, "alex", "river", EntityMergeOptions::default()).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), damaged);
    fs::remove_dir_all(journal).unwrap();
}
