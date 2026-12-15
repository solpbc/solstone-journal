// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};
use solstone_core_entity::{
    EncoderIdentity, JournalEntity, VoiceprintItem, load_all_journal_entities,
    save_voiceprints_batch,
};
use solstone_core_speaker_resolve::layer1::Label;
use solstone_core_speaker_resolve::layer3::{Layer3Inputs, apply_acoustic_matching};
use solstone_core_speaker_resolve::voiceprint_centroid::VoiceprintCentroidCache;

static TEMP_SEQUENCE: AtomicUsize = AtomicUsize::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "solstone-speaker-id-layer3-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("create temporary journal");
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

fn embedding(x: f32, y: f32) -> Vec<f32> {
    let mut embedding = vec![0.0; 256];
    embedding[0] = x;
    embedding[1] = y;
    embedding
}

fn write_entity(root: &Path, id: &str, entity_type: Option<&str>, principal: bool) {
    let path = root.join("entities").join(id).join("entity.json");
    fs::create_dir_all(path.parent().expect("entity parent")).expect("create entity parent");
    let mut value = json!({"id": id, "name": id});
    let object = value.as_object_mut().expect("entity object");
    if let Some(entity_type) = entity_type {
        object.insert("type".to_owned(), Value::String(entity_type.to_owned()));
    }
    if principal {
        object.insert("is_principal".to_owned(), Value::Bool(true));
    }
    fs::write(path, value.to_string()).expect("write entity");
}

fn write_voiceprint(root: &Path, id: &str, embedding: Vec<f32>) {
    let encoder = EncoderIdentity {
        id: "test".to_owned(),
        sha256: "0".repeat(64),
        width: 256,
    };
    save_voiceprints_batch(
        root,
        id,
        &[VoiceprintItem {
            embedding,
            metadata: json!({"stream": "mic", "added_at": 0}),
        }],
        &encoder,
    )
    .expect("write voiceprint");
}

fn entities(root: &Path) -> Vec<JournalEntity> {
    load_all_journal_entities(root).expect("load entities")
}

fn labels(sentence_ids: &[i64]) -> BTreeMap<i64, Label> {
    sentence_ids
        .iter()
        .map(|sentence_id| {
            (
                *sentence_id,
                Label {
                    sentence_id: *sentence_id,
                    candidate: None,
                    speaker: None,
                    confidence: None,
                    method: None,
                    owner_margin_declined: None,
                    acoustic_margin_declined: None,
                },
            )
        })
        .collect()
}

fn run(
    temporary: &TempDir,
    labels: BTreeMap<i64, Label>,
    non_owner_sids: &[i64],
    candidate_entity_ids: &BTreeSet<String>,
    entities: &[JournalEntity],
    statements: &[(i64, Vec<f32>)],
    integer_speakers: &HashMap<i64, i64>,
) -> solstone_core_speaker_resolve::layer3::Layer3Result {
    apply_acoustic_matching(
        Layer3Inputs {
            labels,
            non_owner_sids,
            margin_declined_sids: &HashSet::new(),
            candidate_entity_ids,
            entities,
            journal_root: temporary.path(),
            stream: "mic",
            now_ms: 1,
            statements,
            integer_speakers,
        },
        &mut VoiceprintCentroidCache::default(),
        &mut Vec::new(),
    )
}

#[test]
fn ac3_empty_candidate_fallback_only_loads_person_voiceprints() {
    let temporary = TempDir::new();
    write_entity(temporary.path(), "person", Some("Person"), false);
    write_entity(temporary.path(), "tool", Some("Tool"), false);
    write_voiceprint(temporary.path(), "person", embedding(1.0, 0.0));
    write_voiceprint(temporary.path(), "tool", embedding(0.0, 1.0));
    let loaded_entities = entities(temporary.path());
    let result = run(
        &temporary,
        labels(&[1]),
        &[1],
        &BTreeSet::new(),
        &loaded_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::new(),
    );
    assert_eq!(result.labels[&1].speaker.as_deref(), Some("person"));
    assert!(result.voiceprint_versions.contains_key("person"));
    assert!(!result.voiceprint_versions.contains_key("tool"));
    assert_ne!(result.labels[&1].speaker.as_deref(), Some("tool"));
}

