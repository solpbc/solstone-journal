// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! How a run ends, and what the next one makes of it: what it reads again,
//! what the owner said, and whether there is a next one at all.

use super::*;
use solstone_core_bundles::{Handed, Todo, new_id};

/// How often each piece was read.
#[derive(Default)]
struct Reads(RefCell<BTreeMap<PathBuf, usize>>);

impl Reads {
    fn add(&self, step: Step, path: &Path) {
        if step == Step::Read && path.to_string_lossy().contains("pieces") {
            *self.0.borrow_mut().entry(path.into()).or_default() += 1;
        }
    }

    fn of(&self, name: &str) -> usize {
        let reads = self.0.borrow();
        let of = reads.iter().find(|(path, _)| path.ends_with(name));
        of.map_or(0, |(_, reads)| *reads)
    }
}

impl Desk {
    pub(super) fn todo(&self, drives: &dyn Disks) -> Vec<Todo> {
        let workspace = self.workspace(drives);
        let facts = workspace.facts().unwrap();
        workspace.records().unwrap().next(&facts)
    }

    pub(super) fn place_file(&self, place: &str) -> serde_json::Value {
        let places = self.journal.folder.path().join("bundles/places");
        let place = fs::read(places.join(place).with_extension("json")).unwrap();
        serde_json::from_slice(&place).unwrap()
    }
}

fn save(bundle: &str, place: &str) -> Todo {
    Todo::Save {
        bundle: bundle.into(),
        place: place.into(),
    }
}

/// A run that was asked to end leaves the drive in order, and what it read
/// back still counts. One that was cut off can have hurt anything there.
#[test]
fn only_what_was_cut_off_is_read_again() {
    for is_killed in [false, true] {
        everywhere(|at| {
            let steps = Cell::new(0);
            let (desk, drives) = (Desk::new(), Drives::new());
            small_bundle(&desk);
            let place = desk.place(&drives);
            let id = desk.list(&drives);
            let stop = Arc::new(AtomicBool::new(false));
            let acting = drives.at_each(|_, _| {
                steps.set(steps.get() + 1);
                if steps.get() == at {
                    stop.store(true, Ordering::Relaxed);
                    if is_killed {
                        resume_unwind(Box::new(Killed));
                    }
                }
                Ok(())
            });
            let workspace = desk.stopping(&acting, stop.clone());
            let _ = killed(|| workspace.save_to(&id, &place).unwrap());
            let went_by = steps.get() < at;
            if desk.workspace(&drives).show(&id).is_err() {
                return !went_by;
            }
            assert_eq!(desk.todo(&drives), [save(&id, &place)], "{at}");
            let confirmed = confirmed(&desk, &id);
            let between = jiff::Timestamp::now();
            let reads = Reads::default();
            let acting = drives.at_each(|step, path| {
                reads.add(step, path);
                Ok(())
            });
            match desk.workspace(&acting).save_to(&id, &place) {
                Ok(()) => assert_eq!(desk.rests(&drives, &id), None, "{at}"),
                // The journal had it already.
                Err(WorkError::AlreadySaved) => return !went_by,
                Err(error) => panic!("{error} at {at}"),
            }
            for name in &confirmed {
                let times = reads.of(name);
                assert_eq!(times, usize::from(is_killed), "{name} at {at}");
            }
            // It's as old as the oldest look that counts.
            let checked = &desk.place_file(&place)["holds"][&id]["1"]["checked"];
            let checked: jiff::Timestamp = checked.as_str().unwrap().parse().unwrap();
            if !confirmed.is_empty() {
                assert_eq!(checked > between, is_killed, "{at}");
            }
            desk.assert_saved(&drives, &id, &place);
            !went_by
        });
    }
}

