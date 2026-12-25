// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::super::{
    ChecksumVerifyOptions, IntegrityReceipt, IntegrityScanOptions, IntegrityScopeKind,
    IntegrityState, read_integrity_receipt, run_integrity_scan, verify_kept_originals,
};
use super::*;
use serde_json::json;
use sha2::{Digest, Sha256};

const DAY: &str = "20261120";
const OLD_DAY: &str = "20261002";
const STREAM: &str = "import.document";
const DIR: &str = "100000_60";
const NO_LIMIT: Duration = Duration::from_secs(60);

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn target(day: &str) -> Target {
    Target {
        day: day.into(),
        stream: STREAM.into(),
        dir: DIR.into(),
    }
}

struct Bed(tempfile::TempDir);

impl Bed {
    fn new() -> Self {
        let bed = Self(tempfile::tempdir().unwrap());
        bed.write(
            "config/journal.json",
            br#"{"setup":{"completed_at":1700000000000},"identity":{"timezone":"UTC"}}"#,
        );
        bed
    }

    fn root(&self) -> &Path {
        self.0.path()
    }

    fn write(&self, rel: &str, bytes: &[u8]) {
        let path = self.root().join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn original(&self, day: &str, name: &str, bytes: &[u8]) {
        self.write(&rel(day, name), bytes);
    }

    /// What arrived, by name, as `ingest.json` keeps it.
    fn arrived(&self, day: &str, files: &[(&str, &[u8])]) {
        let files: serde_json::Map<String, Value> = files
            .iter()
            .map(|(name, bytes)| ((*name).to_owned(), json!({ "sha256": sha(bytes) })))
            .collect();
        self.write(
            &rel(day, "ingest.json"),
            json!({ "files": files }).to_string().as_bytes(),
        );
    }

    fn check(&self, name: &str) -> OriginalCheck {
        Originals::new(self.root()).check(&target(DAY), name, NO_LIMIT)
    }

    fn scan(&self, scope: IntegrityScopeKind) -> IntegrityReceipt {
        run_integrity_scan(
            self.root(),
            IntegrityScanOptions {
                scope,
                ..Default::default()
            },
        )
        .unwrap()
    }

    fn verify(&self) -> IntegrityReceipt {
        verify_kept_originals(self.root(), ChecksumVerifyOptions::default()).unwrap()
    }

    fn seed(&self, findings: Vec<IntegrityFinding>) {
        let mut receipt = self.scan(IntegrityScopeKind::Full);
        receipt.findings.extend(findings);
        write_integrity_receipt(self.root(), &receipt).unwrap();
    }

    /// Continue from the older of two days, so the newer one isn't visited.
    fn continue_past(&self, day: &str) -> IntegrityReceipt {
        let path = self.root().join("health/integrity.json");
        let mut saved: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        saved["rolling_cursor_day"] = json!(OLD_DAY);
        fs::write(path, saved.to_string()).unwrap();
        assert!(day > OLD_DAY);
        let receipt = self.scan(IntegrityScopeKind::Continue);
        assert_eq!(receipt.days_checked, 1);
        receipt
    }
}

fn rel(day: &str, name: &str) -> String {
    format!("chronicle/{day}/{STREAM}/{DIR}/{name}")
}

fn found<'r>(receipt: &'r IntegrityReceipt, name: &str) -> Vec<&'r IntegrityFinding> {
    receipt
        .findings
        .iter()
        .filter(|finding| is_original_finding(finding) && finding.file.as_deref() == Some(name))
        .collect()
}

/// A finding as versions before this one saved it.
fn old_finding(kind: &str, name: &str) -> IntegrityFinding {
    let mut finding = IntegrityFinding::base(1, kind);
    finding.path = Some(rel(DAY, name));
    finding.day = Some(DAY.into());
    finding.stream = Some(STREAM.into());
    finding.segment = Some(DIR.into());
    finding.file = Some(name.into());
    finding
}

