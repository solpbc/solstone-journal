// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::Duration;

use jiff::civil::DateTime;
use serde_json::Value;
use solstone_core_callosum::CallosumSocketServer;
use solstone_core_import::cli_render::CliRun;
use solstone_core_import::{ImportError, ObservingSegment};
use solstone_core_import_host::audio::{
    AudioImportRecord, AudioImportRequest, AudioImportSeams, ProcessingWaitFn,
    ProcessingWaitOutcome, import_audio_with_seams, native_processing_wait,
};

use super::audio::probed;
use solstone_core_import_host::cli_argv::{
    CliOutcome, ImportFacet, audio_import_cli_run, audio_import_runtime, run_cli_with,
};
use solstone_core_segment::SUPERVISOR_MESSAGE;

#[test]
fn argv_parses_before_supervisor_preflight_and_preserves_exit_contract() {
    let unknown = run(&["--nonsense"], |_| None, || false);
    assert_eq!(unknown.exit_code, 2);
    assert!(
        unknown
            .stderr
            .contains("unrecognized arguments: --nonsense")
    );
    assert!(unknown.stderr.contains("usage: solstone journal importer"));

    let spawned = run(
        &["file"],
        |name| (name == "SOL_SUPERVISOR_SPAWNED").then(|| "1".to_owned()),
        || false,
    );
    assert_eq!(spawned.exit_code, 75);
    assert!(spawned.stderr.is_empty());

    let unavailable = run(&["file"], |_| None, || false);
    assert_eq!(unavailable.exit_code, 1);
    assert_eq!(unavailable.stderr, format!("{SUPERVISOR_MESSAGE}\n"));
}

#[test]
fn positional_timestamp_reaches_the_generic_dispatch() {
    let temporary = tempfile::tempdir().unwrap();
    let result = run_at(
        temporary.path(),
        &["file", "20260311_120000"],
        |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
        || false,
    );

    assert!(!result.stderr.contains("usage: solstone journal importer"));
    assert!(
        result.stderr.contains("source path does not exist"),
        "stderr={}",
        result.stderr
    );
}

#[test]
fn value_options_accept_attached_and_separated_values() {
    for arguments in [
        &["--timestamp=20260311_120000", "file"][..],
        &["--timestamp", "20260311_120000", "file"][..],
    ] {
        let temporary = tempfile::tempdir().unwrap();
        let result = run_at(
            temporary.path(),
            arguments,
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );

        assert!(!result.stderr.contains("usage: solstone journal importer"));
        assert!(!result.stderr.contains("media"));
        assert!(
            result.stderr.contains("source path does not exist"),
            "stderr={}",
            result.stderr
        );
    }
}

