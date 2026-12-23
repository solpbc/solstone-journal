// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A record whose last append stopped partway, and what settling makes of it.

use std::ffi::OsStr;
use std::fs;
use std::time::Duration;

use solstone_core_journal_io::locking::acquire_existing_parent_lock_bound;
use solstone_core_retention::archive_catalog::{
    LegacyRestoreFileBinding, OffloadFile, RestoreDisposition, RestoreFileV2,
    codec::{Event, fold_lines},
    read_complete_catalog,
};

use super::*;

const DAY: &str = "20260101";

fn line(event: &Event) -> Vec<u8> {
    let mut bytes = serde_json::to_vec(event).unwrap();
    bytes.push(b'\n');
    bytes
}

fn archived(proof: &OffloadProof) -> Event {
    Event::ArchiveV2 {
        schema_version: 2,
        time: 1,
        day: proof.target.day.clone(),
        stream: proof.target.stream.clone(),
        segment: "010000_001".into(),
        segment_dir: proof.target.dir.clone(),
        layout: proof.layout,
        journal_id: proof.journal_id.clone(),
        manifest_id: proof.manifest_id.clone(),
        repository_id: proof.repository_id.clone(),
        snapshot_id: proof.snapshot_id.clone(),
        files: proof.files.clone(),
    }
}

fn archived_by_an_older_release(segment: &str) -> Event {
    Event::Archive {
        time: 1,
        day: DAY.into(),
        stream: "field".into(),
        segment: segment.into(),
        snapshot_id: "bbbbbbbb".into(),
        files: vec![OffloadFile {
            name: "audio.flac".into(),
            bytes: 7,
            sha256: "c".repeat(64),
        }],
    }
}

fn brought_back(files: impl Iterator<Item = (String, String)>) -> Vec<RestoreFileV2> {
    files
        .map(|(witness_id, name)| RestoreFileV2 {
            witness_id,
            name,
            disposition: RestoreDisposition::Published,
        })
        .collect()
}

struct Case {
    name: &'static str,
    /// The finished lines before it.
    earlier: Vec<u8>,
    /// The line being written, with its newline.
    line: Vec<u8>,
    /// Whether the record keeps the line when only its newline is missing and
    /// its recording isn't on disk.
    kept_whole: bool,
}

/// One append of every kind this record has.
fn cases(f: &Fixture) -> Vec<Case> {
    let proof = f.proof("one", SegmentLayout::Direct);
    let mut earlier = line(&archived(&proof));
    earlier.extend(line(&archived_by_an_older_release("020000_001")));
    let older = fold_lines(DAY, &earlier)
        .segments
        .iter()
        .find(|segment| segment.stream == "field")
        .unwrap()
        .history[0]
        .clone();
    let mut binding = LegacyRestoreBinding {
        adoption_id: "d".repeat(64),
        revision: String::new(),
        target: Target {
            day: DAY.into(),
            stream: "field".into(),
            dir: "020000_001".into(),
        },
        layout: SegmentLayout::Named,
        repository_id: "a".repeat(64),
        snapshot_id: "b".repeat(64),
        files: older
            .files
            .iter()
            .map(|file| LegacyRestoreFileBinding {
                witness_id: file.witness_id.clone(),
                name: file.file.name.clone(),
                bytes: file.file.bytes,
                sha256: file.file.sha256.clone(),
                archive_path: "/archive/audio.flac".into(),
            })
            .collect(),
        legacy_manifest: older,
    };
    binding.revision = binding.canonical_revision().unwrap();
    binding.validate().unwrap();
    let adopted = line(&Event::RestoreBindingV1 {
        schema_version: 1,
        time: 2,
        day: DAY.into(),
        stream: "field".into(),
        segment: "020000_001".into(),
        binding: binding.clone(),
    });
    let case = |name, earlier: &[u8], line, kept_whole| Case {
        name,
        earlier: earlier.to_vec(),
        line,
        kept_whole,
    };
    let two = f.proof("two", SegmentLayout::Direct);
    vec![
        case("archived", &earlier, line(&archived(&two)), true),
        case(
            "archived by an older release",
            &earlier,
            line(&archived_by_an_older_release("030000_001")),
            true,
        ),
        case("adopted", &earlier, adopted.clone(), true),
        case(
            "restored",
            &earlier,
            line(&Event::RestoreV2 {
                schema_version: 2,
                time: 3,
                day: DAY.into(),
                stream: "_default".into(),
                segment: "010000_001".into(),
                operation_id: "restore".into(),
                files: brought_back(
                    proof
                        .files
                        .iter()
                        .map(|file| (file.witness_id.clone(), file.name.clone())),
                ),
            }),
            false,
        ),
        case(
            "restored from an adopted archive",
            &[&earlier[..], &adopted].concat(),
            line(&Event::LegacyRestoreV1 {
                schema_version: 1,
                time: 3,
                day: DAY.into(),
                stream: "field".into(),
                segment: "020000_001".into(),
                segment_dir: "020000_001".into(),
                layout: binding.layout,
                adoption_id: binding.adoption_id.clone(),
                operation_id: "older-restore".into(),
                files: brought_back(
                    binding
                        .files
                        .iter()
                        .map(|file| (file.witness_id.clone(), file.name.clone())),
                ),
            }),
            false,
        ),
        case(
            "restored by an older release",
            &earlier,
            line(&Event::Restore {
                time: 3,
                day: DAY.into(),
                stream: "field".into(),
                segment: "020000_001".into(),
            }),
            false,
        ),
    ]
}

