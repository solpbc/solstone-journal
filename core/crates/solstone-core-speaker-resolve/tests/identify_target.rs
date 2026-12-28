// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::json;
use solstone_core_speaker_resolve::identify_target::{
    IdentifyTargetOutcome, IdentifyTargetRequest, resolve_identify_target,
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "solstone-identify-target-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn entity(root: &Path, id: &str, name: &str, entity_type: &str) {
    let path = root.join("entities").join(id);
    fs::create_dir_all(&path).unwrap();
    fs::write(
        path.join("entity.json"),
        json!({"id": id, "name": name, "type": entity_type}).to_string(),
    )
    .unwrap();
}

fn request(root: &Path) -> IdentifyTargetRequest {
    IdentifyTargetRequest {
        journal_root: root.to_path_buf(),
        cluster_id: 42,
        name: None,
        entity_id: None,
        resolve_only: false,
        create_new: false,
        entity_type: "Person".to_owned(),
        reviewed_near_match_entity_ids: Vec::new(),
    }
}

#[test]
fn ac3_entity_id_refuses_non_person_and_resolves_person_without_writing() {
    let temporary = Temp::new();
    entity(temporary.path(), "tool", "Audio Tool", "Tool");
    entity(temporary.path(), "person", "Ava Person", "Person");
    let tool_voiceprints = temporary.path().join("entities/tool/voiceprints.npz");
    assert!(!tool_voiceprints.exists());

    let mut tool_request = request(temporary.path());
    tool_request.entity_id = Some("tool".to_owned());
    assert!(matches!(
        resolve_identify_target(&tool_request).unwrap(),
        IdentifyTargetOutcome::NonPersonEntity { entity_id, entity_type }
            if entity_id == "tool" && entity_type.as_deref() == Some("Tool")
    ));
    assert!(!tool_voiceprints.exists());

    let mut person_request = request(temporary.path());
    person_request.entity_id = Some("person".to_owned());
    assert!(matches!(
        resolve_identify_target(&person_request).unwrap(),
        IdentifyTargetOutcome::Ready(target)
            if target.entity_id == "person" && !target.will_create
    ));
}

#[test]
fn ac3_entity_id_not_found_is_distinct_from_person_refusal() {
    let temporary = Temp::new();
    let mut target_request = request(temporary.path());
    target_request.entity_id = Some("missing".to_owned());
    assert!(matches!(
        resolve_identify_target(&target_request).unwrap(),
        IdentifyTargetOutcome::EntityNotFound { entity_id } if entity_id == "missing"
    ));
}

#[test]
fn ac3_create_new_refuses_non_person_type_before_entity_creation() {
    let temporary = Temp::new();
    let mut tool_request = request(temporary.path());
    tool_request.name = Some("New Tool".to_owned());
    tool_request.create_new = true;
    tool_request.entity_type = "Tool".to_owned();
    assert!(matches!(
        resolve_identify_target(&tool_request).unwrap(),
        IdentifyTargetOutcome::NonPersonCreateType { entity_type } if entity_type == "Tool"
    ));
    assert!(!temporary.path().join("entities/new_tool").exists());

    let mut person_request = tool_request;
    person_request.entity_type = "Person".to_owned();
    assert!(matches!(
        resolve_identify_target(&person_request).unwrap(),
        IdentifyTargetOutcome::Ready(target)
            if target.entity_id == "new_tool" && target.will_create
    ));
}

#[test]
fn create_new_refuses_written_id_slug_collision_in_another_directory() {
    let temporary = Temp::new();
    let path = temporary.path().join("entities/unrelated_directory");
    fs::create_dir_all(&path).unwrap();
    fs::write(
        path.join("entity.json"),
        json!({"id":"new_person","name":"Someone Else","type":"Person"}).to_string(),
    )
    .unwrap();
    let mut target_request = request(temporary.path());
    target_request.name = Some("New Person".to_owned());
    target_request.create_new = true;

    assert!(matches!(
        resolve_identify_target(&target_request).unwrap(),
        IdentifyTargetOutcome::DestinationOccupied { entity_id } if entity_id == "new_person"
    ));
}

#[test]
fn create_new_refuses_literal_destination_directory_with_a_different_written_id() {
    let temporary = Temp::new();
    let path = temporary.path().join("entities/new_person");
    fs::create_dir_all(&path).unwrap();
    fs::write(
        path.join("entity.json"),
        json!({"id":"someone_else","name":"Someone Else","type":"Person"}).to_string(),
    )
    .unwrap();
    let mut target_request = request(temporary.path());
    target_request.name = Some("New Person".to_owned());
    target_request.create_new = true;

    assert!(matches!(
        resolve_identify_target(&target_request).unwrap(),
        IdentifyTargetOutcome::DestinationOccupied { entity_id } if entity_id == "new_person"
    ));
}

