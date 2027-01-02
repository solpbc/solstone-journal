// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The work that nobody waits for: what was asked for is written down, and
//! then it's all done.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use solstone_core_bundles::{
    Ask, Disks, DriveKind, Handed, KEPT_FAILING, Pause, Rest, Step, ThisComputer, Todo, Wait,
    WorkError, Workspace, new_id,
};
use solstone_core_bundles_journal::{Bundles, Tools, is_work_left, work};
use solstone_core_bundles_search::{Query, Search};
use solstone_core_import::trash_kinds::with_kinds;
use solstone_core_journal_io::lease::{LeaseOptions, acquire_file_lease};
use solstone_core_journal_io::{LockOptions, hold_lock};
use solstone_core_removals::{Action, Entry, Event, OperationId, RECORD_DIR, Surface};

use crate::kit::{Another, Desk, Plenty, calendar};

impl Desk {
    fn ask(&self, ask: Ask) {
        self.workspace().ask(&ask).unwrap();
    }

    /// Does all there is to do, as the background work does.
    fn work(&self) {
        let tools = Tools {
            room: &Plenty,
            disks: &Another,
            recovery: &Another,
        };
        work(self.journal.path(), &tools, Arc::default()).unwrap();
        assert!(self.workspace().asks().unwrap().is_empty());
        assert_eq!(self.todo(), []);
    }

    fn todo(&self) -> Vec<Todo> {
        let (workspace, stop) = (self.workspace(), AtomicBool::new(false));
        let search = Search::new(self.journal.path(), &Plenty, &stop);
        let facts = workspace.facts().unwrap();
        let bundles = Bundles::new(self.journal.path(), &workspace);
        bundles.todo(&facts, search).unwrap()
    }

    fn pick_drive(&self) -> String {
        self.ask(Ask::Place {
            folder: self.drive.path().into(),
            kind: DriveKind::External,
            volume: None,
            number: 1,
            typed: None,
            joins: false,
        });
        self.work();
        let ended = self.workspace().place_ended().unwrap();
        assert_eq!((ended.code, ended.number), (None, Some(1)));
        let places = self.workspace().places().unwrap();
        assert_eq!(places.len(), 1);
        places[0].id.clone()
    }

    fn hand_over(&self, replaces: Option<String>) -> String {
        let id = new_id().unwrap();
        self.ask(Ask::TakeOn(Handed {
            id: id.clone(),
            paths: vec![self.source.path().into()],
            name: Some("ours".into()),
            replaces,
            ..Handed::default()
        }));
        id
    }

    fn saved(&self) -> Vec<String> {
        let saved = self.workspace().saved_bundles().unwrap().saved;
        saved.into_iter().map(|saved| saved.id).collect()
    }

    fn rest(&self, id: &str) -> Rest {
        let bundle = self.workspace().show(id).unwrap();
        bundle.saving.map_or(bundle.rest, |saving| saving.rest)
    }
}

/// Nobody knows where a drive was while the journal was off. That's enough for
/// the work to begin, and once it's done nothing is left.
#[test]
fn a_look_at_the_drive_is_work() {
    let (desk, id) = Desk::with(&[("a.txt", b"a")]);
    desk.save(&id);
    desk.work();
    let journal = desk.journal.path();
    let look = || {
        let workspace = Workspace::new(journal, &Plenty, Arc::default());
        let workspace = workspace.with_places(&ThisComputer, &Another);
        workspace.look_for_drives().unwrap();
    };
    for _ in 0..2 {
        look();
        assert!(!is_work_left(journal, false));
        assert!(is_work_left(journal, true));
        // It wasn't done yet.
        assert!(is_work_left(journal, false));
    }
    // And not when nobody could write down that it was.
    let looked_for = journal.join("bundles/.workspace/looked_for.json");
    fs::remove_file(&looked_for).unwrap();
    fs::create_dir(&looked_for).unwrap();
    assert!(!is_work_left(journal, false));
}