#[test]
fn ac13_acoustic_tiers_and_margin_follow_calibration() {
    let close = (1.0 - 0.99_f32.powi(2)).sqrt();
    let far = (1.0 - 0.3_f32.powi(2)).sqrt();

    let temporary = TempDir::new();
    write_entity(temporary.path(), "alpha", Some("Person"), false);
    write_entity(temporary.path(), "gamma", Some("Person"), false);
    write_voiceprint(temporary.path(), "alpha", embedding(1.0, 0.0));
    write_voiceprint(temporary.path(), "gamma", embedding(0.3, far));
    let loaded_entities = entities(temporary.path());
    let clear = run(
        &temporary,
        labels(&[1]),
        &[1],
        &BTreeSet::from(["alpha".to_owned()]),
        &loaded_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::new(),
    );
    assert_eq!(clear.labels[&1].confidence.as_deref(), Some("high"));

    let temporary = TempDir::new();
    write_entity(temporary.path(), "alpha", Some("Person"), false);
    write_entity(temporary.path(), "beta", Some("Person"), false);
    write_voiceprint(temporary.path(), "alpha", embedding(1.0, 0.0));
    write_voiceprint(temporary.path(), "beta", embedding(0.99, close));
    let loaded_entities = entities(temporary.path());
    let thin = run(
        &temporary,
        labels(&[1]),
        &[1],
        &BTreeSet::from(["alpha".to_owned(), "beta".to_owned()]),
        &loaded_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::new(),
    );
    assert_eq!(thin.labels[&1].confidence.as_deref(), Some("medium"));
    assert_eq!(thin.labels[&1].acoustic_margin_declined, Some(true));

    let temporary = TempDir::new();
    write_entity(temporary.path(), "gamma", Some("Person"), false);
    write_voiceprint(temporary.path(), "gamma", embedding(0.3, far));
    let loaded_entities = entities(temporary.path());
    let medium = run(
        &temporary,
        labels(&[1]),
        &[1],
        &BTreeSet::from(["gamma".to_owned()]),
        &loaded_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::new(),
    );
    assert_eq!(medium.labels[&1].confidence.as_deref(), Some("medium"));
    assert_eq!(medium.labels[&1].acoustic_margin_declined, None);
}

#[test]
fn medium_sentence_match_needs_the_margin_over_the_runner_up() {
    let temporary = TempDir::new();
    for (id, x) in [("gamma", 0.3_f32), ("delta", 0.28), ("epsilon", 0.24)] {
        write_entity(temporary.path(), id, Some("Person"), false);
        write_voiceprint(temporary.path(), id, embedding(x, (1.0 - x.powi(2)).sqrt()));
    }
    let loaded_entities = entities(temporary.path());

    let close = run(
        &temporary,
        labels(&[1]),
        &[1],
        &BTreeSet::from(["gamma".to_owned(), "delta".to_owned()]),
        &loaded_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::new(),
    );
    assert_eq!(close.labels[&1].speaker, None);
    assert_eq!(close.labels[&1].confidence, None);

    let temporary = TempDir::new();
    for (id, x) in [("gamma", 0.3_f32), ("epsilon", 0.24)] {
        write_entity(temporary.path(), id, Some("Person"), false);
        write_voiceprint(temporary.path(), id, embedding(x, (1.0 - x.powi(2)).sqrt()));
    }
    let loaded_entities = entities(temporary.path());
    let clear = run(
        &temporary,
        labels(&[1]),
        &[1],
        &BTreeSet::from(["gamma".to_owned(), "epsilon".to_owned()]),
        &loaded_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::new(),
    );
    assert_eq!(clear.labels[&1].speaker.as_deref(), Some("gamma"));
    assert_eq!(clear.labels[&1].confidence.as_deref(), Some("medium"));
}

