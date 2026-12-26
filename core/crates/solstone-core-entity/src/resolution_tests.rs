// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use solstone_core_entity_matching::{EntityNameCandidate, MatchTier, find_matching_entity};

use crate::resolution::collect_low_confidence_candidates;
use crate::{
    AmbiguityChoiceEntity, AmbiguityChoiceRequest, EntityResolutionEntity, EntityResolutionError,
    EntityResolutionOutcome, record_ambiguity_choice, record_entity_resolution,
    record_entity_resolution_from_name_evidence, resolve_activity_name,
};

static NEXT_TEMP_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> Self {
        let sequence = NEXT_TEMP_DIR.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "solstone-core-entity-resolution-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn corrupt_store_rows_fail_before_the_empty_entities_check() {
    let temporary = TempDir::new();
    let ambiguities = temporary.path().join("entities/ambiguities.jsonl");
    fs::create_dir_all(ambiguities.parent().unwrap()).unwrap();
    fs::write(&ambiguities, "{not valid json}\n").unwrap();

    let result = resolve(
        temporary.path(),
        "Sarah",
        &[],
        journal_scope(),
        origin("first"),
        false,
    );

    assert!(matches!(result, Err(EntityResolutionError::Read(_))));
}

#[test]
fn resolved_choices_fail_loudly_when_absent_or_blocked() {
    let absent_root = TempDir::new();
    let available = vec![entity(Some("sarah_lee"), "Sarah Lee", false)];
    choose_sarah_lee(absent_root.path(), &available);
    let absent = resolve(
        absent_root.path(),
        "Sarah",
        &[entity(Some("sarah_connor"), "Sarah Connor", false)],
        journal_scope(),
        origin("absent"),
        false,
    );
    assert!(matches!(
        absent,
        Err(EntityResolutionError::ResolvedChoiceEntityAbsent { entity_id, .. })
            if entity_id == "sarah_lee"
    ));

    let blocked_root = TempDir::new();
    choose_sarah_lee(blocked_root.path(), &available);
    let blocked = resolve(
        blocked_root.path(),
        "Sarah",
        &[entity(Some("sarah_lee"), "Sarah Lee", true)],
        journal_scope(),
        origin("blocked"),
        false,
    );
    assert!(matches!(
        blocked,
        Err(EntityResolutionError::ResolvedChoiceEntityBlocked { entity_id, .. })
            if entity_id == "sarah_lee"
    ));
}

fn write_person(root: &Path, id: &str, name: &str, blocked: bool) {
    let folder = root.join("entities").join(id);
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("entity.json"),
        json!({"id":id,"name":name,"type":"Person","blocked":blocked,
            "created_at":"2026-11-11T23:40:53.628529Z"})
        .to_string(),
    )
    .unwrap();
}

fn answer_in_facet(root: &Path, facet: &str, query: &str, people: &[EntityResolutionEntity]) {
    let scope = json!({"kind":"facet","facet":facet});
    let asked = resolve(root, query, people, scope.clone(), origin("speaker"), false).unwrap();
    assert_eq!(asked.outcome, EntityResolutionOutcome::Ambiguous);
    let chosen = people[0].id.clone().unwrap();
    record_ambiguity_choice(
        root,
        &AmbiguityChoiceRequest {
            scope,
            query: query.to_owned(),
            entity_id: chosen.clone(),
            origin: None,
        },
        &[AmbiguityChoiceEntity {
            id: chosen,
            blocked: false,
        }],
    )
    .unwrap();
}

