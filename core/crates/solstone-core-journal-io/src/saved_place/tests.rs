// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;

fn numbered(device: u64, inode: u64) -> String {
    format!("native-root-v1:unix:{device:016x}:{inode:016x}")
}

fn folder(device: u64, inode: u64) -> MediaIdentity {
    MediaIdentity::Unix { device, inode }
}

#[test]
fn only_the_device_number_may_have_changed() {
    let temp = tempfile::tempdir().unwrap();
    let root = JournalRoot::open(temp.path()).unwrap();
    let path = root.canonical_path().to_str().unwrap();
    let (device, inode) = unix_numbers(&root.identity().observation_id()).unwrap();
    let old = device + 1;
    let of = |number: &str, path: &str| SavedPlace::at_path(&root, number, path).is_some();
    assert!(of(&numbered(device, inode), path));
    assert!(of(&numbered(old, inode), path));
    for number in [
        numbered(old, inode + 1),
        numbered(device, inode + 1),
        numbered(old, inode).replace("unix", "windows"),
        format!("{}0", numbered(old, inode)),
        String::new(),
    ] {
        assert!(!of(&number, path), "{number}");
    }
    // Another folder can have the same inode, and the same whole number.
    assert!(!of(&numbered(old, inode), "/another/journal"));
    assert!(!of(&numbered(device, inode), "/another/journal"));
}

#[test]
fn each_folder_a_record_names_has_to_be_the_same_one() {
    let temp = tempfile::tempdir().unwrap();
    let root = JournalRoot::open(temp.path()).unwrap();
    let (device, inode) = unix_numbers(&root.identity().observation_id()).unwrap();
    let old = device + 1;
    let place = |number: String, folders: &[_]| SavedPlace::with_folders(&root, &number, folders);
    let day = (folder(old, 7), folder(device, 7));
    let here = place(numbered(old, inode), &[day]).unwrap();
    assert_eq!(here.now(folder(old, 9)), Some(folder(device, 9)));
    for folders in [
        // The inode alone says nothing.
        vec![],
        vec![day, (folder(old, 8), folder(device, 9))],
        // Saved, or found, on another disk than the journal.
        vec![day, (folder(old + 1, 8), folder(device, 8))],
        vec![day, (folder(device, 8), folder(device, 8))],
        vec![day, (folder(old, 8), folder(device + 2, 8))],
    ] {
        assert_eq!(place(numbered(old, inode), &folders), None, "{folders:?}");
    }
    assert_eq!(place(numbered(old, inode + 1), &[day]), None);

    let same = (folder(device, 7), folder(device, 7));
    let unchanged = place(numbered(device, inode), &[same]).unwrap();
    assert_eq!(unchanged.now(folder(old, 9)), Some(folder(old, 9)));
    assert_eq!(place(numbered(device, inode), &[day]), None);
}
