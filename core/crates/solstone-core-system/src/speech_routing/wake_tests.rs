// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! When a waiting recording's saved language is kept, and when it is retired.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use solstone_core_journal_config::speech_language::{
    ActiveSpeechLane, INDIC_600M_EXT2_FAMILY_ID, INDIC_600M_EXT2_MODEL_BYTES,
    INDIC_600M_EXT2_TE_PROFILE_ID, SpeechLanguageOrigin,
};
use solstone_core_journal_io::lock_is_held;
use solstone_core_processing_record::vocab;

use super::super::intent::{
    RetargetRequest, bind_intent_at_admission, intent_dir, intent_path, retarget_pending_source,
    unit_for_segment_raw,
};
use super::super::readiness::{
    GenerationLease, HostPackSnapshot, InstalledPackGeneration, PackDemand, PackTransferEstimate,
};
use super::*;

const DAY: &str = "20260812";
const STREAM: &str = "field";
const SEGMENT: &str = "120000_60";
const RAW: &str = "mic_audio.wav";
const BYTES: &[u8] = b"first recording";
const SAME_SIZE: &[u8] = b"other recording";

/// A host whose pack is either ready or missing, that remembers who wants it.
struct Host {
    ready: AtomicBool,
    parakeet: AtomicBool,
    parakeet_up: AtomicBool,
    claims: Mutex<BTreeSet<(PackDemand, String)>>,
    on_probe: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl Host {
    fn new(ready: bool) -> Self {
        Self {
            ready: AtomicBool::new(ready),
            parakeet: AtomicBool::new(true),
            parakeet_up: AtomicBool::new(true),
            claims: Mutex::default(),
            on_probe: Mutex::default(),
        }
    }

    /// Run `action` once, after the first recording's cheap checks.
    fn at_first_probe(&self, action: impl FnOnce() + Send + 'static) {
        *self.on_probe.lock().unwrap() = Some(Box::new(action));
    }

    fn snapshot(&self) -> HostPackSnapshot {
        if !self.ready.load(Ordering::SeqCst) {
            return HostPackSnapshot::dark_unsupported(Some(INDIC_600M_EXT2_MODEL_BYTES));
        }
        HostPackSnapshot::ready(
            InstalledPackGeneration {
                generation_id: "r1".into(),
                family_id: INDIC_600M_EXT2_FAMILY_ID.into(),
                profile_id: INDIC_600M_EXT2_TE_PROFILE_ID.into(),
                host_bundle_path: Some(PathBuf::from("/fake/r1")),
                revision: Some("r1".into()),
                verified_members: Vec::new(),
            },
            PackTransferEstimate::partial_model_only(Some(INDIC_600M_EXT2_MODEL_BYTES)),
        )
    }
}

impl HostSpeechReadiness for Host {
    fn probe(&self, _demand: &PackDemand) -> HostPackSnapshot {
        let action = self.on_probe.lock().unwrap().take();
        if let Some(action) = action {
            action();
        }
        self.snapshot()
    }

    fn ensure_demand(&self, demand: &PackDemand, claimant_id: &str) -> HostPackSnapshot {
        self.claims
            .lock()
            .unwrap()
            .insert((demand.clone(), claimant_id.to_owned()));
        self.snapshot()
    }

    fn withdraw_demand(&self, demand: &PackDemand, claimant_id: &str) {
        self.claims
            .lock()
            .unwrap()
            .remove(&(demand.clone(), claimant_id.to_owned()));
    }

    fn acquire_generation_lease(
        &self,
        _demand: &PackDemand,
    ) -> Result<GenerationLease, HostPackSnapshot> {
        Err(self.snapshot())
    }

    fn parakeet_installed(&self) -> bool {
        self.parakeet.load(Ordering::SeqCst)
    }

    fn parakeet_answers(&self, _journal_root: &Path, _os: &str, _arch: &str) -> bool {
        self.parakeet_up.load(Ordering::SeqCst)
    }
}

#[derive(Default)]
struct Sink(Mutex<Vec<SpeechWakeEnvelope>>);

impl SpeechWakeSink for Sink {
    fn emit_wake(&self, envelope: &SpeechWakeEnvelope) -> Result<(), String> {
        self.0.lock().unwrap().push(envelope.clone());
        Ok(())
    }
}

/// One recording bound to Telugu, with its pack asked for.
struct Waiting {
    root: tempfile::TempDir,
    catalog: ReleaseCatalog,
    unit: Unit,
    unit_id: String,
    host: Host,
    wake: SpeechWakeCoordinator,
    sink: Sink,
}

impl Waiting {
    fn new(pack_ready: bool) -> Self {
        let root = tempfile::tempdir().unwrap();
        let unit = unit_for_segment_raw(DAY, STREAM, SEGMENT, RAW, false).unwrap();
        let waiting = Self {
            unit_id: unit.id().unwrap(),
            unit,
            root,
            catalog: ReleaseCatalog::with_offered(&["te"]),
            host: Host::new(pack_ready),
            wake: SpeechWakeCoordinator::new(),
            sink: Sink::default(),
        };
        fs::create_dir_all(waiting.segment()).unwrap();
        fs::write(waiting.raw(), BYTES).unwrap();
        waiting.bind();
        waiting.ask_for_pack(&waiting.host);
        waiting
    }