/// Every run puts one more piece there, and each is read once.
#[test]
fn ending_soon_reads_nothing_twice() {
    let (desk, drives, reads) = (Desk::new(), Drives::new(), Reads::default());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let acting = drives.at_each(|step, path| {
        reads.add(step, path);
        Ok(())
    });
    let soon = || {
        let soon = Arc::new(AtomicBool::new(true));
        desk.workspace(&acting).ending_with(soon)
    };
    let mut runs = 0;
    while desk.workspace(&drives).show(&id).is_ok() {
        soon().save_to(&id, &place).unwrap();
        runs += 1;
        assert!(runs < 50);
    }
    let pieces = reads.0.borrow().len();
    assert!(runs > 4 && pieces >= runs, "{runs} {pieces}");
    assert!(reads.0.borrow().values().all(|reads| *reads == 1));

    // So does a check.
    reads.0.borrow_mut().clear();
    let mut runs = 1;
    while !soon().check_place(&place).unwrap().done {
        assert_eq!(desk.todo(&drives), [Todo::Check(place.clone())]);
        runs += 1;
    }
    assert_eq!(runs, pieces + 1);
    assert_eq!(reads.0.borrow().len(), pieces);
    assert!(reads.0.borrow().values().all(|reads| *reads == 1));
    assert_eq!(desk.todo(&drives), []);
    desk.assert_saved(&drives, &id, &place);
}

/// What was read after a crash stays read, also when that run ends too.
#[test]
fn after_a_crash_everything_is_read_once() {
    let (desk, drives, reads) = (Desk::new(), Drives::new(), Reads::default());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let confirmed_ = Cell::new(0);
    desk.cut_off(&drives, &id, &place, |step| {
        confirmed_.set(confirmed_.get() + usize::from(step == Step::Confirmed));
        confirmed_.get() == 4
    });
    let old = confirmed(&desk, &id);
    assert_eq!(old.len(), 4);
    let acting = drives.at_each(|step, path| {
        reads.add(step, path);
        Ok(())
    });
    let mut runs = 0;
    while desk.workspace(&drives).show(&id).is_ok() {
        let soon = Arc::new(AtomicBool::new(true));
        let workspace = desk.workspace(&acting).ending_with(soon);
        workspace.save_to(&id, &place).unwrap();
        runs += 1;
        assert!(runs < 50);
    }
    assert!(runs > 4, "{runs}");
    for name in old {
        assert_eq!(reads.of(&name), 1, "{name}");
    }
    desk.assert_saved(&drives, &id, &place);
}

/// Two that can't be read, and what the owner said to that.
fn two_missing(desk: &Desk, drives: &Drives) -> (String, String, String) {
    desk.put("a.txt", "a");
    desk.put("b.txt", "b");
    desk.put("z.txt", "z");
    let place = desk.place(drives);
    let id = desk.list(drives);
    for name in ["b.txt", "z.txt"] {
        fs::remove_file(desk.source.path().join(name)).unwrap();
    }
    let waits = Some(Rest::Waiting(Wait::CouldNotRead));
    assert_eq!(desk.save(drives, &id, &place), waits);
    assert_eq!(desk.todo(drives), []);
    let yes = desk.yes(drives, &id);
    (place, id, yes)
}

#[test]
fn a_yes_outlives_a_crash() {
    everywhere(|at| {
        let steps = Cell::new(0);
        let (desk, drives) = (Desk::new(), Drives::new());
        let (place, id, yes) = two_missing(&desk, &drives);
        desk.workspace(&drives).go_on(&id, Some(&yes)).unwrap();
        assert_eq!(desk.todo(&drives), [save(&id, &place)]);
        let acting = drives.at_each(|_, _| {
            steps.set(steps.get() + 1);
            if steps.get() == at {
                resume_unwind(Box::new(Killed));
            }
            Ok(())
        });
        let done = killed(|| desk.workspace(&acting).save_to(&id, &place).unwrap());
        if desk.workspace(&drives).show(&id).is_ok() {
            match desk.workspace(&drives).save_to(&id, &place) {
                Ok(()) | Err(WorkError::AlreadySaved) => {}
                Err(error) => panic!("{error} at {at}"),
            }
        }
        let saved = desk.saved(&drives, &id);
        assert_eq!((saved.files, saved.not_saved), (1, 2), "{at}");
        done.is_none()
    });
}

