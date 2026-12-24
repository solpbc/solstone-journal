// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use solstone_core_import::contract::{SyncPreviewRequest, SyncSaveRequest};
use solstone_core_import::sync_plaud::{
    FilesystemPlaudStateWriter, ImportPipeline, PipelineAuto, PipelineImportRequest,
    PipelineOutcome, PlaudCatalogue, PlaudCredential, PlaudDownload, PlaudFailureKind, PlaudFile,
    PlaudManifestLookup, PlaudPreviewSeams, PlaudSaveSeams, PlaudStateWriter, PlaudSyncError,
    PlaudSyncRequest, SyncClock, sync_plaud_preview, sync_plaud_save,
};
use solstone_core_import::{BackendName, SyncState, state_path};
use tempfile::TempDir;

struct Credential;
impl PlaudCredential for Credential {
    fn access_token(&self) -> Option<&str> {
        Some("credential-not-for-state")
    }
}

struct Clock;
impl SyncClock for Clock {
    fn now(&self) -> String {
        "2026-08-11T12:00:00+00:00".to_owned()
    }
}

struct Catalogue {
    files: Vec<PlaudFile>,
    fail: bool,
}
impl PlaudCatalogue for Catalogue {
    fn list_files(&mut self, _: &str) -> Result<Vec<PlaudFile>, PlaudFailureKind> {
        if self.fail {
            Err(PlaudFailureKind::Catalogue)
        } else {
            Ok(self.files.clone())
        }
    }
}

#[derive(Default)]
struct Downloader {
    downloads: Vec<String>,
    fail_download_for: Option<&'static str>,
}
impl PlaudDownload for Downloader {
    fn temporary_url(&mut self, _: &str, file_id: &str) -> Result<String, PlaudFailureKind> {
        Ok(format!(
            "https://example.invalid/{file_id}?signature=secret"
        ))
    }

    fn download(&mut self, url: &str, _: &Path) -> Result<(), PlaudFailureKind> {
        let file_id = url
            .strip_prefix("https://example.invalid/")
            .and_then(|value| value.split('?').next())
            .unwrap();
        if self.fail_download_for == Some(file_id) {
            return Err(PlaudFailureKind::Download);
        }
        self.downloads.push(file_id.to_owned());
        Ok(())
    }
}

struct Matches(BTreeMap<String, String>);
impl PlaudManifestLookup for Matches {
    fn matching_imports(
        &self,
        _: &[PlaudFile],
    ) -> Result<BTreeMap<String, String>, PlaudFailureKind> {
        Ok(self.0.clone())
    }
}

struct FailingMatches;
impl PlaudManifestLookup for FailingMatches {
    fn matching_imports(
        &self,
        _: &[PlaudFile],
    ) -> Result<BTreeMap<String, String>, PlaudFailureKind> {
        Err(PlaudFailureKind::Manifest)
    }
}

#[derive(Default)]
struct Writer {
    checkpoints: Vec<SyncState>,
}
impl PlaudStateWriter for Writer {
    fn checkpoint(&mut self, _: &Path, state: &SyncState) -> Result<(), String> {
        self.checkpoints.push(state.clone());
        Ok(())
    }
}

struct EventWriter {
    events: Rc<RefCell<Vec<String>>>,
}
impl PlaudStateWriter for EventWriter {
    fn checkpoint(&mut self, _: &Path, _: &SyncState) -> Result<(), String> {
        self.events.borrow_mut().push("checkpoint".to_owned());
        Ok(())
    }
}

struct PanicPipeline;
impl ImportPipeline for PanicPipeline {
    fn import_one(&mut self, _: PipelineImportRequest<'_>) -> Result<PipelineOutcome, String> {
        panic!("preview has no pipeline authority")
    }
}

struct CheckpointPipeline {
    events: Rc<RefCell<Vec<String>>>,
    calls: Cell<u8>,
}
impl ImportPipeline for CheckpointPipeline {
    fn import_one(&mut self, _: PipelineImportRequest<'_>) -> Result<PipelineOutcome, String> {
        let call = self.calls.get();
        self.calls.set(call + 1);
        self.events.borrow_mut().push(format!("pipeline:{call}"));
        if call == 0 {
            Ok(PipelineOutcome::Imported)
        } else {
            Err("later pipeline failure".to_owned())
        }
    }
}

