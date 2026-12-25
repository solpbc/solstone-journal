// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use solstone_core_import::body_trash::TRASH_MOVING;
use solstone_core_import::{RegistrySource, import_trash, stretch_trash, trash_kinds};
use solstone_core_import_sources::{NullDocumentModelClient, NullPdfWorker, NullWireClient};
use solstone_core_removals::{Action, OperationId, Surface, Unit};
use solstone_core_trash::{Change, Hold, Item, Kind, TrashError};
use tempfile::TempDir;

use super::{IndexScan, SourceSeams, run_with_seams};
use crate::cli_argv::{ImportFacet, RegistryDispatch};
use crate::daylio_entries::{DaylioCrashSeam, load_daylio_ledger, set_daylio_crash_seam};

fn test_journal() -> TempDir {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("config")).unwrap();
    fs::create_dir_all(root.join("imports")).unwrap();
    fs::create_dir_all(root.join("chronicle")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        r#"{"identity":{"timezone":"UTC"}}"#,
    )
    .unwrap();
    dir
}

fn null_seams(journal: &Path) -> (IndexScan, SourceSeams<'static>) {
    let scan = IndexScan {
        journal: journal.to_path_buf(),
    };
    let pdf: &'static NullPdfWorker = Box::leak(Box::new(NullPdfWorker));
    let model: &'static NullDocumentModelClient = Box::leak(Box::new(NullDocumentModelClient));
    let image: &'static NullWireClient = Box::leak(Box::new(NullWireClient));
    let reindex: &'static IndexScan = Box::leak(Box::new(IndexScan {
        journal: journal.to_path_buf(),
    }));
    let seams = SourceSeams {
        pdf,
        model,
        image,
        reindex,
    };
    (scan, seams)
}

const MODERN_CSV: &str = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-07,April 7,Tuesday,09:15,good,work | coding,Morning standup,Discussed import roadmap
2026-04-07,April 7,Tuesday,12:00,great,lunch,Noon lunch,Met with team
";

const MODERN_CSV_EXTRA: &str = "\
full_date,date,weekday,time,mood,activities,note_title,note,custom_metric
2026-04-07,April 7,Tuesday,09:15,good,work | coding,Morning standup,Discussed import roadmap,42
";

const LEGACY_CSV: &str = "\
year,date,weekday,time,mood,activities,note
2026,April 7,Tuesday,09:15,good,work | coding,Discussed import roadmap
";

const TWO_SAME_WINDOW_CSV: &str = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-07,April 7,Tuesday,09:15,good,work,Morning Note,First note
2026-04-07,April 7,Tuesday,09:18,rad,coding,Second Note,Second note
";

#[test]
fn daylio_claims_ordered_sweep_and_near_miss_preserved() {
    let journal = test_journal();
    let p_mod = journal.path().join("modern.csv");
    let p_extra = journal.path().join("extra.csv");
    let p_leg = journal.path().join("legacy.csv");
    let p_strava = journal.path().join("activities.csv");
    let p_generic = journal.path().join("other.csv");

    fs::write(&p_mod, MODERN_CSV).unwrap();
    fs::write(&p_extra, MODERN_CSV_EXTRA).unwrap();
    fs::write(&p_leg, LEGACY_CSV).unwrap();
    fs::write(
        &p_strava,
        "Activity ID,Activity Date,Activity Name,Activity Type\n1,2026-04-07,Run,Run\n",
    )
    .unwrap();
    fs::write(&p_generic, "foo,bar,baz\n1,2,3\n").unwrap();

    // Ordered sweep claims
    assert!(
        solstone_core_import_sources::registry::claims(RegistrySource::Daylio, &p_mod).unwrap()
    );
    assert!(
        solstone_core_import_sources::registry::claims(RegistrySource::Daylio, &p_extra).unwrap()
    );
    assert!(
        solstone_core_import_sources::registry::claims(RegistrySource::Daylio, &p_leg).unwrap()
    );

    // Near-miss files
    assert!(
        !solstone_core_import_sources::registry::claims(RegistrySource::Daylio, &p_strava).unwrap()
    );
    assert!(
        !solstone_core_import_sources::registry::claims(RegistrySource::Daylio, &p_generic)
            .unwrap()
    );
}

#[test]
fn daylio_explicit_source_non_match_fails_and_writes_nothing() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());
    let non_daylio = journal.path().join("bad.csv");
    fs::write(&non_daylio, "unrecognized,header\n1,2\n").unwrap();

    let (run, selected) = run_with_seams(
        RegistryDispatch {
            media: non_daylio,
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_ne!(run.exit_code, 0);
    assert!(selected.is_some());
    // Chronicle and ledger remain untouched
    let ledger = load_daylio_ledger(journal.path()).unwrap();
    assert!(ledger.occurrences.is_empty());
}

#[test]
fn daylio_staging_and_preview_leave_no_chronicle_or_ledger() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());
    let media = journal.path().join("daylio.csv");
    fs::write(&media, MODERN_CSV).unwrap();

    let (preview_run, preview_id) = run_with_seams(
        RegistryDispatch {
            media,
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(preview_run.exit_code, 0, "stderr={}", preview_run.stderr);
    assert!(preview_id.is_none());

    let size: serde_json::Value = serde_json::from_str(&preview_run.stdout).unwrap();
    assert_eq!(size["schema"], "solstone.import.size.v1");
    assert_eq!(size["entries"], 2);
    assert_eq!(size["days"], 1);
    assert_eq!(size["ready"], true);
    assert_eq!(size["estimated_thoughts"], 2); // 2 changed 5-minute segments
    assert!(size["plan_digest"].as_str().is_some());

    // Chronicle and ledger must be completely untouched
    let chronicle_entries: Vec<_> = fs::read_dir(journal.path().join("chronicle"))
        .unwrap()
        .flatten()
        .collect();
    assert!(chronicle_entries.is_empty());
    let ledger = load_daylio_ledger(journal.path()).unwrap();
    assert!(ledger.occurrences.is_empty());
}

#[test]
fn daylio_full_publication_and_metadata() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());
    let media = journal.path().join("daylio.csv");
    fs::write(&media, TWO_SAME_WINDOW_CSV).unwrap();

    // 1. Dry run preview
    let (preview_run, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(preview_run.exit_code, 0);

    // 2. Full publication run
    let (run, selected) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run.exit_code, 0, "stderr={}", run.stderr);
    let import_id = selected.expect("import id");

    // Both occurrences are in 091500_300 segment
    let seg_dir = journal
        .path()
        .join("chronicle/20260407/import.daylio/091500_300");
    assert!(seg_dir.is_dir());

    let note_path = seg_dir.join("note_transcript.md");
    assert!(note_path.is_file());
    let display_path = solstone_core_format::stored_markdown::display_receipt_path(&note_path);
    assert!(display_path.is_file());
    let kind_path = seg_dir.join(solstone_core_format::content::IMPORT_KIND_FILENAME);
    assert!(kind_path.is_file());

    let note_text = fs::read_to_string(&note_path).unwrap();
    // Both clocks are present as distinct substrings
    assert!(note_text.contains("09:15"));
    assert!(note_text.contains("09:18"));

    // Ledger has 2 occurrences
    let ledger = load_daylio_ledger(journal.path()).unwrap();
    assert_eq!(ledger.occurrences.len(), 2);

    // finish.txt present
    let finish_path = journal
        .path()
        .join("imports")
        .join(&import_id)
        .join("finish.txt");
    assert!(finish_path.is_file());
}

#[test]
fn daylio_second_date_range_same_file_adds_only_delta() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());
    let media = journal.path().join("daylio.csv");
    let multi_day_csv = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-07,April 7,Tuesday,09:15,good,work,Day 1,First
2026-04-08,April 8,Wednesday,09:15,great,work,Day 2,Second
";
    fs::write(&media, multi_day_csv).unwrap();

    // Import range 1: only day 1
    let mut sel1 = BTreeMap::new();
    sel1.insert("from".to_owned(), "2026-04-07".to_owned());
    sel1.insert("through".to_owned(), "2026-04-07".to_owned());
    let (run1, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_100000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel1,
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run1.exit_code, 0);
    assert_eq!(
        load_daylio_ledger(journal.path())
            .unwrap()
            .occurrences
            .len(),
        1
    );

    // Import range 2: only day 2
    let mut sel2 = BTreeMap::new();
    sel2.insert("from".to_owned(), "2026-04-08".to_owned());
    sel2.insert("through".to_owned(), "2026-04-08".to_owned());
    let (run2, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260408_100000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel2,
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run2.exit_code, 0);
    assert_eq!(
        load_daylio_ledger(journal.path())
            .unwrap()
            .occurrences
            .len(),
        2
    );
}

#[test]
fn daylio_crash_recovery_after_transcripts_and_after_ledger() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());
    let media = journal.path().join("daylio.csv");
    fs::write(&media, MODERN_CSV).unwrap();

    // 1. Crash after transcripts before ledger
    set_daylio_crash_seam(Some(DaylioCrashSeam::AfterTranscriptsBeforeLedger));
    let (run_fail, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_ne!(run_fail.exit_code, 0);
    set_daylio_crash_seam(None);

    // Retry the attempt: completes without duplicating notes
    let (run_retry, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run_retry.exit_code, 0);
    assert_eq!(
        solstone_core_import::project_import_result(journal.path(), "20260407_120000").status,
        solstone_core_import::ProjectionStatus::Success,
        "a retry must leave the app showing success"
    );
    assert_eq!(
        load_daylio_ledger(journal.path())
            .unwrap()
            .occurrences
            .len(),
        2
    );

    // 2. Crash after ledger before receipt on a second import
    let staged = journal.path().join("imports/20260409_120000");
    fs::create_dir_all(&staged).unwrap();
    let media2 = staged.join("daylio2.csv");
    fs::write(
        &media2,
        "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-09,April 9,Thursday,09:15,good,work,Day 3,Third
",
    )
    .unwrap();

    let dispatch = |dry_run| RegistryDispatch {
        media: media2.clone(),
        source: RegistrySource::Daylio,
        timestamp: "20260409_120000".to_owned(),
        dry_run,
        json: true,
        force: false,
        owner_timestamp: None,
        fallback_timestamp: None,
        facet: ImportFacet::Unattended,
        listed_moves_shown: None,
        bulk_selection: Default::default(),
    };
    let (preview, _) = run_with_seams(dispatch(true), journal.path(), &seams);
    assert_eq!(preview.exit_code, 0, "{}", preview.stderr);
    let size: serde_json::Value = serde_json::from_str(&preview.stdout).unwrap();
    assert_eq!(size["ready"], true);
    let metadata = serde_json::json!({
        "import_id": "20260409_120000",
        "source_hint": "daylio",
        "confirmation_required": true,
        "file_path": media2,
        "source_hash": solstone_core_import::hash_source(&media2).unwrap().as_str(),
        "preview": {
            "token": "reviewed-staged-export",
            "relative": "daylio2.csv",
            "digest": solstone_core_import::snapshot::fingerprint(&media2).unwrap(),
            "size": size,
        },
    });
    let mut metadata = metadata.as_object().unwrap().clone();
    solstone_core_import::originals::record_staged_upload(&mut metadata, &media2);
    solstone_core_import::write_import_metadata(journal.path(), "20260409_120000", &metadata)
        .unwrap();

    set_daylio_crash_seam(Some(DaylioCrashSeam::AfterLedgerBeforeReceipt));
    let (run_fail2, _) = run_with_seams(dispatch(false), journal.path(), &seams);
    set_daylio_crash_seam(None);
    assert_ne!(run_fail2.exit_code, 0);
    assert!(media2.is_file(), "staging must survive interruption");
    assert!(
        crate::daylio_entries::load_daylio_operation_marker(journal.path())
            .unwrap()
            .is_some(),
        "the interruption must reach publication"
    );

    let (run_retry2, _) = run_with_seams(dispatch(false), journal.path(), &seams);
    assert_eq!(run_retry2.exit_code, 0, "{}", run_retry2.stderr);
    assert!(
        !media2.exists(),
        "recovery must release the unchecked staged CSV"
    );
    assert_eq!(
        solstone_core_import::project_import_result(journal.path(), "20260409_120000").status,
        solstone_core_import::ProjectionStatus::Success,
        "a retry must leave the app showing success"
    );
    assert_eq!(
        load_daylio_ledger(journal.path())
            .unwrap()
            .occurrences
            .len(),
        3
    );
}

/// Two Daylio imports whose occurrences share the segment
/// `20260407/import.daylio/091500_300`: the first import's id, that segment and
/// its note while both are live.
fn two_imports_sharing_a_segment(journal: &Path) -> (String, std::path::PathBuf, String) {
    let (_scan, seams) = null_seams(journal);

    // Import 1: occurrence in 20260407/091500_300
    let media1 = journal.join("import1.csv");
    fs::write(
        &media1,
        "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-07,April 7,Tuesday,09:15,good,work,First Occ,First body
",
    )
    .unwrap();

    let (run1, sel1) = run_with_seams(
        RegistryDispatch {
            media: media1,
            source: RegistrySource::Daylio,
            timestamp: "20260407_100000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal,
        &seams,
    );
    assert_eq!(run1.exit_code, 0);
    let id1 = sel1.unwrap();

    // Import 2: occurrence in same window 20260407/091500_300
    let media2 = journal.join("import2.csv");
    fs::write(
        &media2,
        "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-07,April 7,Tuesday,09:18,rad,coding,Second Occ,Second body
",
    )
    .unwrap();

    let (run2, sel2) = run_with_seams(
        RegistryDispatch {
            media: media2,
            source: RegistrySource::Daylio,
            timestamp: "20260407_110000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal,
        &seams,
    );
    assert_eq!(run2.exit_code, 0);
    let _id2 = sel2.unwrap();

    let seg_dir = journal.join("chronicle/20260407/import.daylio/091500_300");
    assert!(seg_dir.is_dir());
    let note_before = fs::read_to_string(seg_dir.join("note_transcript.md")).unwrap();
    assert!(note_before.contains("First Occ"));
    assert!(note_before.contains("Second Occ"));

    (id1, seg_dir, note_before)
}

#[test]
fn daylio_trash_and_recompose_shared_segment() {
    let journal = test_journal();
    let (id1, seg_dir, _) = two_imports_sharing_a_segment(journal.path());

    // Move import 1 to trash
    let imports = solstone_core_import::import_trash::Imports::new(
        &solstone_core_retention::NoIndex,
        &solstone_core_retention::made_from::NothingMade,
    );
    let item1 = imports
        .trash(
            journal.path(),
            &id1,
            solstone_core_removals::Action::ImportDelete,
            solstone_core_removals::Surface::Cli,
        )
        .unwrap();

    // Segment directory remains live because import 2 has an occurrence in it!
    assert!(seg_dir.is_dir());
    let note_after = fs::read_to_string(seg_dir.join("note_transcript.md")).unwrap();
    assert!(!note_after.contains("First Occ"));
    assert!(note_after.contains("Second Occ"));

    // Restore import 1 from trash
    solstone_core_trash::attach(
        journal.path(),
        &[&imports],
        &item1.id,
        solstone_core_removals::Action::Recover,
        solstone_core_removals::Surface::Cli,
    )
    .unwrap();

    // Recomposed note has both occurrences again
    let note_restored = fs::read_to_string(seg_dir.join("note_transcript.md")).unwrap();
    assert!(note_restored.contains("First Occ"));
    assert!(note_restored.contains("Second Occ"));
}

fn import_csv(journal: &Path, csv: &str, timestamp: &str) -> (i32, String) {
    let (_scan, seams) = null_seams(journal);
    let media = journal.join(format!("{timestamp}.csv"));
    fs::write(&media, csv).unwrap();
    let (run, _) = run_with_seams(
        RegistryDispatch {
            media,
            source: RegistrySource::Daylio,
            timestamp: timestamp.to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal,
        &seams,
    );
    (run.exit_code, run.stderr)
}

const FIRST_DAY: &str = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-07,April 7,Tuesday,09:15,good,work,First Occ,First body
";
const NEXT_DAY: &str = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-08,April 8,Wednesday,09:15,good,work,Next Occ,Next body
";

fn note_text(journal: &Path, day: &str) -> String {
    let segment = format!("chronicle/{day}/import.daylio/091500_300/note_transcript.md");
    fs::read_to_string(journal.join(segment)).unwrap_or_default()
}

#[test]
fn a_deleted_daylio_import_comes_back_from_its_file_and_holds_up_no_other() {
    let journal = test_journal();
    let root = journal.path();
    assert_eq!(import_csv(root, FIRST_DAY, "20260407_100000").0, 0);
    solstone_core_import::import_trash::Imports::new(
        &solstone_core_retention::NoIndex,
        &solstone_core_retention::made_from::NothingMade,
    )
    .trash(
        root,
        "20260407_100000",
        solstone_core_removals::Action::ImportDelete,
        solstone_core_removals::Surface::Cli,
    )
    .unwrap();
    assert_eq!(note_text(root, "20260407"), "");

    let again = import_csv(root, FIRST_DAY, "20260407_110000");
    assert_eq!(again.0, 0, "{}", again.1);
    assert_eq!(note_text(root, "20260407").matches("First body").count(), 1);
    let next = import_csv(root, NEXT_DAY, "20260408_100000");
    assert_eq!(next.0, 0, "{}", next.1);
    assert!(note_text(root, "20260408").contains("Next Occ"));
}

#[test]
fn a_whole_daylio_import_recovers_with_its_records() {
    let journal = test_journal();
    let root = journal.path();
    assert_eq!(import_csv(root, FIRST_DAY, "20260407_100000").0, 0);
    let note = note_text(root, "20260407");
    let records = || load_daylio_ledger(root).unwrap().occurrences.len();
    assert_eq!(records(), 1);
    let imports = solstone_core_import::import_trash::Imports::new(
        &solstone_core_retention::NoIndex,
        &solstone_core_retention::made_from::NothingMade,
    );
    let item = imports
        .trash(
            root,
            "20260407_100000",
            solstone_core_removals::Action::ImportDelete,
            solstone_core_removals::Surface::Cli,
        )
        .unwrap();
    assert_eq!(records(), 0);
    solstone_core_trash::attach(
        root,
        &[&imports],
        &item.id,
        solstone_core_removals::Action::Recover,
        solstone_core_removals::Surface::Cli,
    )
    .unwrap();
    assert_eq!(records(), 1);
    assert_eq!(note_text(root, "20260407"), note);
}

/// A move that stops part way: before any file moves, or once they all have and
/// nothing that names them is told yet.
struct Stops<'a> {
    kind: &'a dyn Kind,
    moves: bool,
    /// Stop once what refers to the item is written, not before.
    late: bool,
}

impl Kind for Stops<'_> {
    fn handles(&self, unit: &Unit) -> bool {
        self.kind.handles(unit)
    }
    fn hold<'h>(&'h self, journal: &Path, item: &Item) -> Result<Box<dyn Hold + 'h>, String> {
        if self.moves {
            self.kind.hold(journal, item)
        } else {
            Err("stopped".to_owned())
        }
    }
    fn refs(&self, journal: &Path, unit: &Unit) -> Vec<String> {
        self.kind.refs(journal, unit)
    }
    fn present(&self, journal: &Path, path: &str) -> bool {
        self.kind.present(journal, path)
    }
    fn current_paths(&self, journal: &Path, unit: &Unit, _: &[String]) -> Option<Vec<String>> {
        self.kind.current_paths(journal, unit, &[])
    }
    fn references(
        &self,
        journal: &Path,
        item: &Item,
        change: Change,
        files: &[String],
    ) -> Result<(), String> {
        if self.late {
            self.kind.references(journal, item, change, files)?;
        }
        Err("stopped".to_owned())
    }
}