#[test]
fn create_new_refuses_empty_and_null_literal_identity_destinations() {
    for contents in [b"".as_slice(), b"null".as_slice()] {
        let temporary = Temp::new();
        let path = temporary.path().join("entities/new_person");
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("entity.json"), contents).unwrap();
        let mut target_request = request(temporary.path());
        target_request.name = Some("New Person".to_owned());
        target_request.create_new = true;

        assert!(matches!(
            resolve_identify_target(&target_request).unwrap(),
            IdentifyTargetOutcome::DestinationOccupied { entity_id } if entity_id == "new_person"
        ));
        assert_eq!(fs::read(path.join("entity.json")).unwrap(), contents);
    }
}

#[cfg(unix)]
#[test]
fn create_new_refuses_a_dangling_literal_identity_destination() {
    let temporary = Temp::new();
    let path = temporary.path().join("entities/new_person");
    fs::create_dir_all(&path).unwrap();
    let destination = path.join("entity.json");
    symlink(path.join("missing-target.json"), &destination).unwrap();
    let mut target_request = request(temporary.path());
    target_request.name = Some("New Person".to_owned());
    target_request.create_new = true;

    assert!(matches!(
        resolve_identify_target(&target_request).unwrap(),
        IdentifyTargetOutcome::DestinationOccupied { entity_id } if entity_id == "new_person"
    ));
    assert!(
        fs::symlink_metadata(destination)
            .unwrap()
            .file_type()
            .is_symlink()
    );
}

#[test]
fn create_new_returns_ready_when_destination_is_unoccupied() {
    let temporary = Temp::new();
    let mut target_request = request(temporary.path());
    target_request.name = Some("New Person".to_owned());
    target_request.create_new = true;

    assert!(matches!(
        resolve_identify_target(&target_request).unwrap(),
        IdentifyTargetOutcome::Ready(target) if target.will_create && target.entity_id == "new_person"
    ));
}

#[test]
fn ac3_name_resolution_excludes_non_person_and_resolves_person() {
    let temporary = Temp::new();
    entity(temporary.path(), "tool", "Only Tool", "Tool");
    entity(temporary.path(), "person", "Ava Person", "Person");
    let tool_voiceprints = temporary.path().join("entities/tool/voiceprints.npz");

    let mut tool_request = request(temporary.path());
    tool_request.name = Some("Only Tool".to_owned());
    assert!(matches!(
        resolve_identify_target(&tool_request).unwrap(),
        IdentifyTargetOutcome::NoMatch { candidates }
            if candidates.iter().map(|candidate| candidate.id.as_str()).collect::<Vec<_>>() == vec!["person"]
    ));
    assert!(!tool_voiceprints.exists());

    let mut person_request = request(temporary.path());
    person_request.name = Some("Ava Person".to_owned());
    assert!(matches!(
        resolve_identify_target(&person_request).unwrap(),
        IdentifyTargetOutcome::Ready(target)
            if target.entity_id == "person" && target.entity_name == "Ava Person"
    ));
}

#[test]
fn low_confidence_ambiguous_name_returns_visible_candidates() {
    let temporary = Temp::new();
    entity(temporary.path(), "alex-one", "Alex One", "Person");
    entity(temporary.path(), "alex-two", "Alex Two", "Person");
    let mut target_request = request(temporary.path());
    target_request.name = Some("Alex".to_owned());

    let IdentifyTargetOutcome::Ambiguous {
        ambiguity_id,
        candidates,
    } = resolve_identify_target(&target_request).unwrap()
    else {
        panic!("Alex should retain the two low-confidence Person candidates");
    };
    assert_eq!(ambiguity_id.as_deref(), Some(""));
    assert_eq!(
        candidates
            .iter()
            .map(|candidate| candidate.id.as_str())
            .collect::<Vec<_>>(),
        vec!["alex-one", "alex-two"]
    );
}

#[test]
fn high_confidence_ambiguous_name_has_no_durable_ambiguity_id() {
    let temporary = Temp::new();
    entity(temporary.path(), "sam-one", "Sam Person", "Person");
    entity(temporary.path(), "sam-two", "Sam Person", "Person");
    let mut target_request = request(temporary.path());
    target_request.name = Some("Sam Person".to_owned());

    let IdentifyTargetOutcome::Ambiguous {
        ambiguity_id,
        candidates,
    } = resolve_identify_target(&target_request).unwrap()
    else {
        panic!("Sam Person should retain the two high-confidence Person candidates");
    };
    assert_eq!(ambiguity_id, None);
    assert_eq!(
        candidates
            .iter()
            .map(|candidate| candidate.id.as_str())
            .collect::<Vec<_>>(),
        vec!["sam-one", "sam-two"]
    );
}

