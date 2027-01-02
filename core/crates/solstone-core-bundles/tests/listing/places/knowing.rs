// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the journal can say without asking a drive, and what the owner picks
//! from.

use super::*;
use solstone_core_bundles::{Archive, Held, KnownPlace, Looks, NoPlace, Todo, WhoseKey};

impl Desk {
    pub(super) fn known(&self, drives: &dyn Disks) -> KnownPlace {
        let mut known = self.workspace(drives).known_places().unwrap();
        assert_eq!(known.len(), 1);
        known.remove(0)
    }

    fn numbered(&self, part: u32) -> String {
        format!("takeout-20261230T010203Z-00{part}.zip")
    }
}

const MINUTE: Duration = Duration::from_secs(60);

#[test]
fn a_place_without_its_drive() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    assert!(desk.workspace(&drives).known_places().unwrap().is_empty());
    drives
        .volumes
        .replace(vec!["/".into(), desk.drive.path().into()]);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    assert!(desk.known(&drives).holds.is_empty());
    assert_eq!(desk.save(&drives, &id, &place), None);
    let workspace = desk.workspace(&drives);
    let drive = desk.drive.path();

    // No drive has anything to do with these answers.
    let away = drive.with_extension("away");
    fs::rename(drive, &away).unwrap();
    drives.volumes.replace(vec!["/".into()]);
    let known = desk.known(&drives);
    assert_eq!((&known.id, known.there, known.off), (&place, false, false));
    assert_eq!(known.top.as_deref(), Some(drive));
    let held = &known.holds[&id];
    assert!(held.full && held.unreadable == 0 && !held.checked.is_empty());
    drives.volumes.replace(vec!["/".into(), drive.into()]);
    assert!(desk.known(&drives).there);
    // Somebody wanted something of it, and it wasn't there.
    assert!(workspace.check_place(&place).is_err());
    assert!(!desk.known(&drives).there);
    fs::rename(&away, drive).unwrap();
    assert!(!desk.known(&drives).there);
    drives.volumes.replace(vec!["/".into()]);
    assert!(!desk.known(&drives).there);
    drives.volumes.replace(vec!["/".into(), drive.into()]);
    assert!(desk.known(&drives).there);
    // It was away for a moment, and the owner says it's back.
    assert!(workspace.check_place(&place).unwrap().done);
    fs::rename(drive, &away).unwrap();
    assert!(workspace.check_place(&place).is_err());
    fs::rename(&away, drive).unwrap();
    assert!(!desk.known(&drives).there);
    workspace.want_check(&place).unwrap();
    assert!(desk.known(&drives).there);

    // What's brought in from the same drive, and from elsewhere.
    let around = |path: &Path| workspace.place_around(path).unwrap();
    assert_eq!(around(&drive.join("old/photos")), Some(place.clone()));
    assert_eq!(around(drive), Some(place.clone()));
    assert_eq!(around(desk.source.path()), None);
    assert_eq!(around(&drive.with_extension("more")), None);
    drives.volumes.replace(vec!["/".into()]);
    assert_eq!(around(drive), None);
    drives.volumes.replace(vec!["/".into(), drive.into()]);
    workspace.turn_off().unwrap();
    assert!(desk.known(&drives).off);
    assert_eq!(around(drive), None);
}