fn attachment(extension: &str) -> String {
    format!("att_{}.{extension}", "a".repeat(64))
}

#[test]
fn an_original_is_damaged_when_it_is_empty_or_its_checksum_differs() {
    let bed = Bed::new();
    bed.arrived(
        DAY,
        &[
            ("changed.pdf", b"before"),
            ("same.pdf", b"same"),
            ("listed.docx", b"before"),
            ("cut.csv", b"a,b"),
            ("blank.csv", b""),
            ("changed.flac", b"before"),
            ("same.flac", b"same"),
        ],
    );
    let kept_attachment = attachment("pdf");
    let table_attachment = attachment("csv");
    for (name, bytes, damaged) in [
        ("original.pdf", &b""[..], Some(EMPTY)),
        ("original.docx", b"", Some(EMPTY)),
        (&kept_attachment, b"", Some(EMPTY)),
        ("listed.docx", b"", Some(EMPTY)),
        ("audio.flac", b"", Some(EMPTY)),
        ("changed.pdf", b"after", Some(MISMATCH)),
        ("changed.flac", b"after", Some(MISMATCH)),
        ("cut.csv", b"", Some(MISMATCH)),
        ("same.pdf", b"same", None),
        ("same.flac", b"same", None),
        ("blank.csv", b"", None),
        ("original.html", b"", None),
        (&table_attachment, b"", None),
        ("original.epub", b"nothing saved about it", None),
        ("screen.webm", b"nothing saved about it", None),
        ("notes.txt", b"", None),
    ] {
        bed.original(DAY, name, bytes);
        match (bed.check(name), damaged) {
            (OriginalCheck::Damaged(finding), Some(kind)) => {
                assert_eq!(finding.kind, kind, "{name}");
                assert_eq!(finding.path, Some(rel(DAY, name)), "{name}");
                assert_eq!(finding.can_trash, None, "{name}");
                if kind == MISMATCH {
                    assert_eq!(finding.size_bytes, Some(bytes.len() as u64), "{name}");
                }
            }
            (OriginalCheck::NotProven(None), None) => {}
            (check, _) => panic!("{name}: {check:?}"),
        }
    }
    assert!(matches!(bed.check("gone.pdf"), OriginalCheck::Missing));
}

#[test]
fn an_empty_document_the_segment_does_not_keep_is_listed_without_a_move() {
    let bed = Bed::new();
    bed.original(DAY, "stray.pdf", b"");
    let OriginalCheck::NotProven(Some(finding)) = bed.check("stray.pdf") else {
        panic!("listed, not movable");
    };
    assert_eq!(finding.can_trash, Some(false));

    bed.original(OLD_DAY, "original.pdf", b"%PDF");
    for receipt in [
        bed.scan(IntegrityScopeKind::Full),
        read_integrity_receipt(bed.root()),
        bed.verify(),
        bed.continue_past(DAY),
    ] {
        let listed = found(&receipt, "stray.pdf");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].can_trash, Some(false));
    }
}

#[test]
fn an_imported_document_is_checked_against_the_source_its_import_read() {
    let bed = Bed::new();
    let source = json!({ "source_sha256": sha(b"what was read") }).to_string();
    bed.original(DAY, "document_source.json", source.as_bytes());
    bed.original(DAY, "original.pdf", b"what was read");
    assert!(matches!(
        bed.check("original.pdf"),
        OriginalCheck::NotProven(None)
    ));
    assert_eq!(bed.verify().checksums.unwrap().checksums_verified, 1);

    bed.original(DAY, "original.pdf", b"what is there");
    let receipt = bed.verify();
    let listed = found(&receipt, "original.pdf");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].kind, MISMATCH);
    assert_eq!(listed[0].size_bytes, Some(13));
    assert_eq!(listed[0].modality.as_deref(), Some("document"));

    // It says nothing of another file beside it.
    bed.original(DAY, "other.pdf", b"another");
    assert!(matches!(
        bed.check("other.pdf"),
        OriginalCheck::NotProven(None)
    ));
}

