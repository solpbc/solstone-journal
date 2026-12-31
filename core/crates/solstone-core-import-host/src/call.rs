// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Embedded and desktop entry for the maintained journal importer.
//!
//! [`preview`] and [`start`] are the embedded API. They do not probe the
//! supervisor, look up a sibling executable, or call `require_solstone`.
//! The desktop binary probes, builds the sibling PDF worker and Generate
//! client, and calls [`execute_desktop`] on the same grammar.
//!
//! [`start`] runs the attempt on a fresh thread named `solstone-import`.
//! That thread has no Tokio runtime. Generic audio builds its current-thread
//! runtime there and refuses when a runtime is already present. The caller
//! of [`start`] may already be on a runtime or UI thread.
//! [`ImportHandle::join`] blocks until native PDF, FFmpeg, and model calls
//! have returned and the terminal facts are settled. A UI thread must not
//! call [`ImportHandle::join`] or drop the handle: drop joins too.
//! [`ImportHandle::cancel`] records stopping intent and returns without
//! waiting. Cancellation is not reported while a native call is still inside
//! its owner.
//!
//! Apple Health import, Oura connect and every Oura sync stay on the desktop
//! importer.
//!
//! [`crate::cli_argv::admit_arguments`] parses the same grammar and touches
//! no journal, supervisor, or source bytes. [`classify_arguments`] returns
//! that parse: the sync backend and whether the command is a held Body entry.
//! [`WorkStop::linked`] observes a
//! parent cancellation flag and a deadline at each check.
//! [`WorkStop::linked_with_checkpoint`] also calls the caller's retained
//! checkpoint, which already includes host stop and root binding. There is
//! no timer thread. [`ImportHandle::join`] still blocks until native work returns.
//!
//! In-process PDF is the optional `in-process-pdf` feature. The caller
//! passes an explicit library path: Android `nativeLibraryDir/libpdfium.so`,
//! or iOS `Frameworks/PDFium.framework/PDFium` in the host app and in
//! JournalWorker. The in-process call does not enforce the helper's 2,048
//! MiB address-space budget, 60 CPU seconds, or 90-second timeout, and the
//! extractor has no page-count, metadata-allocation, or bitmap-byte budget.
//! See `execute_in_process` in `solstone-core-pdf`.

use std::io;
use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};

use solstone_core_import::cli_render::CliRun;
use solstone_core_import::{WorkStop, WorkStopGuard};

use crate::cli_argv::{library_preview_arguments, run_library};

pub use crate::cli_argv::{ArgumentClass, BodyAdmission, admit_arguments, classify_arguments};

/// Seams an embedded or desktop caller supplies for one attempt.
///
/// The bundle is the existing text, image, document-model, PDF, and archive
/// reindex boundaries. It is not a plugin host and not a command string.
pub struct ImportSeams {
    pub text: Box<dyn solstone_core_import::text::WireClient + Send>,
    pub image: Box<dyn solstone_core_import_sources::image::WireClient + Send>,
    pub model: Box<dyn solstone_core_import_sources::document::DocumentModelClient + Send>,
    pub pdf: Box<dyn solstone_core_import_sources::document::PdfWorker + Send>,
    pub reindex: Box<dyn solstone_core_import_sources::archive::FullReindexRequester + Send>,
}

/// Live attempt. [`ImportHandle::cancel`] does not wait. [`ImportHandle::join`]
/// and drop both block until the worker thread has returned.
#[must_use]
pub struct ImportHandle {
    stop: WorkStop,
    worker: Option<JoinHandle<(CliRun, Option<String>)>>,
}

impl ImportHandle {
    /// Record stopping intent and return. Native work that has already
    /// entered PDF, FFmpeg, or a model call stays owned until that call
    /// returns. No later source, member, document, page, model call,
    /// source-output install, or publication starts after the check that
    /// observes this flag.
    pub fn cancel(&self) {
        self.stop.request();
    }

    /// Block until native work has returned and the terminal facts are settled.
    ///
    /// Do not call this on a UI thread.
    #[must_use]
    pub fn join(mut self) -> (CliRun, Option<String>) {
        let worker = self.worker.take().expect("import handle joined once");
        match worker.join() {
            Ok(outcome) => outcome,
            Err(payload) => std::panic::resume_unwind(payload),
        }
    }
}

