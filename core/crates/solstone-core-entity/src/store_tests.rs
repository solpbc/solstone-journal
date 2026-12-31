// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::collections::HashMap;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_journal_io::{
    LockError, LockOptions, MalformedPolicy, contained_path, hold_lock,
};

use crate::{
    AmbiguityChoiceEntity, AmbiguityChoiceRequest, AmbiguityGroupResolveRequest,
    AmbiguityObservation, ENTITY_REVIEW_POLICY_VERSION, EntityIdentityRepairError,
    EntityIdentityRepairGuard, EntityIdentityRepairSkipReason, EntityWriteError,
    IdentityMapLoserReason, PreparedHistoryOutcome, PreparedIdentityChange, ReviewOwnerError,
    ReviewRestoreTarget, ambiguity_group_revision, ambiguity_id, classify_prepared_history,
    dismiss_ambiguity, guard_restore_does_not_cross_merge, guard_visible_event_collision,
    load_all_journal_entities, load_resolved_ambiguity_choice, notify_entity_change,
    publish_identity_change, read_ambiguities, read_entity_identity, read_identity_map,
    read_prepared_history, read_visible_history, reconcile_prepared_history_reporting,
    record_ambiguity_choice, record_ambiguity_group_choice, record_ambiguity_observation,
    refresh_entity_review_policy, remove_entity_ambiguity_references, repair_entity_identities,
    rescope_facet_ambiguities, restore_review, retire_obsolete_identity_map_cache,
    save_entity_identity, save_entity_identity_in_folder, save_entity_identity_with_map,
    save_entity_identity_with_timeout, set_forced_history_apply_failure,
    set_forced_identity_write_failure, set_repair_identity_write_failure_on_attempt,
    sweep_entity_review_policy, write_history_event_json_for_test,
};

const ENTITY_STORE_FIXTURE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/entity_store.json"
));

static NEXT_TEMP_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> Self {
        let sequence = NEXT_TEMP_DIR.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "solstone-core-entity-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self {
            path: fs::canonicalize(path).unwrap(),
        }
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
fn identity_artifacts_round_trip_with_effective_ids() {
    let fixture = fixture();
    let temporary = TempDir::new();

    write_text(
        temporary.path(),
        "entities/alice_johnson/entity.json",
        artifact(&fixture, "entities/{id}/entity.json"),
    );
    write_text(
        temporary.path(),
        "entities/jose_garcia/entity.json",
        artifact(&fixture, "entities/{id}/entity.json (unicode)"),
    );

    let alice = read_entity_identity(temporary.path(), "alice_johnson")
        .unwrap()
        .expect("identity exists");
    assert_eq!(alice.entity_id(), "alice_johnson");
    assert!(alice.was_written());
    assert_eq!(alice.value()["name"], "Alice Johnson");

    let jose = read_entity_identity(temporary.path(), "jose_garcia")
        .unwrap()
        .expect("identity exists");
    assert_eq!(jose.entity_id(), "jose_garcia");
    assert!(jose.was_written());
    assert_eq!(jose.value()["name"], "José García");

    write_json(
        temporary.path(),
        "entities/directory_id/entity.json",
        &json!({"id": "written_id", "name": "Written identity"}),
    );
    let written = read_entity_identity(temporary.path(), "directory_id")
        .unwrap()
        .expect("identity exists");
    assert_eq!(written.entity_id(), "written_id");
    assert!(written.was_written());
    assert_eq!(written.value()["id"], "written_id");
}

#[test]
fn identity_map_distinguishes_written_self_id_from_directory_fallback() {
    let temporary = TempDir::new();
    write_json(
        temporary.path(),
        "entities/gamma/entity.json",
        &json!({"id": "gamma", "name": "Gamma"}),
    );
    write_json(
        temporary.path(),
        "entities/other/entity.json",
        &json!({"id": "gamma", "name": "Other"}),
    );
    write_json(
        temporary.path(),
        "entities/fallback/entity.json",
        &json!({"name": "Fallback"}),
    );

    let gamma = read_entity_identity(temporary.path(), "gamma")
        .unwrap()
        .expect("gamma identity exists");
    let fallback = read_entity_identity(temporary.path(), "fallback")
        .unwrap()
        .expect("fallback identity exists");
    assert!(gamma.was_written());
    assert!(!fallback.was_written());

    let map = read_identity_map(temporary.path()).unwrap();
    assert_eq!(map.resolved.get("gamma"), Some(&"gamma".to_owned()));
    assert_eq!(map.resolved.get("fallback"), Some(&"fallback".to_owned()));
    assert!(map.losers.iter().any(|loser| {
        loser.entity_dir == "other" && loser.reason == IdentityMapLoserReason::CollisionLost
    }));
}

#[test]
fn identity_group_map_retains_every_collision_candidate_in_precedence_order() {
    let temporary = TempDir::new();
    write_json(
        temporary.path(),
        "entities/written_z/entity.json",
        &json!({"id": "shared"}),
    );
    write_json(
        temporary.path(),
        "entities/written_a/entity.json",
        &json!({"id": "shared"}),
    );
    write_json(temporary.path(), "entities/shared/entity.json", &json!({}));

    let groups = crate::read_identity_group_map(temporary.path()).unwrap();

    assert_eq!(
        groups.groups.get("shared"),
        Some(&vec![
            "written_a".to_owned(),
            "written_z".to_owned(),
            "shared".to_owned(),
        ])
    );
    assert!(groups.losers.is_empty());
    let resolved = read_identity_map(temporary.path()).unwrap();
    assert_eq!(
        resolved.resolved.get("shared"),
        Some(&"written_a".to_owned())
    );
    assert_eq!(
        resolved
            .losers
            .iter()
            .filter(|loser| loser.reason == IdentityMapLoserReason::CollisionLost)
            .map(|loser| loser.entity_dir.as_str())
            .collect::<Vec<_>>(),
        vec!["shared", "written_z"]
    );
}

#[test]
fn the_census_picks_the_folder_an_id_resolves_to() {
    let temporary = TempDir::new();
    for (folder, identity) in [
        ("written_a", json!({"id": "shared", "name": "A"})),
        (
            "written_z",
            json!({"id": "shared", "name": "Z", "blocked": true}),
        ),
        ("shared", json!({"name": "Fallback"})),
        ("only", json!({"name": "Only"})),
    ] {
        write_json(
            temporary.path(),
            &format!("entities/{folder}/entity.json"),
            &identity,
        );
    }
    let resolved = read_identity_map(temporary.path()).unwrap().resolved;
    let census = crate::scan_identity_census(temporary.path()).unwrap();
    assert!(census.complete);
    let folders: std::collections::HashMap<_, _> = census
        .entities
        .iter()
        .map(|(id, entity)| (id.clone(), entity.dir_name.clone()))
        .collect();
    assert_eq!(folders, resolved);
    let shared = census.get_entity("shared").unwrap();
    assert_eq!((shared.name.as_str(), shared.blocked), ("A", false));
}

#[test]
fn read_named_identity_groups_keys_winner_by_id_and_folder_and_isolates_loser_names() {
    let temporary = TempDir::new();
    write_json(
        temporary.path(),
        "entities/solo_dir/entity.json",
        &json!({"id": "solo_id", "name": "Solo Name"}),
    );
    write_json(
        temporary.path(),
        "entities/written_a/entity.json",
        &json!({"id": "shared", "name": "Winner Name"}),
    );
    write_json(
        temporary.path(),
        "entities/written_z/entity.json",
        &json!({"id": "shared"}),
    );
    write_json(
        temporary.path(),
        "entities/shared/entity.json",
        &json!({"name": "Loser Name"}),
    );
    write_json(
        temporary.path(),
        "entities/blank/entity.json",
        &json!({"id": "blank", "name": ""}),
    );

    let named = crate::read_named_identity_groups(temporary.path()).unwrap();

    assert_eq!(
        named.names.get("solo_dir").map(String::as_str),
        Some("Solo Name")
    );
    assert_eq!(
        named.names.get("solo_id").map(String::as_str),
        Some("Solo Name")
    );

    assert_eq!(
        named.names.get("written_a").map(String::as_str),
        Some("Winner Name")
    );
    assert_eq!(named.names.get("written_z"), None);
    assert_eq!(
        named.names.get("shared").map(String::as_str),
        Some("Loser Name")
    );

    assert_eq!(named.names.get("blank"), None);
    assert!(!named.names.values().any(|v| v.is_empty()));
}

#[test]
fn read_named_identity_groups_says_which_folders_and_ids_are_places() {
    let temporary = TempDir::new();
    for (folder, record) in [
        (
            "rome_dir",
            json!({"id": "rome", "name": "Rome", "type": "Place"}),
        ),
        ("ada", json!({"id": "ada", "name": "Ada", "type": "Person"})),
        ("untyped", json!({"id": "untyped", "name": "Untyped"})),
        // An id that is also another folder's name stays that folder's.
        (
            "city",
            json!({"id": "austin", "name": "Austin", "type": "Place"}),
        ),
        (
            "austin",
            json!({"id": "friend", "name": "Austin", "type": "Person"}),
        ),
    ] {
        write_json(
            temporary.path(),
            &format!("entities/{folder}/entity.json"),
            &record,
        );
    }

    let named = crate::read_named_identity_groups(temporary.path()).unwrap();

    assert_eq!(
        named.places.iter().map(String::as_str).collect::<Vec<_>>(),
        ["city", "rome", "rome_dir"]
    );
}

#[test]
fn read_named_identity_groups_says_which_folders_and_ids_are_hidden() {
    let temporary = TempDir::new();
    for (folder, record) in [
        (
            "cara_dir",
            json!({"id": "cara", "name": "Cara", "blocked": true}),
        ),
        ("ada", json!({"id": "ada", "name": "Ada", "blocked": false})),
        ("bob", json!({"id": "bob", "name": "Bob"})),
        // An id that is also another folder's name stays that folder's.
        (
            "wren",
            json!({"id": "finch", "name": "Wren", "blocked": true}),
        ),
        ("finch", json!({"id": "friend", "name": "Finch"})),
    ] {
        write_json(
            temporary.path(),
            &format!("entities/{folder}/entity.json"),
            &record,
        );
    }

    let named = crate::read_named_identity_groups(temporary.path()).unwrap();

    assert_eq!(
        named.hidden.iter().map(String::as_str).collect::<Vec<_>>(),
        ["cara", "cara_dir", "wren"]
    );
}

#[test]
fn prepared_history_is_discovered_from_staging_directory() {
    let fixture = fixture();
    let temporary = TempDir::new();
    write_text(
        temporary.path(),
        "entities/alice_johnson/history/prepared/vh_staged/event.json",
        artifact(
            &fixture,
            "entities/{id}/history/events/{seq}-{version_id}.json",
        ),
    );

    let prepared = read_prepared_history(temporary.path(), "alice_johnson").unwrap();
    assert_eq!(prepared.len(), 1);
    assert_eq!(prepared[0].staging_id, "vh_staged");
    assert_eq!(
        prepared[0].event.version_id().unwrap(),
        "vh_49d7adcbf786461cb11c00081afa9780"
    );
}

#[test]
fn visible_history_sorts_by_filename_after_reverse_writes() {
    let temporary = TempDir::new();
    let first = history_event(1, "vh_first", "create");
    let second = history_event(2, "vh_second", "update");
    let write_order = [
        ("00000000000000000002-vh_second.json", second),
        ("00000000000000000001-vh_first.json", first),
    ];
    assert!(
        write_order[0].0 > write_order[1].0,
        "fixture is reverse-written"
    );
    for (filename, event) in write_order {
        write_json(
            temporary.path(),
            &format!("entities/alice_johnson/history/events/{filename}"),
            &event,
        );
    }

    let events = read_visible_history(temporary.path(), "alice_johnson").unwrap();
    assert_eq!(
        events
            .iter()
            .map(|event| event.sequence().unwrap())
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
}

#[test]
fn history_read_edges_parse_boolean_sequences_and_variable_width_timestamps() {
    let fixture = fixture();
    let temporary = TempDir::new();
    write_text(
        temporary.path(),
        "entities/alice_johnson/history/events/00000000000000000001-vh_bool.json",
        fixture["read_edges"]["history_event_with_boolean_sequence"]["bytes"]
            .as_str()
            .unwrap(),
    );
    write_text(
        temporary.path(),
        "entities/alice_johnson/history/events/00000000000000000002-vh_timestamp.json",
        fixture["read_edges"]["history_event_without_fractional_seconds"]["bytes"]
            .as_str()
            .unwrap(),
    );

    let events = read_visible_history(temporary.path(), "alice_johnson").unwrap();
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].sequence().unwrap(), 1);
    assert_eq!(events[1].value()["ts"], "2026-08-05T00:32:02Z");
}

#[test]
fn zero_byte_identity_is_absent_and_discards_create_event() {
    let fixture = fixture();
    let temporary = TempDir::new();
    write_bytes(temporary.path(), "entities/alice_johnson/entity.json", b"");
    write_json(
        temporary.path(),
        "entities/alice_johnson/history/prepared/vh_create/event.json",
        &fixture["inputs"]["history_event"],
    );

    let identity = read_entity_identity(temporary.path(), "alice_johnson").unwrap();
    assert_eq!(identity, None);
    let prepared = read_prepared_history(temporary.path(), "alice_johnson").unwrap();
    assert_eq!(
        classify_prepared_history("alice_johnson", &prepared[0].event, identity.as_ref()).unwrap(),
        PreparedHistoryOutcome::Discard
    );
}

#[test]
fn history_guards_preserve_required_messages() {
    let temporary = TempDir::new();

    let mut mismatch = history_event(1, "vh_mismatch", "create");
    mismatch["entity_id"] = Value::String("other".to_owned());
    write_json(
        temporary.path(),
        "entities/alice_johnson/history/prepared/vh_mismatch/event.json",
        &mismatch,
    );
    let mismatch_event =
        &read_prepared_history(temporary.path(), "alice_johnson").unwrap()[0].event;
    assert_eq!(
        classify_prepared_history("alice_johnson", mismatch_event, None)
            .unwrap_err()
            .to_string(),
        "prepared history for alice_johnson contains event for other"
    );

    let mut collision_a = history_event(1, "vh_collision", "create");
    collision_a["identity_after"] = json!({"created_at": 1});
    let mut collision_b = history_event(1, "vh_collision", "create");
    collision_b["identity_after"] = json!({"created_at": 1.0});
    let mut collision_c = history_event(1, "vh_collision", "create");
    collision_c["caller"] = Value::String("different".to_owned());
    for (filename, event) in [
        ("00000000000000000001-vh_collision_a.json", collision_a),
        ("00000000000000000002-vh_collision_b.json", collision_b),
        ("00000000000000000003-vh_collision_c.json", collision_c),
    ] {
        write_json(
            temporary.path(),
            &format!("entities/alice_johnson/history/events/{filename}"),
            &event,
        );
    }
    let collision_events = read_visible_history(temporary.path(), "alice_johnson").unwrap();
    guard_visible_event_collision(
        "alice_johnson",
        &collision_events[1],
        Some(&collision_events[0]),
    )
    .unwrap();
    assert_eq!(
        guard_visible_event_collision(
            "alice_johnson",
            &collision_events[2],
            Some(&collision_events[0]),
        )
        .unwrap_err()
        .to_string(),
        "visible history event collision for alice_johnson: 00000000000000000001-vh_collision.json"
    );

    let mut invalid_sequence_event = history_event(1, "vh_bad_seq", "create");
    invalid_sequence_event["seq"] = json!(1.5);
    write_json(
        temporary.path(),
        "entities/invalid_seq/history/events/00000000000000000001-vh_bad_seq.json",
        &invalid_sequence_event,
    );
    let invalid_sequence = &read_visible_history(temporary.path(), "invalid_seq").unwrap()[0];
    assert_eq!(
        invalid_sequence.sequence().unwrap_err().to_string(),
        "history event seq must be an integer"
    );

    write_json(
        temporary.path(),
        "entities/invalid_version/history/events/00000000000000000001-bad.json",
        &history_event(1, "bad", "create"),
    );
    let invalid_version = &read_visible_history(temporary.path(), "invalid_version").unwrap()[0];
    assert_eq!(
        invalid_version.version_id().unwrap_err().to_string(),
        "history event has an invalid version_id"
    );

    let merge = history_event(1, "vh_merge", "merge");
    write_json(
        temporary.path(),
        "entities/restore/history/events/00000000000000000001-vh_merge.json",
        &merge,
    );
    let merge_events = read_visible_history(temporary.path(), "restore").unwrap();
    assert_eq!(
        guard_restore_does_not_cross_merge(&merge_events[0], &merge_events)
            .unwrap_err()
            .to_string(),
        "that version is a merge, and a merge can't be restored or undone"
    );

    write_json(
        temporary.path(),
        "entities/restore_later/history/events/00000000000000000001-vh_target.json",
        &history_event(1, "vh_target", "create"),
    );
    write_json(
        temporary.path(),
        "entities/restore_later/history/events/00000000000000000002-vh_later_merge.json",
        &history_event(2, "vh_later_merge", "merge_undo"),
    );
    let later_events = read_visible_history(temporary.path(), "restore_later").unwrap();
    assert_eq!(
        guard_restore_does_not_cross_merge(&later_events[0], &later_events)
            .unwrap_err()
            .to_string(),
        "that version is from before a merge, and a merge can't be undone"
    );

    write_text(temporary.path(), "entities/not_object/entity.json", "[]");
    assert!(
        read_entity_identity(temporary.path(), "not_object")
            .unwrap()
            .is_none()
    );
    assert_eq!(
        fs::read(temporary.path().join("entities/not_object/entity.json")).unwrap(),
        b"[]",
        "ordinary identity reads preserve malformed evidence for explicit repair"
    );

    write_text(
        temporary.path(),
        "entities/not_event/history/events/00000000000000000001-vh_array.json",
        "[]",
    );
    assert_eq!(
        read_visible_history(temporary.path(), "not_event")
            .unwrap_err()
            .to_string(),
        format!(
            "history event is not an object: {}",
            temporary
                .path()
                .join("entities/not_event/history/events/00000000000000000001-vh_array.json")
                .display()
        )
    );
}

#[test]
fn reconciliation_fixture_cases_match_recorded_outcomes() {
    let fixture = fixture();
    let cases = fixture["reconciliation"]["cases"].as_array().unwrap();
    assert_eq!(
        cases.len(),
        fixture["reconciliation"]["case_count"].as_u64().unwrap() as usize
    );
    assert!(
        fixture["reconciliation"]["absent_by_design"]
            .as_str()
            .unwrap()
            .contains("There is no key-order case")
    );

    for case in cases {
        let temporary = TempDir::new();
        let entity_dir = case["entity_dir"].as_str().unwrap_or("alice_johnson");
        write_json(
            temporary.path(),
            &format!("entities/{entity_dir}/entity.json"),
            &case["disk"],
        );
        let mut event = fixture["inputs"]["history_event"].clone();
        event["identity_before"] = case["before"].clone();
        event["identity_after"] = case["after"].clone();
        event["entity_id"] = Value::String(entity_dir.to_owned());
        write_json(
            temporary.path(),
            &format!("entities/{entity_dir}/history/prepared/vh_case/event.json"),
            &event,
        );

        let identity = read_entity_identity(temporary.path(), entity_dir).unwrap();
        let prepared = read_prepared_history(temporary.path(), entity_dir).unwrap();
        let actual =
            classify_prepared_history(entity_dir, &prepared[0].event, identity.as_ref()).unwrap();
        let expected = match case["outcome"].as_str().unwrap() {
            "publish" => PreparedHistoryOutcome::Publish,
            "discard" => PreparedHistoryOutcome::Discard,
            "repair_required" => PreparedHistoryOutcome::RepairRequired,
            outcome => panic!("unknown fixture outcome: {outcome}"),
        };
        assert_eq!(actual, expected, "{}", case["note"]);
    }
}

