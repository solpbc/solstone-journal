// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Receipts, leases and Sense against held locks. Nothing waits on entity trust
//! under the holding lock, and a busy lock is told apart from a broken index.
//!
//! Every trust hold here is taken on its own thread or through the raw lock
//! file, never on the thread under test, where it would simply re-enter.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use solstone_core_entity::faceprints::photo_match::PhotoFaceCandidate;
use solstone_core_format::content::{LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_READ, LIBRARY_PHOTO_RESULT};
use solstone_core_import::publish::{CreatedSegment, PublicationOperations, QueueFileOutcome};
use solstone_core_segment::photo_observation::library_photo_is_private;
use solstone_core_segment::{StreamAdvance, UnboundStreamAdvanceError};

use super::receipt::{footprint, kept, photo_segments, receive, set_up};
use super::*;

/// Sense waits 250 ms for trust under the holding lock; the rest is slack for
/// a loaded host. Waiting without bound, as before, still fails.
const DEFER_WITHIN: Duration = Duration::from_secs(2);

struct WarnLog;
static LOGGER: WarnLog = WarnLog;
static LOGGER_INIT: std::sync::Once = std::sync::Once::new();
// Keyed by the logging thread: other tests in the process log at the same time.
static WARNINGS: Mutex<Vec<(thread::ThreadId, log::Level, String)>> = Mutex::new(Vec::new());

impl log::Log for WarnLog {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Warn
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            WARNINGS.lock().unwrap_or_else(|e| e.into_inner()).push((
                thread::current().id(),
                record.level(),
                record.args().to_string(),
            ));
        }
    }

    fn flush(&self) {}
}

/// Warnings this thread logged since it last asked.
fn own_warnings() -> Vec<(log::Level, String)> {
    LOGGER_INIT.call_once(|| {
        let _ = log::set_logger(&LOGGER);
        log::set_max_level(log::LevelFilter::Warn);
    });
    let me = thread::current().id();
    let mut all = WARNINGS.lock().unwrap_or_else(|e| e.into_inner());
    let (mine, rest): (Vec<_>, Vec<_>) = all.drain(..).partition(|(id, _, _)| *id == me);
    *all = rest;
    mine.into_iter()
        .map(|(_, level, line)| (level, line))
        .collect()
}

fn warned(logs: &[(log::Level, String)], key: &str) -> usize {
    logs.iter()
        .filter(|(level, line)| *level == log::Level::Warn && line.starts_with(key))
        .count()
}

type Finished<T> = (T, Vec<(log::Level, String)>, Instant);

/// Run `work` on its own thread, returning its result, its warnings and when it returned.
fn spawn_timed<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> mpsc::Receiver<Finished<T>> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        own_warnings();
        let out = work();
        let done = Instant::now();
        let _ = tx.send((out, own_warnings(), done));
    });
    rx
}

/// A call the old tree could block on: wait for it at most `limit`.
fn on_worker<T: Send + 'static>(
    limit: Duration,
    work: impl FnOnce() -> T + Send + 'static,
) -> Finished<T> {
    spawn_timed(work)
        .recv_timeout(limit)
        .expect("the call blocked")
}

#[derive(Clone, Copy, Debug)]
enum Holder {
    /// Another thread of this process, through the in-process coordinator.
    Thread,
    /// The lock file itself, as another process holds it.
    Raw,
}