/// The journal asks "is Benvolio Benvolio Montague?" from a named speaker, and
/// the owner says yes. A later activity that names "Benvolio" on a day whose
/// text detected only the bare name must still be written, under the person.
#[test]
fn an_answered_name_in_an_activity_is_the_person_the_owner_chose() {
    let journal = TempDir::new();
    let root = journal.path();
    write_person(root, "benvolio_montague", "Benvolio Montague", false);
    let people = [entity(
        Some("benvolio_montague"),
        "Benvolio Montague",
        false,
    )];
    answer_in_facet(root, "work", "Benvolio", &people);
    let detected = [entity(Some("benvolio"), "Benvolio", false)];

    // What every activity writer did before: the whole write failed.
    assert!(matches!(
        resolve(
            root,
            "Benvolio",
            &detected,
            json!({"kind":"facet","facet":"work"}),
            origin("participation"),
            false,
        ),
        Err(EntityResolutionError::ResolvedChoiceEntityAbsent { .. })
    ));
    for detected in [&detected[..], &[]] {
        assert_eq!(
            resolve_activity_name(
                root,
                "Benvolio",
                detected,
                "work",
                origin("participation"),
                90.0
            )
            .unwrap()
            .as_deref(),
            Some("benvolio_montague")
        );
    }
    // The answer was given in one facet, and holds only there.
    assert_eq!(
        resolve_activity_name(
            root,
            "Benvolio",
            &detected,
            "home",
            origin("participation"),
            90.0
        )
        .unwrap()
        .as_deref(),
        Some("benvolio")
    );
    // A name nobody answered for resolves as it always did.
    assert_eq!(
        resolve_activity_name(root, "Rosaline", &detected, "work", origin("other"), 90.0).unwrap(),
        None
    );
}

#[test]
fn an_answer_naming_someone_gone_or_hidden_links_the_name_to_no_one() {
    for hidden in [false, true] {
        let journal = TempDir::new();
        let root = journal.path();
        let people = [entity(
            Some("benvolio_montague"),
            "Benvolio Montague",
            false,
        )];
        answer_in_facet(root, "work", "Benvolio", &people);
        if hidden {
            write_person(root, "benvolio_montague", "Benvolio Montague", true);
        }
        let detected = [entity(Some("benvolio"), "Benvolio", false)];
        assert_eq!(
            resolve_activity_name(
                root,
                "Benvolio",
                &detected,
                "work",
                origin("participation"),
                90.0
            )
            .unwrap(),
            None,
            "hidden={hidden}"
        );
    }
}

/// The owner said Benvolio is Benvolio Montague, who was merged or deleted
/// since. What the day detected never decides it.
#[test]
fn an_answered_name_follows_the_person_through_merges() {
    let merged = |into: &str| json!({"state":"merged","dir":"x","successor":into});
    let deleted = json!({"state":"deleted","dir":"x"});
    let answered = "benvolio_montague";
    for (case, ids, river, expected) in [
        (
            "merged",
            json!({answered: merged("river")}),
            Some(false),
            Some("river"),
        ),
        (
            "merged twice",
            json!({answered: merged("romeo"), "romeo": merged("river")}),
            Some(false),
            Some("river"),
        ),
        (
            "into someone hidden",
            json!({answered: merged("river")}),
            Some(true),
            None,
        ),
        (
            "into someone deleted",
            json!({answered: merged("river"), "river": deleted}),
            None,
            None,
        ),
        ("the record can't be read", Value::Null, Some(false), None),
        // The journal never held the person: only the day's own detection counts.
        ("never held", json!({}), None, Some(answered)),
    ] {
        let journal = TempDir::new();
        let root = journal.path();
        answer_in_facet(
            root,
            "work",
            "Benvolio",
            &[entity(Some(answered), "Benvolio Montague", false)],
        );
        if let Some(hidden) = river {
            write_person(root, "river", "River Swift", hidden);
        }
        fs::create_dir_all(root.join("entities")).unwrap();
        let record = if ids.is_null() {
            "{not json".to_owned()
        } else {
            json!({"ids": ids}).to_string()
        };
        fs::write(root.join("entities/retired.json"), record).unwrap();
        let find = |detected: &[EntityResolutionEntity], facet: &str| {
            crate::activity_name(
                root,
                "Benvolio",
                detected,
                facet,
                origin("participation"),
                90.0,
            )
            .unwrap()
        };
        // Detected under the old name, whose slug is the id that is gone.
        let old = [entity(Some(answered), "Benvolio", false)];
        let found = find(&old, "work");
        assert_eq!(found.entity_id.as_deref(), expected, "{case}, old name");
        assert!(found.answered);
        for detected in [&[][..], &[entity(Some("river"), "River Swift", false)][..]] {
            assert_eq!(
                find(detected, "work").entity_id.as_deref(),
                expected.filter(|id| *id != answered),
                "{case}, {} detected",
                detected.len()
            );
        }
        // Another facet has no answer, and reads its own day as before.
        let other = find(&old, "home");
        assert_eq!(other.entity_id.as_deref(), Some(answered), "{case}");
        assert!(!other.answered);
    }
}

