// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What an earlier pass found on a day the next one doesn't read.

use super::*;
use solstone_core_journal_io::jsonl_integrity::quarantine_damaged_jsonl_lines;
use solstone_core_retention::original_deletion::record_original_missing_acknowledged;
use solstone_core_retention::receipt::Target;

const NEWEST: &str = "20261120";
/// The one older day the pass under test reads.
const READ_NEXT: &str = "20261110";
const DAMAGED: &str = "chronicle/20261002/desktop/090000_60";
const MISSING: &str = "chronicle/20261001/desktop/090000_60";
const OLDER_MISSING: &str = "chronicle/20260901/desktop/090000_60";
const QUARANTINED: &str = "chronicle/20261003/observer/failed/090000_60/1700000000000/audio.ogg";

/// A journal with one problem of each kind, each on a day of its own.
struct Bed(tempfile::TempDir);

impl Bed {
    fn new() -> Self {
        let bed = Self::healthy();
        bed.write(
            &format!("{DAMAGED}/mic_audio.jsonl"),
            "{\"text\":\"ok\"}\n{broken\n",
        );
        for rel in [MISSING, OLDER_MISSING] {
            bed.write(
                &format!("{rel}/mic_audio.jsonl"),
                "{\"raw\":\"mic_audio.flac\"}\n",
            );
        }
        bed.write(QUARANTINED, "stranded");
        bed
    }

    fn healthy() -> Self {
        let bed = Self(tempfile::tempdir().unwrap());
        bed.write(
            "config/journal.json",
            r#"{"setup":{"completed_at":1700000000000},"identity":{"timezone":"UTC"}}"#,
        );
        for day in [
            NEWEST, READ_NEXT, "20261003", "20261002", "20261001", "20260901",
        ] {
            fs::create_dir_all(bed.path(&format!("chronicle/{day}/desktop/090000_60"))).unwrap();
        }
        bed
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.0.path().join(rel)
    }

    fn write(&self, rel: &str, text: &str) {
        fs::create_dir_all(self.path(rel).parent().unwrap()).unwrap();
        fs::write(self.path(rel), text).unwrap();
    }

    fn scan(&self, scope: IntegrityScopeKind, budget: Duration) -> IntegrityReceipt {
        run_integrity_scan(
            self.0.path(),
            IntegrityScanOptions {
                scope,
                budget,
                recent_days: 1,
                rolling_older_days: 1,
            },
        )
        .unwrap()
    }

    fn full(&self) -> IntegrityReceipt {
        self.scan(IntegrityScopeKind::Full, DEFAULT_SCAN_BUDGET)
    }

    /// A pass that reads the two newest days and none with a problem.
    fn pass_elsewhere(&self) -> IntegrityReceipt {
        let mut saved = read_integrity_receipt(self.0.path());
        saved.rolling_cursor_day = Some(READ_NEXT.to_owned());
        write_integrity_receipt(self.0.path(), &saved).unwrap();
        let receipt = self.scan(IntegrityScopeKind::Routine, DEFAULT_SCAN_BUDGET);
        assert_eq!(receipt.days_checked, 2);
        assert_eq!(receipt.rolling_cursor_day.as_deref(), Some("20261003"));
        receipt
    }
}

/// What a receipt lists of a day, by kind and path. A nearly full disk on the
/// machine running this adds a finding of its own.
fn listed(receipt: &IntegrityReceipt) -> Vec<(String, String)> {
    let mut listed: Vec<_> = receipt
        .findings
        .iter()
        .filter(|finding| finding.day.is_some())
        .map(|finding| (finding.kind.clone(), finding.path.clone().unwrap()))
        .chain(
            receipt
                .older_missing_originals
                .iter()
                .map(|older| ("older_missing".to_owned(), older.path.clone())),
        )
        .collect();
    listed.sort();
    listed
}

fn everything() -> Vec<(String, String)> {
    [
        (
            "damaged_transcript_jsonl",
            format!("{DAMAGED}/mic_audio.jsonl"),
        ),
        ("missing_original", MISSING.to_owned()),
        ("older_missing", OLDER_MISSING.to_owned()),
        ("quarantined_ingest", QUARANTINED.to_owned()),
    ]
    .map(|(kind, path)| (kind.to_owned(), path))
    .to_vec()
}