/// Entity trust held on its own thread until dropped.
struct Held {
    release: Option<mpsc::Sender<()>>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Drop for Held {
    fn drop(&mut self) {
        drop(self.release.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn hold_trust(journal: &Path, holder: Holder) -> Held {
    let journal = journal.to_path_buf();
    let (held_tx, held_rx) = mpsc::channel();
    let (release, release_rx) = mpsc::channel::<()>();
    let thread = thread::spawn(move || {
        let guard: Box<dyn std::any::Any> = match holder {
            Holder::Thread => {
                Box::new(solstone_core_entity::hold_entity_trust_lock(&journal).unwrap())
            }
            Holder::Raw => Box::new(
                solstone_core_entity::hold_entity_trust_lock_raw_for_test(&journal).unwrap(),
            ),
        };
        held_tx.send(()).unwrap();
        let _ = release_rx.recv();
        drop(guard);
    });
    held_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("trust was not taken");
    Held {
        release: Some(release),
        thread: Some(thread),
    }
}

type Hook = Mutex<Option<Box<dyn FnOnce() + Send>>>;

fn run_once(hook: &Hook) {
    let hook = hook.lock().unwrap().take();
    if let Some(hook) = hook {
        hook();
    }
}

/// A detector that runs `hook` on its first call, then answers as `inner`.
struct HookDetector {
    inner: StubDetector,
    hook: Hook,
}

impl HookDetector {
    fn new(inner: StubDetector, hook: impl FnOnce() + Send + 'static) -> Self {
        Self {
            inner,
            hook: Mutex::new(Some(Box::new(hook))),
        }
    }
}

impl PhotoFaceDetector for HookDetector {
    fn detect_photo(
        &self,
        path: &Path,
        journal: Option<&Path>,
        crops: bool,
    ) -> Result<DetectedPhotoFaces, solstone_core_import_sources::photo_faces::PhotoFaceError> {
        run_once(&self.hook);
        self.inner.detect_photo(path, journal, crops)
    }

    fn detect_photos_batch(
        &self,
        paths: &[PathBuf],
        journal: Option<&Path>,
        crops: bool,
    ) -> Result<
        Vec<solstone_core_import_sources::photo_faces::PhotoFaceBatchResult>,
        solstone_core_import_sources::photo_faces::PhotoFaceError,
    > {
        run_once(&self.hook);
        Ok(paths
            .iter()
            .map(|path| (path.clone(), self.inner.detect_photo(path, journal, crops)))
            .collect())
    }
}

/// Native publication that runs `hook` when the installed photo touches its stream marker.
struct HookPublication {
    hook: Hook,
}

impl HookPublication {
    fn new(hook: impl FnOnce() + Send + 'static) -> Self {
        Self {
            hook: Mutex::new(Some(Box::new(hook))),
        }
    }
}

impl PublicationOperations for HookPublication {
    fn advance_stream(
        &self,
        journal: &Path,
        segment: &CreatedSegment,
    ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
        NativePublicationOperations.advance_stream(journal, segment)
    }
    fn enqueue_path(&self, journal: &Path, path: &Path) -> Result<QueueFileOutcome, String> {
        NativePublicationOperations.enqueue_path(journal, path)
    }
    fn touch_stream_health_marker(&self, journal: &Path, day: &str) -> Result<(), String> {
        run_once(&self.hook);
        NativePublicationOperations.touch_stream_health_marker(journal, day)
    }
    fn touch_body_marker(&self, journal: &Path, day: &str) -> Result<(), String> {
        NativePublicationOperations.touch_body_marker(journal, day)
    }
    fn emit_observed(
        &self,
        journal: &Path,
        revision: Option<&str>,
        day: &str,
        segment: &str,
        stream: &str,
    ) {
        NativePublicationOperations.emit_observed(journal, revision, day, segment, stream);
    }
    fn emit_enrichment_ready(
        &self,
        journal: &Path,
        revision: Option<&str>,
        import_id: &str,
        importer: &str,
        days: &[String],
        entries_written: u64,
    ) {
        NativePublicationOperations.emit_enrichment_ready(
            journal,
            revision,
            import_id,
            importer,
            days,
            entries_written,
        );
    }
    fn emit_drain(&self, journal: &Path, revision: Option<&str>, day: &str) {
        NativePublicationOperations.emit_drain(journal, revision, day);
    }
}

/// Vision that notes when each read starts.
struct MarkWire(Mutex<mpsc::Sender<Instant>>);

impl WireClient for MarkWire {
    fn execute(&self, _: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
        let _ = self.0.lock().unwrap().send(Instant::now());
        Ok(generated(
            r#"{"description":"Friends at a cafe table.","visible_text":null,"belonging_class":"lived_moment"}"#,
        ))
    }
}

fn mark_wire() -> (MarkWire, mpsc::Receiver<Instant>) {
    let (tx, rx) = mpsc::channel();
    (MarkWire(Mutex::new(tx)), rx)
}

fn sees(encoder: &Encoder, dim: usize) -> StubDetector {
    StubDetector {
        encoder: encoder.clone(),
        faces: vec![PhotoFaceCandidate {
            face_idx: 0,
            bbox: [100.0, 90.0, 88.0, 88.0],
            det_score: 0.96,
            sharpness: 350.0,
            quality: 0.90,
            embedding: unit_vec(dim),
            crop_jpeg: Some(distinct_jpeg(77)),
        }],
    }
}

/// Every file under `dir` with its bytes.
fn tree(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(next) = stack.pop() {
        for entry in fs::read_dir(&next).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.insert(path.clone(), fs::read(&path).unwrap());
            }
        }
    }
    out
}

/// Installed originals (`original*.jpg`) or transcripts (`*transcript.md`) in `dir`.
fn named(dir: &Path, kind: &str) -> usize {
    fs::read_dir(dir)
        .unwrap()
        .flatten()
        .filter(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            match kind {
                "original" => name.starts_with("original") && name.ends_with(".jpg"),
                _ => name.ends_with("transcript.md"),
            }
        })
        .count()
}

fn status(dir: &Path) -> String {
    let result: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
    result["status"].as_str().unwrap().to_owned()
}

/// Seed a person under a second encoder in `scratch`, then move them into
/// `journal`: the meeting index can no longer load.
fn break_encoders(journal: &Path, scratch: &Path) {
    seed_person(scratch, "zed", "Zed", 9, 3, "another-encoder-sha256");
    fs::rename(scratch.join("entities/zed"), journal.join("entities/zed")).unwrap();
}

struct Photos {
    _temp: tempfile::TempDir,
    journal: PathBuf,
    encoder: Encoder,
    raws: Vec<PathBuf>,
}

/// `count` others' photos received and waiting for Sense, with `people`
/// (entity id, embedding dimension) in the meeting index. The owner's own
/// photo `own` is selected but not yet received.
fn received_photos(people: &[(&str, usize)], count: usize) -> Photos {
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path().to_path_buf();
    let mut encoder = None;
    for (id, dim) in people {
        encoder = Some(seed_meeting_person(&journal, id, id, *dim));
    }
    let encoder = encoder.unwrap();
    let mut rows = vec![kept("own", "2026-11-19T17:00:00Z")];
    for i in 0..count {
        rows.push(make_row(
            &format!("saved-{i}"),
            &format!("2026-11-19T18:{i:02}:00Z"),
            &[SMART_RECENTLY_SAVED],
        ));
    }
    set_up(&journal, rows, RangeSpec::Preset("all".into()));
    let raws = (0..count)
        .map(|i| {
            match receive_photo_copy(
                &journal,
                "phone",
                &format!("saved-{i}"),
                None,
                &distinct_jpeg(10 + i as u8),
                None,
            )
            .unwrap()
            {
                CopyIngestOutcome::Received { day, segment, .. } => journal
                    .join("chronicle")
                    .join(day)
                    .join(PHOTOS_SOURCE)
                    .join(segment)
                    .join(LIBRARY_PHOTO_RAW),
                other => panic!("expected a receipt, got {other:?}"),
            }
        })
        .collect();
    Photos {
        _temp: temp,
        journal,
        encoder,
        raws,
    }
}

/// Start a receipt of `own` while Sense sits at its re-check, which begins
/// just after the read marked `reached`.
fn receive_during_recheck(journal: &Path, reached: Instant) -> Instant {
    thread::sleep(Duration::from_millis(100).saturating_sub(reached.elapsed()));
    let started = Instant::now();
    let journal = journal.to_path_buf();
    let (outcome, _, _) = on_worker(Duration::from_secs(2), move || {
        receive(&journal, "phone", "own")
    });
    assert!(
        matches!(
            outcome,
            Ok(CopyIngestOutcome::Received {
                duplicate: false,
                ..
            })
        ),
        "{outcome:?}"
    );
    started
}

/// The deferral wrote only the saved vision read, not yet publishing.
fn only_saved_read(segment: &Path, mut before: BTreeMap<PathBuf, Vec<u8>>) {
    let after = tree(segment);
    let read = segment.join(LIBRARY_PHOTO_READ);
    let saved: serde_json::Value = serde_json::from_slice(&after[&read]).unwrap();
    assert_eq!(saved["publishing"], false);
    before.insert(read.clone(), after[&read].clone());
    assert_eq!(after, before);
}

fn noise_jpeg() -> Vec<u8> {
    let mut state = 2_654_435_761u32;
    let pixels = ImageBuffer::from_fn(256, 256, |_, _| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        Rgb([state as u8, (state >> 8) as u8, (state >> 16) as u8])
    });
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, 92)
        .encode_image(&DynamicImage::ImageRgb8(pixels))
        .unwrap();
    out
}