#[test]
fn an_unusable_journal_path_is_named() {
    let missing = tempfile::tempdir().unwrap().path().join("absent");
    for journal in [Path::new("."), missing.as_path()] {
        let result = run_at(
            journal,
            &["file"],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(result.exit_code, 1);
        assert!(
            result
                .stderr
                .contains(&format!("invalid journal root {}", journal.display())),
            "stderr={}",
            result.stderr
        );
    }
}

#[test]
fn auto_does_not_swallow_a_path_positional() {
    let temporary = tempfile::tempdir().unwrap();
    let result = run_at(
        temporary.path(),
        &["--auto", "/tmp/solstone-cycle2-does-not-exist.md"],
        |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
        || false,
    );
    assert_eq!(result.exit_code, 1);
    assert!(
        result
            .stderr
            .contains("import source is missing: /tmp/solstone-cycle2-does-not-exist.md"),
        "stderr={}",
        result.stderr
    );
    assert!(
        !result
            .stderr
            .contains("the following arguments are required: media")
    );
}

#[test]
fn unknown_attached_option_is_rejected() {
    let result = run(&["--nonsense=x", "file"], |_| None, || false);

    assert_eq!(result.exit_code, 2);
    assert!(result.stderr.contains("usage: solstone journal importer"));
}

fn journal_with_facets() -> tempfile::TempDir {
    let journal = tempfile::tempdir().unwrap();
    for (slug, declaration) in [
        ("desk-a", r#"{"title":"Desk A"}"#),
        ("old", r#"{"title":"Old","muted":true}"#),
    ] {
        let directory = journal.path().join("facets").join(slug);
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("facet.json"), declaration).unwrap();
    }
    journal
}

fn run_facet_import(journal: &Path, args: &[&str]) -> CliRun {
    run_at(
        journal,
        args,
        |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
        || false,
    )
}

#[test]
fn an_import_refuses_a_facet_that_is_not_enabled_and_writes_nothing() {
    let journal = journal_with_facets();
    let note = journal.path().join("note.md");
    fs::write(&note, "a short imported note").unwrap();
    for facet in ["typo", "old", ""] {
        for extra in [&[][..], &["--dry-run"][..]] {
            let mut args = vec![
                "--timestamp",
                "20260818_062652",
                "--facet",
                facet,
                note.to_str().unwrap(),
            ];
            args.extend_from_slice(extra);
            let result = run_facet_import(journal.path(), &args);
            assert_eq!(result.exit_code, 1, "{facet}: {}", result.stdout);
            assert!(result.stderr.contains("desk-a"), "{}", result.stderr);
            assert!(!journal.path().join("chronicle").exists(), "{facet}");
            assert!(!journal.path().join("imports").exists(), "{facet}");
        }
    }
}

#[test]
fn a_shown_count_that_isnt_a_number_is_refused() {
    let owned: Vec<String> = ["note.md", "--listed-moves-shown", "many"]
        .iter()
        .map(ToString::to_string)
        .collect();
    let error = solstone_core_import_host::cli_argv::admit_arguments(&owned).unwrap_err();
    assert!(error.contains("--listed-moves-shown"), "{error}");
}

/// What the import page's start queues for an Apple export, a re-import's
/// `--force` included: the go-ahead refusal comes first.
#[test]
fn an_apple_export_queued_from_the_page_is_refused_for_its_go_ahead() {
    let journal = journal_with_facets();
    let export = journal.path().join("apple_health_export");
    fs::create_dir_all(&export).unwrap();
    fs::write(
        export.join("export.xml"),
        "<?xml version=\"1.0\"?>\n<HealthData locale=\"en_US\"></HealthData>\n",
    )
    .unwrap();
    let path = export.to_str().unwrap();
    for args in [
        &[path, "20261012_120000"][..],
        &[path, "20261012_120000", "--force"][..],
    ] {
        let run = run_facet_import(journal.path(), args);
        assert_eq!(run.exit_code, 1, "{args:?}");
        assert!(
            run.stderr.contains("needs your go-ahead"),
            "{args:?}: {}",
            run.stderr
        );
        assert!(!run.stderr.contains("--force"), "{args:?}: {}", run.stderr);
    }
}

#[test]
fn an_apple_export_takes_a_facet_or_none() {
    let journal = journal_with_facets();
    let export = journal.path().join("apple_health_export");
    fs::create_dir_all(&export).unwrap();
    fs::write(
        export.join("export.xml"),
        "<?xml version=\"1.0\"?>\n<HealthData locale=\"en_US\"></HealthData>\n",
    )
    .unwrap();
    let path = export.to_str().unwrap();
    for args in [
        &["--facet", "desk-a", "--dry-run", path][..],
        &["--no-facet", "--dry-run", path][..],
    ] {
        let run = run_facet_import(journal.path(), args);
        assert_eq!(run.exit_code, 0, "{args:?}: {}", run.stderr);
    }
}

#[test]
fn an_oura_sync_takes_a_facet_and_other_syncs_dont() {
    for args in [
        &["--sync", "oura", "--save", "--facet", "body"][..],
        &["--sync", "oura", "--save", "--no-facet"][..],
    ] {
        let owned: Vec<String> = args.iter().map(ToString::to_string).collect();
        assert!(
            solstone_core_import_host::cli_argv::admit_arguments(&owned).is_ok(),
            "{args:?}"
        );
    }
    let owned: Vec<String> = ["--sync", "plaud", "--no-facet"]
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(solstone_core_import_host::cli_argv::admit_arguments(&owned).is_err());
}

#[test]
fn a_facet_never_goes_quietly_unused() {
    let journal = journal_with_facets();
    let calendar = journal.path().join("calendar.ics");
    fs::write(&calendar, "BEGIN:VCALENDAR\nEND:VCALENDAR\n").unwrap();
    let registry = run_facet_import(
        journal.path(),
        &[
            "--facet",
            "desk-a",
            "--source",
            "ics",
            calendar.to_str().unwrap(),
        ],
    );
    assert_eq!(registry.exit_code, 1, "{}", registry.stdout);
    assert!(!journal.path().join("imports").exists());
    for args in [
        &["--facet", "desk-a", "--sync", "plaud"][..],
        &["--facet", "desk-a", "--audio-archive", "archive.zip"][..],
    ] {
        assert_eq!(
            run_facet_import(journal.path(), args).exit_code,
            2,
            "{args:?}"
        );
    }
}

#[test]
fn a_strava_download_takes_a_facet_or_none_and_a_muted_one_is_refused() {
    let journal = journal_with_facets();
    let download = journal.path().join("strava.zip");
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mobile_owner_import/strava.zip"),
        &download,
    )
    .unwrap();
    let download = download.to_str().unwrap();
    let dispatch = |extra: &[&str]| {
        let mut args = vec!["--source", "strava"];
        args.extend_from_slice(extra);
        args.push(download);
        run_cli_with(
            &args
                .iter()
                .map(|value| (*value).to_owned())
                .collect::<Vec<_>>(),
            journal.path(),
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        )
    };
    for (extra, expected) in [
        (
            &["--facet", "desk-a"][..],
            ImportFacet::Facet("desk-a".to_owned()),
        ),
        (&["--no-facet"][..], ImportFacet::None),
        (&[][..], ImportFacet::Unattended),
    ] {
        match dispatch(extra) {
            CliOutcome::Registry(registry) => assert_eq!(registry.facet, expected, "{extra:?}"),
            CliOutcome::Rendered(run) | CliOutcome::Imported { run, .. } => {
                panic!("{extra:?}: {}", run.stderr)
            }
        }
    }
    match dispatch(&["--facet", "desk-a", "--listed-moves-shown", "2"]) {
        CliOutcome::Registry(registry) => assert_eq!(registry.listed_moves_shown, Some(2)),
        _ => panic!("the shown count is a run's own argument"),
    }
    match dispatch(&["--facet", "desk-a"]) {
        CliOutcome::Registry(registry) => assert_eq!(registry.listed_moves_shown, None),
        _ => panic!("no count shown is no cap"),
    }
    for (extra, code) in [
        (&["--facet", "old"][..], 1),
        (&["--facet", "desk-a", "--no-facet"][..], 2),
    ] {
        match dispatch(extra) {
            CliOutcome::Rendered(run) => assert_eq!(run.exit_code, code, "{extra:?}"),
            _ => panic!("{extra:?} must be refused"),
        }
        assert!(!journal.path().join("chronicle").exists());
        assert!(!journal.path().join("imports").exists());
    }
    let calendar = journal.path().join("calendar.ics");
    fs::write(&calendar, "BEGIN:VCALENDAR\nEND:VCALENDAR\n").unwrap();
    let refused = run_facet_import(
        journal.path(),
        &["--no-facet", "--source", "ics", calendar.to_str().unwrap()],
    );
    assert_eq!(refused.exit_code, 1, "{}", refused.stdout);
}

#[test]
fn a_note_import_keeps_an_enabled_facet_in_its_provenance() {
    let journal = journal_with_facets();
    let note = journal.path().join("note.md");
    fs::write(&note, "a short imported note").unwrap();
    let result = run_facet_import(
        journal.path(),
        &[
            "--timestamp",
            "20260818_062652",
            "--facet",
            "desk-a",
            note.to_str().unwrap(),
        ],
    );
    assert_eq!(result.exit_code, 0, "stderr={}", result.stderr);
    let metadata = fs::read_to_string(
        journal
            .path()
            .join("chronicle/20260818/import.text/062652_300/import_kind.json"),
    )
    .unwrap();
    let record: Value = serde_json::from_str(&metadata).unwrap();
    assert_eq!(record["facet"], "desk-a");
    assert_eq!(record["kind"], "notes");
}

#[test]
fn generic_text_timestamp_writes_a_segment_from_the_stamp() {
    let journal = tempfile::tempdir().unwrap();
    let note = journal.path().join("note.md");
    fs::write(&note, "a short imported note").unwrap();
    let result = run_at(
        journal.path(),
        &[
            "--timestamp",
            "20260818_062652",
            note.to_str().expect("utf-8 note path"),
        ],
        |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
        || false,
    );
    assert_eq!(result.exit_code, 0, "stderr={}", result.stderr);
    assert!(
        result
            .stdout
            .contains("Generic text import complete: segments=1"),
        "stdout={}",
        result.stdout
    );
    assert!(!result.stdout.contains("no turn times found in this file"));
    assert_eq!(
        fs::read_to_string(
            journal
                .path()
                .join("chronicle/20260818/import.text/062652_300/note_transcript.md")
        )
        .unwrap(),
        "a short imported note"
    );
    let marker: serde_json::Value = serde_json::from_slice(
        &fs::read(
            journal
                .path()
                .join("chronicle/20260818/health/stream.updated"),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(marker["generation"], 2);
    assert!(
        !journal
            .path()
            .join("chronicle/20260819/health/stream.updated")
            .exists()
    );
}

#[test]
fn generic_text_v1_transcript_takes_its_times_from_the_file_with_no_model() {
    let journal = tempfile::tempdir().unwrap();
    let note = journal.path().join("meeting.md");
    fs::write(
        &note,
        "# Planning sync\n\n## 00:00:00\n**Ana Lima:** Let's begin.\n\n## 00:07:30\n**Ben Okafor:** The file keeps  my words.\n",
    )
    .unwrap();
    let result = run_at(
        journal.path(),
        &[
            "--timestamp",
            "20260818_100000",
            note.to_str().expect("utf-8 note path"),
        ],
        |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
        || false,
    );
    assert_eq!(result.exit_code, 0, "stderr={}", result.stderr);
    assert!(
        result
            .stdout
            .contains("Generic text import complete: segments=2"),
        "stdout={}",
        result.stdout
    );
    assert!(
        !result.stdout.contains("no turn times found"),
        "a recognized layout is not called untimed; stdout={}",
        result.stdout
    );
    let rows = |segment: &str| -> Vec<serde_json::Value> {
        fs::read_to_string(journal.path().join(format!(
            "chronicle/20260818/import.text/{segment}/conversation_transcript.jsonl"
        )))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
    };
    let first = rows("100000_300");
    let source_ms = solstone_core_time::from_local(
        &solstone_core_journal_config::owner_zone(journal.path()),
        DateTime::strptime("%Y%m%d_%H%M%S", "20260818_100000").unwrap(),
    )
    .earliest()
    .unwrap()
    .timestamp()
    .as_millisecond();
    assert_eq!(
        first[1..],
        [
            serde_json::json!({"start": "00:00:00", "source_ms":source_ms, "text": "# Planning sync", "source": "import"}),
            serde_json::json!({"start": "00:00:00", "source_ms":source_ms, "speaker": "Ana Lima", "text": "Let's begin.", "source": "import"}),
        ]
    );
    let second = rows("100500_300");
    assert_eq!(
        second[1..],
        [
            serde_json::json!({"start": "00:02:30", "source_ms":source_ms + 450_000, "speaker": "Ben Okafor", "text": "The file keeps  my words.", "source": "import"})
        ]
    );
}

#[test]
fn generic_text_marker_failure_is_nonzero_and_retains_created_content() {
    let journal = tempfile::tempdir().unwrap();
    let note = journal.path().join("note.md");
    fs::write(&note, "a short imported note").unwrap();
    let marker = journal
        .path()
        .join("chronicle/20260818/health/stream.updated");
    fs::create_dir_all(&marker).unwrap();

    let result = run_at(
        journal.path(),
        &[
            "--timestamp",
            "20260818_062652",
            note.to_str().expect("utf-8 note path"),
        ],
        |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
        || false,
    );

    assert_ne!(result.exit_code, 0);
    assert!(result.stdout.is_empty());
    assert!(result.stderr.contains("could not advance stream marker"));
    assert!(result.stderr.contains(&marker.display().to_string()));
    assert!(
        journal
            .path()
            .join("chronicle/20260818/import.text/062652_300/note_transcript.md")
            .is_file()
    );
}

#[test]
fn missing_timestamp_guidance_is_not_success() {
    let journal = tempfile::tempdir().unwrap();
    let note = journal.path().join("note.md");
    fs::write(&note, "a short imported note").unwrap();
    let result = run_at(
        journal.path(),
        &[note.to_str().expect("utf-8 note path")],
        |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
        || false,
    );
    assert_eq!(result.exit_code, 1, "stdout={}", result.stdout);
    assert!(
        result.stderr.contains("Could not detect timestamp")
            && result.stderr.contains("--timestamp"),
        "stderr={}",
        result.stderr
    );
    assert!(result.stdout.is_empty());
    assert!(!journal.path().join("chronicle").exists());
}

#[test]
fn generic_text_json_reports_completed_counts_untimed_and_repeat() {
    let journal = journal_with_facets();
    let note = journal.path().join("pears.txt");
    fs::write(&note, "Synthetic pears in the garden.\n").unwrap();

    let first = run_facet_import(
        journal.path(),
        &[
            note.to_str().unwrap(),
            "--timestamp",
            "20261211_131314",
            "--facet",
            "desk-a",
            "--json",
        ],
    );
    assert_eq!(first.exit_code, 0, "stderr={}", first.stderr);
    assert!(first.stderr.is_empty(), "stderr={}", first.stderr);
    assert_eq!(first.stdout.lines().count(), 1, "stdout={}", first.stdout);
    let first_json: Value = serde_json::from_str(&first.stdout).expect("completion JSON");
    assert_eq!(
        first_json,
        serde_json::json!({
            "status": "completed",
            "source": "text",
            "segments": 1,
            "untimed": false,
            "warnings": []
        })
    );
    assert!(
        journal
            .path()
            .join("chronicle/20261211/import.text/131314_300/note_transcript.md")
            .is_file()
    );

    // Generic text imports do not write manifest.json, so repeating with the same
    // explicit timestamp succeeds cleanly and returns completed JSON again.
    let repeat = run_facet_import(
        journal.path(),
        &[
            note.to_str().unwrap(),
            "--timestamp",
            "20261211_131314",
            "--facet",
            "desk-a",
            "--json",
        ],
    );
    assert_eq!(repeat.exit_code, 0, "stderr={}", repeat.stderr);
    assert!(repeat.stderr.is_empty(), "stderr={}", repeat.stderr);
    let repeat_json: Value = serde_json::from_str(&repeat.stdout).expect("repeat JSON");
    assert_eq!(repeat_json, first_json);

    let timed = journal.path().join("meeting.md");
    fs::write(
        &timed,
        "# Planning sync\n\n## 00:00:00\n**Ana Lima:** Let's begin.\n\n## 00:07:30\n**Ben Okafor:** Wrap up.\n",
    )
    .unwrap();
    let timed_run = run_facet_import(
        journal.path(),
        &[
            timed.to_str().unwrap(),
            "--timestamp",
            "20261211_100000",
            "--json",
        ],
    );
    assert_eq!(timed_run.exit_code, 0, "stderr={}", timed_run.stderr);
    assert!(timed_run.stderr.is_empty(), "stderr={}", timed_run.stderr);
    assert_eq!(
        serde_json::from_str::<Value>(&timed_run.stdout).expect("timed JSON"),
        serde_json::json!({
            "status": "completed",
            "source": "text",
            "segments": 2,
            "untimed": false,
            "warnings": []
        })
    );

    let untimed = journal.path().join("exchange.log");
    fs::write(&untimed, "Me: Soon?\nThem: Yes.\nMe: Fine.\n").unwrap();
    let untimed_run = run_facet_import(
        journal.path(),
        &[
            untimed.to_str().unwrap(),
            "--timestamp",
            "20261211_110000",
            "--json",
        ],
    );
    assert_eq!(untimed_run.exit_code, 0, "stderr={}", untimed_run.stderr);
    assert!(
        untimed_run.stderr.is_empty(),
        "stderr={}",
        untimed_run.stderr
    );
    assert_eq!(
        serde_json::from_str::<Value>(&untimed_run.stdout).expect("untimed JSON"),
        serde_json::json!({
            "status": "completed",
            "source": "text",
            "segments": 1,
            "untimed": true,
            "warnings": ["untimed_transcript"]
        })
    );

    let blank = journal.path().join("blank.txt");
    fs::write(&blank, "   \n").unwrap();
    let blank_run = run_facet_import(
        journal.path(),
        &[
            blank.to_str().unwrap(),
            "--timestamp",
            "20261211_120000",
            "--json",
        ],
    );
    assert_eq!(blank_run.exit_code, 0, "stderr={}", blank_run.stderr);
    assert!(blank_run.stderr.is_empty(), "stderr={}", blank_run.stderr);
    assert_eq!(
        serde_json::from_str::<Value>(&blank_run.stdout).expect("blank JSON"),
        serde_json::json!({
            "status": "completed",
            "source": "text",
            "segments": 0,
            "untimed": false,
            "warnings": []
        })
    );
}

#[test]
fn resolution_skip_json_covers_deterministic_manifest_and_dry_run_skips() {
    let journal = tempfile::tempdir().unwrap();
    let fresh = journal.path().join("pears.txt");
    fs::write(&fresh, "Synthetic pears in the garden.\n").unwrap();

    let det_skip = run_facet_import(
        journal.path(),
        &[fresh.to_str().unwrap(), "--deterministic-only", "--json"],
    );
    assert_eq!(det_skip.exit_code, 0, "stderr={}", det_skip.stderr);
    assert!(det_skip.stderr.is_empty(), "stderr={}", det_skip.stderr);
    assert_eq!(
        serde_json::from_str::<Value>(&det_skip.stdout).expect("deterministic skip JSON"),
        serde_json::json!({
            "status": "skipped",
            "reason": "no_deterministic_match"
        })
    );
    assert!(!journal.path().join("chronicle").exists());

    // Dry-run skips keep solstone.import.size.v1 JSON unchanged.
    let dry_skip = run_facet_import(
        journal.path(),
        &[
            fresh.to_str().unwrap(),
            "--deterministic-only",
            "--dry-run",
            "--json",
        ],
    );
    assert_eq!(dry_skip.exit_code, 0, "stderr={}", dry_skip.stderr);
    assert!(dry_skip.stderr.is_empty(), "stderr={}", dry_skip.stderr);
    let dry_json: Value = serde_json::from_str(&dry_skip.stdout).expect("dry-run skip JSON");
    assert_eq!(dry_json["schema"], "solstone.import.size.v1");
    assert_eq!(dry_json["skipped"], 1);
    assert_eq!(dry_json["recordings"], 0);

    // Manifest-backed already-imported skip for generic text.
    let text_hash = solstone_core_import::hash_source(&fresh)
        .unwrap()
        .into_inner();
    let text_manifest_dir = journal.path().join("imports/existing-text");
    fs::create_dir_all(&text_manifest_dir).unwrap();
    fs::write(
        text_manifest_dir.join("manifest.json"),
        format!(r#"{{"source_hash":"{text_hash}","entry_count":1}}"#),
    )
    .unwrap();
    let text_already = run_facet_import(
        journal.path(),
        &[
            fresh.to_str().unwrap(),
            "--timestamp",
            "20261211_131314",
            "--json",
        ],
    );
    assert_eq!(text_already.exit_code, 0, "stderr={}", text_already.stderr);
    assert!(
        text_already.stderr.is_empty(),
        "stderr={}",
        text_already.stderr
    );
    assert_eq!(
        serde_json::from_str::<Value>(&text_already.stdout).expect("text already skip JSON"),
        serde_json::json!({
            "status": "skipped",
            "reason": "already_imported"
        })
    );

    // Manifest-backed already-imported skip for generic audio through the same shared path.
    let audio = journal.path().join("clip.m4a");
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../tests/fixtures/audio/aac_single_track.m4a"),
        &audio,
    )
    .unwrap();
    let audio_hash = solstone_core_import::hash_source(&audio)
        .unwrap()
        .into_inner();
    let audio_manifest_dir = journal.path().join("imports/existing-audio");
    fs::create_dir_all(&audio_manifest_dir).unwrap();
    fs::write(
        audio_manifest_dir.join("manifest.json"),
        format!(r#"{{"source_hash":"{audio_hash}","entry_count":1}}"#),
    )
    .unwrap();
    let audio_already = run_facet_import(
        journal.path(),
        &[
            audio.to_str().unwrap(),
            "--timestamp",
            "20261211_141414",
            "--json",
        ],
    );
    assert_eq!(
        audio_already.exit_code, 0,
        "stderr={}",
        audio_already.stderr
    );
    assert!(
        audio_already.stderr.is_empty(),
        "stderr={}",
        audio_already.stderr
    );
    assert_eq!(
        serde_json::from_str::<Value>(&audio_already.stdout).expect("audio already skip JSON"),
        serde_json::json!({
            "status": "skipped",
            "reason": "already_imported"
        })
    );
}

#[test]
fn backends_json_list_importers_and_hidden_path_option_preserve_contracts() {
    let journal = tempfile::tempdir().unwrap();
    let expected_backends: Vec<&str> = solstone_core_import::cli_render::sync_backends().collect();

    let backends_run = run_facet_import(journal.path(), &["--backends", "--json"]);
    assert_eq!(backends_run.exit_code, 0, "stderr={}", backends_run.stderr);
    assert!(
        backends_run.stderr.is_empty(),
        "stderr={}",
        backends_run.stderr
    );
    assert_eq!(
        serde_json::from_str::<Value>(&backends_run.stdout).expect("backends JSON"),
        serde_json::json!(expected_backends)
    );

    // Hidden --path compatibility option continues parsing as a no-op.
    let compat_run = run_facet_import(
        journal.path(),
        &["--path", "/tmp/ignored", "--backends", "--json"],
    );
    assert_eq!(compat_run.exit_code, 0, "stderr={}", compat_run.stderr);
    assert!(compat_run.stderr.is_empty(), "stderr={}", compat_run.stderr);
    assert_eq!(compat_run.stdout, backends_run.stdout);

    let list_run = run_facet_import(journal.path(), &["--list-importers", "--json"]);
    assert_eq!(list_run.exit_code, 0, "stderr={}", list_run.stderr);
    assert!(list_run.stderr.is_empty(), "stderr={}", list_run.stderr);
    let list_json: Value = serde_json::from_str(&list_run.stdout).expect("list importers JSON");
    assert!(list_json.is_array());
    assert!(
        list_json
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["name"] == "journal_archive")
    );
}

#[test]
fn json_error_paths_keep_stdout_empty_and_preserve_exit_codes() {
    let journal = tempfile::tempdir().unwrap();
    let undated = journal.path().join("undated.txt");
    fs::write(&undated, "No date here.\n").unwrap();

    let missing_ts = run_facet_import(journal.path(), &[undated.to_str().unwrap(), "--json"]);
    assert_eq!(missing_ts.exit_code, 1);
    assert!(missing_ts.stdout.is_empty(), "stdout={}", missing_ts.stdout);
    assert!(
        missing_ts.stderr.contains("Could not detect timestamp"),
        "stderr={}",
        missing_ts.stderr
    );

    let dated = journal.path().join("20261211_131314.txt");
    fs::write(&dated, "Has filename date.\n").unwrap();
    let confirm_ts = run_facet_import(journal.path(), &[dated.to_str().unwrap(), "--json"]);
    assert_eq!(confirm_ts.exit_code, 1);
    assert!(confirm_ts.stdout.is_empty(), "stdout={}", confirm_ts.stdout);
    assert!(
        confirm_ts.stderr.contains("20261211_131314"),
        "stderr={}",
        confirm_ts.stderr
    );

    // Unconfirmed text publication: allow segment creation to complete, then stop before publish.
    let note = journal.path().join("unconfirmed.txt");
    fs::write(&note, "Will not finish publishing.\n").unwrap();
    let created_transcript = journal
        .path()
        .join("chronicle/20261211/import.text/151515_300/note_transcript.md");
    let stop = solstone_core_import::WorkStop::linked_with_checkpoint(
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        None,
        move || created_transcript.is_file(),
    );
    let _guard = solstone_core_import::WorkStopGuard::install(&stop);
    let unconfirmed = run_facet_import(
        journal.path(),
        &[
            note.to_str().unwrap(),
            "--timestamp",
            "20261211_151515",
            "--json",
        ],
    );
    assert_eq!(unconfirmed.exit_code, 1);
    assert!(
        unconfirmed.stdout.is_empty(),
        "stdout={}",
        unconfirmed.stdout
    );
    assert_eq!(
        solstone_core_import::project_import_result(journal.path(), "20261211_151515").status,
        solstone_core_import::ProjectionStatus::Unconfirmed
    );
    assert_eq!(
        unconfirmed.stderr,
        format!(
            "{}\n",
            solstone_core_cli_copy::text("journal.cli.importer.text.unconfirmed")
        )
    );
}

#[test]
fn auto_flag_three_way_behavior_with_json() {
    let journal = tempfile::tempdir().unwrap();
    let dated = journal.path().join("20261211_131314.txt");
    fs::write(&dated, "Timestamp from filename.\n").unwrap();

    for args in [
        &[dated.to_str().unwrap(), "--auto", "--json"][..],
        &[dated.to_str().unwrap(), "--auto", "guidance", "--json"][..],
    ] {
        let run = run_facet_import(journal.path(), args);
        assert_eq!(run.exit_code, 0, "{args:?}: stderr={}", run.stderr);
        assert!(run.stderr.is_empty(), "{args:?}: stderr={}", run.stderr);
        assert_eq!(
            serde_json::from_str::<Value>(&run.stdout).expect("auto JSON"),
            serde_json::json!({
                "status": "completed",
                "source": "text",
                "segments": 1,
                "untimed": false,
                "warnings": []
            }),
            "{args:?}"
        );
    }

    let empty_auto = run_facet_import(
        journal.path(),
        &[dated.to_str().unwrap(), "--auto", "", "--json"],
    );
    assert_eq!(empty_auto.exit_code, 1);
    assert!(empty_auto.stdout.is_empty(), "stdout={}", empty_auto.stdout);
    assert!(
        empty_auto.stderr.contains("20261211_131314"),
        "stderr={}",
        empty_auto.stderr
    );

    let undated = journal.path().join("no_date.txt");
    fs::write(&undated, "No date anywhere.\n").unwrap();
    let ignored_guidance = run_facet_import(
        journal.path(),
        &[undated.to_str().unwrap(), "--auto", "guidance", "--json"],
    );
    assert_eq!(ignored_guidance.exit_code, 1);
    assert!(
        ignored_guidance.stdout.is_empty(),
        "stdout={}",
        ignored_guidance.stdout
    );
    assert!(
        ignored_guidance
            .stderr
            .contains("Could not detect timestamp"),
        "stderr={}",
        ignored_guidance.stderr
    );
}

fn run<E, C>(args: &[&str], lookup_env: E, connectivity: C) -> CliRun
where
    E: Fn(&str) -> Option<String>,
    C: FnOnce() -> bool,
{
    run_at(Path::new("."), args, lookup_env, connectivity)
}

fn run_at<E, C>(journal: &Path, args: &[&str], lookup_env: E, connectivity: C) -> CliRun
where
    E: Fn(&str) -> Option<String>,
    C: FnOnce() -> bool,
{
    match run_cli_with(
        &args
            .iter()
            .map(|value| (*value).to_owned())
            .collect::<Vec<_>>(),
        journal,
        lookup_env,
        connectivity,
    ) {
        CliOutcome::Rendered(run) | CliOutcome::Imported { run, .. } => run,
        CliOutcome::Registry(_) => panic!("test invocation must not reach a registry body"),
    }
}

#[test]
fn production_audio_import_runtime_waits_on_a_bound_callosum_socket() {
    let temporary = tempfile::tempdir().unwrap();
    let journal = temporary.path().join("journal");
    fs::create_dir_all(journal.join("health")).unwrap();
    let request = AudioImportRequest {
        source_instant: None,
        source_media: temporary.path().join("source.m4a"),
        journal_root: journal.clone(),
        day: "20260811".to_owned(),
        base_timestamp: DateTime::strptime("%Y-%m-%dT%H:%M:%S", "2026-08-11T12:00:00").unwrap(),
        import_id: "runtime-io".to_owned(),
        stream: "import.audio".to_owned(),
        facet: None,
        setting: None,
        wait_for_processing: true,
        stall_timeout: Duration::from_millis(50),
        stall_audio_factor: 0.0,
        poll_interval: Duration::from_millis(5),
    };
    let runtime = audio_import_runtime().expect("audio import runtime");
    let outcome = runtime
        .block_on(async {
            let server = CallosumSocketServer::bind(journal.join("health/callosum.sock"))
                .await
                .expect("bind Callosum socket");
            let result = import_audio_with_seams(
                request,
                AudioImportSeams {
                    probe: |_: &Path| Ok(probed(1.0)),
                    slice: |_: &Path, output: &Path, _: f64, _: f64| {
                        fs::write(output, b"audio").map_err(|error| {
                            solstone_core_import_host::audio::AudioSliceError::InputUnreadable {
                                detail: error.to_string(),
                            }
                        })
                    },
                    emit_observing: |_: &ObservingSegment| {},
                    wait: native_processing_wait,
                },
            )
            .await;
            server.stop().await;
            result
        })
        .expect("native processing wait");
    assert!(outcome.created().processing.requested);
}

fn panic_wait(
    _: AudioImportRequest,
    _: PathBuf,
    _: AudioImportRecord,
) -> Pin<Box<dyn Future<Output = Result<ProcessingWaitOutcome, ImportError>> + Send>> {
    Box::pin(async { panic!("injected wait panic") })
}

fn error_wait(
    _: AudioImportRequest,
    _: PathBuf,
    _: AudioImportRecord,
) -> Pin<Box<dyn Future<Output = Result<ProcessingWaitOutcome, ImportError>> + Send>> {
    Box::pin(async {
        Err(ImportError::AudioProcessingWait {
            detail: "injected wait error".to_owned(),
        })
    })
}

fn failed_wait(
    _: AudioImportRequest,
    _: PathBuf,
    _: AudioImportRecord,
) -> Pin<Box<dyn Future<Output = Result<ProcessingWaitOutcome, ImportError>> + Send>> {
    Box::pin(async {
        Ok(ProcessingWaitOutcome {
            requested: true,
            failed_segments: vec!["120000_1".to_owned()],
            stalled_segments: Vec::new(),
        })
    })
}

fn stalled_wait(
    _: AudioImportRequest,
    _: PathBuf,
    _: AudioImportRecord,
) -> Pin<Box<dyn Future<Output = Result<ProcessingWaitOutcome, ImportError>> + Send>> {
    Box::pin(async {
        Ok(ProcessingWaitOutcome {
            requested: true,
            failed_segments: Vec::new(),
            stalled_segments: vec!["120000_1".to_owned()],
        })
    })
}

fn run_wait_cli(wait: ProcessingWaitFn) -> CliRun {
    let temporary = tempfile::tempdir().unwrap();
    let journal = temporary.path().join("journal");
    fs::create_dir_all(journal.join("health")).unwrap();
    let request = AudioImportRequest {
        source_instant: None,
        source_media: temporary.path().join("source.m4a"),
        journal_root: journal,
        day: "20260811".to_owned(),
        base_timestamp: DateTime::strptime("%Y-%m-%dT%H:%M:%S", "2026-08-11T12:00:00").unwrap(),
        import_id: "wait-cli".to_owned(),
        stream: "import.audio".to_owned(),
        facet: None,
        setting: None,
        wait_for_processing: true,
        stall_timeout: Duration::from_millis(50),
        stall_audio_factor: 0.0,
        poll_interval: Duration::from_millis(5),
    };
    let runtime = audio_import_runtime().expect("audio import runtime");
    audio_import_cli_run(runtime.block_on(import_audio_with_seams(
        request,
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(1.0)),
            slice: |_: &Path, output: &Path, _: f64, _: f64| {
                fs::write(output, b"audio").map_err(|error| {
                    solstone_core_import_host::audio::AudioSliceError::InputUnreadable {
                        detail: error.to_string(),
                    }
                })
            },
            emit_observing: |_: &ObservingSegment| {},
            wait,
        },
    )))
}

fn assert_wait_command_failure(run: &CliRun, cause: &str) {
    assert_ne!(
        run.exit_code, 0,
        "stdout={} stderr={}",
        run.stdout, run.stderr
    );
    assert!(
        !run.stdout.to_ascii_lowercase().contains("complete"),
        "stdout={}",
        run.stdout
    );
    assert!(run.stderr.contains(cause), "stderr={}", run.stderr);
}

#[test]
fn wait_panic_is_a_command_failure() {
    assert_wait_command_failure(&run_wait_cli(panic_wait), "injected wait panic");
}

#[test]
fn wait_error_is_a_command_failure() {
    assert_wait_command_failure(&run_wait_cli(error_wait), "injected wait error");
}

#[test]
fn wait_failed_segments_is_a_command_failure() {
    assert_wait_command_failure(&run_wait_cli(failed_wait), "120000_1");
}

#[test]
fn wait_stalled_segments_is_a_command_failure() {
    assert_wait_command_failure(&run_wait_cli(stalled_wait), "120000_1");
}

fn write_utc_zone(journal: &Path) {
    fs::create_dir_all(journal.join("config")).unwrap();
    fs::write(
        journal.join("config/journal.json"),
        br#"{"identity":{"timezone":"UTC"}}"#,
    )
    .unwrap();
}

#[test]
fn a_timestamp_with_its_offset_imports_the_second_occurrence_of_a_repeated_hour() {
    for (timestamp, instant) in [
        ("2025-11-02T01:30:00-07:00", "2025-11-02T08:30:00Z"),
        ("2025-11-02T01:30:00-06:00", "2025-11-02T07:30:00Z"),
        // The journal's own form is unchanged: a repeated hour takes the first occurrence.
        ("20251102_013000", "2025-11-02T07:30:00Z"),
    ] {
        let journal = tempfile::tempdir().unwrap();
        fs::create_dir_all(journal.path().join("config")).unwrap();
        fs::write(
            journal.path().join("config/journal.json"),
            br#"{"identity":{"timezone":"America/Denver"}}"#,
        )
        .unwrap();
        let note = journal.path().join("note.md");
        fs::write(&note, "a short imported note").unwrap();
        let (run, import_id) = admitted(
            journal.path(),
            &["--timestamp", timestamp, note.to_str().unwrap()],
        );
        assert_eq!(run.exit_code, 0, "{timestamp}: {}", run.stderr);
        assert_eq!(import_id, "20251102_013000", "{timestamp}");
        let metadata = fs::read_to_string(
            journal
                .path()
                .join("chronicle/20251102/import.text/013000_300/import_kind.json"),
        )
        .unwrap();
        let entry: Value = serde_json::from_str(&metadata).unwrap();
        assert_eq!(
            entry["source_ms"],
            solstone_core_time::parse_rfc3339(instant)
                .unwrap()
                .timestamp()
                .as_millisecond(),
            "{timestamp}"
        );
    }
}

#[test]
fn a_timestamp_in_neither_form_names_both() {
    let journal = tempfile::tempdir().unwrap();
    let note = journal.path().join("note.md");
    fs::write(&note, "a short imported note").unwrap();
    let result = run_at(
        journal.path(),
        &["--timestamp", "2025-11-02T01:30:00", note.to_str().unwrap()],
        |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
        || false,
    );
    assert_eq!(result.exit_code, 1);
    assert!(
        result.stderr.contains("YYYYMMDD_HHMMSS") && result.stderr.contains("-07:00"),
        "stderr={}",
        result.stderr
    );
    assert!(!journal.path().join("imports").exists());
}

fn admitted(journal: &Path, args: &[&str]) -> (CliRun, String) {
    match run_cli_with(
        &args
            .iter()
            .map(|value| (*value).to_owned())
            .collect::<Vec<_>>(),
        journal,
        |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
        || false,
    ) {
        CliOutcome::Imported { run, import_id } => (run, import_id),
        other => panic!("expected an admitted import, got {other:?}"),
    }
}

fn source_timestamp(journal: &Path, import_id: &str) -> String {
    let metadata: Value = serde_json::from_slice(
        &fs::read(journal.join("imports").join(import_id).join("import.json")).unwrap(),
    )
    .unwrap();
    metadata["source_timestamp"].as_str().unwrap().to_owned()
}

fn text_placements(journal: &Path) -> Vec<(String, String)> {
    let day = journal.join("chronicle/20260616/import.text");
    let mut found = Vec::new();
    if !day.exists() {
        return found;
    }
    for entry in fs::read_dir(&day).unwrap().flatten() {
        let metadata = entry.path().join("import_kind.json");
        if !metadata.is_file() {
            continue;
        }
        let record: Value = serde_json::from_str(&fs::read_to_string(metadata).unwrap()).unwrap();
        let key = entry.file_name().to_string_lossy().into_owned();
        let id = record["import_id"].as_str().unwrap().to_owned();
        found.push((key, id));
    }
    found.sort();
    found
}

#[test]
fn two_texts_at_the_owner_day_boundary_keep_the_source_clock() {
    let journal = tempfile::tempdir().unwrap();
    write_utc_zone(journal.path());
    let first = journal.path().join("first.md");
    let second = journal.path().join("second.md");
    fs::write(&first, "first note").unwrap();
    fs::write(&second, "second note").unwrap();
    let stamp = "20260616_235959";

    let preview = run_cli_with(
        &[
            "--dry-run".to_owned(),
            "--timestamp".to_owned(),
            stamp.to_owned(),
            first.display().to_string(),
        ],
        journal.path(),
        |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
        || false,
    );
    assert!(matches!(preview, CliOutcome::Rendered(_)));
    assert!(!journal.path().join("imports").exists());

    let (first_run, first_id) = admitted(
        journal.path(),
        &["--timestamp", stamp, first.to_str().unwrap()],
    );
    assert_eq!(first_run.exit_code, 0, "{}", first_run.stderr);
    let (second_run, second_id) = admitted(
        journal.path(),
        &["--timestamp", stamp, second.to_str().unwrap()],
    );
    assert_eq!(second_run.exit_code, 0, "{}", second_run.stderr);
    assert_eq!(first_id, stamp);
    assert_eq!(second_id, "20260617_000000");
    assert_eq!(source_timestamp(journal.path(), &first_id), stamp);
    assert_eq!(source_timestamp(journal.path(), &second_id), stamp);
    let placements = text_placements(journal.path());
    assert_eq!(placements.len(), 2, "{placements:?}");
    assert!(
        placements
            .iter()
            .any(|(key, id)| key.starts_with("235959") && id == stamp),
        "{placements:?}"
    );
    assert!(
        placements
            .iter()
            .any(|(key, id)| id == "20260617_000000" && !key.starts_with("000000")),
        "{placements:?}"
    );
    assert!(
        placements.iter().all(|(key, _)| !key.starts_with("000000")),
        "{placements:?}"
    );
    assert!(!journal.path().join("chronicle/20260617").exists());
}

#[test]
fn retry_of_a_shifted_text_import_keeps_the_selected_id_and_source_time() {
    let journal = tempfile::tempdir().unwrap();
    write_utc_zone(journal.path());
    let note = journal.path().join("note.md");
    fs::write(&note, "shifted note").unwrap();
    let occupant = journal.path().join("imports/20260616_235959");
    fs::create_dir_all(occupant.parent().unwrap()).unwrap();
    fs::write(&occupant, b"keep").unwrap();
    let marker = journal
        .path()
        .join("chronicle/20260616/health/stream.updated");
    fs::create_dir_all(&marker).unwrap();

    let (failed, failed_id) = admitted(
        journal.path(),
        &["--timestamp", "20260616_235959", note.to_str().unwrap()],
    );
    assert_ne!(failed.exit_code, 0);
    assert_eq!(failed_id, "20260617_000000");
    assert_eq!(
        source_timestamp(journal.path(), &failed_id),
        "20260616_235959"
    );
    assert_eq!(fs::read(&occupant).unwrap(), b"keep");
    fs::remove_dir(&marker).unwrap();

    let (retried, retried_id) = admitted(
        journal.path(),
        &["--timestamp", "20260616_235959", note.to_str().unwrap()],
    );
    assert_eq!(retried.exit_code, 0, "{}", retried.stderr);
    assert_eq!(retried_id, failed_id);
    assert_eq!(
        source_timestamp(journal.path(), &retried_id),
        "20260616_235959"
    );
    assert_eq!(fs::read(&occupant).unwrap(), b"keep");
    assert!(!journal.path().join("imports/20260617_000001").exists());
    assert!(!journal.path().join("chronicle/20260617").exists());
    assert_eq!(text_placements(journal.path()).len(), 1);
    let projection = solstone_core_import::project_import_result(journal.path(), &retried_id);
    assert_eq!(
        projection.status,
        solstone_core_import::ProjectionStatus::Success,
        "{projection:?}"
    );
}

#[test]
fn the_same_text_again_stays_one_copy_that_its_import_undoes() {
    let journal = tempfile::tempdir().unwrap();
    write_utc_zone(journal.path());
    let note = journal.path().join("note.md");
    fs::write(&note, "one note").unwrap();
    let mut ids = Vec::new();
    for extra in [&[][..], &[], &["--force"]] {
        let mut args = vec!["--timestamp", "20260616_120000", note.to_str().unwrap()];
        args.extend(extra);
        let (run, id) = admitted(journal.path(), &args);
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        ids.push(id);
        assert_eq!(text_placements(journal.path()).len(), 1, "{args:?}");
    }
    assert!(ids.iter().all(|id| *id == ids[0]), "{ids:?}");

    // Another note at the same time takes a place of its own.
    let other = journal.path().join("other.md");
    fs::write(&other, "another note").unwrap();
    let (run, other_id) = admitted(
        journal.path(),
        &["--timestamp", "20260616_120000", other.to_str().unwrap()],
    );
    assert_eq!(run.exit_code, 0, "{}", run.stderr);

    solstone_core_import::import_trash::Imports::new(
        &solstone_core_retention::NoIndex,
        &solstone_core_retention::made_from::NothingMade,
    )
    .trash(
        journal.path(),
        &ids[0],
        solstone_core_removals::Action::ImportDelete,
        solstone_core_removals::Surface::Cli,
    )
    .unwrap();
    let left = text_placements(journal.path());
    assert_eq!(left.len(), 1, "{left:?}");
    assert_eq!(left[0].1, other_id);
}

#[test]
fn a_text_again_leaves_another_note_that_took_its_deleted_place() {
    use solstone_core_removals::{Action, Surface, Unit};
    let journal = tempfile::tempdir().unwrap();
    write_utc_zone(journal.path());
    let bring_in = |name: &str| {
        let note = journal.path().join(name);
        fs::write(&note, format!("words of {name}")).unwrap();
        let (run, id) = admitted(
            journal.path(),
            &[
                "--timestamp",
                "20260616_120000",
                "--force",
                note.to_str().unwrap(),
            ],
        );
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        id
    };
    let delete = |place: &str| {
        let (day, stream) = ("20260616".to_owned(), "import.text".to_owned());
        solstone_core_retention::recording_trash::Recordings::new(
            &solstone_core_retention::NoIndex,
            &solstone_core_retention::made_from::NothingMade,
        )
        .trash(
            journal.path(),
            &solstone_core_retention::Target {
                day: day.clone(),
                stream: stream.clone(),
                dir: place.to_owned(),
            },
            Unit::Segment {
                day,
                stream,
                segment: place.to_owned(),
            },
            Action::SegmentDelete,
            Surface::Cli,
        )
        .unwrap();
    };
    let first = bring_in("first.md");
    let place = text_placements(journal.path())[0].0.clone();
    delete(&place);
    let second = bring_in("second.md");
    assert_eq!(
        text_placements(journal.path()),
        [(place.clone(), second.clone())]
    );

    assert_eq!(bring_in("first.md"), first);
    let both = text_placements(journal.path());
    assert_eq!(both.len(), 2, "{both:?}");
    assert!(both.contains(&(place.clone(), second)), "{both:?}");
    assert!(both.iter().any(|(_, id)| *id == first), "{both:?}");

    // With the nearer place free, it is still written where it is.
    delete(&place);
    let left = text_placements(journal.path());
    assert_eq!((left.len(), &left[0].1), (1, &first), "{left:?}");
    assert_eq!(bring_in("first.md"), first);
    assert_eq!(text_placements(journal.path()), left);
}

fn instant_wait(
    _: AudioImportRequest,
    _: PathBuf,
    _: AudioImportRecord,
) -> Pin<Box<dyn Future<Output = Result<ProcessingWaitOutcome, ImportError>> + Send>> {
    Box::pin(async {
        Ok(ProcessingWaitOutcome {
            requested: false,
            failed_segments: Vec::new(),
            stalled_segments: Vec::new(),
        })
    })
}

fn place_audio(
    journal: &Path,
    source: &Path,
    import_id: &str,
    source_stamp: &str,
) -> Result<(), ImportError> {
    let runtime = audio_import_runtime().expect("audio import runtime");
    let request = AudioImportRequest {
        source_instant: None,
        source_media: source.to_path_buf(),
        journal_root: journal.to_path_buf(),
        day: source_stamp[..8].to_owned(),
        base_timestamp: DateTime::strptime("%Y%m%d_%H%M%S", source_stamp).unwrap(),
        import_id: import_id.to_owned(),
        stream: "import.audio".to_owned(),
        facet: None,
        setting: None,
        wait_for_processing: false,
        stall_timeout: Duration::from_millis(1),
        stall_audio_factor: 0.0,
        poll_interval: Duration::from_millis(1),
    };
    runtime.block_on(import_audio_with_seams(
        request,
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(1.0)),
            slice: |_: &Path, output: &Path, _: f64, _: f64| {
                fs::write(output, b"audio").map_err(|error| {
                    solstone_core_import_host::audio::AudioSliceError::InputUnreadable {
                        detail: error.to_string(),
                    }
                })
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: instant_wait,
        },
    ))?;
    Ok(())
}

