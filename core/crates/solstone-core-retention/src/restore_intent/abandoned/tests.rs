// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use solstone_core_journal_io::JournalRoot;
use solstone_core_journal_io::activity_obligations::observe_obligations;
use solstone_core_journal_io::media::{
    Confirmation, MediaIdentity, PublicationEffect, digest_reader,
};

use super::*;
use crate::door::remove_segments;
use crate::restore_intent::tests::{fixture, receipt};
use crate::{RemovalReason, Target};

const OPERATION: &str = "ffffffffffffffffffffffffffffffff";
const RESTORED: &[u8] = b"restored audio bytes";

fn identity(path: &Path) -> MediaIdentity {
    let metadata = fs::symlink_metadata(path).unwrap();
    MediaIdentity::Unix {
        device: metadata.dev(),
        inode: metadata.ino(),
    }
}

struct Interrupted {
    _temp: tempfile::TempDir,
    journal: PathBuf,
    root: Arc<JournalRoot>,
    segment: PathBuf,
    stage: PathBuf,
    intent: PathBuf,
    target: Target,
}

/// A crash-like drop after staging: the stage holds the unpublished copy and
/// the intent is durable, but nothing was published, recorded or marked.
fn interrupted() -> Interrupted {
    interrupted_with("payload")
}

fn interrupted_with(leaf: &str) -> Interrupted {
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path().to_owned();
    let mut intent = fixture(false);
    let segment = journal.join(intent.locator.relative_segment());
    fs::create_dir_all(&segment).unwrap();
    fs::write(segment.join("other.jsonl"), b"{}\n").unwrap();
    let parent = segment.parent().unwrap().to_owned();
    let stage = parent.join(&intent.stage.stage_name);
    fs::create_dir(&stage).unwrap();
    fs::write(stage.join(leaf), RESTORED).unwrap();
    let root = Arc::new(JournalRoot::open(&journal).unwrap());
    let digest = digest_reader(&mut &RESTORED[..]).unwrap();
    intent.witness.file.bytes = digest.size;
    intent.witness.file.sha256 = digest.sha256;
    intent.destination.root = root.identity().observation_id();
    intent.destination.parent = identity(&parent);
    intent.destination.segment = identity(&segment);
    intent.stage.parent = identity(&parent);
    intent.stage.directory = identity(&stage);
    intent.stage.leaf = identity(&stage.join(leaf));
    intent.stage.leaf_name = leaf.into();
    let intents = journal.join("health/offload/restore-intents");
    fs::create_dir_all(&intents).unwrap();
    let path = intents.join(format!("{OPERATION}.json"));
    fs::write(&path, intent.encode().unwrap()).unwrap();
    let target = intent.locator.target.clone();
    Interrupted {
        _temp: temp,
        journal,
        root,
        segment,
        stage,
        intent: path,
        target,
    }
}

/// The computer restarted, and gave the journal's disk another device number.
fn restart(fixture: &Interrupted) {
    let saved = fs::read_to_string(&fixture.intent).unwrap();
    let before =
        solstone_core_journal_io::saved_place::saved_before_a_restart(&fixture.root, &saved);
    fs::write(&fixture.intent, before).unwrap();
}

fn delete(fixture: &Interrupted) -> crate::Outcome {
    remove_segments(
        &fixture.journal,
        std::slice::from_ref(&fixture.target),
        "2026-10-11T00:00:00Z",
        RemovalReason::OwnerSegmentDelete,
        "fixture",
    )
}

fn recover(fixture: &Interrupted) -> std::io::Result<Vec<AbandonedRestore>> {
    let activity = ActivityLease::try_acquire(Arc::clone(&fixture.root)).unwrap();
    recover_abandoned_restores(&activity, &|| true)
}