#[test]
fn every_selected_copy_is_received_past_the_former_count_and_byte_marks() {
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path();
    seed_meeting_person(journal, "alice", "Alice", 3);
    let at = |i: usize| format!("2026-11-19T{:02}:{:02}:00Z", 8 + i / 60, i % 60);
    let mut rows: Vec<_> = (0..200)
        .map(|i| kept(&format!("own-{i}"), &at(i)))
        .collect();
    rows.extend(
        (200..300).map(|i| make_row(&format!("saved-{i}"), &at(i), &[SMART_RECENTLY_SAVED])),
    );
    set_up(journal, rows, RangeSpec::Preset("all".into()));

    let mut received = Vec::new();
    let mut conditional = 0;
    let mut bytes = 0;
    let mut jpeg = noise_jpeg();
    // JFIF units zero means aspect ratio only. Vary equal X/Y densities
    // for distinct source hashes without encoding the same size raster 300 times.
    assert!(jpeg.starts_with(b"\xff\xd8\xff\xe0\x00\x10JFIF\0"));
    assert_eq!(jpeg[13], 0);
    while received.len() < 300 {
        let page = lease_wanted(journal, "phone", 20, None).unwrap();
        assert!(!page.backpressured);
        assert_eq!(page.wanted.len(), 20.min(300 - received.len()));
        for item in page.wanted {
            let density = (received.len() as u16 + 1).to_be_bytes();
            jpeg[14..16].copy_from_slice(&density);
            jpeg[16..18].copy_from_slice(&density);
            bytes += jpeg.len();
            let Ok(CopyIngestOutcome::Received {
                day,
                segment,
                duplicate: false,
                ..
            }) = receive_photo_copy(journal, "phone", &item.asset_id, None, &jpeg, None)
            else {
                panic!("{} was not received", item.asset_id);
            };
            conditional += usize::from(item.reason_kind == "others_face_check");
            received.push(
                journal
                    .join("chronicle")
                    .join(day)
                    .join(PHOTOS_SOURCE)
                    .join(segment),
            );
        }
    }
    assert_eq!(conditional, 100);
    assert!(bytes > 32 << 20, "{bytes} bytes");
    assert_eq!(photo_segments(journal).len(), 300);
    for dir in &received {
        assert!(dir.join(LIBRARY_PHOTO_RAW).is_file());
        assert!(
            !solstone_core_callosum::read_device_ingest_events(dir)
                .unwrap()
                .records
                .is_empty()
        );
    }
    assert_eq!(
        dashboard_state(journal).unwrap().progress.pending_analysis,
        300
    );
}

