// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::{
    cell::{Cell, RefCell},
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

use jiff::Timestamp;
use serde_json::{Value, json};
use solstone_core_system_health::{BACKLOG_DEFAULT_WINDOW, BacklogView, HealthError};
use tempfile::TempDir;

use crate::document::{TokenUsage, assemble_document};
use crate::{
    ActivityTotals, BacklogViewReader, DayScan, DayStats, DocumentWriter, JournalStatsError,
    StatsDocument, run_cli,
};

const FIXTURE: &str = include_str!("../../../fixtures/journal-storage-ops-reference-grammar.txt");
const DAY: &str = "20260105";
const OTHER_DAY: &str = "20260104";

#[cfg(unix)]
fn seed_checked_stats(root: &Path, family: usize) -> PathBuf {
    let day = root.join("chronicle").join(DAY);
    let source = day.join("phone/120000_60");
    fs::create_dir_all(&source).unwrap();
    fs::write(
        source.join("audio.jsonl"),
        "{\"header\":true}\n{\"start\":\"12:00:00\",\"text\":\"retained speech\"}\n",
    )
    .unwrap();
    if family == 1 {
        daily_talent(&root.join("system-talents"));
        damage_via_truncated_source(root, DAY);
    }
    let tokens = root.join("tokens");
    fs::create_dir_all(&tokens).unwrap();
    fs::write(
        tokens.join(format!("{DAY}.jsonl")),
        "{\"timestamp\":1,\"model\":\"model\",\"usage\":{\"input\":3}}\n",
    )
    .unwrap();
    match family {
        0 | 1 => day.join("stats.json"),
        2 => tokens.join(format!("{DAY}.tokens_cache.json")),
        3 => root.join("stats.json"),
        _ => unreachable!(),
    }
}

#[cfg(unix)]
fn checked_stats_native_stage_control(replace_parent: bool) {
    use solstone_core_journal_io::JournalRoot;
    for family in 0..4 {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path().join("journal");
        let destination = seed_checked_stats(&root, family);
        let parent = destination.parent().unwrap().to_path_buf();
        let parked = temporary.path().join("parked");
        let before = b"{\"sentinel\":\"existing\"}\n";
        fs::write(&destination, before).unwrap();
        let root_witness = JournalRoot::open(&root).unwrap();
        let staged = Cell::new(false);
        let stopped = Cell::new(false);
        let checkpoint = || {
            if stopped.get() {
                return Err("declared Stop after statistics staging".to_owned());
            }
            root_witness
                .revalidate_canonical_binding()
                .map_err(|error| error.to_string())?;
            if !staged.get()
                && fs::read_dir(&parent).unwrap().any(|entry| {
                    solstone_core_journal_io::is_publication_candidate_name(
                        &entry.unwrap().file_name(),
                    )
                })
            {
                staged.set(true);
                if replace_parent {
                    fs::rename(&parent, &parked).unwrap();
                    fs::create_dir(&parent).unwrap();
                    fs::write(&destination, before).unwrap();
                } else {
                    stopped.set(true);
                    return Err("declared Stop after statistics staging".to_owned());
                }
            }
            Ok(())
        };
        let run = crate::run_cli_with_cache_checked(
            &[],
            &root,
            now(),
            &root.join("system-talents"),
            &root.join("apps"),
            &EmptyBacklog,
            &crate::FilesystemDocumentWriter,
            &crate::FilesystemDayCacheWriter,
            &checkpoint,
        );
        assert!(
            staged.get(),
            "family {family} must reach its actual native stage"
        );
        assert_eq!(fs::read(&destination).unwrap(), before, "family {family}");
        if replace_parent {
            assert_eq!(
                fs::read(parked.join(destination.file_name().unwrap())).unwrap(),
                before,
                "family {family}: original child must remain unchanged"
            );
            if family == 3 {
                assert_ne!(
                    run.exit_code, 0,
                    "journal root loss must fail the stats phase"
                );
            }
        } else {
            assert_ne!(
                run.exit_code, 0,
                "Stop cannot become a successful stats phase"
            );
        }

        // A new admitted invocation uses the current real inputs and publishes
        // through the same production route; a refused cache is never success evidence.
        seed_checked_stats(&root, family);
        let run = crate::run_cli_with_cache_checked(
            &[],
            &root,
            now(),
            &root.join("system-talents"),
            &root.join("apps"),
            &EmptyBacklog,
            &crate::FilesystemDocumentWriter,
            &crate::FilesystemDayCacheWriter,
            &|| Ok(()),
        );
        assert_eq!(run.exit_code, 0, "family {family}: {}", run.stderr);
        let saved: Value = serde_json::from_slice(&fs::read(&destination).unwrap()).unwrap();
        match family {
            0 => assert_eq!(saved["stats"]["transcript_sessions"], 1),
            1 => assert!(
                saved["unreadable"]["cause"]
                    .as_str()
                    .is_some_and(|cause| !cause.is_empty())
            ),
            2 => assert_eq!(saved["models"]["model"]["input"], 3),
            3 => assert_eq!(saved["tokens"]["by_day"][DAY]["model"]["input"], 3),
            _ => unreachable!(),
        }
    }
}

#[cfg(unix)]
#[test]
fn checked_stats_cancel_at_native_stage() {
    checked_stats_native_stage_control(false);
}

#[cfg(unix)]
#[test]
fn checked_stats_parent_replacement_at_native_stage() {
    checked_stats_native_stage_control(true);
}

fn now() -> Timestamp {
    "2026-01-06T12:00:00Z".parse().unwrap()
}

fn words(values: &[&str]) -> Vec<OsString> {
    values.iter().map(OsString::from).collect()
}

fn setup() -> (TempDir, PathBuf, PathBuf) {
    let temporary = TempDir::new().unwrap();
    fs::create_dir_all(temporary.path().join("chronicle").join(DAY)).unwrap();
    let system_talent_root = temporary.path().join("system-talents");
    let apps_root = temporary.path().join("apps");
    (temporary, system_talent_root, apps_root)
}

#[test]
fn historical_stats_final_pending_signal_publishes_after_restart_without_another_daily() {
    let (temporary, talents, apps) = setup();
    let root = temporary.path();
    let start = now();
    let invoke = |args: &[OsString], ms| {
        let at = Timestamp::from_millisecond(start.as_millisecond() + ms).unwrap();
        let run = run_cli(
            args,
            root,
            at,
            &talents,
            &apps,
            &EmptyBacklog,
            &crate::FilesystemDocumentWriter,
        );
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        run.stdout
    };
    assert!(!invoke(&[], 0).is_empty());
    // All eligibility and acknowledgment live on disk. Each invocation is a
    // fresh CLI instance, with no scheduler timer or prior worker in memory.
    crate::historical_refresh::record_pending_refresh(root, start, &|| Ok(())).unwrap();
    fs::create_dir_all(root.join("chronicle").join(OTHER_DAY)).unwrap();
    let automatic = words(&["--refresh-if-due"]);
    assert!(invoke(&automatic, 899_999).is_empty());
    let saved_days = || -> u64 {
        let doc: Value =
            serde_json::from_slice(&fs::read(root.join("stats.json")).unwrap()).unwrap();
        doc["day_count"].as_u64().unwrap()
    };
    assert_eq!(saved_days(), 1);
    assert!(!invoke(&automatic, 900_000).is_empty());
    assert_eq!(saved_days(), 2);
    assert!(invoke(&automatic, 900_001).is_empty());
}