#[test]
fn unpublished_restore_is_undone_and_owner_deletion_then_proceeds() {
    // Earlier intents recorded the shared leaf; current ones the dedicated one.
    for (leaf, restarted) in [
        ("payload", false),
        (super::super::RESTORE_DOWNLOAD_LEAF, false),
        (super::super::RESTORE_DOWNLOAD_LEAF, true),
    ] {
        let interrupted = interrupted_with(leaf);
        if restarted {
            restart(&interrupted);
        }
        assert_eq!(
            observe_obligations(&interrupted.root)
                .unwrap()
                .entries()
                .len(),
            2
        );
        // Owner deletion itself recovers the interrupted restore under its lease.
        let removed = delete(&interrupted);
        assert!(removed.targets[0].not_removed.is_empty(), "{removed:?}");
        assert!(!removed.targets[0].removed.is_empty());
        assert!(!interrupted.stage.exists());
        assert!(!interrupted.intent.exists());
        assert!(
            observe_obligations(&interrupted.root)
                .unwrap()
                .entries()
                .is_empty()
        );
    }
}

#[test]
fn exactly_published_restore_is_released_and_deletion_then_proceeds() -> std::io::Result<()> {
    for (linked, restarted) in [(true, false), (false, false), (true, true), (false, true)] {
        let interrupted = interrupted();
        if restarted {
            restart(&interrupted);
        }
        let published = interrupted.segment.join("a.flac");
        if linked {
            // Crash right after the create-only link, before its outcome persisted.
            fs::hard_link(interrupted.stage.join("payload"), &published).unwrap();
        } else {
            fs::write(&published, RESTORED).unwrap();
        }
        let outcome = recover(&interrupted)?;
        assert_eq!(outcome.len(), 1);
        assert_eq!(outcome[0].operation_id.as_deref(), Some(OPERATION));
        assert_eq!(
            outcome[0].outcome,
            Ok(AbandonedRestoreRelease::PublishedExact)
        );
        assert_eq!(fs::read(&published).unwrap(), RESTORED);
        assert!(!interrupted.stage.exists());
        assert!(!interrupted.intent.exists());
        // Nothing was recorded: the ledger and marks were never written.
        assert!(
            !interrupted
                .journal
                .join("health/retention-marks.json")
                .exists()
        );
        let removed = delete(&interrupted);
        assert!(removed.targets[0].not_removed.is_empty(), "{removed:?}");
    }
    Ok(())
}

#[test]
fn mismatched_published_file_is_held_and_never_touched() -> std::io::Result<()> {
    let interrupted = interrupted();
    let published = interrupted.segment.join("a.flac");
    fs::write(&published, b"other content").unwrap();
    let outcome = recover(&interrupted)?;
    assert_eq!(
        outcome[0].outcome,
        Err(AbandonedRestoreHold::PublishedContentMismatch)
    );
    let held = delete(&interrupted);
    assert!(held.targets[0].removed.is_empty());
    assert_eq!(fs::read(&published).unwrap(), b"other content");
    assert_eq!(
        fs::read(interrupted.stage.join("payload")).unwrap(),
        RESTORED
    );
    assert!(interrupted.intent.exists());
    Ok(())
}

