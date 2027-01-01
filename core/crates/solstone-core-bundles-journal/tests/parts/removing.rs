// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What happens on the drives when a bundle is removed: nothing, until the
//! Trash has erased it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use serde_json::{Value, json};
use solstone_core_bundles::{DriveKind, WorkError, recover};
use solstone_core_bundles_journal::Bundles;
use solstone_core_bundles_search::{Query, Search};
use solstone_core_import::trash_kinds::with_kinds;
use solstone_core_removals::{Action, Surface};
use solstone_core_trash::{Item, State};

use crate::kit::{Desk, KEY, Plenty, calendar};

/// Everything in a folder, by its path from there.
fn tree(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let (mut all, mut folders) = (BTreeMap::new(), vec![root.to_path_buf()]);
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            match path.is_dir() {
                true => folders.push(path),
                false => {
                    let is = fs::read(&path).unwrap();
                    all.insert(path.strip_prefix(root).unwrap().to_path_buf(), is);
                }
            }
        }
    }
    all
}

/// Two saved bundles on one drive, and the pieces of the first.
struct Two {
    desk: Desk,
    place: String,
    ids: [String; 2],
}

impl Two {
    fn new() -> Self {
        let desk = Desk::new();
        let workspace = desk.workspace();
        let place = workspace.add_place(desk.drive.path(), DriveKind::External);
        let place = place.unwrap().id;
        let ids = ["Ada", "Bea"].map(|name| {
            let source = tempfile::tempdir().unwrap();
            fs::write(source.path().join(format!("{name}'s letter.txt")), name).unwrap();
            fs::write(source.path().join("film.mov"), film(name.as_bytes()[0])).unwrap();
            fs::write(source.path().join("dates.ics"), calendar(name)).unwrap();
            let given = [source.path().to_path_buf()];
            let bundle = workspace.add(&given, Some(name.to_owned()), false);
            let id = bundle.unwrap().id;
            workspace.save_to(&id, &place).unwrap();
            id
        });
        assert_eq!(workspace.saved_bundles().unwrap().saved.len(), 2);
        drop(workspace);
        Self { desk, place, ids }
    }

    fn journal(&self) -> &Path {
        self.desk.journal.path()
    }

    fn remove(&self, id: &str) -> Item {
        let workspace = self.desk.workspace();
        Bundles::new(self.journal(), &workspace).remove(id).unwrap()
    }

    fn get_back(&self, item: &str) {
        let back = with_kinds(self.journal(), |kinds| {
            solstone_core_trash::attach(self.journal(), kinds, item, Action::Recover, Surface::Cli)
        });
        back.unwrap();
    }

    fn erase(&self, item: &str) {
        let gone = with_kinds(self.journal(), |kinds| {
            solstone_core_trash::erase(self.journal(), kinds, item, Action::Erase, Surface::Cli)
        });
        gone.unwrap();
    }

    fn mark(&self, id: &str) -> PathBuf {
        self.journal().join("bundles/erased").join(id)
    }

    /// The names of the pieces on the drive.
    fn pieces(&self) -> BTreeSet<String> {
        let pieces = tree(&self.desk.drive.path().join("solstone-archive/pieces"));
        let name = |path: PathBuf| path.file_stem().unwrap().to_str().unwrap().to_owned();
        pieces.into_keys().map(name).collect()
    }

    /// The ones that a bundle has, by its record, its list's own included.
    fn of(&self, id: &str) -> BTreeSet<String> {
        let batch = self.journal().join("bundles").join(id).join("batches/1");
        let pieces = fs::read_to_string(batch.join("pieces")).unwrap();
        let name = |piece: &Value| piece["name"].as_str().unwrap().to_owned();
        let of = |line: &str| name(&serde_json::from_str(line).unwrap());
        let mut names: BTreeSet<_> = pieces.lines().map(of).collect();
        let record = fs::read(batch.join("batch.json")).unwrap();
        let record: Value = serde_json::from_slice(&record).unwrap();
        names.extend(record["lists"].as_array().unwrap().iter().map(name));
        names
    }

    fn left(&self) -> (usize, usize) {
        let places = self.desk.workspace().places().unwrap();
        assert_eq!(places.len(), 1);
        (places[0].left.bundles, places[0].left.pieces)
    }