#[cfg(unix)]
#[test]
fn a_link_is_never_an_original() {
    let bed = Bed::new();
    bed.arrived(DAY, &[("original.pdf", b"before")]);
    bed.write("elsewhere.pdf", b"");
    std::os::unix::fs::symlink(
        bed.root().join("elsewhere.pdf"),
        bed.root().join(rel(DAY, "original.pdf")),
    )
    .unwrap();
    assert!(matches!(
        bed.check("original.pdf"),
        OriginalCheck::NotProven(None)
    ));
    bed.seed(vec![old_finding(MISMATCH, "original.pdf")]);
    assert!(found(&bed.scan(IntegrityScopeKind::Routine), "original.pdf").is_empty());
}

#[test]
fn proof_that_cannot_be_read_is_not_taken_for_none() {
    let bed = Bed::new();
    bed.original(DAY, "original.pdf", b"now");
    bed.write(&rel(DAY, "ingest.json"), b"{cut off");
    assert!(matches!(bed.check("original.pdf"), OriginalCheck::Unknown));
    bed.original(DAY, "audio.flac", b"now");
    assert!(matches!(bed.check("audio.flac"), OriginalCheck::Unknown));

    let mut prior = old_finding(MISMATCH, "original.pdf");
    prior.expected_sha256 = Some(sha(b"before"));
    bed.seed(vec![prior]);
    for receipt in [bed.scan(IntegrityScopeKind::Full), bed.verify()] {
        assert_eq!(found(&receipt, "original.pdf").len(), 1);
    }

    // The same for a recording whose checksum an import kept.
    fs::remove_file(bed.root().join(rel(DAY, "ingest.json"))).unwrap();
    assert!(matches!(
        bed.check("audio.flac"),
        OriginalCheck::NotProven(None)
    ));
    bed.write("imports/one/import.json", b"{cut off");
    assert!(matches!(bed.check("audio.flac"), OriginalCheck::Unknown));
    bed.write("imports/one/import.json", b"{}");
    bed.write("imports/one/tiles", b"not a folder");
    assert!(matches!(bed.check("audio.flac"), OriginalCheck::Unknown));
    assert!(matches!(
        Originals::new(bed.root()).check(&target(DAY), "original.pdf", Duration::ZERO),
        OriginalCheck::NotProven(None)
    ));
}

#[test]
fn an_empty_document_keeps_its_finding_while_what_names_it_cannot_be_read() {
    let bed = Bed::new();
    bed.original(OLD_DAY, "original.pdf", b"%PDF");
    bed.arrived(DAY, &[("report.docx", b"before")]);
    bed.original(DAY, "report.docx", b"");
    let listed = bed.scan(IntegrityScopeKind::Full);
    assert_eq!(found(&listed, "report.docx")[0].can_trash, None);

    bed.write(&rel(DAY, "ingest.json"), b"{cut off");
    assert!(matches!(bed.check("report.docx"), OriginalCheck::Unknown));
    for receipt in [
        bed.scan(IntegrityScopeKind::Full),
        bed.scan(IntegrityScopeKind::Routine),
        bed.verify(),
        bed.continue_past(DAY),
    ] {
        let listed = found(&receipt, "report.docx");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].can_trash, None);
    }

    // A name that says it is kept needs no record.
    bed.original(DAY, "original.pdf", b"");
    assert!(matches!(
        bed.check("original.pdf"),
        OriginalCheck::Damaged(_)
    ));
}