#[test]
fn high_confidence_tiers_resolve_without_creating_ambiguities() {
    let cases = [
        (
            "Sarah Lee",
            entity(Some("sarah_lee"), "Sarah Lee", false),
            MatchTier::Exact,
        ),
        (
            "SARAH LEE",
            entity(Some("sarah_lee"), "Sarah Lee", false),
            MatchTier::CaseInsensitive,
        ),
        (
            "sarah@example.com",
            entity_with_email("sarah_lee", "Sarah Lee", "sarah@example.com"),
            MatchTier::Email,
        ),
        (
            "sarah-lee",
            entity(None, "Sarah Lee", false),
            MatchTier::Slug,
        ),
    ];

    for (index, (query, candidate, tier)) in cases.into_iter().enumerate() {
        let temporary = TempDir::new();
        let result = resolve(
            temporary.path(),
            query,
            &[candidate],
            journal_scope(),
            origin(&format!("high-{index}")),
            false,
        )
        .unwrap();
        assert_eq!(result.outcome, EntityResolutionOutcome::Resolved);
        assert_eq!(result.entity_index, Some(0));
        assert_eq!(result.tier, Some(tier));
        assert!(!ambiguities_path(temporary.path()).exists());
    }
}

#[test]
fn high_confidence_same_name_collision_reports_exact_ambiguity_without_recording() {
    let temporary = TempDir::new();
    let result = resolve(
        temporary.path(),
        "Sarah Lee",
        &[
            entity(Some("sarah_lee_one"), "Sarah Lee", false),
            entity(Some("sarah_lee_two"), "Sarah Lee", false),
        ],
        journal_scope(),
        origin("same-name-collision"),
        false,
    )
    .unwrap();

    assert_eq!(result.outcome, EntityResolutionOutcome::Ambiguous);
    assert_eq!(result.tier, Some(MatchTier::Exact));
    assert_eq!(
        result
            .candidates
            .iter()
            .map(|candidate| candidate.id.as_str())
            .collect::<Vec<_>>(),
        ["sarah_lee_one", "sarah_lee_two"]
    );
    assert!(
        result
            .candidates
            .windows(2)
            .all(|pair| pair[0].score == pair[1].score)
    );
    assert_eq!(result.ambiguity_id, None);
    assert!(!ambiguities_path(temporary.path()).exists());
}

#[test]
fn high_confidence_shared_email_collision_reports_email_ambiguity_without_recording() {
    let temporary = TempDir::new();
    let result = resolve(
        temporary.path(),
        "shared@example.com",
        &[
            entity_with_email("first", "First Person", "shared@example.com"),
            entity_with_email("second", "Second Person", "shared@example.com"),
        ],
        journal_scope(),
        origin("shared-email-collision"),
        false,
    )
    .unwrap();

    assert_eq!(result.outcome, EntityResolutionOutcome::Ambiguous);
    assert_eq!(result.tier, Some(MatchTier::Email));
    assert_eq!(
        result
            .candidates
            .iter()
            .map(|candidate| candidate.id.as_str())
            .collect::<Vec<_>>(),
        ["first", "second"]
    );
    assert!(
        result
            .candidates
            .windows(2)
            .all(|pair| pair[0].score == pair[1].score)
    );
    assert_eq!(result.ambiguity_id, None);
    assert!(!ambiguities_path(temporary.path()).exists());
}