#[test]
fn identity_writer_runs_every_reconciliation_fixture_case() {
    let fixture = fixture();
    let cases = fixture["reconciliation"]["cases"].as_array().unwrap();
    assert_eq!(
        cases.len(),
        fixture["reconciliation"]["case_count"].as_u64().unwrap() as usize
    );

    for case in cases {
        let temporary = TempDir::new();
        let entity_dir = case["entity_dir"].as_str().unwrap_or("alice_johnson");
        let mut disk = case["disk"].clone();
        if disk.get("id").is_none() {
            disk["id"] = Value::String(entity_dir.to_owned());
        }
        write_json(
            temporary.path(),
            &format!("entities/{entity_dir}/entity.json"),
            &disk,
        );
        let mut event = fixture["inputs"]["history_event"].clone();
        event["entity_id"] = Value::String(entity_dir.to_owned());
        event["identity_before"] = case["before"].clone();
        event["identity_after"] = case["after"].clone();
        write_json(
            temporary.path(),
            &format!("entities/{entity_dir}/history/prepared/vh_case/event.json"),
            &event,
        );

        let outcome = case["outcome"].as_str().unwrap();
        let result = save_entity_identity(temporary.path(), entity_dir, &disk, None);
        match outcome {
            "publish" => {
                assert!(!result.unwrap().changed, "{}", case["note"]);
                assert_eq!(
                    read_visible_history(temporary.path(), entity_dir)
                        .unwrap()
                        .len(),
                    1
                );
                assert!(
                    read_prepared_history(temporary.path(), entity_dir)
                        .unwrap()
                        .is_empty()
                );
            }
            "discard" => {
                assert!(!result.unwrap().changed, "{}", case["note"]);
                assert!(
                    read_visible_history(temporary.path(), entity_dir)
                        .unwrap()
                        .is_empty()
                );
                assert!(
                    read_prepared_history(temporary.path(), entity_dir)
                        .unwrap()
                        .is_empty()
                );
            }
            "repair_required" => {
                assert!(matches!(
                    result,
                    Err(EntityWriteError::ReconciliationRepairRequired { .. })
                ));
                assert_eq!(
                    read_prepared_history(temporary.path(), entity_dir)
                        .unwrap()
                        .len(),
                    1
                );
            }
            unexpected => panic!("unexpected reconciliation outcome: {unexpected}"),
        }
    }
}

#[test]
fn numeric_history_comparison_preserves_integer_float_boundaries() {
    let boundary = TempDir::new();
    let mut integer = history_event(1, "vh_boundary", "update");
    integer["identity_after"] = json!({"created_at": i64::MAX});
    let mut rounded_float = history_event(1, "vh_boundary", "update");
    rounded_float["identity_after"] = json!({"created_at": 9223372036854775808.0});
    write_json(
        boundary.path(),
        "entities/alice_johnson/history/events/00000000000000000001-a.json",
        &integer,
    );
    write_json(
        boundary.path(),
        "entities/alice_johnson/history/events/00000000000000000001-b.json",
        &rounded_float,
    );
    let events = read_visible_history(boundary.path(), "alice_johnson").unwrap();
    assert!(guard_visible_event_collision("alice_johnson", &events[1], Some(&events[0])).is_err());

    let normal = TempDir::new();
    let mut integer = history_event(1, "vh_normal", "update");
    integer["identity_after"] = json!({"created_at": 1785889922582_i64});
    let mut float = history_event(1, "vh_normal", "update");
    float["identity_after"] = json!({"created_at": 1785889922582.0});
    write_json(
        normal.path(),
        "entities/alice_johnson/history/events/00000000000000000001-a.json",
        &integer,
    );
    write_json(
        normal.path(),
        "entities/alice_johnson/history/events/00000000000000000001-b.json",
        &float,
    );
    let events = read_visible_history(normal.path(), "alice_johnson").unwrap();
    guard_visible_event_collision("alice_johnson", &events[1], Some(&events[0])).unwrap();
}

#[test]
fn ambiguity_fixture_rows_obey_strict_validation_in_order() {
    let fixture = fixture();
    let rows = fixture["negative"]["ambiguity_rows"].as_array().unwrap();
    assert_eq!(
        rows.len(),
        fixture["negative"]["row_count"].as_u64().unwrap() as usize
    );

    for fixture_row in rows {
        let temporary = TempDir::new();
        write_json(
            temporary.path(),
            "entities/ambiguities.jsonl",
            &fixture_row["row"],
        );
        assert_ambiguity_refusal(
            temporary.path(),
            fixture_row["refusal"].as_str().unwrap(),
            1,
        );
    }
}

#[test]
fn ambiguity_rescope_updates_a_facet_scope_and_its_identifier() {
    let temporary = TempDir::new();
    let mut row = valid_ambiguity_row();
    row["scope"] = json!({"kind": "facet", "facet": "old"});
    let normalized_query = row["normalized_query"].as_str().unwrap().to_owned();
    row["ambiguity_id"] = json!(ambiguity_id(&format!("facet:old|{normalized_query}")));
    write_json(temporary.path(), "entities/ambiguities.jsonl", &row);

    let report = rescope_facet_ambiguities(temporary.path(), "old", "new").unwrap();
    let rows = read_ambiguities(temporary.path(), MalformedPolicy::Raise).unwrap();

    assert_eq!(report.rewritten_ambiguity_ids.len(), 1);
    assert_eq!(rows[0]["scope"]["facet"], "new");
    assert_eq!(
        rows[0]["ambiguity_id"],
        ambiguity_id(&format!("facet:new|{normalized_query}"))
    );
}

#[test]
fn ambiguity_rescope_updates_facet_origins_without_changing_journal_scope() {
    let temporary = TempDir::new();
    let mut row = valid_ambiguity_row();
    row["origins"] = json!([{
        "lane": "facet",
        "facet": "old",
        "path": "facets/old/entities/alice/entity.json"
    }]);
    row["origin_keys"] = json!(["stale"]);
    write_json(temporary.path(), "entities/ambiguities.jsonl", &row);

    let report = rescope_facet_ambiguities(temporary.path(), "old", "new").unwrap();
    let rows = read_ambiguities(temporary.path(), MalformedPolicy::Raise).unwrap();

    assert_eq!(
        report.rewritten_ambiguity_ids,
        vec![row["ambiguity_id"].as_str().unwrap().to_owned()]
    );
    assert_eq!(rows[0]["scope"]["kind"], "journal");
    assert!(rows[0]["scope"].get("facet").is_none());
    assert_eq!(rows[0]["origins"][0]["facet"], "new");
    assert_eq!(
        rows[0]["origins"][0]["path"],
        "facets/new/entities/alice/entity.json"
    );
    assert_eq!(
        rows[0]["origin_keys"][0],
        "{\"facet\":\"new\",\"lane\":\"facet\",\"path\":\"facets/new/entities/alice/entity.json\"}"
    );
}

#[test]
fn ambiguity_rescope_updates_prior_choice_replacement_origins() {
    let temporary = TempDir::new();
    let mut row = valid_ambiguity_row();
    row["audit"]["prior_choices"] = json!([{
        "resolved_entity_id": "alice_chen",
        "resolved_at": "2026-08-04T00:00:00Z",
        "replaced_at": "2026-08-05T00:00:00Z",
        "replaced_by_origin": {
            "lane": "facet",
            "facet": "old",
            "path": "facets/old/entities/alice/entity.json"
        }
    }]);
    write_json(temporary.path(), "entities/ambiguities.jsonl", &row);

    let report = rescope_facet_ambiguities(temporary.path(), "old", "new").unwrap();
    let rows = read_ambiguities(temporary.path(), MalformedPolicy::Raise).unwrap();

    assert_eq!(
        report.rewritten_ambiguity_ids,
        vec![row["ambiguity_id"].as_str().unwrap().to_owned()]
    );
    assert_eq!(
        rows[0]["audit"]["prior_choices"][0]["replaced_by_origin"]["facet"],
        "new"
    );
    assert_eq!(
        rows[0]["audit"]["prior_choices"][0]["replaced_by_origin"]["path"],
        "facets/new/entities/alice/entity.json"
    );
}

#[test]
fn ambiguity_reader_distinguishes_malformed_non_object_and_lenient_rows() {
    let fixture = fixture();
    let temporary = TempDir::new();
    let invalid_row = &fixture["negative"]["ambiguity_rows"][0]["row"];
    let contents = format!(
        "\nnot json\n[1, 2, 3]\n{}\n",
        serde_json::to_string(invalid_row).unwrap()
    );
    write_text(temporary.path(), "entities/ambiguities.jsonl", &contents);

    assert_ambiguity_refusal(temporary.path(), "malformed JSON", 2);

    write_text(
        temporary.path(),
        "entities/ambiguities.jsonl",
        "[1, 2, 3]\n",
    );
    assert_ambiguity_refusal(temporary.path(), "expected object, got list", 1);

    write_json(temporary.path(), "entities/ambiguities.jsonl", invalid_row);
    let lenient = read_ambiguities(temporary.path(), MalformedPolicy::Skip).unwrap();
    assert_eq!(lenient, vec![invalid_row.clone()]);
}