#[test]
fn two_audio_inputs_at_the_owner_day_boundary_keep_the_source_clock() {
    let journal = tempfile::tempdir().unwrap();
    write_utc_zone(journal.path());
    let first = journal.path().join("first.m4a");
    let second = journal.path().join("second.m4a");
    fs::write(&first, b"not-audio-a").unwrap();
    fs::write(&second, b"not-audio-b").unwrap();
    let stamp = "20260616_235959";

    let preview = run_cli_with(
        &[
            "--dry-run".to_owned(),
            "--timestamp".to_owned(),
            stamp.to_owned(),
            first.display().to_string(),
        ],
        journal.path(),
        |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
        || false,
    );
    assert!(matches!(preview, CliOutcome::Rendered(_)));
    assert!(!journal.path().join("imports").exists());

    let (first_run, first_id) = admitted(
        journal.path(),
        &["--timestamp", stamp, first.to_str().unwrap()],
    );
    assert_ne!(
        first_run.exit_code, 0,
        "a non-media file fails after the record is claimed"
    );
    let (second_run, second_id) = admitted(
        journal.path(),
        &["--timestamp", stamp, second.to_str().unwrap()],
    );
    assert_ne!(second_run.exit_code, 0);
    assert_eq!(first_id, stamp);
    assert_eq!(second_id, "20260617_000000");
    assert_eq!(source_timestamp(journal.path(), &first_id), stamp);
    assert_eq!(source_timestamp(journal.path(), &second_id), stamp);

    place_audio(journal.path(), &second, &second_id, stamp)
        .expect("shifted id keeps the source day");
    let segment = journal
        .path()
        .join("chronicle/20260616/import.audio/235959_1");
    assert!(
        segment.join("imported_audio.m4a").is_file(),
        "{}",
        segment.display()
    );
    assert_eq!(
        fs::read(segment.join("imported_audio.m4a")).unwrap(),
        b"audio"
    );
    let overflow = place_audio(journal.path(), &first, &first_id, stamp);
    assert!(
        matches!(
            overflow,
            Err(ImportError::AudioSegmentDayOverflow { ref day, .. }) if day == "20260616"
        ),
        "{overflow:?}"
    );
    assert!(!journal.path().join("chronicle/20260617").exists());
}