/// Run `act` with every kind the trash holds, each one stopping.
fn stopping<T>(root: &Path, moves: bool, act: impl FnOnce(&[&dyn Kind]) -> T) -> T {
    stopping_at(root, moves, false, act)
}

fn stopping_at<T>(root: &Path, moves: bool, late: bool, act: impl FnOnce(&[&dyn Kind]) -> T) -> T {
    trash_kinds::with_kinds(root, |kinds| {
        let stops: Vec<Stops> = kinds
            .iter()
            .map(|&kind| Stops { kind, moves, late })
            .collect();
        let stops: Vec<&dyn Kind> = stops.iter().map(|kind| kind as &dyn Kind).collect();
        act(&stops)
    })
}

fn delete_import(root: &Path, id: &str) -> Result<String, TrashError> {
    solstone_core_import::import_trash::Imports::new(
        &solstone_core_retention::NoIndex,
        &solstone_core_retention::made_from::NothingMade,
    )
    .trash(root, id, Action::ImportDelete, Surface::Cli)
    .map(|item| item.id)
}

fn recover(root: &Path, kinds: &[&dyn Kind], id: &str) -> Result<Item, TrashError> {
    solstone_core_trash::attach(root, kinds, id, Action::Recover, Surface::Cli)
}

/// How many things are on their way into the trash or out of it.
fn moving(root: &Path) -> usize {
    solstone_core_trash::moving(root).unwrap().len()
}

/// Which of `words` the note of `segment` on 2026-04-07 holds.
fn words_in<const N: usize>(root: &Path, segment: &str, words: [&str; N]) -> [bool; N] {
    let note = format!("chronicle/20260407/import.daylio/{segment}/note_transcript.md");
    let note = fs::read_to_string(root.join(note)).unwrap_or_default();
    words.map(|word| note.contains(word))
}

/// An entry three minutes after [`FIRST_DAY`]'s, so in its note, and one at noon.
const SAME_NOTE_AND_NOON: &str = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-07,April 7,Tuesday,09:18,rad,coding,Second Occ,Second body
2026-04-07,April 7,Tuesday,12:00,rad,coding,Noon Occ,Noon body
";

/// Two imports with an entry each in one note, both deleted: the items, the
/// first import's then the second's.
fn two_deleted_imports_of_one_note(root: &Path) -> [String; 2] {
    assert_eq!(import_csv(root, FIRST_DAY, "20260407_100000").0, 0);
    assert_eq!(import_csv(root, SAME_NOTE_AND_NOON, "20260407_110000").0, 0);
    ["20260407_100000", "20260407_110000"].map(|id| delete_import(root, id).unwrap())
}

fn erase(root: &Path, id: &str) {
    trash_kinds::with_kinds(root, |kinds| {
        solstone_core_trash::erase(root, kinds, id, Action::Erase, Surface::Cli)
    })
    .unwrap();
}

const SHARED_NOTE: &str = "chronicle/20260407/import.daylio/091500_300";

/// What says a note is one, and its place in Daylio's stream.
fn note_records(root: &Path) -> [Option<Vec<u8>>; 2] {
    ["import_kind.json", "stream.json"].map(|name| fs::read(root.join(SHARED_NOTE).join(name)).ok())
}

/// How often 2026-04-07 was marked changed, and whether recovering `item` asked for it to be
/// thought about again.
fn day_queued(root: &Path, item: &str) -> (u64, bool) {
    let marker = solstone_core_journal_io::read_health_marker(
        root,
        "20260407",
        solstone_core_journal_io::HealthMarkerKind::Stream,
    );
    let marked = match marker.unwrap() {
        solstone_core_journal_io::HealthMarkerState::Versioned { marker, .. } => marker.generation,
        _ => 0,
    };
    let cause = format!("trash:recover:{item}");
    let asks = solstone_core_system::owner_ask::read(root).unwrap();
    let asked = asks
        .values()
        .any(|ask| ask.day == "20260407" && ask.cause.as_ref() == Some(&cause));
    (marked, asked)
}

/// The first import is back and nothing else is, and Daylio imports go on.
fn only_the_first_import_is_back(root: &Path) {
    let bodies = ["First body", "Second body"];
    assert_eq!(words_in(root, "091500_300", bodies), [true, false]);
    assert!(note_records(root).iter().all(Option::is_some));
    // Its own note, and no other place the erased import left.
    let noon = root.join("chronicle/20260407/import.daylio/120000_300");
    assert!(solstone_core_segment::owner_deleted(&noon).unwrap());
    assert_eq!(moving(root), 0);
    assert_eq!(load_daylio_ledger(root).unwrap().occurrences.len(), 1);
    let next = import_csv(root, NEXT_DAY, "20260408_100000");
    assert_eq!(next.0, 0, "{}", next.1);
}

#[test]
fn a_daylio_import_recovers_after_the_other_one_in_its_note_was_erased() {
    let journal = test_journal();
    let root = journal.path();
    let [first, second] = two_deleted_imports_of_one_note(root);
    erase(root, &second);
    trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &first)).unwrap();
    only_the_first_import_is_back(root);
}

#[test]
fn a_stopped_recovery_into_an_erased_daylio_note_is_finished_by_the_sweep() {
    let journal = test_journal();
    let root = journal.path();
    let [first, second] = two_deleted_imports_of_one_note(root);
    erase(root, &second);
    stopping(root, true, |kinds| recover(root, kinds, &first)).unwrap_err();
    assert_eq!(moving(root), 1);

    let swept = trash_kinds::sweep(root, jiff::Timestamp::now());
    assert_eq!(swept.failed, Vec::<String>::new());
    only_the_first_import_is_back(root);
}

/// The first import's only entry is in the note the other one took, so nothing else of it can mark
/// the day.
#[test]
fn a_daylio_recovery_queues_the_day_of_the_note_it_shares() {
    let journal = test_journal();
    let root = journal.path();
    let [first, second] = two_deleted_imports_of_one_note(root);
    erase(root, &second);
    let (marked, asked) = day_queued(root, &first);
    assert!(!asked);
    trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &first)).unwrap();
    assert_eq!(day_queued(root, &first), (marked + 1, true));
}

#[test]
fn a_daylio_recovery_stopped_before_its_day_was_queued_queues_it_on_the_next_try() {
    let journal = test_journal();
    let root = journal.path();
    let [first, second] = two_deleted_imports_of_one_note(root);
    erase(root, &second);
    // A folder where the day's marker goes, so the note is whole again and its day isn't marked.
    let marker = root.join("chronicle/20260407/health/stream.updated");
    let aside = root.join("marker");
    fs::rename(&marker, &aside).unwrap();
    fs::create_dir(&marker).unwrap();
    trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &first)).unwrap_err();
    assert!(note_records(root).iter().all(Option::is_some));
    assert_eq!(moving(root), 1);

    fs::remove_dir(&marker).unwrap();
    fs::rename(&aside, &marker).unwrap();
    let (marked, asked) = day_queued(root, &first);
    assert!(!asked);
    let swept = trash_kinds::sweep(root, jiff::Timestamp::now());
    assert_eq!(swept.failed, Vec::<String>::new());
    assert_eq!(day_queued(root, &first), (marked + 1, true));
    only_the_first_import_is_back(root);
}

#[test]
fn a_daylio_recovery_that_cannot_give_its_note_a_place_in_the_stream_is_tried_again() {
    let journal = test_journal();
    let root = journal.path();
    let [first, second] = two_deleted_imports_of_one_note(root);
    erase(root, &second);
    let stream = root.join("streams/import.daylio.json");
    let kept = fs::read(&stream).unwrap();
    fs::write(&stream, "{").unwrap();
    trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &first)).unwrap_err();
    assert_eq!(moving(root), 1);
    assert_eq!(words_in(root, "091500_300", ["First body"]), [true]);
    assert_eq!(note_records(root)[1], None);
    assert_ne!(import_csv(root, NEXT_DAY, "20260408_090000").0, 0);

    fs::write(&stream, kept).unwrap();
    let swept = trash_kinds::sweep(root, jiff::Timestamp::now());
    assert_eq!(swept.failed, Vec::<String>::new());
    only_the_first_import_is_back(root);
}

/// The first import with its entry back in the journal, and only a removal's marker where its note
/// was.
fn an_entry_back_without_its_note(root: &Path) {
    let [first, second] = two_deleted_imports_of_one_note(root);
    erase(root, &second);
    stopping(root, true, |kinds| recover(root, kinds, &first)).unwrap_err();
    assert_eq!(moving(root), 1);
}

fn recompose(root: &Path, segments: &[&str], timer: bool) -> Result<(), String> {
    let segments: Vec<String> = segments.iter().map(|&segment| segment.into()).collect();
    let notes = import_trash::Recompose {
        segments: &segments,
        returned: &[SHARED_NOTE.to_owned()],
        change: Change::Attached,
        replaced: &|_| Ok(None),
        timer,
    };
    solstone_core_import_sources::daylio::recompose_daylio_segments(root, &notes)
}

#[test]
fn an_unreadable_daylio_entry_stops_a_returned_note_with_its_marker_in_place() {
    let journal = test_journal();
    let root = journal.path();
    an_entry_back_without_its_note(root);
    let damaged = root.join("config/daylio-imports/entries/ab_0.json");
    fs::write(&damaged, "{").unwrap();
    recompose(root, &[SHARED_NOTE], true).unwrap_err();
    assert!(solstone_core_segment::owner_deleted(&root.join(SHARED_NOTE)).unwrap());
    assert!(!root.join(SHARED_NOTE).join("note_transcript.md").exists());

    fs::remove_file(&damaged).unwrap();
    recompose(root, &[SHARED_NOTE], true).unwrap();
    assert_eq!(words_in(root, "091500_300", ["First body"]), [true]);
}

/// An entry can say where it belongs and still not be one that can be read. Its folder keeps the
/// marker, with nothing beside it, and the import's other note comes back.
#[test]
fn a_damaged_daylio_entry_leaves_its_marker_and_the_import_still_recovers() {
    a_damaged_entry_leaves_its_marker(|root, import| {
        trash_kinds::with_kinds(root, |kinds| recover(root, kinds, import)).unwrap();
    });
}

#[test]
fn a_damaged_daylio_entry_leaves_its_marker_when_the_timer_finishes_the_recovery() {
    a_damaged_entry_leaves_its_marker(|root, import| {
        stopping(root, true, |kinds| recover(root, kinds, import)).unwrap_err();
        let swept = trash_kinds::sweep(root, jiff::Timestamp::now());
        assert_eq!(swept.failed, Vec::<String>::new());
    });
}

fn a_damaged_entry_leaves_its_marker(recover_import: impl Fn(&Path, &str)) {
    let journal = test_journal();
    let root = journal.path();
    let first =
        format!("{FIRST_DAY}2026-04-07,April 7,Tuesday,12:00,good,work,Noon Occ,First noon\n");
    assert_eq!(import_csv(root, &first, "20260407_100000").0, 0);
    let second = SAME_NOTE_AND_NOON.replace("12:00", "12:03");
    assert_eq!(import_csv(root, &second, "20260407_110000").0, 0);
    let [first, second] =
        ["20260407_100000", "20260407_110000"].map(|id| delete_import(root, id).unwrap());
    erase(root, &second);

    let entries = Path::new("config/daylio-imports/entries");
    let held = root.join(".trash").join(&first).join("files").join(entries);
    let entry = fs::read_dir(&held)
        .unwrap()
        .map(|entry| entry.unwrap())
        .find(|entry| {
            let text = fs::read_to_string(entry.path()).unwrap();
            text.contains("091500_300")
        })
        .unwrap();
    let damaged = r#"{"day":"20260407","segment":"091500_300","import_id":"20260407_100000"}"#;
    fs::write(entry.path(), damaged).unwrap();

    recover_import(root, &first);
    assert_eq!(moving(root), 0);
    let back = fs::read_to_string(root.join(entries).join(entry.file_name())).unwrap();
    assert_eq!(back, damaged);
    let folder = root.join(SHARED_NOTE);
    assert!(solstone_core_segment::owner_deleted(&folder).unwrap());
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
    let noon = ["First noon", "Noon body"];
    assert_eq!(words_in(root, "120000_300", noon), [true, false]);
    for name in ["import_kind.json", "stream.json"] {
        let noon = root.join("chronicle/20260407/import.daylio/120000_300");
        assert!(noon.join(name).is_file(), "{name}");
    }
}

/// A third entry in [`SHARED_NOTE`].
const SAME_NOTE_AGAIN: &str = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-07,April 7,Tuesday,09:19,meh,reading,Third Occ,Third body
";
const BODIES: [&str; 3] = ["First body", "Second body", "Third body"];

/// Damage the entry under `folder` that holds `words`, leaving where it belongs. Says which file it
/// is and what it held.
fn damage_entry(folder: &Path, words: &str) -> (PathBuf, String) {
    let (path, whole) = fs::read_dir(folder.join("config/daylio-imports/entries"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .map(|path| (path.clone(), fs::read_to_string(path).unwrap()))
        .find(|(_, text)| text.contains(words))
        .unwrap();
    let mut entry: serde_json::Value = serde_json::from_str(&whole).unwrap();
    entry
        .as_object_mut()
        .unwrap()
        .retain(|key, _| ["day", "segment", "import_id"].contains(&key.as_str()));
    fs::write(&path, entry.to_string()).unwrap();
    (path, whole)
}

/// Every file in a note's folder and the folders in it.
fn note_files(root: &Path, note: &str) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut folders = vec![root.join(note)];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                files.insert(path.clone(), fs::read(path).unwrap());
            }
        }
    }
    files
}

/// Writing the note again without any one of them would lose the damaged entry's words, whoever's
/// it is. Nothing starts to move, so nothing waits for it, and deleting the note is the way on.
#[test]
fn no_import_in_a_note_with_a_damaged_entry_is_deleted_until_the_note_is() {
    let journal = test_journal();
    let root = journal.path();
    let imports = ["20260407_100000", "20260407_110000", "20260407_120000"];
    for (csv, id) in [FIRST_DAY, SAME_NOTE_AND_NOON, SAME_NOTE_AGAIN]
        .iter()
        .zip(imports)
    {
        assert_eq!(import_csv(root, csv, id).0, 0);
    }
    damage_entry(root, "Second body");
    let before = (note_files(root, SHARED_NOTE), entries(root));
    for id in imports {
        let refused = delete_import(root, id).unwrap_err();
        assert_eq!(
            import_trash::failure_key(&refused),
            "note_unreadable",
            "{refused}"
        );
        assert_eq!(moving(root), 0);
        assert!(solstone_core_trash::list(root).unwrap().is_empty());
        assert!(root.join("imports").join(id).join("import.json").is_file());
        assert!(
            (note_files(root, SHARED_NOTE), entries(root)) == before,
            "{id}"
        );
    }

    let note = delete_notes(root, "09:10", "09:20", 1);
    for id in imports {
        delete_import(root, id).unwrap();
    }
    assert_eq!(moving(root), 0);
    let again = import_csv(root, FIRST_DAY, "20260408_100000");
    assert_eq!(again.0, 0, "{}", again.1);
    assert_eq!(words_in(root, "091500_300", BODIES), [true, false, false]);

    // The words are still in the note that was deleted, as they were.
    trash_kinds::with_kinds(root, |kinds| recover_stretch(root, kinds, &note)).unwrap();
    assert_eq!(words_in(root, "091500_300", BODIES), [true; 3]);
}