#[derive(Default)]
struct ImportedPipeline {
    instants: RefCell<Vec<Option<Timestamp>>>,
    calls: RefCell<Vec<(Option<String>, PipelineAuto<'static>)>>,
}
impl ImportPipeline for ImportedPipeline {
    fn import_one(
        &mut self,
        request: PipelineImportRequest<'_>,
    ) -> Result<PipelineOutcome, String> {
        let auto = match request.auto {
            PipelineAuto::Enabled => PipelineAuto::Enabled,
            PipelineAuto::Disabled => PipelineAuto::Disabled,
            PipelineAuto::Value(_) => unreachable!("Plaud always enables auto"),
        };
        self.instants.borrow_mut().push(request.source_instant);
        self.calls
            .borrow_mut()
            .push((request.timestamp.map(str::to_owned), auto));
        Ok(PipelineOutcome::Imported)
    }
}

#[test]
fn preview_matches_before_cataloguing_and_has_no_download_or_pipeline_authority() {
    let tree = TempDir::new().unwrap();
    let credential = Credential;
    let clock = Clock;
    let mut catalogue = Catalogue {
        files: vec![file("matched", 1_725_000_000_000.5, 60_000.25)],
        fail: false,
    };
    let matches = Matches(BTreeMap::from([(
        "matched".to_owned(),
        "20240801_010203".to_owned(),
    )]));
    let mut writer = Writer::default();
    let mut seams = PlaudPreviewSeams {
        credential: &credential,
        catalogue: &mut catalogue,
        manifests: &matches,
        clock: &clock,
        state_writer: &mut writer,
    };
    let request = PlaudSyncRequest::<SyncPreviewRequest>::new(tree.path().to_path_buf());

    let outcome = sync_plaud_preview(&request, &mut seams).unwrap();
    let entry = &outcome.state.root()["files"]["matched"];
    assert_eq!(entry["status"], "imported");
    assert_eq!(entry["import_timestamp"], "20240801_010203");
    assert_eq!(entry["matched_at"], "2026-08-11T12:00:00+00:00");
    assert_eq!(entry["fullname"], "matched.opus");
    assert_eq!(entry["start_time"], 1_725_000_000_000.5);
    assert_eq!(entry["duration"], 60_000.25);
    assert_eq!(entry["is_trash"], false);
    assert_eq!(outcome.downloaded, 0);
    assert_eq!(writer.checkpoints.len(), 1);
    assert!(!format!("{outcome:?}").contains("credential-not-for-state"));
}

#[test]
fn available_entry_is_promoted_when_a_later_manifest_match_appears() {
    let tree = TempDir::new().unwrap();
    let credential = Credential;
    let clock = Clock;
    let mut catalogue = Catalogue {
        files: vec![file("later", 1_725_000_000_000.0, 60_000.0)],
        fail: false,
    };
    let mut state = SyncState::empty(BackendName::Plaud);
    state.files_mut().insert(
        "later".to_owned(),
        serde_json::json!({"status": "available", "filename": "old", "filesize": 1}),
    );
    std::fs::create_dir_all(tree.path().join("imports")).unwrap();
    std::fs::write(
        state_path(tree.path(), BackendName::Plaud),
        serde_json::to_vec(&state.root()).unwrap(),
    )
    .unwrap();
    let matches = Matches(BTreeMap::from([(
        "later".to_owned(),
        "20240802_010203".to_owned(),
    )]));
    let mut writer = Writer::default();
    let mut seams = PlaudPreviewSeams {
        credential: &credential,
        catalogue: &mut catalogue,
        manifests: &matches,
        clock: &clock,
        state_writer: &mut writer,
    };

    let outcome = sync_plaud_preview(
        &PlaudSyncRequest::<SyncPreviewRequest>::new(tree.path().to_path_buf()),
        &mut seams,
    )
    .unwrap();
    assert_eq!(outcome.state.root()["files"]["later"]["status"], "imported");
    assert_eq!(
        outcome.state.root()["files"]["later"]["filename"],
        "later recording"
    );
    assert_eq!(outcome.state.root()["files"]["later"]["filesize"], 12);
}

#[test]
fn a_sync_never_brings_back_a_recording_whose_import_was_deleted() {
    let tree = TempDir::new().unwrap();
    let credential = Credential;
    let clock = Clock;
    let preview = |kept: bool| {
        let mut catalogue = Catalogue {
            files: vec![file("rec", 1_725_000_000_000.0, 60_000.0)],
            fail: false,
        };
        let mut state = SyncState::empty(BackendName::Plaud);
        state.files_mut().insert(
            "rec".to_owned(),
            serde_json::json!({"status": "imported", "import_timestamp": "20240802_010203", "filename": "rec", "filesize": 1}),
        );
        let record = tree.path().join("imports").join("20240802_010203");
        if kept {
            std::fs::create_dir_all(&record).unwrap();
        } else if record.exists() {
            std::fs::remove_dir(&record).unwrap();
        }
        std::fs::create_dir_all(tree.path().join("imports")).unwrap();
        std::fs::write(
            state_path(tree.path(), BackendName::Plaud),
            serde_json::to_vec(&state.root()).unwrap(),
        )
        .unwrap();
        let matches = Matches(BTreeMap::new());
        let mut writer = Writer::default();
        let mut seams = PlaudPreviewSeams {
            credential: &credential,
            catalogue: &mut catalogue,
            manifests: &matches,
            clock: &clock,
            state_writer: &mut writer,
        };
        sync_plaud_preview(
            &PlaudSyncRequest::<SyncPreviewRequest>::new(tree.path().to_path_buf()),
            &mut seams,
        )
        .unwrap()
        .state
        .root()["files"]["rec"]["status"]
            .clone()
    };
    assert_eq!(preview(true), "imported");
    // The owner deletes the import: the sync remembers it fetched the recording
    // and leaves it out; importing the downloaded file again brings it back.
    assert_eq!(preview(false), "imported");
}

#[test]
fn new_trash_and_short_recordings_are_skipped() {
    let tree = TempDir::new().unwrap();
    let credential = Credential;
    let clock = Clock;
    let mut catalogue = Catalogue {
        files: vec![
            PlaudFile {
                is_trash: true,
                ..file("trash", 1_725_000_000_000.0, 60_000.0)
            },
            file("short", 1_725_000_000_000.0, 29_999.0),
        ],
        fail: false,
    };
    let matches = Matches(BTreeMap::new());
    let mut writer = Writer::default();
    let mut seams = PlaudPreviewSeams {
        credential: &credential,
        catalogue: &mut catalogue,
        manifests: &matches,
        clock: &clock,
        state_writer: &mut writer,
    };
    let outcome = sync_plaud_preview(
        &PlaudSyncRequest::<SyncPreviewRequest>::new(tree.path().to_path_buf()),
        &mut seams,
    )
    .unwrap();
    assert_eq!(
        outcome.state.root()["files"]["trash"]["skip_reason"],
        "trashed"
    );
    assert_eq!(
        outcome.state.root()["files"]["short"]["skip_reason"],
        "too_short"
    );
}

#[test]
fn save_orders_newest_first_and_checkpoints_each_success_before_the_next_item() {
    let tree = TempDir::new().unwrap();
    let credential = Credential;
    let clock = Clock;
    let mut catalogue = Catalogue {
        files: vec![
            file("old", 1_725_000_000_000.0, 60_000.0),
            file("new", 1_726_000_000_000.0, 60_000.0),
        ],
        fail: false,
    };
    let matches = Matches(BTreeMap::new());
    let mut writer = Writer::default();
    let mut downloader = Downloader::default();
    let mut pipeline = ImportedPipeline::default();
    let preview = PlaudPreviewSeams {
        credential: &credential,
        catalogue: &mut catalogue,
        manifests: &matches,
        clock: &clock,
        state_writer: &mut writer,
    };
    let mut seams = PlaudSaveSeams {
        preview,
        download: &mut downloader,
        pipeline: &mut pipeline,
    };

    let outcome = sync_plaud_save(
        &PlaudSyncRequest::<SyncSaveRequest>::new(tree.path().to_path_buf()),
        &mut seams,
    )
    .unwrap();
    assert_eq!(outcome.downloaded, 2);
    assert_eq!(downloader.downloads, ["new", "old"]);
    assert!(
        pipeline
            .calls
            .borrow()
            .iter()
            .all(|(timestamp, auto)| timestamp.is_some() && *auto == PipelineAuto::Enabled)
    );
    assert_eq!(writer.checkpoints.len(), 3);
    assert_eq!(
        writer.checkpoints[0].root()["files"]["new"]["status"],
        "imported"
    );
    assert_eq!(
        writer.checkpoints[1].root()["files"]["old"]["status"],
        "imported"
    );
}

#[test]
fn save_preserves_catalogue_order_for_equal_start_times() {
    let tree = TempDir::new().unwrap();
    let credential = Credential;
    let clock = Clock;
    let mut catalogue = Catalogue {
        files: vec![
            file("first", 1_725_000_000_000.0, 60_000.0),
            file("second", 1_725_000_000_000.0, 60_000.0),
        ],
        fail: false,
    };
    let matches = Matches(BTreeMap::new());
    let mut writer = Writer::default();
    let mut downloader = Downloader::default();
    let mut pipeline = ImportedPipeline::default();
    let preview = PlaudPreviewSeams {
        credential: &credential,
        catalogue: &mut catalogue,
        manifests: &matches,
        clock: &clock,
        state_writer: &mut writer,
    };
    let mut seams = PlaudSaveSeams {
        preview,
        download: &mut downloader,
        pipeline: &mut pipeline,
    };

    sync_plaud_save(
        &PlaudSyncRequest::<SyncSaveRequest>::new(tree.path().to_path_buf()),
        &mut seams,
    )
    .unwrap();
    assert_eq!(downloader.downloads, ["first", "second"]);
}

#[test]
fn save_keeps_past_and_near_future_timestamps_without_fallback() {
    let tree = TempDir::new().unwrap();
    let credential = Credential;
    let clock = Clock;
    let fixed_now: Timestamp = "2026-08-11T12:00:00+00:00".parse().unwrap();
    let past = fixed_now
        .checked_sub(SignedDuration::from_secs(1))
        .unwrap()
        .as_second();
    let near_future = fixed_now
        .checked_add(SignedDuration::from_secs(172_799))
        .unwrap()
        .as_second();
    let mut catalogue = Catalogue {
        files: vec![
            file("past", past as f64, 60_000.0),
            file("near", near_future as f64, 60_000.0),
        ],
        fail: false,
    };
    let matches = Matches(BTreeMap::new());
    let mut writer = Writer::default();
    let mut downloader = Downloader::default();
    let mut pipeline = ImportedPipeline::default();
    let preview = PlaudPreviewSeams {
        credential: &credential,
        catalogue: &mut catalogue,
        manifests: &matches,
        clock: &clock,
        state_writer: &mut writer,
    };
    let mut seams = PlaudSaveSeams {
        preview,
        download: &mut downloader,
        pipeline: &mut pipeline,
    };

    let outcome = sync_plaud_save(
        &PlaudSyncRequest::<SyncSaveRequest>::new(tree.path().to_path_buf()),
        &mut seams,
    )
    .unwrap();

    assert_eq!(
        pipeline
            .instants
            .borrow()
            .iter()
            .map(|instant| instant.unwrap().as_second())
            .collect::<Vec<_>>(),
        [near_future, past]
    );
    for (id, timestamp) in [("past", past), ("near", near_future)] {
        let entry = &outcome.state.root()["files"][id];
        assert_eq!(entry["import_timestamp"], device_timestamp(timestamp));
        assert!(entry.get("import_timestamp_fallback").is_none());
    }
}

#[test]
fn save_trusts_timestamp_exactly_48_hours_ahead() {
    let tree = TempDir::new().unwrap();
    let credential = Credential;
    let clock = Clock;
    let fixed_now: Timestamp = "2026-08-11T12:00:00+00:00".parse().unwrap();
    let boundary = fixed_now
        .checked_add(SignedDuration::from_hours(48))
        .unwrap();
    assert_eq!(boundary.as_second(), 1_786_622_400);
    let mut catalogue = Catalogue {
        files: vec![file("boundary", boundary.as_second() as f64, 60_000.0)],
        fail: false,
    };
    let matches = Matches(BTreeMap::new());
    let mut writer = Writer::default();
    let mut downloader = Downloader::default();
    let mut pipeline = ImportedPipeline::default();
    let preview = PlaudPreviewSeams {
        credential: &credential,
        catalogue: &mut catalogue,
        manifests: &matches,
        clock: &clock,
        state_writer: &mut writer,
    };
    let mut seams = PlaudSaveSeams {
        preview,
        download: &mut downloader,
        pipeline: &mut pipeline,
    };

    let outcome = sync_plaud_save(
        &PlaudSyncRequest::<SyncSaveRequest>::new(tree.path().to_path_buf()),
        &mut seams,
    )
    .unwrap();
    let entry = &outcome.state.root()["files"]["boundary"];
    assert_eq!(
        entry["import_timestamp"],
        device_timestamp(boundary.as_second())
    );
    assert!(entry.get("import_timestamp_fallback").is_none());
}

#[test]
fn save_falls_back_for_timestamp_more_than_48_hours_ahead() {
    let tree = TempDir::new().unwrap();
    // The fixed clock reads UTC; the journal says its zone is UTC too.
    configure_utc(tree.path());
    let credential = Credential;
    let clock = Clock;
    let fixed_now: Timestamp = "2026-08-11T12:00:00+00:00".parse().unwrap();
    let future = fixed_now
        .checked_add(SignedDuration::from_hours(48) + SignedDuration::from_secs(1))
        .unwrap();
    let mut catalogue = Catalogue {
        files: vec![file("future", future.as_second() as f64, 60_000.0)],
        fail: false,
    };
    let matches = Matches(BTreeMap::new());
    let mut writer = Writer::default();
    let mut downloader = Downloader::default();
    let mut pipeline = ImportedPipeline::default();
    let preview = PlaudPreviewSeams {
        credential: &credential,
        catalogue: &mut catalogue,
        manifests: &matches,
        clock: &clock,
        state_writer: &mut writer,
    };
    let mut seams = PlaudSaveSeams {
        preview,
        download: &mut downloader,
        pipeline: &mut pipeline,
    };

    let outcome = sync_plaud_save(
        &PlaudSyncRequest::<SyncSaveRequest>::new(tree.path().to_path_buf()),
        &mut seams,
    )
    .unwrap();
    let entry = &outcome.state.root()["files"]["future"];
    assert_eq!(entry["import_timestamp"], "20260811_120000");
    assert_eq!(entry["import_timestamp_fallback"], true);
    assert_eq!(
        writer.checkpoints.last().unwrap().root()["files"]["future"]["import_timestamp_fallback"],
        true
    );
}

#[test]
fn save_disambiguates_same_run_fallback_timestamps() {
    let tree = TempDir::new().unwrap();
    // The fixed clock reads UTC; the journal says its zone is UTC too.
    configure_utc(tree.path());
    let credential = Credential;
    let clock = Clock;
    let fixed_now: Timestamp = "2026-08-11T12:00:00+00:00".parse().unwrap();
    let first_future = fixed_now
        .checked_add(SignedDuration::from_hours(49))
        .unwrap()
        .as_second();
    let second_future = fixed_now
        .checked_add(SignedDuration::from_hours(50))
        .unwrap()
        .as_second();
    let mut catalogue = Catalogue {
        files: vec![
            file("first", first_future as f64, 60_000.0),
            file("second", second_future as f64, 60_000.0),
        ],
        fail: false,
    };
    let matches = Matches(BTreeMap::new());
    let mut writer = Writer::default();
    let mut downloader = Downloader::default();
    let mut pipeline = ImportedPipeline::default();
    let preview = PlaudPreviewSeams {
        credential: &credential,
        catalogue: &mut catalogue,
        manifests: &matches,
        clock: &clock,
        state_writer: &mut writer,
    };
    let mut seams = PlaudSaveSeams {
        preview,
        download: &mut downloader,
        pipeline: &mut pipeline,
    };

    let outcome = sync_plaud_save(
        &PlaudSyncRequest::<SyncSaveRequest>::new(tree.path().to_path_buf()),
        &mut seams,
    )
    .unwrap();
    let mut timestamps = vec![
        outcome.state.root()["files"]["first"]["import_timestamp"]
            .as_str()
            .unwrap()
            .to_owned(),
        outcome.state.root()["files"]["second"]["import_timestamp"]
            .as_str()
            .unwrap()
            .to_owned(),
    ];
    timestamps.sort();
    assert_eq!(timestamps, ["20260811_120000", "20260811_120001"]);
    for id in ["first", "second"] {
        assert_eq!(
            outcome.state.root()["files"][id]["import_timestamp_fallback"],
            true
        );
    }
    assert_eq!(pipeline.calls.borrow().len(), 2);
}

#[test]
fn successful_plaud_item_is_checkpointed_before_a_later_failure() {
    let tree = TempDir::new().unwrap();
    let credential = Credential;
    let clock = Clock;
    let mut catalogue = Catalogue {
        files: vec![
            file("later", 1_725_000_000_000.0, 60_000.0),
            file("first", 1_726_000_000_000.0, 60_000.0),
        ],
        fail: false,
    };
    let matches = Matches(BTreeMap::new());
    let events = Rc::new(RefCell::new(Vec::new()));
    let mut writer = EventWriter {
        events: Rc::clone(&events),
    };
    let mut downloader = Downloader::default();
    let mut pipeline = CheckpointPipeline {
        events: Rc::clone(&events),
        calls: Cell::new(0),
    };
    let preview = PlaudPreviewSeams {
        credential: &credential,
        catalogue: &mut catalogue,
        manifests: &matches,
        clock: &clock,
        state_writer: &mut writer,
    };
    let mut seams = PlaudSaveSeams {
        preview,
        download: &mut downloader,
        pipeline: &mut pipeline,
    };

    let outcome = sync_plaud_save(
        &PlaudSyncRequest::<SyncSaveRequest>::new(tree.path().to_path_buf()),
        &mut seams,
    )
    .unwrap();
    assert_eq!(outcome.downloaded, 1);
    assert_eq!(outcome.errors, ["later recording: import failed"]);
    assert_eq!(outcome.state.root()["files"]["first"]["status"], "imported");
    assert_eq!(
        outcome.state.root()["files"]["later"]["status"],
        "available"
    );
    assert_eq!(
        outcome.state.root()["files"]["later"]["last_error"],
        "import failed"
    );
    assert_eq!(
        events.borrow().as_slice(),
        ["pipeline:0", "checkpoint", "pipeline:1", "checkpoint"]
    );
}

#[test]
fn failed_available_recording_is_retried_on_the_next_save() {
    let tree = TempDir::new().unwrap();
    let credential = Credential;
    let clock = Clock;
    let matches = Matches(BTreeMap::new());
    let request = PlaudSyncRequest::<SyncSaveRequest>::new(tree.path().to_path_buf());

    let mut first_catalogue = Catalogue {
        files: vec![file("retry", 1_725_000_000_000.0, 60_000.0)],
        fail: false,
    };
    let mut first_writer = Writer::default();
    let mut failing_download = Downloader {
        downloads: Vec::new(),
        fail_download_for: Some("retry"),
    };
    let mut first_pipeline = PanicPipeline;
    let preview = PlaudPreviewSeams {
        credential: &credential,
        catalogue: &mut first_catalogue,
        manifests: &matches,
        clock: &clock,
        state_writer: &mut first_writer,
    };
    let mut first_seams = PlaudSaveSeams {
        preview,
        download: &mut failing_download,
        pipeline: &mut first_pipeline,
    };
    let first = sync_plaud_save(&request, &mut first_seams).unwrap();
    assert_eq!(first.state.root()["files"]["retry"]["status"], "available");
    assert_eq!(first.errors, ["retry recording: download failed"]);
    solstone_core_import::write_sync_state(tree.path(), &first.state).unwrap();

    let mut second_catalogue = Catalogue {
        files: vec![file("retry", 1_725_000_000_000.0, 60_000.0)],
        fail: false,
    };
    let mut second_writer = Writer::default();
    let mut working_download = Downloader::default();
    let mut working_pipeline = ImportedPipeline::default();
    let preview = PlaudPreviewSeams {
        credential: &credential,
        catalogue: &mut second_catalogue,
        manifests: &matches,
        clock: &clock,
        state_writer: &mut second_writer,
    };
    let mut second_seams = PlaudSaveSeams {
        preview,
        download: &mut working_download,
        pipeline: &mut working_pipeline,
    };
    let second = sync_plaud_save(&request, &mut second_seams).unwrap();
    assert_eq!(second.downloaded, 1);
    assert!(second.errors.is_empty());
    assert_eq!(second.state.root()["files"]["retry"]["status"], "imported");
    assert_eq!(working_download.downloads, ["retry"]);
}

#[test]
fn manifest_failures_render_only_the_closed_failure_kind() {
    let tree = TempDir::new().unwrap();
    let credential = Credential;
    let clock = Clock;
    let mut catalogue = Catalogue {
        files: vec![file("matched", 1_725_000_000_000.0, 60_000.0)],
        fail: false,
    };
    let matches = FailingMatches;
    let mut writer = Writer::default();
    let mut seams = PlaudPreviewSeams {
        credential: &credential,
        catalogue: &mut catalogue,
        manifests: &matches,
        clock: &clock,
        state_writer: &mut writer,
    };

    let error = sync_plaud_preview(
        &PlaudSyncRequest::<SyncPreviewRequest>::new(tree.path().to_path_buf()),
        &mut seams,
    )
    .unwrap_err();
    assert_eq!(error, PlaudSyncError::Operation(PlaudFailureKind::Manifest));
    assert_eq!(format!("{error}"), "Plaud import matching failed");
}

#[test]
fn closed_transport_failures_cannot_persist_or_render_url_or_token_text() {
    let tree = TempDir::new().unwrap();
    let credential = Credential;
    let clock = Clock;
    let mut catalogue = Catalogue {
        files: vec![file("failed", 1_725_000_000_000.0, 60_000.0)],
        fail: false,
    };
    let matches = Matches(BTreeMap::new());
    let mut writer = Writer::default();
    let mut downloader = Downloader {
        downloads: Vec::new(),
        fail_download_for: Some("failed"),
    };
    let mut pipeline = PanicPipeline;
    let preview = PlaudPreviewSeams {
        credential: &credential,
        catalogue: &mut catalogue,
        manifests: &matches,
        clock: &clock,
        state_writer: &mut writer,
    };
    let mut seams = PlaudSaveSeams {
        preview,
        download: &mut downloader,
        pipeline: &mut pipeline,
    };
    let outcome = sync_plaud_save(
        &PlaudSyncRequest::<SyncSaveRequest>::new(tree.path().to_path_buf()),
        &mut seams,
    )
    .unwrap();
    let rendered = format!("{outcome:?}");
    assert_eq!(
        outcome.state.root()["files"]["failed"]["last_error"],
        "download failed"
    );
    assert!(!rendered.contains("credential-not-for-state"));
    assert!(!rendered.contains("signature=secret"));
    assert!(
        !format!("{}", PlaudSyncError::Operation(PlaudFailureKind::Download))
            .contains("signature=secret")
    );
}

struct SentinelCredential;
impl PlaudCredential for SentinelCredential {
    fn access_token(&self) -> Option<&str> {
        Some(SENTINEL)
    }
}

const SENTINEL: &str = "PLAUD-ACCESS-TOKEN-SENTINEL-DO-NOT-PERSIST";

/// Every regular file under `root`, so the assertion below covers the whole tree rather than
/// the one state file a reader would think to check.
fn every_file_under(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(&directory).expect("journal tree is readable") {
            let path = entry.expect("directory entry is readable").path();
            if path.is_dir() {
                pending.push(path);
            } else {
                found.push(path);
            }
        }
    }
    found
}