#[test]
fn name_evidence_resolution_ignores_written_id_slug_collisions() {
    let temporary = TempDir::new();
    let entities = [entity(Some("new_person"), "Someone Else", false)];

    let legacy = resolve(
        temporary.path(),
        "New Person",
        &entities,
        journal_scope(),
        origin("legacy"),
        false,
    )
    .unwrap();
    assert_eq!(legacy.outcome, EntityResolutionOutcome::Resolved);
    assert_eq!(legacy.tier, Some(MatchTier::Slug));

    let name_evidence = record_entity_resolution_from_name_evidence(
        temporary.path(),
        "New Person",
        &entities,
        journal_scope(),
        origin("name-evidence"),
        90.0,
        false,
    )
    .unwrap();
    assert_eq!(name_evidence.outcome, EntityResolutionOutcome::NoMatch);
}

#[test]
fn name_evidence_resolution_preserves_ambiguity_ids_and_choice_replay() {
    let temporary = TempDir::new();
    let entities = [
        entity(Some("sarah_connor"), "Sarah Connor", false),
        entity(Some("sarah_lee"), "Sarah Lee", false),
    ];

    let initial = record_entity_resolution_from_name_evidence(
        temporary.path(),
        "Sarah",
        &entities,
        journal_scope(),
        origin("name-evidence-ambiguity"),
        90.0,
        false,
    )
    .unwrap();
    assert_eq!(initial.outcome, EntityResolutionOutcome::Ambiguous);
    assert_eq!(initial.tier, Some(MatchTier::FirstWord));
    assert_eq!(
        initial
            .candidates
            .iter()
            .map(|candidate| candidate.id.as_str())
            .collect::<Vec<_>>(),
        ["sarah_lee", "sarah_connor"]
    );

    record_ambiguity_choice(
        temporary.path(),
        &AmbiguityChoiceRequest {
            scope: journal_scope(),
            query: "Sarah".to_owned(),
            entity_id: "sarah_lee".to_owned(),
            origin: None,
        },
        &[
            AmbiguityChoiceEntity {
                id: "sarah_connor".to_owned(),
                blocked: false,
            },
            AmbiguityChoiceEntity {
                id: "sarah_lee".to_owned(),
                blocked: false,
            },
        ],
    )
    .unwrap();

    let replay = record_entity_resolution_from_name_evidence(
        temporary.path(),
        "Sarah",
        &entities,
        journal_scope(),
        origin("name-evidence-choice-replay"),
        90.0,
        false,
    )
    .unwrap();
    assert_eq!(replay.outcome, EntityResolutionOutcome::Resolved);
    assert_eq!(replay.entity_index, Some(1));
}

#[test]
fn low_confidence_tiers_are_ambiguous_without_matcher_uniqueness_guards() {
    let cases = [
        (
            "Sarah",
            vec![
                entity(Some("sarah_connor"), "Sarah Connor", false),
                entity(Some("sarah_lee"), "Sarah Lee", false),
            ],
            MatchTier::FirstWord,
            true,
            2,
        ),
        (
            "Jones Dilworth",
            vec![
                entity(Some("josh"), "Josh Jones Dilworth", false),
                entity(Some("mary"), "Mary Jones Dilworth", false),
            ],
            MatchTier::TokenSubset,
            true,
            2,
        ),
        (
            "Jona Dilt",
            vec![
                entity(Some("jonathan"), "Jonathan Dilton", false),
                entity(Some("jonas"), "Jonas Diltmore", false),
            ],
            MatchTier::Prefix,
            true,
            2,
        ),
        (
            "Robert Jonson",
            vec![entity(Some("robert-johnson"), "Robert Johnson", false)],
            MatchTier::Fuzzy,
            false,
            1,
        ),
    ];

    for (index, (query, entities, tier, matcher_returns_none, expected_candidates)) in
        cases.into_iter().enumerate()
    {
        let temporary = TempDir::new();
        let matcher_candidates = adapt(&entities);
        if matcher_returns_none {
            assert_eq!(find_matching_entity(query, &matcher_candidates, 90.0), None);
        }

        let result = resolve(
            temporary.path(),
            query,
            &entities,
            journal_scope(),
            origin(&format!("low-{index}")),
            false,
        )
        .unwrap();
        assert_eq!(result.outcome, EntityResolutionOutcome::Ambiguous);
        assert_eq!(result.tier, Some(tier));
        assert_eq!(result.candidates.len(), expected_candidates);
        assert!(result.ambiguity_id.is_some_and(|id| !id.is_empty()));
    }
}