    /// Everything on it is known, whole, and what it should have.
    fn check(&self, batches: usize) {
        let checked = self.desk.workspace().check_place(&self.place).unwrap();
        assert!(checked.done && checked.bad.is_empty(), "{checked:?}");
        assert!(checked.no_key.is_empty() && checked.no_record.is_empty());
        assert_eq!((checked.batches, checked.unknown), (batches, 0));
    }

    /// What the owner sees of the bundles, dates of the last look aside.
    fn seen(&self) -> Value {
        let workspace = self.desk.workspace();
        let stop = AtomicBool::new(false);
        let search = Search::new(self.journal(), &Plenty, &stop);
        let query = Query {
            words: "letter".to_owned(),
            limit: 10,
            ..Query::default()
        };
        let mut places = json!(workspace.places().unwrap());
        places[0]["seen"] = json!("");
        json!([
            workspace.saved_bundles().unwrap(),
            search.find(&query).unwrap(),
            places,
        ])
    }

    fn what_the_drive_gives(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let out = tempfile::tempdir().unwrap();
        let stop = AtomicBool::new(false);
        recover(self.desk.drive.path(), out.path(), KEY, &stop).unwrap();
        tree(out.path())
    }
}

fn film(seed: u8) -> Vec<u8> {
    let mut state = u32::from(seed);
    let mut next = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 24) as u8
    };
    (0..300 << 10).map(|_| next()).collect()
}

#[test]
fn it_can_come_back_as_it_was() {
    let two = Two::new();
    let (seen, pieces, back) = (two.seen(), two.pieces(), two.what_the_drive_gives());
    let workspace = two.desk.workspace();
    let bundles = Bundles::new(two.journal(), &workspace);
    bundles.parts(&two.ids[0]).unwrap();
    let item = two.remove(&two.ids[0]);
    assert_eq!(item.label.as_deref(), Some("Ada"));
    assert_eq!(workspace.saved_bundles().unwrap().saved.len(), 1);
    assert!(!two.desk.kept(&two.ids[0]).exists());
    // While it's there nothing on the drive changes, whatever's done with it.
    two.check(1);
    let source = tempfile::tempdir().unwrap();
    fs::write(source.path().join("c.txt"), "c").unwrap();
    let given = [source.path().to_path_buf()];
    let third = workspace.add(&given, None, false).unwrap().id;
    workspace.save_to(&third, &two.place).unwrap();
    assert!(two.pieces().is_superset(&pieces));
    assert_eq!(two.left(), (0, 0));
    let item_3 = two.remove(&third);
    two.erase(&item_3.id);
    two.check(1);
    assert_eq!(two.pieces(), pieces);
    two.get_back(&item.id);
    assert_eq!(two.seen(), seen);
    two.check(2);
    assert_eq!(two.what_the_drive_gives(), back);
    // Once more, all the way.
    let item = two.remove(&two.ids[0]);
    two.erase(&item.id);
    two.check(1);
    assert!(two.pieces().len() < pieces.len());
}

#[test]
fn its_pieces_go_once_its_erased() {
    for is_away in [false, true] {
        let two = Two::new();
        let (first, second) = (two.of(&two.ids[0]), two.of(&two.ids[1]));
        assert!(first.len() > 3 && first.is_disjoint(&second));
        let away = two.desk.drive.path().with_extension("away");
        if is_away {
            fs::rename(two.desk.drive.path(), &away).unwrap();
        }
        // Half of what a look for parts wrote, and a file that one took out.
        let half = two.journal().join("indexer/bundle-parts/.tmp_1_2_3.tmp");
        fs::create_dir_all(half.parent().unwrap()).unwrap();
        fs::write(half, "Ada").unwrap();
        let item = two.remove(&two.ids[0]);
        assert_eq!(two.left(), (0, 0));
        let taken = two.journal().join("bundles/.workspace/taken");
        fs::create_dir_all(&taken).unwrap();
        fs::write(taken.join("import"), "Ada").unwrap();
        // A search and a look for parts were still running when it went.
        let late = [
            format!("indexer/bundles/{}-1.sqlite", two.ids[0]),
            format!("indexer/bundles/{}-1.sqlite-journal", two.ids[0]),
            format!("indexer/bundle-parts/{}.json", two.ids[0]),
        ];
        for late in late {
            let late = two.journal().join(late);
            fs::create_dir_all(late.parent().unwrap()).unwrap();
            fs::write(late, "Ada").unwrap();
        }
        two.erase(&item.id);
        assert!(two.mark(&two.ids[0]).is_file());
        let in_the_journal = || {
            for (path, is) in tree(two.journal()) {
                let text = String::from_utf8_lossy(&is);
                assert!(!text.contains("Ada"), "{}", path.display());
            }
        };
        in_the_journal();
        // Until the drive is used, it's still there and that's said.
        assert_eq!(two.left(), (1, first.len()));
        if is_away {
            let error = two.desk.workspace().check_place(&two.place).unwrap_err();
            assert!(matches!(error, WorkError::PlaceGone));
            assert_eq!(two.left(), (1, first.len()));
            fs::rename(&away, two.desk.drive.path()).unwrap();
        }
        assert!(two.pieces().is_superset(&first));
        two.check(1);
        assert_eq!(two.pieces(), second);
        assert_eq!(two.left(), (0, 0));
        let record = two.journal().join("bundles/places").join(&two.place);
        let record = fs::read_to_string(record.with_extension("json")).unwrap();
        assert!(!record.contains(&two.ids[0]) && record.contains(&two.ids[1]));
        // Nothing that was in it is anywhere in the journal.
        in_the_journal();
    }
}