#[test]
fn ac14_cluster_coverage_and_confidence_gates_defer_to_sentence_matching() {
    let temporary = TempDir::new();
    write_entity(temporary.path(), "alpha", Some("Person"), false);
    write_entity(temporary.path(), "beta", Some("Person"), false);
    write_voiceprint(temporary.path(), "alpha", embedding(1.0, 0.0));
    write_voiceprint(
        temporary.path(),
        "beta",
        embedding(0.25, (1.0 - 0.25_f32.powi(2)).sqrt()),
    );
    let loaded_entities = entities(temporary.path());

    let coverage = run(
        &temporary,
        labels(&[1, 2, 3]),
        &[1, 2, 3],
        &BTreeSet::from(["alpha".to_owned()]),
        &loaded_entities,
        &[
            (1, embedding(1.0, 0.0)),
            (2, embedding(1.0, 0.0)),
            (3, embedding(1.0, 0.0)),
        ],
        &HashMap::from([(1, 7)]),
    );
    assert_eq!(coverage.labels[&1].method.as_deref(), Some("acoustic"));

    let temporary = TempDir::new();
    write_entity(temporary.path(), "beta", Some("Person"), false);
    write_voiceprint(
        temporary.path(),
        "beta",
        embedding(0.25, (1.0 - 0.25_f32.powi(2)).sqrt()),
    );
    let loaded_entities = entities(temporary.path());
    let confidence = run(
        &temporary,
        labels(&[1]),
        &[1],
        &BTreeSet::from(["beta".to_owned()]),
        &loaded_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::from([(1, 7)]),
    );
    assert_eq!(confidence.labels[&1].method.as_deref(), Some("acoustic"));
    assert_eq!(confidence.labels[&1].confidence.as_deref(), Some("medium"));
}

#[test]
fn ac14_cluster_assignment_is_one_cluster_one_entity_and_drops_low_pair() {
    let temporary = TempDir::new();
    write_entity(temporary.path(), "alpha", Some("Person"), false);
    write_entity(temporary.path(), "beta", Some("Person"), false);
    write_voiceprint(temporary.path(), "alpha", embedding(1.0, 0.0));
    write_voiceprint(temporary.path(), "beta", embedding(0.0, 1.0));
    let loaded_entities = entities(temporary.path());
    let result = run(
        &temporary,
        labels(&[1, 2]),
        &[1, 2],
        &BTreeSet::from(["alpha".to_owned(), "beta".to_owned()]),
        &loaded_entities,
        &[
            (1, embedding(1.0, 0.0)),
            (2, embedding((1.0 - 0.1_f32.powi(2)).sqrt(), 0.1)),
        ],
        &HashMap::from([(1, 1), (2, 2)]),
    );
    assert_eq!(result.labels[&1].speaker.as_deref(), Some("alpha"));
    assert_eq!(
        result.labels[&1].method.as_deref(),
        Some("acoustic_cluster")
    );
    assert_eq!(result.labels[&2].method.as_deref(), Some("acoustic"));
}

#[test]
fn ac15_negative_and_zero_scores_never_become_sentence_matches() {
    let temporary = TempDir::new();
    write_entity(temporary.path(), "alpha", Some("Person"), false);
    write_entity(temporary.path(), "beta", Some("Person"), false);
    write_voiceprint(temporary.path(), "alpha", embedding(-1.0, 0.0));
    write_voiceprint(temporary.path(), "beta", embedding(0.0, 1.0));
    let loaded_entities = entities(temporary.path());
    let result = run(
        &temporary,
        labels(&[1]),
        &[1],
        &BTreeSet::from(["alpha".to_owned(), "beta".to_owned()]),
        &loaded_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::new(),
    );
    assert_eq!(result.labels[&1].speaker, None);
}