#[test]
fn damage_stays_listed_while_default_passes_read_other_days() {
    let bed = Bed(tempfile::tempdir().unwrap());
    bed.write(
        "config/journal.json",
        r#"{"setup":{"completed_at":1700000000000},"identity":{"timezone":"UTC"}}"#,
    );
    for month in 1..=4 {
        for day in 1..=23 {
            fs::create_dir_all(bed.path(&format!(
                "chronicle/2026{month:02}{day:02}/desktop/090000_60"
            )))
            .unwrap();
        }
    }
    let rel = "chronicle/20260201/desktop/090000_60/mic_audio.jsonl";
    bed.write(rel, "{broken\n");

    let mut days_checked = Vec::new();
    for _ in 0..4 {
        let receipt = run_integrity_scan(bed.0.path(), IntegrityScanOptions::default()).unwrap();
        assert_eq!(
            listed(&receipt),
            [("damaged_transcript_jsonl".to_owned(), rel.to_owned())]
        );
        assert_ne!(receipt.state, IntegrityState::Ok);
        days_checked.push(receipt.days_checked);
    }
    // Every other pass reads the two oldest days instead of the damaged one.
    assert_eq!(days_checked, [90, 32, 90, 32]);
}

#[test]
fn every_kind_of_problem_outlives_passes_that_read_other_days() {
    let bed = Bed::new();
    assert_eq!(listed(&bed.full()), everything());
    // Once round every older day, and one more.
    for pass in 0..6 {
        let receipt = bed.scan(IntegrityScopeKind::Routine, DEFAULT_SCAN_BUDGET);
        assert_eq!(receipt.days_checked, 2, "pass {pass}");
        assert_eq!(listed(&receipt), everything(), "pass {pass}");
        assert_eq!(receipt.state, IntegrityState::NeedsAttention);
    }
    assert_eq!(listed(&bed.full()), everything());
}