#[test]
fn wait_success_still_reports_complete() {
    let temporary = tempfile::tempdir().unwrap();
    let journal = temporary.path().join("journal");
    fs::create_dir_all(journal.join("health")).unwrap();
    let request = AudioImportRequest {
        source_instant: None,
        source_media: temporary.path().join("source.m4a"),
        journal_root: journal,
        day: "20260811".to_owned(),
        base_timestamp: DateTime::strptime("%Y-%m-%dT%H:%M:%S", "2026-08-11T12:00:00").unwrap(),
        import_id: "wait-ok".to_owned(),
        stream: "import.audio".to_owned(),
        facet: None,
        setting: None,
        wait_for_processing: true,
        stall_timeout: Duration::from_millis(50),
        stall_audio_factor: 0.0,
        poll_interval: Duration::from_millis(5),
    };
    let runtime = audio_import_runtime().expect("audio import runtime");
    let run = audio_import_cli_run(runtime.block_on(import_audio_with_seams(
        request,
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(1.0)),
            slice: |_: &Path, output: &Path, _: f64, _: f64| {
                fs::write(output, b"audio").unwrap();
                fs::write(
                    output.with_extension("jsonl"),
                    "{\"_solstone_processing\":{\"schema\":\"solstone.processing.v1\",\"state\":\"analyzed\",\"handler\":\"transcribe\",\"input_size\":5}}\n",
                )
                .unwrap();
                Ok(())
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    )));
    assert_eq!(run.exit_code, 0, "stderr={}", run.stderr);
    assert_eq!(
        run.stdout,
        "Generic audio import complete: segments=1 files_created=1\n"
    );
    assert!(
        !run.stdout.contains("AudioImportComplete"),
        "stdout={}",
        run.stdout
    );
}