/// It found something else of that name, left it alone and noted that nothing
/// was placed. Only its own record and download go. Without the note both stay.
#[test]
fn a_restore_that_placed_nothing_is_undone_beside_another_file() -> std::io::Result<()> {
    for noted in [true, false] {
        for other in ["a file", "a folder", "a link"] {
            let interrupted = interrupted();
            let published = interrupted.segment.join("a.flac");
            let elsewhere = interrupted.segment.join("elsewhere.flac");
            match other {
                "a file" => fs::write(&published, b"other content").unwrap(),
                "a folder" => {
                    fs::create_dir(&published).unwrap();
                    fs::write(published.join("kept"), b"other content").unwrap();
                }
                _ => {
                    // Even one that leads to exactly the same contents.
                    fs::write(&elsewhere, RESTORED).unwrap();
                    std::os::unix::fs::symlink("elsewhere.flac", &published).unwrap();
                }
            }
            if noted {
                let mut intent =
                    RestoreIntent::decode(Ok(&fs::read(&interrupted.intent).unwrap())).unwrap();
                let facts = receipt(
                    &intent,
                    PublicationEffect::Conflict,
                    Confirmation::Unverified,
                );
                intent.record_outcome(&facts).unwrap();
                assert!(intent.no_effect_outcome());
                fs::write(&interrupted.intent, intent.encode().unwrap()).unwrap();
            }
            let outcome = recover(&interrupted)?;
            assert_eq!(outcome.len(), 1);
            assert_eq!(outcome[0].outcome.is_ok(), noted, "{other} {outcome:?}");
            assert_eq!(interrupted.stage.exists(), !noted, "{other}");
            assert_eq!(interrupted.intent.exists(), !noted, "{other}");
            match other {
                "a file" => assert_eq!(fs::read(&published).unwrap(), b"other content"),
                "a folder" => {
                    assert_eq!(fs::read(published.join("kept")).unwrap(), b"other content")
                }
                _ => {
                    assert!(fs::symlink_metadata(&published).unwrap().is_symlink());
                    assert_eq!(fs::read(&elsewhere).unwrap(), RESTORED);
                }
            }
        }
    }
    Ok(())
}

/// The names a record has before it takes its own, as its writer gives them.
fn half_written(interrupted: &Interrupted) -> PathBuf {
    interrupted.intent.with_file_name(".tmp_1_0.tmp")
}

#[test]
fn a_half_written_record_goes_whatever_is_in_it() -> std::io::Result<()> {
    for beside_its_record in [false, true] {
        for contents in ["empty", "cut short", "complete", "linked"] {
            let interrupted = interrupted_with(super::super::RESTORE_DOWNLOAD_LEAF);
            let record = fs::read(&interrupted.intent).unwrap();
            let temporary = half_written(&interrupted);
            match contents {
                "empty" => fs::write(&temporary, b"").unwrap(),
                "cut short" => fs::write(&temporary, &record[..record.len() / 2]).unwrap(),
                "complete" => fs::write(&temporary, &record).unwrap(),
                // A record gets its own name before it loses this one.
                _ => fs::hard_link(&interrupted.intent, &temporary).unwrap(),
            }
            if !beside_its_record {
                fs::remove_file(&interrupted.intent).unwrap();
            }
            let outcome = recover(&interrupted)?;
            assert_eq!(outcome[0].operation_id, None);
            assert!(outcome.iter().all(|one| one.outcome.is_ok()), "{outcome:?}");
            // Its download goes as it would without the temporary file.
            assert_eq!(outcome.len(), 2, "{outcome:?}");
            assert!(!temporary.exists() && !interrupted.stage.exists());
            let left = observe_obligations(&interrupted.root).unwrap();
            assert!(left.entries().is_empty(), "{contents}: {left:?}");
            assert_eq!(
                fs::read(interrupted.segment.join("other.jsonl")).unwrap(),
                b"{}\n"
            );
            let removed = delete(&interrupted);
            assert!(removed.targets[0].not_removed.is_empty(), "{removed:?}");
        }
    }
    Ok(())
}

#[test]
fn what_only_looks_like_a_half_written_record_stays() -> std::io::Result<()> {
    type Leave = fn(&Path);
    let left: [(&str, Leave); 5] = [
        (".tmp_1_0.tmp", |path| fs::create_dir(path).unwrap()),
        (".tmp_1_0.tmp", |path| {
            std::os::unix::fs::symlink("../20261009.jsonl", path).unwrap()
        }),
        ("tmp_1_0.tmp", |path| fs::write(path, b"").unwrap()),
        (".tmp_1_0", |path| fs::write(path, b"").unwrap()),
        ("ffffffffffffffffffffffffffffffff.json.tmp", |path| {
            fs::write(path, b"").unwrap()
        }),
    ];
    for (name, leave) in left {
        let interrupted = interrupted();
        let path = interrupted.intent.with_file_name(name);
        leave(&path);
        let outcome = recover(&interrupted)?;
        let held: Vec<_> = outcome.iter().filter_map(|one| one.outcome.err()).collect();
        assert_eq!(held, [AbandonedRestoreHold::Unreadable], "{name}");
        assert!(fs::symlink_metadata(&path).is_ok(), "{name}");
        assert!(delete(&interrupted).targets[0].removed.is_empty(), "{name}");
    }
    Ok(())
}