impl Drop for ImportHandle {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// Preview on the caller's thread.
///
/// A non-dry-run file import is shaped into its dry-run arguments. A sync
/// that carries `--save` runs as that source's catalog preview. A non-dry
/// audio archive runs as `--dry-run`. Connect does not start Oura
/// authorization. Preview does not admit an attempt, allocate an id, or
/// publish. It does not probe the supervisor and does not build a Tokio
/// runtime.
#[must_use]
pub fn preview(args: &[String], journal: &Path, seams: &ImportSeams) -> CliRun {
    match library_preview_arguments(args, journal) {
        Ok(preview_args) => run_library(&preview_args, journal, seams, true).0,
        Err(run) => run,
    }
}

/// Start one attempt on a fresh `solstone-import` thread and return its handle.
///
/// The new thread has no Tokio runtime. Generic audio builds one there.
/// `cancel` on the returned handle does not wait. `join` blocks the caller.
/// A UI thread must not call `join` or drop the handle.
///
/// # Errors
/// Refuses before spawning if saved first-Start revocation cannot be persisted
/// or its identity cannot be confirmed. Also returns the thread builder's
/// error when the operating system refuses the thread.
pub fn start(
    args: Vec<String>,
    journal: PathBuf,
    seams: ImportSeams,
    stop: WorkStop,
) -> io::Result<ImportHandle> {
    revoke_saved_first_start(&args, &journal).map_err(io::Error::other)?;
    let worker_stop = stop.clone();
    let worker = thread::Builder::new()
        .name("solstone-import".to_owned())
        .spawn(move || {
            let _guard = WorkStopGuard::install(&worker_stop);
            run_library(&args, &journal, &seams, true)
        })?;
    Ok(ImportHandle {
        stop,
        worker: Some(worker),
    })
}

/// Run the grammar on the caller's thread for the desktop binary.
///
/// This is not the embedded API. The desktop adapter has already probed the
/// supervisor and built the sibling adapters. Apple Health and Oura keep
/// their existing desktop gates. The calling thread must not already have a
/// Tokio runtime when the import is generic audio: this function builds that
/// runtime on the caller, the same way the desktop importer always has.
/// It does not probe the supervisor.
#[must_use]
pub fn execute_desktop(
    args: &[String],
    journal: &Path,
    seams: &ImportSeams,
) -> (CliRun, Option<String>) {
    if let Err(error) = revoke_saved_first_start(args, journal) {
        return (
            CliRun {
                stdout: String::new(),
                stderr: error,
                exit_code: 1,
            },
            None,
        );
    }
    run_library(args, journal, seams, false)
}

/// Before accepting a maintained request, revoke the same saved record's new
/// UI first-Start permission. Idempotence preserves an already-owned dispatch
/// and existing retry authority; success here is not an execution grant.
pub fn revoke_saved_first_start(args: &[String], journal: &Path) -> Result<(), String> {
    crate::cli_argv::revoke_saved_for_args(args, journal)
}

/// Admission hook for the existing queue's canonical journal commands.
pub fn revoke_saved_first_start_command(args: &[String], journal: &Path) -> Result<(), String> {
    admit_command(args, journal, &|| true, &|| true)
}

pub fn admit_command(
    args: &[String],
    journal: &Path,
    current: &dyn Fn() -> bool,
    keep_reading: &dyn Fn() -> bool,
) -> Result<(), String> {
    if let Some(rest) = import_arguments(args) {
        crate::cli_argv::revoke_command(rest, journal, current, keep_reading)?;
    }
    Ok(())
}

pub fn import_arguments(args: &[String]) -> Option<&[String]> {
    let mut args = args;
    if let Some(program) = args.first() {
        let name = program.rsplit(['/', '\\']).next()?;
        if name == "solstone-core-journal"
            || name.eq_ignore_ascii_case("journal.exe")
            || name.eq_ignore_ascii_case("journal")
            || ((name.eq_ignore_ascii_case("solstone.exe")
                || name.eq_ignore_ascii_case("solstone"))
                && args.get(1).is_some_and(|arg| arg == "journal"))
        {
            args = &args[1..];
        }
    }
    while let Some((prefix, rest)) = args.split_first()
        && matches!(prefix.as_str(), "journal" | "solstone" | "-v" | "--verbose")
    {
        args = rest;
    }
    if let [command, rest @ ..] = args
        && command == "importer"
    {
        return Some(rest);
    }
    None
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    #[cfg(all(test, feature = "full-tests"))]
    use std::sync::Arc;
    #[cfg(all(test, feature = "full-tests"))]
    use std::sync::atomic::AtomicBool;
    use std::sync::mpsc::{self, TryRecvError};

    use solstone_core_import_sources::document::{
        PdfPayload, PdfWorker, PdfWorkerRequest, WorkerFailure,
    };

    use super::*;

    struct IdleText;

    impl solstone_core_import::text::WireClient for IdleText {
        fn execute(
            &self,
            _request: &solstone_core_generate::GenerateRequest,
        ) -> Result<solstone_core_generate::GenerateResponse, solstone_core_generate::ClientError>
        {
            Ok(solstone_core_generate::GenerateResponse::Cancelled)
        }
    }

    fn idle_seams(journal: &Path) -> ImportSeams {
        ImportSeams {
            text: Box::new(IdleText),
            image: Box::new(solstone_core_import_sources::NullWireClient),
            model: Box::new(solstone_core_import_sources::NullDocumentModelClient),
            pdf: Box::new(solstone_core_import_sources::NullPdfWorker),
            reindex: Box::new(crate::registry::IndexScan {
                journal: journal.to_path_buf(),
            }),
        }
    }

    #[cfg(feature = "full-tests")]
    fn witnessed_calendar() -> (tempfile::TempDir, Vec<String>) {
        let root = tempfile::tempdir().unwrap();
        let id = "20261029_120000";
        let dir = root.path().join("imports").join(id);
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("calendar.ics");
        std::fs::write(&source, b"BEGIN:VCALENDAR\nBEGIN:VEVENT\nUID:1\nDTSTART:20260101T120000Z\nSUMMARY:Test\nEND:VEVENT\nEND:VCALENDAR\n").unwrap();
        let mut metadata = serde_json::json!({"import_id": id, "source_timestamp": id,
            "file_path": source, "source_hash": solstone_core_import::hash_source(&source).unwrap().as_str(),
            "file_size": std::fs::metadata(&source).unwrap().len(), "source_hint": "ics"}).as_object().unwrap().clone();
        solstone_core_import::saved_start::initialize_saved_start(&mut metadata, id).unwrap();
        solstone_core_import::write_import_metadata(root.path(), id, &metadata).unwrap();
        (
            root,
            vec![
                source.to_string_lossy().into_owned(),
                id.into(),
                "--source".into(),
                "ics".into(),
            ],
        )
    }

    #[test]
    fn import_admission_recognises_native_launchers() {
        for command in [
            "JOURNAL.EXE importer file",
            r"C:\bin\journal.exe importer file",
            "/bin/solstone-core-journal importer file",
            "solstone journal -v importer file",
            "solstone.exe journal --verbose importer file",
        ] {
            let argv = command
                .split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<_>>();
            assert_eq!(import_arguments(&argv).unwrap(), ["file"]);
        }
    }
    #[test]
    fn admission_refuses_a_replaced_file() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("changed.mp3");
        std::fs::write(&path, b"old").unwrap();
        let mut check = solstone_core_import::dedupe::SourceCheck::new(&|| true);
        let first = check.hash(&path).unwrap();
        std::fs::rename(&path, root.path().join("old")).unwrap();
        std::fs::write(&path, b"replacement").unwrap();
        assert!(check.validate(&path).is_err());
        assert!(check.hash(&path).is_err());
        assert_ne!(solstone_core_import::hash_source(&path).unwrap(), first);
    }