#[test]
fn zero_byte_ambiguities_are_empty_under_strict_reading() {
    let temporary = TempDir::new();
    write_bytes(temporary.path(), "entities/ambiguities.jsonl", b"");
    assert!(
        read_ambiguities(temporary.path(), MalformedPolicy::Raise)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn ambiguity_reader_keeps_u2028_inside_a_single_jsonl_row() {
    let fixture = fixture();
    let temporary = TempDir::new();
    let mut row = fixture["inputs"]["ambiguity_rows"][0].clone();
    row["latest_query"] = Value::String("Alice\u{2028}Example".to_owned());
    write_text(
        temporary.path(),
        "entities/ambiguities.jsonl",
        &format!("{}\n", serde_json::to_string(&row).unwrap()),
    );
    let rows = read_ambiguities(temporary.path(), MalformedPolicy::Raise).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["latest_query"], "Alice\u{2028}Example");
}

#[test]
fn resolved_ambiguity_choice_is_always_strict() {
    let fixture = fixture();
    let temporary = TempDir::new();
    write_text(
        temporary.path(),
        "entities/ambiguities.jsonl",
        artifact(&fixture, "entities/ambiguities.jsonl"),
    );
    let scope = json!({"kind": "facet", "facet": "work"});
    let choice = load_resolved_ambiguity_choice(temporary.path(), &scope, "strasse")
        .unwrap()
        .expect("fixture contains a resolved choice");
    assert_eq!(choice["resolved_entity_id"], "strasse_handels_gmbh");

    write_text(temporary.path(), "entities/ambiguities.jsonl", "not json\n");
    assert_ambiguity_refusal(temporary.path(), "malformed JSON", 1);
    assert!(load_resolved_ambiguity_choice(temporary.path(), &scope, "strasse").is_err());
}

#[test]
fn ambiguity_missing_last_seen_is_rejected() {
    let mut row = valid_ambiguity_row();
    row.as_object_mut().unwrap().remove("last_seen");
    assert_manual_ambiguity_refusal(row, "missing last_seen");
}

#[test]
fn ambiguity_resolved_without_timestamp_is_rejected() {
    let mut row = valid_ambiguity_row();
    row["status"] = json!("resolved");
    row["resolved_entity_id"] = json!("alice_chen");
    assert_manual_ambiguity_refusal(row, "resolved row has no timestamp");
}

#[test]
fn ambiguity_non_object_ranked_candidate_is_rejected() {
    let mut row = valid_ambiguity_row();
    row["ranked_candidates"] = json!(["not an object"]);
    assert_manual_ambiguity_refusal(row, "ranked candidate is not an object");
}

#[test]
fn ambiguity_non_list_origins_or_keys_are_rejected() {
    let mut row = valid_ambiguity_row();
    row["origins"] = json!({});
    assert_manual_ambiguity_refusal(row, "origins/origin_keys is not a list");
}

#[test]
fn ambiguity_non_object_origin_is_rejected() {
    let mut row = valid_ambiguity_row();
    row["origins"] = json!(["not an object"]);
    assert_manual_ambiguity_refusal(row, "origin is not an object");
}

#[test]
fn ambiguity_origin_with_non_string_value_is_rejected() {
    let mut row = valid_ambiguity_row();
    row["origins"][0]["rank"] = json!(1);
    assert_manual_ambiguity_refusal(row, "origin contains a non-string value");
}

#[test]
fn ambiguity_invalid_origin_key_is_rejected() {
    let mut row = valid_ambiguity_row();
    row["origin_keys"] = json!([""]);
    assert_manual_ambiguity_refusal(row, "origin_keys contains an invalid key");
}

#[test]
fn ambiguity_non_object_prior_choice_is_rejected() {
    let mut row = valid_ambiguity_row();
    row["audit"]["prior_choices"] = json!(["not an object"]);
    assert_manual_ambiguity_refusal(row, "prior choice is not an object");
}

#[test]
fn ambiguity_prior_without_resolved_at_is_rejected() {
    let mut row = valid_ambiguity_row();
    row["audit"]["prior_choices"] = json!([valid_prior_choice()]);
    row["audit"]["prior_choices"][0]
        .as_object_mut()
        .unwrap()
        .remove("resolved_at");
    assert_manual_ambiguity_refusal(row, "prior choice has no resolved_at");
}

#[test]
fn ambiguity_prior_without_replaced_at_is_rejected() {
    let mut row = valid_ambiguity_row();
    row["audit"]["prior_choices"] = json!([valid_prior_choice()]);
    row["audit"]["prior_choices"][0]
        .as_object_mut()
        .unwrap()
        .remove("replaced_at");
    assert_manual_ambiguity_refusal(row, "prior choice has no replaced_at");
}

#[test]
fn ambiguity_invalid_prior_choice_origin_is_rejected() {
    let mut row = valid_ambiguity_row();
    row["audit"]["prior_choices"] = json!([valid_prior_choice()]);
    row["audit"]["prior_choices"][0]["replaced_by_origin"] = json!({"lane": ""});
    assert_manual_ambiguity_refusal(row, "invalid prior-choice origin");
}

#[test]
fn identity_map_fixture_cases_match_recorded_results() {
    let fixture = fixture();
    let cases = fixture["identity_map"]["cases"].as_array().unwrap();
    assert_eq!(
        cases.len(),
        fixture["identity_map"]["case_count"].as_u64().unwrap() as usize
    );

    for case in cases {
        let temporary = TempDir::new();
        let store = case["store"].as_object().unwrap();
        for (entity_dir, record) in store {
            let relative = format!("entities/{entity_dir}/entity.json");
            match record.as_str() {
                Some(raw) => write_text(temporary.path(), &relative, raw),
                None => write_json(temporary.path(), &relative, record),
            }
        }

        let map = read_identity_map(temporary.path()).unwrap();
        let expected = case["resolves"].as_object().unwrap();
        assert_eq!(map.resolved.len(), expected.len(), "{}", case["note"]);
        for (identity_id, directory) in expected {
            assert_eq!(
                map.resolved.get(identity_id),
                Some(&directory.as_str().unwrap().to_owned()),
                "{}",
                case["note"]
            );
        }
        if let Some(identity_ids) = case["does_not_resolve"].as_array() {
            for identity_id in identity_ids {
                assert!(!map.resolved.contains_key(identity_id.as_str().unwrap()));
            }
        }
        if let Some(entry_count) = case.get("entry_count").and_then(Value::as_u64) {
            assert_eq!(map.resolved.len(), entry_count as usize);
        }
        if let Some(store_entity_count) = case.get("store_entity_count").and_then(Value::as_u64) {
            assert_eq!(store.len(), store_entity_count as usize);
        }
        if let Some(loser) = case
            .get("loser")
            .and_then(Value::as_str)
            .and_then(|loser| map.losers.iter().find(|actual| actual.entity_dir == loser))
        {
            if loser.entity_dir == "broken" {
                assert!(matches!(
                    loser.reason,
                    IdentityMapLoserReason::Malformed { .. }
                ));
            } else {
                assert_eq!(loser.reason, IdentityMapLoserReason::CollisionLost);
            }
        }
    }
}

#[test]
fn public_readers_leave_the_fixture_tree_unchanged() {
    let fixture = fixture();
    let temporary = TempDir::new();
    write_text(
        temporary.path(),
        "entities/alice_johnson/entity.json",
        artifact(&fixture, "entities/{id}/entity.json"),
    );
    write_text(
        temporary.path(),
        "entities/alice_johnson/history/events/00000000000000000001-vh_fixture.json",
        artifact(
            &fixture,
            "entities/{id}/history/events/{seq}-{version_id}.json",
        ),
    );
    write_text(
        temporary.path(),
        "entities/alice_johnson/history/prepared/vh_fixture/event.json",
        artifact(
            &fixture,
            "entities/{id}/history/events/{seq}-{version_id}.json",
        ),
    );
    write_text(
        temporary.path(),
        "entities/ambiguities.jsonl",
        artifact(&fixture, "entities/ambiguities.jsonl"),
    );
    write_text(
        temporary.path(),
        "entities/ambiguities.jsonl.lock",
        "lock sidecar",
    );

    let before = tree_hash(temporary.path());
    assert!(
        read_entity_identity(temporary.path(), "alice_johnson")
            .unwrap()
            .is_some()
    );
    assert!(
        !read_visible_history(temporary.path(), "alice_johnson")
            .unwrap()
            .is_empty()
    );
    assert!(
        !read_prepared_history(temporary.path(), "alice_johnson")
            .unwrap()
            .is_empty()
    );
    assert!(
        !read_ambiguities(temporary.path(), MalformedPolicy::Raise)
            .unwrap()
            .is_empty()
    );
    assert!(
        !read_ambiguities(temporary.path(), MalformedPolicy::Skip)
            .unwrap()
            .is_empty()
    );
    assert!(
        !read_identity_map(temporary.path())
            .unwrap()
            .resolved
            .is_empty()
    );
    assert_eq!(tree_hash(temporary.path()), before);
}

#[test]
fn identity_writer_addresses_the_effective_identity_not_the_directory_name() {
    let fixture = fixture();
    let case = &fixture["identity_map"]["cases"][3];
    let temporary = TempDir::new();
    for (directory, record) in case["store"].as_object().unwrap() {
        write_json(
            temporary.path(),
            &format!("entities/{directory}/entity.json"),
            record,
        );
    }
    let mut identity = case["store"]["alpha"].clone();
    identity["name"] = json!("Alpha updated");

    let result = save_entity_identity(temporary.path(), "beta", &identity, None).unwrap();

    assert_eq!(result.entity_dir, "alpha");
    assert_eq!(
        read_entity_identity(temporary.path(), "alpha")
            .unwrap()
            .unwrap()
            .value()["name"],
        "Alpha updated"
    );
    assert_eq!(
        read_entity_identity(temporary.path(), "beta")
            .unwrap()
            .unwrap()
            .value()["name"],
        "Beta"
    );
    let event = result.event.unwrap();
    assert_eq!(event["entity_id"], "alpha");
    assert_eq!(event["identity_after"]["id"], "beta");
}

#[test]
fn a_save_reads_the_identities_once_and_retires_obsolete_cache() {
    let temporary = TempDir::new();
    // An id held by two folders, one held by a folder of another name, and
    // one a folder of another name takes from the folder named for it.
    for (dir, id) in [
        ("alice", "alice"),
        ("alice_2", "alice"),
        ("robert", "bob"),
        ("zed", "erin"),
    ] {
        write_json(
            temporary.path(),
            &format!("entities/{dir}/entity.json"),
            &json!({"id": id, "name": id, "type": "Person"}),
        );
    }
    // Two folders that say no id: each is the entity its own name is.
    for dir in ["dana", "erin"] {
        write_json(
            temporary.path(),
            &format!("entities/{dir}/entity.json"),
            &json!({"name": dir, "type": "Person"}),
        );
    }
    let cache_path = temporary.path().join("entities/.identity-map-cache.json");
    let saves = [
        // A new id, an id in a folder of another name, an id two folders hold.
        ("carol", json!({"name": "Carol", "type": "Person"})),
        ("bob", json!({"name": "Bob", "type": "Person"})),
        ("alice", json!({"name": "Alice", "type": "Person"})),
        // An id only its folder's name gives, and one that folder loses.
        ("dana", json!({"name": "Dana", "type": "Person"})),
        ("erin", json!({"name": "Erin", "type": "Person"})),
    ];
    for (id, identity) in saves {
        write_json(
            temporary.path(),
            "entities/.identity-map-cache.json",
            &json!({"schema_version": 1, "resolved": {"stale": "stale"}}),
        );
        let _ = fs::remove_dir_all(solstone_core_indexer_todo::root(temporary.path()));
        crate::reset_test_counters();
        let saved = save_entity_identity(temporary.path(), id, &identity, None).unwrap();
        assert!(saved.changed, "{id}");
        assert_eq!(crate::entities_dir_listing_count(), 1, "{id}");
        assert!(!cache_path.exists(), "{id}: stale cache must be retired");
        let todo = solstone_core_indexer_todo::inspect(temporary.path()).unwrap();
        assert!(todo.keys.iter().any(|k| k == "@entity-search"), "{id}");
    }
    let live = read_identity_map(temporary.path()).unwrap().resolved;
    assert_eq!(live["carol"], "carol");
    assert_eq!(live["bob"], "robert");
    assert_eq!(live["alice"], "alice");
    assert_eq!(live["dana"], "dana");
    assert_eq!(live["erin"], "zed");
}

#[test]
fn identity_writer_preserves_identity_artifact_bytes_and_notifies_search() {
    let fixture = fixture();
    let temporary = TempDir::new();
    let identity: Value =
        serde_json::from_str(artifact(&fixture, "entities/{id}/entity.json")).unwrap();

    let result = save_entity_identity(temporary.path(), "alice_johnson", &identity, None).unwrap();

    assert!(result.changed);
    assert_eq!(
        fs::read(temporary.path().join("entities/alice_johnson/entity.json")).unwrap(),
        artifact(&fixture, "entities/{id}/entity.json").as_bytes()
    );
    #[cfg(unix)]
    assert_eq!(
        std::os::unix::fs::PermissionsExt::mode(
            &fs::metadata(temporary.path().join("entities/alice_johnson/entity.json"))
                .unwrap()
                .permissions()
        ) & 0o777,
        0o600
    );
    assert!(
        !temporary
            .path()
            .join("entities/.identity-map-cache.json")
            .exists()
    );
    assert_eq!(
        read_identity_map(temporary.path())
            .unwrap()
            .resolved
            .get("alice_johnson"),
        Some(&"alice_johnson".to_owned())
    );
    let todo = solstone_core_indexer_todo::inspect(temporary.path()).unwrap();
    assert!(todo.keys.iter().any(|k| k == "@entity-search"));
}

#[test]
fn identity_writer_preserves_unicode_identity_artifact_bytes() {
    let fixture = fixture();
    let temporary = TempDir::new();
    let identity: Value =
        serde_json::from_str(artifact(&fixture, "entities/{id}/entity.json (unicode)")).unwrap();

    save_entity_identity(temporary.path(), "jose_garcia", &identity, None).unwrap();

    assert_eq!(
        fs::read(temporary.path().join("entities/jose_garcia/entity.json")).unwrap(),
        artifact(&fixture, "entities/{id}/entity.json (unicode)").as_bytes()
    );
}

#[test]
fn history_writer_serializes_the_history_artifact_byte_exactly() {
    let fixture = fixture();
    let temporary = TempDir::new();
    let event: Value = serde_json::from_str(artifact(
        &fixture,
        "entities/{id}/history/events/{seq}-{version_id}.json",
    ))
    .unwrap();
    let path = temporary.path().join("event.json");

    write_history_event_json_for_test(&path, &event).unwrap();

    assert_eq!(
        fs::read(path).unwrap(),
        artifact(
            &fixture,
            "entities/{id}/history/events/{seq}-{version_id}.json"
        )
        .as_bytes()
    );
}

#[test]
fn identity_writer_stamps_the_addressed_id_and_refuses_to_clobber_a_create_destination() {
    let temporary = TempDir::new();
    let payload = json!({"name": "Alice"});

    save_entity_identity(temporary.path(), "alice", &payload, None).unwrap();
    let written = read_entity_identity(temporary.path(), "alice")
        .unwrap()
        .expect("writer created identity");
    assert_eq!(written.value()["id"], "alice");

    write_bytes(temporary.path(), "entities/different/entity.json", b"");
    let before = fs::read(temporary.path().join("entities/different/entity.json")).unwrap();
    let error = save_entity_identity(
        temporary.path(),
        "different",
        &json!({"id": "different", "name": "Different"}),
        None,
    )
    .unwrap_err();
    assert!(matches!(
        error,
        EntityWriteError::CreateDestinationOccupied { .. }
    ));
    assert_eq!(
        fs::read(temporary.path().join("entities/different/entity.json")).unwrap(),
        before
    );
}

#[cfg(unix)]
#[test]
fn identity_writer_refuses_a_dangling_create_destination() {
    let temporary = TempDir::new();
    let directory = temporary.path().join("entities/dangling");
    fs::create_dir_all(&directory).unwrap();
    let destination = directory.join("entity.json");
    symlink(directory.join("missing-target.json"), &destination).unwrap();

    let error = save_entity_identity(
        temporary.path(),
        "dangling",
        &json!({"id": "dangling", "name": "Dangling"}),
        None,
    )
    .unwrap_err();

    assert!(matches!(
        error,
        EntityWriteError::CreateDestinationOccupied { .. }
    ));
    assert!(
        fs::symlink_metadata(destination)
            .unwrap()
            .file_type()
            .is_symlink()
    );
}

#[test]
fn identity_writer_noop_leaves_identity_history_cache_and_search_unchanged() {
    let temporary = TempDir::new();
    let payload = json!({"id": "alice", "name": "Alice"});
    save_entity_identity(temporary.path(), "alice", &payload, None).unwrap();
    let identity_path = temporary.path().join("entities/alice/entity.json");
    let cache_path = temporary.path().join("entities/.identity-map-cache.json");
    // Seed a stale cache and clear the search queue after the initial save so
    // the no-op assertions below are non-vacuous.
    write_json(
        temporary.path(),
        "entities/.identity-map-cache.json",
        &json!({"schema_version": 1, "resolved": {"alice": "alice"}}),
    );
    let _ = fs::remove_dir_all(solstone_core_indexer_todo::root(temporary.path()));
    let identity_before = fs::read(&identity_path).unwrap();
    let cache_before = fs::read(&cache_path).unwrap();
    let events_before = fs::read_dir(temporary.path().join("entities/alice/history/events"))
        .unwrap()
        .count();

    let result = save_entity_identity(temporary.path(), "alice", &payload, None).unwrap();

    assert!(!result.changed);
    assert!(result.event.is_none());
    assert_eq!(fs::read(identity_path).unwrap(), identity_before);
    assert_eq!(fs::read(cache_path).unwrap(), cache_before);
    assert!(
        !solstone_core_indexer_todo::inspect(temporary.path())
            .unwrap()
            .keys
            .iter()
            .any(|k| k == "@entity-search")
    );
    assert_eq!(
        fs::read_dir(temporary.path().join("entities/alice/history/events"))
            .unwrap()
            .count(),
        events_before
    );
}

#[test]
fn identity_writer_reconciles_every_recorded_crash_boundary_before_mutating() {
    let fixture = fixture();
    let cases = fixture["crash_boundaries"]["cases"].as_array().unwrap();
    assert_eq!(
        cases.len(),
        fixture["crash_boundaries"]["case_count"].as_u64().unwrap() as usize
    );

    // Keep this divergent so directory reconstruction cannot satisfy the case.
    let entity_dir = "alpha";
    let identity_id = "beta";
    let before = json!({"id": identity_id, "name": "Before"});
    let after = json!({"id": identity_id, "name": "After"});
    for case in cases {
        let temporary = TempDir::new();
        let on_disk = if case["identity_on_disk"] == "before" {
            &before
        } else {
            &after
        };
        write_json(
            temporary.path(),
            &format!("entities/{entity_dir}/entity.json"),
            on_disk,
        );
        if case["staged_events"].as_u64() == Some(1) {
            let mut event = history_event(1, "vh_crash", "update");
            event["entity_id"] = Value::String(entity_dir.to_owned());
            event["identity_before"] = before.clone();
            event["identity_after"] = after.clone();
            write_json(
                temporary.path(),
                &format!("entities/{entity_dir}/history/prepared/vh_crash/event.json"),
                &event,
            );
        }
        if case["staged_events"].as_u64() == Some(0)
            && case["visible_events_after"].as_u64().unwrap_or(0) > 0
        {
            let mut event = history_event(1, "vh_crash", "update");
            event["entity_id"] = Value::String(entity_dir.to_owned());
            event["identity_before"] = before.clone();
            event["identity_after"] = after.clone();
            write_json(
                temporary.path(),
                &format!("entities/{entity_dir}/history/events/00000000000000000001-vh_crash.json"),
                &event,
            );
        }

        let requested = if case["change_survives"] == true {
            &after
        } else {
            &before
        };
        let result = save_entity_identity(temporary.path(), identity_id, requested, None).unwrap();

        assert!(!result.changed, "{}", case["note"]);
        assert_eq!(
            read_visible_history(temporary.path(), entity_dir)
                .unwrap()
                .len(),
            case["visible_events_after"].as_u64().unwrap() as usize,
            "{}",
            case["note"]
        );
        assert!(
            read_prepared_history(temporary.path(), entity_dir)
                .unwrap()
                .is_empty(),
            "{}",
            case["note"]
        );
    }
}

#[test]
fn identity_writer_uses_the_reader_sequence_accessor() {
    let temporary = TempDir::new();
    write_json(
        temporary.path(),
        "entities/alice/entity.json",
        &json!({"id": "alice", "name": "Before"}),
    );
    let mut boolean_sequence = history_event(1, "vh_boolean", "create");
    boolean_sequence["seq"] = Value::Bool(true);
    write_json(
        temporary.path(),
        "entities/alice/history/events/00000000000000000001-vh_boolean.json",
        &boolean_sequence,
    );
    let result = save_entity_identity(
        temporary.path(),
        "alice",
        &json!({"id": "alice", "name": "After"}),
        None,
    )
    .unwrap();
    assert_eq!(result.event.unwrap()["seq"], 2);
}

#[test]
fn identity_write_failure_cannot_publish_a_visible_event_first() {
    let temporary = TempDir::new();
    set_forced_identity_write_failure(true);

    let result = save_entity_identity(
        temporary.path(),
        "alice",
        &json!({"id": "alice", "name": "Alice"}),
        None,
    );
    set_forced_identity_write_failure(false);
    assert!(result.is_err());
    assert!(
        read_visible_history(temporary.path(), "alice")
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        read_prepared_history(temporary.path(), "alice")
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn prepared_publish_is_idempotent_and_keeps_staging_on_visible_collision() {
    let identity = json!({"id": "alice", "name": "After"});
    let mut event = history_event(1, "vh_same", "update");
    event["entity_id"] = json!("alice");
    event["identity_before"] = json!({"id": "alice", "name": "Before"});
    event["identity_after"] = identity.clone();

    let identical = TempDir::new();
    write_json(identical.path(), "entities/alice/entity.json", &identity);
    write_json(
        identical.path(),
        "entities/alice/history/prepared/vh_same/event.json",
        &event,
    );
    write_json(
        identical.path(),
        "entities/alice/history/events/00000000000000000001-vh_same.json",
        &event,
    );
    let visible_before = fs::read(
        identical
            .path()
            .join("entities/alice/history/events/00000000000000000001-vh_same.json"),
    )
    .unwrap();
    assert!(
        !save_entity_identity(identical.path(), "alice", &identity, None)
            .unwrap()
            .changed
    );
    assert!(
        read_prepared_history(identical.path(), "alice")
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        fs::read(
            identical
                .path()
                .join("entities/alice/history/events/00000000000000000001-vh_same.json"),
        )
        .unwrap(),
        visible_before
    );

    let collision = TempDir::new();
    write_json(collision.path(), "entities/alice/entity.json", &identity);
    write_json(
        collision.path(),
        "entities/alice/history/prepared/vh_same/event.json",
        &event,
    );
    let mut different = event.clone();
    different["caller"] = json!("different");
    write_json(
        collision.path(),
        "entities/alice/history/events/00000000000000000001-vh_same.json",
        &different,
    );
    let staged_path = collision
        .path()
        .join("entities/alice/history/prepared/vh_same/event.json");
    let staged_before = fs::read(&staged_path).unwrap();
    assert!(matches!(
        save_entity_identity(collision.path(), "alice", &identity, None),
        Err(EntityWriteError::Read(_))
    ));
    assert_eq!(fs::read(staged_path).unwrap(), staged_before);
}

#[test]
fn reconciliation_refusal_keeps_only_the_expected_partial_reconciliation() {
    let actual = TempDir::new();
    let expected = TempDir::new();
    let current = json!({"id": "alice", "name": "After"});
    let before = json!({"id": "alice", "name": "Before"});
    let unrelated = json!({"id": "alice", "name": "Unrelated"});
    let mut publish = history_event(1, "vh_publish", "update");
    publish["entity_id"] = json!("alice");
    publish["identity_before"] = before;
    publish["identity_after"] = current.clone();
    let mut repair = history_event(2, "vh_repair", "update");
    repair["entity_id"] = json!("alice");
    repair["identity_before"] = json!({"id": "alice", "name": "Else"});
    repair["identity_after"] = unrelated;

    write_json(actual.path(), "entities/alice/entity.json", &current);
    write_json(
        actual.path(),
        "entities/alice/history/prepared/vh_a/event.json",
        &publish,
    );
    write_json(
        actual.path(),
        "entities/alice/history/prepared/vh_b/event.json",
        &repair,
    );
    write_json(expected.path(), "entities/alice/entity.json", &current);
    write_history_event_json_for_test(
        &expected
            .path()
            .join("entities/alice/history/events/00000000000000000001-vh_publish.json"),
        &publish,
    )
    .unwrap();
    write_json(
        expected.path(),
        "entities/alice/history/prepared/vh_b/event.json",
        &repair,
    );
    fs::create_dir_all(expected.path().join("health/locks")).unwrap();

    assert!(matches!(
        save_entity_identity(actual.path(), "alice", &current, None),
        Err(EntityWriteError::ReconciliationRepairRequired { .. })
    ));
    assert_eq!(
        tree_hash_excluding_locks(actual.path()),
        tree_hash_excluding_locks(expected.path())
    );
}

#[test]
fn reconciliation_reporting_repair_failure_reports_durable_prefix_and_preserves_unreconciled() {
    let actual = TempDir::new();
    let current = json!({"id": "alice", "name": "After"});
    let before = json!({"id": "alice", "name": "Before"});
    let unrelated = json!({"id": "alice", "name": "Unrelated"});

    let mut publish = history_event(1, "vh_publish", "update");
    publish["entity_id"] = json!("alice");
    publish["identity_before"] = before;
    publish["identity_after"] = current.clone();

    let mut repair = history_event(2, "vh_repair", "update");
    repair["entity_id"] = json!("alice");
    repair["identity_before"] = json!({"id": "alice", "name": "Else"});
    repair["identity_after"] = unrelated;

    write_json(actual.path(), "entities/alice/entity.json", &current);
    write_json(
        actual.path(),
        "entities/alice/history/prepared/vh_a/event.json",
        &publish,
    );
    write_json(
        actual.path(),
        "entities/alice/history/prepared/vh_b/event.json",
        &repair,
    );

    let failure = reconcile_prepared_history_reporting(actual.path(), "alice")
        .expect_err("repair required event must fail reconciliation");

    assert!(
        failure.durable,
        "published prefix must report durable = true"
    );
    assert!(
        matches!(
            failure.error,
            EntityWriteError::ReconciliationRepairRequired { .. }
        ),
        "expected ReconciliationRepairRequired, got {:?}",
        failure.error
    );

    assert!(
        !actual
            .path()
            .join("entities/alice/history/prepared/vh_a")
            .exists()
    );
    assert!(
        actual
            .path()
            .join("entities/alice/history/prepared/vh_b/event.json")
            .exists()
    );

    let visible = read_visible_history(actual.path(), "alice").unwrap();
    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0].version_id().unwrap(), "vh_publish");
}

/// Two that can both be published, the second one stopped by what is already
/// there: the first is saved, so the failure says that something is.
#[test]
fn a_history_failure_after_one_was_saved_says_so() {
    for first_fails in [false, true] {
        let journal = TempDir::new();
        let current = json!({"id": "alice", "name": "After"});
        write_json(journal.path(), "entities/alice/entity.json", &current);
        for (sequence, folder) in [(1, "vh_a"), (2, "vh_b")] {
            let mut event = history_event(sequence, folder, "update");
            event["entity_id"] = json!("alice");
            event["identity_before"] = json!({"id": "alice", "name": "Before"});
            event["identity_after"] = current.clone();
            write_json(
                journal.path(),
                &format!("entities/alice/history/prepared/{folder}/event.json"),
                &event,
            );
            if first_fails == (sequence == 1) {
                event["ts"] = json!("2020-01-01T00:00:00Z");
                write_json(
                    journal.path(),
                    &format!("entities/alice/history/events/{sequence:020}-{folder}.json"),
                    &event,
                );
            }
        }
        let failure = reconcile_prepared_history_reporting(journal.path(), "alice").unwrap_err();
        assert_eq!(failure.durable, !first_fails, "{:?}", failure.error);
        let first = journal.path().join("entities/alice/history/prepared/vh_a");
        assert_eq!(first.exists(), first_fails);
    }
}

/// Published, but its staged copy can't be removed: that one is saved too.
#[cfg(unix)]
#[test]
fn a_history_failure_after_the_first_was_published_says_so() {
    use std::os::unix::fs::PermissionsExt;
    let journal = TempDir::new();
    let current = json!({"id": "alice", "name": "After"});
    write_json(journal.path(), "entities/alice/entity.json", &current);
    let mut event = history_event(1, "vh_a", "update");
    event["entity_id"] = json!("alice");
    event["identity_before"] = json!({"id": "alice", "name": "Before"});
    event["identity_after"] = current;
    write_json(
        journal.path(),
        "entities/alice/history/prepared/vh_a/event.json",
        &event,
    );
    let staged = journal.path().join("entities/alice/history/prepared/vh_a");
    let failed = || {
        fs::set_permissions(&staged, fs::Permissions::from_mode(0o555)).unwrap();
        let failure = reconcile_prepared_history_reporting(journal.path(), "alice").unwrap_err();
        fs::set_permissions(&staged, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(failure.durable, "{:?}", failure.error);
        assert_eq!(
            read_visible_history(journal.path(), "alice").unwrap().len(),
            1
        );
    };
    failed();

    // The same beside an event that needs repair, where they go one by one.
    fs::remove_dir_all(journal.path().join("entities/alice/history/events")).unwrap();
    event["version_id"] = json!("vh_b");
    event["identity_before"] = json!({"id": "alice", "name": "Else"});
    event["identity_after"] = json!({"id": "alice", "name": "Unrelated"});
    write_json(
        journal.path(),
        "entities/alice/history/prepared/vh_b/event.json",
        &event,
    );
    failed();
}

#[test]
fn identity_writer_trust_lock_timeout_refuses_without_writing() {
    let temporary = TempDir::new();
    let lock_path = contained_path(temporary.path(), "health/locks/entity-trust").unwrap();
    let held = hold_lock(&lock_path, LockOptions::default()).unwrap();
    let options = LockOptions {
        timeout: Duration::from_millis(50),
        ..LockOptions::default()
    };

    let error = save_entity_identity_with_timeout(
        temporary.path(),
        "alice",
        &json!({"id": "alice", "name": "Alice"}),
        None,
        options,
    )
    .unwrap_err();

    assert!(matches!(
        error,
        EntityWriteError::TrustLock(crate::EntityTrustLockError::Lock(LockError::Timeout(_)))
    ));
    assert!(!temporary.path().join("entities/alice/entity.json").exists());
    drop(held);
}

#[test]
fn ambiguity_writer_preserves_python_default_artifact_bytes_on_a_duplicate_observation() {
    let fixture = fixture();
    let temporary = TempDir::new();
    write_text(
        temporary.path(),
        "entities/ambiguities.jsonl",
        artifact(&fixture, "entities/ambiguities.jsonl"),
    );
    save_entity_identity(
        temporary.path(),
        "alice_chen",
        &json!({"id": "alice_chen", "name": "Alice Chen"}),
        None,
    )
    .unwrap();
    save_entity_identity(
        temporary.path(),
        "alice_chan",
        &json!({"id": "alice_chan", "name": "Alice Chan"}),
        None,
    )
    .unwrap();
    let artifact_rows = artifact(&fixture, "entities/ambiguities.jsonl")
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    let input = &artifact_rows[0];
    let observation = AmbiguityObservation {
        scope: input["scope"].clone(),
        query: input["original_query"].as_str().unwrap().to_owned(),
        normalized_query: input["normalized_query"].as_str().unwrap().to_owned(),
        observed_tier: input["observed_tier"].as_i64().unwrap(),
        ranked_candidates: input["ranked_candidates"].as_array().unwrap().clone(),
        origin: input["origins"][0].clone(),
    };

    record_ambiguity_observation(temporary.path(), &observation).unwrap();

    assert_eq!(
        fs::read_to_string(temporary.path().join("entities/ambiguities.jsonl")).unwrap(),
        artifact(&fixture, "entities/ambiguities.jsonl")
    );
}

#[test]
fn ambiguity_writer_ascii_escapes_sorted_non_ascii_origin_keys() {
    let temporary = TempDir::new();
    let observation = AmbiguityObservation {
        scope: json!({"kind": "facet", "facet": "work"}),
        query: "Straße".to_owned(),
        normalized_query: "strasse".to_owned(),
        observed_tier: 8,
        ranked_candidates: vec![json!({
            "id": "strasse_handels_gmbh",
            "name": "Straße Handels GmbH",
            "tier": 8,
            "score": 90.0,
        })],
        origin: json!({"source_id": "Straße Verlag", "lane": "import", "field": "author"}),
    };

    let row = record_ambiguity_observation(temporary.path(), &observation).unwrap();

    assert_eq!(
        row["origin_keys"][0],
        "{\"field\":\"author\",\"lane\":\"import\",\"source_id\":\"Stra\\u00dfe Verlag\"}"
    );
}

#[test]
fn ambiguity_writers_validate_before_writing_and_record_changed_choices() {
    let fixture = fixture();
    let temporary = TempDir::new();
    let artifact_rows = artifact(&fixture, "entities/ambiguities.jsonl")
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    let mut invalid_observation = AmbiguityObservation {
        scope: json!({"kind": "journal"}),
        query: "Alice".to_owned(),
        normalized_query: "alice".to_owned(),
        observed_tier: 5,
        ranked_candidates: vec![json!({"id": "alice", "name": "Alice", "tier": 4, "score": 1})],
        origin: json!({"lane": "segment", "day": "20260804", "segment_id": "s1"}),
    };
    write_text(
        temporary.path(),
        "entities/ambiguities.jsonl",
        artifact(&fixture, "entities/ambiguities.jsonl"),
    );
    let before = fs::read(temporary.path().join("entities/ambiguities.jsonl")).unwrap();
    assert!(record_ambiguity_observation(temporary.path(), &invalid_observation).is_err());
    assert_eq!(
        fs::read(temporary.path().join("entities/ambiguities.jsonl")).unwrap(),
        before
    );

    invalid_observation.scope = artifact_rows[1]["scope"].clone();
    invalid_observation.query = "Straße".to_owned();
    invalid_observation.normalized_query = "strasse".to_owned();
    invalid_observation.observed_tier = 8;
    invalid_observation.ranked_candidates = artifact_rows[1]["ranked_candidates"]
        .as_array()
        .unwrap()
        .clone();
    invalid_observation.origin = artifact_rows[1]["origins"][0].clone();
    record_ambiguity_observation(temporary.path(), &invalid_observation).unwrap();

    let request = AmbiguityChoiceRequest {
        scope: artifact_rows[1]["scope"].clone(),
        query: "Straße".to_owned(),
        entity_id: "alice_chen".to_owned(),
        origin: Some(json!({"lane": "manual"})),
    };
    let updated = record_ambiguity_choice(
        temporary.path(),
        &request,
        &[
            AmbiguityChoiceEntity {
                id: "alice_chen".to_owned(),
                blocked: false,
            },
            AmbiguityChoiceEntity {
                id: "strasse_handels_gmbh".to_owned(),
                blocked: false,
            },
        ],
    )
    .unwrap();
    assert_eq!(updated["resolved_entity_id"], "alice_chen");
    assert_eq!(
        updated["audit"]["prior_choices"].as_array().unwrap().len(),
        1
    );
}

#[test]
fn ambiguity_writer_refuses_all_validator_rules_not_covered_by_the_corpus() {
    let rules = [
        "missing_last_seen",
        "resolved_without_timestamp",
        "non_object_candidate",
        "origins_not_list",
        "non_object_origin",
        "origin_non_string_value",
        "invalid_origin_key",
        "non_object_prior_choice",
        "prior_without_resolved_at",
        "prior_without_replaced_at",
        "invalid_prior_origin",
    ];
    assert_eq!(rules.len(), 11);

    for rule in rules {
        let temporary = TempDir::new();
        let mut row = valid_ambiguity_row();
        match rule {
            "missing_last_seen" => {
                row.as_object_mut().unwrap().remove("last_seen");
            }
            "resolved_without_timestamp" => {
                row["status"] = json!("resolved");
                row["resolved_entity_id"] = json!("alice_chen");
            }
            "non_object_candidate" => row["ranked_candidates"] = json!(["not an object"]),
            "origins_not_list" => row["origins"] = json!({}),
            "non_object_origin" => row["origins"] = json!(["not an object"]),
            "origin_non_string_value" => row["origins"][0]["rank"] = json!(1),
            "invalid_origin_key" => row["origin_keys"] = json!([""]),
            "non_object_prior_choice" => row["audit"]["prior_choices"] = json!(["bad"]),
            "prior_without_resolved_at" => {
                row["audit"]["prior_choices"] = json!([valid_prior_choice()]);
                row["audit"]["prior_choices"][0]
                    .as_object_mut()
                    .unwrap()
                    .remove("resolved_at");
            }
            "prior_without_replaced_at" => {
                row["audit"]["prior_choices"] = json!([valid_prior_choice()]);
                row["audit"]["prior_choices"][0]
                    .as_object_mut()
                    .unwrap()
                    .remove("replaced_at");
            }
            "invalid_prior_origin" => {
                row["audit"]["prior_choices"] = json!([valid_prior_choice()]);
                row["audit"]["prior_choices"][0]["replaced_by_origin"] = json!({"lane": ""});
            }
            _ => unreachable!(),
        }
        write_json(temporary.path(), "entities/ambiguities.jsonl", &row);
        let before = fs::read(temporary.path().join("entities/ambiguities.jsonl")).unwrap();
        let observation = valid_observation();

        assert!(
            record_ambiguity_observation(temporary.path(), &observation).is_err(),
            "{rule}"
        );
        assert_eq!(
            fs::read(temporary.path().join("entities/ambiguities.jsonl")).unwrap(),
            before,
            "{rule}"
        );
    }
}

// G2-B05: the durable "none of these" on a "names to clarify" row.
#[test]
fn ambiguity_dismissal_marks_the_row_and_stamps_it() {
    let temporary = TempDir::new();
    let row = record_ambiguity_observation(temporary.path(), &valid_observation()).unwrap();
    let ambiguity_id = row["ambiguity_id"].as_str().unwrap().to_owned();

    let dismissed = dismiss_ambiguity(temporary.path(), &ambiguity_id)
        .unwrap()
        .expect("row exists");

    assert_eq!(dismissed["status"], "dismissed");
    assert!(
        dismissed["dismissed_at"]
            .as_str()
            .is_some_and(|at| !at.is_empty())
    );
    assert_eq!(dismissed["resolved_entity_id"], Value::Null);
    assert_eq!(dismissed["resolved_at"], Value::Null);
    let stored = read_ambiguities(temporary.path(), MalformedPolicy::Raise).unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0]["status"], "dismissed");
}