#[test]
fn a_problem_that_is_settled_clears_on_a_pass_that_does_not_read_its_day() {
    type Settle = fn(&Bed);
    let acknowledge = |bed: &Bed, rel: &str| {
        record_original_missing_acknowledged(&bed.path(rel), None, 1_700_000_000_000).unwrap();
    };
    let cases: [(&str, &str, Settle); 10] = [
        ("lines set aside", DAMAGED, |bed| {
            quarantine_damaged_jsonl_lines(&bed.path(DAMAGED).join("mic_audio.jsonl")).unwrap();
        }),
        ("transcript removed", DAMAGED, |bed| {
            fs::remove_file(bed.path(DAMAGED).join("mic_audio.jsonl")).unwrap();
        }),
        ("segment removed", DAMAGED, |bed| {
            fs::remove_dir_all(bed.path(DAMAGED)).unwrap();
        }),
        ("segment deleted", DAMAGED, |bed| {
            let outcome = solstone_core_retention::door::remove_segments(
                bed.0.path(),
                &[target("20261002")],
                "2026-11-20T00:00:00Z",
                solstone_core_retention::tombstone::RemovalReason::OwnerSegmentDelete,
                "sha256:abc",
            );
            assert!(outcome.targets[0].not_removed.is_empty(), "{outcome:?}");
            assert!(bed.path(DAMAGED).join("tombstone.json").exists());
        }),
        ("day removed", DAMAGED, |bed| {
            fs::remove_dir_all(bed.path("chronicle/20261002")).unwrap();
        }),
        ("original back", MISSING, |bed| {
            fs::write(bed.path(MISSING).join("mic_audio.flac"), "audio").unwrap();
        }),
        ("older original back", OLDER_MISSING, |bed| {
            fs::write(bed.path(OLDER_MISSING).join("mic_audio.flac"), "audio").unwrap();
        }),
        ("older segment removed", OLDER_MISSING, |bed| {
            fs::remove_dir_all(bed.path(OLDER_MISSING)).unwrap();
        }),
        ("quarantined file gone", QUARANTINED, |bed| {
            fs::remove_file(bed.path(QUARANTINED)).unwrap();
        }),
        ("nothing", "none", |_| {}),
    ];
    let mut wrong = Vec::new();
    let mut check = |name: &str, bed: &Bed, settled: &str| {
        let mut left = everything();
        left.retain(|(_, path)| !path.starts_with(settled));
        let now = listed(&bed.pass_elsewhere());
        if now != left {
            wrong.push(format!("{name}: {now:?}"));
        }
    };
    for (name, settled, settle) in cases {
        let bed = Bed::new();
        bed.full();
        settle(&bed);
        check(name, &bed, settled);
    }
    for rel in [MISSING, OLDER_MISSING] {
        let bed = Bed::new();
        bed.full();
        acknowledge(&bed, rel);
        check("acknowledged", &bed, rel);
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The one segment of a day in [`Bed`].
fn target(day: &str) -> Target {
    Target {
        day: day.to_owned(),
        stream: "desktop".to_owned(),
        dir: "090000_60".to_owned(),
    }
}

#[test]
fn a_repair_clears_only_its_own_file_of_a_segment() {
    let bed = Bed::new();
    let other = format!("{DAMAGED}/sys_audio.jsonl");
    bed.write(&other, "{broken\n");
    let mut all = everything();
    all.push(("damaged_transcript_jsonl".to_owned(), other));
    all.sort();
    assert_eq!(listed(&bed.full()), all);
    assert_eq!(listed(&bed.pass_elsewhere()), all);

    let repaired = format!("{DAMAGED}/mic_audio.jsonl");
    quarantine_damaged_jsonl_lines(&bed.path(&repaired)).unwrap();
    all.retain(|(_, path)| *path != repaired);
    assert_eq!(listed(&bed.pass_elsewhere()), all);
}

#[test]
fn a_chronicle_that_is_out_of_reach_settles_nothing() {
    let bed = Bed::new();
    bed.full();
    let away = bed.path("away");
    fs::rename(bed.path("chronicle"), &away).unwrap();
    // A quarantined file is listed only while it is there.
    let mut left = everything();
    left.retain(|(kind, _)| kind != "quarantined_ingest");
    assert_eq!(listed(&bed.full()), left);
    // A drive that is mounted there leaves an empty folder behind.
    fs::create_dir(bed.path("chronicle")).unwrap();
    assert_eq!(listed(&bed.full()), left);
    fs::remove_dir(bed.path("chronicle")).unwrap();
    fs::rename(&away, bed.path("chronicle")).unwrap();
    assert_eq!(listed(&bed.full()), everything());
}

#[test]
fn a_file_whose_damage_changed_is_listed_once_as_it_is_now() {
    for scope in [IntegrityScopeKind::Routine, IntegrityScopeKind::Continue] {
        let bed = Bed::new();
        let mut saved = bed.full();
        bed.write(
            &format!("{DAMAGED}/mic_audio.jsonl"),
            "{\"text\":\"ok\"}\n{broken\n{broken\n{broken\n",
        );
        // Continuing from the oldest day reads nothing newer.
        saved.rolling_cursor_day = Some("20260901".to_owned());
        write_integrity_receipt(bed.0.path(), &saved).unwrap();
        let receipt = bed.scan(scope, DEFAULT_SCAN_BUDGET);
        assert_eq!(listed(&receipt), everything(), "{scope:?}");
        let damaged: Vec<_> = receipt
            .findings
            .iter()
            .filter(|finding| finding.kind == "damaged_transcript_jsonl")
            .map(|finding| finding.damaged_lines)
            .collect();
        assert_eq!(damaged, [Some(3)], "{scope:?}");
    }
}

#[test]
fn a_pass_that_runs_out_of_time_keeps_what_it_did_not_get_to() {
    let bed = Bed::new();
    // The newest day, where the pass stops, has a problem too.
    let newest = format!("chronicle/{NEWEST}/desktop/090000_60/mic_audio.jsonl");
    bed.write(&newest, "{broken\n");
    let mut all = everything();
    all.push(("damaged_transcript_jsonl".to_owned(), newest.clone()));
    all.sort();
    assert_eq!(listed(&bed.full()), all);

    for scope in [
        IntegrityScopeKind::Routine,
        IntegrityScopeKind::Continue,
        IntegrityScopeKind::Full,
    ] {
        let receipt = bed.scan(scope, Duration::ZERO);
        assert!(receipt.incomplete, "{scope:?}");
        assert_eq!(receipt.segments_checked, 0, "{scope:?}");
        assert_eq!(listed(&receipt), all, "{scope:?}");
    }

    // Looking again has time of its own, so a repair is known at once.
    quarantine_damaged_jsonl_lines(&bed.path(DAMAGED).join("mic_audio.jsonl")).unwrap();
    all.retain(|(_, path)| !path.starts_with(DAMAGED));
    let receipt = bed.scan(IntegrityScopeKind::Routine, Duration::ZERO);
    assert_eq!(listed(&receipt), all);

    // When that runs out as well, it stops, so a removal isn't known yet.
    fs::remove_dir_all(bed.path(&newest).parent().unwrap()).unwrap();
    let saved = read_integrity_receipt(bed.0.path());
    let inspector = SegmentInspector {
        journal: bed.0.path(),
        originals: &Originals::new(bed.0.path()),
        import_no_orig: &BTreeSet::new(),
        trashed_segments: &BTreeSet::new(),
        started: Instant::now().checked_sub(RECHECK_BUDGET).unwrap(),
        budget: RECHECK_BUDGET,
    };
    assert!(inspector.out_of_time());
    let left = |settled_days: &[&str]| {
        let mut found = Found::default();
        let settled_days = settled_days.iter().copied().collect();
        inspector.look_again(&saved, &settled_days, true, &mut found);
        listed(&IntegrityReceipt {
            findings: found.findings,
            older_missing_originals: found.older_missing,
            ..saved.clone()
        })
    };
    assert_eq!(left(&[]), all);
    // A day that was read in full needs no second look.
    all.retain(|(_, path)| *path != newest);
    assert_eq!(left(&[NEWEST]), all);
    // A walk that took that long leaves the second look its time.
    assert!(!inspector.with_new_time().out_of_time());
}

#[cfg(unix)]
#[test]
fn a_day_that_cannot_be_read_in_full_clears_only_what_could_be() {
    use std::os::unix::fs::PermissionsExt;
    let shut = "chronicle/20261120/desktop/100000_60";
    let open = "chronicle/20261120/desktop/110000_60";
    let unrepaired = "chronicle/20261120/desktop/120000_60";
    let bed = Bed::healthy();
    for rel in [shut, open, unrepaired] {
        bed.write(&format!("{rel}/mic_audio.jsonl"), "{broken\n");
    }
    let damaged = |rel: &str| {
        (
            "damaged_transcript_jsonl".to_owned(),
            format!("{rel}/mic_audio.jsonl"),
        )
    };
    let all = [shut, open, unrepaired].map(damaged);
    assert_eq!(listed(&bed.full()), all);

    quarantine_damaged_jsonl_lines(&bed.path(open).join("mic_audio.jsonl")).unwrap();
    let mode =
        |mode| fs::set_permissions(bed.path(shut), fs::Permissions::from_mode(mode)).unwrap();
    for scope in [IntegrityScopeKind::Routine, IntegrityScopeKind::Full] {
        mode(0o000);
        assert!(fs::read_dir(bed.path(shut)).is_err(), "run without root");
        let receipt = bed.scan(scope, DEFAULT_SCAN_BUDGET);
        mode(0o755);
        assert_eq!(receipt.days_unreadable, 1, "{scope:?}");
        assert!(receipt.incomplete, "{scope:?}");
        let left = [shut, unrepaired].map(damaged);
        assert_eq!(listed(&receipt), left, "{scope:?}");
    }

    for rel in [shut, unrepaired] {
        quarantine_damaged_jsonl_lines(&bed.path(rel).join("mic_audio.jsonl")).unwrap();
    }
    assert!(listed(&bed.full()).is_empty());
}

#[test]
fn looking_again_does_not_count_as_coverage() {
    let coverage = |bed: &Bed| {
        bed.full();
        (0..6)
            .map(|_| {
                let receipt = bed.scan(IntegrityScopeKind::Routine, DEFAULT_SCAN_BUDGET);
                (
                    receipt.days_checked,
                    receipt.segments_checked,
                    receipt.incomplete,
                    receipt.full_coverage_complete,
                    receipt.rolling_cursor_day,
                )
            })
            .collect::<Vec<_>>()
    };
    let healthy = coverage(&Bed::healthy());
    assert_eq!(healthy[0].0, 2);
    assert_eq!(coverage(&Bed::new()), healthy);
}