/// From picking a drive to finding a word, and nobody does anything but ask.
#[test]
fn from_asking_to_finding() {
    let desk = Desk::new();
    desk.put("letter.txt", "about the ferry");
    desk.put("dates.ics", calendar("Lunch"));
    let id = desk.hand_over(None);
    // Without a drive it's only listed.
    desk.work();
    assert_eq!(desk.rest(&id), Rest::Listed);
    let place = desk.pick_drive();
    assert_eq!(desk.saved(), std::slice::from_ref(&id));
    let parts = desk.parts(&id);
    assert_eq!(parts.parts.len(), 1);

    // It's there to be found, so nobody has to wait for the first search.
    let files = std::fs::read_dir(desk.journal.path().join("indexer/bundles")).unwrap();
    let names = files.map(|file| file.unwrap().file_name().into_string().unwrap());
    assert_eq!(names.collect::<Vec<_>>(), [format!("{id}-1.sqlite")]);
    let stop = AtomicBool::new(false);
    let search = Search::new(desk.journal.path(), &Plenty, &stop);
    let query = Query {
        words: "ferry".into(),
        limit: 10,
        ..Query::default()
    };
    assert_eq!(search.find(&query).unwrap().hits.len(), 1);

    let file = parts.parts[0].file;
    let bundle = id.clone();
    desk.ask(Ask::Import { bundle, file });
    desk.ask(Ask::Check { place });
    desk.work();
    let workspace = desk.workspace();
    let bundles = Bundles::new(desk.journal.path(), &workspace);
    let imports = bundles.imports().unwrap();
    assert_eq!(imports.len(), 1);
    assert_eq!(imports[0].from, Some((id.clone(), file)));
    assert_eq!(bundles.wanted_imports().unwrap(), []);
    assert_eq!(workspace.ended(&id), None);
}

/// What can't be done is said, and everything else goes on.
#[test]
fn what_cant_be_done_holds_nothing_up() {
    let desk = Desk::new();
    desk.put("letter.txt", "a");
    let gone = new_id().unwrap();
    desk.ask(Ask::TakeOn(Handed {
        id: gone.clone(),
        paths: vec![desk.source.path().join("no")],
        ..Handed::default()
    }));
    let nowhere = new_id().unwrap();
    desk.ask(Ask::GoOn {
        bundle: nowhere.clone(),
        without: None,
    });
    // That it isn't there is what this one wants.
    let stopped = new_id().unwrap();
    desk.ask(Ask::Stop {
        bundle: stopped.clone(),
    });
    let id = desk.hand_over(None);
    desk.pick_drive();
    assert_eq!(desk.saved(), std::slice::from_ref(&id));
    let code = |id: &str| {
        desk.workspace()
            .ended(id)
            .map(|ended| (ended.ask, ended.code))
    };
    let said = |ask: &str, error: WorkError| Some((ask.to_owned(), Some(error.to_string())));
    assert_eq!(code(&gone), said("take_on", WorkError::SourceNotThere));
    assert_eq!(code(&nowhere), said("go_on", WorkError::NoSuchBundle));
    assert_eq!(code(&stopped), None);
    desk.workspace().seen(&gone).unwrap();
    assert_eq!(code(&gone), None);

    // A file that isn't there isn't wanted forever.
    let bundle = id.clone();
    desk.ask(Ask::Import { bundle, file: 999 });
    desk.work();
    assert_eq!(code(&id), said("import", WorkError::NoSuchFile));
}

/// Starting over that can't be done leaves the one that's there alone, and
/// both of them say so.
#[test]
fn starting_over_from_nothing() {
    let desk = Desk::new();
    desk.put("letter.txt", "a");
    let old = desk.hand_over(None);
    desk.work();
    let new = new_id().unwrap();
    desk.ask(Ask::TakeOn(Handed {
        id: new.clone(),
        paths: vec![desk.source.path().join("no")],
        replaces: Some(old.clone()),
        ..Handed::default()
    }));
    desk.work();
    assert_eq!(desk.rest(&old), Rest::Listed);
    let ended = |id: &str| desk.workspace().ended(id).unwrap();
    let code = Some(WorkError::SourceNotThere.to_string());
    assert_eq!(
        (ended(&old).code, ended(&old).instead),
        (code.clone(), None)
    );
    assert_eq!(
        (ended(&new).code, ended(&new).instead),
        (code, Some(old.clone()))
    );

    // When it can be, the old one goes, and nothing is left to say.
    let new = desk.hand_over(Some(old.clone()));
    desk.work();
    assert_eq!(desk.rest(&new), Rest::Listed);
    assert!(desk.workspace().show(&old).is_err());
    assert_eq!(desk.workspace().ended(&old), None);
}