#[test]
fn a_receipt_that_cannot_take_the_holding_lock_asks_to_be_sent_again() {
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path().to_path_buf();
    set_up(
        &journal,
        vec![kept("own", "2026-11-19T18:00:00Z")],
        RangeSpec::Preset("all".into()),
    );
    let (held_tx, held_rx) = mpsc::channel();
    let (release, release_rx) = mpsc::channel::<()>();
    let holder = {
        let journal = journal.clone();
        thread::spawn(move || {
            let _holding = crate::holding::lock_holding(&journal).unwrap();
            held_tx.send(()).unwrap();
            let _ = release_rx.recv();
        })
    };
    held_rx.recv().unwrap();
    crate::holding::HOLDING_LOCK_TIMEOUT.with(|t| t.set(Duration::from_millis(100)));
    let before = footprint(&journal);
    let outcome = receive(&journal, "phone", "own");
    assert!(
        matches!(outcome, Err(PhotoCopyError::Retry(_))),
        "{outcome:?}"
    );
    assert_eq!(footprint(&journal), before);
    drop(release);
    holder.join().unwrap();
    assert!(matches!(
        receive(&journal, "phone", "own"),
        Ok(CopyIngestOutcome::Received {
            duplicate: false,
            ..
        })
    ));
}

#[test]
fn the_lease_offers_no_others_photos_while_trust_is_busy() {
    let others = |page: &crate::types::WantedResponse| {
        page.wanted
            .iter()
            .filter(|w| w.reason_kind == "others_face_check")
            .count()
    };
    let rows = || {
        let mut rows = vec![kept("own", "2026-11-19T17:00:00Z")];
        rows.extend((0..3).map(|i| {
            make_row(
                &format!("saved-{i}"),
                &format!("2026-11-19T18:0{i}:00Z"),
                &[SMART_RECENTLY_SAVED],
            )
        }));
        rows
    };
    let lease = |journal: &Path| {
        let journal = journal.to_path_buf();
        on_worker(Duration::from_secs(1), move || {
            lease_wanted(&journal, "phone", 20, None).unwrap()
        })
    };

    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path();
    seed_meeting_person(journal, "alice", "Alice", 3);
    set_up(journal, rows(), RangeSpec::Preset("all".into()));
    for holder in [Holder::Thread, Holder::Raw] {
        let held = hold_trust(journal, holder);
        let (page, logs, _) = lease(journal);
        assert_eq!(others(&page), 0, "{holder:?}");
        assert!(!page.backpressured);
        assert_eq!(
            warned(&logs, "photos_lease_trust_busy"),
            1,
            "{holder:?} {logs:?}"
        );
        drop(held);
    }
    let (page, logs, _) = lease(journal);
    assert_eq!(others(&page), 3);
    assert_eq!(warned(&logs, "photos_lease_trust_busy"), 0);

    // Faceprints, but nobody the index admits.
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path();
    seed_person(journal, "brief", "Brief", 3, 1, "test-sface-sha256");
    set_up(journal, rows(), RangeSpec::Preset("all".into()));
    let (page, logs, _) = lease(journal);
    assert_eq!(others(&page), 0);
    assert_eq!(warned(&logs, "photos_lease_trust_busy"), 0);

    // An index that cannot load offers none, as before, and is not busy.
    let temp = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let journal = temp.path();
    seed_meeting_person(journal, "alice", "Alice", 3);
    break_encoders(journal, scratch.path());
    set_up(journal, rows(), RangeSpec::Preset("all".into()));
    let (page, logs, _) = lease(journal);
    assert_eq!(others(&page), 0);
    assert_eq!(page.wanted.len(), 1);
    assert_eq!(warned(&logs, "photos_lease_trust_busy"), 0);
}