impl Fixture {
    fn hold(&self, bytes: &[u8]) {
        fs::create_dir_all(self.path(DAY).parent().unwrap()).unwrap();
        fs::write(self.path(DAY), bytes).unwrap();
    }

    /// The bytes of every set-aside copy, and nothing else unexpected there.
    fn set_aside(&self) -> Vec<Vec<u8>> {
        let mut copies = Vec::new();
        for entry in fs::read_dir(self.path(DAY).parent().unwrap()).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap().to_owned();
            if name == "ledger.lock" || path == self.path(DAY) {
                continue;
            }
            assert!(
                name.starts_with(&format!("{DAY}.wedged-")) && name.ends_with(".txt"),
                "{name}"
            );
            copies.push(fs::read(path).unwrap());
        }
        copies
    }

    fn assert_reads_as(&self, bytes: &[u8], case: &str) {
        assert_eq!(fs::read(self.path(DAY)).unwrap(), bytes, "{case}");
        let catalog = read_complete_catalog(&self.root).unwrap_or_else(|e| panic!("{case}: {e}"));
        assert_eq!(catalog.days, [fold_lines(DAY, bytes)], "{case}");
    }
}

#[test]
fn a_cut_line_of_any_kind_leaves_the_record_as_it_was_before_or_after_it() {
    for index in 0..cases(&Fixture::new()).len() {
        for cut in ["first byte", "middle", "newline"] {
            let f = Fixture::new();
            let case = cases(&f).remove(index);
            let name = format!("{}, cut at its {cut}", case.name);
            // The case itself is one a finished append leaves.
            f.hold(&[&case.earlier[..], &case.line].concat());
            f.assert_reads_as(&[&case.earlier[..], &case.line].concat(), &name);
            let written = match cut {
                "first byte" => &case.line[..1],
                "middle" => &case.line[..case.line.len() / 2],
                _ => &case.line[..case.line.len() - 1],
            };
            f.hold(&[&case.earlier[..], written].concat());
            assert!(read_complete_catalog(&f.root).is_err(), "{name}");

            settle_unfinished_lines(&f.root);

            if cut == "newline" && case.kept_whole {
                f.assert_reads_as(&[&case.earlier[..], &case.line].concat(), &name);
            } else {
                f.assert_reads_as(&case.earlier, &name);
            }
            assert_eq!(f.set_aside(), [written], "{name}");
            // Settled once: a second look changes nothing.
            let settled = fs::read(f.path(DAY)).unwrap();
            let copies = f.set_aside();
            settle_unfinished_lines(&f.root);
            assert_eq!(fs::read(f.path(DAY)).unwrap(), settled, "{name}");
            assert_eq!(f.set_aside(), copies, "{name}");
        }
    }
}

#[test]
fn a_whole_line_is_kept_only_while_a_file_it_names_is_not_on_disk() {
    const PLACES: [(&str, &[&str]); 3] = [
        ("prefix-010000_001_suffix", &["audio.flac", "z.flac"]),
        ("field/020000_001", &["audio.flac"]),
        ("field/030000_001", &["audio.flac"]),
    ];
    for index in 0..cases(&Fixture::new()).len() {
        for state in ["all there", "one missing", "one shorter"] {
            let f = Fixture::new();
            let case = cases(&f).remove(index);
            for (folder, files) in PLACES {
                let folder = f.temp.path().join("chronicle").join(DAY).join(folder);
                fs::create_dir_all(&folder).unwrap();
                for (at, file) in files.iter().rev().enumerate() {
                    match (at, state) {
                        (0, "one missing") => {}
                        (0, "one shorter") => fs::write(folder.join(file), b"123456").unwrap(),
                        _ => fs::write(folder.join(file), b"1234567").unwrap(),
                    }
                }
            }
            let written = &case.line[..case.line.len() - 1];
            f.hold(&[&case.earlier[..], written].concat());
            settle_unfinished_lines(&f.root);
            let name = format!("{}, {state}", case.name);
            if case.kept_whole && state != "all there" {
                f.assert_reads_as(&[&case.earlier[..], &case.line].concat(), &name);
            } else {
                f.assert_reads_as(&case.earlier, &name);
            }
            assert_eq!(f.set_aside(), [written], "{name}");
        }
    }
}

