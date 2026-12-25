// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The owner's choice to also remove what the trash erases from their backups:
//! which erases leave an entry for the backup, and what it holds.

use super::*;
use crate::tests::tempfile_dir;
use solstone_core_removals::Page;
use std::fs;

const RECORD: &str = "imports/20261101_090000";
const SEGMENT: &str = "chronicle/20261101/import.document/090000_300";

struct Open;
impl Hold for Open {
    fn check(&self) -> Result<(), String> {
        Ok(())
    }
}

/// A segment that needs its import's record, and leaves a tombstone where it was.
struct Kind1;
impl Kind for Kind1 {
    fn handles(&self, _: &Unit) -> bool {
        true
    }
    fn hold<'a>(&'a self, _: &Path, _: &Item) -> Result<Box<dyn Hold + 'a>, String> {
        Ok(Box::new(Open))
    }
    fn present(&self, journal: &Path, path: &str) -> bool {
        let place = journal.join(path);
        place.exists() && !place.join("tombstone.json").exists()
    }
    fn may_be_needed(&self, unit: &Unit) -> bool {
        matches!(unit, Unit::Import { .. })
    }
    fn needs(&self, _: &Path, unit: &Unit) -> Vec<String> {
        match unit {
            Unit::Segment { .. } => vec![RECORD.to_owned()],
            _ => Vec::new(),
        }
    }
    fn references(
        &self,
        journal: &Path,
        item: &Item,
        change: Change,
        _: &[String],
    ) -> Result<(), String> {
        if change == Change::Detached && matches!(item.unit, Unit::Segment { .. }) {
            let place = journal.join(SEGMENT);
            fs::create_dir_all(&place).unwrap();
            fs::write(
                place.join("tombstone.json"),
                format!("{{\"cid\":\"{}\"}}", item.id),
            )
            .unwrap();
        }
        Ok(())
    }
}

fn journal(backup_on: bool, setting: Option<bool>) -> (tempfile_dir::Dir, PathBuf) {
    let dir = tempfile_dir::Dir::new();
    let root = dir.path().to_path_buf();
    for path in [RECORD, SEGMENT] {
        fs::create_dir_all(root.join(path)).unwrap();
    }
    fs::write(root.join(RECORD).join("talk.m4a"), b"upload").unwrap();
    fs::write(root.join(SEGMENT).join("audio.flac"), b"one").unwrap();
    let mut config = serde_json::json!({"backup": {"enabled": backup_on}});
    if let Some(on) = setting {
        config["trash"] = serde_json::json!({ ERASE_FROM_BACKUPS_KEY: on });
    }
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(root.join("config/journal.json"), config.to_string()).unwrap();
    (dir, root)
}

fn web() -> Surface {
    Surface::Web {
        page: Page::Settings,
    }
}

fn trash_segment(root: &Path) -> Item {
    detach(
        root,
        &Kind1,
        Unit::Segment {
            day: "20261101".into(),
            stream: "import.document".into(),
            segment: "090000_300".into(),
        },
        Action::SegmentDelete,
        web(),
        vec![SEGMENT.into()],
    )
    .unwrap()
}

fn trash_import(root: &Path) -> Item {
    detach(
        root,
        &Kind1,
        Unit::Import {
            source: "audio".into(),
            id: "20261101_090000".into(),
        },
        Action::ImportDelete,
        web(),
        vec![RECORD.into()],
    )
    .unwrap()
}

fn pending_ids(root: &Path) -> Vec<String> {
    backup_erase::pending(root)
        .0
        .into_iter()
        .map(|entry| entry.id)
        .collect()
}