/// The clean-up is cut off while it removes one. The next job clears the rest.
#[test]
fn a_half_written_record_moved_aside_by_a_clean_up_that_ended_goes_next_time() {
    use solstone_core_journal_io::media::{MediaPrimitive, run_with_media_hook};
    for cut in [
        MediaPrimitive::AfterRemovalClaim,
        MediaPrimitive::AfterClaimDelete,
    ] {
        let interrupted = interrupted();
        let temporary = half_written(&interrupted);
        fs::write(&temporary, b"cut short").unwrap();
        let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_with_media_hook(
                cut,
                || panic!("the process ended here"),
                || recover(&interrupted),
            )
        }));
        assert!(ended.is_err());
        assert!(!temporary.exists());
        let removed = delete(&interrupted);
        assert!(removed.targets[0].not_removed.is_empty(), "{removed:?}");
        assert!(!removed.targets[0].removed.is_empty());
        let left = observe_obligations(&interrupted.root).unwrap();
        assert!(left.entries().is_empty(), "{left:?}");
    }
}

#[test]
fn nothing_more_is_removed_after_a_stop() {
    let interrupted = interrupted();
    let temporary = half_written(&interrupted);
    fs::write(&temporary, b"").unwrap();
    let day = interrupted.segment.parent().unwrap();
    let download = day.join(format!(".tmp-offload-{}", "e".repeat(32)));
    fs::create_dir(&download).unwrap();
    fs::write(download.join(super::super::RESTORE_DOWNLOAD_LEAF), RESTORED).unwrap();
    let empty = interrupted
        .journal
        .join("health/offload")
        .join(format!(".tmp-offload-{}", "d".repeat(32)));
    fs::create_dir(&empty).unwrap();
    let all = [
        &temporary,
        &interrupted.stage,
        &interrupted.intent,
        &download,
        &empty,
    ];
    // A restore's download goes before its record, each a removal of its own,
    // and neither goes when the stop came while its file was being read.
    for (starts, expected) in [(0, 0), (1, 1), (1, 1), (2, 2), (3, 3), (1, 4)] {
        let activity = ActivityLease::try_acquire(Arc::clone(&interrupted.root)).unwrap();
        let may = std::cell::Cell::<usize>::new(starts);
        recover_abandoned_restores(&activity, &|| {
            let more = may.get() > 0;
            may.set(may.get().saturating_sub(1));
            more
        })
        .unwrap();
        let gone = all.iter().take_while(|path| !path.exists()).count();
        assert_eq!(gone, expected, "{all:?}");
        assert!(all[gone..].iter().all(|path| path.exists()));
    }
    assert!(!recover(&interrupted).unwrap().is_empty());
    let left = observe_obligations(&interrupted.root).unwrap();
    assert!(left.entries().is_empty(), "{left:?}");
}

#[test]
fn nothing_goes_on_a_network_drive() -> std::io::Result<()> {
    let interrupted = interrupted();
    let temporary = half_written(&interrupted);
    fs::write(&temporary, b"").unwrap();
    let outcome = solstone_core_journal_io::media::with_shared_storage(|| recover(&interrupted))?;
    assert!(outcome.is_empty(), "{outcome:?}");
    assert!(temporary.exists() && interrupted.intent.exists() && interrupted.stage.exists());
    Ok(())
}