#[test]
fn a_busy_recheck_defers_the_photo_without_holding_up_receipts() {
    let photos = received_photos(&[("alice", 3)], 1);
    let journal = photos.journal.clone();
    let raw = photos.raws[0].clone();
    let segment = raw.parent().unwrap().to_path_buf();
    let (held_tx, held_rx) = mpsc::channel();
    let detector = {
        let journal = journal.clone();
        let segment = segment.clone();
        HookDetector::new(sees(&photos.encoder, 3), move || {
            let held = hold_trust(&journal, Holder::Thread);
            let _ = held_tx.send((held, tree(&segment)));
        })
    };
    let (wire, reads) = mark_wire();
    let sense = {
        let journal = journal.clone();
        let raw = raw.clone();
        spawn_timed(move || process_raw_photo_with(&journal, &raw, &wire, &detector, &|| false))
    };
    let reached = reads.recv_timeout(Duration::from_secs(5)).unwrap();
    let receipt = receive_during_recheck(&journal, reached);
    let (result, logs, done) = sense
        .recv_timeout(Duration::from_secs(5))
        .expect("Sense blocked on entity trust");
    assert_eq!(result, Ok(false));
    // The receipt began while Sense sat at its re-check, under the holding lock.
    assert!(receipt < done);
    assert!(done.duration_since(reached) <= DEFER_WITHIN);
    assert_eq!(warned(&logs, "library_photo_trust_busy"), 1, "{logs:?}");
    let (held, before) = held_rx.recv().unwrap();
    only_saved_read(&segment, before);

    // The next pass reuses the saved read: no second vision call.
    drop(held);
    let (wire, reads) = mark_wire();
    assert_eq!(
        process_raw_photo_with(&journal, &raw, &wire, &sees(&photos.encoder, 3), &|| false),
        Ok(true)
    );
    assert_eq!(reads.try_iter().count(), 0);
    assert_eq!(status(&segment), "kept");
}

