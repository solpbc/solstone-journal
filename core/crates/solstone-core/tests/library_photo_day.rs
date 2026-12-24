// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::{Path, PathBuf};
use std::process::Command;

use jiff::{Timestamp, ZonedDateTime, civil::Date, tz::TimeZone};
use solstone_core_format::content::LIBRARY_PHOTO_RAW;
use solstone_core_photos_library::{
    CopyIngestOutcome, choose_range, receive_photo_copy, scan_batch, scan_finish, scan_start,
    types::RangeSpec,
};

fn configure(journal: &Path, zone: &str, backfill_paused: bool) {
    std::fs::create_dir_all(journal.join("config")).unwrap();
    std::fs::write(
        journal.join("config/journal.json"),
        serde_json::json!({
            "identity": { "timezone": zone },
            "processing": { "backfill_paused": backfill_paused },
        })
        .to_string(),
    )
    .unwrap();
}

fn pending_photos(journal: &Path, days: &[Date]) -> Vec<PathBuf> {
    let album = serde_json::json!({
        "id": "captured", "kind": "smart", "subtype": 1000000220, "title": "Captured by Me",
    });
    let saved = serde_json::json!({
        "id": "saved", "subtype": 1000000218, "title": "Recently Saved", "count": 0,
    });
    scan_start(
        journal,
        "phone",
        "Phone",
        "iphone",
        "authorized",
        days.len(),
        serde_json::from_value(serde_json::json!([album, saved])).unwrap(),
    )
    .unwrap();
    let rows: Vec<_> = days
        .iter()
        .map(|day| {
            serde_json::json!({
                "id": day.to_string(),
                "captured_at": format!("{day}T12:00:00Z"),
                "media_type": "photo",
                "albums": [album],
            })
        })
        .collect();
    scan_batch(
        journal,
        "phone",
        0,
        serde_json::from_value(rows.into()).unwrap(),
        None,
    )
    .unwrap();
    scan_finish(journal, "phone", None, None, None, None).unwrap();
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
    days.iter()
        .enumerate()
        .map(|(i, expected)| {
            let mut jpeg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
                .encode_image(&image::RgbImage::from_pixel(
                    64,
                    48,
                    image::Rgb([90, 120, 60 + i as u8 * 40]),
                ))
                .unwrap();
            let CopyIngestOutcome::Received {
                day,
                stream,
                segment,
                ..
            } = receive_photo_copy(journal, "phone", &expected.to_string(), None, &jpeg, None)
                .unwrap()
            else {
                panic!("expected custody");
            };
            assert_eq!(day, expected.strftime("%Y%m%d").to_string());
            journal
                .join("chronicle")
                .join(day)
                .join(stream)
                .join(segment)
                .join(LIBRARY_PHOTO_RAW)
        })
        .collect()
}

#[test]
fn the_photo_reader_keeps_todays_photo_while_older_history_is_paused() {
    let journal = tempfile::tempdir().unwrap();
    let journal = journal.path();
    let today = |zone: &str| {
        Timestamp::now()
            .to_zoned_datetime(TimeZone::get(zone).unwrap())
            .date()
    };
    // These zones never share a date, so one is always unlike this computer's.
    let here = ZonedDateTime::now().date();
    let zone = ["Pacific/Pago_Pago", "Pacific/Kiritimati"]
        .into_iter()
        .find(|zone| today(zone) != here)
        .unwrap();
    let today = today(zone);
    configure(journal, "UTC", false);
    let photos = pending_photos(journal, &[today.yesterday().unwrap(), today]);
    configure(journal, zone, true);
    let read = |photo: &Path| {
        let output = Command::new(env!("CARGO_BIN_EXE_solstone-core"))
            .args(["sense", "--library-photo"])
            .arg(photo)
            .env("SOLSTONE_JOURNAL", journal)
            .output()
            .unwrap();
        (
            output.status.code(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    };
    let (yesterday_status, stderr) = read(&photos[0]);
    assert_eq!(yesterday_status, Some(69), "{stderr}");
    assert!(photos[0].is_file());
    let (today_status, stderr) = read(&photos[1]);
    assert_eq!(today_status, Some(0), "{stderr}");
    assert!(!photos[1].exists());
}