#[test]
fn credential_reaches_no_file_in_the_owner_s_journal_tree() {
    let tree = TempDir::new().unwrap();
    let credential = SentinelCredential;
    let clock = Clock;
    let mut catalogue = Catalogue {
        files: vec![file("matched", 1_725_000_000_000.5, 60_000.25)],
        fail: false,
    };
    let matches = Matches(BTreeMap::from([(
        "matched".to_owned(),
        "20240801_010203".to_owned(),
    )]));
    // The real writer, not the recording fake: this test is about bytes on disk, and a fake
    // state writer would make it pass without the journal ever being written to.
    let mut writer = FilesystemPlaudStateWriter;
    let mut downloader = Downloader::default();
    let mut pipeline = ImportedPipeline::default();
    let mut seams = PlaudSaveSeams {
        preview: PlaudPreviewSeams {
            credential: &credential,
            catalogue: &mut catalogue,
            manifests: &matches,
            clock: &clock,
            state_writer: &mut writer,
        },
        download: &mut downloader,
        pipeline: &mut pipeline,
    };
    let request = PlaudSyncRequest::<SyncSaveRequest>::new(tree.path().to_path_buf());

    let outcome = sync_plaud_save(&request, &mut seams).unwrap();

    let written = every_file_under(tree.path());

    // Positive control, and it is the point of the test rather than decoration. A tree walk
    // that visits nothing satisfies every "does not contain" assertion below, so prove the
    // instrument can both see files and find the sentinel before trusting its absence.
    assert!(
        !written.is_empty(),
        "walk found no files, so the sentinel checks below would pass vacuously"
    );
    let planted = tree.path().join("planted-control");
    std::fs::write(&planted, format!("leading {SENTINEL} trailing")).unwrap();
    let control = every_file_under(tree.path())
        .iter()
        .filter(|path| {
            String::from_utf8_lossy(&std::fs::read(path).unwrap_or_default()).contains(SENTINEL)
        })
        .count();
    assert_eq!(
        control, 1,
        "walk cannot detect a planted sentinel, so it cannot testify to its absence"
    );
    std::fs::remove_file(&planted).unwrap();

    for path in every_file_under(tree.path()) {
        let bytes = std::fs::read(&path).expect("written file is readable");
        assert!(
            !String::from_utf8_lossy(&bytes).contains(SENTINEL),
            "credential reached the owner's journal at {}",
            path.display()
        );
    }

    // The state file specifically must exist, or the walk proved nothing about the write path.
    assert!(
        written
            .iter()
            .any(|path| path == &state_path(tree.path(), BackendName::Plaud)),
        "sync did not write its state file, so no persistence path was exercised"
    );
    assert!(!format!("{outcome:?}").contains(SENTINEL));
    assert!(!format!("{:?}", outcome.errors).contains(SENTINEL));
}