#[test]
fn ac16_exact_acoustic_ties_choose_the_lowest_entity_id() {
    let temporary = TempDir::new();
    write_entity(temporary.path(), "alpha", Some("Person"), false);
    write_entity(temporary.path(), "zeta", Some("Person"), false);
    write_voiceprint(temporary.path(), "alpha", embedding(1.0, 0.0));
    write_voiceprint(temporary.path(), "zeta", embedding(1.0, 0.0));
    let loaded_entities = entities(temporary.path());
    let result = run(
        &temporary,
        labels(&[1]),
        &[1],
        &BTreeSet::from(["alpha".to_owned(), "zeta".to_owned()]),
        &loaded_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::new(),
    );
    assert_eq!(result.labels[&1].speaker.as_deref(), Some("alpha"));
}

#[test]
fn voiceprint_versions_include_unusable_centroids() {
    let temporary = TempDir::new();
    write_entity(temporary.path(), "zero", Some("Person"), false);
    write_voiceprint(temporary.path(), "zero", vec![0.0; 256]);
    let loaded_entities = entities(temporary.path());
    let result = run(
        &temporary,
        labels(&[1]),
        &[1],
        &BTreeSet::new(),
        &loaded_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::new(),
    );
    assert_eq!(result.voiceprint_versions.get("zero"), Some(&1));
    assert!(
        result.tested_voiceprints.is_empty(),
        "unusable centroid must stay out of tested_voiceprints"
    );
    assert_eq!(result.labels[&1].speaker, None);
}

#[test]
fn tested_voiceprints_tracks_only_actually_compared_usable_centroids() {
    // 1. Usable centroid compared against an unresolved utterance is recorded;
    // unusable centroid alongside it is excluded.
    let temporary = TempDir::new();
    write_entity(temporary.path(), "usable", Some("Person"), false);
    write_entity(temporary.path(), "unusable", Some("Person"), false);
    write_voiceprint(temporary.path(), "usable", embedding(0.0, 1.0));
    write_voiceprint(temporary.path(), "unusable", vec![0.0; 256]);
    let loaded_entities = entities(temporary.path());
    let result = run(
        &temporary,
        labels(&[1]),
        &[1],
        &BTreeSet::new(),
        &loaded_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::new(),
    );
    assert_eq!(result.tested_voiceprints, vec!["usable".to_owned()]);
    assert_eq!(result.voiceprint_versions.get("unusable"), Some(&1));

    // 2. Un-enrolled structural early-return does NOT stamp an unrelated
    // enrolled centroid that was never compared against any utterance.
    let early = TempDir::new();
    write_entity(early.path(), "guest", Some("Person"), false);
    write_entity(early.path(), "bystander", Some("Person"), false);
    write_voiceprint(early.path(), "bystander", embedding(0.0, 1.0));
    let early_entities = entities(early.path());
    let mut structural = labels(&[1]);
    let row = structural.get_mut(&1).expect("label");
    row.speaker = Some("guest".to_owned());
    row.method = Some("structural_single_speaker".to_owned());
    let early_result = run(
        &early,
        structural,
        &[1],
        &BTreeSet::from(["guest".to_owned(), "bystander".to_owned()]),
        &early_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::from([(1, 1)]),
    );
    assert_eq!(early_result.labels[&1].speaker.as_deref(), Some("guest"));
    assert!(
        early_result.tested_voiceprints.is_empty(),
        "uncompared centroid must not appear in tested_voiceprints on early return"
    );
}

#[test]
fn empty_unresolved_short_circuits_before_voiceprint_loading() {
    let temporary = TempDir::new();
    write_entity(temporary.path(), "person", Some("Person"), false);
    write_voiceprint(temporary.path(), "person", embedding(1.0, 0.0));
    let loaded_entities = entities(temporary.path());
    let mut resolved_labels = labels(&[1]);
    resolved_labels.get_mut(&1).expect("label").speaker = Some("already".to_owned());
    let result = run(
        &temporary,
        resolved_labels,
        &[1],
        &BTreeSet::new(),
        &loaded_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::new(),
    );
    assert!(result.voiceprint_versions.is_empty());
}

