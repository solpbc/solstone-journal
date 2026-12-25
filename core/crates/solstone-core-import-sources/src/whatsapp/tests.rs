// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use serde_json::{Value, json};
use std::fs::{self, File};
use std::io::Write;

const ID: &str = "20261003_101010";
fn options() -> Selection {
    Selection::from([
        ("you".into(), short(&["Mira"])),
        ("chats".into(), "all".into()),
    ])
}
fn review(dir: &Path, choices: &Selection) -> ProductPlan {
    plan(
        &dir.join("chat"),
        dir,
        choices,
        &TimeZone::get("America/Denver").unwrap(),
        "2026-10-03".parse().unwrap(),
        ID,
    )
    .unwrap()
    .remove(0)
}

#[test]
fn dates_require_evidence_and_invalid_headers_break_attribution() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    let text = "\u{200e}[03/04/24, 11:59:01\u{202f}PM] Mira: first\nsecond\n[03/04/24, 11:99:00 PM] Kay: lost\ncontinuation\n[04/04/24, 12:01:00 AM] Kay: next";
    fs::write(root.join("chat"), text).unwrap();
    let mut choices = options();
    assert!(!review(root, &choices).ready);
    choices.insert("order".into(), "day".into());
    let p = review(root, &choices);
    assert_eq!(p.entries, 2);
    assert_eq!(p.files[0].day, "20240403");
    assert_eq!(p.files[1].day, "20240404");
    let row: Value = serde_json::from_str(p.files[0].contents.lines().nth(1).unwrap()).unwrap();
    assert_eq!(row["text"], "first\nsecond");
    assert_eq!(row["sent_at"], "2024-04-04T05:59:01Z");
    assert_eq!(row["is_owner"], true);
    let mut report = Report::default();
    let broken = parse::parse(
        "[18/03/24, 10:00] Mira: a\nb\n[18/03, 10:01] Kay: lost\n[18/03/24, 10:02] Kay: c",
        &mut report,
    );
    assert_eq!((report.unknown, broken.rows.len()), (1, 2));
    assert_eq!(broken.rows[0].body, "a\nb");
    assert_eq!(broken.rows[1].body, "c");
    choices.insert("order".into(), "month".into());
    assert_eq!(review(root, &choices).files[0].day, "20240304");
    fs::write(
        root.join("chat"),
        "3/13/24, 10:00 - Mira: a\n14/03/24, 10:00 - Kay: b",
    )
    .unwrap();
    assert!(!review(root, &options()).ready);
    fs::write(root.join("chat"),"2024/03/10, 02:30 - Kay: gap\n13.6.2024 klo 21.25.15 - Mira: second\n28/3/2025 9:29 p. m. - Kay: last").unwrap();
    let p = review(root, &options());
    assert_eq!(p.entries, 2);
    assert_eq!(p.skipped, 1);
    assert!(p.files[1].contents.contains("2025-03-29T03:29:00Z"));
}

#[test]
fn international_clocks_system_rows_and_large_groups() {
    let mut report = Report::default();
    let p = parse::parse(
        "[١٨‏/٣‏/٢٠٢٢، ٢:٥٦:٠٠ م] Kay: tea\n[3/18/2565 BE, 14:56:00] Mira: cake\n2024/12/10, 14:30 - Mira added Kay\n2024/12/10, 14:31 - 🐈: こんにちは",
        &mut report,
    );
    assert_eq!(p.rows.len(), 3);
    assert_eq!(report.notices, 1);
    assert_eq!(p.rows[0].day_first, p.rows[1].month_first);
    assert_eq!(p.rows[0].day_first.unwrap().hour(), 14);
    let d = tempfile::tempdir().unwrap();
    let mut group = (0..60)
        .map(|i| format!("24/02/24, 09:00 - Alex {i}: hey\n"))
        .collect::<String>();
    group.push_str("24/02/24, 09:01 - Mira: hi");
    fs::write(d.path().join("chat"), group).unwrap();
    assert_eq!(review(d.path(), &options()).entries, 61);
    let mut wide = format!("24/02/24, 09:00 - {}: hi\n", "X".repeat(400_000));
    for minute in (0..600).step_by(6) {
        wide.push_str(&format!(
            "25/02/24, {:02}:{:02} - Mira: hi\n",
            minute / 60,
            minute % 60
        ));
    }
    let file = d.path().join("chat");
    fs::write(&file, wide).unwrap();
    assert!(
        plan(
            &file,
            d.path(),
            &options(),
            &TimeZone::UTC,
            "2026-10-03".parse().unwrap(),
            ID
        )
        .is_err()
    );
}