fn file(id: &str, start_time: f64, duration: f64) -> PlaudFile {
    PlaudFile {
        id: id.to_owned(),
        filename: format!("{id} recording"),
        fullname: format!("{id}.opus"),
        filesize: 12,
        start_time,
        duration,
        is_trash: false,
    }
}

fn device_timestamp(seconds: i64) -> String {
    Timestamp::new(seconds, 0)
        .unwrap()
        .to_zoned_datetime(TimeZone::system())
        .strftime("%Y%m%d_%H%M%S")
        .to_string()
}

fn configure_utc(journal: &std::path::Path) {
    std::fs::create_dir_all(journal.join("config")).unwrap();
    std::fs::write(
        journal.join("config/journal.json"),
        r#"{"identity":{"timezone":"UTC"}}"#,
    )
    .unwrap();
}

/// Plaud's side of a recording: not ready, then a download that breaks off,
/// then the audio.
struct Slow {
    tries: usize,
    downloads: usize,
}
impl PlaudDownload for Slow {
    fn temporary_url(&mut self, _: &str, _: &str) -> Result<String, PlaudFailureKind> {
        self.tries += 1;
        if self.tries == 1 {
            return Err(PlaudFailureKind::AudioNotReady);
        }
        Ok("https://example.invalid/audio.opus".to_owned())
    }