#[test]
fn erase_with_the_choice_leaves_an_entry_before_the_files_go() {
    let (_dir, root) = journal(true, None);
    let item = trash_segment(&root);
    assert!(item.settled_at.is_some(), "a settled item says when");
    erase_with(&root, &[&Kind1], &item.id, Action::Erase, web(), None, true).unwrap();
    assert!(
        !trash_root(&root).join(&item.id).exists(),
        "the local erase ran at once"
    );
    let (entries, unreadable) = backup_erase::pending(&root);
    assert!(unreadable.is_empty());
    let entry = &entries[0];
    assert_eq!(entry.id, item.id);
    assert_eq!(entry.paths, vec![SEGMENT.to_owned()]);
    assert_eq!(entry.trash_path, format!("{TRASH_DIR}/{}", item.id));
    assert_eq!(entry.settled(), item.settled_at.as_deref().unwrap());
    assert_eq!(entry.surface, web());
    // Never copied or restored with the journal.
    assert!(solstone_core_journal_io::copy_excludes::copy_excluded(
        &format!("{}/{}.json", backup_erase::DIR, item.id)
    ));
}

#[test]
fn unticked_or_with_backup_off_it_leaves_nothing() {
    let (_dir, root) = journal(true, Some(true));
    let item = trash_segment(&root);
    erase_with(
        &root,
        &[&Kind1],
        &item.id,
        Action::Erase,
        web(),
        None,
        false,
    )
    .unwrap();
    assert!(
        pending_ids(&root).is_empty(),
        "unticked, even with the setting on"
    );

    let (_dir, root) = journal(false, None);
    let item = trash_segment(&root);
    erase_with(&root, &[&Kind1], &item.id, Action::Erase, web(), None, true).unwrap();
    assert!(
        pending_ids(&root).is_empty(),
        "no backup set up, nothing to remove it from"
    );
}

#[test]
fn what_an_erase_takes_with_it_carries_the_choice() {
    let (_dir, root) = journal(true, None);
    let segment = trash_segment(&root);
    let import = trash_import(&root);
    // Erasing the import erases the segment that needs it, under the same act.
    erase_with(
        &root,
        &[&Kind1],
        &import.id,
        Action::Erase,
        web(),
        None,
        true,
    )
    .unwrap();
    let mut ids = pending_ids(&root);
    ids.sort();
    let mut want = vec![segment.id, import.id];
    want.sort();
    assert_eq!(ids, want);
}

#[test]
fn the_timer_follows_the_setting() {
    for (setting, want) in [(Some(true), 1), (Some(false), 0), (None, 0)] {
        let (_dir, root) = journal(true, setting);
        trash_segment(&root);
        let later = Timestamp::now()
            + SignedDuration::from_hours(24 * (i64::from(MAX_ERASE_AFTER_DAYS) + 1));
        let swept = sweep(&root, &[&Kind1], later);
        assert_eq!(swept.erased, 1);
        assert_eq!(pending_ids(&root).len(), want, "setting {setting:?}");
    }
}

#[test]
fn the_timer_never_guesses_the_choice_from_settings_it_cant_read() {
    let (_dir, root) = journal(true, Some(true));
    let item = trash_segment(&root);
    fs::write(root.join("config/journal.json"), b"{ not json").unwrap();
    let later =
        Timestamp::now() + SignedDuration::from_hours(24 * (i64::from(MAX_ERASE_AFTER_DAYS) + 1));
    let swept = sweep(&root, &[&Kind1], later);
    assert_eq!(swept.erased, 0, "{swept:?}");
    assert!(!swept.failed.is_empty(), "the sweep says why: {swept:?}");
    assert!(
        root.join(".trash").join(&item.id).exists(),
        "still in the trash"
    );
    assert!(pending_ids(&root).is_empty());
    assert!(erase_from_backups_checked(&root).is_err());
}