#[test]
fn a_damaged_daylio_entry_in_another_note_holds_no_import_here() {
    let journal = test_journal();
    let root = journal.path();
    assert_eq!(import_csv(root, FIRST_DAY, "20260407_100000").0, 0);
    assert_eq!(import_csv(root, SAME_NOTE_AND_NOON, "20260407_110000").0, 0);
    let noon = "chronicle/20260407/import.daylio/120000_300";
    let (damaged, whole) = damage_entry(root, "Noon body");
    let before = note_files(root, noon);

    let first = delete_import(root, "20260407_100000").unwrap();
    assert_eq!(words_in(root, "091500_300", BODIES), [false, true, false]);
    trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &first)).unwrap();
    assert_eq!(words_in(root, "091500_300", BODIES), [true, true, false]);
    assert!(note_files(root, noon) == before);
    assert_eq!(moving(root), 0);

    fs::write(damaged, whole).unwrap();
    let next = import_csv(root, NEXT_DAY, "20260408_100000");
    assert_eq!(next.0, 0, "{}", next.1);
}

/// Whether search has been told to read `note` again.
fn search_was_told(root: &Path, note: &str) -> bool {
    let note = note.strip_prefix("chronicle/").unwrap();
    fs::read_dir(root.join("indexer/todo"))
        .into_iter()
        .flatten()
        .filter_map(|told| fs::read_to_string(told.unwrap().path()).ok())
        .any(|told| told.contains(note))
}

/// A recovered import's words go in beside the ones only the note has, which stay as they are.
/// `placed` says whether the damaged entry still tells which note that is.
fn a_recovery_adds_to_the_note(placed: bool) {
    let journal = test_journal();
    let root = journal.path();
    assert_eq!(import_csv(root, FIRST_DAY, "20260407_100000").0, 0);
    assert_eq!(import_csv(root, SAME_NOTE_AND_NOON, "20260407_110000").0, 0);
    let both = note_text(root, "20260407");
    let first = delete_import(root, "20260407_100000").unwrap();
    let kept = note_text(root, "20260407");
    assert_eq!(words_in(root, "091500_300", BODIES), [false, true, false]);
    let (damaged, whole) = damage_entry(root, "Second body");
    if !placed {
        fs::write(&damaged, "{").unwrap();
    }

    let _ = fs::remove_dir_all(root.join("indexer/todo"));
    assert!(!search_was_told(root, SHARED_NOTE));
    trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &first)).unwrap();
    assert!(search_was_told(root, SHARED_NOTE));
    let note = note_text(root, "20260407");
    assert!(note.starts_with(kept.trim_end()), "{note}");
    assert_eq!(note.matches("First body").count(), 1);
    assert_eq!(note.len(), both.len());
    assert_eq!(moving(root), 0);

    // Nothing of the recovery is left to hold up an import, and the next time the note can be
    // written from every entry, it is.
    fs::write(&damaged, whole).unwrap();
    let next = import_csv(root, NEXT_DAY, "20260408_100000");
    assert_eq!(next.0, 0, "{}", next.1);
    let first = delete_import(root, "20260407_100000").unwrap();
    assert_eq!(note_text(root, "20260407"), kept);
    trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &first)).unwrap();
    assert_eq!(note_text(root, "20260407"), both);
}

#[test]
fn a_daylio_import_recovers_into_a_note_with_a_damaged_entry_and_takes_no_words_out() {
    a_recovery_adds_to_the_note(true);
}

#[test]
fn a_daylio_import_recovers_beside_an_entry_that_cannot_be_placed() {
    a_recovery_adds_to_the_note(false);
}

/// An entry in [`SHARED_NOTE`] even with nothing else there: a note starts at its first entry.
const SAME_MINUTE: &str = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-07,April 7,Tuesday,09:15,rad,coding,Second Occ,Second body
";

/// The note a recovered import had to itself comes back over the one a newer import wrote in its
/// place. Whichever entry was damaged meanwhile, the note then has both.
#[test]
fn a_recovered_daylio_note_keeps_the_words_of_the_one_it_replaces() {
    for damaged in ["First body", "Second body"] {
        let journal = test_journal();
        let root = journal.path();
        assert_eq!(import_csv(root, FIRST_DAY, "20260407_100000").0, 0);
        let first = delete_import(root, "20260407_100000").unwrap();
        assert_eq!(import_csv(root, SAME_MINUTE, "20260407_110000").0, 0);
        let held = root.join(".trash").join(&first).join("files");
        damage_entry(if damaged == "First body" { &held } else { root }, damaged);

        // A stop once the files are back, another once the note is written, then the timer.
        stopping(root, true, |kinds| recover(root, kinds, &first)).unwrap_err();
        let now = jiff::Timestamp::now();
        let swept = stopping_at(root, true, true, |kinds| {
            solstone_core_trash::sweep(root, kinds, now)
        });
        assert_eq!(swept.failed.len(), 1, "{damaged}");
        let written = note_files(root, SHARED_NOTE);
        // Nothing leaves the note while it waits, so no words put back were deleted since.
        delete_import(root, "20260407_110000").unwrap_err();
        assert_eq!(trash_kinds::sweep(root, now).failed, Vec::<String>::new());
        assert_eq!(moving(root), 0);
        assert!(note_files(root, SHARED_NOTE) == written, "{damaged}");
        let note = note_text(root, "20260407");
        for words in ["First body", "Second body"] {
            assert_eq!(note.matches(words).count(), 1, "{damaged}: {note}");
        }
        assert!(note_records(root).iter().all(Option::is_some));
    }
}

/// Entries that can't be listed are not none.
#[test]
fn a_daylio_note_stays_when_the_entries_cannot_be_listed() {
    let journal = test_journal();
    let root = journal.path();
    assert_eq!(import_csv(root, FIRST_DAY, "20260407_100000").0, 0);
    let before = note_files(root, SHARED_NOTE);
    let entries = root.join("config/daylio-imports/entries");
    fs::remove_dir_all(&entries).unwrap();
    fs::write(&entries, "not a folder").unwrap();
    recompose(root, &[SHARED_NOTE], false).unwrap_err();
    assert!(note_files(root, SHARED_NOTE) == before);
}

/// A note that went whole and came back whole has the words of an entry damaged on the way.
#[test]
fn a_whole_daylio_note_comes_back_with_the_words_of_an_entry_damaged_in_the_trash() {
    let journal = test_journal();
    let root = journal.path();
    assert_eq!(import_csv(root, SAME_NOTE_AND_NOON, "20260407_110000").0, 0);
    // On its own, the note starts at its first entry.
    let alone = "chronicle/20260407/import.daylio/091800_300";
    let before = note_files(root, alone);
    let import = delete_import(root, "20260407_110000").unwrap();
    damage_entry(
        &root.join(".trash").join(&import).join("files"),
        "Second body",
    );

    trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &import)).unwrap();
    assert!(note_files(root, alone) == before);
    assert_eq!(words_in(root, "120000_300", ["Noon body"]), [true]);
    assert_eq!(moving(root), 0);
}

/// The delete was decided before the damage, so it waits, and the note still has every word.
#[test]
fn a_stopped_daylio_delete_waits_for_an_entry_damaged_since() {
    let journal = test_journal();
    let root = journal.path();
    assert_eq!(import_csv(root, FIRST_DAY, "20260407_100000").0, 0);
    assert_eq!(import_csv(root, SAME_NOTE_AND_NOON, "20260407_110000").0, 0);
    let unit = Unit::Import {
        source: "daylio".to_owned(),
        id: "20260407_100000".to_owned(),
    };
    let paths = import_trash::import_things(root, "20260407_100000")
        .unwrap()
        .paths();
    stopping(root, true, |kinds| {
        let kind = *kinds.iter().find(|kind| kind.handles(&unit)).unwrap();
        let (action, surface) = (Action::ImportDelete, Surface::Cli);
        solstone_core_trash::detach(root, kind, unit.clone(), action, surface, paths)
    })
    .unwrap_err();
    let before = note_files(root, SHARED_NOTE);
    let (damaged, whole) = damage_entry(root, "Second body");
    let now = jiff::Timestamp::now();
    // On the timer, and for anything else that finishes what stopped.
    let swept = trash_kinds::sweep(root, now);
    assert_eq!(swept.failed.len(), 1);
    let swept = trash_kinds::with_kinds(root, |kinds| solstone_core_trash::sweep(root, kinds, now));
    assert_eq!(swept.failed.len(), 1);
    assert_eq!(moving(root), 1);
    assert!(note_files(root, SHARED_NOTE) == before);

    fs::write(damaged, whole).unwrap();
    assert_eq!(trash_kinds::sweep(root, now).failed, Vec::<String>::new());
    assert_eq!(moving(root), 0);
    assert_eq!(words_in(root, "091500_300", BODIES), [false, true, false]);
    let next = import_csv(root, NEXT_DAY, "20260408_100000");
    assert_eq!(next.0, 0, "{}", next.1);
}

#[test]
fn a_daylio_import_recovers_into_a_note_deleted_and_erased_on_its_own() {
    let journal = test_journal();
    let root = journal.path();
    assert_eq!(import_csv(root, FIRST_DAY, "20260407_100000").0, 0);
    assert_eq!(import_csv(root, SAME_NOTE_AND_NOON, "20260407_110000").0, 0);
    let first = delete_import(root, "20260407_100000").unwrap();
    let stretch = delete_notes(root, "09:10", "09:20", 1);
    let note = &solstone_core_trash::stretch_members(root, &stretch).unwrap()[0];
    assert!(matches!(note.unit, Unit::Segment { .. }));
    erase(root, &note.id);

    trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &first)).unwrap();
    let bodies = ["First body", "Second body"];
    assert_eq!(words_in(root, "091500_300", bodies), [true, false]);
    assert!(note_records(root).iter().all(Option::is_some));
    assert_eq!(words_in(root, "120000_300", ["Noon body"]), [true]);
    assert_eq!(moving(root), 0);
    let next = import_csv(root, NEXT_DAY, "20260408_100000");
    assert_eq!(next.0, 0, "{}", next.1);
}

#[test]
fn a_recovered_daylio_import_gives_a_note_without_its_kind_one() {
    let journal = test_journal();
    let root = journal.path();
    let (id, _, _) = two_imports_sharing_a_segment(root);
    fs::remove_file(root.join(SHARED_NOTE).join("import_kind.json")).unwrap();
    let item = delete_import(root, &id).unwrap();
    assert!(note_records(root)[0].is_none());
    trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &item)).unwrap();
    assert!(note_records(root).iter().all(Option::is_some));
}

#[test]
fn a_returned_daylio_note_with_something_beside_its_marker_changes_no_note() {
    let journal = test_journal();
    let root = journal.path();
    assert_eq!(import_csv(root, NEXT_DAY, "20260408_100000").0, 0);
    an_entry_back_without_its_note(root);
    let beside = root.join(SHARED_NOTE).join("audio.flac");
    fs::write(&beside, "left").unwrap();
    let live = "chronicle/20260408/import.daylio/091500_300";
    let note = root.join(live).join("note_transcript.md");
    fs::write(&note, "as it was").unwrap();
    recompose(root, &[live, SHARED_NOTE], true).unwrap_err();
    assert_eq!(fs::read_to_string(&note).unwrap(), "as it was");
    assert!(beside.exists());
    assert!(!root.join(SHARED_NOTE).join("note_transcript.md").exists());
}

#[test]
fn a_daylio_import_back_in_a_live_note_changes_only_its_words() {
    let journal = test_journal();
    let root = journal.path();
    let (id, _, note) = two_imports_sharing_a_segment(root);
    // As an earlier version wrote it.
    fs::write(root.join(SHARED_NOTE).join("import_kind.json"), "{}").unwrap();
    let records = note_records(root);
    assert!(records.iter().all(Option::is_some));
    let bodies = ["First body", "Second body"];
    let item = delete_import(root, &id).unwrap();
    assert_eq!(words_in(root, "091500_300", bodies), [false, true]);
    trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &item)).unwrap();
    assert_eq!(note_text(root, "20260407"), note);
    assert_eq!(note_records(root), records);
}

#[test]
fn erasing_a_daylio_import_leaves_the_note_it_only_shares() {
    let journal = test_journal();
    let root = journal.path();
    let (id, _, _) = two_imports_sharing_a_segment(root);
    let item = delete_import(root, &id).unwrap();
    let (note, records) = (note_text(root, "20260407"), note_records(root));
    assert!(note.contains("Second body"));
    assert!(records.iter().all(Option::is_some));
    // What the owner said of something in that note.
    solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
    let activity = serde_json::json!({
        "id": "walk",
        "title": "Walk",
        "activity": "walk",
        "segments": ["091500_300"],
        "media_corrections": [{
            "key": {
                "day": "20260407",
                "stream": "import.daylio",
                "segment": "091500_300",
                "artifact_selector": "photo.jpg",
            },
            "action": "pinned",
            "timestamp": "2026-04-07T10:00:00Z",
        }],
    });
    let activities = root.join("facets/work/activities/20260407.jsonl");
    fs::create_dir_all(activities.parent().unwrap()).unwrap();
    fs::write(&activities, format!("{activity}\n")).unwrap();
    erase(root, &item);
    let kept = fs::read_to_string(&activities).unwrap();
    assert!(kept.contains("photo.jpg"), "{kept}");
    assert_eq!(note_text(root, "20260407"), note);
    assert_eq!(note_records(root), records);
}

#[test]
fn a_daylio_import_waits_for_the_other_one_in_its_note_still_in_the_trash() {
    let journal = test_journal();
    let root = journal.path();
    let [first, second] = two_deleted_imports_of_one_note(root);
    let bodies = ["First body", "Second body"];
    let back = |id: &str| trash_kinds::with_kinds(root, |kinds| recover(root, kinds, id));
    assert!(matches!(back(&first), Err(TrashError::Held(_))));
    assert_eq!(moving(root), 0);
    assert_eq!(words_in(root, "091500_300", bodies), [false, false]);
    back(&second).unwrap();
    assert_eq!(words_in(root, "091500_300", bodies), [false, true]);
    back(&first).unwrap();
    assert_eq!(words_in(root, "091500_300", bodies), [true, true]);
}

#[test]
fn a_recovered_daylio_import_joins_what_a_newer_import_put_in_its_note() {
    let journal = test_journal();
    let root = journal.path();
    let [first, second] = two_deleted_imports_of_one_note(root);
    erase(root, &second);
    // The same entry again, and another in the same note.
    let newer = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-07,April 7,Tuesday,09:15,good,work,First Occ,First body
2026-04-07,April 7,Tuesday,09:19,good,work,Newer Occ,Newer body
";
    let again = import_csv(root, newer, "20260407_120000");
    assert_eq!(again.0, 0, "{}", again.1);
    trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &first)).unwrap();
    let note = note_text(root, "20260407");
    assert_eq!(
        ["First body", "Newer body", "Second body"].map(|body| note.matches(body).count()),
        [1, 1, 0]
    );
    assert_eq!(moving(root), 0);
}

/// Five entries on one day, each in a note of its own.
const FIVE_NOTES: &str = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-07,April 7,Tuesday,09:15,good,work,One,Body one
2026-04-07,April 7,Tuesday,12:00,good,work,Two,Body two
2026-04-07,April 7,Tuesday,15:15,good,work,Three,Body three
2026-04-07,April 7,Tuesday,18:00,good,work,Four,Body four
2026-04-07,April 7,Tuesday,21:00,good,work,Five,Body five
";

/// Which of [`FIVE_NOTES`] are in the journal, each in its own place.
fn five_notes(root: &Path) -> [bool; 5] {
    [
        ("091500_300", "Body one"),
        ("120000_300", "Body two"),
        ("151500_300", "Body three"),
        ("180000_300", "Body four"),
        ("210000_300", "Body five"),
    ]
    .map(|(segment, body)| words_in(root, segment, [body]) == [true])
}

/// Delete a stretch of 2026-04-07 that holds `notes` notes, and say its id.
fn delete_notes(root: &Path, from: &str, to: &str, notes: usize) -> String {
    let at = |time: &str| stretch_trash::parse_wall(&format!("2026-04-07T{time}")).unwrap();
    let outcome = stretch_trash::trash(root, at(from), at(to), Surface::Cli, false)
        .unwrap()
        .unwrap();
    assert_eq!((outcome.moved, outcome.refused.len()), (notes, 0));
    outcome.stretch.id
}

fn delete_two_notes(root: &Path, from: &str, to: &str) -> String {
    delete_notes(root, from, to, 2)
}

fn recover_stretch(
    root: &Path,
    kinds: &[&dyn Kind],
    stretch: &str,
) -> Result<Vec<Item>, TrashError> {
    let act = OperationId::fresh(jiff::Timestamp::now());
    solstone_core_trash::recover_stretch(root, kinds, stretch, Action::Recover, Surface::Cli, &act)
}

#[test]
fn a_stretch_of_daylio_notes_comes_back_whole() {
    let journal = test_journal();
    let root = journal.path();
    assert_eq!(import_csv(root, FIVE_NOTES, "20260407_100000").0, 0);
    let stretch = delete_two_notes(root, "09:10", "12:15");
    assert_eq!(five_notes(root), [false, false, true, true, true]);
    trash_kinds::with_kinds(root, |kinds| recover_stretch(root, kinds, &stretch)).unwrap();
    assert_eq!(five_notes(root), [true; 5]);
    assert_eq!(moving(root), 0);
    let next = import_csv(root, NEXT_DAY, "20260408_100000");
    assert_eq!(next.0, 0, "{}", next.1);
}