#[test]
fn a_segment_that_named_no_one_names_only_a_clear_match_and_never_at_high() {
    let temporary = TempDir::new();
    write_entity(temporary.path(), "alpha", Some("Person"), false);
    write_entity(temporary.path(), "beta", Some("Person"), false);
    write_voiceprint(temporary.path(), "alpha", embedding(1.0, 0.0));
    write_voiceprint(
        temporary.path(),
        "beta",
        embedding(0.5, (1.0 - 0.5_f32.powi(2)).sqrt()),
    );
    let loaded_entities = entities(temporary.path());

    let clear = run(
        &temporary,
        labels(&[1]),
        &[1],
        &BTreeSet::new(),
        &loaded_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::new(),
    );
    assert_eq!(clear.labels[&1].speaker.as_deref(), Some("alpha"));
    assert_eq!(clear.labels[&1].confidence.as_deref(), Some("medium"));

    // 0.92 to alpha against 0.80 to beta: a lead that names someone when the
    // segment named them, but not against the whole library.
    let thin = embedding(0.92, (1.0 - 0.92_f32.powi(2)).sqrt());
    let unnamed = run(
        &temporary,
        labels(&[1]),
        &[1],
        &BTreeSet::new(),
        &loaded_entities,
        &[(1, thin.clone())],
        &HashMap::new(),
    );
    assert_eq!(unnamed.labels[&1].speaker, None);

    let named = run(
        &temporary,
        labels(&[1]),
        &[1],
        &BTreeSet::from(["alpha".to_owned(), "beta".to_owned()]),
        &loaded_entities,
        &[(1, thin)],
        &HashMap::new(),
    );
    assert_eq!(named.labels[&1].speaker.as_deref(), Some("alpha"));
    assert_eq!(named.labels[&1].confidence.as_deref(), Some("high"));
}

#[test]
fn a_cluster_in_a_segment_that_named_no_one_needs_the_wider_lead() {
    let temporary = TempDir::new();
    write_entity(temporary.path(), "alpha", Some("Person"), false);
    write_entity(temporary.path(), "beta", Some("Person"), false);
    write_voiceprint(temporary.path(), "alpha", embedding(1.0, 0.0));
    write_voiceprint(
        temporary.path(),
        "beta",
        embedding(0.5, (1.0 - 0.5_f32.powi(2)).sqrt()),
    );
    let loaded_entities = entities(temporary.path());
    let thin = embedding(0.92, (1.0 - 0.92_f32.powi(2)).sqrt());
    let statements = [(1, thin.clone()), (2, thin)];
    let clusters = HashMap::from([(1, 4), (2, 4)]);

    let unnamed = run(
        &temporary,
        labels(&[1, 2]),
        &[1, 2],
        &BTreeSet::new(),
        &loaded_entities,
        &statements,
        &clusters,
    );
    assert_eq!(unnamed.labels[&1].speaker, None);
    assert_eq!(unnamed.labels[&2].speaker, None);

    let clear = run(
        &temporary,
        labels(&[1, 2]),
        &[1, 2],
        &BTreeSet::new(),
        &loaded_entities,
        &[(1, embedding(1.0, 0.0)), (2, embedding(1.0, 0.0))],
        &clusters,
    );
    assert_eq!(clear.labels[&1].speaker.as_deref(), Some("alpha"));
    assert_eq!(clear.labels[&1].method.as_deref(), Some("acoustic_cluster"));
    assert_eq!(clear.labels[&1].confidence.as_deref(), Some("medium"));
}

fn structural(sentence_ids: &[i64], entity_id: &str) -> BTreeMap<i64, Label> {
    let mut out = labels(sentence_ids);
    for label in out.values_mut() {
        label.speaker = Some(entity_id.to_owned());
        label.confidence = Some("high".to_owned());
        label.method = Some("structural_single_speaker".to_owned());
    }
    out
}