// The proof the dismissal is durable: `record_ambiguity_observation` finds an
// existing row by (scope, normalized_query) and updates it in place. It never
// filters to `open` and never creates a second row, so seeing the same name
// again refreshes the evidence and leaves the owner's no standing.
#[test]
fn re_observing_a_dismissed_ambiguity_does_not_reopen_it() {
    let temporary = TempDir::new();
    let row = record_ambiguity_observation(temporary.path(), &valid_observation()).unwrap();
    let ambiguity_id = row["ambiguity_id"].as_str().unwrap().to_owned();
    let dismissed = dismiss_ambiguity(temporary.path(), &ambiguity_id)
        .unwrap()
        .expect("row exists");
    let dismissed_at = dismissed["dismissed_at"].as_str().unwrap().to_owned();

    let mut again = valid_observation();
    again.origin = json!({"lane": "segment", "day": "20260806", "segment_id": "s9"});
    let observed = record_ambiguity_observation(temporary.path(), &again).unwrap();

    assert_eq!(observed["ambiguity_id"], ambiguity_id.as_str());
    assert_eq!(observed["status"], "dismissed");
    assert_eq!(observed["dismissed_at"], dismissed_at.as_str());
    assert_eq!(observed["occurrence_count"], 2);
    let stored = read_ambiguities(temporary.path(), MalformedPolicy::Raise).unwrap();
    assert_eq!(stored.len(), 1, "re-observation must not add a second row");
    assert_eq!(stored[0]["status"], "dismissed");
}

#[test]
fn ambiguity_dismissal_is_idempotent_and_leaves_a_resolved_row_alone() {
    let temporary = TempDir::new();
    let row = record_ambiguity_observation(temporary.path(), &valid_observation()).unwrap();
    let ambiguity_id = row["ambiguity_id"].as_str().unwrap().to_owned();
    let first = dismiss_ambiguity(temporary.path(), &ambiguity_id)
        .unwrap()
        .expect("row exists");

    let second = dismiss_ambiguity(temporary.path(), &ambiguity_id)
        .unwrap()
        .expect("row exists");

    assert_eq!(second["dismissed_at"], first["dismissed_at"]);

    let resolved_temporary = TempDir::new();
    let mut resolved_row = valid_ambiguity_row();
    resolved_row["status"] = json!("resolved");
    resolved_row["resolved_entity_id"] = json!("alice_chen");
    resolved_row["resolved_at"] = json!("2026-08-04T00:00:00Z");
    write_json(
        resolved_temporary.path(),
        "entities/ambiguities.jsonl",
        &resolved_row,
    );
    let untouched = dismiss_ambiguity(
        resolved_temporary.path(),
        resolved_row["ambiguity_id"].as_str().unwrap(),
    )
    .unwrap()
    .expect("row exists");

    assert_eq!(untouched["status"], "resolved");
    assert_eq!(untouched["resolved_entity_id"], "alice_chen");
    assert_eq!(untouched["dismissed_at"], Value::Null);
}

#[test]
fn ambiguity_dismissal_of_an_unknown_id_reports_no_row() {
    let temporary = TempDir::new();
    record_ambiguity_observation(temporary.path(), &valid_observation()).unwrap();
    let before = fs::read(temporary.path().join("entities/ambiguities.jsonl")).unwrap();

    assert!(
        dismiss_ambiguity(temporary.path(), "amb_missing")
            .unwrap()
            .is_none()
    );
    assert_eq!(
        fs::read(temporary.path().join("entities/ambiguities.jsonl")).unwrap(),
        before
    );
}

#[test]
fn ambiguity_validation_pairs_the_dismissed_status_with_its_timestamp() {
    let mut without_stamp = valid_ambiguity_row();
    without_stamp["status"] = json!("dismissed");
    assert_manual_ambiguity_refusal(without_stamp, "dismissed row has no timestamp");

    let mut stamped_but_open = valid_ambiguity_row();
    stamped_but_open["dismissed_at"] = json!("2026-08-04T00:00:00Z");
    assert_manual_ambiguity_refusal(stamped_but_open, "undismissed row contains a dismissal");

    let mut dismissed_with_choice = valid_ambiguity_row();
    dismissed_with_choice["status"] = json!("dismissed");
    dismissed_with_choice["dismissed_at"] = json!("2026-08-04T00:00:00Z");
    dismissed_with_choice["resolved_entity_id"] = json!("alice_chen");
    dismissed_with_choice["resolved_at"] = json!("2026-08-04T00:00:00Z");
    assert_manual_ambiguity_refusal(dismissed_with_choice, "open row contains a resolved choice");
}

#[test]
fn ambiguity_writer_refuses_occurrence_count_overflow_without_writing() {
    let temporary = TempDir::new();
    let mut row = valid_ambiguity_row();
    row["occurrence_count"] = Value::from(i64::MAX);
    write_json(temporary.path(), "entities/ambiguities.jsonl", &row);
    let before = fs::read(temporary.path().join("entities/ambiguities.jsonl")).unwrap();
    let mut observation = valid_observation();
    observation.origin = json!({"lane": "segment", "day": "20260805", "segment_id": "s2"});

    let error = record_ambiguity_observation(temporary.path(), &observation).unwrap_err();

    assert!(matches!(
        error,
        EntityWriteError::AmbiguityCountOverflow { .. }
    ));
    assert_eq!(
        fs::read(temporary.path().join("entities/ambiguities.jsonl")).unwrap(),
        before
    );
}

#[test]
fn ambiguity_writer_blocks_preexisting_corrupt_rows_without_changing_them() {
    for contents in ["[1, 2, 3]\n", "{\"schema_version\": 99}\n"] {
        let temporary = TempDir::new();
        write_text(temporary.path(), "entities/ambiguities.jsonl", contents);
        assert!(read_ambiguities(temporary.path(), MalformedPolicy::Skip).is_ok());
        assert!(read_ambiguities(temporary.path(), MalformedPolicy::Raise).is_err());

        assert!(record_ambiguity_observation(temporary.path(), &valid_observation()).is_err());
        assert_eq!(
            fs::read_to_string(temporary.path().join("entities/ambiguities.jsonl")).unwrap(),
            contents
        );
    }
}

#[test]
fn retire_obsolete_identity_map_cache_absent_entities_dir_is_noop() {
    let temporary = TempDir::new();
    retire_obsolete_identity_map_cache(temporary.path()).unwrap();
    assert!(!temporary.path().join("entities").exists());
}

#[test]
fn notify_entity_change_and_save_handle_cache_and_search_obstructions() {
    // 1. Obstructed cache on save_entity_identity surfaces CacheRemovalAfterCommit
    //    while still writing the identity and enqueuing @entity-search.
    {
        let temporary = TempDir::new();
        fs::create_dir_all(temporary.path().join("entities/.identity-map-cache.json")).unwrap();
        let error = save_entity_identity(
            temporary.path(),
            "alice",
            &json!({"id": "alice", "name": "Alice"}),
            None,
        )
        .unwrap_err();
        assert!(matches!(
            error,
            EntityWriteError::CacheRemovalAfterCommit(_)
        ));
        assert!(
            read_entity_identity(temporary.path(), "alice")
                .unwrap()
                .is_some()
        );
        let todo = solstone_core_indexer_todo::inspect(temporary.path()).unwrap();
        assert!(todo.keys.iter().any(|k| k == "@entity-search"));
    }

    // 2. Obstructed indexer/todo on save_entity_identity_in_folder still retires
    //    the stale cache and surfaces SearchUpdateAfterCommit.
    {
        let temporary = TempDir::new();
        let initial = json!({"id": "alice", "name": "Alice"});
        save_entity_identity(temporary.path(), "alice", &initial, None).unwrap();
        let read = read_entity_identity(temporary.path(), "alice")
            .unwrap()
            .unwrap()
            .value()
            .clone();
        let cache_path = temporary.path().join("entities/.identity-map-cache.json");
        write_text(
            temporary.path(),
            "entities/.identity-map-cache.json",
            "stale",
        );
        let _ = fs::remove_dir_all(temporary.path().join("indexer/todo"));
        fs::create_dir_all(temporary.path().join("indexer")).unwrap();
        fs::write(temporary.path().join("indexer/todo"), b"obstructed").unwrap();

        let mut updated = read.clone();
        updated["name"] = json!("Alice Updated");
        let error =
            save_entity_identity_in_folder(temporary.path(), "alice", &read, &updated).unwrap_err();
        assert!(matches!(
            error,
            EntityWriteError::SearchUpdateAfterCommit(_)
        ));
        assert!(!cache_path.exists());
    }

    // 3. When both cache removal and search enqueue fail, CacheRemovalAfterCommit surfaces.
    {
        let temporary = TempDir::new();
        fs::create_dir_all(temporary.path().join("entities/.identity-map-cache.json")).unwrap();
        fs::create_dir_all(temporary.path().join("indexer")).unwrap();
        fs::write(temporary.path().join("indexer/todo"), b"obstructed").unwrap();
        let error = notify_entity_change(temporary.path()).unwrap_err();
        assert!(matches!(
            error,
            EntityWriteError::CacheRemovalAfterCommit(_)
        ));
    }
}

#[cfg(unix)]
#[test]
fn retire_obsolete_identity_map_cache_unlinks_symlink_leaf_and_refuses_escaping_entities_dir() {
    // 1. Symlink leaf pointing outside journal: unlinks only the leaf, target untouched.
    {
        let temporary = TempDir::new();
        let outside = TempDir::new();
        let outside_file = outside.path().join("keep.json");
        fs::write(&outside_file, b"outside-data").unwrap();
        fs::create_dir_all(temporary.path().join("entities")).unwrap();
        let link = temporary.path().join("entities/.identity-map-cache.json");
        symlink(&outside_file, &link).unwrap();

        retire_obsolete_identity_map_cache(temporary.path()).unwrap();
        assert!(fs::symlink_metadata(&link).is_err());
        assert_eq!(fs::read(&outside_file).unwrap(), b"outside-data");
    }

    // 2. Escaping symlink at `entities/`: refused with PathError::Escape, outside untouched.
    {
        let temporary = TempDir::new();
        let outside = TempDir::new();
        let outside_cache = outside.path().join(".identity-map-cache.json");
        fs::write(&outside_cache, b"outside-cache").unwrap();
        symlink(outside.path(), temporary.path().join("entities")).unwrap();

        let error = retire_obsolete_identity_map_cache(temporary.path()).unwrap_err();
        assert!(matches!(
            error,
            EntityWriteError::CacheRemovalAfterCommit(solstone_core_journal_io::PathError::Escape(
                _
            ))
        ));
        assert_eq!(fs::read(&outside_cache).unwrap(), b"outside-cache");
    }
}

fn fixture() -> Value {
    serde_json::from_str(ENTITY_STORE_FIXTURE).unwrap()
}

fn artifact<'a>(fixture: &'a Value, name: &str) -> &'a str {
    fixture["artifacts"][name].as_str().unwrap()
}

fn history_event(sequence: i64, version_id: &str, kind: &str) -> Value {
    json!({
        "schema_version": 1,
        "version_id": version_id,
        "seq": sequence,
        "ts": "2026-08-05T00:32:02Z",
        "entity_id": "alice_johnson",
        "kind": kind,
        "caller": null,
        "actor": null,
        "identity_before": null,
        "identity_after": {"id": "alice_johnson"},
        "operation": {},
    })
}

fn valid_ambiguity_row() -> Value {
    fixture()["inputs"]["ambiguity_rows"][0].clone()
}

fn valid_observation() -> AmbiguityObservation {
    let row = valid_ambiguity_row();
    AmbiguityObservation {
        scope: row["scope"].clone(),
        query: row["latest_query"].as_str().unwrap().to_owned(),
        normalized_query: row["normalized_query"].as_str().unwrap().to_owned(),
        observed_tier: row["observed_tier"].as_i64().unwrap(),
        ranked_candidates: row["ranked_candidates"].as_array().unwrap().clone(),
        origin: row["origins"][0].clone(),
    }
}