#[test]
fn a_stopped_recovery_of_a_daylio_stretch_is_finished_by_the_sweep_and_holds_others_until_then() {
    let journal = test_journal();
    let root = journal.path();
    assert_eq!(import_csv(root, FIVE_NOTES, "20260407_100000").0, 0);
    let stretch = delete_two_notes(root, "09:10", "12:15");
    stopping(root, false, |kinds| recover_stretch(root, kinds, &stretch)).unwrap_err();
    assert_eq!(moving(root), 2);

    // Nothing new of Daylio's starts while it is part way.
    assert_ne!(import_csv(root, NEXT_DAY, "20260408_100000").0, 0);
    assert!(matches!(
        delete_import(root, "20260407_100000"),
        Err(TrashError::Held(_))
    ));
    assert_eq!(five_notes(root), [false, false, true, true, true]);

    let swept = trash_kinds::sweep(root, jiff::Timestamp::now());
    assert_eq!(swept.failed, Vec::<String>::new());
    assert_eq!(five_notes(root), [true; 5]);
    assert_eq!(moving(root), 0);
    let next = import_csv(root, NEXT_DAY, "20260408_110000");
    assert_eq!(next.0, 0, "{}", next.1);
}

#[test]
fn two_stopped_recoveries_of_daylio_stretches_do_not_wait_for_each_other() {
    let journal = test_journal();
    let root = journal.path();
    assert_eq!(import_csv(root, FIVE_NOTES, "20260407_100000").0, 0);
    let stretches =
        [("09:10", "12:15"), ("15:10", "18:15")].map(|(from, to)| delete_two_notes(root, from, to));
    assert_eq!(five_notes(root), [false, false, false, false, true]);
    for stretch in &stretches {
        stopping(root, false, |kinds| recover_stretch(root, kinds, stretch)).unwrap_err();
    }
    assert_eq!(moving(root), 4);

    let swept = trash_kinds::sweep(root, jiff::Timestamp::now());
    assert_eq!(swept.failed, Vec::<String>::new());
    assert_eq!(five_notes(root), [true; 5]);
    assert_eq!(moving(root), 0);
}

#[test]
fn a_daylio_recovery_with_its_files_back_finishes_before_a_stretch_still_in_the_trash() {
    let journal = test_journal();
    let root = journal.path();
    assert_eq!(import_csv(root, FIVE_NOTES, "20260407_100000").0, 0);
    assert_eq!(import_csv(root, NEXT_DAY, "20260408_100000").0, 0);
    let stretch = delete_two_notes(root, "09:10", "12:15");
    let begun = delete_import(root, "20260408_100000").unwrap();
    stopping(root, true, |kinds| recover(root, kinds, &begun)).unwrap_err();
    stopping(root, false, |kinds| recover_stretch(root, kinds, &stretch)).unwrap_err();
    assert_eq!(moving(root), 3);

    // The one part way between the two places goes first.
    let members = solstone_core_trash::stretch_members(root, &stretch).unwrap();
    let ahead = trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &members[0].id));
    assert!(matches!(ahead, Err(TrashError::Held(_))));
    assert_eq!(five_notes(root), [false, false, true, true, true]);

    trash_kinds::sweep(root, jiff::Timestamp::now());
    let swept = trash_kinds::sweep(root, jiff::Timestamp::now());
    assert_eq!(swept.failed, Vec::<String>::new());
    assert_eq!(moving(root), 0);
    assert_eq!(five_notes(root), [true; 5]);
    assert!(note_text(root, "20260408").contains("Next body"));
}

/// Two stretches that hold the same notes, both recorded as recovering. The first stopped with the
/// removal's marker set aside for one of them, before that note itself moved.
#[test]
fn a_daylio_recovery_that_set_a_marker_aside_goes_before_another_of_the_same_note() {
    let journal = test_journal();
    let root = journal.path();
    let stretches = ["20260407_100000", "20260407_110000"].map(|id| {
        let run = import_csv(root, FIVE_NOTES, id);
        assert_eq!(run.0, 0, "{}", run.1);
        delete_two_notes(root, "09:10", "12:15")
    });
    let [first, second] = stretches.map(|stretch| {
        stopping(root, false, |kinds| recover_stretch(root, kinds, &stretch)).unwrap_err();
        let members = solstone_core_trash::stretch_members(root, &stretch).unwrap();
        let of_note = |item: &Item| item.paths.contains(&SHARED_NOTE.to_owned());
        members.into_iter().find(of_note).unwrap().id
    });
    assert_eq!(moving(root), 4);
    let aside = root
        .join(".trash")
        .join(&first)
        .join("displaced")
        .join(SHARED_NOTE);
    fs::create_dir_all(aside.parent().unwrap()).unwrap();
    fs::rename(root.join(SHARED_NOTE), aside).unwrap();

    let ahead = trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &second));
    assert!(matches!(ahead, Err(TrashError::Held(_))), "{ahead:?}");
    assert!(!root.join(SHARED_NOTE).exists());

    trash_kinds::sweep(root, jiff::Timestamp::now());
    let swept = trash_kinds::sweep(root, jiff::Timestamp::now());
    assert_eq!(swept.failed, Vec::<String>::new());
    assert_eq!(moving(root), 0);
    assert_eq!(five_notes(root), [true; 5]);
}

#[test]
fn a_daylio_stretch_waits_for_a_stopped_delete_and_both_finish() {
    let journal = test_journal();
    let root = journal.path();
    assert_eq!(import_csv(root, FIVE_NOTES, "20260407_100000").0, 0);
    assert_eq!(import_csv(root, NEXT_DAY, "20260408_100000").0, 0);
    let stretch = delete_two_notes(root, "09:10", "12:15");
    let unit = Unit::Import {
        source: "daylio".to_owned(),
        id: "20260408_100000".to_owned(),
    };
    let stopped = stopping(root, true, |kinds| {
        let kind = kinds.iter().find(|kind| kind.handles(&unit)).unwrap();
        let (act, by) = (Action::ImportDelete, Surface::Cli);
        // The kind says what the import holds when it moves.
        let named = vec!["imports/20260408_100000".to_owned()];
        solstone_core_trash::detach(root, *kind, unit.clone(), act, by, named)
    });
    assert!(matches!(stopped, Err(TrashError::Unfinished(_))));
    assert_eq!(note_text(root, "20260408"), "");

    trash_kinds::with_kinds(root, |kinds| recover_stretch(root, kinds, &stretch)).unwrap_err();
    assert_eq!(five_notes(root), [false, false, true, true, true]);
    assert_eq!(moving(root), 3);

    trash_kinds::sweep(root, jiff::Timestamp::now());
    let swept = trash_kinds::sweep(root, jiff::Timestamp::now());
    assert_eq!(swept.failed, Vec::<String>::new());
    assert_eq!(moving(root), 0);
    assert_eq!(five_notes(root), [true; 5]);
    assert_eq!(note_text(root, "20260408"), "");
}

const OPERATION: &str = "config/daylio-imports/operation.json";

/// Import `csv`, stopping once its notes are written and its entries aren't.
fn stopped_import(root: &Path, csv: &str, timestamp: &str) {
    set_daylio_crash_seam(Some(DaylioCrashSeam::AfterTranscriptsBeforeLedger));
    let run = import_csv(root, csv, timestamp);
    set_daylio_crash_seam(None);
    assert_ne!(run.0, 0);
    assert!(root.join(OPERATION).is_file());
}

/// An import of [`NEXT_DAY`] that stopped with its write recorded, and a stretch of two notes
/// recorded as recovering since, which waits for that write: the stretch's items.
fn a_recorded_write_and_a_waiting_stretch(root: &Path) -> Vec<Item> {
    assert_eq!(import_csv(root, FIVE_NOTES, "20260407_100000").0, 0);
    let stretch = delete_two_notes(root, "09:10", "12:15");
    stopped_import(root, NEXT_DAY, "20260408_100000");
    trash_kinds::with_kinds(root, |kinds| recover_stretch(root, kinds, &stretch)).unwrap_err();
    assert_eq!(moving(root), 2);
    assert_eq!(five_notes(root), [false, false, true, true, true]);
    solstone_core_trash::stretch_members(root, &stretch).unwrap()
}

#[test]
fn a_stopped_daylio_import_and_the_stretch_waiting_for_it_both_finish() {
    let journal = test_journal();
    let root = journal.path();
    a_recorded_write_and_a_waiting_stretch(root);

    let again = import_csv(root, NEXT_DAY, "20260408_100000");
    assert_eq!(again.0, 0, "{}", again.1);
    assert!(!root.join(OPERATION).exists());
    assert!(note_text(root, "20260408").contains("Next body"));
    // The stretch is still where it was: the import finished only its own write.
    assert_eq!(moving(root), 2);
    assert_eq!(five_notes(root), [false, false, true, true, true]);

    let swept = trash_kinds::sweep(root, jiff::Timestamp::now());
    assert_eq!(swept.failed, Vec::<String>::new());
    assert_eq!(moving(root), 0);
    assert_eq!(five_notes(root), [true; 5]);
    assert_eq!(load_daylio_ledger(root).unwrap().occurrences.len(), 6);
}

/// What the journal can still write in the folder of [`SHARED_NOTE`] once it's deleted.
const LATE_LINE: &str = "{\"tract\":\"observe\",\"event\":\"observed\",\"ts\":1798183904580,\
    \"segment\":\"091500_300\",\"day\":\"20260407\",\"stream\":\"import.daylio\",\"batch\":true}\n";

/// The write of an import that arrives where such a line stands is recorded first. It, and every
/// import after it, goes through once nothing but that line is in the way.
#[test]
fn a_late_line_about_a_deleted_daylio_note_holds_up_no_import() {
    let journal = test_journal();
    let root = journal.path();
    assert_eq!(import_csv(root, FIRST_DAY, "20260407_100000").0, 0);
    delete_import(root, "20260407_100000").unwrap();
    let log = root.join(SHARED_NOTE).join("events.jsonl");
    fs::write(&log, LATE_LINE).unwrap();
    let beside = root.join(SHARED_NOTE).join("audio.flac");
    fs::write(&beside, "left").unwrap();
    assert_ne!(import_csv(root, FIRST_DAY, "20260407_110000").0, 0);
    assert!(root.join(OPERATION).is_file());
    assert_ne!(import_csv(root, NEXT_DAY, "20260408_100000").0, 0);
    assert!(beside.exists());

    fs::remove_file(&beside).unwrap();
    let next = import_csv(root, NEXT_DAY, "20260408_110000");
    assert_eq!(next.0, 0, "{}", next.1);
    assert!(!root.join(OPERATION).exists());
    assert_eq!(note_text(root, "20260407").matches("First body").count(), 1);
    assert!(note_text(root, "20260408").contains("Next body"));
    assert_eq!(load_daylio_ledger(root).unwrap().occurrences.len(), 2);
    assert_eq!(fs::read_to_string(&log).unwrap(), LATE_LINE);
}

#[test]
fn a_recovered_daylio_note_comes_back_beside_a_late_line() {
    let journal = test_journal();
    let root = journal.path();
    an_entry_back_without_its_note(root);
    let log = root.join(SHARED_NOTE).join("events.jsonl");
    fs::write(&log, LATE_LINE).unwrap();
    recompose(root, &[SHARED_NOTE], true).unwrap();
    assert_eq!(words_in(root, "091500_300", ["First body"]), [true]);
    assert_eq!(fs::read_to_string(&log).unwrap(), LATE_LINE);
}

#[test]
fn a_new_daylio_import_waits_for_a_recorded_recovery_after_finishing_a_recorded_write() {
    let journal = test_journal();
    let root = journal.path();
    a_recorded_write_and_a_waiting_stretch(root);
    let later = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-09,April 9,Thursday,09:15,good,work,Later Occ,Later body
";
    // The first try finishes the recorded write, and then there is none.
    for _ in 0..2 {
        let new = import_csv(root, later, "20260409_100000");
        assert_ne!(new.0, 0);
        assert!(new.1.contains(TRASH_MOVING), "{}", new.1);
        assert!(!root.join(OPERATION).exists());
        assert_eq!(load_daylio_ledger(root).unwrap().occurrences.len(), 4);
        assert!(!root.join("chronicle/20260409").exists());
        assert!(!root.join("imports/20260409_100000").exists());
        assert_eq!(moving(root), 2);
    }
    let swept = trash_kinds::sweep(root, jiff::Timestamp::now());
    assert_eq!(swept.failed, Vec::<String>::new());
    let new = import_csv(root, later, "20260409_100000");
    assert_eq!(new.0, 0, "{}", new.1);
}

/// The recorded write waits, and nothing changes, once `change` has been made to the folder of one
/// of the stretch's items.
fn the_recorded_write_waits(change: impl FnOnce(&Path)) {
    let journal = test_journal();
    let root = journal.path();
    let items = a_recorded_write_and_a_waiting_stretch(root);
    change(&root.join(".trash").join(&items[0].id));
    let recorded = fs::read(root.join(OPERATION)).unwrap();
    let again = import_csv(root, NEXT_DAY, "20260408_100000");
    assert_ne!(again.0, 0);
    assert_eq!(fs::read(root.join(OPERATION)).unwrap(), recorded);
    assert_eq!(load_daylio_ledger(root).unwrap().occurrences.len(), 3);
    assert_eq!(five_notes(root), [false, false, true, true, true]);
}

#[test]
fn a_recorded_daylio_write_waits_for_a_recovery_with_a_file_already_back() {
    the_recorded_write_waits(|item| {
        let entries = item.join("files/config/daylio-imports/entries");
        let entry = fs::read_dir(entries).unwrap().next().unwrap().unwrap();
        fs::remove_file(entry.path()).unwrap();
    });
}

#[test]
fn a_recorded_daylio_write_waits_for_a_recovery_that_set_something_aside() {
    the_recorded_write_waits(|item| fs::create_dir(item.join("displaced")).unwrap());
}

#[test]
fn a_recorded_daylio_write_waits_for_a_delete() {
    the_recorded_write_waits(|item| {
        let record = fs::read_to_string(item.join("item.json")).unwrap();
        let mut record: serde_json::Value = serde_json::from_str(&record).unwrap();
        assert_eq!(record["state"], "attaching");
        record["state"] = "detaching".into();
        fs::write(item.join("item.json"), record.to_string()).unwrap();
    });
}

#[test]
fn a_recorded_daylio_write_waits_when_a_trash_record_cannot_be_read() {
    the_recorded_write_waits(|item| fs::write(item.join("item.json"), "{").unwrap());
}

/// Where Daylio's stream ends: its record, as saved, and the marker the record says is there.
fn stream_end(root: &Path) -> (Vec<u8>, serde_json::Value) {
    let record = fs::read(root.join("streams/import.daylio.json")).unwrap();
    let told: serde_json::Value = serde_json::from_slice(&record).unwrap();
    let mut marker = told["last_marker"].clone();
    marker["stream"] = "import.daylio".into();
    let last = [&told["last_day"], &told["last_segment"]].map(|part| part.as_str().unwrap());
    assert_eq!(last, ["20260407", "091500_300"]);
    (record, marker)
}

/// The recovered note is at the end of the stream, as the one it replaced was, and imports go on.
fn daylio_goes_on_after_its_last_note_came_back(root: &Path, end: &(Vec<u8>, serde_json::Value)) {
    assert_eq!(moving(root), 0);
    assert_eq!(&stream_end(root), end);
    let marker = fs::read(root.join(SHARED_NOTE).join("stream.json")).unwrap();
    let marker: serde_json::Value = serde_json::from_slice(&marker).unwrap();
    assert_eq!(marker, end.1);
    for day in ["09", "10"] {
        let later = NEXT_DAY.replace("04-08", &format!("04-{day}"));
        let next = import_csv(root, &later, &format!("202604{day}_100000"));
        assert_eq!(next.0, 0, "{}", next.1);
        assert!(note_text(root, &format!("202604{day}")).contains("Next Occ"));
    }
}

const NEWER_NOTE: &str = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-07,April 7,Tuesday,09:15,rad,coding,Second Occ,Second body
";

/// The newer import was deleted as well, so only its deletion marker is replaced.
#[test]
fn daylio_goes_on_after_a_note_came_back_over_a_deleted_newer_one() {
    for erased in [false, true] {
        let journal = test_journal();
        let root = journal.path();
        assert_eq!(import_csv(root, FIRST_DAY, "20260407_100000").0, 0);
        assert_eq!(import_csv(root, NEXT_DAY, "20260408_100000").0, 0);
        let first = delete_import(root, "20260407_100000").unwrap();
        assert_eq!(import_csv(root, NEWER_NOTE, "20260407_110000").0, 0);
        let end = stream_end(root);
        let second = delete_import(root, "20260407_110000").unwrap();
        if erased {
            erase(root, &second);
        }
        trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &first)).unwrap();
        daylio_goes_on_after_its_last_note_came_back(root, &end);
    }
}

