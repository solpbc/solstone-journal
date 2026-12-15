// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};
use solstone_core_entity::{EncoderIdentity, VoiceprintItem, ambiguity_id, save_voiceprints_batch};
use solstone_core_journal_io::SegmentLayout;
use solstone_core_npy::write_npy;
use solstone_core_speaker_resolve::resolve::{ResolveOutcome, resolve};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

static TEMP_SEQUENCE: AtomicUsize = AtomicUsize::new(0);

struct TempDir(PathBuf);
impl TempDir {
    fn new() -> Self {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "solstone-speaker-id-resolve-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("create temp");
        Self(path)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn f32_bytes(values: &[f32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}
fn i32_bytes(values: &[i32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}
fn embedding(x: f32, y: f32) -> Vec<f32> {
    let mut value = vec![0.0; 256];
    value[0] = x;
    value[1] = y;
    value
}
fn archive(members: Vec<(&str, Vec<u8>)>) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (name, bytes) in members {
        writer.start_file(name, options).expect("member");
        writer.write_all(&bytes).expect("bytes");
    }
    writer.finish().expect("archive").into_inner()
}

fn segment(root: &Path) -> PathBuf {
    let path = root.join("chronicle/20260808/mic/120000_300");
    fs::create_dir_all(path.join("talents")).expect("segment");
    path
}
fn entity(root: &Path, id: &str, name: &str, principal: bool) {
    entity_typed(root, id, name, "Person", principal);
}
fn entity_typed(root: &Path, id: &str, name: &str, entity_type: &str, principal: bool) {
    entity_flags(root, id, name, Some(entity_type), principal, false);
}
fn entity_flags(
    root: &Path,
    id: &str,
    name: &str,
    entity_type: Option<&str>,
    principal: bool,
    blocked: bool,
) {
    let path = root.join("entities").join(id);
    fs::create_dir_all(&path).expect("entity");
    let mut value = json!({"id": id, "name": name, "is_principal": principal});
    let object = value.as_object_mut().expect("entity object");
    if let Some(entity_type) = entity_type {
        object.insert("type".to_owned(), Value::String(entity_type.to_owned()));
    }
    if blocked {
        object.insert("blocked".to_owned(), Value::Bool(true));
    }
    fs::write(path.join("entity.json"), value.to_string()).expect("identity");
}
fn write_resolved_choice(root: &Path, query: &str, entity_id: &str) {
    let normalized = solstone_core_entity_matching::normalize_resolution_query(query);
    let row = json!({
        "schema_version": 1,
        "ambiguity_id": ambiguity_id(&format!("journal|{normalized}")),
        "scope": {"kind": "journal"},
        "normalized_query": normalized,
        "original_query": query,
        "latest_query": query,
        "first_seen": "2026-08-01T00:00:00Z",
        "last_seen": "2026-08-01T00:00:00Z",
        "observed_tier": 8,
        "status": "resolved",
        "resolved_entity_id": entity_id,
        "resolved_at": "2026-08-01T00:00:00Z",
        "ranked_candidates": [{
            "id": entity_id,
            "name": query,
            "tier": 8,
            "score": 90.0
        }],
        "origins": [{"lane": "test"}],
        "origin_keys": ["test"],
        "occurrence_count": 1,
        "audit": {"prior_choices": []}
    });
    let path = root.join("entities/ambiguities.jsonl");
    fs::create_dir_all(path.parent().expect("ambiguities parent")).expect("create entities");
    fs::write(&path, format!("{row}\n")).expect("write resolved choice");
}
fn owner(root: &Path) {
    write_owner_centroid(root, false);
}
fn owner_with_margin(root: &Path) {
    write_owner_centroid(root, true);
}
fn write_owner_centroid(root: &Path, with_margin: bool) {
    let centroid = embedding(1.0, 0.0);
    let mut members = vec![
        (
            "centroid.npy",
            write_npy("<f4", "(256,)", &f32_bytes(&centroid)),
        ),
        ("threshold.npy", write_npy("<f4", "()", &f32_bytes(&[0.43]))),
        ("cluster_size.npy", write_npy("<i4", "()", &i32_bytes(&[1]))),
    ];
    if with_margin {
        members.push(("margin.npy", write_npy("<f4", "()", &f32_bytes(&[0.05]))));
    }
    let bytes = archive(members);
    fs::write(root.join("entities/principal/owner_centroid.npz"), bytes).expect("owner centroid");
}
fn write_rival_voiceprint(root: &Path, entity_id: &str) {
    write_rival_row(root, entity_id, true);
}

/// One voiceprint row from an earlier segment, which named the rival when
/// `named` (a row only counts toward a centroid with that evidence).
fn write_rival_row(root: &Path, entity_id: &str, named: bool) {
    let earlier = root.join("chronicle/20260807/mic/110000_300/talents");
    fs::create_dir_all(&earlier).expect("create earlier segment");
    let evidence = if named {
        json!([{"entity_id": entity_id, "sources": ["speakers"]}])
    } else {
        json!([])
    };
    fs::write(
        earlier.join("speaker_labels.json"),
        json!({"labels": [], "candidate_evidence": evidence}).to_string(),
    )
    .expect("write earlier labels");
    let encoder = EncoderIdentity {
        id: "test".to_owned(),
        sha256: "0".repeat(64),
        width: 256,
    };
    save_voiceprints_batch(
        root,
        entity_id,
        &[VoiceprintItem {
            embedding: embedding(1.0, 0.0),
            metadata: json!({"stream": "mic", "stream_layout": "named", "day": "20260807",
                             "segment_key": "110000_300", "source": "mic_audio",
                             "sentence_id": 1, "added_at": 1}),
        }],
        &encoder,
    )
    .expect("write rival voiceprint");
}
/// One rival row in `voice`, from an earlier segment that named the rival,
/// whose line the owner labelled as the rival by hand when `hand_labelled`.
fn write_rival_row_in(root: &Path, entity_id: &str, voice: Vec<f32>, hand_labelled: bool) {
    let earlier = root.join("chronicle/20260807/mic/110000_300/talents");
    fs::create_dir_all(&earlier).expect("create earlier segment");
    let labels = if hand_labelled {
        json!([{"sentence_id": 1, "speaker": entity_id, "method": "user_assigned"}])
    } else {
        json!([{"sentence_id": 1, "speaker": entity_id, "method": "acoustic", "confidence":"high", "attribution_policy":2}])
    };
    fs::write(
        earlier.join("speaker_labels.json"),
        json!({"labels": labels,
               "candidate_evidence": [{"entity_id": entity_id, "sources": ["speakers"]}]})
        .to_string(),
    )
    .expect("write earlier labels");
    save_voiceprints_batch(
        root,
        entity_id,
        &[VoiceprintItem {
            embedding: voice,
            metadata: json!({"stream": "mic", "stream_layout": "named", "day": "20260807",
                             "segment_key": "110000_300", "source": "mic_audio",
                             "sentence_id": 1, "added_at": 1}),
        }],
        &EncoderIdentity {
            id: "test".to_owned(),
            sha256: "0".repeat(64),
            width: 256,
        },
    )
    .expect("write rival voiceprint");
}
fn resolve_statement(
    root: &Path,
    voice: Vec<f32>,
) -> solstone_core_speaker_resolve::resolve::ResolveOutput {
    let segment = segment(root);
    embeddings(&segment.join("mic_audio.npz"), &[1], &[voice]);
    let ResolveOutcome::Resolved(output) = resolve(
        root,
        "20260808",
        "mic",
        "120000_300",
        SegmentLayout::Named,
        true,
        1,
    )
    .expect("resolve") else {
        panic!("expected resolved");
    };
    *output
}
fn write_malformed_voiceprint(root: &Path, entity_id: &str) {
    fs::write(
        root.join("entities")
            .join(entity_id)
            .join("voiceprints.npz"),
        b"not-an-npz",
    )
    .expect("write malformed voiceprint");
}
fn embeddings(path: &Path, ids: &[i32], values: &[Vec<f32>]) {
    let flat = values.iter().flatten().copied().collect::<Vec<_>>();
    let bytes = archive(vec![
        (
            "embeddings.npy",
            write_npy(
                "<f4",
                &format!("({}, 256)", values.len()),
                &f32_bytes(&flat),
            ),
        ),
        (
            "statement_ids.npy",
            write_npy("<i4", &format!("({},)", ids.len()), &i32_bytes(ids)),
        ),
        (
            "encoder.npy",
            solstone_core_npy::write_npy(
                "<U22",
                "()",
                &"wespeaker-resnet34-256"
                    .chars()
                    .flat_map(|c| u32::from(c).to_le_bytes())
                    .collect::<Vec<_>>(),
            ),
        ),
    ]);
    fs::write(path, bytes).expect("embeddings");
}
fn seed_owner(root: &Path) {
    entity(root, "principal", "Principal", true);
    owner(root);
}
fn seed_owner_with_margin(root: &Path) {
    entity(root, "principal", "Principal", true);
    owner_with_margin(root);
}
fn resolve_owner_statement(root: &Path) -> solstone_core_speaker_resolve::resolve::ResolveOutput {
    let segment = segment(root);
    embeddings(&segment.join("mic_audio.npz"), &[1], &[embedding(1.0, 0.0)]);
    let outcome = resolve(
        root,
        "20260808",
        "mic",
        "120000_300",
        SegmentLayout::Named,
        true,
        1,
    )
    .expect("resolve");
    let ResolveOutcome::Resolved(output) = outcome else {
        panic!("expected resolved");
    };
    *output
}

/// Attributing one recording once read every identity in the journal five
/// times: for the owner (twice), the folder their voice is in, the people who
/// may be named, and the folders their voices are in.
#[test]
fn one_recording_is_attributed_from_one_read_of_the_people() {
    let temporary = TempDir::new();
    seed_owner(temporary.path());
    for index in 0..12 {
        let id = format!("person_{index}");
        entity(temporary.path(), &id, &id, false);
    }
    entity(temporary.path(), "rival", "Rival", false);
    write_rival_voiceprint(temporary.path(), "rival");
    let segment = segment(temporary.path());
    embeddings(
        &segment.join("mic_audio.npz"),
        &[1, 2],
        &[embedding(1.0, 0.0), embedding(0.0, 1.0)],
    );

    solstone_core_entity::reset_test_counters();
    let outcome = resolve(
        temporary.path(),
        "20260808",
        "mic",
        "120000_300",
        SegmentLayout::Named,
        true,
        1,
    )
    .expect("resolve");

    let ResolveOutcome::Resolved(output) = outcome else {
        panic!("expected resolved");
    };
    assert_eq!(output.source.as_deref(), Some("mic_audio"));
    assert_eq!(solstone_core_entity::entities_dir_listing_count(), 1);
}

#[test]
fn resolve_smoke_applies_owner_and_structural_layers() {
    let temporary = TempDir::new();
    let segment = segment(temporary.path());
    seed_owner(temporary.path());
    entity(temporary.path(), "alice", "Alice", false);
    embeddings(
        &segment.join("mic_audio.npz"),
        &[1, 2],
        &[embedding(1.0, 0.0), embedding(0.0, 1.0)],
    );
    fs::write(segment.join("talents/speakers.json"), "[\"Alice\"]").expect("speakers");
    let outcome = resolve(
        temporary.path(),
        "20260808",
        "mic",
        "120000_300",
        SegmentLayout::Named,
        true,
        1,
    )
    .expect("resolve");
    let ResolveOutcome::Resolved(output) = outcome else {
        panic!("expected resolved");
    };
    assert_eq!(output.source.as_deref(), Some("mic_audio"));
    assert_eq!(output.unmatched, [2]);
    assert_eq!(
        output
            .labels
            .iter()
            .map(|label| label.speaker.as_deref())
            .collect::<Vec<_>>(),
        [Some("principal"), None]
    );
    assert_eq!(output.metadata.candidate_evidence_gaps, None);
}

#[test]
fn a_segment_whose_words_name_only_the_owner_leaves_other_voices_unnamed() {
    let temporary = TempDir::new();
    let segment = segment(temporary.path());
    seed_owner(temporary.path());
    embeddings(
        &segment.join("mic_audio.npz"),
        &[1, 2],
        &[embedding(1.0, 0.0), embedding(0.0, 1.0)],
    );
    fs::write(segment.join("talents/speakers.json"), "[\"Principal\"]").expect("speakers");
    let outcome = resolve(
        temporary.path(),
        "20260808",
        "mic",
        "120000_300",
        SegmentLayout::Named,
        true,
        1,
    )
    .expect("resolve");
    let ResolveOutcome::Resolved(output) = outcome else {
        panic!("expected resolved");
    };
    assert_eq!(
        output
            .labels
            .iter()
            .map(|label| (label.speaker.as_deref(), label.method.as_deref()))
            .collect::<Vec<_>>(),
        [(Some("principal"), Some("owner_centroid")), (None, None)]
    );
    assert_eq!(output.unmatched, [2]);
}

#[test]
fn direct_record_reads_speech_instead_of_named_default_decoy() {
    let temporary = TempDir::new();
    let direct = temporary.path().join("chronicle/20260808/120000_300");
    let named = temporary
        .path()
        .join("chronicle/20260808/_default/120000_300");
    fs::create_dir_all(direct.join("talents")).unwrap();
    fs::create_dir_all(&named).unwrap();
    fs::write(named.join("mic_audio.npz"), b"unrelated named-layout data").unwrap();
    seed_owner(temporary.path());
    embeddings(&direct.join("mic_audio.npz"), &[1], &[embedding(1.0, 0.0)]);
    let outcome = resolve(
        temporary.path(),
        "20260808",
        "_default",
        "120000_300",
        SegmentLayout::Direct,
        true,
        1,
    )
    .expect("resolve direct-layout speech");
    let ResolveOutcome::Resolved(output) = outcome else {
        panic!("direct speech must not become an empty source result");
    };
    assert_eq!(output.labels.len(), 1);
    assert_eq!(output.labels[0].speaker.as_deref(), Some("principal"));
    assert_eq!(
        fs::read(named.join("mic_audio.npz")).unwrap(),
        b"unrelated named-layout data"
    );
}

#[test]
fn ac5_resolve_candidates_contain_only_admitted_person_names() {
    let temporary = TempDir::new();
    let segment = segment(temporary.path());
    seed_owner(temporary.path());
    entity(temporary.path(), "alice", "Alice", false);
    fs::create_dir_all(temporary.path().join("entities/tool")).expect("tool entity");
    fs::write(
        temporary.path().join("entities/tool/entity.json"),
        json!({"id": "tool", "name": "Terminal", "type": "Tool", "is_principal": false})
            .to_string(),
    )
    .expect("tool identity");
    embeddings(
        &segment.join("mic_audio.npz"),
        &[1, 2],
        &[embedding(1.0, 0.0), embedding(0.0, 1.0)],
    );
    let speakers_path = segment.join("talents/speakers.json");
    fs::write(&speakers_path, "[\"Alice\", \"Terminal\"]").expect("speakers");
    let speakers_before = fs::read(&speakers_path).expect("read speakers before resolve");
    let outcome = resolve(
        temporary.path(),
        "20260808",
        "mic",
        "120000_300",
        SegmentLayout::Named,
        true,
        1,
    )
    .expect("resolve");
    let ResolveOutcome::Resolved(output) = outcome else {
        panic!("expected resolved");
    };
    assert_eq!(
        fs::read(&speakers_path).expect("read speakers after resolve"),
        speakers_before,
        "resolve must not rewrite talents/speakers.json"
    );
    assert_eq!(output.candidates, ["Alice"]);
    assert!(
        !output
            .labels
            .iter()
            .any(|label| label.speaker.as_deref() == Some("tool"))
    );
}

#[test]
fn saved_choice_naming_a_blocked_entity_is_unmatched_without_rewriting_speakers() {
    let temporary = TempDir::new();
    let segment = segment(temporary.path());
    seed_owner(temporary.path());
    entity_flags(
        temporary.path(),
        "alice",
        "Alice",
        Some("Person"),
        false,
        true,
    );
    write_resolved_choice(temporary.path(), "Alice", "alice");
    embeddings(
        &segment.join("mic_audio.npz"),
        &[1, 2],
        &[embedding(1.0, 0.0), embedding(0.0, 1.0)],
    );
    let speakers_path = segment.join("talents/speakers.json");
    fs::write(&speakers_path, "[\"Alice\"]").expect("speakers");
    let speakers_before = fs::read(&speakers_path).expect("read speakers before resolve");
    let outcome = resolve(
        temporary.path(),
        "20260808",
        "mic",
        "120000_300",
        SegmentLayout::Named,
        true,
        1,
    )
    .expect("resolve");
    let ResolveOutcome::Resolved(output) = outcome else {
        panic!("expected resolved");
    };
    assert_eq!(
        fs::read(&speakers_path).expect("read speakers after resolve"),
        speakers_before,
        "resolve must not rewrite talents/speakers.json"
    );
    assert!(
        !output
            .candidates
            .iter()
            .any(|candidate| candidate == "Alice")
    );
    assert!(
        !output
            .labels
            .iter()
            .any(|label| label.speaker.as_deref() == Some("alice"))
    );
}

#[test]
fn ac7_unmatched_texts_follow_resolved_transcript_sentence_ids() {
    let temporary = TempDir::new();
    let segment = segment(temporary.path());
    seed_owner(temporary.path());
    embeddings(
        &segment.join("audio.npz"),
        &[5, 2],
        &[embedding(0.0, 1.0), embedding(0.0, 1.0)],
    );
    fs::write(segment.join("audio.jsonl"), "{\"schema\":1}\n{\"sentence_id\":5,\"text\":\"persisted five\"}\n{\"text\":\"positional two\"}\n").expect("transcript");
    let ResolveOutcome::Resolved(output) = resolve(
        temporary.path(),
        "20260808",
        "mic",
        "120000_300",
        SegmentLayout::Named,
        true,
        1,
    )
    .expect("resolve") else {
        panic!("expected resolved");
    };
    assert_eq!(output.unmatched, [5, 2]);
    assert_eq!(
        output.unmatched_texts.get(&5).map(String::as_str),
        Some("persisted five")
    );
    assert_eq!(
        output.unmatched_texts.get(&2).map(String::as_str),
        Some("positional two")
    );
}

#[test]
fn resolve_short_circuits_missing_owner_and_embeddings() {
    let temporary = TempDir::new();
    let _ = segment(temporary.path());
    assert_eq!(
        resolve(
            temporary.path(),
            "20260808",
            "mic",
            "120000_300",
            SegmentLayout::Named,
            true,
            1
        )
        .expect("resolve"),
        ResolveOutcome::IdentityInvalid
    );
    entity(temporary.path(), "principal", "Principal", true);
    assert_eq!(
        resolve(
            temporary.path(),
            "20260808",
            "mic",
            "120000_300",
            SegmentLayout::Named,
            true,
            1
        )
        .expect("resolve"),
        ResolveOutcome::NoOwnerCentroid
    );
    seed_owner(temporary.path());
    assert_eq!(
        resolve(
            temporary.path(),
            "20260808",
            "mic",
            "120000_300",
            SegmentLayout::Named,
            true,
            1
        )
        .expect("resolve"),
        ResolveOutcome::Empty { source: None }
    );
}

#[test]
fn resolve_zero_row_embeddings_are_empty_with_source() {
    let temporary = TempDir::new();
    let segment = segment(temporary.path());
    seed_owner(temporary.path());
    embeddings(&segment.join("mic_audio.npz"), &[], &[]);
    assert_eq!(
        resolve(
            temporary.path(),
            "20260808",
            "mic",
            "120000_300",
            SegmentLayout::Named,
            true,
            1
        )
        .expect("resolve"),
        ResolveOutcome::Empty {
            source: Some("mic_audio".to_owned())
        }
    );
}

#[test]
fn resolve_corrupt_embeddings_are_an_empty_source_result() {
    let temporary = TempDir::new();
    let segment = segment(temporary.path());
    seed_owner(temporary.path());
    fs::write(segment.join("mic_audio.npz"), b"not an npz archive").expect("corrupt sidecar");
    assert_eq!(
        resolve(
            temporary.path(),
            "20260808",
            "mic",
            "120000_300",
            SegmentLayout::Named,
            true,
            1
        )
        .expect("resolve"),
        ResolveOutcome::Empty {
            source: Some("mic_audio".to_owned())
        }
    );
}

#[test]
fn ac8_person_rival_declines_owner_margin_and_non_persons_do_not() {
    // A rival whose voice is close to the owner's, and a line that sounds as
    // much like one as the other.
    let person = TempDir::new();
    seed_owner_with_margin(person.path());
    entity_typed(person.path(), "rival", "Rival", "Person", false);
    write_rival_row_in(person.path(), "rival", embedding(0.4, 0.9165), false);
    let output = resolve_statement(person.path(), embedding(1.4, 0.9165));
    assert_eq!(output.labels[0].owner_margin_declined, Some(true));
    assert_ne!(output.labels[0].speaker.as_deref(), Some("principal"));

    for (id, name, entity_type, blocked) in [
        ("tool", "Terminal", Some("Tool"), false),
        ("blocked", "Blocked", Some("Person"), true),
        ("untyped", "Untyped", None, false),
    ] {
        let temporary = TempDir::new();
        seed_owner_with_margin(temporary.path());
        entity_flags(temporary.path(), id, name, entity_type, false, blocked);
        write_rival_voiceprint(temporary.path(), id);
        let output = resolve_owner_statement(temporary.path());
        assert_eq!(
            output.labels[0].speaker.as_deref(),
            Some("principal"),
            "{id} must not decline the owner claim"
        );
        assert_eq!(output.labels[0].owner_margin_declined, None);
        assert!(!output.metadata.voiceprint_versions.contains_key(id));
        assert!(!output.candidates.iter().any(|candidate| candidate == name));
        assert!(
            output
                .metadata
                .voiceprint_gaps
                .as_ref()
                .is_none_or(|gaps| !gaps.iter().any(|gap| gap.entity_id == id))
        );
    }
}

#[test]
fn a_person_whose_saved_voice_took_in_the_owners_speech_does_not_claim_the_owners_lines() {
    let temporary = TempDir::new();
    seed_owner_with_margin(temporary.path());
    entity_typed(temporary.path(), "rival", "Rival", "Person", false);
    write_rival_row_in(temporary.path(), "rival", embedding(1.0, 0.0), false);
    let output = resolve_owner_statement(temporary.path());
    assert_eq!(output.labels[0].speaker.as_deref(), Some("principal"));
    assert_eq!(output.labels[0].owner_margin_declined, None);

    // A line the owner labelled as that person by hand still counts for them.
    let labelled = TempDir::new();
    seed_owner_with_margin(labelled.path());
    entity_typed(labelled.path(), "rival", "Rival", "Person", false);
    write_rival_row_in(labelled.path(), "rival", embedding(1.0, 0.0), true);
    let output = resolve_owner_statement(labelled.path());
    assert_eq!(output.labels[0].owner_margin_declined, Some(true));
    assert_ne!(output.labels[0].speaker.as_deref(), Some("principal"));
}

#[test]
fn a_saved_voice_does_not_count_a_line_now_named_for_someone_else() {
    // The rival's saved voice holds one row, close to the owner's voice but
    // under its threshold, from a segment that named the rival. A line that
    // sounds as much like one as the other declines the owner's claim while
    // that row counts.
    let resolve_with_row_named = |line_speaker: &str| {
        let temporary = TempDir::new();
        seed_owner_with_margin(temporary.path());
        entity_typed(temporary.path(), "rival", "Rival", "Person", false);
        entity_typed(temporary.path(), "ryan", "Ryan", "Person", false);
        write_rival_row_in(temporary.path(), "rival", embedding(0.4, 0.9165), false);
        let labels = temporary
            .path()
            .join("chronicle/20260807/mic/110000_300/talents/speaker_labels.json");
        fs::write(
            &labels,
            json!({"labels": [{"sentence_id": 1, "speaker": line_speaker,
                               "confidence": "high", "method": "acoustic", "attribution_policy":2}],
                   "candidate_evidence": [{"entity_id": "rival", "sources": ["speakers"]}]})
            .to_string(),
        )
        .expect("rewrite earlier labels");
        resolve_statement(temporary.path(), embedding(1.4, 0.9165))
    };

    let still_theirs = resolve_with_row_named("rival");
    assert_eq!(still_theirs.labels[0].owner_margin_declined, Some(true));
    assert_ne!(still_theirs.labels[0].speaker.as_deref(), Some("principal"));

    // Once the journal names that line for another person, or for the owner,
    // the row no longer shapes the rival's voice.
    for someone_else in ["ryan", "principal"] {
        let output = resolve_with_row_named(someone_else);
        assert_eq!(
            output.labels[0].speaker.as_deref(),
            Some("principal"),
            "a line named {someone_else} must not keep the rival close"
        );
        assert_eq!(output.labels[0].owner_margin_declined, None);
    }
}

#[test]
fn a_rival_row_from_a_segment_that_named_no_one_does_not_decline_the_owner() {
    let temporary = TempDir::new();
    seed_owner_with_margin(temporary.path());
    entity_typed(temporary.path(), "rival", "Rival", "Person", false);
    write_rival_row(temporary.path(), "rival", false);
    let output = resolve_owner_statement(temporary.path());
    assert_eq!(output.labels[0].speaker.as_deref(), Some("principal"));
    assert_eq!(output.labels[0].owner_margin_declined, None);
}

#[test]
fn ac9_malformed_person_rival_still_loads_and_non_persons_do_not() {
    let person = TempDir::new();
    seed_owner_with_margin(person.path());
    entity_typed(person.path(), "rival", "Rival", "Person", false);
    write_malformed_voiceprint(person.path(), "rival");
    let output = resolve_owner_statement(person.path());
    assert!(
        output.labels[0].speaker.is_none() && output.labels[0].candidate.is_none(),
        "a known unreadable rival cannot supply a measured lead"
    );
    let gaps = output
        .metadata
        .voiceprint_gaps
        .expect("malformed Person rival is loaded");
    assert!(
        gaps.iter()
            .any(|gap| gap.entity_id == "rival" && gap.reason == "unreadable")
    );
    assert!(
        output.metadata.tested_voiceprints.is_empty(),
        "incomplete voiceprint gallery must never emit tested_voiceprints"
    );

    for (id, name, entity_type, blocked) in [
        ("tool", "Terminal", Some("Tool"), false),
        ("blocked", "Blocked", Some("Person"), true),
        ("untyped", "Untyped", None, false),
    ] {
        let temporary = TempDir::new();
        seed_owner_with_margin(temporary.path());
        entity_flags(temporary.path(), id, name, entity_type, false, blocked);
        write_malformed_voiceprint(temporary.path(), id);
        let output = resolve_owner_statement(temporary.path());
        assert_eq!(output.labels[0].speaker.as_deref(), Some("principal"));
        assert!(
            output
                .metadata
                .voiceprint_gaps
                .as_ref()
                .is_none_or(|gaps| !gaps.iter().any(|gap| gap.entity_id == id)),
            "{id} must not be loaded for a voiceprint gap"
        );
    }
}

#[test]
fn resolve_populates_tested_voiceprints_only_on_complete_transcript_bound_runs() {
    // 1. Unbound run (no mic_audio.jsonl -> source_sha256 is None) must keep
    // tested_voiceprints empty even when a usable rival voiceprint was scored.
    let unbound = TempDir::new();
    seed_owner_with_margin(unbound.path());
    entity_typed(unbound.path(), "rival", "Rival", "Person", false);
    write_rival_row_in(unbound.path(), "rival", embedding(0.0, 1.0), true);
    let unbound_out = resolve_statement(unbound.path(), embedding(-1.0, 0.0));
    assert!(unbound_out.metadata.source_sha256.is_none());
    assert!(
        unbound_out.metadata.tested_voiceprints.is_empty(),
        "unbound pre-transcript resolve must keep tested_voiceprints empty"
    );

    // 2. Complete, transcript-bound run (mic_audio.jsonl present, empty
    // voiceprint_gaps) records the usable centroid that Layer 3 scored.
    let bound = TempDir::new();
    seed_owner_with_margin(bound.path());
    entity_typed(bound.path(), "rival", "Rival", "Person", false);
    write_rival_row_in(bound.path(), "rival", embedding(0.0, 1.0), true);
    let seg = segment(bound.path());
    fs::write(
        seg.join("mic_audio.jsonl"),
        "{\"sentence_id\":1,\"speaker\":1,\"text\":\"Hello there.\"}\n",
    )
    .expect("write transcript");
    let bound_out = resolve_statement(bound.path(), embedding(-1.0, 0.0));
    assert!(bound_out.metadata.source_sha256.is_some());
    assert!(bound_out.metadata.voiceprint_gaps.is_none());
    assert_eq!(
        bound_out.metadata.tested_voiceprints,
        vec!["rival".to_owned()]
    );
}