#[test]
fn an_empty_original_stays_listed_whatever_becomes_of_its_checksum() {
    let bed = Bed::new();
    bed.arrived(DAY, &[("audio.flac", b"before")]);
    bed.original(DAY, "audio.flac", b"");
    assert_eq!(found(&bed.verify(), "audio.flac").len(), 1);
    bed.arrived(DAY, &[("audio.flac", b"")]);
    assert_eq!(found(&bed.verify(), "audio.flac").len(), 1);
    fs::remove_file(bed.root().join(rel(DAY, "ingest.json"))).unwrap();
    assert_eq!(found(&bed.verify(), "audio.flac").len(), 1);

    // The same when an older version listed it as changed.
    let mut prior = old_finding(MISMATCH, "audio.flac");
    prior.expected_sha256 = Some(sha(b"before"));
    let mut receipt = read_integrity_receipt(bed.root());
    receipt.findings = vec![prior];
    write_integrity_receipt(bed.root(), &receipt).unwrap();
    assert_eq!(found(&bed.verify(), "audio.flac").len(), 1);
}

#[test]
fn an_empty_original_stays_listed_while_its_day_waits_its_turn() {
    let bed = Bed::new();
    bed.arrived(OLD_DAY, &[("audio.flac", b"full")]);
    bed.original(OLD_DAY, "audio.flac", b"");
    bed.original(DAY, "screen.webm", b"kept");
    let newest_day = || {
        let options = IntegrityScanOptions {
            recent_days: 1,
            rolling_older_days: 0,
            ..IntegrityScanOptions::default()
        };
        let receipt = run_integrity_scan(bed.root(), options).unwrap();
        assert_eq!(receipt.days_checked, 1);
        receipt
    };
    assert_eq!(found(&bed.verify(), "audio.flac").len(), 1);
    for _ in 0..2 {
        assert_eq!(found(&newest_day(), "audio.flac").len(), 1);
    }
    bed.original(OLD_DAY, "audio.flac", b"full");
    assert!(found(&newest_day(), "audio.flac").is_empty());
}

#[test]
fn a_check_of_the_originals_clears_an_empty_one_that_was_restored() {
    let bed = Bed::new();
    bed.arrived(DAY, &[("audio.flac", b"full"), ("report.docx", b"full")]);
    for name in ["audio.flac", "report.docx"] {
        bed.original(DAY, name, b"");
        assert_eq!(found(&bed.verify(), name).len(), 1);
        bed.original(DAY, name, b"full");
        assert!(found(&bed.verify(), name).is_empty());
    }
    assert_eq!(bed.verify().checksums.unwrap().checksums_verified, 2);
}

#[test]
fn a_restored_file_is_not_called_empty_when_its_proof_cannot_be_read() {
    let bed = Bed::new();
    bed.write("imports/one/import.json", b"{cut off");
    bed.original(DAY, "audio.flac", b"");
    assert_eq!(
        found(&bed.scan(IntegrityScopeKind::Full), "audio.flac").len(),
        1
    );
    assert_eq!(
        found(&bed.scan(IntegrityScopeKind::Routine), "audio.flac").len(),
        1
    );
    bed.original(DAY, "audio.flac", b"full");
    assert!(matches!(bed.check("audio.flac"), OriginalCheck::Unknown));
    assert!(found(&bed.scan(IntegrityScopeKind::Routine), "audio.flac").is_empty());

    // With no time left to read it, only what its size disproves goes.
    bed.arrived(DAY, &[("audio.flac", b"full")]);
    let again = |kind| {
        Originals::new(bed.root()).recheck(
            &old_finding(kind, "audio.flac"),
            std::time::Instant::now(),
            std::time::Duration::ZERO,
        )
    };
    assert!(again(EMPTY).is_none());
    assert!(again(MISMATCH).is_some());
}

#[test]
fn a_finding_is_looked_up_where_its_path_says() {
    let bed = Bed::new();
    let folder = format!("chronicle/{DAY}/_default/{DIR}");
    bed.write(&format!("{folder}/audio.flac"), b"");
    let mut prior = old_finding(EMPTY, "audio.flac");
    prior.path = Some(format!("{folder}/audio.flac"));
    prior.stream = Some("_default".into());
    let now = Originals::new(bed.root()).recheck(&prior, Instant::now(), NO_LIMIT);
    assert_eq!(now.unwrap().path, prior.path);
}

