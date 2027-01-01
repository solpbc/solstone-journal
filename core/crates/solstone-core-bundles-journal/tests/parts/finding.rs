// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;

use solstone_core_bundles::{Password, Room, Workspace};
use solstone_core_bundles_journal::{Bundles, Why};

use crate::kit::{
    Desk, Plenty, calendar, chatgpt, every_kind, found, gzip, locked_zip_of, sha256, takeout,
    tar_of, zip_of,
};

fn is(path: &str, importer: &str) -> (String, String) {
    (path.to_owned(), importer.to_owned())
}

/// Wherever it is, before it's saved and from the drive.
#[test]
fn an_export_is_found_at_any_depth() {
    let (chats, notes, dates) = (chatgpt(), takeout(), calendar("Lunch"));
    let all: [(&str, &[u8]); 3] = [
        ("chats.zip", &chats),
        ("takeout-1.zip", &notes),
        ("dates.ics", &dates),
    ];
    let packed = zip_of(&[("old/all.tar", &tar_of(&all))]);
    let deep = zip_of(&[("in.zip", &zip_of(&[("all.tar.gz", &gzip(&tar_of(&all)))]))]);
    for (around, name, contents) in [
        ("", "", vec![]),
        ("all.zip > ", "all.zip", zip_of(&all)),
        ("packed.zip > old/all.tar > ", "packed.zip", packed),
        ("deep.zip > in.zip > all.tar.gz > ", "deep.zip", deep),
    ] {
        let desk = Desk::new();
        match name {
            "" => all
                .iter()
                .for_each(|(name, contents)| desk.put(name, contents)),
            name => desk.put(name, contents),
        }
        desk.put("letters/to Ada.txt", "Dear Ada");
        let id = desk.list();
        // A zip with a calendar in it is one that the calendar importer takes,
        // and the others in there are found as well.
        let mut expected = vec![
            is(&format!("{around}chats.zip"), "chatgpt"),
            is(&format!("{around}takeout-1.zip"), "google_takeout"),
        ];
        expected.push(match name {
            "all.zip" => is("all.zip", "ics"),
            _ => is(&format!("{around}dates.ics"), "ics"),
        });
        expected.sort();
        let parts = desk.parts(&id);
        assert_eq!(found(&parts), expected);
        assert_eq!(parts.not_asked.count, 0);
        assert_eq!(desk.asked_again(&id), parts);
        desk.save(&id);
        assert_eq!(desk.asked_again(&id), parts);
        // With the drive away there's still what was found out.
        fs::remove_dir_all(desk.drive.path()).unwrap();
        assert_eq!(desk.parts(&id), parts);
        desk.assert_nothing_taken();
    }
}

/// A save can change the list, so an answer from before it isn't kept.
#[test]
fn an_answer_that_comes_too_late() {
    let (desk, id) = Desk::with(&[("dates.ics", &calendar("Lunch"))]);
    let parts = desk.parts(&id);
    desk.save(&id);
    let _ = fs::remove_file(desk.kept(&id));
    let keep = |was_saved| {
        let kept = desk.workspace().keep_parts(&id, was_saved, &parts);
        (kept.unwrap(), desk.kept(&id).exists())
    };
    assert_eq!(keep(false), (false, false));
    assert_eq!(keep(true), (true, true));
}

/// One of every kind gets the importer that takes it.
#[test]
fn every_kind_of_export() {
    let all = every_kind();
    let desk = Desk::new();
    for (name, contents, _) in &all {
        desk.put(name, contents);
        // Another copy of one that was found isn't another export.
        desk.put(&format!("copies/{name}"), contents);
    }
    let packed: Vec<_> = all.iter().map(|(name, is, _)| (*name, &is[..])).collect();
    desk.put("backup.tar", tar_of(&packed));
    // These end like one, and are none.
    desk.put("plain.zip", zip_of(&[("a.txt", b"a")]));
    desk.put("broken.zip", b"PK\x03\x04 and nothing else");
    desk.put("prices.csv", "milk,2\n");
    desk.put("settings.json", "{}");
    desk.put("page.xml", "<page/>");
    desk.put("._chatgpt.zip", "what a Mac leaves");
    desk.put(".zip", "only an ending");
    let id = desk.list();
    let parts = desk.parts(&id);
    let mut importers: Vec<_> = found(&parts).into_iter().map(|(_, is)| is).collect();
    importers.sort();
    let mut expected: Vec<_> = all.iter().map(|(_, _, is)| *is).collect();
    expected.sort_unstable();
    assert_eq!(importers, expected);
    assert_eq!(parts.not_asked.count, 0);
}