#[test]
fn partial_remux_without_failed_or_stalled_wait_still_succeeds() {
    let temporary = tempfile::tempdir().unwrap();
    let journal = temporary.path().join("journal");
    fs::create_dir_all(journal.join("health")).unwrap();
    let request = AudioImportRequest {
        source_instant: None,
        source_media: temporary.path().join("source.m4a"),
        journal_root: journal,
        day: "20260811".to_owned(),
        base_timestamp: DateTime::strptime("%Y-%m-%dT%H:%M:%S", "2026-08-11T12:00:00").unwrap(),
        import_id: "wait-partial".to_owned(),
        stream: "import.audio".to_owned(),
        facet: None,
        setting: None,
        wait_for_processing: true,
        stall_timeout: Duration::from_millis(50),
        stall_audio_factor: 0.0,
        poll_interval: Duration::from_millis(5),
    };
    let runtime = audio_import_runtime().expect("audio import runtime");
    let run = audio_import_cli_run(runtime.block_on(import_audio_with_seams(
        request,
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(601.0)),
            slice: |_: &Path, output: &Path, start: f64, _: f64| {
                if start == 0.0 {
                    fs::write(output, b"audio").unwrap();
                    fs::write(
                        output.with_extension("jsonl"),
                        "{\"_solstone_processing\":{\"schema\":\"solstone.processing.v1\",\"state\":\"analyzed\",\"handler\":\"transcribe\",\"input_size\":5}}\n",
                    )
                    .unwrap();
                    return Ok(());
                }
                Err(solstone_core_import_host::audio::AudioSliceError::Remux {
                    error: ffmpeg_next::Error::InvalidData,
                })
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    )));
    assert_eq!(run.exit_code, 0, "stderr={}", run.stderr);
    assert_eq!(
        run.stdout,
        "Generic audio import complete: segments=1 files_created=1 dropped_chunks=2\n"
    );
    assert!(
        !run.stdout.contains("AudioImportPartial"),
        "stdout={}",
        run.stdout
    );
    assert!(
        run.stderr.contains("5:00 to 10:00") && run.stderr.contains("10:00 to 10:01"),
        "the parts left out are named: stderr={}",
        run.stderr
    );
}

