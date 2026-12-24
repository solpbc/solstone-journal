// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The offload that runs, admitted to a scripted restic. Only the program the
//! child process runs is a stand-in.

use std::path::Path;
use std::sync::Arc;

use jiff::ZonedDateTime;
use solstone_core_backup::archive_activity::OwnedPreparedArchiveOperation;
use solstone_core_backup::archive_readback::scripted::ScriptedRestic;
use solstone_core_backup_runtime::{
    DirectReadFinishOwner, OwnedAdmittedArchive, UreqHttpTransport,
    admit_prepared_archive_owned_creator_installed, admit_prepared_archive_owned_read_installed,
};
use solstone_core_journal_io::JournalRoot;
use solstone_core_retention::marks::MarkId;
use solstone_core_retention::remove_marked::{
    OwnedReviewedArchiveRun, remove_reviewed_with_owned_archive,
};
use solstone_core_retention::review_context::{check_review_context, read_review_context};

use crate::run::{
    OwnedOffloadPlan, create_owned_planned_offload_offers, prepare_owned_offload_plan,
};

/// What this process holds open in one journal. Other tests open their own.
pub(crate) fn open_handles(journal: &std::path::Path) -> usize {
    std::fs::read_dir("/proc/self/fd")
        .unwrap()
        .filter_map(|entry| std::fs::read_link(entry.ok()?.path()).ok())
        .filter(|target| target.starts_with(journal))
        .count()
}

pub(crate) struct Archive {
    pub restic: ScriptedRestic,
    _folder: tempfile::TempDir,
}

impl Archive {
    pub fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        Self {
            restic: ScriptedRestic::place(folder.path()).unwrap(),
            _folder: folder,
        }
    }

    /// One whose uploads all fail.
    pub fn refusing() -> Self {
        let archive = Self::new();
        archive.restic.fail("backup").unwrap();
        archive
    }

    /// Hold the snapshot `mark` was offered from, with the files as they are.
    pub fn hold_what_was_offered(
        &self,
        mark: &solstone_core_retention::marks::Mark,
        segment: &Path,
    ) {
        let proof = &mark.offload.as_ref().unwrap().proof;
        let bytes: Vec<_> = proof
            .files
            .iter()
            .map(|file| std::fs::read(segment.join(&file.name)).unwrap())
            .collect();
        let files: Vec<_> = proof
            .files
            .iter()
            .zip(&bytes)
            .map(|(file, bytes)| (file.archive_path.as_str(), bytes.as_slice()))
            .collect();
        self.restic.store(&proof.snapshot_id, &files).unwrap();
    }

    pub fn admit(
        &self,
        prepared: OwnedPreparedArchiveOperation,
    ) -> (OwnedAdmittedArchive, DirectReadFinishOwner) {
        admit_prepared_archive_owned_creator_installed(
            prepared,
            self.restic.program(),
            None::<&Path>,
            "test",
            &UreqHttpTransport,
        )
        .unwrap_or_else(|failure| panic!("admission: {:?}", failure.error()))
        .into_parts()
    }

    /// Plan, admit and create, in the order the worker and the command do.
    pub fn plan(
        &self,
        prepared: OwnedPreparedArchiveOperation,
        at: ZonedDateTime,
    ) -> (OwnedOffloadPlan, DirectReadFinishOwner) {
        let inputs = prepare_owned_offload_plan(&prepared, at)
            .unwrap_or_else(|failure| panic!("plan: {:?}", failure.reason()));
        let (admitted, finish) = self.admit(prepared);
        (
            create_owned_planned_offload_offers(admitted, inputs),
            finish,
        )
    }

    /// The owner's yes: read every copy back, then delete the originals.
    pub fn approve(&self, root: &Arc<JournalRoot>, offers: &[MarkId]) -> OwnedReviewedArchiveRun {
        let context = read_review_context(root, offers).unwrap();
        let checked = check_review_context(Arc::clone(root), &context).unwrap();
        let (read, _finish) = admit_prepared_archive_owned_read_installed(
            super::prepare_owned(root, super::CURRENT_NOW),
            super::CURRENT_REPO.into(),
            self.restic.program(),
            "test",
            &UreqHttpTransport,
        )
        .unwrap_or_else(|failure| panic!("admission: {:?}", failure.error()))
        .into_parts();
        let at = super::planner::at();
        remove_reviewed_with_owned_archive(checked, read, at.date(), at.timestamp())
    }

    /// Nothing was uploaded and nothing was read back.
    pub fn assert_no_transfer(&self) {
        let log = self.restic.log();
        assert!(!log.is_empty(), "the script never ran");
        assert!(
            !log.iter()
                .any(|line| line.starts_with("backup") || line.starts_with("dump")),
            "{log:?}"
        );
    }
}

/// The stand-in is one path for as long as one test holds it. Anything else is
/// judged as an owner's backup judges it.
#[test]
fn a_script_is_admitted_only_at_the_path_a_test_holds_and_while_it_holds_it() {
    use super::{CURRENT_NOW, CurrentFixture, prepare_owned};
    use solstone_core_backup::archive_readback::ReadbackError;
    use solstone_core_backup_runtime::ArchiveError;
    use solstone_core_journal_io::paths::SegmentLayout;

    let fixture = CurrentFixture::new(SegmentLayout::Direct);
    let admit = |program: &Path| {
        admit_prepared_archive_owned_creator_installed(
            prepare_owned(&fixture.root, CURRENT_NOW),
            program,
            None::<&Path>,
            "test",
            &UreqHttpTransport,
        )
    };
    let refused = |program: &Path| {
        let failure = admit(program).err().expect("an unheld script is refused");
        assert!(
            matches!(
                failure.error(),
                ArchiveError::ToolUnavailable
                    | ArchiveError::Readback(
                        ReadbackError::ToolUnavailable | ReadbackError::ToolChanged
                    )
            ),
            "{:?}",
            failure.error()
        );
    };
    let archive = Archive::new();
    let held = archive.restic.program().to_owned();
    let copy = held.with_file_name("another");
    assert!(
        std::process::Command::new("cp")
            .args(["-p".as_ref(), held.as_os_str(), copy.as_os_str()])
            .status()
            .unwrap()
            .success()
    );
    refused(&copy);
    assert!(archive.restic.log().is_empty(), "an unheld script ran");
    let creator = admit(&held).unwrap_or_else(|failure| panic!("{:?}", failure.error()));
    let (admitted, _outside) = creator.into_parts();
    admitted.revalidate_local().unwrap();
    // Dropping the harness lets go of the path while its folder stays.
    let Archive { restic, _folder } = archive;
    let ran = restic.log().len();
    drop(restic);
    assert!(admitted.revalidate_local().is_err());
    drop((admitted, _outside));
    refused(&held);
    let log = std::fs::read_to_string(held.with_file_name("log")).unwrap();
    assert_eq!(log.lines().count(), ran, "an unheld script ran");
}