#[test]
fn a_last_line_that_is_no_known_event_is_set_aside() {
    let tails: [&[u8]; 5] = [
        &[0; 64],
        b"{\"event_kind\":\"something_newer\",\"time\":1}",
        b"{}",
        b"7",
        b"  ",
    ];
    for tail in tails {
        let f = Fixture::new();
        let earlier = cases(&f).remove(0).earlier;
        f.hold(&[&earlier[..], tail].concat());
        settle_unfinished_lines(&f.root);
        f.assert_reads_as(&earlier, "unknown tail");
        assert_eq!(f.set_aside(), [tail]);
    }
}

#[test]
fn a_whole_line_the_day_could_not_hold_is_set_aside() {
    // The same archive twice reads as damage, so finishing it would not help.
    let f = Fixture::new();
    let earlier = line(&archived(&f.proof("one", SegmentLayout::Direct)));
    let again = &earlier[..earlier.len() - 1];
    f.hold(&[&earlier[..], again].concat());
    settle_unfinished_lines(&f.root);
    f.assert_reads_as(&earlier, "a repeated archive");
    assert_eq!(f.set_aside(), [again]);
}

#[test]
fn a_cut_line_that_was_the_only_one_leaves_an_empty_day() {
    let f = Fixture::new();
    f.hold(b"{\"event_kind\":\"off");
    settle_unfinished_lines(&f.root);
    // The day stays: no day at all reads as a record that was lost.
    f.assert_reads_as(b"", "the only line");
    assert_eq!(f.set_aside(), [b"{\"event_kind\":\"off"]);
}

#[test]
fn every_day_is_settled_and_a_damaged_one_keeps_none_of_the_others_waiting() {
    let f = Fixture::new();
    f.hold(b"{torn");
    fs::write(f.path("20251231"), b"{damaged\n{torn").unwrap();
    fs::write(f.path("20260102"), b"{torn").unwrap();
    settle_unfinished_lines(&f.root);
    assert_eq!(fs::read(f.path("20251231")).unwrap(), b"{damaged\n{torn");
    for day in [DAY, "20260102"] {
        assert_eq!(fs::read(f.path(day)).unwrap(), b"", "{day}");
    }
}

#[test]
fn a_damaged_line_that_ends_in_a_newline_goes_on_refusing() {
    let f = Fixture::new();
    let earlier = cases(&f).remove(0).earlier;
    for damage in [&b"{torn\n"[..], b"{torn\n{torn", b"\0\0\0\n"] {
        let bytes = [&earlier[..], damage].concat();
        f.hold(&bytes);
        settle_unfinished_lines(&f.root);
        assert_eq!(fs::read(f.path(DAY)).unwrap(), bytes);
        assert!(f.set_aside().is_empty());
        assert!(read_complete_catalog(&f.root).is_err());
    }
}

#[test]
fn a_record_with_nothing_unfinished_is_left_alone() {
    // No record: nothing is made, not even the folder.
    let f = Fixture::new();
    settle_unfinished_lines(&f.root);
    assert!(fs::read_dir(f.temp.path()).unwrap().next().is_none());
    // A finished one: no lock either.
    f.hold(&cases(&f).remove(0).earlier);
    settle_unfinished_lines(&f.root);
    let folder = fs::read_dir(f.path(DAY).parent().unwrap()).unwrap();
    assert_eq!(folder.count(), 1);
}

#[test]
fn a_record_in_use_is_left_for_the_next_look() {
    let f = Fixture::new();
    f.hold(b"{torn");
    let folder = f.root.canonical_path().join("health").join("offload");
    fs::write(folder.join("ledger.lock"), b"").unwrap();
    let parent = JournalRoot::open(&folder).unwrap();
    let held = acquire_existing_parent_lock_bound(
        &parent,
        OsStr::new("ledger.lock"),
        Duration::ZERO,
        Duration::from_millis(1),
    )
    .unwrap();
    settle_unfinished_lines(&f.root);
    assert_eq!(fs::read(f.path(DAY)).unwrap(), b"{torn");
    assert!(f.set_aside().is_empty());
    drop(held);
    settle_unfinished_lines(&f.root);
    f.assert_reads_as(b"", "once it is free");
}

#[test]
fn a_line_that_cannot_be_copied_aside_is_never_cut() {
    let f = Fixture::new();
    f.hold(b"{torn");
    // Every name the copy could take in the next minute is taken.
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let taken = |second: u64| {
        f.path(DAY)
            .with_file_name(format!("{DAY}.wedged-{second}-cut.txt"))
    };
    for second in now..now + 60 {
        fs::write(taken(second), b"someone else's").unwrap();
    }
    settle_unfinished_lines(&f.root);
    assert_eq!(fs::read(f.path(DAY)).unwrap(), b"{torn");
    assert!(f.set_aside().iter().all(|copy| copy == b"someone else's"));
}