#[test]
fn a_named_person_does_not_get_a_voice_that_sounds_more_like_someone_unnamed() {
    let temporary = TempDir::new();
    write_entity(temporary.path(), "alpha", Some("Person"), false);
    write_entity(temporary.path(), "beta", Some("Person"), false);
    write_voiceprint(temporary.path(), "alpha", embedding(1.0, 0.0));
    write_voiceprint(temporary.path(), "beta", embedding(0.0, 1.0));
    let loaded_entities = entities(temporary.path());
    let near_beta = embedding(0.5, (1.0 - 0.5_f32.powi(2)).sqrt());

    let sentence = run(
        &temporary,
        labels(&[1]),
        &[1],
        &BTreeSet::from(["alpha".to_owned()]),
        &loaded_entities,
        &[(1, near_beta.clone())],
        &HashMap::new(),
    );
    assert_eq!(sentence.labels[&1].speaker, None);

    let cluster = run(
        &temporary,
        labels(&[1, 2]),
        &[1, 2],
        &BTreeSet::from(["alpha".to_owned()]),
        &loaded_entities,
        &[(1, near_beta.clone()), (2, near_beta)],
        &HashMap::from([(1, 3), (2, 3)]),
    );
    assert_eq!(cluster.labels[&1].speaker, None);
    assert_eq!(cluster.labels[&2].speaker, None);
}

#[test]
fn a_lone_named_person_stays_high_only_with_a_lead_over_unnamed_voices() {
    let temporary = TempDir::new();
    write_entity(temporary.path(), "alpha", Some("Person"), false);
    write_entity(temporary.path(), "beta", Some("Person"), false);
    write_voiceprint(temporary.path(), "alpha", embedding(1.0, 0.0));
    write_voiceprint(
        temporary.path(),
        "beta",
        embedding(0.97, (1.0 - 0.97_f32.powi(2)).sqrt()),
    );
    let loaded_entities = entities(temporary.path());
    let result = run(
        &temporary,
        labels(&[1]),
        &[1],
        &BTreeSet::from(["alpha".to_owned()]),
        &loaded_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::new(),
    );
    assert_eq!(result.labels[&1].speaker.as_deref(), Some("alpha"));
    assert_eq!(result.labels[&1].confidence.as_deref(), Some("medium"));
}

#[test]
fn a_single_named_speaker_keeps_the_name_only_on_lines_that_sound_like_them() {
    let temporary = TempDir::new();
    write_entity(temporary.path(), "alpha", Some("Person"), false);
    write_entity(temporary.path(), "beta", Some("Person"), false);
    write_voiceprint(temporary.path(), "alpha", embedding(1.0, 0.0));
    write_voiceprint(temporary.path(), "beta", embedding(0.0, 1.0));
    let loaded_entities = entities(temporary.path());
    let mut far = vec![0.0; 256];
    far[2] = 1.0;
    let result = run(
        &temporary,
        structural(&[1, 2, 3], "alpha"),
        &[1, 2, 3],
        &BTreeSet::from(["alpha".to_owned()]),
        &loaded_entities,
        &[
            (1, embedding(1.0, 0.0)),
            (2, embedding(0.3, (1.0 - 0.3_f32.powi(2)).sqrt())),
            (3, far),
        ],
        &HashMap::new(),
    );
    assert_eq!(result.labels[&1].speaker.as_deref(), Some("alpha"));
    assert_eq!(result.labels[&1].confidence.as_deref(), Some("high"));
    assert_eq!(result.labels[&1].method.as_deref(), Some("acoustic"));
    assert_eq!(result.labels[&1].acoustic_margin_declined, None);
    // Sounds more like beta, who was not named: no name.
    assert_eq!(result.labels[&2].speaker, None);
    // Sounds like no one the journal knows: no name.
    assert_eq!(result.labels[&3].speaker, None);
}