#[test]
fn a_stage_holding_anything_else_is_held() -> std::io::Result<()> {
    let interrupted = interrupted();
    fs::write(interrupted.stage.join("unexpected"), b"keep").unwrap();
    let outcome = recover(&interrupted)?;
    assert_eq!(outcome[0].outcome, Err(AbandonedRestoreHold::StageChanged));
    assert_eq!(
        fs::read(interrupted.stage.join("payload")).unwrap(),
        RESTORED
    );
    assert_eq!(
        fs::read(interrupted.stage.join("unexpected")).unwrap(),
        b"keep"
    );
    assert!(interrupted.intent.exists());
    // A replaced copy is not the restore's own and is never removed either.
    let interrupted = self::interrupted();
    let original = interrupted.journal.join("original-payload");
    fs::rename(interrupted.stage.join("payload"), &original).unwrap();
    fs::write(interrupted.stage.join("payload"), RESTORED).unwrap();
    let outcome = recover(&interrupted)?;
    assert_eq!(outcome[0].outcome, Err(AbandonedRestoreHold::StageChanged));
    assert!(interrupted.stage.join("payload").exists());
    assert!(interrupted.intent.exists());
    Ok(())
}

/// A restore that ended mid-download, before writing its intent.
fn unrecorded(journal: &Path, relative: &str, leaves: &[&str]) -> PathBuf {
    let stage = journal.join(relative);
    fs::create_dir_all(&stage).unwrap();
    for leaf in leaves {
        fs::write(stage.join(leaf), RESTORED).unwrap();
    }
    stage
}

#[test]
fn download_stage_without_intent_is_recovered_and_deletion_then_proceeds() {
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path();
    let segment = journal.join("chronicle/20261009/camera/120000_60_suffix");
    fs::create_dir_all(&segment).unwrap();
    fs::write(segment.join("other.jsonl"), b"{}\n").unwrap();
    let named = unrecorded(
        journal,
        "chronicle/20261009/camera/.tmp-offload-0123456789abcdef0123456789abcdef",
        &[super::super::RESTORE_DOWNLOAD_LEAF],
    );
    let direct = unrecorded(
        journal,
        "chronicle/20261009/.tmp-offload-fedcba9876543210fedcba9876543210",
        &[super::super::RESTORE_DOWNLOAD_LEAF],
    );
    let root = Arc::new(JournalRoot::open(journal).unwrap());
    // Owner deletion recovers both under its own lease, then proceeds.
    let removed = remove_segments(
        journal,
        &[Target {
            day: "20261009".into(),
            stream: "camera".into(),
            dir: "120000_60_suffix".into(),
        }],
        "2026-10-11T00:00:00Z",
        RemovalReason::OwnerSegmentDelete,
        "fixture",
    );
    assert!(removed.targets[0].not_removed.is_empty(), "{removed:?}");
    assert!(!named.exists() && !direct.exists());
    assert!(observe_obligations(&root).unwrap().entries().is_empty());
}

#[test]
fn any_other_stage_without_intent_is_held_untouched() -> std::io::Result<()> {
    let leaf = super::super::RESTORE_DOWNLOAD_LEAF;
    let readback = crate::archive_approval::READBACK_DOWNLOAD_LEAF;
    for (relative, leaves) in [
        // A shared leaf is also how removal and readback stages look.
        ("chronicle/20261009/.tmp-offload-a", vec!["payload"]),
        ("chronicle/20261009/.tmp-offload-b", vec!["audio.flac"]),
        ("chronicle/20261009/.tmp-offload-c", vec![leaf, "extra"]),
        // The root holds only readback stages, by their own leaf, and offload
        // copies; an older readback stage with the shared leaf, and anything
        // named like a restore or removal, stays held.
        (".tmp-offload-d", vec![leaf]),
        (".tmp-offload-r", vec!["payload"]),
        (".tmp-offload-s", vec![readback, "extra"]),
        (".tmp-offload-u", vec!["audio.flac", "video.webm"]),
        (
            ".tmp-offload-v",
            vec![solstone_core_journal_io::media::REMOVAL_ORIGINAL_LEAF],
        ),
        (
            ".tmp-offload-w",
            vec![solstone_core_journal_io::media::REMOVAL_RECORD_LEAF],
        ),
        ("chronicle/20261009/.tmp-offload-t", vec![readback]),
        // Never inside a segment.
        ("chronicle/20261009/120000_60/.tmp-offload-e", vec![leaf]),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let stage = unrecorded(temp.path(), relative, &leaves);
        let root = Arc::new(JournalRoot::open(temp.path()).unwrap());
        let activity = ActivityLease::try_acquire(Arc::clone(&root)).unwrap();
        assert!(
            recover_abandoned_restores(&activity, &|| true)?.is_empty(),
            "{relative}"
        );
        drop(activity);
        for name in &leaves {
            assert_eq!(fs::read(stage.join(name)).unwrap(), RESTORED, "{relative}");
        }
    }
    Ok(())
}

