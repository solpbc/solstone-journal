// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What's left when it all ends in the middle of writing something down.

use std::rc::Rc;

use super::*;
use solstone_core_bundles::{Handed, Todo, at_each_record, new_id};

/// Killed before or after any record is written, and then whoever asked asks
/// again: it ends as it would have without that. Every bundle is there once,
/// and the yes counts.
#[test]
fn killed_at_every_record() {
    everywhere(|at| {
        let (desk, drives) = (Desk::new(), Drives::new());
        for name in ["a.txt", "b.txt", "z.txt"] {
            desk.put(name, name);
        }
        let place = desk.place(&drives);
        let records = Rc::new(Cell::new(0));
        let count = Rc::clone(&records);
        at_each_record(Some(Box::new(move |_| {
            count.set(count.get() + 1);
            if count.get() == at {
                resume_unwind(Box::new(Killed));
            }
        })));
        // What's fine when it was done already.
        let done = |does: &dyn Fn(&Workspace<'_>) -> Result<(), WorkError>| {
            let first = killed(|| does(&desk.workspace(&drives)));
            match first.unwrap_or_else(|| does(&desk.workspace(&drives))) {
                Ok(()) | Err(WorkError::AlreadyListed | WorkError::AlreadySaved) => {}
                Err(error) => panic!("{error} at {at}"),
            }
        };
        let handed = |replaces: Option<&String>| Handed {
            id: new_id().unwrap(),
            paths: vec![desk.source.path().into()],
            replaces: replaces.cloned(),
            ..Handed::default()
        };
        let (wrong, first) = (handed(None), handed(None));
        let id = first.id.clone();
        done(&|workspace| workspace.take_on(wrong.clone()));
        done(&|workspace| match workspace.clear(&wrong.id) {
            Err(WorkError::NoSuchBundle) => Ok(()),
            cleared => cleared,
        });
        done(&|workspace| workspace.take_on(first.clone()));
        done(&|workspace| workspace.resume(&id).map(drop));
        let (left, kept) = (
            desk.source.path().join("b.txt"),
            desk.drive.path().join("b"),
        );
        fs::rename(&left, &kept).unwrap();
        done(&|workspace| workspace.save_to(&id, &place));
        let yes = desk.yes(&drives, &id);
        done(&|workspace| workspace.go_on(&id, Some(&yes)));
        done(&|workspace| workspace.save_to(&id, &place));
        let saved = desk.saved(&drives, &id);
        assert_eq!((saved.files, saved.not_saved), (2, 1), "{at}");

        fs::rename(&kept, &left).unwrap();
        let (old, new) = (handed(None), handed(None));
        let new = Handed {
            replaces: Some(old.id.clone()),
            ..new
        };
        done(&|workspace| workspace.take_on(old.clone()));
        done(&|workspace| workspace.take_on(new.clone()));
        done(&|workspace| match workspace.clear(&old.id) {
            Err(WorkError::NoSuchBundle) => Ok(()),
            cleared => cleared,
        });
        done(&|workspace| workspace.want_check(&place));
        done(&|workspace| workspace.check_place(&place).map(drop));
        done(&|workspace| workspace.want_check(&place));
        done(&|workspace| workspace.stop_check(&place));
        // This one waits for a file, and most of it is there.
        let half = handed(None);
        done(&|workspace| workspace.take_on(half.clone()));
        done(&|workspace| workspace.resume(&half.id).map(drop));
        fs::rename(&left, &kept).unwrap();
        done(&|workspace| workspace.save_to(&half.id, &place));
        assert!(!confirmed(&desk, &half.id).is_empty(), "{at}");

        // It's lost, another one takes its place, and then it's there again.
        let other = tempfile::tempdir_in(desk.drive.path().parent().unwrap()).unwrap();
        let pick = |workspace: &Workspace<'_>, folder: &Path| {
            let chosen = workspace.choose_place(folder, DriveKind::External, None, 1, None, false);
            chosen.map(drop)
        };
        done(&|workspace| workspace.lose_place(&place, "2027-01-02T03:04:05Z"));
        done(&|workspace| pick(workspace, other.path()));
        done(&|workspace| pick(workspace, desk.drive.path()));
        fs::rename(&kept, &left).unwrap();
        done(&|workspace| workspace.save_to(&half.id, &place));
        done(&|workspace| workspace.check_place(&place).map(drop));
        at_each_record(None);
        let checked = desk.check(&drives, &place);
        assert!(checked.done && checked.bad.is_empty(), "{at}");
        assert_eq!(checked.unknown, 0, "{at}");
        assert!(tree(other.path()).is_empty(), "{at}");
        let known = desk.workspace(&drives).known_places().unwrap();
        assert!(known.len() == 1 && known[0].lost.is_none(), "{at}");
        for id in [&id, &half.id] {
            let held = &known[0].holds[id];
            assert!(held.full && !held.stale, "{at}");
        }

        let workspace = desk.workspace(&drives);
        let on_way = workspace.list().unwrap();
        let on_way: Vec<_> = on_way.iter().map(|bundle| &bundle.id).collect();
        assert_eq!(on_way, [&new.id], "{at}");
        assert_eq!(workspace.saved_bundles().unwrap().saved.len(), 2);
        let facts = workspace.facts().unwrap();
        let todo = workspace.records().unwrap().next(&facts);
        assert_eq!(todo, [Todo::List(new.id.clone())], "{at}");
        records.get() >= at
    });
}