#[test]
fn a_check_without_time_to_read_the_file_says_nothing_of_it() {
    let bed = Bed::new();
    bed.arrived(DAY, &[("original.pdf", b"before")]);
    bed.original(DAY, "original.pdf", b"after");
    assert!(matches!(
        Originals::new(bed.root()).check(&target(DAY), "original.pdf", Duration::ZERO),
        OriginalCheck::Unknown
    ));
}

#[test]
fn an_import_names_a_recording_by_the_key_of_its_segment() {
    let bed = Bed::new();
    let dir = format!("{DIR}_summary");
    let tile = json!({ "day": DAY, "segment_key": DIR,
        "parts": [{ "stored_name": "audio.flac", "sha256": sha(b"before") }] });
    bed.write(
        "imports/one/tiles/0.intent.json",
        tile.to_string().as_bytes(),
    );
    bed.write(
        &format!("chronicle/{DAY}/{STREAM}/{dir}/audio.flac"),
        b"after",
    );
    let target = Target { dir, ..target(DAY) };
    assert!(matches!(
        Originals::new(bed.root()).check(&target, "audio.flac", NO_LIMIT),
        OriginalCheck::Damaged(finding) if finding.kind == MISMATCH
    ));
}

#[test]
fn a_damaged_original_is_listed_once_however_often_it_is_looked_at() {
    let bed = Bed::new();
    let names = ["cut.csv", "original.pdf", "audio.flac", "changed.docx"];
    let arrived: Vec<(&str, &[u8])> = names.iter().map(|name| (*name, &b"full"[..])).collect();
    bed.arrived(DAY, &arrived);
    for name in names {
        bed.original(DAY, name, if name == "changed.docx" { b"cut" } else { b"" });
    }
    bed.original(OLD_DAY, "original.pdf", b"%PDF");

    let mut receipts = vec![bed.scan(IntegrityScopeKind::Full), bed.verify()];
    for scope in [
        IntegrityScopeKind::Routine,
        IntegrityScopeKind::Full,
        IntegrityScopeKind::Routine,
    ] {
        receipts.push(bed.scan(scope));
    }
    receipts.push(bed.continue_past(DAY));
    receipts.push(bed.verify());
    for (pass, receipt) in receipts.iter().enumerate() {
        for name in names {
            // Only a check of the originals reads a file that hasn't been listed.
            if pass == 0 && name == "changed.docx" {
                assert!(found(receipt, name).is_empty());
                continue;
            }
            let kind = match name {
                "original.pdf" | "audio.flac" => EMPTY,
                _ => MISMATCH,
            };
            let kinds: Vec<_> = found(receipt, name).iter().map(|f| &f.kind).collect();
            assert_eq!(kinds, [kind], "pass {pass}: {name}");
        }
    }
}

#[test]
fn a_finding_goes_once_its_file_is_what_arrived() {
    let bed = Bed::new();
    bed.arrived(
        DAY,
        &[("original.pdf", b"before"), ("audio.flac", b"before")],
    );
    for name in ["original.pdf", "audio.flac"] {
        bed.original(DAY, name, b"after");
    }
    let receipt = bed.verify();
    assert_eq!(receipt.state, IntegrityState::NeedsAttention);
    assert_eq!(found(&receipt, "original.pdf").len(), 1);
    for name in ["original.pdf", "audio.flac"] {
        bed.original(DAY, name, b"before");
    }
    let receipt = bed.scan(IntegrityScopeKind::Routine);
    assert!(receipt.findings.iter().all(|f| !is_original_finding(f)));

    // It is the checksum saved now that counts, not the one in the finding.
    bed.original(DAY, "original.pdf", b"after");
    assert_eq!(found(&bed.verify(), "original.pdf").len(), 1);
    bed.arrived(DAY, &[("original.pdf", b"after")]);
    let receipt = bed.scan(IntegrityScopeKind::Routine);
    assert!(found(&receipt, "original.pdf").is_empty());
}