    fn download(&mut self, _: &str, destination: &Path) -> Result<(), PlaudFailureKind> {
        if self.tries == 2 {
            return Err(PlaudFailureKind::Download);
        }
        self.downloads += 1;
        std::fs::write(destination, b"audio").map_err(|_| PlaudFailureKind::Download)
    }
}

/// Fails once, then answers as told.
struct SecondTime {
    calls: Vec<String>,
    answer: PipelineOutcome,
}
impl ImportPipeline for SecondTime {
    fn import_one(
        &mut self,
        request: PipelineImportRequest<'_>,
    ) -> Result<PipelineOutcome, String> {
        self.calls.push(request.timestamp.unwrap().to_owned());
        if self.calls.len() == 1 {
            return Err("import failed".to_owned());
        }
        Ok(self.answer.clone())
    }
}

/// Sync the recording `one`, and say how its entry stands.
fn sync_one(
    journal: &Path,
    download: &mut dyn PlaudDownload,
    pipeline: &mut dyn ImportPipeline,
) -> Value {
    let mut catalogue = Catalogue {
        files: vec![file("one", 1_725_000_000_000.0, 60_000.0)],
        fail: false,
    };
    let matches = Matches(BTreeMap::new());
    let mut writer = Writer::default();
    let mut seams = PlaudSaveSeams {
        preview: PlaudPreviewSeams {
            credential: &Credential,
            catalogue: &mut catalogue,
            manifests: &matches,
            clock: &Clock,
            state_writer: &mut writer,
        },
        download,
        pipeline,
    };
    let request = PlaudSyncRequest::<SyncSaveRequest>::new(journal.to_path_buf());
    let outcome = sync_plaud_save(&request, &mut seams).unwrap();
    solstone_core_import::write_sync_state(journal, &outcome.state).unwrap();
    outcome.state.root()["files"]["one"]["status"].clone()
}