fn empty_backlog() -> BacklogView {
    BacklogView {
        window: BACKLOG_DEFAULT_WINDOW,
        days: Vec::new(),
        pending_days: 0,
        stuck_days: 0,
        oldest_pending_day: None,
        errors: Vec::new(),
        degraded: false,
        malformed_line_count: 0,
        indexer_phase: None,
    }
}

fn populated_backlog() -> BacklogView {
    BacklogView {
        pending_days: 15,
        stuck_days: 16,
        ..empty_backlog()
    }
}

struct EmptyBacklog;

impl BacklogViewReader for EmptyBacklog {
    fn read_backlog_view(
        &self,
        _journal_root: &Path,
        _now: Timestamp,
        _system_talent_root: &Path,
        _apps_root: &Path,
    ) -> Result<BacklogView, HealthError> {
        Ok(empty_backlog())
    }
}

struct FailingBacklog;

impl BacklogViewReader for FailingBacklog {
    fn read_backlog_view(
        &self,
        _journal_root: &Path,
        _now: Timestamp,
        _system_talent_root: &Path,
        _apps_root: &Path,
    ) -> Result<BacklogView, HealthError> {
        Err(HealthError::Source("injected backlog failure".to_owned()))
    }
}

#[derive(Default)]
struct RecordingWriter {
    document: RefCell<Option<StatsDocument>>,
}

impl RecordingWriter {
    fn document(&self) -> StatsDocument {
        self.document.borrow().clone().unwrap()
    }
}

impl DocumentWriter for RecordingWriter {
    fn write_document(
        &self,
        _path: &Path,
        payload: &StatsDocument,
    ) -> Result<(), JournalStatsError> {
        self.document.replace(Some(payload.clone()));
        Ok(())
    }
}

#[derive(Default)]
struct FailingWriter {
    calls: Cell<usize>,
}

impl DocumentWriter for FailingWriter {
    fn write_document(
        &self,
        _path: &Path,
        _payload: &StatsDocument,
    ) -> Result<(), JournalStatsError> {
        self.calls.set(self.calls.get() + 1);
        Err(JournalStatsError::Validation(
            "injected writer failure".to_owned(),
        ))
    }
}

fn run_with(
    root: &Path,
    system: &Path,
    apps: &Path,
    args: &[&str],
    reader: &dyn BacklogViewReader,
    writer: &dyn DocumentWriter,
) -> crate::CliRun {
    run_cli(&words(args), root, now(), system, apps, reader, writer)
}

fn fixture_help() -> &'static str {
    let header = "=== journal-stats --help\n";
    let start = FIXTURE.find(header).unwrap() + header.len();
    let rest = &FIXTURE[start..];
    let end = rest.find("\n=== ").unwrap_or(rest.len());
    &rest[..end]
}

fn value(document: StatsDocument) -> Value {
    serde_json::to_value(document).unwrap()
}

fn set_modified(path: &Path, modified: SystemTime) {
    filetime::set_file_mtime(path, filetime::FileTime::from_system_time(modified)).unwrap();
}

#[test]
fn ac1_help_matches_real_reference_fixture() {
    let temporary = TempDir::new().unwrap();
    let reader = EmptyBacklog;
    let writer = RecordingWriter::default();
    let result = run_cli(
        &words(&["--help"]),
        temporary.path(),
        now(),
        temporary.path(),
        temporary.path(),
        &reader,
        &writer,
    );

    assert_eq!(result.stdout, fixture_help());
    assert_eq!(result.stderr, "");
    assert_eq!(result.exit_code, 0);
}

