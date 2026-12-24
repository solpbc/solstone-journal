// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bringing everything back when some uploads can't be read, against a
//! scripted restic.

use sha2::{Digest, Sha256};
use solstone_core_backup::archive_activity::OwnedPreparedArchiveOperation;
use solstone_core_backup::archive_admission::ArchiveBudget;
use solstone_core_backup_runtime::{
    DirectReadFinishOwner, UreqHttpTransport, admit_prepared_archive_owned_read_installed,
};
use solstone_core_journal_io::activity::ActivityLease;
use solstone_core_retention::archive_catalog::OffloadFile;

use super::*;
use crate::run::tests::scripted::Archive;
use crate::run::tests::{CURRENT_NOW, CURRENT_REPO, CurrentFixture, TestClock};

const DAY: &str = "20260101";

/// A journal whose recordings are only in its backup.
struct OnlyInBackup {
    fixture: CurrentFixture,
    archive: Archive,
}

fn bytes(recording: usize) -> Vec<u8> {
    format!("recording {recording}").into_bytes()
}

fn key(recording: usize) -> String {
    // The fixture has recordings of its own before 10:00.
    format!("{}0000_001", 10 + recording)
}

fn snapshot(recording: usize) -> String {
    format!("{recording:02}").repeat(32)
}

impl OnlyInBackup {
    /// `new` recordings, then `old` ones that versions through 2.0.41 uploaded.
    fn new(new: usize, old: usize) -> Self {
        let this = Self {
            fixture: CurrentFixture::new(SegmentLayout::Direct),
            archive: Archive::new(),
        };
        this.fixture.save(&[]);
        std::fs::write(&this.fixture.ledger, b"").unwrap();
        for recording in 1..=new + old {
            let file = OffloadFile {
                name: "audio.flac".into(),
                bytes: bytes(recording).len() as u64,
                sha256: format!("{:x}", Sha256::digest(bytes(recording))),
            };
            std::fs::create_dir_all(this.recording(recording)).unwrap();
            let path = format!("/stage/{recording}/{}", file.name);
            this.archive
                .restic
                .store(&snapshot(recording), &[(&path, &bytes(recording))])
                .unwrap();
            if recording > new {
                crate::ledger::v1_sample::append_v1_archive(
                    this.fixture.journal.path(),
                    DAY,
                    "_default",
                    &key(recording),
                    &snapshot(recording)[..8],
                    &[file],
                    recording as u64,
                )
                .unwrap();
                continue;
            }
            let mut stored = serde_json::to_value(&file).unwrap();
            stored["witness_id"] = format!("witness-{recording}").into();
            stored["archive_path"] = path.into();
            stored["processing"] = serde_json::json!({"record": null, "has_analysis_row": true});
            let line = serde_json::json!({
                "event_kind": "offload_archive_v2", "schema_version": 2, "time": recording,
                "day": DAY, "stream": "_default", "segment": key(recording),
                "segment_dir": key(recording), "layout": "direct",
                "journal_id": this.fixture.root.identity().observation_id(),
                "manifest_id": format!("manifest-{recording}"), "repository_id": CURRENT_REPO,
                "snapshot_id": snapshot(recording), "files": [stored],
            });
            solstone_core_journal_io::append_jsonl(&this.fixture.ledger, &line).unwrap();
        }
        this
    }

    fn recording(&self, recording: usize) -> std::path::PathBuf {
        let day = self.fixture.journal.path().join("chronicle").join(DAY);
        day.join(key(recording))
    }

    fn upload(&self, recording: usize) -> std::path::PathBuf {
        let restic = self.archive.restic.program().parent().unwrap();
        restic.join(snapshot(recording)).join("audio.flac")
    }

    fn bring_back(&self) -> (OwnedRestoreRunOutcome, DirectReadFinishOwner) {
        let clock = Arc::new(TestClock { now: CURRENT_NOW });
        let prepared = OwnedPreparedArchiveOperation::prepare(
            Arc::clone(&self.fixture.root),
            ArchiveBudget::new(clock.as_ref()).unwrap(),
            clock,
        )
        .unwrap_or_else(|failure| panic!("preparation: {:?}", failure.reason()));
        let (read, outside) = admit_prepared_archive_owned_read_installed(
            prepared,
            CURRENT_REPO.into(),
            self.archive.restic.program(),
            "test",
            &UreqHttpTransport,
        )
        .unwrap_or_else(|failure| panic!("admission: {:?}", failure.error()))
        .into_parts();
        let now = u64::try_from(CURRENT_NOW).unwrap();
        (restore_owned_all(read, now), outside)
    }

    /// The recordings whose file is here, unchanged.
    fn here(&self) -> Vec<usize> {
        (1..14)
            .filter(|recording| {
                std::fs::read(self.recording(*recording).join("audio.flac"))
                    .is_ok_and(|found| found == bytes(*recording))
            })
            .collect()
    }

    /// Whether the next job may start.
    fn another_may_start(&self) -> bool {
        ActivityLease::try_acquire(Arc::clone(&self.fixture.root)).is_ok()
    }
}

#[test]
fn an_old_upload_that_cannot_be_read_does_not_keep_the_lock() {
    let backup = OnlyInBackup::new(2, 1);
    std::fs::remove_file(backup.upload(3)).unwrap();
    let (outcome, outside) = backup.bring_back();
    assert_eq!(backup.here(), [1, 2], "{:?}", outcome.report());
    let held = outcome.settle_direct().err().expect("a read failed");
    let (read, report) = held
        .release_refused()
        .unwrap_or_else(|held| panic!("the lock is kept: {:?}", held.report()));
    assert_eq!(report.report().files_restored, 2);
    assert!(outside.finish_refused(read).released());
    assert!(backup.another_may_start());
}