#[test]
fn what_a_check_found_and_how_far_it_is() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    assert_eq!(desk.save(&drives, &id, &place), None);
    let all: u64 = desk.pieces().iter().map(|piece| length(piece)).sum();
    let workspace = desk.workspace(&drives);
    assert!(desk.known(&drives).check.is_none());
    assert_eq!(workspace.unreadable_files(&id, &place).unwrap(), [""; 0]);

    // One of the pieces that only hold photos.
    let photo = json_lines(&batch_file(&desk, &id, "pieces"));
    let photo = photo
        .iter()
        .find(|piece| piece["holds"].to_string().contains("010.jpg"));
    let photo = photo.unwrap()["name"].as_str().unwrap().to_owned();
    let pieces = desk.pieces();
    let is_it = |path: &&PathBuf| path.to_string_lossy().contains(&photo);
    let photo = pieces.iter().find(is_it).unwrap();
    let back = |path: &Path| {
        let bytes = fs::read(path).unwrap();
        (path.to_path_buf(), bytes)
    };
    let (bad, before) = back(photo);
    let mut hurt = before.clone();
    hurt[4000] ^= 1;
    fs::write(&bad, hurt).unwrap();
    let soon = || Arc::new(AtomicBool::new(true));
    let (mut last, mut runs) = (0, 0);
    while !desk
        .workspace(&drives)
        .ending_with(soon())
        .check_place(&place)
        .unwrap()
        .done
    {
        let far = desk.known(&drives).check.unwrap();
        assert_eq!(far.of, all);
        assert!(far.done > last && far.done <= all, "{far:?}");
        (last, runs) = (far.done, runs + 1);
    }
    assert!(runs > 3);
    let known = desk.known(&drives);
    assert!(known.check.is_none());
    let held = &known.holds[&id];
    assert_eq!((held.full, held.unreadable), (false, length(&bad)));
    let files = workspace.unreadable_files(&id, &place).unwrap();
    assert!(files.iter().any(|file| file == "many/010.jpg"), "{files:?}");
    assert!(files.len() < 31 && files.is_sorted());
    // Nothing of ours is in front of them, and a folder isn't one of them.
    assert!(
        files
            .iter()
            .all(|file| desk.source.path().join(file).is_file())
    );
    // It's read well again.
    fs::write(&bad, before).unwrap();
    assert!(desk.check(&drives, &place).done);
    let now = desk.known(&drives).holds.remove(&id).unwrap();
    let at = |held: &Held| held.checked.parse::<jiff::Timestamp>().unwrap();
    assert!(at(&now) > at(held));
    let checked = now.checked.clone();
    let whole = Held {
        full: true,
        checked,
        unreadable: 0,
        stale: false,
    };
    assert_eq!(now, whole);
    let none = workspace.unreadable_files(&"0".repeat(32), &place);
    assert!(matches!(none, Err(WorkError::NoSuchBundle)));
}

fn length(path: &Path) -> u64 {
    fs::metadata(path).unwrap().len()
}

#[test]
fn what_its_owner_went_on_without() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let gone = ["a.txt", "c.txt", "d.txt"];
    for name in ["a.txt", "b.txt", "c.txt", "d.txt"] {
        desk.put(name, name);
    }
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    for name in gone {
        fs::remove_file(desk.source.path().join(name)).unwrap();
    }
    assert!(desk.save(&drives, &id, &place).is_some());
    let yes = desk.yes(&drives, &id);
    assert_eq!(desk.save_without(&drives, &id, &place, &yes), None);
    let workspace = desk.workspace(&drives);
    let some = |after, limit| {
        let left = workspace.went_without(&id, after, limit).unwrap();
        let names = left.into_iter().map(|left| left.entry.path);
        names.collect::<Vec<_>>()
    };
    assert_eq!(some(0, 9), gone);
    assert_eq!(some(0, 2), gone[..2]);
    assert_eq!(some(2, 2), gone[2..]);
    assert_eq!(some(3, 2), [""; 0]);
}

#[cfg(unix)]
#[test]
fn only_what_somebody_would_call_a_drive() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let all = [
        "/run/media/me/OLD",
        "/",
        "/boot/efi",
        "/media/me/BLUE",
        "/snap/core/1",
        "/media/me/.hidden",
        "/media/me/BLUE",
        "/devices",
        "/var/lib/docker/1",
        "/var/mnt/more",
    ];
    drives.volumes.replace(all.map(PathBuf::from).to_vec());
    let shown = [
        "/",
        "/devices",
        "/media/me/BLUE",
        "/run/media/me/OLD",
        "/var/mnt/more",
    ];
    assert_eq!(desk.workspace(&drives).drives(), shown.map(PathBuf::from));
}