#[test]
fn a_busy_recheck_defers_each_photo_of_a_batch() {
    let photos = received_photos(&[("alice", 3)], 2);
    let journal = photos.journal.clone();
    let segments: Vec<_> = photos
        .raws
        .iter()
        .map(|raw| raw.parent().unwrap().to_path_buf())
        .collect();
    let (held_tx, held_rx) = mpsc::channel();
    let detector = {
        let journal = journal.clone();
        let segments = segments.clone();
        HookDetector::new(sees(&photos.encoder, 3), move || {
            let held = hold_trust(&journal, Holder::Raw);
            let _ = held_tx.send((held, segments.iter().map(|s| tree(s)).collect::<Vec<_>>()));
        })
    };
    let (wire, reads) = mark_wire();
    let sense = {
        let journal = journal.clone();
        let raws = photos.raws.clone();
        spawn_timed(move || {
            process_raw_photo_batch_with(&journal, &raws, &wire, &detector, &|| false)
        })
    };
    let first = reads.recv_timeout(Duration::from_secs(5)).unwrap();
    let receipt = receive_during_recheck(&journal, first);
    let (results, logs, done) = sense
        .recv_timeout(Duration::from_secs(5))
        .expect("Sense blocked on entity trust");
    assert_eq!(results, vec![Ok(false), Ok(false)]);
    assert!(receipt < done);
    let last = reads.try_iter().last().unwrap();
    assert!(done.duration_since(last) <= DEFER_WITHIN);
    assert!(done.duration_since(first) <= DEFER_WITHIN * 2);
    assert_eq!(warned(&logs, "library_photo_trust_busy"), 2, "{logs:?}");
    let (_held, before) = held_rx.recv().unwrap();
    for (segment, before) in segments.iter().zip(before) {
        only_saved_read(segment, before);
    }
}

#[test]
fn a_busy_final_boundary_leaves_the_installed_photo_private_for_the_next_pass() {
    for holder in [Holder::Thread, Holder::Raw] {
        let photos = received_photos(&[("alice", 3)], 1);
        let journal = photos.journal.clone();
        let raw = photos.raws[0].clone();
        let dir = raw.parent().unwrap().to_path_buf();
        let (held_tx, held_rx) = mpsc::channel();
        let publication = {
            let journal = journal.clone();
            HookPublication::new(move || {
                let held = hold_trust(&journal, holder);
                let _ = held_tx.send((held, Instant::now()));
            })
        };
        let detector = sees(&photos.encoder, 3);
        let (result, logs, done) = {
            let journal = journal.clone();
            let raw = raw.clone();
            on_worker(Duration::from_secs(5), move || {
                crate::raw::process_with(
                    &journal,
                    &raw,
                    &SeqWire::new(vec![]),
                    &detector,
                    &publication,
                    &|| false,
                )
            })
        };
        let (held, reached) = held_rx.recv().unwrap();
        assert_eq!(result, Ok(false), "{holder:?}");
        assert!(done.duration_since(reached) <= DEFER_WITHIN, "{holder:?}");
        assert_eq!(warned(&logs, "library_photo_trust_busy"), 1, "{logs:?}");
        assert_eq!(status(&dir), "pending");
        let read: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.join(LIBRARY_PHOTO_READ)).unwrap()).unwrap();
        assert_eq!(read["publishing"], true);
        assert!(library_photo_is_private(&dir));
        // Reading faceprints takes trust: release it first, before any next pass.
        drop(held);
        let (archive, _) = faceprints::load(&journal, "alice").unwrap();
        assert!(
            archive
                .unwrap()
                .faces
                .iter()
                .all(|f| f.metadata.source != Source::Photo)
        );
        assert!(read_photo_observation(&dir).is_none_or(|o| o.retry_count == 0));

        assert_eq!(
            process_raw_photo_with(
                &journal,
                &raw,
                &SeqWire::new(vec![]),
                &sees(&photos.encoder, 3),
                &|| false
            ),
            Ok(true)
        );
        assert_eq!(status(&dir), "kept");
        assert_eq!(named(&dir, "original"), 1);
        assert_eq!(named(&dir, "transcript"), 1);
    }
}