/// Imported, taken out again and imported once more, all on one day.
#[test]
fn the_same_import_again() {
    let desk = Desk::new();
    desk.put("dates.ics", calendar("Lunch"));
    let id = desk.hand_over(None);
    desk.pick_drive();
    let file = desk.parts(&id).parts[0].file;
    let imported = || {
        desk.ask(Ask::Import {
            bundle: id.clone(),
            file,
        });
        desk.work();
        let workspace = desk.workspace();
        let imports = Bundles::new(desk.journal.path(), &workspace).imports();
        imports
            .unwrap()
            .into_iter()
            .map(|import| import.id)
            .collect::<Vec<_>>()
    };
    let first = imported();
    assert_eq!(first.len(), 1);
    let folder = desk.journal.path().join("imports").join(&first[0]);
    std::fs::remove_dir_all(folder).unwrap();
    assert_eq!(imported().len(), 1);
}

/// It's moved to the Trash once, whatever is done twice.
#[test]
fn removed_once() {
    let (desk, id) = Desk::with(&[("letter.txt", b"a")]);
    desk.pick_drive();
    assert_eq!(desk.saved(), std::slice::from_ref(&id));
    let item = OperationId::fresh(jiff::Timestamp::now()).to_string();
    let remove = || Ask::Remove {
        bundle: id.clone(),
        item: item.clone(),
        from: serde_json::json!(Surface::Cli),
    };
    desk.ask(remove());
    desk.ask(remove());
    desk.work();
    assert!(desk.saved().is_empty());
    assert_eq!(desk.workspace().ended(&id), None);
    let journal = desk.journal.path();
    assert!(solstone_core_trash::item(journal, &item).unwrap().is_some());
    with_kinds(journal, |kinds| {
        solstone_core_trash::attach(journal, kinds, &item, Action::Recover, Surface::Cli)
    })
    .unwrap();
    assert_eq!(desk.saved(), std::slice::from_ref(&id));
    // The same one again, as if it had been cut off right at its end.
    desk.ask(remove());
    desk.work();
    assert_eq!(desk.saved(), std::slice::from_ref(&id));
}

/// Everything that a removal writes, in the order it does, and it was cut off
/// after each. It's done then, once. And what the owner got back since stays,
/// when the same is asked for again.
#[test]
fn a_removal_cut_off_at_every_step() {
    for step in 0..=5 {
        let (desk, id) = Desk::with(&[("letter.txt", b"a")]);
        desk.pick_drive();
        let journal = desk.journal.path();
        let item = OperationId::fresh(jiff::Timestamp::now()).to_string();
        let remove = || Ask::Remove {
            bundle: id.clone(),
            item: item.clone(),
            from: serde_json::json!(Surface::Cli),
        };
        let history = || {
            let all = solstone_core_removals::history(journal, 100).unwrap();
            let moved = |entry: &&Entry| entry.event == Event::Trashed && entry.operation == item;
            all.entries.iter().filter(moved).count()
        };
        desk.ask(remove());
        desk.work();
        assert_eq!(history(), 1);
        let trashed = journal.join(solstone_core_trash::TRASH_DIR).join(&item);
        let (record, files) = (trashed.join("item.json"), trashed.join("files"));
        // Back to how it was after that step.
        if step < 5 {
            let text = fs::read(&record).unwrap();
            let mut is: serde_json::Value = serde_json::from_slice(&text).unwrap();
            is["state"] = serde_json::json!("detaching");
            is.as_object_mut().unwrap().remove("settled_at");
            fs::write(&record, serde_json::to_vec(&is).unwrap()).unwrap();
        }
        if step < 4 {
            fs::remove_dir_all(journal.join(RECORD_DIR)).unwrap();
        }
        if step < 3 {
            let bundle = format!("bundles/{id}");
            fs::rename(files.join(&bundle), journal.join(&bundle)).unwrap();
            fs::remove_dir_all(&files).unwrap();
        }
        match step {
            0 => fs::remove_dir_all(&trashed).unwrap(),
            1 => fs::remove_file(&record).unwrap(),
            _ => {}
        }
        assert_eq!(desk.saved().is_empty(), step >= 3, "{step}");
        assert_eq!(history(), usize::from(step >= 4), "{step}");

        desk.ask(remove());
        desk.work();
        assert!(desk.saved().is_empty(), "{step}");
        assert_eq!(desk.workspace().ended(&id), None, "{step}");
        assert!(history() > 0, "{step}");
        let back = with_kinds(journal, |kinds| {
            solstone_core_trash::attach(journal, kinds, &item, Action::Recover, Surface::Cli)
        });
        back.unwrap();
        desk.ask(remove());
        desk.work();
        assert_eq!(desk.saved(), std::slice::from_ref(&id), "{step}");
        let found = solstone_core_trash::item(journal, &item).unwrap();
        assert!(found.is_none(), "{step}");
    }
}