#[test]
fn whether_a_drive_can_be_a_place() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let drive = desk.drive.path();
    drives.volumes.replace(vec![drive.into()]);
    let look = |folder: &Path| desk.workspace(&drives).drive(folder);
    let refused = || look(drive).unwrap().refused;
    let shown = look(drive).unwrap();
    assert_eq!(shown.name, drive.file_name().unwrap().to_str().unwrap());
    assert!(shown.opens && shown.place.is_none() && shown.refused.is_none());
    assert_eq!((shown.free, shown.kind), (1 << 40, None));
    assert_eq!(shown.volume.as_deref(), Some("one"));

    drives.share.set(None);
    assert_eq!(refused(), Some(NoPlace::CantTell));
    // The journal is on that very volume.
    drives.share.set(Some(true));
    assert_eq!(refused(), Some(NoPlace::JournalsOwn));
    drives.share.set(Some(false));

    // Somebody else's folder has the name of ours.
    let ours = drive.join("solstone-archive");
    fs::create_dir(&ours).unwrap();
    assert_eq!(refused(), None);
    fs::write(ours.join("notes.txt"), "mine").unwrap();
    assert_eq!(refused(), Some(NoPlace::NotOurs));
    fs::remove_file(ours.join("notes.txt")).unwrap();

    let place = desk.place(&drives);
    let shown = look(drive).unwrap();
    assert_eq!((shown.place, shown.refused), (Some(place), None));
    // Another journal's place.
    let other = Desk::with_key(&KEY.chars().rev().collect::<String>());
    let shown = other.workspace(&drives).drive(drive).unwrap();
    assert_eq!((shown.place, shown.refused), (None, None));
    assert_eq!(shown.archive.unwrap().key, WhoseKey::Other);
    // The same one's, which was put back and has no record of it.
    let again = Desk::new();
    let shown = again.workspace(&drives).drive(drive).unwrap();
    assert_eq!((shown.place, shown.refused), (None, None));
    let same = Archive {
        key: WhoseKey::Same,
        own: None,
    };
    assert_eq!(shown.archive, Some(same));

    assert!(look(&drive.join("no")).is_none());
    assert!(look(&ours.join("README.txt")).is_none());
}

#[test]
fn a_first_look_at_what_comes_in() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let source = desk.source.path();
    let workspace = desk.workspace(&drives);
    let looked = workspace.look(&[source.into()], MINUTE).unwrap();
    let bytes = 2 + (300 + 30 * 5) * KIB as u64;
    assert_eq!((looked.files, looked.bytes), (33, bytes));
    assert!(!looked.more && looked.parts.is_empty() && looked.missing.is_empty());
    assert_eq!(looked.what, Looks::Folder);
    assert_eq!(looked.name, source.file_name().unwrap().to_str().unwrap());
    assert_eq!(looked.paths, [source]);
    // There's no time at all.
    let looked = workspace.look(&[source.into()], Duration::ZERO).unwrap();
    assert!(looked.more && looked.files < 33);

    // Two of three, by their names only.
    let (one, two, three) = (desk.numbered(1), desk.numbered(2), desk.numbered(3));
    for name in [&one, &three] {
        desk.put(name, "no zip at all");
    }
    let some = [source.join(&one), source.join(&three)];
    let looked = workspace.look(&some, MINUTE).unwrap();
    assert_eq!((looked.what, looked.files), (Looks::Files, 2));
    assert_eq!(looked.name, one);
    assert_eq!(looked.missing, [two]);
    let parts: Vec<_> = looked.parts.into_values().collect();
    assert_eq!(parts, [[1, 3]]);

    let refused = |path: &Path| workspace.look(&[path.into()], MINUTE).unwrap_err();
    assert!(matches!(
        refused(&source.join("no")),
        WorkError::SourceNotThere
    ));
    let journal = desk.journal.folder.path();
    fs::create_dir_all(journal.join("imports")).unwrap();
    assert!(matches!(
        refused(&journal.join("imports")),
        WorkError::SourceInJournal
    ));
}

/// What was done and didn't change anything isn't done over and over.
#[test]
fn tried_once_it_waits_for_something_new() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let workspace = desk.workspace(&drives);
    let (check, tidy) = (Todo::Check(place.clone()), Todo::Tidy(place));
    let all = || vec![check.clone(), tidy.clone()];
    let mut facts = workspace.facts().unwrap();
    assert_eq!(workspace.untried(all(), &facts), all());
    workspace
        .were_tried(std::slice::from_ref(&check), &facts)
        .unwrap();
    assert_eq!(
        workspace.untried(all(), &facts),
        std::slice::from_ref(&tidy)
    );
    // Something was mounted, which can change everything.
    facts.since.mounts += 1;
    assert_eq!(workspace.untried(all(), &facts), all());
    facts.since.mounts -= 1;
    facts.now += jiff::SignedDuration::from_hours(25);
    assert_eq!(workspace.untried(all(), &facts), all());
    let facts = workspace.facts().unwrap();
    assert_eq!(
        workspace.untried(all(), &facts),
        std::slice::from_ref(&tidy)
    );
    workspace.try_again().unwrap();
    assert_eq!(workspace.untried(all(), &facts), all());
}

#[test]
fn a_drive_that_says_nothing_is_only_just_so() {
    let (desk, drives) = (Desk::new(), Drives::new());
    desk.place(&drives);
    let workspace = desk.workspace(&drives);
    assert!(!workspace.waits_for_a_drive());
    workspace.is_waiting_for_a_drive().unwrap();
    assert!(workspace.waits_for_a_drive());
}
