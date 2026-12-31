// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(clippy::disallowed_methods)]

use std::path::Path;

use serde_json::{Value, json};

use crate::{
    EncoderIdentity, EntityMergeOptions, LABEL_MAX_CHARS, LabelTooLong, apply_merged_label,
    commit_entity_merge, entity_label, is_journal_label_event, journal_label_text,
    read_entity_identity, read_visible_history, restore_journal_entity_version,
    save_entity_identity, set_owner_label, write_journal_label,
};

fn save(root: &Path, id: &str, mut identity: Value) -> Value {
    identity["id"] = json!(id);
    save_entity_identity(root, id, &identity, None).unwrap();
    read(root, id)
}

fn read(root: &Path, id: &str) -> Value {
    read_entity_identity(root, id)
        .unwrap()
        .unwrap()
        .value()
        .clone()
}

fn label(identity: &Value) -> Option<(String, bool)> {
    entity_label(identity).map(|label| (label.text, label.set_by_owner))
}

fn owner_sets(identity: &mut Value, text: &str) -> Result<(), LabelTooLong> {
    set_owner_label(identity.as_object_mut().unwrap(), text, 7)
}

#[test]
fn the_owner_sets_changes_and_clears_a_label() {
    let mut pepper = json!({"name":"Pepper","type":"Person"});
    owner_sets(&mut pepper, "").unwrap();
    assert_eq!(pepper.get("label"), None);
    owner_sets(&mut pepper, "  cat\n").unwrap();
    assert_eq!(
        pepper["label"],
        json!({"text":"cat","set_by":"owner","at":7})
    );
    owner_sets(&mut pepper, "old cat").unwrap();
    assert_eq!(label(&pepper), Some(("old cat".into(), true)));
    owner_sets(&mut pepper, " ").unwrap();
    assert_eq!(pepper.get("label"), None);
}

#[test]
fn an_untouched_label_stays_the_journals() {
    let journal = json!({"text":"cat","set_by":"journal","at":1});
    let mut pepper = json!({"name":"Pepper","label":journal});
    owner_sets(&mut pepper, "cat").unwrap();
    assert_eq!(pepper["label"], journal);
}

#[test]
fn a_label_is_limited_by_characters_not_words_or_bytes() {
    let mut entry = json!({"name":"Pepper"});
    let longest = "猫".repeat(LABEL_MAX_CHARS);
    owner_sets(&mut entry, &longest).unwrap();
    assert_eq!(label(&entry), Some((longest.clone(), true)));
    assert_eq!(
        owner_sets(&mut entry, &format!("{longest}猫")),
        Err(LabelTooLong)
    );
    assert_eq!(label(&entry), Some((longest, true)));
}

#[test]
fn the_journal_never_stores_a_label_that_says_nothing() {
    let entry = json!({"name":"Harbor Rowing Club","aka":["HRC"],"type":"Company"});
    for nothing in [
        "",
        " ",
        "Company",
        "organization",
        "person",
        "harbor rowing club",
        "hrc",
    ] {
        assert_eq!(journal_label_text(&entry, nothing), None, "{nothing:?}");
    }
    assert_eq!(journal_label_text(&entry, &"x".repeat(41)), None);
    assert_eq!(journal_label_text(&entry, "captain of the club"), None);
    assert_eq!(
        journal_label_text(&entry, " rowing  club "),
        Some("rowing club".into())
    );
}

#[test]
fn the_journal_writes_corrects_and_refills_but_never_replaces_the_owners() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    let seen = save(root, "pepper", json!({"name":"Pepper","type":"Person"}));
    assert!(write_journal_label(root, "pepper", &seen, "dog", 1).unwrap());
    let seen = read(root, "pepper");
    assert_eq!(label(&seen), Some(("dog".into(), false)));
    assert!(!write_journal_label(root, "pepper", &seen, "dog", 2).unwrap());
    assert!(write_journal_label(root, "pepper", &seen, "cat", 3).unwrap());

    let mut cleared = read(root, "pepper");
    owner_sets(&mut cleared, "").unwrap();
    let seen = save(root, "pepper", cleared);
    assert!(write_journal_label(root, "pepper", &seen, "cat", 4).unwrap());

    let mut owned = read(root, "pepper");
    owner_sets(&mut owned, "old friend").unwrap();
    let seen = save(root, "pepper", owned);
    assert!(!write_journal_label(root, "pepper", &seen, "cat", 5).unwrap());
    assert_eq!(
        label(&read(root, "pepper")),
        Some(("old friend".into(), true))
    );
}

