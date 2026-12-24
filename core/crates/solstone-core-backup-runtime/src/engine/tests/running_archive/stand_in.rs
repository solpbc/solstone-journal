// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What an upload and a read on Windows make of how restic ended. A stand-in
//! answers in place of the program that would have been started.

use std::ffi::OsStr;

use solstone_core_backup::SUPPORTED_RESTIC_VERSION;
use solstone_core_backup::archive_readback::{
    ExactArchiveFile, WindowsArchiveExecutor, WindowsArchiveRequest, WindowsExecutionOutput,
};
use solstone_core_journal_io::media::{MediaDirectory, MediaStage};

use super::*;

const SNAPSHOT: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
const NAME: &str = "audio.flac";
const ORIGINAL: &[u8] = b"archive original basename\n";

/// Answers as restic does, but `command` ends with `code`. With `clock` it
/// first uses up the operation's time.
struct StandIn {
    command: &'static str,
    code: i32,
    clock: Option<Arc<SetClock>>,
}

impl StandIn {
    fn answer(&self, request: &WindowsArchiveRequest<'_>) -> WindowsExecutionOutput {
        let asked = ["version", "cat", "backup", "ls", "dump"]
            .into_iter()
            .find(|command| request.argv.iter().any(|argument| argument == command))
            .unwrap();
        let refused = asked == self.command;
        if refused && let Some(clock) = &self.clock {
            clock.set(DEADLINE);
        }
        let stdout = match asked {
            "version" => format!("restic {SUPPORTED_RESTIC_VERSION}\n"),
            "cat" => json!({"version": 2, "id": REPOSITORY_ID}).to_string(),
            "ls" => format!(
                "{}\n{}\n",
                json!({"message_type": "snapshot", "id": SNAPSHOT}),
                json!({"message_type": "node", "name": NAME, "type": "file",
                    "path": format!("/uploaded/{NAME}"), "size": ORIGINAL.len()})
            ),
            _ => String::new(),
        };
        WindowsExecutionOutput {
            returncode: if refused { self.code } else { 0 },
            stdout: stdout.into_bytes(),
            stderr: Vec::new(),
            cleanup: None,
        }
    }
}

impl WindowsArchiveExecutor for StandIn {
    fn run_cancellable(
        &self,
        request: WindowsArchiveRequest<'_>,
        _capture_limit: usize,
    ) -> WindowsExecutionOutput {
        self.answer(&request)
    }

    fn run_dump(
        &self,
        request: WindowsArchiveRequest<'_>,
        _stage: std::fs::File,
        _byte_bound: u64,
    ) -> WindowsExecutionOutput {
        self.answer(&request)
    }
}

/// Upload one file, or read it back, and say why the refused command stopped it.
fn stopped_by(command: &'static str, code: i32, uses_up_the_time: bool) -> ReadbackError {
    let (_journal, root) = fixture();
    let clock = SetClock::new();
    let operation = prepare_with(&root, &clock, &ArchiveCancellation::new());
    let config = operation.configuration();
    let (write, read) = capture_byo_archive_pair(config, config.keys().unwrap().unwrap()).unwrap();
    let stand_in = StandIn {
        command,
        code,
        clock: uses_up_the_time.then(|| Arc::clone(&clock)),
    };
    let admitted = operation
        .bind_archive_creator(capture(write, read))
        .admit(Some(Arc::new(stand_in)));
    let mut creator = match admitted {
        Ok(creator) => creator,
        Err(refusal) => {
            assert_eq!(command, "cat", "{}", refusal.reason());
            return refusal.reason();
        }
    };

    let folder = Path::new("owned");
    fs::create_dir_all(root.canonical_path().join(folder)).unwrap();
    fs::write(root.canonical_path().join(folder).join(NAME), ORIGINAL).unwrap();
    let parent = MediaDirectory::open(Arc::clone(&root), folder).unwrap();
    let stage = || MediaStage::create(Arc::clone(&parent), Arc::clone(creator.activity())).unwrap();
    let digest = parent
        .observe_file(OsStr::new(NAME))
        .unwrap()
        .unwrap()
        .digest;
    let mut media = stage()
        .create_named_target(OsStr::new(NAME))
        .unwrap()
        .copy_from(&parent, OsStr::new(NAME), &digest)
        .unwrap();
    let target = stage().create_target().unwrap();
    let source = media.archive_source().unwrap();
    if command == "backup" {
        return creator.archive_owned(&[source]).err().unwrap().reason;
    }
    let mut read = creator
        .into_read_operation()
        .unwrap_or_else(|refusal| panic!("handover: {}", refusal.reason()));
    if command == "ls" {
        return read
            .discover_owned_snapshot(SNAPSHOT, &source)
            .err()
            .unwrap();
    }
    let file = ExactArchiveFile {
        repository_id: REPOSITORY_ID.into(),
        snapshot_id: SNAPSHOT.into(),
        name: NAME.into(),
        archive_path: format!("/uploaded/{NAME}"),
        bytes: ORIGINAL.len() as u64,
        sha256: digest.sha256,
    };
    let failure = read.read_exact(&file, target).err().unwrap();
    failure.reason()
}

#[test]
fn each_command_keeps_why_restic_refused() {
    let refused = |reason| ReadbackError::ToolRefused { reason };
    for command in ["cat", "ls", "dump", "backup"] {
        for (code, reason) in [
            (1, ReadbackError::ToolFailed),
            (3, ReadbackError::ToolFailed),
            (10, refused("repo_missing")),
            (11, refused("locked")),
            (12, refused("auth_failed")),
            (124, refused("timeout")),
        ] {
            assert_eq!(stopped_by(command, code, false), reason, "{command} {code}");
        }
    }
}

/// An upload and a file read get all the time that is left, so one ended at its
/// limit has used it up.
#[test]
fn a_command_that_used_up_the_time_says_so() {
    for command in ["dump", "backup"] {
        assert_eq!(
            stopped_by(command, 124, true),
            ReadbackError::Admission(AdmissionError::DeadlineExceeded),
            "{command}"
        );
    }
}