#[test]
fn a_person_removed_while_the_photo_waited_leaves_it_out() {
    let photos = received_photos(&[("alice", 3), ("bob", 5)], 1);
    let journal = photos.journal.clone();
    let raw = photos.raws[0].clone();
    let dir = raw.parent().unwrap().to_path_buf();
    let (held_tx, held_rx) = mpsc::channel();
    let publication = {
        let journal = journal.clone();
        HookPublication::new(move || {
            let _ = held_tx.send(hold_trust(&journal, Holder::Thread));
        })
    };
    let detector = sees(&photos.encoder, 3);
    let (result, _, _) = {
        let journal = journal.clone();
        let raw = raw.clone();
        on_worker(Duration::from_secs(5), move || {
            crate::raw::process_with(
                &journal,
                &raw,
                &SeqWire::new(vec![]),
                &detector,
                &publication,
                &|| false,
            )
        })
    };
    assert_eq!(result, Ok(false));
    assert_eq!(named(&dir, "original"), 1);
    let held = held_rx.recv().unwrap();
    fs::remove_dir_all(journal.join("entities/alice")).unwrap();
    drop(held);

    assert_eq!(
        process_raw_photo_with(
            &journal,
            &raw,
            &SeqWire::new(vec![]),
            &sees(&photos.encoder, 3),
            &|| false
        ),
        Ok(true)
    );
    assert_eq!(status(&dir), "left_out");
    assert_eq!(named(&dir, "original"), 0);
    assert_eq!(named(&dir, "transcript"), 0);
}

#[test]
fn an_index_that_breaks_after_the_first_read_is_an_error_not_busy() {
    // At the re-check: the break lands inside the detector, after the pre-lock read.
    let photos = received_photos(&[("alice", 3)], 1);
    let scratch = tempfile::tempdir().unwrap();
    let detector = {
        let journal = photos.journal.clone();
        let scratch = scratch.path().to_path_buf();
        HookDetector::new(sees(&photos.encoder, 3), move || {
            break_encoders(&journal, &scratch)
        })
    };
    let (result, logs, _) = {
        let journal = photos.journal.clone();
        let raw = photos.raws[0].clone();
        on_worker(Duration::from_secs(5), move || {
            process_raw_photo_with(&journal, &raw, &SeqWire::new(vec![]), &detector, &|| false)
        })
    };
    assert!(result.is_err(), "{result:?}");
    assert_eq!(warned(&logs, "library_photo_trust_busy"), 0);

    // At the final boundary: the break lands during installation.
    let photos = received_photos(&[("alice", 3)], 1);
    let scratch = tempfile::tempdir().unwrap();
    let publication = {
        let journal = photos.journal.clone();
        let scratch = scratch.path().to_path_buf();
        HookPublication::new(move || break_encoders(&journal, &scratch))
    };
    let detector = sees(&photos.encoder, 3);
    let (result, logs, _) = {
        let journal = photos.journal.clone();
        let raw = photos.raws[0].clone();
        on_worker(Duration::from_secs(5), move || {
            crate::raw::process_with(
                &journal,
                &raw,
                &SeqWire::new(vec![]),
                &detector,
                &publication,
                &|| false,
            )
        })
    };
    assert!(result.is_err(), "{result:?}");
    assert_eq!(warned(&logs, "library_photo_trust_busy"), 0);
}