#[test]
fn cli_admits_recognised_structured_exports_and_refuses_non_exports() {
    use solstone_core_format::content::conversation::{
        ConversationMedium::{Spoken, Written},
        file_medium,
    };

    let sources = tempfile::tempdir().unwrap();
    let refusal = "could not tell what kind of export this is; name it with --source, for example --source chatgpt\n";

    // Unrecognised JSON, CSV, TSV, HTML, JSONL, bare ChatGPT/Claude JSON, and Granola CSV
    // are refused with the exact same error as before.
    let refused = [
        ("config.json", r#"{"host":"127.0.0.1","port":8080}"#),
        ("table.csv", "item,qty,price\nbolts,12,3.50\n"),
        ("table.tsv", "item\tqty\tprice\nbolts\t12\t3.50\n"),
        (
            "page.html",
            "<!DOCTYPE html><html><head><title>Weather</title></head><body><p>Clear.</p></body></html>",
        ),
        ("session.jsonl", "{\"type\":\"user\",\"text\":\"hi\"}\n"),
        (
            "conversations.json",
            r#"[{"title":"Notes","create_time":1700000000,"mapping":{}}]"#,
        ),
        (
            "claude.json",
            r#"[{"uuid":"1111","name":"Chat","chat_messages":[{"uuid":"2222","sender":"human","text":"hi"}]}]"#,
        ),
        (
            "granola.csv",
            "id,title,summary,notes,transcript\n1,Sync,Summary,Notes,Hi\n",
        ),
    ];
    for (name, body) in refused {
        let journal = tempfile::tempdir().unwrap();
        let file = sources.path().join(name);
        fs::write(&file, body).unwrap();
        let run = run_at(
            journal.path(),
            &[
                file.to_str().unwrap(),
                "--timestamp",
                "20261122_120000",
                "--dry-run",
                "--json",
            ],
            |k| (k == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(run.exit_code, 1, "{name}: stdout={}", run.stdout);
        assert_eq!(run.stderr, refusal, "{name}");
    }

    // Recognised structured exports preview cleanly and import as conversation_transcript.jsonl.
    let admitted = [
        (
            "telegram.json",
            r#"{"name":"Harbor","type":"personal_chat","id":1,"messages":[{"id":1,"type":"message","date":"2026-04-01T08:05:00","date_unixtime":"1775030700","from":"Mira","text":"Ready?"},{"id":2,"type":"message","date":"2026-04-01T08:06:00","date_unixtime":"1775030760","from":"Theo","text":"Yes."}]}"#,
            Written,
        ),
        (
            "messages.html",
            r#"<!DOCTYPE html><html><body><div class="page_body chat_page"><div class="history"><div class="message default" id="m1"><div class="body"><div class="pull_right date details" title="01.04.2026 11:05:00 UTC+03:00">11:05</div><div class="from_name">Mira</div><div class="text">Ready?</div></div></div><div class="message default joined" id="m2"><div class="body"><div class="pull_right date details" title="01.04.2026 11:06:00 UTC+03:00">11:06</div><div class="text">Yes.</div></div></div></div></div></body></html>"#,
            Written,
        ),
        (
            "slack.json",
            r#"[{"type":"message","user":"U01","text":"Ready?","ts":"1743494400.000100"},{"type":"message","user":"U02","text":"Yes.","ts":"1743494460.000200"}]"#,
            Written,
        ),
        (
            "fireflies.csv",
            "Speaker,Start Time,End Time,Sentence\nMira,00:00:01,00:00:02,Ready?\nTheo,00:00:03,00:00:04,Yes.\n",
            Spoken,
        ),
        (
            "macwhisper.json",
            r#"{"text":"Ready? Yes.","segments":[{"id":"11111111-2222-3333-4444-555555555555","start":0,"end":1200,"text":"Ready?","speaker":"Speaker 1"},{"id":"66666666-7777-8888-9999-aaaaaaaaaaaa","start":1300,"end":2400,"text":"Yes.","speaker":"Speaker 2"}]}"#,
            Spoken,
        ),
        (
            "podcast.json",
            r#"{"version":"1.0.0","language":"en","segments":[{"speaker":"Mira","startTime":0.0,"endTime":1.2,"body":"Ready?"},{"speaker":"Theo","startTime":1.3,"endTime":2.4,"body":"Yes."}]}"#,
            Spoken,
        ),
        (
            "whisper.json",
            r#"{"text":"Ready? Yes.","language":"en","segments":[{"start":0.0,"end":1.2,"text":"Ready?"},{"start":1.3,"end":2.4,"text":"Yes."}]}"#,
            Spoken,
        ),
        (
            "whisper.tsv",
            "start\tend\ttext\n0\t1200\tReady?\n1300\t2400\tYes.\n",
            Spoken,
        ),
    ];

    for (name, body, expected_medium) in admitted {
        let journal = tempfile::tempdir().unwrap();
        let file = sources.path().join(name);
        fs::write(&file, body).unwrap();
        let preview = run_at(
            journal.path(),
            &[
                file.to_str().unwrap(),
                "--timestamp",
                "20261122_120000",
                "--dry-run",
                "--json",
            ],
            |k| (k == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(preview.exit_code, 0, "{name}: stderr={}", preview.stderr);
        let live = run_at(
            journal.path(),
            &[file.to_str().unwrap(), "--timestamp", "20261122_120000"],
            |k| (k == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(
            live.exit_code, 0,
            "{name}: stdout={} stderr={}",
            live.stdout, live.stderr
        );
        let rel = "20261122/import.text/120000_300/conversation_transcript.jsonl";
        let conv = journal.path().join("chronicle").join(rel);
        assert!(conv.is_file(), "{name}: missing {}", conv.display());
        assert_eq!(file_medium(&conv, rel), Some(expected_medium), "{name}");
    }

    // Existing registry importer (Gemini Takeout JSON) still wins before generic text.
    let gemini_journal = tempfile::tempdir().unwrap();
    let gemini_file = sources.path().join("gemini-takeout.json");
    fs::write(
        &gemini_file,
        r#"[{"header":"Gemini Apps","title":"Prompted check tide","time":"2026-01-05T18:40:30.500Z","safeHtmlItem":[{"html":"<p>Low tide is at six.</p>"}]}]"#,
    )
    .unwrap();
    let gemini_outcome = run_cli_with(
        &[
            gemini_file.to_str().unwrap().to_owned(),
            "--timestamp".to_owned(),
            "20261122_120000".to_owned(),
            "--dry-run".to_owned(),
            "--json".to_owned(),
        ],
        gemini_journal.path(),
        |k| (k == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
        || false,
    );
    match gemini_outcome {
        CliOutcome::Registry(dispatch) => {
            assert_eq!(
                dispatch.source,
                solstone_core_import::RegistrySource::Gemini
            );
        }
        other => panic!("expected Registry(Gemini), got {other:?}"),
    }
}

#[cfg(feature = "full-tests")]
mod audio_archive {
    use super::*;

    fn write_test_ogg_page(
        writer: &mut impl std::io::Write,
        header_type: u8,
        granule_pos: i64,
        serial: u32,
        page_seq: u32,
        payload: &[u8],
    ) {
        let mut segment_table = Vec::new();
        let mut rem = payload.len();
        while rem >= 255 {
            segment_table.push(255u8);
            rem -= 255;
        }
        segment_table.push(rem as u8);

        let mut header = vec![0u8; 27 + segment_table.len()];
        header[0..4].copy_from_slice(b"OggS");
        header[4] = 0;
        header[5] = header_type;
        header[6..14].copy_from_slice(&granule_pos.to_le_bytes());
        header[14..18].copy_from_slice(&serial.to_le_bytes());
        header[18..22].copy_from_slice(&page_seq.to_le_bytes());
        header[22..26].copy_from_slice(&0u32.to_le_bytes());
        header[26] = segment_table.len() as u8;
        header[27..27 + segment_table.len()].copy_from_slice(&segment_table);

        let mut full = header;
        full.extend_from_slice(payload);
        let checksum = full.iter().fold(0_u32, |crc, byte| {
            let mut value = crc ^ (u32::from(*byte) << 24);
            for _ in 0..8 {
                value = if value & 0x8000_0000 != 0 {
                    (value << 1) ^ 0x04C1_1DB7
                } else {
                    value << 1
                };
            }
            value
        });
        full[22..26].copy_from_slice(&checksum.to_le_bytes());
        writer.write_all(&full).unwrap();
    }

    fn write_test_opus_file(path: &Path, duration_ms: i64) {
        let mut file = fs::File::create(path).unwrap();
        let serial = 0x12345678;
        // Page 0: OpusHead (BOS)
        let head = b"OpusHead\x01\x01\x00\x00\x80\xbb\x00\x00\x00\x00\x00";
        write_test_ogg_page(&mut file, 0x02, 0, serial, 0, head);
        // Page 1: OpusTags
        let tags = b"OpusTags\x08\x00\x00\x00solstone\x00\x00\x00\x00";
        write_test_ogg_page(&mut file, 0x00, 0, serial, 1, tags);
        // Each packet has its own lacing terminator and advancing granule.
        let packet_count = (duration_ms / 20).max(1);
        for index in 0..packet_count {
            write_test_ogg_page(
                &mut file,
                if index + 1 == packet_count { 4 } else { 0 },
                (index + 1) * 960,
                serial,
                (index + 2) as u32,
                &[0xf8, 0xff, 0xfe],
            );
        }
    }

    #[test]
    fn audio_archive_folder_zone_required() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let folder = tempfile::tempdir().unwrap();
        write_test_opus_file(&folder.path().join("rec.opus"), 1000);
        let run = run_at(
            journal.path(),
            &["--audio-archive", folder.path().to_str().unwrap()],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(run.exit_code, 1);
        assert!(run.stderr.contains("--source-zone"));
    }

    #[test]
    fn audio_archive_manifest_offset_instant_does_not_need_the_flag() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let folder = tempfile::tempdir().unwrap();
        write_test_opus_file(&folder.path().join("rec.opus"), 1000);
        let manifest_file = folder.path().join("manifest.json");
        fs::write(
            &manifest_file,
            r#"{"members":[{"path":"rec.opus","instant":"2026-08-11T12:00:00Z"}]}"#,
        )
        .unwrap();
        let run = run_at(
            journal.path(),
            &[
                "--audio-archive",
                manifest_file.to_str().unwrap(),
                "--dry-run",
            ],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(run.exit_code, 0, "stderr={}", run.stderr);
        assert!(run.stdout.contains("audio archive preview:"));
    }

    #[test]
    fn audio_archive_agreeing_evidence_included() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let folder = tempfile::tempdir().unwrap();
        let name = "limitless_pendant_2026-08-11T12-00-00_to_2026-08-11T12-05-00.opus";
        write_test_opus_file(&folder.path().join(name), 1000);
        let manifest_file = folder.path().join("manifest.json");
        fs::write(
        &manifest_file,
        format!(
            r#"{{"members":[{{"path":"{name}","instant":"2026-08-11T12:00:00Z","source_zone":"UTC"}}]}}"#
        ),
    )
    .unwrap();
        let run = run_at(
            journal.path(),
            &[
                "--audio-archive",
                manifest_file.to_str().unwrap(),
                "--dry-run",
                "--json",
            ],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(run.exit_code, 0, "stderr={}", run.stderr);
        let parsed: serde_json::Value = serde_json::from_str(&run.stdout).unwrap();
        assert_eq!(parsed["members"], 1);
    }

    #[test]
    fn audio_archive_selected_manifest_fields_can_conflict() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let folder = tempfile::tempdir().unwrap();
        let name = "limitless_pendant_2026-08-11T12-00-00_to_2026-08-11T12-05-00.opus";
        write_test_opus_file(&folder.path().join(name), 1000);
        let manifest_file = folder.path().join("manifest.json");
        fs::write(
        &manifest_file,
        format!(
            r#"{{"members":[{{"path":"{name}","instant":"2026-08-11T18:00:00Z","local_civil":"2026-08-11T12:00:00","source_zone":"UTC"}}]}}"#
        ),
    )
    .unwrap();
        let run = run_at(
            journal.path(),
            &[
                "--audio-archive",
                manifest_file.to_str().unwrap(),
                "--dry-run",
                "--json",
            ],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(run.exit_code, 0, "stderr={}", run.stderr);
        let parsed: serde_json::Value = serde_json::from_str(&run.stdout).unwrap();
        assert_eq!(parsed["tiles"], 0);
        assert_eq!(parsed["left_out"]["conflicting_evidence"], 1);

        let run = run_at(
            journal.path(),
            &[
                "--audio-archive",
                manifest_file.to_str().unwrap(),
                "--dry-run",
            ],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(run.exit_code, 0, "stderr={}", run.stderr);
        let left_out = run.stdout.lines().last().unwrap();
        assert!(left_out.contains('1'), "{left_out}");
        assert!(!left_out.contains(['{', '"', '_']), "{left_out}");
    }

    #[test]
    fn audio_archive_dry_run_creates_no_run_directory() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let folder = tempfile::tempdir().unwrap();
        write_test_opus_file(&folder.path().join("rec.opus"), 1000);
        let manifest_file = folder.path().join("manifest.json");
        fs::write(
            &manifest_file,
            r#"{"members":[{"path":"rec.opus","instant":"2026-08-11T12:00:00Z"}]}"#,
        )
        .unwrap();
        let run = run_at(
            journal.path(),
            &[
                "--audio-archive",
                manifest_file.to_str().unwrap(),
                "--dry-run",
            ],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(run.exit_code, 0);
        assert!(!journal.path().join("imports").exists());
    }

    #[test]
    fn audio_archive_uses_the_admitted_plan_for_its_preview() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let args = vec![
            "--audio-archive".to_owned(),
            "/path/to/archive".to_owned(),
            "--source-zone".to_owned(),
            "UTC".to_owned(),
        ];
        assert!(
            solstone_core_import_host::cli_argv::preview_arguments(&args, journal.path())
                .unwrap()
                .is_none()
        );

        let mut dry_args = vec!["--dry-run".to_owned()];
        dry_args.extend(args.clone());
        assert!(
            solstone_core_import_host::cli_argv::preview_arguments(&dry_args, journal.path())
                .unwrap()
                .is_none()
        );

        let status_args = vec![
            "--audio-archive-status".to_owned(),
            "20260811_120000".to_owned(),
        ];
        assert!(
            solstone_core_import_host::cli_argv::preview_arguments(&status_args, journal.path())
                .unwrap()
                .is_none()
        );

        let members_args = vec![
            "--audio-archive-members".to_owned(),
            "20260811_120000".to_owned(),
        ];
        assert!(
            solstone_core_import_host::cli_argv::preview_arguments(&members_args, journal.path())
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn audio_archive_save_does_not_print_the_size_again() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let folder = tempfile::tempdir().unwrap();
        write_test_opus_file(&folder.path().join("rec.opus"), 1000);
        let manifest_file = folder.path().join("manifest.json");
        fs::write(
            &manifest_file,
            r#"{"members":[{"path":"rec.opus","instant":"2026-08-11T12:00:00Z"}]}"#,
        )
        .unwrap();
        let run = run_at(
            journal.path(),
            &["--audio-archive", manifest_file.to_str().unwrap()],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(run.exit_code, 0, "stderr={}", run.stderr);
        assert!(!run.stdout.contains("audio archive preview:"));
        assert!(run.stdout.contains(&solstone_core_cli_copy::display_for(
            solstone_core_cli_copy::cli_locale(),
            "journal.cli.importer.audio.archive.complete.run",
            [("operation", &"new"), ("run_id", &"")],
        )));
        // Nothing was left out, so nothing says so, and no line shows a value
        // the way the program writes it.
        assert!(!run.stdout.contains("left out"), "{}", run.stdout);
        assert!(!run.stdout.contains("{}"), "{}", run.stdout);
    }

    #[test]
    fn audio_archive_status_and_members_do_not_call_frontier_writers() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let folder = tempfile::tempdir().unwrap();
        write_test_opus_file(&folder.path().join("rec.opus"), 1000);
        let manifest_file = folder.path().join("manifest.json");
        fs::write(
            &manifest_file,
            r#"{"members":[{"path":"rec.opus","instant":"2026-08-11T12:00:00Z"}]}"#,
        )
        .unwrap();
        let save_run = run_at(
            journal.path(),
            &["--audio-archive", manifest_file.to_str().unwrap(), "--json"],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(save_run.exit_code, 0);
        let parsed: serde_json::Value = serde_json::from_str(&save_run.stdout).unwrap();
        let run_id = parsed["run_id"].as_str().unwrap();

        let status_run = run_at(
            journal.path(),
            &["--audio-archive-status", run_id],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(status_run.exit_code, 0);
        assert!(status_run.stdout.contains("audio archive status:"));

        let members_run = run_at(
            journal.path(),
            &[
                "--audio-archive-members",
                run_id,
                "--offset",
                "0",
                "--limit",
                "10",
            ],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(members_run.exit_code, 0);
        assert!(members_run.stdout.contains("audio archive members:"));
        let row = members_run.stdout.lines().nth(1).unwrap();
        assert!(row.contains("rec.opus"), "{row}");
        assert!(!row.contains("None") && !row.contains('='), "{row}");
    }

    #[test]
    fn audio_archive_explicit_resume_does_not_reopen_an_already_saved_source() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let folder = tempfile::tempdir().unwrap();
        write_test_opus_file(&folder.path().join("rec.opus"), 1000);
        let manifest_file = folder.path().join("manifest.json");
        fs::write(
            &manifest_file,
            r#"{"members":[{"path":"rec.opus","instant":"2026-08-11T12:00:00Z"}]}"#,
        )
        .unwrap();
        let save_run = run_at(
            journal.path(),
            &["--audio-archive", manifest_file.to_str().unwrap(), "--json"],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(save_run.exit_code, 0);
        let parsed: serde_json::Value = serde_json::from_str(&save_run.stdout).unwrap();
        let run_id = parsed["run_id"].as_str().unwrap();

        // Now change file (2000ms duration instead of 1000ms, changing hash and length)
        write_test_opus_file(&folder.path().join("rec.opus"), 2000);
        let resume_run = run_at(
            journal.path(),
            &[
                "--audio-archive",
                manifest_file.to_str().unwrap(),
                "--resume",
                run_id,
            ],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(resume_run.exit_code, 0, "{}", resume_run.stderr);

        let entries: Vec<_> = fs::read_dir(journal.path().join("imports"))
            .unwrap()
            .flatten()
            .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
            .collect();
        assert_eq!(
            entries.len(),
            1,
            "no new run allocated on explicit resume mismatch"
        );
    }

    #[test]
    fn audio_archive_automatic_rerun_fills_only_unsaved_parts() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let folder = tempfile::tempdir().unwrap();
        write_test_opus_file(&folder.path().join("rec.opus"), 1000);
        let manifest_file = folder.path().join("manifest.json");
        fs::write(
            &manifest_file,
            r#"{"members":[{"path":"rec.opus","instant":"2026-08-11T12:00:00Z"}]}"#,
        )
        .unwrap();

        let options = solstone_core_import_host::audio_archive::AudioArchiveDispatchOptions {
            path: manifest_file.clone(),
            source_zone: None,
            resume: None,
            expected_identity: None,
            expected_owner_zone: None,
            dry_run: false,
            json: true,
        };
        let run1 = solstone_core_import_host::audio_archive::run_audio_archive_with(
            options.clone(),
            journal.path(),
            None,
            Some(solstone_core_import::audio_archive::ArchiveFault::AfterRecordFirstSaved),
        );
        assert_eq!(run1.exit_code, 1);

        let run2 = solstone_core_import_host::audio_archive::run_audio_archive_with(
            options,
            journal.path(),
            None,
            None,
        );
        assert_eq!(run2.exit_code, 0, "stderr={}", run2.stderr);
        let parsed: serde_json::Value = serde_json::from_str(&run2.stdout).unwrap();
        assert_eq!(parsed["operation"], "resume");
        assert_eq!(parsed["tiles_saved"], 1);
        assert_eq!(parsed["parts_saved"], 1);
    }

    #[test]
    fn audio_archive_time_correction_keeps_identity_gets_settings_mismatch_then_new_run_saves() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let folder = tempfile::tempdir().unwrap();
        write_test_opus_file(&folder.path().join("rec.opus"), 1000);
        let manifest_file = folder.path().join("manifest.json");
        fs::write(
            &manifest_file,
            r#"{"members":[{"path":"rec.opus","instant":"2026-08-11T12:00:00Z"}]}"#,
        )
        .unwrap();

        let options = solstone_core_import_host::audio_archive::AudioArchiveDispatchOptions {
            path: manifest_file.clone(),
            source_zone: None,
            resume: None,
            expected_identity: None,
            expected_owner_zone: None,
            dry_run: false,
            json: true,
        };
        let run1 = solstone_core_import_host::audio_archive::run_audio_archive_with(
            options.clone(),
            journal.path(),
            None,
            Some(solstone_core_import::audio_archive::ArchiveFault::AfterRecordFirstSaved),
        );
        assert_eq!(run1.exit_code, 1);

        // Correct the time: instant changes from 12:00:00 to 14:00:00.
        // Name, byte_len, sha256 are unchanged so identity is identical.
        fs::write(
            &manifest_file,
            r#"{"members":[{"path":"rec.opus","instant":"2026-08-11T14:00:00Z"}]}"#,
        )
        .unwrap();

        let run2 = solstone_core_import_host::audio_archive::run_audio_archive_with(
            options,
            journal.path(),
            None,
            None,
        );
        assert_eq!(run2.exit_code, 0, "stderr={}", run2.stderr);
        let parsed: serde_json::Value = serde_json::from_str(&run2.stdout).unwrap();
        assert_eq!(parsed["operation"], "new");
        assert_eq!(parsed["tiles_saved"], 1);

        let entries: Vec<_> = fs::read_dir(journal.path().join("imports"))
            .unwrap()
            .flatten()
            .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
            .collect();
        assert_eq!(entries.len(), 2);
    }

    #[test]
    fn audio_archive_save_complete_rerun_does_not_allocate() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let folder = tempfile::tempdir().unwrap();
        write_test_opus_file(&folder.path().join("rec.opus"), 1000);
        let manifest_file = folder.path().join("manifest.json");
        fs::write(
            &manifest_file,
            r#"{"members":[{"path":"rec.opus","instant":"2026-08-11T12:00:00Z"}]}"#,
        )
        .unwrap();
        let run1 = run_at(
            journal.path(),
            &["--audio-archive", manifest_file.to_str().unwrap(), "--json"],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(run1.exit_code, 0);

        let run2 = run_at(
            journal.path(),
            &["--audio-archive", manifest_file.to_str().unwrap(), "--json"],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(run2.exit_code, 0);
        let parsed: serde_json::Value = serde_json::from_str(&run2.stdout).unwrap();
        assert_eq!(parsed["operation"], "unchanged");
        assert_eq!(parsed["tiles_saved"], 0);
        assert_eq!(parsed["parts_saved"], 0);

        let entries: Vec<_> = fs::read_dir(journal.path().join("imports"))
            .unwrap()
            .flatten()
            .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
            .collect();
        assert_eq!(entries.len(), 1);
    }

    #[test]
    fn audio_archive_after_tile_bytes_staged_is_not_tiles_saved() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let folder = tempfile::tempdir().unwrap();
        write_test_opus_file(&folder.path().join("rec.opus"), 1000);
        let manifest_file = folder.path().join("manifest.json");
        fs::write(
            &manifest_file,
            r#"{"members":[{"path":"rec.opus","instant":"2026-08-11T12:00:00Z"}]}"#,
        )
        .unwrap();

        let options = solstone_core_import_host::audio_archive::AudioArchiveDispatchOptions {
            path: manifest_file,
            source_zone: None,
            resume: None,
            expected_identity: None,
            expected_owner_zone: None,
            dry_run: false,
            json: true,
        };
        let run = solstone_core_import_host::audio_archive::run_audio_archive_with(
            options,
            journal.path(),
            None,
            Some(solstone_core_import::audio_archive::ArchiveFault::AfterTileBytesStaged),
        );
        assert_ne!(run.exit_code, 0);

        fn has_placement_json(dir: &Path) -> bool {
            if !dir.exists() {
                return false;
            }
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() && entry.file_name() == "placement.json" {
                        return true;
                    }
                    if path.is_dir() && has_placement_json(&path) {
                        return true;
                    }
                }
            }
            false
        }
        assert!(
            !has_placement_json(&journal.path().join("chronicle")),
            "chronicle must have no placement.json after aborted tile staging"
        );
    }

    #[test]
    fn audio_archive_journal_importer_file_timestamp_still_parses_as_one_file_import() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let note = journal.path().join("note.md");
        fs::write(&note, "hello single file").unwrap();
        let run = run_at(
            journal.path(),
            &[note.to_str().unwrap(), "--timestamp", "20260811_120000"],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(run.exit_code, 0, "stderr={}", run.stderr);
        assert!(run.stdout.contains("Generic text import complete"));
    }

    #[test]
    fn audio_archive_invalid_argv_combinations() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());

        // --offset without --audio-archive-members
        let run_offset = run_at(
            journal.path(),
            &["--offset", "10"],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(run_offset.exit_code, 2);
        assert!(
            run_offset
                .stderr
                .contains("usage: solstone journal importer")
        );

        // --limit without --audio-archive-members
        let run_limit = run_at(
            journal.path(),
            &["--limit", "50"],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(run_limit.exit_code, 2);
        assert!(
            run_limit
                .stderr
                .contains("usage: solstone journal importer")
        );

        // positional media together with --audio-archive
        let run_conflict = run_at(
            journal.path(),
            &["media.opus", "--audio-archive", "archive_dir"],
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert_eq!(run_conflict.exit_code, 2);
        assert!(
            run_conflict
                .stderr
                .contains("usage: solstone journal importer")
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    mod opus_full_tests {
        use super::*;

        #[test]
        fn full_test_subsecond_opus_member() {
            let journal = tempfile::tempdir().unwrap();
            write_utc_zone(journal.path());
            let folder = tempfile::tempdir().unwrap();
            let audio_path = folder.path().join("subsecond.opus");
            write_test_opus_file(&audio_path, 400);
            let manifest_path = folder.path().join("manifest.json");
            fs::write(
                &manifest_path,
                r#"{"members":[{"path":"subsecond.opus","instant":"2026-08-11T12:00:00Z"}]}"#,
            )
            .unwrap();
            let run = run_at(
                journal.path(),
                &["--audio-archive", manifest_path.to_str().unwrap(), "--json"],
                |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
                || false,
            );
            assert_eq!(run.exit_code, 0, "stderr={}", run.stderr);
            let parsed: serde_json::Value = serde_json::from_str(&run.stdout).unwrap();
            assert_eq!(parsed["parts_saved"], 1);
        }

        #[test]
        fn full_test_short_opus_members_at_different_offsets() {
            let journal = tempfile::tempdir().unwrap();
            write_utc_zone(journal.path());
            let folder = tempfile::tempdir().unwrap();
            let a1 = folder.path().join("a1.opus");
            let a2 = folder.path().join("a2.opus");
            let a3 = folder.path().join("a3.opus");
            write_test_opus_file(&a1, 2000);
            write_test_opus_file(&a2, 4000);
            write_test_opus_file(&a3, 3000);
            let manifest_path = folder.path().join("manifest.json");
            fs::write(
                &manifest_path,
                r#"{"members":[
                {"path":"a1.opus","instant":"2026-08-11T12:00:00Z"},
                {"path":"a2.opus","instant":"2026-08-11T12:01:00Z"},
                {"path":"a3.opus","instant":"2026-08-11T12:03:00Z"}
            ]}"#,
            )
            .unwrap();
            let run = run_at(
                journal.path(),
                &["--audio-archive", manifest_path.to_str().unwrap(), "--json"],
                |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
                || false,
            );
            assert_eq!(run.exit_code, 0);
            let parsed: serde_json::Value = serde_json::from_str(&run.stdout).unwrap();
            assert_eq!(parsed["tiles_saved"], 1);
            assert_eq!(parsed["parts_saved"], 3);
        }

        #[test]
        fn full_test_opus_members_with_gap() {
            let journal = tempfile::tempdir().unwrap();
            write_utc_zone(journal.path());
            let folder = tempfile::tempdir().unwrap();
            let g1 = folder.path().join("g1.opus");
            let g2 = folder.path().join("g2.opus");
            write_test_opus_file(&g1, 5000);
            write_test_opus_file(&g2, 5000);
            let manifest_path = folder.path().join("manifest.json");
            fs::write(
                &manifest_path,
                r#"{"members":[
                {"path":"g1.opus","instant":"2026-08-11T12:00:00Z"},
                {"path":"g2.opus","instant":"2026-08-11T12:02:00Z"}
            ]}"#,
            )
            .unwrap();
            let run = run_at(
                journal.path(),
                &["--audio-archive", manifest_path.to_str().unwrap(), "--json"],
                |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
                || false,
            );
            assert_eq!(run.exit_code, 0);
            let parsed: serde_json::Value = serde_json::from_str(&run.stdout).unwrap();
            assert_eq!(parsed["tiles_saved"], 1);
            assert_eq!(parsed["parts_saved"], 2);
        }

        #[test]
        fn full_test_long_opus_member_across_midnight() {
            let journal = tempfile::tempdir().unwrap();
            write_utc_zone(journal.path());
            let folder = tempfile::tempdir().unwrap();
            let long_file = folder.path().join("long.opus");
            write_test_opus_file(&long_file, 360_000);
            let manifest_path = folder.path().join("manifest.json");
            fs::write(
                &manifest_path,
                r#"{"members":[{"path":"long.opus","instant":"2026-08-11T23:57:00Z"}]}"#,
            )
            .unwrap();
            let run = run_at(
                journal.path(),
                &["--audio-archive", manifest_path.to_str().unwrap(), "--json"],
                |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
                || false,
            );
            assert_eq!(run.exit_code, 0);
            let parsed: serde_json::Value = serde_json::from_str(&run.stdout).unwrap();
            assert!(parsed["tiles_saved"].as_u64().unwrap() >= 2);
        }

        #[test]
        fn full_test_opus_member_across_dst_fold() {
            let journal = tempfile::tempdir().unwrap();
            fs::create_dir_all(journal.path().join("config")).unwrap();
            fs::write(
                journal.path().join("config/journal.json"),
                br#"{"identity":{"timezone":"America/New_York"}}"#,
            )
            .unwrap();
            let folder = tempfile::tempdir().unwrap();
            let dst_file = folder.path().join("dst.opus");
            write_test_opus_file(&dst_file, 5000);
            let manifest_path = folder.path().join("manifest.json");
            fs::write(
                &manifest_path,
                r#"{"members":[{"path":"dst.opus","instant":"2026-11-01T05:30:00Z"}]}"#,
            )
            .unwrap();
            let run = run_at(
                journal.path(),
                &["--audio-archive", manifest_path.to_str().unwrap(), "--json"],
                |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
                || false,
            );
            assert_eq!(run.exit_code, 0);
        }

        #[test]
        fn full_test_fractional_non_packet_boundary() {
            let journal = tempfile::tempdir().unwrap();
            write_utc_zone(journal.path());
            let folder = tempfile::tempdir().unwrap();
            let frac_file = folder.path().join("frac.opus");
            write_test_opus_file(&frac_file, 10_015);
            let manifest_path = folder.path().join("manifest.json");
            fs::write(
                &manifest_path,
                r#"{"members":[{"path":"frac.opus","instant":"2026-08-11T12:00:00Z"}]}"#,
            )
            .unwrap();
            let run = run_at(
                journal.path(),
                &["--audio-archive", manifest_path.to_str().unwrap(), "--json"],
                |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
                || false,
            );
            assert_eq!(run.exit_code, 0);
        }
    }
}
