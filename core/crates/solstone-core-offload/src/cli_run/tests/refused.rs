// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A run, and bringing files back, when restic refuses one of their commands.

#![cfg(all(test, feature = "full-tests"))]

use serde_json::json;
use solstone_core_backup_runtime::admit_prepared_archive_owned_read_installed;
use solstone_core_journal_io::paths::SegmentLayout;
use solstone_core_retention::marks::MarkId;

use super::*;
use crate::restore::RestoreResult;
use crate::restore::owned::restore_owned_all;
use crate::run::tests::scripted::Archive;
use crate::run::tests::{CURRENT_NOW, CURRENT_REPO, CurrentFixture, TestClock};
use crate::run::{OFFLOAD_STALL_CONFIRM_FAILED, OFFLOAD_STALL_CONFIRM_TOOL_FAILED};

/// Each file, and what is in it.
const FILES: [(&str, &[u8]); 2] = [("first.webm", b"one"), ("second.webm", b"four")];

/// A journal with two files to offload, and a scripted backup to take them.
struct Offloading {
    fixture: CurrentFixture,
    archive: Archive,
}

impl Offloading {
    fn new() -> Self {
        let fixture = CurrentFixture::new(SegmentLayout::Direct);
        fixture.save(&[]);
        std::fs::write(&fixture.ledger, b"").unwrap();
        fixture.change_config(|config| config["backup"]["offload"]["budget_bytes"] = json!(16));
        Self {
            fixture,
            archive: Archive::new(),
        }
    }

    /// End the `nth` run of `command` with `code`.
    fn refusing(command: &str, nth: usize, code: i32) -> Self {
        let offloading = Self::new();
        offloading.refuse(command, nth, code);
        offloading
    }

    fn refuse(&self, command: &str, nth: usize, code: i32) {
        self.archive
            .restic
            .during(command, nth, &format!("exit {code}"))
            .unwrap();
    }

    /// The commands so far, by name.
    fn commands(&self) -> Vec<String> {
        self.archive
            .restic
            .log()
            .iter()
            .map(|line| line.split(' ').next().unwrap().to_owned())
            .collect()
    }

    fn prepare(&self) -> (OwnedPreparedArchiveOperation, ArchivePreparationCustody) {
        let clock: Arc<dyn Clock + Send + Sync> = Arc::new(TestClock { now: CURRENT_NOW });
        let budget = ArchiveBudget::new(clock.as_ref()).unwrap();
        let (input, custody) =
            OwnedArchivePreparationInput::capture(Arc::clone(&self.fixture.root), budget, clock)
                .unwrap_or_else(|failure| panic!("capture: {:?}", failure.reason()));
        let prepared = input
            .prepare()
            .unwrap_or_else(|failure| panic!("preparation: {:?}", failure.reason()));
        (prepared, custody)
    }

    /// One batch, as the terminal holds and prints it.
    fn run(&self) -> OwnedOffloadCliRun {
        let (prepared, custody) = self.prepare();
        let at = Timestamp::new(CURRENT_NOW, 0).unwrap();
        let readiness =
            prepare_owned_offload_plan(&prepared, solstone_core_time::at_offset(at, Offset::UTC))
                .unwrap_or_else(|failure| panic!("plan: {:?}", failure.reason()));
        let observed = CliObservedEffects::planning(readiness.planning());
        let (custody, observed) = run_prepared_batch(
            prepared,
            readiness,
            custody,
            observed,
            self.archive.restic.program(),
            None,
        );
        OwnedOffloadCliRun::receive(custody, observed, solstone_core_cli_copy::ENGLISH)
    }

    /// Offloaded and approved, so only the backup still has the files.
    fn approved() -> Self {
        let offloading = Self::new();
        assert_eq!(offloading.run().phase(), CliRunPhase::Finished);
        // Where an approval notes what it removed. A running journal has it.
        let health = "chronicle/20260101/health";
        std::fs::create_dir_all(offloading.fixture.journal.path().join(health)).unwrap();
        let approved = offloading
            .archive
            .approve(&offloading.fixture.root, &offloading.offered());
        assert!(approved.refusal().is_none(), "{:?}", approved.refusal());
        assert_eq!(offloading.on_disk(), 0);
        offloading
    }