/// An importer took everything with it over this one, twice. The owner hears
/// that nobody knows what it is.
#[test]
fn one_that_ended_everything_is_named() {
    let bad = takeout();
    let (desk, id) = Desk::with(&[("bad.zip", &bad), ("chats.zip", &chatgpt())]);
    for again in [true, true, false] {
        let asks = desk.workspace().asks_about(&sha256(&bad)).unwrap();
        assert_eq!(asks, again);
    }
    let parts = desk.parts(&id);
    assert_eq!(found(&parts), [is("chats.zip", "chatgpt")]);
    assert_eq!(parts.not_asked.count, 1);
    let first = &parts.not_asked.first[0];
    assert_eq!((&*first.path, first.why), ("bad.zip", Why::KeptFailing));
}

/// Some importers take a zip because of one name in it. That can be a stray
/// file in somebody's whole old computer.
#[test]
fn a_stray_file_hides_nothing() {
    let (notes, dates) = (takeout(), calendar("Lunch"));
    let many: Vec<_> = (0..1_100)
        .map(|n| format!("app/data/{n:04}.json"))
        .collect();
    for (stray, importer) in [
        ("mail/invite.ics", "ics"),
        ("Downloads/activities.csv", "strava"),
        ("Downloads/apple_health_export/export.xml", "apple_health"),
    ] {
        let mut all: Vec<(&str, &[u8])> = many.iter().map(|name| (&**name, &b"{}"[..])).collect();
        all.push((stray, if importer == "ics" { &dates } else { b"x" }));
        all.push(("Downloads/takeout-1.zip", &notes));
        let (desk, id) = Desk::with(&[("old laptop.zip", &zip_of(&all))]);
        let parts = desk.parts(&id);
        let expected = [
            is("old laptop.zip", importer),
            is("old laptop.zip > Downloads/takeout-1.zip", "google_takeout"),
        ];
        assert_eq!(found(&parts), expected);
        // Those that nobody was asked about are named, up to a point.
        assert_eq!(parts.not_asked.count, 100);
        assert_eq!(parts.not_asked.first.len(), 100);
        let first = &parts.not_asked.first[0];
        assert_eq!(first.why, Why::TooMany);
        assert_eq!(first.around, ["old laptop.zip"]);
    }
}

/// The importers would read all of it into memory.
#[test]
fn a_huge_list_of_chats_isnt_read() {
    let mut talk = vec![b' '; (64 << 20) + 1];
    talk[..2].copy_from_slice(b"[]");
    let packed = zip_of(&[("conversations.json", &talk)]);
    let (desk, id) = Desk::with(&[
        ("chats.zip", &packed),
        ("conversations.json", &talk),
        ("small.zip", &chatgpt()),
    ]);
    let parts = desk.parts(&id);
    assert_eq!(found(&parts), [is("small.zip", "chatgpt")]);
    let named = parts.not_asked.first.iter();
    let mut named: Vec<_> = named.map(|one| (one.path.as_str(), one.why)).collect();
    named.sort_by_key(|(path, _)| *path);
    let too_big = Why::TooBig;
    // Once for the zip, and once for each list.
    assert_eq!(
        named,
        [
            ("chats.zip", too_big),
            ("conversations.json", too_big),
            ("conversations.json", too_big),
        ]
    );
}