#[test]
fn voiceprint_confirmed_structural_labels_resolve_in_voice_names_with_discrete_bands() {
    use solstone_core_transcripts::VoiceNames;

    let temporary = TempDir::new();
    write_entity(temporary.path(), "alpha", Some("Person"), false);
    write_entity(temporary.path(), "beta", Some("Person"), false);
    write_entity(temporary.path(), "newcomer", Some("Person"), false);
    write_voiceprint(temporary.path(), "alpha", embedding(1.0, 0.0));
    write_voiceprint(
        temporary.path(),
        "beta",
        embedding(0.97, (1.0 - 0.97_f32.powi(2)).sqrt()),
    );
    let loaded_entities = entities(temporary.path());

    // High match against close rival beta (0.97, lead 0.03 < ACOUSTIC_MARGIN_MIN)
    // upgrades structural_single_speaker and structural_setting to acoustic/medium.
    let mut clear_labels = structural(&[1, 2], "alpha");
    clear_labels.get_mut(&2).unwrap().method = Some("structural_setting".to_owned());
    let clear = apply_acoustic_matching(
        Layer3Inputs {
            labels: clear_labels,
            non_owner_sids: &[1, 2],
            margin_declined_sids: &HashSet::from([2]),
            candidate_entity_ids: &BTreeSet::from(["alpha".to_owned()]),
            entities: &loaded_entities,
            journal_root: temporary.path(),
            stream: "mic",
            now_ms: 1,
            statements: &[(1, embedding(1.0, 0.0)), (2, embedding(1.0, 0.0))],
            integer_speakers: &HashMap::new(),
        },
        &mut VoiceprintCentroidCache::default(),
        &mut Vec::new(),
    );
    // Against rival beta at 0.97, lead is 0.03 < ACOUSTIC_MARGIN_MIN -> medium + acoustic_margin_declined.
    assert_eq!(clear.labels[&1].speaker.as_deref(), Some("alpha"));
    assert_eq!(clear.labels[&1].method.as_deref(), Some("acoustic"));
    assert_eq!(clear.labels[&1].confidence.as_deref(), Some("medium"));
    assert_eq!(clear.labels[&1].acoustic_margin_declined, Some(true));
    assert_eq!(clear.labels[&1].owner_margin_declined, None);
    // Line 2 also had owner_margin_declined -> stays medium with both flags recorded.
    assert_eq!(clear.labels[&2].speaker.as_deref(), Some("alpha"));
    assert_eq!(clear.labels[&2].method.as_deref(), Some("acoustic"));
    assert_eq!(clear.labels[&2].confidence.as_deref(), Some("medium"));
    assert_eq!(clear.labels[&2].owner_margin_declined, Some(true));
    assert_eq!(clear.labels[&2].acoustic_margin_declined, Some(true));

    // Medium-band match with clear margin vs without margin.
    let medium_temp = TempDir::new();
    for (id, x) in [("gamma", 0.30_f32), ("delta", 0.28), ("epsilon", 0.20)] {
        write_entity(medium_temp.path(), id, Some("Person"), false);
        write_voiceprint(
            medium_temp.path(),
            id,
            embedding(x, (1.0 - x.powi(2)).sqrt()),
        );
    }
    let medium_entities = entities(medium_temp.path());
    // With close rival delta (0.30 vs 0.28, lead 0.02 < 0.05): cleared.
    let close = run(
        &medium_temp,
        structural(&[1], "gamma"),
        &[1],
        &BTreeSet::from(["gamma".to_owned(), "delta".to_owned()]),
        &medium_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::new(),
    );
    assert_eq!(close.labels[&1].speaker, None);
    assert_eq!(close.labels[&1].method, None);

    // Without close rival (gamma 0.30 vs epsilon 0.20, lead 0.10 >= 0.05): acoustic/medium.
    let clear_medium_temp = TempDir::new();
    for (id, x) in [("gamma", 0.30_f32), ("epsilon", 0.20)] {
        write_entity(clear_medium_temp.path(), id, Some("Person"), false);
        write_voiceprint(
            clear_medium_temp.path(),
            id,
            embedding(x, (1.0 - x.powi(2)).sqrt()),
        );
    }
    let clear_medium_entities = entities(clear_medium_temp.path());
    let clear_medium = run(
        &clear_medium_temp,
        structural(&[1], "gamma"),
        &[1],
        &BTreeSet::from(["gamma".to_owned()]),
        &clear_medium_entities,
        &[(1, embedding(1.0, 0.0))],
        &HashMap::new(),
    );
    assert_eq!(clear_medium.labels[&1].speaker.as_deref(), Some("gamma"));
    assert_eq!(clear_medium.labels[&1].method.as_deref(), Some("acoustic"));
    assert_eq!(
        clear_medium.labels[&1].confidence.as_deref(),
        Some("medium")
    );
    assert_eq!(clear_medium.labels[&1].acoustic_margin_declined, None);

    // Unconfirmed structural label (no voiceprint) stays structural_single_speaker.
    let unconfirmed = run(
        &temporary,
        structural(&[1], "newcomer"),
        &[1],
        &BTreeSet::from(["newcomer".to_owned()]),
        &loaded_entities,
        &[(1, embedding(0.0, 1.0))],
        &HashMap::from([(1, 0)]),
    );
    assert_eq!(unconfirmed.labels[&1].speaker.as_deref(), Some("newcomer"));
    assert_eq!(
        unconfirmed.labels[&1].method.as_deref(),
        Some("structural_single_speaker")
    );

    // Only a policy-qualified high is an asserted voice downstream.
    let voices = VoiceNames {
        principal: "owner".to_owned(),
        owner_voice_confirmed: true,
        people: BTreeMap::from([
            ("alpha".to_owned(), "Alpha".to_owned()),
            ("gamma".to_owned(), "Gamma".to_owned()),
            ("newcomer".to_owned(), "Newcomer".to_owned()),
        ]),
        owner_name: None,
    };
    let row = |label: &Label| {
        json!({
            "speaker": label.speaker,
            "method": label.method,
            "confidence": label.confidence,
        })
        .as_object()
        .unwrap()
        .clone()
    };
    assert_eq!(voices.name_for(&row(&clear.labels[&1])), None);
    assert_eq!(voices.name_for(&row(&clear_medium.labels[&1])), None);
    let qualified =
        json!({"speaker":"alpha","method":"acoustic","confidence":"high","attribution_policy":2});
    assert_eq!(
        voices.name_for(qualified.as_object().unwrap()).as_deref(),
        Some("Alpha")
    );
    assert_eq!(voices.name_for(&row(&unconfirmed.labels[&1])), None);
}