/// Whoever holds the lease, or wants it, isn't kept waiting, and nothing that
/// was asked for is lost to them.
#[test]
fn somebody_else_comes_first() {
    let desk = Desk::new();
    desk.put("letter.txt", "a");
    let id = desk.hand_over(None);
    let workspace = desk.journal.path().join("bundles/.workspace");
    for name in ["lease", "wanted"] {
        let hold = acquire_file_lease(workspace.join(name), LeaseOptions::default());
        let hold = hold.unwrap().unwrap();
        std::thread::scope(|scope| {
            let all = scope.spawn(|| desk.work());
            std::thread::sleep(Duration::from_secs(1));
            assert!(!all.is_finished(), "{name}");
            drop(hold);
            all.join().unwrap();
        });
    }
    assert_eq!(desk.rest(&id), Rest::Listed);
    assert_eq!(desk.workspace().ended(&id), None);
}

/// Whoever changes the Trash for a while only holds this up.
#[test]
fn the_trash_is_busy() {
    let (desk, id) = Desk::with(&[("letter.txt", b"a")]);
    desk.pick_drive();
    let item = OperationId::fresh(jiff::Timestamp::now()).to_string();
    desk.ask(Ask::Remove {
        bundle: id.clone(),
        item,
        from: serde_json::json!(Surface::Cli),
    });
    let trash = desk.journal.path().join(solstone_core_trash::TRASH_DIR);
    fs::create_dir_all(&trash).unwrap();
    let wait = LockOptions::default().timeout;
    let (held, holds) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        scope.spawn(move || {
            let lock = hold_lock(trash.join("trash"), LockOptions::default()).unwrap();
            held.send(()).unwrap();
            // Longer than the Trash waits for it.
            std::thread::sleep(wait + Duration::from_secs(2));
            drop(lock);
        });
        holds.recv().unwrap();
        desk.work();
    });
    assert!(desk.saved().is_empty());
    assert_eq!(desk.workspace().ended(&id), None);
}

/// There's only ever one, and it ends when it's asked to.
#[test]
fn one_at_a_time_until_its_asked_to_end() {
    let desk = Desk::new();
    desk.put("letter.txt", "a");
    let id = desk.hand_over(None);
    let only = desk.workspace().only_one_works().unwrap().unwrap();
    let tools = Tools {
        room: &Plenty,
        disks: &Another,
        recovery: &Another,
    };
    let journal = desk.journal.path();
    work(journal, &tools, Arc::default()).unwrap();
    assert_eq!(desk.workspace().asks().unwrap().len(), 1);
    drop(only);

    let busy = acquire_file_lease(
        journal.join("bundles/.workspace/lease"),
        LeaseOptions::default(),
    );
    let (busy, stop) = (busy.unwrap().unwrap(), Arc::new(AtomicBool::new(false)));
    std::thread::scope(|scope| {
        let asked = Arc::clone(&stop);
        let all = scope.spawn(move || {
            let tools = Tools {
                room: &Plenty,
                disks: &Another,
                recovery: &Another,
            };
            work(journal, &tools, asked).unwrap();
        });
        std::thread::sleep(Duration::from_millis(300));
        stop.store(true, Ordering::Relaxed);
        let since = Instant::now();
        all.join().unwrap();
        assert!(since.elapsed() < Duration::from_secs(3));
    });
    drop(busy);
    desk.work();
    assert_eq!(desk.rest(&id), Rest::Listed);
}

/// Something that ends the whole process each time is given up, and then the
/// rest gets done.
#[test]
fn five_ends_in_a_row_and_no_more() {
    let desk = Desk::new();
    desk.put("letter.txt", "a");
    let id = desk.hand_over(None);
    let asked = desk.workspace().asks().unwrap().remove(0);
    let workspace = desk.workspace();
    workspace
        .take_on(match &asked.ask {
            Ask::TakeOn(handed) => handed.clone(),
            _ => unreachable!(),
        })
        .unwrap();
    let list = Todo::List(id.clone());
    let begins = || {
        let far = workspace.how_far(&list);
        workspace.begins(&format!("{list:?}"), far).unwrap()
    };
    // It was asked to end, and that's nobody's fault.
    for _ in 0..8 {
        assert!(begins());
        workspace.was_asked_to_end().unwrap();
    }
    for _ in 0..5 {
        assert!(begins());
    }
    desk.work();
    let code = KEPT_FAILING.to_owned();
    assert_eq!(desk.rest(&id), Rest::Waiting(Wait::Failed { code }));
    // The owner can have it tried again.
    desk.ask(Ask::GoOn {
        bundle: id.clone(),
        without: None,
    });
    desk.work();
    assert_eq!(desk.rest(&id), Rest::Listed);
}