/// Keep a download of the recording `one` at its moment, as a sync does.
fn keep_download(journal: &Path) -> PathBuf {
    let moment = solstone_core_import::validate_timestamp("20240830_064000").unwrap();
    let id = solstone_core_import::bind_import_record(journal, &moment, None)
        .unwrap()
        .import_id;
    let folder = journal.join("imports").join(id.as_str());
    let audio = folder.join("one.opus");
    std::fs::write(&audio, b"audio").unwrap();
    let mut record = solstone_core_import::read_import_metadata(journal, id.as_str()).unwrap();
    record.insert("source_hash".to_owned(), json!("hash"));
    record.insert("file_path".to_owned(), json!(audio));
    record.insert("plaud_file_id".to_owned(), json!("one"));
    solstone_core_import::write_import_metadata(journal, id.as_str(), &record).unwrap();
    folder
}

/// Earlier versions kept a copy for every sync of a recording that was already
/// in the journal, until no more fit.
#[test]
fn a_moment_full_of_earlier_copies_of_a_recording_needs_no_download() {
    let tree = TempDir::new().unwrap();
    configure_utc(tree.path());
    for _ in 0..60 {
        keep_download(tree.path());
    }
    let mut download = Slow {
        tries: 0,
        downloads: 0,
    };
    let mut pipeline = SecondTime {
        calls: Vec::new(),
        answer: PipelineOutcome::Skipped {
            reason: "AlreadyImported".to_owned(),
        },
    };
    let said: Vec<Value> = (0..3)
        .map(|_| sync_one(tree.path(), &mut download, &mut pipeline))
        .collect();
    assert_eq!(said, ["available", "skipped", "skipped"]);
    assert_eq!((download.tries, pipeline.calls.len()), (0, 2));
}

/// An import that brought part of the recording in keeps its record, which its
/// undo needs. The recording comes again in an import of its own.
#[test]
fn an_import_that_brought_something_in_is_neither_run_again_nor_dropped() {
    let tree = TempDir::new().unwrap();
    configure_utc(tree.path());
    let folder = keep_download(tree.path());
    let names = json!({"source_type": "audio", "segments": [
        {"day": "20240830", "stream": "import.audio", "segment": "064000_300"}
    ]});
    std::fs::write(folder.join("imported.json"), names.to_string()).unwrap();
    let mut download = Slow {
        tries: 2,
        downloads: 0,
    };
    let mut pipeline = SecondTime {
        calls: Vec::new(),
        answer: PipelineOutcome::Skipped {
            reason: "AlreadyImported".to_owned(),
        },
    };
    let said = [(); 2].map(|()| sync_one(tree.path(), &mut download, &mut pipeline));
    assert_eq!(said, ["available", "skipped"]);
    assert_eq!(download.downloads, 1);
    let id = folder.file_name().unwrap().to_str().unwrap();
    assert!(pipeline.calls.iter().all(|call| call != id));
    let left = std::fs::read(folder.join("imported.json")).unwrap();
    assert_eq!(left, names.to_string().into_bytes());
    assert!(folder.join("import.json").is_file() && folder.join("one.opus").is_file());
}