#[test]
fn a_single_named_speaker_without_a_voiceprint_names_only_the_largest_voice() {
    let temporary = TempDir::new();
    write_entity(temporary.path(), "newcomer", Some("Person"), false);
    let loaded_entities = entities(temporary.path());
    let statements = [
        (1, embedding(1.0, 0.0)),
        (2, embedding(1.0, 0.0)),
        (3, embedding(0.0, 1.0)),
    ];

    let clustered = run(
        &temporary,
        structural(&[1, 2, 3], "newcomer"),
        &[1, 2, 3],
        &BTreeSet::from(["newcomer".to_owned()]),
        &loaded_entities,
        &statements,
        &HashMap::from([(1, 0), (2, 0), (3, 1)]),
    );
    assert_eq!(clustered.labels[&1].speaker.as_deref(), Some("newcomer"));
    assert_eq!(clustered.labels[&2].speaker.as_deref(), Some("newcomer"));
    assert_eq!(clustered.labels[&3].speaker, None);

    let tied = run(
        &temporary,
        structural(&[1, 3], "newcomer"),
        &[1, 3],
        &BTreeSet::from(["newcomer".to_owned()]),
        &loaded_entities,
        &statements,
        &HashMap::from([(1, 0), (3, 1)]),
    );
    assert_eq!(tied.labels[&1].speaker, None);
    assert_eq!(tied.labels[&3].speaker, None);

    let undiarized = run(
        &temporary,
        structural(&[1, 2], "newcomer"),
        &[1, 2],
        &BTreeSet::from(["newcomer".to_owned()]),
        &loaded_entities,
        &statements,
        &HashMap::new(),
    );
    assert_eq!(undiarized.labels[&1].speaker.as_deref(), Some("newcomer"));
    assert_eq!(undiarized.labels[&1].confidence.as_deref(), Some("medium"));
}