#[test]
fn ac2_run_builds_full_expected_document() {
    let mut scan = DayScan {
        stats: DayStats {
            transcript_sessions: 1,
            transcript_segments: 2,
            transcript_duration: 3.125,
            transcript_ranges: 4,
            percept_sessions: 5,
            percept_frames: 6,
            percept_duration: 7.25,
            percept_ranges: 8,
            browser_segments: 9,
            pending_segments: 10,
            segments_pending_think: 11,
            outputs_processed: 12,
            outputs_pending: 13,
            day_bytes: 14,
            segment_fold_failed: false,
        },
        ..DayScan::default()
    };
    scan.agent_data.insert(
        "focus".to_owned(),
        ActivityTotals {
            count: 2,
            minutes: 1.125,
        },
    );
    scan.facet_data.insert(
        "work".to_owned(),
        ActivityTotals {
            count: 3,
            minutes: 2.675,
        },
    );
    scan.heatmap_data.weekday = 2;
    scan.heatmap_data.hours.insert(3, 4.5);
    scan.heatmap_data.hours.insert(4, 1.25);
    let mut scans = std::collections::BTreeMap::new();
    scans.insert(DAY.to_owned(), scan);
    let mut tokens = TokenUsage::default();
    tokens
        .by_day
        .entry(DAY.to_owned())
        .or_default()
        .entry("model".to_owned())
        .or_default()
        .insert("input".to_owned(), 17);
    tokens
        .by_model
        .entry("model".to_owned())
        .or_default()
        .insert("input".to_owned(), 17);

    assert_eq!(
        value(assemble_document(
            &scans,
            tokens,
            populated_backlog(),
            now(),
            Vec::new()
        )),
        json!({
            "schema_version": crate::SCHEMA_VERSION,
            "generated_at": "2026-01-06T12:00:00.000000+00:00",
            "day_count": 1,
            "days": {DAY: {
                "transcript_sessions": 1,
                "transcript_segments": 2,
                "transcript_duration": 3.125,
                "transcript_ranges": 4,
                "percept_sessions": 5,
                "percept_frames": 6,
                "percept_duration": 7.25,
                "percept_ranges": 8,
                "browser_segments": 9,
                "pending_segments": 10,
                "segments_pending_think": 11,
                "outputs_processed": 12,
                "outputs_pending": 13,
                "day_bytes": 14
            }},
            "totals": {
                "transcript_sessions": 1,
                "transcript_segments": 2,
                "transcript_duration": 3.125,
                "transcript_ranges": 4,
                "percept_sessions": 5,
                "percept_frames": 6,
                "percept_duration": 7.25,
                "percept_ranges": 8,
                "browser_segments": 9,
                "pending_segments": 10,
                "segments_pending_think": 11,
                "outputs_processed": 12,
                "outputs_pending": 13,
                "day_bytes": 14,
                "total_transcript_duration": 3.125,
                "total_percept_duration": 7.25,
                "backlog_pending_days": 15,
                "backlog_stuck_days": 16
            },
            "heatmap": [
                [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 4.5, 1.25, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
            ],
            "tokens": {"by_day": {DAY: {"model": {"input": 17}}}, "by_model": {"model": {"input": 17}}},
            "talents": {"counts": {"focus": 2}, "minutes": {"focus": 1.12}, "counts_by_day": {DAY: {"focus": 2}}},
            "facets": {"counts": {"work": 3}, "minutes": {"work": 2.67}, "counts_by_day": {DAY: {"work": 3}}},
            "backlog": {
                "window": 30,
                "days": [],
                "pending_days": 15,
                "stuck_days": 16,
                "oldest_pending_day": null,
                "errors": [],
                "degraded": false,
                "malformed_line_count": 0
            },
            "segment_fold_failed_days": [],
            "evidence_unreadable_days": []
        })
    );
}

#[test]
fn ac2_run_cli_writes_a_document() {
    let (temporary, system, apps) = setup();
    let reader = EmptyBacklog;
    let writer = RecordingWriter::default();

    let result = run_with(temporary.path(), &system, &apps, &[], &reader, &writer);

    assert_eq!(result.exit_code, 0);
    assert_eq!(value(writer.document())["day_count"], 1);
    assert!(
        result.stdout.starts_with("Wrote stats for 1 day to "),
        "{}",
        result.stdout
    );
    assert!(result.stdout.contains("/stats.json\n"), "{}", result.stdout);
}

#[test]
fn ac3_unknown_argument_has_reference_usage_error() {
    let temporary = TempDir::new().unwrap();
    let reader = EmptyBacklog;
    let writer = RecordingWriter::default();
    let result = run_cli(
        &words(&["--nonsense"]),
        temporary.path(),
        now(),
        temporary.path(),
        temporary.path(),
        &reader,
        &writer,
    );

    assert_eq!(result.exit_code, 2);
    assert_eq!(result.stdout, "");
    assert_eq!(
        result.stderr,
        "usage: solstone journal journal-stats [-h] [--no-cache] [-v] [-d]\n\
         solstone journal journal-stats: error: unrecognized arguments: --nonsense\n"
    );
}

#[test]
fn ac4_token_miss_uses_filename_day_and_tolerates_bad_entries() {
    let (temporary, system, apps) = setup();
    let root = temporary.path();
    let tokens = root.join("tokens");
    fs::create_dir_all(&tokens).unwrap();
    // now() is 2026-01-06 12:00 UTC. A UTC re-bucket would file these under
    // 20260106. The filename is 20260105; filename wins.
    let timestamp = now().as_second();
    fs::write(
        tokens.join("20260105.jsonl"),
        format!(
            "{{\"timestamp\":{timestamp},\"model\":\"model\",\"usage\":{{\"input\":3,\"skip\":\"x\",\"true_value\":true,\"false_value\":false,\"float_value\":1.0,\"string_value\":\"4\"}}}}\n\
             {{\"timestamp\":{timestamp},\"usage\":{{\"output\":2}}}}\n\
             {{\"timestamp\":0,\"model\":\"epoch\",\"usage\":{{\"input\":9}}}}\n\
             not-json\n"
        ),
    )
    .unwrap();
    let reader = EmptyBacklog;
    let writer = RecordingWriter::default();

    assert_eq!(
        run_with(root, &system, &apps, &[], &reader, &writer).exit_code,
        0
    );
    let document = value(writer.document());
    assert_eq!(document["tokens"]["by_day"][DAY]["model"]["input"], 3);
    assert!(document["tokens"]["by_day"].get("20260106").is_none());
    assert!(
        document["tokens"]["by_day"][DAY]["model"]
            .get("skip")
            .is_none()
    );
    assert_eq!(document["tokens"]["by_day"][DAY]["unknown"]["output"], 2);
    assert_eq!(document["tokens"]["by_model"]["model"]["input"], 3);
    assert_eq!(document["tokens"]["by_day"][DAY]["model"]["true_value"], 1);
    assert_eq!(document["tokens"]["by_day"][DAY]["model"]["false_value"], 0);
    assert!(
        document["tokens"]["by_day"][DAY]["model"]
            .get("float_value")
            .is_none()
    );
    assert!(
        document["tokens"]["by_day"][DAY]["model"]
            .get("string_value")
            .is_none()
    );
    assert!(document["tokens"]["by_day"].get("19700101").is_none());
}

#[test]
fn ac5_unversioned_token_cache_rebuilds_and_cache_io_is_optional() {
    let (temporary, system, apps) = setup();
    let root = temporary.path();
    let tokens = root.join("tokens");
    fs::create_dir_all(&tokens).unwrap();
    let timestamp = now().as_second() - 86_400;
    let source = tokens.join("20260105.jsonl");
    fs::write(
        &source,
        format!("{{\"timestamp\":{timestamp},\"model\":\"source\",\"usage\":{{\"input\":1}}}}\n"),
    )
    .unwrap();
    let cache = tokens.join("20260105.tokens_cache.json");
    fs::write(&cache, "{\"cached\":{\"input\":9}}").unwrap();
    let source_mtime = fs::metadata(&source).unwrap().modified().unwrap();
    set_modified(&cache, source_mtime + Duration::from_secs(2));

    let broken_source = tokens.join("20260104.jsonl");
    fs::write(
        &broken_source,
        format!(
            "{{\"timestamp\":{},\"model\":\"fallback\",\"usage\":{{\"input\":2}}}}\n",
            timestamp - 86_400
        ),
    )
    .unwrap();
    let broken_cache = tokens.join("20260104.tokens_cache.json");
    fs::create_dir(&broken_cache).unwrap();
    let broken_mtime = fs::metadata(&broken_source).unwrap().modified().unwrap();
    set_modified(&broken_cache, broken_mtime + Duration::from_secs(2));

    let reader = EmptyBacklog;
    let writer = RecordingWriter::default();
    let result = run_with(root, &system, &apps, &["--debug"], &reader, &writer);
    let document = value(writer.document());

    assert_eq!(result.exit_code, 0);
    assert_eq!(document["tokens"]["by_day"][DAY]["source"]["input"], 1);
    assert!(document["tokens"]["by_day"][DAY].get("cached").is_none());
    assert_eq!(
        document["tokens"]["by_day"]["20260104"]["fallback"]["input"],
        2
    );
    assert!(result.stderr.contains("Token cache load failed"));
    assert!(result.stderr.contains("Token cache save failed"));
}

#[test]
fn ac6_token_cache_and_cold_scan_agree_on_filename_day() {
    let (temporary, system, apps) = setup();
    let root = temporary.path();
    let tokens = root.join("tokens");
    fs::create_dir_all(&tokens).unwrap();
    // Timestamp UTC-buckets to 20260104. Filename is 20260105. Both runs
    // must file under the filename so a cache hit cannot move the day.
    fs::write(
        tokens.join("20260105.jsonl"),
        format!(
            "{{\"timestamp\":{},\"model\":\"model\",\"usage\":{{\"input\":4}}}}\n",
            now().as_second() - 172_800
        ),
    )
    .unwrap();
    let reader = EmptyBacklog;
    let first_writer = RecordingWriter::default();
    let second_writer = RecordingWriter::default();

    assert_eq!(
        run_with(root, &system, &apps, &[], &reader, &first_writer).exit_code,
        0
    );
    let first = value(first_writer.document());
    assert_eq!(first["tokens"]["by_day"][DAY]["model"]["input"], 4);
    assert!(first["tokens"]["by_day"].get("20260104").is_none());
    assert_eq!(
        run_with(root, &system, &apps, &[], &reader, &second_writer).exit_code,
        0
    );
    let second = value(second_writer.document());
    assert_eq!(second["tokens"]["by_day"][DAY]["model"]["input"], 4);
    assert!(second["tokens"]["by_day"].get("20260104").is_none());
}

#[test]
fn ac7_no_cache_bypasses_day_and_token_caches() {
    let (temporary, system, apps) = setup();
    let root = temporary.path();
    let day_cache = root.join("chronicle").join(DAY).join("stats.json");
    let mut cached_scan = DayScan::default();
    cached_scan.stats.transcript_sessions = 99;
    fs::write(&day_cache, serde_json::to_string(&cached_scan).unwrap()).unwrap();

    let tokens = root.join("tokens");
    fs::create_dir_all(&tokens).unwrap();
    let timestamp = now().as_second() - 86_400;
    let source = tokens.join("20260105.jsonl");
    fs::write(
        &source,
        format!("{{\"timestamp\":{timestamp},\"model\":\"model\",\"usage\":{{\"input\":1}}}}\n"),
    )
    .unwrap();
    let cache = tokens.join("20260105.tokens_cache.json");
    fs::write(&cache, "{\"model\":{\"input\":99}}").unwrap();
    let source_mtime = fs::metadata(&source).unwrap().modified().unwrap();
    set_modified(&cache, source_mtime + Duration::from_secs(2));

    let reader = EmptyBacklog;
    let cached_writer = RecordingWriter::default();
    let uncached_writer = RecordingWriter::default();
    assert_eq!(
        run_with(root, &system, &apps, &[], &reader, &cached_writer).exit_code,
        0
    );
    let day_cache_bytes = fs::read(&day_cache).unwrap();
    let day_cache_mtime = fs::metadata(&day_cache).unwrap().modified().unwrap();
    // Give the no-cache invocation a structurally valid but incorrect saved
    // count. It must use the source, and leave even this sidecar untouched.
    let mut poisoned: Value = serde_json::from_slice(&fs::read(&cache).unwrap()).unwrap();
    poisoned["models"]["model"]["input"] = json!(88);
    fs::write(&cache, serde_json::to_vec(&poisoned).unwrap()).unwrap();
    let token_cache_bytes = fs::read(&cache).unwrap();
    let token_cache_mtime = fs::metadata(&cache).unwrap().modified().unwrap();
    let uncached_day_cache = root.join("chronicle").join(OTHER_DAY).join("stats.json");
    fs::create_dir_all(uncached_day_cache.parent().unwrap()).unwrap();
    let uncached_token = tokens.join(format!("{OTHER_DAY}.jsonl"));
    fs::write(
        &uncached_token,
        format!(
            "{{\"timestamp\":{},\"model\":\"other\",\"usage\":{{\"input\":2}}}}\n",
            timestamp - 86_400
        ),
    )
    .unwrap();
    let uncached_token_cache = tokens.join(format!("{OTHER_DAY}.tokens_cache.json"));
    assert_eq!(
        run_with(
            root,
            &system,
            &apps,
            &["--no-cache"],
            &reader,
            &uncached_writer
        )
        .exit_code,
        0
    );
    let cached = value(cached_writer.document());
    let uncached = value(uncached_writer.document());
    // An unsigned day cache predates source validation and must be rebuilt.
    assert_eq!(cached["days"][DAY]["transcript_sessions"], 0);
    assert_eq!(uncached["days"][DAY]["transcript_sessions"], 0);
    assert_eq!(cached["tokens"]["by_day"][DAY]["model"]["input"], 1);
    assert_eq!(uncached["tokens"]["by_day"][DAY]["model"]["input"], 1);
    assert_eq!(fs::read(&day_cache).unwrap(), day_cache_bytes);
    assert_eq!(
        fs::metadata(&day_cache).unwrap().modified().unwrap(),
        day_cache_mtime
    );
    assert_eq!(fs::read(&cache).unwrap(), token_cache_bytes);
    assert_eq!(
        fs::metadata(&cache).unwrap().modified().unwrap(),
        token_cache_mtime
    );
    assert!(!uncached_day_cache.exists());
    assert!(!uncached_token_cache.exists());
}

#[test]
fn rounded_minutes_match_python_half_even_behavior() {
    let mut scan = DayScan::default();
    for (name, minutes) in [
        ("exact_even", 1.125),
        ("exact_odd", 1.375),
        ("above_tie", 1.135),
        ("below_tie", 2.675),
        ("small", 0.005),
    ] {
        scan.agent_data
            .insert(name.to_owned(), ActivityTotals { count: 1, minutes });
        scan.facet_data
            .insert(name.to_owned(), ActivityTotals { count: 1, minutes });
    }
    let mut scans = std::collections::BTreeMap::new();
    scans.insert(DAY.to_owned(), scan);

    let document = value(assemble_document(
        &scans,
        TokenUsage::default(),
        empty_backlog(),
        now(),
        Vec::new(),
    ));
    let expected = json!({
        "above_tie": 1.14,
        "below_tie": 2.67,
        "exact_even": 1.12,
        "exact_odd": 1.38,
        "small": 0.01,
    });

    assert_eq!(document["talents"]["minutes"], expected);
    assert_eq!(document["facets"]["minutes"], expected);
}

#[test]
fn day_cache_save_failure_is_debug_only() {
    let (temporary, system, apps) = setup();
    let root = temporary.path();
    fs::create_dir(root.join("chronicle").join(DAY).join("stats.json")).unwrap();
    let reader = EmptyBacklog;
    let normal_writer = RecordingWriter::default();
    let debug_writer = RecordingWriter::default();

    let normal = run_with(root, &system, &apps, &[], &reader, &normal_writer);
    let debug = run_with(root, &system, &apps, &["--debug"], &reader, &debug_writer);

    assert_eq!(normal.exit_code, 0);
    assert!(!normal.stderr.contains("Day cache save failed"));
    assert_eq!(debug.exit_code, 0);
    assert!(debug.stderr.contains("Day cache save failed for 20260105"));
}

/// A broken talent configuration is a property of the journal, not of whichever
/// day sorts first.  ⛔ It must not be contained and reported as day damage.
#[test]
fn journal_scoped_prerequisite_failure_names_the_prerequisite_not_a_day() {
    let (temporary, system, apps) = setup();
    fs::create_dir_all(&system).unwrap();
    fs::write(system.join("invalid.md"), "{\n\"type\": generate\n}\n").unwrap();
    let reader = EmptyBacklog;
    let writer = RecordingWriter::default();

    let result = run_with(temporary.path(), &system, &apps, &[], &reader, &writer);

    assert_eq!(result.exit_code, 1);
    assert!(
        result
            .stderr
            // ⛔ Not "talent". This string reaches an owner on `journal
            // journal-stats` stderr, so the word is a canon defect there.
            .starts_with("Error loading the journal's daily configuration:"),
        "{}",
        result.stderr
    );
    assert!(
        !result.stderr.contains("Error scanning"),
        "a journal-scoped fault must not be blamed on a day: {}",
        result.stderr
    );
    assert!(!result.stderr.starts_with("Error writing stats.json:"));
}

fn daily_talent(system: &Path) {
    fs::create_dir_all(system).unwrap();
    fs::write(
        system.join("morning_briefing.md"),
        "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"output\":\"json\",\"schedule\":\"daily\",\"priority\":50,\"hook\":{\"pre\":\"morning_briefing\"}\n}\nBrief the morning.",
    )
    .unwrap();
}

/// Damage a source file the evidence projection has to read whole.  This is the
/// shape the reference host actually carries: a capture writer cut off mid-line.
fn damage_via_truncated_source(root: &Path, day: &str) {
    let dir = root
        .join("chronicle")
        .join(day)
        .join("suze")
        .join("120000_300");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("audio.jsonl"),
        "{\"start\":\"12:00:00\",\"text\":\"fine\"}\n{\"start\":\"12:00:01\",\"te",
    )
    .unwrap();
}