#[test]
fn create_new_names_the_entity_a_merged_name_joined() {
    let temporary = Temp::new();
    let survivor = temporary.path().join("entities/robert");
    fs::create_dir_all(&survivor).unwrap();
    fs::write(
        survivor.join("entity.json"),
        json!({"id":"robert","name":"Robert","type":"Person"}).to_string(),
    )
    .unwrap();
    fs::write(
        temporary.path().join("entities/retired.json"),
        json!({"ids":{"bob":{"state":"merged","dir":"bob","successor":"robert"}}}).to_string(),
    )
    .unwrap();
    let mut target_request = request(temporary.path());
    target_request.name = Some("Bob".to_owned());
    target_request.create_new = true;

    assert!(matches!(
        resolve_identify_target(&target_request).unwrap(),
        IdentifyTargetOutcome::EntityMerged { entity_id, successor }
            if entity_id == "bob" && successor == "robert"
    ));
    assert!(!temporary.path().join("entities/bob").exists());
}

#[test]
fn create_new_for_a_deleted_name_makes_a_new_entity_under_a_suffixed_id() {
    let temporary = Temp::new();
    fs::create_dir_all(temporary.path().join("entities")).unwrap();
    fs::write(
        temporary.path().join("entities/retired.json"),
        json!({"ids":{"bob":{"state":"deleted","dir":"bob"}}}).to_string(),
    )
    .unwrap();
    let mut target_request = request(temporary.path());
    target_request.name = Some("Bob".to_owned());
    target_request.create_new = true;

    let IdentifyTargetOutcome::Ready(target) = resolve_identify_target(&target_request).unwrap()
    else {
        panic!("a deleted name is the owner making a new entity");
    };
    assert_eq!(target.entity_id, "bob_2");
    assert_eq!(target.entity_name, "Bob");
    assert!(target.will_create);
}

#[test]
fn create_new_for_a_name_merged_into_a_deleted_entity_is_suffixed_too() {
    let temporary = Temp::new();
    fs::create_dir_all(temporary.path().join("entities")).unwrap();
    fs::write(
        temporary.path().join("entities/retired.json"),
        json!({"ids":{
            "bob":{"state":"merged","dir":"bob","successor":"robert"},
            "robert":{"state":"deleted","dir":"robert"}
        }})
        .to_string(),
    )
    .unwrap();
    let mut target_request = request(temporary.path());
    target_request.name = Some("Bob".to_owned());
    target_request.create_new = true;

    let IdentifyTargetOutcome::Ready(target) = resolve_identify_target(&target_request).unwrap()
    else {
        panic!("a merge that leads to a deleted entity names nothing");
    };
    assert_eq!(target.entity_id, "bob_2");
}

/// A voice named "Austin" is a person's, whatever the city of that name is
/// saved as, and naming it never lands on the city.
#[test]
fn a_voice_named_like_a_place_is_a_person_of_its_own() {
    // Saved as a place, then made one by the owner, then the id a merged
    // name leads to.
    for (id, merged, expected) in [
        ("austin__place", None, "austin"),
        ("austin", None, "austin__person"),
        ("atx", Some("austin"), "austin__person"),
    ] {
        let temporary = Temp::new();
        entity(temporary.path(), id, "Austin", "Place");
        if let Some(merged) = merged {
            fs::write(
                temporary.path().join("entities/retired.json"),
                json!({"ids":{merged:{"state":"merged","dir":merged,"successor":id}}}).to_string(),
            )
            .unwrap();
        }
        let mut named = request(temporary.path());
        named.name = Some("Austin".to_owned());
        assert!(
            matches!(
                resolve_identify_target(&named).unwrap(),
                IdentifyTargetOutcome::NoMatch { candidates } if candidates.is_empty()
            ),
            "{id}"
        );
        named.create_new = true;
        let IdentifyTargetOutcome::Ready(target) = resolve_identify_target(&named).unwrap() else {
            panic!("the friend can't be made beside {id}");
        };
        assert_eq!(
            (target.entity_id.as_str(), target.will_create),
            (expected, true)
        );

        // The owner made the one beside the place a company of another name, so
        // this voice still gets an entity of its own.
        if expected == "austin__person" {
            entity(temporary.path(), expected, "Rivera Foundry", "Company");
            let IdentifyTargetOutcome::Ready(next) = resolve_identify_target(&named).unwrap()
            else {
                panic!("no id is left beside {id}");
            };
            assert_eq!(next.entity_id, "austin__person_2");
        }

        // Once the friend is saved, the name is theirs without a question.
        entity(temporary.path(), expected, "Austin", "Person");
        named.create_new = false;
        assert!(
            matches!(
                resolve_identify_target(&named).unwrap(),
                IdentifyTargetOutcome::Ready(target) if target.entity_id == expected
            ),
            "{id}"
        );
        // The city's own id takes no voice either.
        named.name = None;
        named.entity_id = Some(id.to_owned());
        assert!(
            matches!(
                resolve_identify_target(&named).unwrap(),
                IdentifyTargetOutcome::NonPersonEntity { .. }
            ),
            "{id}"
        );
    }
}