/// What changed since isn't asked about, and the rest is.
#[test]
fn a_file_that_changed_is_named() {
    let inside = zip_of(&[("chats.zip", &chatgpt())]);
    let (desk, id) = Desk::with(&[("a.zip", &inside), ("dates.ics", &calendar("Lunch"))]);
    desk.put("a.zip", "gone");
    let parts = desk.parts(&id);
    assert_eq!(found(&parts), [is("dates.ics", "ics")]);
    let named = parts.not_asked.first.iter().map(|one| one.why);
    assert!(parts.not_asked.count >= 1);
    assert!(named.into_iter().all(|why| why == Why::FileChanged));
    // It can be what it was again.
    desk.put("a.zip", &inside);
    let expected = [is("a.zip > chats.zip", "chatgpt"), is("dates.ics", "ics")];
    assert_eq!(found(&desk.parts(&id)), expected);
}

/// One copy can't be read, and the other one is as good.
#[test]
fn the_same_again_where_it_can_be_read() {
    let chats = chatgpt();
    let first = zip_of(&[("chats.zip", &chats)]);
    let other = zip_of(&[("chats.zip", &chats), ("more.txt", b"more")]);
    let deeper = zip_of(&[("in.zip", &other)]);
    for (second, at) in [
        (&other, "b.zip > chats.zip"),
        (&deeper, "b.zip > in.zip > chats.zip"),
    ] {
        let (desk, id) = Desk::with(&[("a.zip", &first), ("b.zip", second)]);
        desk.put("a.zip", "gone");
        let parts = desk.parts(&id);
        assert_eq!(found(&parts), [is(at, "chatgpt")]);
        let mut named = parts.not_asked.first.iter().map(|one| one.why);
        assert!(named.all(|why| why == Why::FileChanged));
    }
}

/// A disk that was too full isn't for good.
#[test]
fn once_theres_room() {
    struct Little;
    impl Room for Little {
        fn spare(&self) -> std::io::Result<i64> {
            Ok(0)
        }
    }
    let (desk, id) = Desk::with(&[("a.zip", &zip_of(&[("chats.zip", &chatgpt())]))]);
    let workspace = Workspace::new(desk.journal.path(), &Little, Default::default());
    let parts = Bundles::new(desk.journal.path(), &workspace);
    let parts = parts.parts(&id).unwrap();
    assert_eq!(found(&parts), []);
    assert_eq!(parts.not_asked.first[0].why, Why::NoRoom);
    let there = [is("a.zip > chats.zip", "chatgpt")];
    assert_eq!(found(&desk.parts(&id)), there);
    // A worse answer doesn't take the place of a better one.
    let kept = desk.kept(&id);
    let text = fs::read_to_string(&kept).unwrap();
    let old = text.replacen("{\"by\":\"", "{\"by\":\"before ", 1);
    assert_ne!(old, text);
    fs::write(&kept, old).unwrap();
    let parts = Bundles::new(desk.journal.path(), &workspace).parts(&id);
    assert_eq!(found(&parts.unwrap()), there);
}

/// What was listed isn't what was saved then.
#[test]
fn a_file_that_was_saved_as_it_is_now() {
    let (desk, id) = Desk::with(&[("a.zip", &chatgpt()), ("dates.ics", &calendar("Lunch"))]);
    let dates = is("dates.ics", "ics");
    let first = [is("a.zip", "chatgpt"), dates.clone()];
    assert_eq!(found(&desk.parts(&id)), first);
    desk.put("a.zip", takeout());
    desk.save(&id);
    let then = [is("a.zip", "google_takeout"), dates];
    assert_eq!(found(&desk.parts(&id)), then);
}