/// A stop before the note has its place back, and one after.
#[test]
fn a_stopped_recovery_gives_the_last_daylio_note_its_place_when_it_is_finished() {
    for placed in [false, true] {
        let journal = test_journal();
        let root = journal.path();
        assert_eq!(import_csv(root, FIRST_DAY, "20260407_100000").0, 0);
        assert_eq!(import_csv(root, NEXT_DAY, "20260408_100000").0, 0);
        let first = delete_import(root, "20260407_100000").unwrap();
        assert_eq!(import_csv(root, NEWER_NOTE, "20260407_110000").0, 0);
        let end = stream_end(root);
        if placed {
            // A folder where the day's marker goes, so the day can't be marked.
            let marker = root.join("chronicle/20260407/health/stream.updated");
            let aside = root.join("marker");
            fs::rename(&marker, &aside).unwrap();
            fs::create_dir(&marker).unwrap();
            trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &first)).unwrap_err();
            fs::remove_dir(&marker).unwrap();
            fs::rename(&aside, &marker).unwrap();
        } else {
            stopping(root, true, |kinds| recover(root, kinds, &first)).unwrap_err();
        }
        assert_eq!(moving(root), 1);
        let swept = trash_kinds::sweep(root, jiff::Timestamp::now());
        assert_eq!(swept.failed, Vec::<String>::new());
        daylio_goes_on_after_its_last_note_came_back(root, &end);
    }
}

/// One of its notes replaces the last in the stream. The other one's folder was emptied by the
/// erase of an import that shared it, so it is added to the stream again.
#[test]
fn a_daylio_import_with_a_note_at_the_end_and_an_emptied_one_comes_back_whole() {
    let journal = test_journal();
    let root = journal.path();
    let first =
        format!("{FIRST_DAY}2026-04-07,April 7,Tuesday,12:00,good,work,Noon Occ,First noon\n");
    assert_eq!(import_csv(root, &first, "20260407_100000").0, 0);
    let (header, noon) = SAME_NOTE_AND_NOON.split_once('\n').unwrap();
    let noon = noon.lines().last().unwrap().replace("12:00", "12:03");
    let second = format!("{header}\n{noon}\n");
    assert_eq!(import_csv(root, &second, "20260407_110000").0, 0);
    let [first, second] =
        ["20260407_100000", "20260407_110000"].map(|id| delete_import(root, id).unwrap());
    erase(root, &second);
    assert_eq!(import_csv(root, NEWER_NOTE, "20260407_120000").0, 0);
    stream_end(root);

    trash_kinds::with_kinds(root, |kinds| recover(root, kinds, &first)).unwrap();
    assert_eq!(moving(root), 0);
    let noon = ["First noon", "Noon body"];
    assert_eq!(words_in(root, "120000_300", noon), [true, false]);
    let next = import_csv(root, NEXT_DAY, "20260408_100000");
    assert_eq!(next.0, 0, "{}", next.1);
}

/// Every file of Daylio's entries, by name.
fn entries(root: &Path) -> BTreeMap<String, String> {
    fs::read_dir(root.join("config/daylio-imports/entries"))
        .unwrap()
        .map(|entry| entry.unwrap())
        .map(|entry| {
            let text = fs::read_to_string(entry.path()).unwrap();
            (entry.file_name().into_string().unwrap(), text)
        })
        .collect()
}

/// Every file in the trash but its locks.
fn left_in_trash(root: &Path) -> Vec<String> {
    let mut left = Vec::new();
    let mut folders = vec![root.join(".trash")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap().map(|entry| entry.unwrap()) {
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                folders.push(path);
            } else if path.extension().is_none_or(|kind| kind != "lock") {
                left.push(path.strip_prefix(root).unwrap().display().to_string());
            }
        }
    }
    left.sort();
    left
}

/// A write recorded into a note, and a recovery of that note recorded after it, leave the note,
/// the entries and the trash as they would be had the import never stopped. `words` says whether the
/// note then has [`FIRST_DAY`]'s body and the newer one. `first` is the import the note was deleted
/// from.
fn a_recorded_write_and_a_recovery_of_the_same_note(first: &str, words: [bool; 2]) {
    let newer = NEWER_NOTE;
    let bodies = ["First body", "Second body"];
    let ends = [false, true].map(|stops| {
        let journal = test_journal();
        let root = journal.path();
        assert_eq!(import_csv(root, first, "20260407_100000").0, 0);
        assert_eq!(import_csv(root, NEXT_DAY, "20260408_100000").0, 0);
        let others = || {
            let noon = words_in(root, "120000_300", ["Noon body"]);
            (note_text(root, "20260408"), noon)
        };
        let (unrelated, before) = (others(), entries(root));
        let stretch = delete_notes(root, "09:10", "09:20", 1);
        assert_eq!(entries(root).len(), before.len() - 1);

        let back = || trash_kinds::with_kinds(root, |kinds| recover_stretch(root, kinds, &stretch));
        if stops {
            stopped_import(root, newer, "20260407_110000");
            back().unwrap_err();
            let again = import_csv(root, newer, "20260407_110000");
            assert_eq!(again.0, 0, "{}", again.1);
            assert_eq!(words_in(root, "091500_300", bodies), [false, true]);
        } else {
            assert_eq!(import_csv(root, newer, "20260407_110000").0, 0);
        }
        let end = stream_end(root);
        if stops {
            let swept = trash_kinds::sweep(root, jiff::Timestamp::now());
            assert_eq!(swept.failed, Vec::<String>::new());
        } else {
            back().unwrap();
        }
        assert_eq!(moving(root), 0);
        assert_eq!(words_in(root, "091500_300", bodies), words);
        assert_eq!(others(), unrelated);
        // Every entry is kept, whichever words the note has.
        let after = entries(root);
        assert_eq!(after.len(), before.len() + 1);
        assert!(
            before
                .iter()
                .all(|(name, text)| after.get(name) == Some(text))
        );
        let left = (note_text(root, "20260407"), after, left_in_trash(root));
        daylio_goes_on_after_its_last_note_came_back(root, &end);
        left
    });
    assert_eq!(ends[0], ends[1]);
    assert_eq!(ends[1].2, Vec::<String>::new());
}

/// The stretch took the whole import, whose notes are written again from every entry in them.
#[test]
fn a_recorded_daylio_write_and_a_recovered_import_share_their_note() {
    a_recorded_write_and_a_recovery_of_the_same_note(FIRST_DAY, [true, true]);
}

/// The stretch took one note of a larger import, and a recovered recording replaces what is at its
/// place.
#[test]
fn a_recovered_daylio_note_replaces_the_one_a_recorded_write_put_in_its_place() {
    let first =
        format!("{FIRST_DAY}2026-04-07,April 7,Tuesday,12:00,good,work,Noon Occ,Noon body\n");
    a_recorded_write_and_a_recovery_of_the_same_note(&first, [true, false]);
}

#[test]
fn a_daylio_import_whose_day_could_not_be_marked_finishes_before_the_next() {
    let journal = test_journal();
    let root = journal.path();
    // A folder where the day's marker goes, so writing the marker fails.
    let marker = root.join("chronicle/20260407/health/stream.updated");
    fs::create_dir_all(&marker).unwrap();
    assert_ne!(import_csv(root, FIRST_DAY, "20260407_100000").0, 0);
    let status = |id: &str| solstone_core_import::project_import_result(root, id).status;
    assert_ne!(
        status("20260407_100000"),
        solstone_core_import::ProjectionStatus::Success
    );

    fs::remove_dir(&marker).unwrap();
    let next = import_csv(root, NEXT_DAY, "20260408_100000");
    assert_eq!(next.0, 0, "{}", next.1);
    for id in ["20260407_100000", "20260408_100000"] {
        assert_eq!(
            status(id),
            solstone_core_import::ProjectionStatus::Success,
            "{id}"
        );
    }
    assert_eq!(note_text(root, "20260407").matches("First body").count(), 1);
    assert!(note_text(root, "20260408").contains("Next Occ"));
}

// Waits out the source lock's two seconds for each refusal, so it runs in the
// full gate.
#[cfg(feature = "full-tests")]
#[test]
fn daylio_removals_wait_for_a_publisher_holding_the_source_lock() {
    let journal = test_journal();
    let (id1, seg_dir, note_before) = two_imports_sharing_a_segment(journal.path());
    let imports = solstone_core_import::import_trash::Imports::new(
        &solstone_core_retention::NoIndex,
        &solstone_core_retention::made_from::NothingMade,
    );
    // A confirmed publisher may still be writing this ledger. Neither removal
    // path may detach part of its state until it releases the source lock.
    let root = journal.path();
    std::thread::scope(|scope| {
        let (acquired, held) = std::sync::mpsc::channel();
        let (release, released) = std::sync::mpsc::channel::<()>();
        scope.spawn(move || {
            let _source = crate::daylio_entries::daylio_lock(root).unwrap();
            acquired.send(()).unwrap();
            let _ = released.recv();
        });
        held.recv().unwrap();
        let removal = imports.trash(
            root,
            &id1,
            solstone_core_removals::Action::ImportDelete,
            solstone_core_removals::Surface::Cli,
        );
        assert!(matches!(
            removal,
            Err(solstone_core_trash::TrashError::Held(_))
        ));
        let target = solstone_core_retention::Target {
            day: "20260407".to_owned(),
            stream: "import.daylio".to_owned(),
            dir: "091500_300".to_owned(),
        };
        let unit = solstone_core_removals::Unit::Segment {
            day: target.day.clone(),
            stream: target.stream.clone(),
            segment: target.dir.clone(),
        };
        let recordings = solstone_core_retention::recording_trash::Recordings::new(
            &solstone_core_retention::NoIndex,
            &solstone_core_retention::made_from::NothingMade,
        );
        let removal = recordings.trash(
            root,
            &target,
            unit,
            solstone_core_removals::Action::SegmentDelete,
            solstone_core_removals::Surface::Cli,
        );
        assert!(matches!(
            removal,
            Err(solstone_core_trash::TrashError::Held(_))
        ));
        drop(release);
    });
    assert_eq!(
        fs::read_to_string(seg_dir.join("note_transcript.md")).unwrap(),
        note_before
    );
}

#[test]
fn daylio_same_minute_candidates_roundtrip_production_review_controls() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());

    // Initial import: two occurrences at 09:15 with different notes
    let media1 = journal.path().join("existing.csv");
    fs::write(
        &media1,
        "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-07,April 7,Tuesday,09:15,good,work,Morning Standup,Discussed backend architecture
2026-04-07,April 7,Tuesday,09:15,rad,design,Design Review,Approved frontend layout
",
    )
    .unwrap();

    let (run1, _) = run_with_seams(
        RegistryDispatch {
            media: media1,
            source: RegistrySource::Daylio,
            timestamp: "20260407_100000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run1.exit_code, 0);

    let ledger = load_daylio_ledger(journal.path()).unwrap();
    assert_eq!(ledger.occurrences.len(), 2);
    let id_a = ledger.occurrences[0].id.clone();
    let id_b = ledger.occurrences[1].id.clone();

    // Incoming file has a note at 09:15 that conflicts
    let media2 = journal.path().join("incoming.csv");
    fs::write(
        &media2,
        "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-07,April 7,Tuesday,09:15,great,coding,Sprint Update,Shipped compiler fix
",
    )
    .unwrap();

    // 1. Dry run preview without choices -> conflicts on row.1
    let (preview_run, _) = run_with_seams(
        RegistryDispatch {
            media: media2.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_110000".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(preview_run.exit_code, 0);
    let size: serde_json::Value = serde_json::from_str(&preview_run.stdout).unwrap();
    assert_eq!(size["ready"], false); // blocked by unresolved conflict

    let bulk_choices = size["bulk_choices"].as_array().expect("bulk_choices array");
    let row_choice = bulk_choices
        .iter()
        .find(|c| c["key"] == "row.1")
        .expect("row.1 choice");
    let options = row_choice["options"].as_array().expect("options array");

    let keep_a = options
        .iter()
        .find(|o| o["value"] == format!("keep:{id_a}"))
        .expect("keep A");
    let keep_b = options
        .iter()
        .find(|o| o["value"] == format!("keep:{id_b}"))
        .expect("keep B");
    let edit_a = options
        .iter()
        .find(|o| o["value"] == format!("edit:{id_a}"))
        .expect("edit A");
    let edit_b = options
        .iter()
        .find(|o| o["value"] == format!("edit:{id_b}"))
        .expect("edit B");

    // Option samples use target.prior, so labels differ!
    assert_ne!(keep_a["label"], keep_b["label"]);
    assert_ne!(edit_a["label"], edit_b["label"]);

    // 2. Select edit:id_a
    let mut sel_a = BTreeMap::new();
    sel_a.insert("row.1".to_owned(), format!("edit:{id_a}"));

    let (preview_a, _) = run_with_seams(
        RegistryDispatch {
            media: media2.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_110000".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel_a.clone(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(preview_a.exit_code, 0);
    let size_a: serde_json::Value = serde_json::from_str(&preview_a.stdout).unwrap();
    assert_eq!(size_a["ready"], true);
    assert_eq!(size_a["entries"], 0); // 0 new, 1 edit
    assert_eq!(size_a["recordings"], 1);

    // 3. Publish with that selection: target A updated, target B untouched
    let (run_publish, _) = run_with_seams(
        RegistryDispatch {
            media: media2,
            source: RegistrySource::Daylio,
            timestamp: "20260407_110000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel_a,
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run_publish.exit_code, 0);

    let next_ledger = load_daylio_ledger(journal.path()).unwrap();
    let occ_a = next_ledger
        .occurrences
        .iter()
        .find(|o| o.id == id_a)
        .expect("occ A");
    let occ_b = next_ledger
        .occurrences
        .iter()
        .find(|o| o.id == id_b)
        .expect("occ B");

    assert_eq!(occ_a.edit_lineage.len(), 1);
    assert_eq!(occ_b.edit_lineage.len(), 0);

    let note_text = fs::read_to_string(
        journal
            .path()
            .join("chronicle/20260407/import.daylio/091500_300/note_transcript.md"),
    )
    .unwrap();
    assert!(note_text.contains("Shipped compiler fix"));
}

#[test]
fn daylio_negative_cases_and_refusals() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());
    let media = journal.path().join("daylio.csv");
    fs::write(&media, MODERN_CSV).unwrap();

    // 1. Invalid target choice returns selection error and writes nothing
    let mut bad_sel = BTreeMap::new();
    bad_sel.insert("row.1".to_owned(), "edit:nonexistent_id".to_owned());
    let (bad_run, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: bad_sel,
        },
        journal.path(),
        &seams,
    );
    assert_ne!(bad_run.exit_code, 0);
    assert!(
        load_daylio_ledger(journal.path())
            .unwrap()
            .occurrences
            .is_empty()
    );

    // 2. Omit row.1: row.1 is not published
    let mut omit_sel = BTreeMap::new();
    omit_sel.insert("row.1".to_owned(), "omit".to_owned());
    let (omit_run, _sel_id) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: omit_sel,
        },
        journal.path(),
        &seams,
    );
    assert_eq!(omit_run.exit_code, 0);
    let ledger = load_daylio_ledger(journal.path()).unwrap();
    assert_eq!(ledger.occurrences.len(), 1); // only row 2 was published

    // 3. Stale token / window hash mismatch writes nothing
    let bound_id = "20260410_120000";
    let import_dir = journal.path().join("imports").join(bound_id);
    fs::create_dir_all(&import_dir).unwrap();
    let staged_media = import_dir.join("stale.csv");
    fs::write(
        &staged_media,
        "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-10,April 10,Friday,09:15,good,work,Unique Standup,Different note
",
    )
    .unwrap();

    let digest = solstone_core_import::snapshot::fingerprint(&staged_media).unwrap();
    let mut meta = serde_json::Map::new();
    meta.insert("import_id".into(), serde_json::json!(bound_id));
    meta.insert("source_hint".into(), serde_json::json!("daylio"));
    meta.insert("confirmation_required".into(), serde_json::json!(true));
    meta.insert(
        "preview".into(),
        serde_json::json!({
            "token": "valid_token_123",
            "relative": "stale.csv",
            "digest": digest,
            "size": {
                "plan_digest": "stale_digest_1234567890abcdef"
            }
        }),
    );
    solstone_core_import::write_import_metadata(journal.path(), bound_id, &meta).unwrap();

    let (stale_run, _) = run_with_seams(
        RegistryDispatch {
            media: staged_media,
            source: RegistrySource::Daylio,
            timestamp: bound_id.to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_ne!(stale_run.exit_code, 0);
    let expected = solstone_core_window_catalog::text(
        solstone_core_window_catalog::ENGLISH,
        "journal.window.import.daylio.stale",
    );
    assert!(stale_run.stderr.contains(&expected), "{}", stale_run.stderr);
}

#[test]
fn daylio_keep_original_variations() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());
    let media = journal.path().join("external_daylio.csv");
    fs::write(&media, MODERN_CSV).unwrap();

    // 1. External path remains after import
    let (run1, sel1) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run1.exit_code, 0);
    assert!(media.exists(), "external media file must remain");

    // 2. Unchecked keep in staged import removes staged file
    let id1 = sel1.unwrap();
    let leaf = "uploaded.csv";
    let staged_file = journal.path().join("imports").join(&id1).join(leaf);
    fs::write(&staged_file, MODERN_CSV).unwrap();

    let relative = format!("imports/{id1}/{leaf}");
    let staged_canonical =
        solstone_core_journal_io::resolve_journal_path(journal.path(), &relative).unwrap();
    let source_hash = solstone_core_import::hash_source(&staged_file).unwrap();

    let mut meta = solstone_core_import::read_import_metadata(journal.path(), &id1).unwrap();
    meta.insert("originals_policy_v1".into(), serde_json::json!(true));
    meta.insert("keep_original_at_import".into(), serde_json::json!(false));
    meta.insert(
        "source_hash".into(),
        serde_json::json!(source_hash.as_str()),
    );
    meta.insert("staged_original_v1".into(), serde_json::json!(leaf));
    meta.insert(
        "file_path".into(),
        serde_json::json!(staged_canonical.to_str().unwrap()),
    );
    solstone_core_import::write_import_metadata(journal.path(), &id1, &meta).unwrap();

    let facts = solstone_core_import::get_attempt_facts(&meta).unwrap();
    solstone_core_import::originals::discard_finished_upload(
        journal.path(),
        &id1,
        &staged_canonical,
        facts.generation,
        false,
    )
    .unwrap();
    assert!(!staged_file.exists());
}