    fn bring_back(&self) -> RestoreResult {
        let (read, _outside) = admit_prepared_archive_owned_read_installed(
            self.prepare().0,
            CURRENT_REPO.into(),
            self.archive.restic.program(),
            "test",
            &UreqHttpTransport,
        )
        .unwrap_or_else(|failure| panic!("admission: {:?}", failure.error()))
        .into_parts();
        restore_owned_all(read, u64::try_from(CURRENT_NOW).unwrap())
            .report()
            .clone()
    }

    fn offered(&self) -> Vec<MarkId> {
        solstone_core_retention::review_context::load_at_root(&self.fixture.root)
            .unwrap()
            .marks
            .into_keys()
            .collect()
    }

    /// How many of the files this computer has, unchanged.
    fn on_disk(&self) -> usize {
        FILES
            .iter()
            .filter(|(name, bytes)| {
                std::fs::read(self.fixture.segment.join(name)).is_ok_and(|found| found == *bytes)
            })
            .count()
    }
}

fn ended(run: &OwnedOffloadCliRun) -> RunEnd {
    run.end(&RunRecord::default())
}

/// What a run asks restic, in order. The version comes first and is left out.
const OPENS: [&str; 2] = ["cat", "cat"];
const UPLOADS: [&str; 5] = ["cat", "cat", "backup", "cat", "cat"];
const FINDS_A_FILE: [&str; 2] = ["cat", "ls"];
const READS_A_FILE_BACK: [&str; 4] = ["cat", "ls", "dump", "cat"];

/// The page says whether it was adding to the backup or reading it, and a lock
/// is the only refusal of either that it tells apart.
#[test]
fn a_lock_met_anywhere_in_a_run_is_what_it_is_recorded_as() {
    let good = Offloading::new();
    assert_eq!(good.run().phase(), CliRunPhase::Finished);
    assert_eq!(good.offered().len(), 1);
    let commands = [
        &OPENS[..],
        &UPLOADS[..],
        &FINDS_A_FILE.repeat(FILES.len())[..],
        &READS_A_FILE_BACK.repeat(FILES.len())[..],
    ]
    .concat();
    assert_eq!(good.commands()[1..], commands);

    for (index, command) in commands.iter().copied().enumerate() {
        let nth = commands[..=index]
            .iter()
            .filter(|earlier| **earlier == command)
            .count();
        let unnamed = if (OPENS.len()..OPENS.len() + UPLOADS.len()).contains(&index) {
            OFFLOAD_STALL_ARCHIVE_FAILED
        } else {
            OFFLOAD_STALL_CONFIRM_TOOL_FAILED
        };
        let mut said = Vec::new();
        for (code, reason) in [
            (1, unnamed),
            (10, unnamed),
            (11, OFFLOAD_STALL_LOCKED),
            (12, unnamed),
        ] {
            let offloading = Offloading::refusing(command, nth, code);
            let run = offloading.run();
            assert_eq!(
                ended(&run),
                RunEnd::Stalled(reason),
                "{command} {nth} {code}"
            );
            assert_eq!(offloading.archive.restic.ran(command), nth);
            assert!(offloading.offered().is_empty());
            assert_eq!(offloading.on_disk(), FILES.len());
            let (stdout, stderr, exit_code) = run.output();
            assert_ne!(exit_code, 0);
            // The upload's own exit code is printed as it was.
            let stdout = stdout.replace(&format!("Some({code})"), "Some(..)");
            said.push((stdout, stderr.to_owned(), exit_code));
        }
        // The terminal says the same whatever the code.
        said.dedup();
        assert_eq!(said.len(), 1, "{command} {nth}: {said:?}");
    }
}