#[test]
fn low_confidence_first_word_uses_unified_unicode_normalization() {
    let entities = vec![
        entity(Some("strasse_atlas"), "STRASSE Atlas", false),
        entity(Some("strasse_beacon"), "STRASSE Beacon", false),
    ];
    let query = "Straße";

    assert_eq!(find_matching_entity(query, &adapt(&entities), 90.0), None);

    let temporary = TempDir::new();
    let result = resolve(
        temporary.path(),
        query,
        &entities,
        journal_scope(),
        origin("unicode-first-word"),
        false,
    )
    .unwrap();

    assert_eq!(result.outcome, EntityResolutionOutcome::Ambiguous);
    assert_eq!(result.tier, Some(MatchTier::FirstWord));
    let candidate_ids: Vec<_> = result
        .candidates
        .iter()
        .map(|candidate| candidate.id.as_str())
        .collect();
    assert_eq!(candidate_ids.len(), 2);
    assert!(candidate_ids.contains(&"strasse_atlas"));
    assert!(candidate_ids.contains(&"strasse_beacon"));
}

#[test]
fn idless_low_confidence_candidates_are_dropped_after_collection() {
    let entities = vec![
        entity(None, "Sarah Connor", false),
        entity(Some("sarah_lee"), "Sarah Lee", false),
    ];
    assert_eq!(find_matching_entity("Sarah", &adapt(&entities), 90.0), None);
    let temporary = TempDir::new();
    let result = resolve(
        temporary.path(),
        "Sarah",
        &entities,
        journal_scope(),
        origin("idless-with-id"),
        false,
    )
    .unwrap();
    assert_eq!(result.outcome, EntityResolutionOutcome::Ambiguous);
    assert_eq!(result.candidates.len(), 1);
    assert_eq!(result.candidates[0].id, "sarah_lee");

    let idless_only = vec![entity(None, "Sarah Connor", false)];
    let no_match = resolve(
        temporary.path(),
        "Sarah",
        &idless_only,
        journal_scope(),
        origin("idless-only"),
        false,
    )
    .unwrap();
    assert_eq!(no_match.outcome, EntityResolutionOutcome::NoMatch);
}

#[test]
fn read_only_ambiguity_does_not_create_locks_or_store_rows() {
    let temporary = TempDir::new();
    let result = resolve(
        temporary.path(),
        "Sarah",
        &[
            entity(Some("sarah_connor"), "Sarah Connor", false),
            entity(Some("sarah_lee"), "Sarah Lee", false),
        ],
        journal_scope(),
        origin("read-only"),
        true,
    )
    .unwrap();

    assert_eq!(result.outcome, EntityResolutionOutcome::Ambiguous);
    assert_eq!(result.ambiguity_id.as_deref(), Some(""));
    assert!(!ambiguities_path(temporary.path()).exists());
    assert!(
        !temporary
            .path()
            .join("health/locks/entity-trust.lock")
            .exists()
    );
}

#[test]
fn ranking_deduplicates_by_first_id_and_orders_by_score_name_and_id() {
    let entities = vec![
        entity(Some("shared"), "Sarah Zed", false),
        entity(Some("shared"), "Sarah", false),
        entity(Some("amy"), "Sarah Amy", false),
        entity(Some("zoe"), "Sarah Zoe", false),
    ];
    let (tier, candidates) = collect_low_confidence_candidates("Sarah", &entities, 90.0);

    assert_eq!(tier, Some(MatchTier::FirstWord));
    assert_eq!(
        candidates
            .iter()
            .find(|candidate| candidate.id == "shared")
            .map(|candidate| candidate.name.as_str()),
        Some("Sarah Zed")
    );
    assert_eq!(candidates.len(), 3);
    assert!(candidates.windows(2).all(|pair| {
        pair[0].score > pair[1].score
            || (pair[0].score == pair[1].score
                && (&pair[0].name, &pair[0].id) <= (&pair[1].name, &pair[1].id))
    }));
}