/// It's gone with its bundle, and a search leaves it alone.
#[test]
fn what_was_found_out_goes_with_the_bundle() {
    let (desk, id) = Desk::with(&[("dates.ics", &calendar("Lunch"))]);
    let workspace = desk.workspace();
    assert!(!desk.kept(&id).exists());
    desk.parts(&id);
    assert!(desk.kept(&id).exists());
    workspace.stop(&id).unwrap();
    assert!(!desk.kept(&id).exists());
    let again = desk.list();
    let parts = desk.parts(&again);
    desk.save(&again);
    let stop = std::sync::atomic::AtomicBool::new(false);
    let search = solstone_core_bundles_search::Search::new(desk.journal.path(), &Plenty, &stop);
    let query = solstone_core_bundles_search::Query {
        words: "dates".to_owned(),
        limit: 10,
        ..Default::default()
    };
    search.find(&query).unwrap();
    assert_eq!(desk.parts(&again), parts);
    // One of an older journal is asked again, when that's possible.
    let kept = fs::read_to_string(desk.kept(&again)).unwrap();
    let older = kept.replace(env!("CARGO_PKG_VERSION"), "0.0.1");
    assert_ne!(kept, older);
    fs::write(desk.kept(&again), &older).unwrap();
    assert_eq!(desk.parts(&again), parts);
    fs::write(desk.kept(&again), &older).unwrap();
    fs::remove_dir_all(desk.drive.path()).unwrap();
    assert_eq!(found(&desk.parts(&again)), found(&parts));
    // Damaged, and nothing to ask.
    fs::write(desk.kept(&again), "{").unwrap();
    let error = solstone_core_bundles_journal::Bundles::new(desk.journal.path(), &workspace)
        .parts(&again)
        .unwrap_err();
    assert_eq!(error.to_string(), "place_gone");
}

/// What's in a locked zip is asked about while its password is there. After
/// that, what was found out stays, also for a newer journal.
#[test]
fn what_is_in_a_locked_zip() {
    let locked = locked_zip_of(
        "open sesame",
        &[("dates.ics", &calendar("Lunch")), ("chats.zip", &chatgpt())],
    );
    let all = [
        is("a.zip > chats.zip", "chatgpt"),
        is("a.zip > dates.ics", "ics"),
    ];
    for (asked_before, save) in [(true, false), (false, true), (false, false)] {
        let desk = Desk::new();
        desk.put("a.zip", &locked);
        let workspace = desk.workspace();
        let zip = [desk.source.path().join("a.zip")];
        let id = workspace.add(&zip, None, false).unwrap().id;
        let typed = Password::new("open sesame".to_owned().into());
        let password = workspace.is_its_password(&id, &typed).unwrap().unwrap();
        let sealed = workspace.seal_password(&password).unwrap();
        workspace.unlock(&id, save, &sealed).unwrap();
        workspace.resume(&id).unwrap();
        if asked_before {
            assert_eq!(found(&desk.parts(&id)), all);
        }
        desk.save(&id);
        let bundles = Bundles::new(desk.journal.path(), &workspace);
        if asked_before {
            let kept = fs::read_to_string(desk.kept(&id)).unwrap();
            let older = kept.replace(env!("CARGO_PKG_VERSION"), "0.0.1");
            assert_ne!(older, kept);
            fs::write(desk.kept(&id), older).unwrap();
        }
        let parts = desk.parts(&id);
        if asked_before || save {
            assert_eq!(found(&parts), all, "{asked_before} {save}");
            assert_eq!(parts.not_asked.count, 0);
        } else {
            assert_eq!(found(&parts), []);
            let why = parts.not_asked.first.iter().map(|one| one.why);
            // The zip itself could have been one too.
            assert_eq!(why.collect::<Vec<_>>(), [Why::NeedsPassword; 3]);
        }
        // It isn't asked again every day.
        let text = fs::read_to_string(desk.kept(&id)).unwrap();
        desk.parts(&id);
        assert_eq!(text, fs::read_to_string(desk.kept(&id)).unwrap());

        let Some(part) = parts.parts.first() else {
            continue;
        };
        let imported = bundles.import(&id, part.file).map(drop);
        let imported = imported.map_err(|error| error.to_string());
        let expected = match save {
            true => Ok(()),
            false => Err("needs_password".to_owned()),
        };
        assert_eq!(imported, expected);
        desk.assert_nothing_taken();
    }
}
