// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Value, json};

use super::*;
use crate::{Destination, HostedBinding};

const SETUP: &str = "one setup";

fn journal() -> (tempfile::TempDir, JournalRoot) {
    let temp = tempfile::tempdir().unwrap();
    let root = JournalRoot::open(temp.path()).unwrap();
    (temp, root)
}

fn proof(root: &JournalRoot, setup: &str, storage: &str, gone: &[&str]) -> TurnOffProof {
    let gone = gone.iter().map(|id| (*id).to_owned()).collect();
    TurnOffProof::new(root, setup.into(), storage.into(), gone).unwrap()
}

fn bytes(journal: &Path) -> Vec<u8> {
    fs::read(journal.join(TURN_OFF_PROOF_FILE)).unwrap()
}

#[test]
fn it_is_read_back_only_for_its_own_journal_and_setup() {
    let (temp, root) = journal();
    let kept = proof(&root, SETUP, "storage", &["a", "b"]);
    assert_eq!(TurnOffProof::saved(&root, SETUP), None, "none yet");
    kept.keep(&root).unwrap();
    assert_eq!(TurnOffProof::saved(&root, SETUP), Some(kept));
    assert_eq!(TurnOffProof::saved(&root, "another setup"), None);

    let (other, other_root) = journal();
    fs::create_dir(other.path().join("health")).unwrap();
    fs::write(other.path().join(TURN_OFF_PROOF_FILE), bytes(temp.path())).unwrap();
    assert_eq!(TurnOffProof::saved(&other_root, SETUP), None);
}

/// A restart can give a disk another device number.
#[cfg(unix)]
#[test]
fn it_is_read_back_after_a_restart() {
    let (temp, root) = journal();
    let kept = proof(&root, SETUP, "storage", &["a"]);
    kept.keep(&root).unwrap();
    let saved = String::from_utf8(bytes(temp.path())).unwrap();
    let before = solstone_core_journal_io::saved_place::saved_before_a_restart(&root, &saved);
    fs::write(temp.path().join(TURN_OFF_PROOF_FILE), before).unwrap();
    assert_eq!(
        TurnOffProof::saved(&root, SETUP).unwrap().gone(),
        kept.gone()
    );
}

#[test]
fn one_that_cannot_be_read_whole_is_no_evidence() {
    let (temp, root) = journal();
    proof(&root, SETUP, "storage", &["a"]).keep(&root).unwrap();
    let whole = bytes(temp.path());
    let changed = |change: fn(&mut Value)| {
        let mut value: Value = serde_json::from_slice(&whole).unwrap();
        change(&mut value);
        value.to_string().into_bytes()
    };
    for odd in [
        whole[..whole.len() - 1].to_vec(),
        b"{".to_vec(),
        Vec::new(),
        changed(|value| value["version"] = json!(2)),
        changed(|value| value["more"] = json!(true)),
        changed(|value| {
            value.as_object_mut().unwrap().remove("gone");
        }),
    ] {
        fs::write(temp.path().join(TURN_OFF_PROOF_FILE), odd).unwrap();
        assert_eq!(TurnOffProof::saved(&root, SETUP), None);
    }
}

/// A later try doesn't change what an earlier one saved for the same storage.
#[test]
fn it_stays_as_it_is_until_the_setup_or_the_storage_is_another() {
    let (temp, root) = journal();
    proof(&root, SETUP, "storage", &["a"]).keep(&root).unwrap();
    let first = bytes(temp.path());
    proof(&root, SETUP, "storage", &["a", "b"])
        .keep(&root)
        .unwrap();
    assert_eq!(bytes(temp.path()), first);
    for (setup, storage) in [(SETUP, "another"), ("another setup", "another")] {
        let later = proof(&root, setup, storage, &["b"]);
        later.keep(&root).unwrap();
        assert_eq!(TurnOffProof::saved(&root, setup), Some(later));
    }
    fs::write(temp.path().join(TURN_OFF_PROOF_FILE), b"{").unwrap();
    let later = proof(&root, SETUP, "storage", &["b"]);
    later.keep(&root).unwrap();
    assert_eq!(TurnOffProof::saved(&root, SETUP), Some(later));
}

#[test]
fn one_that_cannot_be_saved_says_so() {
    let (temp, root) = journal();
    // A file where the folder belongs.
    fs::write(temp.path().join("health"), b"").unwrap();
    assert!(proof(&root, SETUP, "storage", &["a"]).keep(&root).is_err());
}

/// The one that is there may never have reached the disk, so it has to be made
/// sure of as well.
#[cfg(unix)]
#[test]
fn an_earlier_one_that_cannot_be_made_sure_of_says_so() {
    use std::os::unix::fs::PermissionsExt;
    let (temp, root) = journal();
    let kept = proof(&root, SETUP, "storage", &["a"]);
    kept.keep(&root).unwrap();
    let path = temp.path().join(TURN_OFF_PROOF_FILE);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o400)).unwrap();
    if OpenOptions::new().write(true).open(&path).is_ok() {
        return; // Run by an account that may write anything.
    }
    assert!(kept.keep(&root).is_err());
}

#[test]
fn another_setup_and_an_end_forget_it() {
    let destination = Destination {
        repository: "s3:https://storage.example/bucket".into(),
        backend: "s3".into(),
        credentials: Default::default(),
    };
    let binding = HostedBinding {
        broker_endpoint: "https://broker.example".into(),
        account_id: "account".into(),
        instance_id: "instance".into(),
        bucket: "bucket".into(),
        prefix: "prefix/".into(),
        broker_token: "made-up".into(),
    };
    type End<'a> = &'a dyn Fn(&Path);
    let ends: [(&str, End<'_>); 5] = [
        ("an end", &|journal| forget_turn_off_proof(journal)),
        ("an end again", &|journal| {
            forget_turn_off_proof(journal);
            forget_turn_off_proof(journal);
        }),
        ("hosted", &|journal| {
            crate::save_hosted_binding(journal, &binding).unwrap()
        }),
        ("own storage", &|journal| {
            crate::set_destination(journal, &destination).unwrap()
        }),
        ("a first own storage", &|journal| {
            assert!(crate::set_first_destination(journal, &destination).unwrap());
        }),
    ];
    for (name, end) in ends {
        let (temp, root) = journal();
        proof(&root, SETUP, "storage", &["a"]).keep(&root).unwrap();
        end(temp.path());
        assert!(!temp.path().join(TURN_OFF_PROOF_FILE).exists(), "{name}");
    }
}

/// It is on this computer in plain text, so it names no place and no key.
#[test]
fn it_holds_nothing_that_opens_the_backup() {
    let (temp, root) = journal();
    let binding = HostedBinding {
        broker_endpoint: "https://broker.example".into(),
        account_id: "made-up-account".into(),
        instance_id: "made-up-instance".into(),
        bucket: "made-up-bucket".into(),
        prefix: "made-up-prefix/".into(),
        broker_token: "made-up-token".into(),
    };
    crate::generate_and_store_keys(temp.path()).unwrap();
    crate::set_mode(temp.path(), "operated").unwrap();
    let config = crate::get_backup_config(temp.path()).unwrap();
    let setup = crate::backup_setup_fingerprint(&config, Some(&binding)).unwrap();
    proof(&root, &setup, "storage", &["a"]).keep(&root).unwrap();
    let saved = String::from_utf8(bytes(temp.path())).unwrap();
    let keys = ["daily_key", "recovery_key"].map(|name| config[name].as_str().unwrap());
    assert!(!saved.contains("made-up"), "{saved}");
    assert!(keys.iter().all(|key| !saved.contains(key)));
}