/// The storage was away before anything was moved, and the owner can open what
/// restic said about it.
#[test]
fn a_run_that_could_not_open_the_backup_keeps_what_was_said() {
    let offloading = Offloading::new();
    let away = "echo 'dial tcp: connect: no route to host' >&2; exit 1";
    offloading.archive.restic.during("cat", 1, away).unwrap();
    let run = offloading.run();
    let mut record = RunRecord::default();
    run.listed(&mut record);
    let journal = offloading.fixture.root.canonical_path();
    let failures = record.write(journal, || CURRENT_NOW, run.end(&record));
    assert!(failures.is_empty(), "{failures:?}");
    let last = solstone_core_backup::get_backup_config(journal).unwrap()["last_offload"].clone();
    assert_eq!(last["reason"], OFFLOAD_STALL_CONFIRM_TOOL_FAILED);
    let said = last["error_text"].as_str().unwrap();
    assert!(said.contains("no route to host"), "{said}");
    assert_eq!(offloading.on_disk(), FILES.len());
}

/// What was read back isn't what was uploaded, so no refusal is behind it.
#[test]
fn a_file_that_reads_back_changed_is_not_a_lock() {
    let offloading = Offloading::new();
    offloading
        .archive
        .restic
        .change_what_is_read_back()
        .unwrap();
    assert_eq!(
        ended(&offloading.run()),
        RunEnd::Stalled(OFFLOAD_STALL_CONFIRM_FAILED)
    );
    assert!(offloading.offered().is_empty());
    assert_eq!(offloading.on_disk(), FILES.len());
}

/// The page shows this sentence, whichever way restic refused.
#[test]
fn a_refused_approval_deletes_nothing_and_says_what_it_said() {
    for command in READS_A_FILE_BACK {
        for code in [1, 10, 11, 12, 124] {
            let offloading = Offloading::new();
            assert_eq!(offloading.run().phase(), CliRunPhase::Finished);
            // The approval asks for the repository once to be admitted.
            let first = if command == "cat" { 2 } else { 1 };
            offloading.refuse(
                command,
                offloading.archive.restic.ran(command) + first,
                code,
            );
            let approval = offloading
                .archive
                .approve(&offloading.fixture.root, &offloading.offered());
            assert!(approval.refusal().is_some(), "{command} {code}");
            assert_eq!(
                approval.approval_readback_error().unwrap().to_string(),
                "the archive read command failed"
            );
            assert_eq!(offloading.on_disk(), FILES.len(), "{command} {code}");
        }
    }
}

/// Restic's own refusals end the run, and nothing is brought back. After a
/// plain failure the storage still answers, so it was one file's, and the other
/// comes back.
#[test]
fn a_file_refused_while_it_is_brought_back_says_what_it_said() {
    for command in READS_A_FILE_BACK {
        let mut said = Vec::new();
        for code in [1, 10, 11, 12, 124] {
            let offloading = Offloading::approved();
            let first = if command == "cat" { 2 } else { 1 };
            offloading.refuse(
                command,
                offloading.archive.restic.ran(command) + first,
                code,
            );
            let report = offloading.bring_back();
            let one_file = code == 1;
            let back = usize::from(one_file);
            assert_eq!(
                (report.files_restored, offloading.on_disk()),
                (back as u64, back),
                "{command} {code}"
            );
            let reason = match code {
                1 => "file_unreadable",
                10 => "repo_missing",
                11 => "locked",
                12 => "auth_failed",
                _ => "timeout",
            };
            assert_eq!(report.reason.as_deref(), Some(reason), "{command} {code}");
            assert_eq!(report.status, "degraded", "{command} {code}");
            assert!(report.error_text.is_some(), "{command} {code}");
            if !one_file {
                said.push((report.details.len(), report.reason_detail));
            }
        }
        // Which one it was changes neither how much was told nor the cause.
        said.dedup();
        assert_eq!(said.len(), 1, "{command}: {said:?}");
    }
    let offloading = Offloading::approved();
    assert_eq!(offloading.bring_back().files_restored, 2);
    assert_eq!(offloading.on_disk(), FILES.len());
}