#[cfg(unix)]
mod stops {
    use std::io;
    use std::os::fd::AsFd;
    use std::os::unix::fs::symlink;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use solstone_core_journal_io::{BoundPublicationPrimitive, run_with_bound_publication_fault};

    use super::super::super::unix::{self, Hooks, Point, SyncPoint};
    use super::*;

    /// Writes `1` bytes of its first line, then nothing more.
    struct Stops(usize);
    impl Hooks for Stops {
        fn write(&mut self, file: &mut fs::File, bytes: &[u8]) -> io::Result<usize> {
            io::Write::write(file, &bytes[..self.0])
        }
    }

    #[test]
    fn an_append_that_stopped_partway_stops_no_later_append() {
        let f = Fixture::new();
        let one = f.proof("one", SegmentLayout::Direct);
        let two = f.proof("two", SegmentLayout::Direct);
        append_archive_witness(&f.root, &one, 1).unwrap();
        let before = fs::read(f.path(DAY)).unwrap();
        let stopped = unix::append_archive(&f.root, &two, 2, &mut Stops(19)).unwrap();
        assert!(!stopped.settles());
        // What an owner was left with: every later append is refused.
        assert!(matches!(
            append_archive_witness(&f.root, &two, 3),
            Err(LedgerWriteRefusal::HistoryUnavailable(_))
        ));
        settle_unfinished_lines(&f.root);
        f.assert_reads_as(&before, "a real partial append");
        assert!(append_archive_witness(&f.root, &two, 3).unwrap().settles());
    }

    /// The copy is on disk and the record isn't cut yet.
    struct StopsBeforeTheCut;
    impl Hooks for StopsBeforeTheCut {
        fn checkpoint(&mut self, point: Point) {
            assert_ne!(point, Point::BeforeWrite, "stopped");
        }
    }

    #[test]
    fn a_stop_between_the_copy_and_the_cut_is_finished_by_the_next_look() {
        let f = Fixture::new();
        f.hold(b"{torn");
        let stopped = catch_unwind(AssertUnwindSafe(|| {
            unix::settle(&f.root, DAY, &mut StopsBeforeTheCut)
        }));
        assert!(stopped.is_err());
        assert_eq!(fs::read(f.path(DAY)).unwrap(), b"{torn");
        assert_eq!(f.set_aside(), [b"{torn"]);
        // Within the same second the copy's name is still taken.
        std::thread::sleep(Duration::from_millis(1100));
        settle_unfinished_lines(&f.root);
        f.assert_reads_as(b"", "the next look");
        assert!(f.set_aside().iter().all(|copy| copy == b"{torn"));
    }

    struct FailsToSync(SyncPoint);
    impl Hooks for FailsToSync {
        fn sync(&mut self, file: &impl AsFd, point: SyncPoint) -> io::Result<()> {
            if point == self.0 {
                return Err(io::Error::other("injected"));
            }
            nix::unistd::fsync(file).map_err(io::Error::from)
        }
    }

    #[test]
    fn a_copy_that_may_not_last_leaves_the_record_uncut() {
        let f = Fixture::new();
        f.hold(b"{torn");
        assert!(unix::settle(&f.root, DAY, &mut FailsToSync(SyncPoint::Offload)).is_err());
        assert_eq!(fs::read(f.path(DAY)).unwrap(), b"{torn");
        // The write itself couldn't sync the folder. A second try that does may
        // not say what the first one lost.
        let f = Fixture::new();
        f.hold(b"{torn");
        let (settled, failed) = run_with_bound_publication_fault(
            BoundPublicationPrimitive::ParentSync,
            1,
            nix::errno::Errno::EIO as i32,
            || unix::settle(&f.root, DAY, &mut unix::NoHooks),
        );
        assert!(failed && settled.is_err());
        assert_eq!(fs::read(f.path(DAY)).unwrap(), b"{torn");
    }

    #[test]
    fn a_day_that_is_not_a_plain_file_of_its_own_is_not_followed() {
        for linked in [true, false] {
            let f = Fixture::new();
            f.hold(b"");
            fs::remove_file(f.path(DAY)).unwrap();
            let outside = f.temp.path().join("outside");
            fs::write(&outside, b"{torn").unwrap();
            if linked {
                symlink(&outside, f.path(DAY)).unwrap();
            } else {
                fs::hard_link(&outside, f.path(DAY)).unwrap();
            }
            settle_unfinished_lines(&f.root);
            assert_eq!(fs::read(&outside).unwrap(), b"{torn");
        }
    }
}