#[test]
fn a_copy_arriving_between_save_and_publish_answers_the_first_receipt() {
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path().to_path_buf();
    let mut shared = kept("own", "2026-11-19T18:00:00Z");
    shared.cloud_id = Some("shared-fixture".to_owned());
    set_up(&journal, vec![shared], RangeSpec::Preset("all".into()));
    let peer_item = lease_wanted(&journal, "tablet", 1, None)
        .unwrap()
        .wanted
        .pop()
        .expect("the tablet can supply the shared photo");
    let (tx, rx) = mpsc::channel();
    {
        let journal = journal.clone();
        crate::raw::AFTER_RECEIPT_SAVED.with(|hook| {
            *hook.borrow_mut() = Some(Box::new(move || {
                let journal = journal.clone();
                let tx = tx.clone();
                let peer_item = peer_item.clone();
                thread::spawn(move || {
                    let _ = tx.send(receive_photo_copy(
                        &journal,
                        "tablet",
                        &peer_item.asset_id,
                        peer_item.cloud_id.as_deref(),
                        &distinct_jpeg(6),
                        None,
                    ));
                });
                // Let the second copy reach the holding lock while the first holds it.
                thread::sleep(Duration::from_millis(150));
            }));
        });
    }
    let first = receive(&journal, "phone", "own");
    crate::raw::AFTER_RECEIPT_SAVED.with(|hook| *hook.borrow_mut() = None);
    let second = rx.recv_timeout(Duration::from_secs(20)).unwrap();
    let Ok(CopyIngestOutcome::Received {
        duplicate: false,
        receipt_id,
        ..
    }) = first
    else {
        panic!("{first:?}");
    };
    assert!(
        matches!(
            second,
            Ok(CopyIngestOutcome::Received { duplicate: true, receipt_id: ref second, .. })
                if *second == receipt_id
        ),
        "{second:?}"
    );
    assert_eq!(photo_segments(&journal).len(), 1);
}

#[test]
fn turning_faces_off_withdraws_others_photos_a_batch_per_lease_and_offers_none() {
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path();
    seed_meeting_person(journal, "alice", "Alice", 3);
    let at = |i: usize| {
        format!(
            "2026-11-{:02}T{:02}:{:02}:00Z",
            1 + i / 1440,
            (i / 60) % 24,
            i % 60
        )
    };
    // More than five batches of received others' photos, and twenty never sent.
    let batch = crate::holding::FACE_WITHDRAWALS_PER_LEASE;
    let received = batch * 5 + 3;
    // Ten minutes apart, so no two collapse as close shots, each within two
    // hours of an hourly own moment, so each is staged for a face check.
    let mut rows: Vec<_> = (0..received + 20)
        .map(|i| make_row(&format!("saved-{i}"), &at(i * 10), &[SMART_RECENTLY_SAVED]))
        .collect();
    rows.extend((0..received / 6 + 5).map(|i| kept(&format!("own-{i}"), &at(i * 60 + 5))));
    set_up(journal, rows, RangeSpec::Preset("all".into()));
    let jpeg = distinct_jpeg(3);
    for i in 0..received {
        assert!(matches!(
            receive_photo_copy(journal, "phone", &format!("saved-{i}"), None, &jpeg, None),
            Ok(CopyIngestOutcome::Received {
                duplicate: false,
                ..
            })
        ));
    }
    let pending = || {
        crate::holding::load_wanted_state(journal)
            .unwrap()
            .assets
            .values()
            .filter(|s| {
                matches!(
                    s,
                    crate::holding::WantedAssetStatus::Received {
                        conditional: true,
                        ..
                    }
                )
            })
            .count()
    };
    assert_eq!(pending(), received);
    // Twenty others' photos were never sent: a leak in the filter would offer them.
    fs::write(
        journal.join("config/journal.json"),
        r#"{"faces":{"photo_match_enabled":false}}"#,
    )
    .unwrap();

    let mut calls = 0;
    let mut left = pending();
    while left > 0 {
        let page = lease_wanted(journal, "phone", 20, None).unwrap();
        assert!(
            page.wanted
                .iter()
                .all(|w| w.reason_kind != "others_face_check")
        );
        let now = pending();
        assert_eq!(left - now, batch.min(left));
        left = now;
        calls += 1;
    }
    assert_eq!(calls, received.div_ceil(batch));
    let page = lease_wanted(journal, "phone", 20, None).unwrap();
    assert!(
        page.wanted
            .iter()
            .all(|w| w.reason_kind != "others_face_check")
    );
}