/// One damaged day cannot discard every other day's statistics.
///
/// Falsifier: replace the per-day `match` in `run()` with `?` and both arms of
/// this test red.  Both damage sources are permission-independent, so a CI that
/// happens to run as root cannot turn the falsifier green.
#[test]
fn a_day_that_cannot_be_scanned_is_named_and_the_rest_still_scan() {
    let label = "truncated source file";
    let (temporary, system, apps) = setup();
    let root = temporary.path();
    daily_talent(&system);
    fs::create_dir_all(root.join("chronicle").join(OTHER_DAY)).unwrap();
    damage_via_truncated_source(root, DAY);

    let reader = EmptyBacklog;
    let writer = RecordingWriter::default();
    let result = run_with(root, &system, &apps, &[], &reader, &writer);

    assert_eq!(result.exit_code, 0, "{label}: {}", result.stderr);
    let document = writer.document();
    assert_eq!(
        document.evidence_unreadable_days.len(),
        1,
        "{label}: expected exactly one damaged day"
    );
    assert_eq!(document.evidence_unreadable_days[0].day, DAY, "{label}");
    assert!(
        !document.evidence_unreadable_days[0].cause.is_empty(),
        "{label}: a damaged day must carry its cause"
    );
    assert!(
        document.days.contains_key(OTHER_DAY),
        "{label}: the healthy day must still be scanned"
    );
    assert!(
        !document.days.contains_key(DAY),
        "{label}: a damaged day contributes no statistics"
    );
    assert_eq!(
        document.day_count, 1,
        "{label}: day_count counts days that scanned"
    );
    // The failure is remembered against the day's inputs, so an unchanged
    // damaged day is not read again on every run; it never outlives a repair.
    let remembered: serde_json::Value = serde_json::from_slice(
        &fs::read(root.join("chronicle").join(DAY).join("stats.json")).unwrap(),
    )
    .unwrap();
    assert!(
        remembered["unreadable"]["cause"].is_string() && remembered.get("stats").is_none(),
        "{label}: a damaged day publishes only its remembered failure: {remembered}"
    );
    let again = RecordingWriter::default();
    let rerun = run_with(root, &system, &apps, &[], &reader, &again);
    assert_eq!(rerun.exit_code, 0, "{label}: {}", rerun.stderr);
    assert_eq!(
        again.document().evidence_unreadable_days,
        document.evidence_unreadable_days,
        "{label}: an unchanged damaged day reports the same cause"
    );
    let dir = root
        .join("chronicle")
        .join(DAY)
        .join("suze")
        .join("120000_300");
    fs::write(
        dir.join("audio.jsonl"),
        "{\"start\":\"12:00:00\",\"text\":\"fine\"}\n",
    )
    .unwrap();
    let repaired = RecordingWriter::default();
    let after = run_with(root, &system, &apps, &[], &reader, &repaired);
    assert_eq!(after.exit_code, 0, "{label}: {}", after.stderr);
    let document = repaired.document();
    assert!(
        document.evidence_unreadable_days.is_empty(),
        "{label}: a repaired day must scan again: {:?}",
        document.evidence_unreadable_days
    );
    assert!(
        document.days.contains_key(DAY),
        "{label}: the repaired day scans"
    );
}