#[test]
fn the_journal_leaves_an_entity_that_changed_hidden_or_gone() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    let seen = save(root, "ren", json!({"name":"Ren","type":"Person"}));
    assert!(!write_journal_label(root, "nobody", &seen, "chef", 1).unwrap());
    for change in [
        json!({"name":"Ren Ito","type":"Person"}),
        json!({"name":"Ren","type":"Tool"}),
        json!({"name":"Ren","type":"Person","label":{"text":"chef","set_by":"journal","at":1}}),
    ] {
        save(root, "ren", change.clone());
        assert!(!write_journal_label(root, "ren", &seen, "baker", 1).unwrap());
        assert_eq!(read(root, "ren").get("label"), change.get("label"));
    }
    for quiet in ["blocked", "is_principal"] {
        let mut entry = json!({"name":"Ren","type":"Person"});
        entry[quiet] = json!(true);
        let id = format!("ren-{quiet}");
        // Written as a file: the store grants the owner's flag only to a name
        // from settings.
        std::fs::create_dir_all(root.join("entities").join(&id)).unwrap();
        entry["id"] = json!(id);
        std::fs::write(
            root.join("entities").join(&id).join("entity.json"),
            serde_json::to_vec(&entry).unwrap(),
        )
        .unwrap();
        let seen = read(root, &id);
        assert!(!write_journal_label(root, &id, &seen, "chef", 1).unwrap());
    }
}

fn merge(root: &std::path::Path, source: &str, survivor: &str) {
    commit_entity_merge(
        root,
        source,
        survivor,
        EntityMergeOptions {
            keep_source_as_aka: true,
        },
        &EncoderIdentity {
            id: "test-encoder".to_owned(),
            sha256: "0".repeat(64),
            width: 256,
        },
    )
    .unwrap();
}

#[test]
fn the_owners_label_survives_a_merge_from_either_side() {
    let of = |text: &str, set_by: &str| json!({"label":{"text":text,"set_by":set_by,"at":1}});
    let none = json!({});
    for (survivor, source, expected) in [
        (
            of("cat", "journal"),
            of("old cat", "owner"),
            Some("old cat"),
        ),
        (
            of("old cat", "owner"),
            of("cat", "journal"),
            Some("old cat"),
        ),
        (
            of("old cat", "owner"),
            of("tabby", "owner"),
            Some("old cat"),
        ),
        (of("cat", "journal"), of("pet", "journal"), Some("cat")),
        (none.clone(), of("pet", "journal"), Some("pet")),
        (of("cat", "journal"), none.clone(), Some("cat")),
        (none.clone(), none.clone(), None),
        // The owner's own entity takes no label.
        (
            json!({"type":"Person","is_principal":true}),
            of("cat", "owner"),
            None,
        ),
    ] {
        let mut after = survivor.as_object().unwrap().clone();
        apply_merged_label(&mut after, &survivor, &source);
        assert_eq!(
            entity_label(&Value::Object(after)).map(|label| label.text),
            expected.map(str::to_owned),
            "{survivor} <- {source}"
        );
    }
    let owner = json!({"type":"Person","is_principal":true});
    let mut after = owner.as_object().unwrap().clone();
    assert!(!apply_merged_label(&mut after, &owner, &of("cat", "owner")));
    assert_eq!(after.get("label"), None, "nothing is left behind unseen");

    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    let mut keep = of("pet", "journal");
    keep["name"] = json!("Pepper");
    keep["type"] = json!("Person");
    save(root, "pepper", keep);
    let mut fold = of("old cat", "owner");
    fold["name"] = json!("Peppercorn");
    fold["type"] = json!("Person");
    save(root, "peppercorn", fold);
    merge(root, "peppercorn", "pepper");
    assert_eq!(label(&read(root, "pepper")), Some(("old cat".into(), true)));

    // An entity that becomes the owner's own drops the label it had.
    save(
        root,
        "ines",
        json!({"name":"Ines","type":"Person","is_principal":true}),
    );
    merge(root, "ines", "pepper");
    let owner = read(root, "pepper");
    assert_eq!(owner["is_principal"], true);
    assert_eq!(owner.get("label"), None);
}