#[test]
fn a_resumed_erase_keeps_the_owners_choice() {
    let (_dir, root) = journal(true, Some(false));
    let item = trash_segment(&root);
    // A stop after the item was marked erasing with the choice ticked.
    let mut marked = read_item(&root, &item.id).unwrap().unwrap();
    marked.state = State::Erasing;
    marked.pending = Some(Pending {
        action: Action::Erase,
        surface: web(),
        at: utc_z(Timestamp::now(), Precision::Millis),
        operation: None,
        backups: true,
        rest: Vec::new(),
    });
    publish(&root, &marked).unwrap();
    let swept = sweep(&root, &[&Kind1], Timestamp::now());
    assert_eq!(swept.resumed, 1);
    assert_eq!(pending_ids(&root), vec![item.id.clone()]);
    // Retiring is idempotent.
    backup_erase::retire(&root, &item.id).unwrap();
    backup_erase::retire(&root, &item.id).unwrap();
    assert!(pending_ids(&root).is_empty());
}

#[test]
fn the_setting_reads_off_unless_set_on() {
    let (_dir, root) = journal(true, None);
    assert!(!erase_from_backups(&root));
    fs::write(root.join("config/journal.json"), "not json").unwrap();
    assert!(!erase_from_backups(&root));
    let (_dir, root) = journal(true, Some(true));
    assert!(erase_from_backups(&root));
    assert!(backup_erase::backups_on(&root));
}

/// A folder a restore set a copy of the item aside in, which its erase takes.
fn take(root: &Path, item: &Item, number: u32) -> String {
    let name = format!("20261101.tmp-offload-{number:032x}.wedged-1792000000");
    let folder = format!("health/offload/{name}");
    fs::create_dir_all(root.join(&folder)).unwrap();
    fs::write(root.join(&folder).join("removal-original"), b"one").unwrap();
    set_aside(root, item, &folder).unwrap();
    name
}

fn entry_file(root: &Path, item: &Item) -> PathBuf {
    root.join(backup_erase::DIR)
        .join(format!("{}.json", item.id))
}

fn entry(root: &Path, item: &Item) -> serde_json::Value {
    serde_json::from_slice(&fs::read(entry_file(root, item)).unwrap()).unwrap()
}

/// An erase that stopped part way is finished later, and may then find another
/// copy a restore set aside, or have none left to look at. What an entry says
/// stays said.
#[test]
fn a_retry_adds_the_set_aside_copies_it_finds_and_loses_none() {
    let (_keep, root) = journal(true, None);
    let item = trash_segment(&root);
    backup_erase::write(&root, &item).unwrap();
    let mut first = entry(&root, &item);
    assert!(first.get("set_aside").is_none());
    let mut told = Vec::new();
    for number in [2, 1] {
        take(&root, &item, number);
        backup_erase::write(&root, &item).unwrap();
        told.push(entry(&root, &item)["set_aside"].clone());
    }
    // The copies are gone before the item's own files are, and what was kept
    // with it may be.
    for part in [DISPLACED_DIR, KEPT_DIR] {
        fs::remove_dir_all(root.join(TRASH_DIR).join(&item.id).join(part)).unwrap();
    }
    backup_erase::write(&root, &item).unwrap();
    let last = entry(&root, &item);
    told.push(last["set_aside"].clone());
    let name = |number: u32| format!("20261101.tmp-offload-{number:032x}.wedged-1792000000");
    let both = serde_json::json!([name(1), name(2)]);
    assert_eq!(told, [serde_json::json!([name(2)]), both.clone(), both]);
    // Nothing else it said has changed.
    first["set_aside"] = last["set_aside"].clone();
    assert_eq!(first, last);
}

fn use_backup(root: &Path, repository: &str) {
    let set_up = solstone_core_backup::Destination {
        repository: repository.into(),
        backend: "local".into(),
        credentials: serde_json::Map::new(),
    };
    solstone_core_backup::set_destination(root, &set_up).unwrap();
}