#[test]
fn ac8_counts_by_day_requires_positive_count() {
    let mut scan = DayScan::default();
    scan.agent_data.insert(
        "zero".to_owned(),
        ActivityTotals {
            count: 0,
            minutes: 1.0,
        },
    );
    scan.facet_data.insert(
        "facet".to_owned(),
        ActivityTotals {
            count: 0,
            minutes: 2.0,
        },
    );
    let mut scans = std::collections::BTreeMap::new();
    scans.insert(DAY.to_owned(), scan);

    let document = value(assemble_document(
        &scans,
        crate::document::TokenUsage::default(),
        empty_backlog(),
        now(),
        Vec::new(),
    ));

    assert_eq!(document["talents"]["counts"], json!({"zero": 0}));
    assert_eq!(document["talents"]["minutes"], json!({"zero": 1.0}));
    assert_eq!(document["talents"]["counts_by_day"], json!({}));
    assert_eq!(document["facets"]["counts_by_day"], json!({}));
}

#[test]
fn ac9_heatmap_accumulates_all_days() {
    let mut first = DayScan::default();
    first.heatmap_data.weekday = 0;
    first.heatmap_data.hours.insert(10, 1.25);
    let mut second = DayScan::default();
    second.heatmap_data.weekday = 0;
    second.heatmap_data.hours.insert(10, 0.75);
    second.heatmap_data.hours.insert(11, 2.0);
    let mut scans = std::collections::BTreeMap::new();
    scans.insert("20260105".to_owned(), first);
    scans.insert("20260112".to_owned(), second);

    let document = value(assemble_document(
        &scans,
        crate::document::TokenUsage::default(),
        empty_backlog(),
        now(),
        Vec::new(),
    ));

    assert_eq!(document["heatmap"][0][10], 2.0);
    assert_eq!(document["heatmap"][0][11], 2.0);
    assert_eq!(document["heatmap"][1][10], 0.0);
}