#[test]
fn an_empty_table_an_older_version_listed_is_not_listed_any_more() {
    let bed = Bed::new();
    for name in ["original.csv", "original.pdf"] {
        bed.original(DAY, name, b"");
    }
    bed.original(OLD_DAY, "original.pdf", b"%PDF");
    let seed = || {
        bed.seed(vec![old_finding(EMPTY, "original.csv")]);
        let saved = fs::read_to_string(bed.root().join("health/integrity.json")).unwrap();
        assert!(saved.contains("original.csv"));
    };
    seed();
    let read = read_integrity_receipt(bed.root());
    let verified = bed.verify();
    seed();
    let continued = bed.continue_past(DAY);
    for receipt in [read, verified, continued] {
        assert!(found(&receipt, "original.csv").is_empty());
        assert_eq!(found(&receipt, "original.pdf").len(), 1);
    }

    bed.original(DAY, "original.pdf", b"%PDF replaced");
    assert!(found(&bed.continue_past(DAY), "original.pdf").is_empty());
}

#[test]
fn what_left_its_place_is_not_read_back_from_the_receipt() {
    let bed = Bed::new();
    bed.original(DAY, "original.pdf", b"");
    let mut upload = IntegrityFinding::base(1, "quarantined_ingest");
    upload.path = Some(format!("chronicle/{DAY}/observer/failed/one.bin"));
    let mut facet = IntegrityFinding::base(2, "undeclared_facet");
    facet.path = Some("facets/garden".into());
    let mut lost = IntegrityFinding::base(1, "missing_original");
    lost.path = Some(format!("chronicle/{DAY}/{STREAM}/110000_60"));
    bed.seed(vec![
        old_finding(EMPTY, "audio.flac"),
        upload,
        facet,
        lost.clone(),
    ]);
    let receipt = read_integrity_receipt(bed.root());
    let left: Vec<_> = receipt
        .findings
        .iter()
        .filter(|finding| finding.kind != "low_disk_space")
        .map(|finding| finding.path.clone().unwrap())
        .collect();
    assert_eq!(left.len(), 2);
    assert!(left.contains(&rel(DAY, "original.pdf")));
    assert!(left.contains(&lost.path.unwrap()));
}

#[test]
fn an_older_finding_says_what_its_file_is() {
    let bed = Bed::new();
    for name in ["original.pdf", "audio.flac", "screen.webm"] {
        bed.original(DAY, name, b"changed");
    }
    bed.seed(vec![
        old_finding(MISMATCH, "original.pdf"),
        old_finding(MISMATCH, "audio.flac"),
        old_finding(MISMATCH, "screen.webm"),
    ]);
    let receipt = read_integrity_receipt(bed.root());
    for (name, modality) in [
        ("original.pdf", "document"),
        ("audio.flac", "audio"),
        ("screen.webm", "screen"),
    ] {
        assert_eq!(found(&receipt, name)[0].modality.as_deref(), Some(modality));
    }
}

#[test]
fn a_settled_finding_is_replaced_and_the_others_stay() {
    let bed = Bed::new();
    for name in ["stray.pdf", "original.pdf"] {
        bed.original(DAY, name, b"");
    }
    bed.seed(vec![]);
    let OriginalCheck::NotProven(Some(now)) = bed.check("stray.pdf") else {
        panic!("listed, not movable");
    };
    settle_original_finding(bed.root(), &target(DAY), "stray.pdf", Some(*now)).unwrap();
    assert_eq!(
        found(&read_integrity_receipt(bed.root()), "stray.pdf").len(),
        1
    );
    settle_original_finding(bed.root(), &target(DAY), "stray.pdf", None).unwrap();
    let receipt = read_integrity_receipt(bed.root());
    assert!(found(&receipt, "stray.pdf").is_empty());
    assert_eq!(found(&receipt, "original.pdf").len(), 1);
}