/// Whatever uses the drive next, it's in time.
#[test]
fn a_new_place_and_a_stop_do_it_too() {
    for stops in [false, true] {
        let two = Two::new();
        let second = two.of(&two.ids[1]);
        let workspace = two.desk.workspace();
        let given = [two.desk.source.path().to_path_buf()];
        fs::write(given[0].join("c.txt"), "c").unwrap();
        let third = workspace.add(&given, None, false).unwrap().id;
        let item = two.remove(&two.ids[0]);
        two.erase(&item.id);
        assert!(two.pieces().len() > second.len());
        if stops {
            workspace.stop(&third).unwrap();
        } else {
            let place = workspace.add_place(two.desk.drive.path(), DriveKind::External);
            assert_eq!(place.unwrap().id, two.place);
        }
        assert_eq!(two.pieces(), second);
        assert_eq!(two.left(), (0, 0));
        two.check(1);
    }
}

/// It has left the journal, and then something else goes wrong.
#[test]
fn it_can_be_in_the_trash_already() {
    let two = Two::new();
    let id = &two.ids[0];
    let (seen, pieces) = (two.seen(), two.pieces());
    let odd = format!("indexer/bundles/{id}-1.sqlite");
    let odd = two.journal().join(odd);
    fs::remove_file(&odd).unwrap();
    fs::create_dir_all(odd.join("no file")).unwrap();
    let item = two.remove(id);
    assert_eq!(item.label.as_deref(), Some("Ada"));
    assert!(!two.journal().join("bundles").join(id).exists());
    fs::remove_dir_all(odd).unwrap();
    let now = "2020-01-01T00:00:00Z".parse().unwrap();
    let swept = solstone_core_import::trash_kinds::sweep(two.journal(), now);
    assert!(swept.failed.is_empty(), "{:?}", swept.failed);
    two.get_back(&item.id);
    assert_eq!((two.seen(), two.pieces()), (seen, pieces));
}

/// Whatever can still be read of its record goes, and nothing of another's.
#[test]
fn a_damaged_record() {
    let two = Two::new();
    let (first, second) = (two.of(&two.ids[0]), two.of(&two.ids[1]));
    let record = |id: &str| two.journal().join("bundles").join(id);
    let record = |id: &str| record(id).join("batches/1/pieces");
    let theirs = fs::read_to_string(record(&two.ids[1])).unwrap();
    let ours = fs::read_to_string(record(&two.ids[0])).unwrap();
    let mut lines: Vec<_> = ours.lines().collect();
    let unread: Value = serde_json::from_str(lines[0]).unwrap();
    let unread = unread["name"].as_str().unwrap().to_owned();
    let not_a_name = lines[1].replace("\"name\":\"", "\"name\":\"../");
    let broken = lines[0].replacen('{', "?", 1);
    lines[0] = &broken;
    lines.push(&not_a_name);
    lines.extend(theirs.lines());
    fs::write(record(&two.ids[0]), lines.join("\n") + "\n").unwrap();
    let item = two.remove(&two.ids[0]);
    two.erase(&item.id);
    // The one that nobody could read is said to be there.
    let checked = two.desk.workspace().check_place(&two.place).unwrap();
    assert!(checked.done && checked.bad.is_empty(), "{checked:?}");
    assert_eq!((checked.batches, checked.unknown), (1, 1));
    let mut left = second;
    assert!(first.contains(&unread) && left.insert(unread));
    assert_eq!(two.pieces(), left);
    assert_eq!(two.left(), (0, 0));
}