#[test]
fn daylio_receipt_counts_and_catalog_matching() {
    use crate::daylio_entries::{DaylioConfirmedCounts, render_daylio_receipt};
    let locale = "en-US";

    // All-new
    let c_new = DaylioConfirmedCounts {
        added: 3,
        edited: 0,
        moved: 0,
        skipped: 0,
        days: 2,
    };
    let r_new = render_daylio_receipt(locale, &c_new, false);
    assert!(r_new.contains("3 entries added."));
    assert!(r_new.contains("2 days."));
    assert!(!r_new.contains("updated"));

    // Edit-only
    let c_edit = DaylioConfirmedCounts {
        added: 0,
        edited: 2,
        moved: 0,
        skipped: 0,
        days: 1,
    };
    let r_edit = render_daylio_receipt(locale, &c_edit, false);
    assert!(r_edit.contains("2 entries updated."));
    assert!(!r_edit.contains("added"));

    // Moved
    let c_moved = DaylioConfirmedCounts {
        added: 1,
        edited: 0,
        moved: 1,
        skipped: 0,
        days: 1,
    };
    let r_moved = render_daylio_receipt(locale, &c_moved, false);
    assert!(r_moved.contains("1 entry added."));
    assert!(r_moved.contains("1 entry moved."));

    // Nothing-new
    let c_none = DaylioConfirmedCounts {
        added: 0,
        edited: 0,
        moved: 0,
        skipped: 0,
        days: 0,
    };
    let r_none = render_daylio_receipt(locale, &c_none, false);
    let unchanged_text =
        solstone_core_window_catalog::text(locale, "journal.window.import.daylio.unchanged");
    assert!(r_none.contains(&unchanged_text));

    // Omission and kept original
    let c_omit = DaylioConfirmedCounts {
        added: 1,
        edited: 0,
        moved: 0,
        skipped: 2,
        days: 1,
    };
    let r_omit = render_daylio_receipt(locale, &c_omit, true);
    assert!(r_omit.contains("1 entry added."));
    assert!(r_omit.contains("2 entries left out."));
    let kept_text = solstone_core_window_catalog::text(locale, "journal.window.import.daylio.kept");
    assert!(r_omit.contains(&kept_text));
}

#[test]
fn daylio_published_note_matches_planned_file() {
    let journal = test_journal();
    let dir_path = journal.path();
    let (_scan, seams) = null_seams(dir_path);
    let media = dir_path.join("daylio_spotcheck.csv");
    let csv = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-07,April 7,Tuesday,09:15,good,work,Morning Standup,Discussed import roadmap
2026-04-07,April 7,Tuesday,09:18,great,coding,Midday Coding,Implemented Daylio confirmed import
2026-04-08,April 8,Wednesday,12:00,rad,lunch,Team Lunch,Celebrated launch
";
    fs::write(&media, csv).unwrap();

    let (run, sel) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        dir_path,
        &seams,
    );
    assert_eq!(run.exit_code, 0);
    let import_id = sel.unwrap();

    let seg1_dir = dir_path.join("chronicle/20260407/import.daylio/091500_300");
    let note1_path = seg1_dir.join("note_transcript.md");
    let display1_path = solstone_core_format::stored_markdown::display_receipt_path(&note1_path);
    let finish_path = dir_path.join("imports").join(&import_id).join("finish.txt");
    let ledger_path = dir_path.join("config/daylio-imports/entries");

    assert!(note1_path.is_file());
    assert!(display1_path.is_file());
    assert!(finish_path.is_file());

    let note_content = fs::read_to_string(&note1_path).unwrap();
    assert!(note_content.contains("09:15"));
    assert!(note_content.contains("09:18"));
    assert!(note_content.contains("## Morning Standup · 09:15"));
    assert!(note_content.contains("## Midday Coding · 09:18"));

    let diary =
        solstone_core_import_sources::daylio::read_diary(fs::File::open(&media).unwrap()).unwrap();
    let empty_ledger = solstone_core_import_sources::daylio::Ledger {
        version: 1,
        occurrences: Vec::new(),
    };
    let plan = solstone_core_import_sources::daylio::plan(
        &diary,
        &solstone_core_import_sources::daylio::PlanRequest {
            source_zone: &jiff::tz::TimeZone::UTC,
            source_zone_name: "UTC",
            journal_zone: &jiff::tz::TimeZone::UTC,
            journal_zone_name: "UTC",
            date_range: None,
            records: None,
            omit: Default::default(),
            fold_choices: Default::default(),
            choices: Vec::new(),
            ledger: &empty_ledger,
        },
    )
    .unwrap();
    let planned_file = plan
        .files
        .iter()
        .find(|f| f.day == "20260407" && f.segment == "091500_300")
        .unwrap();
    assert_eq!(note_content, planned_file.contents);

    let ledger_files: Vec<_> = fs::read_dir(&ledger_path)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    assert_eq!(ledger_files.len(), 3);
    assert_eq!(
        fs::read_to_string(&finish_path).unwrap(),
        "3 entries added. 2 days."
    );
}

#[test]
fn daylio_unknown_timezone_fails_preview_and_commit() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());
    let media = journal.path().join("daylio.csv");
    fs::write(&media, MODERN_CSV).unwrap();

    let mut bad_zone_sel = BTreeMap::new();
    bad_zone_sel.insert("zone".to_owned(), "Mars/Olympus_Mons".to_owned());

    let (preview_run, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: bad_zone_sel.clone(),
        },
        journal.path(),
        &seams,
    );
    assert_ne!(preview_run.exit_code, 0);
    assert!(
        preview_run.stderr.contains("Mars/Olympus_Mons")
            || preview_run.stdout.contains("Mars/Olympus_Mons")
    );

    let (run, _) = run_with_seams(
        RegistryDispatch {
            media,
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: bad_zone_sel,
        },
        journal.path(),
        &seams,
    );
    assert_ne!(run.exit_code, 0);
    assert!(run.stderr.contains("Mars/Olympus_Mons") || run.stdout.contains("Mars/Olympus_Mons"));
    assert!(
        load_daylio_ledger(journal.path())
            .unwrap()
            .occurrences
            .is_empty()
    );
}

#[test]
fn daylio_staged_time_selection_can_be_corrected_after_reopening() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());
    let staged = journal.path().join("imports/20260407_120000");
    fs::create_dir_all(&staged).unwrap();
    let media = staged.join("daylio.csv");
    fs::write(&media, MODERN_CSV).unwrap();

    let mut digests = Vec::new();
    for fields in [
        vec![("zone", "America/Denve")],
        vec![("from", "2026-04-09"), ("through", "2026-04-03")],
    ] {
        let selection: BTreeMap<String, String> = fields
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        let (preview, _) = run_with_seams(
            RegistryDispatch {
                media: media.clone(),
                source: RegistrySource::Daylio,
                timestamp: "20260407_120000".to_owned(),
                dry_run: true,
                json: true,
                force: false,
                owner_timestamp: None,
                fallback_timestamp: None,
                facet: ImportFacet::Unattended,
                listed_moves_shown: None,
                bulk_selection: selection,
            },
            journal.path(),
            &seams,
        );
        assert_eq!(preview.exit_code, 0, "{}", preview.stderr);
        let result: serde_json::Value = serde_json::from_str(&preview.stdout).unwrap();
        assert_eq!(result["ready"], false);
        assert!(result.get("estimated_thoughts").is_none());
        assert_eq!(result["schema"], "solstone.import.size.v1");
        assert_eq!(result["entries"], 0);
        assert_eq!(result["days"], 0);
        assert_eq!(result["recordings"], 0);
        assert_eq!(result["skipped"], 0);
        let digest = result["plan_digest"].as_str().unwrap().to_owned();
        assert_eq!(digest.len(), 64);
        digests.push(digest);

        let controls = result["bulk_choices"].as_array().unwrap();
        for (key, value) in &fields {
            assert!(
                controls
                    .iter()
                    .any(|c| c["key"] == *key && c["selected"] == *value),
                "control for {key} must have selected {value}"
            );
        }

        let review_lines = result["review_lines"].as_array().unwrap();
        assert!(!review_lines.is_empty());
        if fields.iter().any(|(k, _)| *k == "zone") {
            assert!(
                review_lines
                    .iter()
                    .any(|v| v.as_str().is_some_and(|s| s.contains("America/Denve")))
            );
        }
    }

    assert_ne!(digests[0], digests[1], "the two digests must differ");
    assert!(
        load_daylio_ledger(journal.path())
            .unwrap()
            .occurrences
            .is_empty()
    );
    let chronicle_entries: Vec<_> = fs::read_dir(journal.path().join("chronicle"))
        .unwrap()
        .flatten()
        .collect();
    assert!(
        chronicle_entries.is_empty(),
        "no chronicle note may be created"
    );

    // Dry-run again with zone=America/Denver: exit 0 and ready true
    let mut sel_valid = BTreeMap::new();
    sel_valid.insert("zone".to_owned(), "America/Denver".to_owned());
    let (preview_valid, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel_valid,
        },
        journal.path(),
        &seams,
    );
    assert_eq!(preview_valid.exit_code, 0, "{}", preview_valid.stderr);
    let result_valid: serde_json::Value = serde_json::from_str(&preview_valid.stdout).unwrap();
    assert_eq!(result_valid["ready"], true);
    assert!(
        load_daylio_ledger(journal.path())
            .unwrap()
            .occurrences
            .is_empty()
    );
    let chronicle_entries: Vec<_> = fs::read_dir(journal.path().join("chronicle"))
        .unwrap()
        .flatten()
        .collect();
    assert!(
        chronicle_entries.is_empty(),
        "no chronicle note may be created"
    );

    // dry_run: false with zone=America/Denve on staged file: exit nonzero, ledger empty, no chronicle note
    let mut sel_bad = BTreeMap::new();
    sel_bad.insert("zone".to_owned(), "America/Denve".to_owned());
    let (run_bad, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel_bad,
        },
        journal.path(),
        &seams,
    );
    assert_ne!(run_bad.exit_code, 0);
    assert!(
        load_daylio_ledger(journal.path())
            .unwrap()
            .occurrences
            .is_empty()
    );
    let chronicle_entries: Vec<_> = fs::read_dir(journal.path().join("chronicle"))
        .unwrap()
        .flatten()
        .collect();
    assert!(
        chronicle_entries.is_empty(),
        "no chronicle note may be created"
    );

    // Unstaged dry-run with inverted range: exit nonzero
    let unstaged_media = journal.path().join("daylio.csv");
    fs::write(&unstaged_media, MODERN_CSV).unwrap();
    let mut sel_unstaged = BTreeMap::new();
    sel_unstaged.insert("from".to_owned(), "2026-04-09".to_owned());
    sel_unstaged.insert("through".to_owned(), "2026-04-03".to_owned());
    let (run_unstaged, _) = run_with_seams(
        RegistryDispatch {
            media: unstaged_media,
            source: RegistrySource::Daylio,
            timestamp: "20260407_130000".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel_unstaged,
        },
        journal.path(),
        &seams,
    );
    assert_ne!(run_unstaged.exit_code, 0);
}

#[test]
fn daylio_recovery_marker_partial_ledger_and_edit_only() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());
    let media = journal.path().join("daylio.csv");
    fs::write(&media, TWO_SAME_WINDOW_CSV).unwrap();

    // 1. Initial run with crash seam AfterTranscriptsBeforeLedger
    set_daylio_crash_seam(Some(DaylioCrashSeam::AfterTranscriptsBeforeLedger));
    let (run_crash, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_ne!(run_crash.exit_code, 0);
    set_daylio_crash_seam(None);

    assert!(
        crate::daylio_entries::load_daylio_operation_marker(journal.path())
            .unwrap()
            .is_some()
    );

    // Simulate partial ledger write: write only 1 of the 2 occurrences
    let marker = crate::daylio_entries::load_daylio_operation_marker(journal.path())
        .unwrap()
        .unwrap();
    assert_eq!(marker.stored_occurrences.len(), 2);
    let stem0 =
        crate::daylio_entries::occurrence_file_stem(&marker.stored_occurrences[0].occurrence.id)
            .unwrap();
    let entries_dir = journal
        .path()
        .join(solstone_core_import::daylio_entries::DAYLIO_ENTRIES_REL);
    fs::create_dir_all(&entries_dir).unwrap();
    fs::write(
        entries_dir.join(format!("{stem0}.json")),
        serde_json::to_vec(&marker.stored_occurrences[0]).unwrap(),
    )
    .unwrap();

    // Retry: reconcile finishes from marker
    let (run_retry, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run_retry.exit_code, 0);
    let ledger = load_daylio_ledger(journal.path()).unwrap();
    assert_eq!(ledger.occurrences.len(), 2);
    assert!(
        crate::daylio_entries::load_daylio_operation_marker(journal.path())
            .unwrap()
            .is_none()
    );

    // 2. Edit-only run: occurrences keep prior import_id, crash after ledger before receipt
    let edit_media = journal.path().join("edit.csv");
    fs::write(
        &edit_media,
        "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-07,April 7,Tuesday,09:15,good,work,Morning Note,Updated First Note
",
    )
    .unwrap();

    let current_ledger = load_daylio_ledger(journal.path()).unwrap();
    let target_id = current_ledger
        .occurrences
        .iter()
        .find(|o| o.source_civil_minute == "09:15")
        .unwrap()
        .id
        .clone();
    let mut edit_sel = BTreeMap::new();
    edit_sel.insert("row.1".to_owned(), format!("edit:{target_id}"));

    set_daylio_crash_seam(Some(DaylioCrashSeam::AfterLedgerBeforeReceipt));
    let (run_edit_crash, _) = run_with_seams(
        RegistryDispatch {
            media: edit_media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260407_130000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: edit_sel.clone(),
        },
        journal.path(),
        &seams,
    );
    assert_ne!(run_edit_crash.exit_code, 0);
    set_daylio_crash_seam(None);

    let intermediate_ledger = load_daylio_ledger(journal.path()).unwrap();
    let edited_occ = intermediate_ledger
        .occurrences
        .iter()
        .find(|o| o.id == target_id)
        .unwrap();
    assert_eq!(edited_occ.edit_lineage.len(), 1);

    let (run_edit_retry, _) = run_with_seams(
        RegistryDispatch {
            media: edit_media,
            source: RegistrySource::Daylio,
            timestamp: "20260407_130000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: edit_sel,
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run_edit_retry.exit_code, 0);
    let final_ledger = load_daylio_ledger(journal.path()).unwrap();
    assert_eq!(final_ledger.occurrences.len(), 2);

    let finish_path = journal.path().join("imports/20260407_130000/finish.txt");
    assert!(finish_path.is_file());
    assert!(
        fs::read_to_string(&finish_path)
            .unwrap()
            .contains("1 entry updated.")
    );
}

#[test]
fn daylio_unreadable_recovery_record_holds_a_later_import() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());
    let marker = journal
        .path()
        .join(crate::daylio_entries::DAYLIO_OPERATION_REL);
    fs::create_dir_all(marker.parent().unwrap()).unwrap();
    fs::write(&marker, b"{").unwrap();
    let media = journal.path().join("daylio.csv");
    fs::write(&media, MODERN_CSV).unwrap();
    let (run, _) = run_with_seams(
        RegistryDispatch {
            media,
            source: RegistrySource::Daylio,
            timestamp: "20260407_120000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: BTreeMap::new(),
        },
        journal.path(),
        &seams,
    );
    assert_ne!(run.exit_code, 0);
    assert_eq!(fs::read(marker).unwrap(), b"{");
    assert!(
        load_daylio_ledger(journal.path())
            .unwrap()
            .occurrences
            .is_empty()
    );
}