#[test]
fn the_compact_report_separates_what_waits_from_before_its_days() {
    let last = solstone_core_time::parse_day(DAY).unwrap();
    let scans = (0..31)
        .map(|offset| {
            let mut scan = DayScan::default();
            scan.stats.segments_pending_think = if offset == 30 { 5 } else { 1 };
            let day = last - jiff::Span::new().days(offset);
            (solstone_core_time::day_key(day), scan)
        })
        .collect();
    let compact = assemble_document(
        &scans,
        TokenUsage::default(),
        empty_backlog(),
        now(),
        vec![],
    )
    .dashboard("2026-04-03T12:00:00Z", None);
    assert_eq!(compact["days"].as_object().unwrap().len(), 30);
    assert_eq!(compact["totals"]["segments_pending_think"], 35);
    assert_eq!(compact["older_segments_pending_think"], 5);
}

#[test]
fn ac10_backlog_reader_error_produces_degraded_view() {
    let (temporary, system, apps) = setup();
    let writer = RecordingWriter::default();
    let result = run_with(
        temporary.path(),
        &system,
        &apps,
        &[],
        &FailingBacklog,
        &writer,
    );

    assert_eq!(result.exit_code, 0);
    let document = value(writer.document());
    assert_eq!(document["backlog"]["degraded"], true);
    assert_eq!(document["backlog"]["malformed_line_count"], 0);
    assert_eq!(document["backlog"]["days"], json!([]));
}

#[test]
fn saved_backlog_uses_the_supplied_payload_and_retains_coverage_errors() {
    let journal = TempDir::new().unwrap();
    let payload = TempDir::new().unwrap();
    let root = journal.path();
    let system = payload.path().join("talents");
    let apps = payload.path().join("apps");
    daily_talent(&system);
    let segment = root.join("chronicle").join(DAY).join("phone/120000_60");
    fs::create_dir_all(&segment).unwrap();
    fs::write(
        segment.join("audio.jsonl"),
        "{\"start\":\"12:00:00\",\"text\":\"a retained owner recording\"}\n",
    )
    .unwrap();
    let reader = crate::FilesystemBacklogViewReader;
    let run = || {
        let result = crate::run_cli_with_cache_checked(
            &[],
            root,
            now(),
            &system,
            &apps,
            &reader,
            &crate::FilesystemDocumentWriter,
            &crate::FilesystemDayCacheWriter,
            &|| Ok(()),
        );
        assert_eq!(result.exit_code, 0, "{}", result.stderr);
        serde_json::from_slice::<Value>(&fs::read(root.join("stats.json")).unwrap()).unwrap()
    };
    let saved = run();
    let day = &saved["backlog"]["days"][0];
    let units = day["daily_coverage"]["units"].as_array().unwrap();
    assert_eq!(
        units.len(),
        1,
        "must use the distinct supplied payload: {day}"
    );
    assert_eq!(units[0]["identity"]["name"], "morning_briefing");
    let expected = solstone_core_system::daily_coverage::read_daily_coverage_with_roots(
        root, DAY, &system, &apps,
    )
    .unwrap();
    assert_eq!(
        units[0]["contract_digest"], expected.units[0].contract_digest,
        "saved coverage must describe the supplied talent definition"
    );
    assert_eq!(units[0]["state"], "outstanding", "unmade work remains owed");
    assert_eq!(day["state"], "pending");
    assert_eq!(saved["backlog"]["degraded"], false);

    let before = fs::read(root.join("stats.json")).unwrap();
    fs::write(system.join("morning_briefing.md"), [0xff, 0xfe]).unwrap();
    let damaged = serde_json::to_value(
        reader
            .read_backlog_view(root, now(), &system, &apps)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        damaged["degraded"], true,
        "unreadable supplied definitions stay unknown"
    );
    assert_eq!(damaged["days"][0]["state"], "unknown");
    assert!(damaged["days"][0]["error"].is_object());
    let refused = run_with(
        root,
        &system,
        &apps,
        &[],
        &reader,
        &crate::FilesystemDocumentWriter,
    );
    assert_eq!(refused.exit_code, 1);
    assert_eq!(fs::read(root.join("stats.json")).unwrap(), before);
    assert!(segment.join("audio.jsonl").is_file());
}

#[test]
fn ac11_document_writer_failure_preserves_existing_bytes() {
    let (temporary, system, apps) = setup();
    let root = temporary.path();
    let existing = root.join("stats.json");
    fs::write(&existing, b"existing document\n").unwrap();
    let writer = FailingWriter::default();
    let reader = EmptyBacklog;

    let result = run_with(root, &system, &apps, &[], &reader, &writer);

    assert_eq!(result.exit_code, 1);
    assert_eq!(
        result.stderr,
        "Error writing stats.json: stats validation failed: injected writer failure\n"
    );
    assert_eq!(writer.calls.get(), 1);
    assert_eq!(fs::read(&existing).unwrap(), b"existing document\n");
}

#[test]
fn ac12_duration_fold_and_generated_at_are_stable() {
    let scan = DayScan {
        stats: DayStats {
            transcript_duration: 1.25,
            percept_duration: 2.5,
            ..DayStats::default()
        },
        ..DayScan::default()
    };
    let mut scans = std::collections::BTreeMap::new();
    scans.insert(DAY.to_owned(), scan);
    let document = value(assemble_document(
        &scans,
        crate::document::TokenUsage::default(),
        empty_backlog(),
        now(),
        Vec::new(),
    ));

    assert_eq!(document["generated_at"], "2026-01-06T12:00:00.000000+00:00");
    assert_eq!(document["totals"]["transcript_duration"], 1.25);
    assert_eq!(document["totals"]["percept_duration"], 2.5);
    assert_eq!(document["totals"]["total_transcript_duration"], 1.25);
    assert_eq!(document["totals"]["total_percept_duration"], 2.5);
    assert_eq!(document["totals"]["day_bytes"], 0);
}

#[test]
fn ac13_segment_fold_failure_signal_is_top_level() {
    let scan = DayScan {
        stats: DayStats {
            segment_fold_failed: true,
            ..DayStats::default()
        },
        ..DayScan::default()
    };
    let mut scans = std::collections::BTreeMap::new();
    scans.insert(DAY.to_owned(), scan);
    let document = value(assemble_document(
        &scans,
        crate::document::TokenUsage::default(),
        empty_backlog(),
        now(),
        Vec::new(),
    ));

    assert_eq!(document["segment_fold_failed_days"], json!([DAY]));
    assert!(document["days"][DAY].get("segment_fold_failed").is_none());
}