    fn segment(&self) -> PathBuf {
        self.root
            .path()
            .join("chronicle")
            .join(DAY)
            .join(STREAM)
            .join(SEGMENT)
    }

    fn raw(&self) -> PathBuf {
        self.segment().join(RAW)
    }

    /// Bind the bytes on disk to Telugu, as admission does.
    fn bind(&self) -> SpeechIntentRecord {
        self.bind_to("te")
    }

    fn bind_to(&self, language: &str) -> SpeechIntentRecord {
        let digest = hash_raw_file(&self.raw()).unwrap();
        bind_intent_at_admission(
            self.root.path(),
            &self.unit,
            RAW,
            &digest.sha256,
            digest.size,
            language,
            SpeechLanguageOrigin::ExplicitSetting,
        )
        .unwrap()
        .0
    }

    fn ask_for_pack(&self, host: &dyn HostSpeechReadiness) {
        let demand = pack_demand_for_language(&self.catalog, "te").unwrap();
        host.ensure_demand(&demand, &claimant_id_for(self.root.path(), &self.unit_id));
    }

    fn pack_wanted(&self) -> bool {
        !self.host.claims.lock().unwrap().is_empty()
    }

    fn stored(&self) -> Option<SpeechIntentRecord> {
        read_intent_strict(self.root.path(), &self.unit_id).unwrap()
    }

    fn correct(&self, language: &str) -> SpeechIntentRecord {
        correct(
            self.root.path(),
            &self.catalog,
            &self.unit_id,
            RAW,
            language,
        )
    }

    fn pass(&self) -> WakeReport {
        self.pass_with(&self.host)
    }

    fn pass_with(&self, host: &dyn HostSpeechReadiness) -> WakeReport {
        self.wake.wake_runnable(
            self.root.path(),
            None,
            &self.catalog,
            host,
            &HostedSpeechCapabilities::production_default(),
            &self.sink,
            "linux",
            "x86_64",
        )
    }

    fn prune(&self, observed: &SpeechIntentRecord, reason: &StaleReason) -> bool {
        self.wake.prune_intent_checked(
            self.root.path(),
            &self.catalog,
            &self.host,
            observed,
            &self.unit_id,
            reason,
        )
    }

    fn wake_keys(&self) -> usize {
        self.wake.active.lock().unwrap().len()
    }

    /// One failed attempt on the bytes on disk.
    fn write_failed_run(&self) {
        self.write_failed_run_for("hosted_transcribe_unreachable");
    }

    fn write_failed_run_for(&self, reason: &str) {
        let header = json!({"raw": RAW, "_solstone_processing": {
            "schema": vocab::SCHEMA,
            "handler": vocab::HANDLER_TRANSCRIBE,
            "state": vocab::STATE_FAILED,
            "reason_code": reason,
            "attempts": 1,
            "input_size": BYTES.len(),
        }});
        fs::write(self.output(), format!("{header}\n")).unwrap();
    }

    /// Three failed attempts on the bytes on disk.
    fn use_up_attempts(&self) {
        let header = json!({
            "raw": RAW,
            "_solstone_processing": {
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_FAILED,
                "reason_code": "hosted_transcribe_unreachable",
                "attempts": 3,
                "input_size": BYTES.len(),
                "attempted_at": "2026-08-12T12:00:05Z"
            }
        });
        fs::write(self.output(), format!("{header}\n")).unwrap();
    }

    fn output(&self) -> PathBuf {
        self.raw().with_extension("jsonl")
    }

    /// The owner asks for one more try after the attempts are used up.
    fn ask_for_retry(&self) {
        let evidence = work_retry::raw::inspect_output(self.root.path(), &self.output())
            .unwrap()
            .expect("used-up attempts");
        work_retry::raw::observe(self.root.path(), &evidence).unwrap();
        let _ = work_retry::request(self.root.path(), &evidence.unit).unwrap();
    }