/// Not finding a bundle isn't the same as the Trash saying that it's gone.
#[test]
fn without_the_mark_nothing_goes() {
    let two = Two::new();
    let pieces = two.pieces();
    two.remove(&two.ids[0]);
    // The Trash was emptied by hand, or left out of a copy of the journal.
    fs::remove_dir_all(two.journal().join(".trash")).unwrap();
    two.check(1);
    assert_eq!(two.pieces(), pieces);
    assert_eq!(two.left(), (0, 0));
    let place = two.desk.workspace().places().unwrap().remove(0);
    assert_eq!((place.holds, place.lacks, place.elsewhere), (1, 0, 1));
    // And neither when the journal has it, whatever a mark says.
    fs::create_dir_all(two.mark(&two.ids[1]).parent().unwrap()).unwrap();
    fs::write(two.mark(&two.ids[1]), "").unwrap();
    let workspace = two.desk.workspace();
    workspace.note_pieces(&two.ids[1]).unwrap();
    two.check(1);
    assert_eq!(two.pieces(), pieces);
    // An old mark is no answer to a new question.
    let item = two.remove(&two.ids[1]);
    assert!(!two.mark(&two.ids[1]).exists());
    two.check(0);
    assert_eq!(two.pieces(), pieces);
    two.erase(&item.id);
    two.check(0);
    assert!(two.pieces().len() < pieces.len());
}

/// As a stop at each step would leave it.
#[test]
fn whatever_it_was_in_the_middle_of() {
    let of = |two: &Two, item: &str, state: State| {
        let file = two.journal().join(".trash").join(item).join("item.json");
        let mut about: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        about["state"] = json!(state);
        fs::write(file, about.to_string()).unwrap();
    };
    let sweep = |two: &Two| {
        let now = "2020-01-01T00:00:00Z".parse().unwrap();
        let swept = solstone_core_import::trash_kinds::sweep(two.journal(), now);
        assert!(swept.failed.is_empty(), "{:?}", swept.failed);
    };
    // The names were written down, and nothing moved.
    let two = Two::new();
    let pieces = two.pieces();
    two.desk.workspace().note_pieces(&two.ids[0]).unwrap();
    two.check(2);
    assert_eq!(two.pieces(), pieces);
    // Its folder is on its way into the Trash, and out of it.
    for state in [State::Detaching, State::Attaching] {
        let item = two.remove(&two.ids[0]);
        of(&two, &item.id, state);
        two.check(1);
        assert_eq!(two.pieces(), pieces, "{state:?}");
        sweep(&two);
        if state == State::Detaching {
            two.get_back(&item.id);
        }
        two.check(2);
        assert_eq!(two.pieces(), pieces, "{state:?}");
    }
    // Erasing, and the mark isn't there yet.
    let second = two.of(&two.ids[1]);
    let item = two.remove(&two.ids[0]);
    of(&two, &item.id, State::Erasing);
    two.check(1);
    assert_eq!(two.pieces(), pieces);
    // It is, and nothing else happened. Some of the pieces are gone already.
    sweep(&two);
    assert!(two.mark(&two.ids[0]).is_file());
    let folder = two.desk.drive.path().join("solstone-archive/pieces");
    let of_first = |path: &PathBuf| {
        let name = path.file_stem().unwrap().to_str().unwrap();
        !second.contains(name)
    };
    let gone = tree(&folder).into_keys().find(of_first).unwrap();
    fs::remove_file(folder.join(gone)).unwrap();
    two.check(1);
    assert_eq!(two.pieces(), second);
    assert_eq!(two.left(), (0, 0));
}