#[test]
fn daylio_missing_planned_occurrence_fails_verification() {
    let journal = test_journal();
    let (_scan, _seams) = null_seams(journal.path());

    let marker = crate::daylio_entries::DaylioOperationMarker {
        version: 1,
        import_id: "20260407_120000".to_owned(),
        plan_digest: "test_digest".to_owned(),
        counts: crate::daylio_entries::DaylioConfirmedCounts {
            added: 2,
            edited: 0,
            moved: 0,
            skipped: 0,
            days: 1,
        },
        stored_occurrences: vec![solstone_core_import::daylio_entries::StoredOccurrence {
            day: "20260407".to_owned(),
            segment: "091500_300".to_owned(),
            import_id: "20260407_120000".to_owned(),
            occurrence: solstone_core_import::daylio_entries::Occurrence {
                id: "missing_occ_1".to_owned(),
                fingerprint: "fp1".to_owned(),
                ordinal: 0,
                source_civil_date: "2026-04-07".to_owned(),
                source_civil_minute: "09:15".to_owned(),
                display_date: "April 7, 2026".to_owned(),
                display_weekday: "Tuesday".to_owned(),
                display_clock: "09:15".to_owned(),
                source_zone_name: "UTC".to_owned(),
                fold_side: None,
                journal_zone_name: "UTC".to_owned(),
                journal_day: "20260407".to_owned(),
                segment_key: "091500_300".to_owned(),
                window_start_epoch: 0,
                mood: "good".to_owned(),
                activities: "work".to_owned(),
                title: "Note 1".to_owned(),
                body: "Body 1".to_owned(),
                extras: Vec::new(),
                edit_lineage: Vec::new(),
            },
        }],
        planned_files: vec![crate::daylio_entries::DaylioPlannedFile {
            day: "20260407".to_owned(),
            segment: "091500_300".to_owned(),
            contents: "note content".to_owned(),
            display_receipt: None,
        }],
        touched_occurrence_ids: vec!["missing_occ_1".to_owned()],
    };

    let verify_res = crate::daylio_entries::verify_marker_on_disk(journal.path(), &marker);
    assert!(verify_res.is_err());
}

#[test]
fn test_daylio_unchanged_windows_reverse_order_preview_and_run() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());

    // First import: three notes on two dates, plus one note on an unrelated third date
    let csv1 = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-01,April 1,Wednesday,09:00,good,work,Note 1,Body 1