    /// Why a pass would retire the used-up recording right now.
    fn unretried(&self, observed: &SpeechIntentRecord) -> StaleReason {
        let Ok(SourceState::Present {
            modified,
            attempts_used_up: true,
            ..
        }) = source_state(&self.segment(), observed)
        else {
            panic!("the recording should be present with its attempts used up");
        };
        match classify_owner_retry_state(
            self.root.path(),
            &self.segment(),
            RAW,
            &self.unit_id,
            &observed.input_sha256,
        ) {
            OwnerRetryState::Inactive(retry) => StaleReason::Unretried { modified, retry },
            _ => panic!("no retry should be active yet"),
        }
    }

    /// Give the file a modified time no earlier write could have had.
    fn touch_later(&self) {
        let file = fs::File::options().write(true).open(self.raw()).unwrap();
        file.set_modified(SystemTime::now() + Duration::from_secs(60))
            .unwrap();
    }
}

/// The owner corrects the language of a waiting recording.
fn correct(
    root: &Path,
    catalog: &ReleaseCatalog,
    unit_id: &str,
    raw_name: &str,
    language: &str,
) -> SpeechIntentRecord {
    let stored = read_intent_strict(root, unit_id).unwrap().unwrap();
    retarget_pending_source(
        root,
        catalog,
        RetargetRequest {
            day: DAY,
            stream: STREAM,
            segment: SEGMENT,
            raw_name,
            direct: false,
            requested_language: language,
            expected_revision: &stored.cas_revision().unwrap(),
            os: "linux",
            arch: "x86_64",
            active_lane: ActiveSpeechLane::Local,
            hosted_admits_language: false,
        },
    )
    .unwrap()
    .record()
    .clone()
}

/// A file whose details read but whose bytes don't, until this is dropped.
#[cfg(unix)]
struct Blocked(PathBuf);

#[cfg(unix)]
impl Blocked {
    fn new(path: PathBuf) -> Self {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        Self(path)
    }
}

#[cfg(unix)]
impl Drop for Blocked {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o600));
    }
}