#[test]
fn repeated_observations_delegate_store_updates_and_origin_deduplication() {
    let temporary = TempDir::new();
    let first = resolve(
        temporary.path(),
        "Sarah",
        &[
            entity(Some("sarah_connor"), "Sarah Connor", false),
            entity(Some("sarah_lee"), "Sarah Lee", false),
        ],
        journal_scope(),
        origin("first"),
        false,
    )
    .unwrap();
    let first_row = single_ambiguity_row(temporary.path());

    let second = resolve(
        temporary.path(),
        " SARAH ",
        &[
            entity(Some("sarah_connor"), "Sarah Connor", false),
            entity(Some("sarah_brown"), "Sarah Brown", false),
        ],
        journal_scope(),
        origin("second"),
        false,
    )
    .unwrap();
    let second_row = single_ambiguity_row(temporary.path());

    assert_eq!(first.ambiguity_id, second.ambiguity_id);
    assert_eq!(second_row["first_seen"], first_row["first_seen"]);
    assert!(second_row["last_seen"].as_str().unwrap() >= first_row["last_seen"].as_str().unwrap());
    assert_eq!(second_row["latest_query"], " SARAH ");
    assert_eq!(second_row["observed_tier"], 5);
    assert_eq!(second_row["occurrence_count"], 2);
    assert_eq!(second_row["origins"].as_array().map(Vec::len), Some(2));
    let ids: Vec<_> = second_row["ranked_candidates"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|candidate| candidate["id"].as_str())
        .collect();
    assert!(ids.contains(&"sarah_brown"));

    let third = resolve(
        temporary.path(),
        "Sarah",
        &[
            entity(Some("sarah_connor"), "Sarah Connor", false),
            entity(Some("sarah_brown"), "Sarah Brown", false),
        ],
        journal_scope(),
        origin("second"),
        false,
    )
    .unwrap();
    assert_eq!(third.ambiguity_id, first.ambiguity_id);
    let third_row = single_ambiguity_row(temporary.path());
    assert_eq!(third_row["occurrence_count"], 2);
    assert_eq!(third_row["origins"].as_array().map(Vec::len), Some(2));
}

#[test]
fn true_no_match_does_not_create_an_ambiguity_row() {
    let temporary = TempDir::new();
    let result = resolve(
        temporary.path(),
        "unrelated query",
        &[entity(Some("sarah_lee"), "Sarah Lee", false)],
        journal_scope(),
        origin("none"),
        false,
    )
    .unwrap();

    assert_eq!(result.outcome, EntityResolutionOutcome::NoMatch);
    assert!(!ambiguities_path(temporary.path()).exists());
}

#[test]
fn scope_discriminator_creates_separate_ambiguity_rows() {
    let temporary = TempDir::new();
    let entities = [
        entity(Some("sarah_connor"), "Sarah Connor", false),
        entity(Some("sarah_lee"), "Sarah Lee", false),
    ];

    let journal = resolve(
        temporary.path(),
        "Sarah",
        &entities,
        journal_scope(),
        origin("journal"),
        false,
    )
    .unwrap();
    let facet = resolve(
        temporary.path(),
        "Sarah",
        &entities,
        json!({"kind": "facet", "facet": "work"}),
        origin("facet"),
        false,
    )
    .unwrap();

    assert_ne!(journal.ambiguity_id, facet.ambiguity_id);
    assert_eq!(ambiguity_rows(temporary.path()).len(), 2);
}

fn resolve(
    root: &Path,
    query: &str,
    entities: &[EntityResolutionEntity],
    scope: Value,
    origin: Value,
    read_only: bool,
) -> Result<crate::EntityResolution, EntityResolutionError> {
    record_entity_resolution(root, query, entities, scope, origin, 90.0, read_only)
}