#[test]
fn trying_a_recording_again_leaves_one_import_and_one_download() {
    for (answer, status, imports_left) in [
        (PipelineOutcome::Imported, "imported", 1),
        (
            PipelineOutcome::Skipped {
                reason: "AlreadyImported".to_owned(),
            },
            "skipped",
            0,
        ),
    ] {
        let tree = TempDir::new().unwrap();
        configure_utc(tree.path());
        let slots = || {
            std::fs::read_dir(tree.path().join("imports")).map_or(0, |found| {
                found
                    .filter_map(Result::ok)
                    .filter(|entry| entry.path().join("import.json").is_file())
                    .count()
            })
        };
        // Earlier versions left an empty import for every try, until none fit.
        let taken = solstone_core_import::validate_timestamp("20240830_064000").unwrap();
        let records: Vec<PathBuf> = (0..60)
            .map(|_| {
                let bound = solstone_core_import::bind_import_record(tree.path(), &taken, None);
                let id = bound.unwrap().import_id.as_str().to_owned();
                tree.path().join("imports").join(id).join("import.json")
            })
            .collect();
        assert!(solstone_core_import::bind_import_record(tree.path(), &taken, None).is_err());
        // Before 2.0.85 it held two ids and no more. One that says anything else is
        // another import's.
        let change = |at: usize, field: &str, value: Option<&str>| {
            let bytes = std::fs::read(&records[at]).unwrap();
            let mut record: Value = serde_json::from_slice(&bytes).unwrap();
            let fields = record.as_object_mut().unwrap();
            match value {
                Some(value) => fields.insert(field.to_owned(), json!(value)),
                None => fields.remove(field),
            };
            std::fs::write(&records[at], record.to_string()).unwrap();
            record.to_string()
        };
        change(1, "originals_policy_v1", None);
        let kept = [
            (2, change(2, "setting", Some("speakers"))),
            (3, change(3, "source_timestamp", Some("20240830_063959"))),
            (4, change(4, "import_id", Some("20240830_063959"))),
        ];

        let mut download = Slow {
            tries: 0,
            downloads: 0,
        };
        let mut pipeline = SecondTime {
            calls: Vec::new(),
            answer,
        };
        let mut left = Vec::new();
        let mut last = None;
        for _ in 0..5 {
            last = Some(sync_one(tree.path(), &mut download, &mut pipeline));
            left.push(slots());
        }
        assert_eq!(last.unwrap(), status);
        // Not ready, broken off, not imported, then done, then nothing to do.
        assert_eq!(left, [60, 3, 4, 3 + imports_left, 3 + imports_left]);
        for (at, record) in kept {
            assert_eq!(std::fs::read_to_string(&records[at]).unwrap(), record);
        }
        assert_eq!(download.downloads, 1);
        assert_eq!(pipeline.calls.len(), 2);
        assert_eq!(pipeline.calls[0], pipeline.calls[1]);
    }
}

struct StoppingPipeline {
    stop: solstone_core_import::WorkStop,
    calls: RefCell<Vec<String>>,
}

impl ImportPipeline for StoppingPipeline {
    fn import_one(
        &mut self,
        request: PipelineImportRequest<'_>,
    ) -> Result<PipelineOutcome, String> {
        self.calls
            .borrow_mut()
            .push(request.source.display().to_string());
        self.stop.request();
        Ok(PipelineOutcome::Imported)
    }
}

#[test]
fn stop_after_the_first_download_does_not_start_the_next_one() {
    let tree = TempDir::new().unwrap();
    let stop = solstone_core_import::WorkStop::new();
    let _guard = solstone_core_import::WorkStopGuard::install(&stop);
    let credential = Credential;
    let clock = Clock;
    let mut catalogue = Catalogue {
        files: vec![
            file("old", 1_725_000_000_000.0, 60_000.0),
            file("new", 1_726_000_000_000.0, 60_000.0),
        ],
        fail: false,
    };
    let matches = Matches(BTreeMap::new());
    let mut writer = Writer::default();
    let mut downloader = Downloader::default();
    let mut pipeline = StoppingPipeline {
        stop: stop.clone(),
        calls: RefCell::new(Vec::new()),
    };
    let preview = PlaudPreviewSeams {
        credential: &credential,
        catalogue: &mut catalogue,
        manifests: &matches,
        clock: &clock,
        state_writer: &mut writer,
    };
    let mut seams = PlaudSaveSeams {
        preview,
        download: &mut downloader,
        pipeline: &mut pipeline,
    };
    let outcome = sync_plaud_save(
        &PlaudSyncRequest::<SyncSaveRequest>::new(tree.path().to_path_buf()),
        &mut seams,
    )
    .unwrap();
    assert_eq!(downloader.downloads, ["new"]);
    assert_eq!(pipeline.calls.borrow().len(), 1);
    assert!(outcome.stopped);
    assert_eq!(outcome.downloaded, 1);
    assert_eq!(outcome.state.root()["files"]["new"]["status"], "imported");
    assert_eq!(outcome.state.root()["files"]["old"]["status"], "available");
    assert_eq!(writer.checkpoints.len(), 2);
    assert_eq!(
        writer.checkpoints[0].root()["files"]["new"]["status"],
        "imported"
    );
    assert_eq!(
        writer.checkpoints[0].root()["files"]["old"]["status"],
        "available"
    );
}

#[cfg(all(test, feature = "full-tests"))]
struct StoppingDownload {
    stop: solstone_core_import::WorkStop,
    downloads: Vec<String>,
    retained: Option<std::path::PathBuf>,
}

#[cfg(all(test, feature = "full-tests"))]
impl PlaudDownload for StoppingDownload {
    fn temporary_url(&mut self, _: &str, file_id: &str) -> Result<String, PlaudFailureKind> {
        Ok(format!(
            "https://example.invalid/{file_id}?signature=secret"
        ))
    }

    fn download(&mut self, url: &str, destination: &Path) -> Result<(), PlaudFailureKind> {
        let file_id = url
            .strip_prefix("https://example.invalid/")
            .and_then(|value| value.split('?').next())
            .unwrap()
            .to_owned();
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(destination, b"retained-original").unwrap();
        self.retained = Some(destination.to_path_buf());
        self.downloads.push(file_id);
        self.stop.request();
        Ok(())
    }
}

#[cfg(all(test, feature = "full-tests"))]
struct CountingPipeline(Cell<u8>);

#[cfg(all(test, feature = "full-tests"))]
impl ImportPipeline for CountingPipeline {
    fn import_one(&mut self, _: PipelineImportRequest<'_>) -> Result<PipelineOutcome, String> {
        self.0.set(self.0.get() + 1);
        Ok(PipelineOutcome::Imported)
    }
}