/// The download may be the one a record names, and that record can't say so.
#[test]
fn a_download_stays_while_any_restore_record_cannot_be_read() -> std::io::Result<()> {
    for (name, bytes) in [
        ("00000000000000000000000000000000.json", &b"cut sh"[..]),
        ("unknown.lock", &b"unknown"[..]),
    ] {
        let interrupted = interrupted();
        let leaf = super::super::RESTORE_DOWNLOAD_LEAF;
        let download = unrecorded(
            &interrupted.journal,
            "chronicle/20261009/.tmp-offload-fedcba9876543210fedcba9876543210",
            &[leaf],
        );
        let record = interrupted.intent.with_file_name(name);
        fs::write(&record, bytes)?;

        let recovered = recover(&interrupted)?;
        assert_eq!(recovered.len(), 2, "{name}");
        for restore in &recovered {
            let expected = if restore.operation_id.as_deref() == Some(OPERATION) {
                Ok(AbandonedRestoreRelease::Undone)
            } else {
                Err(AbandonedRestoreHold::Unreadable)
            };
            assert_eq!(restore.outcome, expected, "{name}");
        }
        assert_eq!(fs::read(download.join(leaf))?, RESTORED, "{name}");
        assert_eq!(fs::read(&record)?, bytes, "{name}");

        // Nothing but that record kept it.
        fs::remove_file(&record)?;
        assert_eq!(recover(&interrupted)?.len(), 1, "{name}");
        assert!(!download.exists(), "{name}");
    }
    Ok(())
}

#[test]
fn a_restored_file_that_cannot_be_read_keeps_its_record() -> std::io::Result<()> {
    let interrupted = interrupted();
    let record = fs::read(&interrupted.intent)?;
    let elsewhere = interrupted.journal.join("elsewhere");
    fs::write(&elsewhere, RESTORED)?;
    std::os::unix::fs::symlink(&elsewhere, interrupted.segment.join("a.flac"))?;
    let recovered = recover(&interrupted)?;
    assert_eq!(recovered.len(), 1);
    assert_eq!(recovered[0].outcome, Err(AbandonedRestoreHold::Native));
    assert_eq!(fs::read(&interrupted.intent)?, record);
    assert_eq!(fs::read(interrupted.stage.join("payload"))?, RESTORED);
    assert_eq!(fs::read(&elsewhere)?, RESTORED);
    Ok(())
}