fn choose_sarah_lee(root: &Path, entities: &[EntityResolutionEntity]) {
    let initial = resolve(
        root,
        "Sarah",
        entities,
        journal_scope(),
        origin("observation"),
        false,
    )
    .unwrap();
    assert_eq!(initial.outcome, EntityResolutionOutcome::Ambiguous);
    let eligible: Vec<_> = entities
        .iter()
        .filter_map(|entity| {
            entity.id.as_ref().map(|id| AmbiguityChoiceEntity {
                id: id.clone(),
                blocked: entity.blocked,
            })
        })
        .collect();
    record_ambiguity_choice(
        root,
        &AmbiguityChoiceRequest {
            scope: journal_scope(),
            query: "Sarah".to_owned(),
            entity_id: "sarah_lee".to_owned(),
            origin: None,
        },
        &eligible,
    )
    .unwrap();
}

fn entity(id: Option<&str>, name: &str, blocked: bool) -> EntityResolutionEntity {
    EntityResolutionEntity {
        id: id.map(str::to_owned),
        name: name.to_owned(),
        aka: Vec::new(),
        emails: Vec::new(),
        blocked,
    }
}

fn entity_with_email(id: &str, name: &str, email: &str) -> EntityResolutionEntity {
    EntityResolutionEntity {
        id: Some(id.to_owned()),
        name: name.to_owned(),
        aka: Vec::new(),
        emails: vec![email.to_owned()],
        blocked: false,
    }
}

fn adapt(entities: &[EntityResolutionEntity]) -> Vec<EntityNameCandidate> {
    entities
        .iter()
        .map(|entity| EntityNameCandidate {
            id: entity.id.clone(),
            name: entity.name.clone(),
            aka: entity.aka.clone(),
            emails: entity.emails.clone(),
        })
        .collect()
}

fn journal_scope() -> Value {
    json!({"kind": "journal"})
}

fn origin(name: &str) -> Value {
    json!({"lane": "resolution-tests", "name": name})
}

fn ambiguities_path(root: &Path) -> PathBuf {
    root.join("entities/ambiguities.jsonl")
}

fn ambiguity_rows(root: &Path) -> Vec<Value> {
    fs::read_to_string(ambiguities_path(root))
        .unwrap()
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn single_ambiguity_row(root: &Path) -> Value {
    let mut rows = ambiguity_rows(root);
    assert_eq!(rows.len(), 1);
    rows.pop().unwrap()
}

#[test]
fn speaker_placeholder_cannot_reuse_saved_choice_but_participation_can_match_it() {
    let temporary = TempDir::new();
    let entities = vec![entity(Some("speaker4"), "Speaker 4", false)];
    crate::record_ambiguity_observation(
        temporary.path(),
        &crate::AmbiguityObservation {
            scope: journal_scope(),
            query: "Speaker 4".to_owned(),
            normalized_query: "speaker 4".to_owned(),
            observed_tier: 8,
            ranked_candidates: vec![
                json!({"id":"speaker4", "name":"Speaker 4", "tier":8, "score":100.0}),
            ],
            origin: json!({"lane":"talent.participation", "record_id":"first"}),
        },
    )
    .unwrap();
    record_ambiguity_choice(
        temporary.path(),
        &AmbiguityChoiceRequest {
            scope: journal_scope(),
            query: "Speaker 4".to_owned(),
            entity_id: "speaker4".to_owned(),
            origin: None,
        },
        &[AmbiguityChoiceEntity {
            id: "speaker4".to_owned(),
            blocked: false,
        }],
    )
    .unwrap();
    let speaker = resolve(
        temporary.path(),
        "Speaker 4",
        &entities,
        journal_scope(),
        json!({"lane":"talent.speaker_attribution"}),
        false,
    )
    .unwrap();
    assert_ne!(speaker.outcome, EntityResolutionOutcome::Resolved);
    let participation = resolve(
        temporary.path(),
        "Speaker 4",
        &entities,
        journal_scope(),
        json!({"lane":"talent.participation"}),
        false,
    )
    .unwrap();
    assert_eq!(participation.outcome, EntityResolutionOutcome::Resolved);
}