#[cfg(feature = "full-tests")]
#[test]
fn overlapping_summary_producers_serialize_before_scanning_and_publish_the_last_input() {
    use std::sync::mpsc;
    struct HeldBacklog {
        entered: mpsc::Sender<()>,
        release: mpsc::Receiver<()>,
    }
    impl BacklogViewReader for HeldBacklog {
        fn read_backlog_view(
            &self,
            _: &Path,
            _: Timestamp,
            _: &Path,
            _: &Path,
        ) -> Result<BacklogView, HealthError> {
            self.entered.send(()).unwrap();
            self.release.recv_timeout(Duration::from_secs(10)).unwrap();
            Ok(empty_backlog())
        }
    }
    let (temporary, system, apps) = setup();
    let root = temporary.path();
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    std::thread::scope(|scope| {
        let system = &system;
        let apps = &apps;
        let first = scope.spawn(move || {
            run_with(
                root,
                system,
                apps,
                &[],
                &HeldBacklog {
                    entered: entered_tx,
                    release: release_rx,
                },
                &crate::FilesystemDocumentWriter,
            )
        });
        entered_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        // Probe the actual producer's retained sidecar while it is between
        // scanning and publication. This fails deterministically if the scan
        // lock is removed, without relying on the second thread's speed.
        let held = solstone_core_journal_io::hold_lock(
            root.join("stats.json"),
            solstone_core_journal_io::LockOptions {
                timeout: Duration::ZERO,
                ..Default::default()
            },
        )
        .is_err();
        fs::create_dir_all(root.join("chronicle").join(OTHER_DAY)).unwrap();
        let second = scope.spawn(move || {
            run_with(
                root,
                system,
                apps,
                &[],
                &EmptyBacklog,
                &crate::FilesystemDocumentWriter,
            )
        });
        release_tx.send(()).unwrap();
        assert_eq!(first.join().unwrap().exit_code, 0);
        assert_eq!(second.join().unwrap().exit_code, 0);
        assert!(
            held,
            "the first producer must retain scan authority until publication"
        );
    });
    let result: Value =
        serde_json::from_slice(&fs::read(root.join("stats.json")).unwrap()).unwrap();
    assert_eq!(
        result["day_count"], 2,
        "the later scan includes input arriving during the first"
    );
}

#[test]
fn cancellation_while_waiting_for_summary_authority_preserves_the_previous_document() {
    let (temporary, system, apps) = setup();
    let root = temporary.path();
    let destination = root.join("stats.json");
    fs::write(&destination, b"previous summary").unwrap();
    let held = solstone_core_journal_io::hold_lock(&destination, Default::default()).unwrap();
    let checks = Cell::new(0);
    let result = crate::run_cli_with_cache_checked(
        &[],
        root,
        now(),
        &system,
        &apps,
        &EmptyBacklog,
        &crate::FilesystemDocumentWriter,
        &crate::FilesystemDayCacheWriter,
        &|| {
            checks.set(checks.get() + 1);
            if checks.get() >= 3 {
                Err("stopped while waiting".into())
            } else {
                Ok(())
            }
        },
    );
    assert_eq!(result.exit_code, 1);
    assert!(result.stderr.contains("stopped while waiting"));
    assert_eq!(fs::read(&destination).unwrap(), b"previous summary");
    drop(held);
    assert_eq!(
        run_with(
            root,
            &system,
            &apps,
            &[],
            &EmptyBacklog,
            &crate::FilesystemDocumentWriter
        )
        .exit_code,
        0
    );
}

#[test]
fn historical_contributions_follow_hidden_moved_and_removed_sources() {
    let (temp, system, apps) = setup();
    let root = temp.path();
    // Exceed the rotating check budget. The edited day sorts after its first batch.
    for offset in 1..=40 {
        let date = solstone_core_time::parse_day(DAY).unwrap() - jiff::Span::new().days(offset);
        fs::create_dir_all(
            root.join("chronicle")
                .join(solstone_core_time::day_key(date)),
        )
        .unwrap();
    }
    let at: Timestamp = "2026-04-03T12:00:00Z".parse().unwrap();
    let run = |args: &[&str], time| {
        let result = run_cli(
            &words(args),
            root,
            time,
            &system,
            &apps,
            &EmptyBacklog,
            &crate::FilesystemDocumentWriter,
        );
        assert_eq!(result.exit_code, 0, "{}", result.stderr);
        serde_json::from_slice::<Value>(&fs::read(root.join("stats.json")).unwrap()).unwrap()
    };
    let day = root.join("chronicle").join(DAY);
    let direct = day.join("120000_60");
    fs::create_dir(&direct).unwrap();
    let transcript = direct.join("audio.jsonl");
    fs::write(&transcript, "header\n{\"start\":\"12:00:00\"}\n").unwrap();
    fs::write(
        direct.join("screen.jsonl"),
        "{\"frame_id\":1,\"timestamp\":1}\n",
    )
    .unwrap();
    let activity = root
        .join("facets/work/activities")
        .join(format!("{DAY}.jsonl"));
    fs::create_dir_all(activity.parent().unwrap()).unwrap();
    let visible = "{\"activity\":\"meeting\",\"segments\":[\"120000_60\"]}\n";
    fs::write(&activity, visible).unwrap();
    let oldest = solstone_core_time::day_key(
        solstone_core_time::parse_day(DAY).unwrap() - jiff::Span::new().days(40),
    );
    fs::write(
        activity.with_file_name(format!("{oldest}.jsonl")),
        visible.replace("meeting", "reading"),
    )
    .unwrap();
    fs::create_dir_all(root.join("tokens")).unwrap();
    fs::write(
        root.join("tokens").join(format!("{oldest}.jsonl")),
        r#"{"timestamp":1,"model":"local","usage":{"total_tokens":7}}"#,
    )
    .unwrap();
    let original = run(&[], at);
    assert_eq!(original["days"][DAY]["transcript_segments"], 1);
    assert_eq!(original["days"][DAY]["percept_frames"], 1);
    assert_eq!(original["talents"]["counts"]["meeting"], 1);
    fs::write(
        &activity,
        visible.replace("\"activity\"", "\"hidden\":true,\"activity\""),
    )
    .unwrap();
    let later = at + jiff::SignedDuration::from_mins(15);
    let hidden = run(&[], later);
    assert!(hidden["talents"]["counts"].get("meeting").is_none());
    assert_eq!(hidden["day_count"], 41);
    // The legacy clock dates the least recent source check, not the chart publication.
    assert_eq!(original["generated_at"], hidden["generated_at"]);
    let compact: Value =
        serde_json::from_slice(&fs::read(root.join("stats-dashboard.json")).unwrap()).unwrap();
    assert_ne!(compact["generated_at"], hidden["generated_at"]);
    assert_eq!(compact["day_count"], hidden["day_count"]);
    assert_eq!(compact["days"].as_object().unwrap().len(), 30);
    assert!(compact["days"][DAY].get("daily_coverage").is_none());
    assert!(compact["days"].get(&oldest).is_none());
    assert_eq!(
        compact["tokens"]["by_day"][&oldest]["local"]["total_tokens"],
        7
    );
    assert_eq!(compact["talents"]["counts_by_day"][&oldest]["reading"], 1);
    assert_eq!(compact["facets"]["counts_by_day"][&oldest]["work"], 1);
    assert_eq!(
        compact["disk_measured_at"]
            .as_str()
            .unwrap()
            .parse::<Timestamp>()
            .unwrap(),
        at
    );

    let moved = root
        .join("facets/personal/activities")
        .join(format!("{DAY}.jsonl"));
    fs::create_dir_all(moved.parent().unwrap()).unwrap();
    fs::rename(&activity, &moved).unwrap();
    fs::write(moved, visible).unwrap();
    fs::remove_file(transcript).unwrap();
    let refreshed = run(&[], later);
    let rebuilt = run(&["--no-cache"], later);
    assert_eq!(refreshed["days"][DAY]["transcript_segments"], 0);
    assert_eq!(
        refreshed["days"][DAY]["transcript_segments"],
        rebuilt["days"][DAY]["transcript_segments"]
    );
    assert_eq!(refreshed["facets"], rebuilt["facets"]);
    assert_eq!(refreshed["facets"]["counts"]["personal"], 1);
    assert_eq!(refreshed["heatmap"], rebuilt["heatmap"]);
}