/// It's written down for every place, and each loses its pieces in its turn.
#[test]
fn one_drive_after_the_other() {
    let two = Two::new();
    let first = two.of(&two.ids[0]);
    let other = tempfile::tempdir_in(two.desk.drive.path().parent().unwrap()).unwrap();
    let workspace = two.desk.workspace();
    let place = workspace.add_place(other.path(), DriveKind::External);
    let place = place.unwrap().id;
    // A copy of its pieces, as if it had been saved there too.
    let pieces = |root: &Path| root.join("solstone-archive/pieces");
    for (path, is) in tree(&pieces(two.desk.drive.path())) {
        if first.contains(path.file_stem().unwrap().to_str().unwrap()) {
            let to = pieces(other.path()).join(path);
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::write(to, is).unwrap();
        }
    }
    let item = two.remove(&two.ids[0]);
    two.erase(&item.id);
    // It's only said of the one that had it.
    let left = |id: &str| {
        let places = workspace.places().unwrap();
        places
            .iter()
            .find(|place| place.id == id)
            .unwrap()
            .left
            .pieces
    };
    assert_eq!((left(&two.place), left(&place)), (first.len(), 0));
    let away = other.path().with_extension("away");
    fs::rename(other.path(), &away).unwrap();
    two.check_only(1);
    assert!(two.pieces().is_disjoint(&first));
    fs::rename(&away, other.path()).unwrap();
    assert_eq!(tree(&pieces(other.path())).len(), first.len());
    let checked = workspace.check_place(&place).unwrap();
    assert!(checked.done && checked.unknown == 0);
    assert!(tree(&pieces(other.path())).is_empty());
}

impl Two {
    fn check_only(&self, batches: usize) {
        let checked = self.desk.workspace().check_place(&self.place).unwrap();
        assert_eq!((checked.batches, checked.unknown), (batches, 0));
    }
}

/// Without its record, nobody knows the pieces that its own list is in.
#[test]
fn a_record_that_cant_be_read() {
    let two = Two::new();
    let id = &two.ids[0];
    let batch = two.journal().join("bundles").join(id).join("batches/1");
    let record = batch.join("batch.json");
    let was = fs::read(&record).unwrap();
    let is: Value = serde_json::from_slice(&was).unwrap();
    let lists = is["lists"].as_array().unwrap().len();
    // That can be over in a moment, so nothing happens yet.
    fs::remove_file(&record).unwrap();
    fs::create_dir(&record).unwrap();
    let workspace = two.desk.workspace();
    let bundles = Bundles::new(two.journal(), &workspace);
    assert_eq!(
        bundles.remove(id).unwrap_err().to_string(),
        "workspace_failed"
    );
    assert!(batch.is_dir());
    fs::remove_dir(&record).unwrap();
    fs::write(&record, &was[1..]).unwrap();
    let item = two.remove(id);
    two.erase(&item.id);
    let checked = workspace.check_place(&two.place).unwrap();
    assert_eq!((checked.batches, checked.unknown), (1, lists));
}

#[test]
fn what_was_brought_in_stays() {
    let two = Two::new();
    let workspace = two.desk.workspace();
    let bundles = Bundles::new(two.journal(), &workspace);
    let file = bundles.parts(&two.ids[0]).unwrap().parts[0].file;
    let staged = bundles.import(&two.ids[0], file).unwrap();
    let item = two.remove(&two.ids[0]);
    two.erase(&item.id);
    two.check(1);
    let imports = bundles.imports().unwrap();
    assert_eq!(imports.len(), 1);
    assert_eq!(imports[0].id, staged.import_id);
    assert_eq!(imports[0].from, Some((two.ids[0].clone(), file)));
    // And the other way around.
    let file = bundles.parts(&two.ids[1]).unwrap().parts[0].file;
    let staged = bundles.import(&two.ids[1], file).unwrap();
    fs::remove_dir_all(two.journal().join("imports").join(staged.import_id)).unwrap();
    two.check(1);
}

#[test]
fn what_cant_be_removed() {
    let two = Two::new();
    let workspace = two.desk.workspace();
    let bundles = Bundles::new(two.journal(), &workspace);
    let ask = |id: &str| bundles.remove(id).unwrap_err().to_string();
    assert_eq!(ask("0".repeat(32).as_str()), "no_such_bundle");
    assert_eq!(ask("../places"), "no_such_bundle");
    // One that isn't saved is stopped, and not removed.
    let source = tempfile::tempdir().unwrap();
    fs::write(source.path().join("c.txt"), "c").unwrap();
    let given = [source.path().to_path_buf()];
    let listed = workspace.add(&given, None, false).unwrap().id;
    assert_eq!(ask(&listed), "no_such_bundle");
    // Someone's at work.
    let lease = two.journal().join("bundles/.workspace/lease");
    let options = solstone_core_journal_io::lease::LeaseOptions::default();
    let held = solstone_core_journal_io::lease::acquire_file_lease(lease, options).unwrap();
    assert!(held.is_some());
    assert_eq!(ask(&two.ids[0]), "busy");
    drop(held);
    assert_eq!(workspace.saved_bundles().unwrap().saved.len(), 2);
}
