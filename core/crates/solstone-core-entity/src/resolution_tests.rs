// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use solstone_core_entity_matching::{
    EntityNameCandidate, MatchTier, NameOf, PoliteCandidateMeta, find_matching_entity,
};

use crate::resolution::collect_low_confidence_candidates;
use crate::{
    AmbiguityChoiceEntity, AmbiguityChoiceRequest, EntityResolutionEntity, EntityResolutionError,
    EntityResolutionOutcome, record_ambiguity_choice, record_entity_resolution,
    record_entity_resolution_from_name_evidence, record_entity_resolution_with_polite_meta,
    resolve_activity_name,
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
            "Vega Holloway",
            vec![
                entity(Some("sam"), "Sam Vega Holloway", false),
                entity(Some("nora"), "Nora Vega Holloway", false),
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

#[test]
fn low_confidence_and_resolution_veto_role_title_mismatches_while_resolving_polite_variants() {
    let temporary = TempDir::new();
    let entities = [
        entity(Some("tian_zhong"), "田中", false),
        entity(Some("gim_seo_yeon"), "김서연", false),
        entity(Some("naver"), "네이버", false),
        entity(Some("kim_bucho"), "김민수 부장님", false),
        entity(Some("hasegawa_bucho"), "長谷川部長", false),
        entity(Some("alice_co"), "Alice Smith", false),
    ];
    let person = PoliteCandidateMeta {
        is_person: true,
        is_place: false,
        is_principal: false,
    };
    let non_person = PoliteCandidateMeta {
        is_person: false,
        is_place: false,
        is_principal: false,
    };
    let meta = [person, person, non_person, person, person, non_person];

    // Untyped default `record_entity_resolution` is fail-closed for Layer A polite matching.
    let untyped_ja = resolve(
        temporary.path(),
        "田中さん",
        &entities,
        journal_scope(),
        origin("untyped_ja"),
        false,
    )
    .unwrap();
    assert_eq!(untyped_ja.outcome, EntityResolutionOutcome::NoMatch);

    // Typed `record_entity_resolution_with_polite_meta` resolves Person polite variants confidently.
    let ja_polite = record_entity_resolution_with_polite_meta(
        temporary.path(),
        "田中さん",
        &entities,
        &meta,
        None,
        NameOf::UNKNOWN,
        journal_scope(),
        origin("ja_polite"),
        90.0,
        false,
    )
    .unwrap();
    assert_eq!(ja_polite.outcome, EntityResolutionOutcome::Resolved);
    assert_eq!(ja_polite.entity_index, Some(0));

    let ko_polite = record_entity_resolution_with_polite_meta(
        temporary.path(),
        "김서연님",
        &entities,
        &meta,
        None,
        NameOf::UNKNOWN,
        journal_scope(),
        origin("ko_polite"),
        90.0,
        false,
    )
    .unwrap();
    assert_eq!(ko_polite.outcome, EntityResolutionOutcome::Resolved);
    assert_eq!(ko_polite.entity_index, Some(1));

    // Long-name polite query against non-Person ("Alice Smith님" vs Company("Alice Smith"),
    // 95.65% fuzzy) must return NoMatch and record ZERO low-confidence ambiguity rows.
    let cross_type_fuzzy = record_entity_resolution_with_polite_meta(
        temporary.path(),
        "Alice Smith님",
        &entities,
        &meta,
        None,
        NameOf::UNKNOWN,
        journal_scope(),
        origin("cross_type_fuzzy"),
        90.0,
        false,
    )
    .unwrap();
    assert_eq!(cross_type_fuzzy.outcome, EntityResolutionOutcome::NoMatch);
    assert!(cross_type_fuzzy.candidates.is_empty());
    assert!(!ambiguities_path(temporary.path()).exists());

    // Non-Person queries (`allow_polite_query = false`) against 4+ char polite Person
    // candidates ("田中太郎" vs Person("田中太郎さん"), "Alice Smith" vs Person("Alice Smith님"),
    // "Alice Smith님" vs Person("Alice Smith")) must veto Tiers 7-8 and low-confidence collection.
    let polite_people = [
        entity(Some("tanaka_taro_san"), "田中太郎さん", false),
        entity(Some("alice_smith_nim"), "Alice Smith님", false),
        entity(Some("alice_smith_person"), "Alice Smith", false),
    ];
    let polite_people_meta = [person, person, person];
    for (query, slice, slice_meta) in [
        ("田中太郎", &polite_people[0..1], &polite_people_meta[0..1]),
        (
            "Alice Smith",
            &polite_people[1..2],
            &polite_people_meta[1..2],
        ),
        (
            "Alice Smith님",
            &polite_people[2..3],
            &polite_people_meta[2..3],
        ),
    ] {
        let res = record_entity_resolution_with_polite_meta(
            temporary.path(),
            query,
            slice,
            slice_meta,
            None,
            NameOf::UNKNOWN.as_written(),
            journal_scope(),
            origin(query),
            90.0,
            false,
        )
        .unwrap();
        assert_eq!(
            res.outcome,
            EntityResolutionOutcome::NoMatch,
            "non-person query={query}"
        );
        assert!(res.candidates.is_empty(), "non-person query={query}");
    }
    assert!(!ambiguities_path(temporary.path()).exists());

    // Role-title mismatches and conflicting titles return NoMatch and produce zero low-confidence candidates.
    for query in [
        "田中部長",
        "김서연 과장님",
        "네이버 대표님",
        "김민수 본부장님",
        "長谷川副部長",
    ] {
        let (_, low) = collect_low_confidence_candidates(query, &entities, 70.0);
        assert!(low.is_empty(), "query={query} low={low:?}");
        let res = record_entity_resolution_with_polite_meta(
            temporary.path(),
            query,
            &entities,
            &meta,
            None,
            NameOf::UNKNOWN,
            journal_scope(),
            origin(query),
            90.0,
            false,
        )
        .unwrap();
        assert_eq!(
            res.outcome,
            EntityResolutionOutcome::NoMatch,
            "query={query}"
        );
    }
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

#[test]
fn role_title_veto_in_resolution_never_falls_through_to_lower_tier_or_lower_fuzzy_score() {
    for (label, query, candidates, threshold) in [
        (
            "first_word_to_prefix",
            "長谷川健",
            vec![
                entity(Some("hk_bucho"), "長谷川健 部長", false),
                entity(Some("hk_ta"), "長谷川健太", false),
            ],
            90.0,
        ),
        (
            "long_to_short_first_word_to_prefix",
            "Alice 과장님",
            vec![
                entity(Some("alice"), "Alice", false),
                entity(Some("alicea_mgr"), "Alicea 과장님", false),
            ],
            90.0,
        ),
        (
            "token_subset_to_prefix",
            "John Smith",
            vec![
                entity(Some("js_mgr"), "John Smith 과장님", false),
                entity(Some("js_son"), "John Smithson", false),
            ],
            90.0,
        ),
        (
            "prefix_to_fuzzy",
            "Christopher",
            vec![
                entity(Some("chris_vb"), "Christopher副部長", false),
                entity(Some("christophes"), "Christophes", false),
            ],
            90.0,
        ),
        (
            "fuzzy_top_score_veto",
            "김민수 부장님",
            vec![
                entity(Some("kms_bb"), "김민수 본부장님", false),
                entity(Some("kms_bw"), "김민수 부원", false),
            ],
            70.0,
        ),
    ] {
        let temporary = TempDir::new();
        let result = record_entity_resolution(
            temporary.path(),
            query,
            &candidates,
            journal_scope(),
            origin(label),
            threshold,
            false,
        )
        .unwrap();
        assert_eq!(
            result.outcome,
            EntityResolutionOutcome::NoMatch,
            "{label}: vetoed tier winner must not fall through: {result:?}"
        );
        assert!(
            result.candidates.is_empty(),
            "{label}: must not surface lower-tier/lower-score candidate: {:?}",
            result.candidates
        );
        assert!(
            !ambiguities_path(temporary.path()).exists(),
            "{label}: must not record false ambiguity"
        );
    }
}

#[test]
fn untyped_record_entity_resolution_fails_closed_on_polite_tiers_5_to_8() {
    for (label, query, candidates) in [
        (
            "tier5_first_word_ko",
            "네이버 씨",
            vec![entity(Some("naver"), "네이버", false)],
        ),
        (
            "tier5_first_word_en",
            "Alice 님",
            vec![entity(Some("alice"), "Alice", false)],
        ),
        (
            "tier6_token_subset",
            "Alice Smith 님",
            vec![entity(Some("alice_smith"), "Alice Smith", false)],
        ),
        (
            "tier7_prefix_ko",
            "Alice Smith님",
            vec![entity(Some("alice_smith"), "Alice Smith", false)],
        ),
        (
            "tier7_prefix_ja",
            "Alice Smithさん",
            vec![entity(Some("alice_smith"), "Alice Smith", false)],
        ),
        (
            "tier8_fuzzy_ja",
            "佐藤健太郎様",
            vec![entity(Some("sato_k"), "佐藤健太郎", false)],
        ),
        (
            "tier8_fuzzy_reverse",
            "佐藤健太郎",
            vec![entity(Some("sato_k_sama"), "佐藤健太郎様", false)],
        ),
    ] {
        let temporary = TempDir::new();
        let result = record_entity_resolution(
            temporary.path(),
            query,
            &candidates,
            journal_scope(),
            origin(label),
            90.0,
            false,
        )
        .unwrap();
        assert_eq!(
            result.outcome,
            EntityResolutionOutcome::NoMatch,
            "{label}: untyped resolution must fail closed on polite query {query:?}: {result:?}"
        );
        assert!(
            result.candidates.is_empty(),
            "{label}: must not collect polite candidate without typed metadata: {:?}",
            result.candidates
        );
        assert!(
            !ambiguities_path(temporary.path()).exists(),
            "{label}: must not record false polite ambiguity"
        );
    }
}

fn write_place(root: &Path, id: &str, name: &str) {
    let folder = root.join("entities").join(id);
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("entity.json"),
        json!({"id":id,"name":name,"type":"Place","created_at":"2026-11-11T23:40:53.628529Z"})
            .to_string(),
    )
    .unwrap();
}

/// What an activity's `query` is, when it says it is `asked`.
fn named_in_activity(
    root: &Path,
    query: &str,
    detected: &[(EntityResolutionEntity, PoliteCandidateMeta)],
    asked: NameOf,
) -> Option<String> {
    let (detected, meta): (Vec<_>, Vec<_>) = detected.iter().cloned().unzip();
    crate::activity_name_with_polite_meta(
        root,
        query,
        &detected,
        &meta,
        None,
        asked,
        "work",
        origin("participation"),
        90.0,
    )
    .unwrap()
    .entity_id
}

/// The owner said "Austin" in this facet is the city. That answers nothing
/// about someone called Austin who took part, and the reverse.
#[test]
fn an_answer_about_a_place_is_never_a_person_nor_the_reverse() {
    for (answered, other_kind) in [
        ("austin_texas__place", NameOf::PERSON),
        ("austin_rivera", NameOf::PLACE),
    ] {
        let journal = TempDir::new();
        let root = journal.path();
        write_place(root, "austin_texas__place", "Austin Texas");
        write_person(root, "austin_rivera", "Austin Rivera", false);
        let named = if answered == "austin_texas__place" {
            "Austin Texas"
        } else {
            "Austin Rivera"
        };
        answer_in_facet(
            root,
            "work",
            "Austin",
            &[entity(Some(answered), named, false)],
        );
        // What the answer is about, and a name with nothing said of its type.
        for asked in [
            if answered == "austin_texas__place" {
                NameOf::PLACE
            } else {
                NameOf::PERSON
            },
            NameOf::UNKNOWN,
        ] {
            assert_eq!(
                named_in_activity(root, "Austin", &[], asked).as_deref(),
                Some(answered)
            );
        }
        assert_eq!(named_in_activity(root, "Austin", &[], other_kind), None);
        // The day's own detection still says who the other one is.
        let day = [
            (
                entity(Some("austin"), "Austin", false),
                PoliteCandidateMeta::person(false),
            ),
            (
                entity(Some("austin__place"), "Austin", false),
                PoliteCandidateMeta::typed(Some("Place"), false),
            ),
        ];
        let expected = if answered == "austin_texas__place" {
            "austin"
        } else {
            "austin__place"
        };
        assert_eq!(
            named_in_activity(root, "Austin", &day, other_kind).as_deref(),
            Some(expected)
        );
    }
}

/// The owner once said "Atlas" in this facet is the tool Atlas Desk. That
/// answers nothing about a person called Atlas, once there is one, and the
/// reverse. While nobody has the name, the answer still stands.
#[test]
fn an_answer_about_a_thing_is_not_the_person_of_that_name_nor_the_reverse() {
    let write = |root: &Path, id: &str, name: &str, kind: &str| {
        let folder = root.join("entities").join(id);
        fs::create_dir_all(&folder).unwrap();
        let identity = json!({"id": id, "name": name, "type": kind});
        fs::write(folder.join("entity.json"), identity.to_string()).unwrap();
    };
    let as_listed = |id: &str, name: &str, kind: &str| {
        (
            entity(Some(id), name, false),
            PoliteCandidateMeta::typed(Some(kind), false),
        )
    };
    for (answered, other) in [("Tool", "Person"), ("Person", "Tool")] {
        let journal = TempDir::new();
        let root = journal.path();
        write(root, "atlas_desk", "Atlas Desk", answered);
        let desk = entity(Some("atlas_desk"), "Atlas Desk", false);
        answer_in_facet(root, "work", "Atlas", &[desk]);
        let asked = NameOf::typed(Some(other));
        let desk = as_listed("atlas_desk", "Atlas Desk", answered);
        let named = as_listed("atlas", "Atlas", other);
        // What a list with these on it makes of the name.
        let found = |listed: &[(EntityResolutionEntity, PoliteCandidateMeta)], asked| {
            let (entities, meta): (Vec<_>, Vec<_>) = listed.iter().cloned().unzip();
            let scope = json!({"kind": "facet", "facet": "work"});
            let result = record_entity_resolution_with_polite_meta(
                root,
                "Atlas",
                &entities,
                &meta,
                None,
                asked,
                scope,
                origin("speaker"),
                90.0,
                true,
            )
            .unwrap();
            result
                .entity_index
                .and_then(|index| entities[index].id.clone())
        };
        let day = std::slice::from_ref(&desk);
        let desk_id = Some("atlas_desk");
        assert_eq!(found(day, asked).as_deref(), desk_id, "{other}");
        assert_eq!(
            named_in_activity(root, "Atlas", day, asked).as_deref(),
            desk_id
        );

        write(root, "atlas", "Atlas", other);
        let day = [desk, named];
        assert_eq!(found(&day, asked).as_deref(), Some("atlas"), "{other}");
        assert_eq!(
            named_in_activity(root, "Atlas", &day, asked).as_deref(),
            Some("atlas")
        );
        // It still answers for its own side, and where nothing says which.
        for asked in [NameOf::typed(Some(answered)), NameOf::UNKNOWN] {
            assert_eq!(found(&day, asked).as_deref(), desk_id, "{answered}");
            assert_eq!(
                named_in_activity(root, "Atlas", &day, asked).as_deref(),
                desk_id
            );
        }
    }
}

/// A day's row is stored under its name's slug, whatever it is about. Which
/// entity it stands for comes from its type and what is saved.
#[test]
fn a_days_row_stands_for_the_entity_of_its_own_kind() {
    let saved = |entities: &[(&str, &str, &str)]| {
        let journal = TempDir::new();
        for (id, name, kind) in entities {
            let folder = journal.path().join("entities").join(id);
            fs::create_dir_all(&folder).unwrap();
            fs::write(
                folder.join("entity.json"),
                json!({"id":id,"name":name,"type":kind}).to_string(),
            )
            .unwrap();
        }
        crate::load_all_journal_entities(journal.path()).unwrap()
    };
    let friend = ("austin", "Austin", "Person");
    let city = ("austin__place", "Austin", "Place");
    // (saved, the row's type, whose row it is)
    type Saved<'a> = &'a [(&'a str, &'a str, &'a str)];
    let cases: [(Saved, &str, Option<&str>); 18] = [
        (&[], "Person", Some("austin")),
        (&[], "Place", Some("austin__place")),
        (&[], "Company", Some("austin")),
        (&[friend], "Person", Some("austin")),
        (&[friend], "Place", Some("austin__place")),
        (&[city], "Person", Some("austin")),
        (&[city], "Place", Some("austin__place")),
        // A company of the name is the place, once the place is saved.
        (&[city], "Company", Some("austin__place")),
        (&[friend, city], "Person", Some("austin")),
        (&[friend, city], "Place", Some("austin__place")),
        // Saved as a company first: the place's days are its own.
        (&[("austin", "Austin", "Company")], "Place", Some("austin")),
        // The owner made the entity a place, so the person's id is the city's.
        (&[("austin", "Austin", "Place")], "Place", Some("austin")),
        (&[("austin", "Austin", "Place")], "Person", None),
        (
            &[
                ("austin", "Austin", "Place"),
                ("austin__person", "Austin", "Person"),
            ],
            "Person",
            Some("austin__person"),
        ),
        // Of two equally near, the one with an id of the name. With neither,
        // it's nobody's, whoever holds the id.
        (
            &[("austin", "Austin", "Tool"), ("austin_2", "Austin", "Tool")],
            "Tool",
            Some("austin"),
        ),
        (
            &[
                ("austin_2", "Austin", "Tool"),
                ("austin_3", "Austin", "Tool"),
            ],
            "Tool",
            None,
        ),
        (
            &[
                ("austin", "Dallas", "Person"),
                ("austin_2", "Austin", "Tool"),
                ("austin_3", "Austin", "Tool"),
            ],
            "Tool",
            None,
        ),
        (
            &[
                ("austin", "Austin", "Tool"),
                ("austin_2", "Austin", "Project"),
                ("austin_3", "Austin", "Project"),
            ],
            "Project",
            None,
        ),
    ];
    let mut wrong = Vec::new();
    for (entities, kind, expected) in cases {
        let loaded = saved(entities);
        let live = crate::LiveTypes::of(&loaded);
        let found = live.row_entity_id(Some("austin"), "Austin", Some(kind));
        if found.as_deref() != expected {
            wrong.push(format!(
                "{kind}, {entities:?} saved: {found:?}, not {expected:?}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let loaded = saved(&[friend, city]);
    let live = crate::LiveTypes::of(&loaded);
    assert!(live.is_place("austin__place") && !live.is_place("austin"));
    assert_eq!(live.row_entity_id(None, "Austin", Some("Place")), None);
}

#[test]
fn a_days_row_never_stands_for_someone_who_only_shares_its_id() {
    let row = |saved: &[(&str, &str)], id: &str, name: &str| {
        let journal = TempDir::new();
        for (id, name) in saved {
            write_person(journal.path(), id, name, false);
        }
        let loaded = crate::load_all_journal_entities(journal.path()).unwrap();
        crate::LiveTypes::of(&loaded).row_entity_id(Some(id), name, Some("Person"))
    };
    let shan_ben = Some("shan_ben".to_owned());
    for saved in ["山本", "田中"] {
        assert_eq!(row(&[("shan_ben", saved)], "shan_ben", saved), shan_ben);
        assert_eq!(row(&[("shan_ben", saved)], "shan_ben", "杉本"), None);
        assert_eq!(
            row(
                &[("shan_ben", saved), ("shan_ben_2", "杉本")],
                "shan_ben",
                "杉本"
            )
            .as_deref(),
            Some("shan_ben_2")
        );
    }
    assert_eq!(row(&[("shan_ben", "山本")], "shan_ben", "山 本"), shan_ben);
    assert_eq!(
        row(&[("jane_smith", "Jane Doe")], "jane_smith", "Jane Smith").as_deref(),
        Some("jane_smith")
    );
}

#[test]
fn a_name_in_plain_letters_is_asked_about_and_links_once_answered() {
    for (saved, query) in [
        ("たなか", "Tanaka"),
        ("王伟", "Wang Wei"),
        ("Tanaka", "たなか"),
    ] {
        let journal = TempDir::new();
        let root = journal.path();
        let id = solstone_core_entity_matching::entity_slug(saved);
        write_person(root, &id, saved, false);
        let people = [entity(Some(&id), saved, false)];
        let ask = || {
            let scope = json!({"kind":"facet","facet":"work"});
            resolve(root, query, &people, scope, origin("speaker"), false).unwrap()
        };
        let asked = ask();
        assert_eq!(asked.outcome, EntityResolutionOutcome::Ambiguous, "{query}");
        assert_eq!(asked.tier, Some(MatchTier::TokenSubset), "{query}");
        single_ambiguity_row(root);
        answer_in_facet(root, "work", query, &people);
        let answered = ask();
        assert_eq!(answered.outcome, EntityResolutionOutcome::Resolved);
        assert_eq!(answered.entity_index, Some(0));
    }
}

#[test]
fn a_name_that_only_shares_an_id_raises_no_question() {
    let journal = TempDir::new();
    let people = [entity(Some("shan_ben"), "山本", false)];
    let result = resolve(
        journal.path(),
        "杉本",
        &people,
        journal_scope(),
        origin("speaker"),
        false,
    )
    .unwrap();
    assert_eq!(result.outcome, EntityResolutionOutcome::NoMatch);
    assert!(!ambiguities_path(journal.path()).exists());
}

#[test]
fn a_name_with_another_vowel_sign_raises_no_question() {
    for (saved, query) in [
        ("कमल", "कमला"),
        ("सुनील", "सुनीला"),
        ("सुनीला", "सुनील"),
        ("सुनील शर्मा", "सुनीला शर्मा"),
    ] {
        let journal = TempDir::new();
        let people = [entity(Some("someone"), saved, false)];
        let (_, close) = collect_low_confidence_candidates(query, &people, 90.0);
        assert!(close.is_empty(), "{query} for {saved}: {close:?}");
        let result = record_entity_resolution_with_polite_meta(
            journal.path(),
            query,
            &people,
            &[PoliteCandidateMeta::person(false)],
            None,
            NameOf::PERSON,
            journal_scope(),
            origin("speaker"),
            90.0,
            false,
        )
        .unwrap();
        assert_eq!(result.outcome, EntityResolutionOutcome::NoMatch, "{query}");
        assert!(!ambiguities_path(journal.path()).exists(), "{query}");
    }
}

/// The owner said "Austin" in this facet is the city. A person called Austin
/// nobody can tell apart is another question, and never takes the answer's place.
#[test]
fn an_unclear_person_never_replaces_the_answer_about_a_place() {
    for answered in [false, true] {
        let journal = TempDir::new();
        let root = journal.path();
        write_place(root, "austin_texas__place", "Austin Texas");
        write_person(root, "austin_rivera", "Austin Rivera", false);
        write_person(root, "austin_reed", "Austin Reed", false);
        if answered {
            let place = entity(Some("austin_texas__place"), "Austin Texas", false);
            answer_in_facet(root, "work", "Austin", &[place]);
        }
        let questions = root.join("entities/ambiguities.jsonl");
        let before = fs::read(&questions).ok();
        let people = [
            entity(Some("austin_rivera"), "Austin Rivera", false),
            entity(Some("austin_reed"), "Austin Reed", false),
        ];
        let result = record_entity_resolution_with_polite_meta(
            root,
            "Austin",
            &people,
            &[PoliteCandidateMeta::person(false); 2],
            None,
            NameOf::PERSON,
            json!({"kind": "facet", "facet": "work"}),
            origin("participation"),
            90.0,
            false,
        )
        .unwrap();
        assert_eq!(result.outcome, EntityResolutionOutcome::Ambiguous);
        // With no answer to keep, the question is asked.
        assert_eq!(fs::read(&questions).ok() == before, answered);
        assert!(questions.exists());
    }
}

/// The owner said "Jose Garcia" is José García, merged since into River, who
/// keeps the plain spelling. The answer is still about the same person.
#[test]
fn an_answer_about_a_plain_spelling_still_applies_after_a_merge() {
    let journal = TempDir::new();
    let root = journal.path();
    let jose = entity(Some("jose_garcia"), "José García", false);
    answer_in_facet(root, "work", "Jose Garcia", &[jose]);
    assert_eq!(
        ambiguity_rows(root)[0]["origins"][0]["name_evidence"],
        "possible_person"
    );
    let river = root.join("entities/river");
    fs::create_dir_all(&river).unwrap();
    fs::write(
        river.join("entity.json"),
        json!({"id":"river","name":"River Swift","type":"Person","aka":["Jose Garcia"]})
            .to_string(),
    )
    .unwrap();
    fs::write(
        root.join("entities/retired.json"),
        json!({"ids":{"jose_garcia":{"state":"merged","dir":"x","successor":"river"}}}).to_string(),
    )
    .unwrap();
    let asked = origin("participation");
    let named = resolve_activity_name(root, "Jose Garcia", &[], "work", asked, 90.0);
    assert_eq!(named.unwrap().as_deref(), Some("river"));
}

#[test]
fn name_matching_knows_the_same_east_asian_letters_as_the_shared_table() {
    use solstone_core_format::unspaced::{Script, script};
    for c in '\0'..=char::MAX {
        let (at, script) = (u32::from(c), script(c));
        assert_eq!(
            solstone_core_entity_matching::is_han_or_kana(c),
            matches!(script, Some(Script::Han | Script::HanMark | Script::Kana)),
            "U+{at:04X}"
        );
        assert_eq!(
            solstone_core_entity_matching::is_hangul_syllable(c),
            script == Some(Script::Hangul),
            "U+{at:04X}"
        );
    }
}