#[cfg(all(test, feature = "full-tests"))]
#[test]
fn stop_during_the_download_keeps_the_file_and_does_not_start_import() {
    let tree = TempDir::new().unwrap();
    let stop = solstone_core_import::WorkStop::new();
    let _guard = solstone_core_import::WorkStopGuard::install(&stop);
    let credential = Credential;
    let clock = Clock;
    let mut catalogue = Catalogue {
        files: vec![
            file("old", 1_725_000_000_000.0, 60_000.0),
            file("new", 1_726_000_000_000.0, 60_000.0),
        ],
        fail: false,
    };
    let matches = Matches(BTreeMap::new());
    let mut writer = Writer::default();
    let mut downloader = StoppingDownload {
        stop: stop.clone(),
        downloads: Vec::new(),
        retained: None,
    };
    let mut pipeline = CountingPipeline(Cell::new(0));
    let preview = PlaudPreviewSeams {
        credential: &credential,
        catalogue: &mut catalogue,
        manifests: &matches,
        clock: &clock,
        state_writer: &mut writer,
    };
    let mut seams = PlaudSaveSeams {
        preview,
        download: &mut downloader,
        pipeline: &mut pipeline,
    };
    let outcome = sync_plaud_save(
        &PlaudSyncRequest::<SyncSaveRequest>::new(tree.path().to_path_buf()),
        &mut seams,
    )
    .unwrap();
    assert_eq!(downloader.downloads, ["new"]);
    assert_eq!(pipeline.0.get(), 0);
    assert!(outcome.stopped);
    assert_eq!(outcome.downloaded, 0);
    assert!(outcome.errors.is_empty());
    assert_eq!(outcome.state.root()["files"]["new"]["status"], "available");
    assert!(
        outcome.state.root()["files"]["new"]
            .get("last_error")
            .is_none()
    );
    assert_eq!(outcome.state.root()["files"]["old"]["status"], "available");
    let retained = downloader.retained.expect("download wrote a file");
    assert_eq!(std::fs::read(&retained).unwrap(), b"retained-original");
    assert_eq!(writer.checkpoints.len(), 1);
}

#[test]
fn transient_download_and_audio_not_ready_never_set_last_error_code_and_progress_clears_stale() {
    struct AudioNotReadyDownloader;
    impl PlaudDownload for AudioNotReadyDownloader {
        fn temporary_url(&mut self, _: &str, file_id: &str) -> Result<String, PlaudFailureKind> {
            if file_id == "not_ready" {
                return Err(PlaudFailureKind::AudioNotReady);
            }
            Ok(format!("https://example.invalid/{file_id}"))
        }
        fn download(&mut self, _: &str, _: &Path) -> Result<(), PlaudFailureKind> {
            Err(PlaudFailureKind::Download)
        }
    }

    // 1. AudioNotReady and Download failures must leave `last_error_code` absent.
    let tree = TempDir::new().unwrap();
    let credential = Credential;
    let clock = Clock;
    let mut catalogue = Catalogue {
        files: vec![
            file("not_ready", 1_725_000_000_000.0, 60_000.0),
            file("dl_fail", 1_726_000_000_000.0, 60_000.0),
        ],
        fail: false,
    };
    let matches = Matches(BTreeMap::new());
    let mut writer = Writer::default();
    let mut downloader = AudioNotReadyDownloader;
    let mut pipeline = ImportedPipeline::default();
    let mut seams = PlaudSaveSeams {
        preview: PlaudPreviewSeams {
            credential: &credential,
            catalogue: &mut catalogue,
            manifests: &matches,
            clock: &clock,
            state_writer: &mut writer,
        },
        download: &mut downloader,
        pipeline: &mut pipeline,
    };
    let outcome = sync_plaud_save(
        &PlaudSyncRequest::<SyncSaveRequest>::new(tree.path().to_path_buf()),
        &mut seams,
    )
    .unwrap();
    assert_eq!(outcome.downloaded, 0);
    assert_eq!(outcome.errors.len(), 2);
    assert!(
        outcome.state.root().get("last_error_code").is_none(),
        "transient AudioNotReady/Download errors must never write last_error_code"
    );

    // 2. When stale actionable `last_error_code` is present on disk, an interrupted run that
    //    already imported >= 1 file clears `last_error_code`.
    let tree2 = TempDir::new().unwrap();
    let mut stale = SyncState::empty(BackendName::Plaud);
    stale
        .root_mut()
        .insert("last_error_code".to_owned(), serde_json::json!("storage"));
    let path2 = state_path(tree2.path(), BackendName::Plaud);
    std::fs::create_dir_all(path2.parent().unwrap()).unwrap();
    std::fs::write(&path2, serde_json::to_vec(stale.root()).unwrap()).unwrap();
    let stop = solstone_core_import::WorkStop::new();
    let _guard = solstone_core_import::WorkStopGuard::install(&stop);
    let mut catalogue2 = Catalogue {
        files: vec![
            file("old", 1_725_000_000_000.0, 60_000.0),
            file("new", 1_726_000_000_000.0, 60_000.0),
        ],
        fail: false,
    };
    let mut writer2 = Writer::default();
    let mut downloader2 = Downloader::default();
    let mut pipeline2 = StoppingPipeline {
        stop: stop.clone(),
        calls: RefCell::new(Vec::new()),
    };
    let mut seams2 = PlaudSaveSeams {
        preview: PlaudPreviewSeams {
            credential: &credential,
            catalogue: &mut catalogue2,
            manifests: &matches,
            clock: &clock,
            state_writer: &mut writer2,
        },
        download: &mut downloader2,
        pipeline: &mut pipeline2,
    };
    let outcome2 = sync_plaud_save(
        &PlaudSyncRequest::<SyncSaveRequest>::new(tree2.path().to_path_buf()),
        &mut seams2,
    )
    .unwrap();
    assert!(outcome2.stopped);
    assert_eq!(outcome2.downloaded, 1);
    assert!(
        outcome2.state.root().get("last_error_code").is_none(),
        "making download progress before stopping must clear stale last_error_code"
    );

    // 3. Negative twin: stopping before any file completes preserves the prior actionable code.
    let tree3 = TempDir::new().unwrap();
    let path3 = state_path(tree3.path(), BackendName::Plaud);
    std::fs::create_dir_all(path3.parent().unwrap()).unwrap();
    std::fs::write(&path3, serde_json::to_vec(stale.root()).unwrap()).unwrap();
    let mut catalogue3 = Catalogue {
        files: vec![file("new", 1_726_000_000_000.0, 60_000.0)],
        fail: false,
    };
    let mut writer3 = Writer::default();
    let mut downloader3 = Downloader::default();
    let mut pipeline3 = ImportedPipeline::default();
    let mut seams3 = PlaudSaveSeams {
        preview: PlaudPreviewSeams {
            credential: &credential,
            catalogue: &mut catalogue3,
            manifests: &matches,
            clock: &clock,
            state_writer: &mut writer3,
        },
        download: &mut downloader3,
        pipeline: &mut pipeline3,
    };
    let outcome3 = sync_plaud_save(
        &PlaudSyncRequest::<SyncSaveRequest>::new(tree3.path().to_path_buf()),
        &mut seams3,
    )
    .unwrap();
    assert!(outcome3.stopped);
    assert_eq!(outcome3.downloaded, 0);
    assert_eq!(
        outcome3.state.root().get("last_error_code"),
        Some(&serde_json::json!("storage")),
        "stopping before any download completes must preserve prior actionable last_error_code"
    );
}