2026-04-01,April 1,Wednesday,12:00,great,lunch,Note 2,Body 2
2026-04-02,April 2,Thursday,10:00,rad,code,Note 3,Body 3
2026-04-15,April 15,Wednesday,15:00,tired,sleep,Note 4,Body 4
";
    let media1 = journal.path().join("first.csv");
    fs::write(&media1, csv1).unwrap();

    let (run1, _) = run_with_seams(
        RegistryDispatch {
            media: media1,
            source: RegistrySource::Daylio,
            timestamp: "20260415_100000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: BTreeMap::new(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run1.exit_code, 0, "first import failed: {}", run1.stderr);

    let path_d1_1 = journal
        .path()
        .join("chronicle/20260401/import.daylio/090000_300/note_transcript.md");
    let path_d1_2 = journal
        .path()
        .join("chronicle/20260401/import.daylio/120000_300/note_transcript.md");
    let path_d2 = journal
        .path()
        .join("chronicle/20260402/import.daylio/100000_300/note_transcript.md");
    let path_unrelated = journal
        .path()
        .join("chronicle/20260415/import.daylio/150000_300/note_transcript.md");

    let bytes_d1_1 = fs::read(&path_d1_1).unwrap();
    let bytes_d1_2 = fs::read(&path_d1_2).unwrap();
    let bytes_d2 = fs::read(&path_d2).unwrap();
    let bytes_unrelated = fs::read(&path_unrelated).unwrap();

    // Second import: those three notes in reverse order, plus one note on a new date
    let csv2 = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-02,April 2,Thursday,10:00,rad,code,Note 3,Body 3
2026-04-01,April 1,Wednesday,12:00,great,lunch,Note 2,Body 2
2026-04-01,April 1,Wednesday,09:00,good,work,Note 1,Body 1
2026-04-20,April 20,Monday,11:00,happy,coffee,Note 5,Body 5
";
    let media2 = journal.path().join("second.csv");
    fs::write(&media2, csv2).unwrap();

    // Preview second import
    let (preview2, _) = run_with_seams(
        RegistryDispatch {
            media: media2.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260420_100000".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: BTreeMap::new(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(preview2.exit_code, 0, "preview failed: {}", preview2.stderr);
    let preview_val: serde_json::Value = serde_json::from_str(&preview2.stdout).unwrap();
    assert_eq!(preview_val["entries"], 1, "preview entries must be 1");
    assert_eq!(preview_val["days"], 1, "preview days must be 1");
    assert_eq!(preview_val["nothing_new"], false);

    // Run second import
    let (run2, _) = run_with_seams(
        RegistryDispatch {
            media: media2.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260420_100000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: BTreeMap::new(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run2.exit_code, 0, "run 2 failed: {}", run2.stderr);

    // The same file once more has nothing left to bring in, and says so.
    let (preview3, _) = run_with_seams(
        RegistryDispatch {
            media: media2,
            source: RegistrySource::Daylio,
            timestamp: "20260421_100000".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: BTreeMap::new(),
        },
        journal.path(),
        &seams,
    );
    let repeated: serde_json::Value = serde_json::from_str(&preview3.stdout).unwrap();
    assert_eq!(repeated["ready"], false);
    assert_eq!(repeated["nothing_new"], true);

    // Unrelated date's note_transcript.md bytes are unchanged
    assert_eq!(fs::read(&path_unrelated).unwrap(), bytes_unrelated);

    // The two old dates' transcripts are unchanged
    assert_eq!(fs::read(&path_d1_1).unwrap(), bytes_d1_1);
    assert_eq!(fs::read(&path_d1_2).unwrap(), bytes_d1_2);
    assert_eq!(fs::read(&path_d2).unwrap(), bytes_d2);

    // New date written
    let path_new = journal
        .path()
        .join("chronicle/20260420/import.daylio/110000_300/note_transcript.md");
    assert!(path_new.is_file());

    // Import 2 manifest and content isolation
    let manifest2_str =
        fs::read_to_string(journal.path().join("imports/20260420_100000/manifest.json")).unwrap();
    let manifest2: serde_json::Value = serde_json::from_str(&manifest2_str).unwrap();
    assert_eq!(manifest2["entry_count"], 1);
    assert_eq!(manifest2["days_affected"], serde_json::json!(["20260420"]));

    let cm2_str = fs::read_to_string(
        journal
            .path()
            .join("imports/20260420_100000/content_manifest.jsonl"),
    )
    .unwrap();
    let cm2_lines: Vec<&str> = cm2_str.lines().filter(|s| !s.is_empty()).collect();
    assert_eq!(cm2_lines.len(), 1);
    let cm2_row: serde_json::Value = serde_json::from_str(cm2_lines[0]).unwrap();
    assert_eq!(cm2_row["title"], "Note 5");
    assert_eq!(cm2_row["date"], "20260420");
}

#[test]
fn test_daylio_move_vacating_window_and_move_leaving_sibling() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());

    // Window 1: two siblings in 100000_300
    // Window 2: sole occurrence in 140000_300
    let csv1 = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-01,April 1,Wednesday,10:00,good,work,Note A,Body A
2026-04-01,April 1,Wednesday,10:00,great,play,Note B,Body B
2026-04-02,April 2,Thursday,14:00,meh,rest,Note C,Body C
";
    let media1 = journal.path().join("first.csv");
    fs::write(&media1, csv1).unwrap();

    let (run1, _) = run_with_seams(
        RegistryDispatch {
            media: media1,
            source: RegistrySource::Daylio,
            timestamp: "20260402_100000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: BTreeMap::new(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run1.exit_code, 0, "run 1 failed: {}", run1.stderr);

    let path_w1 = journal
        .path()
        .join("chronicle/20260401/import.daylio/100000_300/note_transcript.md");
    let path_w2 = journal
        .path()
        .join("chronicle/20260402/import.daylio/140000_300/note_transcript.md");
    let display_w2 = solstone_core_format::stored_markdown::display_receipt_path(&path_w2);
    assert!(path_w1.is_file());
    assert!(path_w2.is_file());
    assert!(display_w2.is_file());

    let ledger = load_daylio_ledger(journal.path()).unwrap();
    let occ_a = ledger
        .occurrences
        .iter()
        .find(|o| o.title == "Note A")
        .unwrap()
        .clone();
    let occ_c = ledger
        .occurrences
        .iter()
        .find(|o| o.title == "Note C")
        .unwrap()
        .clone();

    // Move Note A to 14:00 (EDT: 10:00 local EDT = 14:00 UTC) leaving Note B in 100000_300
    // Move Note C to 18:00 (EDT: 14:00 local EDT = 18:00 UTC) vacating 140000_300
    let csv2 = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-01,April 1,Wednesday,10:00,good,work,Note A,Body A
2026-04-02,April 2,Thursday,14:00,meh,rest,Note C,Body C
";
    let media2 = journal.path().join("second.csv");
    fs::write(&media2, csv2).unwrap();

    let mut sel = BTreeMap::new();
    sel.insert("zone".to_owned(), "America/New_York".to_owned());
    sel.insert("row.1".to_owned(), format!("replace:{}", occ_a.id));
    sel.insert("row.2".to_owned(), format!("replace:{}", occ_c.id));

    let (run2, _) = run_with_seams(
        RegistryDispatch {
            media: media2,
            source: RegistrySource::Daylio,
            timestamp: "20260402_120000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel,
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run2.exit_code, 0, "run 2 failed: {}", run2.stderr);

    // Vacated window 2 (140000_300) removed
    assert!(!path_w2.exists(), "vacated transcript must be removed");
    assert!(
        !display_w2.exists(),
        "vacated display receipt must be removed"
    );

    // Sibling window 1 (100000_300) rewritten once: has Note B, does NOT have Note A
    let w1_text = fs::read_to_string(&path_w1).unwrap();
    assert!(w1_text.contains("Note B"), "retained sibling must exist");
    assert!(
        !w1_text.contains("Note A"),
        "moved note must not be in original window"
    );

    // New windows exist
    let path_a_new = journal
        .path()
        .join("chronicle/20260401/import.daylio/140000_300/note_transcript.md");
    let path_c_new = journal
        .path()
        .join("chronicle/20260402/import.daylio/180000_300/note_transcript.md");
    assert!(path_a_new.is_file(), "new window for Note A must exist");
    assert!(path_c_new.is_file(), "new window for Note C must exist");

    // Content manifest lists ONLY the moved occurrences (Note A and Note C), NOT sibling Note B
    let cm_str = fs::read_to_string(
        journal
            .path()
            .join("imports/20260402_120000/content_manifest.jsonl"),
    )
    .unwrap();
    let cm_rows: Vec<serde_json::Value> = cm_str
        .lines()
        .filter(|s| !s.is_empty())
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(
        cm_rows.len(),
        2,
        "content manifest must list only moved occurrences"
    );
    let titles: Vec<&str> = cm_rows
        .iter()
        .map(|r| r["title"].as_str().unwrap())
        .collect();
    assert!(titles.contains(&"Note A"));
    assert!(titles.contains(&"Note C"));
    assert!(
        !titles.contains(&"Note B"),
        "untouched sibling must not be in content manifest"
    );
}

#[test]
fn test_daylio_noop_replay_writes_nothing() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());

    let csv = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-04-01,April 1,Wednesday,09:00,good,work,Note 1,Body 1
2026-04-02,April 2,Thursday,10:00,rad,code,Note 2,Body 2
";
    let media = journal.path().join("notes.csv");
    fs::write(&media, csv).unwrap();

    let (run1, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260402_100000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: BTreeMap::new(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run1.exit_code, 0, "run 1 failed: {}", run1.stderr);

    let path1 = journal
        .path()
        .join("chronicle/20260401/import.daylio/090000_300/note_transcript.md");
    let path2 = journal
        .path()
        .join("chronicle/20260402/import.daylio/100000_300/note_transcript.md");
    let display1 = solstone_core_format::stored_markdown::display_receipt_path(&path1);
    let display2 = solstone_core_format::stored_markdown::display_receipt_path(&path2);

    let bytes1 = fs::read(&path1).unwrap();
    let bytes2 = fs::read(&path2).unwrap();
    let disp1 = fs::read(&display1).unwrap();
    let disp2 = fs::read(&display2).unwrap();

    // Replay exact same CSV
    let (replay, _) = run_with_seams(
        RegistryDispatch {
            media,
            source: RegistrySource::Daylio,
            timestamp: "20260402_110000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: BTreeMap::new(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(replay.exit_code, 0, "replay failed: {}", replay.stderr);

    // Every existing transcript and display receipt is byte-identical
    assert_eq!(fs::read(&path1).unwrap(), bytes1);
    assert_eq!(fs::read(&path2).unwrap(), bytes2);
    assert_eq!(fs::read(&display1).unwrap(), disp1);
    assert_eq!(fs::read(&display2).unwrap(), disp2);

    // Replay manifest files_created is empty
    let manifest_str =
        fs::read_to_string(journal.path().join("imports/20260402_110000/manifest.json")).unwrap();
    let manifest: serde_json::Value = serde_json::from_str(&manifest_str).unwrap();
    assert_eq!(manifest["entry_count"], 0);
    assert_eq!(manifest["files_created"].as_array().unwrap().len(), 0);
}

#[test]
fn test_write_daylio_entries_sole_writer_creates_updates_and_deletes_obsolete() {
    let journal = test_journal();
    let entries_dir = journal
        .path()
        .join(solstone_core_import::daylio_entries::DAYLIO_ENTRIES_REL);

    let occ1 = solstone_core_import::daylio_entries::Occurrence {
        id: "a1b2c3d4:0".to_owned(),
        fingerprint: "a1b2c3d4".to_owned(),
        ordinal: 0,
        source_civil_date: "2026-04-01".to_owned(),
        source_civil_minute: "10:00".to_owned(),
        display_date: "April 1, 2026".to_owned(),
        display_weekday: "Wednesday".to_owned(),
        display_clock: "10:00".to_owned(),
        source_zone_name: "UTC".to_owned(),
        fold_side: None,
        journal_zone_name: "UTC".to_owned(),
        journal_day: "20260401".to_owned(),
        segment_key: "100000_300".to_owned(),
        window_start_epoch: 0,
        mood: "good".to_owned(),
        activities: "work".to_owned(),
        title: "Note 1".to_owned(),
        body: "Body 1".to_owned(),
        extras: Vec::new(),
        edit_lineage: Vec::new(),
    };
    let occ2 = solstone_core_import::daylio_entries::Occurrence {
        id: "e5f6a7b8:0".to_owned(),
        fingerprint: "e5f6a7b8".to_owned(),
        ordinal: 0,
        source_civil_date: "2026-04-02".to_owned(),
        source_civil_minute: "12:00".to_owned(),
        display_date: "April 2, 2026".to_owned(),
        display_weekday: "Thursday".to_owned(),
        display_clock: "12:00".to_owned(),
        source_zone_name: "UTC".to_owned(),
        fold_side: None,
        journal_zone_name: "UTC".to_owned(),
        journal_day: "20260402".to_owned(),
        segment_key: "120000_300".to_owned(),
        window_start_epoch: 0,
        mood: "great".to_owned(),
        activities: "play".to_owned(),
        title: "Note 2".to_owned(),
        body: "Body 2".to_owned(),
        extras: Vec::new(),
        edit_lineage: Vec::new(),
    };

    let stored1 = solstone_core_import::daylio_entries::StoredOccurrence {
        day: "20260401".to_owned(),
        segment: "100000_300".to_owned(),
        import_id: "imp1".to_owned(),
        occurrence: occ1.clone(),
    };
    let stored2 = solstone_core_import::daylio_entries::StoredOccurrence {
        day: "20260402".to_owned(),
        segment: "120000_300".to_owned(),
        import_id: "imp1".to_owned(),
        occurrence: occ2.clone(),
    };

    // First write: both entries
    crate::daylio_entries::write_daylio_entries(
        journal.path(),
        &[stored1.clone(), stored2.clone()],
    )
    .unwrap();

    let entry1_path = entries_dir.join("a1b2c3d4_0.json");
    let entry2_path = entries_dir.join("e5f6a7b8_0.json");
    assert!(entry1_path.is_file());
    assert!(entry2_path.is_file());

    // Plant operation.json in entries dir to ensure it is never deleted
    let dummy_op = entries_dir.join("operation.json");
    fs::write(&dummy_op, b"{}").unwrap();

    // Second write: only stored1 remains (stored2 left ledger)
    crate::daylio_entries::write_daylio_entries(journal.path(), &[stored1]).unwrap();

    assert!(entry1_path.is_file());
    assert!(!entry2_path.exists(), "obsolete entry must be deleted");
    assert!(dummy_op.is_file(), "operation.json must never be deleted");
}

#[test]
fn test_daylio_row_failure_argument_types_and_omission_ready() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());

    // Thirteen modern data rows. The 12th has an empty time.
    let mut csv = String::from("full_date,date,weekday,time,mood,activities,note_title,note\n");
    for i in 1..=13 {
        let time = if i == 12 { "" } else { "10:00" };
        csv.push_str(&format!(
            "2026-04-{:02},April {},Wednesday,{},good,work,Note {},Body {}\n",
            i, i, time, i, i
        ));
    }

    let media = journal.path().join("thirteen.csv");
    fs::write(&media, &csv).unwrap();

    // With no omit: dry-run does not panic, ready is false, review_lines has digits 12
    let (preview, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260412_100000".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: BTreeMap::new(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(preview.exit_code, 0, "dry-run failed: {}", preview.stderr);
    let preview_val: serde_json::Value = serde_json::from_str(&preview.stdout).unwrap();
    assert_eq!(preview_val["ready"], false);
    assert_eq!(preview_val["nothing_new"], false, "a choice is waiting");
    let review_lines = preview_val["review_lines"].as_array().unwrap();
    assert!(!review_lines.is_empty());
    assert!(
        review_lines
            .iter()
            .any(|l| l.as_str().unwrap().contains("12")),
        "review_lines must contain digits 12: {review_lines:?}"
    );

    // Render the field-count, date, and gap messages directly with string record without panicking
    let locale = solstone_core_cli_copy::cli_locale();
    let rec_str = "12";
    let _ = solstone_core_window_catalog::render(
        locale,
        "journal.window.import.daylio.row.fields",
        &[(
            "record",
            solstone_core_window_catalog::Value::String(rec_str),
        )],
    );
    let _ = solstone_core_window_catalog::render(
        locale,
        "journal.window.import.daylio.row.date",
        &[(
            "record",
            solstone_core_window_catalog::Value::String(rec_str),
        )],
    );
    let _ = solstone_core_window_catalog::render(
        locale,
        "journal.window.import.daylio.row.gap",
        &[(
            "record",
            solstone_core_window_catalog::Value::String(rec_str),
        )],
    );

    // With page 1 and row.12 omit, the plan is ready and that row is not published
    let mut sel = BTreeMap::new();
    sel.insert("page".to_owned(), "1".to_owned());
    sel.insert("row.12".to_owned(), "omit".to_owned());

    let (preview_omit, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260412_110000".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel.clone(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(preview_omit.exit_code, 0);
    let preview_omit_val: serde_json::Value = serde_json::from_str(&preview_omit.stdout).unwrap();
    assert_eq!(preview_omit_val["ready"], true);

    // Page 0 bulk_choices does not have to list row.12
    let (run_omit, _) = run_with_seams(
        RegistryDispatch {
            media,
            source: RegistrySource::Daylio,
            timestamp: "20260412_110000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel,
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run_omit.exit_code, 0);

    let ledger = load_daylio_ledger(journal.path()).unwrap();
    assert_eq!(ledger.occurrences.len(), 12);
    assert!(!ledger.occurrences.iter().any(|o| o.title == "Note 12"));
}

#[test]
fn test_daylio_unplaced_fold_single_selector_and_planner_key() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());

    // One row, 2026-11-01 01:23, zone America/Denver
    let csv = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-11-01,Nov 1,Sun,01:23,good,work,Fold Note,Fold Body
";
    let media = journal.path().join("fold.csv");
    fs::write(&media, csv).unwrap();

    // Dry-run with absent fold choice
    let mut sel = BTreeMap::new();
    sel.insert("zone".to_owned(), "America/Denver".to_owned());

    let (preview_absent, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20261101_100000".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel.clone(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(preview_absent.exit_code, 0);
    let val_absent: serde_json::Value = serde_json::from_str(&preview_absent.stdout).unwrap();
    assert_eq!(
        val_absent["ready"], false,
        "absent fold choice must not be ready"
    );

    // bulk_choices has one fold key, fold.2026-11-01T01:23, and no key containing #earlier or #later
    let choices = val_absent["bulk_choices"].as_array().unwrap();
    let fold_keys: Vec<&str> = choices
        .iter()
        .filter_map(|c| c["key"].as_str())
        .filter(|k| k.starts_with("fold."))
        .collect();
    assert_eq!(
        fold_keys,
        vec!["fold.2026-11-01T01:23"],
        "bulk_choices must have exactly one fold key"
    );
    let fold_choice = choices
        .iter()
        .find(|c| c["key"] == "fold.2026-11-01T01:23")
        .expect("fold choice must exist");
    let locale = solstone_core_cli_copy::cli_locale();
    let expected_fold_label = solstone_core_window_catalog::render(
        locale,
        "journal.window.import.daylio.fold.ask",
        &[(
            "when",
            solstone_core_window_catalog::Value::String("2026-11-01 01:23"),
        )],
    );
    assert_eq!(fold_choice["label"], expected_fold_label);
    assert!(
        !choices
            .iter()
            .any(|c| c["key"].as_str().unwrap().contains('#')),
        "no key may contain #earlier or #later: {choices:?}"
    );

    // Dry-run with unset
    let mut sel_unset = sel.clone();
    sel_unset.insert("fold.2026-11-01T01:23".to_owned(), "unset".to_owned());
    let (preview_unset, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20261101_100001".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel_unset,
        },
        journal.path(),
        &seams,
    );
    let val_unset: serde_json::Value = serde_json::from_str(&preview_unset.stdout).unwrap();
    assert_eq!(
        val_unset["ready"], false,
        "unset fold choice must not be ready"
    );

    // Dry-run with earlier
    let mut sel_earlier = sel.clone();
    sel_earlier.insert("fold.2026-11-01T01:23".to_owned(), "earlier".to_owned());
    let (preview_earlier, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20261101_100002".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel_earlier,
        },
        journal.path(),
        &seams,
    );
    let val_earlier: serde_json::Value = serde_json::from_str(&preview_earlier.stdout).unwrap();
    assert_eq!(
        val_earlier["ready"], true,
        "earlier fold choice must be ready"
    );
    let digest_earlier = val_earlier["plan_digest"].as_str().unwrap().to_owned();

    // Dry-run with later
    let mut sel_later = sel.clone();
    sel_later.insert("fold.2026-11-01T01:23".to_owned(), "later".to_owned());
    let (preview_later, _) = run_with_seams(
        RegistryDispatch {
            media,
            source: RegistrySource::Daylio,
            timestamp: "20261101_100003".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel_later,
        },
        journal.path(),
        &seams,
    );
    let val_later: serde_json::Value = serde_json::from_str(&preview_later.stdout).unwrap();
    assert_eq!(val_later["ready"], true, "later fold choice must be ready");
    let digest_later = val_later["plan_digest"].as_str().unwrap().to_owned();

    assert_ne!(
        digest_earlier, digest_later,
        "plan_digest values for earlier and later must differ"
    );
}

#[test]
fn test_daylio_exact_match_zone_shift_offers_move_and_plans_replace() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());

    // Configure journal zone America/Denver
    fs::write(
        journal.path().join("config/journal.json"),
        r#"{"identity":{"timezone":"America/Denver"}}"#,
    )
    .unwrap();

    // First import: 2026-06-17 00:11 America/Denver lands on 20260617
    let csv = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-06-17,June 17,Wednesday,00:11,good,work,Denver Note,Body
";
    let media = journal.path().join("row.csv");
    fs::write(&media, csv).unwrap();

    let mut sel1 = BTreeMap::new();
    sel1.insert("zone".to_owned(), "America/Denver".to_owned());

    let (run1, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260617_100000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel1,
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run1.exit_code, 0, "first import failed: {}", run1.stderr);

    let path_june17 = journal
        .path()
        .join("chronicle/20260617/import.daylio/001100_300/note_transcript.md");
    assert!(path_june17.is_file(), "June 17 transcript must exist");
    let june17_bytes = fs::read(&path_june17).unwrap();

    let ledger = load_daylio_ledger(journal.path()).unwrap();
    let occ = &ledger.occurrences[0];
    assert_eq!(occ.journal_day, "20260617");
    let occ_id = occ.id.clone();

    // Second dry-run of that same row with zone Asia/Tokyo offers the select, defaults to keep,
    // and with no replace choice reports 0 entries and 0 recordings and leaves the June 17 note bytes unchanged
    let mut sel2 = BTreeMap::new();
    sel2.insert("zone".to_owned(), "Asia/Tokyo".to_owned());

    let (preview2, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260617_110000".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel2.clone(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(
        preview2.exit_code, 0,
        "second dry-run failed: {}",
        preview2.stderr
    );
    let val2: serde_json::Value = serde_json::from_str(&preview2.stdout).unwrap();

    // Offers the select and defaults to keep
    let choices = val2["bulk_choices"].as_array().unwrap();
    let row_choice = choices
        .iter()
        .find(|c| c["key"] == "row.1")
        .expect("row.1 choice must exist");
    assert_eq!(row_choice["type"], "select");
    assert_eq!(row_choice["selected"], format!("keep:{occ_id}"));
    let opts = row_choice["options"].as_array().unwrap();
    assert!(opts.iter().any(|o| o["value"] == format!("keep:{occ_id}")));
    assert!(
        opts.iter()
            .any(|o| o["value"] == format!("replace:{occ_id}"))
    );
    let locale = solstone_core_cli_copy::cli_locale();
    let expected_keep_label = solstone_core_window_catalog::render(
        locale,
        "journal.window.import.daylio.choice.keep.on",
        &[(
            "when",
            solstone_core_window_catalog::Value::String("2026-06-17 00:11"),
        )],
    );
    let expected_move_label = solstone_core_window_catalog::render(
        locale,
        "journal.window.import.daylio.choice.move.to",
        &[(
            "when",
            solstone_core_window_catalog::Value::String("2026-06-16 09:11"),
        )],
    );
    assert_eq!(row_choice["label"], "Denver Note");
    assert!(opts.iter().any(|o| o["label"] == expected_keep_label));
    assert!(opts.iter().any(|o| o["label"] == expected_move_label));
    assert!(opts.iter().any(|o| {
        o["label"]
            .as_str()
            .is_some_and(|l| l.contains("2026-06-17"))
    }));
    assert!(opts.iter().any(|o| {
        o["label"]
            .as_str()
            .is_some_and(|l| l.contains("2026-06-16"))
    }));
    assert!(!opts.iter().any(|o| {
        o["label"]
            .as_str()
            .is_some_and(|l| l.contains("20260617") || l.contains("20260616"))
    }));

    // With no replace choice (default keep): reports 0 entries and 0 recordings
    assert_eq!(val2["entries"], 0);
    assert_eq!(val2["recordings"], 0);

    // Run with no replace choice: leaves June 17 note bytes unchanged
    let (run_keep, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260617_110000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel2.clone(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run_keep.exit_code, 0);
    assert_eq!(
        fs::read(&path_june17).unwrap(),
        june17_bytes,
        "June 17 note bytes must be unchanged"
    );

    // Choosing replace plans 20260616
    let mut sel_replace = sel2;
    sel_replace.insert("row.1".to_owned(), format!("replace:{occ_id}"));

    let (preview_replace, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260617_120000".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel_replace.clone(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(preview_replace.exit_code, 0);
    let val_replace: serde_json::Value = serde_json::from_str(&preview_replace.stdout).unwrap();
    assert_eq!(val_replace["ready"], true);

    let (run_replace, _) = run_with_seams(
        RegistryDispatch {
            media,
            source: RegistrySource::Daylio,
            timestamp: "20260617_120000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel_replace,
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run_replace.exit_code, 0);

    let path_june16 = journal
        .path()
        .join("chronicle/20260616/import.daylio/091100_300/note_transcript.md");
    assert!(
        path_june16.is_file(),
        "June 16 transcript must be created upon replace"
    );
    assert!(
        !path_june17.exists(),
        "vacated June 17 transcript must be removed"
    );

    let ledger2 = load_daylio_ledger(journal.path()).unwrap();
    let occ2 = &ledger2.occurrences[0];
    assert_eq!(occ2.source_zone_name, "Asia/Tokyo");
    assert_eq!(occ2.journal_zone_name, "America/Denver");
    assert_eq!(occ2.journal_day, "20260616");
    assert_eq!(occ2.fold_side, None);
}

#[test]
fn test_daylio_explicit_replace_with_fold_choice_persists_zone_and_fold() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());

    fs::write(
        journal.path().join("config/journal.json"),
        r#"{"identity":{"timezone":"America/Denver"}}"#,
    )
    .unwrap();

    let csv = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-11-01,Nov 1,Sun,01:23,good,work,Fold Note,Fold Body
";
    let media = journal.path().join("row.csv");
    fs::write(&media, csv).unwrap();

    let mut sel1 = BTreeMap::new();
    sel1.insert("zone".to_owned(), "America/Denver".to_owned());
    sel1.insert("fold.2026-11-01T01:23".to_owned(), "earlier".to_owned());

    let (run1, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20261101_100000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel1,
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run1.exit_code, 0, "first import failed: {}", run1.stderr);

    let ledger1 = load_daylio_ledger(journal.path()).unwrap();
    let occ1 = &ledger1.occurrences[0];
    assert_eq!(occ1.fold_side, Some("Earlier".to_owned()));
    let occ_id = occ1.id.clone();

    let mut sel2 = BTreeMap::new();
    sel2.insert("zone".to_owned(), "America/Denver".to_owned());
    sel2.insert("fold.2026-11-01T01:23".to_owned(), "later".to_owned());
    sel2.insert("row.1".to_owned(), format!("replace:{occ_id}"));

    let (run2, _) = run_with_seams(
        RegistryDispatch {
            media,
            source: RegistrySource::Daylio,
            timestamp: "20261101_110000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel2,
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run2.exit_code, 0, "second import failed: {}", run2.stderr);

    let ledger2 = load_daylio_ledger(journal.path()).unwrap();
    let occ2 = &ledger2.occurrences[0];
    assert_eq!(occ2.fold_side, Some("Later".to_owned()));
    assert_eq!(occ2.source_zone_name, "America/Denver");
    assert_eq!(occ2.journal_zone_name, "America/Denver");

    let note_path = journal.path().join(format!(
        "chronicle/{}/import.daylio/{}/note_transcript.md",
        occ2.journal_day, occ2.segment_key
    ));
    assert!(note_path.is_file(), "note path must exist");
}

#[test]
fn test_daylio_unchanged_shared_window_offers_no_relocation_control() {
    let journal = test_journal();
    let (_scan, seams) = null_seams(journal.path());

    fs::write(
        journal.path().join("config/journal.json"),
        r#"{"identity":{"timezone":"America/Denver"}}"#,
    )
    .unwrap();

    let csv = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-06-17,June 17,Wednesday,00:11,good,work,Title A,Body A
2026-06-17,June 17,Wednesday,00:13,good,work,Title B,Body B
";
    let media = journal.path().join("shared.csv");
    fs::write(&media, csv).unwrap();

    let mut sel = BTreeMap::new();
    sel.insert("zone".to_owned(), "America/Denver".to_owned());

    // Import with source zone America/Denver
    let (run1, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260617_100000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel.clone(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run1.exit_code, 0, "first import failed: {}", run1.stderr);

    // Both notes are in 001100_300
    let note_path = journal
        .path()
        .join("chronicle/20260617/import.daylio/001100_300/note_transcript.md");
    assert!(note_path.is_file(), "combined note must exist");
    let initial_bytes = fs::read(&note_path).unwrap();
    let initial_text = String::from_utf8_lossy(&initial_bytes);
    assert!(initial_text.contains("Title A"));
    assert!(initial_text.contains("Title B"));

    let ledger = load_daylio_ledger(journal.path()).unwrap();
    assert_eq!(ledger.occurrences.len(), 2);

    // Dry-run the same bytes and the same zone
    let (preview, _) = run_with_seams(
        RegistryDispatch {
            media: media.clone(),
            source: RegistrySource::Daylio,
            timestamp: "20260617_110000".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel.clone(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(preview.exit_code, 0, "preview failed: {}", preview.stderr);
    let val_preview: serde_json::Value = serde_json::from_str(&preview.stdout).unwrap();

    // Assert entries is 0 and recordings is 0
    assert_eq!(val_preview["entries"], 0);
    assert_eq!(val_preview["recordings"], 0);

    // Assert there is no bulk_choices select whose option values are keep: / replace:
    let choices = val_preview["bulk_choices"].as_array().unwrap();
    let has_relocation = choices.iter().any(|c| {
        c["options"].as_array().is_some_and(|opts| {
            opts.iter().any(|o| {
                o["value"]
                    .as_str()
                    .is_some_and(|v| v.starts_with("keep:") || v.starts_with("replace:"))
            })
        })
    });
    assert!(
        !has_relocation,
        "must not offer keep/replace select on unchanged shared window"
    );

    // Apply that replay and assert the note bytes are unchanged
    let (run_replay, _) = run_with_seams(
        RegistryDispatch {
            media,
            source: RegistrySource::Daylio,
            timestamp: "20260617_110000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: sel,
        },
        journal.path(),
        &seams,
    );
    assert_eq!(
        run_replay.exit_code, 0,
        "replay failed: {}",
        run_replay.stderr
    );
    assert_eq!(
        fs::read(&note_path).unwrap(),
        initial_bytes,
        "note bytes must be unchanged after replay"
    );

    // Ledger still has two occurrences
    let ledger_after = load_daylio_ledger(journal.path()).unwrap();
    assert_eq!(ledger_after.occurrences.len(), 2);
}

#[test]
fn test_load_daylio_ledger_absent_and_unreadable() {
    let journal = test_journal();
    let root = journal.path();

    // 1. An absent entries directory is Ok and empty
    let entries_path = root.join(solstone_core_import::daylio_entries::DAYLIO_ENTRIES_REL);
    assert!(!entries_path.exists());
    let ledger_absent = crate::daylio_entries::load_daylio_ledger(root).unwrap();
    assert!(ledger_absent.occurrences.is_empty());

    // 2. A file at config/daylio-imports/entries (not a directory) is Err, not an empty ledger
    fs::create_dir_all(entries_path.parent().unwrap()).unwrap();
    fs::write(&entries_path, b"not a directory").unwrap();
    assert!(crate::daylio_entries::load_daylio_ledger(root).is_err());
    fs::remove_file(&entries_path).unwrap();

    // 3. A directory owned by the test and mode 0o000 is Err; restore mode before temp dir drops
    fs::create_dir_all(&entries_path).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&entries_path, fs::Permissions::from_mode(0o000)).unwrap();
        let res = crate::daylio_entries::load_daylio_ledger(root);
        fs::set_permissions(&entries_path, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(res.is_err());
    }

    // 4. A json file that is not valid JSON is Err
    fs::write(entries_path.join("bad.json"), b"{").unwrap();
    assert!(crate::daylio_entries::load_daylio_ledger(root).is_err());
}