#[test]
fn going_on_is_only_for_what_was_shown() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let (place, id, yes) = two_missing(&desk, &drives);
    let workspace = desk.workspace(&drives);
    let saving = || workspace.show(&id).unwrap().saving.unwrap();
    let before = saving();
    workspace.go_on(&id, Some("another")).unwrap();
    assert_eq!(saving(), before);
    // Trying again is no yes.
    workspace.go_on(&id, None).unwrap();
    assert_eq!(desk.todo(&drives), [save(&id, &place)]);
    workspace.save_to(&id, &place).unwrap();
    assert_eq!(saving().rest, Rest::Waiting(Wait::CouldNotRead));
    // It's for one run. This one ends because something else is missing now.
    desk.put("b.txt", "b");
    workspace.go_on(&id, None).unwrap();
    workspace.save_to(&id, &place).unwrap();
    workspace.go_on(&id, Some(&yes)).unwrap();
    assert_eq!(saving().agreed, None);
    assert_eq!(saving().rest, Rest::Waiting(Wait::CouldNotRead));
    assert!(matches!(
        workspace.go_on(&new_id().unwrap(), None),
        Err(WorkError::NoSuchBundle)
    ));
}

/// Nothing goes wrong without a word, and nothing is tried over and over.
#[test]
fn whatever_goes_wrong_is_written_down() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    let workspace = desk.workspace(&drives);
    let key = desk.journal.key.take();
    let refused = workspace.save_to(&id, &place);
    assert!(matches!(refused, Err(WorkError::KeyNotConfirmed)));
    let code = WorkError::KeyNotConfirmed.to_string();
    let failed = Rest::Waiting(Wait::Failed { code: code.clone() });
    assert_eq!(desk.rests(&drives, &id), Some(failed));
    assert_eq!(desk.todo(&drives), []);
    desk.journal.key.replace(key.clone());
    assert_eq!(desk.todo(&drives), []);
    workspace.go_on(&id, None).unwrap();
    assert_eq!(desk.save(&drives, &id, &place), None);

    // The same for a check.
    workspace.want_check(&place).unwrap();
    assert_eq!(desk.todo(&drives), [Todo::Check(place.clone())]);
    desk.journal.key.take();
    let refused = workspace.check_place(&place);
    assert!(matches!(refused, Err(WorkError::KeyNotConfirmed)));
    let checks = &desk.place_file(&place)["checks"];
    assert_eq!(checks["code"], code);
    assert!(checks["ended"].is_string() && checks["wanted"].is_null());
    assert_eq!(desk.todo(&drives), []);
    desk.journal.key.replace(key);
    workspace.want_check(&place).unwrap();
    assert!(workspace.check_place(&place).unwrap().done);
    let checks = &desk.place_file(&place)["checks"];
    assert!(checks["whole"].is_string() && checks["code"].is_null());

    // And the owner can have it stop.
    workspace.want_check(&place).unwrap();
    workspace.stop_check(&place).unwrap();
    let checks = &desk.place_file(&place)["checks"];
    assert!(checks["ended"].is_string() && checks["code"].is_null());
    assert_eq!(desk.todo(&drives), []);
}

/// While a drive is away nobody runs after it. Something has to be mounted.
#[test]
fn a_drive_that_is_away_is_left_alone() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let first = desk.list(&drives);
    assert_eq!(desk.save(&drives, &first, &place), None);
    let second = desk.list(&drives);
    let ours = desk.drive.path();
    let away = ours.with_extension("away");
    fs::rename(ours, &away).unwrap();
    let waits = Some(Rest::Waiting(Wait::PlaceGone));
    assert_eq!(desk.save(&drives, &second, &place), waits);
    let workspace = desk.workspace(&drives);
    let mounts = workspace.mounts().unwrap();
    let gone = workspace.check_place(&place);
    assert!(matches!(gone, Err(WorkError::PlaceGone)));
    assert_eq!(desk.todo(&drives), []);

    fs::rename(&away, ours).unwrap();
    assert_eq!(desk.todo(&drives), []);
    drives.volumes.replace(vec![desk.drive.path().into()]);
    assert_eq!(workspace.mounts().unwrap(), mounts + 1);
    let both = [save(&second, &place), Todo::Check(place.clone())];
    assert_eq!(desk.todo(&drives), both);
    assert_eq!(desk.save(&drives, &second, &place), None);
    assert!(workspace.check_place(&place).unwrap().done);
    // One that goes changes nothing.
    drives.volumes.take();
    assert_eq!(workspace.mounts().unwrap(), mounts + 1);
    drives.volumes.replace(vec![desk.drive.path().into()]);
    assert_eq!(workspace.mounts().unwrap(), mounts + 2);
    assert_eq!(desk.todo(&drives), []);
}