#[test]
fn the_owners_own_entity_keeps_no_label_on_disk() {
    let label = json!({"text":"runner","set_by":"journal","at":1});
    let labeled = |name: &str| json!({"name":name,"type":"Person","label":label.clone()});
    let on_disk = |root: &Path, id: &str| -> Value {
        serde_json::from_slice(
            &std::fs::read(root.join("entities").join(id).join("entity.json")).unwrap(),
        )
        .unwrap()
    };

    // An entry from before the rule still holds one: any save clears it.
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    let dir = root.join("entities/ines");
    std::fs::create_dir_all(&dir).unwrap();
    let mut old = labeled("Ines");
    old["id"] = json!("ines");
    old["is_principal"] = json!(true);
    std::fs::write(dir.join("entity.json"), serde_json::to_vec(&old).unwrap()).unwrap();
    save(root, "ines", old.clone());
    assert_eq!(on_disk(root, "ines")["is_principal"], true);
    assert_eq!(on_disk(root, "ines").get("label"), None, "saved");

    // Merging someone in clears it too, and brings none along.
    std::fs::write(dir.join("entity.json"), serde_json::to_vec(&old).unwrap()).unwrap();
    save(root, "ines_b", labeled("Ines B"));
    merge(root, "ines_b", "ines");
    assert_eq!(on_disk(root, "ines")["is_principal"], true);
    assert_eq!(on_disk(root, "ines").get("label"), None, "merged");

    // So does the journal working out which person is the owner.
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    std::fs::create_dir_all(root.join("config")).unwrap();
    std::fs::write(
        root.join("config/journal.json"),
        serde_json::to_vec(&json!({"identity": {"name": "Ines"}})).unwrap(),
    )
    .unwrap();
    save(root, "ines", labeled("Ines"));
    assert!(on_disk(root, "ines").get("label").is_some());
    assert_eq!(
        crate::adopt_configured_principal(root).unwrap(),
        Some("ines".to_owned())
    );
    assert_eq!(on_disk(root, "ines").get("label"), None, "adopted");
}

#[test]
fn restoring_an_older_version_keeps_the_owners_label() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    let first = save(root, "pepper", json!({"name":"Pepper","type":"Person"}));
    write_journal_label(root, "pepper", &first, "dog", 1).unwrap();
    let version = |index: usize| {
        read_visible_history(root, "pepper").unwrap()[index]
            .version_id()
            .unwrap()
            .to_owned()
    };
    let mut owned = read(root, "pepper");
    owned["name"] = json!("Pepperoni");
    owner_sets(&mut owned, "cat").unwrap();
    save(root, "pepper", owned);
    restore_journal_entity_version(root, "pepper", &version(0), None).unwrap();
    let restored = read(root, "pepper");
    assert_eq!(restored["name"], "Pepper");
    assert_eq!(label(&restored), Some(("cat".into(), true)));

    let mut cleared = restored;
    owner_sets(&mut cleared, "").unwrap();
    save(root, "pepper", cleared);
    restore_journal_entity_version(root, "pepper", &version(1), None).unwrap();
    assert_eq!(
        label(&read(root, "pepper")),
        Some(("dog".into(), false)),
        "with no label of the owner's to keep, the version comes back whole"
    );
}

#[test]
fn only_the_journals_own_label_write_counts_as_a_label_event() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    let seen = save(root, "pepper", json!({"name":"Pepper","type":"Person"}));
    write_journal_label(root, "pepper", &seen, "dog", 1).unwrap();
    let mut owned = read(root, "pepper");
    owner_sets(&mut owned, "cat").unwrap();
    save(root, "pepper", owned);
    let events = read_visible_history(root, "pepper").unwrap();
    let kinds: Vec<bool> = events
        .iter()
        .map(|event| is_journal_label_event(event.value()))
        .collect();
    assert_eq!(kinds, [false, true, false]);
    let mut renamed = events[1].value().clone();
    renamed["identity_after"]["name"] = json!("Pepperoni");
    assert!(!is_journal_label_event(&renamed));
}
