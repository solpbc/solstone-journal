// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde_json::{Value, json};

use crate::{
    AmbiguityChoiceEntity, AmbiguityChoiceRequest, AmbiguityObservation, EntityLifecycleError,
    create_journal_entity, delete_entity_directory, entity_last_active_day, entity_last_active_ts,
    entity_matches_identity_name, entity_memory_path, entity_path, has_journal_principal,
    is_valid_entity_type, last_active_day_for_ts, read_entity_identity, read_identity_map,
    read_journal_principal, read_visible_history, record_ambiguity_choice,
    record_ambiguity_observation, remove_entity_ambiguity_references,
    restore_journal_entity_version, save_entity_identity, unblock_journal_entity,
};

static NEXT_TEMP_DIR: AtomicU64 = AtomicU64::new(0);
const LIFECYCLE_FIXTURE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/entity_lifecycle.json"
));

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> Self {
        let sequence = NEXT_TEMP_DIR.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "solstone-core-entity-lifecycle-{}-{sequence}",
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
fn unblock_clears_blocked_and_refuses_missing_or_unblocked_without_writing() {
    let temporary = TempDir::new();
    save_entity_identity(
        temporary.path(),
        "blocked",
        &json!({"id": "blocked", "blocked": true, "name": "Blocked"}),
        None,
    )
    .unwrap();
    let event = unblock_journal_entity(temporary.path(), "blocked").unwrap();
    assert_eq!(event["kind"], "update");
    assert!(
        read_entity_identity(temporary.path(), "blocked")
            .unwrap()
            .unwrap()
            .value()
            .get("blocked")
            .is_none()
    );

    save_entity_identity(
        temporary.path(),
        "open",
        &json!({"id": "open", "name": "Open"}),
        None,
    )
    .unwrap();
    let open_before = fs::read(temporary.path().join("entities/open/entity.json")).unwrap();
    assert!(matches!(
        unblock_journal_entity(temporary.path(), "open"),
        Err(EntityLifecycleError::EntityNotBlocked { .. })
    ));
    assert_eq!(
        fs::read(temporary.path().join("entities/open/entity.json")).unwrap(),
        open_before
    );
    assert!(matches!(
        unblock_journal_entity(temporary.path(), "missing"),
        Err(EntityLifecycleError::EntityNotFound { .. })
    ));
    assert!(!temporary.path().join("entities/missing").exists());
}

#[test]
fn restore_of_hidden_entity_writes_nothing_even_if_version_id_also_missing() {
    let temporary = TempDir::new();
    let _event = save_entity_identity(
        temporary.path(),
        "hidden",
        &json!({"id": "hidden", "name": "Hidden", "blocked": true}),
        None,
    )
    .unwrap()
    .event
    .unwrap();
    let identity_before = fs::read(temporary.path().join("entities/hidden/entity.json")).unwrap();
    let history_path = temporary.path().join("entities/hidden/history.jsonl");
    let history_before = fs::read(&history_path).ok();

    let err = restore_journal_entity_version(temporary.path(), "hidden", "bogus_version_id", None)
        .unwrap_err();
    assert!(matches!(
        err,
        EntityLifecycleError::RestoreWhileHidden { entity_id } if entity_id == "hidden"
    ));
    assert_eq!(
        fs::read(temporary.path().join("entities/hidden/entity.json")).unwrap(),
        identity_before
    );
    assert_eq!(fs::read(&history_path).ok(), history_before);
}

#[test]
fn restore_of_visible_entity_drops_blocked_from_hidden_era_snapshot() {
    let temporary = TempDir::new();
    let hidden_snapshot = save_entity_identity(
        temporary.path(),
        "target",
        &json!({"id": "target", "name": "Target Hidden", "type": "Person", "blocked": true}),
        None,
    )
    .unwrap()
    .event
    .unwrap();
    let hidden_version = hidden_snapshot["version_id"].as_str().unwrap();

    save_entity_identity(
        temporary.path(),
        "target",
        &json!({"id": "target", "name": "Target Visible", "type": "Person"}),
        None,
    )
    .unwrap();

    let restored_event =
        restore_journal_entity_version(temporary.path(), "target", hidden_version, None).unwrap();

    let disk_identity = read_entity_identity(temporary.path(), "target")
        .unwrap()
        .unwrap();
    assert_eq!(disk_identity.value()["name"], "Target Hidden");
    assert_eq!(restored_event["identity_after"]["name"], "Target Hidden");
    assert_eq!(disk_identity.value().get("blocked"), None);
    assert_eq!(restored_event["identity_after"].get("blocked"), None);
}

#[test]
fn restore_refuses_target_merge_and_crossing_later_merge() {
    let target_merge = TempDir::new();
    let target_event = save_entity_identity(
        target_merge.path(),
        "alice",
        &json!({"id": "alice", "name": "Alice"}),
        None,
    )
    .unwrap()
    .event
    .unwrap();
    rewrite_event_kind(
        target_merge.path(),
        "alice",
        &target_event["version_id"],
        "merge",
    );
    assert!(matches!(
        restore_journal_entity_version(
            target_merge.path(),
            "alice",
            target_event["version_id"].as_str().unwrap(),
            None,
        ),
        Err(EntityLifecycleError::RestoreTargetsRecordedMerge)
    ));

    let later_merge = TempDir::new();
    let first = save_entity_identity(
        later_merge.path(),
        "alice",
        &json!({"id": "alice", "name": "Before"}),
        None,
    )
    .unwrap()
    .event
    .unwrap();
    let second = save_entity_identity(
        later_merge.path(),
        "alice",
        &json!({"id": "alice", "name": "After"}),
        None,
    )
    .unwrap()
    .event
    .unwrap();
    rewrite_event_kind(later_merge.path(), "alice", &second["version_id"], "merge");
    assert!(matches!(
        restore_journal_entity_version(
            later_merge.path(),
            "alice",
            first["version_id"].as_str().unwrap(),
            None,
        ),
        Err(EntityLifecycleError::RestoreCrossesRecordedMerge)
    ));
}

#[test]
fn restore_validates_snapshot_identity_and_principal_uniqueness() {
    let mismatch = TempDir::new();
    let event = save_entity_identity(
        mismatch.path(),
        "alice",
        &json!({"id": "alice", "name": "Alice"}),
        None,
    )
    .unwrap()
    .event
    .unwrap();
    rewrite_event_identity(mismatch.path(), "alice", &event["version_id"], "other");
    assert!(matches!(
        restore_journal_entity_version(
            mismatch.path(),
            "alice",
            event["version_id"].as_str().unwrap(),
            None,
        ),
        Err(EntityLifecycleError::RestoreSnapshotIdentityMismatch { .. })
    ));

    let principal = TempDir::new();
    let principal_version = save_entity_identity(
        principal.path(),
        "alice",
        &json!({"id": "alice", "name": "Alice", "type": "Person", "is_principal": true}),
        None,
    )
    .unwrap()
    .event
    .unwrap();
    save_entity_identity(
        principal.path(),
        "alice",
        &json!({"id": "alice", "name": "Alice", "type": "Person", "is_principal": false}),
        None,
    )
    .unwrap();
    save_entity_identity(
        principal.path(),
        "bob",
        &json!({"id": "bob", "name": "Bob", "type": "Person", "is_principal": true}),
        None,
    )
    .unwrap();
    assert!(matches!(
        restore_journal_entity_version(
            principal.path(),
            "alice",
            principal_version["version_id"].as_str().unwrap(),
            None,
        ),
        Err(EntityLifecycleError::RestoreWouldCreateSecondPrincipal {
            existing_entity_id,
            ..
        }) if existing_entity_id == "bob"
    ));

    let self_principal = TempDir::new();
    let self_version = save_entity_identity(
        self_principal.path(),
        "alice",
        &json!({"id": "alice", "name": "Before", "type": "Person", "is_principal": true}),
        None,
    )
    .unwrap()
    .event
    .unwrap();
    save_entity_identity(
        self_principal.path(),
        "alice",
        &json!({"id": "alice", "name": "After", "type": "Person", "is_principal": true}),
        None,
    )
    .unwrap();
    assert!(
        restore_journal_entity_version(
            self_principal.path(),
            "alice",
            self_version["version_id"].as_str().unwrap(),
            None,
        )
        .is_ok()
    );
}

/// Restoring one of your own older versions brings back its details. It doesn't
/// stop you being you.
#[test]
fn restoring_your_own_entity_keeps_it_yours() {
    let save = |root: &Path, identity: Value| {
        save_entity_identity(root, "ines", &identity, None)
            .unwrap()
            .event
            .unwrap()["version_id"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let label = json!({"text":"runner","set_by":"journal","at":1});
    let you = json!({"id":"ines","name":"Ines B","type":"Person","is_principal":true});
    for (about, older, later) in [
        (
            "the version is from before the mark",
            json!({"id":"ines","name":"Ines","type":"Person","label":label}),
            vec![you.clone()],
        ),
        (
            "the version has another type",
            json!({"id":"ines","name":"Ines","type":"Project"}),
            vec![
                json!({"id":"ines","name":"Ines","type":"Person"}),
                you.clone(),
            ],
        ),
        (
            "an earlier type change dropped the mark",
            json!({"id":"ines","name":"Ines","type":"Person","is_principal":true}),
            vec![json!({"id":"ines","name":"Ines B","type":"Tool"})],
        ),
    ] {
        let journal = TempDir::new();
        let root = journal.path();
        let version = save(root, older);
        for identity in later {
            save(root, identity);
        }
        restore_journal_entity_version(root, "ines", &version, None).unwrap();
        let restored = read_entity_identity(root, "ines").unwrap().unwrap();
        assert_eq!(restored.value()["name"], "Ines", "{about}");
        assert_eq!(restored.value()["type"], "Person", "{about}");
        assert_eq!(restored.value()["is_principal"], true, "{about}");
        assert_eq!(restored.value().get("label"), None, "{about}");
        assert_eq!(
            read_journal_principal(root).unwrap().unwrap()["id"],
            "ines",
            "{about}"
        );
    }
}

/// Undoing a rename copies back a name and its aliases. It can't mark anyone.
#[test]
fn undoing_a_rename_ignores_who_was_marked_then() {
    let journal = TempDir::new();
    let root = journal.path();
    let before = json!({"id":"ines","name":"Ines","type":"Person","is_principal":true});
    save_entity_identity(root, "ines", &before, None).unwrap();
    let after = json!({"id":"ines","name":"Ines B","type":"Person"});
    let renamed = save_entity_identity(root, "ines", &after, None)
        .unwrap()
        .event
        .unwrap();
    let other = json!({"id":"bo","name":"Bo","type":"Person","is_principal":true});
    save_entity_identity(root, "bo", &other, None).unwrap();
    crate::restore_identity_snapshot(
        root,
        "ines",
        &before,
        &after,
        renamed["version_id"].as_str().unwrap(),
        json!({}),
    )
    .unwrap();
    let ines = read_entity_identity(root, "ines").unwrap().unwrap();
    assert_eq!(ines.value()["name"], "Ines");
    assert_eq!(ines.value().get("is_principal"), None);
    assert_eq!(read_journal_principal(root).unwrap().unwrap()["id"], "bo");
}

#[test]
fn restore_replays_snapshot_and_appends_one_restore_event() {
    let temporary = TempDir::new();
    let snapshot = json!({"id": "alice", "name": "Before", "tags": ["one"]});
    let first = save_entity_identity(temporary.path(), "alice", &snapshot, None)
        .unwrap()
        .event
        .unwrap();
    save_entity_identity(
        temporary.path(),
        "alice",
        &json!({"id": "alice", "name": "After", "new": true}),
        None,
    )
    .unwrap();
    let before_count = read_visible_history(temporary.path(), "alice")
        .unwrap()
        .len();

    let restored = restore_journal_entity_version(
        temporary.path(),
        "alice",
        first["version_id"].as_str().unwrap(),
        Some(json!({"source": "test"})),
    )
    .unwrap();
    assert_eq!(restored["kind"], "restore");
    assert_eq!(
        restored["operation"]["restored_version_id"],
        first["version_id"]
    );
    assert_eq!(
        read_entity_identity(temporary.path(), "alice")
            .unwrap()
            .unwrap()
            .value(),
        &snapshot
    );
    assert_eq!(
        read_visible_history(temporary.path(), "alice")
            .unwrap()
            .len(),
        before_count + 1
    );
}

#[test]
fn principal_reads_are_empty_or_return_the_principal() {
    let temporary = TempDir::new();
    assert_eq!(read_journal_principal(temporary.path()).unwrap(), None);
    assert!(!has_journal_principal(temporary.path()).unwrap());
    save_entity_identity(
        temporary.path(),
        "owner",
        &json!({"id": "owner", "type": "Person", "is_principal": true}),
        None,
    )
    .unwrap();
    assert_eq!(
        read_journal_principal(temporary.path()).unwrap().unwrap()["id"],
        "owner"
    );
    assert!(has_journal_principal(temporary.path()).unwrap());
}

/// Writes an identity file as it might sit at rest, bypassing the writer.
fn write_identity_file(root: &Path, directory: &str, identity: Value) {
    let path = root.join("entities").join(directory).join("entity.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, identity.to_string()).unwrap();
}

#[test]
fn a_principal_flag_on_anything_but_a_person_names_no_one() {
    for stray in [
        json!({"id": "office", "name": "Office", "type": "Tool", "is_principal": true}),
        json!({"id": "office", "name": "Office", "is_principal": true}),
        json!({"id": "office", "name": "Office", "type": "Person", "is_principal": "yes"}),
        json!({"id": "office", "name": "Office", "type": "Person", "is_principal": 1}),
    ] {
        let temporary = TempDir::new();
        write_identity_file(temporary.path(), "office", stray.clone());
        assert_eq!(
            read_journal_principal(temporary.path()).unwrap(),
            None,
            "{stray}"
        );
        assert!(!has_journal_principal(temporary.path()).unwrap(), "{stray}");
        let snapshot = read_entity_identity(temporary.path(), "office")
            .unwrap()
            .unwrap();
        assert!(snapshot.value().get("is_principal").is_none(), "{stray}");
        assert!(snapshot.had_stray_principal_flag(), "{stray}");
        // Nothing at rest is rewritten by a read.
        assert_eq!(
            serde_json::from_slice::<Value>(
                &fs::read(temporary.path().join("entities/office/entity.json")).unwrap()
            )
            .unwrap(),
            stray
        );
    }
}

#[test]
fn a_stray_principal_flag_does_not_block_a_person_from_becoming_principal() {
    let temporary = TempDir::new();
    write_identity_file(
        temporary.path(),
        "office",
        json!({"id": "office", "name": "Robin", "type": "Project", "is_principal": true}),
    );
    assert!(!has_journal_principal(temporary.path()).unwrap());
    create_journal_entity(
        temporary.path(),
        "robin",
        "Robin",
        "Person",
        None,
        None,
        &["Robin".to_owned()],
        false,
        None,
    )
    .unwrap();
    let principal = read_journal_principal(temporary.path()).unwrap().unwrap();
    assert_eq!(principal["id"], "robin");
    assert_eq!(principal["type"], "Person");
}

#[test]
fn two_marked_people_resolve_no_principal_and_still_block_a_third() {
    let temporary = TempDir::new();
    for id in ["ada", "bea"] {
        write_identity_file(
            temporary.path(),
            id,
            json!({"id": id, "name": id, "type": "Person", "is_principal": true}),
        );
    }
    assert_eq!(read_journal_principal(temporary.path()).unwrap(), None);
    assert!(has_journal_principal(temporary.path()).unwrap());
}

#[test]
fn a_blocked_principal_resolves_no_principal_and_blocks_another() {
    let temporary = TempDir::new();
    write_identity_file(
        temporary.path(),
        "ada",
        json!({"id": "ada", "name": "Ada", "type": "Person", "is_principal": true, "blocked": true}),
    );
    assert_eq!(read_journal_principal(temporary.path()).unwrap(), None);
    assert!(has_journal_principal(temporary.path()).unwrap());
    // Beside an unblocked one, the blocked principal is passed over, as
    // speaker admission does.
    write_identity_file(
        temporary.path(),
        "bea",
        json!({"id": "bea", "name": "Bea", "type": "Person", "is_principal": true}),
    );
    assert_eq!(
        read_journal_principal(temporary.path()).unwrap().unwrap()["id"],
        "bea"
    );
}

#[test]
fn a_type_change_drops_the_principal_flag_in_either_direction() {
    let temporary = TempDir::new();
    save_entity_identity(
        temporary.path(),
        "ada",
        &json!({"id": "ada", "name": "Ada", "type": "Person", "is_principal": true}),
        None,
    )
    .unwrap();
    save_entity_identity(
        temporary.path(),
        "ada",
        &json!({"id": "ada", "name": "Ada", "type": "Project", "is_principal": true}),
        None,
    )
    .unwrap();
    let on_disk = |root: &Path| {
        serde_json::from_slice::<Value>(&fs::read(root.join("entities/ada/entity.json")).unwrap())
            .unwrap()
    };
    assert!(on_disk(temporary.path()).get("is_principal").is_none());
    assert!(!has_journal_principal(temporary.path()).unwrap());

    write_identity_file(
        temporary.path(),
        "ada",
        json!({"id": "ada", "name": "Ada", "type": "Project", "is_principal": true}),
    );
    save_entity_identity(
        temporary.path(),
        "ada",
        &json!({"id": "ada", "name": "Ada", "type": "Person", "is_principal": true}),
        None,
    )
    .unwrap();
    assert!(on_disk(temporary.path()).get("is_principal").is_none());
    assert_eq!(read_journal_principal(temporary.path()).unwrap(), None);
}

#[test]
fn guarded_create_refuses_existing_resolved_id_without_changing_identity_bytes() {
    let temporary = TempDir::new();
    save_entity_identity(
        temporary.path(),
        "target",
        &json!({
            "id": "target",
            "name": "Before",
            "aka": ["Alias"],
            "emails": ["before@example.com"],
            "is_principal": true,
            "blocked": true,
        }),
        None,
    )
    .unwrap();
    let identity_path = temporary.path().join("entities/target/entity.json");
    let before = fs::read(&identity_path).unwrap();

    assert!(matches!(
        create_journal_entity(
            temporary.path(),
            "target",
            "After",
            "Person",
            None,
            None,
            &[],
            false,
            None,
        ),
        Err(EntityLifecycleError::EntityAlreadyExists { .. })
    ));
    assert_eq!(fs::read(identity_path).unwrap(), before);
}

#[test]
fn entity_paths_resolve_divergent_directory_and_never_create_unresolved_memory() {
    let temporary = TempDir::new();
    let directory = temporary.path().join("entities/durable-directory");
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("entity.json"), b"{\"id\":\"effective-id\"}").unwrap();

    assert_eq!(
        entity_path(temporary.path(), "effective-id").unwrap(),
        directory.join("entity.json")
    );
    assert_eq!(
        entity_memory_path(temporary.path(), "effective-id", true).unwrap(),
        directory
    );
    assert!(matches!(
        entity_memory_path(temporary.path(), "missing", true),
        Err(EntityLifecycleError::EntityNotFound { .. })
    ));
    assert!(!temporary.path().join("entities/missing").exists());
}

#[test]
fn type_validation_rejects_trailing_newline_unlike_python_regex_dollar() {
    assert!(is_valid_entity_type("Vehicle"));
    assert!(is_valid_entity_type("123"));
    assert!(!is_valid_entity_type("AI"));
    assert!(!is_valid_entity_type("Person\n"));
}

fn zone_midnight_ms(year: i16, month: i8, day: i8, zone: &TimeZone) -> i64 {
    solstone_core_time::from_local(zone, jiff::civil::date(year, month, day).at(0, 0, 0, 0))
        .earliest()
        .unwrap()
        .timestamp()
        .as_millisecond()
}

fn zone(name: &str) -> TimeZone {
    solstone_core_time::zone(name).unwrap()
}

#[test]
fn last_active_ts_converts_last_seen_at_zone_midnight_not_utc() {
    let zone = zone("America/New_York");
    assert_eq!(
        entity_last_active_ts(&json!({"last_seen": "20260115"}), &zone),
        Some(zone_midnight_ms(2026, 1, 15, &zone))
    );
}

#[test]
fn journal_day_start_skips_to_the_first_hour_a_midnight_gap_leaves() {
    // Havana springs forward at midnight: 2026-03-08 starts at 01:00 CDT.
    assert_eq!(
        crate::journal_day_start_ms("20260308", &zone("America/Havana")),
        Some(1_772_946_000_000)
    );
}

#[test]
fn last_active_ts_reads_rfc3339_and_millisecond_timestamps_alike() {
    let written_as_text = json!({"attached_at": "2026-09-27T18:30:00.000000Z"});
    let written_as_millis = json!({"attached_at": 1_790_533_800_000i64});
    assert_eq!(
        entity_last_active_ts(&written_as_text, &TimeZone::UTC),
        Some(1_790_533_800_000)
    );
    assert_eq!(
        entity_last_active_ts(&written_as_millis, &TimeZone::UTC),
        Some(1_790_533_800_000)
    );
}

#[test]
fn last_active_ts_is_the_latest_recorded_activity() {
    let entity = json!({
        "last_seen": "20260115",
        "attached_at": "2026-02-01T12:00:00Z",
        "updated_at": "2026-09-27T18:30:00Z",
    });
    assert_eq!(
        entity_last_active_ts(&entity, &TimeZone::UTC),
        Some(1_790_533_800_000)
    );
    let created_only = json!({"created_at": 1_790_533_800_000i64});
    assert_eq!(
        entity_last_active_ts(&created_only, &TimeZone::UTC),
        Some(1_790_533_800_000)
    );
}

#[test]
fn last_active_is_unknown_rather_than_invented_without_activity() {
    let entity = json!({
        "name": "New Person",
        "last_seen": "not-a-day",
        "updated_at": "",
        "attached_at": 0,
    });
    assert_eq!(entity_last_active_ts(&entity, &TimeZone::UTC), None);
    assert_eq!(entity_last_active_day(&entity, &TimeZone::UTC), None);
}

#[test]
fn last_active_day_for_ts_matches_independently_computed_zone_day() {
    let ts = 1_790_533_800_000;
    let zone = zone("Asia/Tokyo");
    let expected = Timestamp::from_millisecond(ts)
        .unwrap()
        .to_zoned_datetime(zone.clone())
        .strftime("%Y%m%d")
        .to_string();
    assert_eq!(last_active_day_for_ts(ts, &zone), Some(expected));
}

#[test]
fn last_active_day_keeps_a_latest_last_seen_day() {
    let zone = zone("America/New_York");
    assert_eq!(
        entity_last_active_day(
            &json!({
                "last_seen": "20260115",
                "attached_at": zone_midnight_ms(2026, 1, 10, &zone),
            }),
            &zone
        ),
        Some("20260115".to_owned())
    );
}

#[test]
fn identity_name_matching_checks_entity_name_and_aliases_case_insensitively() {
    assert!(entity_matches_identity_name(
        "Unrelated",
        Some(&["Owner Name".to_owned()]),
        &["owner name".to_owned()],
    ));
    assert!(entity_matches_identity_name(
        "OWNER",
        None,
        &["owner".to_owned()]
    ));
    assert!(!entity_matches_identity_name(
        "Owner",
        None,
        &["different".to_owned()],
    ));
}

#[test]
fn removing_entity_ambiguity_references_rewrites_only_target_rows() {
    let temporary = TempDir::new();
    record_observation(temporary.path(), "target", vec!["target", "survivor"]);
    resolve_observation(
        temporary.path(),
        "target",
        "target",
        &["target", "survivor"],
    );
    record_observation(temporary.path(), "other", vec!["survivor"]);
    resolve_observation(temporary.path(), "other", "survivor", &["survivor"]);
    let before_other = ambiguity_line(temporary.path(), 1);

    let report = remove_entity_ambiguity_references(temporary.path(), "target").unwrap();
    assert_eq!(report.rewritten_ambiguity_ids.len(), 1);
    assert!(report.removed_ambiguity_ids.is_empty());
    let rows = crate::read_ambiguities(
        temporary.path(),
        solstone_core_journal_io::MalformedPolicy::Raise,
    )
    .unwrap();
    assert_eq!(rows[0]["status"], "open");
    assert!(rows[0].get("resolved_entity_id").is_none());
    assert_eq!(rows[0]["ranked_candidates"][0]["id"], "survivor");
    assert_eq!(ambiguity_line(temporary.path(), 1), before_other);
}

#[test]
fn removing_entity_ambiguity_references_retains_rows_when_last_candidate_removed() {
    let temporary = TempDir::new();
    record_observation(temporary.path(), "only-target", vec!["target"]);
    let report = remove_entity_ambiguity_references(temporary.path(), "target").unwrap();
    assert_eq!(report.rewritten_ambiguity_ids, Vec::<String>::new());
    assert_eq!(report.removed_ambiguity_ids, Vec::<String>::new());
    let rows = crate::read_ambiguities(
        temporary.path(),
        solstone_core_journal_io::MalformedPolicy::Raise,
    )
    .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["ranked_candidates"][0]["id"], "target");
}

#[test]
fn a_deleted_entity_reports_an_enqueue_failure_after_removing_its_directory() {
    let root = TempDir::new();
    save_entity_identity(
        root.path(),
        "alice",
        &json!({"id":"alice","name":"Alice"}),
        None,
    )
    .unwrap();
    fs::remove_dir_all(root.path().join("indexer/todo")).unwrap();
    fs::write(root.path().join("indexer/todo"), "blocked directory").unwrap();
    let error = delete_entity_directory(root.path(), "alice").unwrap_err();
    assert!(
        error
            .to_string()
            .contains("search update could not be queued")
    );
    assert!(!root.path().join("entities/alice").exists());
}

#[test]
fn delete_entity_directory_removes_directory_retires_stale_cache_and_enqueues_search() {
    let temporary = TempDir::new();
    save_entity_identity(
        temporary.path(),
        "effective",
        &json!({"id": "effective", "name": "Entity"}),
        None,
    )
    .unwrap();
    assert!(
        read_identity_map(temporary.path())
            .unwrap()
            .resolved
            .contains_key("effective")
    );
    let cache = temporary.path().join("entities/.identity-map-cache.json");
    fs::write(
        &cache,
        br#"{"schema_version":1,"resolved":{"effective":"effective"}}"#,
    )
    .unwrap();
    let _ = fs::remove_dir_all(solstone_core_indexer_todo::root(temporary.path()));

    delete_entity_directory(temporary.path(), "effective").unwrap();
    assert!(!temporary.path().join("entities/effective").exists());
    assert!(!cache.exists());
    assert!(
        solstone_core_indexer_todo::inspect(temporary.path())
            .unwrap()
            .keys
            .iter()
            .any(|k| k == "@entity-search")
    );
    assert!(
        !read_identity_map(temporary.path())
            .unwrap()
            .resolved
            .contains_key("effective")
    );

    // Obstructed obsolete cache propagates after deletion while still notifying search.
    save_entity_identity(
        temporary.path(),
        "other",
        &json!({"id": "other", "name": "Other"}),
        None,
    )
    .unwrap();
    let _ = fs::remove_dir_all(solstone_core_indexer_todo::root(temporary.path()));
    fs::create_dir_all(&cache).unwrap();
    let error = delete_entity_directory(temporary.path(), "other").unwrap_err();
    assert!(matches!(
        error,
        EntityLifecycleError::Write(crate::EntityWriteError::CacheRemovalAfterCommit(_))
    ));
    assert!(!temporary.path().join("entities/other").exists());
    assert!(
        solstone_core_indexer_todo::inspect(temporary.path())
            .unwrap()
            .keys
            .iter()
            .any(|k| k == "@entity-search")
    );
}

#[test]
fn lifecycle_fixture_declares_a_target_identity() {
    let fixture: Value = serde_json::from_str(LIFECYCLE_FIXTURE).unwrap();
    assert_eq!(fixture["target_entity_id"], "target");
}

fn rewrite_event_kind(root: &Path, entity: &str, version: &Value, kind: &str) {
    rewrite_event(root, entity, version, |event| event["kind"] = json!(kind));
}

fn rewrite_event_identity(root: &Path, entity: &str, version: &Value, id: &str) {
    rewrite_event(root, entity, version, |event| {
        event["identity_after"]["id"] = json!(id)
    });
}

fn rewrite_event(root: &Path, entity: &str, version: &Value, change: impl FnOnce(&mut Value)) {
    let path = fs::read_dir(root.join("entities").join(entity).join("history/events"))
        .unwrap()
        .map(Result::unwrap)
        .map(|entry| entry.path())
        .find(|path| {
            fs::read_to_string(path)
                .unwrap()
                .contains(version.as_str().unwrap())
        })
        .unwrap();
    let mut event: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    change(&mut event);
    fs::write(path, serde_json::to_vec(&event).unwrap()).unwrap();
}

fn record_observation(root: &Path, query: &str, candidates: Vec<&str>) {
    record_ambiguity_observation(
        root,
        &AmbiguityObservation {
            scope: json!({"kind": "journal"}),
            query: query.to_owned(),
            normalized_query: query.to_owned(),
            observed_tier: 5,
            ranked_candidates: candidates
                .into_iter()
                .map(|id| json!({"id": id, "name": id, "tier": 5, "score": 1.0}))
                .collect(),
            origin: json!({"lane": "segment", "day": "20260805", "segment_id": query}),
        },
    )
    .unwrap();
}

fn resolve_observation(root: &Path, query: &str, entity_id: &str, candidates: &[&str]) {
    record_ambiguity_choice(
        root,
        &AmbiguityChoiceRequest {
            scope: json!({"kind": "journal"}),
            query: query.to_owned(),
            entity_id: entity_id.to_owned(),
            origin: None,
        },
        &candidates
            .iter()
            .map(|id| AmbiguityChoiceEntity {
                id: (*id).to_owned(),
                blocked: false,
            })
            .collect::<Vec<_>>(),
    )
    .unwrap();
}

fn ambiguity_line(root: &Path, index: usize) -> String {
    fs::read_to_string(root.join("entities/ambiguities.jsonl"))
        .unwrap()
        .lines()
        .nth(index)
        .unwrap()
        .to_owned()
}

fn write_identity_config(root: &Path, identity: Value) {
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        serde_json::to_vec(&json!({"identity": identity})).unwrap(),
    )
    .unwrap();
}

fn created_is_principal(root: &Path, id: &str, name: &str, skip_principal: bool) -> bool {
    create_journal_entity(
        root,
        id,
        name,
        "Person",
        None,
        None,
        &[],
        skip_principal,
        None,
    )
    .unwrap();
    read_entity_identity(root, id)
        .unwrap()
        .unwrap()
        .value()
        .get("is_principal")
        == Some(&Value::Bool(true))
}

#[test]
fn a_new_entity_named_as_the_configured_owner_becomes_the_principal() {
    let journal = TempDir::new();
    write_identity_config(
        journal.path(),
        json!({"name": "Jordan Rivera", "preferred": "Jo", "aliases": ["J. Rivera"]}),
    );
    assert!(!created_is_principal(
        journal.path(),
        "sam",
        "Sam Lee",
        false
    ));
    assert!(created_is_principal(
        journal.path(),
        "jordan",
        "Jordan Rivera",
        false
    ));
    // One principal only: a later match does not become a second one.
    assert!(!created_is_principal(journal.path(), "jo", "Jo", false));

    let skipped = TempDir::new();
    write_identity_config(skipped.path(), json!({"name": "Jordan Rivera"}));
    assert!(!created_is_principal(
        skipped.path(),
        "jordan",
        "Jordan Rivera",
        true
    ));

    let unconfigured = TempDir::new();
    assert!(!created_is_principal(
        unconfigured.path(),
        "jordan",
        "Jordan Rivera",
        false
    ));
}

#[test]
fn creating_a_non_person_with_an_owner_name_does_not_take_the_principal() {
    for entity_type in ["Company", "Project", "Tool"] {
        let journal = TempDir::new();
        write_identity_config(
            journal.path(),
            json!({"name": "Jordan Rivera", "preferred": "Jo"}),
        );
        create_journal_entity(
            journal.path(),
            "named_non_person",
            "Jordan Rivera",
            entity_type,
            None,
            None,
            &[],
            false,
            None,
        )
        .unwrap();
        assert_ne!(
            principal_flag(journal.path(), "named_non_person"),
            Some(Value::Bool(true))
        );
        assert!(!has_journal_principal(journal.path()).unwrap());
        assert!(created_is_principal(journal.path(), "jo", "Jo", false));
    }
}

#[test]
fn configured_owner_names_come_preferred_then_full_then_aliases() {
    let journal = TempDir::new();
    write_identity_config(
        journal.path(),
        json!({"name": " Jordan Rivera ", "preferred": "Jo", "aliases": ["Jo", "", "J. Rivera"]}),
    );
    assert_eq!(
        crate::journal_identity_names(journal.path()),
        vec![
            "Jo".to_owned(),
            "Jordan Rivera".to_owned(),
            "J. Rivera".to_owned()
        ]
    );
}

fn seed_person(root: &Path, id: &str, name: &str, extra: Value) {
    let mut identity = json!({"id": id, "name": name, "type": "Person"});
    if let (Some(object), Some(extra)) = (identity.as_object_mut(), extra.as_object()) {
        object.extend(extra.clone());
    }
    save_entity_identity(root, id, &identity, None).unwrap();
}

fn principal_flag(root: &Path, id: &str) -> Option<Value> {
    read_entity_identity(root, id)
        .unwrap()
        .unwrap()
        .value()
        .get("is_principal")
        .cloned()
}

#[test]
fn adoption_marks_the_one_existing_person_named_as_the_owner() {
    let journal = TempDir::new();
    write_identity_config(
        journal.path(),
        json!({"name": "Jordan Rivera", "preferred": "Jo"}),
    );
    seed_person(journal.path(), "jordan", "Jordan Rivera", json!({}));
    seed_person(journal.path(), "sam", "Sam Lee", json!({}));
    seed_person(
        journal.path(),
        "jo_project",
        "Jo",
        json!({"type": "Project"}),
    );
    seed_person(journal.path(), "jo_blocked", "Jo", json!({"blocked": true}));

    assert_eq!(
        crate::adopt_configured_principal(journal.path()).unwrap(),
        Some("jordan".to_owned())
    );
    assert_eq!(
        principal_flag(journal.path(), "jordan"),
        Some(Value::Bool(true))
    );
    assert_eq!(principal_flag(journal.path(), "sam"), None);
    // With a principal in place, adoption is a no-op.
    assert_eq!(
        crate::adopt_configured_principal(journal.path()).unwrap(),
        None
    );
}

#[test]
fn adoption_changes_nothing_when_the_owner_match_is_ambiguous_or_unconfigured() {
    let ambiguous = TempDir::new();
    write_identity_config(
        ambiguous.path(),
        json!({"name": "Jordan Rivera", "preferred": "Jo"}),
    );
    seed_person(ambiguous.path(), "jordan", "Jordan Rivera", json!({}));
    seed_person(ambiguous.path(), "jo", "Jo", json!({}));
    assert_eq!(
        crate::adopt_configured_principal(ambiguous.path()).unwrap(),
        None
    );
    assert_eq!(principal_flag(ambiguous.path(), "jordan"), None);
    assert_eq!(principal_flag(ambiguous.path(), "jo"), None);

    let unconfigured = TempDir::new();
    seed_person(unconfigured.path(), "jordan", "Jordan Rivera", json!({}));
    assert_eq!(
        crate::adopt_configured_principal(unconfigured.path()).unwrap(),
        None
    );
    assert_eq!(principal_flag(unconfigured.path(), "jordan"), None);
}

#[test]
fn empty_initial_profile_waits_for_the_owner_before_creating_a_principal() {
    let journal = TempDir::new();
    write_identity_config(journal.path(), json!({"name":"","preferred":""}));
    assert_eq!(
        crate::ensure_configured_principal(journal.path()).unwrap(),
        None
    );
    assert!(read_journal_principal(journal.path()).unwrap().is_none());

    // The profile autosaves one field at a time. The full name is sufficient;
    // a later preferred-name save must preserve the established Person.
    write_identity_config(
        journal.path(),
        json!({"name":"Juliet Capulet","preferred":""}),
    );
    let id = crate::ensure_configured_principal(journal.path())
        .unwrap()
        .unwrap();
    let principal = read_journal_principal(journal.path()).unwrap().unwrap();
    assert_eq!(principal["id"], id);
    assert_eq!(principal["name"], "Juliet Capulet");
    write_identity_config(
        journal.path(),
        json!({"name":"Juliet Capulet","preferred":"Juliet"}),
    );
    assert_eq!(
        crate::ensure_configured_principal(journal.path()).unwrap(),
        None
    );
    assert_eq!(
        read_journal_principal(journal.path()).unwrap(),
        Some(principal)
    );
}

#[test]
fn profile_save_creates_one_principal_and_preserves_it_after_a_name_change() {
    let journal = TempDir::new();
    write_identity_config(
        journal.path(),
        json!({"name":"Jordan Rivera","preferred":"Jo"}),
    );
    let id = crate::ensure_configured_principal(journal.path())
        .unwrap()
        .unwrap();
    let principal = read_journal_principal(journal.path()).unwrap().unwrap();
    assert_eq!(principal["id"], id);
    assert_eq!(principal["name"], "Jo");
    assert_eq!(principal["aka"], json!(["Jordan Rivera"]));
    write_identity_config(journal.path(), json!({"name":"Jordan Smith"}));
    assert_eq!(
        crate::ensure_configured_principal(journal.path()).unwrap(),
        None
    );
    assert_eq!(
        read_journal_principal(journal.path()).unwrap(),
        Some(principal)
    );
    assert_eq!(
        crate::load_all_journal_entities(journal.path())
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn profile_save_adopts_an_existing_match_but_never_bypasses_ambiguity_or_a_hidden_person() {
    for (count, blocked, adopted) in [(1, false, true), (2, false, false), (1, true, false)] {
        let journal = TempDir::new();
        write_identity_config(journal.path(), json!({"name":"Jordan Rivera"}));
        for index in 0..count {
            seed_person(
                journal.path(),
                &format!("jordan_{index}"),
                "Jordan Rivera",
                json!({"blocked":blocked}),
            );
        }
        let result = crate::ensure_configured_principal(journal.path()).unwrap();
        assert_eq!(result.is_some(), adopted);
        assert_eq!(
            read_journal_principal(journal.path()).unwrap().is_some(),
            adopted
        );
        assert_eq!(
            crate::load_all_journal_entities(journal.path())
                .unwrap()
                .len(),
            count
        );
    }
}

#[test]
fn sync_configured_principal_updates_existing_principal_preserving_id_and_custom_aliases() {
    let journal = TempDir::new();
    write_identity_config(
        journal.path(),
        json!({
            "name": "Jordan Rivera",
            "preferred": "jrivera",
            "email_addresses": ["old@example.org"]
        }),
    );
    let id = crate::ensure_configured_principal(journal.path())
        .unwrap()
        .unwrap();

    // Simulate a custom alias added directly on the entity outside config.
    let mut existing = read_journal_principal(journal.path()).unwrap().unwrap();
    existing["aka"] = json!(["Jordan Rivera", "CustomNickname"]);
    save_entity_identity(journal.path(), &id, &existing, None).unwrap();

    let (prev_names, prev_emails) =
        crate::journal_identity_names_and_emails(journal.path()).unwrap();
    write_identity_config(
        journal.path(),
        json!({
            "name": "Jordan Smith",
            "preferred": "Jordan",
            "aliases": ["Jordy"],
            "email_addresses": ["jordan@example.org"]
        }),
    );

    let synced =
        crate::sync_configured_principal(journal.path(), &prev_names, &prev_emails).unwrap();
    assert_eq!(synced.as_deref(), Some(id.as_str()));

    let updated = read_journal_principal(journal.path()).unwrap().unwrap();
    assert_eq!(updated["id"], id);
    assert_eq!(updated["is_principal"], true);
    assert_eq!(updated["name"], "Jordan");
    assert_eq!(
        updated["aka"],
        json!(["CustomNickname", "Jordan Smith", "Jordy"])
    );
    assert_eq!(updated["emails"], json!(["jordan@example.org"]));
    assert_eq!(
        crate::load_all_journal_entities(journal.path())
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn sync_configured_principal_handles_placeholders_cleared_names_hidden_and_multi_principals() {
    // Placeholder owner names are never treated as configured or written to the principal.
    for placeholder in ["Owner", "User", "Admin", "Speaker 1"] {
        let journal = TempDir::new();
        write_identity_config(journal.path(), json!({"name": placeholder}));
        assert!(!crate::owner_name_configured(journal.path()).unwrap());
        assert_eq!(
            crate::ensure_configured_principal(journal.path()).unwrap(),
            None
        );
        assert_eq!(
            crate::sync_configured_principal(journal.path(), &[], &[]).unwrap(),
            None
        );
    }

    // Clearing both names leaves an existing principal intact.
    let cleared = TempDir::new();
    write_identity_config(cleared.path(), json!({"name": "Ada Lovelace"}));
    let id = crate::ensure_configured_principal(cleared.path())
        .unwrap()
        .unwrap();
    let before = read_journal_principal(cleared.path()).unwrap().unwrap();
    write_identity_config(cleared.path(), json!({"name": "", "preferred": ""}));
    assert_eq!(
        crate::sync_configured_principal(cleared.path(), &["Ada Lovelace".to_owned()], &[])
            .unwrap(),
        None
    );
    assert_eq!(
        read_journal_principal(cleared.path()).unwrap(),
        Some(before)
    );

    // Hidden principal is left untouched without erroring.
    let hidden = TempDir::new();
    seed_person(
        hidden.path(),
        "ada_hidden",
        "Ada",
        json!({"is_principal": true, "blocked": true}),
    );
    write_identity_config(hidden.path(), json!({"name": "Ada Lovelace"}));
    assert_eq!(
        crate::sync_configured_principal(hidden.path(), &["Ada".to_owned()], &[]).unwrap(),
        None
    );
    assert_eq!(
        read_entity_identity(hidden.path(), "ada_hidden")
            .unwrap()
            .unwrap()
            .value()["name"],
        "Ada"
    );

    // Multiple principals remain untouched.
    let multi = TempDir::new();
    seed_person(
        multi.path(),
        "first_p",
        "Ada",
        json!({"is_principal": true}),
    );
    seed_person(
        multi.path(),
        "second_p",
        "Grace",
        json!({"is_principal": true}),
    );
    write_identity_config(multi.path(), json!({"name": "Ada Lovelace"}));
    assert_eq!(
        crate::sync_configured_principal(multi.path(), &["Ada".to_owned()], &[]).unwrap(),
        None
    );
    assert_eq!(id, "ada_lovelace");
}