/// What's left of a bundle on a drive that's away waits for it.
#[test]
fn what_is_left_goes_when_the_drive_is_back() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let id = desk.half_a_film(&drives, &place);
    let workspace = desk.workspace(&drives);
    workspace.clear(&id).unwrap();
    assert!(!desk.pieces().is_empty());
    assert_eq!(desk.todo(&drives), [Todo::Tidy(place.clone())]);
    let ours = desk.drive.path().join("solstone-archive");
    let away = desk.drive.path().join("away");
    fs::rename(&ours, &away).unwrap();
    assert!(workspace.tidy_place(&place).is_err());
    assert_eq!(desk.todo(&drives), []);
    fs::rename(&away, &ours).unwrap();
    drives.volumes.replace(vec![desk.drive.path().into()]);
    assert_eq!(desk.todo(&drives), [Todo::Tidy(place.clone())]);
    workspace.tidy_place(&place).unwrap();
    assert!(desk.pieces().is_empty());
    assert_eq!(desk.todo(&drives), []);
}

/// The old one goes only once the new one was taken on.
#[test]
fn one_bundle_instead_of_another() {
    let (desk, drives) = (Desk::new(), Drives::new());
    let place = desk.place(&drives);
    let old = desk.half_a_film(&drives, &place);
    let workspace = desk.workspace(&drives);
    let handed = |replaces: &str| Handed {
        id: new_id().unwrap(),
        paths: vec![desk.source.path().into()],
        replaces: Some(replaces.into()),
        volumes: vec![Some("one".into())],
        ..Handed::default()
    };
    let listed = || {
        let bundles = workspace.list().unwrap();
        bundles
            .into_iter()
            .map(|bundle| bundle.id)
            .collect::<Vec<_>>()
    };
    for (wrong, code) in [
        (
            Handed {
                paths: vec![desk.source.path().join("no")],
                ..handed(&old)
            },
            WorkError::SourceNotThere,
        ),
        (
            Handed {
                volumes: vec![Some("another".into())],
                ..handed(&old)
            },
            WorkError::DriveChanged,
        ),
    ] {
        let refused = workspace.take_on(wrong).unwrap_err();
        assert_eq!(refused.to_string(), code.to_string());
        assert_eq!(listed(), std::slice::from_ref(&old));
    }

    let new = handed(&old);
    workspace.take_on(new.clone()).unwrap();
    assert_eq!(listed(), std::slice::from_ref(&new.id));
    let both = [Todo::Clear(old.clone()), Todo::List(new.id.clone())];
    assert_eq!(desk.todo(&drives), both);
    workspace.clear(&old).unwrap();
    let after = [Todo::List(new.id.clone()), Todo::Tidy(place.clone())];
    assert_eq!(desk.todo(&drives), after);

    // Taken back before the old one is cleared, neither stays.
    let newer = handed(&new.id);
    workspace.take_on(newer.clone()).unwrap();
    workspace.clear(&newer.id).unwrap();
    assert_eq!(listed(), <[String; 0]>::default());
    assert_eq!(desk.todo(&drives), [Todo::Tidy(place.clone())]);

    // One that's saved isn't replaced.
    let id = desk.list(&drives);
    assert_eq!(desk.save(&drives, &id, &place), None);
    let refused = workspace.take_on(handed(&id));
    assert!(matches!(refused, Err(WorkError::AlreadySaved)));
}

/// Off, nothing is done with a drive, and what's on it stays.
#[test]
fn turned_off_and_on() {
    let (desk, drives) = (Desk::new(), Drives::new());
    small_bundle(&desk);
    let place = desk.place(&drives);
    let id = desk.list(&drives);
    assert_eq!(desk.save(&drives, &id, &place), None);
    let second = desk.list(&drives);
    let workspace = desk.workspace(&drives);
    workspace.want_check(&place).unwrap();
    let there = tree(desk.drive.path());
    workspace.turn_off().unwrap();
    assert_eq!(desk.todo(&drives), []);
    same(&there, &tree(desk.drive.path()));
    assert_eq!(desk.place(&drives), place);
    let both = [save(&second, &place), Todo::Check(place.clone())];
    assert_eq!(desk.todo(&drives), both);
}