fn valid_prior_choice() -> Value {
    json!({
        "resolved_entity_id": "alice_chen",
        "resolved_at": "2026-08-04T00:00:00Z",
        "replaced_at": "2026-08-05T00:00:00Z",
    })
}

fn assert_manual_ambiguity_refusal(row: Value, expected_detail: &str) {
    let temporary = TempDir::new();
    write_json(temporary.path(), "entities/ambiguities.jsonl", &row);
    assert_ambiguity_refusal(temporary.path(), expected_detail, 1);
}

fn assert_ambiguity_refusal(root: &Path, expected_detail: &str, line: usize) {
    let error = read_ambiguities(root, MalformedPolicy::Raise)
        .unwrap_err()
        .to_string();
    assert_eq!(
        error,
        format!(
            "entity ambiguities: invalid row {line} in {}: {expected_detail}",
            root.join("entities/ambiguities.jsonl").display()
        )
    );
}

fn tree_hash(root: &Path) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hash_tree_entry(root, root, &mut hasher);
    hasher.finalize().into()
}

fn tree_hash_excluding_locks(root: &Path) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hash_tree_entry_excluding_locks(root, root, &mut hasher);
    hasher.finalize().into()
}

fn hash_tree_entry(root: &Path, path: &Path, hasher: &mut Sha256) {
    let metadata = fs::symlink_metadata(path).unwrap();
    let relative = path.strip_prefix(root).unwrap();
    let kind = if metadata.file_type().is_symlink() {
        b"symlink".as_slice()
    } else if metadata.is_dir() {
        b"directory".as_slice()
    } else {
        b"file".as_slice()
    };
    hasher.update([0]);
    hasher.update(kind);
    hasher.update([0]);
    hasher.update(relative.as_os_str().as_encoded_bytes());
    hasher.update([0]);

    if metadata.file_type().is_symlink() {
        hasher.update(fs::read_link(path).unwrap().as_os_str().as_encoded_bytes());
    } else if metadata.is_dir() {
        let mut entries = fs::read_dir(path)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect::<Vec<_>>();
        entries.sort();
        for entry in entries {
            hash_tree_entry(root, &entry, hasher);
        }
    } else {
        hasher.update(fs::read(path).unwrap());
    }
}

fn hash_tree_entry_excluding_locks(root: &Path, path: &Path, hasher: &mut Sha256) {
    if path
        .extension()
        .is_some_and(|extension| extension == "lock")
    {
        return;
    }
    let metadata = fs::symlink_metadata(path).unwrap();
    let relative = path.strip_prefix(root).unwrap();
    let kind = if metadata.file_type().is_symlink() {
        b"symlink".as_slice()
    } else if metadata.is_dir() {
        b"directory".as_slice()
    } else {
        b"file".as_slice()
    };
    hasher.update([0]);
    hasher.update(kind);
    hasher.update([0]);
    hasher.update(relative.as_os_str().as_encoded_bytes());
    hasher.update([0]);
    if metadata.file_type().is_symlink() {
        hasher.update(fs::read_link(path).unwrap().as_os_str().as_encoded_bytes());
    } else if metadata.is_dir() {
        let mut entries = fs::read_dir(path)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect::<Vec<_>>();
        entries.sort();
        for entry in entries {
            hash_tree_entry_excluding_locks(root, &entry, hasher);
        }
    } else {
        hasher.update(fs::read(path).unwrap());
    }
}

fn write_text(root: &Path, relative: &str, contents: &str) {
    write_bytes(root, relative, contents.as_bytes());
}

fn write_json(root: &Path, relative: &str, value: &Value) {
    write_bytes(root, relative, &serde_json::to_vec(value).unwrap());
}

fn write_bytes(root: &Path, relative: &str, contents: &[u8]) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