    #[cfg(all(target_os = "linux", feature = "full-tests"))]
    #[test]
    fn generic_admission_reads_the_source_once() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("example.mp3");
        let size = 4 * 1024 * 1024;
        std::fs::write(&path, vec![0u8; size]).unwrap();
        let bytes = || {
            std::fs::read_to_string("/proc/thread-self/io")
                .unwrap()
                .lines()
                .find_map(|line| line.strip_prefix("rchar: "))
                .unwrap()
                .parse::<usize>()
                .unwrap()
        };
        let before = bytes();
        revoke_saved_first_start(
            &[
                path.to_string_lossy().into_owned(),
                "20261029_120000".into(),
            ],
            root.path(),
        )
        .unwrap();
        let reads = bytes() - before;
        eprintln!("source {size} bytes, thread read {reads}");
        assert!((size..size + size / 2).contains(&reads));
    }

    #[cfg(feature = "full-tests")]
    fn state(root: &Path) -> solstone_core_import::saved_start::SavedStartState {
        let id = "20261029_120000";
        solstone_core_import::saved_start::saved_start_state(
            &solstone_core_import::read_import_metadata(root, id).unwrap(),
            id,
        )
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn cancelled_admission_preserves_the_saved_start() {
        let (root, args) = witnessed_calendar();
        let mut cmd = vec!["journal".to_owned(), "importer".to_owned()];
        cmd.extend(args);
        assert!(admit_command(&cmd, root.path(), &|| false, &|| true).is_err());
        assert_eq!(
            state(root.path()),
            solstone_core_import::saved_start::SavedStartState::Eligible
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn native_acceptance_revokes_before_worker_attempt_and_keeps_existing_authority() {
        use solstone_core_import::saved_start::SavedStartState;
        let (root, args) = witnessed_calendar();
        let path = root.path().join("imports/20261029_120000/import.json");
        let before = std::fs::read(&path).unwrap();
        assert!(admit_arguments(&args).is_ok());
        assert_eq!(
            preview(&args, root.path(), &idle_seams(root.path())).exit_code,
            0
        );
        assert_eq!(std::fs::read(&path).unwrap(), before);
        let stopped = WorkStop::new();
        stopped.request();
        let handle = start(
            args.clone(),
            root.path().to_path_buf(),
            idle_seams(root.path()),
            stopped,
        )
        .unwrap();
        assert_eq!(state(root.path()), SavedStartState::Consumed);
        assert_eq!(handle.join().0.exit_code, 1);
        assert!(
            !solstone_core_import::read_import_metadata(root.path(), "20261029_120000")
                .unwrap()
                .contains_key("attempt")
        );
        assert!(
            solstone_core_import::saved_start::consume_saved_start(
                root.path(),
                "20261029_120000",
                true
            )
            .is_err()
        );
        // Consumed is not a new UI grant. The native owner retains its old
        // independently authorized retry, including a prior early refusal.
        let run = start(
            args,
            root.path().to_path_buf(),
            idle_seams(root.path()),
            WorkStop::new(),
        )
        .unwrap()
        .join()
        .0;
        assert_eq!(run.exit_code, 0, "{}{}", run.stdout, run.stderr);
        assert_eq!(state(root.path()), SavedStartState::Consumed);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn desktop_revokes_before_early_preparation_and_corruption_refuses_both_entries() {
        use solstone_core_import::saved_start::SavedStartState;
        let (root, mut args) = witnessed_calendar();
        // This real execution exits before binding/attempt admission, so the
        // assertion fails if only the later producer hook consumed the witness.
        args.extend(["--snapshot-digest".into(), "wrong-digest".into()]);
        let run = execute_desktop(&args, root.path(), &idle_seams(root.path())).0;
        assert_eq!(run.exit_code, 1);
        assert_eq!(state(root.path()), SavedStartState::Consumed);
        assert!(
            !solstone_core_import::read_import_metadata(root.path(), "20261029_120000")
                .unwrap()
                .contains_key("attempt")
        );

        let (root, args) = witnessed_calendar();
        let path = root.path().join("imports/20261029_120000/import.json");
        let mut metadata: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        metadata["saved_start"]["version"] = serde_json::json!(99);
        std::fs::write(&path, serde_json::to_vec(&metadata).unwrap()).unwrap();
        let before = std::fs::read(&path).unwrap();
        assert!(
            start(
                args.clone(),
                root.path().to_path_buf(),
                idle_seams(root.path()),
                WorkStop::new()
            )
            .is_err()
        );
        assert_eq!(
            execute_desktop(&args, root.path(), &idle_seams(root.path()))
                .0
                .exit_code,
            1
        );
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn revocation_uses_the_binders_requested_id_and_free_slot_rules() {
        use solstone_core_import::saved_start::{
            SavedStartState, initialize_saved_start, saved_start_state,
        };
        let (root, args) = witnessed_calendar();
        let first = "20261029_120000";
        let second = "20261029_120001";
        let source = std::path::PathBuf::from(&args[0]);
        let other = root.path().join("imports").join(second).join("same.ics");
        std::fs::create_dir_all(other.parent().unwrap()).unwrap();
        std::fs::copy(&source, &other).unwrap();
        let mut metadata = solstone_core_import::read_import_metadata(root.path(), first).unwrap();
        metadata.remove("saved_start");
        metadata["import_id"] = serde_json::json!(second);
        metadata["source_timestamp"] = serde_json::json!(second);
        metadata["file_path"] = serde_json::json!(other);
        initialize_saved_start(&mut metadata, second).unwrap();
        solstone_core_import::write_import_metadata(root.path(), second, &metadata).unwrap();
        let mut second_args = args.clone();
        second_args[0] = other.to_string_lossy().into_owned();
        second_args[1] = second.into();
        revoke_saved_first_start(&second_args, root.path()).unwrap();
        assert_eq!(state(root.path()), SavedStartState::Eligible);
        assert_eq!(
            saved_start_state(
                &solstone_core_import::read_import_metadata(root.path(), second).unwrap(),
                second
            ),
            SavedStartState::Consumed
        );
        let bound = solstone_core_import::bind_import_record(
            root.path(),
            &solstone_core_import::validate_timestamp(second).unwrap(),
            Some(&other),
        )
        .unwrap();
        assert_eq!(bound.import_id.as_str(), second);

        let free = "20261029_120002";
        let mut free_args = args.clone();
        free_args[1] = free.into();
        revoke_saved_first_start(&free_args, root.path()).unwrap();
        assert_eq!(state(root.path()), SavedStartState::Eligible);
        let bound = solstone_core_import::bind_import_record(
            root.path(),
            &solstone_core_import::validate_timestamp(free).unwrap(),
            Some(&source),
        )
        .unwrap();
        assert_eq!(bound.import_id.as_str(), free);
        assert_eq!(state(root.path()), SavedStartState::Eligible);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn final_binding_revokes_a_witness_published_after_an_earlier_no_match() {
        use solstone_core_import::saved_start::SavedStartState;
        let (root, args) = witnessed_calendar();
        let id = "20261029_120000";
        let metadata_path = root.path().join("imports").join(id).join("import.json");
        let metadata = std::fs::read(&metadata_path).unwrap();
        std::fs::remove_file(&metadata_path).unwrap();
        revoke_saved_first_start(&args, root.path()).unwrap();
        std::fs::write(&metadata_path, metadata).unwrap();
        assert_eq!(state(root.path()), SavedStartState::Eligible);
        let bound = solstone_core_import::bind_import_record(
            root.path(),
            &solstone_core_import::validate_timestamp(id).unwrap(),
            Some(Path::new(&args[0])),
        )
        .unwrap();
        assert_eq!(bound.import_id.as_str(), id);
        assert_eq!(state(root.path()), SavedStartState::Consumed);
    }

    #[test]
    fn embedded_list_does_not_probe_the_supervisor() {
        let journal = tempfile::tempdir().unwrap();
        let seams = idle_seams(journal.path());
        let run = preview(&["--list-importers".to_owned()], journal.path(), &seams);
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        assert!(run.stdout.contains("document"));
    }

    #[test]
    fn embedded_entry_refuses_body_imports_without_calling_a_writer() {
        let journal = tempfile::tempdir().unwrap();
        let media = journal.path().join("export.zip");
        std::fs::write(&media, b"not a zip").unwrap();
        let seams = idle_seams(journal.path());
        for args in [
            vec!["--connect".to_owned(), "oura".to_owned()],
            vec!["--sync".to_owned(), "oura".to_owned()],
            vec![
                "--source".to_owned(),
                "apple_health".to_owned(),
                media.display().to_string(),
            ],
        ] {
            let (run, id) = run_library(&args, journal.path(), &seams, true);
            assert_eq!(run.exit_code, 1, "{args:?} {}", run.stderr);
            assert!(id.is_none(), "{args:?}");
            assert!(
                run.stderr
                    .contains(solstone_core_import::cli_render::EMBEDDED_BODY_REFUSAL),
                "{args:?} {}",
                run.stderr
            );
        }
    }

    struct BlockingPdf {
        entered: mpsc::Sender<()>,
        release: mpsc::Receiver<()>,
        payload: Option<PdfPayload>,
    }

    impl PdfWorker for BlockingPdf {
        fn execute(&self, _request: &PdfWorkerRequest) -> Result<PdfPayload, WorkerFailure> {
            self.entered.send(()).unwrap();
            let _ = self.release.recv();
            self.payload.clone().ok_or(WorkerFailure::Cancelled)
        }
    }

    #[test]
    fn join_waits_until_the_native_pdf_call_returns() {
        let journal = tempfile::tempdir().unwrap();
        let pdf = journal.path().join("notes.pdf");
        std::fs::write(&pdf, b"%PDF-1.1\n").unwrap();
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let stop = WorkStop::new();
        let seams = ImportSeams {
            text: Box::new(IdleText),
            image: Box::new(solstone_core_import_sources::NullWireClient),
            model: Box::new(solstone_core_import_sources::NullDocumentModelClient),
            pdf: Box::new(BlockingPdf {
                entered: entered_tx,
                release: release_rx,
                payload: None,
            }),
            reindex: Box::new(crate::registry::IndexScan {
                journal: journal.path().to_path_buf(),
            }),
        };
        let handle = start(
            vec![
                "--source".to_owned(),
                "document".to_owned(),
                pdf.display().to_string(),
                "--timestamp".to_owned(),
                "20260809_090000".to_owned(),
            ],
            journal.path().to_path_buf(),
            seams,
            stop.clone(),
        )
        .unwrap();
        entered_rx.recv().unwrap();
        let (done_tx, done_rx) = mpsc::channel();
        thread::spawn(move || {
            let outcome = handle.join();
            done_tx.send(outcome).unwrap();
        });
        assert_eq!(done_rx.try_recv().unwrap_err(), TryRecvError::Empty);
        stop.request();
        assert_eq!(done_rx.try_recv().unwrap_err(), TryRecvError::Empty);
        release_tx.send(()).unwrap();
        let (run, _) = done_rx.recv().unwrap();
        assert_ne!(run.exit_code, 0);
    }

    #[cfg(all(test, feature = "full-tests"))]
    struct BlockingText {
        entered: mpsc::Sender<()>,
        release: std::sync::Mutex<mpsc::Receiver<solstone_core_generate::GenerateResponse>>,
    }

    #[cfg(all(test, feature = "full-tests"))]
    impl solstone_core_import::text::WireClient for BlockingText {
        fn execute(
            &self,
            _request: &solstone_core_generate::GenerateRequest,
        ) -> Result<solstone_core_generate::GenerateResponse, solstone_core_generate::ClientError>
        {
            self.entered.send(()).unwrap();
            Ok(self.release.lock().unwrap().recv().unwrap())
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn stop_during_the_text_model_does_not_install_the_transcript() {
        let journal = tempfile::tempdir().unwrap();
        let source = journal.path().join("plain.txt");
        std::fs::write(&source, "a short imported note").unwrap();
        let original = std::fs::read(&source).unwrap();
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let stop = WorkStop::new();
        let seams = ImportSeams {
            text: Box::new(BlockingText {
                entered: entered_tx,
                release: std::sync::Mutex::new(release_rx),
            }),
            image: Box::new(solstone_core_import_sources::NullWireClient),
            model: Box::new(solstone_core_import_sources::NullDocumentModelClient),
            pdf: Box::new(solstone_core_import_sources::NullPdfWorker),
            reindex: Box::new(crate::registry::IndexScan {
                journal: journal.path().to_path_buf(),
            }),
        };
        let handle = start(
            vec![
                "--timestamp".to_owned(),
                "20260818_062652".to_owned(),
                source.display().to_string(),
            ],
            journal.path().to_path_buf(),
            seams,
            stop,
        )
        .unwrap();
        entered_rx.recv().unwrap();
        handle.cancel();
        release_tx
            .send(solstone_core_generate::GenerateResponse::Cancelled)
            .unwrap();
        let (run, _) = handle.join();
        assert_eq!(run.exit_code, 1, "{}", run.stderr);
        assert_eq!(std::fs::read(&source).unwrap(), original);
        let mut transcripts = Vec::new();
        let chronicle = journal.path().join("chronicle");
        if chronicle.exists() {
            let mut pending = vec![chronicle];
            while let Some(directory) = pending.pop() {
                for entry in std::fs::read_dir(directory).unwrap() {
                    let path = entry.unwrap().path();
                    if path.is_dir() {
                        pending.push(path);
                    } else if path.file_name().and_then(|name| name.to_str())
                        == Some("conversation_transcript.jsonl")
                    {
                        transcripts.push(path);
                    }
                }
            }
        }
        assert!(
            transcripts.is_empty(),
            "stopped text import installed {transcripts:?}"
        );
    }

    #[test]
    fn preview_of_audio_archive_does_not_publish() {
        let journal = tempfile::tempdir().unwrap();
        let seams = idle_seams(journal.path());

        let archive_dir = tempfile::tempdir().unwrap();
        let archive = preview(
            &[
                "--audio-archive".to_owned(),
                archive_dir.path().display().to_string(),
                "--source-zone".to_owned(),
                "UTC".to_owned(),
            ],
            journal.path(),
            &seams,
        );
        assert_eq!(archive.exit_code, 0, "{}", archive.stderr);
        assert!(
            archive.stdout.contains("audio archive preview"),
            "{}",
            archive.stdout
        );
        assert!(!journal.path().join("chronicle").exists());
        assert!(
            !journal
                .path()
                .join("imports")
                .join("20260809_090000")
                .join("imported.json")
                .exists()
        );

        let connect = preview(
            &["--connect".to_owned(), "oura".to_owned()],
            journal.path(),
            &seams,
        );
        assert_eq!(connect.exit_code, 1, "{}", connect.stderr);
        assert!(
            connect
                .stderr
                .contains(solstone_core_import::cli_render::EMBEDDED_BODY_REFUSAL)
        );
        assert!(!journal.path().join("config").exists());
    }

    #[test]
    fn admit_arguments_parses_without_reading_a_source() {
        let directory = tempfile::tempdir().unwrap();
        let missing = directory.path().join("missing").join("notes.pdf");
        assert!(admit_arguments(&["--list-importers".to_owned()]).is_ok());
        assert!(admit_arguments(&["--nope".to_owned()]).is_err());
        assert!(admit_arguments(&[]).is_err());
        assert!(
            admit_arguments(&[
                "--source".to_owned(),
                "document".to_owned(),
                missing.display().to_string(),
            ])
            .is_ok()
        );
        assert!(!missing.exists());
    }

    #[test]
    fn classify_arguments_names_sync_and_body_without_reading_a_source() {
        let directory = tempfile::tempdir().unwrap();
        let missing = directory.path().join("export.zip");
        let missing_arg = missing.display().to_string();

        let plaud = classify_arguments(&["--sync".to_owned(), "plaud".to_owned()]).unwrap();
        assert_eq!(plaud.sync_source.as_deref(), Some("plaud"));
        assert_eq!(plaud.body, BodyAdmission::NotBody);

        let ordinary = classify_arguments(&["--sync".to_owned(), "oura".to_owned()]).unwrap();
        assert_eq!(ordinary.sync_source.as_deref(), Some("oura"));
        assert_eq!(ordinary.body, BodyAdmission::Held);

        let saved =
            classify_arguments(&["--sync".to_owned(), "oura".to_owned(), "--save".to_owned()])
                .unwrap();
        assert_eq!(saved.body, BodyAdmission::Held);

        let confirmed = classify_arguments(&[
            "--sync".to_owned(),
            "oura".to_owned(),
            "--confirm-body-save".to_owned(),
        ])
        .unwrap();
        assert_eq!(confirmed.body, BodyAdmission::Held);

        let scheduled = classify_arguments(&[
            "--sync".to_owned(),
            "oura".to_owned(),
            "--scheduled".to_owned(),
        ])
        .unwrap();
        assert_eq!(scheduled.body, BodyAdmission::Held);

        let connect = classify_arguments(&["--connect".to_owned(), "oura".to_owned()]).unwrap();
        assert_eq!(connect.sync_source, None);
        assert_eq!(connect.body, BodyAdmission::Held);

        let plaud_connect =
            classify_arguments(&["--connect".to_owned(), "plaud".to_owned()]).unwrap();
        assert_eq!(plaud_connect.sync_source, None);
        assert_eq!(plaud_connect.body, BodyAdmission::NotBody);

        let apple = classify_arguments(&[
            "--source".to_owned(),
            "apple_health".to_owned(),
            missing_arg,
        ])
        .unwrap();
        assert_eq!(apple.sync_source, None);
        assert_eq!(apple.body, BodyAdmission::Held);
        assert!(!missing.exists());

        let document = classify_arguments(&[
            "--source".to_owned(),
            "document".to_owned(),
            "notes.pdf".to_owned(),
        ])
        .unwrap();
        assert_eq!(document.body, BodyAdmission::NotBody);
        assert!(classify_arguments(&["--nope".to_owned()]).is_err());
    }

    #[test]
    fn an_apple_export_previewed_on_the_phone_says_it_stays_on_the_desktop() {
        let journal = tempfile::tempdir().unwrap();
        let export = journal.path().join("apple_health_export");
        std::fs::create_dir_all(&export).unwrap();
        std::fs::write(
            export.join("export.xml"),
            "<?xml version=\"1.0\"?>\n<HealthData locale=\"en_US\"></HealthData>\n",
        )
        .unwrap();
        let seams = idle_seams(journal.path());
        let args = vec![export.to_str().unwrap().to_owned()];
        let run = preview(&args, journal.path(), &seams);
        assert_eq!(run.exit_code, 1, "{}", run.stderr);
        assert!(
            run.stderr
                .contains(solstone_core_import::cli_render::EMBEDDED_BODY_REFUSAL),
            "{}",
            run.stderr
        );
    }

    #[test]
    fn no_oura_sync_runs_on_the_embedded_entry() {
        let journal = tempfile::tempdir().unwrap();
        let seams = idle_seams(journal.path());
        for args in [
            vec![
                "--sync".to_owned(),
                "oura".to_owned(),
                "--save".to_owned(),
                "--confirm-body-save".to_owned(),
            ],
            vec![
                "--sync".to_owned(),
                "oura".to_owned(),
                "--save".to_owned(),
                "--scheduled".to_owned(),
            ],
        ] {
            let (run, id) = run_library(&args, journal.path(), &seams, true);
            assert_eq!(run.exit_code, 1, "{args:?} {}", run.stderr);
            assert!(id.is_none(), "{args:?}");
            assert!(
                run.stderr
                    .contains(solstone_core_import::cli_render::EMBEDDED_BODY_REFUSAL),
                "{args:?} {}",
                run.stderr
            );
            assert!(!journal.path().join("imports").join("oura.json").exists());
            assert!(!journal.path().join("chronicle").exists());
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn parent_cancel_during_pdf_retains_the_call_and_skips_install() {
        let journal = tempfile::tempdir().unwrap();
        let pdf = journal.path().join("notes.pdf");
        std::fs::write(&pdf, b"%PDF-1.1\n").unwrap();
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let parent = Arc::new(AtomicBool::new(false));
        let stop = WorkStop::linked(Arc::clone(&parent), None);
        let seams = ImportSeams {
            text: Box::new(IdleText),
            image: Box::new(solstone_core_import_sources::NullWireClient),
            model: Box::new(solstone_core_import_sources::NullDocumentModelClient),
            pdf: Box::new(BlockingPdf {
                entered: entered_tx,
                release: release_rx,
                payload: Some(PdfPayload::default()),
            }),
            reindex: Box::new(crate::registry::IndexScan {
                journal: journal.path().to_path_buf(),
            }),
        };
        let handle = start(
            vec![
                "--source".to_owned(),
                "document".to_owned(),
                pdf.display().to_string(),
                "--timestamp".to_owned(),
                "20260809_090000".to_owned(),
            ],
            journal.path().to_path_buf(),
            seams,
            stop,
        )
        .unwrap();
        entered_rx.recv().unwrap();
        parent.store(true, std::sync::atomic::Ordering::Release);
        let (done_tx, done_rx) = mpsc::channel();
        thread::spawn(move || {
            done_tx.send(handle.join()).unwrap();
        });
        assert_eq!(done_rx.try_recv().unwrap_err(), TryRecvError::Empty);
        release_tx.send(()).unwrap();
        let (run, _) = done_rx.recv().unwrap();
        assert_ne!(run.exit_code, 0, "{}", run.stdout);
        assert!(!journal.path().join("chronicle").exists());
        assert!(
            !journal
                .path()
                .join("imports")
                .join("20260809_090000")
                .join("imported.json")
                .exists()
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn host_checkpoint_during_pdf_retains_the_call_and_skips_install() {
        let journal = tempfile::tempdir().unwrap();
        let pdf = journal.path().join("notes.pdf");
        std::fs::write(&pdf, b"%PDF-1.1\n").unwrap();
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let parent = Arc::new(AtomicBool::new(false));
        let host = Arc::new(AtomicBool::new(false));
        let seen = Arc::clone(&host);
        let stop = WorkStop::linked_with_checkpoint(Arc::clone(&parent), None, move || {
            seen.load(std::sync::atomic::Ordering::Acquire)
        });
        let seams = ImportSeams {
            text: Box::new(IdleText),
            image: Box::new(solstone_core_import_sources::NullWireClient),
            model: Box::new(solstone_core_import_sources::NullDocumentModelClient),
            pdf: Box::new(BlockingPdf {
                entered: entered_tx,
                release: release_rx,
                payload: Some(PdfPayload::default()),
            }),
            reindex: Box::new(crate::registry::IndexScan {
                journal: journal.path().to_path_buf(),
            }),
        };
        let handle = start(
            vec![
                "--source".to_owned(),
                "document".to_owned(),
                pdf.display().to_string(),
                "--timestamp".to_owned(),
                "20260809_090000".to_owned(),
            ],
            journal.path().to_path_buf(),
            seams,
            stop,
        )
        .unwrap();
        entered_rx.recv().unwrap();
        host.store(true, std::sync::atomic::Ordering::Release);
        let (done_tx, done_rx) = mpsc::channel();
        thread::spawn(move || {
            done_tx.send(handle.join()).unwrap();
        });
        assert_eq!(done_rx.try_recv().unwrap_err(), TryRecvError::Empty);
        release_tx.send(()).unwrap();
        let (run, _) = done_rx.recv().unwrap();
        assert_ne!(run.exit_code, 0, "{}", run.stdout);
        assert!(!parent.load(std::sync::atomic::Ordering::Acquire));
        assert!(!journal.path().join("chronicle").exists());
        assert!(
            !journal
                .path()
                .join("imports")
                .join("20260809_090000")
                .join("imported.json")
                .exists()
        );
    }
}