/// Copying or moving a journal carries its records along. The folders they name
/// are then no longer the ones the restore was writing to.
#[test]
fn a_record_is_held_when_its_journal_or_folder_is_another_one() -> std::io::Result<()> {
    let everywhere = ["a copied journal", "a moved day", "a replaced folder"];
    for (what, restarted) in everywhere.into_iter().flat_map(|w| [(w, false), (w, true)]) {
        let interrupted = interrupted();
        if restarted {
            restart(&interrupted);
        }
        let elsewhere = tempfile::tempdir()?;
        let inside = |path: &Path| path.strip_prefix(&interrupted.journal).unwrap().to_owned();
        let mut journal = interrupted.journal.clone();
        if what == "a replaced folder" {
            fs::rename(&interrupted.segment, elsewhere.path().join("parked"))?;
            fs::create_dir(&interrupted.segment)?;
        } else {
            journal = elsewhere.path().join("journal");
            let intent = journal.join(inside(&interrupted.intent));
            fs::create_dir_all(intent.parent().unwrap())?;
            fs::copy(&interrupted.intent, intent)?;
            if what == "a moved day" {
                fs::rename(
                    interrupted.journal.join("chronicle"),
                    journal.join("chronicle"),
                )?;
            } else {
                fs::create_dir_all(journal.join(inside(&interrupted.segment)))?;
                let stage = journal.join(inside(&interrupted.stage));
                fs::create_dir(&stage)?;
                fs::copy(interrupted.stage.join("payload"), stage.join("payload"))?;
            }
        }
        let intent = journal.join(inside(&interrupted.intent));
        let stage = journal.join(inside(&interrupted.stage));
        let before = (fs::read(&intent)?, fs::metadata(&intent)?.ino());
        let activity =
            ActivityLease::try_acquire(Arc::new(JournalRoot::open(&journal).unwrap())).unwrap();
        let recovered = recover_abandoned_restores(&activity, &|| true)?;
        assert_eq!(recovered.len(), 1, "{what}");
        assert_eq!(recovered[0].operation_id.as_deref(), Some(OPERATION));
        assert_eq!(
            recovered[0].outcome,
            Err(AbandonedRestoreHold::DestinationChanged),
            "{what}"
        );
        let after = (fs::read(&intent)?, fs::metadata(&intent)?.ino());
        assert_eq!(after, before, "{what}");
        assert_eq!(fs::read(stage.join("payload"))?, RESTORED, "{what}");
    }
    Ok(())
}

#[test]
fn empty_stage_without_intent_in_a_restore_location_is_removed() -> std::io::Result<()> {
    let temp = tempfile::tempdir().unwrap();
    let day = unrecorded(temp.path(), "chronicle/20261009/.tmp-offload-f", &[]);
    let stream = unrecorded(temp.path(), "chronicle/20261009/camera/.tmp-offload-g", &[]);
    let segment = unrecorded(
        temp.path(),
        "chronicle/20261009/120000_60/.tmp-offload-h",
        &[],
    );
    let root = Arc::new(JournalRoot::open(temp.path()).unwrap());
    let activity = ActivityLease::try_acquire(Arc::clone(&root)).unwrap();
    assert_eq!(recover_abandoned_restores(&activity, &|| true)?.len(), 2);
    assert!(!day.exists() && !stream.exists());
    // Inside a segment is not where restores stage; it stays held.
    assert!(segment.is_dir());
    Ok(())
}

#[test]
fn empty_metadata_stage_after_intent_removal_is_recovered() -> std::io::Result<()> {
    let temp = tempfile::tempdir().unwrap();
    let empty = unrecorded(temp.path(), "health/offload/.tmp-offload-empty", &[]);
    let retained = unrecorded(
        temp.path(),
        "health/offload/.tmp-offload-retained",
        &[solstone_core_journal_io::media::REMOVAL_ORIGINAL_LEAF],
    );
    let root = Arc::new(JournalRoot::open(temp.path()).unwrap());
    let activity = ActivityLease::try_acquire(Arc::clone(&root)).unwrap();
    assert_eq!(recover_abandoned_restores(&activity, &|| true)?.len(), 1);
    assert!(!empty.exists());
    assert_eq!(
        fs::read(retained.join(solstone_core_journal_io::media::REMOVAL_ORIGINAL_LEAF)).unwrap(),
        RESTORED
    );
    assert!(recover_abandoned_restores(&activity, &|| true)?.is_empty());
    Ok(())
}

#[test]
fn readback_stage_without_intent_at_the_root_is_recovered() -> std::io::Result<()> {
    let temp = tempfile::tempdir().unwrap();
    let readback = unrecorded(
        temp.path(),
        ".tmp-offload-0123456789abcdef0123456789abcdef",
        &[crate::archive_approval::READBACK_DOWNLOAD_LEAF],
    );
    let root = Arc::new(JournalRoot::open(temp.path()).unwrap());
    let activity = ActivityLease::try_acquire(Arc::clone(&root)).unwrap();
    let recovered = recover_abandoned_restores(&activity, &|| true)?;
    assert_eq!(recovered.len(), 1);
    assert_eq!(recovered[0].outcome, Ok(AbandonedRestoreRelease::Undone));
    assert!(!readback.exists());
    assert!(observe_obligations(&root).unwrap().entries().is_empty());
    Ok(())
}