#[test]
fn identity_repair_fixture_cases_stamp_directory_ids() {
    let fixture = fixture();
    let cases = fixture["identity_repair"]["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 3);
    assert_eq!(
        cases.len(),
        fixture["identity_repair"]["case_count"].as_u64().unwrap() as usize
    );

    for case in cases {
        let temporary = TempDir::new();
        let entity_dir = case["entity_dir"].as_str().unwrap();
        write_json(
            temporary.path(),
            &format!("entities/{entity_dir}/entity.json"),
            &case["before_repair"],
        );

        let report = repair_entity_identities(temporary.path()).unwrap();

        let actual = read_entity_identity(temporary.path(), entity_dir)
            .unwrap()
            .unwrap()
            .value()
            .clone();
        assert_eq!(actual, case["after_repair"], "{}", case["note"]);
        match case["before_repair"].get("id").and_then(Value::as_str) {
            None => assert_eq!(report.added, vec![entity_dir.to_owned()]),
            Some(id) if id == entity_dir => {
                assert_eq!(report.left_alone, vec![entity_dir.to_owned()])
            }
            Some(_) => assert_eq!(report.overwritten, vec![entity_dir.to_owned()]),
        }
    }
}

#[test]
fn identity_repair_adds_id_first_with_exact_ascii_and_unicode_artifacts() {
    let fixture = fixture();
    for (entity_dir, artifact_name) in [
        ("alice_johnson", "entities/{id}/entity.json"),
        ("jose_garcia", "entities/{id}/entity.json (unicode)"),
    ] {
        let temporary = TempDir::new();
        let artifact_identity: Value =
            serde_json::from_str(artifact(&fixture, artifact_name)).unwrap();
        let identity = Value::Object(
            artifact_identity
                .as_object()
                .unwrap()
                .iter()
                .filter(|(key, _)| key.as_str() != "id")
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
        );
        write_json(
            temporary.path(),
            &format!("entities/{entity_dir}/entity.json"),
            &identity,
        );

        repair_entity_identities(temporary.path()).unwrap();

        let path = temporary
            .path()
            .join(format!("entities/{entity_dir}/entity.json"));
        assert_eq!(
            fs::read(&path).unwrap(),
            artifact(&fixture, artifact_name).as_bytes()
        );
        #[cfg(unix)]
        assert_eq!(
            std::os::unix::fs::PermissionsExt::mode(&fs::metadata(path).unwrap().permissions())
                & 0o777,
            0o600
        );
    }
}

#[test]
fn identity_repair_leaves_correct_identity_inode_unchanged_and_preserves_overwrite_fields() {
    let temporary = TempDir::new();
    let correct = json!({"id": "correct", "name": "Correct", "aka": ["C"]});
    let divergent = json!({"name": "Divergent", "id": "elsewhere", "aka": ["D"]});
    write_json(temporary.path(), "entities/correct/entity.json", &correct);
    write_json(
        temporary.path(),
        "entities/divergent/entity.json",
        &divergent,
    );
    let correct_path = temporary.path().join("entities/correct/entity.json");
    let correct_before = fs::read(&correct_path).unwrap();
    #[cfg(unix)]
    let correct_inode = std::os::unix::fs::MetadataExt::ino(&fs::metadata(&correct_path).unwrap());

    let report = repair_entity_identities(temporary.path()).unwrap();

    assert_eq!(report.left_alone, vec!["correct"]);
    assert_eq!(report.overwritten, vec!["divergent"]);
    assert_eq!(fs::read(&correct_path).unwrap(), correct_before);
    #[cfg(unix)]
    assert_eq!(
        std::os::unix::fs::MetadataExt::ino(&fs::metadata(&correct_path).unwrap()),
        correct_inode
    );
    let repaired = read_entity_identity(temporary.path(), "divergent")
        .unwrap()
        .unwrap()
        .value()
        .clone();
    let mut expected = divergent;
    expected["id"] = json!("divergent");
    assert_eq!(repaired, expected);
}

#[test]
fn identity_repair_collects_every_report_branch_without_writing_refused_or_skipped_entries() {
    let temporary = TempDir::new();
    write_json(
        temporary.path(),
        "entities/added/entity.json",
        &json!({"name": "Added"}),
    );
    write_json(
        temporary.path(),
        "entities/overwritten/entity.json",
        &json!({"id": "old", "name": "Overwrite"}),
    );
    write_json(
        temporary.path(),
        "entities/left/entity.json",
        &json!({"id": "left", "name": "Left"}),
    );
    write_json(
        temporary.path(),
        "entities/staged/entity.json",
        &json!({"id": "old", "name": "Staged"}),
    );
    let staged = history_event(1, "vh_staged", "update");
    write_json(
        temporary.path(),
        "entities/staged/history/prepared/vh_staged/event.json",
        &staged,
    );
    write_text(
        temporary.path(),
        "entities/malformed/entity.json",
        "not json",
    );
    fs::create_dir_all(temporary.path().join("entities/not_an_entity")).unwrap();
    write_bytes(temporary.path(), "entities/empty/entity.json", b"");
    write_text(temporary.path(), "entities/null/entity.json", "null");
    let staged_before = fs::read(temporary.path().join("entities/staged/entity.json")).unwrap();
    let _malformed_before =
        fs::read(temporary.path().join("entities/malformed/entity.json")).unwrap();

    let report = incomplete_repair_report(temporary.path());

    assert_eq!(report.added, vec!["added"]);
    assert_eq!(report.overwritten, vec!["overwritten"]);
    assert_eq!(report.left_alone, vec!["left"]);
    assert_eq!(
        report
            .refused
            .iter()
            .map(|refusal| (&refusal.entity_dir, &refusal.guard))
            .collect::<Vec<_>>(),
        vec![(
            &"staged".to_owned(),
            &EntityIdentityRepairGuard::StagedPreparedHistory
        )]
    );
    assert!(report.refused.iter().all(|refusal| {
        refusal.detail.contains(&refusal.entity_dir)
            && refusal.detail.contains("guard")
            && refusal.detail.contains("before re-running")
    }));
    assert_eq!(
        report.skipped,
        vec![
            crate::EntityIdentityRepairSkip {
                entity_dir: "empty".to_owned(),
                reason: EntityIdentityRepairSkipReason::EmptyIdentityFile,
            },
            crate::EntityIdentityRepairSkip {
                entity_dir: "malformed".to_owned(),
                reason: EntityIdentityRepairSkipReason::EmptyIdentityFile,
            },
            crate::EntityIdentityRepairSkip {
                entity_dir: "not_an_entity".to_owned(),
                reason: EntityIdentityRepairSkipReason::NotAnEntity,
            },
            crate::EntityIdentityRepairSkip {
                entity_dir: "null".to_owned(),
                reason: EntityIdentityRepairSkipReason::EmptyIdentityFile,
            },
        ]
    );
    assert_eq!(
        fs::read(temporary.path().join("entities/staged/entity.json")).unwrap(),
        staged_before
    );
    assert!(
        !temporary
            .path()
            .join("entities/malformed/entity.json")
            .exists()
    );
    assert!(
        !temporary
            .path()
            .join("entities/not_an_entity/entity.json")
            .exists()
    );
    assert!(!repair_marker_path(temporary.path()).exists());
}

#[test]
fn identity_repair_refuses_publish_classified_staged_history_without_reconciling() {
    let temporary = TempDir::new();
    let current = json!({"id": "old", "name": "Current"});
    write_json(temporary.path(), "entities/staged/entity.json", &current);
    write_json(
        temporary.path(),
        "entities/added/entity.json",
        &json!({"name": "Added"}),
    );
    let mut event = history_event(1, "vh_publish", "update");
    event["entity_id"] = json!("staged");
    event["identity_before"] = json!({"id": "old", "name": "Before"});
    event["identity_after"] = current.clone();
    write_json(
        temporary.path(),
        "entities/staged/history/prepared/vh_publish/event.json",
        &event,
    );
    let before = fs::read(temporary.path().join("entities/staged/entity.json")).unwrap();
    assert_prepared_outcome(temporary.path(), "staged", PreparedHistoryOutcome::Publish);

    let report = incomplete_repair_report(temporary.path());

    assert_eq!(report.added, vec!["added"]);
    assert_eq!(
        fs::read(temporary.path().join("entities/staged/entity.json")).unwrap(),
        before
    );
    assert_prepared_outcome(temporary.path(), "staged", PreparedHistoryOutcome::Publish);
    assert_eq!(
        read_prepared_history(temporary.path(), "staged")
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn identity_repair_refuses_discard_classified_staged_history_without_reconciling() {
    let temporary = TempDir::new();
    let current = json!({"id": "old", "name": "Current"});
    write_json(temporary.path(), "entities/staged/entity.json", &current);
    let mut event = history_event(1, "vh_discard", "update");
    event["entity_id"] = json!("staged");
    event["identity_before"] = current.clone();
    event["identity_after"] = json!({"id": "old", "name": "After"});
    write_json(
        temporary.path(),
        "entities/staged/history/prepared/vh_discard/event.json",
        &event,
    );
    assert_prepared_outcome(temporary.path(), "staged", PreparedHistoryOutcome::Discard);

    let report = incomplete_repair_report(temporary.path());

    assert_eq!(report.refused.len(), 1);
    assert_prepared_outcome(temporary.path(), "staged", PreparedHistoryOutcome::Discard);
    assert_eq!(
        read_prepared_history(temporary.path(), "staged")
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn identity_repair_resolves_every_non_refused_directory_to_its_own_id_including_swaps() {
    let temporary = TempDir::new();
    write_json(
        temporary.path(),
        "entities/added/entity.json",
        &json!({"name": "Added"}),
    );
    write_json(
        temporary.path(),
        "entities/x/entity.json",
        &json!({"id": "y", "name": "X"}),
    );
    write_json(
        temporary.path(),
        "entities/y/entity.json",
        &json!({"id": "x", "name": "Y"}),
    );

    repair_entity_identities(temporary.path()).unwrap();

    let map = read_identity_map(temporary.path()).unwrap();
    assert_eq!(map.resolved.len(), 3);
    assert!(map.losers.is_empty());
    for (identity_id, entity_dir) in map.resolved {
        assert_eq!(identity_id, entity_dir);
    }
}

#[test]
fn identity_repair_leaves_a_refused_entity_as_the_sole_loser_when_its_stale_id_collides() {
    let temporary = TempDir::new();
    write_json(
        temporary.path(),
        "entities/bob/entity.json",
        &json!({"id": "bob", "name": "Bob"}),
    );
    write_json(
        temporary.path(),
        "entities/zed/entity.json",
        &json!({"id": "bob", "name": "Zed"}),
    );
    let mut staged = history_event(1, "vh_staged", "update");
    staged["entity_id"] = json!("zed");
    write_json(
        temporary.path(),
        "entities/zed/history/prepared/vh_staged/event.json",
        &staged,
    );

    let report = incomplete_repair_report(temporary.path());
    let map = read_identity_map(temporary.path()).unwrap();

    assert_eq!(report.refused.len(), 1);
    assert_eq!(report.refused[0].entity_dir, "zed");
    assert_eq!(
        report.refused[0].guard,
        EntityIdentityRepairGuard::StagedPreparedHistory
    );
    assert_eq!(
        map.resolved,
        std::collections::HashMap::from([(String::from("bob"), String::from("bob"))])
    );
    assert_eq!(map.losers.len(), 1);
    assert_eq!(map.losers[0].entity_dir, "zed");
    assert_eq!(map.losers[0].reason, IdentityMapLoserReason::CollisionLost);
}

#[test]
fn identity_repair_uses_marker_presence_for_one_shot_refusal() {
    let temporary = TempDir::new();
    write_json(
        temporary.path(),
        "entities/alice/entity.json",
        &json!({"name": "Alice"}),
    );
    repair_entity_identities(temporary.path()).unwrap();
    let path = temporary.path().join("entities/alice/entity.json");
    write_json(
        temporary.path(),
        "entities/alice/entity.json",
        &json!({"name": "Changed"}),
    );
    let before_second_run = fs::read(&path).unwrap();

    let error = repair_entity_identities(temporary.path()).unwrap_err();

    assert!(matches!(
        error,
        EntityIdentityRepairError::AlreadyCompleted { .. }
    ));
    assert_eq!(fs::read(path).unwrap(), before_second_run);
}

#[test]
fn identity_repair_marks_a_clean_zero_write_run_complete() {
    let temporary = TempDir::new();
    write_json(
        temporary.path(),
        "entities/alice/entity.json",
        &json!({"id": "alice", "name": "Alice"}),
    );

    let report = repair_entity_identities(temporary.path()).unwrap();

    assert_eq!(report.left_alone, vec!["alice"]);
    assert!(repair_marker_path(temporary.path()).is_file());
}

#[test]
fn identity_repair_aborts_without_marker_and_resumes_after_a_partial_write_failure() {
    let temporary = TempDir::new();
    write_json(
        temporary.path(),
        "entities/alpha/entity.json",
        &json!({"name": "Alpha"}),
    );
    write_json(
        temporary.path(),
        "entities/beta/entity.json",
        &json!({"name": "Beta"}),
    );
    set_repair_identity_write_failure_on_attempt(Some(2));

    let error = repair_entity_identities(temporary.path()).unwrap_err();
    set_repair_identity_write_failure_on_attempt(None);

    let partial = match error {
        EntityIdentityRepairError::IdentityWrite { report, .. } => *report,
        other => panic!("unexpected repair error: {other}"),
    };
    assert_eq!(partial.added, vec!["alpha"]);
    assert!(!repair_marker_path(temporary.path()).exists());
    assert!(
        read_entity_identity(temporary.path(), "alpha")
            .unwrap()
            .unwrap()
            .was_written()
    );
    assert!(
        !read_entity_identity(temporary.path(), "beta")
            .unwrap()
            .unwrap()
            .was_written()
    );

    let resumed = repair_entity_identities(temporary.path()).unwrap();

    assert_eq!(resumed.left_alone, vec!["alpha"]);
    assert_eq!(resumed.added, vec!["beta"]);
    assert!(repair_marker_path(temporary.path()).is_file());
}

fn incomplete_repair_report(root: &Path) -> crate::EntityIdentityRepairReport {
    match repair_entity_identities(root).unwrap_err() {
        EntityIdentityRepairError::Incomplete { report } => *report,
        other => panic!("unexpected repair error: {other}"),
    }
}

fn repair_marker_path(root: &Path) -> PathBuf {
    root.join("health/migrations/entity-identity-repair.json")
}

fn assert_prepared_outcome(root: &Path, entity_dir: &str, expected: PreparedHistoryOutcome) {
    let current = read_entity_identity(root, entity_dir).unwrap();
    let prepared = read_prepared_history(root, entity_dir).unwrap();
    assert_eq!(
        classify_prepared_history(entity_dir, &prepared[0].event, current.as_ref()).unwrap(),
        expected
    );
}

#[test]
fn direct_journal_entity_scan_is_empty_when_entities_are_absent() {
    let temporary = TempDir::new();
    assert!(
        load_all_journal_entities(temporary.path())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn direct_journal_entity_scan_preserves_identity_fields_and_sorts_ids() {
    let temporary = TempDir::new();
    for (directory, value) in [
        (
            "zeta",
            json!({"id": "zeta", "name": "Zeta", "type": "Person", "blocked": true}),
        ),
        (
            "alpha",
            json!({"id": "alpha", "name": "Alpha", "type": "Person", "is_principal": "yes", "aka": ["A"], "emails": ["a@example.test"]}),
        ),
        ("middle", json!({"id": "middle", "name": "Middle"})),
    ] {
        let path = temporary
            .path()
            .join("entities")
            .join(directory)
            .join("entity.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, value.to_string()).unwrap();
    }

    let entities = load_all_journal_entities(temporary.path()).unwrap();
    assert_eq!(
        entities
            .iter()
            .map(|entity| entity.id.as_str())
            .collect::<Vec<_>>(),
        ["alpha", "middle", "zeta"]
    );
    assert_eq!(entities[0].entity_type(), Some("Person"));
    // Only `true` marks a principal; a truthy string names no one.
    assert!(!entities[0].is_principal());
    assert!(entities[0].value.get("is_principal").is_none());
    assert!(!entities[0].is_blocked());
    assert_eq!(entities[0].resolution_entity().aka, ["A"]);
    assert_eq!(entities[0].resolution_entity().emails, ["a@example.test"]);
    assert_eq!(entities[1].entity_type(), None);
    assert!(entities[2].is_blocked());
}

#[test]
fn direct_journal_entity_scan_skips_one_corrupt_identity() {
    let temporary = TempDir::new();
    let valid = temporary.path().join("entities/valid/entity.json");
    fs::create_dir_all(valid.parent().unwrap()).unwrap();
    fs::write(valid, json!({"id": "valid", "name": "Valid"}).to_string()).unwrap();
    let corrupt = temporary.path().join("entities/corrupt/entity.json");
    fs::create_dir_all(corrupt.parent().unwrap()).unwrap();
    fs::write(corrupt, b"{").unwrap();

    let entities = load_all_journal_entities(temporary.path()).unwrap();
    assert_eq!(entities.len(), 1);
    assert_eq!(entities[0].id, "valid");
}

fn staged_identity_change(root: &Path, identity: Value) -> PreparedIdentityChange {
    save_entity_identity(root, "staged", &identity, None).unwrap();
    PreparedIdentityChange {
        entity_id: "staged".into(),
        entity_dir: "staged".into(),
        before: Some(identity.clone()),
        after: identity,
    }
}

fn write_prepared_event(root: &Path, version_id: &str, before: Value, after: Value) {
    let mut event = history_event(1, version_id, "update");
    event["entity_id"] = json!("staged");
    event["identity_before"] = before;
    event["identity_after"] = after;
    write_json(
        root,
        &format!("entities/staged/history/prepared/{version_id}/event.json"),
        &event,
    );
}

#[test]
fn identity_publish_refuses_repair_required_before_started() {
    let temporary = TempDir::new();
    let current = json!({"id": "staged", "name": "Current"});
    let change = staged_identity_change(temporary.path(), current.clone());
    write_prepared_event(
        temporary.path(),
        "vh_repair",
        json!({"id": "staged", "name": "Before"}),
        json!({"id": "staged", "name": "After"}),
    );
    let mut started = false;
    let error = publish_identity_change(
        temporary.path(),
        &change,
        true,
        || {
            started = true;
            Ok(())
        },
        || Ok(()),
    )
    .unwrap_err();
    assert!(matches!(error, ReviewOwnerError::Failed { .. }), "{error}");
    assert!(!started, "repair refusal must not checkpoint started");
    assert_eq!(
        read_prepared_history(temporary.path(), "staged")
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn identity_publish_crash_after_start_before_history_publish_leaves_started() {
    let temporary = TempDir::new();
    let current = json!({"id": "staged", "name": "Current"});
    let change = staged_identity_change(temporary.path(), current.clone());
    write_prepared_event(
        temporary.path(),
        "vh_publish",
        json!({"id": "staged", "name": "Before"}),
        current,
    );
    let mut started = false;
    set_forced_history_apply_failure(true);
    let error = publish_identity_change(
        temporary.path(),
        &change,
        true,
        || {
            started = true;
            Ok(())
        },
        || unreachable!("receipt must not run after apply failure"),
    )
    .unwrap_err();
    set_forced_history_apply_failure(false);
    assert!(started);
    assert!(matches!(error, ReviewOwnerError::Failed { .. }), "{error}");
    assert_eq!(
        read_prepared_history(temporary.path(), "staged")
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn identity_publish_crash_after_start_before_history_discard_leaves_started() {
    let temporary = TempDir::new();
    let current = json!({"id": "staged", "name": "Current"});
    let change = staged_identity_change(temporary.path(), current.clone());
    write_prepared_event(
        temporary.path(),
        "vh_discard",
        current,
        json!({"id": "staged", "name": "After"}),
    );
    let mut started = false;
    set_forced_history_apply_failure(true);
    let error = publish_identity_change(
        temporary.path(),
        &change,
        true,
        || {
            started = true;
            Ok(())
        },
        || unreachable!("receipt must not run after apply failure"),
    )
    .unwrap_err();
    set_forced_history_apply_failure(false);
    assert!(started);
    assert!(matches!(error, ReviewOwnerError::Failed { .. }), "{error}");
    assert_eq!(
        read_prepared_history(temporary.path(), "staged")
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn identity_noop_without_history_skips_started() {
    let temporary = TempDir::new();
    let current = json!({"id": "staged", "name": "Current"});
    let change = staged_identity_change(temporary.path(), current);
    let mut started = false;
    let mut receipted = false;
    publish_identity_change(
        temporary.path(),
        &change,
        true,
        || {
            started = true;
            Ok(())
        },
        || {
            receipted = true;
            Ok(())
        },
    )
    .unwrap();
    assert!(!started, "identity no-op must not checkpoint started");
    assert!(receipted);
}

#[test]
fn review_policy_stale_ambiguity_set_aside_and_reopen() {
    let temporary = TempDir::new();
    let obs = AmbiguityObservation {
        scope: json!({"kind": "journal"}),
        query: "Unknown Person".to_owned(),
        normalized_query: "unknown person".to_owned(),
        observed_tier: 5,
        ranked_candidates: vec![
            json!({"id": "ghost_entity", "name": "Ghost Entity", "tier": 5, "score": 90.0}),
        ],
        origin: json!({"lane": "segment", "day": "20260804", "segment_id": "s1"}),
    };

    let row = record_ambiguity_observation(temporary.path(), &obs).unwrap();
    let review = row.get("review").and_then(Value::as_object).unwrap();
    let suppression = review
        .get("suppression")
        .and_then(Value::as_object)
        .unwrap();
    assert_eq!(suppression["reason"], "stale");
    assert_eq!(suppression["evidence_key"], "stale:ghost_entity");

    // Creating the missing candidate entity reopens the ambiguity
    save_entity_identity(
        temporary.path(),
        "ghost_entity",
        &json!({"id": "ghost_entity", "name": "Ghost Entity"}),
        None,
    )
    .unwrap();

    let reopened = record_ambiguity_observation(temporary.path(), &obs).unwrap();
    let reopened_review = reopened.get("review").and_then(Value::as_object).unwrap();
    assert!(
        reopened_review
            .get("suppression")
            .is_none_or(Value::is_null)
    );
    let history = reopened_review["history"].as_array().unwrap();
    assert_eq!(history.last().unwrap()["action"], "reopen");
}

#[test]
fn placeholder_queries_are_labels_for_the_unnamed_never_names() {
    for query in [
        "unknown",
        "unknown speaker",
        "speaker",
        "participant",
        "colleague",
        "speaker 3",
        "speaker a",
        "participant 12",
        "colleague b",
    ] {
        assert!(crate::is_placeholder_query(query), "{query}");
    }
    for query in [
        "ada",
        "unknown pleasures",
        "speaker one",
        "speaker ab",
        "colleague ab",
        "the speaker",
    ] {
        assert!(!crate::is_placeholder_query(query), "{query}");
    }
}

#[test]
fn review_policy_placeholder_ambiguity_set_aside() {
    let temporary = TempDir::new();
    save_entity_identity(
        temporary.path(),
        "alice",
        &json!({"id": "alice", "name": "Alice"}),
        None,
    )
    .unwrap();

    let obs = AmbiguityObservation {
        scope: json!({"kind": "journal"}),
        query: "SPEAKER_01".to_owned(),
        normalized_query: "speaker 01".to_owned(),
        observed_tier: 5,
        ranked_candidates: vec![json!({"id": "alice", "name": "Alice", "tier": 5, "score": 80.0})],
        origin: json!({"lane": "apps.speakers.attribution", "day": "20260804", "segment_id": "s1"}),
    };

    let row = record_ambiguity_observation(temporary.path(), &obs).unwrap();
    let review = row.get("review").and_then(Value::as_object).unwrap();
    let suppression = review
        .get("suppression")
        .and_then(Value::as_object)
        .unwrap();
    assert_eq!(suppression["reason"], "placeholder");
    assert_eq!(suppression["evidence_key"], "placeholder:speaker 01");
}

#[test]
fn review_policy_speaker_type_non_person_set_aside_and_reopen() {
    let temporary = TempDir::new();
    save_entity_identity(
        temporary.path(),
        "acme_corp",
        &json!({"id": "acme_corp", "name": "Acme Corp", "type": "Organization"}),
        None,
    )
    .unwrap();

    let obs = AmbiguityObservation {
        scope: json!({"kind": "journal"}),
        query: "Acme".to_owned(),
        normalized_query: "acme".to_owned(),
        observed_tier: 5,
        ranked_candidates: vec![
            json!({"id": "acme_corp", "name": "Acme Corp", "tier": 5, "score": 90.0}),
        ],
        origin: json!({"lane": "apps.speakers.attribution", "speaker_id": "spk_1"}),
    };

    let row = record_ambiguity_observation(temporary.path(), &obs).unwrap();
    let review = row.get("review").and_then(Value::as_object).unwrap();
    let suppression = review
        .get("suppression")
        .and_then(Value::as_object)
        .unwrap();
    assert_eq!(suppression["reason"], "speaker_type");
    assert_eq!(suppression["evidence_key"], "speaker_type:acme_corp");

    // Adding a Person candidate reopens the ambiguity
    save_entity_identity(
        temporary.path(),
        "alice_acme",
        &json!({"id": "alice_acme", "name": "Alice Acme", "type": "Person"}),
        None,
    )
    .unwrap();

    let obs_with_person = AmbiguityObservation {
        scope: json!({"kind": "journal"}),
        query: "Acme".to_owned(),
        normalized_query: "acme".to_owned(),
        observed_tier: 5,
        ranked_candidates: vec![
            json!({"id": "acme_corp", "name": "Acme Corp", "tier": 5, "score": 90.0}),
            json!({"id": "alice_acme", "name": "Alice Acme", "tier": 5, "score": 85.0}),
        ],
        origin: json!({"lane": "apps.speakers.attribution", "speaker_id": "spk_1"}),
    };

    let reopened = record_ambiguity_observation(temporary.path(), &obs_with_person).unwrap();
    let reopened_review = reopened.get("review").and_then(Value::as_object).unwrap();
    assert!(
        reopened_review
            .get("suppression")
            .is_none_or(Value::is_null)
    );
    let history = reopened_review["history"].as_array().unwrap();
    assert_eq!(history.last().unwrap()["action"], "reopen");
}

#[test]
fn review_policy_low_prefix_score_boundary_and_reopen() {
    let temporary = TempDir::new();
    save_entity_identity(
        temporary.path(),
        "alice_walker",
        &json!({"id": "alice_walker", "name": "Alice Walker"}),
        None,
    )
    .unwrap();

    // Score == 35.0 stays open (boundary is < 35.0)
    let obs_35 = AmbiguityObservation {
        scope: json!({"kind": "journal"}),
        query: "Al".to_owned(),
        normalized_query: "al".to_owned(),
        observed_tier: 7,
        ranked_candidates: vec![
            json!({"id": "alice_walker", "name": "Alice Walker", "tier": 7, "score": 35.0}),
        ],
        origin: json!({"lane": "segment", "day": "20260804", "segment_id": "s1"}),
    };
    let row_35 = record_ambiguity_observation(temporary.path(), &obs_35).unwrap();
    assert!(row_35.get("review").is_none() || row_35["review"]["suppression"].is_null());

    // Score < 35.0 is suppressed as low_prefix
    let obs_30 = AmbiguityObservation {
        scope: json!({"kind": "journal"}),
        query: "Al".to_owned(),
        normalized_query: "al".to_owned(),
        observed_tier: 7,
        ranked_candidates: vec![
            json!({"id": "alice_walker", "name": "Alice Walker", "tier": 7, "score": 30.0}),
        ],
        origin: json!({"lane": "segment", "day": "20260804", "segment_id": "s1"}),
    };
    let row_30 = record_ambiguity_observation(temporary.path(), &obs_30).unwrap();
    let review = row_30.get("review").and_then(Value::as_object).unwrap();
    let suppression = review
        .get("suppression")
        .and_then(Value::as_object)
        .unwrap();
    assert_eq!(suppression["reason"], "low_prefix");
    assert_eq!(suppression["evidence_key"], "low_prefix:alice_walker");

    // If score improves to >= 35.0, it reopens and keeps history
    let obs_40 = AmbiguityObservation {
        scope: json!({"kind": "journal"}),
        query: "Al".to_owned(),
        normalized_query: "al".to_owned(),
        observed_tier: 7,
        ranked_candidates: vec![
            json!({"id": "alice_walker", "name": "Alice Walker", "tier": 7, "score": 40.0}),
        ],
        origin: json!({"lane": "segment", "day": "20260804", "segment_id": "s1"}),
    };
    let reopened = record_ambiguity_observation(temporary.path(), &obs_40).unwrap();
    let reopened_review = reopened.get("review").and_then(Value::as_object).unwrap();
    assert!(
        reopened_review
            .get("suppression")
            .is_none_or(Value::is_null)
    );
    let history = reopened_review["history"].as_array().unwrap();
    assert_eq!(history.last().unwrap()["action"], "reopen");
}

#[test]
fn review_policy_participation_stale_candidates_are_unanswerable() {
    let temporary = TempDir::new();
    let obs = AmbiguityObservation {
        scope: json!({"kind": "journal"}),
        query: "Unknown".to_owned(),
        normalized_query: "unknown".to_owned(),
        observed_tier: 5,
        ranked_candidates: vec![json!({"id": "ghost", "name": "Ghost", "tier": 5, "score": 80.0})],
        origin: json!({"lane": "talent.participation", "facet": "work"}),
    };

    let row = record_ambiguity_observation(temporary.path(), &obs).unwrap();
    assert_eq!(row["review"]["suppression"]["reason"], "stale");
}

fn question(scope: Value, ids: &[&str]) -> AmbiguityObservation {
    AmbiguityObservation {
        scope,
        query: "Robin".to_owned(),
        normalized_query: "robin".to_owned(),
        observed_tier: 5,
        ranked_candidates: ids
            .iter()
            .map(|id| json!({"id": id, "name": id, "tier": 5, "score": 80.0}))
            .collect(),
        origin: json!({"lane": "talent.participation", "record_id": "first"}),
    }
}

fn save_name(root: &Path, id: &str, hidden: bool) {
    save_entity_identity(
        root,
        id,
        &json!({"id": id, "name": id, "type": "Person", "blocked": hidden}),
        None,
    )
    .unwrap();
}

fn only_question(root: &Path) -> Value {
    let rows = read_ambiguities(root, MalformedPolicy::Raise).unwrap();
    assert_eq!(rows.len(), 1);
    rows.into_iter().next().unwrap()
}

fn set_aside_reason(row: &Value) -> Option<&str> {
    row.pointer("/review/suppression/reason")
        .and_then(Value::as_str)
}

#[test]
fn a_question_whose_only_name_is_hidden_is_set_aside_until_it_is_shown_again() {
    let temporary = TempDir::new();
    let root = temporary.path();
    save_name(root, "robin_a", false);
    save_name(root, "robin_b", true);
    let journal = json!({"kind": "journal"});

    let row =
        record_ambiguity_observation(root, &question(journal.clone(), &["robin_a", "robin_b"]))
            .unwrap();
    assert_eq!(set_aside_reason(&row), None, "one name can still be chosen");

    save_name(root, "robin_a", true);
    refresh_entity_review_policy(root).unwrap();
    assert_eq!(set_aside_reason(&only_question(root)), Some("stale"));

    save_name(root, "robin_a", false);
    refresh_entity_review_policy(root).unwrap();
    assert_eq!(set_aside_reason(&only_question(root)), None);
}

#[test]
fn a_facet_question_is_set_aside_when_the_facet_has_none_of_its_names() {
    let temporary = TempDir::new();
    let root = temporary.path();
    save_name(root, "robin_a", false);
    let link = root.join("facets/work/entities/robin_a/entity.json");
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    fs::write(&link, br#"{"entity_id":"robin_a"}"#).unwrap();
    let work = json!({"kind": "facet", "facet": "work"});
    let again = question(work, &["robin_a"]);
    let row = record_ambiguity_observation(root, &again).unwrap();
    assert_eq!(set_aside_reason(&row), None);
    fs::write(&link, b"not json").unwrap();
    refresh_entity_review_policy(root).unwrap();
    assert_eq!(set_aside_reason(&only_question(root)), None);
    record_ambiguity_observation(root, &again).unwrap();
    assert_eq!(set_aside_reason(&only_question(root)), None);

    fs::write(&link, br#"{"entity_id":"robin_a","detached":true}"#).unwrap();
    refresh_entity_review_policy(root).unwrap();
    let aside = only_question(root);
    assert_eq!(set_aside_reason(&aside), Some("stale"));

    // Links that can't be read say nothing, so the question stays as it was.
    fs::write(&link, b"not json").unwrap();
    refresh_entity_review_policy(root).unwrap();
    assert_eq!(only_question(root), aside);
    let seen_again = record_ambiguity_observation(root, &again).unwrap();
    assert_eq!(seen_again["review"], aside["review"]);

    fs::write(&link, br#"{"entity_id":"robin_a"}"#).unwrap();
    refresh_entity_review_policy(root).unwrap();
    assert_eq!(set_aside_reason(&only_question(root)), None);
}

#[test]
fn a_question_brought_back_by_the_owner_stays_after_its_name_is_gone() {
    for hidden in [true, false] {
        let temporary = TempDir::new();
        let root = temporary.path();
        save_name(root, "robin_a", false);
        let row =
            record_ambiguity_observation(root, &question(json!({"kind": "journal"}), &["robin_a"]))
                .unwrap();
        assert_eq!(set_aside_reason(&row), None);
        let path = root.join("entities/ambiguities.jsonl");

        // Nothing changed, so nothing is written.
        let written = fs::metadata(&path).unwrap().modified().unwrap();
        refresh_entity_review_policy(root).unwrap();
        assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), written);

        if hidden {
            save_name(root, "robin_a", true);
        } else {
            fs::remove_dir_all(root.join("entities/robin_a")).unwrap();
        }
        refresh_entity_review_policy(root).unwrap();
        assert_eq!(set_aside_reason(&only_question(root)), Some("stale"));

        restore_review(
            root,
            &ReviewRestoreTarget::Ambiguity {
                ambiguity_id: row["ambiguity_id"].as_str().unwrap().to_owned(),
            },
        )
        .unwrap()
        .unwrap();
        refresh_entity_review_policy(root).unwrap();
        assert_eq!(set_aside_reason(&only_question(root)), None, "{hidden}");
    }
}

#[test]
fn a_hidden_name_still_counts_when_the_rest_are_weak_matches() {
    let temporary = TempDir::new();
    let root = temporary.path();
    save_name(root, "robin_a", true);
    save_name(root, "robin_b", false);
    let mut weak = question(json!({"kind": "journal"}), &["robin_a", "robin_b"]);
    weak.observed_tier = 7;
    for (candidate, score) in weak.ranked_candidates.iter_mut().zip([60.0, 20.0]) {
        candidate["tier"] = json!(7);
        candidate["score"] = json!(score);
    }
    let row = record_ambiguity_observation(root, &weak).unwrap();
    assert_eq!(set_aside_reason(&row), None, "robin_b can still be chosen");
}

#[test]
fn a_question_brought_back_by_the_owner_stays_when_one_of_its_names_is_deleted() {
    let temporary = TempDir::new();
    let root = temporary.path();
    save_name(root, "robin_a", true);
    save_name(root, "robin_b", true);
    let row = record_ambiguity_observation(
        root,
        &question(json!({"kind": "journal"}), &["robin_a", "robin_b"]),
    )
    .unwrap();
    assert_eq!(set_aside_reason(&row), Some("stale"));
    restore_review(
        root,
        &ReviewRestoreTarget::Ambiguity {
            ambiguity_id: row["ambiguity_id"].as_str().unwrap().to_owned(),
        },
    )
    .unwrap()
    .unwrap();

    remove_entity_ambiguity_references(root, "robin_b").unwrap();
    fs::remove_dir_all(root.join("entities/robin_b")).unwrap();
    refresh_entity_review_policy(root).unwrap();
    let kept = only_question(root);
    assert_eq!(kept["ranked_candidates"].as_array().unwrap().len(), 1);
    assert_eq!(set_aside_reason(&kept), None);

    // A name it never had is new evidence.
    save_name(root, "robin_c", true);
    let more = question(json!({"kind": "journal"}), &["robin_a", "robin_c"]);
    let row = record_ambiguity_observation(root, &more).unwrap();
    assert_eq!(set_aside_reason(&row), Some("stale"));
}

#[test]
fn an_upgrade_looks_at_every_question_again_and_answers_none() {
    let temporary = TempDir::new();
    let root = temporary.path();
    let journal = json!({"kind": "journal"});
    save_name(root, "robin_a", false);
    record_ambiguity_observation(root, &question(journal.clone(), &["robin_a"])).unwrap();
    save_name(root, "robin_a", true);
    save_name(root, "charlie", false);
    let mut typo = question(journal, &["charlie"]);
    typo.query = "Charli".to_owned();
    typo.normalized_query = "charli".to_owned();
    typo.observed_tier = 8;
    typo.ranked_candidates[0]["tier"] = json!(8);
    typo.ranked_candidates[0]["score"] = json!(95.0);
    record_ambiguity_observation(root, &typo).unwrap();

    write_text(
        root,
        "config/journal.json",
        r#"{"entities":{"accept_tier8_typos":true}}"#,
    );
    write_text(
        root,
        "health/entity-review-sweep.json",
        r#"{"schema_version":1,"policy_version":2,"completed_at":"2026-12-01T00:00:00Z"}"#,
    );
    sweep_entity_review_policy(root).unwrap();
    // Nor does the look after each day.
    refresh_entity_review_policy(root).unwrap();

    let rows = read_ambiguities(root, MalformedPolicy::Raise).unwrap();
    let asked = |query: &str| {
        rows.iter()
            .find(|row| row["normalized_query"] == query)
            .unwrap()
    };
    assert_eq!(set_aside_reason(asked("robin")), Some("stale"));
    assert_eq!(asked("charli")["status"], "open");

    // Without that receipt this is a first sweep, which may answer it.
    fs::remove_file(root.join("health/entity-review-sweep.json")).unwrap();
    sweep_entity_review_policy(root).unwrap();
    let rows = read_ambiguities(root, MalformedPolicy::Raise).unwrap();
    assert!(rows.iter().any(|row| row["status"] == "resolved"));
}

#[test]
fn review_policy_restore_records_released_and_prevents_resuppression() {
    let temporary = TempDir::new();
    save_entity_identity(
        temporary.path(),
        "alice",
        &json!({"id": "alice", "name": "Alice"}),
        None,
    )
    .unwrap();

    let obs = AmbiguityObservation {
        scope: json!({"kind": "journal"}),
        query: "SPEAKER_01".to_owned(),
        normalized_query: "speaker 01".to_owned(),
        observed_tier: 5,
        ranked_candidates: vec![json!({"id": "alice", "name": "Alice", "tier": 5, "score": 80.0})],
        origin: json!({"lane": "apps.speakers.attribution", "day": "20260804", "segment_id": "s1"}),
    };

    let row = record_ambiguity_observation(temporary.path(), &obs).unwrap();
    let amb_id = row["ambiguity_id"].as_str().unwrap().to_owned();

    let restored = restore_review(
        temporary.path(),
        &ReviewRestoreTarget::Ambiguity {
            ambiguity_id: amb_id.clone(),
        },
    )
    .unwrap()
    .unwrap();

    let rev = restored["review"].as_object().unwrap();
    assert!(rev["suppression"].is_null());
    assert_eq!(rev["released"][0]["reason"], "placeholder");
    assert_eq!(rev["released"][0]["evidence_key"], "placeholder:speaker 01");

    // Next sweep or observation under same evidence key does not set it aside again
    let resweep = record_ambiguity_observation(temporary.path(), &obs).unwrap();
    assert!(resweep["review"]["suppression"].is_null());
}

#[test]
fn review_policy_typo_switch_off_and_on_and_fold_collision_and_undo() {
    let temporary = TempDir::new();
    save_entity_identity(
        temporary.path(),
        "charlie_bucket",
        &json!({"id": "charlie_bucket", "name": "Charlie Bucket"}),
        None,
    )
    .unwrap();

    let obs = AmbiguityObservation {
        scope: json!({"kind": "journal"}),
        query: "Charli Bucket".to_owned(),
        normalized_query: "charli bucket".to_owned(),
        observed_tier: 8,
        ranked_candidates: vec![
            json!({"id": "charlie_bucket", "name": "Charlie Bucket", "tier": 8, "score": 95.0}),
        ],
        origin: json!({"lane": "segment", "day": "20260804", "segment_id": "s1"}),
    };

    // 1. With switch off (default config), no auto-resolution
    let row_off = record_ambiguity_observation(temporary.path(), &obs).unwrap();
    assert_eq!(row_off["status"], "open");
    assert!(row_off.get("resolved_entity_id").is_none_or(Value::is_null));

    // 2. Turn switch on
    let config = json!({
        "entities": {
            "accept_tier8_typos": true
        }
    });
    fs::create_dir_all(temporary.path().join("config")).unwrap();
    fs::write(
        temporary.path().join("config/journal.json"),
        serde_json::to_vec_pretty(&config).unwrap(),
    )
    .unwrap();

    // Fold collision guard: if a second entity normalized name equals query, blocks typo acceptance
    save_entity_identity(
        temporary.path(),
        "charli_bucket_2",
        &json!({"id": "charli_bucket_2", "name": "Charli Bucket"}),
        None,
    )
    .unwrap();

    let row_collision = record_ambiguity_observation(temporary.path(), &obs).unwrap();
    assert_eq!(row_collision["status"], "open");

    // Remove collision entity
    let coll_path = temporary.path().join("entities/charli_bucket_2");
    let _ = fs::remove_dir_all(&coll_path);

    let row_on = record_ambiguity_observation(temporary.path(), &obs).unwrap();
    assert_eq!(row_on["status"], "resolved");
    assert_eq!(row_on["resolved_entity_id"], "charlie_bucket");
    let review = row_on["review"].as_object().unwrap();
    assert_eq!(review["choice"]["kind"], "automatic");
    assert_eq!(review["choice"]["reason"], "typo");
    assert_eq!(review["choice"]["entity_id"], "charlie_bucket");

    // Disabling stops new choices, but does not erase a choice already recorded.
    fs::write(temporary.path().join("config/journal.json"), b"{}").unwrap();
    assert!(
        load_resolved_ambiguity_choice(temporary.path(), &obs.scope, &obs.normalized_query)
            .unwrap()
            .is_some()
    );

    save_entity_identity(
        temporary.path(),
        "charlie_bucket",
        &json!({"id":"charlie_bucket", "name":"Charlie Bucket", "description":"Later owner edit"}),
        None,
    )
    .unwrap();
    let identity_before =
        fs::read(temporary.path().join("entities/charlie_bucket/entity.json")).unwrap();

    // Undo via restore_review returns row to open, records released typo, leaves entity identity file unchanged
    let undone = restore_review(
        temporary.path(),
        &ReviewRestoreTarget::Ambiguity {
            ambiguity_id: row_on["ambiguity_id"].as_str().unwrap().to_owned(),
        },
    )
    .unwrap()
    .unwrap();

    assert_eq!(undone["status"], "open");
    assert!(undone["resolved_entity_id"].is_null());
    let undone_rev = undone["review"].as_object().unwrap();
    assert!(undone_rev["choice"].is_null());
    assert_eq!(undone_rev["released"][0]["reason"], "typo");

    let reobserved = record_ambiguity_observation(temporary.path(), &obs).unwrap();
    assert_eq!(reobserved["status"], "open");
    assert!(
        load_resolved_ambiguity_choice(temporary.path(), &obs.scope, &obs.normalized_query)
            .unwrap()
            .is_none()
    );

    let identity_after =
        fs::read(temporary.path().join("entities/charlie_bucket/entity.json")).unwrap();
    assert_eq!(identity_before, identity_after);
}

#[test]
fn review_policy_resolve_ambiguity_group_with_revision_lock() {
    let temporary = TempDir::new();
    save_entity_identity(
        temporary.path(),
        "alice",
        &json!({"id": "alice", "name": "Alice", "type": "Person"}),
        None,
    )
    .unwrap();
    save_entity_identity(
        temporary.path(),
        "bob",
        &json!({"id": "bob", "name": "Bob", "type": "Person"}),
        None,
    )
    .unwrap();

    let obs1 = AmbiguityObservation {
        scope: json!({"kind": "journal"}),
        query: "Alice B".to_owned(),
        normalized_query: "alice b".to_owned(),
        observed_tier: 5,
        ranked_candidates: vec![
            json!({"id": "alice", "name": "Alice", "tier": 5, "score": 85.0}),
            json!({"id": "bob", "name": "Bob", "tier": 5, "score": 80.0}),
        ],
        origin: json!({"lane": "segment", "day": "20260804", "segment_id": "s1"}),
    };

    let row1 = record_ambiguity_observation(temporary.path(), &obs1).unwrap();
    let amb1_id = row1["ambiguity_id"].as_str().unwrap().to_owned();

    let mut candidate_ids = vec!["alice".to_owned(), "bob".to_owned()];
    candidate_ids.sort();
    let row1_map = row1.as_object().unwrap();
    let group_rev = ambiguity_group_revision(&candidate_ids, &[row1_map]);

    let mut eligible_by_member = HashMap::new();
    eligible_by_member.insert(
        amb1_id.clone(),
        vec![
            AmbiguityChoiceEntity {
                id: "alice".to_owned(),
                blocked: false,
            },
            AmbiguityChoiceEntity {
                id: "bob".to_owned(),
                blocked: false,
            },
        ],
    );

    let bytes_before = fs::read(temporary.path().join("entities/ambiguities.jsonl")).unwrap();

    // Wrong revision returns Err and leaves file unchanged
    let stale_req = AmbiguityGroupResolveRequest {
        entity_id: "alice".to_owned(),
        member_ids: vec![amb1_id.clone()],
        revision: "stale_revision".to_owned(),
        eligible_by_member: eligible_by_member.clone(),
    };
    let stale_res = record_ambiguity_group_choice(temporary.path(), &stale_req);
    assert!(stale_res.is_err());
    let bytes_after_stale = fs::read(temporary.path().join("entities/ambiguities.jsonl")).unwrap();
    assert_eq!(bytes_before, bytes_after_stale);

    // Correct revision resolves only selected member
    let ok_req = AmbiguityGroupResolveRequest {
        entity_id: "alice".to_owned(),
        member_ids: vec![amb1_id.clone()],
        revision: group_rev,
        eligible_by_member,
    };
    let ok_res = record_ambiguity_group_choice(temporary.path(), &ok_req).unwrap();
    assert_eq!(ok_res.len(), 1);
    assert_eq!(ok_res[0]["status"], "resolved");
    assert_eq!(ok_res[0]["resolved_entity_id"], "alice");
}

#[test]
fn review_policy_sweep_empty_journal_and_idempotency_and_malformed_refusal() {
    let temporary = TempDir::new();
    sweep_entity_review_policy(temporary.path()).unwrap();

    let receipt_path = temporary.path().join("health/entity-review-sweep.json");
    assert!(receipt_path.exists());
    let receipt: Value = serde_json::from_str(&fs::read_to_string(&receipt_path).unwrap()).unwrap();
    assert_eq!(receipt["schema_version"], 1);
    assert_eq!(receipt["policy_version"], ENTITY_REVIEW_POLICY_VERSION);
    assert!(receipt["completed_at"].is_string());

    // A second sweep is a no-op
    sweep_entity_review_policy(temporary.path()).unwrap();

    // Malformed identity file: sweep returns Err, does not write receipt if missing, and does not set ambiguity stale
    let malformed_temp = TempDir::new();
    let bad_entity_dir = malformed_temp.path().join("entities/bad_entity");
    fs::create_dir_all(&bad_entity_dir).unwrap();
    fs::write(bad_entity_dir.join("entity.json"), b"not json").unwrap();

    let obs = AmbiguityObservation {
        scope: json!({"kind": "journal"}),
        query: "Unknown".to_owned(),
        normalized_query: "unknown".to_owned(),
        observed_tier: 5,
        ranked_candidates: vec![
            json!({"id": "bad_entity", "name": "Bad Entity", "tier": 5, "score": 90.0}),
        ],
        origin: json!({"lane": "segment", "day": "20260804", "segment_id": "s1"}),
    };
    let bad_row = json!({
        "schema_version": 1,
        "ambiguity_id": "amb_test",
        "scope": obs.scope,
        "normalized_query": obs.normalized_query,
        "original_query": obs.query,
        "latest_query": obs.query,
        "observed_tier": obs.observed_tier,
        "ranked_candidates": obs.ranked_candidates,
        "origins": [obs.origin],
        "origin_keys": ["test_key"],
        "first_seen": "2026-08-04T00:00:00Z",
        "last_seen": "2026-08-04T00:00:00Z",
        "occurrence_count": 1,
        "status": "open",
        "audit": {"prior_choices": []},
    });
    let amb_path = malformed_temp.path().join("entities/ambiguities.jsonl");
    fs::create_dir_all(malformed_temp.path().join("entities")).unwrap();
    fs::write(
        &amb_path,
        format!("{}\n", serde_json::to_string(&bad_row).unwrap()),
    )
    .unwrap();

    let sweep_err = sweep_entity_review_policy(malformed_temp.path());
    assert!(sweep_err.is_err());
    assert!(
        !malformed_temp
            .path()
            .join("health/entity-review-sweep.json")
            .exists()
    );

    let unparsed = fs::read_to_string(&amb_path).unwrap();
    let row_after: Value = serde_json::from_str(unparsed.trim()).unwrap();
    assert!(row_after.get("review").is_none() || row_after["review"]["suppression"].is_null());
}

#[test]
fn review_group_rejects_changed_scores_and_current_block_without_partial_answers() {
    let temporary = TempDir::new();
    save_entity_identity(
        temporary.path(),
        "morgan",
        &json!({"id":"morgan", "name":"Morgan Vale", "type":"Person"}),
        None,
    )
    .unwrap();
    let mut obs = AmbiguityObservation {
        scope: json!({"kind":"journal"}),
        query: "Morgan V".into(),
        normalized_query: "morgan v".into(),
        observed_tier: 7,
        ranked_candidates: vec![
            json!({"id":"morgan", "name":"Morgan Vale", "tier":7, "score":70.0}),
        ],
        origin: json!({"lane":"talent.participation", "record_id":"first"}),
    };
    let first = record_ambiguity_observation(temporary.path(), &obs).unwrap();
    obs.query = "M Vale".into();
    obs.normalized_query = "m vale".into();
    let second = record_ambiguity_observation(temporary.path(), &obs).unwrap();
    let ids = vec!["morgan".to_owned()];
    let mut request = AmbiguityGroupResolveRequest {
        entity_id: "morgan".into(),
        member_ids: vec![first["ambiguity_id"].as_str().unwrap().into()],
        revision: ambiguity_group_revision(
            &ids,
            &[first.as_object().unwrap(), second.as_object().unwrap()],
        ),
        eligible_by_member: HashMap::from([(
            first["ambiguity_id"].as_str().unwrap().into(),
            vec![AmbiguityChoiceEntity {
                id: "morgan".into(),
                blocked: false,
            }],
        )]),
    };
    obs.ranked_candidates[0]["score"] = json!(71.0);
    let changed = record_ambiguity_observation(temporary.path(), &obs).unwrap();
    let queue = temporary.path().join("entities/ambiguities.jsonl");
    let before = fs::read(&queue).unwrap();
    assert!(record_ambiguity_group_choice(temporary.path(), &request).is_err());
    assert_eq!(fs::read(&queue).unwrap(), before);
    request.revision = ambiguity_group_revision(
        &ids,
        &[first.as_object().unwrap(), changed.as_object().unwrap()],
    );
    save_entity_identity(
        temporary.path(),
        "morgan",
        &json!({"id":"morgan", "name":"Morgan Vale", "type":"Person", "blocked":true}),
        None,
    )
    .unwrap();
    assert!(record_ambiguity_group_choice(temporary.path(), &request).is_err());
    assert_eq!(fs::read(&queue).unwrap(), before);
    save_entity_identity(
        temporary.path(),
        "morgan",
        &json!({"id":"morgan", "name":"Morgan Vale", "type":"Person"}),
        None,
    )
    .unwrap();
    record_ambiguity_group_choice(temporary.path(), &request).unwrap();
    let rows = read_ambiguities(temporary.path(), MalformedPolicy::Raise).unwrap();
    assert_eq!(rows.iter().filter(|r| r["status"] == "resolved").count(), 1);
    assert_eq!(rows.iter().filter(|r| r["status"] == "open").count(), 1);
}

#[test]
fn new_stale_merge_suggestions_are_reversible_and_fresh_evidence_reopens() {
    let temporary = TempDir::new();
    save_entity_identity(
        temporary.path(),
        "taylor",
        &json!({"id":"taylor", "name":"Taylor Reed"}),
        None,
    )
    .unwrap();
    let record = || {
        crate::record_merge_candidate(
            temporary.path(),
            "work",
            "20260924",
            "Taylor Reed",
            "taylor",
            "Morgan Vale",
            "morgan",
            "name variant",
            None,
            None,
            None,
        )
        .unwrap()
        .0
    };
    let row = record();
    assert_eq!(row["review"]["suppression"]["reason"], "stale");
    restore_review(
        temporary.path(),
        &ReviewRestoreTarget::MergeCandidate {
            facet: "work".into(),
            source_slug: "taylor".into(),
            target_slug: "morgan".into(),
        },
    )
    .unwrap();
    assert!(record()["review"]["suppression"].is_null());
    // A fresh row becomes answerable as soon as its target is present.
    let proposals = vec![
        json!({"facet":"home", "source":"Taylor Reed", "source_slug":"taylor", "target":"Morgan Vale", "target_slug":"morgan", "day":"20260924", "summary":"name variant"}),
    ];
    let prepared = crate::prepare_merge_proposals(temporary.path(), &proposals).unwrap();
    crate::publish_merge_proposals(temporary.path(), &prepared, true, || Ok(()), || Ok(()))
        .unwrap();
    save_entity_identity(
        temporary.path(),
        "morgan",
        &json!({"id":"morgan", "name":"Morgan Vale"}),
        None,
    )
    .unwrap();
    let prepared = crate::prepare_merge_proposals(temporary.path(), &proposals).unwrap();
    let rows: Vec<Value> = prepared
        .after
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert!(rows.iter().find(|r| r["facet"] == "home").unwrap()["review"]["suppression"].is_null());
}

#[test]
fn merge_proposals_conflict_only_when_their_own_rows_move() {
    let temporary = TempDir::new();
    let proposal = |facet: &str, source: &str, target: &str| json!({"facet":facet, "day":"20260828", "source":source, "source_slug":source.to_lowercase(), "target":target, "target_slug":target.to_lowercase(), "summary":"name variant"});
    let publish = |batch: &crate::PreparedMergeProposals| {
        crate::publish_merge_proposals(temporary.path(), batch, true, || Ok(()), || Ok(()))
    };
    publish(
        &crate::prepare_merge_proposals(temporary.path(), &[proposal("work", "Ada", "Lovelace")])
            .unwrap(),
    )
    .unwrap();

    // Two facets reviewing the same day prepare from the same file.
    let home =
        crate::prepare_merge_proposals(temporary.path(), &[proposal("home", "Bo", "Bob")]).unwrap();
    let work = crate::prepare_merge_proposals(temporary.path(), &[proposal("work", "Al", "Alan")])
        .unwrap();
    publish(&home).unwrap();
    publish(&work).unwrap();
    let rows = crate::load_merge_candidates(temporary.path(), None, None).unwrap();
    let pairs: Vec<_> = rows
        .iter()
        .map(|row| {
            (
                row["facet"].as_str().unwrap(),
                row["source_slug"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(pairs, [("work", "ada"), ("home", "bo"), ("work", "al")]);
    let published =
        fs::read_to_string(temporary.path().join("entities/review-candidates.jsonl")).unwrap();
    publish(&work).unwrap();
    assert_eq!(
        fs::read_to_string(temporary.path().join("entities/review-candidates.jsonl")).unwrap(),
        published
    );

    // An owner decision on a row the batch changes is still a conflict.
    let mut renewed = proposal("work", "Ada", "Lovelace");
    renewed["summary"] = json!("fresh evidence");
    let later = crate::prepare_merge_proposals(temporary.path(), &[renewed]).unwrap();
    crate::dismiss_merge_candidate(temporary.path(), "work", "ada", "lovelace").unwrap();
    let error = publish(&later).unwrap_err();
    assert_eq!(
        error.kind(),
        Some(crate::ReviewOwnerConflictKind::MergeProposalsChanged)
    );
}

#[test]
fn review_sweep_refuses_bad_merge_rows_without_completion_and_retries_safely() {
    let temporary = TempDir::new();
    let entities = temporary.path().join("entities");
    fs::create_dir_all(&entities).unwrap();
    let merges = entities.join("review-candidates.jsonl");
    fs::write(&merges, b"not json\n").unwrap();
    assert!(sweep_entity_review_policy(temporary.path()).is_err());
    assert_eq!(fs::read(&merges).unwrap(), b"not json\n");
    assert!(
        !temporary
            .path()
            .join("health/entity-review-sweep.json")
            .exists()
    );
    fs::write(&merges, b"").unwrap();
    sweep_entity_review_policy(temporary.path()).unwrap();
    assert!(
        temporary
            .path()
            .join("health/entity-review-sweep.json")
            .exists()
    );
}

#[test]
fn typo_acceptance_requires_current_facet_membership_and_respects_any_undo() {
    let temporary = TempDir::new();
    save_entity_identity(
        temporary.path(),
        "charlie",
        &json!({"id":"charlie", "name":"Charlie Bucket", "type":"Person"}),
        None,
    )
    .unwrap();
    fs::create_dir_all(temporary.path().join("config")).unwrap();
    fs::write(
        temporary.path().join("config/journal.json"),
        br#"{"entities":{"accept_tier8_typos":true}}"#,
    )
    .unwrap();
    let obs = AmbiguityObservation {
        scope: json!({"kind":"facet", "facet":"work"}),
        query: "Charli Bucket".to_owned(),
        normalized_query: "charli bucket".to_owned(),
        observed_tier: 8,
        ranked_candidates: vec![
            json!({"id":"charlie", "name":"Charlie Bucket", "tier":8, "score":95.0}),
        ],
        origin: json!({"lane":"talent.participation", "record_id":"first"}),
    };
    let absent = record_ambiguity_observation(temporary.path(), &obs).unwrap();
    assert_eq!(absent["status"], "open");
    let link = temporary
        .path()
        .join("facets/work/entities/relationship/entity.json");
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    fs::write(&link, br#"{"entity_id":"charlie","detached":true}"#).unwrap();
    assert_eq!(
        record_ambiguity_observation(temporary.path(), &obs).unwrap()["status"],
        "open"
    );
    fs::write(&link, br#"{"entity_id":"charlie"}"#).unwrap();
    sweep_entity_review_policy(temporary.path()).unwrap();
    assert!(
        load_resolved_ambiguity_choice(temporary.path(), &obs.scope, &obs.normalized_query)
            .unwrap()
            .is_some()
    );
    restore_review(
        temporary.path(),
        &ReviewRestoreTarget::Ambiguity {
            ambiguity_id: absent["ambiguity_id"].as_str().unwrap().to_owned(),
        },
    )
    .unwrap();
    assert_eq!(
        record_ambiguity_observation(temporary.path(), &obs).unwrap()["status"],
        "open"
    );
}

#[test]
fn only_an_object_is_an_identity_and_anything_else_present_is_malformed() {
    use crate::{IdentityObservation, observe_entity_identity, read_entity_identity};

    for (text, malformed) in [("null", false), ("[]", true), ("{", true), ("", false)] {
        let temporary = TempDir::new();
        write_text(temporary.path(), "entities/ada/entity.json", text);
        let observed = observe_entity_identity(temporary.path(), "ada").unwrap();
        if malformed {
            assert!(
                matches!(observed, IdentityObservation::Malformed(_)),
                "{text}"
            );
        } else {
            assert_eq!(observed, IdentityObservation::Absent, "{text}");
        }
        assert_eq!(read_entity_identity(temporary.path(), "ada").unwrap(), None);
        // Observing never sets the file aside.
        assert_eq!(
            fs::read_to_string(temporary.path().join("entities/ada/entity.json")).unwrap(),
            text
        );
    }
    let temporary = TempDir::new();
    fs::create_dir_all(temporary.path().join("entities/ada")).unwrap();
    assert_eq!(
        observe_entity_identity(temporary.path(), "ada").unwrap(),
        IdentityObservation::Absent
    );
    write_text(
        temporary.path(),
        "entities/ada/entity.json",
        r#"{"name":"Ada"}"#,
    );
    let IdentityObservation::Present(snapshot) =
        observe_entity_identity(temporary.path(), "ada").unwrap()
    else {
        panic!("an object is an identity");
    };
    assert_eq!(snapshot.entity_id(), "ada");
    assert_eq!(
        read_entity_identity(temporary.path(), "ada").unwrap(),
        Some(snapshot)
    );
}

#[test]
fn entity_listings_give_one_entity_per_id_the_one_the_identity_map_resolves() {
    use crate::{live_journal_entities, load_all_journal_entities, read_identity_map};

    let temporary = TempDir::new();
    // `ann/` falls back to its folder; `z_ann/` writes the id, so it owns `ann`.
    write_text(
        temporary.path(),
        "entities/ann/entity.json",
        r#"{"name":"Ann"}"#,
    );
    write_text(
        temporary.path(),
        "entities/z_ann/entity.json",
        r#"{"id":"ann","name":"Ann Z"}"#,
    );
    write_text(
        temporary.path(),
        "entities/bob/entity.json",
        r#"{"name":"Bob"}"#,
    );

    let listed = load_all_journal_entities(temporary.path()).unwrap();
    assert_eq!(
        listed
            .iter()
            .map(|entity| (entity.id.as_str(), entity.value["name"].as_str().unwrap()))
            .collect::<Vec<_>>(),
        vec![("ann", "Ann Z"), ("bob", "Bob")]
    );
    let map = read_identity_map(temporary.path()).unwrap();
    for (dir, entity) in live_journal_entities(temporary.path()).unwrap() {
        assert_eq!(map.resolved[&entity.id], dir);
    }
}

#[cfg(feature = "full-tests")]
#[test]
fn cancelled_entity_publication_after_file_lock_wait_and_positive_twins() {
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, mpsc};
    for ambiguity in [false, true] {
        for cancel in [false, true] {
            let root = TempDir::new();
            if ambiguity {
                record_ambiguity_observation(root.path(), &valid_observation()).unwrap();
            } else {
                crate::record_merge_candidate(
                    root.path(),
                    "work",
                    "20260805",
                    "Ada",
                    "ada",
                    "Ada Lovelace",
                    "ada_lovelace",
                    "before",
                    None,
                    None,
                    None,
                )
                .unwrap();
            }
            let path = if ambiguity {
                root.path().join("entities/ambiguities.jsonl")
            } else {
                root.path().join(
                    solstone_core_journal_io::durability::artifact(
                        solstone_core_journal_io::durability::ArtifactId::EntityReviewCandidates,
                    )
                    .path,
                )
            };
            let before = fs::read(&path).unwrap();
            let held = hold_lock(&path, LockOptions::default()).unwrap();
            let cancelled = Arc::new(AtomicBool::new(false));
            let flag = cancelled.clone();
            let journal = root.path().to_path_buf();
            let (started, ready) = mpsc::channel();
            let (checkpoint, reached) = mpsc::channel();
            let worker = std::thread::spawn(move || {
                started.send(()).unwrap();
                let check = || {
                    checkpoint.send(()).unwrap();
                    if flag.load(Ordering::SeqCst) {
                        Err("cancelled".into())
                    } else {
                        Ok(())
                    }
                };
                if ambiguity {
                    let mut observation = valid_observation();
                    observation.query.push_str(" later");
                    crate::record_ambiguity_observation_checked(&journal, &observation, &check)
                        .map(|_| ())
                        .map_err(|e| e.to_string())
                } else {
                    crate::record_merge_candidate_checked(
                        &journal,
                        "work",
                        "20260806",
                        "Ada",
                        "ada",
                        "Ada Lovelace",
                        "ada_lovelace",
                        "after",
                        None,
                        None,
                        None,
                        &check,
                    )
                    .map(|_| ())
                    .map_err(|e| e.to_string())
                }
            });
            ready.recv_timeout(Duration::from_secs(2)).unwrap();
            assert!(reached.recv_timeout(Duration::from_millis(100)).is_err());
            cancelled.store(cancel, Ordering::SeqCst);
            drop(held);
            let result = worker.join().unwrap();
            if cancel {
                assert_eq!(result.unwrap_err(), "cancelled");
                assert_eq!(fs::read(&path).unwrap(), before);
            } else {
                result.unwrap();
                assert_ne!(fs::read(&path).unwrap(), before);
            }
        }
    }
}

#[test]
fn save_entity_identity_with_map_matches_public_save() {
    let j_public = tempfile::tempdir_in("/var/tmp").unwrap();
    let j_map = tempfile::tempdir_in("/var/tmp").unwrap();

    let payload = json!({
        "id": "alice",
        "name": "Alice Smith",
        "email": "alice@example.com"
    });
    let op = crate::EntityOperationContext {
        kind: crate::EntityOperationKind::Update,
        caller: Value::Null,
        actor: Value::Null,
        metadata: json!({"note": "test"}),
    };

    for root in [j_public.path(), j_map.path()] {
        let prep_dir = root.join("entities/alice/history/prepared/staging_prep1");
        fs::create_dir_all(&prep_dir).unwrap();
        let prep_event = json!({
            "schema_version": 1,
            "version_id": "vh_prep1",
            "seq": 1,
            "ts": "2026-10-22T00:00:00Z",
            "entity_id": "alice",
            "entity_dir": "alice",
            "kind": "create",
            "identity_before": null,
            "identity_after": {
                "id": "alice",
                "name": "Alice Initial"
            },
            "operation": {
                "kind": "create",
                "caller": null,
                "actor": null,
                "metadata": {}
            }
        });
        fs::write(
            prep_dir.join("event.json"),
            serde_json::to_vec_pretty(&prep_event).unwrap(),
        )
        .unwrap();
    }

    // Public path
    save_entity_identity(j_public.path(), "alice", &payload, Some(&op)).unwrap();

    // Map-taking path
    let _lock = crate::hold_entity_trust_lock(j_map.path()).unwrap();
    let map = read_identity_map(j_map.path()).unwrap();
    save_entity_identity_with_map(j_map.path(), "alice", &payload, Some(&op), &map, None).unwrap();
    drop(_lock);

    // Verify prepared directory is empty on both
    let prep_pub = read_prepared_history(j_public.path(), "alice").unwrap();
    let prep_map = read_prepared_history(j_map.path(), "alice").unwrap();
    assert!(prep_pub.is_empty());
    assert!(prep_map.is_empty());

    // Compare identity objects (identical except updated_at)
    let mut id_pub = read_entity_identity(j_public.path(), "alice")
        .unwrap()
        .unwrap()
        .value()
        .clone();
    let mut id_map = read_entity_identity(j_map.path(), "alice")
        .unwrap()
        .unwrap()
        .value()
        .clone();
    id_pub.as_object_mut().unwrap().remove("updated_at");
    id_map.as_object_mut().unwrap().remove("updated_at");
    assert_eq!(id_pub, id_map);

    // Compare history events (identical except version_id, ts, operation)
    let evs_pub = read_visible_history(j_public.path(), "alice").unwrap();
    let evs_map = read_visible_history(j_map.path(), "alice").unwrap();
    assert_eq!(evs_pub.len(), evs_map.len());
    for (e_pub, e_map) in evs_pub.iter().zip(evs_map.iter()) {
        let mut v_pub = e_pub.value().clone();
        let mut v_map = e_map.value().clone();
        for obj in [
            v_pub.as_object_mut().unwrap(),
            v_map.as_object_mut().unwrap(),
        ] {
            obj.remove("version_id");
            obj.remove("ts");
            obj.remove("operation");
        }
        assert_eq!(v_pub, v_map);
    }
}

#[test]
fn batched_ambiguity_observations_rewrite_once_and_match_one_at_a_time() {
    // Every fourth observation repeats an earlier name from another origin, so
    // the batch both creates rows and updates rows it created itself.
    let observations = (0..40)
        .map(|index| {
            let query = format!("person {}", if index % 4 == 3 { index - 3 } else { index });
            AmbiguityObservation {
                scope: json!({"kind": "journal"}),
                query: query.clone(),
                normalized_query: query,
                observed_tier: 5,
                ranked_candidates: ["a", "b"]
                    .into_iter()
                    .map(|id| json!({"id": id, "name": id, "tier": 5, "score": 1.0}))
                    .collect(),
                origin: json!({"lane": "archive_merge", "source_entity_id": format!("source_{index}")}),
            }
        })
        .collect::<Vec<_>>();
    let one_at_a_time = TempDir::new();
    crate::reset_test_counters();
    for observation in &observations {
        record_ambiguity_observation(one_at_a_time.path(), observation).unwrap();
    }
    assert_eq!(crate::ambiguity_rewrite_count(), observations.len());
    let batched = TempDir::new();
    crate::reset_test_counters();
    let applied = crate::record_ambiguity_observations(batched.path(), &observations).unwrap();
    assert_eq!(crate::ambiguity_rewrite_count(), 1);
    assert_eq!(applied, observations.len());
    // The two journals are written moments apart; compare all but the clock.
    fn without_times(value: &mut Value) {
        match value {
            Value::Object(object) => {
                for key in [
                    "at",
                    "first_seen",
                    "last_seen",
                    "resolved_at",
                    "replaced_at",
                    "completed_at",
                ] {
                    object.remove(key);
                }
                object.values_mut().for_each(without_times);
            }
            Value::Array(items) => items.iter_mut().for_each(without_times),
            _ => {}
        }
    }
    let settled = |root: &Path| {
        let mut rows = read_ambiguities(root, MalformedPolicy::Raise).unwrap();
        rows.iter_mut().for_each(without_times);
        rows
    };
    let expected = settled(one_at_a_time.path());
    assert_eq!(expected.len(), 30);
    assert_eq!(settled(batched.path()), expected);
}

fn suggest(root: &Path, source: &str, target: &str) -> Value {
    crate::record_merge_candidate(
        root, "work", "20260909", source, source, target, target, "alike", None, None, None,
    )
    .unwrap()
    .0
}

/// A suggestion is set aside while one side is gone, with no question about a
/// name in the journal at all.
#[test]
fn the_look_after_each_day_covers_suggested_duplicates() {
    let temporary = TempDir::new();
    let root = temporary.path();
    save_name(root, "robin_a", false);
    save_name(root, "robin_b", false);
    assert_eq!(set_aside_reason(&suggest(root, "robin_a", "robin_b")), None);
    let path = root.join("entities/review-candidates.jsonl");
    let only = || crate::load_merge_candidates(root, None, None).unwrap()[0].clone();

    // Nothing changed, so nothing is written.
    let written = fs::metadata(&path).unwrap().modified().unwrap();
    refresh_entity_review_policy(root).unwrap();
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), written);

    fs::remove_dir_all(root.join("entities/robin_b")).unwrap();
    refresh_entity_review_policy(root).unwrap();
    assert_eq!(set_aside_reason(&only()), Some("stale"));
    save_name(root, "robin_b", false);
    refresh_entity_review_policy(root).unwrap();
    assert_eq!(set_aside_reason(&only()), None);
}

#[test]
fn seeing_an_answered_pair_again_changes_nothing() {
    for status in ["dismissed", "accepted", "resolved", "open"] {
        let temporary = TempDir::new();
        let root = temporary.path();
        save_name(root, "robin_a", false);
        save_name(root, "robin_b", false);
        suggest(root, "robin_a", "robin_b");
        let path = root.join("entities/review-candidates.jsonl");
        let mut row: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        row["status"] = json!(status);
        row["evidence"]["summary"] = json!("as it was answered");
        let before = format!("{row}\n");
        fs::write(&path, &before).unwrap();
        suggest(root, "robin_a", "robin_b");
        let after = fs::read_to_string(&path).unwrap();
        assert_eq!(after == before, status != "open", "{status}");
    }
}

/// A question only about whose voice it is can only be answered with a person,
/// one at a time as well as in a group.
#[test]
fn a_question_about_a_speaker_is_only_answered_with_a_person() {
    for (kind, lane, allowed) in [
        (json!("Tool"), "apps.speakers.attribution", false),
        (Value::Null, "apps.speakers.attribution", false),
        (json!("Person"), "apps.speakers.attribution", true),
        (json!("Tool"), "talent.participation", true),
    ] {
        let temporary = TempDir::new();
        let root = temporary.path();
        let folder = root.join("entities/robin_a");
        fs::create_dir_all(&folder).unwrap();
        let mut identity = json!({"id": "robin_a", "name": "Robin"});
        if !kind.is_null() {
            identity["type"] = kind.clone();
        }
        fs::write(folder.join("entity.json"), identity.to_string()).unwrap();
        let scope = json!({"kind": "journal"});
        let mut asked = question(scope.clone(), &["robin_a"]);
        asked.origin = json!({"lane": lane, "speaker_id": "spk_1"});
        record_ambiguity_observation(root, &asked).unwrap();
        let answer = crate::record_ambiguity_choice(
            root,
            &crate::AmbiguityChoiceRequest {
                scope,
                query: asked.query.clone(),
                entity_id: "robin_a".into(),
                origin: None,
            },
            &[crate::AmbiguityChoiceEntity {
                id: "robin_a".into(),
                blocked: false,
            }],
        );
        assert_eq!(answer.is_ok(), allowed, "{kind} in {lane}");
        let status = if allowed { "resolved" } else { "open" };
        assert_eq!(only_question(root)["status"], status, "{kind} in {lane}");
    }
}

/// A question about whose voice it is needs a name saved as a person that can
/// still be chosen. Without one it's set aside, and saving the type brings it
/// back.
#[test]
fn a_question_about_a_speaker_waits_for_someone_saved_as_a_person() {
    let temporary = TempDir::new();
    let root = temporary.path();
    let save = |id: &str, kind: Value, hidden: bool| {
        let folder = root.join("entities").join(id);
        fs::create_dir_all(&folder).unwrap();
        let mut identity = json!({"id": id, "name": id, "blocked": hidden});
        if !kind.is_null() {
            identity["type"] = kind;
        }
        fs::write(folder.join("entity.json"), identity.to_string()).unwrap();
    };
    let ask = |lane: &str| {
        let mut asked = question(json!({"kind": "journal"}), &["robin_a", "robin_b"]);
        asked.origin = json!({"lane": lane, "speaker_id": "spk_1"});
        record_ambiguity_observation(root, &asked).unwrap()
    };
    save("robin_a", Value::Null, false);
    save("robin_b", json!("Company"), false);
    let row = ask("apps.speakers.attribution");
    assert_eq!(set_aside_reason(&row), Some("speaker_type"));

    save("robin_a", json!("Person"), false);
    refresh_entity_review_policy(root).unwrap();
    assert_eq!(set_aside_reason(&only_question(root)), None);

    // The one person is hidden, so nobody shown can be the answer.
    save("robin_a", json!("Person"), true);
    refresh_entity_review_policy(root).unwrap();
    let row = only_question(root);
    assert_eq!(set_aside_reason(&row), Some("speaker_type"));

    // Asked anywhere else too, it can be about anything.
    save("robin_a", Value::Null, false);
    assert_eq!(set_aside_reason(&ask("talent.participation")), None);
}