/// A first pick with nothing on it gives way, and our folder there goes.
#[test]
fn a_wrong_pick() {
    let desk = Desk::new();
    desk.put("letter.txt", "a");
    let first = desk.pick_drive();
    let ours = |folder: &std::path::Path| -> PathBuf { folder.join("solstone-archive") };
    assert!(ours(desk.drive.path()).exists());
    let within = std::env::temp_dir().canonicalize().unwrap();
    let other = tempfile::tempdir_in(&within).unwrap();
    let pick = |folder: &std::path::Path, number| {
        desk.ask(Ask::Place {
            folder: folder.into(),
            kind: DriveKind::External,
            volume: None,
            number,
            typed: None,
            joins: false,
        });
        desk.work();
        desk.workspace().place_ended().unwrap().code
    };
    assert_eq!(pick(other.path(), 2), None);
    assert!(!ours(desk.drive.path()).exists());
    assert!(ours(other.path()).exists());
    let places = desk.workspace().places().unwrap();
    assert!(places.len() == 1 && places[0].id != first);

    // With something saved there, it stays.
    let id = desk.hand_over(None);
    desk.work();
    assert_eq!(desk.saved(), [id]);
    let refused = Some(WorkError::PlaceInUse.to_string());
    assert_eq!(pick(desk.drive.path(), 3), refused);
    assert!(!ours(desk.drive.path()).exists());
    assert_eq!(pick(other.path(), 4), None);
    assert_eq!(desk.workspace().places().unwrap().len(), 1);
}

/// The owner says that it's lost while the first piece is on its way there.
struct Losing<'a> {
    desk: &'a Desk,
    place: String,
    is_said: AtomicBool,
    confirmed: AtomicUsize,
}

impl Disks for Losing<'_> {
    fn share(&self, one: &Path, other: &Path) -> Option<bool> {
        Another.share(one, other)
    }

    fn free(&self, folder: &Path) -> io::Result<u64> {
        Another.free(folder)
    }

    fn volumes(&self) -> Vec<PathBuf> {
        Another.volumes()
    }

    fn step(&self, step: Step, path: &Path) -> io::Result<()> {
        let is_piece = path.starts_with(self.desk.drive.path().join("solstone-archive/pieces"));
        if step == Step::Written && is_piece && !self.is_said.swap(true, Ordering::Relaxed) {
            self.desk.ask(Ask::Lost {
                place: self.place.clone(),
                at: "2027-01-02T03:04:05Z".into(),
            });
            std::thread::sleep(Duration::from_secs(1));
        }
        let is_sure = usize::from(step == Step::Confirmed);
        self.confirmed.fetch_add(is_sure, Ordering::Relaxed);
        Ok(())
    }
}

/// Not even the piece that's on its way is finished, since that would take the
/// drive.
#[test]
fn a_running_save_ends_when_its_drive_is_lost() {
    let desk = Desk::new();
    for n in 0..5 {
        desk.put(&format!("{n}.bin"), [n; 100 << 10]);
    }
    let place = desk.pick_drive();
    let id = desk.hand_over(None);
    let disks = Losing {
        desk: &desk,
        place,
        is_said: AtomicBool::new(false),
        confirmed: AtomicUsize::new(0),
    };
    let tools = Tools {
        room: &Plenty,
        disks: &disks,
        recovery: &Another,
    };
    work(desk.journal.path(), &tools, Arc::default()).unwrap();
    assert!(disks.is_said.load(Ordering::Relaxed));
    assert_eq!(disks.confirmed.load(Ordering::Relaxed), 0);
    assert!(desk.workspace().asks().unwrap().is_empty() && desk.saved().is_empty());
    assert_eq!(desk.rest(&id), Rest::Paused(Pause::Stopped));
    assert!(desk.workspace().known_places().unwrap()[0].lost.is_some());
    assert_eq!(desk.todo(), []);
}