/// An entry for a backup that isn't used any more is dropped, also while the
/// erase is still going on. What it said is known again when that backup is
/// back, and is never asked of another one.
#[test]
fn what_an_erase_took_is_known_again_only_for_the_same_backup() {
    let (_keep, root) = journal(true, None);
    let (first, other) = ("/made-up/first", "/made-up/other");
    use_backup(&root, first);
    let item = trash_segment(&root);
    let mut names = Vec::new();
    for number in [1, 2] {
        names.push(take(&root, &item, number));
        backup_erase::write(&root, &item).unwrap();
    }
    fs::remove_dir_all(root.join(TRASH_DIR).join(&item.id).join(DISPLACED_DIR)).unwrap();
    for (backup, known) in [(other, false), (first, true)] {
        backup_erase::retire(&root, &item.id).unwrap();
        use_backup(&root, backup);
        backup_erase::write(&root, &item).unwrap();
        let said = entry(&root, &item);
        assert_eq!(
            said["destination"],
            serde_json::json!(solstone_core_backup::destination_identity(&root).unwrap())
        );
        let said = said.get("set_aside").cloned();
        assert_eq!(said, known.then(|| serde_json::json!(names)), "{backup}");
    }
}

/// An entry that can't be read may be for another backup than the one set up
/// now, so none is written for that one. It isn't lost, and stays reported.
#[test]
fn an_entry_that_cant_be_read_stays_and_asks_nothing_of_another_backup() {
    for unread in ["{\"schema\": 1, \"id\"", "{\"schema\": 2}", ""] {
        let (_keep, root) = journal(true, None);
        use_backup(&root, "/made-up/other");
        let item = trash_segment(&root);
        take(&root, &item, 1);
        let file = entry_file(&root, &item);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, unread).unwrap();
        erase_with(&root, &[&Kind1], &item.id, Action::Erase, web(), None, true).unwrap();
        // The erase here doesn't wait for it.
        assert!(!trash_root(&root).join(&item.id).exists(), "{unread:?}");
        assert_eq!(fs::read_to_string(&file).unwrap(), unread);
        let (entries, unreadable) = backup_erase::pending(&root);
        assert_eq!((entries.len(), unreadable.len()), (0, 1), "{unread:?}");
    }
}

/// A backup's copy of an item goes as an earlier copy only once the item has
/// left the trash. That is told by its folder, so a record that can't be read,
/// or is missing, doesn't make it look gone.
#[test]
fn every_item_still_in_the_trash_is_known_by_its_folder() {
    let (_keep, root) = journal(true, None);
    let known = |root: &Path| {
        let found = backup_erase::in_trash(root).unwrap();
        (found.ids, found.unread)
    };
    let none = || (vec![], vec![]);
    assert_eq!(known(&root), none(), "no trash yet");
    let item = trash_segment(&root);
    let folder = trash_root(&root).join(&item.id);
    let there = |unread: bool| {
        let ids = vec![item.id.clone()];
        (ids.clone(), if unread { ids } else { vec![] })
    };
    assert_eq!(known(&root), there(false));

    let record = folder.join(ITEM_FILE);
    fs::write(&record, "{ cut").unwrap();
    assert_eq!(known(&root), there(true), "a record that can't be read");
    fs::remove_file(&record).unwrap();
    assert_eq!(known(&root), there(true), "files and no record");
    let files = folder.join(FILES_DIR);
    fs::remove_dir_all(&files).unwrap();
    fs::write(&files, "").unwrap();
    assert_eq!(known(&root), there(true), "files that can't be listed");
    fs::remove_file(&files).unwrap();
    assert_eq!(known(&root), none(), "nothing in it");
    fs::create_dir(&files).unwrap();
    assert_eq!(known(&root), none(), "no files in it");
    fs::write(&record, "{ cut").unwrap();
    assert_eq!(
        known(&root),
        there(true),
        "only a record that can't be read"
    );

    // What isn't an item's folder is no item.
    fs::remove_dir_all(&folder).unwrap();
    fs::write(&folder, "").unwrap();
    fs::create_dir_all(trash_root(&root).join("not.an.item/files/chronicle")).unwrap();
    assert_eq!(known(&root), none());
    fs::remove_dir_all(trash_root(&root)).unwrap();
    fs::write(trash_root(&root), "").unwrap();
    assert!(backup_erase::in_trash(&root).is_err());
}