#[test]
fn offload_copy_stage_without_intent_at_the_root_is_recovered() -> std::io::Result<()> {
    let temp = tempfile::tempdir().unwrap();
    let copy = unrecorded(
        temp.path(),
        ".tmp-offload-0123456789abcdef0123456789abcdef",
        &["audio.flac"],
    );
    let root = Arc::new(JournalRoot::open(temp.path()).unwrap());
    let activity = ActivityLease::try_acquire(Arc::clone(&root)).unwrap();
    let recovered = recover_abandoned_restores(&activity, &|| true)?;
    assert_eq!(recovered.len(), 1);
    assert_eq!(recovered[0].outcome, Ok(AbandonedRestoreRelease::Undone));
    assert!(!copy.exists());
    assert!(observe_obligations(&root).unwrap().entries().is_empty());
    Ok(())
}

#[test]
fn held_intent_preserves_its_original_recovery_reservation() -> std::io::Result<()> {
    for leaves in [vec![], vec!["a.flac"]] {
        let interrupted = interrupted();
        fs::write(interrupted.stage.join("unexpected"), b"keep")?;
        let mut intent = RestoreIntent::decode(Ok(&fs::read(&interrupted.intent)?)).unwrap();
        // These decoded observations grant no native admission. Even an
        // unqualified original reservation must survive while its intent does.
        let reservation_name = format!(".tmp-offload-{}", "b".repeat(32));
        let binding = serde_json::json!({"format_version":1,"origin":{
            "format_version":1,"boot_id":"11111111-1111-1111-1111-111111111111",
            "machine_app_id_sha256":"a".repeat(64),
            "root_identity":"native-root-v1:unix:0000000000010306:0000000000000002",
            "canonical_chain":[
                {"name":[],"identity":"native-root-v1:unix:0000000000010306:0000000000000001"},
                {"name":[106,111,117,114,110,97,108],"identity":"native-root-v1:unix:0000000000010306:0000000000000002"}],
            "filesystem":"ext4","storage_topology":"direct-pcie-nvme",
            "filesystem_device":{"major":259,"minor":6},"namespace_device":{"major":259,"minor":0},"partition":1},
            "reservation_name":reservation_name,
            "reservation_identity":{"platform":"unix","device":66310,"inode":3},
            "activity_lock_name":"backup-activity.lock",
            "activity_lock":{"device":66310,"inode":4,"size":0,"modified_seconds":5,
                "modified_nanoseconds":6,"changed_seconds":7,"changed_nanoseconds":8,"mode":33152,"links":1},
            "repository_id":intent.witness.repository_id});
        intent.recovery_binding = Some(serde_json::from_value(binding).unwrap());
        let original_intent = intent.encode().unwrap();
        fs::write(&interrupted.intent, &original_intent)?;
        let reservation = unrecorded(&interrupted.journal, &reservation_name, &leaves);
        let original_identity = identity(&reservation);
        let orphan = unrecorded(&interrupted.journal, ".tmp-offload-unreferenced", &[]);

        let recovered = recover(&interrupted)?;
        assert!(
            recovered
                .iter()
                .any(|result| result.operation_id.as_deref() == Some(OPERATION)
                    && result.outcome == Err(AbandonedRestoreHold::StageChanged))
        );
        assert!(
            reservation.is_dir(),
            "held intent lost its original reservation"
        );
        assert_eq!(identity(&reservation), original_identity);
        assert_eq!(fs::read(&interrupted.intent)?, original_intent);
        for leaf in leaves {
            assert_eq!(fs::read(reservation.join(leaf))?, RESTORED);
        }
        assert!(!orphan.exists(), "unreferenced empty stages still retire");
    }
    Ok(())
}