/// Another program holding the file open, as a scanner or a copy does.
#[cfg(windows)]
struct Blocked(#[allow(dead_code)] fs::File);

#[cfg(windows)]
impl Blocked {
    fn new(path: PathBuf) -> Self {
        use std::os::windows::fs::OpenOptionsExt;
        Self(
            fs::File::options()
                .read(true)
                .share_mode(0)
                .open(path)
                .unwrap(),
        )
    }
}

fn assert_kept_unread(waiting: &Waiting, before: &SpeechIntentRecord, report: &WakeReport) {
    assert_eq!(report.unreadable_files, 1);
    assert_eq!(report.pruned_intents, 0);
    assert_eq!(report.dispatched_files, 0);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert_eq!(waiting.stored().as_ref(), Some(before));
    assert!(waiting.pack_wanted());
}

/// Swap the segment for a link to itself, so reading through it fails for any account.
#[cfg(unix)]
fn break_path(segment: &Path) {
    fs::rename(segment, segment.with_extension("aside")).unwrap();
    std::os::unix::fs::symlink(segment, segment).unwrap();
}

#[cfg(unix)]
fn mend_path(segment: &Path) {
    fs::remove_file(segment).unwrap();
    fs::rename(segment.with_extension("aside"), segment).unwrap();
}

#[cfg(unix)]
#[test]
fn unreadable_metadata_keeps_the_language_until_the_recording_reads_again() {
    let waiting = Waiting::new(true);
    let before = waiting.stored().unwrap();
    break_path(&waiting.segment());
    assert_kept_unread(&waiting, &before, &waiting.pass());

    mend_path(&waiting.segment());
    let report = waiting.pass();
    assert_eq!((report.dispatched_files, report.unreadable_files), (1, 0));
}

#[test]
fn unreadable_bytes_keep_the_language_until_the_recording_reads_again() {
    // The administrator account reads a file whatever its mode.
    #[cfg(unix)]
    if nix::unistd::geteuid().is_root() {
        return;
    }
    let ordinary: fn(&Waiting) = |_| {};
    let retried: fn(&Waiting) = |w| {
        w.use_up_attempts();
        w.ask_for_retry();
    };
    for prepare in [ordinary, retried] {
        let waiting = Waiting::new(true);
        prepare(&waiting);
        let before = waiting.stored().unwrap();
        let blocked = Blocked::new(waiting.raw());
        assert_kept_unread(&waiting, &before, &waiting.pass());

        drop(blocked);
        let report = waiting.pass();
        assert_eq!((report.dispatched_files, report.unreadable_files), (1, 0));
    }
}

#[test]
fn a_failed_second_look_keeps_the_language() {
    let kept = |waiting: &Waiting, observed: &SpeechIntentRecord, reason: &StaleReason| {
        !waiting.prune(observed, reason)
            && intent_path(waiting.root.path(), &waiting.unit_id).exists()
            && waiting.pack_wanted()
    };

    // The stored language.
    let waiting = Waiting::new(true);
    let observed = waiting.stored().unwrap();
    fs::remove_file(waiting.raw()).unwrap();
    let path = intent_path(waiting.root.path(), &waiting.unit_id);
    fs::write(path, b"{not-json").unwrap();
    assert!(kept(&waiting, &observed, &StaleReason::Finished));

    // The recording.
    #[cfg(unix)]
    {
        let waiting = Waiting::new(true);
        let observed = waiting.stored().unwrap();
        break_path(&waiting.segment());
        assert!(kept(&waiting, &observed, &StaleReason::Finished));
    }

    // The owner's retries.
    let waiting = Waiting::new(true);
    waiting.use_up_attempts();
    let observed = waiting.stored().unwrap();
    let reason = waiting.unretried(&observed);
    let ledger = waiting.root.path().join("health/work-retry");
    fs::create_dir_all(&ledger).unwrap();
    fs::write(
        ledger.join(format!("{}.json", waiting.unit_id)),
        b"{not-json",
    )
    .unwrap();
    assert!(kept(&waiting, &observed, &reason));
}

#[test]
fn a_language_corrected_while_another_recording_is_checked_is_kept() {
    let waiting = Waiting::new(true);
    let other_name = "other_mic.wav";
    let other_unit = unit_for_segment_raw(DAY, STREAM, SEGMENT, other_name, false).unwrap();
    let other_id = other_unit.id().unwrap();
    let other_raw = waiting.segment().join(other_name);
    fs::write(&other_raw, BYTES).unwrap();
    let digest = hash_raw_file(&other_raw).unwrap();
    bind_intent_at_admission(
        waiting.root.path(),
        &other_unit,
        other_name,
        &digest.sha256,
        digest.size,
        "te",
        SpeechLanguageOrigin::ExplicitSetting,
    )
    .unwrap();

    // A pass reads both languages first, then checks the recordings in unit order.
    let (late_id, late_name) = if other_id < waiting.unit_id {
        (waiting.unit_id.clone(), RAW)
    } else {
        (other_id, other_name)
    };
    let root = waiting.root.path().to_path_buf();
    let catalog = waiting.catalog.clone();
    let late_raw = waiting.segment().join(late_name);
    let id = late_id.clone();
    waiting.host.at_first_probe(move || {
        correct(&root, &catalog, &id, late_name, "en-US");
        fs::remove_file(late_raw).unwrap();
    });
    let report = waiting.pass();
    assert_eq!((report.dispatched_files, report.pruned_intents), (1, 0));
    let kept = read_intent_strict(waiting.root.path(), &late_id)
        .unwrap()
        .expect("the corrected language stays");
    assert_eq!(
        (kept.language.as_str(), kept.correction_revision),
        ("en-US", 1)
    );
}

#[test]
fn a_replacement_bound_at_the_first_revision_gets_its_own_wake() {
    let waiting = Waiting::new(true);
    assert_eq!(waiting.pass().dispatched_files, 1);

    fs::write(waiting.raw(), SAME_SIZE).unwrap();
    assert_eq!(waiting.bind().correction_revision, 0);
    assert_eq!(waiting.pass().dispatched_files, 1);
    let again = waiting.pass();
    assert_eq!((again.dispatched_files, again.coalesced_files), (0, 1));

    // Settling a revision releases it whichever bytes it was bound to.
    waiting
        .wake
        .mark_settled(DAY, Some(STREAM), SEGMENT, RAW, 0);
    assert_eq!(waiting.pass().dispatched_files, 1);
}

/// Bring every repeat still ahead to now.
fn make_repeats_due(wake: &SpeechWakeCoordinator) {
    for sent in wake.active.lock().unwrap().values_mut() {
        if let Some(again_at) = sent.again_at.as_mut() {
            *again_at = Instant::now();
        }
    }
}

#[test]
fn a_recording_still_waiting_after_its_wake_is_woken_again_when_due() {
    let waiting = Waiting::new(true);
    assert!(waiting.wake.next_repeat_at().is_none());
    // Nobody may have been listening, so a sent wake is not the end of it.
    assert_eq!(waiting.pass().dispatched_files, 1);

    for wait in [
        30, 60, 120, 240, 480, 960, 1920, 3840, 7680, 15360, 21600, 21600,
    ] {
        let due = waiting.wake.next_repeat_at().expect("a repeat is due");
        let left = due.saturating_duration_since(Instant::now()).as_secs();
        assert!((wait - 20..=wait).contains(&left), "{left} of {wait}");

        let early = waiting.pass();
        assert_eq!((early.dispatched_files, early.coalesced_files), (0, 1));
        make_repeats_due(&waiting.wake);
        assert_eq!(waiting.pass().dispatched_files, 1, "after {wait}");
    }
}

#[test]
fn nothing_is_due_once_a_recording_has_its_words_or_its_language_is_gone() {
    type Change = fn(&Waiting);
    let changes: [(&str, Change); 2] = [
        ("transcribed", |w| {
            let header = json!({"raw": RAW, "_solstone_processing": {
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_ANALYZED,
                "input_size": BYTES.len(),
            }});
            fs::write(w.output(), format!("{header}\n")).unwrap();
        }),
        ("published by the run", |w| {
            fs::remove_file(intent_path(w.root.path(), &w.unit_id)).unwrap();
        }),
    ];
    for (name, change) in changes {
        let waiting = Waiting::new(true);
        assert_eq!(waiting.pass().dispatched_files, 1);
        change(&waiting);
        make_repeats_due(&waiting.wake);
        assert_eq!(waiting.pass().dispatched_files, 0, "{name}");
        assert!(waiting.wake.next_repeat_at().is_none(), "{name}");
    }
}

#[test]
fn a_pack_that_goes_away_and_comes_back_wakes_the_recording_at_once() {
    let waiting = Waiting::new(true);
    assert_eq!(waiting.pass().dispatched_files, 1);
    waiting.host.ready.store(false, Ordering::SeqCst);
    assert_eq!(waiting.pass().waiting_files, 1);
    assert!(waiting.wake.next_repeat_at().is_none());
    waiting.host.ready.store(true, Ordering::SeqCst);
    assert_eq!(waiting.pass().dispatched_files, 1);
}

/// A repeat would spend another of the recording's few tries, and the last one costs it the
/// language the owner chose.
#[test]
fn a_recording_whose_run_failed_is_not_woken_again_and_keeps_its_language() {
    let waiting = Waiting::new(true);
    assert_eq!(waiting.pass().dispatched_files, 1);
    waiting.write_failed_run();
    make_repeats_due(&waiting.wake);
    assert_eq!(waiting.pass().dispatched_files, 0);
    assert!(waiting.wake.next_repeat_at().is_none());

    waiting.host.ready.store(false, Ordering::SeqCst);
    waiting.pass();
    waiting.host.ready.store(true, Ordering::SeqCst);
    assert_eq!(waiting.pass().dispatched_files, 0);
    assert_eq!(waiting.stored().unwrap().language, "te");
}

#[test]
fn a_recording_for_parakeet_waits_until_it_is_here_and_has_started() {
    let waiting = Waiting::new(false);
    fs::remove_file(intent_path(waiting.root.path(), &waiting.unit_id)).unwrap();
    waiting.bind_to("sv");
    waiting.host.parakeet.store(false, Ordering::SeqCst);
    waiting.host.parakeet_up.store(false, Ordering::SeqCst);

    for installed in [false, true] {
        waiting.host.parakeet.store(installed, Ordering::SeqCst);
        let report = waiting.pass();
        assert_eq!((report.dispatched_files, report.waiting_files), (0, 1));
        assert!(waiting.wake.waits_for_parakeet());
        assert!(waiting.sink.0.lock().unwrap().is_empty());
        // One that came while Parakeet was starting has already tried.
        waiting.write_failed_run_for("server_not_ready");
    }

    waiting.host.parakeet_up.store(true, Ordering::SeqCst);
    assert_eq!(waiting.pass().dispatched_files, 1);
    assert!(!waiting.wake.waits_for_parakeet());

    // Its server answered a moment ago, so a run that still fails isn't repeated for ever.
    waiting.write_failed_run_for("server_not_ready");
    assert_eq!(waiting.pass().dispatched_files, 0);
    waiting.host.parakeet_up.store(false, Ordering::SeqCst);
    assert_eq!(waiting.pass().dispatched_files, 0);
    assert!(!waiting.wake.waits_for_parakeet());
}

#[test]
fn a_file_that_cannot_be_read_for_a_moment_does_not_cost_a_recording_its_place() {
    // The administrator account reads a file whatever its mode.
    #[cfg(unix)]
    if nix::unistd::geteuid().is_root() {
        return;
    }
    let raw: fn(&Waiting) -> PathBuf = |w| w.raw();
    let language: fn(&Waiting) -> PathBuf = |w| intent_path(w.root.path(), &w.unit_id);
    for file in [raw, language] {
        let waiting = Waiting::new(true);
        assert_eq!(waiting.pass().dispatched_files, 1);
        make_repeats_due(&waiting.wake);
        let blocked = Blocked::new(file(&waiting));
        assert_eq!(waiting.pass().dispatched_files, 0);
        // Not tried again at once, however long this lasts.
        let due = waiting.wake.next_repeat_at().expect("a repeat is due");
        assert!(due > Instant::now() + Duration::from_secs(30));

        drop(blocked);
        let report = waiting.pass();
        assert_eq!((report.dispatched_files, report.coalesced_files), (0, 1));
    }

    #[cfg(unix)]
    {
        let waiting = Waiting::new(true);
        assert_eq!(waiting.pass().dispatched_files, 1);
        make_repeats_due(&waiting.wake);
        break_path(&waiting.segment());
        assert_eq!(waiting.pass().unreadable_files, 1);
        mend_path(&waiting.segment());
        let report = waiting.pass();
        assert_eq!((report.dispatched_files, report.coalesced_files), (0, 1));
    }

    let waiting = Waiting::new(true);
    assert_eq!(waiting.pass().dispatched_files, 1);
    waiting.write_failed_run();
    waiting.pass();
    let _blocked = Blocked::new(waiting.output());
    waiting.host.ready.store(false, Ordering::SeqCst);
    waiting.pass();
    waiting.host.ready.store(true, Ordering::SeqCst);
    assert_eq!(waiting.pass().dispatched_files, 0, "its run still failed");
}

#[test]
fn a_failed_recording_that_is_done_over_is_woken_again() {
    let waiting = Waiting::new(true);
    assert_eq!(waiting.pass().dispatched_files, 1);
    waiting.write_failed_run();
    assert_eq!(waiting.pass().dispatched_files, 0);

    // The new run removes the failed record first, and then waits for the pack.
    fs::remove_file(waiting.output()).unwrap();
    waiting.host.ready.store(false, Ordering::SeqCst);
    assert_eq!(waiting.pass().waiting_files, 1);
    waiting.host.ready.store(true, Ordering::SeqCst);
    assert_eq!(waiting.pass().dispatched_files, 1);
    assert!(waiting.wake.next_repeat_at().is_some());
}

#[test]
fn a_recording_is_not_read_again_until_its_next_wake_is_due() {
    let waiting = Waiting::new(true);
    assert_eq!(waiting.pass().dispatched_files, 1);
    // Only reading the whole file can tell that these bytes are different.
    fs::write(waiting.raw(), vec![7; BYTES.len()]).unwrap();
    let early = waiting.pass();
    assert_eq!((early.coalesced_files, early.pruned_intents), (1, 0));
    make_repeats_due(&waiting.wake);
    let due = waiting.pass();
    assert_eq!((due.dispatched_files, due.pruned_intents), (0, 1));
}

#[test]
fn a_finished_or_replaced_recording_still_retires_its_language() {
    type Change = fn(&Waiting);
    let changes: [(&str, Change); 7] = [
        ("deleted", |w| fs::remove_file(w.raw()).unwrap()),
        ("segment deleted", |w| {
            fs::remove_dir_all(w.segment()).unwrap()
        }),
        ("tombstoned", |w| {
            fs::write(w.segment().join("tombstone.json"), "{}").unwrap();
        }),
        ("not a file", |w| {
            fs::remove_file(w.raw()).unwrap();
            fs::create_dir(w.raw()).unwrap();
        }),
        ("transcribed", |w| {
            let header = json!({"raw": RAW, "_solstone_processing": {
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_ANALYZED,
                "input_size": BYTES.len(),
            }});
            fs::write(w.output(), format!("{header}\n")).unwrap();
        }),
        ("resized", |w| {
            fs::write(w.raw(), b"a much longer recording").unwrap()
        }),
        ("same size, other bytes", |w| {
            fs::write(w.raw(), SAME_SIZE).unwrap()
        }),
    ];
    let mut wrong = Vec::new();
    for (name, change) in changes {
        let waiting = Waiting::new(true);
        change(&waiting);
        let report = waiting.pass();
        if report.pruned_intents != 1
            || report.unreadable_files != 0
            || waiting.stored().is_some()
            || waiting.pack_wanted()
        {
            wrong.push(format!("{name}: {report:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_language_corrected_after_the_look_survives_a_recording_that_is_gone() {
    type Change = fn(&Waiting) -> SpeechIntentRecord;
    let changes: [(&str, Change); 3] = [
        ("another language", |w| w.correct("en-US")),
        ("away and back to the same language", |w| {
            w.correct("en-US");
            w.correct("te")
        }),
        ("new bytes bound at the first revision", |w| {
            fs::write(w.raw(), SAME_SIZE).unwrap();
            w.bind()
        }),
    ];
    let mut wrong = Vec::new();
    for (name, change) in changes {
        let waiting = Waiting::new(true);
        let observed = waiting.stored().unwrap();
        let newer = change(&waiting);
        assert!(
            waiting
                .wake
                .wake_single_source(&newer, &waiting.sink)
                .unwrap()
        );
        fs::remove_file(waiting.raw()).unwrap();

        let pruned = waiting.prune(&observed, &StaleReason::Finished);
        if pruned
            || waiting.stored().as_ref() != Some(&newer)
            || !waiting.pack_wanted()
            || waiting.wake_keys() != 1
        {
            wrong.push(name);
        }
        // The next look sees the stored language and the missing recording together.
        assert_eq!(waiting.pass().pruned_intents, 1, "{name}");
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_recording_that_came_back_after_the_look_keeps_its_language() {
    let waiting = Waiting::new(true);
    let observed = waiting.stored().unwrap();
    // Seen as missing, then restored.
    assert!(!waiting.prune(&observed, &StaleReason::Finished));

    // Hashed as other bytes, then put back.
    fs::write(waiting.raw(), SAME_SIZE).unwrap();
    let other = hash_raw_file(&waiting.raw()).unwrap();
    fs::write(waiting.raw(), BYTES).unwrap();
    waiting.touch_later();
    assert!(!waiting.prune(&observed, &StaleReason::Replaced(other)));

    assert_eq!(waiting.stored(), Some(observed));
    assert!(waiting.pack_wanted());
    assert_eq!(waiting.pass().dispatched_files, 1);
}

#[test]
fn used_up_attempts_retire_a_language_only_while_no_retry_is_owed() {
    // A retry the owner asks for after the look.
    let waiting = Waiting::new(false);
    waiting.use_up_attempts();
    let observed = waiting.stored().unwrap();
    let reason = waiting.unretried(&observed);
    waiting.ask_for_retry();
    assert!(!waiting.prune(&observed, &reason));
    assert_eq!(waiting.stored(), Some(observed));
    assert!(waiting.pack_wanted());
    let report = waiting.pass();
    assert_eq!((report.waiting_files, report.pruned_intents), (1, 0));

    // A recording rewritten after the look, whose new bytes are owed their own try.
    let waiting = Waiting::new(false);
    waiting.use_up_attempts();
    let observed = waiting.stored().unwrap();
    let reason = waiting.unretried(&observed);
    waiting.touch_later();
    assert!(!waiting.prune(&observed, &reason));

    // The failed transcript cleared after the look, which starts the attempts over.
    let reason = waiting.unretried(&observed);
    let failed = fs::read(waiting.output()).unwrap();
    fs::remove_file(waiting.output()).unwrap();
    assert!(!waiting.prune(&observed, &reason));
    assert_eq!(waiting.stored().as_ref(), Some(&observed));
    assert!(waiting.pack_wanted());
    fs::write(waiting.output(), failed).unwrap();

    // Nothing changed since the look.
    let reason = waiting.unretried(&observed);
    assert!(waiting.prune(&observed, &reason));
    assert!(!waiting.pack_wanted());

    // An owed retry protects the bytes it was asked for, not a replacement. The pack is ready,
    // since only a recording that can run has its bytes compared.
    let waiting = Waiting::new(true);
    waiting.use_up_attempts();
    waiting.ask_for_retry();
    fs::write(waiting.raw(), SAME_SIZE).unwrap();
    assert_eq!(waiting.pass().pruned_intents, 1);
    assert_eq!(waiting.stored(), None);
}

/// Binds the source again the moment cleanup would let another process do it.
struct RebindsWhenUnlocked<'a> {
    waiting: &'a Waiting,
    rebind: &'a (dyn Fn() + Sync),
    rebound: AtomicBool,
}

impl HostSpeechReadiness for RebindsWhenUnlocked<'_> {
    fn probe(&self, demand: &PackDemand) -> HostPackSnapshot {
        self.waiting.host.probe(demand)
    }

    fn ensure_demand(&self, demand: &PackDemand, claimant_id: &str) -> HostPackSnapshot {
        self.waiting.host.ensure_demand(demand, claimant_id)
    }

    fn withdraw_demand(&self, demand: &PackDemand, claimant_id: &str) {
        let shard = intent_dir(self.waiting.root.path())
            .join(format!(".shard-{}", &self.waiting.unit_id[..1]));
        if lock_is_held(shard).unwrap() {
            assert!(
                self.waiting.wake.active.lock().unwrap().is_empty(),
                "the old wake key goes while the lock is still held"
            );
        } else {
            (self.rebind)();
            self.rebound.store(true, Ordering::SeqCst);
        }
        self.waiting.host.withdraw_demand(demand, claimant_id);
    }

    fn acquire_generation_lease(
        &self,
        demand: &PackDemand,
    ) -> Result<GenerationLease, HostPackSnapshot> {
        self.waiting.host.acquire_generation_lease(demand)
    }
}

#[test]
fn a_binding_made_during_cleanup_keeps_its_pack_and_is_woken_once() {
    let waiting = Waiting::new(true);
    assert_eq!(waiting.pass().dispatched_files, 1);
    fs::write(waiting.raw(), SAME_SIZE).unwrap();
    make_repeats_due(&waiting.wake);

    let woken = AtomicBool::new(false);
    let rebind = || {
        let newer = waiting.bind();
        assert_eq!(newer.correction_revision, 0);
        waiting.ask_for_pack(&waiting.host);
        let sent = waiting.wake.wake_single_source(&newer, &waiting.sink);
        woken.store(sent.unwrap(), Ordering::SeqCst);
    };
    let host = RebindsWhenUnlocked {
        waiting: &waiting,
        rebind: &rebind,
        rebound: AtomicBool::new(false),
    };
    assert_eq!(waiting.pass_with(&host).pruned_intents, 1);
    if !host.rebound.load(Ordering::SeqCst) {
        rebind();
    }

    assert!(woken.load(Ordering::SeqCst), "the new binding is woken");
    assert!(waiting.pack_wanted(), "the new binding keeps its pack");
    assert!(intent_path(waiting.root.path(), &waiting.unit_id).exists());
    let report = waiting.pass();
    assert_eq!((report.coalesced_files, report.dispatched_files), (1, 0));
    assert_eq!(waiting.sink.0.lock().unwrap().len(), 2);
}

/// A Glow's voice notes keep their words in a file of another name, and a run of them in one file.
#[test]
fn a_voice_note_waits_and_is_woken_like_any_recording() {
    let digest = "0".repeat(64);
    let root = tempfile::tempdir().unwrap();
    let unit = unit_for_segment_raw(DAY, STREAM, SEGMENT, RAW, false).unwrap();
    // One recording's words never go under another's name.
    assert!(
        bind_intent_at_admission(
            root.path(),
            &unit,
            "glow-0.gwav",
            &digest,
            1,
            "te",
            SpeechLanguageOrigin::ExplicitSetting,
        )
        .is_err()
    );
    // Without Glow there are no voice notes to wait.
    if !solstone_core_segment::glow::ENABLED {
        return;
    }
    for (raw, output) in [
        ("glow-0.gwav", "glow-0.gtext"),
        ("glow-0.gwav", "glow-run-0.gtext"),
    ] {
        let waiting = Waiting::new(true);
        fs::remove_file(intent_path(waiting.root.path(), &waiting.unit_id)).unwrap();
        fs::remove_file(waiting.raw()).unwrap();
        let note = waiting.segment().join(raw);
        fs::write(&note, BYTES).unwrap();
        let unit = work_retry::raw::unit_for_output(
            waiting.root.path(),
            &waiting.segment().join(output),
            vocab::HANDLER_TRANSCRIBE,
        )
        .unwrap();
        let digest = hash_raw_file(&note).unwrap();
        bind_intent_at_admission(
            waiting.root.path(),
            &unit,
            raw,
            &digest.sha256,
            digest.size,
            "te",
            SpeechLanguageOrigin::ExplicitSetting,
        )
        .unwrap();
        waiting.pass();
        let woken = waiting.sink.0.lock().unwrap().len();
        assert_eq!(woken, 1, "{output}");
        assert!(
            read_intent_strict(waiting.root.path(), &unit.id().unwrap())
                .unwrap()
                .is_some()
        );
    }
}