#[test]
fn upgrade_keeps_last_report_until_its_bounded_source_rebuild_finishes() {
    let (temp, system, apps) = setup();
    let root = temp.path();
    for offset in 0..35 {
        let date = solstone_core_time::parse_day(DAY).unwrap() - jiff::Span::new().days(offset);
        fs::create_dir_all(
            root.join("chronicle")
                .join(solstone_core_time::day_key(date)),
        )
        .unwrap();
    }
    let previous_report = serde_json::to_vec(&assemble_document(
        &Default::default(),
        TokenUsage::default(),
        empty_backlog(),
        now(),
        vec![],
    ))
    .unwrap();
    fs::write(root.join("stats.json"), &previous_report).unwrap();
    set_modified(
        &root.join("stats.json"),
        SystemTime::try_from(now()).unwrap(),
    );
    let refresh = |at| {
        run_cli(
            &words(&["--refresh-if-due"]),
            root,
            at,
            &system,
            &apps,
            &EmptyBacklog,
            &crate::FilesystemDocumentWriter,
        )
    };
    // The first thinking run after an upgrade must also bound migration,
    // and leave the continuation on disk even without a previous work claim.
    let warmed = run_cli(
        &words(&["--daily-report"]),
        root,
        now(),
        &system,
        &apps,
        &EmptyBacklog,
        &crate::FilesystemDocumentWriter,
    );
    assert_eq!(warmed.exit_code, 0, "{}", warmed.stderr);
    assert!(warmed.stdout.is_empty());
    assert_eq!(fs::read(root.join("stats.json")).unwrap(), previous_report);
    assert!(!root.join("stats-evidence.json").exists());
    let count = solstone_core_journal_io::day_dirs(root)
        .unwrap()
        .values()
        .filter(|day| day.join("stats.json").is_file())
        .count();
    assert_eq!(count, crate::refresh::SWEEP_DAYS);
    assert!(
        root.join("chronicle")
            .join(DAY)
            .join("stats.json")
            .is_file()
    );
    let work: Value =
        serde_json::from_slice(&fs::read(root.join("stats-refresh-work.json")).unwrap()).unwrap();
    assert_eq!(work["pending_since"], now().as_millisecond());
    let finished = refresh(now() + jiff::SignedDuration::from_mins(15));
    assert_eq!(finished.exit_code, 0, "{}", finished.stderr);
    assert!(!finished.stdout.is_empty());
    let report: Value =
        serde_json::from_slice(&fs::read(root.join("stats.json")).unwrap()).unwrap();
    assert_eq!(report["day_count"], 35);
    assert!(root.join("stats-evidence.json").is_file());
    set_modified(
        &root.join("stats.json"),
        SystemTime::try_from(now() + jiff::SignedDuration::from_mins(15)).unwrap(),
    );
    let stable = fs::read(root.join("stats.json")).unwrap();
    let due = now() + jiff::SignedDuration::from_hours(25);
    let slice = refresh(due);
    assert_eq!(slice.exit_code, 0, "{}", slice.stderr);
    assert!(slice.stdout.is_empty());
    assert_eq!(fs::read(root.join("stats.json")).unwrap(), stable);
    let completed = refresh(due + jiff::SignedDuration::from_mins(15));
    assert_eq!(completed.exit_code, 0, "{}", completed.stderr);
    assert!(!completed.stdout.is_empty());
    assert_eq!(
        solstone_core_system_health::evidence_checked_at(root),
        Some(due)
    );
}

#[test]
fn days_counted_another_way_are_recounted_behind_the_last_whole_report() {
    let (temp, system, apps) = setup();
    let root = temp.path();
    let last = solstone_core_time::parse_day(DAY).unwrap();
    let days = crate::refresh::SWEEP_DAYS + 3;
    for offset in 0..days {
        let day = solstone_core_time::day_key(last - jiff::Span::new().days(offset as i64));
        let segment = root.join("chronicle").join(day).join("235812_302");
        fs::create_dir_all(&segment).unwrap();
        fs::write(
            segment.join("audio.jsonl"),
            "header\n{\"start\":\"23:58:12\"}\n{\"start\":\"00:03:12\"}\n",
        )
        .unwrap();
    }
    let run = |args: &[&str], at| {
        let result = run_cli(
            &words(args),
            root,
            at,
            &system,
            &apps,
            &EmptyBacklog,
            &crate::FilesystemDocumentWriter,
        );
        assert_eq!(result.exit_code, 0, "{}", result.stderr);
    };
    let read = |path: PathBuf| serde_json::from_slice::<Value>(&fs::read(path).unwrap()).unwrap();
    let total = || read(root.join("stats.json"))["totals"]["transcript_duration"].clone();
    let recounted = || {
        solstone_core_journal_io::day_dirs(root)
            .unwrap()
            .into_values()
            .filter(|day| read(day.join("stats.json"))["stats"]["transcript_duration"] == 300.0)
            .count()
    };
    run(&[], now());
    assert_eq!(total(), 300.0 * days as f64);

    // As an earlier way of counting left them, with the report made from them.
    for day in solstone_core_journal_io::day_dirs(root)
        .unwrap()
        .into_values()
    {
        let path = day.join("stats.json");
        let mut cache = read(path.clone());
        cache["input_revision"]["configuration"] = json!(1);
        cache["stats"]["transcript_duration"] = json!(86_100.0);
        fs::write(path, cache.to_string()).unwrap();
    }
    let mut report = read(root.join("stats.json"));
    report["totals"]["transcript_duration"] = json!(86_100.0 * days as f64);
    fs::write(root.join("stats.json"), report.to_string()).unwrap();
    set_modified(
        &root.join("stats.json"),
        SystemTime::try_from(now()).unwrap(),
    );

    run(&["--daily-report"], now());
    assert_eq!(recounted(), crate::refresh::SWEEP_DAYS);
    assert_eq!(total(), 86_100.0 * days as f64, "no half-recounted report");
    run(
        &["--refresh-if-due"],
        now() + jiff::SignedDuration::from_mins(15),
    );
    assert_eq!(recounted(), days);
    assert_eq!(total(), 300.0 * days as f64);
}