pub(super) fn zip(file: &Path, rows: &str, extra: &[(&str, &[u8])]) {
    let mut z = zip::ZipWriter::new(File::create(file).unwrap());
    for (name, data) in std::iter::once(("_chat.txt", rows.as_bytes())).chain(extra.iter().copied())
    {
        z.start_file(
            name,
            zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored),
        )
        .unwrap();
        z.write_all(data).unwrap();
    }
    z.finish().unwrap();
}

#[test]
fn pictures_are_confined_to_one_chosen_archive_and_verified_before_receipt() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    let file = root.join("chat");
    let data = b"\xff\xd8\xffsample";
    let text = "13/04/24, 10:00 - Mira: IMG.jpg (file attached)\ncaption";
    fs::write(root.join("IMG.jpg"), data).unwrap();
    fs::write(&file, text).unwrap();
    assert!(review(root, &options()).pictures.is_empty());
    for name in ["../IMG.jpg", "two.txt"] {
        zip(&file, text, &[(name, data)]);
        assert!(archive::open(&file).is_err());
    }
    zip(&file, text, &[("IMG.jpg", data)]);
    let p = review(root, &options());
    assert_eq!(p.pictures.len(), 1);
    assert!(p.files[0].contents.contains("caption"));
    let mut bytes = fs::read(&file).unwrap();
    let i = bytes.windows(data.len()).position(|v| v == data).unwrap();
    bytes[i + 4] ^= 1;
    fs::write(&file, bytes).unwrap();
    let p = review(root, &options());
    assert!(p.pictures.is_empty());
    assert_eq!(p.records[0]["keys"].as_array().unwrap().len(), 1);
}

#[test]
fn confirming_a_generic_transcript_leaves_the_words_but_adds_the_photo() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    let day = root.join("chronicle/20261003");
    let dir = root.join("imports").join(ID);
    fs::create_dir_all(&day).unwrap();
    fs::create_dir_all(&dir).unwrap();
    let file = root.join("old.txt");
    let old = "[18/03/22, 10:00:00] Mira: first\n[18/03/22, 10:01:00] Kay: <attached: image.jpg>\ncaption\n[18/03/22, 10:02:00] Mira: last";
    fs::write(&file, old).unwrap();
    let result = solstone_core_import::text::process_transcript(
        &file,
        &day,
        "10:10:10",
        ID,
        "import.text",
        None,
        None,
        None,
    );
    assert_eq!(result.created().len(), 1, "{result:?}");
    let c = &result.created()[0];
    fs::write(
        dir.join("imported.json"),
        json!({"segments":[{"day":c.day,"segment":c.segment,"stream":c.stream}]}).to_string(),
    )
    .unwrap();
    let later = format!("{old}\n[18/03/22, 10:03:00] Kay: later");
    zip(
        &root.join("chat"),
        &later,
        &[("image.jpg", b"\xff\xd8\xffimage")],
    );
    let mut choices = options();
    let p = review(root, &choices);
    assert!(!p.ready);
    let answer = p.choices.iter().find(|v| v["key"] == "legacy").unwrap()["options"][2]["value"]
        .as_str()
        .unwrap();
    choices.insert("legacy".into(), answer.into());
    let p = review(root, &choices);
    assert_eq!((p.entries, p.pictures.len()), (2, 1));
    assert!(!p.files[0].contents.contains("caption"));
    fs::write(root.join("chat"), later.split_once('\n').unwrap().1).unwrap();
    assert_eq!(review(root, &choices).entries, 1);
    fs::write(
        root.join("chat"),
        format!("[18/03/22, 09:00:00] Kay: earlier\n{later}"),
    )
    .unwrap();
    let wider = review(root, &choices);
    assert_eq!(wider.entries, 2);
    assert!(wider.files[0].contents.contains("earlier"));
    assert!(wider.files[1].contents.contains("later"));
    fs::write(root.join("chat"), later.split_once('\n').unwrap().1).unwrap();
    choices.insert("legacy".into(), "no".into());
    assert_eq!(review(root, &choices).entries, 3);
}
